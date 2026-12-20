# Записи 144001–145000

[По модулям](README.md) · [Предыдущий том](symbols-0144.md) · [Следующий том](symbols-0146.md)

<a id="sym-144001"></a>

## FConcertClientSequencerManager::OnTimeAdjustmentEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 1060 · function

```
void FConcertClientSequencerManager::OnTimeAdjustmentEvent(const FConcertSessionContext &,const FConcertSequencerTimeAdjustmentEvent & InEvent)
```

AST · строки 1060–1064

```
1062 Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "Event Received - TimeAdjustment: %ls. Deferring until end of frame.", *InEvent.SequenceObjectPath)
1063 Вызывает PendingTimeAdjustmentEvents.Add(InEvent)
```

<a id="sym-144002"></a>

## FConcertClientSequencerManager::ApplyTimeAdjustmentEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 1066 · function

```
void FConcertClientSequencerManager::ApplyTimeAdjustmentEvent(const FConcertSequencerTimeAdjustmentEvent & TimeAdjustmentEvent)
```

AST · строки 1066–1085

```
1068 Если (bRespondingToTransportEvent)
1070   Завершает вызов без значения
1073 Объявляет — TGuardValue<bool> ReentrancyGuard(bRespondingToTransportEvent, true);
1075 Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "Handling Event - TimeAdjustment: %ls", *TimeAdjustmentEvent.SequenceObjectPath)
1077 Если (GIsEditor)
1079   Вызывает ApplyTimeAdjustmentToSequencers(TimeAdjustmentEvent)
1081 Иначе
1081   Если (CVarEnableSequencePlayer.GetValueOnAnyThread() > 0)
1083     Вызывает ApplyTimeAdjustmentToPlayers(TimeAdjustmentEvent)
```

<a id="sym-144003"></a>

## ApplyStartFrameToMovieScene

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 1087 · function

```
bool ApplyStartFrameToMovieScene(FFrameNumber StartFrame,UMovieScene * MovieScene)
```

AST · строки 1087–1105

```
1089 Вызывает check(MovieScene)
1091 Объявляет — FFrameNumber DeltaFrame = StartFrame - MovieScene->GetPlaybackRange().GetLowerBoundValue();
1092 Если (DeltaFrame == 0)
1094   Возвращает false
1097 Перебор — for (UMovieSceneSection* Section : MovieScene->GetAllSections())
1099   Вызывает Section->ComputeEffectiveRange()
1100   Вызывает Section->MoveSection(DeltaFrame)
1102 Вызывает MovieScene->SetPlaybackRange(TRange<FFrameNumber>(StartFrame, TNumericLimits<int32>::Max() - 1), false)
1104 Возвращает true
```

<a id="sym-144004"></a>

## FConcertClientSequencerManager::ApplyTimeAdjustmentToSequencers

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 1107 · function

```
void FConcertClientSequencerManager::ApplyTimeAdjustmentToSequencers(const FConcertSequencerTimeAdjustmentEvent & TimeAdjustmentEvent)
```

AST · строки 1107–1136

```
1109 Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "    TimeAdjustment: Updating Sequencers for sequence %ls", *TimeAdjustmentEvent.SequenceObjectPath)
1111 Перебор — for (FOpenSequencerData* OpenSequencer : GatherRootSequencersByState(TimeAdjustmentEvent.SequenceObjectPath))
1113   Объявляет — ISequencer* Sequencer = OpenSequencer->WeakSequencer.Pin().Get();
1115   Если (!Sequencer || OpenSequencer->PlaybackMode == EPlaybackMode::Controller)
1117     Переходит к следующей итерации — continue;
1122   Объявляет — UMovieScene* MovieScene = Sequencer->GetRootMovieSceneSequence()->GetMovieScene();
1123   Если (MovieScene)
1125     Если (ApplyStartFrameToMovieScene(TimeAdjustmentEvent.PlaybackStartFrame, MovieScene))
1127       Объявляет — FFrameRate FrameRate = MovieScene->GetTickResolution();
1128       Объявляет — double CurrentTimeSeconds = FrameRate.AsSeconds(FFrameTime(TimeAdjustmentEvent.PlaybackStartFrame));
1129       Объявляет — TRange<double> NewRange(CurrentTimeSeconds, CurrentTimeSeconds+10.0);
1130       Вызывает Sequencer->SetViewRange(NewRange, EViewRangeInterpolation::Immediate)
1131       Вызывает Sequencer->SetClampRange(Sequencer->GetViewRange())
```

<a id="sym-144005"></a>

## FConcertClientSequencerManager::ApplyTimeAdjustmentToPlayers

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 1138 · function

```
void FConcertClientSequencerManager::ApplyTimeAdjustmentToPlayers(const FConcertSequencerTimeAdjustmentEvent & TimeAdjustmentEvent)
```

AST · строки 1138–1158

```
1140 Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "    TimeAdjustment: Updating sequence players for sequence %ls", *TimeAdjustmentEvent.SequenceObjectPath)
1142 Объявляет — TObjectPtr<ALevelSequenceActor>* SeqPlayer = SequencePlayers.Find(*TimeAdjustmentEvent.SequenceObjectPath);
1143 Если (!SeqPlayer)
1145   Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "        No sequence player for sequence %ls", *TimeAdjustmentEvent.SequenceObjectPath)
1146   Завершает вызов без значения
1149 Объявляет — ALevelSequenceActor* LevelSequenceActor = *SeqPlayer;
1150 Если (LevelSequenceActor && LevelSequenceActor->GetSequencePlayer())
1152   Объявляет — UMovieScene* MovieScene = LevelSequenceActor->LevelSequenceAsset->GetMovieScene();
1153   Если (MovieScene)
1155     Вызывает ApplyStartFrameToMovieScene(TimeAdjustmentEvent.PlaybackStartFrame, MovieScene)
```

<a id="sym-144006"></a>

## FConcertClientSequencePreloader::OnPreloadEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 1160 · function

```
void FConcertClientSequencePreloader::OnPreloadEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerPreloadRequest & InEvent)
```

AST · строки 1160–1268

```
1162 Перебор — for (const FTopLevelAssetPath& SequenceObjectPath : InEvent.SequenceObjectPaths)
1164   Объявляет — const bool bShouldPreload = InEvent.bShouldBePreloaded;
1165   Вызывает UE_LOGFMT(LogConcertSequencerSync, Verbose, "OnPreloadEvent: {Path} should be {Action} the preload set", SequenceObjectPath.ToString(), bShouldPreload ? TEXT("added to") : TEXT("removed from"))
1167   Если (bShouldPreload)
1169     Если (TObjectPtr<ULevelSequence>* ExistingSequence = PreloadedSequences.Find(SequenceObjectPath); ExistingSequence && *ExistingSequence)
1172       Вызывает UE_LOGFMT(LogConcertSequencerSync, Warning, "OnPreloadEvent: {Path} already in preload set", SequenceObjectPath.ToString())
1173       Переходит к следующей итерации — continue;
1175     Иначе
1175       Если (PreloadPendingSequences.Contains(SequenceObjectPath))
1177         Вызывает UE_LOGFMT(LogConcertSequencerSync, Warning, "OnPreloadEvent: {Path} already has outstanding async load", SequenceObjectPath.ToString())
1178         Переходит к следующей итерации — continue;
1181     Объявляет — const FSoftObjectPath SoftSequenceObjectPath(SequenceObjectPath);
1182     Объявляет — TSoftObjectPtr<ULevelSequence> SoftSequenceObject(SoftSequenceObjectPath);
1184     Если (ULevelSequence* AlreadyLoadedSequence = SoftSequenceObject.Get())
1186       Вызывает UE_LOGFMT(LogConcertSequencerSync, Verbose, "OnPreloadEvent: {Path} was already loaded", SequenceObjectPath.ToString())
1187       Вызывает PreloadedSequences.Add(SequenceObjectPath, AlreadyLoadedSequence)
1189       Если (TSharedPtr<IConcertClientSession> Session = WeakSession.Pin(); ensure(Session))
1192         Объявляет — FConcertSequencerPreloadAssetStatusMap Response;
1193         Вызывает Response.Sequences.Add(SequenceObjectPath, EConcertSequencerPreloadStatus::Succeeded)
1194         Вызывает Session->SendCustomEvent(Response, Session->GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
1197     Иначе
1199       Вызывает UE_LOGFMT(LogConcertSequencerSync, Verbose, "OnPreloadEvent: Initiating async package load for {Path}", SequenceObjectPath.ToString())
1200       Вызывает PreloadPendingSequences.Add(SequenceObjectPath, SoftSequenceObject)
1201       Вызывает LoadPackageAsync(SoftSequenceObject.GetLongPackageName(), FLoadPackageAsyncDelegate::CreateLambda( [WeakThis = AsWeak(), WeakRequestSession = WeakSession, SequenceObjectPath, SoftSequenceObject] (const FName& PackageName, UPackage* LoadedPackage, EAsyncLoadingResult::Type Result) { TSharedPtr<FConcertClientSequencePreloader> This = WeakThis.Pin(); if (!This) { UE_LOGFMT(LogConcertSequencerSync, Warning, "Discarding async load result for stale preloader"); return; } TSharedPtr<IConcertClientSession> Session = This->WeakSession.Pin(); if (!Session || Session != WeakRequestSession) { UE_LOGFMT(LogConcertSequencerSync, Warning, "Discarding async load result issued by mismatched session"); return; } if (!This->PreloadPendingSequences.Remove(SequenceObjectPath)) { UE_LOGFMT(LogConcertSequencerSync, Warning, "Discarding async load result for sequence no longer pending"); return; } if (Result != EAsyncLoadingResult::Succeeded) { UE_LOGFMT(LogConcertSequencerSync, Error, "EAsyncLoadingResult != Succeeded for {Package} ({Result})", PackageName, Result); } ULevelSequence* LoadedSequence = SoftSequenceObject.Get(); if (!LoadedSequence) { UE_LOGFMT(LogConcertSequencerSync, Error, "Failed to resolve {Path} after async package load", SequenceObjectPath.ToString()); } // Inform the server of the async load result, and GC ref the loaded sequence if successful. FConcertSequencerPreloadAssetStatusMap Response; if (Result == EAsyncLoadingResult::Succeeded && LoadedSequence) { UE_LOGFMT(LogConcertSequencerSync, Verbose, "OnPreloadEvent: Async load completed successfully for {Path}", SequenceObjectPath.ToString()); This->PreloadedSequences.Add(SequenceObjectPath, LoadedSequence); Response.Sequences.Add(SequenceObjectPath, EConcertSequencerPreloadStatus::Succeeded); } else { Response.Sequences.Add(SequenceObjectPath, EConcertSequencerPreloadStatus::Failed); } Session->SendCustomEvent(Response, Session->GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered); } ))
1259   Иначе
1261     Если (!(PreloadPendingSequences.Remove(SequenceObjectPath) || PreloadedSequences.Remove(SequenceObjectPath)))
1264       Вызывает UE_LOGFMT(LogConcertSequencerSync, Warning, "OnPreloadEvent: Tried to remove {Path} not in preload set", *SequenceObjectPath.ToString())
```

<a id="sym-144007"></a>

## FConcertClientSequencePreloader::OnPreloadEvent::__anona505c4220302

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 1207 · function

```
FConcertClientSequencePreloader::OnPreloadEvent::__anona505c4220302(const FName& PackageName, UPackage* LoadedPackage, EAsyncLoadingResult::Type Result)
```

Лямбда AST · строки 1207–1255

```
1202 Захват лямбды — [WeakThis = AsWeak(), WeakRequestSession = WeakSession, SequenceObjectPath, SoftSequenceObject]
1208 Объявляет — TSharedPtr<FConcertClientSequencePreloader> This = WeakThis.Pin();
1209 Если (!This)
1211   Вызывает UE_LOGFMT(LogConcertSequencerSync, Warning, "Discarding async load result for stale preloader")
1212   Завершает вызов без значения
1215 Объявляет — TSharedPtr<IConcertClientSession> Session = This->WeakSession.Pin();
1216 Если (!Session || Session != WeakRequestSession)
1218   Вызывает UE_LOGFMT(LogConcertSequencerSync, Warning, "Discarding async load result issued by mismatched session")
1219   Завершает вызов без значения
1222 Если (!This->PreloadPendingSequences.Remove(SequenceObjectPath))
1224   Вызывает UE_LOGFMT(LogConcertSequencerSync, Warning, "Discarding async load result for sequence no longer pending")
1225   Завершает вызов без значения
1228 Если (Result != EAsyncLoadingResult::Succeeded)
1230   Вызывает UE_LOGFMT(LogConcertSequencerSync, Error, "EAsyncLoadingResult != Succeeded for {Package} ({Result})", PackageName, Result)
1233 Объявляет — ULevelSequence* LoadedSequence = SoftSequenceObject.Get();
1234 Если (!LoadedSequence)
1236   Вызывает UE_LOGFMT(LogConcertSequencerSync, Error, "Failed to resolve {Path} after async package load", SequenceObjectPath.ToString())
1240 Объявляет — FConcertSequencerPreloadAssetStatusMap Response;
1242 Если (Result == EAsyncLoadingResult::Succeeded && LoadedSequence)
1244   Вызывает UE_LOGFMT(LogConcertSequencerSync, Verbose, "OnPreloadEvent: Async load completed successfully for {Path}", SequenceObjectPath.ToString())
1245   Вызывает This->PreloadedSequences.Add(SequenceObjectPath, LoadedSequence)
1247   Вызывает Response.Sequences.Add(SequenceObjectPath, EConcertSequencerPreloadStatus::Succeeded)
1249 Иначе
1251   Вызывает Response.Sequences.Add(SequenceObjectPath, EConcertSequencerPreloadStatus::Failed)
1254 Вызывает Session->SendCustomEvent(Response, Session->GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-144008"></a>

## FConcertClientSequencerManager::ApplyTransportEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 1270 · function

```
void FConcertClientSequencerManager::ApplyTransportEvent(const FConcertSequencerState & EventState)
```

AST · строки 1270–1295

```
1272 Если (bRespondingToTransportEvent)
1274   Завершает вызов без значения
1277 Объявляет — TGuardValue<bool> ReentrancyGuard(bRespondingToTransportEvent, true);
1279 Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "Handling Event - Transport: %ls", *EventState.SequenceObjectPath)
1282 Объявляет — FConcertSequencerState& SequencerState = SequencerStates.FindOrAdd(*EventState.SequenceObjectPath);
1285 Записывает в SequencerState значение EventState
1287 Если (GIsEditor)
1289   Вызывает ApplyEventToSequencers(SequencerState)
1291 Иначе
1291   Если (CVarEnableSequencePlayer.GetValueOnAnyThread() > 0)
1293     Вызывает ApplyEventToPlayers(SequencerState)
```

<a id="sym-144009"></a>

## FConcertClientSequencerManager::ApplyEventToSequencers

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 1297 · function

```
void FConcertClientSequencerManager::ApplyEventToSequencers(const FConcertSequencerState & EventState)
```

AST · строки 1297–1386

```
1299 Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "    Transport: Update Sequencer for sequence %ls, at frame: %d", *EventState.SequenceObjectPath, EventState.Time.Time.FrameNumber.Value)
1300 Объявляет — FConcertSequencerState& SequencerState = SequencerStates.FindOrAdd(*EventState.SequenceObjectPath);
1303 Записывает в SequencerState значение EventState
1305 Объявляет — float LatencyCompensationMs = GetLatencyCompensationMs();
1308 Перебор — for (FOpenSequencerData* OpenSequencer : GatherRootSequencersByState(EventState.SequenceObjectPath))
1310   Объявляет — ISequencer* Sequencer = OpenSequencer->WeakSequencer.Pin().Get();
1312   Если (!Sequencer || OpenSequencer->PlaybackMode == EPlaybackMode::Controller)
1314     Переходит к следующей итерации — continue;
1317   Объявляет — FFrameRate SequenceRate = Sequencer->GetRootTickResolution();
1318   Объявляет — FFrameTime IncomingTime = EventState.Time.ConvertTo(SequenceRate);
1320   Объявляет — UMovieScene* MovieScene = Sequencer->GetRootMovieSceneSequence()->GetMovieScene();
1321   Вызывает check(MovieScene)
1322   Вызывает MovieScene->SetPlaybackRange(EventState.PlaybackRange, false)
1326   Если (EventState.PlayerStatus == EConcertMovieScenePlayerStatus::Playing)
1328     Записывает в OpenSequencer->PlaybackMode значение EPlaybackMode::Agent
1330     Объявляет — FFrameTime CurrentTime = Sequencer->GetGlobalTime().Time;
1333     Если (Sequencer->GetPlaybackStatus() != EMovieScenePlayerStatus::Playing)
1337       Объявляет — FFrameTime CompensatedTime = IncomingTime + (LatencyCompensationMs / 1000.0) * SequenceRate;
1340       Вызывает UE_LOGF(LogConcertSequencerSync, Display, "Starting multi-user playback for sequence '%ls':\n" "    Current Time           = %d+%fs (%f seconds)\n" "    Incoming Time          = %d+%fs (%f seconds)\n" "    Compensated Time       = %d+%fs (%f seconds)", *EventState.SequenceObjectPath, CurrentTime.FrameNumber.Value, CurrentTime.GetSubFrame(), CurrentTime / SequenceRate, IncomingTime.FrameNumber.Value, IncomingTime.GetSubFrame(), IncomingTime / SequenceRate, CompensatedTime.FrameNumber.Value, CompensatedTime.GetSubFrame(), CompensatedTime / SequenceRate )
1350       Вызывает Sequencer->SetGlobalTime(CompensatedTime)
1351       Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
1352       Вызывает Sequencer->SetPlaybackSpeed(EventState.PlaybackSpeed)
1354     Иначе
1357       Объявляет — FFrameTime Error = FMath::Abs(IncomingTime - CurrentTime);
1358       Вызывает Sequencer->SetPlaybackSpeed(EventState.PlaybackSpeed)
1360       Вызывает UE_LOGF(LogConcertSequencerSync, Display, "Incoming update to sequence '%ls':\n" "    Current Time       = %d+%fs (%f seconds)\n" "    Incoming Time      = %d+%fs (%f seconds)\n" "    Error              = %d+%fs (%f seconds)", *EventState.SequenceObjectPath, CurrentTime.FrameNumber.Value, CurrentTime.GetSubFrame(), CurrentTime / SequenceRate, IncomingTime.FrameNumber.Value, IncomingTime.GetSubFrame(), IncomingTime / SequenceRate, Error.FrameNumber.Value, Error.GetSubFrame(), Error / SequenceRate )
1371   Иначе
1373     Записывает в OpenSequencer->PlaybackMode значение EPlaybackMode::Undefined
1376     Если (Sequencer->GetPlaybackStatus() != (EMovieScenePlayerStatus::Type)EventState.PlayerStatus)
1378       Вызывает Sequencer->SetPlaybackStatus((EMovieScenePlayerStatus::Type)EventState.PlayerStatus)
1382     Вызывает Sequencer->SetGlobalTime(IncomingTime)
1383     Вызывает Sequencer->SetPlaybackSpeed(EventState.PlaybackSpeed)
```

<a id="sym-144010"></a>

## FConcertClientSequencerManager::ApplyEventToPlayers

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 1388 · function

```
void FConcertClientSequencerManager::ApplyEventToPlayers(const FConcertSequencerState & EventState)
```

AST · строки 1388–1484

```
1390 Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "    Transport: Update sequence player for sequence %ls, at frame: %d", *EventState.SequenceObjectPath, EventState.Time.Time.FrameNumber.Value)
1392 Объявляет — TObjectPtr<ALevelSequenceActor>* SeqPlayer = SequencePlayers.Find(*EventState.SequenceObjectPath);
1393 Если (!SeqPlayer)
1395   Вызывает UE_LOGF(LogConcertSequencerSync, Verbose, "        No sequence player for sequence %ls", *EventState.SequenceObjectPath)
1396   Завершает вызов без значения
1399 Объявляет — ALevelSequenceActor* LevelSequenceActor = *SeqPlayer;
1400 Если (LevelSequenceActor && LevelSequenceActor->GetSequencePlayer())
1402   Объявляет — ULevelSequencePlayer* Player = LevelSequenceActor->GetSequencePlayer();
1403   Объявляет — float LatencyCompensationMs = GetLatencyCompensationMs();
1405   Объявляет — FFrameRate SequenceRate = Player->GetFrameRate();
1406   Объявляет — FFrameTime IncomingTime = EventState.Time.ConvertTo(SequenceRate);
1408   Вызывает UE::Private::ConcertClientSequencerManager::ApplyPlayRangeToPlayer(Player, EventState.PlaybackRange)
1412   Если (EventState.PlayerStatus == EConcertMovieScenePlayerStatus::Playing)
1414     Объявляет — FFrameTime CurrentTime = Player->GetCurrentTime().Time;
1416     Объявляет — FMovieSceneSequencePlaybackSettings PlaybackSettings = UE::Private::ConcertClientSequencerManager::GetPlaybackSettings(EventState.bLoopMode);
1417     Вызывает Player->SetPlaybackSettings(PlaybackSettings)
1419     Если (!Player->IsPlaying())
1423       Объявляет — FFrameTime CompensatedTime = IncomingTime + (LatencyCompensationMs / 1000.0) * SequenceRate;
1426       Вызывает UE_LOGF(LogConcertSequencerSync, Display, "Starting multi-user playback for sequence '%ls':\n" "    Current Time           = %d+%fs (%f seconds)\n" "    Incoming Time          = %d+%fs (%f seconds)\n" "    Compensated Time       = %d+%fs (%f seconds)", *EventState.SequenceObjectPath, CurrentTime.FrameNumber.Value, CurrentTime.GetSubFrame(), CurrentTime / SequenceRate, IncomingTime.FrameNumber.Value, IncomingTime.GetSubFrame(), IncomingTime / SequenceRate, CompensatedTime.FrameNumber.Value, CompensatedTime.GetSubFrame(), CompensatedTime / SequenceRate )
1436       Вызывает Player->SetPlaybackPosition(FMovieSceneSequencePlaybackParams(CompensatedTime, EUpdatePositionMethod::Play))
1437       Вызывает Player->SetPlayRate(EventState.PlaybackSpeed)
1438       Вызывает Player->Play()
1440     Иначе
1443       Объявляет — FFrameTime Error = FMath::Abs(IncomingTime - CurrentTime);
1444       Вызывает Player->SetPlayRate(EventState.PlaybackSpeed)
1446       Вызывает UE_LOGF(LogConcertSequencerSync, Display, "Incoming update to sequence '%ls':\n" "    Current Time       = %d+%fs (%f seconds)\n" "    Incoming Time      = %d+%fs (%f seconds)\n" "    Error              = %d+%fs (%f seconds)", *EventState.SequenceObjectPath, CurrentTime.FrameNumber.Value, CurrentTime.GetSubFrame(), CurrentTime / SequenceRate, IncomingTime.FrameNumber.Value, IncomingTime.GetSubFrame(), IncomingTime / SequenceRate, Error.FrameNumber.Value, Error.GetSubFrame(), Error / SequenceRate )
1457   Иначе
1459     Выбор ветви — switch (EventState.PlayerStatus)
1461       Ветка EConcertMovieScenePlayerStatus::Stepping
1463       Ветка EConcertMovieScenePlayerStatus::Scrubbing
1464         Вызывает Player->SetPlaybackPosition(FMovieSceneSequencePlaybackParams(IncomingTime, EUpdatePositionMethod::Scrub))
1465         Выходит из ближайшего цикла или switch — break;
1466       Ветка EConcertMovieScenePlayerStatus::Paused
1467         Вызывает Player->Pause()
1468         Вызывает Player->SetPlaybackPosition(FMovieSceneSequencePlaybackParams(IncomingTime, EUpdatePositionMethod::Jump))
1469         Выходит из ближайшего цикла или switch — break;
1470       Ветка EConcertMovieScenePlayerStatus::Stopped
1472         Вызывает Player->Pause()
1473         Вызывает Player->SetPlaybackPosition(FMovieSceneSequencePlaybackParams(IncomingTime, EUpdatePositionMethod::Jump))
1474         Выходит из ближайшего цикла или switch — break;
1475       Ветка EConcertMovieScenePlayerStatus::Jumping
1477       Ветка default
1478         Вызывает Player->SetPlaybackPosition(FMovieSceneSequencePlaybackParams(IncomingTime, EUpdatePositionMethod::Jump))
1481     Вызывает Player->SetPlayRate(EventState.PlaybackSpeed)
```

<a id="sym-144011"></a>

## FConcertClientSequencerManager::CanSendSequencerEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 1486 · function

```
bool FConcertClientSequencerManager::CanSendSequencerEvent(const FString & ObjectPath) const
```

AST · строки 1486–1494

```
1488 Если (TSharedPtr<FConcertClientWorkspace> SharedWorkspace = Workspace.Pin())
1490   Объявляет — FString PackageName = FPackageName::ObjectPathToPackageName(ObjectPath);
1491   Возвращает !SharedWorkspace->IsReloadingPackage(FName(*PackageName))
1493 Возвращает true
```

<a id="sym-144012"></a>

## FConcertClientSequencerManager::OnWorkspaceEndFrameCompleted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 1496 · function

```
void FConcertClientSequencerManager::OnWorkspaceEndFrameCompleted()
```

AST · строки 1496–1570

```
1498 Перебор — for (const FConcertSequencerCloseEvent& CloseEvent: PendingSequenceCloseEvents)
1500   Вызывает ApplyCloseEvent(CloseEvent)
1502 Вызывает PendingSequenceCloseEvents.Reset()
1504 Если (!PendingDestroy.IsEmpty())
1506   Перебор — for (const TTuple<FName, FString>& Player : PendingDestroy)
1508     Если (TObjectPtr<ALevelSequenceActor>* SequencePlayer = SequencePlayers.Find(Player.Get<0>()))
1510       Вызывает DestroyPlayer(*SequencePlayer)
1511       Вызывает SequencePlayers.Remove(Player.Get<0>())
1512       Вызывает PendingCreate.Add(Player.Get<1>())
1516   Если (GEngine)
1518     Вызывает GEngine->ForceGarbageCollection(true)
1523   Вызывает UE_LOGF(LogConcertSequencerSync, VeryVerbose, "Running garbage collection after destroying %d sequence players. Deferring remaining pending events until next frame", PendingDestroy.Num())
1525   Вызывает PendingDestroy.Reset()
1527   Завершает вызов без значения
1533 Перебор — for (const FConcertSequencerTimeAdjustmentEvent& Event : PendingTimeAdjustmentEvents)
1535   Вызывает ApplyTimeAdjustmentEvent(Event)
1537 Вызывает PendingTimeAdjustmentEvents.Reset()
1539 Перебор — for (const FString& Player: PendingCreate)
1541   Вызывает CreateNewSequencePlayerIfNotExists(Player)
1543 Вызывает PendingCreate.Reset()
1545 Перебор — for (const FConcertSequencerOpenEvent& SequenceOpenEvent : PendingSequenceOpenEvents)
1547   Вызывает ApplyOpenEvent(SequenceOpenEvent)
1549 Вызывает PendingSequenceOpenEvents.Reset()
1551 Перебор — for (const FConcertSequencerState& State : PendingSequencerEvents)
1553   Вызывает ApplyTransportEvent(State)
1555 Вызывает PendingSequencerEvents.Reset()
1557 Если (GEditor)
1559   Если (TSharedPtr<IConcertClientSession> Session = WeakSession.Pin())
1561     Перебор — for (FOpenSequencerData& Entry : OpenSequencers)
1563       Если (Entry.StateEventPacer)
1565         Вызывает Entry.StateEventPacer->Tick(Session)
```

<a id="sym-144013"></a>

## FConcertClientSequencerManager::AddReferencedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.cpp, строка 1572 · function

```
void FConcertClientSequencerManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1572–1576

```
1574 Вызывает Collector.AddReferencedObjects(SequencePlayers)
1575 Вызывает Preloader->AddReferencedObjects(Collector)
```

<a id="sym-144014"></a>

## FConcertClientSequencerManager::FConcertClientSequencerManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 39 · prototype

```
FConcertClientSequencerManager::FConcertClientSequencerManager(IConcertSyncClient * InOwnerSyncClient)
```

[Разбор связанной реализации](symbols-0144.md#sym-143956)

Комментарий исходника

```
Constructor - registers OnSequencerCreated handler with the sequencer module
```

<a id="sym-144015"></a>

## FConcertClientSequencerManager::~FConcertClientSequencerManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 44 · prototype

```
FConcertClientSequencerManager::~FConcertClientSequencerManager()
```

[Разбор связанной реализации](symbols-0144.md#sym-143958)

Комментарий исходника

```
Destructor - unregisters OnSequencerCreated handler from the sequencer module
```

<a id="sym-144016"></a>

## FConcertClientSequencerManager::Register

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 51 · prototype

```
void FConcertClientSequencerManager::Register(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0144.md#sym-143965)

Комментарий исходника

```
Register all custom sequencer events for the specified client session

@param InSession       The client session to register custom events with
```

<a id="sym-144017"></a>

## FConcertClientSequencerManager::Unregister

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 59 · prototype

```
void FConcertClientSequencerManager::Unregister(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0144.md#sym-143966)

Комментарий исходника

```
Unregister previously registered custom sequencer events from the specified client session

@param InSession       The client session to unregister custom events from
```

<a id="sym-144018"></a>

## FConcertClientSequencerManager::IsSequencerPlaybackSyncEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 64 · prototype

```
bool FConcertClientSequencerManager::IsSequencerPlaybackSyncEnabled() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143969)

Комментарий исходника

```
@return true if playback syncing across opened sequencer is enabled
```

<a id="sym-144019"></a>

## FConcertClientSequencerManager::SetSequencerPlaybackSync

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 71 · prototype

```
void FConcertClientSequencerManager::SetSequencerPlaybackSync(bool bEnable)
```

[Разбор связанной реализации](symbols-0144.md#sym-143970)

Комментарий исходника

```
Set the playback syncing option in Multi-User which syncs playback across user for opened sequencer.

@param bEnable The value to set for playback syncing of opened sequencer
```

<a id="sym-144020"></a>

## FConcertClientSequencerManager::IsUnrelatedSequencerTimelineSyncEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 76 · prototype

```
bool FConcertClientSequencerManager::IsUnrelatedSequencerTimelineSyncEnabled() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143971)

Комментарий исходника

```
@return true if unrelated timeline syncing across opened sequencer is enabled
```

<a id="sym-144021"></a>

## FConcertClientSequencerManager::SetUnrelatedSequencerTimelineSync

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 83 · prototype

```
void FConcertClientSequencerManager::SetUnrelatedSequencerTimelineSync(bool bEnable)
```

[Разбор связанной реализации](symbols-0144.md#sym-143972)

Комментарий исходника

```
Set the unrelated timeline syncing option in Multi-User which syncs time from any remote sequence.

@param bEnable The value to set for unrelated timeline syncing.
```

<a id="sym-144022"></a>

## FConcertClientSequencerManager::IsSequencerRemoteOpenEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 88 · prototype

```
bool FConcertClientSequencerManager::IsSequencerRemoteOpenEnabled() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143973)

Комментарий исходника

```
@return true if the remote open option is enabled.
```

<a id="sym-144023"></a>

## FConcertClientSequencerManager::IsSequencerRemoteCloseEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 93 · prototype

```
bool FConcertClientSequencerManager::IsSequencerRemoteCloseEnabled() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143974)

Комментарий исходника

```
@return true if the remote close option is enabled.
```

<a id="sym-144024"></a>

## FConcertClientSequencerManager::IsSequencerPacingEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 98 · prototype

```
bool FConcertClientSequencerManager::IsSequencerPacingEnabled() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143975)

Комментарий исходника

```
@return true if the sequencer pacer is enabled.
```

<a id="sym-144025"></a>

## FConcertClientSequencerManager::SequencerPacingDuration

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 103 · prototype

```
float FConcertClientSequencerManager::SequencerPacingDuration() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143976)

Комментарий исходника

```
@return the current duration for the sequencer pacer.
```

<a id="sym-144026"></a>

## FConcertClientSequencerManager::ShouldAlwaysCloseGameSequencerPlayer

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 110 · prototype

```
bool FConcertClientSequencerManager::ShouldAlwaysCloseGameSequencerPlayer() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143983)

Комментарий исходника

```
Checks the CVar to see if we are allowed to forcefully close the player on game instances.

@return true if we should always close a sequence player on a -game instance.
```

<a id="sym-144027"></a>

## FConcertClientSequencerManager::SetSequencerRemoteOpen

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 118 · prototype

```
void FConcertClientSequencerManager::SetSequencerRemoteOpen(bool bEnable)
```

[Разбор связанной реализации](symbols-0144.md#sym-143977)

Комментарий исходника

```
Set the remote open option in Multi-User
which opens Sequencer for other users when this option is enabled on both user machines.

@param bEnable The value to set for the remote open option
```

<a id="sym-144028"></a>

## FConcertClientSequencerManager::SetSequencerRemoteClose

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 126 · prototype

```
void FConcertClientSequencerManager::SetSequencerRemoteClose(bool bEnable)
```

[Разбор связанной реализации](symbols-0144.md#sym-143978)

Комментарий исходника

```
Set the remote close option in Multi-User
which closes Sequencer for this user when the sequence is closed by a remote user.

@param bEnable The value to set for the remote close option
```

<a id="sym-144029"></a>

## FConcertClientSequencerManager::SetSequencerPacingEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 133 · prototype

```
void FConcertClientSequencerManager::SetSequencerPacingEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-0144.md#sym-143979)

Комментарий исходника

```
Specifies the sequencer pacing behavior while in a session.  This will set Concert.SequencerStatePacingEnabled console variable.

@param bValue The value to be set for the sequencer pacing option
```

<a id="sym-144030"></a>

## FConcertClientSequencerManager::SetSequencerPacingDuration

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 140 · prototype

```
void FConcertClientSequencerManager::SetSequencerPacingDuration(float Duration)
```

[Разбор связанной реализации](symbols-0144.md#sym-143980)

Комментарий исходника

```
Sets the sequencer pacing duration if pacing is enabled. This will set Concert.SequencerStatePacingDuration console variable.

@param Duration The spacing between state event messages.  The default value is 1.0
```

<a id="sym-144031"></a>

## FConcertClientSequencerManager::SuspendSequencerPacing

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 145 · prototype

```
void FConcertClientSequencerManager::SuspendSequencerPacing()
```

[Разбор связанной реализации](symbols-0144.md#sym-143981)

Комментарий исходника

```
Temporarily suspend sequencer pacing on this client.
```

<a id="sym-144032"></a>

## FConcertClientSequencerManager::ResumeSequencerPacing

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 150 · prototype

```
void FConcertClientSequencerManager::ResumeSequencerPacing()
```

[Разбор связанной реализации](symbols-0144.md#sym-143982)

Комментарий исходника

```
Resume sequencer pacing on this client if the console variable is enabled.
```

<a id="sym-144033"></a>

## FConcertClientSequencerManager::SetActiveWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 153 · prototype

```
void FConcertClientSequencerManager::SetActiveWorkspace(TSharedPtr<FConcertClientWorkspace> Workspace)
```

[Разбор связанной реализации](symbols-0144.md#sym-143962)

Комментарий исходника

```
Assign the current active workspace to this sequencer.
```

<a id="sym-144034"></a>

## FConcertClientSequencerManager::CanSendSequencerEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 190 · prototype

```
bool FConcertClientSequencerManager::CanSendSequencerEvent(const FString & ObjectPath) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144011)

Комментарий исходника

```
Returns true if we can send the provided sequencer event onto the server.
```

<a id="sym-144035"></a>

## FConcertClientSequencerManager::HandleAssetReload

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 196 · prototype

```
void FConcertClientSequencerManager::HandleAssetReload(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143992)

Комментарий исходника

```
Delegate function called when we have entered into a reload state. We need to know when we are in a asset reload
so that we can properly reload the sequence player.
```

<a id="sym-144036"></a>

## FConcertClientSequencerManager::OnSequencerClosed

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 203 · prototype

```
void FConcertClientSequencerManager::OnSequencerClosed(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0144.md#sym-143987)

Комментарий исходника

```
Called when a sequencer closes.

@param InSequencer The sequencer that closed.
```

<a id="sym-144037"></a>

## FConcertClientSequencerManager::OnTransportEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 211 · prototype

```
void FConcertClientSequencerManager::OnTransportEvent(const FConcertSessionContext &,const FConcertSequencerStateEvent & InEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-144000)

Комментарий исходника

```
Called on receipt of an external transport event from another client

@param InEventContext              The context for the current client session
@param InEvent                     The sequencer transport event received from the client
```

<a id="sym-144038"></a>

## FConcertClientSequencerManager::OnCloseEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 219 · prototype

```
void FConcertClientSequencerManager::OnCloseEvent(const FConcertSessionContext &,const FConcertSequencerCloseEvent & InEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143990)

Комментарий исходника

```
Called on receipt of an external close event from the server

@param InEventContext              The context for the current client session
@param InEvent                     The sequencer close event received from the server
```

<a id="sym-144039"></a>

## FConcertClientSequencerManager::OnOpenEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 227 · prototype

```
void FConcertClientSequencerManager::OnOpenEvent(const FConcertSessionContext &,const FConcertSequencerOpenEvent & InEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143991)

Комментарий исходника

```
Called on receipt of an external open event from the server

@param InEventContext              The context for the current client session
@param InEvent                     The sequencer open event received from the server
```

<a id="sym-144040"></a>

## FConcertClientSequencerManager::OnStateSyncEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 235 · prototype

```
void FConcertClientSequencerManager::OnStateSyncEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerStateSyncEvent & InEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143988)

Комментарий исходника

```
Called on receipt of an external state sync event from the server

@param InEventContext              The context for the current client session
@param InEvent                     The sequencer state sync event received from the server
```

<a id="sym-144041"></a>

## FConcertClientSequencerManager::OnTimeAdjustmentEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 242 · prototype

```
void FConcertClientSequencerManager::OnTimeAdjustmentEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerTimeAdjustmentEvent & InEvent)
```

[Разбор связанной реализации](symbols-0145.md#sym-144001)

Комментарий исходника

```
Called on receipt of an external time adjustment event from the server
@param InEventContext             The context for the current session.
@param InEvent                    The sequencer time adjustment event.
```

<a id="sym-144042"></a>

## FConcertClientSequencerManager::OnSequencerTimeChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 249 · prototype

```
void FConcertClientSequencerManager::OnSequencerTimeChanged(TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0144.md#sym-143989)

Комментарий исходника

```
Called when the global time has been changed for the specified Sequencer

@param InSequencer                 The sequencer that has just updated its time
```

<a id="sym-144043"></a>

## FConcertClientSequencerManager::OnSequencerCreated

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 256 · prototype

```
void FConcertClientSequencerManager::OnSequencerCreated(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0144.md#sym-143959)

Комментарий исходника

```
Handle the creation of a newly opened sequencer instance

@param InSequencer                 The sequencer that has just been created. Should not hold persistent shared references.
```

<a id="sym-144044"></a>

## FConcertClientSequencerManager::OnWorkspaceEndFrameCompleted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 265 · prototype

```
void FConcertClientSequencerManager::OnWorkspaceEndFrameCompleted()
```

[Разбор связанной реализации](symbols-0145.md#sym-144012)

Комментарий исходника

```
Handle the end of frame callback to apply pending sequencer events.

Note that this is called through a delegate on the workspace instead of
being called directly by a core engine delegate. This is to ensure that
all workspace operations have completed first.
```

<a id="sym-144045"></a>

## FConcertClientSequencerManager::ApplyOpenEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 272 · prototype

```
void FConcertClientSequencerManager::ApplyOpenEvent(const FConcertSequencerOpenEvent & InOpenEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143995)

Комментарий исходника

```
Apply a Sequencer open event

@param SequenceObjectPath	The sequence to open
```

<a id="sym-144046"></a>

## FConcertClientSequencerManager::CreateNewSequencePlayerIfNotExists

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 279 · prototype

```
void FConcertClientSequencerManager::CreateNewSequencePlayerIfNotExists(const FString & SequenceObjectPath)
```

[Разбор связанной реализации](symbols-0144.md#sym-143997)

Комментарий исходника

```
Create a new sequence player to be used in -game instances.

@param SequenceObjectPath	The object path for the Level Sequence object we are creating.
```

<a id="sym-144047"></a>

## FConcertClientSequencerManager::ApplyTransportEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 286 · prototype

```
void FConcertClientSequencerManager::ApplyTransportEvent(const FConcertSequencerState & PendingState)
```

[Разбор связанной реализации](symbols-0145.md#sym-144008)

Комментарий исходника

```
Apply a Sequencer event

@param PendingState	The pending state to apply
```

<a id="sym-144048"></a>

## FConcertClientSequencerManager::ApplyEventToSequencers

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 293 · prototype

```
void FConcertClientSequencerManager::ApplyEventToSequencers(const FConcertSequencerState & PendingState)
```

[Разбор связанной реализации](symbols-0145.md#sym-144009)

Комментарий исходника

```
Apply a Sequencer event to opened Sequencers

@param PendingState	The pending state to apply
```

<a id="sym-144049"></a>

## FConcertClientSequencerManager::ApplyEventToPlayers

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 300 · prototype

```
void FConcertClientSequencerManager::ApplyEventToPlayers(const FConcertSequencerState & PendingState)
```

[Разбор связанной реализации](symbols-0145.md#sym-144010)

Комментарий исходника

```
Apply a Sequencer event to SequencePlayers

@param PendingState	The pending state to apply
```

<a id="sym-144050"></a>

## FConcertClientSequencerManager::ApplyCloseEventToPlayers

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 309 · prototype

```
void FConcertClientSequencerManager::ApplyCloseEventToPlayers(const FConcertSequencerCloseEvent & CloseEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143993)

Комментарий исходника

```
Apply a Sequencer close event to open players.

This is a helper function called by ApplyCloseEvent().

@param CloseEvent  The close event state
```

<a id="sym-144051"></a>

## FConcertClientSequencerManager::ApplyCloseEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 316 · prototype

```
void FConcertClientSequencerManager::ApplyCloseEvent(const FConcertSequencerCloseEvent & CloseEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143994)

Комментарий исходника

```
Apply a Sequencer close event to open Sequencers and players.

@param CloseEvent  The close event state
```

<a id="sym-144052"></a>

## FConcertClientSequencerManager::ApplyTimeAdjustmentEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 323 · prototype

```
void FConcertClientSequencerManager::ApplyTimeAdjustmentEvent(const FConcertSequencerTimeAdjustmentEvent & TimeAdjustmentEvent)
```

[Разбор связанной реализации](symbols-0145.md#sym-144002)

Комментарий исходника

```
Apply a sequencer time adjustment event.

@param TimeAdjustmentEvent  The time adjustment event state
```

<a id="sym-144053"></a>

## FConcertClientSequencerManager::ApplyTimeAdjustmentToPlayers

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 330 · prototype

```
void FConcertClientSequencerManager::ApplyTimeAdjustmentToPlayers(const FConcertSequencerTimeAdjustmentEvent & TimeAdjustmentEvent)
```

[Разбор связанной реализации](symbols-0145.md#sym-144005)

Комментарий исходника

```
Apply a sequencer time adjustment to players.

@param TimeAdjustmentEvent  The time adjustment event state
```

<a id="sym-144054"></a>

## FConcertClientSequencerManager::ApplyTimeAdjustmentToSequencers

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 337 · prototype

```
void FConcertClientSequencerManager::ApplyTimeAdjustmentToSequencers(const FConcertSequencerTimeAdjustmentEvent & TimeAdjustmentEvent)
```

[Разбор связанной реализации](symbols-0145.md#sym-144004)

Комментарий исходника

```
Apply a sequencer time adjustment to sequencers.

@param TimeAdjustmentEvent  The time adjustment event state
```

<a id="sym-144055"></a>

## FConcertClientSequencerManager::GatherRootSequencersByState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 345 · prototype

```
TArray<FOpenSequencerData *,TInlineAllocator<1>> FConcertClientSequencerManager::GatherRootSequencersByState(const FString & InSequenceObjectPath)
```

Комментарий исходника

```
Gather all the currently open sequencer UIs that have the specified path as their root sequence

@param InSequenceObjectPath        The full path to the root asset to gather sequences for
@return An array containing all the entries that apply to the supplied sequence path
```

<a id="sym-144056"></a>

## FConcertClientSequencerManager::GetLatencyCompensationMs

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 350 · prototype

```
float FConcertClientSequencerManager::GetLatencyCompensationMs() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143963)

Комментарий исходника

```
Get the amount of latency compensation to apply to time-synchronization sensitive interactions
```

<a id="sym-144057"></a>

## FConcertClientSequencerManager::AddReferencedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 353 · prototype

```
void FConcertClientSequencerManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0145.md#sym-144013)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-144058"></a>

## FConcertClientSequencerManager::GetReferencerName

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 354 · function

```
FString FConcertClientSequencerManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FConcertClientSequencerManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает TEXT("FConcertClientSequencerManager")
```

<a id="sym-144059"></a>

## FConcertClientSequencerManager::ShouldObjectBeTransacted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 366 · prototype

```
ETransactionFilterResult FConcertClientSequencerManager::ShouldObjectBeTransacted(const FConcertTransactionFilterArgs & FilterArgs)
```

[Разбор связанной реализации](symbols-0144.md#sym-143964)

Комментарий исходника

```
Delegate to provide a hint to the transaction bridge that the given object should be transacted.  We special case LevelSequences
and allow any transaction that has a level sequence as an outermost object to be included because there are many object types
in level sequence transactions that do not share UMovieSceneSignedObject as a base class, which is used by the default transaction
filters.
```

<a id="sym-144060"></a>

## FConcertClientSequencerManager::DestroyPlayer

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 369 · prototype

```
void FConcertClientSequencerManager::DestroyPlayer(ALevelSequenceActor * LevelSequenceActor)
```

[Разбор связанной реализации](symbols-0144.md#sym-143999)

Комментарий исходника

```
Destroy the given sequence player with corresponding actor.
```

<a id="sym-144061"></a>

## FConcertClientSequencerManager::CanClose

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientSequencerManager.h, строка 372 · prototype

```
bool FConcertClientSequencerManager::CanClose(const FConcertSequencerCloseEvent & InEvent) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143998)

Комментарий исходника

```
Indicates if this sequence player can be closed.
```

<a id="sym-144062"></a>

## LLM_DEFINE_TAG

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 39 · prototype

```
LLM_DEFINE_TAG(Concert_ConcertClientTransactionBridge)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-144063"></a>

## ConcertClientTransactionBridgeUtil::ReportCurrentTransactionState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 53 · function

```
void ConcertClientTransactionBridgeUtil::ReportCurrentTransactionState()
```

AST · строки 53–58

```
55 Вызывает UE_LOGF(LogConcert, Display, "Undo/Redo GIsTransacting is %ls.", GIsTransacting ? TEXT("true") : TEXT("false"))
56 Вызывает UE_LOGF(LogConcert, Display, "GEditor->CanTransact() is %ls.", GEditor && GEditor->CanTransact() ? TEXT("true") : TEXT("false"))
57 Вызывает UE_LOGF(LogConcert, Display, "GEditor->IsTransactionActive() is %ls.", GEditor && GEditor->IsTransactionActive() ? TEXT("true") : TEXT("false"))
```

<a id="sym-144064"></a>

## ConcertClientTransactionBridgeUtil::ResetTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 60 · function

```
void ConcertClientTransactionBridgeUtil::ResetTransaction()
```

AST · строки 60–66

```
62 Если (GEditor)
64   Вызывает GEditor->ResetTransaction(LOCTEXT("ConcertDebugCvarReset", "Reset by console variable command."))
```

<a id="sym-144065"></a>

## ConcertClientTransactionBridgeUtil::LoadClassHelper

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 78 · function

```
UClass * ConcertClientTransactionBridgeUtil::LoadClassHelper(const FSoftClassPath & ClassPath)
```

AST · строки 78–90

```
80 Объявляет — static TMap<FSoftClassPath, TWeakObjectPtr<UClass>> ClassCache;
81 Если (TWeakObjectPtr<UClass>* ExistingClass = ClassCache.Find(ClassPath))
83   Если (ExistingClass->IsStale())
85     Записывает в *ExistingClass значение ClassPath.TryLoadClass<UObject>()
87   Возвращает ExistingClass->Get()
89 Возвращает ClassCache.Add(ClassPath, ClassPath.TryLoadClass<UObject>()).Get()
```

<a id="sym-144066"></a>

## ConcertClientTransactionBridgeUtil::RunTransactionFilters

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 92 · function

```
bool ConcertClientTransactionBridgeUtil::RunTransactionFilters(const TArray<FTransactionClassFilter> & InFilters,UObject * InObject)
```

AST · строки 92–113

```
94 Объявляет — bool bMatchFilter = false;
95 Перебор — for (const FTransactionClassFilter& TransactionFilter : InFilters)
97   Объявляет — UClass* TransactionOuterClass = LoadClassHelper(TransactionFilter.ObjectOuterClass);
98   Если (!TransactionOuterClass || InObject->IsInA(TransactionOuterClass))
100     Перебор — for (const FSoftClassPath& ObjectClass : TransactionFilter.ObjectClasses)
102       Объявляет — UClass* TransactionClass = LoadClassHelper(ObjectClass);
103       Если (TransactionClass && InObject->IsA(TransactionClass))
105         Записывает в bMatchFilter значение true
106         Выходит из ближайшего цикла или switch — break;
112 Возвращает bMatchFilter
```

<a id="sym-144067"></a>

## ConcertClientTransactionBridgeUtil::AcquireTypedElementHandle

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 117 · function

```
FTypedElementHandle ConcertClientTransactionBridgeUtil::AcquireTypedElementHandle(const TUObjectType * InObject)
```

AST · строки 117–131

```
119 Если (std::is_same<AActor,TUObjectType>::value)
121   Возвращает UEngineElementsLibrary::AcquireEditorActorElementHandle(InObject, /*bAllowCreate*/false)
123 Иначе
123   Если (std::is_same<UActorComponent,TUObjectType>::value)
125     Возвращает UEngineElementsLibrary::AcquireEditorComponentElementHandle(InObject, /*bAllowCreate*/false)
127   Иначе
129     Возвращает {}
```

<a id="sym-144068"></a>

## ConcertClientTransactionBridgeUtil::DeselectElements

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 134 · function

```
void ConcertClientTransactionBridgeUtil::DeselectElements(UTypedElementSelectionSet * InSelectionSet,const TUObjectArrayType & InUObjectArray,const FTypedElementSelectionOptions & SelectionOptions)
```

AST · строки 134–151

```
136 Операция — using ElementType = typename TUObjectArrayType::ElementType;
137 Операция — static_assert(std::is_same<AActor*,ElementType>::value || std::is_same<UActorComponent*,ElementType>::value);
138 Если (InUObjectArray.Num() == 0)
140   Завершает вызов без значения
142 Объявляет — TArray<FTypedElementHandle> HandlesToRemoveFromSelection;
143 Перебор — for (ElementType Object: InUObjectArray)
145   Если (FTypedElementHandle Handle = AcquireTypedElementHandle(Object))
147     Вызывает HandlesToRemoveFromSelection.Add(Handle)
150 Вызывает InSelectionSet->DeselectElements(HandlesToRemoveFromSelection, SelectionOptions)
```

<a id="sym-144069"></a>

## ConcertClientTransactionBridgeUtil::DeselectActorsAndActorComponents

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 154 · function

```
void ConcertClientTransactionBridgeUtil::DeselectActorsAndActorComponents(const TArray<AActor * > & DeletedActors,const TArray<UActorComponent * > & DeletedActorComponents)
```

AST · строки 154–171

```
156 Ветка препроцессора — #if WITH_EDITOR
157   Если (!GEditor)
159     Завершает вызов без значения
162   Объявляет — const FTypedElementSelectionOptions SelectionOptions = FTypedElementSelectionOptions() .SetAllowHidden(true) .SetAllowGroups(false) .SetWarnIfLocked(false) .SetChildElementInclusionMethod(ETypedElementChildInclusionMethod::Recursive);
168   Вызывает DeselectElements(GEditor->GetSelectedActors()->GetElementSelectionSet(), DeletedActors, SelectionOptions)
169   Вызывает DeselectElements(GEditor->GetSelectedComponents()->GetElementSelectionSet(), DeletedActorComponents, SelectionOptions)
```

<a id="sym-144070"></a>

## ConcertClientTransactionBridgeUtil::ApplyCustomFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 173 · function

```
ETransactionFilterResult ConcertClientTransactionBridgeUtil::ApplyCustomFilter(const TMap<FName,FOnFilterTransactionDelegate> & CustomFilters,UObject * InObject,UPackage * InChangedPackage,const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 173–190

```
175 Вызывает ensure(InObject && InChangedPackage)
176 Объявляет — const FConcertTransactionFilterArgs FilterArgs(InObject, InChangedPackage, InTransactionEvent);
178 Перебор — for (const auto& Item : CustomFilters)
180   Если (Item.Value.IsBound())
182     Объявляет — ETransactionFilterResult Result = Item.Value.Execute(FilterArgs);
183     Если (Result != ETransactionFilterResult::UseDefault)
185       Возвращает Result
189 Возвращает ETransactionFilterResult::UseDefault
```

<a id="sym-144071"></a>

## ConcertClientTransactionBridgeUtil::ApplyTransactionFilters

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 192 · function

```
ETransactionFilterResult ConcertClientTransactionBridgeUtil::ApplyTransactionFilters(const TMap<FName,FOnFilterTransactionDelegate> & CustomFilters,UObject * InObject,UPackage * InChangedPackage,const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 192–263

```
195 Объявляет — auto IsObjectPersistent = [](const UObject* Obj) { for (; Obj; Obj = Obj->GetOuter()) { if (Obj->HasAnyFlags(RF_Transient)) { return false; } } return true; };
207 Объявляет — auto WasObjectPersistent = [&IsObjectPersistent](const EObjectFlags OriginalFlags, const FName OriginalOuterPathName) { if (!EnumHasAnyFlags(OriginalFlags, RF_Transient)) { if (UObject* OriginalOuter = FSoftObjectPath(FNameBuilder(OriginalOuterPathName).ToView()).ResolveObject(); OriginalOuter && IsObjectPersistent(OriginalOuter)) { return true; } } return false; };
220 Объявляет — const ETransactionFilterResult FilterResult = ConcertClientTransactionBridgeUtil::ApplyCustomFilter(CustomFilters, InObject, InChangedPackage, InTransactionEvent);
221 Если (FilterResult != ETransactionFilterResult::UseDefault)
223   Возвращает FilterResult
227 Если (!InChangedPackage || InChangedPackage->HasAnyPackageFlags(PKG_CompiledIn))
229   Возвращает ETransactionFilterResult::ExcludeObject
233 Если ((InChangedPackage == GetTransientPackage() || !IsObjectPersistent(InObject)) && !WasObjectPersistent(InTransactionEvent.GetOriginalObjectFlags(), InTransactionEvent.GetOriginalObjectOuterPathName()))
235   Возвращает ETransactionFilterResult::ExcludeObject
239 Если (!FPackageName::IsValidLongPackageName(InChangedPackage->GetName()))
241   Возвращает ETransactionFilterResult::ExcludeObject
244 Объявляет — const UConcertSyncConfig* SyncConfig = GetDefault<UConcertSyncConfig>();
247 Если (SyncConfig->ExcludeTransactionClassFilters.Num() > 0 && RunTransactionFilters(SyncConfig->ExcludeTransactionClassFilters, InObject))
249   Возвращает ETransactionFilterResult::ExcludeTransaction
254 Если (SyncConfig->IncludeObjectClassFilters.Num() == 0 || (CVarIgnoreTransactionIncludeFilter.GetValueOnAnyThread() > 0) || RunTransactionFilters(SyncConfig->IncludeObjectClassFilters, InObject))
258   Возвращает ETransactionFilterResult::IncludeObject
262 Возвращает ETransactionFilterResult::ExcludeObject
```

<a id="sym-144072"></a>

## ConcertClientTransactionBridgeUtil::ApplyTransactionFilters::__anon424b9acf0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 196 · function

```
ConcertClientTransactionBridgeUtil::ApplyTransactionFilters::__anon424b9acf0102(const UObject* Obj)
```

Лямбда AST · строки 196–205

```
195 Захват лямбды — []
197 Цикл — for (; Obj; Obj = Obj->GetOuter())
199   Если (Obj->HasAnyFlags(RF_Transient))
201     Возвращает false
204 Возвращает true
```

<a id="sym-144073"></a>

## ConcertClientTransactionBridgeUtil::ApplyTransactionFilters::__anon424b9acf0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 208 · function

```
ConcertClientTransactionBridgeUtil::ApplyTransactionFilters::__anon424b9acf0202(const EObjectFlags OriginalFlags, const FName OriginalOuterPathName)
```

Лямбда AST · строки 208–218

```
207 Захват лямбды — [&IsObjectPersistent]
209 Если (!EnumHasAnyFlags(OriginalFlags, RF_Transient))
211   Если (UObject* OriginalOuter = FSoftObjectPath(FNameBuilder(OriginalOuterPathName).ToView()).ResolveObject(); OriginalOuter && IsObjectPersistent(OriginalOuter))
214     Возвращает true
217 Возвращает false
```

<a id="sym-144074"></a>

## ConcertClientTransactionBridgeUtil::FEditorTransactionNotification::FEditorTransactionNotification

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 269 · function

```
ConcertClientTransactionBridgeUtil::FEditorTransactionNotification::FEditorTransactionNotification(FTransactionContext && InTransactionContext)
```

AST · строки 269–277

```
270 Инициализирует — : TransactionContext(MoveTemp(InTransactionContext)) , TransBuffer(GUnrealEd ? Cast<UTransBuffer>(GUnrealEd->Trans) : nullptr) , bOrigSquelchTransactionNotification(GEditor && GEditor->bSquelchTransactionNotification) , bOrigNotifyUndoRedoSelectionChange(GEditor && GEditor->bNotifyUndoRedoSelectionChange) , bOrigIgnoreSelectionChange(GEditor && GEditor->bIgnoreSelectionChange) , bOrigSuspendBroadcastPostUndoRedo(GEditor && GEditor->bSuspendBroadcastPostUndoRedo)
276 Пустое тело функции.
```

<a id="sym-144075"></a>

## ConcertClientTransactionBridgeUtil::FEditorTransactionNotification::IsTransactedObjectInSelection

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 279 · function

```
bool ConcertClientTransactionBridgeUtil::FEditorTransactionNotification::IsTransactedObjectInSelection() const
```

AST · строки 279–296

```
281 Если (!TransBuffer || !GEditor)
283   Возвращает false
286 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
287 Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
289   Объявляет — UObject* SelectionObject = *Iter;
290   Если (SelectionObject == TransactionContext.PrimaryObject)
292     Возвращает true
295 Возвращает false
```

<a id="sym-144076"></a>

## ConcertClientTransactionBridgeUtil::FEditorTransactionNotification::PreUndo

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 298 · function

```
void ConcertClientTransactionBridgeUtil::FEditorTransactionNotification::PreUndo()
```

AST · строки 298–315

```
300 Если (GEditor)
302   Записывает в GEditor->bSquelchTransactionNotification значение true
303   Записывает в GEditor->bNotifyUndoRedoSelectionChange значение true
304   Если (TransBuffer)
306     Если (CVarAlwaysSuspendBroadcastUndoRedo.GetValueOnAnyThread() > 0 || (ConcertSyncClientUtil::IsUserEditing() && !IsTransactedObjectInSelection()))
308       Записывает в GEditor->bIgnoreSelectionChange значение true
309       Записывает в GEditor->bSuspendBroadcastPostUndoRedo значение true
312     Вызывает TransBuffer->OnBeforeRedoUndo().Broadcast(TransactionContext)
```

<a id="sym-144077"></a>

## ConcertClientTransactionBridgeUtil::FEditorTransactionNotification::PostUndo

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 317 · function

```
void ConcertClientTransactionBridgeUtil::FEditorTransactionNotification::PostUndo()
```

AST · строки 317–330

```
319 Если (GEditor)
321   Если (TransBuffer)
323     Вызывает TransBuffer->OnRedo().Broadcast(TransactionContext, true)
325   Записывает в GEditor->bSquelchTransactionNotification значение bOrigSquelchTransactionNotification
326   Записывает в GEditor->bNotifyUndoRedoSelectionChange значение bOrigNotifyUndoRedoSelectionChange
327   Записывает в GEditor->bIgnoreSelectionChange значение bOrigIgnoreSelectionChange
328   Записывает в GEditor->bSuspendBroadcastPostUndoRedo значение bOrigSuspendBroadcastPostUndoRedo
```

<a id="sym-144078"></a>

## ConcertClientTransactionBridgeUtil::FEditorTransactionNotification::HandleObjectTransacted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 332 · function

```
void ConcertClientTransactionBridgeUtil::FEditorTransactionNotification::HandleObjectTransacted(UObject * InTransactionObject,const FConcertExportedObject & InObjectUpdate,const TSharedPtr<ITransactionObjectAnnotation> & InTransactionAnnotation)
```

AST · строки 332–353

```
334 Если (GUnrealEd)
336   Объявляет — FTransactionObjectEvent TransactionObjectEvent;
338   Объявляет — FTransactionObjectDeltaChange DeltaChange;
339   Записывает в DeltaChange.bHasNameChange значение !InObjectUpdate.ObjectData.NewName.IsNone()
340   Записывает в DeltaChange.bHasOuterChange значение !InObjectUpdate.ObjectData.NewOuterPathName.IsNone()
341   Записывает в DeltaChange.bHasExternalPackageChange значение !InObjectUpdate.ObjectData.NewExternalPackageName.IsNone()
342   Записывает в DeltaChange.bHasPendingKillChange значение InObjectUpdate.ObjectData.bIsPendingKill != !IsValid(InTransactionObject)
343   Записывает в DeltaChange.bHasNonPropertyChanges значение InObjectUpdate.ObjectData.SerializedData.Num() > 0
344   Перебор — for (const FConcertSerializedPropertyData& PropertyData : InObjectUpdate.PropertyDatas)
346     Вызывает DeltaChange.ChangedProperties.Add(PropertyData.PropertyName)
348   Записывает в TransactionObjectEvent значение FTransactionObjectEvent(TransactionContext.TransactionId, TransactionContext.OperationId, ETransactionObjectEventType::UndoRedo, ETransactionObjectChangeCreatedBy::TransactionRecord, FTransactionObjectChange{ InObjectUpdate.ObjectId.ToTransactionObjectId(), (EObjectFlags)InObjectUpdate.ObjectId.ObjectPersistentFlags, MoveTemp(DeltaChange) }, InTransactionAnnotation)
351   Вызывает GUnrealEd->HandleObjectTransacted(InTransactionObject, TransactionObjectEvent)
```

<a id="sym-144079"></a>

## ConcertClientTransactionBridgeUtil::ProcessTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 365 · function

```
void ConcertClientTransactionBridgeUtil::ProcessTransactionEvent(const FConcertTransactionEventBase & InEvent,const FConcertSessionVersionInfo * InVersionInfo,const TArray<FName> & InPackagesToProcess,const FConcertLocalIdentifierTable * InLocalIdentifierTablePtr,const bool bIsSnapshot,const FConcertSyncWorldRemapper & WorldRemapper,const bool bIncludeEditorOnlyProperties,IConcertClientTransactionBridge::FRemoteTransactionResult * ResultInfo)
```

AST · строки 365–782

```
378 Ветка препроцессора — #if WITH_EDITOR
379   Объявляет — const bool bIsWorldPartitionWorldInGame = !GIsEditor && ConcertSyncClientUtil::IsWorldPartitionWorld();
382 Объявляет — TArray<const FConcertExportedObject*, TInlineAllocator<32>> SortedExportedObjects;
384 Вызывает SortedExportedObjects.Reserve(InEvent.ExportedObjects.Num())
385 Перебор — for (const FConcertExportedObject& ExportedObject : InEvent.ExportedObjects)
387   Ветка препроцессора — #if WITH_EDITOR
394     Если (ExportedObject.bHasLevelInstanceObject && (GIsEditor || bIsWorldPartitionWorldInGame))
396       Переходит к следующей итерации — continue;
399   Вызывает SortedExportedObjects.Add(&ExportedObject)
402 Вызывает SortedExportedObjects.StableSort([](const FConcertExportedObject& One, const FConcertExportedObject& Two) -> bool { return One.ObjectPathDepth < Two.ObjectPathDepth; })
411 Объявляет — bool bObjectsDeleted = false;
412 Ветка препроцессора — #if WITH_EDITOR
413   Объявляет — TArray<AActor*> ResurrectedActors;
415 Объявляет — TArray<ConcertSyncClientUtil::FGetObjectResult, TInlineAllocator<32>> TransactionObjects;
417 Объявляет — TSet<const UObject*> NewlyCreatedObjects;
418 Объявляет — TSortedMap<const UConcertClientObjectFactory*, TArray<UObject*>> ObjectsPendingInitialization;
421 Вызывает TransactionObjects.AddDefaulted(SortedExportedObjects.Num())
422 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < SortedExportedObjects.Num(); ++ObjectIndex)
424   Объявляет — ConcertSyncClientUtil::FGetObjectResult& TransactionObjectRef = TransactionObjects[ObjectIndex];
425   Объявляет — const FConcertExportedObject& ObjectUpdate = *SortedExportedObjects[ObjectIndex];
428   Если (InPackagesToProcess.Num() > 0)
431     Объявляет — FName ObjectPackageName = ObjectUpdate.ObjectData.NewPackageName.IsNone() ? ObjectUpdate.ObjectId.ObjectPackageName : ObjectUpdate.ObjectData.NewPackageName;
432     Если (!InPackagesToProcess.Contains(ObjectPackageName))
434       Переходит к следующей итерации — continue;
439   Записывает в TransactionObjectRef значение ConcertSyncClientUtil::GetObject(ObjectUpdate.ObjectId, ObjectUpdate.ObjectData.NewName, ObjectUpdate.ObjectData.NewOuterPathName, ObjectUpdate.ObjectData.NewExternalPackageName, ObjectUpdate.ObjectData.SourceObject, ObjectUpdate.ObjectData.bAllowCreate)
440   Обновляет bObjectsDeleted операцией |= с (ObjectUpdate.ObjectData.bIsPendingKill || TransactionObjectRef.NeedsGC())
442   Если (TransactionObjectRef.Obj)
444     Если (TransactionObjectRef.NewlyCreated())
447       Если (TransactionObjectRef.Factory)
449         Вызывает ObjectsPendingInitialization.FindOrAdd(TransactionObjectRef.Factory).Add(TransactionObjectRef.Obj)
453       Если (UActorComponent* Component = Cast<UActorComponent>(TransactionObjectRef.Obj))
455         Объявляет — static const FName NAME_CreationMethod = "CreationMethod";
456         Объявляет — const FConcertSerializedPropertyData* CreationMethodPropertyData = ObjectUpdate.PropertyDatas.FindByPredicate([](const FConcertSerializedPropertyData& PropertyData) { return PropertyData.PropertyName == NAME_CreationMethod; });
457         Если (CreationMethodPropertyData && !CreationMethodPropertyData->SerializedData.IsEmpty())
459           Если (FProperty* CreationMethodProperty = FindFProperty<FProperty>(TransactionObjectRef.Obj->GetClass(), CreationMethodPropertyData->PropertyName))
461             Объявляет — FConcertSyncObjectReader ObjectReader(InLocalIdentifierTablePtr, WorldRemapper, InVersionInfo, TransactionObjectRef.Obj, CreationMethodPropertyData->SerializedData);
462             Вызывает ObjectReader.SerializeProperty(CreationMethodProperty, TransactionObjectRef.Obj)
468       Вызывает NewlyCreatedObjects.Add(TransactionObjectRef.Obj)
469       Вызывает ForEachObjectWithOuter(TransactionObjectRef.Obj, [&NewlyCreatedObjects](UObject* InnerObj) { NewlyCreatedObjects.Add(InnerObj); })
476     Объявляет — const bool bWasPendingKill = !IsValid(TransactionObjectRef.Obj);
477     Вызывает ConcertSyncClientUtil::UpdatePendingKillState(TransactionObjectRef.Obj, ObjectUpdate.ObjectData.bIsPendingKill)
479     Если (ObjectUpdate.ObjectData.bResetExisting && !NewlyCreatedObjects.Contains(TransactionObjectRef.Obj))
481       Вызывает ConcertSyncUtil::ResetObjectPropertiesToArchetypeValues(TransactionObjectRef.Obj, bIncludeEditorOnlyProperties)
484     Ветка препроцессора — #if WITH_EDITOR
487       Объявляет — const bool bWasResurrected = !TransactionObjectRef.NewlyCreated() && !ObjectUpdate.ObjectData.bIsPendingKill && bWasPendingKill;
488       Если (bWasResurrected)
492         Если (AActor* Actor = Cast<AActor>(TransactionObjectRef.Obj))
494           Вызывает ResurrectedActors.Add(Actor)
496           Объявляет — TSet<const UObject*> ExistingSubObjects;
497           Вызывает ForEachObjectWithOuter(Actor, [&ExistingSubObjects](UObject* InnerObj) { ExistingSubObjects.Add(InnerObj); })
502           Вызывает Actor->RerunConstructionScripts()
505           Вызывает ForEachObjectWithOuter(Actor, [&NewlyCreatedObjects, &ExistingSubObjects](UObject* InnerObj) { if (!ExistingSubObjects.Contains(InnerObj)) { NewlyCreatedObjects.Add(InnerObj); } })
519 Если (ResultInfo)
521   Цикл — for (int32 ObjectIndex = 0; ObjectIndex < SortedExportedObjects.Num(); ++ObjectIndex)
523     Объявляет — ConcertSyncClientUtil::FGetObjectResult& TransactionObjectRef = TransactionObjects[ObjectIndex];
524     Объявляет — const FConcertExportedObject& ObjectUpdate = *SortedExportedObjects[ObjectIndex];
526     Если (TransactionObjectRef.Obj)
528       Объявляет — IConcertClientTransactionBridge::FRemoteTransactionObjectResult& ObjectResultInfo = ResultInfo->Objects.AddDefaulted_GetRef();
529       Записывает в ObjectResultInfo.ObjectPath значение TransactionObjectRef.Obj
530       Записывает в ObjectResultInfo.ObjectIndex значение &ObjectUpdate - InEvent.ExportedObjects.GetData()
531       Записывает в ObjectResultInfo.bNewlyCreated значение NewlyCreatedObjects.Contains(TransactionObjectRef.Obj)
537 Если (ObjectsPendingInitialization.Num() > 0)
540   Объявляет — TArray<const UConcertClientObjectFactory*, TInlineAllocator<4>> SortedFactories;
541   Вызывает ObjectsPendingInitialization.GetKeys(SortedFactories)
542   Вызывает Algo::Sort(SortedFactories, [](const UConcertClientObjectFactory* ThisFactory, const UConcertClientObjectFactory* OtherFactory) { return ThisFactory->ShouldInitializeObjectsBefore(OtherFactory); })
548   Перебор — for (const UConcertClientObjectFactory* Factory : SortedFactories)
550     Объявляет — const TArray<UObject*>& Objects = ObjectsPendingInitialization.FindChecked(Factory);
551     Вызывает Factory->InitializeObjects(Objects)
556 Ветка препроцессора — #if WITH_EDITOR
557   Объявляет — UObject* PrimaryObject = InEvent.PrimaryObjectId.ObjectName.IsNone() ? nullptr : ConcertSyncClientUtil::GetObject(InEvent.PrimaryObjectId, FName(), FName(), FName(), FSoftObjectPath(), /*bAllowCreate*/false).Obj;
558   Объявляет — FEditorTransactionNotification EditorTransactionNotification(FTransactionContext(InEvent.TransactionId, InEvent.OperationId, LOCTEXT("ConcertTransactionEvent", "Concert Transaction Event"), TEXT("Concert Transaction Event"), PrimaryObject));
559   Если (!bIsSnapshot)
561     Вызывает EditorTransactionNotification.PreUndo()
568 Ветка препроцессора — #if WITH_EDITOR
569   Объявляет — TArray<TSharedPtr<ITransactionObjectAnnotation>, TInlineAllocator<32>> TransactionAnnotations;
570   Вызывает TransactionAnnotations.AddDefaulted(SortedExportedObjects.Num())
571   Цикл — for (int32 ObjectIndex = 0; ObjectIndex < SortedExportedObjects.Num(); ++ObjectIndex)
573     Объявляет — const ConcertSyncClientUtil::FGetObjectResult& TransactionObjectRef = TransactionObjects[ObjectIndex];
574     Объявляет — const FConcertExportedObject& ObjectUpdate = *SortedExportedObjects[ObjectIndex];
576     Объявляет — UObject* TransactionObject = TransactionObjectRef.Obj;
577     Если (!TransactionObject)
579       Переходит к следующей итерации — continue;
583     Объявляет — TSharedPtr<ITransactionObjectAnnotation>& TransactionAnnotation = TransactionAnnotations[ObjectIndex];
584     Если (ObjectUpdate.SerializedAnnotationData.Num() > 0)
586       Объявляет — FConcertSyncObjectReader AnnotationReader(InLocalIdentifierTablePtr, WorldRemapper, InVersionInfo, TransactionObject, ObjectUpdate.SerializedAnnotationData);
587       Записывает в TransactionAnnotation значение TransactionObject->CreateAndRestoreTransactionAnnotation(AnnotationReader)
588       Вызывает UE_CLOGF(!TransactionAnnotation.IsValid(), LogConcert, Warning, "Object '%ls' had transaction annotation data that failed to restore!", *TransactionObject->GetPathName())
592     Если (!bIsSnapshot || TransactionAnnotation)
594       Объявляет — ULevel* Level = Cast<ULevel>(TransactionObject->GetOuter());
595       Объявляет — const bool bLevelIsDirty = Level ? Level->GetPackage()->IsDirty() : false;
599       Объявляет — TGuardValue<bool> IsTransactingGuard(GIsTransacting, true);
600       Вызывает TransactionObject->PreEditUndo()
606       Если (Level && Level->IsUsingExternalObjects() && TransactionObject->IsPackageExternal())
608         Вызывает Level->GetPackage()->SetDirtyFlag(bLevelIsDirty)
614     Перебор — for (const FConcertSerializedPropertyData& PropertyData : ObjectUpdate.PropertyDatas)
616       Объявляет — FProperty* TransactionProp = FindFProperty<FProperty>(TransactionObject->GetClass(), PropertyData.PropertyName);
617       Если (TransactionProp)
619         Если (bIsSnapshot)
621           Объявляет — TGuardValue<bool> IsTransactingGuard(GIsTransacting, true);
623           Объявляет — TGuardValue<bool> ShouldFlushRenderingCommands(GFlushRenderingCommandsOnPreEditChange, GIsEditor);
624           Вызывает TransactionObject->PreEditChange(TransactionProp)
627         Объявляет — FEditPropertyChain PropertyChain;
628         Вызывает PropertyChain.AddHead(TransactionProp)
629         Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.Broadcast(TransactionObject, PropertyChain)
638 Цикл — for (int32 ObjectIndex = SortedExportedObjects.Num() - 1; ObjectIndex >= 0; --ObjectIndex)
640   Объявляет — const ConcertSyncClientUtil::FGetObjectResult& TransactionObjectRef = TransactionObjects[ObjectIndex];
641   Объявляет — const FConcertExportedObject& ObjectUpdate = *SortedExportedObjects[ObjectIndex];
643   Объявляет — UObject* TransactionObject = TransactionObjectRef.Obj;
644   Если (!TransactionObject)
646     Переходит к следующей итерации — continue;
649   Вызывает TransactionObject->Modify()
652   Если (ObjectUpdate.ObjectData.SerializedData.Num() > 0)
654     Объявляет — FConcertSyncObjectReader ObjectReader(InLocalIdentifierTablePtr, WorldRemapper, InVersionInfo, TransactionObject, ObjectUpdate.ObjectData.SerializedData);
655     Вызывает ObjectReader.SerializeObject(TransactionObject)
657   Иначе
659     Перебор — for (const FConcertSerializedPropertyData& PropertyData : ObjectUpdate.PropertyDatas)
661       Объявляет — FProperty* TransactionProp = FindFProperty<FProperty>(TransactionObject->GetClass(), PropertyData.PropertyName);
662       Если (TransactionProp)
664         Объявляет — FConcertSyncObjectReader ObjectReader(InLocalIdentifierTablePtr, WorldRemapper, InVersionInfo, TransactionObject, PropertyData.SerializedData);
665         Вызывает ObjectReader.SerializeProperty(TransactionProp, TransactionObject)
674 Объявляет — TArray<AActor*> DeletedActorsForSelectionUpdate;
675 Объявляет — TArray<UActorComponent*> DeletedActorComponentForSelectionUpdate;
676 Цикл — for (int32 ObjectIndex = SortedExportedObjects.Num() - 1; ObjectIndex >= 0; --ObjectIndex)
678   Объявляет — const ConcertSyncClientUtil::FGetObjectResult& TransactionObjectRef = TransactionObjects[ObjectIndex];
679   Объявляет — const FConcertExportedObject& ObjectUpdate = *SortedExportedObjects[ObjectIndex];
681   Объявляет — UObject* TransactionObject = TransactionObjectRef.Obj;
682   Если (!TransactionObject)
684     Переходит к следующей итерации — continue;
687   Если (ObjectUpdate.ObjectData.bIsPendingKill)
689     Если (AActor* TransactionActor = Cast<AActor>(TransactionObject))
691       Вызывает DeletedActorsForSelectionUpdate.Add(TransactionActor)
693     Иначе
693       Если (UActorComponent* TransactionActorComponent = Cast<UActorComponent>(TransactionObject))
695         Вызывает DeletedActorComponentForSelectionUpdate.Add(TransactionActorComponent)
699   Ветка препроцессора — #if WITH_EDITOR
702     Если (USceneComponent* TransactionSceneComponent = Cast<USceneComponent>(TransactionObject))
704       Вызывает TransactionSceneComponent->UpdateComponentToWorld()
709     Перебор — for (const FConcertSerializedPropertyData& PropertyData : ObjectUpdate.PropertyDatas)
711       Объявляет — FProperty* TransactionProp = FindFProperty<FProperty>(TransactionObject->GetClass(), PropertyData.PropertyName);
712       Если (TransactionProp)
714         Если (bIsSnapshot)
716           Объявляет — TGuardValue<bool> IsTransactingGuard(GIsTransacting, true);
717           Вызывает TransactionObject->PostEditChange()
720         Объявляет — FEditPropertyChain PropertyChain;
721         Вызывает PropertyChain.AddHead(TransactionProp)
722         Объявляет — FPropertyChangedEvent PropertyChangedEvent(TransactionProp, bIsSnapshot ? EPropertyChangeType::Interactive : EPropertyChangeType::Unspecified);
723         Объявляет — FPropertyChangedChainEvent PropertyChangedChainEvent (PropertyChain, PropertyChangedEvent);
724         Вызывает FCoreUObjectDelegates::OnPostObjectPropertyChanged.Broadcast(TransactionObject, PropertyChangedChainEvent)
729     Объявляет — const TSharedPtr<ITransactionObjectAnnotation>& TransactionAnnotation = TransactionAnnotations[ObjectIndex];
730     Если (TransactionAnnotation)
733       Объявляет — TGuardValue<bool> IsTransactingGuard(GIsTransacting, true);
734       Вызывает TransactionObject->PostEditUndo(TransactionAnnotation)
736     Иначе
736       Если (!bIsSnapshot)
738         Объявляет — TGuardValue<bool> IsTransactingGuard(GIsTransacting, true);
739         Вызывает TransactionObject->PostEditUndo()
744     Если (!bIsSnapshot)
746       Вызывает EditorTransactionNotification.HandleObjectTransacted(TransactionObject, ObjectUpdate, TransactionAnnotation)
751 Ветка препроцессора — #if WITH_EDITOR
752   Если (!bIsSnapshot)
754     Вызывает EditorTransactionNotification.PostUndo()
758   Перебор — for (AActor* Actor : ResurrectedActors)
760     Вызывает ConcertSyncClientUtil::AddActorToOwnerLevel(Actor)
764 Вызывает DeselectActorsAndActorComponents(DeletedActorsForSelectionUpdate, DeletedActorComponentForSelectionUpdate)
767 Если (bObjectsDeleted)
769   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS, false)
772 Ветка препроцессора — #if WITH_EDITOR
773   Если (GUnrealEd)
775     Если (bIsSnapshot)
777       Вызывает GUnrealEd->UpdatePivotLocationForSelection()
779     Вызывает GUnrealEd->RedrawLevelEditingViewports()
```

<a id="sym-144080"></a>

## ConcertClientTransactionBridgeUtil::ProcessTransactionEvent::__anon424b9acf0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 403 · function

```
bool ConcertClientTransactionBridgeUtil::ProcessTransactionEvent::__anon424b9acf0302(const FConcertExportedObject& One, const FConcertExportedObject& Two)
```

Лямбда AST · строки 403–405

```
402 Захват лямбды — []
404 Возвращает One.ObjectPathDepth < Two.ObjectPathDepth
```

<a id="sym-144081"></a>

## ConcertClientTransactionBridgeUtil::ProcessTransactionEvent::__anon424b9acf0402

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 456 · function

```
ConcertClientTransactionBridgeUtil::ProcessTransactionEvent::__anon424b9acf0402(const FConcertSerializedPropertyData& PropertyData)
```

Лямбда AST · строки 456–456

```
456 Захват лямбды — []
456 Возвращает PropertyData.PropertyName == NAME_CreationMethod
```

<a id="sym-144082"></a>

## ConcertClientTransactionBridgeUtil::ProcessTransactionEvent::__anon424b9acf0502

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 470 · function

```
ConcertClientTransactionBridgeUtil::ProcessTransactionEvent::__anon424b9acf0502(UObject* InnerObj)
```

Лямбда AST · строки 470–472

```
469 Захват лямбды — [&NewlyCreatedObjects]
471 Вызывает NewlyCreatedObjects.Add(InnerObj)
```

<a id="sym-144083"></a>

## ConcertClientTransactionBridgeUtil::ProcessTransactionEvent::__anon424b9acf0602

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 498 · function

```
ConcertClientTransactionBridgeUtil::ProcessTransactionEvent::__anon424b9acf0602(UObject* InnerObj)
```

Лямбда AST · строки 498–500

```
497 Захват лямбды — [&ExistingSubObjects]
499 Вызывает ExistingSubObjects.Add(InnerObj)
```

<a id="sym-144084"></a>

## ConcertClientTransactionBridgeUtil::ProcessTransactionEvent::__anon424b9acf0702

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 506 · function

```
ConcertClientTransactionBridgeUtil::ProcessTransactionEvent::__anon424b9acf0702(UObject* InnerObj)
```

Лямбда AST · строки 506–511

```
505 Захват лямбды — [&NewlyCreatedObjects, &ExistingSubObjects]
507 Если (!ExistingSubObjects.Contains(InnerObj))
509   Вызывает NewlyCreatedObjects.Add(InnerObj)
```

<a id="sym-144085"></a>

## ConcertClientTransactionBridgeUtil::ProcessTransactionEvent::__anon424b9acf0802

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 544 · function

```
ConcertClientTransactionBridgeUtil::ProcessTransactionEvent::__anon424b9acf0802(const UConcertClientObjectFactory* ThisFactory, const UConcertClientObjectFactory* OtherFactory)
```

Лямбда AST · строки 544–546

```
543 Захват лямбды — []
545 Возвращает ThisFactory->ShouldInitializeObjectsBefore(OtherFactory)
```

<a id="sym-144086"></a>

## IConcertClientTransactionBridge::NewInstance

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 786 · function

```
TUniquePtr<IConcertClientTransactionBridge> IConcertClientTransactionBridge::NewInstance()
```

AST · строки 786–789

```
788 Возвращает MakeUnique<FConcertClientTransactionBridge>()
```

<a id="sym-144087"></a>

## FConcertClientTransactionBridge::FConcertClientTransactionBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 791 · function

```
FConcertClientTransactionBridge::FConcertClientTransactionBridge()
```

AST · строки 791–799

```
792 Инициализирует — : bHasBoundUnderlyingLocalTransactionEvents(false) , bIgnoreLocalTransactions(false) , bIncludeEditorOnlyProperties(true) , bIncludeNonPropertyObjectData(true) , bIncludeAnnotationObjectChanges(GetDefault<UConcertSyncConfig>()->bIncludeAnnotationObjectChanges)
798 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FConcertClientTransactionBridge::OnEndFrame)
```

<a id="sym-144088"></a>

## FConcertClientTransactionBridge::~FConcertClientTransactionBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 801 · function

```
FConcertClientTransactionBridge::~FConcertClientTransactionBridge()
```

AST · строки 801–805

```
803 Вызывает StopBridge()
804 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
```

<a id="sym-144089"></a>

## FConcertClientTransactionBridge::SetIncludeEditorOnlyProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 807 · function

```
void FConcertClientTransactionBridge::SetIncludeEditorOnlyProperties(const bool InIncludeEditorOnlyProperties)
```

Выполняет присваивание bIncludeEditorOnlyProperties из InIncludeEditorOnlyProperties. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 807–810

```
809 Записывает в bIncludeEditorOnlyProperties значение InIncludeEditorOnlyProperties
```

<a id="sym-144090"></a>

## FConcertClientTransactionBridge::SetIncludeNonPropertyObjectData

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 812 · function

```
void FConcertClientTransactionBridge::SetIncludeNonPropertyObjectData(const bool InIncludeNonPropertyObjectData)
```

Выполняет присваивание bIncludeNonPropertyObjectData из InIncludeNonPropertyObjectData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 812–815

```
814 Записывает в bIncludeNonPropertyObjectData значение InIncludeNonPropertyObjectData
```

<a id="sym-144091"></a>

## FConcertClientTransactionBridge::SetIncludeAnnotationObjectChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 817 · function

```
void FConcertClientTransactionBridge::SetIncludeAnnotationObjectChanges(const bool InIncludeAnnotationObjectChanges)
```

Выполняет присваивание bIncludeAnnotationObjectChanges из InIncludeAnnotationObjectChanges. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 817–820

```
819 Записывает в bIncludeAnnotationObjectChanges значение InIncludeAnnotationObjectChanges
```

<a id="sym-144092"></a>

## FConcertClientTransactionBridge::OnLocalTransactionSnapshot

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 822 · function

```
FOnConcertClientLocalTransactionSnapshot & FConcertClientTransactionBridge::OnLocalTransactionSnapshot()
```

Границы Ctags · строки 822–825

```
824 Возвращает OnLocalTransactionSnapshotDelegate
```

<a id="sym-144093"></a>

## FConcertClientTransactionBridge::OnLocalTransactionFinalized

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 827 · function

```
FOnConcertClientLocalTransactionFinalized & FConcertClientTransactionBridge::OnLocalTransactionFinalized()
```

Границы Ctags · строки 827–830

```
829 Возвращает OnLocalTransactionFinalizedDelegate
```

<a id="sym-144094"></a>

## FConcertClientTransactionBridge::CanApplyRemoteTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 832 · function

```
bool FConcertClientTransactionBridge::CanApplyRemoteTransaction() const
```

Возвращает результат ConcertSyncClientUtil::CanPerformBlockingAction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–835

```
834 Возвращает ConcertSyncClientUtil::CanPerformBlockingAction()
```

<a id="sym-144095"></a>

## FConcertClientTransactionBridge::OnApplyTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 837 · function

```
FOnApplyTransaction & FConcertClientTransactionBridge::OnApplyTransaction()
```

Границы Ctags · строки 837–840

```
839 Возвращает OnApplyTransactionDelegate
```

<a id="sym-144096"></a>

## FConcertClientTransactionBridge::OnConflictResolutionForPendingSend

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 842 · function

```
FOnConcertConflictResolutionForPendingSend & FConcertClientTransactionBridge::OnConflictResolutionForPendingSend()
```

Границы Ctags · строки 842–845

```
844 Возвращает OnConflictResolutionForPendingSendDelegate
```

<a id="sym-144097"></a>

## FConcertClientTransactionBridge::ApplyRemoteTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 848 · function

```
void FConcertClientTransactionBridge::ApplyRemoteTransaction(const FConcertTransactionEventBase & InEvent,const FConcertSessionVersionInfo * InVersionInfo,const TArray<FName> & InPackagesToProcess,const FConcertLocalIdentifierTable * InLocalIdentifierTablePtr,const bool bIsSnapshot,FRemoteTransactionResult * ResultInfo)
```

AST · строки 848–851

```
850 Вызывает ConcertClientTransactionBridgeUtil::ProcessTransactionEvent(InEvent, InVersionInfo, InPackagesToProcess, InLocalIdentifierTablePtr, bIsSnapshot, FConcertSyncWorldRemapper(), bIncludeEditorOnlyProperties, ResultInfo)
```

<a id="sym-144098"></a>

## FConcertClientTransactionBridge::ApplyRemoteTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 853 · function

```
void FConcertClientTransactionBridge::ApplyRemoteTransaction(const FConcertTransactionEventBase & InEvent,const FConcertSessionVersionInfo * InVersionInfo,const TArray<FName> & InPackagesToProcess,const FConcertLocalIdentifierTable * InLocalIdentifierTablePtr,const bool bIsSnapshot,const FConcertSyncWorldRemapper & ConcertSyncWorldRemapper,FRemoteTransactionResult * ResultInfo)
```

Передаёт управление ConcertClientTransactionBridgeUtil::ProcessTransactionEvent с аргументами InEvent, InVersionInfo, InPackagesToProcess, InLocalIdentifierTablePtr, bIsSnapshot, ConcertSyncWorldRemapper, bIncludeEditorOnlyProperties, ResultInfo. Сам вызов записан как отдельная инструкция.

AST · строки 853–856

```
855 Вызывает ConcertClientTransactionBridgeUtil::ProcessTransactionEvent(InEvent, InVersionInfo, InPackagesToProcess, InLocalIdentifierTablePtr, bIsSnapshot, ConcertSyncWorldRemapper, bIncludeEditorOnlyProperties, ResultInfo)
```

<a id="sym-144099"></a>

## FConcertClientTransactionBridge::GetIgnoreLocalTransactionsRef

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 858 · function

```
bool & FConcertClientTransactionBridge::GetIgnoreLocalTransactionsRef()
```

Границы Ctags · строки 858–861

```
860 Возвращает bIgnoreLocalTransactions
```

<a id="sym-144100"></a>

## FConcertClientTransactionBridge::HandleTransactionStateChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 863 · function

```
void FConcertClientTransactionBridge::HandleTransactionStateChanged(const FTransactionContext & InTransactionContext,const ETransactionStateEventType InTransactionState)
```

AST с фрагментами · строки 863–926

```
865 Если (bIgnoreLocalTransactions)
867   Завершает вызов без значения
871 Объявляет — const TCHAR* TransactionStateString = TEXT("");
872 Выбор ветви — switch (InTransactionState)
874   Операция — #define ENUM_TO_STRING(ENUM) \ case ETransactionStateEventType::ENUM: \ TransactionStateString = TEXT(#ENUM); \ break;
878   Вызывает ENUM_TO_STRING(TransactionStarted)
879   Вызывает ENUM_TO_STRING(TransactionCanceled)
880   Вызывает ENUM_TO_STRING(TransactionFinalized)
881   Вызывает ENUM_TO_STRING(UndoRedoStarted)
882   Вызывает ENUM_TO_STRING(UndoRedoFinalized)
883   Операция — #undef ENUM_TO_STRING
884   Ветка default
885     Выходит из ближайшего цикла или switch — break;
888 Вызывает UE_LOGF(LogConcert, VeryVerbose, "Transaction %ls (%ls): %ls", *InTransactionContext.TransactionId.ToString(), *InTransactionContext.OperationId.ToString(), TransactionStateString)
892 Если (InTransactionState == ETransactionStateEventType::TransactionStarted || InTransactionState == ETransactionStateEventType::UndoRedoStarted)
895   Вызывает check(!OngoingTransactions.Contains(InTransactionContext.OperationId))
896   Вызывает OngoingTransactionsOrder.Add(InTransactionContext.OperationId)
897   Вызывает OngoingTransactions.Add(InTransactionContext.OperationId, FOngoingTransaction(InTransactionContext.Title, InTransactionContext.TransactionId, InTransactionContext.OperationId, InTransactionContext.PrimaryObject))
899 Иначе
899   Если (InTransactionState == ETransactionStateEventType::TransactionFinalized || InTransactionState == ETransactionStateEventType::UndoRedoFinalized)
902     Объявляет — FOngoingTransaction& OngoingTransaction = OngoingTransactions.FindChecked(InTransactionContext.OperationId);
903     Записывает в OngoingTransaction.CommonData.TransactionTitle значение InTransactionContext.Title
904     Записывает в OngoingTransaction.CommonData.PrimaryObject значение InTransactionContext.PrimaryObject
905     Записывает в OngoingTransaction.bIsFinalized значение true
907   Иначе
907     Если (InTransactionState == ETransactionStateEventType::TransactionCanceled)
911       Объявляет — FOngoingTransaction& OngoingTransaction = OngoingTransactions.FindChecked(InTransactionContext.OperationId);
912       Если (OngoingTransaction.bHasNotifiedSnapshot)
915         Записывает в OngoingTransaction.CommonData.TransactionTitle значение InTransactionContext.Title
916         Записывает в OngoingTransaction.CommonData.PrimaryObject значение InTransactionContext.PrimaryObject
917         Записывает в OngoingTransaction.bIsFinalized значение true
918         Записывает в OngoingTransaction.FinalizedData.bWasCanceled значение true
920       Иначе
923         Вызывает OngoingTransactions.Remove(InTransactionContext.OperationId)
```

<a id="sym-144101"></a>

## ConcertClientTransactionBridgeUtil::LogTransactionEventDetails

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 931 · function

```
void ConcertClientTransactionBridgeUtil::LogTransactionEventDetails(UObject * InObject,const FTransactionObjectEvent & InTransactionEvent,ETransactionFilterResult FilterResult,bool bIsTracked)
```

AST с фрагментами · строки 931–960

```
933 Объявляет — const TCHAR* ObjectEventString = TEXT("");
934 Выбор ветви — switch (InTransactionEvent.GetEventType())
936   Операция — #define ENUM_TO_STRING(ENUM) \ case ETransactionObjectEventType::ENUM: \ ObjectEventString = TEXT(#ENUM); \ break;
940   Вызывает ENUM_TO_STRING(UndoRedo)
941   Вызывает ENUM_TO_STRING(Finalized)
942   Вызывает ENUM_TO_STRING(Snapshot)
943   Операция — #undef ENUM_TO_STRING
944   Ветка default
945     Выходит из ближайшего цикла или switch — break;
948 Вызывает UE_LOGF(LogConcert, VeryVerbose, "%ls Transaction %ls (%ls, %ls):%ls %ls:%ls (%ls property changes, %ls object changes)", (bIsTracked ? TEXT("Tracked") : TEXT("Untracked")), *InTransactionEvent.GetTransactionId().ToString(), *InTransactionEvent.GetOperationId().ToString(), ObjectEventString, (FilterResult == ETransactionFilterResult::ExcludeObject ? TEXT(" FILTERED OBJECT: ") : TEXT("")), *InObject->GetClass()->GetName(), *InObject->GetPathName(), (InTransactionEvent.HasPropertyChanges() ? TEXT("has") : TEXT("no")), (InTransactionEvent.HasNonPropertyChanges() ? TEXT("has") : TEXT("no")) )
```

<a id="sym-144102"></a>

## ConcertClientTransactionBridgeUtil::GetModifiedClass

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 962 · function

```
UClass * ConcertClientTransactionBridgeUtil::GetModifiedClass(UObject * InObject)
```

AST · строки 962–981

```
964 Если (Cast<ALevelInstance>(InObject))
966   Возвращает AActor::StaticClass()
968 Если (Cast<ULevelInstanceComponent>(InObject))
970   Возвращает ULevelInstanceComponent::StaticClass()
972 Если (Cast<USceneComponent>(InObject))
974   Возвращает USceneComponent::StaticClass()
976 Если (Cast<UPrimitiveComponent>(InObject))
978   Возвращает UPrimitiveComponent::StaticClass()
980 Возвращает nullptr
```

<a id="sym-144103"></a>

## ConcertClientTransactionBridgeUtil::GetLevelInstance

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 983 · function

```
ALevelInstance * ConcertClientTransactionBridgeUtil::GetLevelInstance(UObject * InObject)
```

AST · строки 983–993

```
985 Объявляет — ALevelInstance* LevelInstance = Cast<ALevelInstance>(InObject);
986 Если (!LevelInstance && InObject)
988   Объявляет — UObject* Owner = InObject->GetOuter();
989   Записывает в LevelInstance значение Cast<ALevelInstance>(Owner)
992 Возвращает LevelInstance
```

<a id="sym-144104"></a>

## ConcertClientTransactionBridgeUtil::ApplyForAllRelevantObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 995 · function

```
void ConcertClientTransactionBridgeUtil::ApplyForAllRelevantObjects(UObject * InObject,TFunctionRef<void (UObject *)> InFunc,UClass * InClass=nullptr)
```

AST · строки 995–1015

```
997 Если (ALevelInstance* LevelInstance = GetLevelInstance(InObject))
999   Объявляет — UClass* TheClass = InClass ? InClass : GetModifiedClass(InObject);
1002   Вызывает check(TheClass)
1003   Объявляет — TSet<AActor*> Actors;
1004   Вызывает LevelInstance->EditorGetUnderlyingActors(Actors)
1005   Перебор — for (AActor* Actor : Actors)
1007     Объявляет — UObject* ObjectToApply = Actor->FindComponentByClass(TheClass);
1008     Если (ObjectToApply)
1010       Вызывает InFunc(ObjectToApply)
1011       Вызывает ApplyForAllRelevantObjects(Actor, InFunc, TheClass)
```

<a id="sym-144105"></a>

## ConcertClientTransactionBridgeUtil::GetCanCreateOrRenameObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1017 · function

```
void ConcertClientTransactionBridgeUtil::GetCanCreateOrRenameObject(UObject * InObject,bool & bOutCanCreateObject,bool & bOutCanRenameObject)
```

AST · строки 1017–1033

```
1019 Если (const UActorComponent* Component = Cast<UActorComponent>(InObject))
1021   Объявляет — bool bIsOwnedByChildActor = false;
1022   Если (const AActor* ComponentOwner = Component->GetOwner())
1024     Записывает в bIsOwnedByChildActor значение ComponentOwner->IsChildActor()
1028   Записывает в bOutCanCreateObject значение !bIsOwnedByChildActor && !Component->IsCreatedByConstructionScript()
1031   Записывает в bOutCanRenameObject значение !bIsOwnedByChildActor && Component->CreationMethod == EComponentCreationMethod::Instance
```

<a id="sym-144106"></a>

## ConcertClientTransactionBridgeUtil::FTransactedObjectState::FTransactedObjectState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1061 · prototype

```
ConcertClientTransactionBridgeUtil::FTransactedObjectState::FTransactedObjectState()
```

Явное объявление · строки 1061–1061

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-144107"></a>

## ConcertClientTransactionBridgeUtil::FTransactedObjectState::FTransactedObjectState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1062 · function

```
ConcertClientTransactionBridgeUtil::FTransactedObjectState::FTransactedObjectState(UObject * InObject,const FTransactionObjectEvent & InTransactionEvent,bool bInIncludeNonPropertyObjectData,bool bInIncludeEditorOnlyProperties,bool bIncludeAnnotationObjectChanges)
```

AST · строки 1062–1104

```
1066 Инициализирует — : MainObjectPtr(InObject)
1068 Записывает в bIncludeNonPropertyObjectData значение bInIncludeNonPropertyObjectData
1069 Записывает в bIncludeEditorOnlyProperties значение bInIncludeEditorOnlyProperties
1071 Вызывает ConcertClientTransactionBridgeUtil::GetCanCreateOrRenameObject(InObject, bCanCreateObject, bCanRenameObject)
1073 Если (bCanRenameObject)
1075   Если (InTransactionEvent.HasOuterChange() || InTransactionEvent.HasExternalPackageChange())
1077     Записывает в NewObjectPackageName значение InObject->GetPackage()->GetFName()
1079   Если (InTransactionEvent.HasNameChange())
1081     Записывает в NewObjectName значение InObject->GetFName()
1083   Если (InTransactionEvent.HasOuterChange() && InObject->GetOuter())
1085     Записывает в NewObjectOuterPathName значение FName(*InObject->GetOuter()->GetPathName())
1087   Если (InTransactionEvent.HasExternalPackageChange() && InObject->GetExternalPackage())
1089     Записывает в NewObjectExternalPackageName значение InObject->GetExternalPackage()->GetFName()
1093 Записывает в ExportedProperties значение ConcertSyncClientUtil::GetExportedProperties(InObject->GetClass(), InTransactionEvent.GetChangedProperties(), bIncludeEditorOnlyProperties)
1095 Записывает в bHasIdOrPendingKillChanges значение InTransactionEvent.HasIdOrPendingKillChanges()
1096 Записывает в bHasPendingKillChange значение InTransactionEvent.HasPendingKillChange()
1097 Записывает в bHasNonPropertyChanges значение InTransactionEvent.HasNonPropertyChanges(/*SerializationOnly*/true)
1098 Записывает в bIsSnapshot значение InTransactionEvent.GetEventType() == ETransactionObjectEventType::Snapshot
1100 Записывает в TransactionAnnotation значение InTransactionEvent.GetAnnotation()
1101 Записывает в bUseSerializedAnnotationData значение !bIncludeAnnotationObjectChanges || !TransactionAnnotation || !TransactionAnnotation->SupportsAdditionalObjectChanges()
```

<a id="sym-144108"></a>

## ConcertClientTransactionBridgeUtil::FTransactedObjectState::IsValid

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1106 · function

```
bool ConcertClientTransactionBridgeUtil::FTransactedObjectState::IsValid() const
```

AST · строки 1106–1113

```
1108 Объявляет — const bool bObjectHasChangesToSend = bHasIdOrPendingKillChanges || (bIncludeNonPropertyObjectData && bHasNonPropertyChanges) || ExportedProperties.Num() > 0 || (TransactionAnnotation && bUseSerializedAnnotationData);
1112 Возвращает bObjectHasChangesToSend
```

<a id="sym-144109"></a>

## ConcertClientTransactionBridgeUtil::FTransactedObjectState::CaptureSnapshot

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1115 · function

```
void ConcertClientTransactionBridgeUtil::FTransactedObjectState::CaptureSnapshot(UObject * InObject,FConcertExportedObject * ObjectUpdatePtr)
```

AST · строки 1115–1140

```
1117 Если (TransactionAnnotation && bUseSerializedAnnotationData)
1119   Вызывает ObjectUpdatePtr->SerializedAnnotationData.Reset()
1120   Объявляет — FConcertSyncObjectWriter AnnotationWriter(nullptr, InObject, ObjectUpdatePtr->SerializedAnnotationData, bIncludeEditorOnlyProperties, true);
1121   Вызывает TransactionAnnotation->Serialize(AnnotationWriter)
1125 Перебор — for (const FProperty* ExportedProperty : ExportedProperties)
1127   Объявляет — FConcertSerializedPropertyData* PropertyDataPtr = ObjectUpdatePtr->PropertyDatas.FindByPredicate([ExportedProperty](FConcertSerializedPropertyData& PropertyData) { return ExportedProperty->GetFName() == PropertyData.PropertyName; });
1131   Если (!PropertyDataPtr)
1133     Записывает в PropertyDataPtr значение &ObjectUpdatePtr->PropertyDatas.AddDefaulted_GetRef()
1134     Записывает в PropertyDataPtr->PropertyName значение ExportedProperty->GetFName()
1137   Вызывает PropertyDataPtr->SerializedData.Reset()
1138   Вызывает ConcertSyncClientUtil::SerializeProperty(nullptr, InObject, ExportedProperty, bIncludeEditorOnlyProperties, PropertyDataPtr->SerializedData)
```

<a id="sym-144110"></a>

## ConcertClientTransactionBridgeUtil::FTransactedObjectState::CaptureSnapshot::__anon424b9acf0902

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1128 · function

```
ConcertClientTransactionBridgeUtil::FTransactedObjectState::CaptureSnapshot::__anon424b9acf0902(FConcertSerializedPropertyData& PropertyData)
```

Лямбда AST · строки 1128–1130

```
1127 Захват лямбды — [ExportedProperty]
1129 Возвращает ExportedProperty->GetFName() == PropertyData.PropertyName
```

<a id="sym-144111"></a>

## ConcertClientTransactionBridgeUtil::FTransactedObjectState::CaptureFinalized

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1142 · function

```
void ConcertClientTransactionBridgeUtil::FTransactedObjectState::CaptureFinalized(FConcertExportedObject & ObjectUpdate,FConcertLocalIdentifierTable & LocalIdentifierTable,const FConcertObjectId & ObjectId,UObject * InObject)
```

AST · строки 1142–1181

```
1144 Объявляет — const bool bIsNewlyCreated = bHasPendingKillChange && ::IsValid(InObject);
1146 Записывает в ObjectUpdate.ObjectId значение ObjectId
1147 Записывает в ObjectUpdate.ObjectPathDepth значение ConcertSyncClientUtil::GetObjectPathDepth(InObject)
1148 Записывает в ObjectUpdate.ObjectData.bAllowCreate значение bIsNewlyCreated && bCanCreateObject
1149 Записывает в ObjectUpdate.ObjectData.bResetExisting значение bIsNewlyCreated
1150 Записывает в ObjectUpdate.ObjectData.bIsPendingKill значение !::IsValid(InObject)
1151 Записывает в ObjectUpdate.ObjectData.NewPackageName значение NewObjectPackageName
1152 Записывает в ObjectUpdate.ObjectData.NewName значение NewObjectName
1153 Записывает в ObjectUpdate.ObjectData.NewOuterPathName значение NewObjectOuterPathName
1154 Записывает в ObjectUpdate.ObjectData.NewExternalPackageName значение NewObjectExternalPackageName
1157 Если (TransactionAnnotation && bUseSerializedAnnotationData)
1159   Объявляет — FConcertSyncObjectWriter AnnotationWriter(&LocalIdentifierTable, InObject, ObjectUpdate.SerializedAnnotationData, bIncludeEditorOnlyProperties, false);
1160   Вызывает TransactionAnnotation->Serialize(AnnotationWriter)
1163 Если (bIncludeNonPropertyObjectData && bHasNonPropertyChanges)
1167   Вызывает ConcertSyncClientUtil::SerializeObject(&LocalIdentifierTable, InObject, &ExportedProperties, bIncludeEditorOnlyProperties, ObjectUpdate.ObjectData.SerializedData)
1171   Перебор — for (const FProperty* ExportedProperty : ExportedProperties)
1173     Объявляет — FConcertSerializedPropertyData& PropertyData = ObjectUpdate.PropertyDatas.AddDefaulted_GetRef();
1174     Записывает в PropertyData.PropertyName значение ExportedProperty->GetFName()
1177 Иначе
1179   Вызывает ConcertSyncClientUtil::SerializeProperties(&LocalIdentifierTable, InObject, ExportedProperties, bIncludeEditorOnlyProperties, ObjectUpdate.PropertyDatas)
```

<a id="sym-144112"></a>

## ConcertClientTransactionBridgeUtil::FTransactedObjectState::TrackPackageChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1183 · function

```
void ConcertClientTransactionBridgeUtil::FTransactedObjectState::TrackPackageChanges(UPackage * ChangedPackage,FOngoingTransaction & OngoingTransaction,const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 1183–1201

```
1186 Вызывает OngoingTransaction.CommonData.ModifiedPackages.AddUnique(ChangedPackage->GetFName())
1189 Если (InTransactionEvent.HasOuterChange())
1191   Объявляет — FName OriginalOuterPackageName = *FPackageName::ObjectPathToPackageName(InTransactionEvent.GetOriginalObjectOuterPathName().ToString());
1192   Вызывает OngoingTransaction.CommonData.ModifiedPackages.AddUnique(OriginalOuterPackageName)
1196 Если (InTransactionEvent.HasExternalPackageChange())
1198   Объявляет — FName OriginalPackageName = InTransactionEvent.GetOriginalObjectPackageName().IsNone() ? *FPackageName::ObjectPathToPackageName(InTransactionEvent.GetOriginalObjectOuterPathName().ToString()) : InTransactionEvent.GetOriginalObjectPackageName();
1199   Вызывает OngoingTransaction.CommonData.ModifiedPackages.AddUnique(OriginalPackageName)
```

<a id="sym-144113"></a>

## ConcertClientTransactionBridgeUtil::FTransactedObjectState::HasDataToCapture

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1203 · function

```
bool ConcertClientTransactionBridgeUtil::FTransactedObjectState::HasDataToCapture() const
```

AST · строки 1203–1206

```
1205 Возвращает (ExportedProperties.Num() > 0 || TransactionAnnotation.IsValid())
```

<a id="sym-144114"></a>

## ConcertClientTransactionBridgeUtil::FTransactedObjectState::AddLevelSequenceObjectsForFinalized

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1208 · function

```
TArray<FConcertExportedObject> ConcertClientTransactionBridgeUtil::FTransactedObjectState::AddLevelSequenceObjectsForFinalized(FConcertLocalIdentifierTable & LocalIdentifierTable)
```

AST · строки 1208–1223

```
1210 Объявляет — TArray<FConcertExportedObject> ExportedObjects;
1211 Если (MainObjectPtr.IsValid())
1213   Объявляет — auto Capture = [&LocalIdentifierTable, &ExportedObjects, this](UObject* InObject) { FConcertExportedObject& ExportedObject = ExportedObjects.AddDefaulted_GetRef(); ExportedObject.bHasLevelInstanceObject = true; FConcertObjectId NewId = FConcertObjectId(InObject); CaptureFinalized(ExportedObject, LocalIdentifierTable, NewId, InObject); };
1220   Вызывает ApplyForAllRelevantObjects(MainObjectPtr.Get(), Capture)
1222 Возвращает ExportedObjects
```

<a id="sym-144115"></a>

## ConcertClientTransactionBridgeUtil::FTransactedObjectState::AddLevelSequenceObjectsForFinalized::__anon424b9acf0a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1214 · function

```
ConcertClientTransactionBridgeUtil::FTransactedObjectState::AddLevelSequenceObjectsForFinalized::__anon424b9acf0a02(UObject* InObject)
```

Лямбда AST · строки 1214–1219

```
1213 Захват лямбды — [&LocalIdentifierTable, &ExportedObjects, this]
1215 Объявляет — FConcertExportedObject& ExportedObject = ExportedObjects.AddDefaulted_GetRef();
1216 Записывает в ExportedObject.bHasLevelInstanceObject значение true
1217 Объявляет — FConcertObjectId NewId = FConcertObjectId(InObject);
1218 Вызывает CaptureFinalized(ExportedObject, LocalIdentifierTable, NewId, InObject)
```

<a id="sym-144116"></a>

## ConcertClientTransactionBridgeUtil::AppendLevelInstanceObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1228 · function

```
void ConcertClientTransactionBridgeUtil::AppendLevelInstanceObjects(FConcertLocalIdentifierTable & LocalIdentifierTable,const FTransactedObjectStateMap & InObjectPtrs,TArray<FConcertExportedObject> & ExportedObjects)
```

AST · строки 1228–1240

```
1230 Объявляет — TArray<FConcertExportedObject> NewExportedObjects;
1231 Перебор — for (FConcertExportedObject& ExportedObject : ExportedObjects)
1233   Объявляет — const TPimplPtr<ConcertClientTransactionBridgeUtil::FTransactedObjectState>* ObjectState = InObjectPtrs.Find(ExportedObject.ObjectId);
1234   Если (ObjectState && ObjectState->IsValid())
1236     Вызывает NewExportedObjects.Append(ObjectState->Get()->AddLevelSequenceObjectsForFinalized(LocalIdentifierTable))
1239 Вызывает ExportedObjects.Append(NewExportedObjects)
```

<a id="sym-144117"></a>

## FConcertClientTransactionBridge::CanHandleObjectTransacted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1244 · function

```
bool FConcertClientTransactionBridge::CanHandleObjectTransacted(UObject * InObject,const FTransactionObjectEvent & InTransactionEvent) const
```

AST · строки 1244–1262

```
1246 Если (bIgnoreLocalTransactions)
1248   Возвращает false
1251 Если (!bIncludeAnnotationObjectChanges && InTransactionEvent.GetObjectChangeCreatedBy() == ETransactionObjectChangeCreatedBy::TransactionAnnotation)
1253   Возвращает false
1256 Если (!bIncludeEditorOnlyProperties && InObject->IsEditorOnly())
1258   Возвращает false
1261 Возвращает true
```

<a id="sym-144118"></a>

## FConcertClientTransactionBridge::HandleObjectTransacted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1264 · function

```
void FConcertClientTransactionBridge::HandleObjectTransacted(UObject * InObject,const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 1264–1353

```
1266 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClientTransactionBridge)
1267 Вызывает SCOPED_CONCERT_TRACE(FConcertClientTransactionBridge_HandleObjectTransacted)
1269 Если (!CanHandleObjectTransacted(InObject, InTransactionEvent))
1271   Завершает вызов без значения
1274 Объявляет — UPackage* ChangedPackage = InObject->GetOutermost();
1275 Объявляет — const ETransactionFilterResult FilterResult = ConcertClientTransactionBridgeUtil::ApplyTransactionFilters(TransactionFilters, InObject, ChangedPackage, InTransactionEvent);
1276 Объявляет — FOngoingTransaction* TrackedTransaction = OngoingTransactions.Find(InTransactionEvent.GetOperationId());
1282 Вызывает ConcertClientTransactionBridgeUtil::LogTransactionEventDetails(InObject, InTransactionEvent, FilterResult, TrackedTransaction != nullptr)
1285 Если (TrackedTransaction == nullptr)
1288   Завершает вызов без значения
1291 Объявляет — const FConcertObjectId ObjectId = FConcertObjectId(InTransactionEvent.GetOriginalObjectId(), InObject->GetFlags());
1292 Объявляет — FOngoingTransaction& OngoingTransaction = *TrackedTransaction;
1295 Если (FilterResult != ETransactionFilterResult::IncludeObject)
1297   Обновляет OngoingTransaction.CommonData.bIsExcluded операцией |= с FilterResult == ETransactionFilterResult::ExcludeTransaction
1298   Вызывает OngoingTransaction.CommonData.ExcludedObjectUpdates.Add(ObjectId)
1299   Завершает вызов без значения
1302 Объявляет — FOngoingTransaction::FTransactedObjectStatePtr TransactedObjectState = MakePimpl<ConcertClientTransactionBridgeUtil::FTransactedObjectState>(InObject, InTransactionEvent, bIncludeNonPropertyObjectData, bIncludeEditorOnlyProperties, bIncludeAnnotationObjectChanges);
1304 Если (!TransactedObjectState->IsValid())
1307   Завершает вызов без значения
1310 Вызывает TransactedObjectState->TrackPackageChanges(ChangedPackage, OngoingTransaction, InTransactionEvent)
1312 Если (InTransactionEvent.GetEventType() == ETransactionObjectEventType::Snapshot)
1314   Если (OnLocalTransactionSnapshotDelegate.IsBound() && TransactedObjectState->HasDataToCapture())
1317     Объявляет — auto CaptureForSnapshot = [&TransactedObjectState, &OngoingTransaction, InObject, &ObjectId](UObject* NewObject) { FConcertObjectId NewId = (NewObject == nullptr || NewObject == InObject) ? ObjectId : FConcertObjectId(NewObject); FConcertExportedObject* ObjectUpdatePtr = OngoingTransaction.SnapshotData.SnapshotObjectUpdates.FindByPredicate([&NewId](FConcertExportedObject& ObjectUpdate) { return ConcertSyncClientUtil::ObjectIdsMatch(NewId, ObjectUpdate.ObjectId); }); if (!ObjectUpdatePtr) { ObjectUpdatePtr = &OngoingTransaction.SnapshotData.SnapshotObjectUpdates.AddDefaulted_GetRef(); ObjectUpdatePtr->ObjectId = NewId; ObjectUpdatePtr->ObjectPathDepth = ConcertSyncClientUtil::GetObjectPathDepth(InObject); ObjectUpdatePtr->ObjectData.bIsPendingKill = !IsValid(InObject); ObjectUpdatePtr->bHasLevelInstanceObject = NewObject != InObject; } TransactedObjectState->CaptureSnapshot(NewObject, ObjectUpdatePtr); };
1336     Вызывает CaptureForSnapshot(InObject)
1339     Вызывает ConcertClientTransactionBridgeUtil::ApplyForAllRelevantObjects(InObject, CaptureForSnapshot)
1342 Иначе
1342   Если (OnLocalTransactionFinalizedDelegate.IsBound())
1344     Объявляет — FConcertLocalIdentifierTable& LocalIdentifierTable = OngoingTransaction.FinalizedData.FinalizedLocalIdentifierTable;
1345     Объявляет — FConcertExportedObject& ObjectUpdate = OngoingTransaction.FinalizedData.FinalizedObjectUpdates.AddDefaulted_GetRef();
1346     Вызывает TransactedObjectState->CaptureFinalized(ObjectUpdate, LocalIdentifierTable, ObjectId, InObject)
1351     Вызывает OngoingTransaction.TransactedStatePtrs.FindOrAdd(ObjectId,MoveTemp(TransactedObjectState))
```

<a id="sym-144119"></a>

## FConcertClientTransactionBridge::HandleObjectTransacted::__anon424b9acf0b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1318 · function

```
FConcertClientTransactionBridge::HandleObjectTransacted::__anon424b9acf0b02(UObject* NewObject)
```

Лямбда AST · строки 1318–1334

```
1317 Захват лямбды — [&TransactedObjectState, &OngoingTransaction, InObject, &ObjectId]
1319 Объявляет — FConcertObjectId NewId = (NewObject == nullptr || NewObject == InObject) ? ObjectId : FConcertObjectId(NewObject);
1320 Объявляет — FConcertExportedObject* ObjectUpdatePtr = OngoingTransaction.SnapshotData.SnapshotObjectUpdates.FindByPredicate([&NewId](FConcertExportedObject& ObjectUpdate) { return ConcertSyncClientUtil::ObjectIdsMatch(NewId, ObjectUpdate.ObjectId); });
1325 Если (!ObjectUpdatePtr)
1327   Записывает в ObjectUpdatePtr значение &OngoingTransaction.SnapshotData.SnapshotObjectUpdates.AddDefaulted_GetRef()
1328   Записывает в ObjectUpdatePtr->ObjectId значение NewId
1329   Записывает в ObjectUpdatePtr->ObjectPathDepth значение ConcertSyncClientUtil::GetObjectPathDepth(InObject)
1330   Записывает в ObjectUpdatePtr->ObjectData.bIsPendingKill значение !IsValid(InObject)
1331   Записывает в ObjectUpdatePtr->bHasLevelInstanceObject значение NewObject != InObject
1333 Вызывает TransactedObjectState->CaptureSnapshot(NewObject, ObjectUpdatePtr)
```

<a id="sym-144120"></a>

## FConcertClientTransactionBridge::HandleObjectTransacted::__anon424b9acf0b02::__anon424b9acf0c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1321 · function

```
FConcertClientTransactionBridge::HandleObjectTransacted::__anon424b9acf0b02::__anon424b9acf0c02(FConcertExportedObject& ObjectUpdate)
```

Лямбда AST · строки 1321–1323

```
1320 Захват лямбды — [&NewId]
1322 Возвращает ConcertSyncClientUtil::ObjectIdsMatch(NewId, ObjectUpdate.ObjectId)
```

<a id="sym-144121"></a>

## FConcertClientTransactionBridge::ConditionalBindUnderlyingLocalTransactionEvents

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1355 · function

```
void FConcertClientTransactionBridge::ConditionalBindUnderlyingLocalTransactionEvents()
```

AST · строки 1355–1383

```
1357 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClientTransactionBridge)
1359 Если (bHasBoundUnderlyingLocalTransactionEvents)
1361   Завершает вызов без значения
1364 Ветка препроцессора — #if WITH_EDITOR
1366   Если (GUndo)
1369     Вызывает HandleTransactionStateChanged(GUndo->GetContext(), ETransactionStateEventType::TransactionStarted)
1373   Если (GUnrealEd)
1375     Если (UTransBuffer* TransBuffer = Cast<UTransBuffer>(GUnrealEd->Trans))
1377       Записывает в bHasBoundUnderlyingLocalTransactionEvents значение true
1378       Вызывает TransBuffer->OnTransactionStateChanged().AddRaw(this, &FConcertClientTransactionBridge::HandleTransactionStateChanged)
1379       Вызывает FCoreUObjectDelegates::OnObjectTransacted.AddRaw(this, &FConcertClientTransactionBridge::HandleObjectTransacted)
```

<a id="sym-144122"></a>

## FConcertClientTransactionBridge::StartBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1385 · function

```
void FConcertClientTransactionBridge::StartBridge()
```

AST · строки 1385–1396

```
1387 Если (GIsRunning)
1389   Вызывает ConditionalBindUnderlyingLocalTransactionEvents()
1391 Иначе
1394   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FConcertClientTransactionBridge::OnEngineInitComplete)
```

<a id="sym-144123"></a>

## FConcertClientTransactionBridge::StopBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1399 · function

```
void FConcertClientTransactionBridge::StopBridge()
```

AST · строки 1399–1420

```
1401 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.RemoveAll(this)
1403 Если (!bHasBoundUnderlyingLocalTransactionEvents)
1405   Завершает вызов без значения
1408 Ветка препроцессора — #if WITH_EDITOR
1410   Если (GUnrealEd)
1412     Если (UTransBuffer* TransBuffer = Cast<UTransBuffer>(GUnrealEd->Trans))
1414       Вызывает TransBuffer->OnTransactionStateChanged().RemoveAll(this)
1417   Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
1419 Записывает в bHasBoundUnderlyingLocalTransactionEvents значение false
```

<a id="sym-144124"></a>

## FConcertClientTransactionBridge::OnEngineInitComplete

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1422 · function

```
void FConcertClientTransactionBridge::OnEngineInitComplete()
```

Передаёт управление ConditionalBindUnderlyingLocalTransactionEvents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1422–1425

```
1424 Вызывает ConditionalBindUnderlyingLocalTransactionEvents()
```

<a id="sym-144125"></a>

## FConcertClientTransactionBridge::OnEndFrame

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1427 · function

```
void FConcertClientTransactionBridge::OnEndFrame()
```

AST · строки 1427–1460

```
1429 Вызывает SCOPED_CONCERT_TRACE(FConcertClientTransactionBridge_OnEndFrame)
1431 Цикл — for (auto OngoingTransactionsOrderIter = OngoingTransactionsOrder.CreateIterator(); OngoingTransactionsOrderIter; ++OngoingTransactionsOrderIter)
1433   Объявляет — FOngoingTransaction* OngoingTransactionPtr = OngoingTransactions.Find(*OngoingTransactionsOrderIter);
1434   Если (!OngoingTransactionPtr)
1437     Вызывает OngoingTransactionsOrderIter.RemoveCurrent()
1438     Переходит к следующей итерации — continue;
1442   Если (OngoingTransactionPtr->bIsFinalized)
1444     Вызывает ConcertClientTransactionBridgeUtil::AppendLevelInstanceObjects(OngoingTransactionPtr->FinalizedData.FinalizedLocalIdentifierTable, OngoingTransactionPtr->TransactedStatePtrs, OngoingTransactionPtr->FinalizedData.FinalizedObjectUpdates)
1446     Вызывает OnLocalTransactionFinalizedDelegate.Broadcast(OngoingTransactionPtr->CommonData, OngoingTransactionPtr->FinalizedData)
1448     Вызывает OngoingTransactions.Remove(OngoingTransactionPtr->CommonData.OperationId)
1449     Вызывает OngoingTransactionsOrderIter.RemoveCurrent()
1450     Переходит к следующей итерации — continue;
1452   Иначе
1452     Если (OngoingTransactionPtr->SnapshotData.SnapshotObjectUpdates.Num() > 0)
1454       Вызывает OnLocalTransactionSnapshotDelegate.Broadcast(OngoingTransactionPtr->CommonData, OngoingTransactionPtr->SnapshotData)
1456       Записывает в OngoingTransactionPtr->bHasNotifiedSnapshot значение true
1457       Вызывает OngoingTransactionPtr->SnapshotData.SnapshotObjectUpdates.Reset()
```

<a id="sym-144126"></a>

## FConcertClientTransactionBridge::RegisterTransactionFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1462 · function

```
void FConcertClientTransactionBridge::RegisterTransactionFilter(FName FilterName,FOnFilterTransactionDelegate FilterDelegate)
```

AST · строки 1462–1467

```
1464 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClientTransactionBridge)
1465 Вызывает check(TransactionFilters.Find(FilterName) == nullptr)
1466 Вызывает TransactionFilters.Add(FilterName, MoveTemp(FilterDelegate))
```

<a id="sym-144127"></a>

## FConcertClientTransactionBridge::UnregisterTransactionFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.cpp, строка 1469 · function

```
void FConcertClientTransactionBridge::UnregisterTransactionFilter(FName FilterName)
```

Передаёт управление TransactionFilters.FindAndRemoveChecked с аргументами FilterName. Сам вызов записан как отдельная инструкция.

AST · строки 1469–1472

```
1471 Вызывает TransactionFilters.FindAndRemoveChecked(FilterName)
```

<a id="sym-144128"></a>

## FConcertClientTransactionBridge::FConcertClientTransactionBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 17 · prototype

```
FConcertClientTransactionBridge::FConcertClientTransactionBridge()
```

[Разбор связанной реализации](symbols-0145.md#sym-144087)

<a id="sym-144129"></a>

## FConcertClientTransactionBridge::~FConcertClientTransactionBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 18 · prototype

```
FConcertClientTransactionBridge::~FConcertClientTransactionBridge()
```

[Разбор связанной реализации](symbols-0145.md#sym-144088)

<a id="sym-144130"></a>

## FConcertClientTransactionBridge::SetIncludeEditorOnlyProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 21 · prototype

```
void FConcertClientTransactionBridge::SetIncludeEditorOnlyProperties(const bool InIncludeEditorOnlyProperties)
```

[Разбор связанной реализации](symbols-0145.md#sym-144089)

Комментарий исходника

```
~ IConcertClientTransactionBridge interface
```

<a id="sym-144131"></a>

## FConcertClientTransactionBridge::SetIncludeNonPropertyObjectData

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 22 · prototype

```
void FConcertClientTransactionBridge::SetIncludeNonPropertyObjectData(const bool InIncludeNonPropertyObjectData)
```

[Разбор связанной реализации](symbols-0145.md#sym-144090)

<a id="sym-144132"></a>

## FConcertClientTransactionBridge::SetIncludeAnnotationObjectChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 23 · prototype

```
void FConcertClientTransactionBridge::SetIncludeAnnotationObjectChanges(const bool InIncludeAnnotationObjectChanges)
```

[Разбор связанной реализации](symbols-0145.md#sym-144091)

<a id="sym-144133"></a>

## FConcertClientTransactionBridge::OnLocalTransactionSnapshot

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 24 · prototype

```
FOnConcertClientLocalTransactionSnapshot & FConcertClientTransactionBridge::OnLocalTransactionSnapshot()
```

[Разбор связанной реализации](symbols-0145.md#sym-144092)

<a id="sym-144134"></a>

## FConcertClientTransactionBridge::OnLocalTransactionFinalized

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 25 · prototype

```
FOnConcertClientLocalTransactionFinalized & FConcertClientTransactionBridge::OnLocalTransactionFinalized()
```

[Разбор связанной реализации](symbols-0145.md#sym-144093)

<a id="sym-144135"></a>

## FConcertClientTransactionBridge::CanApplyRemoteTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 26 · prototype

```
bool FConcertClientTransactionBridge::CanApplyRemoteTransaction() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144094)

<a id="sym-144136"></a>

## FConcertClientTransactionBridge::OnApplyTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 27 · prototype

```
FOnApplyTransaction & FConcertClientTransactionBridge::OnApplyTransaction()
```

[Разбор связанной реализации](symbols-0145.md#sym-144095)

<a id="sym-144137"></a>

## FConcertClientTransactionBridge::OnConflictResolutionForPendingSend

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 28 · prototype

```
FOnConcertConflictResolutionForPendingSend & FConcertClientTransactionBridge::OnConflictResolutionForPendingSend()
```

[Разбор связанной реализации](symbols-0145.md#sym-144096)

<a id="sym-144138"></a>

## FConcertClientTransactionBridge::ApplyRemoteTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 30 · prototype

```
void FConcertClientTransactionBridge::ApplyRemoteTransaction(const FConcertTransactionEventBase & InEvent,const FConcertSessionVersionInfo * InVersionInfo,const TArray<FName> & InPackagesToProcess,const FConcertLocalIdentifierTable * InLocalIdentifierTablePtr,const bool bIsSnapshot,FRemoteTransactionResult * ResultInfo=nullptr)
```

[Разбор связанной реализации](symbols-0145.md#sym-144097)

<a id="sym-144139"></a>

## FConcertClientTransactionBridge::ApplyRemoteTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 31 · prototype

```
void FConcertClientTransactionBridge::ApplyRemoteTransaction(const FConcertTransactionEventBase & InEvent,const FConcertSessionVersionInfo * InVersionInfo,const TArray<FName> & InPackagesToProcess,const FConcertLocalIdentifierTable * InLocalIdentifierTablePtr,const bool bIsSnapshot,const FConcertSyncWorldRemapper & ConcertSyncWorldRemapper,FRemoteTransactionResult * ResultInfo=nullptr)
```

[Разбор связанной реализации](symbols-0145.md#sym-144098)

<a id="sym-144140"></a>

## FConcertClientTransactionBridge::GetIgnoreLocalTransactionsRef

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 32 · prototype

```
bool & FConcertClientTransactionBridge::GetIgnoreLocalTransactionsRef()
```

[Разбор связанной реализации](symbols-0145.md#sym-144099)

<a id="sym-144141"></a>

## FConcertClientTransactionBridge::RegisterTransactionFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 34 · prototype

```
void FConcertClientTransactionBridge::RegisterTransactionFilter(FName FilterName,FOnFilterTransactionDelegate FilterDelegate)
```

[Разбор связанной реализации](symbols-0145.md#sym-144126)

<a id="sym-144142"></a>

## FConcertClientTransactionBridge::UnregisterTransactionFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 35 · prototype

```
void FConcertClientTransactionBridge::UnregisterTransactionFilter(FName FilterName)
```

[Разбор связанной реализации](symbols-0145.md#sym-144127)

<a id="sym-144143"></a>

## FConcertClientTransactionBridge::StartBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 37 · prototype

```
void FConcertClientTransactionBridge::StartBridge()
```

[Разбор связанной реализации](symbols-0145.md#sym-144122)

<a id="sym-144144"></a>

## FConcertClientTransactionBridge::StopBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 38 · prototype

```
void FConcertClientTransactionBridge::StopBridge()
```

[Разбор связанной реализации](symbols-0145.md#sym-144123)

<a id="sym-144145"></a>

## FConcertClientTransactionBridge::HandleTransactionStateChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 42 · prototype

```
void FConcertClientTransactionBridge::HandleTransactionStateChanged(const FTransactionContext & InTransactionContext,const ETransactionStateEventType InTransactionState)
```

[Разбор связанной реализации](symbols-0145.md#sym-144100)

Комментарий исходника

```
Called to handle a transaction state change
```

<a id="sym-144146"></a>

## FConcertClientTransactionBridge::CanHandleObjectTransacted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 45 · prototype

```
bool FConcertClientTransactionBridge::CanHandleObjectTransacted(UObject * InObject,const FTransactionObjectEvent & InTransactionEvent) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144117)

Комментарий исходника

```
Confirms that we can handle the transaction event.
```

<a id="sym-144147"></a>

## FConcertClientTransactionBridge::HandleObjectTransacted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 48 · prototype

```
void FConcertClientTransactionBridge::HandleObjectTransacted(UObject * InObject,const FTransactionObjectEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0145.md#sym-144118)

Комментарий исходника

```
Called to handle an object being transacted
```

<a id="sym-144148"></a>

## FConcertClientTransactionBridge::ConditionalBindUnderlyingLocalTransactionEvents

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 51 · prototype

```
void FConcertClientTransactionBridge::ConditionalBindUnderlyingLocalTransactionEvents()
```

[Разбор связанной реализации](symbols-0145.md#sym-144121)

Комментарий исходника

```
Attempt to bind to the underlying local transaction events, if they are available and have not yet been bound
```

<a id="sym-144149"></a>

## FConcertClientTransactionBridge::OnEngineInitComplete

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 54 · prototype

```
void FConcertClientTransactionBridge::OnEngineInitComplete()
```

[Разбор связанной реализации](symbols-0145.md#sym-144124)

Комментарий исходника

```
Called once Engine initialization has finished, to bind to the underlying local transaction events
```

<a id="sym-144150"></a>

## FConcertClientTransactionBridge::OnEndFrame

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 57 · prototype

```
void FConcertClientTransactionBridge::OnEndFrame()
```

[Разбор связанной реализации](symbols-0145.md#sym-144125)

Комментарий исходника

```
Called at the end of the frame to notify of any transaction updates
```

<a id="sym-144151"></a>

## FConcertClientTransactionBridge::FOngoingTransaction::FOngoingTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionBridge.h, строка 61 · function

```
FConcertClientTransactionBridge::FOngoingTransaction::FOngoingTransaction(const FText InTransactionTitle,const FGuid & InTransactionId,const FGuid & InOperationId,UObject * InPrimaryObject)
```

AST · строки 61–64

```
62 Инициализирует — : CommonData(InTransactionTitle, InTransactionId, InOperationId, InPrimaryObject)
63 Пустое тело функции.
```

<a id="sym-144152"></a>

## FConcertClientTransactionManager::FConcertClientTransactionManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 37 · function

```
FConcertClientTransactionManager::FConcertClientTransactionManager(TSharedRef<FConcertSyncClientLiveSession> InLiveSession,IConcertClientTransactionBridge * InTransactionBridge)
```

AST · строки 37–54

```
38 Инициализирует — : LiveSession(InLiveSession) , TransactionBridge(InTransactionBridge)
41 Вызывает check(LiveSession->IsValidSession())
42 Вызывает check(EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableTransactions))
43 Вызывает check(TransactionBridge)
45 Если (EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::ShouldSendTransactionSnapshots))
47   Вызывает TransactionBridge->OnLocalTransactionSnapshot().AddRaw(this, &FConcertClientTransactionManager::HandleLocalTransactionSnapshot)
49 Вызывает TransactionBridge->OnLocalTransactionFinalized().AddRaw(this, &FConcertClientTransactionManager::HandleLocalTransactionFinalized)
52 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertTransactionSnapshotEvent>(this, &FConcertClientTransactionManager::HandleTransactionEvent<FConcertTransactionSnapshotEvent>)
53 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertTransactionRejectedEvent>(this, &FConcertClientTransactionManager::HandleTransactionRejectedEvent)
```

<a id="sym-144153"></a>

## FConcertClientTransactionManager::~FConcertClientTransactionManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 56 · function

```
FConcertClientTransactionManager::~FConcertClientTransactionManager()
```

AST · строки 56–63

```
58 Вызывает TransactionBridge->OnLocalTransactionSnapshot().RemoveAll(this)
59 Вызывает TransactionBridge->OnLocalTransactionFinalized().RemoveAll(this)
61 Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertTransactionSnapshotEvent>(this)
62 Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertTransactionRejectedEvent>(this)
```

<a id="sym-144154"></a>

## FConcertClientTransactionManager::HasSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 65 · function

```
bool FConcertClientTransactionManager::HasSessionChanges() const
```

AST · строки 65–74

```
67 Объявляет — bool bHasLiveTransactions = false;
68 Вызывает LiveSession->GetSessionDatabase().EnumeratePackageNamesWithLiveTransactions([&bHasLiveTransactions](const FName PackageName) { bHasLiveTransactions = true; return false; // Stop enumeration })
73 Возвращает bHasLiveTransactions
```

<a id="sym-144155"></a>

## FConcertClientTransactionManager::HasSessionChanges::__anon88610cfd0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 69 · function

```
FConcertClientTransactionManager::HasSessionChanges::__anon88610cfd0102(const FName PackageName)
```

Лямбда AST · строки 69–72

```
68 Захват лямбды — [&bHasLiveTransactions]
70 Записывает в bHasLiveTransactions значение true
71 Возвращает false
```

<a id="sym-144156"></a>

## FConcertClientTransactionManager::HasLiveTransactionSupport

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 76 · function

```
bool FConcertClientTransactionManager::HasLiveTransactionSupport(class UPackage * InPackage) const
```

AST · строки 76–95

```
78 Объявляет — const UConcertSyncConfig* SyncConfig = GetDefault<UConcertSyncConfig>();
80 Если (SyncConfig->IncludeObjectClassFilters.Num() == 0)
82   Возвращает true
86 Перебор — for (const FTransactionClassFilter& TransactionFilter : SyncConfig->IncludeObjectClassFilters)
88   Объявляет — UClass* TransactionOuterClass = TransactionFilter.ObjectOuterClass.TryLoadClass<UObject>();
89   Если (TransactionOuterClass && FindObjectWithOuter(InPackage, TransactionOuterClass))
91     Возвращает true
94 Возвращает false
```

<a id="sym-144157"></a>

## FConcertClientTransactionManager::ReplayAllTransactions

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 97 · function

```
void FConcertClientTransactionManager::ReplayAllTransactions()
```

AST · строки 97–121

```
99 Объявляет — TArray<int64> LiveTransactionEventIds;
100 Вызывает LiveSession->GetSessionDatabase().GetLiveTransactionEventIds(LiveTransactionEventIds)
102 Если (LiveTransactionEventIds.Num() > 0)
104   Объявляет — FScopedSlowTask SlowTask(LiveTransactionEventIds.Num(), LOCTEXT("ReplayingTransactions", "Replaying Transactions..."));
105   Вызывает SlowTask.MakeDialogDelayed(1.0f)
107   Объявляет — FPendingTransactionToProcessContext TransactionContext;
108   Записывает в TransactionContext.bIsRequired значение true
110   Объявляет — FConcertSyncTransactionEvent TransactionEvent;
111   Перебор — for (int64 TransactionEventId : LiveTransactionEventIds)
113     Вызывает SlowTask.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("ReplayingTransactionFmt", "Replaying Transaction {0}"), TransactionEventId))
115     Если (LiveSession->GetSessionDatabase().GetTransactionEvent(TransactionEventId, TransactionEvent))
117       Вызывает PendingTransactionsToProcess.Emplace(TransactionContext, FConcertTransactionFinalizedEvent::StaticStruct(), &TransactionEvent.Transaction)
```

<a id="sym-144158"></a>

## FConcertClientTransactionManager::ReplayTransactions

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 123 · function

```
void FConcertClientTransactionManager::ReplayTransactions(const FName InPackageName)
```

AST · строки 123–162

```
125 Объявляет — TArray<int64> LiveTransactionEventIds;
126 Вызывает LiveSession->GetSessionDatabase().GetLiveTransactionEventIdsForPackage(InPackageName, LiveTransactionEventIds)
128 Если (LiveTransactionEventIds.Num() > 0)
130   Объявляет — FScopedSlowTask SlowTask(LiveTransactionEventIds.Num(), FText::Format(LOCTEXT("ReplayingTransactionsForPackageFmt", "Replaying Transactions for {0}..."), FText::FromName(InPackageName)));
131   Вызывает SlowTask.MakeDialogDelayed(1.0f)
133   Объявляет — FPendingTransactionToProcessContext TransactionContext;
134   Записывает в TransactionContext.bIsRequired значение true
135   Вызывает TransactionContext.PackagesToProcess.Add(InPackageName)
137   Объявляет — int64 PackageEventId = 0;
138   Вызывает LiveSession->GetSessionDatabase().GetPackageHeadEventFromName(InPackageName, PackageEventId)
140   Объявляет — FConcertSyncActivity PackageActivity;
141   Вызывает LiveSession->GetSessionDatabase().GetActivityForEvent(PackageEventId, EConcertSyncActivityEventType::Package, PackageActivity)
143   Объявляет — FConcertSyncTransactionEvent TransactionEvent;
144   Перебор — for (int64 TransactionEventId : LiveTransactionEventIds)
146     Объявляет — FConcertSyncActivity TransactionActivity;
147     Вызывает LiveSession->GetSessionDatabase().GetActivityForEvent(TransactionEventId, EConcertSyncActivityEventType::Transaction, TransactionActivity)
148     Если (TransactionActivity.ActivityId > PackageActivity.ActivityId)
150       Вызывает SlowTask.EnterProgressFrame(1.0f, FText::Format( LOCTEXT("ReplayingTransactionForPackageFmt", "Replaying Transaction {0} for {1}"), TransactionEventId, FText::FromName(InPackageName)))
155       Если (LiveSession->GetSessionDatabase().GetTransactionEvent(TransactionEventId, TransactionEvent))
157         Вызывает PendingTransactionsToProcess.Emplace(TransactionContext, FConcertTransactionFinalizedEvent::StaticStruct(), &TransactionEvent.Transaction)
```

<a id="sym-144159"></a>

## FConcertClientTransactionManager::HandleRemoteTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 164 · function

```
void FConcertClientTransactionManager::HandleRemoteTransaction(const FGuid & InSourceEndpointId,const int64 InTransactionEventId,const bool bApply)
```

AST · строки 164–184

```
167 Если (InSourceEndpointId == LiveSession->GetSession().GetSessionClientEndpointId())
169   Завершает вызов без значения
172 Если (!bApply)
174   Завершает вызов без значения
177 Объявляет — FConcertSyncTransactionEvent TransactionEvent;
178 Если (LiveSession->GetSessionDatabase().GetTransactionEvent(InTransactionEventId, TransactionEvent))
180   Объявляет — FPendingTransactionToProcessContext TransactionContext;
181   Записывает в TransactionContext.bIsRequired значение true
182   Вызывает PendingTransactionsToProcess.Emplace(TransactionContext, FConcertTransactionFinalizedEvent::StaticStruct(), &TransactionEvent.Transaction)
```

<a id="sym-144160"></a>

## FConcertClientTransactionManager::ProcessPending

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 186 · function

```
void FConcertClientTransactionManager::ProcessPending()
```

AST · строки 186–214

```
188 Если (PendingTransactionsToProcess.Num() > 0)
190   Если (CanProcessTransactionEvent())
192     Цикл — for (auto It = PendingTransactionsToProcess.CreateIterator(); It; ++It)
195       Объявляет — FPendingTransactionToProcess PendingTransaction = MoveTemp(*It);
196       Вызывает ProcessTransactionEvent(PendingTransaction.Context, PendingTransaction.EventData)
197       Вызывает It.RemoveCurrent()
200   Иначе
202     Вызывает PendingTransactionsToProcess.RemoveAll([](const FPendingTransactionToProcess& PendingTransaction) { return !PendingTransaction.Context.bIsRequired; })
209 Если (CanSendTransactionEvents())
211   Вызывает SendPendingTransactionEvents()
```

<a id="sym-144161"></a>

## FConcertClientTransactionManager::ProcessPending::__anon88610cfd0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 203 · function

```
FConcertClientTransactionManager::ProcessPending::__anon88610cfd0202(const FPendingTransactionToProcess& PendingTransaction)
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — []
204 Возвращает !PendingTransaction.Context.bIsRequired
```

<a id="sym-144162"></a>

## FConcertClientTransactionManager::HandleTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 217 · function

```
void FConcertClientTransactionManager::HandleTransactionEvent(const FConcertSessionContext & InEventContext,const EventType & InEvent)
```

AST · строки 217–225

```
219 Операция — static_assert(TIsDerivedFrom<EventType, FConcertTransactionEventBase>::IsDerived, "HandleTransactionEvent can only be used with types deriving from FConcertTransactionEventBase");
221 Объявляет — FPendingTransactionToProcessContext TransactionContext;
222 Записывает в TransactionContext.bIsRequired значение EnumHasAnyFlags(InEventContext.MessageFlags, EConcertMessageFlags::ReliableOrdered)
224 Вызывает PendingTransactionsToProcess.Emplace(TransactionContext, EventType::StaticStruct(), &InEvent)
```

<a id="sym-144163"></a>

## FConcertClientTransactionManager::HandleTransactionRejectedEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 227 · function

```
void FConcertClientTransactionManager::HandleTransactionRejectedEvent(const FConcertSessionContext & InEventContext,const FConcertTransactionRejectedEvent & InEvent)
```

AST · строки 227–289

```
229 Ветка препроцессора — #if WITH_EDITOR
230   Объявляет — UTransBuffer* TransBuffer = GUnrealEd ? Cast<UTransBuffer>(GUnrealEd->Trans) : nullptr;
231   Если (TransBuffer == nullptr)
233     Завершает вызов без значения
237   Объявляет — IConcertClientTransactionBridge::FScopedIgnoreLocalTransaction IgnoreLocalTransaction(*TransactionBridge);
238   Объявляет — bool bOrigSquelchTransactionNotification = GEditor && GEditor->bSquelchTransactionNotification;
239   Если (GEditor)
241     Записывает в GEditor->bSquelchTransactionNotification значение true
245   Если (GUndo && GUndo->GetContext().TransactionId == InEvent.TransactionId)
249     Вызывает ensureMsgf(false, TEXT("Received a Concert undo request for an ongoing transaction."))
250     Вызывает TransBuffer->End()
251     Вызывает TransBuffer->Undo(false)
254   Иначе
256     Объявляет — int32 ReversedQueueIndex = TransBuffer->FindTransactionIndex(InEvent.TransactionId);
257     Если (ReversedQueueIndex != INDEX_NONE)
259       Записывает в ReversedQueueIndex значение TransBuffer->GetQueueLength() - TransBuffer->GetUndoCount() - ReversedQueueIndex
260       Объявляет — int32 UndoCount = 0;
263       Если (ReversedQueueIndex > 0)
265         Цикл с условием — while (UndoCount < ReversedQueueIndex)
267           Вызывает TransBuffer->Undo()
268           Операция — ++UndoCount
272       Иначе
274         Записывает в ReversedQueueIndex значение -ReversedQueueIndex + 1
275         Цикл с условием — while (UndoCount < ReversedQueueIndex)
277           Вызывает TransBuffer->Redo()
278           Операция — ++UndoCount
284   Если (GEditor)
286     Записывает в GEditor->bSquelchTransactionNotification значение bOrigSquelchTransactionNotification
```

<a id="sym-144164"></a>

## FConcertClientTransactionManager::NotifyUserOfSendConflict

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 291 · function

```
void FConcertClientTransactionManager::NotifyUserOfSendConflict(const FConcertConflictDescriptionBase & ConflictDescription)
```

AST · строки 291–294

```
293 Вызывает TransactionBridge->OnConflictResolutionForPendingSend().Broadcast(ConflictDescription)
```

<a id="sym-144165"></a>

## FConcertClientTransactionManager::CanProcessTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 296 · function

```
bool FConcertClientTransactionManager::CanProcessTransactionEvent() const
```

AST · строки 296–300

```
298 Объявляет — const bool bIsSuspended = LiveSession->GetSession().GetSendReceiveState() == EConcertSendReceiveState::SendOnly;
299 Возвращает TransactionBridge->CanApplyRemoteTransaction() && !bIsSuspended
```

<a id="sym-144166"></a>

## FConcertClientTransactionManager::CanSendTransactionEvents

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 302 · function

```
bool FConcertClientTransactionManager::CanSendTransactionEvents() const
```

AST · строки 302–306

```
304 Объявляет — const bool bCanSend = LiveSession->GetSession().GetSendReceiveState() != EConcertSendReceiveState::ReceiveOnly;
305 Возвращает bCanSend
```

<a id="sym-144167"></a>

## FConcertClientTransactionManager::ProcessTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 308 · function

```
void FConcertClientTransactionManager::ProcessTransactionEvent(const FPendingTransactionToProcessContext & InContext,const FStructOnScope & InEvent)
```

AST с фрагментами · строки 308–327

```
310 Объявляет — const FConcertTransactionEventBase& TransactionEvent = *(const FConcertTransactionEventBase*)InEvent.GetStructMemory();
311 Если (!ShouldProcessTransactionEvent(TransactionEvent, InContext.bIsRequired))
313   Вызывает UE_LOGF(LogConcert, VeryVerbose, "Dropping transaction for '%ls' (index %d) as it arrived out-of-order", *TransactionEvent.TransactionId.ToString(), TransactionEvent.TransactionUpdateIndex)
314   Завершает вызов без значения
317 Операция — #define PROCESS_OBJECT_UPDATE_EVENT(EventName) \ if (InEvent.GetStruct() == FConcert##EventName::StaticStruct()) \ { \ return Process##EventName(InContext, static_cast<const FConcert##EventName&>(TransactionEvent)); \ }
323 Вызывает PROCESS_OBJECT_UPDATE_EVENT(TransactionFinalizedEvent)
324 Вызывает PROCESS_OBJECT_UPDATE_EVENT(TransactionSnapshotEvent)
326 Операция — #undef PROCESS_OBJECT_UPDATE_EVENT
```

<a id="sym-144168"></a>

## FConcertConflictDescriptionAggregate::AddObjectRemoved

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 329 · function

```
void FConcertConflictDescriptionAggregate::AddObjectRemoved(const FConcertObjectId & ObjectIdRemoved)
```

AST · строки 329–334

```
331 Вызывает UE_LOGF(LogConcert, Warning, "Object %ls conflicts with in-bound transaction and has been removed}.", *ObjectIdRemoved.ObjectName.ToString())
333 Вызывает ObjectsRemoved.Add(ObjectIdRemoved)
```

<a id="sym-144169"></a>

## FConcertConflictDescriptionAggregate::AddObjectRenamed

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 336 · function

```
void FConcertConflictDescriptionAggregate::AddObjectRenamed(const FConcertObjectId & OldObjectId,const FConcertObjectId & NewObjectId)
```

AST · строки 336–345

```
338 Если (!ConcertSyncClientUtil::ObjectIdsMatch(OldObjectId, NewObjectId) && OldObjectId.ObjectName.ToString() != NewObjectId.ObjectName.ToString())
341   Вызывает UE_LOGF(LogConcert, Warning, "Object %ls conflicts with in-bound transaction and has been renamed to %ls.", *OldObjectId.ObjectName.ToString(), *NewObjectId.ObjectName.ToString())
343   Вызывает ObjectsRenamed.Add({OldObjectId,NewObjectId})
```

<a id="sym-144170"></a>

## FConcertConflictDescriptionAggregate::GetConflictTitle

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 347 · function

```
FText FConcertConflictDescriptionAggregate::GetConflictTitle() const
```

AST · строки 347–352

```
349 Возвращает FText::Format( LOCTEXT("TransactionConflict", "Inbound transaction conflicts with transactions for pending send. Renamed {0} objects and removed {1} objects."), ObjectsRenamed.Num(), ObjectsRemoved.Num())
```

<a id="sym-144171"></a>

## FConcertConflictDescriptionAggregate::GetConflictDetails

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 354 · function

```
FText FConcertConflictDescriptionAggregate::GetConflictDetails() const
```

AST · строки 354–377

```
356 Объявляет — FTextBuilder RunningTextObject;
357 Если (ObjectsRemoved.Num())
359   Вызывает RunningTextObject.AppendLine(LOCTEXT("TransactionConflictRemovedObjects", "Removed Objects:"))
360   Перебор — for (const FConcertObjectId& RemovedObject : ObjectsRemoved)
362     Вызывает RunningTextObject.AppendLine(FText::FromString(RemovedObject.ObjectName.ToString()))
366 Если (ObjectsRenamed.Num())
368   Вызывает RunningTextObject.AppendLine(LOCTEXT("TransactionConflictRenamedObjects", "Renamed Objects:"))
369   Перебор — for (const TPair<FConcertObjectId, FConcertObjectId>& Item : ObjectsRenamed)
371     Вызывает RunningTextObject.AppendLineFormat(LOCTEXT("ConflictRenamedObject", "{0} -> {1}"), FText::FromString(Item.Get<0>().ObjectName.ToString()), FText::FromString(Item.Get<1>().ObjectName.ToString()))
376 Возвращает RunningTextObject.ToText()
```

<a id="sym-144172"></a>

## UE::ConcertClientTransactionManager::Private::GetRealObjectToRename

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 389 · function

```
UObject * UE::ConcertClientTransactionManager::Private::GetRealObjectToRename(UObject * InObject)
```

AST · строки 389–407

```
391 Объявляет — auto IsAValidForRename = [](UObject* Obj) { return IsValid(Obj) && (Obj->IsA<AActor>() || Obj->IsA<UActorComponent>()); };
395 Если (IsAValidForRename(InObject))
397   Если (const UActorComponent* Component = Cast<UActorComponent>(InObject))
399     Если (IsAValidForRename(Component->GetOwner()))
401       Возвращает Component->GetOwner()
404   Возвращает InObject
406 Возвращает nullptr
```

<a id="sym-144173"></a>

## UE::ConcertClientTransactionManager::Private::GetRealObjectToRename::__anon88610cfd0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 392 · function

```
UE::ConcertClientTransactionManager::Private::GetRealObjectToRename::__anon88610cfd0302(UObject* Obj)
```

Лямбда AST · строки 392–394

```
391 Захват лямбды — []
393 Возвращает IsValid(Obj) && (Obj->IsA<AActor>() || Obj->IsA<UActorComponent>())
```

<a id="sym-144174"></a>

## UE::ConcertClientTransactionManager::Private::MakeObjectUniqueToAvoidCollision

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 425 · function

```
void UE::ConcertClientTransactionManager::Private::MakeObjectUniqueToAvoidCollision(UObject * InObject)
```

AST · строки 425–429

```
427 Объявляет — FString NewName = InObject->GetFName().ToString() + FGuid::NewGuid().ToString(EGuidFormats::Short);
428 Вызывает InObject->Rename(*NewName, nullptr, REN_NonTransactional)
```

<a id="sym-144175"></a>

## UE::ConcertClientTransactionManager::Private::RenameObjectsToAvoidCollision

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 435 · function

```
FRenameObjectResult UE::ConcertClientTransactionManager::Private::RenameObjectsToAvoidCollision(const FConcertObjectId & InObjectIdToRename)
```

AST · строки 435–461

```
437 Объявляет — UObject* ObjectToRename = ConcertSyncClientUtil::GetObject(InObjectIdToRename, FName(), FName(), FName(), FSoftObjectPath(), false).Obj;
439 Если (!IsValid(ObjectToRename))
441   Возвращает {InObjectIdToRename}
444 Объявляет — UObject* TargetObjectToRename = GetRealObjectToRename(ObjectToRename);
445 Если (TargetObjectToRename)
447   Объявляет — FConcertObjectId TargetObjectId(TargetObjectToRename);
448   Вызывает MakeObjectUniqueToAvoidCollision(TargetObjectToRename)
449   Если (ObjectToRename != TargetObjectToRename)
451     Возвращает {InObjectIdToRename, FConcertObjectId(ObjectToRename), TargetObjectId, FConcertObjectId(TargetObjectToRename)}
454   Иначе
456     Возвращает {InObjectIdToRename, FConcertObjectId(ObjectToRename)}
460 Возвращает {}
```

<a id="sym-144176"></a>

## FConcertClientTransactionManager::FixupObjectIdsInPendingSend

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 464 · function

```
void FConcertClientTransactionManager::FixupObjectIdsInPendingSend(const FConcertObjectId & OldObjectId,const FConcertObjectId & NewObjectId,FConcertConflictDescriptionAggregate & ConflictAggregate)
```

AST · строки 464–524

```
468 Если (!OldObjectId.IsValid())
470   Завершает вызов без значения
473 Объявляет — auto FixNames = [&OldObjectId, &NewObjectId](FPendingTransactionToSend* ToSend) { if (!ToSend) { return; } for (FConcertExportedObject& ExportedObject : ToSend->FinalizedData.FinalizedObjectUpdates) { if (ConcertSyncClientUtil::ObjectIdsMatch(ExportedObject.ObjectId,OldObjectId)) { ExportedObject.ObjectId = NewObjectId; } } };
488 Объявляет — TSet<FGuid>* TransactionsWithObject = NameLookupForPendingTransactionsToSend.Find(OldObjectId);
490 Если (!TransactionsWithObject)
492   Завершает вызов без значения
499 Объявляет — const bool bShouldRemove = !NewObjectId.IsValid();
500 Если (bShouldRemove)
502   Вызывает ConflictAggregate.AddObjectRemoved(OldObjectId)
503   Перебор — for (const FGuid& Guid : *TransactionsWithObject)
505     Вызывает RemovePendingToSend(Guid)
508 Иначе
510   Вызывает ConflictAggregate.AddObjectRenamed(OldObjectId, NewObjectId)
511   Перебор — for (const FGuid& Guid : *TransactionsWithObject)
513     Вызывает FixNames(PendingTransactionsToSend.Find(Guid))
517 Если (!bShouldRemove)
520   Вызывает NameLookupForPendingTransactionsToSend.Add(NewObjectId, *TransactionsWithObject)
523 Вызывает NameLookupForPendingTransactionsToSend.Remove(OldObjectId)
```

<a id="sym-144177"></a>

## FConcertClientTransactionManager::FixupObjectIdsInPendingSend::__anon88610cfd0402

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 474 · function

```
FConcertClientTransactionManager::FixupObjectIdsInPendingSend::__anon88610cfd0402(FPendingTransactionToSend* ToSend)
```

Лямбда AST · строки 474–486

```
473 Захват лямбды — [&OldObjectId, &NewObjectId]
475 Если (!ToSend)
477   Завершает вызов без значения
479 Перебор — for (FConcertExportedObject& ExportedObject : ToSend->FinalizedData.FinalizedObjectUpdates)
481   Если (ConcertSyncClientUtil::ObjectIdsMatch(ExportedObject.ObjectId,OldObjectId))
483     Записывает в ExportedObject.ObjectId значение NewObjectId
```

<a id="sym-144178"></a>

## FConcertClientTransactionManager::CheckEventForSendConflicts

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 526 · function

```
void FConcertClientTransactionManager::CheckEventForSendConflicts(const FConcertTransactionFinalizedEvent & InEvent)
```

AST · строки 526–590

```
528 Если (CanSendTransactionEvents())
530   Завершает вызов без значения
533 Объявляет — auto IsObjectCreated = [this](const FGuid& Id) { if (FPendingTransactionToSend* PendingToSendPtr = PendingTransactionsToSend.Find(Id)) { for (const FConcertExportedObject& Exported : PendingToSendPtr->FinalizedData.FinalizedObjectUpdates) { if (Exported.ObjectData.bAllowCreate) { return true; } } } return false; };
548 Объявляет — FConcertConflictDescriptionAggregate ConflictAggregate;
549 Объявляет — auto LookupAndFix = [this, &ConflictAggregate, &IsObjectCreated](const FConcertExportedObject& ExportedObject) { const FConcertObjectId& ObjectId = ExportedObject.ObjectId; if (TSet<FGuid>* NamedPrimary = NameLookupForPendingTransactionsToSend.Find(ObjectId)) { // If the object is *new* during our receive only session then we need to go find every instance and // redo the references. if (Algo::AnyOf(*NamedPrimary, IsObjectCreated)) { // This exported object is from a create. Therefore the conflict was from a create. // fixup the conflict by renaming the object. // UE::ConcertClientTransactionManager::Private::FRenameObjectResult Result = UE::ConcertClientTransactionManager::Private::RenameObjectsToAvoidCollision(ObjectId); FixupObjectIdsInPendingSend(Result.OldParentObjectId, Result.NewParentObjectId, ConflictAggregate); FixupObjectIdsInPendingSend(Result.OldObjectId, Result.NewObjectId, ConflictAggregate); } else { // Otherwise designate this change has a conflict and must be dropped from the pending list. // TODO UE-170906: We can improve this by using the serialization routines to per-property diff. // ConflictAggregate.AddObjectRemoved(ObjectId); for (const FGuid Id : *NamedPrimary) { RemovePendingToSend(Id); } NameLookupForPendingTransactionsToSend.Remove(ObjectId); } } };
582 Перебор — for (const FConcertExportedObject& ExportedObject : InEvent.ExportedObjects)
584   Вызывает LookupAndFix(ExportedObject)
586 Если (ConflictAggregate.HasAnyResults())
588   Вызывает NotifyUserOfSendConflict(ConflictAggregate)
```

<a id="sym-144179"></a>

## FConcertClientTransactionManager::CheckEventForSendConflicts::__anon88610cfd0502

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 534 · function

```
FConcertClientTransactionManager::CheckEventForSendConflicts::__anon88610cfd0502(const FGuid& Id)
```

Лямбда AST · строки 534–546

```
533 Захват лямбды — [this]
535 Если (FPendingTransactionToSend* PendingToSendPtr = PendingTransactionsToSend.Find(Id))
537   Перебор — for (const FConcertExportedObject& Exported : PendingToSendPtr->FinalizedData.FinalizedObjectUpdates)
539     Если (Exported.ObjectData.bAllowCreate)
541       Возвращает true
545 Возвращает false
```

<a id="sym-144180"></a>

## FConcertClientTransactionManager::CheckEventForSendConflicts::__anon88610cfd0602

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 550 · function

```
FConcertClientTransactionManager::CheckEventForSendConflicts::__anon88610cfd0602(const FConcertExportedObject& ExportedObject)
```

Лямбда AST · строки 550–579

```
549 Захват лямбды — [this, &ConflictAggregate, &IsObjectCreated]
551 Объявляет — const FConcertObjectId& ObjectId = ExportedObject.ObjectId;
552 Если (TSet<FGuid>* NamedPrimary = NameLookupForPendingTransactionsToSend.Find(ObjectId))
556   Если (Algo::AnyOf(*NamedPrimary, IsObjectCreated))
561     Объявляет — UE::ConcertClientTransactionManager::Private::FRenameObjectResult Result = UE::ConcertClientTransactionManager::Private::RenameObjectsToAvoidCollision(ObjectId);
563     Вызывает FixupObjectIdsInPendingSend(Result.OldParentObjectId, Result.NewParentObjectId, ConflictAggregate)
564     Вызывает FixupObjectIdsInPendingSend(Result.OldObjectId, Result.NewObjectId, ConflictAggregate)
566   Иначе
571     Вызывает ConflictAggregate.AddObjectRemoved(ObjectId)
572     Перебор — for (const FGuid Id : *NamedPrimary)
574       Вызывает RemovePendingToSend(Id)
576     Вызывает NameLookupForPendingTransactionsToSend.Remove(ObjectId)
```

<a id="sym-144181"></a>

## FConcertClientTransactionManager::ProcessTransactionFinalizedEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 592 · function

```
void FConcertClientTransactionManager::ProcessTransactionFinalizedEvent(const FPendingTransactionToProcessContext & InContext,const FConcertTransactionFinalizedEvent & InEvent)
```

AST · строки 592–601

```
594 Объявляет — const FConcertSessionVersionInfo* VersionInfo = LiveSession->GetSession().GetSessionInfo().VersionInfos.IsValidIndex(InEvent.VersionIndex) ? &LiveSession->GetSession().GetSessionInfo().VersionInfos[InEvent.VersionIndex] : nullptr;
595 Объявляет — FConcertLocalIdentifierTable LocalIdentifierTable(InEvent.LocalIdentifierState);
596 Вызывает TransactionBridge->OnApplyTransaction().Broadcast(ETransactionNotification::Begin, /*bIsSnapshot*/ false)
597 Вызывает CheckEventForSendConflicts(InEvent)
598 Вызывает TransactionBridge->ApplyRemoteTransaction(InEvent, VersionInfo, InContext.PackagesToProcess, &LocalIdentifierTable, /*bIsSnapshot*/false)
600 Вызывает TransactionBridge->OnApplyTransaction().Broadcast(ETransactionNotification::End, /*bIsSnapshot*/ false)
```

<a id="sym-144182"></a>

## FConcertClientTransactionManager::ProcessTransactionSnapshotEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 603 · function

```
void FConcertClientTransactionManager::ProcessTransactionSnapshotEvent(const FPendingTransactionToProcessContext & InContext,const FConcertTransactionSnapshotEvent & InEvent)
```

AST · строки 603–609

```
605 Объявляет — const FConcertSessionVersionInfo* VersionInfo = LiveSession->GetSession().GetSessionInfo().VersionInfos.IsValidIndex(InEvent.VersionIndex) ? &LiveSession->GetSession().GetSessionInfo().VersionInfos[InEvent.VersionIndex] : nullptr;
606 Вызывает TransactionBridge->OnApplyTransaction().Broadcast(ETransactionNotification::Begin, /*bIsSnapshot*/ true)
607 Вызывает TransactionBridge->ApplyRemoteTransaction(InEvent, VersionInfo, InContext.PackagesToProcess, nullptr, /*bIsSnapshot*/true)
608 Вызывает TransactionBridge->OnApplyTransaction().Broadcast(ETransactionNotification::End, /*bIsSnapshot*/ true)
```

<a id="sym-144183"></a>

## FConcertClientTransactionManager::HandleLocalTransactionCommon

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 612 · function

```
FConcertClientTransactionManager::FPendingTransactionToSend & FConcertClientTransactionManager::HandleLocalTransactionCommon(const FConcertClientLocalTransactionCommonData & InCommonData,const TArray<FConcertExportedObject> & ObjectUpdates)
```

AST · строки 612–623

```
616 Объявляет — FPendingTransactionToSend* PendingTransactionPtr = PendingTransactionsToSend.Find(InCommonData.OperationId);
617 Если (PendingTransactionPtr)
619   Записывает в PendingTransactionPtr->CommonData значение InCommonData
620   Возвращает *PendingTransactionPtr
622 Возвращает AddPendingToSend(InCommonData, ObjectUpdates)
```

<a id="sym-144184"></a>

## FConcertClientTransactionManager::AddPendingToSend

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 626 · function

```
FConcertClientTransactionManager::FPendingTransactionToSend & FConcertClientTransactionManager::AddPendingToSend(const FConcertClientLocalTransactionCommonData & InCommonData,const TArray<FConcertExportedObject> & ObjectUpdates)
```

AST · строки 626–651

```
630 Вызывает PendingTransactionsToSendOrder.Add(InCommonData.OperationId)
631 Если (!CanSendTransactionEvents())
633   Объявляет — UObject* PrimaryObject = InCommonData.PrimaryObject.Get();
634   Если (PrimaryObject)
636     Объявляет — FConcertObjectId Id(PrimaryObject);
637     Объявляет — TSet<FGuid>& NamedLookupGuids = NameLookupForPendingTransactionsToSend.FindOrAdd(Id);
638     Вызывает NamedLookupGuids.Add(InCommonData.OperationId)
640   Перебор — for (const FConcertExportedObject& Exported : ObjectUpdates)
642     Объявляет — TSet<FGuid>& NamedLookupGuids = NameLookupForPendingTransactionsToSend.FindOrAdd(Exported.ObjectId);
643     Вызывает NamedLookupGuids.Add(InCommonData.OperationId)
646 Иначе
648   Вызывает NameLookupForPendingTransactionsToSend.Reset()
650 Возвращает PendingTransactionsToSend.Emplace(InCommonData.OperationId, InCommonData)
```

<a id="sym-144185"></a>

## FConcertClientTransactionManager::RemovePendingToSend

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 654 · function

```
void FConcertClientTransactionManager::RemovePendingToSend(const FGuid & InGuid)
```

AST · строки 654–661

```
656 Если (FPendingTransactionToSend* PendingToSend = PendingTransactionsToSend.Find(InGuid))
658   Вызывает LiveSession->GetSession().GetSequencedEventManager().RemoveSequencedEvent(PendingToSend->SequencedEvent)
659   Вызывает PendingTransactionsToSend.Remove(InGuid)
```

<a id="sym-144186"></a>

## FConcertClientTransactionManager::RemovePendingToSend

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 663 · function

```
void FConcertClientTransactionManager::RemovePendingToSend(const FConcertClientLocalTransactionCommonData & InCommonData)
```

AST · строки 663–678

```
665 Вызывает RemovePendingToSend(InCommonData.OperationId)
666 Если (!CanSendTransactionEvents())
668   Если (UObject* PrimaryObject = InCommonData.PrimaryObject.Get())
670     Объявляет — FConcertObjectId Id(PrimaryObject);
671     Объявляет — TSet<FGuid>* NamedLookupForObjects = NameLookupForPendingTransactionsToSend.Find(Id);
672     Если (NamedLookupForObjects)
674       Вызывает NamedLookupForObjects->Remove(InCommonData.OperationId)
```

<a id="sym-144187"></a>

## FConcertClientTransactionManager::HandleLocalTransactionSnapshot

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 680 · function

```
void FConcertClientTransactionManager::HandleLocalTransactionSnapshot(const FConcertClientLocalTransactionCommonData & InCommonData,const FConcertClientLocalTransactionSnapshotData & InSnapshotData)
```

AST · строки 680–739

```
682 Если (!CanSendTransactionEvents())
685   Завершает вызов без значения
688 Если (InCommonData.bIsExcluded)
692   Вызывает RemovePendingToSend(InCommonData)
693   Завершает вызов без значения
696 Объявляет — FPendingTransactionToSend& PendingTransaction = HandleLocalTransactionCommon(InCommonData, InSnapshotData.SnapshotObjectUpdates);
697 Если (PendingTransaction.SnapshotData.SnapshotObjectUpdates.Num() == 0)
699   Записывает в PendingTransaction.SnapshotData значение InSnapshotData
701 Иначе
704   Перебор — for (const FConcertExportedObject& SnapshotObjectUpdate : InSnapshotData.SnapshotObjectUpdates)
707     Объявляет — FConcertExportedObject* ObjectUpdatePtr = PendingTransaction.SnapshotData.SnapshotObjectUpdates.FindByPredicate([&SnapshotObjectUpdate](FConcertExportedObject& ObjectUpdate) { return ConcertSyncClientUtil::ObjectIdsMatch(SnapshotObjectUpdate.ObjectId, ObjectUpdate.ObjectId); });
711     Если (ObjectUpdatePtr)
714       Записывает в ObjectUpdatePtr->SerializedAnnotationData значение SnapshotObjectUpdate.SerializedAnnotationData
717       Перебор — for (const FConcertSerializedPropertyData& SnapshotPropertyData : SnapshotObjectUpdate.PropertyDatas)
719         Объявляет — FConcertSerializedPropertyData* PropertyDataPtr = ObjectUpdatePtr->PropertyDatas.FindByPredicate([&SnapshotPropertyData](FConcertSerializedPropertyData& PropertyData) { return SnapshotPropertyData.PropertyName == PropertyData.PropertyName; });
723         Если (PropertyDataPtr)
725           Записывает в PropertyDataPtr->SerializedData значение SnapshotPropertyData.SerializedData
727         Иначе
729           Вызывает ObjectUpdatePtr->PropertyDatas.Add(SnapshotPropertyData)
733     Иначе
735       Вызывает PendingTransaction.SnapshotData.SnapshotObjectUpdates.Add(SnapshotObjectUpdate)
```

<a id="sym-144188"></a>

## FConcertClientTransactionManager::HandleLocalTransactionSnapshot::__anon88610cfd0702

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 708 · function

```
FConcertClientTransactionManager::HandleLocalTransactionSnapshot::__anon88610cfd0702(FConcertExportedObject& ObjectUpdate)
```

Лямбда AST · строки 708–710

```
707 Захват лямбды — [&SnapshotObjectUpdate]
709 Возвращает ConcertSyncClientUtil::ObjectIdsMatch(SnapshotObjectUpdate.ObjectId, ObjectUpdate.ObjectId)
```

<a id="sym-144189"></a>

## FConcertClientTransactionManager::HandleLocalTransactionSnapshot::__anon88610cfd0802

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 720 · function

```
FConcertClientTransactionManager::HandleLocalTransactionSnapshot::__anon88610cfd0802(FConcertSerializedPropertyData& PropertyData)
```

Лямбда AST · строки 720–722

```
719 Захват лямбды — [&SnapshotPropertyData]
721 Возвращает SnapshotPropertyData.PropertyName == PropertyData.PropertyName
```

<a id="sym-144190"></a>

## FConcertClientTransactionManager::HandleLocalTransactionFinalized

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 741 · function

```
void FConcertClientTransactionManager::HandleLocalTransactionFinalized(const FConcertClientLocalTransactionCommonData & InCommonData,const FConcertClientLocalTransactionFinalizedData & InFinalizedData)
```

AST · строки 741–767

```
743 Если (InCommonData.bIsExcluded || InFinalizedData.FinalizedObjectUpdates.Num() == 0)
746   Вызывает RemovePendingToSend(InCommonData)
747   Завершает вызов без значения
750 Если (InFinalizedData.bWasCanceled)
753   Объявляет — FPendingTransactionToSend* PendingTransactionPtr = PendingTransactionsToSend.Find(InCommonData.OperationId);
754   Если (PendingTransactionPtr && PendingTransactionPtr->LastSnapshotTimeSeconds == 0.0)
758     Вызывает RemovePendingToSend(InCommonData)
759     Завершает вызов без значения
763 Объявляет — FPendingTransactionToSend& PendingTransaction = HandleLocalTransactionCommon(InCommonData, InFinalizedData.FinalizedObjectUpdates);
764 Записывает в PendingTransaction.FinalizedData значение InFinalizedData
765 Записывает в PendingTransaction.bIsFinalized значение true
766 Записывает в PendingTransaction.SequencedEvent значение LiveSession->GetSession().GetSequencedEventManager().AddSequencedCustomEvent()
```

<a id="sym-144191"></a>

## FConcertClientTransactionManager::SendTransactionFinalizedEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 769 · function

```
void FConcertClientTransactionManager::SendTransactionFinalizedEvent(const FGuid & InTransactionId,const FGuid & InOperationId,UObject * InPrimaryObject,const TArray<FName> & InModifiedPackages,const TArray<FConcertExportedObject> & InObjectUpdates,const FConcertLocalIdentifierTable & InLocalIdentifierTable,const FConcertSequencedCustomEvent & SequenceId,const FText & InTitle)
```

AST · строки 769–779

```
771 Объявляет — FConcertTransactionFinalizedEvent TransactionFinalizedEvent;
772 Вызывает FillTransactionEvent(InTransactionId, InOperationId, InModifiedPackages, TransactionFinalizedEvent)
773 Записывает в TransactionFinalizedEvent.PrimaryObjectId значение InPrimaryObject ? FConcertObjectId(InPrimaryObject) : FConcertObjectId()
774 Записывает в TransactionFinalizedEvent.ExportedObjects значение InObjectUpdates
775 Вызывает InLocalIdentifierTable.GetState(TransactionFinalizedEvent.LocalIdentifierState)
776 Записывает в TransactionFinalizedEvent.Title значение InTitle
778 Вызывает LiveSession->GetSession().SendCustomEvent(TransactionFinalizedEvent, LiveSession->GetSession().GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered, SequenceId)
```

<a id="sym-144192"></a>

## FConcertClientTransactionManager::SendTransactionSnapshotEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 781 · function

```
void FConcertClientTransactionManager::SendTransactionSnapshotEvent(const FGuid & InTransactionId,const FGuid & InOperationId,UObject * InPrimaryObject,const TArray<FName> & InModifiedPackages,const TArray<FConcertExportedObject> & InObjectUpdates)
```

AST · строки 781–791

```
783 Вызывает check(EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::ShouldSendTransactionSnapshots))
785 Объявляет — FConcertTransactionSnapshotEvent TransactionSnapshotEvent;
786 Вызывает FillTransactionEvent(InTransactionId, InOperationId, InModifiedPackages, TransactionSnapshotEvent)
787 Записывает в TransactionSnapshotEvent.PrimaryObjectId значение InPrimaryObject ? FConcertObjectId(InPrimaryObject) : FConcertObjectId()
788 Записывает в TransactionSnapshotEvent.ExportedObjects значение InObjectUpdates
790 Вызывает LiveSession->GetSession().SendCustomEvent(TransactionSnapshotEvent, LiveSession->GetSession().GetSessionServerEndpointId(), EConcertMessageFlags::None)
```

<a id="sym-144193"></a>

## FConcertClientTransactionManager::SendPendingTransactionEvents

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 793 · function

```
void FConcertClientTransactionManager::SendPendingTransactionEvents()
```

AST · строки 793–860

```
795 Объявляет — const double SnapshotEventDelaySeconds = 1.0 / FMath::Max(GetDefault<UConcertSyncConfig>()->SnapshotTransactionsPerSecond, KINDA_SMALL_NUMBER);
797 Объявляет — const double CurrentTimeSeconds = FPlatformTime::Seconds();
799 Цикл — for (auto PendingTransactionsToSendOrderIter = PendingTransactionsToSendOrder.CreateIterator(); PendingTransactionsToSendOrderIter; ++PendingTransactionsToSendOrderIter)
801   Объявляет — FPendingTransactionToSend* PendingTransactionPtr = PendingTransactionsToSend.Find(*PendingTransactionsToSendOrderIter);
802   Если (!PendingTransactionPtr)
805     Вызывает PendingTransactionsToSendOrderIter.RemoveCurrent()
806     Переходит к следующей итерации — continue;
810   Если (!PendingTransactionPtr->CommonData.bIsExcluded)
812     Объявляет — UObject* PrimaryObject = PendingTransactionPtr->CommonData.PrimaryObject.Get(/*bEvenIfPendingKill*/true);
813     Если (PendingTransactionPtr->bIsFinalized)
816       Если (PendingTransactionPtr->FinalizedData.FinalizedObjectUpdates.Num() > 0)
818         Вызывает SendTransactionFinalizedEvent( PendingTransactionPtr->CommonData.TransactionId, PendingTransactionPtr->CommonData.OperationId, PrimaryObject, PendingTransactionPtr->CommonData.ModifiedPackages, PendingTransactionPtr->FinalizedData.FinalizedObjectUpdates, PendingTransactionPtr->FinalizedData.FinalizedLocalIdentifierTable, PendingTransactionPtr->SequencedEvent, PendingTransactionPtr->CommonData.TransactionTitle )
831       Вызывает RemovePendingToSend(PendingTransactionPtr->CommonData)
832       Вызывает PendingTransactionsToSendOrderIter.RemoveCurrent()
833       Переходит к следующей итерации — continue;
835     Иначе
835       Если (PendingTransactionPtr->SnapshotData.SnapshotObjectUpdates.Num() > 0 && CurrentTimeSeconds > PendingTransactionPtr->LastSnapshotTimeSeconds + SnapshotEventDelaySeconds)
838         Вызывает SendTransactionSnapshotEvent( PendingTransactionPtr->CommonData.TransactionId, PendingTransactionPtr->CommonData.OperationId, PrimaryObject, PendingTransactionPtr->CommonData.ModifiedPackages, PendingTransactionPtr->SnapshotData.SnapshotObjectUpdates )
846         Вызывает PendingTransactionPtr->SnapshotData.SnapshotObjectUpdates.Reset()
847         Записывает в PendingTransactionPtr->LastSnapshotTimeSeconds значение CurrentTimeSeconds
851   Иначе
851     Если (PendingTransactionPtr->bIsFinalized)
855       Вызывает RemovePendingToSend(PendingTransactionPtr->CommonData.TransactionId)
856       Вызывает PendingTransactionsToSendOrderIter.RemoveCurrent()
857       Переходит к следующей итерации — continue;
```

<a id="sym-144194"></a>

## FConcertClientTransactionManager::ShouldProcessTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 862 · function

```
bool FConcertClientTransactionManager::ShouldProcessTransactionEvent(const FConcertTransactionEventBase & InEvent,const bool InIsRequired) const
```

AST · строки 862–891

```
864 Объявляет — const FName TransactionKey = *FString::Printf(TEXT("TransactionManager.TransactionId:%s"), *InEvent.TransactionId.ToString());
866 Объявляет — FConcertScratchpadPtr SenderScratchpad = LiveSession->GetSession().GetClientScratchpad(InEvent.TransactionEndpointId);
867 Если (SenderScratchpad.IsValid())
870   Если (InIsRequired)
872     Вызывает SenderScratchpad->SetValue<uint8>(TransactionKey, InEvent.TransactionUpdateIndex)
873     Возвращает true
877   Если (uint8* TransactionUpdateIndexPtr = LiveSession->GetSession().GetScratchpad()->GetValue<uint8>(TransactionKey))
879     Объявляет — uint8& TransactionUpdateIndex = *TransactionUpdateIndexPtr;
880     Объявляет — const bool bShouldProcess = InEvent.TransactionUpdateIndex >= TransactionUpdateIndex + 1;
881     Записывает в TransactionUpdateIndex значение InEvent.TransactionUpdateIndex
882     Возвращает bShouldProcess
886   Вызывает SenderScratchpad->SetValue<uint8>(TransactionKey, InEvent.TransactionUpdateIndex)
887   Возвращает true
890 Возвращает true
```

<a id="sym-144195"></a>

## FConcertClientTransactionManager::FillTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.cpp, строка 893 · function

```
void FConcertClientTransactionManager::FillTransactionEvent(const FGuid & InTransactionId,const FGuid & InOperationId,const TArray<FName> & InModifiedPackages,FConcertTransactionEventBase & OutEvent) const
```

AST · строки 893–913

```
895 Объявляет — const FName TransactionKey = *FString::Printf(TEXT("TransactionManager.TransactionId:%s"), *InTransactionId.ToString());
897 Записывает в OutEvent.TransactionId значение InTransactionId
898 Записывает в OutEvent.OperationId значение InOperationId
899 Записывает в OutEvent.TransactionEndpointId значение LiveSession->GetSession().GetSessionClientEndpointId()
900 Записывает в OutEvent.VersionIndex значение LiveSession->GetSession().GetSessionInfo().VersionInfos.Num() - 1
901 Записывает в OutEvent.TransactionUpdateIndex значение 0
902 Записывает в OutEvent.ModifiedPackages значение InModifiedPackages
904 Если (uint8* TransactionUpdateIndexPtr = LiveSession->GetSession().GetScratchpad()->GetValue<uint8>(TransactionKey))
906   Объявляет — uint8& TransactionUpdateIndex = *TransactionUpdateIndexPtr;
907   Записывает в OutEvent.TransactionUpdateIndex значение TransactionUpdateIndex++
909 Иначе
911   Вызывает LiveSession->GetSession().GetScratchpad()->SetValue<uint8>(TransactionKey, OutEvent.TransactionUpdateIndex)
```

<a id="sym-144196"></a>

## FConcertConflictDescriptionAggregate::~FConcertConflictDescriptionAggregate

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 20 · prototype

```
FConcertConflictDescriptionAggregate::~FConcertConflictDescriptionAggregate()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-144197"></a>

## FConcertConflictDescriptionAggregate::GetConflictDetails

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 21 · prototype

```
FText FConcertConflictDescriptionAggregate::GetConflictDetails() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144171)

<a id="sym-144198"></a>

## FConcertConflictDescriptionAggregate::GetConflictTitle

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 22 · prototype

```
FText FConcertConflictDescriptionAggregate::GetConflictTitle() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144170)

<a id="sym-144199"></a>

## FConcertConflictDescriptionAggregate::AddObjectRemoved

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 24 · prototype

```
void FConcertConflictDescriptionAggregate::AddObjectRemoved(const FConcertObjectId & ObjectIdRemoved)
```

[Разбор связанной реализации](symbols-0145.md#sym-144168)

<a id="sym-144200"></a>

## FConcertConflictDescriptionAggregate::AddObjectRenamed

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 25 · prototype

```
void FConcertConflictDescriptionAggregate::AddObjectRenamed(const FConcertObjectId & OldObjectId,const FConcertObjectId & NewObjectId)
```

[Разбор связанной реализации](symbols-0145.md#sym-144169)

<a id="sym-144201"></a>

## FConcertConflictDescriptionAggregate::HasAnyResults

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 27 · function

```
bool FConcertConflictDescriptionAggregate::HasAnyResults() const
```

AST · строки 27–30

```
29 Возвращает !ObjectsRemoved.IsEmpty() || !ObjectsRenamed.IsEmpty()
```

<a id="sym-144202"></a>

## FConcertClientTransactionManager::FConcertClientTransactionManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 40 · prototype

```
FConcertClientTransactionManager::FConcertClientTransactionManager(TSharedRef<FConcertSyncClientLiveSession> InLiveSession,IConcertClientTransactionBridge * InTransactionBridge)
```

[Разбор связанной реализации](symbols-0145.md#sym-144152)

<a id="sym-144203"></a>

## FConcertClientTransactionManager::~FConcertClientTransactionManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 41 · prototype

```
FConcertClientTransactionManager::~FConcertClientTransactionManager()
```

[Разбор связанной реализации](symbols-0145.md#sym-144153)

<a id="sym-144204"></a>

## FConcertClientTransactionManager::HasSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 46 · prototype

```
bool FConcertClientTransactionManager::HasSessionChanges() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144154)

Комментарий исходника

```
@return true if there are any packages with live transactions right now.
```

<a id="sym-144205"></a>

## FConcertClientTransactionManager::HasLiveTransactionSupport

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 55 · prototype

```
bool FConcertClientTransactionManager::HasLiveTransactionSupport(class UPackage * InPackage) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144156)

Комментарий исходника

```
Indicate if a particular package is supported for live transactions
based on transaction filters.

@param InPackage The package to check for support.
@return true if the package support live transactions.
```

<a id="sym-144206"></a>

## FConcertClientTransactionManager::ReplayAllTransactions

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 60 · prototype

```
void FConcertClientTransactionManager::ReplayAllTransactions()
```

[Разбор связанной реализации](symbols-0145.md#sym-144157)

Комментарий исходника

```
Called to replay any live transactions for all packages.
```

<a id="sym-144207"></a>

## FConcertClientTransactionManager::ReplayTransactions

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 65 · prototype

```
void FConcertClientTransactionManager::ReplayTransactions(const FName InPackageName)
```

[Разбор связанной реализации](symbols-0145.md#sym-144158)

Комментарий исходника

```
Called to replay live transactions for the given package.
```

<a id="sym-144208"></a>

## FConcertClientTransactionManager::HandleRemoteTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 70 · prototype

```
void FConcertClientTransactionManager::HandleRemoteTransaction(const FGuid & InSourceEndpointId,const int64 InTransactionEventId,const bool bApply)
```

[Разбор связанной реализации](symbols-0145.md#sym-144159)

Комментарий исходника

```
Called to handle a remote transaction being received.
```

<a id="sym-144209"></a>

## FConcertClientTransactionManager::ProcessPending

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 75 · prototype

```
void FConcertClientTransactionManager::ProcessPending()
```

[Разбор связанной реализации](symbols-0145.md#sym-144160)

Комментарий исходника

```
Called to process any pending transaction events (sending or receiving).
```

<a id="sym-144210"></a>

## FConcertClientTransactionManager::FConcertObjectIdFuncs::Matches

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 93 · function

```
bool FConcertClientTransactionManager::FConcertObjectIdFuncs::Matches(KeyInitType A,KeyInitType B)
```

Возвращает результат ConcertSyncClientUtil::ObjectIdsMatch с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает ConcertSyncClientUtil::ObjectIdsMatch(A, B)
```

<a id="sym-144211"></a>

## FConcertClientTransactionManager::FConcertObjectIdFuncs::GetKeyHash

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 98 · function

```
uint32 FConcertClientTransactionManager::FConcertObjectIdFuncs::GetKeyHash(KeyInitType InObjectId)
```

AST · строки 98–101

```
100 Возвращает HashCombine(GetTypeHash(InObjectId.ObjectName), GetTypeHash(InObjectId.ObjectOuterPathName))
```

<a id="sym-144212"></a>

## FConcertClientTransactionManager::FPendingTransactionToProcess::FPendingTransactionToProcess

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 109 · function

```
FConcertClientTransactionManager::FPendingTransactionToProcess::FPendingTransactionToProcess(const FPendingTransactionToProcessContext & InContext,const UScriptStruct * InEventStruct,const void * InEventData)
```

AST · строки 109–114

```
110 Инициализирует — : Context(InContext) , EventData(InEventStruct)
113 Вызывает InEventStruct->CopyScriptStruct(EventData.GetStructMemory(), InEventData)
```

<a id="sym-144213"></a>

## FConcertClientTransactionManager::FPendingTransactionToProcess::FPendingTransactionToProcess

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 116 · function

```
FConcertClientTransactionManager::FPendingTransactionToProcess::FPendingTransactionToProcess(const FPendingTransactionToProcessContext & InContext,FStructOnScope && InEvent)
```

AST · строки 116–121

```
117 Инициализирует — : Context(InContext) , EventData(MoveTemp(InEvent))
120 Вызывает check(EventData.OwnsStructMemory())
```

<a id="sym-144214"></a>

## FConcertClientTransactionManager::FPendingTransactionToSend::FPendingTransactionToSend

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 132 · function

```
FConcertClientTransactionManager::FPendingTransactionToSend::FPendingTransactionToSend(const FConcertClientLocalTransactionCommonData & InCommonData)
```

AST · строки 132–135

```
133 Инициализирует — : CommonData(InCommonData)
134 Пустое тело функции.
```

<a id="sym-144215"></a>

## FConcertClientTransactionManager::HandleTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 152 · prototype

```
void FConcertClientTransactionManager::HandleTransactionEvent(const FConcertSessionContext & InEventContext,const EventType & InEvent)
```

[Разбор связанной реализации](symbols-0145.md#sym-144162)

Комментарий исходника

```
Handle a transaction event by queueing it for processing at the end of the current frame.
```

<a id="sym-144216"></a>

## FConcertClientTransactionManager::HandleTransactionRejectedEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 157 · prototype

```
void FConcertClientTransactionManager::HandleTransactionRejectedEvent(const FConcertSessionContext & InEventContext,const FConcertTransactionRejectedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0145.md#sym-144163)

Комментарий исходника

```
Handle a rejected transaction event, those are sent by the server when a transaction is refused.
```

<a id="sym-144217"></a>

## FConcertClientTransactionManager::CanProcessTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 163 · prototype

```
bool FConcertClientTransactionManager::CanProcessTransactionEvent() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144165)

Комментарий исходника

```
Can we currently process transaction events?
True if we are neither suspended nor unable to perform a blocking action, false otherwise.
```

<a id="sym-144218"></a>

## FConcertClientTransactionManager::CanSendTransactionEvents

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 168 · prototype

```
bool FConcertClientTransactionManager::CanSendTransactionEvents() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144166)

Комментарий исходника

```
Can we send transaction events to remote clients.
```

<a id="sym-144219"></a>

## FConcertClientTransactionManager::ProcessTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 173 · prototype

```
void FConcertClientTransactionManager::ProcessTransactionEvent(const FPendingTransactionToProcessContext & InContext,const FStructOnScope & InEvent)
```

[Разбор связанной реализации](symbols-0145.md#sym-144167)

Комментарий исходника

```
Process a transaction event.
```

<a id="sym-144220"></a>

## FConcertClientTransactionManager::ProcessTransactionFinalizedEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 178 · prototype

```
void FConcertClientTransactionManager::ProcessTransactionFinalizedEvent(const FPendingTransactionToProcessContext & InContext,const FConcertTransactionFinalizedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0145.md#sym-144181)

Комментарий исходника

```
Process a transaction finalized event.
```

<a id="sym-144221"></a>

## FConcertClientTransactionManager::ProcessTransactionSnapshotEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 183 · prototype

```
void FConcertClientTransactionManager::ProcessTransactionSnapshotEvent(const FPendingTransactionToProcessContext & InContext,const FConcertTransactionSnapshotEvent & InEvent)
```

[Разбор связанной реализации](symbols-0145.md#sym-144182)

Комментарий исходника

```
Process a transaction snapshot event.
```

<a id="sym-144222"></a>

## FConcertClientTransactionManager::HandleLocalTransactionCommon

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 188 · prototype

```
FPendingTransactionToSend & FConcertClientTransactionManager::HandleLocalTransactionCommon(const FConcertClientLocalTransactionCommonData & InCommonData,const TArray<FConcertExportedObject> & ObjectUpdates)
```

[Разбор связанной реализации](symbols-0145.md#sym-144183)

Комментарий исходника

```
Handle a local transaction, ensuring that there is a pending entry to be sent.
```

<a id="sym-144223"></a>

## FConcertClientTransactionManager::HandleLocalTransactionSnapshot

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 193 · prototype

```
void FConcertClientTransactionManager::HandleLocalTransactionSnapshot(const FConcertClientLocalTransactionCommonData & InCommonData,const FConcertClientLocalTransactionSnapshotData & InSnapshotData)
```

[Разбор связанной реализации](symbols-0145.md#sym-144187)

Комментарий исходника

```
Handle a local transaction being snapshot, queueing it for send later.
```

<a id="sym-144224"></a>

## FConcertClientTransactionManager::HandleLocalTransactionFinalized

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 198 · prototype

```
void FConcertClientTransactionManager::HandleLocalTransactionFinalized(const FConcertClientLocalTransactionCommonData & InCommonData,const FConcertClientLocalTransactionFinalizedData & InFinalizedData)
```

[Разбор связанной реализации](symbols-0145.md#sym-144190)

Комментарий исходника

```
Handle a local transaction being finalized, queueing it for send later.
```

<a id="sym-144225"></a>

## FConcertClientTransactionManager::SendTransactionFinalizedEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 203 · prototype

```
void FConcertClientTransactionManager::SendTransactionFinalizedEvent(const FGuid & InTransactionId,const FGuid & InOperationId,UObject * InPrimaryObject,const TArray<FName> & InModifiedPackages,const TArray<FConcertExportedObject> & InObjectUpdates,const FConcertLocalIdentifierTable & InLocalIdentifierTable,const FConcertSequencedCustomEvent & SequenceId,const FText & InTitle)
```

[Разбор связанной реализации](symbols-0145.md#sym-144191)

Комментарий исходника

```
Send a transaction finalized event.
```

<a id="sym-144226"></a>

## FConcertClientTransactionManager::SendTransactionSnapshotEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 208 · prototype

```
void FConcertClientTransactionManager::SendTransactionSnapshotEvent(const FGuid & InTransactionId,const FGuid & InOperationId,UObject * InPrimaryObject,const TArray<FName> & InModifiedPackages,const TArray<FConcertExportedObject> & InObjectUpdates)
```

[Разбор связанной реализации](symbols-0145.md#sym-144192)

Комментарий исходника

```
Send a transaction snapshot event.
```

<a id="sym-144227"></a>

## FConcertClientTransactionManager::SendPendingTransactionEvents

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 213 · prototype

```
void FConcertClientTransactionManager::SendPendingTransactionEvents()
```

[Разбор связанной реализации](symbols-0145.md#sym-144193)

Комментарий исходника

```
Send any pending transaction events that qualify.
```

<a id="sym-144228"></a>

## FConcertClientTransactionManager::CheckEventForSendConflicts

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 219 · prototype

```
void FConcertClientTransactionManager::CheckEventForSendConflicts(const FConcertTransactionFinalizedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0145.md#sym-144178)

Комментарий исходника

```
Check the inbound transaction event for conflicts in the pending send. If we are receive only
and a conflict is detected then we have to remove pending send object.
```

<a id="sym-144229"></a>

## FConcertClientTransactionManager::FixupObjectIdsInPendingSend

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 229 · prototype

```
void FConcertClientTransactionManager::FixupObjectIdsInPendingSend(const FConcertObjectId & OldObjectId,const FConcertObjectId & NewObjectId,FConcertConflictDescriptionAggregate & ConflictAggregate)
```

[Разбор связанной реализации](symbols-0145.md#sym-144176)

Комментарий исходника

```
Fixup any objects from the old ObjectId a given new ObjectId.  The routine will check that the
given object ids are valid.

@param OldObjectId to search.
@param NewObjectId to replace.
@param Aggregate for conflict information.
```

<a id="sym-144230"></a>

## FConcertClientTransactionManager::RemovePendingToSend

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 234 · prototype

```
void FConcertClientTransactionManager::RemovePendingToSend(const FConcertClientLocalTransactionCommonData & InCommonData)
```

[Разбор связанной реализации](symbols-0145.md#sym-144186)

Комментарий исходника

```
Remove the given pending to send object.
```

<a id="sym-144231"></a>

## FConcertClientTransactionManager::RemovePendingToSend

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 239 · prototype

```
void FConcertClientTransactionManager::RemovePendingToSend(const FGuid & InCommonData)
```

[Разбор связанной реализации](symbols-0145.md#sym-144185)

Комментарий исходника

```
Remove the given pending to send object by Guid.
```

<a id="sym-144232"></a>

## FConcertClientTransactionManager::AddPendingToSend

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 244 · prototype

```
FPendingTransactionToSend & FConcertClientTransactionManager::AddPendingToSend(const FConcertClientLocalTransactionCommonData & InCommonData,const TArray<FConcertExportedObject> & ObjectUpdates)
```

[Разбор связанной реализации](symbols-0145.md#sym-144184)

Комментарий исходника

```
Remove the given pending to send object.
```

<a id="sym-144233"></a>

## FConcertClientTransactionManager::ShouldProcessTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 249 · prototype

```
bool FConcertClientTransactionManager::ShouldProcessTransactionEvent(const FConcertTransactionEventBase & InEvent,const bool InIsRequired) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144194)

Комментарий исходника

```
Should process this transaction event?
```

<a id="sym-144234"></a>

## FConcertClientTransactionManager::FillTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 254 · prototype

```
void FConcertClientTransactionManager::FillTransactionEvent(const FGuid & InTransactionId,const FGuid & InOperationId,const TArray<FName> & InModifiedPackages,FConcertTransactionEventBase & OutEvent) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144195)

Комментарий исходника

```
Fill in the transaction event based on the given GUID.
```

<a id="sym-144235"></a>

## FConcertClientTransactionManager::NotifyUserOfSendConflict

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientTransactionManager.h, строка 259 · prototype

```
void FConcertClientTransactionManager::NotifyUserOfSendConflict(const FConcertConflictDescriptionBase & ConflictDescription)
```

[Разбор связанной реализации](symbols-0145.md#sym-144164)

Комментарий исходника

```
Notify externally that a transaction conflict has occurred.
```

<a id="sym-144236"></a>

## AConcertClientVRPresenceActor::AConcertClientVRPresenceActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientVRPresenceActor.cpp, строка 26 · function

```
AConcertClientVRPresenceActor::AConcertClientVRPresenceActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–52

```
27 Инициализирует — : Super(ObjectInitializer)
29 Записывает в LeftControllerMeshComponent значение CreateDefaultSubobject<UStaticMeshComponent>(TEXT("Left"))
30 Вызывает AddOwnedComponent(LeftControllerMeshComponent)
31 Вызывает LeftControllerMeshComponent->SetupAttachment(RootComponent)
33 Записывает в RightControllerMeshComponent значение CreateDefaultSubobject<UStaticMeshComponent>(TEXT("Right"))
34 Вызывает AddOwnedComponent(RightControllerMeshComponent)
35 Вызывает RightControllerMeshComponent->SetupAttachment(RootComponent)
37 Записывает в LeftLaserSplineComponent значение CreateDefaultSubobject<USplineComponent>(TEXT("LeftSpline"))
38 Вызывает AddOwnedComponent(LeftLaserSplineComponent)
39 Вызывает LeftLaserSplineComponent->SetupAttachment(RootComponent)
40 Вызывает LeftLaserSplineComponent->SetVisibility(false)
42 Записывает в RightLaserSplineComponent значение CreateDefaultSubobject<USplineComponent>(TEXT("RightSpline"))
43 Вызывает AddOwnedComponent(RightLaserSplineComponent)
44 Вызывает RightLaserSplineComponent->SetupAttachment(RootComponent)
45 Вызывает RightLaserSplineComponent->SetVisibility(false)
47 Записывает в bIsRightControllerVisible значение true
48 Записывает в bIsLeftControllerVisible значение true
50 Записывает в bIsLeftLaserVisible значение false
51 Записывает в bIsRightLaserVisible значение false
```

<a id="sym-144237"></a>

## AConcertClientVRPresenceActor::HandleEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientVRPresenceActor.cpp, строка 54 · function

```
void AConcertClientVRPresenceActor::HandleEvent(const FStructOnScope & InEvent)
```

AST · строки 54–143

```
56 Если (InEvent.GetStruct() == FConcertClientVRPresenceUpdateEvent::StaticStruct())
58   Если (const FConcertClientVRPresenceUpdateEvent* Event = (const FConcertClientVRPresenceUpdateEvent*)InEvent.GetStructMemory())
60     Объявляет — const double TimestampSeconds = FPlatformTime::Seconds();
61     Объявляет — const double LocationUpdateFrequency = FConcertClientPresenceManager::GetLocationUpdateFrequency();
64     Объявляет — const FTransform LeftControllerTransform(Event->LeftMotionControllerOrientation, Event->LeftMotionControllerPosition);
65     Если (LeftControllerTransform.Equals(FTransform::Identity))
67       Вызывает HideLeftController()
69     Иначе
71       Если (!LeftControllerMovement.IsSet())
73         Записывает в LeftControllerMovement значение FConcertClientMovement(LocationUpdateFrequency, TimestampSeconds, Event->LeftMotionControllerPosition, Event->LeftMotionControllerOrientation)
75       Иначе
77         Вызывает LeftControllerMovement->UpdateLastKnownLocation(TimestampSeconds, Event->LeftMotionControllerPosition, &Event->LeftMotionControllerOrientation)
82     Объявляет — const FTransform RightControllerTransform(Event->RightMotionControllerOrientation, Event->RightMotionControllerPosition);
83     Если (RightControllerTransform.Equals(FTransform::Identity))
85       Вызывает HideRightController()
87     Иначе
89       Если (!RightControllerMovement.IsSet())
91         Записывает в RightControllerMovement значение FConcertClientMovement(LocationUpdateFrequency, TimestampSeconds, Event->RightMotionControllerPosition, Event->RightMotionControllerOrientation)
93       Иначе
95         Вызывает RightControllerMovement->UpdateLastKnownLocation(TimestampSeconds, Event->RightMotionControllerPosition, &Event->RightMotionControllerOrientation)
100     Объявляет — auto UpdateLaserLastKnownLocation = [TimestampSeconds, LocationUpdateFrequency](TOptional<FConcertClientMovement>& MovementObject, const FVector& Position) { if (!MovementObject.IsSet()) { MovementObject = FConcertClientMovement(LocationUpdateFrequency, TimestampSeconds, Position); } else { MovementObject->UpdateLastKnownLocation(TimestampSeconds, Position); } };
113     Если (Event->Lasers[(int32)EControllerHand::Left].IsValid())
115       Объявляет — const FConcertLaserData& Laser = Event->Lasers[(int32)EControllerHand::Left];
116       Вызывает UpdateLaserLastKnownLocation(LeftLaserStartMovement, Laser.LaserStart)
117       Вызывает UpdateLaserLastKnownLocation(LeftLaserEndMovement, Laser.LaserEnd)
120     Иначе
122       Вызывает HideLeftLaser()
126     Если (Event->Lasers[(int32)EControllerHand::Right].IsValid())
128       Объявляет — const FConcertLaserData& Laser = Event->Lasers[(int32)EControllerHand::Right];
129       Вызывает UpdateLaserLastKnownLocation(RightLaserStartMovement, Laser.LaserStart)
130       Вызывает UpdateLaserLastKnownLocation(RightLaserEndMovement, Laser.LaserEnd)
133     Иначе
135       Вызывает HideRightLaser()
139 Иначе
141   Вызывает Super::HandleEvent(InEvent)
```

<a id="sym-144238"></a>

## AConcertClientVRPresenceActor::HandleEvent::__anon0894fd520102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientVRPresenceActor.cpp, строка 101 · function

```
AConcertClientVRPresenceActor::HandleEvent::__anon0894fd520102(TOptional<FConcertClientMovement>& MovementObject, const FVector& Position)
```

Лямбда AST · строки 101–110

```
100 Захват лямбды — [TimestampSeconds, LocationUpdateFrequency]
102 Если (!MovementObject.IsSet())
104   Записывает в MovementObject значение FConcertClientMovement(LocationUpdateFrequency, TimestampSeconds, Position)
106 Иначе
108   Вызывает MovementObject->UpdateLastKnownLocation(TimestampSeconds, Position)
```

<a id="sym-144239"></a>

## AConcertClientVRPresenceActor::Tick

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientVRPresenceActor.cpp, строка 145 · function

```
void AConcertClientVRPresenceActor::Tick(float DeltaSeconds)
```

AST · строки 145–211

```
147 Вызывает Super::Tick(DeltaSeconds)
150 Если (LeftControllerMovement.IsSet())
152   Если (!bIsLeftControllerVisible)
154     Вызывает ShowLeftController()
157   Объявляет — FVector LeftControllerPosition;
158   Объявляет — FQuat LeftControllerOrientation;
159   Вызывает LeftControllerMovement->MoveSmooth(DeltaSeconds, LeftControllerPosition, &LeftControllerOrientation)
161   Объявляет — const FTransform LeftControllerTransform(LeftControllerOrientation, LeftControllerPosition);
162   Вызывает LeftControllerMeshComponent->SetWorldTransform(LeftControllerTransform)
166 Если (RightControllerMovement.IsSet())
168   Если (!bIsRightControllerVisible)
170     Вызывает ShowRightController()
173   Объявляет — FVector RightControllerPosition;
174   Объявляет — FQuat RightControllerOrientation;
175   Вызывает RightControllerMovement->MoveSmooth(DeltaSeconds, RightControllerPosition, &RightControllerOrientation)
177   Объявляет — const FTransform RightControllerTransform(RightControllerOrientation, RightControllerPosition);
178   Вызывает RightControllerMeshComponent->SetWorldTransform(RightControllerTransform)
179   Вызывает RightControllerMeshComponent->SetRelativeScale3D(FVector(1.0f, -1.0f, 1.0f))
183 Если (LeftLaserSplineComponent && LeftLaserStartMovement.IsSet() && LeftLaserEndMovement.IsSet())
185   Если (!bIsLeftLaserVisible)
187     Вызывает ShowLeftLaser()
190   Объявляет — FVector LaserStartPosition;
191   Объявляет — FVector LaserEndPosition;
192   Вызывает LeftLaserStartMovement->MoveSmooth(DeltaSeconds, LaserStartPosition)
193   Вызывает LeftLaserEndMovement->MoveSmooth(DeltaSeconds, LaserEndPosition)
194   Вызывает UpdateSplineLaser(LeftLaserSplineComponent, LeftLaserSplineMeshComponents, LaserStartPosition, LaserEndPosition)
198 Если (RightLaserSplineComponent && RightLaserStartMovement.IsSet() && RightLaserEndMovement.IsSet())
200   Если (!bIsRightLaserVisible)
202     Вызывает ShowRightLaser()
205   Объявляет — FVector LaserStartPosition;
206   Объявляет — FVector LaserEndPosition;
207   Вызывает RightLaserStartMovement->MoveSmooth(DeltaSeconds, LaserStartPosition)
208   Вызывает RightLaserEndMovement->MoveSmooth(DeltaSeconds, LaserEndPosition)
209   Вызывает UpdateSplineLaser(RightLaserSplineComponent, RightLaserSplineMeshComponents, LaserStartPosition, LaserEndPosition)
```

<a id="sym-144240"></a>

## AConcertClientVRPresenceActor::InitPresence

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientVRPresenceActor.cpp, строка 213 · function

```
void AConcertClientVRPresenceActor::InitPresence(const class UConcertAssetContainer & InAssetContainer,FName DeviceType)
```

AST · строки 213–286

```
215 Вызывает Super::InitPresence(InAssetContainer, DeviceType)
218 Объявляет — UStaticMesh* ControllerMesh = PresenceDeviceType == FName(TEXT("OculusHMD")) ? InAssetContainer.OculusControllerMesh : InAssetContainer.VivePreControllerMesh;
220 Вызывает LeftControllerMeshComponent->SetStaticMesh(ControllerMesh)
221 Вызывает LeftControllerMeshComponent->SetMobility(EComponentMobility::Movable)
222 Вызывает LeftControllerMeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
223 Записывает в LeftControllerMeshComponent->bSelectable значение false
224 Вызывает LeftControllerMeshComponent->SetCastShadow(false)
226 Вызывает RightControllerMeshComponent->SetStaticMesh(ControllerMesh)
227 Вызывает RightControllerMeshComponent->SetMobility(EComponentMobility::Movable)
228 Вызывает RightControllerMeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
229 Записывает в RightControllerMeshComponent->bSelectable значение false
230 Вызывает RightControllerMeshComponent->SetCastShadow(false)
232 Вызывает PresenceMeshComponent->SetMaterial(0, PresenceMID)
233 Вызывает LeftControllerMeshComponent->SetMaterial(0, PresenceMID)
234 Вызывает RightControllerMeshComponent->SetMaterial(0, PresenceMID)
236 Объявляет — const int32 NumLaserSplinePoints = 12;
238 Объявляет — UStaticMesh* MiddleSplineMesh = InAssetContainer.LaserPointerMesh;
239 Объявляет — UStaticMesh* StartSplineMesh = InAssetContainer.LaserPointerStartMesh;
240 Объявляет — UStaticMesh* EndSplineMesh = InAssetContainer.LaserPointerEndMesh;
242 Объявляет — UMaterialInterface* LaserMaterial = InAssetContainer.LaserMaterial;
243 Записывает в LaserMid значение UMaterialInstanceDynamic::Create(LaserMaterial, this)
245 Объявляет — UMaterialInterface* LaserCoreMaterial = InAssetContainer.LaserCoreMaterial;
246 Записывает в LaserCoreMid значение UMaterialInstanceDynamic::Create(LaserCoreMaterial, this)
248 Объявляет — auto AddSplinePoints = [this, StartSplineMesh, MiddleSplineMesh, EndSplineMesh, NumLaserSplinePoints](TArray<USplineMeshComponent*>& LaserSplineMeshComponents) { for (int32 i = 0; i < NumLaserSplinePoints; i++) { USplineMeshComponent* SplineSegment = NewObject<USplineMeshComponent>(this); SplineSegment->SetMobility(EComponentMobility::Movable); SplineSegment->SetCollisionEnabled(ECollisionEnabled::NoCollision); SplineSegment->SetbNeverNeedsCookedCollisionData(true); SplineSegment->SetSplineUpDir(FVector::UpVector, false); UStaticMesh* StaticMesh = nullptr; if (i == 0) { StaticMesh = StartSplineMesh; } else if (i == NumLaserSplinePoints - 1) { StaticMesh = EndSplineMesh; } else { StaticMesh = MiddleSplineMesh; } SplineSegment->SetStaticMesh(StaticMesh); SplineSegment->bTickInEditor = true; SplineSegment->bCastDynamicShadow = false; SplineSegment->CastShadow = false; SplineSegment->SetMaterial(0, LaserCoreMid); SplineSegment->SetMaterial(1, LaserMid); SplineSegment->SetVisibility(true); SplineSegment->RegisterComponent(); LaserSplineMeshComponents.Add(SplineSegment); } };
284 Вызывает AddSplinePoints(MutableView(LeftLaserSplineMeshComponents))
285 Вызывает AddSplinePoints(MutableView(RightLaserSplineMeshComponents))
```

<a id="sym-144241"></a>

## AConcertClientVRPresenceActor::InitPresence::__anon0894fd520202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientVRPresenceActor.cpp, строка 249 · function

```
AConcertClientVRPresenceActor::InitPresence::__anon0894fd520202(TArray<USplineMeshComponent*>& LaserSplineMeshComponents)
```

Лямбда AST · строки 249–283

```
248 Захват лямбды — [this, StartSplineMesh, MiddleSplineMesh, EndSplineMesh, NumLaserSplinePoints]
250 Цикл — for (int32 i = 0; i < NumLaserSplinePoints; i++)
252   Объявляет — USplineMeshComponent* SplineSegment = NewObject<USplineMeshComponent>(this);
253   Вызывает SplineSegment->SetMobility(EComponentMobility::Movable)
254   Вызывает SplineSegment->SetCollisionEnabled(ECollisionEnabled::NoCollision)
255   Вызывает SplineSegment->SetbNeverNeedsCookedCollisionData(true)
256   Вызывает SplineSegment->SetSplineUpDir(FVector::UpVector, false)
258   Объявляет — UStaticMesh* StaticMesh = nullptr;
259   Если (i == 0)
261     Записывает в StaticMesh значение StartSplineMesh
263   Иначе
263     Если (i == NumLaserSplinePoints - 1)
265       Записывает в StaticMesh значение EndSplineMesh
267     Иначе
269       Записывает в StaticMesh значение MiddleSplineMesh
272   Вызывает SplineSegment->SetStaticMesh(StaticMesh)
273   Записывает в SplineSegment->bTickInEditor значение true
274   Записывает в SplineSegment->bCastDynamicShadow значение false
275   Записывает в SplineSegment->CastShadow значение false
276   Вызывает SplineSegment->SetMaterial(0, LaserCoreMid)
277   Вызывает SplineSegment->SetMaterial(1, LaserMid)
278   Вызывает SplineSegment->SetVisibility(true)
279   Вызывает SplineSegment->RegisterComponent()
281   Вызывает LaserSplineMeshComponents.Add(SplineSegment)
```

<a id="sym-144242"></a>

## AConcertClientVRPresenceActor::SetPresenceColor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientVRPresenceActor.cpp, строка 288 · function

```
void AConcertClientVRPresenceActor::SetPresenceColor(const FLinearColor & InColor)
```

AST · строки 288–298

```
290 Объявляет — static const FName LaserColorParam(TEXT("UserColor"));
291 Объявляет — static const FName BodyColorParam(TEXT("Color"));
292 Объявляет — static const FName ColorParamName(TEXT("Color"));
294 Вызывает LaserMid->SetVectorParameterValue(LaserColorParam, InColor)
295 Вызывает LaserCoreMid->SetVectorParameterValue(LaserColorParam, InColor)
296 Вызывает PresenceMID->SetVectorParameterValue(BodyColorParam, InColor)
297 Вызывает TextMID->SetVectorParameterValue(ColorParamName, InColor)
```

<a id="sym-144243"></a>

## AConcertClientVRPresenceActor::UpdateSplineLaser

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientVRPresenceActor.cpp, строка 300 · function

```
void AConcertClientVRPresenceActor::UpdateSplineLaser(USplineComponent * InLaserSplineComponent,const TArray<USplineMeshComponent * > & InLaserSplineMeshComponents,const FVector & InStartLocation,const FVector & InEndLocation)
```

AST · строки 300–353

```
302 Если (InLaserSplineComponent)
305   Вызывает InLaserSplineComponent->ClearSplinePoints(true)
307   Объявляет — const FVector SmoothLaserDirection = InEndLocation - InStartLocation;
308   Объявляет — float Distance = SmoothLaserDirection.Size();
309   Объявляет — const FVector StraightLaserEndLocation = InEndLocation;
310   Объявляет — const int32 NumLaserSplinePoints = InLaserSplineMeshComponents.Num();
312   Вызывает InLaserSplineComponent->AddSplinePoint(InStartLocation, ESplineCoordinateSpace::Local, false)
313   Цикл — for (int32 Index = 1; Index < NumLaserSplinePoints; Index++)
315     Объявляет — float Alpha = (float)Index / (float)NumLaserSplinePoints;
316     Записывает в Alpha значение FMath::Sin(Alpha * PI * 0.5f)
317     Объявляет — const FVector PointOnStraightLaser = FMath::Lerp(InStartLocation, StraightLaserEndLocation, Alpha);
318     Объявляет — const FVector PointOnSmoothLaser = FMath::Lerp(InStartLocation, InEndLocation, Alpha);
319     Объявляет — const FVector PointBetweenLasers = FMath::Lerp(PointOnStraightLaser, PointOnSmoothLaser, Alpha);
320     Вызывает InLaserSplineComponent->AddSplinePoint(PointBetweenLasers, ESplineCoordinateSpace::Local, false)
322   Вызывает InLaserSplineComponent->AddSplinePoint(InEndLocation, ESplineCoordinateSpace::Local, false)
325   Вызывает InLaserSplineComponent->UpdateSpline()
327   Объявляет — const float LaserPointerRadius = LaserThickness;
328   Обновляет Distance операцией *= с 0.0001f
329   Цикл — for (int32 Index = 0; Index < NumLaserSplinePoints; Index++)
331     Объявляет — USplineMeshComponent* SplineMeshComponent = InLaserSplineMeshComponents[Index];
332     Вызывает check(SplineMeshComponent != nullptr)
334     Объявляет — FVector StartLoc, StartTangent, EndLoc, EndTangent;
335     Вызывает InLaserSplineComponent->GetLocationAndTangentAtSplinePoint(Index, StartLoc, StartTangent, ESplineCoordinateSpace::Local)
336     Вызывает InLaserSplineComponent->GetLocationAndTangentAtSplinePoint(Index + 1, EndLoc, EndTangent, ESplineCoordinateSpace::Local)
338     Объявляет — const float AlphaIndex = (float)Index / (float)NumLaserSplinePoints;
339     Объявляет — const float AlphaDistance = Distance * AlphaIndex;
340     Объявляет — float Radius = LaserPointerRadius * ((AlphaIndex * AlphaDistance) + 1);
341     Объявляет — FVector2D LaserScale(Radius, Radius);
342     Вызывает SplineMeshComponent->SetStartScale(LaserScale, false)
344     Объявляет — const float NextAlphaIndex = (float)(Index + 1) / (float)NumLaserSplinePoints;
345     Объявляет — const float NextAlphaDistance = Distance * NextAlphaIndex;
346     Записывает в Radius значение LaserPointerRadius * ((NextAlphaIndex * NextAlphaDistance) + 1)
347     Записывает в LaserScale значение FVector2D(Radius, Radius)
348     Вызывает SplineMeshComponent->SetEndScale(LaserScale, false)
350     Вызывает SplineMeshComponent->SetStartAndEnd(StartLoc, StartTangent, EndLoc, EndTangent, true)
```

<a id="sym-144244"></a>

## AConcertClientVRPresenceActor::HideLeftController

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientVRPresenceActor.cpp, строка 355 · function

```
void AConcertClientVRPresenceActor::HideLeftController()
```

AST · строки 355–364

```
357 Записывает в bIsLeftControllerVisible значение false
358 Вызывает LeftControllerMeshComponent->SetVisibility(false, true)
360 Если (LeftControllerMovement.IsSet())
362   Вызывает LeftControllerMovement.Reset()
```

<a id="sym-144245"></a>

## AConcertClientVRPresenceActor::ShowLeftController

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientVRPresenceActor.cpp, строка 366 · function

```
void AConcertClientVRPresenceActor::ShowLeftController()
```

AST · строки 366–370

```
368 Записывает в bIsLeftControllerVisible значение true
369 Вызывает LeftControllerMeshComponent->SetVisibility(true, true)
```

<a id="sym-144246"></a>

## AConcertClientVRPresenceActor::HideRightController

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientVRPresenceActor.cpp, строка 372 · function

```
void AConcertClientVRPresenceActor::HideRightController()
```

AST · строки 372–381

```
374 Записывает в bIsRightControllerVisible значение false
375 Вызывает RightControllerMeshComponent->SetVisibility(false, true)
377 Если (RightControllerMovement.IsSet())
379   Вызывает RightControllerMovement.Reset()
```

<a id="sym-144247"></a>

## AConcertClientVRPresenceActor::ShowRightController

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientVRPresenceActor.cpp, строка 383 · function

```
void AConcertClientVRPresenceActor::ShowRightController()
```

AST · строки 383–387

```
385 Записывает в bIsRightControllerVisible значение true
386 Вызывает RightControllerMeshComponent->SetVisibility(true, true)
```

<a id="sym-144248"></a>

## AConcertClientVRPresenceActor::HideLeftLaser

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientVRPresenceActor.cpp, строка 389 · function

```
void AConcertClientVRPresenceActor::HideLeftLaser()
```

AST · строки 389–406

```
391 Записывает в bIsLeftLaserVisible значение false
392 Перебор — for (USplineMeshComponent* LaserSplineMeshSegmentCmp : LeftLaserSplineMeshComponents)
394   Вызывает LaserSplineMeshSegmentCmp->SetVisibility(false, true)
397 Если (LeftLaserStartMovement.IsSet())
399   Вызывает LeftLaserStartMovement.Reset()
402 Если (LeftLaserEndMovement.IsSet())
404   Вызывает LeftLaserEndMovement.Reset()
```

<a id="sym-144249"></a>

## AConcertClientVRPresenceActor::ShowLeftLaser

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientVRPresenceActor.cpp, строка 408 · function

```
void AConcertClientVRPresenceActor::ShowLeftLaser()
```

AST · строки 408–415

```
410 Записывает в bIsLeftLaserVisible значение true
411 Перебор — for (USplineMeshComponent* LaserSplineMeshSegmentCmp : LeftLaserSplineMeshComponents)
413   Вызывает LaserSplineMeshSegmentCmp->SetVisibility(true, true)
```

<a id="sym-144250"></a>

## AConcertClientVRPresenceActor::HideRightLaser

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientVRPresenceActor.cpp, строка 417 · function

```
void AConcertClientVRPresenceActor::HideRightLaser()
```

AST · строки 417–434

```
419 Записывает в bIsRightLaserVisible значение false
420 Перебор — for (USplineMeshComponent* LaserSplineMeshSegmentCmp : RightLaserSplineMeshComponents)
422   Вызывает LaserSplineMeshSegmentCmp->SetVisibility(false, true)
425 Если (RightLaserStartMovement.IsSet())
427   Вызывает RightLaserStartMovement.Reset()
430 Если (RightLaserEndMovement.IsSet())
432   Вызывает RightLaserEndMovement.Reset()
```

<a id="sym-144251"></a>

## AConcertClientVRPresenceActor::ShowRightLaser

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientVRPresenceActor.cpp, строка 436 · function

```
void AConcertClientVRPresenceActor::ShowRightLaser()
```

AST · строки 436–443

```
438 Записывает в bIsRightLaserVisible значение true
439 Перебор — for (USplineMeshComponent* LaserSplineMeshSegmentCmp : RightLaserSplineMeshComponents)
441   Вызывает LaserSplineMeshSegmentCmp->SetVisibility(true, true)
```

<a id="sym-144252"></a>

## LLM_DEFINE_TAG

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 56 · prototype

```
LLM_DEFINE_TAG(Concert_ConcertClientWorkspace)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-144253"></a>

## FConcertSlowTaskStackWorkaround::Get

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 66 · function

```
FConcertSlowTaskStackWorkaround & FConcertSlowTaskStackWorkaround::Get()
```

Границы Ctags · строки 66–70

```
68 Объявляет — static FConcertSlowTaskStackWorkaround Instance;
69 Возвращает Instance
```

<a id="sym-144254"></a>

## FConcertSlowTaskStackWorkaround::PushTask

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 72 · function

```
void FConcertSlowTaskStackWorkaround::PushTask(TUniquePtr<FScopedSlowTask> & Task)
```

AST · строки 72–75

```
74 Вызывает TaskStack.Push(Task.Get())
```

<a id="sym-144255"></a>

## FConcertSlowTaskStackWorkaround::PopTask

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 77 · function

```
void FConcertSlowTaskStackWorkaround::PopTask(TUniquePtr<FScopedSlowTask> Discarded)
```

AST · строки 77–105

```
79 Если (!Discarded)
81   Завершает вызов без значения
84 Если (Discarded.Get() == TaskStack.Top())
86   Вызывает TaskStack.Pop()
87   Вызывает Discarded.Reset()
88   Цикл с условием — while (TaskStack.Num() && ExtendedTaskLife.Num()) // Check if a task for which the life was extended is now on top (and can be discarded).
90     Объявляет — FScopedSlowTask* Top = TaskStack.Top();
91     Если (ExtendedTaskLife.RemoveAll([Top](const TUniquePtr<FScopedSlowTask>& Task) { return Task.Get() == Top; }) != 0)
93       Вызывает TaskStack.Pop()
95     Иначе
97       Завершает вызов без значения
101 Иначе
103   Вызывает ExtendedTaskLife.Add(MoveTemp(Discarded))
```

<a id="sym-144256"></a>

## FConcertSlowTaskStackWorkaround::PopTask::__anon1f60e0cb0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 91 · function

```
FConcertSlowTaskStackWorkaround::PopTask::__anon1f60e0cb0102(const TUniquePtr<FScopedSlowTask>& Task)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [Top]
91 Возвращает Task.Get() == Top
```

<a id="sym-144257"></a>

## FConcertSlowTaskStackWorkaround::FConcertSlowTaskStackWorkaround

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 108 · prototype

```
FConcertSlowTaskStackWorkaround::FConcertSlowTaskStackWorkaround()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-144258"></a>

## UE::ConcertWorkspace::Private::CVarString::CVarString

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 120 · function

```
UE::ConcertWorkspace::Private::CVarString::CVarString(TCHAR const * InStr)
```

AST · строки 120–126

```
122 Цикл — for (size_t Index = 0; Index != N; Index++)
124   Записывает в Storage[Index] значение InStr[Index]
```

<a id="sym-144259"></a>

## UE::ConcertWorkspace::Private::CVarString::operator TCHAR const*

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 127 · function

```
UE::ConcertWorkspace::Private::CVarString::operator TCHAR const*() const
```

Границы Ctags · строки 127–127

```
127 Возвращает Storage
```

<a id="sym-144260"></a>

## UE::ConcertWorkspace::Private::CVarString

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 129 · prototype

```
UE::ConcertWorkspace::Private::CVarString(TCHAR const (&)[N])
```

Реализация для этой записи пока не установлена.

<a id="sym-144261"></a>

## UE::ConcertWorkspace::Private::FCVarBool::SetValueOnce

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 135 · function

```
void UE::ConcertWorkspace::Private::FCVarBool::SetValueOnce(bool bInValue,bool bForce=false)
```

AST · строки 135–145

```
137 Ветка препроцессора — #if WITH_EDITOR
138   Объявляет — const bool bShouldSetValue = bEditorOnly ? GEditor != nullptr : true;
139   Если (bShouldSetValue && (!bHasBeenSet || bForce))
141     Объявляет — int32 ValueAsInt = !!bInValue;
142     Вызывает SetValue(ValueAsInt)
```

<a id="sym-144262"></a>

## UE::ConcertWorkspace::Private::FCVarBool::Reset

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 147 · function

```
void UE::ConcertWorkspace::Private::FCVarBool::Reset()
```

AST · строки 147–156

```
149 Ветка препроцессора — #if WITH_EDITOR
150   Если (bHasBeenSet)
152     Вызывает SetValue(bOriginalValue)
153     Записывает в bHasBeenSet значение false
```

<a id="sym-144263"></a>

## UE::ConcertWorkspace::Private::FCVarBool::IsEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 158 · function

```
bool UE::ConcertWorkspace::Private::FCVarBool::IsEnabled() const
```

AST · строки 158–168

```
160 Ветка препроцессора — #if WITH_EDITOR
161   Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(CvarName);
162   Если (CVar)
164     Возвращает !!CVar->GetInt()
167 Возвращает false
```

<a id="sym-144264"></a>

## UE::ConcertWorkspace::Private::FCVarBool::SetValue

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 171 · function

```
void UE::ConcertWorkspace::Private::FCVarBool::SetValue(int32 InValue)
```

AST · строки 171–180

```
173 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(CvarName);
174 Если (CVar)
176   Записывает в bOriginalValue значение CVar->GetInt()
177   Вызывает CVar->Set(InValue)
178   Записывает в bHasBeenSet значение true
```

<a id="sym-144265"></a>

## FConcertWorkspaceConsoleCommands::FConcertWorkspaceConsoleCommands

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 192 · function

```
FConcertWorkspaceConsoleCommands::FConcertWorkspaceConsoleCommands()
```

AST · строки 192–198

```
192 Инициализирует — : EnableRemoteVerboseLogging(TEXT("Concert.SetRemoteLoggingOn"), TEXT("Send logging event to enable verbose logging on server."), FConsoleCommandDelegate::CreateRaw(this, &FConcertWorkspaceConsoleCommands::EnableRemoteLogging)), DisableRemoteVerboseLogging(TEXT("Concert.SetRemoteLoggingOff"), TEXT("Send logging event to disable verbose logging on server."), FConsoleCommandDelegate::CreateRaw(this, &FConcertWorkspaceConsoleCommands::DisableRemoteLogging))
197 Пустое тело функции.
```

<a id="sym-144266"></a>

## FConcertWorkspaceConsoleCommands::GetConnectedWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 200 · function

```
TSharedPtr<IConcertClientWorkspace> FConcertWorkspaceConsoleCommands::GetConnectedWorkspace()
```

AST · строки 200–212

```
202 Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
204   Объявляет — TSharedPtr<IConcertClientWorkspace> Workspace = ConcertSyncClient->GetWorkspace();
205   Объявляет — IConcertClientSession& Session = Workspace->GetSession();
206   Если (Session.GetConnectionStatus() == EConcertConnectionStatus::Connected)
208     Возвращает Workspace
211 Возвращает nullptr
```

<a id="sym-144267"></a>

## FConcertWorkspaceConsoleCommands::SendForceResend

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 214 · function

```
void FConcertWorkspaceConsoleCommands::SendForceResend()
```

AST · строки 214–223

```
216 Объявляет — TSharedPtr<IConcertClientWorkspace> Workspace = GetConnectedWorkspace();
217 Если (Workspace)
219   Объявляет — IConcertClientSession& Session = Workspace->GetSession();
220   Объявляет — FConcertSendResendPending Resend;
221   Вызывает Session.SendCustomEvent(Resend, Session.GetSessionServerEndpointId(), EConcertMessageFlags::None)
```

<a id="sym-144268"></a>

## FConcertWorkspaceConsoleCommands::SendRemoteLogging

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 225 · function

```
void FConcertWorkspaceConsoleCommands::SendRemoteLogging(bool bInValue)
```

AST · строки 225–235

```
227 Объявляет — TSharedPtr<IConcertClientWorkspace> Workspace = GetConnectedWorkspace();
228 Если (Workspace)
230   Объявляет — IConcertClientSession& Session = Workspace->GetSession();
231   Объявляет — FConcertServerLogging Logging;
232   Записывает в Logging.bLoggingEnabled значение bInValue
233   Вызывает Session.SendCustomEvent(Logging, Session.GetSessionServerEndpointId(), EConcertMessageFlags::None)
```

<a id="sym-144269"></a>

## FConcertWorkspaceConsoleCommands::EnableRemoteLogging

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 237 · function

```
void FConcertWorkspaceConsoleCommands::EnableRemoteLogging()
```

Передаёт управление SendRemoteLogging с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает SendRemoteLogging(true)
```

<a id="sym-144270"></a>

## FConcertWorkspaceConsoleCommands::DisableRemoteLogging

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 242 · function

```
void FConcertWorkspaceConsoleCommands::DisableRemoteLogging()
```

Передаёт управление SendRemoteLogging с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает SendRemoteLogging(false)
```

<a id="sym-144271"></a>

## FConcertClientWorkspace::FConcertClientWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 254 · function

```
FConcertClientWorkspace::FConcertClientWorkspace(const UE::ConcertSyncClient::FSessionBindArgs & SessionBindArgs,TSharedPtr<IConcertFileSharingService> InFileSharingService,IConcertSyncClient * InOwnerSyncClient)
```

AST · строки 254–262

```
255 Инициализирует — : OwnerSyncClient(InOwnerSyncClient) , FileSharingService(MoveTemp(InFileSharingService))
258 Объявляет — static FConcertWorkspaceConsoleCommands ConsoleCommands;
260 Вызывает check(OwnerSyncClient)
261 Вызывает BindSession(SessionBindArgs)
```

<a id="sym-144272"></a>

## FConcertClientWorkspace::~FConcertClientWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 264 · function

```
FConcertClientWorkspace::~FConcertClientWorkspace()
```

Передаёт управление UnbindSession без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает UnbindSession()
```

<a id="sym-144273"></a>

## FConcertClientWorkspace::GetSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 269 · function

```
IConcertClientSession & FConcertClientWorkspace::GetSession() const
```

Возвращает результат LiveSession->GetSession без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 269–272

```
271 Возвращает LiveSession->GetSession()
```

<a id="sym-144274"></a>

## FConcertClientWorkspace::GetWorkspaceLockId

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 274 · function

```
FGuid FConcertClientWorkspace::GetWorkspaceLockId() const
```

AST · строки 274–277

```
276 Возвращает LockManager ? LockManager->GetWorkspaceLockId() : FGuid()
```

<a id="sym-144275"></a>

## FConcertClientWorkspace::GetResourceLockId

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 279 · function

```
FGuid FConcertClientWorkspace::GetResourceLockId(const FName InResourceName) const
```

AST · строки 279–282

```
281 Возвращает LockManager ? LockManager->GetResourceLockId(InResourceName) : FGuid()
```

<a id="sym-144276"></a>

## FConcertClientWorkspace::AreResourcesLockedBy

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 284 · function

```
bool FConcertClientWorkspace::AreResourcesLockedBy(TArrayView<const FName> ResourceNames,const FGuid & ClientId)
```

AST · строки 284–287

```
286 Возвращает !LockManager || LockManager->AreResourcesLockedBy(ResourceNames, ClientId)
```

<a id="sym-144277"></a>

## FConcertClientWorkspace::LockResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 289 · function

```
TFuture<FConcertResourceLockResponse> FConcertClientWorkspace::LockResources(TArray<FName> InResourceNames)
```

AST · строки 289–299

```
291 Если (LockManager)
293   Возвращает LockManager->LockResources(InResourceNames)
296 Объявляет — FConcertResourceLockResponse DummyResponse;
297 Записывает в DummyResponse.LockType значение EConcertResourceLockType::Lock
298 Возвращает MakeFulfilledPromise<FConcertResourceLockResponse>(MoveTemp(DummyResponse)).GetFuture()
```

<a id="sym-144278"></a>

## FConcertClientWorkspace::UnlockResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 301 · function

```
TFuture<FConcertResourceLockResponse> FConcertClientWorkspace::UnlockResources(TArray<FName> InResourceNames)
```

AST · строки 301–311

```
303 Если (LockManager)
305   Возвращает LockManager->UnlockResources(InResourceNames)
308 Объявляет — FConcertResourceLockResponse DummyResponse;
309 Записывает в DummyResponse.LockType значение EConcertResourceLockType::Unlock
310 Возвращает MakeFulfilledPromise<FConcertResourceLockResponse>(MoveTemp(DummyResponse)).GetFuture()
```

<a id="sym-144279"></a>

## FConcertClientWorkspace::HasSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 313 · function

```
bool FConcertClientWorkspace::HasSessionChanges() const
```

AST · строки 313–316

```
315 Возвращает (TransactionManager && TransactionManager->HasSessionChanges()) || (PackageManager && PackageManager->HasSessionChanges())
```

<a id="sym-144280"></a>

## FConcertClientWorkspace::GatherSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 318 · function

```
TArray<FName> FConcertClientWorkspace::GatherSessionChanges(bool IgnorePersisted)
```

AST · строки 318–337

```
320 Объявляет — TSet<FName> SessionChangedPackageNames;
323 Вызывает LiveSession->GetSessionDatabase().EnumeratePackageNamesWithLiveTransactions([&SessionChangedPackageNames](FName PackageName) { SessionChangedPackageNames.Add(PackageName); return true; })
330 Вызывает LiveSession->GetSessionDatabase().EnumeratePackageNamesWithHeadRevision([&SessionChangedPackageNames](FName PackageName) { SessionChangedPackageNames.Add(PackageName); return true; }, IgnorePersisted)
336 Возвращает SessionChangedPackageNames.Array()
```

<a id="sym-144281"></a>

## FConcertClientWorkspace::GatherSessionChanges::__anon1f60e0cb0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 324 · function

```
FConcertClientWorkspace::GatherSessionChanges::__anon1f60e0cb0202(FName PackageName)
```

Лямбда AST · строки 324–327

```
323 Захват лямбды — [&SessionChangedPackageNames]
325 Вызывает SessionChangedPackageNames.Add(PackageName)
326 Возвращает true
```

<a id="sym-144282"></a>

## FConcertClientWorkspace::GatherSessionChanges::__anon1f60e0cb0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 331 · function

```
FConcertClientWorkspace::GatherSessionChanges::__anon1f60e0cb0302(FName PackageName)
```

Лямбда AST · строки 331–334

```
330 Захват лямбды — [&SessionChangedPackageNames]
332 Вызывает SessionChangedPackageNames.Add(PackageName)
333 Возвращает true
```

<a id="sym-144283"></a>

## FConcertClientWorkspace::GetValidPackageSessionPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 339 · function

```
TOptional<FString> FConcertClientWorkspace::GetValidPackageSessionPath(FName PackageName) const
```

AST · строки 339–348

```
341 Ветка препроцессора — #if WITH_EDITOR
342   Если (PackageManager)
344     Возвращает PackageManager->GetValidPackageSessionPath(MoveTemp(PackageName))
347 Возвращает {}
```

<a id="sym-144284"></a>

## FConcertClientWorkspace::PersistSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 351 · function

```
FPersistResult FConcertClientWorkspace::PersistSessionChanges(FPersistParameters InParam)
```

AST · строки 351–379

```
353 Объявляет — bool bSuccess = false;
354 Ветка препроцессора — #if WITH_EDITOR
355   Если (PackageManager)
357     Объявляет — TArray<FName> PackageNames;
358     Перебор — for (const FName& PackageName : InParam.PackagesToPersist)
360       Вызывает SaveLiveTransactionsToPackage(PackageName)
361       Вызывает PackageNames.Add(PackageName)
364     Объявляет — FPersistResult Result = PackageManager->PersistSessionChanges(MoveTemp(InParam));
366     Если (Result.PersistStatus == EPersistStatus::Success)
368       Объявляет — int64 PersistEventId = 0;
369       Перебор — for (const FName& PackageName : PackageNames)
371         Вызывает LiveSession->GetSessionDatabase().AddPersistEventForHeadRevision( PackageName, PersistEventId)
375     Возвращает Result
378 Возвращает {}
```

<a id="sym-144285"></a>

## FConcertClientWorkspace::HasLiveTransactionSupport

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 381 · function

```
bool FConcertClientWorkspace::HasLiveTransactionSupport(UPackage * InPackage) const
```

AST · строки 381–384

```
383 Возвращает TransactionManager && TransactionManager->HasLiveTransactionSupport(InPackage)
```

<a id="sym-144286"></a>

## FConcertClientWorkspace::ShouldIgnorePackageDirtyEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 386 · function

```
bool FConcertClientWorkspace::ShouldIgnorePackageDirtyEvent(class UPackage * InPackage) const
```

AST · строки 386–389

```
388 Возвращает PackageManager && PackageManager->ShouldIgnorePackageDirtyEvent(InPackage)
```

<a id="sym-144287"></a>

## FConcertClientWorkspace::FindTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 391 · function

```
bool FConcertClientWorkspace::FindTransactionEvent(const int64 TransactionEventId,FConcertSyncTransactionEvent & OutTransactionEvent,const bool bMetaDataOnly) const
```

AST · строки 391–395

```
393 Объявляет — bool bFound = LiveSession->GetSessionDatabase().GetTransactionEvent(TransactionEventId, OutTransactionEvent, bMetaDataOnly);
394 Возвращает bFound && (bMetaDataOnly || !IsTransactionEventPartiallySynced(OutTransactionEvent))
```

<a id="sym-144288"></a>

## FConcertClientWorkspace::FindOrRequestTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 397 · function

```
TFuture<TOptional<FConcertSyncTransactionEvent>> FConcertClientWorkspace::FindOrRequestTransactionEvent(const int64 TransactionEventId,const bool bMetaDataOnly)
```

AST · строки 397–441

```
399 Объявляет — FConcertSyncTransactionEvent TransactionEvent;
402 Если (LiveSession->GetSessionDatabase().GetTransactionEvent(TransactionEventId, TransactionEvent, bMetaDataOnly))
405   Если (!bMetaDataOnly && IsTransactionEventPartiallySynced(TransactionEvent))
407     Объявляет — FConcertSyncEventRequest SyncEventRequest{EConcertSyncActivityEventType::Transaction, TransactionEventId };
408     Объявляет — TWeakPtr<FConcertSyncClientLiveSession> WeakLiveSession = LiveSession;
409     Возвращает LiveSession->GetSession().SendCustomRequest<FConcertSyncEventRequest, FConcertSyncEventResponse>(SyncEventRequest, LiveSession->GetSession().GetSessionServerEndpointId()).Next([WeakLiveSession, TransactionEventId](const FConcertSyncEventResponse& Response) { if (Response.Event.PayloadSize > 0) // Some data was sent back? { // Extract the payload as FConcertSyncTransactionEvent. FStructOnScope EventPayload; Response.Event.GetPayload(EventPayload); check(EventPayload.IsValid() && EventPayload.GetStruct()->IsChildOf(FConcertSyncTransactionEvent::StaticStruct())); FConcertSyncTransactionEvent* TransactionEvent = (FConcertSyncTransactionEvent*)EventPayload.GetStructMemory(); // Update the database, caching the event to avoid syncing again. if (TSharedPtr<FConcertSyncClientLiveSession> LiveSessionPin = WeakLiveSession.Pin()) { LiveSessionPin->GetSessionDatabase().UpdateTransactionEvent(TransactionEventId, *TransactionEvent); // NOTE: PostActivityUpdated() could be called, but the activity did not change, more info was simply cached locally. Unless a use case requires it, don't call it. } return TOptional<FConcertSyncTransactionEvent>(MoveTemp(*TransactionEvent)); } else { return TOptional<FConcertSyncTransactionEvent>(); // The server did not return any data. } })
434   Иначе
436     Возвращает MakeFulfilledPromise<TOptional<FConcertSyncTransactionEvent>>(MoveTemp(TransactionEvent)).GetFuture()
440 Возвращает MakeFulfilledPromise<TOptional<FConcertSyncTransactionEvent>>().GetFuture()
```

<a id="sym-144289"></a>

## FConcertClientWorkspace::FindOrRequestTransactionEvent::__anon1f60e0cb0402

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 410 · function

```
FConcertClientWorkspace::FindOrRequestTransactionEvent::__anon1f60e0cb0402(const FConcertSyncEventResponse& Response)
```

Лямбда AST · строки 410–432

```
409 Захват лямбды — [WeakLiveSession, TransactionEventId]
411 Если (Response.Event.PayloadSize > 0)
414   Объявляет — FStructOnScope EventPayload;
415   Вызывает Response.Event.GetPayload(EventPayload)
416   Вызывает check(EventPayload.IsValid() && EventPayload.GetStruct()->IsChildOf(FConcertSyncTransactionEvent::StaticStruct()))
417   Объявляет — FConcertSyncTransactionEvent* TransactionEvent = (FConcertSyncTransactionEvent*)EventPayload.GetStructMemory();
420   Если (TSharedPtr<FConcertSyncClientLiveSession> LiveSessionPin = WeakLiveSession.Pin())
422     Вызывает LiveSessionPin->GetSessionDatabase().UpdateTransactionEvent(TransactionEventId, *TransactionEvent)
426   Возвращает TOptional<FConcertSyncTransactionEvent>(MoveTemp(*TransactionEvent))
428 Иначе
430   Возвращает TOptional<FConcertSyncTransactionEvent>()
```

<a id="sym-144290"></a>

## FConcertClientWorkspace::FindPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 443 · function

```
bool FConcertClientWorkspace::FindPackageEvent(const int64 PackageEventId,FConcertSyncPackageEventMetaData & OutPackageEvent) const
```

AST · строки 443–446

```
445 Возвращает LiveSession->GetSessionDatabase().GetPackageEventMetaData(PackageEventId, OutPackageEvent.PackageRevision, OutPackageEvent.PackageInfo)
```

<a id="sym-144291"></a>

## FConcertClientWorkspace::FindReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 448 · function

```
bool FConcertClientWorkspace::FindReplicationEvent(const int64 ReplicationEventId,FConcertSyncReplicationEvent & OutReplicationEvent) const
```

AST · строки 448–451

```
450 Возвращает LiveSession->GetSessionDatabase().GetReplicationEvent(ReplicationEventId, OutReplicationEvent)
```

<a id="sym-144292"></a>

## FConcertClientWorkspace::IsTransactionEventPartiallySynced

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 453 · function

```
bool FConcertClientWorkspace::IsTransactionEventPartiallySynced(const FConcertSyncTransactionEvent & TransactionEvent) const
```

AST · строки 453–456

```
455 Возвращает TransactionEvent.Transaction.ExportedObjects.Num() == 0
```

<a id="sym-144293"></a>

## FConcertClientWorkspace::GetActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 458 · function

```
void FConcertClientWorkspace::GetActivities(const int64 FirstActivityIdToFetch,const int64 MaxNumActivities,TMap<FGuid,FConcertClientInfo> & OutEndpointClientInfoMap,TArray<FConcertSessionActivity> & OutActivities) const
```

AST · строки 458–481

```
460 Вызывает OutEndpointClientInfoMap.Reset()
461 Вызывает OutActivities.Reset()
462 Вызывает LiveSession->GetSessionDatabase().EnumerateActivitiesInRange(FirstActivityIdToFetch, MaxNumActivities, [this, &OutEndpointClientInfoMap, &OutActivities](FConcertSyncActivity&& InActivity) { if (!OutEndpointClientInfoMap.Contains(InActivity.EndpointId)) { FConcertSyncEndpointData EndpointData; if (LiveSession->GetSessionDatabase().GetEndpoint(InActivity.EndpointId, EndpointData)) { OutEndpointClientInfoMap.Add(InActivity.EndpointId, EndpointData.ClientInfo); } } FStructOnScope ActivitySummary; if (InActivity.EventSummary.GetPayload(ActivitySummary)) { OutActivities.Emplace(MoveTemp(InActivity), MoveTemp(ActivitySummary)); } return EBreakBehavior::Continue; })
```

<a id="sym-144294"></a>

## FConcertClientWorkspace::GetActivities::__anon1f60e0cb0502

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 463 · function

```
FConcertClientWorkspace::GetActivities::__anon1f60e0cb0502(FConcertSyncActivity&& InActivity)
```

Лямбда AST · строки 463–480

```
462 Захват лямбды — [this, &OutEndpointClientInfoMap, &OutActivities]
464 Если (!OutEndpointClientInfoMap.Contains(InActivity.EndpointId))
466   Объявляет — FConcertSyncEndpointData EndpointData;
467   Если (LiveSession->GetSessionDatabase().GetEndpoint(InActivity.EndpointId, EndpointData))
469     Вызывает OutEndpointClientInfoMap.Add(InActivity.EndpointId, EndpointData.ClientInfo)
473 Объявляет — FStructOnScope ActivitySummary;
474 Если (InActivity.EventSummary.GetPayload(ActivitySummary))
476   Вызывает OutActivities.Emplace(MoveTemp(InActivity), MoveTemp(ActivitySummary))
479 Возвращает EBreakBehavior::Continue
```

<a id="sym-144295"></a>

## FConcertClientWorkspace::GetLastActivityId

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 483 · function

```
int64 FConcertClientWorkspace::GetLastActivityId() const
```

AST · строки 483–488

```
485 Объявляет — int64 ActivityMaxId = 0;
486 Вызывает LiveSession->GetSessionDatabase().GetActivityMaxId(ActivityMaxId)
487 Возвращает ActivityMaxId
```

<a id="sym-144296"></a>

## FConcertClientWorkspace::OnActivityAddedOrUpdated

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 490 · function

```
FOnActivityAddedOrUpdated & FConcertClientWorkspace::OnActivityAddedOrUpdated()
```

Границы Ctags · строки 490–493

```
492 Возвращает OnActivityAddedOrUpdatedDelegate
```

<a id="sym-144297"></a>

## FConcertClientWorkspace::OnWorkspaceSynchronized

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 495 · function

```
FOnWorkspaceSynchronized & FConcertClientWorkspace::OnWorkspaceSynchronized()
```

Границы Ctags · строки 495–498

```
497 Возвращает OnWorkspaceSyncedDelegate
```

<a id="sym-144298"></a>

## FConcertClientWorkspace::OnFinalizeWorkspaceSyncCompleted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 500 · function

```
FOnFinalizeWorkspaceSyncCompleted & FConcertClientWorkspace::OnFinalizeWorkspaceSyncCompleted()
```

Границы Ctags · строки 500–503

```
502 Возвращает OnFinalizeWorkspaceSyncCompletedDelegate
```

<a id="sym-144299"></a>

## FConcertClientWorkspace::OnWorkspaceEndFrameCompleted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 505 · function

```
FOnWorkspaceEndFrameCompleted & FConcertClientWorkspace::OnWorkspaceEndFrameCompleted()
```

Границы Ctags · строки 505–508

```
507 Возвращает OnWorkspaceEndFrameCompletedDelegate
```

<a id="sym-144300"></a>

## FConcertClientWorkspace::GetDataStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 510 · function

```
IConcertClientDataStore & FConcertClientWorkspace::GetDataStore()
```

Границы Ctags · строки 510–513

```
512 Возвращает *DataStore
```

<a id="sym-144301"></a>

## FConcertClientWorkspace::BindSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 515 · function

```
void FConcertClientWorkspace::BindSession(const UE::ConcertSyncClient::FSessionBindArgs & SessionBindArgs)
```

AST · строки 515–581

```
517 Вызывает check(SessionBindArgs.IsValid())
519 Вызывает UnbindSession()
520 Записывает в LiveSession значение SessionBindArgs.LiveSession
521 Записывает в PackageBridge значение SessionBindArgs.Bridges.PackageBridge
523 Вызывает LoadSessionData()
525 Записывает в bHasSyncedWorkspace значение false
526 Записывает в bFinalizeWorkspaceSyncRequested значение false
529 Записывает в DataStore значение MakeUnique<FConcertClientDataStore>(LiveSession.ToSharedRef())
532 Если (EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableTransactions))
534   Записывает в TransactionManager значение MakeUnique<FConcertClientTransactionManager>(LiveSession.ToSharedRef(), SessionBindArgs.Bridges.TransactionBridge)
538 Если (EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnablePackages))
540   Записывает в PackageManager значение MakeUnique<FConcertClientPackageManager>( LiveSession.ToSharedRef(), SessionBindArgs.Bridges.PackageBridge, FileSharingService, OwnerSyncClient->GetConcertClient()->GetRole() )
546 Если (EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableLocking))
548   Записывает в LockManager значение MakeUnique<FConcertClientLockManager>(LiveSession.ToSharedRef())
552 Вызывает LiveSession->GetSession().OnConnectionChanged().AddRaw(this, &FConcertClientWorkspace::HandleConnectionChanged)
554 Ветка препроцессора — #if WITH_EDITOR
555   Если (EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableTransactions))
558     Вызывает FCoreUObjectDelegates::OnAssetLoaded.AddRaw(this, &FConcertClientWorkspace::HandleAssetLoaded)
560     Если (EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::ShouldDiscardTransactionsOnPackageUnload))
563       Вызывает PackageBridge->OnLocalPackageDiscarded().AddRaw(this, &FConcertClientWorkspace::HandlePackageDiscarded)
568   Вызывает FEditorDelegates::PostPIEStarted.AddRaw(this, &FConcertClientWorkspace::HandlePostPIEStarted)
569   Вызывает FEditorDelegates::OnSwitchBeginPIEAndSIE.AddRaw(this, &FConcertClientWorkspace::HandleSwitchBeginPIEAndSIE)
570   Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FConcertClientWorkspace::HandleEndPIE)
574 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FConcertClientWorkspace::OnEndFrame)
577 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertWorkspaceSyncEndpointEvent>(this, &FConcertClientWorkspace::HandleWorkspaceSyncEndpointEvent)
578 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertWorkspaceSyncActivityEvent>(this, &FConcertClientWorkspace::HandleWorkspaceSyncActivityEvent)
579 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertWorkspaceSyncLockEvent>(this, &FConcertClientWorkspace::HandleWorkspaceSyncLockEvent)
580 Вызывает LiveSession->GetSession().RegisterCustomEventHandler<FConcertWorkspaceSyncCompletedEvent>(this, &FConcertClientWorkspace::HandleWorkspaceSyncCompletedEvent)
```

<a id="sym-144302"></a>

## FConcertClientWorkspace::UnbindSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 583 · function

```
void FConcertClientWorkspace::UnbindSession()
```

AST · строки 583–630

```
585 Если (LiveSession)
587   Вызывает SaveSessionData()
590   Вызывает LiveTransactionAuthors.Reset()
593   Вызывает LockManager.Reset()
596   Вызывает PackageManager.Reset()
599   Вызывает TransactionManager.Reset()
602   Вызывает LiveSession->GetSession().OnConnectionChanged().RemoveAll(this)
604   Ветка препроцессора — #if WITH_EDITOR
606     Вызывает FCoreUObjectDelegates::OnAssetLoaded.RemoveAll(this)
609     Вызывает PackageBridge->OnLocalPackageDiscarded().RemoveAll(this)
612     Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
613     Вызывает FEditorDelegates::OnSwitchBeginPIEAndSIE.RemoveAll(this)
614     Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
618   Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
621   Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertWorkspaceSyncEndpointEvent>(this)
622   Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertWorkspaceSyncActivityEvent>(this)
623   Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertWorkspaceSyncLockEvent>(this)
624   Вызывает LiveSession->GetSession().UnregisterCustomEventHandler<FConcertWorkspaceSyncCompletedEvent>(this)
626   Вызывает DataStore.Reset()
627   Вызывает LiveSession.Reset()
628   Записывает в PackageBridge значение nullptr
```

<a id="sym-144303"></a>

## FConcertClientWorkspace::LoadSessionData

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 632 · function

```
void FConcertClientWorkspace::LoadSessionData()
```

AST · строки 632–646

```
634 Объявляет — FString ClientWorkspaceDataPath = LiveSession->GetSession().GetSessionWorkingDirectory() / TEXT("WorkspaceData.json");
635 Если (TUniquePtr<FArchive> FileReader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*ClientWorkspaceDataPath)))
637   Объявляет — FJsonStructDeserializerBackend Backend(*FileReader);
638   Вызывает FStructDeserializer::Deserialize<FConcertClientWorkspaceData>(SessionData, Backend)
639   Вызывает FileReader->Close()
642 Если (SessionData.SessionIdentifier != LiveSession->GetSession().GetSessionServerEndpointId())
644   Вызывает SessionData.SessionIdentifier.Invalidate()
```

<a id="sym-144304"></a>

## FConcertClientWorkspace::SaveSessionData

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 648 · function

```
void FConcertClientWorkspace::SaveSessionData()
```

AST · строки 648–659

```
650 Записывает в SessionData.SessionIdentifier значение LiveSession->GetSession().GetSessionServerEndpointId()
652 Объявляет — FString ClientWorkspaceDataPath = LiveSession->GetSession().GetSessionWorkingDirectory() / TEXT("WorkspaceData.json");
653 Если (TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*ClientWorkspaceDataPath)))
655   Объявляет — FJsonStructSerializerBackend Backend(*FileWriter, EStructSerializerBackendFlags::Default);
656   Вызывает FStructSerializer::Serialize<FConcertClientWorkspaceData>(SessionData, Backend)
657   Вызывает FileWriter->Close()
```

<a id="sym-144305"></a>

## FConcertClientWorkspace::HandleConnectionChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 661 · function

```
void FConcertClientWorkspace::HandleConnectionChanged(IConcertClientSession & InSession,EConcertConnectionStatus Status)
```

AST · строки 661–740

```
663 Вызывает check(&LiveSession->GetSession() == &InSession)
665 Если (Status == EConcertConnectionStatus::Connected)
667   Если (FileSharingService)
669     Объявляет — const FConcertSessionInfo& SessionInfo = InSession.GetSessionInfo();
670     Вызывает FileSharingService->SetEnabled(SessionInfo.FileSharing.bFileShareEnabled)
671     Если (SessionInfo.FileSharing.bFileShareEnabled)
673       Объявляет — FString WorkspacePath = SessionInfo.FileSharing.FileShareRoot / SessionInfo.SessionName / LiveSession->GetSession().GetSessionClientEndpointId().ToString();
674       Вызывает FileSharingService->SetPath(WorkspacePath)
677     Вызывает UE_LOGF(LogConcert, Display, "File sharing is %ls for session workspace.", FileSharingService->IsEnabled() ? TEXT("enabled") : TEXT("disabled") )
680   Записывает в bHasSyncedWorkspace значение false
681   Записывает в bFinalizeWorkspaceSyncRequested значение false
682   Записывает в InitialSyncSlowTask значение MakeUnique<FScopedSlowTask>(1.0f, LOCTEXT("SynchronizingSession", "Synchronizing Session..."))
683   Вызывает InitialSyncSlowTask->MakeDialogDelayed(1.0f)
685   Вызывает FConcertSlowTaskStackWorkaround::Get().PushTask(InitialSyncSlowTask)
689   Объявляет — FConcertWorkspaceSyncRequestedEvent SyncRequestedEvent;
690   Вызывает LiveSession->GetSessionDatabase().GetActivityMaxId(SyncRequestedEvent.FirstActivityIdToSync)
691   Операция — SyncRequestedEvent.FirstActivityIdToSync++
692   Записывает в SyncRequestedEvent.bEnableLiveSync значение EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableLiveSync)
693   Вызывает LiveSession->GetSession().SendCustomEvent(SyncRequestedEvent, LiveSession->GetSession().GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
696   Ветка препроцессора — #if WITH_EDITOR
697     Если (GUnrealEd)
699       Если (FWorldContext* PIEWorldContext = GUnrealEd->GetPIEWorldContext())
701         Если (UWorld* PIEWorld = PIEWorldContext->World())
704           Объявляет — FConcertPlaySessionEvent PlaySessionEvent;
705           Записывает в PlaySessionEvent.EventType значение EConcertPlaySessionEventType::BeginPlay
706           Записывает в PlaySessionEvent.PlayEndpointId значение LiveSession->GetSession().GetSessionClientEndpointId()
707           Записывает в PlaySessionEvent.PlayPackageName значение PIEWorld->GetOutermost()->GetFName()
708           Записывает в PlaySessionEvent.bIsSimulating значение GUnrealEd->bIsSimulatingInEditor
709           Вызывает LiveSession->GetSession().SendCustomEvent(PlaySessionEvent, LiveSession->GetSession().GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
713     Если (GEditor == nullptr)
715       Объявляет — const bool bLevelInstanceEditorWorldMode = UE::ConcertWorkspace::Private::LevelInstanceForceEditorWorldMode.IsEnabled();
716       Вызывает UE_CLOGF( !bLevelInstanceEditorWorldMode, LogConcert, Warning, "Level Instance Editor World Mode is off. Ensure LevelInstance.ForceEditorWorldMode=1 on startup. Non-editor world mode in -game may cause issues with transaction playback on Level Instance Actors. Forcing this mode to be ON." )
719     Вызывает UE::ConcertWorkspace::Private::LevelInstanceForceEditorWorldMode.SetValueOnce(true)
720     Вызывает UE::ConcertWorkspace::Private::EditorPaths.SetValueOnce(true)
723 Иначе
723   Если (Status == EConcertConnectionStatus::Disconnected)
725     Записывает в bHasSyncedWorkspace значение false
726     Записывает в bFinalizeWorkspaceSyncRequested значение false
727     Вызывает FConcertSlowTaskStackWorkaround::Get().PopTask(MoveTemp(InitialSyncSlowTask))
728     Вызывает UE::ConcertWorkspace::Private::LevelInstanceForceEditorWorldMode.Reset()
729     Вызывает UE::ConcertWorkspace::Private::EditorPaths.Reset()
731     Если (FileSharingService && FileSharingService->IsEnabled())
733       Объявляет — IConcertClientRef ConcertClient = OwnerSyncClient->GetConcertClient();
734       Если (ConcertClient->GetConfiguration()->ClientSettings.bCleanSessionFilesOnDisconnect)
736         Вызывает FileSharingService->Delete(FileSharingService->GetPath())
```

<a id="sym-144306"></a>

## FConcertClientWorkspace::SaveLiveTransactionsToPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 744 · function

```
void FConcertClientWorkspace::SaveLiveTransactionsToPackages()
```

AST · строки 744–755

```
747 Если (GEditor && TransactionManager)
749   Вызывает LiveSession->GetSessionDatabase().EnumeratePackageNamesWithLiveTransactions([this](const FName PackageName) { SaveLiveTransactionsToPackage(PackageName); return true; })
```

<a id="sym-144307"></a>

## FConcertClientWorkspace::SaveLiveTransactionsToPackages::__anon1f60e0cb0602

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 750 · function

```
FConcertClientWorkspace::SaveLiveTransactionsToPackages::__anon1f60e0cb0602(const FName PackageName)
```

Лямбда AST · строки 750–753

```
749 Захват лямбды — [this]
751 Вызывает SaveLiveTransactionsToPackage(PackageName)
752 Возвращает true
```

<a id="sym-144308"></a>

## FConcertClientWorkspace::SaveLiveTransactionsToPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 757 · function

```
void FConcertClientWorkspace::SaveLiveTransactionsToPackage(const FName PackageName)
```

AST · строки 757–802

```
759 Если (GEditor && TransactionManager)
761   Объявляет — bool bHasLiveTransactions = false;
762   Если (LiveSession->GetSessionDatabase().PackageHasLiveTransactions(PackageName, bHasLiveTransactions) && bHasLiveTransactions)
766     Объявляет — IConcertClientPackageBridge::FScopedIgnoreLocalSave IgnorePackageSaveScope(*PackageBridge);
768     Объявляет — const FString PackageNameStr = PackageName.ToString();
769     Объявляет — UPackage* Package = LoadPackage(nullptr, *PackageNameStr, LOAD_None);
770     Если (Package)
773       Вызывает TransactionManager->ProcessPending()
775       Объявляет — UWorld* World = UWorld::FindWorldInPackage(Package);
776       Объявляет — FString PackageFilename;
777       Если (!FPackageName::DoesPackageExist(PackageNameStr, &PackageFilename))
779         Записывает в PackageFilename значение FPackageName::LongPackageNameToFilename(PackageNameStr, World ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension())
782       Объявляет — FSavePackageArgs SaveArgs;
783       Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
784       Записывает в SaveArgs.Error значение GWarn
785       Если (GEditor->SavePackage(Package, World, *PackageFilename, SaveArgs))
789         Если (PackageManager)
791           Объявляет — int64 PackageEventId = 0;
792           Вызывает LiveSession->GetSessionDatabase().AddDummyPackageEvent(PackageName, PackageEventId)
795       Иначе
797         Вызывает UE_LOGF(LogConcert, Warning, "Failed to save package '%ls' when persiting sandbox state!", *PackageNameStr)
```

<a id="sym-144309"></a>

## FConcertClientWorkspace::HandleAssetLoaded

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 804 · function

```
void FConcertClientWorkspace::HandleAssetLoaded(UObject * InAsset)
```

AST · строки 804–811

```
806 Если (TransactionManager && bHasSyncedWorkspace)
808   Объявляет — const FName LoadedPackageName = InAsset->GetOutermost()->GetFName();
809   Вызывает TransactionManager->ReplayTransactions(LoadedPackageName)
```

<a id="sym-144310"></a>

## FConcertClientWorkspace::HandlePackageDiscarded

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 813 · function

```
void FConcertClientWorkspace::HandlePackageDiscarded(UPackage * InPackage)
```

AST · строки 813–832

```
815 Если (bHasSyncedWorkspace && EnumHasAllFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableTransactions | EConcertSyncSessionFlags::ShouldDiscardTransactionsOnPackageUnload))
817   Объявляет — const FName PackageName = InPackage->GetFName();
823   Объявляет — int64 PackageEventId = 0;
824   Вызывает LiveSession->GetSessionDatabase().AddDummyPackageEvent(PackageName, PackageEventId)
827   Если (PackageManager)
829     Вызывает PackageManager->HandlePackageDiscarded(InPackage)
```

<a id="sym-144311"></a>

## FConcertClientWorkspace::HandlePostPIEStarted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 834 · function

```
void FConcertClientWorkspace::HandlePostPIEStarted(const bool InIsSimulating)
```

AST · строки 834–852

```
836 Если (FWorldContext* PIEWorldContext = GUnrealEd->GetPIEWorldContext())
838   Если (UWorld* PIEWorld = PIEWorldContext->World())
841     Объявляет — FConcertPlaySessionEvent PlaySessionEvent;
842     Записывает в PlaySessionEvent.EventType значение EConcertPlaySessionEventType::BeginPlay
843     Записывает в PlaySessionEvent.PlayEndpointId значение LiveSession->GetSession().GetSessionClientEndpointId()
844     Записывает в PlaySessionEvent.PlayPackageName значение PIEWorld->GetOutermost()->GetFName()
845     Записывает в PlaySessionEvent.bIsSimulating значение InIsSimulating
846     Вызывает LiveSession->GetSession().SendCustomEvent(PlaySessionEvent, LiveSession->GetSession().GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
849     Вызывает HandleAssetLoaded(PIEWorld)
```

<a id="sym-144312"></a>

## FConcertClientWorkspace::HandleSwitchBeginPIEAndSIE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 854 · function

```
void FConcertClientWorkspace::HandleSwitchBeginPIEAndSIE(const bool InIsSimulating)
```

AST · строки 854–869

```
856 Если (FWorldContext* PIEWorldContext = GUnrealEd->GetPIEWorldContext())
858   Если (UWorld* PIEWorld = PIEWorldContext->World())
861     Объявляет — FConcertPlaySessionEvent PlaySessionEvent;
862     Записывает в PlaySessionEvent.EventType значение EConcertPlaySessionEventType::SwitchPlay
863     Записывает в PlaySessionEvent.PlayEndpointId значение LiveSession->GetSession().GetSessionClientEndpointId()
864     Записывает в PlaySessionEvent.PlayPackageName значение PIEWorld->GetOutermost()->GetFName()
865     Записывает в PlaySessionEvent.bIsSimulating значение InIsSimulating
866     Вызывает LiveSession->GetSession().SendCustomEvent(PlaySessionEvent, LiveSession->GetSession().GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-144313"></a>

## FConcertClientWorkspace::HandleEndPIE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 871 · function

```
void FConcertClientWorkspace::HandleEndPIE(const bool InIsSimulating)
```

AST · строки 871–886

```
873 Если (FWorldContext* PIEWorldContext = GUnrealEd->GetPIEWorldContext())
875   Если (UWorld* PIEWorld = PIEWorldContext->World())
878     Объявляет — FConcertPlaySessionEvent PlaySessionEvent;
879     Записывает в PlaySessionEvent.EventType значение EConcertPlaySessionEventType::EndPlay
880     Записывает в PlaySessionEvent.PlayEndpointId значение LiveSession->GetSession().GetSessionClientEndpointId()
881     Записывает в PlaySessionEvent.PlayPackageName значение PIEWorld->GetOutermost()->GetFName()
882     Записывает в PlaySessionEvent.bIsSimulating значение InIsSimulating
883     Вызывает LiveSession->GetSession().SendCustomEvent(PlaySessionEvent, LiveSession->GetSession().GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-144314"></a>

## FConcertClientWorkspace::OnEndFrame

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 890 · function

```
void FConcertClientWorkspace::OnEndFrame()
```

AST · строки 890–960

```
892 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertClientWorkspace)
893 Вызывает SCOPED_CONCERT_TRACE(FConcertClientWorkspace_OnEndFrame)
895 Если (CanFinalize())
897   Записывает в bFinalizeWorkspaceSyncRequested значение false
900   Вызывает check(!LiveTransactionAuthors)
901   Записывает в LiveTransactionAuthors значение MakeUnique<FConcertClientLiveTransactionAuthors>(LiveSession.ToSharedRef())
904   Если (InitialSyncSlowTask.IsValid())
906     Вызывает InitialSyncSlowTask->EnterProgressFrame(0.0f, LOCTEXT("ApplyingSynchronizedPackages", "Applying Synchronized Packages..."))
908   Если (PackageManager)
910     Вызывает PackageManager->QueueDirtyPackagesForReload()
911     Вызывает PackageManager->ApplyAllHeadPackageData()
912     Вызывает PackageManager->SynchronizeInMemoryPackages()
916   Если (InitialSyncSlowTask.IsValid())
918     Вызывает InitialSyncSlowTask->EnterProgressFrame(0.0f, LOCTEXT("ApplyingSynchronizedTransactions", "Applying Synchronized Transactions..."))
920   Если (TransactionManager)
922     Вызывает TransactionManager->ReplayAllTransactions()
925     Вызывает TransactionManager->ProcessPending()
929   Записывает в bHasSyncedWorkspace значение true
930   Вызывает FConcertSlowTaskStackWorkaround::Get().PopTask(MoveTemp(InitialSyncSlowTask))
931   Вызывает OnFinalizeWorkspaceSyncCompletedDelegate.Broadcast()
934   Вызывает LiveSession->GetSession().SendCustomEvent(FConcertWorkspaceSyncAndFinalizeCompletedEvent(), LiveSession->GetSession().GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
937 Если (bHasSyncedWorkspace && CanProcessPendingPackages() && !ConcertSyncClientUtil::ShouldDelayTransaction())
939   Если (PackageManager)
941     Вызывает PackageManager->SynchronizeInMemoryPackages()
944   Если (TransactionManager)
946     Вызывает TransactionManager->ProcessPending()
949   Если (bPendingStopIgnoringActivityOnRestore)
951     Объявляет — FConcertIgnoreActivityStateChangedEvent StateChangeEvent{LiveSession->GetSession().GetSessionClientEndpointId(), /*bIgnore*/false};
952     Вызывает LiveSession->GetSession().SendCustomEvent(StateChangeEvent, LiveSession->GetSession().GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
953     Записывает в bPendingStopIgnoringActivityOnRestore значение false
956   Вызывает OnWorkspaceEndFrameCompletedDelegate.Broadcast()
958 Вызывает LiveSession->GetSessionDatabase().UpdateAsynchronousTasks()
959 Объявляет — IConcertClientRef ConcertClient = OwnerSyncClient->GetConcertClient();
```

<a id="sym-144315"></a>

## FConcertClientWorkspace::HandleWorkspaceSyncEndpointEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 962 · function

```
void FConcertClientWorkspace::HandleWorkspaceSyncEndpointEvent(const FConcertSessionContext & Context,const FConcertWorkspaceSyncEndpointEvent & Event)
```

AST · строки 962–973

```
965 Если (InitialSyncSlowTask.IsValid())
967   Записывает в InitialSyncSlowTask->TotalAmountOfWork значение InitialSyncSlowTask->CompletedWork + Event.NumRemainingSyncEvents + 1
968   Вызывает InitialSyncSlowTask->EnterProgressFrame(FMath::Min<float>(Event.NumRemainingSyncEvents, 1.0f), FText::Format(LOCTEXT("SynchronizedEndpointFmt", "Synchronized User {0}..."), FText::AsCultureInvariant(Event.Endpoint.EndpointData.ClientInfo.DisplayName)))
972 Вызывает SetEndpoint(Event.Endpoint.EndpointId, Event.Endpoint.EndpointData)
```

<a id="sym-144316"></a>

## FConcertClientWorkspace::HandleWorkspaceSyncActivityEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 975 · function

```
void FConcertClientWorkspace::HandleWorkspaceSyncActivityEvent(const FConcertSessionContext & Context,const FConcertWorkspaceSyncActivityEvent & Event)
```

AST · строки 975–1026

```
977 Вызывает SCOPED_CONCERT_TRACE(FConcertClientWorkspace_HandleWorkspaceSyncActivityEvent)
979 Объявляет — FStructOnScope ActivityPayload;
980 Вызывает Event.Activity.GetPayload(ActivityPayload)
982 Вызывает check(ActivityPayload.IsValid() && ActivityPayload.GetStruct()->IsChildOf(FConcertSyncActivity::StaticStruct()))
983 Объявляет — FConcertSyncActivity* Activity = (FConcertSyncActivity*)ActivityPayload.GetStructMemory();
984 Вызывает ensureAlwaysMsgf((Activity->Flags & EConcertSyncActivityFlags::Muted) == EConcertSyncActivityFlags::None, TEXT("Clients are not supposed to receive muted activities!"))
987 Если (InitialSyncSlowTask.IsValid())
989   Записывает в InitialSyncSlowTask->TotalAmountOfWork значение InitialSyncSlowTask->CompletedWork + Event.NumRemainingSyncEvents + 1
990   Вызывает InitialSyncSlowTask->EnterProgressFrame(FMath::Min<float>(Event.NumRemainingSyncEvents, 1.0f), FText::Format(LOCTEXT("SynchronizedActivityFmt", "Synchronized Activity {0}..."), Activity->ActivityId))
994 Операция — static_assert(static_cast<uint8>(EConcertSyncActivityEventType::Count) == 6, "If you added an EConcertSyncActivityEventType entry, update this switch");
995 Выбор ветви — switch (Activity->EventType)
997   Ветка EConcertSyncActivityEventType::Connection
998     Вызывает check(ActivityPayload.GetStruct()->IsChildOf(FConcertSyncConnectionActivity::StaticStruct()))
999     Вызывает SetConnectionActivity(*(FConcertSyncConnectionActivity*)Activity)
1000     Выходит из ближайшего цикла или switch — break;
1002   Ветка EConcertSyncActivityEventType::Lock
1003     Вызывает check(ActivityPayload.GetStruct()->IsChildOf(FConcertSyncLockActivity::StaticStruct()))
1004     Вызывает SetLockActivity(*(FConcertSyncLockActivity*)Activity)
1005     Выходит из ближайшего цикла или switch — break;
1007   Ветка EConcertSyncActivityEventType::Transaction
1008     Вызывает check(ActivityPayload.GetStruct()->IsChildOf(FConcertSyncTransactionActivity::StaticStruct()))
1009     Вызывает SetTransactionActivity(*(FConcertSyncTransactionActivity*)Activity)
1010     Выходит из ближайшего цикла или switch — break;
1012   Ветка EConcertSyncActivityEventType::Package
1013     Вызывает check(ActivityPayload.GetStruct()->IsChildOf(FConcertSyncPackageActivity::StaticStruct()))
1014     Вызывает SetPackageActivity(*(FConcertSyncPackageActivity*)Activity)
1015     Выходит из ближайшего цикла или switch — break;
1017   Ветка EConcertSyncActivityEventType::Replication
1018     Вызывает check(ActivityPayload.GetStruct()->IsChildOf(FConcertSyncReplicationActivity::StaticStruct()))
1019     Вызывает SetReplicationActivity(*(FConcertSyncReplicationActivity*)Activity)
1020     Выходит из ближайшего цикла или switch — break;
1022   Ветка default
1023     Вызывает checkf(false, TEXT("Unhandled EConcertSyncActivityEventType when syncing session activity"))
1024     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-144317"></a>

## FConcertClientWorkspace::HandleWorkspaceSyncLockEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1028 · function

```
void FConcertClientWorkspace::HandleWorkspaceSyncLockEvent(const FConcertSessionContext & Context,const FConcertWorkspaceSyncLockEvent & Event)
```

AST · строки 1028–1035

```
1031 Если (LockManager)
1033   Вызывает LockManager->SetLockedResources(Event.LockedResources)
```

<a id="sym-144318"></a>

## FConcertClientWorkspace::HandleWorkspaceSyncCompletedEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1037 · function

```
void FConcertClientWorkspace::HandleWorkspaceSyncCompletedEvent(const FConcertSessionContext & Context,const FConcertWorkspaceSyncCompletedEvent & Event)
```

AST · строки 1037–1042

```
1040 Записывает в bFinalizeWorkspaceSyncRequested значение true
1041 Вызывает OnWorkspaceSyncedDelegate.Broadcast()
```

<a id="sym-144319"></a>

## FConcertClientWorkspace::IsAssetModifiedByOtherClients

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1044 · function

```
bool FConcertClientWorkspace::IsAssetModifiedByOtherClients(const FName & AssetName,int32 * OutOtherClientsWithModifNum,TArray<FConcertClientInfo> * OutOtherClientsWithModifInfo,int32 OtherClientsWithModifMaxFetchNum) const
```

AST · строки 1044–1047

```
1046 Возвращает LiveTransactionAuthors && LiveTransactionAuthors->IsPackageAuthoredByOtherClients(AssetName, OutOtherClientsWithModifNum, OutOtherClientsWithModifInfo, OtherClientsWithModifMaxFetchNum)
```

<a id="sym-144320"></a>

## FConcertClientWorkspace::SetEndpoint

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1049 · function

```
void FConcertClientWorkspace::SetEndpoint(const FGuid & InEndpointId,const FConcertSyncEndpointData & InEndpointData)
```

AST · строки 1049–1056

```
1052 Если (!LiveSession->GetSessionDatabase().SetEndpoint(InEndpointId, InEndpointData))
1054   Вызывает UE_LOGF(LogConcert, Error, "Failed to set endpoint '%ls' on live session '%ls': %ls", *InEndpointId.ToString(), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
```

<a id="sym-144321"></a>

## FConcertClientWorkspace::SetConnectionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1058 · function

```
void FConcertClientWorkspace::SetConnectionActivity(const FConcertSyncConnectionActivity & InConnectionActivity)
```

AST · строки 1058–1069

```
1061 Если (LiveSession->GetSessionDatabase().SetConnectionActivity(InConnectionActivity))
1063   Вызывает PostActivityUpdated(InConnectionActivity)
1065 Иначе
1067   Вызывает UE_LOGF(LogConcert, Error, "Failed to set connection activity '%ls' on live session '%ls': %ls", *LexToString(InConnectionActivity.ActivityId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
```

<a id="sym-144322"></a>

## FConcertClientWorkspace::SetLockActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1071 · function

```
void FConcertClientWorkspace::SetLockActivity(const FConcertSyncLockActivity & InLockActivity)
```

AST · строки 1071–1082

```
1074 Если (LiveSession->GetSessionDatabase().SetLockActivity(InLockActivity))
1076   Вызывает PostActivityUpdated(InLockActivity)
1078 Иначе
1080   Вызывает UE_LOGF(LogConcert, Error, "Failed to set lock activity '%ls' on live session '%ls': %ls", *LexToString(InLockActivity.ActivityId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
```

<a id="sym-144323"></a>

## FConcertClientWorkspace::SetTransactionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1084 · function

```
void FConcertClientWorkspace::SetTransactionActivity(const FConcertSyncTransactionActivity & InTransactionActivity)
```

AST · строки 1084–1103

```
1087 Если (LiveSession->GetSessionDatabase().SetTransactionActivity(InTransactionActivity))
1089   Вызывает PostActivityUpdated(InTransactionActivity)
1090   Если (TransactionManager)
1092     Вызывает TransactionManager->HandleRemoteTransaction(InTransactionActivity.EndpointId, InTransactionActivity.EventId, bHasSyncedWorkspace)
1094   Если (LiveTransactionAuthors)
1096     Вызывает LiveTransactionAuthors->AddLiveTransactionActivity(InTransactionActivity.EndpointId, InTransactionActivity.EventData.Transaction.ModifiedPackages)
1099 Иначе
1101   Вызывает UE_LOGF(LogConcert, Error, "Failed to set transaction activity '%ls' on live session '%ls': %ls", *LexToString(InTransactionActivity.ActivityId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
```

<a id="sym-144324"></a>

## FConcertClientWorkspace::SetPackageActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1105 · function

```
void FConcertClientWorkspace::SetPackageActivity(const FConcertSyncPackageActivity & InPackageActivity)
```

AST · строки 1105–1149

```
1107 Объявляет — const FConcertSyncActivity& PackageActivityBasePart = InPackageActivity;
1108 Объявляет — FConcertSyncPackageEventData PackageActivityEventPart;
1109 Записывает в PackageActivityEventPart.MetaData.PackageRevision значение InPackageActivity.EventData.PackageRevision
1110 Записывает в PackageActivityEventPart.MetaData.PackageInfo значение InPackageActivity.EventData.Package.Info
1112 Объявляет — auto SetPackageActivityFn = [&](const FConcertSyncActivity& BaseActivityPart, FConcertSyncPackageEventData& EventDataPart) { // Update this activity if (LiveSession->GetSessionDatabase().SetPackageActivity(BaseActivityPart, EventDataPart, /*bMetaDataOnly*/false)) { PostActivityUpdated(BaseActivityPart); if (PackageManager) { PackageManager->HandleRemotePackage(InPackageActivity.EndpointId, InPackageActivity.EventId, bHasSyncedWorkspace); } if (LiveTransactionAuthors) { LiveTransactionAuthors->ResolveLiveTransactionAuthorsForPackage(InPackageActivity.EventData.Package.Info.PackageName); } } else { UE_LOGF(LogConcert, Error, "Failed to set package activity '%ls' on live session '%ls': %ls", *LexToString(InPackageActivity.ActivityId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError()); } };
1134 Если (!InPackageActivity.EventData.Package.FileId.IsEmpty())
1136   Объявляет — TSharedPtr<FArchive> PackageDataAr = FileSharingService->CreateReader(InPackageActivity.EventData.Package.FileId);
1137   Записывает в PackageActivityEventPart.PackageDataStream.DataAr значение PackageDataAr.Get()
1138   Записывает в PackageActivityEventPart.PackageDataStream.DataSize значение PackageDataAr ? PackageDataAr->TotalSize() : 0
1139   Вызывает SetPackageActivityFn(PackageActivityBasePart, PackageActivityEventPart)
1141 Иначе
1143   Объявляет — FMemoryReader Ar(InPackageActivity.EventData.Package.PackageData.Bytes);
1144   Записывает в PackageActivityEventPart.PackageDataStream.DataAr значение &Ar
1145   Записывает в PackageActivityEventPart.PackageDataStream.DataSize значение Ar.TotalSize()
1146   Записывает в PackageActivityEventPart.PackageDataStream.DataBlob значение &InPackageActivity.EventData.Package.PackageData.Bytes
1147   Вызывает SetPackageActivityFn(PackageActivityBasePart, PackageActivityEventPart)
```

<a id="sym-144325"></a>

## FConcertClientWorkspace::SetPackageActivity::__anon1f60e0cb0702

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1113 · function

```
FConcertClientWorkspace::SetPackageActivity::__anon1f60e0cb0702(const FConcertSyncActivity& BaseActivityPart, FConcertSyncPackageEventData& EventDataPart)
```

Лямбда AST · строки 1113–1131

```
1112 Захват лямбды — [&]
1115 Если (LiveSession->GetSessionDatabase().SetPackageActivity(BaseActivityPart, EventDataPart, /*bMetaDataOnly*/false))
1117   Вызывает PostActivityUpdated(BaseActivityPart)
1118   Если (PackageManager)
1120     Вызывает PackageManager->HandleRemotePackage(InPackageActivity.EndpointId, InPackageActivity.EventId, bHasSyncedWorkspace)
1122   Если (LiveTransactionAuthors)
1124     Вызывает LiveTransactionAuthors->ResolveLiveTransactionAuthorsForPackage(InPackageActivity.EventData.Package.Info.PackageName)
1127 Иначе
1129   Вызывает UE_LOGF(LogConcert, Error, "Failed to set package activity '%ls' on live session '%ls': %ls", *LexToString(InPackageActivity.ActivityId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
```

<a id="sym-144326"></a>

## FConcertClientWorkspace::SetReplicationActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1151 · function

```
void FConcertClientWorkspace::SetReplicationActivity(const FConcertSyncReplicationActivity & InReplicationActivity)
```

AST · строки 1151–1162

```
1154 Если (LiveSession->GetSessionDatabase().SetReplicationActivity(InReplicationActivity))
1156   Вызывает PostActivityUpdated(InReplicationActivity)
1158 Иначе
1160   Вызывает UE_LOGF(LogConcert, Error, "Failed to set replication activity '%ls' on live session '%ls': %ls", *LexToString(InReplicationActivity.ActivityId), *LiveSession->GetSession().GetName(), *LiveSession->GetSessionDatabase().GetLastError())
```

<a id="sym-144327"></a>

## FConcertClientWorkspace::PostActivityUpdated

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1164 · function

```
void FConcertClientWorkspace::PostActivityUpdated(const FConcertSyncActivity & InActivity)
```

AST · строки 1164–1182

```
1166 Объявляет — FConcertSyncActivity Activity;
1167 Если (LiveSession->GetSessionDatabase().GetActivity(InActivity.ActivityId, Activity))
1169   Объявляет — FConcertSyncEndpointData EndpointData;
1170   Если (LiveSession->GetSessionDatabase().GetEndpoint(InActivity.EndpointId, EndpointData))
1172     Объявляет — FStructOnScope ActivitySummary;
1173     Если (Activity.EventSummary.GetPayload(ActivitySummary))
1175       Вызывает check(ActivitySummary.GetStruct()->IsChildOf(FConcertSyncActivitySummary::StaticStruct()))
1176       Объявляет — const FConcertSyncActivitySummary* ActivitySummaryPtr = (FConcertSyncActivitySummary*)ActivitySummary.GetStructMemory();
1177       Вызывает UE_LOGF(LogConcert, Display, "Synced activity '%ls' produced by endpoint '%ls': %ls", *LexToString(InActivity.ActivityId), *InActivity.EndpointId.ToString(), *ActivitySummaryPtr->ToDisplayText(FText::AsCultureInvariant(EndpointData.ClientInfo.DisplayName)).ToString())
1178       Вызывает OnActivityAddedOrUpdatedDelegate.Broadcast(EndpointData.ClientInfo, Activity, ActivitySummary)
```

<a id="sym-144328"></a>

## FConcertClientWorkspace::SetIgnoreOnRestoreFlagForEmittedActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1184 · function

```
void FConcertClientWorkspace::SetIgnoreOnRestoreFlagForEmittedActivities(bool bIgnore)
```

AST · строки 1184–1199

```
1186 Если (bIgnore)
1188   Объявляет — FConcertIgnoreActivityStateChangedEvent StateChangeEvent{LiveSession->GetSession().GetSessionClientEndpointId(), bIgnore};
1189   Вызывает LiveSession->GetSession().SendCustomEvent(StateChangeEvent, LiveSession->GetSession().GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
1190   Записывает в bPendingStopIgnoringActivityOnRestore значение false
1192 Иначе
1197   Записывает в bPendingStopIgnoringActivityOnRestore значение true
```

<a id="sym-144329"></a>

## FConcertClientWorkspace::CanFinalize

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1201 · function

```
bool FConcertClientWorkspace::CanFinalize() const
```

AST · строки 1201–1213

```
1203 Возвращает bFinalizeWorkspaceSyncRequested && LiveSession->GetSessionDatabase().HasWritePackageTasksCompleted() && Algo::AllOf(CanFinalizeDelegates, [](const TTuple<FName,FCanFinalizeWorkspaceDelegate>& Pair) { if (Pair.Get<1>().IsBound()) { return Pair.Get<1>().Execute(); } return true; })
```

<a id="sym-144330"></a>

## FConcertClientWorkspace::CanFinalize::__anon1f60e0cb0802

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1206 · function

```
FConcertClientWorkspace::CanFinalize::__anon1f60e0cb0802(const TTuple<FName,FCanFinalizeWorkspaceDelegate>& Pair)
```

Лямбда AST · строки 1206–1212

```
1205 Захват лямбды — []
1207 Если (Pair.Get<1>().IsBound())
1209   Возвращает Pair.Get<1>().Execute()
1211 Возвращает true
```

<a id="sym-144331"></a>

## FConcertClientWorkspace::AddWorkspaceFinalizeDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1215 · function

```
void FConcertClientWorkspace::AddWorkspaceFinalizeDelegate(FName InDelegateName,FCanFinalizeWorkspaceDelegate InDelegate)
```

AST · строки 1215–1218

```
1217 Вызывает CanFinalizeDelegates.FindOrAdd(InDelegateName, MoveTemp(InDelegate))
```

<a id="sym-144332"></a>

## FConcertClientWorkspace::RemoveWorkspaceFinalizeDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1220 · function

```
void FConcertClientWorkspace::RemoveWorkspaceFinalizeDelegate(FName InDelegateName)
```

Передаёт управление CanFinalizeDelegates.Remove с аргументами InDelegateName. Сам вызов записан как отдельная инструкция.

AST · строки 1220–1223

```
1222 Вызывает CanFinalizeDelegates.Remove(InDelegateName)
```

<a id="sym-144333"></a>

## FConcertClientWorkspace::AddWorkspaceCanProcessPackagesDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1225 · function

```
void FConcertClientWorkspace::AddWorkspaceCanProcessPackagesDelegate(FName InDelegateName,FCanProcessPendingPackages Delegate)
```

AST · строки 1225–1228

```
1227 Вызывает CanProcessPendingDelegates.FindOrAdd(InDelegateName, MoveTemp(Delegate))
```

<a id="sym-144334"></a>

## FConcertClientWorkspace::RemoveWorkspaceCanProcessPackagesDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1230 · function

```
void FConcertClientWorkspace::RemoveWorkspaceCanProcessPackagesDelegate(FName InDelegateName)
```

Передаёт управление CanProcessPendingDelegates.Remove с аргументами InDelegateName. Сам вызов записан как отдельная инструкция.

AST · строки 1230–1233

```
1232 Вызывает CanProcessPendingDelegates.Remove(InDelegateName)
```

<a id="sym-144335"></a>

## FConcertClientWorkspace::IsReloadingPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1235 · function

```
bool FConcertClientWorkspace::IsReloadingPackage(FName PackageName) const
```

AST · строки 1235–1242

```
1237 Если (PackageManager)
1239   Возвращает PackageManager->IsReloadingPackage(MoveTemp(PackageName))
1241 Возвращает false
```

<a id="sym-144336"></a>

## FConcertClientWorkspace::CanProcessPendingPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1244 · function

```
bool FConcertClientWorkspace::CanProcessPendingPackages() const
```

AST · строки 1244–1255

```
1246 Возвращает LiveSession->GetSessionDatabase().HasWritePackageTasksCompleted() && Algo::AllOf(CanProcessPendingDelegates, [](const TTuple<FName,FCanProcessPendingPackages>& Pair) { if (Pair.Get<1>().IsBound()) { return Pair.Get<1>().Execute(); } return true; })
```

<a id="sym-144337"></a>

## FConcertClientWorkspace::CanProcessPendingPackages::__anon1f60e0cb0902

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.cpp, строка 1248 · function

```
FConcertClientWorkspace::CanProcessPendingPackages::__anon1f60e0cb0902(const TTuple<FName,FCanProcessPendingPackages>& Pair)
```

Лямбда AST · строки 1248–1254

```
1247 Захват лямбды — []
1249 Если (Pair.Get<1>().IsBound())
1251   Возвращает Pair.Get<1>().Execute()
1253 Возвращает true
```

<a id="sym-144338"></a>

## UE::ConcertSyncClient::FSessionBindArgs::IsValid

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 35 · function

```
bool UE::ConcertSyncClient::FSessionBindArgs::IsValid() const
```

AST · строки 35–35

```
35 Возвращает LiveSession->IsValidSession() && Bridges.IsValid()
```

<a id="sym-144339"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 42 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnWorkspaceEndFrameCompleted)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorkspaceEndFrameCompleted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-144340"></a>

## FConcertClientWorkspace::FConcertClientWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 47 · prototype

```
FConcertClientWorkspace::FConcertClientWorkspace(const UE::ConcertSyncClient::FSessionBindArgs & SessionBindArgs,TSharedPtr<IConcertFileSharingService> InFileSharingService,IConcertSyncClient * InOwnerSyncClient)
```

[Разбор связанной реализации](symbols-0145.md#sym-144271)

<a id="sym-144341"></a>

## FConcertClientWorkspace::~FConcertClientWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 48 · prototype

```
FConcertClientWorkspace::~FConcertClientWorkspace()
```

[Разбор связанной реализации](symbols-0145.md#sym-144272)

<a id="sym-144342"></a>

## FConcertClientWorkspace::GetSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 51 · prototype

```
IConcertClientSession & FConcertClientWorkspace::GetSession() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144273)

Комментарий исходника

```
IConcertClientWorkspace interface
```

<a id="sym-144343"></a>

## FConcertClientWorkspace::GetWorkspaceLockId

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 52 · prototype

```
FGuid FConcertClientWorkspace::GetWorkspaceLockId() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144274)

<a id="sym-144344"></a>

## FConcertClientWorkspace::GetResourceLockId

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 53 · prototype

```
FGuid FConcertClientWorkspace::GetResourceLockId(const FName InResourceName) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144275)

<a id="sym-144345"></a>

## FConcertClientWorkspace::AreResourcesLockedBy

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 54 · prototype

```
bool FConcertClientWorkspace::AreResourcesLockedBy(TArrayView<const FName> ResourceNames,const FGuid & ClientId)
```

[Разбор связанной реализации](symbols-0145.md#sym-144276)

<a id="sym-144346"></a>

## FConcertClientWorkspace::LockResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 55 · prototype

```
TFuture<FConcertResourceLockResponse> FConcertClientWorkspace::LockResources(TArray<FName> InResourceNames)
```

[Разбор связанной реализации](symbols-0145.md#sym-144277)

<a id="sym-144347"></a>

## FConcertClientWorkspace::UnlockResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 56 · prototype

```
TFuture<FConcertResourceLockResponse> FConcertClientWorkspace::UnlockResources(TArray<FName> InResourceNames)
```

[Разбор связанной реализации](symbols-0145.md#sym-144278)

<a id="sym-144348"></a>

## FConcertClientWorkspace::HasSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 57 · prototype

```
bool FConcertClientWorkspace::HasSessionChanges() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144279)

<a id="sym-144349"></a>

## FConcertClientWorkspace::GatherSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 58 · prototype

```
TArray<FName> FConcertClientWorkspace::GatherSessionChanges(bool IgnorePersisted=true)
```

[Разбор связанной реализации](symbols-0145.md#sym-144280)

<a id="sym-144350"></a>

## FConcertClientWorkspace::GetValidPackageSessionPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 59 · prototype

```
TOptional<FString> FConcertClientWorkspace::GetValidPackageSessionPath(FName PackageName) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144283)

<a id="sym-144351"></a>

## FConcertClientWorkspace::PersistSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 60 · prototype

```
FPersistResult FConcertClientWorkspace::PersistSessionChanges(FPersistParameters InParam)
```

[Разбор связанной реализации](symbols-0145.md#sym-144284)

<a id="sym-144352"></a>

## FConcertClientWorkspace::HasLiveTransactionSupport

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 61 · prototype

```
bool FConcertClientWorkspace::HasLiveTransactionSupport(UPackage * InPackage) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144285)

<a id="sym-144353"></a>

## FConcertClientWorkspace::ShouldIgnorePackageDirtyEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 62 · prototype

```
bool FConcertClientWorkspace::ShouldIgnorePackageDirtyEvent(class UPackage * InPackage) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144286)

<a id="sym-144354"></a>

## FConcertClientWorkspace::FindTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 63 · prototype

```
bool FConcertClientWorkspace::FindTransactionEvent(const int64 TransactionEventId,FConcertSyncTransactionEvent & OutTransactionEvent,const bool bMetaDataOnly) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144287)

<a id="sym-144355"></a>

## FConcertClientWorkspace::FindOrRequestTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 64 · prototype

```
TFuture<TOptional<FConcertSyncTransactionEvent>> FConcertClientWorkspace::FindOrRequestTransactionEvent(const int64 TransactionEventId,const bool bMetaDataOnly)
```

[Разбор связанной реализации](symbols-0145.md#sym-144288)

<a id="sym-144356"></a>

## FConcertClientWorkspace::FindPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 65 · prototype

```
bool FConcertClientWorkspace::FindPackageEvent(const int64 PackageEventId,FConcertSyncPackageEventMetaData & OutPackageEvent) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144290)

<a id="sym-144357"></a>

## FConcertClientWorkspace::FindReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 66 · prototype

```
bool FConcertClientWorkspace::FindReplicationEvent(const int64 ReplicationEventId,FConcertSyncReplicationEvent & OutReplicationEvent) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144291)

<a id="sym-144358"></a>

## FConcertClientWorkspace::GetActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 67 · prototype

```
void FConcertClientWorkspace::GetActivities(const int64 FirstActivityIdToFetch,const int64 MaxNumActivities,TMap<FGuid,FConcertClientInfo> & OutEndpointClientInfoMap,TArray<FConcertSessionActivity> & OutActivities) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144293)

<a id="sym-144359"></a>

## FConcertClientWorkspace::GetLastActivityId

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 68 · prototype

```
int64 FConcertClientWorkspace::GetLastActivityId() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144295)

<a id="sym-144360"></a>

## FConcertClientWorkspace::OnActivityAddedOrUpdated

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 69 · prototype

```
FOnActivityAddedOrUpdated & FConcertClientWorkspace::OnActivityAddedOrUpdated()
```

[Разбор связанной реализации](symbols-0145.md#sym-144296)

<a id="sym-144361"></a>

## FConcertClientWorkspace::OnWorkspaceSynchronized

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 70 · prototype

```
FOnWorkspaceSynchronized & FConcertClientWorkspace::OnWorkspaceSynchronized()
```

[Разбор связанной реализации](symbols-0145.md#sym-144297)

<a id="sym-144362"></a>

## FConcertClientWorkspace::OnFinalizeWorkspaceSyncCompleted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 71 · prototype

```
FOnFinalizeWorkspaceSyncCompleted & FConcertClientWorkspace::OnFinalizeWorkspaceSyncCompleted()
```

[Разбор связанной реализации](symbols-0145.md#sym-144298)

<a id="sym-144363"></a>

## FConcertClientWorkspace::GetDataStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 73 · prototype

```
IConcertClientDataStore & FConcertClientWorkspace::GetDataStore()
```

[Разбор связанной реализации](symbols-0145.md#sym-144300)

<a id="sym-144364"></a>

## FConcertClientWorkspace::IsAssetModifiedByOtherClients

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 74 · prototype

```
bool FConcertClientWorkspace::IsAssetModifiedByOtherClients(const FName & AssetName,int32 * OutOtherClientsWithModifNum,TArray<FConcertClientInfo> * OutOtherClientsWithModifInfo,int32 OtherClientsWithModifMaxFetchNum) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144319)

<a id="sym-144365"></a>

## FConcertClientWorkspace::SetIgnoreOnRestoreFlagForEmittedActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 75 · prototype

```
void FConcertClientWorkspace::SetIgnoreOnRestoreFlagForEmittedActivities(bool bIgnore)
```

[Разбор связанной реализации](symbols-0145.md#sym-144328)

<a id="sym-144366"></a>

## FConcertClientWorkspace::AddWorkspaceFinalizeDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 77 · prototype

```
void FConcertClientWorkspace::AddWorkspaceFinalizeDelegate(FName InDelegateName,FCanFinalizeWorkspaceDelegate InDelegate)
```

[Разбор связанной реализации](symbols-0145.md#sym-144331)

<a id="sym-144367"></a>

## FConcertClientWorkspace::RemoveWorkspaceFinalizeDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 78 · prototype

```
void FConcertClientWorkspace::RemoveWorkspaceFinalizeDelegate(FName InDelegateName)
```

[Разбор связанной реализации](symbols-0145.md#sym-144332)

<a id="sym-144368"></a>

## FConcertClientWorkspace::AddWorkspaceCanProcessPackagesDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 80 · prototype

```
void FConcertClientWorkspace::AddWorkspaceCanProcessPackagesDelegate(FName InDelegateName,FCanProcessPendingPackages Delegate)
```

[Разбор связанной реализации](symbols-0145.md#sym-144333)

<a id="sym-144369"></a>

## FConcertClientWorkspace::RemoveWorkspaceCanProcessPackagesDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 81 · prototype

```
void FConcertClientWorkspace::RemoveWorkspaceCanProcessPackagesDelegate(FName InDelegateName)
```

[Разбор связанной реализации](symbols-0145.md#sym-144334)

<a id="sym-144370"></a>

## FConcertClientWorkspace::IsReloadingPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 83 · prototype

```
bool FConcertClientWorkspace::IsReloadingPackage(FName PackageName) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144335)

<a id="sym-144371"></a>

## FConcertClientWorkspace::CanProcessPendingPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 86 · prototype

```
bool FConcertClientWorkspace::CanProcessPendingPackages() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144336)

Комментарий исходника

```
Indicates if we can process any pending package updates.
```

<a id="sym-144372"></a>

## FConcertClientWorkspace::CanFinalize

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 89 · prototype

```
bool FConcertClientWorkspace::CanFinalize() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144329)

Комментарий исходника

```
Indicates if we can finalize activity sync.
```

<a id="sym-144373"></a>

## FConcertClientWorkspace::OnWorkspaceEndFrameCompleted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 92 · prototype

```
FOnWorkspaceEndFrameCompleted & FConcertClientWorkspace::OnWorkspaceEndFrameCompleted()
```

[Разбор связанной реализации](symbols-0145.md#sym-144299)

Комментарий исходника

```
Gets the delegate called after the workspace has completed its handling at the end of an engine frame.
```

<a id="sym-144374"></a>

## FConcertClientWorkspace::BindSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 97 · prototype

```
void FConcertClientWorkspace::BindSession(const UE::ConcertSyncClient::FSessionBindArgs & SessionBindArgs)
```

[Разбор связанной реализации](symbols-0145.md#sym-144301)

Комментарий исходника

```
Bind the workspace to this session.
```

<a id="sym-144375"></a>

## FConcertClientWorkspace::UnbindSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 100 · prototype

```
void FConcertClientWorkspace::UnbindSession()
```

[Разбор связанной реализации](symbols-0145.md#sym-144302)

Комментарий исходника

```
Unbind the workspace to its bound session.
```

<a id="sym-144376"></a>

## FConcertClientWorkspace::LoadSessionData

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 105 · prototype

```
void FConcertClientWorkspace::LoadSessionData()
```

[Разбор связанной реализации](symbols-0145.md#sym-144303)

Комментарий исходника

```
Load client side info associated with this session if any. (i.e already persisted files)
```

<a id="sym-144377"></a>

## FConcertClientWorkspace::SaveSessionData

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 110 · prototype

```
void FConcertClientWorkspace::SaveSessionData()
```

[Разбор связанной реализации](symbols-0145.md#sym-144304)

Комментарий исходника

```
Save client side info associated with this session if any. (i.e already persisted files)
```

<a id="sym-144378"></a>

## FConcertClientWorkspace::HandleConnectionChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 113 · prototype

```
void FConcertClientWorkspace::HandleConnectionChanged(IConcertClientSession & InSession,EConcertConnectionStatus Status)
```

[Разбор связанной реализации](symbols-0145.md#sym-144305)

<a id="sym-144379"></a>

## FConcertClientWorkspace::SaveLiveTransactionsToPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 119 · prototype

```
void FConcertClientWorkspace::SaveLiveTransactionsToPackages()
```

[Разбор связанной реализации](symbols-0145.md#sym-144306)

Комментарий исходника

```
Save all live transactions to packages.
```

<a id="sym-144380"></a>

## FConcertClientWorkspace::SaveLiveTransactionsToPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 124 · prototype

```
void FConcertClientWorkspace::SaveLiveTransactionsToPackage(const FName PackageName)
```

[Разбор связанной реализации](symbols-0145.md#sym-144308)

Комментарий исходника

```
Save live transactions, if any, to the specified packages, adding a client side dummy package event to the db
```

<a id="sym-144381"></a>

## FConcertClientWorkspace::HandleAssetLoaded

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 127 · prototype

```
void FConcertClientWorkspace::HandleAssetLoaded(UObject * InAsset)
```

[Разбор связанной реализации](symbols-0145.md#sym-144309)

<a id="sym-144382"></a>

## FConcertClientWorkspace::HandlePackageDiscarded

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 130 · prototype

```
void FConcertClientWorkspace::HandlePackageDiscarded(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-0145.md#sym-144310)

<a id="sym-144383"></a>

## FConcertClientWorkspace::HandlePostPIEStarted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 133 · prototype

```
void FConcertClientWorkspace::HandlePostPIEStarted(const bool InIsSimulating)
```

[Разбор связанной реализации](symbols-0145.md#sym-144311)

<a id="sym-144384"></a>

## FConcertClientWorkspace::HandleSwitchBeginPIEAndSIE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 136 · prototype

```
void FConcertClientWorkspace::HandleSwitchBeginPIEAndSIE(const bool InIsSimulating)
```

[Разбор связанной реализации](symbols-0145.md#sym-144312)

<a id="sym-144385"></a>

## FConcertClientWorkspace::HandleEndPIE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 139 · prototype

```
void FConcertClientWorkspace::HandleEndPIE(const bool InIsSimulating)
```

[Разбор связанной реализации](symbols-0145.md#sym-144313)

<a id="sym-144386"></a>

## FConcertClientWorkspace::OnEndFrame

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 143 · prototype

```
void FConcertClientWorkspace::OnEndFrame()
```

[Разбор связанной реализации](symbols-0145.md#sym-144314)

<a id="sym-144387"></a>

## FConcertClientWorkspace::HandleWorkspaceSyncEndpointEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 146 · prototype

```
void FConcertClientWorkspace::HandleWorkspaceSyncEndpointEvent(const FConcertSessionContext & Context,const FConcertWorkspaceSyncEndpointEvent & Event)
```

[Разбор связанной реализации](symbols-0145.md#sym-144315)

<a id="sym-144388"></a>

## FConcertClientWorkspace::HandleWorkspaceSyncActivityEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 149 · prototype

```
void FConcertClientWorkspace::HandleWorkspaceSyncActivityEvent(const FConcertSessionContext & Context,const FConcertWorkspaceSyncActivityEvent & Event)
```

[Разбор связанной реализации](symbols-0145.md#sym-144316)

<a id="sym-144389"></a>

## FConcertClientWorkspace::HandleWorkspaceSyncLockEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 152 · prototype

```
void FConcertClientWorkspace::HandleWorkspaceSyncLockEvent(const FConcertSessionContext & Context,const FConcertWorkspaceSyncLockEvent & Event)
```

[Разбор связанной реализации](symbols-0145.md#sym-144317)

<a id="sym-144390"></a>

## FConcertClientWorkspace::HandleWorkspaceSyncCompletedEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 155 · prototype

```
void FConcertClientWorkspace::HandleWorkspaceSyncCompletedEvent(const FConcertSessionContext & Context,const FConcertWorkspaceSyncCompletedEvent & Event)
```

[Разбор связанной реализации](symbols-0145.md#sym-144318)

<a id="sym-144391"></a>

## FConcertClientWorkspace::SetEndpoint

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 163 · prototype

```
void FConcertClientWorkspace::SetEndpoint(const FGuid & InEndpointId,const FConcertSyncEndpointData & InEndpointData)
```

[Разбор связанной реализации](symbols-0145.md#sym-144320)

Комментарий исходника

```
Set an endpoint in the session database, creating or replacing it.

@param InEndpointId				The ID of the endpoint to set.
@param InEndpointData			The endpoint data to set.
```

<a id="sym-144392"></a>

## FConcertClientWorkspace::SetConnectionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 171 · prototype

```
void FConcertClientWorkspace::SetConnectionActivity(const FConcertSyncConnectionActivity & InConnectionActivity)
```

[Разбор связанной реализации](symbols-0145.md#sym-144321)

Комментарий исходника

```
Set a connection activity in the session database, creating or replacing it.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).

@param InConnectionActivity		The connection activity to set.
```

<a id="sym-144393"></a>

## FConcertClientWorkspace::SetLockActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 179 · prototype

```
void FConcertClientWorkspace::SetLockActivity(const FConcertSyncLockActivity & InLockActivity)
```

[Разбор связанной реализации](symbols-0145.md#sym-144322)

Комментарий исходника

```
Set a lock activity in the session database, creating or replacing it.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).

@param InLockActivity			The lock activity to set.
```

<a id="sym-144394"></a>

## FConcertClientWorkspace::SetTransactionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 187 · prototype

```
void FConcertClientWorkspace::SetTransactionActivity(const FConcertSyncTransactionActivity & InTransactionActivity)
```

[Разбор связанной реализации](symbols-0145.md#sym-144323)

Комментарий исходника

```
Set a transaction activity in the session database, creating or replacing it.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).

@param InTransactionActivity		The transaction activity to set.
```

<a id="sym-144395"></a>

## FConcertClientWorkspace::SetPackageActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 195 · prototype

```
void FConcertClientWorkspace::SetPackageActivity(const FConcertSyncPackageActivity & InPackageActivity)
```

[Разбор связанной реализации](symbols-0145.md#sym-144324)

Комментарий исходника

```
Set a package activity in the session database, creating or replacing it.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).

@param InPackageActivity		The package activity to set.
```

<a id="sym-144396"></a>

## FConcertClientWorkspace::SetReplicationActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 203 · prototype

```
void FConcertClientWorkspace::SetReplicationActivity(const FConcertSyncReplicationActivity & InReplicationActivity)
```

[Разбор связанной реализации](symbols-0145.md#sym-144326)

Комментарий исходника

```
Set a replication activity in the session database, creating or replacing it.
@note The endpoint ID referenced by the activity must exist in the database (@see SetEndpoint).

@param InReplicationActivity		The replication activity to set.
```

<a id="sym-144397"></a>

## FConcertClientWorkspace::PostActivityUpdated

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 210 · prototype

```
void FConcertClientWorkspace::PostActivityUpdated(const FConcertSyncActivity & InActivity)
```

[Разбор связанной реализации](symbols-0145.md#sym-144327)

Комментарий исходника

```
Called after any updated in the session database.

@param InActivity			The activity that was updated.
```

<a id="sym-144398"></a>

## FConcertClientWorkspace::IsTransactionEventPartiallySynced

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertClientWorkspace.h, строка 217 · prototype

```
bool FConcertClientWorkspace::IsTransactionEventPartiallySynced(const FConcertSyncTransactionEvent & TransactionEvent) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144292)

Комментарий исходника

```
Check whether a transaction activity is partially synced, i.e. that only the meta data
was synced because the activity event was superseded by another one and the transaction data
wasn't required to reconstruct the state of a level.
```

<a id="sym-144399"></a>

## LLM_DECLARE_TAG

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 18 · prototype

```
LLM_DECLARE_TAG(Concert_ConcertSyncClient)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-144400"></a>

## FConcertSyncClient::FConcertSyncClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 21 · function

```
FConcertSyncClient::FConcertSyncClient(const FString & InRole,const UE::ConcertSyncClient::FConcertBridges & InBridges)
```

AST · строки 21–36

```
25 Инициализирует — : ConcertClient(IConcertClientModule::Get().CreateClient(InRole)) , SessionFlags(EConcertSyncSessionFlags::None) , Bridges(InBridges) #if WITH_EDITOR , SequencerManager(MakeUnique<FConcertClientSequencerManager>(this))
32 Вызывает check(Bridges.IsValid())
34 Вызывает ConcertClient->OnSessionStartup().AddRaw(this, &FConcertSyncClient::RegisterConcertSyncHandlers)
35 Вызывает ConcertClient->OnSessionShutdown().AddRaw(this, &FConcertSyncClient::UnregisterConcertSyncHandlers)
```

<a id="sym-144401"></a>

## FConcertSyncClient::~FConcertSyncClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 38 · function

```
FConcertSyncClient::~FConcertSyncClient()
```

AST · строки 38–42

```
40 Вызывает ConcertClient->OnSessionStartup().RemoveAll(this)
41 Вызывает ConcertClient->OnSessionShutdown().RemoveAll(this)
```

<a id="sym-144402"></a>

## FConcertSyncClient::Startup

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 44 · function

```
void FConcertSyncClient::Startup(const UConcertClientConfig * InClientConfig,const EConcertSyncSessionFlags InSessionFlags)
```

AST · строки 44–58

```
46 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertSyncClient)
47 Записывает в SessionFlags значение InSessionFlags
49 Вызывает ConcertClient->Configure(InClientConfig)
50 Вызывает ConcertClient->Startup()
51 Вызывает Bridges.TransactionBridge->StartBridge()
54 Если (InClientConfig->bAutoConnect && ConcertClient->CanAutoConnect())
56   Вызывает ConcertClient->StartAutoConnect()
```

<a id="sym-144403"></a>

## FConcertSyncClient::Shutdown

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 60 · function

```
void FConcertSyncClient::Shutdown()
```

AST · строки 60–64

```
62 Вызывает Bridges.TransactionBridge->StopBridge()
63 Вызывает ConcertClient->Shutdown()
```

<a id="sym-144404"></a>

## FConcertSyncClient::GetConcertClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 66 · function

```
IConcertClientRef FConcertSyncClient::GetConcertClient() const
```

AST · строки 66–69

```
68 Возвращает ConcertClient
```

<a id="sym-144405"></a>

## FConcertSyncClient::GetWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 71 · function

```
TSharedPtr<IConcertClientWorkspace> FConcertSyncClient::GetWorkspace() const
```

AST · строки 71–74

```
73 Возвращает Workspace
```

<a id="sym-144406"></a>

## FConcertSyncClient::GetPresenceManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 76 · function

```
IConcertClientPresenceManager * FConcertSyncClient::GetPresenceManager() const
```

AST · строки 76–83

```
78 Объявляет — IConcertClientPresenceManager* Manager = nullptr;
79 Ветка препроцессора — #if WITH_EDITOR
80   Записывает в Manager значение PresenceManager.Get()
82 Возвращает Manager
```

<a id="sym-144407"></a>

## FConcertSyncClient::GetSequencerManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 85 · function

```
IConcertClientSequencerManager * FConcertSyncClient::GetSequencerManager() const
```

AST · строки 85–92

```
87 Объявляет — IConcertClientSequencerManager* Manager = nullptr;
88 Ветка препроцессора — #if WITH_EDITOR
89   Записывает в Manager значение SequencerManager.Get()
91 Возвращает Manager
```

<a id="sym-144408"></a>

## FConcertSyncClient::GetReplicationManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 94 · function

```
IConcertClientReplicationManager * FConcertSyncClient::GetReplicationManager() const
```

Возвращает результат ReplicationManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает ReplicationManager.Get()
```

<a id="sym-144409"></a>

## FConcertSyncClient::OnWorkspaceStartup

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 99 · function

```
FOnConcertClientWorkspaceStartupOrShutdown & FConcertSyncClient::OnWorkspaceStartup()
```

Границы Ctags · строки 99–102

```
101 Возвращает OnWorkspaceStartupDelegate
```

<a id="sym-144410"></a>

## FConcertSyncClient::OnWorkspaceShutdown

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 104 · function

```
FOnConcertClientWorkspaceStartupOrShutdown & FConcertSyncClient::OnWorkspaceShutdown()
```

Границы Ctags · строки 104–107

```
106 Возвращает OnWorkspaceShutdownDelegate
```

<a id="sym-144411"></a>

## FConcertSyncClient::OnSyncSessionStartup

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 109 · function

```
FOnConcertClientSyncSessionStartupOrShutdown & FConcertSyncClient::OnSyncSessionStartup()
```

Границы Ctags · строки 109–112

```
111 Возвращает OnSyncSessionStartupDelegate
```

<a id="sym-144412"></a>

## FConcertSyncClient::OnSyncSessionShutdown

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 114 · function

```
FOnConcertClientSyncSessionStartupOrShutdown & FConcertSyncClient::OnSyncSessionShutdown()
```

Границы Ctags · строки 114–117

```
116 Возвращает OnSyncSessionShutdownDelegate
```

<a id="sym-144413"></a>

## FConcertSyncClient::PersistSpecificChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 119 · function

```
void FConcertSyncClient::PersistSpecificChanges(TArrayView<const FName> InPackages)
```

AST · строки 119–127

```
121 Ветка препроцессора — #if WITH_EDITOR
122   Если (Workspace)
124     Вызывает Workspace->PersistSessionChanges({ InPackages })
```

<a id="sym-144414"></a>

## FConcertSyncClient::PersistAllSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 129 · function

```
void FConcertSyncClient::PersistAllSessionChanges()
```

AST · строки 129–138

```
131 Ветка препроцессора — #if WITH_EDITOR
132   Если (Workspace)
134     Объявляет — TArray<FName> SessionChanges = Workspace->GatherSessionChanges();
135     Вызывает Workspace->PersistSessionChanges({ SessionChanges })
```

<a id="sym-144415"></a>

## FConcertSyncClient::GetSessionClientActions

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 140 · function

```
void FConcertSyncClient::GetSessionClientActions(const FConcertSessionClientInfo & InClientInfo,TArray<FConcertActionDefinition> & OutActions) const
```

AST · строки 140–148

```
142 Ветка препроцессора — #if WITH_EDITOR
143   Если (PresenceManager)
145     Вызывает PresenceManager->GetPresenceClientActions(InClientInfo, OutActions)
```

<a id="sym-144416"></a>

## FConcertSyncClient::SetFileSharingService

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 150 · function

```
void FConcertSyncClient::SetFileSharingService(TSharedPtr<IConcertFileSharingService> InFileSharingService)
```

AST · строки 150–153

```
152 Вызывает ConcertClient->SetFileSharingService(MoveTemp(InFileSharingService))
```

<a id="sym-144417"></a>

## FConcertSyncClient::CreateWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 155 · function

```
void FConcertSyncClient::CreateWorkspace(const TSharedRef<FConcertSyncClientLiveSession> & InLiveSession)
```

AST · строки 155–163

```
157 Вызывает DestroyWorkspace()
158 Записывает в Workspace значение MakeShared<FConcertClientWorkspace>(UE::ConcertSyncClient::FSessionBindArgs{ InLiveSession, Bridges } , ConcertClient->GetFileSharingService(), this)
159 Вызывает OnWorkspaceStartupDelegate.Broadcast(Workspace)
160 Ветка препроцессора — #if WITH_EDITOR
161   Вызывает SequencerManager->SetActiveWorkspace(Workspace)
```

<a id="sym-144418"></a>

## FConcertSyncClient::DestroyWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 165 · function

```
void FConcertSyncClient::DestroyWorkspace()
```

AST · строки 165–169

```
167 Вызывает OnWorkspaceShutdownDelegate.Broadcast(Workspace)
168 Вызывает Workspace.Reset()
```

<a id="sym-144419"></a>

## FConcertSyncClient::RegisterConcertSyncHandlers

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 171 · function

```
void FConcertSyncClient::RegisterConcertSyncHandlers(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 171–202

```
173 Записывает в LiveSession значение MakeShared<FConcertSyncClientLiveSession>(InSession, SessionFlags)
174 Если (LiveSession->IsValidSession())
176   Вызывает OnSyncSessionStartupDelegate.Broadcast(this)
177   Вызывает CreateWorkspace(LiveSession.ToSharedRef())
180   Если (EnumHasAnyFlags(LiveSession->GetSessionFlags(), EConcertSyncSessionFlags::EnableReplication) && ensure(Bridges.ReplicationBridge))
182     Записывает в ReplicationManager значение MakeUnique<UE::ConcertSyncClient::Replication::FReplicationManager>(InSession, *Bridges.ReplicationBridge, LiveSession->GetSessionFlags())
183     Вызывает ReplicationManager->StartAcceptingJoinRequests()
186   Ветка препроцессора — #if WITH_EDITOR
187     Вызывает PresenceManager.Reset()
188     Если (EnumHasAnyFlags(SessionFlags, EConcertSyncSessionFlags::EnablePresence))
190       Записывает в PresenceManager значение MakeShared<FConcertClientPresenceManager>(InSession)
192     Если (EnumHasAnyFlags(SessionFlags, EConcertSyncSessionFlags::EnableSequencer))
194       Вызывает SequencerManager->Register(InSession)
198 Иначе
200   Вызывает LiveSession.Reset()
```

<a id="sym-144420"></a>

## FConcertSyncClient::GetTransactionBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 204 · function

```
IConcertClientTransactionBridge * FConcertSyncClient::GetTransactionBridge() const
```

AST · строки 204–207

```
206 Возвращает Bridges.TransactionBridge
```

<a id="sym-144421"></a>

## FConcertSyncClient::GetPackageBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 209 · function

```
IConcertClientPackageBridge * FConcertSyncClient::GetPackageBridge() const
```

AST · строки 209–212

```
211 Возвращает Bridges.PackageBridge
```

<a id="sym-144422"></a>

## FConcertSyncClient::GetReplicationBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 214 · function

```
IConcertClientReplicationBridge * FConcertSyncClient::GetReplicationBridge() const
```

AST · строки 214–217

```
216 Возвращает Bridges.ReplicationBridge
```

<a id="sym-144423"></a>

## FConcertSyncClient::UnregisterConcertSyncHandlers

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.cpp, строка 219 · function

```
void FConcertSyncClient::UnregisterConcertSyncHandlers(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 219–229

```
221 Ветка препроцессора — #if WITH_EDITOR
222   Вызывает SequencerManager->Unregister(InSession)
223   Вызывает PresenceManager.Reset()
225 Вызывает ReplicationManager.Reset()
226 Вызывает DestroyWorkspace()
227 Вызывает OnSyncSessionShutdownDelegate.Broadcast(this)
228 Вызывает LiveSession.Reset()
```

<a id="sym-144424"></a>

## FConcertSyncClient::FConcertSyncClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 29 · prototype

```
FConcertSyncClient::FConcertSyncClient(const FString & InRole,const UE::ConcertSyncClient::FConcertBridges & InBridges)
```

[Разбор связанной реализации](symbols-0145.md#sym-144400)

<a id="sym-144425"></a>

## FConcertSyncClient::~FConcertSyncClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 30 · prototype

```
FConcertSyncClient::~FConcertSyncClient()
```

[Разбор связанной реализации](symbols-0145.md#sym-144401)

<a id="sym-144426"></a>

## FConcertSyncClient::Startup

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 33 · prototype

```
void FConcertSyncClient::Startup(const UConcertClientConfig * InClientConfig,const EConcertSyncSessionFlags InSessionFlags)
```

[Разбор связанной реализации](symbols-0145.md#sym-144402)

Комментарий исходника

```
~ IConcertSyncClient interface
```

<a id="sym-144427"></a>

## FConcertSyncClient::Shutdown

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 34 · prototype

```
void FConcertSyncClient::Shutdown()
```

[Разбор связанной реализации](symbols-0145.md#sym-144403)

<a id="sym-144428"></a>

## FConcertSyncClient::GetConcertClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 35 · prototype

```
IConcertClientRef FConcertSyncClient::GetConcertClient() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144404)

<a id="sym-144429"></a>

## FConcertSyncClient::GetWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 36 · prototype

```
TSharedPtr<IConcertClientWorkspace> FConcertSyncClient::GetWorkspace() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144405)

<a id="sym-144430"></a>

## FConcertSyncClient::GetPresenceManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 37 · prototype

```
IConcertClientPresenceManager * FConcertSyncClient::GetPresenceManager() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144406)

<a id="sym-144431"></a>

## FConcertSyncClient::GetSequencerManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 38 · prototype

```
IConcertClientSequencerManager * FConcertSyncClient::GetSequencerManager() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144407)

<a id="sym-144432"></a>

## FConcertSyncClient::GetReplicationManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 39 · prototype

```
IConcertClientReplicationManager * FConcertSyncClient::GetReplicationManager() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144408)

<a id="sym-144433"></a>

## FConcertSyncClient::OnWorkspaceStartup

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 41 · prototype

```
FOnConcertClientWorkspaceStartupOrShutdown & FConcertSyncClient::OnWorkspaceStartup()
```

[Разбор связанной реализации](symbols-0145.md#sym-144409)

<a id="sym-144434"></a>

## FConcertSyncClient::OnWorkspaceShutdown

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 42 · prototype

```
FOnConcertClientWorkspaceStartupOrShutdown & FConcertSyncClient::OnWorkspaceShutdown()
```

[Разбор связанной реализации](symbols-0145.md#sym-144410)

<a id="sym-144435"></a>

## FConcertSyncClient::OnSyncSessionStartup

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 44 · prototype

```
FOnConcertClientSyncSessionStartupOrShutdown & FConcertSyncClient::OnSyncSessionStartup()
```

[Разбор связанной реализации](symbols-0145.md#sym-144411)

<a id="sym-144436"></a>

## FConcertSyncClient::OnSyncSessionShutdown

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 45 · prototype

```
FOnConcertClientSyncSessionStartupOrShutdown & FConcertSyncClient::OnSyncSessionShutdown()
```

[Разбор связанной реализации](symbols-0145.md#sym-144412)

<a id="sym-144437"></a>

## FConcertSyncClient::PersistSpecificChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 47 · prototype

```
void FConcertSyncClient::PersistSpecificChanges(TArrayView<const FName> InPackages)
```

[Разбор связанной реализации](symbols-0145.md#sym-144413)

<a id="sym-144438"></a>

## FConcertSyncClient::PersistAllSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 48 · prototype

```
void FConcertSyncClient::PersistAllSessionChanges()
```

[Разбор связанной реализации](symbols-0145.md#sym-144414)

<a id="sym-144439"></a>

## FConcertSyncClient::GetSessionClientActions

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 49 · prototype

```
void FConcertSyncClient::GetSessionClientActions(const FConcertSessionClientInfo & InClientInfo,TArray<FConcertActionDefinition> & OutActions) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144415)

<a id="sym-144440"></a>

## FConcertSyncClient::SetFileSharingService

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 51 · prototype

```
void FConcertSyncClient::SetFileSharingService(TSharedPtr<IConcertFileSharingService> InFileSharingService)
```

[Разбор связанной реализации](symbols-0145.md#sym-144416)

<a id="sym-144441"></a>

## FConcertSyncClient::GetTransactionBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 52 · prototype

```
IConcertClientTransactionBridge * FConcertSyncClient::GetTransactionBridge() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144420)

<a id="sym-144442"></a>

## FConcertSyncClient::GetPackageBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 53 · prototype

```
IConcertClientPackageBridge * FConcertSyncClient::GetPackageBridge() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144421)

<a id="sym-144443"></a>

## FConcertSyncClient::GetReplicationBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 54 · prototype

```
IConcertClientReplicationBridge * FConcertSyncClient::GetReplicationBridge() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144422)

<a id="sym-144444"></a>

## FConcertSyncClient::CreateWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 57 · prototype

```
void FConcertSyncClient::CreateWorkspace(const TSharedRef<FConcertSyncClientLiveSession> & InLiveSession)
```

[Разбор связанной реализации](symbols-0145.md#sym-144417)

<a id="sym-144445"></a>

## FConcertSyncClient::DestroyWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 58 · prototype

```
void FConcertSyncClient::DestroyWorkspace()
```

[Разбор связанной реализации](symbols-0145.md#sym-144418)

<a id="sym-144446"></a>

## FConcertSyncClient::RegisterConcertSyncHandlers

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 60 · prototype

```
void FConcertSyncClient::RegisterConcertSyncHandlers(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0145.md#sym-144419)

<a id="sym-144447"></a>

## FConcertSyncClient::UnregisterConcertSyncHandlers

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClient.h, строка 61 · prototype

```
void FConcertSyncClient::UnregisterConcertSyncHandlers(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0145.md#sym-144423)

<a id="sym-144448"></a>

## FConcertSyncClientLiveSession::FConcertSyncClientLiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientLiveSession.cpp, строка 7 · function

```
FConcertSyncClientLiveSession::FConcertSyncClientLiveSession(const TSharedRef<IConcertClientSession> & InSession,const EConcertSyncSessionFlags InSessionFlags)
```

AST · строки 7–13

```
8 Инициализирует — : Session(InSession) , SessionFlags(InSessionFlags) , SessionDatabase(MakeUnique<FConcertSyncSessionDatabase>())
12 Вызывает SessionDatabase->Open(Session->GetSessionWorkingDirectory())
```

<a id="sym-144449"></a>

## FConcertSyncClientLiveSession::~FConcertSyncClientLiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientLiveSession.cpp, строка 15 · function

```
FConcertSyncClientLiveSession::~FConcertSyncClientLiveSession()
```

AST · строки 15–19

```
17 Вызывает SessionDatabase->Close()
18 Вызывает SessionDatabase.Reset()
```

<a id="sym-144450"></a>

## FConcertSyncClientLiveSession::IsValidSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientLiveSession.cpp, строка 21 · function

```
bool FConcertSyncClientLiveSession::IsValidSession() const
```

Возвращает результат SessionDatabase->IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает SessionDatabase->IsValid()
```

<a id="sym-144451"></a>

## FConcertSyncClientLiveSession::FConcertSyncClientLiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientLiveSession.h, строка 15 · prototype

```
FConcertSyncClientLiveSession::FConcertSyncClientLiveSession(const TSharedRef<IConcertClientSession> & InSession,const EConcertSyncSessionFlags InSessionFlags)
```

[Разбор связанной реализации](symbols-0145.md#sym-144448)

<a id="sym-144452"></a>

## FConcertSyncClientLiveSession::~FConcertSyncClientLiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientLiveSession.h, строка 16 · prototype

```
FConcertSyncClientLiveSession::~FConcertSyncClientLiveSession()
```

[Разбор связанной реализации](symbols-0145.md#sym-144449)

<a id="sym-144453"></a>

## FConcertSyncClientLiveSession::FConcertSyncClientLiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientLiveSession.h, строка 18 · prototype

```
FConcertSyncClientLiveSession::FConcertSyncClientLiveSession(const FConcertSyncClientLiveSession &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-144454"></a>

## FConcertSyncClientLiveSession::operator =

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientLiveSession.h, строка 19 · prototype

```
FConcertSyncClientLiveSession & FConcertSyncClientLiveSession::operator =(const FConcertSyncClientLiveSession &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-144455"></a>

## FConcertSyncClientLiveSession::FConcertSyncClientLiveSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientLiveSession.h, строка 21 · prototype

```
FConcertSyncClientLiveSession::FConcertSyncClientLiveSession(FConcertSyncClientLiveSession &&)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-144456"></a>

## FConcertSyncClientLiveSession::operator =

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientLiveSession.h, строка 22 · prototype

```
FConcertSyncClientLiveSession & FConcertSyncClientLiveSession::operator =(FConcertSyncClientLiveSession &&)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-144457"></a>

## FConcertSyncClientLiveSession::IsValidSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientLiveSession.h, строка 25 · prototype

```
bool FConcertSyncClientLiveSession::IsValidSession() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144450)

Комментарий исходника

```
Is this a valid session? (ie, has been successfully opened)
```

<a id="sym-144458"></a>

## FConcertSyncClientLiveSession::GetSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientLiveSession.h, строка 28 · function

```
IConcertClientSession & FConcertSyncClientLiveSession::GetSession()
```

Границы Ctags · строки 28–31

```
30 Возвращает *Session
```

<a id="sym-144459"></a>

## FConcertSyncClientLiveSession::GetSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientLiveSession.h, строка 34 · function

```
const IConcertClientSession & FConcertSyncClientLiveSession::GetSession() const
```

Границы Ctags · строки 34–37

```
36 Возвращает *Session
```

<a id="sym-144460"></a>

## FConcertSyncClientLiveSession::GetSessionFlags

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientLiveSession.h, строка 40 · function

```
EConcertSyncSessionFlags FConcertSyncClientLiveSession::GetSessionFlags() const
```

AST · строки 40–43

```
42 Возвращает SessionFlags
```

<a id="sym-144461"></a>

## FConcertSyncClientLiveSession::GetSessionDatabase

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientLiveSession.h, строка 46 · function

```
FConcertSyncSessionDatabase & FConcertSyncClientLiveSession::GetSessionDatabase()
```

Границы Ctags · строки 46–49

```
48 Возвращает *SessionDatabase
```

<a id="sym-144462"></a>

## FConcertSyncClientLiveSession::GetSessionDatabase

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientLiveSession.h, строка 52 · function

```
const FConcertSyncSessionDatabase & FConcertSyncClientLiveSession::GetSessionDatabase() const
```

Границы Ctags · строки 52–55

```
54 Возвращает *SessionDatabase
```

<a id="sym-144463"></a>

## LLM_DEFINE_TAG

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientModule.cpp, строка 18 · prototype

```
LLM_DEFINE_TAG(Concert_ConcertSyncClient)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-144464"></a>

## FConcertSyncClientModule::FConcertSyncClientModule

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientModule.cpp, строка 26 · function

```
FConcertSyncClientModule::FConcertSyncClientModule()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-144465"></a>

## FConcertSyncClientModule::~FConcertSyncClientModule

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientModule.cpp, строка 27 · function

```
FConcertSyncClientModule::~FConcertSyncClientModule()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-144466"></a>

## FConcertSyncClientModule::StartupModule

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientModule.cpp, строка 29 · function

```
void FConcertSyncClientModule::StartupModule()
```

AST · строки 29–35

```
31 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertSyncClient)
32 Записывает в PackageBridge значение MakeUnique<FConcertClientPackageBridge>()
33 Записывает в TransactionBridge значение MakeUnique<FConcertClientTransactionBridge>()
34 Записывает в ReplicationBridge значение MakeUnique<UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge>()
```

<a id="sym-144467"></a>

## FConcertSyncClientModule::ShutdownModule

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientModule.cpp, строка 37 · function

```
void FConcertSyncClientModule::ShutdownModule()
```

AST · строки 37–43

```
39 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertSyncClient)
40 Вызывает PackageBridge.Reset()
41 Вызывает TransactionBridge.Reset()
42 Вызывает ReplicationBridge.Reset()
```

<a id="sym-144468"></a>

## FConcertSyncClientModule::ParseClientSettings

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientModule.cpp, строка 45 · function

```
UConcertClientConfig * FConcertSyncClientModule::ParseClientSettings(const TCHAR * CommandLine)
```

AST · строки 45–121

```
47 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertSyncClient)
49 Объявляет — UConcertClientConfig* ClientConfig = NewObject<UConcertClientConfig>();
51 Если (ClientConfig)
54   Объявляет — auto OverwriteConfigParamIfValid = [CommandLine](FText (*ValidateFunc)(const FString&), const TCHAR* Param, FString& OutParamValue) { FString ParsedParamValue; if (FParse::Value(CommandLine, Param, ParsedParamValue)) // Parameter was supplied on the command line? { if (!ParsedParamValue.IsEmpty() && ValidateFunc) // An empty value is always valid -> it clears the default value, no need to validate. { FText ValidateError = ValidateFunc(ParsedParamValue); if (!ValidateError.IsEmpty()) { UE_LOGF(LogConcert, Warning, "Invalid value for '%ls' parameter. (Reason: %ls). Parameter ignored.", Param, *ValidateError.ToString()); return; } } OutParamValue = ParsedParamValue; // Overwrite the default config value. } };
73   Вызывает OverwriteConfigParamIfValid(nullptr, TEXT("-CONCERTSERVER="), ClientConfig->DefaultServerURL)
74   Вызывает OverwriteConfigParamIfValid(&ConcertSettingsUtils::ValidateSessionName, TEXT("-CONCERTSESSION="), ClientConfig->DefaultSessionName)
75   Вызывает OverwriteConfigParamIfValid(&ConcertSettingsUtils::ValidateSessionName, TEXT("-CONCERTSESSIONTORESTORE="), ClientConfig->DefaultSessionToRestore)
76   Вызывает OverwriteConfigParamIfValid(&ConcertSettingsUtils::ValidateSessionName, TEXT("-CONCERTSAVESESSIONAS="), ClientConfig->DefaultSaveSessionAs)
77   Вызывает OverwriteConfigParamIfValid(&ConcertSettingsUtils::ValidateDisplayName, TEXT("-CONCERTDISPLAYNAME="), ClientConfig->ClientSettings.DisplayName)
78   Вызывает OverwriteConfigParamIfValid(&ConcertSettingsUtils::ValidateFileSharingPath, TEXT("-CONCERTFILESHAREPATH="), ClientConfig->ClientSettings.CloudFileSharingPath.Path)
80   Обновляет ClientConfig->bAutoConnect операцией |= с FParse::Param(CommandLine, TEXT("CONCERTAUTOCONNECT"))
81   Вызывает FParse::Bool(CommandLine, TEXT("-CONCERTAUTOCONNECT="), ClientConfig->bAutoConnect)
83   Обновляет ClientConfig->bShouldPromptForHotReloadOnLevel операцией |= с FParse::Param(CommandLine, TEXT("CONCERTSHOULDPROMPTFORHOTRELOAD"))
84   Вызывает FParse::Bool(CommandLine, TEXT("-CONCERTSHOULDPROMPTFORHOTRELOAD="), ClientConfig->bShouldPromptForHotReloadOnLevel)
86   Обновляет ClientConfig->bRetryAutoConnectOnError операцией |= с FParse::Param(CommandLine, TEXT("CONCERTRETRYAUTOCONNECTONERROR"))
87   Вызывает FParse::Bool(CommandLine, TEXT("-CONCERTRETRYAUTOCONNECTONERROR="), ClientConfig->bRetryAutoConnectOnError)
89   Обновляет ClientConfig->bIsHeadless операцией |= с FParse::Param(CommandLine, TEXT("CONCERTISHEADLESS"))
90   Вызывает FParse::Bool(CommandLine, TEXT("-CONCERTISHEADLESS="), ClientConfig->bIsHeadless)
91   Обновляет ClientConfig->bIsHeadless операцией |= с !FSlateNotificationManager::Get().AreNotificationsAllowed()
93   Обновляет ClientConfig->EndpointSettings.bEnableLogging операцией |= с FParse::Param(CommandLine, TEXT("CONCERTLOGGING"))
94   Вызывает FParse::Bool(CommandLine, TEXT("-CONCERTLOGGING="), ClientConfig->EndpointSettings.bEnableLogging)
96   Обновляет ClientConfig->ClientSettings.bEnableFileSharing операцией |= с FParse::Param(CommandLine, TEXT("CONCERTFILESHARINGENABLED"))
97   Вызывает FParse::Bool(CommandLine, TEXT("-CONCERTFILESHARINGENABLED="), ClientConfig->ClientSettings.bEnableFileSharing)
99   Если (ClientConfig->ClientSettings.CloudFileSharingPath.Path.IsEmpty())
101     Записывает в ClientConfig->ClientSettings.bEnableFileSharing значение false
106   Объявляет — FString CmdTags;
107   Если (FParse::Value(CommandLine, TEXT("-CONCERTTAGS="), CmdTags))
109     Вызывает ClientConfig->ClientSettings.Tags.Reset()
111     Объявляет — TArray<FString> Tags;
112     Вызывает CmdTags.ParseIntoArray(Tags, TEXT("|"), true)
113     Перебор — for (const FString& Tag : Tags)
115       Вызывает ClientConfig->ClientSettings.Tags.Add(FName(*Tag))
120 Возвращает ClientConfig
```

<a id="sym-144469"></a>

## FConcertSyncClientModule::ParseClientSettings::__anon5445a6df0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientModule.cpp, строка 55 · function

```
FConcertSyncClientModule::ParseClientSettings::__anon5445a6df0102(FText (*ValidateFunc)(const FString&), const TCHAR* Param, FString& OutParamValue)
```

Лямбда AST · строки 55–71

```
54 Захват лямбды — [CommandLine]
56 Объявляет — FString ParsedParamValue;
57 Если (FParse::Value(CommandLine, Param, ParsedParamValue))
59   Если (!ParsedParamValue.IsEmpty() && ValidateFunc)
61     Объявляет — FText ValidateError = ValidateFunc(ParsedParamValue);
62     Если (!ValidateError.IsEmpty())
64       Вызывает UE_LOGF(LogConcert, Warning, "Invalid value for '%ls' parameter. (Reason: %ls). Parameter ignored.", Param, *ValidateError.ToString())
65       Завершает вызов без значения
69   Записывает в OutParamValue значение ParsedParamValue
```

<a id="sym-144470"></a>

## FConcertSyncClientModule::CreateClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientModule.cpp, строка 123 · function

```
TSharedRef<IConcertSyncClient> FConcertSyncClientModule::CreateClient(const FString & InRole)
```

AST · строки 123–141

```
125 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertSyncClient)
128 Вызывает Clients.RemoveAll([](TWeakPtr<IConcertSyncClient> WeakClient) { return !WeakClient.IsValid(); })
130 Объявляет — const TSharedRef<IConcertSyncClient> NewClient = MakeShared<FConcertSyncClient>( InRole, UE::ConcertSyncClient::FConcertBridges{ PackageBridge.Get(), TransactionBridge.Get(), ReplicationBridge.Get() });
136 Вызывает NewClient->SetFileSharingService(MakeShared<FConcertCloudFileSharingService>(InRole))
137 Вызывает Clients.Add(NewClient)
138 Вызывает OnClientCreated().Broadcast(NewClient)
140 Возвращает NewClient
```

<a id="sym-144471"></a>

## FConcertSyncClientModule::CreateClient::__anon5445a6df0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientModule.cpp, строка 128 · function

```
FConcertSyncClientModule::CreateClient::__anon5445a6df0202(TWeakPtr<IConcertSyncClient> WeakClient)
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — []
128 Возвращает !WeakClient.IsValid()
```

<a id="sym-144472"></a>

## FConcertSyncClientModule::GetPackageBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientModule.cpp, строка 143 · function

```
IConcertClientPackageBridge & FConcertSyncClientModule::GetPackageBridge()
```

Границы Ctags · строки 143–146

```
145 Возвращает *PackageBridge
```

<a id="sym-144473"></a>

## FConcertSyncClientModule::GetTransactionBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientModule.cpp, строка 148 · function

```
IConcertClientTransactionBridge & FConcertSyncClientModule::GetTransactionBridge()
```

Границы Ctags · строки 148–151

```
150 Возвращает *TransactionBridge
```

<a id="sym-144474"></a>

## FConcertSyncClientModule::GetReplicationBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientModule.cpp, строка 153 · function

```
IConcertClientReplicationBridge & FConcertSyncClientModule::GetReplicationBridge()
```

Границы Ctags · строки 153–156

```
155 Возвращает *ReplicationBridge
```

<a id="sym-144475"></a>

## FConcertSyncClientModule::GetClients

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientModule.cpp, строка 158 · function

```
TArray<TSharedRef<IConcertSyncClient>> FConcertSyncClientModule::GetClients() const
```

AST · строки 158–170

```
160 Объявляет — TArray<TSharedRef<IConcertSyncClient>> ActiveClients;
161 Перебор — for (TWeakPtr<IConcertSyncClient> WeakClient : Clients)
163   Если (TSharedPtr<IConcertSyncClient> Client = WeakClient.Pin())
165     Вызывает ActiveClients.Add(Client.ToSharedRef())
169 Возвращает ActiveClients
```

<a id="sym-144476"></a>

## FConcertSyncClientModule::GetClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientModule.cpp, строка 172 · function

```
TSharedPtr<IConcertSyncClient> FConcertSyncClientModule::GetClient(const FString & InRole) const
```

AST · строки 172–188

```
174 Объявляет — TSharedPtr<IConcertSyncClient> Client;
176 Перебор — for (const TWeakPtr<IConcertSyncClient>& WeakClient : Clients)
178   Если (TSharedPtr<IConcertSyncClient> ClientPtr = WeakClient.Pin())
180     Если (ClientPtr->GetConcertClient()->GetRole() == InRole)
182       Записывает в Client значение ClientPtr
187 Возвращает Client
```

<a id="sym-144477"></a>

## FConcertSyncClientModule::OnClientCreated

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientModule.cpp, строка 190 · function

```
FOnConcertClientCreated & FConcertSyncClientModule::OnClientCreated()
```

Границы Ctags · строки 190–193

```
192 Возвращает OnClientCreatedDelegate
```

<a id="sym-144478"></a>

## IMPLEMENT_MODULE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientModule.cpp, строка 203 · prototype

```
IMPLEMENT_MODULE(FConcertSyncClientModule,ConcertSyncClient)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-144479"></a>

## ConcertSyncClientUtil::IsUserEditing

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 62 · function

```
bool ConcertSyncClientUtil::IsUserEditing()
```

AST · строки 62–85

```
64 Объявляет — static FName SEditableTextType(TEXT("SEditableText"));
65 Объявляет — static FName SMultiLineEditableTextType(TEXT("SMultiLineEditableText"));
67 Ветка препроцессора — #if WITH_EDITOR
68   Если (GUnrealEd)
70     Объявляет — auto IsUserEditingWidget = [] () { bool bIsEditing = false; FSlateApplication& App = FSlateApplication::Get(); App.ForEachUser([&bIsEditing](FSlateUser& User) { TSharedPtr<SWidget> FocusedWidget = User.GetFocusedWidget(); bool bTextWidgetHasFocus = FocusedWidget && (FocusedWidget->GetType() == SEditableTextType || FocusedWidget->GetType() == SMultiLineEditableTextType); bIsEditing |= bTextWidgetHasFocus; }); return bIsEditing; };
80     Возвращает GUnrealEd->IsUserInteracting() || IsUserEditingWidget()
84 Возвращает false
```

<a id="sym-144480"></a>

## ConcertSyncClientUtil::IsUserEditing::__anon0f8852370102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 70 · function

```
ConcertSyncClientUtil::IsUserEditing::__anon0f8852370102()
```

Лямбда AST · строки 70–79

```
70 Захват лямбды — []
71 Объявляет — bool bIsEditing = false;
72 Объявляет — FSlateApplication& App = FSlateApplication::Get();
73 Вызывает App.ForEachUser([&bIsEditing](FSlateUser& User) { TSharedPtr<SWidget> FocusedWidget = User.GetFocusedWidget(); bool bTextWidgetHasFocus = FocusedWidget && (FocusedWidget->GetType() == SEditableTextType || FocusedWidget->GetType() == SMultiLineEditableTextType); bIsEditing |= bTextWidgetHasFocus; })
78 Возвращает bIsEditing
```

<a id="sym-144481"></a>

## ConcertSyncClientUtil::IsUserEditing::__anon0f8852370102::__anon0f8852370202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 73 · function

```
ConcertSyncClientUtil::IsUserEditing::__anon0f8852370102::__anon0f8852370202(FSlateUser& User)
```

Лямбда AST · строки 73–77

```
73 Захват лямбды — [&bIsEditing]
74 Объявляет — TSharedPtr<SWidget> FocusedWidget = User.GetFocusedWidget();
75 Объявляет — bool bTextWidgetHasFocus = FocusedWidget && (FocusedWidget->GetType() == SEditableTextType || FocusedWidget->GetType() == SMultiLineEditableTextType);
76 Обновляет bIsEditing операцией |= с bTextWidgetHasFocus
```

<a id="sym-144482"></a>

## ConcertSyncClientUtil::ShouldDelayTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 87 · function

```
bool ConcertSyncClientUtil::ShouldDelayTransaction()
```

AST · строки 87–110

```
89 Ветка препроцессора — #if WITH_EDITOR
90   Если (CVarDelayApplyingTransactionsWhileEditing.GetValueOnAnyThread() > 0)
92     Объявляет — static FName SEditableTextType(TEXT("SEditableText"));
93     Объявляет — static FName SMultiLineEditableTextType(TEXT("SMultiLineEditableText"));
95     Объявляет — const bool bIsEditing = IsUserEditing();
96     Если (bIsEditing)
98       Объявляет — FSlateApplication& App = FSlateApplication::Get();
99       Объявляет — double LastUpdateTime = App.GetLastUserInteractionTime();
100       Объявляет — double Duration = App.GetCurrentTime() - LastUpdateTime;
101       Если (static_cast<int32>(Duration) > CVarDelayApplyingTransactionsWaitTimeout.GetValueOnAnyThread())
103         Возвращает false
106     Возвращает bIsEditing
109 Возвращает false
```

<a id="sym-144483"></a>

## ConcertSyncClientUtil::CanPerformBlockingAction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 112 · function

```
bool ConcertSyncClientUtil::CanPerformBlockingAction(const bool bBlockDuringInteraction)
```

AST · строки 112–117

```
115 Объявляет — const bool bIsInteracting = bBlockDuringInteraction && GUndo != nullptr;
116 Возвращает !(bIsInteracting || UE::IsSavingPackage() || IsGarbageCollecting())
```

<a id="sym-144484"></a>

## ConcertSyncClientUtil::UpdatePendingKillState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 119 · function

```
void ConcertSyncClientUtil::UpdatePendingKillState(UObject * InObj,const bool bIsPendingKill)
```

AST с фрагментами · строки 119–165

```
121 Объявляет — const bool bWasPendingKill = !IsValid(InObj);
122 Если (bIsPendingKill == bWasPendingKill)
124   Завершает вызов без значения
127 Если (bIsPendingKill)
129   Объявляет — bool bDestructionHandled = false;
131   Если (const UConcertClientObjectFactory* Factory = UConcertClientObjectFactory::FindFactoryForClass(InObj->GetClass()))
133     Записывает в bDestructionHandled значение Factory->DestroyObject(InObj)
136   Если (!bDestructionHandled)
138     Если (AActor* Actor = Cast<AActor>(InObj))
140       Если (UWorld* ActorWorld = Actor->GetWorld())
142         Ветка препроцессора — #if WITH_EDITOR
143           Если (GIsEditor)
145             Записывает в bDestructionHandled значение ActorWorld->EditorDestroyActor(Actor, /*bShouldModifyLevel*/false)
147           Фрагмент с неоднозначным синтаксисом — else
150         Записывает в bDestructionHandled значение ActorWorld->DestroyActor(Actor, /*bNetForce*/false, /*bShouldModifyLevel*/false)
156   Если (!bDestructionHandled)
158     Вызывает InObj->MarkAsGarbage()
161 Иначе
163   Вызывает InObj->ClearGarbage()
```

<a id="sym-144485"></a>

## ConcertSyncClientUtil::AddActorToOwnerLevel

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 167 · function

```
void ConcertSyncClientUtil::AddActorToOwnerLevel(AActor * InActor)
```

AST · строки 167–193

```
169 Если (ULevel* Level = InActor->GetLevel())
171   Если (!Level->TryAddActorToList(InActor, /*bAddUnique*/true))
173     Завершает вызов без значения
176   Ветка препроцессора — #if WITH_EDITOR
177     Если (GIsEditor)
179       Если (Level->IsUsingActorFolders())
181         Вызывает InActor->FixupActorFolder()
184       Вызывает GEngine->BroadcastLevelActorAdded(InActor)
186       Если (UWorld* World = Level->GetWorld())
188         Вызывает World->BroadcastLevelsChanged()
```

<a id="sym-144486"></a>

## ConcertSyncClientUtil::ObjectIdsMatch

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 195 · function

```
bool ConcertSyncClientUtil::ObjectIdsMatch(const FConcertObjectId & One,const FConcertObjectId & Two)
```

Результат определяет оператор == для левого операнда One и правого операнда Two.

AST · строки 195–198

```
197 Возвращает One == Two
```

<a id="sym-144487"></a>

## ConcertSyncClientUtil::GetObjectPathDepth

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 200 · function

```
int32 ConcertSyncClientUtil::GetObjectPathDepth(UObject * InObjToTest)
```

AST · строки 200–208

```
202 Объявляет — int32 Depth = 0;
203 Цикл — for (UObject* Outer = InObjToTest; Outer; Outer = Outer->GetOuter())
205   Операция — ++Depth
207 Возвращает Depth
```

<a id="sym-144488"></a>

## ConcertSyncClientUtil::GetObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 210 · function

```
FGetObjectResult ConcertSyncClientUtil::GetObject(const FConcertObjectId & InObjectId,const FName InNewName,const FName InNewOuterPath,const FName InNewPackageName,const FSoftObjectPath & InSourceObject,const bool bAllowCreate)
```

AST с фрагментами · строки 210–490

```
212 Объявляет — const bool bIsRename = !InNewName.IsNone();
213 Объявляет — const bool bIsOuterChange = !InNewOuterPath.IsNone();
214 Объявляет — const bool bIsPackageChange = !InNewPackageName.IsNone();
216 Объявляет — const FString ObjectOuterPathToFind = InObjectId.ObjectOuterPathName.ToString();
217 Объявляет — const FString ObjectOuterPathToCreate = bIsOuterChange ? InNewOuterPath.ToString() : ObjectOuterPathToFind;
219 Объявляет — const FName ObjectNameToFind = InObjectId.ObjectName;
220 Объявляет — const FName ObjectNameToCreate = bIsRename ? InNewName : ObjectNameToFind;
222 Объявляет — const FName ObjectPackageToAssign = bIsPackageChange ? InNewPackageName : InObjectId.ObjectExternalPackageName;
224 Объявляет — auto FindOrLoadClass = [bAllowCreate](const FName InClassName) -> UClass* { const FString ClassNameStr = InClassName.ToString(); return bAllowCreate ? LoadObject<UClass>(nullptr, *ClassNameStr) : FindObject<UClass>(nullptr, *ClassNameStr); };
233 Объявляет — auto AssignExternalPackage = [bIsPackageChange, &ObjectPackageToAssign, &ObjectNameToCreate](UObject* InObject) { if (bIsPackageChange) { if (ObjectPackageToAssign.IsNone()) { InObject->SetExternalPackage(nullptr); } else // find the new package to assign to the object if (UPackage* NewPackage = FindObject<UPackage>(nullptr, *ObjectPackageToAssign.ToString())) { InObject->SetExternalPackage(NewPackage); } else { UE_LOGF(LogConcert, Warning, "Package '%ls' could not be found and assigned to Object '%ls'.", *ObjectPackageToAssign.ToString(), *ObjectNameToCreate.ToString()); } } };
255 Объявляет — UClass* ObjectClass = FindOrLoadClass(InObjectId.ObjectClassPathName);
256 Если (!ObjectClass)
258   Возвращает FGetObjectResult()
269 Если (UObject* ExistingObjectOuter = FSoftObjectPath(ObjectOuterPathToFind).ResolveObject())
271   Объявляет — UObject* ExistingObject = StaticFindObject(ObjectClass, ExistingObjectOuter, *ObjectNameToFind.ToString(), EFindObjectFlags::ExactClass);
272   Если (!ExistingObject)
275     Если (ExistingObjectOuter->ResolveSubobject(*ObjectNameToFind.ToString(), ExistingObject, /*bLoadIfExists*/true))
278       Если (ExistingObject)
280         Если (ExistingObject->GetClass() != ObjectClass)
282           Записывает в ExistingObject значение nullptr
288   Если (ExistingObject)
290     Объявляет — EGetObjectResultFlags ResultFlags = EGetObjectResultFlags::None;
293     Если (bIsRename || bIsOuterChange)
295       Объявляет — UObject* NewObjectOuter = nullptr;
296       Если (bIsOuterChange)
299         Записывает в NewObjectOuter значение StaticFindObject(UObject::StaticClass(), nullptr, *ObjectOuterPathToCreate)
303       Если (UObject* NewObject = StaticFindObject(ObjectClass, NewObjectOuter ? NewObjectOuter : ExistingObjectOuter, *ObjectNameToCreate.ToString(), EFindObjectFlags::ExactClass))
305         Вызывает UE_LOGF(LogConcert, Warning, "Attempted to rename '%ls' over '%ls'. Re-using the found object instead of performing the rename!", *ExistingObject->GetPathName(), *NewObject->GetPathName())
306         Вызывает UpdatePendingKillState(ExistingObject, /*bIsPendingKill*/true)
307         Обновляет ResultFlags операцией |= с EGetObjectResultFlags::NeedsGC
309         Записывает в ExistingObject значение NewObject
311       Иначе
313         Вызывает ExistingObject->Rename(*ObjectNameToCreate.ToString(), NewObjectOuter)
318     Вызывает ExistingObject->SetFlags((EObjectFlags)InObjectId.ObjectPersistentFlags)
321     Вызывает AssignExternalPackage(ExistingObject)
324     Возвращает FGetObjectResult(ExistingObject, ResultFlags)
328 Объявляет — const UConcertClientObjectFactory* Factory = UConcertClientObjectFactory::FindFactoryForClass(ObjectClass);
333 Объявляет — UObject* NewObjectOuter = FSoftObjectPath(ObjectOuterPathToCreate).ResolveObject();
334 Если (!NewObjectOuter && bAllowCreate && Factory)
336   Вызывает Factory->CreateOuter(NewObjectOuter, ObjectOuterPathToCreate)
338 Если (NewObjectOuter)
341   Если (UObject* NewObject = StaticFindObject(ObjectClass, NewObjectOuter, *ObjectNameToCreate.ToString(), EFindObjectFlags::ExactClass))
344     Вызывает NewObject->SetFlags((EObjectFlags)InObjectId.ObjectPersistentFlags)
347     Вызывает AssignExternalPackage(NewObject)
349     Возвращает FGetObjectResult(NewObject)
352   Если (bAllowCreate)
354     Объявляет — UObject* SourceObject = nullptr;
355     Если (!InSourceObject.IsNull())
357       Записывает в SourceObject значение InSourceObject.ResolveObject()
358       Вызывает UE_CLOGF(!SourceObject, LogConcert, Warning, "Failed to find source object '%ls' for '%ls'. This object will be created from its CDO instead.", *InSourceObject.ToString(), *ObjectNameToCreate.ToString())
360     Если (SourceObject && SourceObject->GetClass() != ObjectClass)
362       Вызывает UE_LOGF(LogConcert, Warning, "Discarding source object '%ls' for '%ls' as it was not the expected class (%ls). This object will be created from its CDO instead.", *InSourceObject.ToString(), *ObjectNameToCreate.ToString(), *ObjectClass->GetPathName())
363       Записывает в SourceObject значение nullptr
366     Объявляет — FGetObjectResult ObjectResult;
367     Записывает в ObjectResult.Factory значение Factory
370     Объявляет — bool bFactoryHandledCreation = false;
371     Если (Factory)
373       Если (SourceObject)
375         Записывает в bFactoryHandledCreation значение Factory->DuplicateObject(ObjectResult.Obj, SourceObject, NewObjectOuter, ObjectClass, ObjectNameToCreate, (EObjectFlags)InObjectId.ObjectPersistentFlags)
377       Иначе
379         Записывает в bFactoryHandledCreation значение Factory->CreateObject(ObjectResult.Obj, NewObjectOuter, ObjectClass, ObjectNameToCreate, (EObjectFlags)InObjectId.ObjectPersistentFlags)
382     Если (!bFactoryHandledCreation)
384       Если (ObjectClass->IsChildOf<AActor>())
387         Если (ULevel* OuterLevel = Cast<ULevel>(NewObjectOuter))
389           Объявляет — UWorld* OwnerWorld = OuterLevel->GetWorld();
390           Если (!OwnerWorld)
392             Записывает в OwnerWorld значение OuterLevel->GetTypedOuter<UWorld>()
395           Если (OwnerWorld)
397             Объявляет — UObject* ExistingObjectOfDifferentClass = StaticFindObjectFast(nullptr, OuterLevel, ObjectNameToCreate);
398             Если (!ExistingObjectOfDifferentClass)
400               Если (SourceObject)
402                 Ветка препроцессора — #if WITH_EDITOR
403                   Если (GIsEditor && !OwnerWorld->IsPlayInEditor())
405                     Объявляет — UEditorActorSubsystem::FActorDuplicateParameters DuplicateParams;
406                     Записывает в DuplicateParams.LevelOverride значение OuterLevel
407                     Записывает в DuplicateParams.bTransact значение false
408                     Записывает в ObjectResult.Obj значение GUnrealEd->GetEditorSubsystem<UEditorActorSubsystem>()->DuplicateActor(CastChecked<AActor>(SourceObject), OwnerWorld, FVector::ZeroVector, DuplicateParams)
409                     Если (ObjectResult.Obj)
411                       Вызывает ObjectResult.Obj->SetFlags((EObjectFlags)InObjectId.ObjectPersistentFlags)
412                       Вызывает ObjectResult.Obj->Rename(*ObjectNameToCreate.ToString(), nullptr, REN_NonTransactional | REN_DoNotDirty)
416                       Объявляет — FDetachmentTransformRules DetachmentRules = FDetachmentTransformRules::KeepWorldTransform;
417                       Записывает в DetachmentRules.bCallModify значение false
418                       Вызывает CastChecked<AActor>(ObjectResult.Obj)->DetachFromActor(DetachmentRules)
421                   Фрагмент с неоднозначным синтаксисом — else
425                 Вызывает checkf(false, TEXT("Duplicating an actor outside of the editor is not currently supported!"))
428               Иначе
430                 Объявляет — FActorSpawnParameters SpawnParams;
431                 Записывает в SpawnParams.Name значение ObjectNameToCreate
432                 Записывает в SpawnParams.OverrideLevel значение OuterLevel
433                 Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
434                 Записывает в SpawnParams.bNoFail значение true
435                 Записывает в SpawnParams.ObjectFlags значение (EObjectFlags)InObjectId.ObjectPersistentFlags
436                 Записывает в ObjectResult.Obj значение OwnerWorld->SpawnActor<AActor>(ObjectClass, FVector::ZeroVector, FRotator::ZeroRotator, SpawnParams)
439             Иначе
441               Вызывает UE_LOGF(LogConcert, Warning, "Actor '%ls' already exists! Expected class: '%ls'", *ExistingObjectOfDifferentClass->GetFullName(), *ObjectClass->GetPathName())
442               Вызывает ensureMsgf(!ExistingObjectOfDifferentClass, TEXT("Actor '%s' already exists! Expected class: '%s'"), *ExistingObjectOfDifferentClass->GetFullName(), *ObjectClass->GetPathName())
445           Иначе
447             Вызывает UE_LOGF(LogConcert, Warning, "Actor '%ls' could not find an owner World! This is unexpected and the Actor will be created via NewObject rather than SpawnActor.", *ObjectNameToCreate.ToString())
450         Иначе
452           Вызывает UE_LOGF(LogConcert, Warning, "Actor '%ls' wasn't directly outered to a Level! This is unexpected and the Actor will be created via NewObject rather than SpawnActor.", *ObjectNameToCreate.ToString())
455       Иначе
457         Если (SourceObject)
459           Записывает в ObjectResult.Obj значение DuplicateObject<UObject>(SourceObject, NewObjectOuter, ObjectNameToCreate)
460           Если (ObjectResult.Obj)
462             Вызывает ObjectResult.Obj->SetFlags((EObjectFlags)InObjectId.ObjectPersistentFlags)
465         Иначе
467           Записывает в ObjectResult.Obj значение NewObject<UObject>(NewObjectOuter, ObjectClass, ObjectNameToCreate, (EObjectFlags)InObjectId.ObjectPersistentFlags)
470         Если (UActorComponent* NewComponent = Cast<UActorComponent>(ObjectResult.Obj))
472           Вызывает NewComponent->RegisterComponent()
477     Если (ObjectResult.Obj)
480       Вызывает AssignExternalPackage(ObjectResult.Obj)
482       Обновляет ObjectResult.Flags операцией |= с EGetObjectResultFlags::NewlyCreated
485     Возвращает ObjectResult
489 Возвращает FGetObjectResult()
```

<a id="sym-144489"></a>

## ConcertSyncClientUtil::GetObject::__anon0f8852370302

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 225 · function

```
UClass * ConcertSyncClientUtil::GetObject::__anon0f8852370302(const FName InClassName)
```

Лямбда AST · строки 225–231

```
224 Захват лямбды — [bAllowCreate]
226 Объявляет — const FString ClassNameStr = InClassName.ToString();
228 Возвращает bAllowCreate ? LoadObject<UClass>(nullptr, *ClassNameStr) : FindObject<UClass>(nullptr, *ClassNameStr)
```

<a id="sym-144490"></a>

## ConcertSyncClientUtil::GetObject::__anon0f8852370402

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 234 · function

```
ConcertSyncClientUtil::GetObject::__anon0f8852370402(UObject* InObject)
```

Лямбда AST · строки 234–252

```
233 Захват лямбды — [bIsPackageChange, &ObjectPackageToAssign, &ObjectNameToCreate]
235 Если (bIsPackageChange)
237   Если (ObjectPackageToAssign.IsNone())
239     Вызывает InObject->SetExternalPackage(nullptr)
241   Иначе
243     Если (UPackage* NewPackage = FindObject<UPackage>(nullptr, *ObjectPackageToAssign.ToString()))
245       Вызывает InObject->SetExternalPackage(NewPackage)
247     Иначе
249       Вызывает UE_LOGF(LogConcert, Warning, "Package '%ls' could not be found and assigned to Object '%ls'.", *ObjectPackageToAssign.ToString(), *ObjectNameToCreate.ToString())
```

<a id="sym-144491"></a>

## ConcertSyncClientUtil::GetExportedProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 492 · function

```
TArray<const FProperty * > ConcertSyncClientUtil::GetExportedProperties(const UStruct * InStruct,const TArray<FName> & InPropertyNames,const bool InIncludeEditorOnlyData)
```

AST · строки 492–506

```
494 Объявляет — TArray<const FProperty*> ExportedProperties;
495 Вызывает ExportedProperties.Reserve(InPropertyNames.Num())
497 Перебор — for (const FName& PropertyName : InPropertyNames)
499   Если (const FProperty* Property = GetExportedProperty(InStruct, PropertyName, InIncludeEditorOnlyData))
501     Вызывает ExportedProperties.Add(Property)
505 Возвращает ExportedProperties
```

<a id="sym-144492"></a>

## ConcertSyncClientUtil::GetExportedProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 508 · function

```
const FProperty * ConcertSyncClientUtil::GetExportedProperty(const UStruct * InStruct,const FName InPropertyName,const bool InIncludeEditorOnlyData)
```

AST · строки 508–519

```
510 Если (const FProperty* Property = FindFProperty<FProperty>(InStruct, InPropertyName))
512   Если (ConcertSyncUtil::CanExportProperty(Property, InIncludeEditorOnlyData))
514     Возвращает Property
518 Возвращает nullptr
```

<a id="sym-144493"></a>

## ConcertSyncClientUtil::SerializeProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 521 · function

```
void ConcertSyncClientUtil::SerializeProperties(FConcertLocalIdentifierTable * InLocalIdentifierTable,const UObject * InObject,const TArray<const FProperty * > & InProperties,const bool InIncludeEditorOnlyData,TArray<FConcertSerializedPropertyData> & OutPropertyDatas)
```

AST · строки 521–529

```
523 Перебор — for (const FProperty* Property : InProperties)
525   Объявляет — FConcertSerializedPropertyData& PropertyData = OutPropertyDatas.AddDefaulted_GetRef();
526   Записывает в PropertyData.PropertyName значение Property->GetFName()
527   Вызывает SerializeProperty(InLocalIdentifierTable, InObject, Property, InIncludeEditorOnlyData, PropertyData.SerializedData)
```

<a id="sym-144494"></a>

## ConcertSyncClientUtil::SerializeProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 531 · function

```
void ConcertSyncClientUtil::SerializeProperty(FConcertLocalIdentifierTable * InLocalIdentifierTable,const UObject * InObject,const FProperty * InProperty,const bool InIncludeEditorOnlyData,TArray<uint8> & OutSerializedData)
```

AST · строки 531–537

```
533 Объявляет — bool bSkipAssets = false;
535 Объявляет — FConcertSyncObjectWriter ObjectWriter(InLocalIdentifierTable, (UObject*)InObject, OutSerializedData, InIncludeEditorOnlyData, bSkipAssets);
536 Вызывает ObjectWriter.SerializeProperty(InProperty, InObject)
```

<a id="sym-144495"></a>

## ConcertSyncClientUtil::SerializeObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 539 · function

```
void ConcertSyncClientUtil::SerializeObject(FConcertLocalIdentifierTable * InLocalIdentifierTable,const UObject * InObject,const TArray<const FProperty * > * InProperties,const bool InIncludeEditorOnlyData,TArray<uint8> & OutSerializedData)
```

AST · строки 539–545

```
541 Объявляет — bool bSkipAssets = false;
543 Объявляет — FConcertSyncObjectWriter ObjectWriter(InLocalIdentifierTable, (UObject*)InObject, OutSerializedData, InIncludeEditorOnlyData, bSkipAssets);
544 Вызывает ObjectWriter.SerializeObject(InObject, InProperties)
```

<a id="sym-144496"></a>

## ConcertSyncClientUtil::FlushPackageLoading

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 547 · function

```
void ConcertSyncClientUtil::FlushPackageLoading(const FName InPackageName)
```

AST · строки 547–550

```
549 Вызывает FlushPackageLoading(InPackageName.ToString())
```

<a id="sym-144497"></a>

## ConcertSyncClientUtil::FlushPackageLoading

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 552 · function

```
void ConcertSyncClientUtil::FlushPackageLoading(const FString & InPackageName,bool bForceBulkDataLoad)
```

AST · строки 552–577

```
554 Если (IsEngineExitRequested())
556   Завершает вызов без значения
559 Объявляет — UPackage* ExistingPackage = FindPackage(nullptr, *InPackageName);
560 Если (ExistingPackage)
562   Если (!ExistingPackage->IsFullyLoaded())
564     Вызывает FlushAsyncLoading()
565     Вызывает ExistingPackage->FullyLoad()
568   Если (bForceBulkDataLoad)
570     Вызывает ResetLoaders(ExistingPackage)
572   Иначе
572     Если (ExistingPackage->GetLinker())
574       Вызывает ExistingPackage->GetLinker()->Detach()
```

<a id="sym-144498"></a>

## ConcertSyncClientUtil::GetDirectoryWatcherModule

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 581 · function

```
FDirectoryWatcherModule & ConcertSyncClientUtil::GetDirectoryWatcherModule()
```

Границы Ctags · строки 581–585

```
583 Объявляет — static const FName DirectoryWatcherModuleName = TEXT("DirectoryWatcher");
584 Возвращает FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(DirectoryWatcherModuleName)
```

<a id="sym-144499"></a>

## ConcertSyncClientUtil::GetDirectoryWatcherModuleIfLoaded

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 587 · function

```
FDirectoryWatcherModule * ConcertSyncClientUtil::GetDirectoryWatcherModuleIfLoaded()
```

AST · строки 587–595

```
589 Объявляет — static const FName DirectoryWatcherModuleName = TEXT("DirectoryWatcher");
590 Если (FModuleManager::Get().IsModuleLoaded(DirectoryWatcherModuleName))
592   Возвращает &FModuleManager::GetModuleChecked<FDirectoryWatcherModule>(DirectoryWatcherModuleName)
594 Возвращает nullptr
```

<a id="sym-144500"></a>

## ConcertSyncClientUtil::GetDirectoryWatcher

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 597 · function

```
IDirectoryWatcher * ConcertSyncClientUtil::GetDirectoryWatcher()
```

AST · строки 597–601

```
599 Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = GetDirectoryWatcherModule();
600 Возвращает DirectoryWatcherModule.Get()
```

<a id="sym-144501"></a>

## ConcertSyncClientUtil::GetDirectoryWatcherIfLoaded

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 603 · function

```
IDirectoryWatcher * ConcertSyncClientUtil::GetDirectoryWatcherIfLoaded()
```

AST · строки 603–610

```
605 Если (FDirectoryWatcherModule* DirectoryWatcherModule = GetDirectoryWatcherModuleIfLoaded())
607   Возвращает DirectoryWatcherModule->Get()
609 Возвращает nullptr
```

<a id="sym-144502"></a>

## ConcertSyncClientUtil::SynchronizeAssetRegistry

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 614 · function

```
void ConcertSyncClientUtil::SynchronizeAssetRegistry()
```

AST · строки 614–625

```
616 Ветка препроцессора — #if WITH_EDITOR
617   Объявляет — IDirectoryWatcher* DirectoryWatcher = GetDirectoryWatcherIfLoaded();
618   Если (!DirectoryWatcher)
620     Завершает вызов без значения
623   Вызывает DirectoryWatcher->Tick(0.0f)
```

<a id="sym-144503"></a>

## ConcertSyncClientUtil::ShouldReloadPersistentLevel

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 627 · function

```
bool ConcertSyncClientUtil::ShouldReloadPersistentLevel(UPackage * PackageToReload)
```

AST · строки 627–643

```
629 Объявляет — UWorld* CurrentWorld = ConcertSyncClientUtil::GetCurrentWorld();
630 Если (CurrentWorld)
632   Объявляет — const TArray<ULevel*> Levels = CurrentWorld->GetLevels();
633   Перебор — for (ULevel* Level : Levels)
635     Если (Level->GetPackage() == PackageToReload)
637       Возвращает true
642 Возвращает false
```

<a id="sym-144504"></a>

## ConcertSyncClientUtil::HotReloadPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 645 · function

```
void ConcertSyncClientUtil::HotReloadPackages(TArrayView<const FName> InPackageNames)
```

AST · строки 645–717

```
647 Если (InPackageNames.Num() == 0)
649   Завершает вызов без значения
652 Ветка препроцессора — #if WITH_EDITOR
654   Вызывает FlushAsyncLoading()
656   Объявляет — bool bRunGC = false;
657   Перебор — for (const FName& PackageName : InPackageNames)
659     Обновляет bRunGC операцией |= с FLinkerLoad::RemoveKnownMissingPackage(PackageName)
661   Если (bRunGC)
663     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
667   Объявляет — bool bAddPersistentLevel = false;
670   Объявляет — TArray<UPackage*> ExistingPackages;
671   Вызывает ExistingPackages.Reserve(InPackageNames.Num())
673   Перебор — for (const FName& PackageName : InPackageNames)
675     Объявляет — UPackage* ExistingPackage = FindPackage(nullptr, *PackageName.ToString());
676     Если (ExistingPackage)
678       Если (ExistingPackage->HasAnyPackageFlags(PKG_NewlyCreated))
680         Вызывает ExistingPackage->ClearPackageFlags(PKG_NewlyCreated)
682       Если (ExistingPackage->ContainsMap())
684         Записывает в bAddPersistentLevel значение ShouldReloadPersistentLevel(ExistingPackage)
687       Если (!ExistingPackage->ContainsMap() || ExistingPackage->IsDirty())
689         Вызывает ExistingPackages.Add(ExistingPackage)
694   Объявляет — UWorld* CurrentWorld = ConcertSyncClientUtil::GetCurrentWorld();
695   Если (CurrentWorld && bAddPersistentLevel)
697     Объявляет — ULevel* PersistentLevel = CurrentWorld->PersistentLevel;
698     Если (PersistentLevel && !ExistingPackages.Contains(PersistentLevel->GetPackage()))
700       Вызывает ExistingPackages.Add(PersistentLevel->GetPackage())
704   Если (ExistingPackages.Num() > 0)
706     Вызывает FlushRenderingCommands()
708     Объявляет — FText ErrorMessage;
709     Вызывает UPackageTools::ReloadPackages(ExistingPackages, ErrorMessage, GetDefault<UConcertSyncConfig>()->bInteractiveHotReload ? UPackageTools::EReloadPackagesInteractionMode::Interactive : UPackageTools::EReloadPackagesInteractionMode::AssumePositive)
711     Если (!ErrorMessage.IsEmpty())
713       Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
```

<a id="sym-144505"></a>

## ConcertSyncClientUtil::PurgePackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 719 · function

```
void ConcertSyncClientUtil::PurgePackages(TArrayView<const FName> InPackageNames)
```

AST · строки 719–813

```
721 Если (InPackageNames.Num() == 0)
723   Завершает вызов без значения
726 Ветка препроцессора — #if WITH_EDITOR
727   Объявляет — TArray<UObject*> ObjectsToPurge;
728   Объявляет — auto CollectObjectToPurge = [&ObjectsToPurge](UObject* InObject) { if (InObject->IsAsset() && GIsEditor) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(InObject); GEditor->GetSelectedObjects()->Deselect(InObject); } ObjectsToPurge.Add(InObject); };
739   Объявляет — bool bEditedMapPurged = false;
740   Объявляет — UWorld* CurrentWorld = GetCurrentWorld();
741   Объявляет — UPackage* EditedMapPackage = CurrentWorld ? CurrentWorld->GetOutermost(): nullptr;
744   Перебор — for (const FName& PackageName : InPackageNames)
746     Объявляет — UPackage* ExistingPackage = FindPackage(nullptr, *PackageName.ToString());
747     Если (ExistingPackage)
750       Вызывает ExistingPackage->SetDirtyFlag(false)
752       Вызывает CollectObjectToPurge(ExistingPackage)
757       Объявляет — TArray<UObject*> ObjectsInPackage;
758       Вызывает ForEachObjectWithPackage(ExistingPackage, [&ObjectsInPackage](UObject* InObject) { ObjectsInPackage.Add(InObject); return true; })
763       Перебор — for (UObject* Subobject : ObjectsInPackage)
765         Вызывает CollectObjectToPurge(Subobject)
768       Обновляет bEditedMapPurged операцией |= с EditedMapPackage == ExistingPackage
773   Вызывает FEditorDelegates::OnAssetsPreDelete.Broadcast(ObjectsToPurge)
776   Перебор — for (UObject* Object : ObjectsToPurge)
778     Если (Object->IsRooted())
780       Вызывает Object->RemoveFromRoot()
782     Вызывает Object->ClearFlags(RF_Public | RF_Standalone)
794   Если (bEditedMapPurged)
797     Объявляет — FString StartupMapPackage = GetDefault<UGameMapsSettings>()->EditorStartupMap.GetLongPackageName();
798     Если (FPackageName::DoesPackageExist(StartupMapPackage))
800       Вызывает UEditorLoadingAndSavingUtils::NewMapFromTemplate(StartupMapPackage, /*bSaveExistingMap*/false)
802     Иначе
804       Вызывает UEditorLoadingAndSavingUtils::NewBlankMap(/*bSaveExistingMap*/false)
808   Иначе
808     Если (ObjectsToPurge.Num() > 0)
810       Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-144506"></a>

## ConcertSyncClientUtil::PurgePackages::__anon0f8852370502

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 729 · function

```
ConcertSyncClientUtil::PurgePackages::__anon0f8852370502(UObject* InObject)
```

Лямбда AST · строки 729–736

```
728 Захват лямбды — [&ObjectsToPurge]
730 Если (InObject->IsAsset() && GIsEditor)
732   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(InObject)
733   Вызывает GEditor->GetSelectedObjects()->Deselect(InObject)
735 Вызывает ObjectsToPurge.Add(InObject)
```

<a id="sym-144507"></a>

## ConcertSyncClientUtil::PurgePackages::__anon0f8852370602

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 759 · function

```
ConcertSyncClientUtil::PurgePackages::__anon0f8852370602(UObject* InObject)
```

Лямбда AST · строки 759–762

```
758 Захват лямбды — [&ObjectsInPackage]
760 Вызывает ObjectsInPackage.Add(InObject)
761 Возвращает true
```

<a id="sym-144508"></a>

## ConcertSyncClientUtil::GetCurrentWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 815 · function

```
UWorld * ConcertSyncClientUtil::GetCurrentWorld()
```

AST с фрагментами · строки 815–830

```
817 Объявляет — UWorld* CurrentWorld = nullptr;
818 Ветка препроцессора — #if WITH_EDITOR
819   Если (GIsEditor)
821     Записывает в CurrentWorld значение GEditor->GetEditorWorldContext().World()
823   Фрагмент с неоднозначным синтаксисом — else
825 Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
827   Записывает в CurrentWorld значение GameEngine->GetGameWorld()
829 Возвращает CurrentWorld
```

<a id="sym-144509"></a>

## ConcertSyncClientUtil::GetExternalPersistentWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 832 · function

```
ULevel * ConcertSyncClientUtil::GetExternalPersistentWorld()
```

AST · строки 832–846

```
834 Ветка препроцессора — #if WITH_EDITOR
835   Объявляет — UWorld* CurrentWorld = ConcertSyncClientUtil::GetCurrentWorld();
836   Если (CurrentWorld)
838     Объявляет — ULevel* PersistentLevel = CurrentWorld->PersistentLevel;
839     Если (PersistentLevel && PersistentLevel->IsUsingExternalObjects())
841       Возвращает PersistentLevel
845 Возвращает nullptr
```

<a id="sym-144510"></a>

## ConcertSyncClientUtil::IsWorldPartitionWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 847 · function

```
bool ConcertSyncClientUtil::IsWorldPartitionWorld()
```

AST · строки 847–857

```
849 Ветка препроцессора — #if WITH_EDITOR
850   Объявляет — UWorld* OwningWorld = GetCurrentWorld();
851   Если (OwningWorld)
853     Возвращает OwningWorld->GetWorldPartition() != nullptr
856 Возвращает false
```

<a id="sym-144511"></a>

## ConcertSyncClientUtil::FillPackageInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.cpp, строка 859 · function

```
FConcertPackageInfo ConcertSyncClientUtil::FillPackageInfo(UPackage * InPackage,UObject * InAsset,const EConcertPackageUpdateType InPackageUpdateType)
```

AST · строки 859–868

```
861 Объявляет — FConcertPackageInfo OutPackageInfo;
862 Объявляет — UObject* Asset = InAsset ? InAsset : InPackage->FindAssetInPackage();
863 Записывает в OutPackageInfo.PackageName значение InPackage->GetFName()
864 Записывает в OutPackageInfo.AssetClass значение Asset ? Asset->GetClass()->GetPathName() : FString()
865 Записывает в OutPackageInfo.PackageFileExtension значение Asset && Asset->IsA<UWorld>()? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension()
866 Записывает в OutPackageInfo.PackageUpdateType значение InPackageUpdateType
867 Возвращает OutPackageInfo
```

<a id="sym-144512"></a>

## ConcertSyncClientUtil::ENUM_CLASS_FLAGS

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 41 · prototype

```
ConcertSyncClientUtil::ENUM_CLASS_FLAGS(EGetObjectResultFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-144513"></a>

## ConcertSyncClientUtil::FGetObjectResult::FGetObjectResult

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 45 · prototype

```
ConcertSyncClientUtil::FGetObjectResult::FGetObjectResult()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-144514"></a>

## ConcertSyncClientUtil::FGetObjectResult::FGetObjectResult

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 47 · function

```
ConcertSyncClientUtil::FGetObjectResult::FGetObjectResult(UObject * InObj,const EGetObjectResultFlags InFlags=EGetObjectResultFlags::None)
```

AST · строки 47–51

```
48 Инициализирует — : Obj(InObj) , Flags(InFlags)
50 Пустое тело функции.
```

<a id="sym-144515"></a>

## ConcertSyncClientUtil::FGetObjectResult::FGetObjectResult

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 53 · function

```
ConcertSyncClientUtil::FGetObjectResult::FGetObjectResult(UObject * InObj,const UConcertClientObjectFactory * InFactory,const EGetObjectResultFlags InFlags)
```

AST · строки 53–58

```
54 Инициализирует — : Obj(InObj) , Factory(InFactory) , Flags(InFlags)
57 Пустое тело функции.
```

<a id="sym-144516"></a>

## ConcertSyncClientUtil::FGetObjectResult::NeedsGC

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 60 · function

```
bool ConcertSyncClientUtil::FGetObjectResult::NeedsGC() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EGetObjectResultFlags::NeedsGC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает EnumHasAnyFlags(Flags, EGetObjectResultFlags::NeedsGC)
```

<a id="sym-144517"></a>

## ConcertSyncClientUtil::FGetObjectResult::NewlyCreated

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 65 · function

```
bool ConcertSyncClientUtil::FGetObjectResult::NewlyCreated() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EGetObjectResultFlags::NewlyCreated. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает EnumHasAnyFlags(Flags, EGetObjectResultFlags::NewlyCreated)
```

<a id="sym-144518"></a>

## ConcertSyncClientUtil::IsUserEditing

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 75 · prototype

```
bool ConcertSyncClientUtil::IsUserEditing()
```

[Разбор связанной реализации](symbols-0145.md#sym-144479)

<a id="sym-144519"></a>

## ConcertSyncClientUtil::ShouldDelayTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 77 · prototype

```
bool ConcertSyncClientUtil::ShouldDelayTransaction()
```

[Разбор связанной реализации](symbols-0145.md#sym-144482)

<a id="sym-144520"></a>

## ConcertSyncClientUtil::CanPerformBlockingAction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 79 · prototype

```
bool ConcertSyncClientUtil::CanPerformBlockingAction(const bool bBlockDuringInteraction=true)
```

[Разбор связанной реализации](symbols-0145.md#sym-144483)

<a id="sym-144521"></a>

## ConcertSyncClientUtil::UpdatePendingKillState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 81 · prototype

```
void ConcertSyncClientUtil::UpdatePendingKillState(UObject * InObj,const bool bIsPendingKill)
```

[Разбор связанной реализации](symbols-0145.md#sym-144484)

<a id="sym-144522"></a>

## ConcertSyncClientUtil::AddActorToOwnerLevel

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 83 · prototype

```
void ConcertSyncClientUtil::AddActorToOwnerLevel(AActor * InActor)
```

[Разбор связанной реализации](symbols-0145.md#sym-144485)

<a id="sym-144523"></a>

## ConcertSyncClientUtil::ObjectIdsMatch

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 85 · prototype

```
bool ConcertSyncClientUtil::ObjectIdsMatch(const FConcertObjectId & One,const FConcertObjectId & Two)
```

[Разбор связанной реализации](symbols-0145.md#sym-144486)

<a id="sym-144524"></a>

## ConcertSyncClientUtil::GetObjectPathDepth

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 87 · prototype

```
int32 ConcertSyncClientUtil::GetObjectPathDepth(UObject * InObjToTest)
```

[Разбор связанной реализации](symbols-0145.md#sym-144487)

<a id="sym-144525"></a>

## ConcertSyncClientUtil::GetObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 89 · prototype

```
FGetObjectResult ConcertSyncClientUtil::GetObject(const FConcertObjectId & InObjectId,const FName InNewName,const FName InNewOuterPath,const FName InNewPackageName,const FSoftObjectPath & InSourceObject,const bool bAllowCreate)
```

[Разбор связанной реализации](symbols-0145.md#sym-144488)

<a id="sym-144526"></a>

## ConcertSyncClientUtil::GetExportedProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 91 · prototype

```
TArray<const FProperty * > ConcertSyncClientUtil::GetExportedProperties(const UStruct * InStruct,const TArray<FName> & InPropertyNames,const bool InIncludeEditorOnlyData)
```

[Разбор связанной реализации](symbols-0145.md#sym-144491)

<a id="sym-144527"></a>

## ConcertSyncClientUtil::GetExportedProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 93 · prototype

```
const FProperty * ConcertSyncClientUtil::GetExportedProperty(const UStruct * InStruct,const FName InPropertyName,const bool InIncludeEditorOnlyData)
```

[Разбор связанной реализации](symbols-0145.md#sym-144492)

<a id="sym-144528"></a>

## ConcertSyncClientUtil::SerializeProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 95 · prototype

```
void ConcertSyncClientUtil::SerializeProperties(FConcertLocalIdentifierTable * InLocalIdentifierTable,const UObject * InObject,const TArray<const FProperty * > & InProperties,const bool InIncludeEditorOnlyData,TArray<FConcertSerializedPropertyData> & OutPropertyDatas)
```

[Разбор связанной реализации](symbols-0145.md#sym-144493)

<a id="sym-144529"></a>

## ConcertSyncClientUtil::SerializeProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 97 · prototype

```
void ConcertSyncClientUtil::SerializeProperty(FConcertLocalIdentifierTable * InLocalIdentifierTable,const UObject * InObject,const FProperty * InProperty,const bool InIncludeEditorOnlyData,TArray<uint8> & OutSerializedData)
```

[Разбор связанной реализации](symbols-0145.md#sym-144494)

<a id="sym-144530"></a>

## ConcertSyncClientUtil::SerializeObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 99 · prototype

```
void ConcertSyncClientUtil::SerializeObject(FConcertLocalIdentifierTable * InLocalIdentifierTable,const UObject * InObject,const TArray<const FProperty * > * InProperties,const bool InIncludeEditorOnlyData,TArray<uint8> & OutSerializedData)
```

[Разбор связанной реализации](symbols-0145.md#sym-144495)

<a id="sym-144531"></a>

## ConcertSyncClientUtil::FlushPackageLoading

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 101 · prototype

```
void ConcertSyncClientUtil::FlushPackageLoading(const FName InPackageName)
```

[Разбор связанной реализации](symbols-0145.md#sym-144496)

<a id="sym-144532"></a>

## ConcertSyncClientUtil::FlushPackageLoading

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 103 · prototype

```
void ConcertSyncClientUtil::FlushPackageLoading(const FString & InPackageName,bool bForceBulkDataLoad=true)
```

[Разбор связанной реализации](symbols-0145.md#sym-144497)

<a id="sym-144533"></a>

## ConcertSyncClientUtil::GetDirectoryWatcherModule

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 112 · prototype

```
FDirectoryWatcherModule & ConcertSyncClientUtil::GetDirectoryWatcherModule()
```

[Разбор связанной реализации](symbols-0145.md#sym-144498)

Комментарий исходника

```
Gets the DirectoryWatcher module.

 The module will be loaded if it is not currently loaded.

 @return: the DirectoryWatcher module
```

<a id="sym-144534"></a>

## ConcertSyncClientUtil::GetDirectoryWatcherModuleIfLoaded

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 118 · prototype

```
FDirectoryWatcherModule * ConcertSyncClientUtil::GetDirectoryWatcherModuleIfLoaded()
```

[Разбор связанной реализации](symbols-0145.md#sym-144499)

Комментарий исходника

```
Gets the DirectoryWatcher module if it is currently loaded.

 @return: a pointer to the DirectoryWatcher module if is currently loaded, or nullptr otherwise
```

<a id="sym-144535"></a>

## ConcertSyncClientUtil::GetDirectoryWatcher

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 126 · prototype

```
IDirectoryWatcher * ConcertSyncClientUtil::GetDirectoryWatcher()
```

[Разбор связанной реализации](symbols-0145.md#sym-144500)

Комментарий исходника

```
Gets the directory watcher.

 The DirectoryWatcher module will be loaded if it is not currently loaded.

 @return: the directory watcher if the platform supports directory watching, or nullptr otherwise
```

<a id="sym-144536"></a>

## ConcertSyncClientUtil::GetDirectoryWatcherIfLoaded

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 132 · prototype

```
IDirectoryWatcher * ConcertSyncClientUtil::GetDirectoryWatcherIfLoaded()
```

[Разбор связанной реализации](symbols-0145.md#sym-144501)

Комментарий исходника

```
Gets the directory watcher if the DirectoryWatcher module is currently loaded.

 @return: the directory watcher if the DirectoryWatcher module is currently loaded and the platform supports directory watching, or nullptr otherwise
```

<a id="sym-144537"></a>

## ConcertSyncClientUtil::SynchronizeAssetRegistry

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 140 · prototype

```
void ConcertSyncClientUtil::SynchronizeAssetRegistry()
```

[Разбор связанной реализации](symbols-0145.md#sym-144502)

Комментарий исходника

```
Synchronizes the Asset Registry.

 This ensures that any pending file changes are completed and that the
 Asset Registry is updated to correctly reflect those changes.
```

<a id="sym-144538"></a>

## ConcertSyncClientUtil::HotReloadPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 142 · prototype

```
void ConcertSyncClientUtil::HotReloadPackages(TArrayView<const FName> InPackageNames)
```

[Разбор связанной реализации](symbols-0145.md#sym-144504)

<a id="sym-144539"></a>

## ConcertSyncClientUtil::PurgePackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 144 · prototype

```
void ConcertSyncClientUtil::PurgePackages(TArrayView<const FName> InPackageNames)
```

[Разбор связанной реализации](symbols-0145.md#sym-144505)

<a id="sym-144540"></a>

## ConcertSyncClientUtil::GetCurrentWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 146 · prototype

```
UWorld * ConcertSyncClientUtil::GetCurrentWorld()
```

[Разбор связанной реализации](symbols-0145.md#sym-144508)

<a id="sym-144541"></a>

## ConcertSyncClientUtil::GetExternalPersistentWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 149 · prototype

```
ULevel * ConcertSyncClientUtil::GetExternalPersistentWorld()
```

[Разбор связанной реализации](symbols-0145.md#sym-144509)

Комментарий исходника

```
Return the Persistent Level if it is currently using external objects, i.e. one file per actor for world partitioning.
```

<a id="sym-144542"></a>

## ConcertSyncClientUtil::IsWorldPartitionWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 152 · prototype

```
bool ConcertSyncClientUtil::IsWorldPartitionWorld()
```

[Разбор связанной реализации](symbols-0145.md#sym-144510)

Комментарий исходника

```
Return true if we are in a world partition world.
```

<a id="sym-144543"></a>

## ConcertSyncClientUtil::FillPackageInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/ConcertSyncClientUtil.h, строка 154 · prototype

```
FConcertPackageInfo ConcertSyncClientUtil::FillPackageInfo(UPackage * InPackage,UObject * InAsset,const EConcertPackageUpdateType InPackageUpdateType)
```

[Разбор связанной реализации](symbols-0145.md#sym-144511)

<a id="sym-144544"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::FConcertClientReplicationBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 14 · function

```
UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::FConcertClientReplicationBridge()
```

AST · строки 14–35

```
18 Если (!GEngine)
20   Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FConcertClientReplicationBridge::SetupEngineDelegates)
22 Иначе
24   Вызывает SetupEngineDelegates()
27 Вызывает OnObjectDiscoveredDelegate.AddLambda([](UObject& Object) { UE_LOGF(LogConcert, Verbose, "Discovered object %ls for replication", *Object.GetPathName()); })
31 Вызывает OnObjectRemovedDelegate.AddLambda([](const FSoftObjectPath& ObjectPath) { UE_LOGF(LogConcert, Verbose, "Removed object %ls from replication", *ObjectPath.ToString()); })
```

<a id="sym-144545"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::FConcertClientReplicationBridge::__anoncdc7a72c0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 28 · function

```
UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::FConcertClientReplicationBridge::__anoncdc7a72c0102(UObject& Object)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — []
29 Вызывает UE_LOGF(LogConcert, Verbose, "Discovered object %ls for replication", *Object.GetPathName())
```

<a id="sym-144546"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::FConcertClientReplicationBridge::__anoncdc7a72c0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 32 · function

```
UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::FConcertClientReplicationBridge::__anoncdc7a72c0202(const FSoftObjectPath& ObjectPath)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — []
33 Вызывает UE_LOGF(LogConcert, Verbose, "Removed object %ls from replication", *ObjectPath.ToString())
```

<a id="sym-144547"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::~FConcertClientReplicationBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 37 · function

```
UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::~FConcertClientReplicationBridge()
```

AST · строки 37–46

```
39 Если (GEngine)
41   Вызывает GEngine->OnWorldAdded().RemoveAll(this)
42   Вызывает GEngine->OnWorldDestroyed().RemoveAll(this)
43   Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
44   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
```

<a id="sym-144548"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::PushTrackedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 48 · function

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::PushTrackedObjects(TArrayView<const FSoftObjectPath> InTrackedObjects)
```

AST · строки 48–72

```
50 Объявляет — TSet<UObject*> ResolvedObjects;
52 Перебор — for (const FSoftObjectPath& TrackedObjectPath : InTrackedObjects)
54   Объявляет — FTrackedObjectInfo& TrackedObject = TrackedObjects.FindOrAdd(TrackedObjectPath);
55   Операция — ++TrackedObject.TrackCounter
56   Если (!TrackedObject.ResolvedObject.IsValid())
58     Объявляет — UObject* ResolvedObject = FindObjectIfAvailable(TrackedObjectPath);
59     Записывает в TrackedObject.ResolvedObject значение ResolvedObject
60     Если (ResolvedObject)
62       Вызывает ResolvedObjects.Add(ResolvedObject)
68 Перебор — for (UObject* ResolvedObject : ResolvedObjects)
70   Вызывает OnObjectDiscoveredDelegate.Broadcast(*ResolvedObject)
```

<a id="sym-144549"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::PopTrackedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 74 · function

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::PopTrackedObjects(TArrayView<const FSoftObjectPath> InTrackedObjects)
```

AST · строки 74–94

```
76 Перебор — for (const FSoftObjectPath& TrackedObjectPath : InTrackedObjects)
78   Объявляет — FTrackedObjectInfo* TrackedObject = TrackedObjects.Find(TrackedObjectPath);
79   Если (!TrackedObject)
81     Вызывает UE_LOGF(LogConcert, Warning, "Object %ls was requested to not be tracked but was it already wasn't.", *TrackedObjectPath.ToString())
82     Переходит к следующей итерации — continue;
85   Если (TrackedObject->TrackCounter == 1)
87     Вызывает TrackedObjects.Remove(TrackedObjectPath)
89   Иначе
91     Операция — --TrackedObject->TrackCounter
```

<a id="sym-144550"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::IsObjectAvailable

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 96 · function

```
bool UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::IsObjectAvailable(const FSoftObjectPath & Path)
```

AST · строки 96–100

```
99 Возвращает FindObjectIfAvailable(Path) != nullptr
```

<a id="sym-144551"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::FindObjectIfAvailable

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 102 · function

```
UObject * UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::FindObjectIfAvailable(const FSoftObjectPath & Path)
```

AST · строки 102–135

```
107 Объявляет — FTrackedObjectInfo* ObjectInfo = TrackedObjects.Find(Path);
108 Объявляет — const bool bObjectWasInCache = ObjectInfo && ObjectInfo->ResolvedObject.IsValid();
109 Если (bObjectWasInCache)
111   Если (Path == ObjectInfo->ResolvedObject.Get())
113     Возвращает ObjectInfo->ResolvedObject.Get()
115   Вызывает UE_LOGF(LogConcert, Verbose, "Replicated object %ls was renamed to %ls. Resolving new target object...", *Path.ToString(), *ObjectInfo->ResolvedObject->GetPathName())
119 Объявляет — UObject* Object = Path.ResolveObject();
120 Вызывает UE_CLOGF(Object && !Object->IsInA(UWorld::StaticClass()), LogConcert, Warning, "Object %ls is not in any UWorld. The replication system was designed to work with objects in UWorlds.", *Path.ToString())
123 Если (Object)
125   Записывает в ObjectInfo значение ObjectInfo ? ObjectInfo : &TrackedObjects.Add(Path)
126   Записывает в ObjectInfo->ResolvedObject значение Object
128 Иначе
131   Вызывает UE_CLOGF(bObjectWasInCache, LogConcert, Warning, "Replicated object %ls was renamed to %ls. The target object was not replaced by any new object so it will stop being replicated.", *Path.ToString(), *ObjectInfo->ResolvedObject.Get()->GetPathName())
134 Возвращает Object
```

<a id="sym-144552"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::SetupEngineDelegates

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 137 · function

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::SetupEngineDelegates()
```

AST · строки 137–148

```
139 Если (ensure(GEngine))
141   Вызывает GEngine->OnWorldAdded().AddRaw(this, &FConcertClientReplicationBridge::SetupWorld)
142   Вызывает GEngine->OnWorldDestroyed().AddRaw(this, &FConcertClientReplicationBridge::CleanupWorld)
145   Вызывает GEngine->OnLevelActorAdded().AddRaw(this, &FConcertClientReplicationBridge::DiscoverTrackedObjectsInActor)
146   Вызывает GEngine->OnLevelActorDeleted().AddRaw(this, &FConcertClientReplicationBridge::RemoveDiscoveredObjectsInActor)
```

<a id="sym-144553"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::SetupWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 150 · function

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::SetupWorld(UWorld * World)
```

AST · строки 150–160

```
153 Если (World->IsPreviewWorld())
155   Завершает вызов без значения
158 Вызывает LoadedWorlds.Add(World)
159 Вызывает DiscoverTrackedObjectsInWorld(*World)
```

<a id="sym-144554"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::CleanupWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 162 · function

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::CleanupWorld(UWorld * World)
```

AST · строки 162–170

```
164 Объявляет — const int32 NumRemoved = LoadedWorlds.Remove(World);
165 Объявляет — bool bRemovedAnything = NumRemoved > 0;
166 Если (bRemovedAnything)
168   Вызывает RemoveDiscoveredObjectsInWorld(*World)
```

<a id="sym-144555"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::DiscoverTrackedObjectsInWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 172 · function

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::DiscoverTrackedObjectsInWorld(UWorld & World)
```

AST · строки 172–197

```
174 Вызывает UE_LOGF(LogConcert, Verbose, "Discovering objects in world %ls for replication", *World.GetPathName())
176 Объявляет — TArray<TWeakObjectPtr<UObject>> DeferredDiscoveredObjects;
178 Перебор — for (TPair<FSoftObjectPath, FTrackedObjectInfo>& Pair : TrackedObjects)
180   Объявляет — FTrackedObjectInfo& ObjectInfo = Pair.Value;
181   Если (ObjectInfo.ResolvedObject.IsValid())
183     Переходит к следующей итерации — continue;
186   Объявляет — const FSoftObjectPath& ObjectPath = Pair.Key;
187   Объявляет — UObject* Object = ObjectPath.ResolveObject();
189   Если (Object && Object->IsIn(&World))
191     Записывает в ObjectInfo.ResolvedObject значение Object
192     Вызывает DeferredDiscoveredObjects.Emplace(Object)
196 Вызывает MarkAsDiscovered(DeferredDiscoveredObjects)
```

<a id="sym-144556"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::RemoveDiscoveredObjectsInWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 199 · function

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::RemoveDiscoveredObjectsInWorld(UWorld & World)
```

AST · строки 199–223

```
201 Вызывает UE_LOGF(LogConcert, Verbose, "Removing objects from world %ls for replication", *World.GetPathName())
203 Объявляет — TArray<FSoftObjectPath> DeferredHiddenObjects;
205 Перебор — for (TPair<FSoftObjectPath, FTrackedObjectInfo>& Pair : TrackedObjects)
207   Объявляет — TWeakObjectPtr<UObject>& WeakObject = Pair.Value.ResolvedObject;
208   Если (WeakObject.IsStale())
210     Вызывает WeakObject.Reset()
211     Вызывает DeferredHiddenObjects.Add(Pair.Key)
214   Иначе
214     Если (UObject* Object = Pair.Key.ResolveObject() ; Object && Object->IsIn(&World))
217       Вызывает WeakObject.Reset()
218       Вызывает DeferredHiddenObjects.Add(Pair.Key)
222 Вызывает MarkAsUndiscovered(DeferredHiddenObjects)
```

<a id="sym-144557"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::DiscoverTrackedObjectsIn

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 225 · function

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::DiscoverTrackedObjectsIn(UObject * AnalysedObject)
```

AST · строки 225–251

```
227 Объявляет — TArray<TWeakObjectPtr<UObject>> FoundObjects;
228 Объявляет — auto AnalyseObject = [this, &FoundObjects](UObject* Object) { FTrackedObjectInfo* ObjectInfo = TrackedObjects.Find(Object); if (!ObjectInfo) { // Object is not being tracked return; } if (!ObjectInfo->ResolvedObject.IsValid()) { ObjectInfo->ResolvedObject = Object; FoundObjects.Emplace(Object); } };
244 Вызывает AnalyseObject(AnalysedObject)
245 Вызывает ForEachObjectWithOuter(AnalysedObject, [&AnalyseObject](UObject* Subobject) { AnalyseObject(Subobject); }, EGetObjectsFlags::IncludeNestedObjects)
250 Вызывает MarkAsDiscovered(FoundObjects)
```

<a id="sym-144558"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::DiscoverTrackedObjectsIn::__anoncdc7a72c0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 229 · function

```
UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::DiscoverTrackedObjectsIn::__anoncdc7a72c0302(UObject* Object)
```

Лямбда AST · строки 229–242

```
228 Захват лямбды — [this, &FoundObjects]
230 Объявляет — FTrackedObjectInfo* ObjectInfo = TrackedObjects.Find(Object);
231 Если (!ObjectInfo)
234   Завершает вызов без значения
237 Если (!ObjectInfo->ResolvedObject.IsValid())
239   Записывает в ObjectInfo->ResolvedObject значение Object
240   Вызывает FoundObjects.Emplace(Object)
```

<a id="sym-144559"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::DiscoverTrackedObjectsIn::__anoncdc7a72c0402

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 246 · function

```
UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::DiscoverTrackedObjectsIn::__anoncdc7a72c0402(UObject* Subobject)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [&AnalyseObject]
247 Вызывает AnalyseObject(Subobject)
```

<a id="sym-144560"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::RemoveDiscoveredObjectsIn

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 253 · function

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::RemoveDiscoveredObjectsIn(UObject * Object)
```

AST · строки 253–280

```
255 Объявляет — TArray<FSoftObjectPath> ObjectsToRemove;
256 Объявляет — auto AnalyseObject = [this, &ObjectsToRemove](UObject* Object) { const FSoftObjectPath ObjectPath = Object; FTrackedObjectInfo* ObjectInfo = TrackedObjects.Find(ObjectPath); if (!ObjectInfo) { // Object is not being tracked return; } if (ObjectInfo->ResolvedObject == Object) { ObjectInfo->ResolvedObject.Reset(); ObjectsToRemove.Emplace(ObjectPath); } };
273 Вызывает AnalyseObject(Object)
274 Вызывает ForEachObjectWithOuter(Object, [&AnalyseObject](UObject* Subobject) { AnalyseObject(Subobject); }, EGetObjectsFlags::IncludeNestedObjects)
279 Вызывает MarkAsUndiscovered(ObjectsToRemove)
```

<a id="sym-144561"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::RemoveDiscoveredObjectsIn::__anoncdc7a72c0502

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 257 · function

```
UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::RemoveDiscoveredObjectsIn::__anoncdc7a72c0502(UObject* Object)
```

Лямбда AST · строки 257–271

```
256 Захват лямбды — [this, &ObjectsToRemove]
258 Объявляет — const FSoftObjectPath ObjectPath = Object;
259 Объявляет — FTrackedObjectInfo* ObjectInfo = TrackedObjects.Find(ObjectPath);
260 Если (!ObjectInfo)
263   Завершает вызов без значения
266 Если (ObjectInfo->ResolvedObject == Object)
268   Вызывает ObjectInfo->ResolvedObject.Reset()
269   Вызывает ObjectsToRemove.Emplace(ObjectPath)
```

<a id="sym-144562"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::RemoveDiscoveredObjectsIn::__anoncdc7a72c0602

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 275 · function

```
UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::RemoveDiscoveredObjectsIn::__anoncdc7a72c0602(UObject* Subobject)
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — [&AnalyseObject]
276 Вызывает AnalyseObject(Subobject)
```

<a id="sym-144563"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::DiscoverTrackedObjectsInActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 282 · function

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::DiscoverTrackedObjectsInActor(AActor * Actor)
```

Передаёт управление DiscoverTrackedObjectsIn с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает DiscoverTrackedObjectsIn(Actor)
```

<a id="sym-144564"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::RemoveDiscoveredObjectsInActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 287 · function

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::RemoveDiscoveredObjectsInActor(AActor * Actor)
```

Передаёт управление RemoveDiscoveredObjectsIn с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 287–290

```
289 Вызывает RemoveDiscoveredObjectsIn(Actor)
```

<a id="sym-144565"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::MarkAsDiscovered

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 292 · function

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::MarkAsDiscovered(TConstArrayView<TWeakObjectPtr<UObject>> DeferredDiscoveredObjects)
```

AST · строки 292–303

```
294 Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : DeferredDiscoveredObjects)
298   Если (WeakObject.IsValid() && TrackedObjects.Contains(WeakObject.Get()))
300     Вызывает OnObjectDiscoveredDelegate.Broadcast(*WeakObject)
```

<a id="sym-144566"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::MarkAsUndiscovered

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.cpp, строка 304 · function

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::MarkAsUndiscovered(TConstArrayView<FSoftObjectPath> DeferredHiddenObjects)
```

AST · строки 304–317

```
306 Перебор — for (const FSoftObjectPath& HiddenObjectPath : DeferredHiddenObjects)
308   Объявляет — const UObject* Resolved = HiddenObjectPath.ResolveObject();
312   Если (TrackedObjects.Contains(HiddenObjectPath))
314     Вызывает OnObjectRemovedDelegate.Broadcast(HiddenObjectPath)
```

<a id="sym-144567"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::FConcertClientReplicationBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 24 · prototype

```
UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::FConcertClientReplicationBridge()
```

[Разбор связанной реализации](symbols-0145.md#sym-144544)

<a id="sym-144568"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::PushTrackedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 28 · prototype

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::PushTrackedObjects(TArrayView<const FSoftObjectPath> InTrackedObjects)
```

[Разбор связанной реализации](symbols-0145.md#sym-144548)

Комментарий исходника

```
~ Begin IConcertClientReplicationBridge Interface
```

<a id="sym-144569"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::PopTrackedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 29 · prototype

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::PopTrackedObjects(TArrayView<const FSoftObjectPath> InTrackedObjects)
```

[Разбор связанной реализации](symbols-0145.md#sym-144549)

<a id="sym-144570"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::IsObjectAvailable

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 30 · prototype

```
bool UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::IsObjectAvailable(const FSoftObjectPath & Path)
```

[Разбор связанной реализации](symbols-0145.md#sym-144550)

<a id="sym-144571"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::FindObjectIfAvailable

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 31 · prototype

```
UObject * UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::FindObjectIfAvailable(const FSoftObjectPath & Path)
```

[Разбор связанной реализации](symbols-0145.md#sym-144551)

<a id="sym-144572"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::OnObjectDiscovered

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 32 · function

```
FConcertClientReplicationBridgeObjectEvent & UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::OnObjectDiscovered()
```

Границы Ctags · строки 32–32

```
32 Возвращает OnObjectDiscoveredDelegate
```

<a id="sym-144573"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::OnObjectHidden

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 33 · function

```
FConcertClientReplicationBridgeObjectPathEvent & UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::OnObjectHidden()
```

Границы Ctags · строки 33–33

```
33 Возвращает OnObjectRemovedDelegate
```

<a id="sym-144574"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::SetupEngineDelegates

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 56 · prototype

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::SetupEngineDelegates()
```

[Разбор связанной реализации](symbols-0145.md#sym-144552)

Комментарий исходника

```
Setting up delegates for worlds
```

<a id="sym-144575"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::SetupWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 57 · prototype

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::SetupWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0145.md#sym-144553)

<a id="sym-144576"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::CleanupWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 58 · prototype

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::CleanupWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0145.md#sym-144554)

<a id="sym-144577"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::DiscoverTrackedObjectsInWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 61 · prototype

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::DiscoverTrackedObjectsInWorld(UWorld & World)
```

[Разбор связанной реализации](symbols-0145.md#sym-144555)

Комментарий исходника

```
Searching everything in world
```

<a id="sym-144578"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::RemoveDiscoveredObjectsInWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 62 · prototype

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::RemoveDiscoveredObjectsInWorld(UWorld & World)
```

[Разбор связанной реализации](symbols-0145.md#sym-144556)

<a id="sym-144579"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::DiscoverTrackedObjectsIn

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 65 · prototype

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::DiscoverTrackedObjectsIn(UObject * AnalysedObject)
```

[Разбор связанной реализации](symbols-0145.md#sym-144557)

Комментарий исходника

```
Searching a specific object
```

<a id="sym-144580"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::RemoveDiscoveredObjectsIn

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 66 · prototype

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::RemoveDiscoveredObjectsIn(UObject * Object)
```

[Разбор связанной реализации](symbols-0145.md#sym-144560)

<a id="sym-144581"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::DiscoverTrackedObjectsInActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 67 · prototype

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::DiscoverTrackedObjectsInActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-0145.md#sym-144563)

<a id="sym-144582"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::RemoveDiscoveredObjectsInActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 68 · prototype

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::RemoveDiscoveredObjectsInActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-0145.md#sym-144564)

<a id="sym-144583"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::MarkAsDiscovered

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 71 · prototype

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::MarkAsDiscovered(TConstArrayView<TWeakObjectPtr<UObject>> DeferredDiscoveredObjects)
```

[Разбор связанной реализации](symbols-0145.md#sym-144565)

Комментарий исходника

```
Util for formally marking objects as discovered
```

<a id="sym-144584"></a>

## UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::MarkAsUndiscovered

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ConcertClientReplicationBridge.h, строка 72 · prototype

```
void UE::ConcertSyncClient::Replication::FConcertClientReplicationBridge::MarkAsUndiscovered(TConstArrayView<FSoftObjectPath> DeferredHiddenObjects)
```

[Разбор связанной реализации](symbols-0145.md#sym-144566)

<a id="sym-144585"></a>

## UE::ConcertSyncClient::Replication::Private::ForEachStreamContainingObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 12 · function

```
void UE::ConcertSyncClient::Replication::Private::ForEachStreamContainingObject(TArrayView<const FSoftObjectPath> Objects,const IConcertClientReplicationManager & Manager,Callback InCallback)
```

AST · строки 12–29

```
14 Перебор — for (const FSoftObjectPath& ObjectPath : Objects)
16   Объявляет — bool bWasFound = false;
17   Вызывает Manager.ForEachRegisteredStream([&InCallback, &ObjectPath, &bWasFound](const FConcertReplicationStream& StreamDescription) { const bool bStreamContainsObject = StreamDescription.BaseDescription.ReplicationMap.ReplicatedObjects.Contains(ObjectPath); if (bStreamContainsObject) { bWasFound = true; InCallback(ObjectPath, StreamDescription.BaseDescription.Identifier); } return EBreakBehavior::Continue; })
27   Вызывает UE_CLOGF(!bWasFound, LogConcert, Warning, "Object %ls is not a valid argument because it is not contained in any stream.", *ObjectPath.ToString())
```

<a id="sym-144586"></a>

## UE::ConcertSyncClient::Replication::Private::ForEachStreamContainingObject::__anon3edae5830102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 18 · function

```
UE::ConcertSyncClient::Replication::Private::ForEachStreamContainingObject::__anon3edae5830102(const FConcertReplicationStream& StreamDescription)
```

Лямбда AST · строки 18–26

```
17 Захват лямбды — [&InCallback, &ObjectPath, &bWasFound]
19 Объявляет — const bool bStreamContainsObject = StreamDescription.BaseDescription.ReplicationMap.ReplicatedObjects.Contains(ObjectPath);
20 Если (bStreamContainsObject)
22   Записывает в bWasFound значение true
23   Вызывает InCallback(ObjectPath, StreamDescription.BaseDescription.Identifier)
25 Возвращает EBreakBehavior::Continue
```

<a id="sym-144587"></a>

## IConcertClientReplicationManager::HasRegisteredStreams

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 32 · function

```
bool IConcertClientReplicationManager::HasRegisteredStreams() const
```

AST · строки 32–35

```
34 Возвращает ForEachRegisteredStream([](const auto&){ return EBreakBehavior::Break; }) == EStreamEnumerationResult::Iterated
```

<a id="sym-144588"></a>

## IConcertClientReplicationManager::HasRegisteredStreams::__anon3edae5830202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 34 · function

```
IConcertClientReplicationManager::HasRegisteredStreams::__anon3edae5830202(const auto&)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — []
34 Возвращает EBreakBehavior::Break
```

<a id="sym-144589"></a>

## IConcertClientReplicationManager::GetRegisteredStreams

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 37 · function

```
TArray<FConcertReplicationStream> IConcertClientReplicationManager::GetRegisteredStreams() const
```

AST · строки 37–42

```
39 Объявляет — TArray<FConcertReplicationStream> Result;
40 Вызывает ForEachRegisteredStream([&Result](const FConcertReplicationStream& Description){ Result.Add(Description); return EBreakBehavior::Continue; })
41 Возвращает Result
```

<a id="sym-144590"></a>

## IConcertClientReplicationManager::GetRegisteredStreams::__anon3edae5830302

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 40 · function

```
IConcertClientReplicationManager::GetRegisteredStreams::__anon3edae5830302(const FConcertReplicationStream& Description)
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [&Result]
40 Вызывает Result.Add(Description)
40 Возвращает EBreakBehavior::Continue
```

<a id="sym-144591"></a>

## IConcertClientReplicationManager::TakeAuthorityOver

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 44 · function

```
TFuture<FConcertReplication_ChangeAuthority_Response> IConcertClientReplicationManager::TakeAuthorityOver(TConstArrayView<FSoftObjectPath> Objects)
```

AST · строки 44–73

```
46 Объявляет — using namespace UE::ConcertSyncClient::Replication;
48 Если (!HasRegisteredStreams())
50   Вызывает UE_LOGF(LogConcert, Error, "Attempted to take authority while not connected!")
51   Объявляет — TMap<FSoftObjectPath, FConcertStreamArray> Result;
52   Вызывает Algo::Transform(Objects, Result, [](const FSoftObjectPath& Path){ return Path; })
53   Возвращает MakeFulfilledPromise<FConcertReplication_ChangeAuthority_Response>(FConcertReplication_ChangeAuthority_Response{EReplicationResponseErrorCode::Handled ,MoveTemp(Result) }).GetFuture()
56 Объявляет — FConcertReplication_ChangeAuthority_Request Request;
57 Вызывает Private::ForEachStreamContainingObject(Objects, *this, [&Request](const FSoftObjectPath& ObjectPath, const FGuid& StreamId) { Request.TakeAuthority.FindOrAdd(ObjectPath).StreamIds.Add(StreamId); })
64 Если (Request.TakeAuthority.IsEmpty())
67   Объявляет — const FString ObjectsAsString = FString::JoinBy(Objects, TEXT(","), [](const FSoftObjectPath& Path){ return Path.ToString(); });
68   Вызывает UE_LOGF(LogConcert, Warning, "Local client did not register any stream for the given objects. This take authority request will not be sent. Objects: %ls", *ObjectsAsString)
69   Возвращает MakeFulfilledPromise<FConcertReplication_ChangeAuthority_Response>(FConcertReplication_ChangeAuthority_Response{}).GetFuture()
72 Возвращает RequestAuthorityChange(MoveTemp(Request))
```

<a id="sym-144592"></a>

## IConcertClientReplicationManager::TakeAuthorityOver::__anon3edae5830402

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 52 · function

```
IConcertClientReplicationManager::TakeAuthorityOver::__anon3edae5830402(const FSoftObjectPath& Path)
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — []
52 Возвращает Path
```

<a id="sym-144593"></a>

## IConcertClientReplicationManager::TakeAuthorityOver::__anon3edae5830502

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 59 · function

```
IConcertClientReplicationManager::TakeAuthorityOver::__anon3edae5830502(const FSoftObjectPath& ObjectPath, const FGuid& StreamId)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [&Request]
60 Вызывает Request.TakeAuthority.FindOrAdd(ObjectPath).StreamIds.Add(StreamId)
```

<a id="sym-144594"></a>

## IConcertClientReplicationManager::TakeAuthorityOver::__anon3edae5830602

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 67 · function

```
IConcertClientReplicationManager::TakeAuthorityOver::__anon3edae5830602(const FSoftObjectPath& Path)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Возвращает Path.ToString()
```

<a id="sym-144595"></a>

## IConcertClientReplicationManager::ReleaseAuthorityOf

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 75 · function

```
TFuture<FConcertReplication_ChangeAuthority_Response> IConcertClientReplicationManager::ReleaseAuthorityOf(TConstArrayView<FSoftObjectPath> Objects)
```

AST · строки 75–104

```
77 Объявляет — using namespace UE::ConcertSyncClient::Replication;
79 Если (!HasRegisteredStreams())
81   Вызывает UE_LOGF(LogConcert, Error, "Attempted to take authority while not connected!")
82   Объявляет — TMap<FSoftObjectPath, FConcertStreamArray> Result;
83   Вызывает Algo::Transform(Objects, Result, [](const FSoftObjectPath& Path){ return Path; })
84   Возвращает MakeFulfilledPromise<FConcertReplication_ChangeAuthority_Response>(FConcertReplication_ChangeAuthority_Response{ EReplicationResponseErrorCode::Handled, MoveTemp(Result) }).GetFuture()
87 Объявляет — FConcertReplication_ChangeAuthority_Request Request;
88 Вызывает Private::ForEachStreamContainingObject(Objects, *this, [&Request](const FSoftObjectPath& ObjectPath, const FGuid& StreamId) { Request.ReleaseAuthority.FindOrAdd(ObjectPath).StreamIds.Add(StreamId); })
95 Если (Request.ReleaseAuthority.IsEmpty())
98   Объявляет — const FString ObjectsAsString = FString::JoinBy(Objects, TEXT(","), [](const FSoftObjectPath& Path){ return Path.ToString(); });
99   Вызывает UE_LOGF(LogConcert, Warning, "Local client did not register any stream for the given objects. This release authority request will not be sent. Objects: %ls", *ObjectsAsString)
100   Возвращает MakeFulfilledPromise<FConcertReplication_ChangeAuthority_Response>(FConcertReplication_ChangeAuthority_Response{}).GetFuture()
103 Возвращает RequestAuthorityChange(MoveTemp(Request))
```

<a id="sym-144596"></a>

## IConcertClientReplicationManager::ReleaseAuthorityOf::__anon3edae5830702

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 83 · function

```
IConcertClientReplicationManager::ReleaseAuthorityOf::__anon3edae5830702(const FSoftObjectPath& Path)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — []
83 Возвращает Path
```

<a id="sym-144597"></a>

## IConcertClientReplicationManager::ReleaseAuthorityOf::__anon3edae5830802

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 90 · function

```
IConcertClientReplicationManager::ReleaseAuthorityOf::__anon3edae5830802(const FSoftObjectPath& ObjectPath, const FGuid& StreamId)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [&Request]
91 Вызывает Request.ReleaseAuthority.FindOrAdd(ObjectPath).StreamIds.Add(StreamId)
```

<a id="sym-144598"></a>

## IConcertClientReplicationManager::ReleaseAuthorityOf::__anon3edae5830902

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 98 · function

```
IConcertClientReplicationManager::ReleaseAuthorityOf::__anon3edae5830902(const FSoftObjectPath& Path)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — []
98 Возвращает Path.ToString()
```

<a id="sym-144599"></a>

## IConcertClientReplicationManager::GetClientOwnedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 106 · function

```
TMap<FSoftObjectPath,TSet<FGuid>> IConcertClientReplicationManager::GetClientOwnedObjects() const
```

AST · строки 106–115

```
108 Объявляет — TMap<FSoftObjectPath, TSet<FGuid>> Result;
109 Вызывает ForEachClientOwnedObject([&Result](const FSoftObjectPath& Object, TSet<FGuid>&& OwningStreams) { Result.Emplace(Object, MoveTemp(OwningStreams)); return EBreakBehavior::Continue; })
114 Возвращает Result
```

<a id="sym-144600"></a>

## IConcertClientReplicationManager::GetClientOwnedObjects::__anon3edae5830a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 110 · function

```
IConcertClientReplicationManager::GetClientOwnedObjects::__anon3edae5830a02(const FSoftObjectPath& Object, TSet<FGuid>&& OwningStreams)
```

Лямбда AST · строки 110–113

```
109 Захват лямбды — [&Result]
111 Вызывает Result.Emplace(Object, MoveTemp(OwningStreams))
112 Возвращает EBreakBehavior::Continue
```

<a id="sym-144601"></a>

## IConcertClientReplicationManager::GetSyncControlledObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 117 · function

```
TSet<FConcertObjectInStreamID> IConcertClientReplicationManager::GetSyncControlledObjects() const
```

AST · строки 117–133

```
119 Объявляет — TSet<FConcertObjectInStreamID> Result;
120 Объявляет — const uint32 NumObjects = NumSyncControlledObjects();
121 Если (NumObjects == 0)
123   Возвращает Result
126 Вызывает Result.Reserve(NumObjects)
127 Вызывает ForEachSyncControlledObject([&](const FConcertObjectInStreamID& Object) { Result.Add(Object); return EBreakBehavior::Continue; })
132 Возвращает Result
```

<a id="sym-144602"></a>

## IConcertClientReplicationManager::GetSyncControlledObjects::__anon3edae5830b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 128 · function

```
IConcertClientReplicationManager::GetSyncControlledObjects::__anon3edae5830b02(const FConcertObjectInStreamID& Object)
```

Лямбда AST · строки 128–131

```
127 Захват лямбды — [&]
129 Вызывает Result.Add(Object)
130 Возвращает EBreakBehavior::Continue
```

<a id="sym-144603"></a>

## IConcertClientReplicationManager::MuteObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 135 · function

```
TFuture<FConcertReplication_ChangeMuteState_Response> IConcertClientReplicationManager::MuteObjects(TConstArrayView<FSoftObjectPath> Objects,EConcertReplicationMuteOption Flags)
```

AST · строки 135–143

```
137 Объявляет — FConcertReplication_ChangeMuteState_Request Request;
138 Перебор — for (const FSoftObjectPath& Object : Objects)
140   Вызывает Request.ObjectsToMute.Add(Object, { Flags })
142 Возвращает ChangeMuteState(Request)
```

<a id="sym-144604"></a>

## IConcertClientReplicationManager::UnmuteObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 145 · function

```
TFuture<FConcertReplication_ChangeMuteState_Response> IConcertClientReplicationManager::UnmuteObjects(TSet<FSoftObjectPath> Objects,EConcertReplicationMuteOption Flags)
```

AST · строки 145–153

```
147 Объявляет — FConcertReplication_ChangeMuteState_Request Request;
148 Перебор — for (const FSoftObjectPath& Object : Objects)
150   Вызывает Request.ObjectsToUnmute.Add(Object, { Flags })
152 Возвращает ChangeMuteState(Request)
```

<a id="sym-144605"></a>

## IConcertClientReplicationManager::QueryMuteState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/IConcertClientReplicationManager.cpp, строка 155 · function

```
TFuture<FConcertReplication_QueryMuteState_Response> IConcertClientReplicationManager::QueryMuteState(TSet<FSoftObjectPath> Objects)
```

AST · строки 155–158

```
157 Возвращает QueryMuteState(FConcertReplication_QueryMuteState_Request{ MoveTemp(Objects) })
```

<a id="sym-144606"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::FReplicationManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 13 · function

```
UE::ConcertSyncClient::Replication::FReplicationManager::FReplicationManager(TSharedRef<IConcertClientSession> InLiveSession,IConcertClientReplicationBridge & InBridge,EConcertSyncSessionFlags SessionFlags)
```

AST · строки 13–21

```
18 Инициализирует — : Session(MoveTemp(InLiveSession)) , Bridge(InBridge) , SessionFlags(SessionFlags)
21 Пустое тело функции.
```

<a id="sym-144607"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::~FReplicationManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 23 · function

```
UE::ConcertSyncClient::Replication::FReplicationManager::~FReplicationManager()
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-144608"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::StartAcceptingJoinRequests

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 26 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManager::StartAcceptingJoinRequests()
```

AST · строки 26–30

```
28 Вызывает checkSlow(!CurrentState.IsValid())
29 Записывает в CurrentState значение MakeShared<FReplicationManagerState_Disconnected>(Session, Bridge, *this, SessionFlags)
```

<a id="sym-144609"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::JoinReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 32 · function

```
TFuture<FJoinReplicatedSessionResult> UE::ConcertSyncClient::Replication::FReplicationManager::JoinReplicationSession(FJoinReplicatedSessionArgs Args)
```

AST · строки 32–37

```
34 Возвращает ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point.")) ? CurrentState->JoinReplicationSession(MoveTemp(Args)) : MakeFulfilledPromise<FJoinReplicatedSessionResult>(EJoinReplicationErrorCode::Cancelled).GetFuture()
```

<a id="sym-144610"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::LeaveReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 39 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManager::LeaveReplicationSession()
```

AST · строки 39–45

```
41 Если (ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point.")))
43   Вызывает CurrentState->LeaveReplicationSession()
```

<a id="sym-144611"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::CanJoin

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 47 · function

```
bool UE::ConcertSyncClient::Replication::FReplicationManager::CanJoin()
```

AST · строки 47–51

```
49 Возвращает ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point.")) && CurrentState->CanJoin()
```

<a id="sym-144612"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::IsConnectedToReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 53 · function

```
bool UE::ConcertSyncClient::Replication::FReplicationManager::IsConnectedToReplicationSession()
```

AST · строки 53–57

```
55 Возвращает ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point.")) && CurrentState->IsConnectedToReplicationSession()
```

<a id="sym-144613"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::ForEachRegisteredStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 59 · function

```
IConcertClientReplicationManager::EStreamEnumerationResult UE::ConcertSyncClient::Replication::FReplicationManager::ForEachRegisteredStream(TFunctionRef<EBreakBehavior (const FConcertReplicationStream & Stream)> Callback) const
```

AST · строки 59–66

```
63 Возвращает ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point.")) ? CurrentState->ForEachRegisteredStream(Callback) : EStreamEnumerationResult::NoRegisteredStreams
```

<a id="sym-144614"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::RequestAuthorityChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 68 · function

```
TFuture<FConcertReplication_ChangeAuthority_Response> UE::ConcertSyncClient::Replication::FReplicationManager::RequestAuthorityChange(FConcertReplication_ChangeAuthority_Request Args)
```

AST · строки 68–76

```
70 Если (ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point.")))
72   Возвращает CurrentState->RequestAuthorityChange(Args)
75 Возвращает RejectAll(MoveTemp(Args))
```

<a id="sym-144615"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::QueryClientInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 78 · function

```
TFuture<FConcertReplication_QueryReplicationInfo_Response> UE::ConcertSyncClient::Replication::FReplicationManager::QueryClientInfo(FConcertReplication_QueryReplicationInfo_Request Args)
```

AST · строки 78–83

```
80 Возвращает ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point.")) ? CurrentState->QueryClientInfo(MoveTemp(Args)) : MakeFulfilledPromise<FConcertReplication_QueryReplicationInfo_Response>().GetFuture()
```

<a id="sym-144616"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::ChangeStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 85 · function

```
TFuture<FConcertReplication_ChangeStream_Response> UE::ConcertSyncClient::Replication::FReplicationManager::ChangeStream(FConcertReplication_ChangeStream_Request Args)
```

AST · строки 85–90

```
87 Возвращает ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point.")) ? CurrentState->ChangeStream(MoveTemp(Args)) : MakeFulfilledPromise<FConcertReplication_ChangeStream_Response>().GetFuture()
```

<a id="sym-144617"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::ForEachClientOwnedObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 92 · function

```
IConcertClientReplicationManager::EAuthorityEnumerationResult UE::ConcertSyncClient::Replication::FReplicationManager::ForEachClientOwnedObject(TFunctionRef<EBreakBehavior (const FSoftObjectPath & Object,TSet<FGuid> && OwningStreams)> Callback) const
```

AST · строки 92–98

```
95 Возвращает ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point.")) ? CurrentState->ForEachClientOwnedObject(Callback) : EAuthorityEnumerationResult::NoAuthorityAvailable
```

<a id="sym-144618"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::GetClientOwnedStreamsForObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 100 · function

```
TSet<FGuid> UE::ConcertSyncClient::Replication::FReplicationManager::GetClientOwnedStreamsForObject(const FSoftObjectPath & ObjectPath) const
```

AST · строки 100–105

```
102 Возвращает ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point.")) ? CurrentState->GetClientOwnedStreamsForObject(ObjectPath) : TSet<FGuid>{}
```

<a id="sym-144619"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::HasAuthorityOver

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 107 · function

```
bool UE::ConcertSyncClient::Replication::FReplicationManager::HasAuthorityOver(const FSoftObjectPath & ObjectPath) const
```

AST · строки 107–111

```
109 Возвращает ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point.")) && CurrentState->HasAuthorityOver(ObjectPath)
```

<a id="sym-144620"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::ForEachSyncControlledObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 113 · function

```
IConcertClientReplicationManager::ESyncControlEnumerationResult UE::ConcertSyncClient::Replication::FReplicationManager::ForEachSyncControlledObject(TFunctionRef<EBreakBehavior (const FConcertObjectInStreamID & Object)> Callback) const
```

AST · строки 113–120

```
116 Вызывает ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point."))
117 Возвращает CurrentState ? CurrentState->ForEachSyncControlledObject(Callback) : ESyncControlEnumerationResult::NoneAvailable
```

<a id="sym-144621"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::NumSyncControlledObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 122 · function

```
uint32 UE::ConcertSyncClient::Replication::FReplicationManager::NumSyncControlledObjects() const
```

AST · строки 122–127

```
124 Возвращает ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point.")) ? CurrentState->NumSyncControlledObjects() : 0
```

<a id="sym-144622"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::HasSyncControl

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 129 · function

```
bool UE::ConcertSyncClient::Replication::FReplicationManager::HasSyncControl(const FConcertObjectInStreamID & Object) const
```

AST · строки 129–133

```
131 Возвращает ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point.")) && CurrentState->HasSyncControl(Object)
```

<a id="sym-144623"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::ChangeMuteState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 135 · function

```
TFuture<FConcertReplication_ChangeMuteState_Response> UE::ConcertSyncClient::Replication::FReplicationManager::ChangeMuteState(FConcertReplication_ChangeMuteState_Request Request)
```

AST · строки 135–140

```
137 Возвращает ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point.")) ? CurrentState->ChangeMuteState(MoveTemp(Request)) : MakeFulfilledPromise<FConcertReplication_ChangeMuteState_Response>().GetFuture()
```

<a id="sym-144624"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::QueryMuteState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 142 · function

```
TFuture<FConcertReplication_QueryMuteState_Response> UE::ConcertSyncClient::Replication::FReplicationManager::QueryMuteState(FConcertReplication_QueryMuteState_Request Request)
```

AST · строки 142–147

```
144 Возвращает ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point.")) ? CurrentState->QueryMuteState(MoveTemp(Request)) : MakeFulfilledPromise<FConcertReplication_QueryMuteState_Response>().GetFuture()
```

<a id="sym-144625"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::RestoreContent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 149 · function

```
TFuture<FConcertReplication_RestoreContent_Response> UE::ConcertSyncClient::Replication::FReplicationManager::RestoreContent(FConcertReplication_RestoreContent_Request Request)
```

AST · строки 149–154

```
151 Возвращает ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point.")) ? CurrentState->RestoreContent(MoveTemp(Request)) : MakeFulfilledPromise<FConcertReplication_RestoreContent_Response>().GetFuture()
```

<a id="sym-144626"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::PutClientState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 156 · function

```
TFuture<FConcertReplication_PutState_Response> UE::ConcertSyncClient::Replication::FReplicationManager::PutClientState(FConcertReplication_PutState_Request Request)
```

AST · строки 156–161

```
158 Возвращает ensureMsgf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point.")) ? CurrentState->PutClientState(MoveTemp(Request)) : MakeFulfilledPromise<FConcertReplication_PutState_Response>().GetFuture()
```

<a id="sym-144627"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnPreStreamsChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 163 · function

```
IConcertClientReplicationManager::FOnPreStreamsChanged & UE::ConcertSyncClient::Replication::FReplicationManager::OnPreStreamsChanged()
```

Границы Ctags · строки 163–168

```
166 Вызывает checkf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point."))
167 Возвращает CurrentState->OnPreStreamsChanged()
```

<a id="sym-144628"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnPostStreamsChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 170 · function

```
IConcertClientReplicationManager::FOnPostStreamsChanged & UE::ConcertSyncClient::Replication::FReplicationManager::OnPostStreamsChanged()
```

Границы Ctags · строки 170–175

```
173 Вызывает checkf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point."))
174 Возвращает CurrentState->OnPostStreamsChanged()
```

<a id="sym-144629"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnPreAuthorityChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 177 · function

```
IConcertClientReplicationManager::FOnPreAuthorityChanged & UE::ConcertSyncClient::Replication::FReplicationManager::OnPreAuthorityChanged()
```

Границы Ctags · строки 177–182

```
180 Вызывает checkf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point."))
181 Возвращает CurrentState->OnPreAuthorityChanged()
```

<a id="sym-144630"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnPostAuthorityChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 184 · function

```
IConcertClientReplicationManager::FOnPostAuthorityChanged & UE::ConcertSyncClient::Replication::FReplicationManager::OnPostAuthorityChanged()
```

Границы Ctags · строки 184–189

```
187 Вызывает checkf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point."))
188 Возвращает CurrentState->OnPostAuthorityChanged()
```

<a id="sym-144631"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnPreSyncControlChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 191 · function

```
IConcertClientReplicationManager::FSyncControlChanged & UE::ConcertSyncClient::Replication::FReplicationManager::OnPreSyncControlChanged()
```

Границы Ctags · строки 191–196

```
194 Вызывает checkf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point."))
195 Возвращает CurrentState->OnPreSyncControlChanged()
```

<a id="sym-144632"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnPostSyncControlChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 198 · function

```
IConcertClientReplicationManager::FSyncControlChanged & UE::ConcertSyncClient::Replication::FReplicationManager::OnPostSyncControlChanged()
```

Границы Ctags · строки 198–203

```
201 Вызывает checkf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point."))
202 Возвращает CurrentState->OnPostSyncControlChanged()
```

<a id="sym-144633"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnPreRemoteEditApplied

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 205 · function

```
IConcertClientReplicationManager::FOnRemoteEditApplied & UE::ConcertSyncClient::Replication::FReplicationManager::OnPreRemoteEditApplied()
```

Границы Ctags · строки 205–210

```
208 Вызывает checkf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point."))
209 Возвращает CurrentState->OnPreRemoteEditApplied()
```

<a id="sym-144634"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnPostRemoteEditApplied

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 212 · function

```
IConcertClientReplicationManager::FOnRemoteEditApplied & UE::ConcertSyncClient::Replication::FReplicationManager::OnPostRemoteEditApplied()
```

Границы Ctags · строки 212–217

```
215 Вызывает checkf(CurrentState, TEXT("StartAcceptingJoinRequests should have been called at this point."))
216 Возвращает CurrentState->OnPostRemoteEditApplied()
```

<a id="sym-144635"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnChangeState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.cpp, строка 219 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManager::OnChangeState(TSharedRef<FReplicationManagerState> NewState)
```

AST · строки 219–222

```
221 Записывает в CurrentState значение MoveTemp(NewState)
```

<a id="sym-144636"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::FReplicationManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 22 · prototype

```
UE::ConcertSyncClient::Replication::FReplicationManager::FReplicationManager(TSharedRef<IConcertClientSession> InLiveSession,IConcertClientReplicationBridge & InBridge UE_LIFETIMEBOUND,EConcertSyncSessionFlags SessionFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-144637"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::StartAcceptingJoinRequests

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 30 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManager::StartAcceptingJoinRequests()
```

[Разбор связанной реализации](symbols-0145.md#sym-144608)

Комментарий исходника

```
Starts accepting join requests. Must be called separately from constructor because of TSharedFromThis asserting if SharedThis is called in constructor.
```

<a id="sym-144638"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::JoinReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 33 · prototype

```
TFuture<FJoinReplicatedSessionResult> UE::ConcertSyncClient::Replication::FReplicationManager::JoinReplicationSession(FJoinReplicatedSessionArgs Args)
```

[Разбор связанной реализации](symbols-0145.md#sym-144609)

Комментарий исходника

```
~ Begin IConcertClientReplicationManager Interface
```

<a id="sym-144639"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::LeaveReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 34 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManager::LeaveReplicationSession()
```

[Разбор связанной реализации](symbols-0145.md#sym-144610)

<a id="sym-144640"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::CanJoin

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 35 · prototype

```
bool UE::ConcertSyncClient::Replication::FReplicationManager::CanJoin()
```

[Разбор связанной реализации](symbols-0145.md#sym-144611)

<a id="sym-144641"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::IsConnectedToReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 36 · prototype

```
bool UE::ConcertSyncClient::Replication::FReplicationManager::IsConnectedToReplicationSession()
```

[Разбор связанной реализации](symbols-0145.md#sym-144612)

<a id="sym-144642"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::ForEachRegisteredStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 37 · prototype

```
EStreamEnumerationResult UE::ConcertSyncClient::Replication::FReplicationManager::ForEachRegisteredStream(TFunctionRef<EBreakBehavior (const FConcertReplicationStream & Stream)> Callback) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144613)

<a id="sym-144643"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::RequestAuthorityChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 38 · prototype

```
TFuture<FConcertReplication_ChangeAuthority_Response> UE::ConcertSyncClient::Replication::FReplicationManager::RequestAuthorityChange(FConcertReplication_ChangeAuthority_Request Args)
```

[Разбор связанной реализации](symbols-0145.md#sym-144614)

<a id="sym-144644"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::QueryClientInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 39 · prototype

```
TFuture<FConcertReplication_QueryReplicationInfo_Response> UE::ConcertSyncClient::Replication::FReplicationManager::QueryClientInfo(FConcertReplication_QueryReplicationInfo_Request Args)
```

[Разбор связанной реализации](symbols-0145.md#sym-144615)

<a id="sym-144645"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::ChangeStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 40 · prototype

```
TFuture<FConcertReplication_ChangeStream_Response> UE::ConcertSyncClient::Replication::FReplicationManager::ChangeStream(FConcertReplication_ChangeStream_Request Args)
```

[Разбор связанной реализации](symbols-0145.md#sym-144616)

<a id="sym-144646"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::ForEachClientOwnedObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 41 · prototype

```
EAuthorityEnumerationResult UE::ConcertSyncClient::Replication::FReplicationManager::ForEachClientOwnedObject(TFunctionRef<EBreakBehavior (const FSoftObjectPath & Object,TSet<FGuid> && OwningStreams)>) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144617)

<a id="sym-144647"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::GetClientOwnedStreamsForObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 42 · prototype

```
TSet<FGuid> UE::ConcertSyncClient::Replication::FReplicationManager::GetClientOwnedStreamsForObject(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144618)

<a id="sym-144648"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::HasAuthorityOver

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 43 · prototype

```
bool UE::ConcertSyncClient::Replication::FReplicationManager::HasAuthorityOver(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144619)

<a id="sym-144649"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::ForEachSyncControlledObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 44 · prototype

```
ESyncControlEnumerationResult UE::ConcertSyncClient::Replication::FReplicationManager::ForEachSyncControlledObject(TFunctionRef<EBreakBehavior (const FConcertObjectInStreamID & Object)> Callback) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144620)

<a id="sym-144650"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::NumSyncControlledObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 45 · prototype

```
uint32 UE::ConcertSyncClient::Replication::FReplicationManager::NumSyncControlledObjects() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144621)

<a id="sym-144651"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::HasSyncControl

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 46 · prototype

```
bool UE::ConcertSyncClient::Replication::FReplicationManager::HasSyncControl(const FConcertObjectInStreamID & Object) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144622)

<a id="sym-144652"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::ChangeMuteState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 47 · prototype

```
TFuture<FConcertReplication_ChangeMuteState_Response> UE::ConcertSyncClient::Replication::FReplicationManager::ChangeMuteState(FConcertReplication_ChangeMuteState_Request Request)
```

[Разбор связанной реализации](symbols-0145.md#sym-144623)

<a id="sym-144653"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::QueryMuteState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 48 · prototype

```
TFuture<FConcertReplication_QueryMuteState_Response> UE::ConcertSyncClient::Replication::FReplicationManager::QueryMuteState(FConcertReplication_QueryMuteState_Request Request)
```

[Разбор связанной реализации](symbols-0145.md#sym-144624)

<a id="sym-144654"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::RestoreContent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 49 · prototype

```
TFuture<FConcertReplication_RestoreContent_Response> UE::ConcertSyncClient::Replication::FReplicationManager::RestoreContent(FConcertReplication_RestoreContent_Request Request)
```

[Разбор связанной реализации](symbols-0145.md#sym-144625)

<a id="sym-144655"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::PutClientState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 50 · prototype

```
TFuture<FConcertReplication_PutState_Response> UE::ConcertSyncClient::Replication::FReplicationManager::PutClientState(FConcertReplication_PutState_Request Request)
```

[Разбор связанной реализации](symbols-0145.md#sym-144626)

<a id="sym-144656"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnPreStreamsChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 51 · prototype

```
FOnPreStreamsChanged & UE::ConcertSyncClient::Replication::FReplicationManager::OnPreStreamsChanged()
```

[Разбор связанной реализации](symbols-0145.md#sym-144627)

<a id="sym-144657"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnPostStreamsChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 52 · prototype

```
FOnPostStreamsChanged & UE::ConcertSyncClient::Replication::FReplicationManager::OnPostStreamsChanged()
```

[Разбор связанной реализации](symbols-0145.md#sym-144628)

<a id="sym-144658"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnPreAuthorityChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 53 · prototype

```
FOnPreAuthorityChanged & UE::ConcertSyncClient::Replication::FReplicationManager::OnPreAuthorityChanged()
```

[Разбор связанной реализации](symbols-0145.md#sym-144629)

<a id="sym-144659"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnPostAuthorityChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 54 · prototype

```
FOnPostAuthorityChanged & UE::ConcertSyncClient::Replication::FReplicationManager::OnPostAuthorityChanged()
```

[Разбор связанной реализации](symbols-0145.md#sym-144630)

<a id="sym-144660"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnPreSyncControlChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 55 · prototype

```
FSyncControlChanged & UE::ConcertSyncClient::Replication::FReplicationManager::OnPreSyncControlChanged()
```

[Разбор связанной реализации](symbols-0145.md#sym-144631)

<a id="sym-144661"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnPostSyncControlChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 56 · prototype

```
FSyncControlChanged & UE::ConcertSyncClient::Replication::FReplicationManager::OnPostSyncControlChanged()
```

[Разбор связанной реализации](symbols-0145.md#sym-144632)

<a id="sym-144662"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnPreRemoteEditApplied

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 57 · prototype

```
FOnRemoteEditApplied & UE::ConcertSyncClient::Replication::FReplicationManager::OnPreRemoteEditApplied()
```

[Разбор связанной реализации](symbols-0145.md#sym-144633)

<a id="sym-144663"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnPostRemoteEditApplied

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 58 · prototype

```
FOnRemoteEditApplied & UE::ConcertSyncClient::Replication::FReplicationManager::OnPostRemoteEditApplied()
```

[Разбор связанной реализации](symbols-0145.md#sym-144634)

<a id="sym-144664"></a>

## UE::ConcertSyncClient::Replication::FReplicationManager::OnChangeState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManager.h, строка 74 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManager::OnChangeState(TSharedRef<FReplicationManagerState> NewState)
```

[Разбор связанной реализации](symbols-0145.md#sym-144635)

Комментарий исходника

```
Called by FReplicationManagerState to change the state.
```

<a id="sym-144665"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::FReplicationManagerState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.cpp, строка 9 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState::FReplicationManagerState(FReplicationManager & Owner)
```

AST · строки 9–11

```
10 Инициализирует — : Owner(Owner)
11 Пустое тело функции.
```

<a id="sym-144666"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::ChangeState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.cpp, строка 13 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState::ChangeState(TSharedRef<FReplicationManagerState> NewState)
```

AST · строки 13–19

```
16 Объявляет — TSharedPtr<FReplicationManagerState> Guard = SharedThis(this);
17 Вызывает Owner.OnChangeState(MoveTemp(NewState))
18 Вызывает Owner.CurrentState->OnEnterState()
```

<a id="sym-144667"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::FReplicationManagerState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 23 · prototype

```
UE::ConcertSyncClient::Replication::FReplicationManagerState::FReplicationManagerState(FReplicationManager & Owner)
```

[Разбор связанной реализации](symbols-0145.md#sym-144665)

<a id="sym-144668"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::ForEachRegisteredStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 28 · function

```
EStreamEnumerationResult UE::ConcertSyncClient::Replication::FReplicationManagerState::ForEachRegisteredStream(TFunctionRef<EBreakBehavior (const FConcertReplicationStream & Stream)> Callback) const
```

AST · строки 28–28

```
28 Возвращает EStreamEnumerationResult::NoRegisteredStreams
```

<a id="sym-144669"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::RequestAuthorityChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 29 · function

```
TFuture<FConcertReplication_ChangeAuthority_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState::RequestAuthorityChange(FConcertReplication_ChangeAuthority_Request Args)
```

AST · строки 29–29

```
29 Возвращает RejectAll(MoveTemp(Args))
```

<a id="sym-144670"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::QueryClientInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 30 · function

```
TFuture<FConcertReplication_QueryReplicationInfo_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState::QueryClientInfo(FConcertReplication_QueryReplicationInfo_Request Args)
```

AST · строки 30–30

```
30 Возвращает MakeFulfilledPromise<FConcertReplication_QueryReplicationInfo_Response>().GetFuture()
```

<a id="sym-144671"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::ChangeStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 31 · function

```
TFuture<FConcertReplication_ChangeStream_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState::ChangeStream(FConcertReplication_ChangeStream_Request Args)
```

AST · строки 31–31

```
31 Возвращает MakeFulfilledPromise<FConcertReplication_ChangeStream_Response>().GetFuture()
```

<a id="sym-144672"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::ForEachClientOwnedObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 32 · function

```
EAuthorityEnumerationResult UE::ConcertSyncClient::Replication::FReplicationManagerState::ForEachClientOwnedObject(TFunctionRef<EBreakBehavior (const FSoftObjectPath & Object,TSet<FGuid> && OwningStreams)> Callback) const
```

AST · строки 32–32

```
32 Возвращает EAuthorityEnumerationResult::NoAuthorityAvailable
```

<a id="sym-144673"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::GetClientOwnedStreamsForObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 33 · function

```
TSet<FGuid> UE::ConcertSyncClient::Replication::FReplicationManagerState::GetClientOwnedStreamsForObject(const FSoftObjectPath & ObjectPath) const
```

AST · строки 33–33

```
33 Возвращает {}
```

<a id="sym-144674"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::HasAuthorityOver

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 34 · function

```
bool UE::ConcertSyncClient::Replication::FReplicationManagerState::HasAuthorityOver(const FSoftObjectPath & ObjectPath) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-144675"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::ForEachSyncControlledObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 35 · function

```
ESyncControlEnumerationResult UE::ConcertSyncClient::Replication::FReplicationManagerState::ForEachSyncControlledObject(TFunctionRef<EBreakBehavior (const FConcertObjectInStreamID & Object)> Callback) const
```

AST · строки 35–35

```
35 Возвращает ESyncControlEnumerationResult::NoneAvailable
```

<a id="sym-144676"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::NumSyncControlledObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 36 · function

```
uint32 UE::ConcertSyncClient::Replication::FReplicationManagerState::NumSyncControlledObjects() const
```

AST · строки 36–36

```
36 Возвращает 0
```

<a id="sym-144677"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::HasSyncControl

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 37 · function

```
bool UE::ConcertSyncClient::Replication::FReplicationManagerState::HasSyncControl(const FConcertObjectInStreamID & Object) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-144678"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::ChangeMuteState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 38 · function

```
TFuture<FConcertReplication_ChangeMuteState_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState::ChangeMuteState(FConcertReplication_ChangeMuteState_Request)
```

AST · строки 38–38

```
38 Возвращает MakeFulfilledPromise<FConcertReplication_ChangeMuteState_Response>(FConcertReplication_ChangeMuteState_Response{ EConcertReplicationMuteErrorCode::Rejected }).GetFuture()
```

<a id="sym-144679"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::QueryMuteState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 39 · function

```
TFuture<FConcertReplication_QueryMuteState_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState::QueryMuteState(FConcertReplication_QueryMuteState_Request Request)
```

AST · строки 39–39

```
39 Возвращает MakeFulfilledPromise<FConcertReplication_QueryMuteState_Response>().GetFuture()
```

<a id="sym-144680"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::RestoreContent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 40 · function

```
TFuture<FConcertReplication_RestoreContent_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState::RestoreContent(FConcertReplication_RestoreContent_Request Request)
```

AST · строки 40–40

```
40 Возвращает MakeFulfilledPromise<FConcertReplication_RestoreContent_Response>().GetFuture()
```

<a id="sym-144681"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::PutClientState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 41 · function

```
TFuture<FConcertReplication_PutState_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState::PutClientState(FConcertReplication_PutState_Request Request)
```

AST · строки 41–41

```
41 Возвращает MakeFulfilledPromise<FConcertReplication_PutState_Response>().GetFuture()
```

<a id="sym-144682"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::OnPreStreamsChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 42 · function

```
FOnPreStreamsChanged & UE::ConcertSyncClient::Replication::FReplicationManagerState::OnPreStreamsChanged()
```

Границы Ctags · строки 42–42

```
42 Возвращает OnPreStreamsChangedDelegate
```

<a id="sym-144683"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::OnPostStreamsChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 43 · function

```
FOnPostStreamsChanged & UE::ConcertSyncClient::Replication::FReplicationManagerState::OnPostStreamsChanged()
```

Границы Ctags · строки 43–43

```
43 Возвращает OnPostStreamsChangedDelegate
```

<a id="sym-144684"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::OnPreAuthorityChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 44 · function

```
FOnPreAuthorityChanged & UE::ConcertSyncClient::Replication::FReplicationManagerState::OnPreAuthorityChanged()
```

Границы Ctags · строки 44–44

```
44 Возвращает OnPreAuthorityChangedDelegate
```

<a id="sym-144685"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::OnPostAuthorityChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 45 · function

```
FOnPostAuthorityChanged & UE::ConcertSyncClient::Replication::FReplicationManagerState::OnPostAuthorityChanged()
```

Границы Ctags · строки 45–45

```
45 Возвращает OnPostAuthorityChangedDelegate
```

<a id="sym-144686"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::OnPreSyncControlChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 46 · function

```
FSyncControlChanged & UE::ConcertSyncClient::Replication::FReplicationManagerState::OnPreSyncControlChanged()
```

Границы Ctags · строки 46–46

```
46 Возвращает OnPreSyncControlChangedDelegate
```

<a id="sym-144687"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::OnPostSyncControlChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 47 · function

```
FSyncControlChanged & UE::ConcertSyncClient::Replication::FReplicationManagerState::OnPostSyncControlChanged()
```

Границы Ctags · строки 47–47

```
47 Возвращает OnPostSyncControlChangedDelegate
```

<a id="sym-144688"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::OnPreRemoteEditApplied

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 48 · function

```
FOnRemoteEditApplied & UE::ConcertSyncClient::Replication::FReplicationManagerState::OnPreRemoteEditApplied()
```

Границы Ctags · строки 48–48

```
48 Возвращает OnPreRemoteEditAppliedDelegate
```

<a id="sym-144689"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::OnPostRemoteEditApplied

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 49 · function

```
FOnRemoteEditApplied & UE::ConcertSyncClient::Replication::FReplicationManagerState::OnPostRemoteEditApplied()
```

Границы Ctags · строки 49–49

```
49 Возвращает OnPostRemoteEditAppliedDelegate
```

<a id="sym-144690"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::ChangeState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 67 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState::ChangeState(TSharedRef<FReplicationManagerState> NewState)
```

[Разбор связанной реализации](symbols-0145.md#sym-144666)

Комментарий исходника

```
Subclasses can change the state with this function.
Important: This decrements the reference count so it may destroy your state unless you keep it alive manually!
```

<a id="sym-144691"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::GetOwner

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 69 · function

```
const FReplicationManager & UE::ConcertSyncClient::Replication::FReplicationManagerState::GetOwner() const
```

Границы Ctags · строки 69–69

```
69 Возвращает Owner
```

<a id="sym-144692"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::GetOwner

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 70 · function

```
FReplicationManager & UE::ConcertSyncClient::Replication::FReplicationManagerState::GetOwner()
```

Границы Ctags · строки 70–70

```
70 Возвращает Owner
```

<a id="sym-144693"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState::OnEnterState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState.h, строка 82 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState::OnEnterState()
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-144694"></a>

## UE::ConcertSyncClient::Replication::__anonab9604ca0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 49 · function

```
UE::ConcertSyncClient::Replication::__anonab9604ca0102()
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [this]
50 Возвращает &RegisteredStreams
```

<a id="sym-144695"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::FReplicationManagerState_Connected

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 28 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::FReplicationManagerState_Connected(TSharedRef<IConcertClientSession> InLiveSession,IConcertClientReplicationBridge & ReplicationBridge,FReplicationManager & Owner,EConcertSyncSessionFlags SessionFlags,TArray<FConcertReplicationStream> InitialStreams,const FConcertReplication_ChangeSyncControl & InitialSyncControl)
```

AST · строки 28–66

```
36 Инициализирует — : FReplicationManagerState(Owner) , LiveSession(InLiveSession) , ReplicationBridge(ReplicationBridge) , SessionFlags(SessionFlags) , RegisteredStreams(MoveTemp(InitialStreams)) // TODO DP: Use config to determine which replication format to use , ReplicationFormat(MakeUnique<ConcertSyncCore::FFullObjectFormat>()) , SyncControl(*LiveSession) , ReplicationDataSource( ReplicationBridge, *ReplicationFormat, SyncControl, FClientReplicationDataCollector::FGetClientStreams::CreateLambda([this]() { return &RegisteredStreams; }), LiveSession->GetSessionClientEndpointId() ) , Sender( ConcertSyncCore::FGetObjectFrequencySettings::CreateRaw(this, &FReplicationManagerState_Connected::GetObjectFrequencySettings), InLiveSession->GetSessionServerEndpointId(), *LiveSession, ReplicationDataSource ) , ReceivedDataCache(MakeShared<ConcertSyncCore::FObjectReplicationCache>(*ReplicationFormat)) , Receiver(*InLiveSession, *ReceivedDataCache) , ReceivedReplicationQueuer(FClientReplicationDataQueuer::Make(ReplicationBridge, *ReceivedDataCache)) , ReplicationApplier(ReplicationBridge, *ReplicationFormat, *ReceivedReplicationQueuer)
63 Вызывает SyncControl.ProcessSyncControlChange(InitialSyncControl)
64 Вызывает SyncControl.OnPreSyncControlChanged().AddLambda([this](){ OnPreSyncControlChangedDelegate.Broadcast(); })
65 Вызывает SyncControl.OnPostSyncControlChanged().AddLambda([this](){ OnPostSyncControlChangedDelegate.Broadcast(); })
```

<a id="sym-144696"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::FReplicationManagerState_Connected::__anonab9604ca0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 64 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::FReplicationManagerState_Connected::__anonab9604ca0202()
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — [this]
64 Вызывает OnPreSyncControlChangedDelegate.Broadcast()
```

<a id="sym-144697"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::FReplicationManagerState_Connected::__anonab9604ca0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 65 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::FReplicationManagerState_Connected::__anonab9604ca0302()
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [this]
65 Вызывает OnPostSyncControlChangedDelegate.Broadcast()
```

<a id="sym-144698"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::~FReplicationManagerState_Connected

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 68 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::~FReplicationManagerState_Connected()
```

AST · строки 68–73

```
71 Вызывает LiveSession->OnTick().RemoveAll(this)
72 Вызывает LiveSession->UnregisterCustomEventHandler<FConcertReplication_ChangeClientEvent>(this)
```

<a id="sym-144699"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::JoinReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 75 · function

```
TFuture<FJoinReplicatedSessionResult> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::JoinReplicationSession(FJoinReplicatedSessionArgs Args)
```

AST · строки 75–79

```
77 Вызывает UE_LOGF(LogConcert, Warning, "JoinReplicationSession requested while already in a session")
78 Возвращает MakeFulfilledPromise<FJoinReplicatedSessionResult>(FJoinReplicatedSessionResult{ EJoinReplicationErrorCode::AlreadyInSession }).GetFuture()
```

<a id="sym-144700"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::LeaveReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 81 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::LeaveReplicationSession()
```

AST · строки 81–85

```
83 Вызывает LiveSession->SendCustomEvent(FConcertReplication_LeaveEvent{}, LiveSession->GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
84 Вызывает ChangeState(MakeShared<FReplicationManagerState_Disconnected>(LiveSession, ReplicationBridge, GetOwner(), SessionFlags))
```

<a id="sym-144701"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ForEachRegisteredStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 87 · function

```
IConcertClientReplicationManager::EStreamEnumerationResult UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ForEachRegisteredStream(TFunctionRef<EBreakBehavior (const FConcertReplicationStream & Stream)> Callback) const
```

AST · строки 87–99

```
91 Перебор — for (const FConcertReplicationStream& Stream : RegisteredStreams)
93   Если (Callback(Stream) == EBreakBehavior::Break)
95     Выходит из ближайшего цикла или switch — break;
98 Возвращает EStreamEnumerationResult::Iterated
```

<a id="sym-144702"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RequestAuthorityChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 101 · function

```
TFuture<FConcertReplication_ChangeAuthority_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RequestAuthorityChange(FConcertReplication_ChangeAuthority_Request Args)
```

AST · строки 101–139

```
103 Если (CVarSimulateAuthorityTimeouts.GetValueOnGameThread())
105   Возвращает MakeFulfilledPromise<FConcertReplication_ChangeAuthority_Response>(FConcertReplication_ChangeAuthority_Response{ EReplicationResponseErrorCode::Timeout }).GetFuture()
107 Если (CVarSimulateAuthorityRejection.GetValueOnGameThread())
109   Возвращает RejectAll(MoveTemp(Args))
114 Объявляет — TMap<FSoftObjectPath, TArray<FGuid>> PredictedChange = ApplyAuthorityChangeRemovedObjects(Args);
118 Вызывает LogNetworkMessage(CVarLogAuthorityRequestsAndResponsesOnClient, Args)
119 Возвращает LiveSession->SendCustomRequest<FConcertReplication_ChangeAuthority_Request, FConcertReplication_ChangeAuthority_Response>(Args, LiveSession->GetSessionServerEndpointId()) .Next( [WeakThis = TWeakPtr<FReplicationManagerState_Connected>(SharedThis(this)), Args, PredictedChange = MoveTemp(PredictedChange)] (FConcertReplication_ChangeAuthority_Response&& Response) mutable { LogNetworkMessage(CVarLogAuthorityRequestsAndResponsesOnClient, Response); if (const TSharedPtr<FReplicationManagerState_Connected> ThisPin = WeakThis.Pin() ; ThisPin && Response.ErrorCode == EReplicationResponseErrorCode::Handled) { ThisPin->FinalizePredictedAuthorityChange(Args, Response.RejectedObjects, Response.SyncControl); } else if (ThisPin && Response.ErrorCode == EReplicationResponseErrorCode::Timeout) { // ApplyAuthorityChangeRemovedObjects caused PredictedChange to stop being replicated. Revert. ThisPin->RevertAuthorityChangeReleasedObjects(PredictedChange); } return FConcertReplication_ChangeAuthority_Response { MoveTemp(Response) }; })
```

<a id="sym-144703"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RequestAuthorityChange::__anonab9604ca0402

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 123 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RequestAuthorityChange::__anonab9604ca0402(FConcertReplication_ChangeAuthority_Response&& Response)
```

Лямбда AST · строки 123–138

```
121 Захват лямбды — [WeakThis = TWeakPtr<FReplicationManagerState_Connected>(SharedThis(this)), Args, PredictedChange = MoveTemp(PredictedChange)]
124 Вызывает LogNetworkMessage(CVarLogAuthorityRequestsAndResponsesOnClient, Response)
126 Если (const TSharedPtr<FReplicationManagerState_Connected> ThisPin = WeakThis.Pin() ; ThisPin && Response.ErrorCode == EReplicationResponseErrorCode::Handled)
129   Вызывает ThisPin->FinalizePredictedAuthorityChange(Args, Response.RejectedObjects, Response.SyncControl)
131 Иначе
131   Если (ThisPin && Response.ErrorCode == EReplicationResponseErrorCode::Timeout)
134     Вызывает ThisPin->RevertAuthorityChangeReleasedObjects(PredictedChange)
137 Возвращает FConcertReplication_ChangeAuthority_Response { MoveTemp(Response) }
```

<a id="sym-144704"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::QueryClientInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 141 · function

```
TFuture<FConcertReplication_QueryReplicationInfo_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::QueryClientInfo(FConcertReplication_QueryReplicationInfo_Request Args)
```

AST · строки 141–159

```
143 Если (CVarSimulateQueryTimeouts.GetValueOnGameThread())
145   Возвращает MakeFulfilledPromise<FConcertReplication_QueryReplicationInfo_Response>(FConcertReplication_QueryReplicationInfo_Response{ EReplicationResponseErrorCode::Timeout }).GetFuture()
148 Если (EnumHasAllFlags(Args.QueryFlags, EConcertQueryClientStreamFlags::SkipAuthority | EConcertQueryClientStreamFlags::SkipStreamInfo | EConcertQueryClientStreamFlags::SkipFrequency ))
150   Вызывает UE_LOGF(LogConcert, Warning, "Request QueryClientInfo is pointless because SkipAuthority and SkipStreamInfo are both set. Returning immediately...")
151   Возвращает MakeFulfilledPromise<FConcertReplication_QueryReplicationInfo_Response>().GetFuture()
154 Возвращает LiveSession->SendCustomRequest<FConcertReplication_QueryReplicationInfo_Request, FConcertReplication_QueryReplicationInfo_Response>(Args, LiveSession->GetSessionServerEndpointId()) .Next([](FConcertReplication_QueryReplicationInfo_Response&& Response) { return FConcertReplication_QueryReplicationInfo_Response { MoveTemp(Response) }; })
```

<a id="sym-144705"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::QueryClientInfo::__anonab9604ca0502

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 156 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::QueryClientInfo::__anonab9604ca0502(FConcertReplication_QueryReplicationInfo_Response&& Response)
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — []
157 Возвращает FConcertReplication_QueryReplicationInfo_Response { MoveTemp(Response) }
```

<a id="sym-144706"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ChangeStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 161 · function

```
TFuture<FConcertReplication_ChangeStream_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ChangeStream(FConcertReplication_ChangeStream_Request Args)
```

AST · строки 161–193

```
163 Если (CVarSimulateStreamChangeTimeouts.GetValueOnGameThread())
165   Возвращает MakeFulfilledPromise<FConcertReplication_ChangeStream_Response>(FConcertReplication_ChangeStream_Response{ EReplicationResponseErrorCode::Timeout }).GetFuture()
170 Объявляет — FChangeStreamPredictedChange PredictedChange = PredictAndApplyStreamChangeRemovedObjects(Args);
174 Вызывает LogNetworkMessage(CVarLogStreamRequestsAndResponsesOnClient, Args)
175 Возвращает LiveSession->SendCustomRequest<FConcertReplication_ChangeStream_Request, FConcertReplication_ChangeStream_Response>(Args, LiveSession->GetSessionServerEndpointId()) .Next([WeakThis = TWeakPtr<FReplicationManagerState_Connected>(SharedThis(this)), Args, PredictedChange = MoveTemp(PredictedChange)](FConcertReplication_ChangeStream_Response&& Response) { LogNetworkMessage(CVarLogStreamRequestsAndResponsesOnClient, Response); const TSharedPtr<FReplicationManagerState_Connected> ThisPin = WeakThis.Pin(); if (ThisPin && Response.IsSuccess()) { ThisPin->FinalizePredictedStreamChange(Args); } else if (ThisPin && Response.ErrorCode == EReplicationResponseErrorCode::Timeout) { // HandleRemovingReplicatedObjects caused Request.ObjectsToRemove to stop being replicated. Revert. ThisPin->RevertPredictedStreamChangeRemovedObjects(PredictedChange); } return FConcertReplication_ChangeStream_Response { MoveTemp(Response) }; })
```

<a id="sym-144707"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ChangeStream::__anonab9604ca0602

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 177 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ChangeStream::__anonab9604ca0602(FConcertReplication_ChangeStream_Response&& Response)
```

Лямбда AST · строки 177–192

```
176 Захват лямбды — [WeakThis = TWeakPtr<FReplicationManagerState_Connected>(SharedThis(this)), Args, PredictedChange = MoveTemp(PredictedChange)]
178 Вызывает LogNetworkMessage(CVarLogStreamRequestsAndResponsesOnClient, Response)
180 Объявляет — const TSharedPtr<FReplicationManagerState_Connected> ThisPin = WeakThis.Pin();
181 Если (ThisPin && Response.IsSuccess())
183   Вызывает ThisPin->FinalizePredictedStreamChange(Args)
185 Иначе
185   Если (ThisPin && Response.ErrorCode == EReplicationResponseErrorCode::Timeout)
188     Вызывает ThisPin->RevertPredictedStreamChangeRemovedObjects(PredictedChange)
191 Возвращает FConcertReplication_ChangeStream_Response { MoveTemp(Response) }
```

<a id="sym-144708"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ForEachClientOwnedObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 195 · function

```
IConcertClientReplicationManager::EAuthorityEnumerationResult UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ForEachClientOwnedObject(TFunctionRef<EBreakBehavior (const FSoftObjectPath & Object,TSet<FGuid> && OwningStreams)> Callback) const
```

AST · строки 195–211

```
199 Объявляет — TSet<FGuid> Result;
200 Объявляет — int32 ExpectedNumStreams = 0;
201 Вызывает ReplicationDataSource.ForEachOwnedObject([this, &Callback, &Result, &ExpectedNumStreams](const FSoftObjectPath& ObjectPath) { // Reuse TSet (if possible) for a slightly better memory footprint ExpectedNumStreams = FMath::Max(ExpectedNumStreams, Result.Num()); Result.Empty(Result.Num()); ReplicationDataSource.AppendOwningStreamsForObject(ObjectPath, Result); return Callback(ObjectPath, MoveTemp(Result)); })
210 Возвращает EAuthorityEnumerationResult::Iterated
```

<a id="sym-144709"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ForEachClientOwnedObject::__anonab9604ca0702

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 202 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ForEachClientOwnedObject::__anonab9604ca0702(const FSoftObjectPath& ObjectPath)
```

Лямбда AST · строки 202–209

```
201 Захват лямбды — [this, &Callback, &Result, &ExpectedNumStreams]
204 Записывает в ExpectedNumStreams значение FMath::Max(ExpectedNumStreams, Result.Num())
205 Вызывает Result.Empty(Result.Num())
207 Вызывает ReplicationDataSource.AppendOwningStreamsForObject(ObjectPath, Result)
208 Возвращает Callback(ObjectPath, MoveTemp(Result))
```

<a id="sym-144710"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::GetClientOwnedStreamsForObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 213 · function

```
TSet<FGuid> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::GetClientOwnedStreamsForObject(const FSoftObjectPath & ObjectPath) const
```

AST · строки 213–220

```
217 Объявляет — TSet<FGuid> Result;
218 Вызывает ReplicationDataSource.AppendOwningStreamsForObject(ObjectPath, Result)
219 Возвращает Result
```

<a id="sym-144711"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::HasAuthorityOver

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 222 · function

```
bool UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::HasAuthorityOver(const FSoftObjectPath & ObjectPath) const
```

Возвращает результат ReplicationDataSource.OwnsObjectInAnyStream с аргументами ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает ReplicationDataSource.OwnsObjectInAnyStream(ObjectPath)
```

<a id="sym-144712"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ForEachSyncControlledObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 227 · function

```
IConcertClientReplicationManager::ESyncControlEnumerationResult UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ForEachSyncControlledObject(TFunctionRef<EBreakBehavior (const FConcertObjectInStreamID & Object)> Callback) const
```

AST · строки 227–232

```
229 Возвращает SyncControl.EnumerateAllowedObjects(Callback) ? ESyncControlEnumerationResult::Iterated : ESyncControlEnumerationResult::NoneAvailable
```

<a id="sym-144713"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ChangeMuteState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 234 · function

```
TFuture<FConcertReplication_ChangeMuteState_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ChangeMuteState(FConcertReplication_ChangeMuteState_Request Request)
```

AST · строки 234–254

```
236 Если (!EnumHasAnyFlags(SessionFlags, EConcertSyncSessionFlags::ShouldAllowGlobalMuting) || CVarSimulateMuteRequestRejection.GetValueOnAnyThread())
238   Возвращает MakeFulfilledPromise<FConcertReplication_ChangeMuteState_Response>(FConcertReplication_ChangeMuteState_Response{ EConcertReplicationMuteErrorCode::Rejected }).GetFuture()
241 Объявляет — FLocalSyncControl::FPredictedObjectRemoval PredictedChanges = SyncControl.PredictAndApplyMuteChanges(Request);
243 Вызывает LogNetworkMessage(CVarLogMuteRequestsAndResponsesOnClient, Request)
244 Возвращает LiveSession->SendCustomRequest<FConcertReplication_ChangeMuteState_Request, FConcertReplication_ChangeMuteState_Response>(Request, LiveSession->GetSessionServerEndpointId()) .Next([WeakThis = TWeakPtr<FReplicationManagerState_Connected>(SharedThis(this)), PredictedChanges = MoveTemp(PredictedChanges)](FConcertReplication_ChangeMuteState_Response&& Response) { LogNetworkMessage(CVarLogMuteRequestsAndResponsesOnClient, Response); if (const TSharedPtr<FReplicationManagerState_Connected> This = WeakThis.Pin()) { This->SyncControl.ApplyOrRevertMuteResponse(PredictedChanges, Response); } return Response; })
```

<a id="sym-144714"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ChangeMuteState::__anonab9604ca0802

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 246 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ChangeMuteState::__anonab9604ca0802(FConcertReplication_ChangeMuteState_Response&& Response)
```

Лямбда AST · строки 246–253

```
245 Захват лямбды — [WeakThis = TWeakPtr<FReplicationManagerState_Connected>(SharedThis(this)), PredictedChanges = MoveTemp(PredictedChanges)]
247 Вызывает LogNetworkMessage(CVarLogMuteRequestsAndResponsesOnClient, Response)
248 Если (const TSharedPtr<FReplicationManagerState_Connected> This = WeakThis.Pin())
250   Вызывает This->SyncControl.ApplyOrRevertMuteResponse(PredictedChanges, Response)
252 Возвращает Response
```

<a id="sym-144715"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::QueryMuteState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 256 · function

```
TFuture<FConcertReplication_QueryMuteState_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::QueryMuteState(FConcertReplication_QueryMuteState_Request Request)
```

AST · строки 256–267

```
258 Если (!EnumHasAnyFlags(SessionFlags, EConcertSyncSessionFlags::ShouldAllowGlobalMuting))
260   Возвращает MakeFulfilledPromise<FConcertReplication_QueryMuteState_Response>().GetFuture()
263 Возвращает LiveSession->SendCustomRequest<FConcertReplication_QueryMuteState_Request, FConcertReplication_QueryMuteState_Response>( Request, LiveSession->GetSessionServerEndpointId() )
```

<a id="sym-144716"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RestoreContent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 269 · function

```
TFuture<FConcertReplication_RestoreContent_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RestoreContent(FConcertReplication_RestoreContent_Request Request)
```

AST · строки 269–312

```
271 Если (!EnumHasAnyFlags(SessionFlags, EConcertSyncSessionFlags::ShouldEnableReplicationActivities))
273   Возвращает MakeFulfilledPromise<FConcertReplication_RestoreContent_Response>(FConcertReplication_RestoreContent_Response{ EConcertReplicationRestoreErrorCode::NotSupported }).GetFuture()
276 Объявляет — FLocalSyncControl::FPredictedObjectRemoval PredictedChanges = SyncControl.PredictAndApplyRestoreContentChanges(Request);
279 Объявляет — const bool bWantedNewState = EnumHasAnyFlags(Request.Flags, EConcertReplicationRestoreContentFlags::SendNewState);
280 Обновляет Request.Flags операцией |= с EConcertReplicationRestoreContentFlags::SendNewState
281 Вызывает LogNetworkMessage(CVarLogRestoreContentRequestsAndResponsesOnClient, Request)
283 Возвращает LiveSession->SendCustomRequest<FConcertReplication_RestoreContent_Request, FConcertReplication_RestoreContent_Response>(Request, LiveSession->GetSessionServerEndpointId()) .Next([WeakThis = TWeakPtr<FReplicationManagerState_Connected>(SharedThis(this)), PredictedChanges = MoveTemp(PredictedChanges)](FConcertReplication_RestoreContent_Response&& Response) { LogNetworkMessage(CVarLogRestoreContentRequestsAndResponsesOnClient, Response); const TSharedPtr<FReplicationManagerState_Connected> This = WeakThis.Pin(); if (!This) { return Response; } This->SyncControl.ApplyOrRevertRestoreContentResponse(PredictedChanges, Response); if (Response.IsSuccess()) { // Update the list of objects we'll be replicating. This is why we added the SendNewState flag above. This->UpdateReplicatedObjectAfterServerSideChange(Response.ClientInfo); } return Response; }) .Next([bWantedNewState](FConcertReplication_RestoreContent_Response&& Response) { // Since we added EConcertReplicationRestoreContentFlags::SendNewState above, remove the returned data if the flag was not originally in the request. if (!bWantedNewState) { Response.ClientInfo = {}; } return Response; })
```

<a id="sym-144717"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RestoreContent::__anonab9604ca0902

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 285 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RestoreContent::__anonab9604ca0902(FConcertReplication_RestoreContent_Response&& Response)
```

Лямбда AST · строки 285–302

```
284 Захват лямбды — [WeakThis = TWeakPtr<FReplicationManagerState_Connected>(SharedThis(this)), PredictedChanges = MoveTemp(PredictedChanges)]
286 Вызывает LogNetworkMessage(CVarLogRestoreContentRequestsAndResponsesOnClient, Response)
288 Объявляет — const TSharedPtr<FReplicationManagerState_Connected> This = WeakThis.Pin();
289 Если (!This)
291   Возвращает Response
294 Вызывает This->SyncControl.ApplyOrRevertRestoreContentResponse(PredictedChanges, Response)
295 Если (Response.IsSuccess())
298   Вызывает This->UpdateReplicatedObjectAfterServerSideChange(Response.ClientInfo)
301 Возвращает Response
```

<a id="sym-144718"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RestoreContent::__anonab9604ca0a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 304 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RestoreContent::__anonab9604ca0a02(FConcertReplication_RestoreContent_Response&& Response)
```

Лямбда AST · строки 304–311

```
303 Захват лямбды — [bWantedNewState]
306 Если (!bWantedNewState)
308   Записывает в Response.ClientInfo значение {}
310 Возвращает Response
```

<a id="sym-144719"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::OnEnterState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 314 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::OnEnterState()
```

AST · строки 314–318

```
316 Вызывает LiveSession->OnTick().AddSP(this, &FReplicationManagerState_Connected::Tick)
317 Вызывает LiveSession->RegisterCustomEventHandler<FConcertReplication_ChangeClientEvent>(this, &FReplicationManagerState_Connected::HandleChangeClientEvent)
```

<a id="sym-144720"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::Tick

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 320 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::Tick(IConcertClientSession & Session,float DeltaTime)
```

AST · строки 320–326

```
323 Объявляет — const ConcertSyncCore::FProcessObjectsParams Params { DeltaTime };
324 Вызывает Sender.ProcessObjects(Params)
325 Вызывает ReplicationApplier.ProcessObjects(Params)
```

<a id="sym-144721"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::PredictAndApplyStreamChangeRemovedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 328 · function

```
FChangeStreamPredictedChange UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::PredictAndApplyStreamChangeRemovedObjects(const FConcertReplication_ChangeStream_Request & Request)
```

AST · строки 328–334

```
330 Объявляет — FChangeStreamPredictedChange Change;
331 Записывает в Change.ObjectsRemovedFromStream значение ComputeRemovedObjects(RegisteredStreams, Request)
332 Записывает в Change.AuthorityRemovedFromStreams значение RemoveObjectsFromAuthority(Change.ObjectsRemovedFromStream)
333 Возвращает Change
```

<a id="sym-144722"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RevertPredictedStreamChangeRemovedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 336 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RevertPredictedStreamChangeRemovedObjects(const FChangeStreamPredictedChange & PredictedChange)
```

AST · строки 336–349

```
338 Если (PredictedChange.AuthorityRemovedFromStreams.IsEmpty())
340   Завершает вызов без значения
343 Вызывает OnPreAuthorityChangedDelegate.Broadcast()
344 Перебор — for (const TPair<FSoftObjectPath, TArray<FGuid>>& RemovedObjectInfo : PredictedChange.AuthorityRemovedFromStreams)
346   Вызывает ReplicationDataSource.AddReplicatedObjectStreams(RemovedObjectInfo.Key, RemovedObjectInfo.Value)
348 Вызывает OnPostAuthorityChangedDelegate.Broadcast()
```

<a id="sym-144723"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::FinalizePredictedStreamChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 351 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::FinalizePredictedStreamChange(const FConcertReplication_ChangeStream_Request & StreamChange)
```

AST · строки 351–355

```
353 Вызывает SyncControl.ProcessStreamChange(StreamChange)
354 Вызывает UpdateReplicatedObjectsAfterStreamChange(StreamChange)
```

<a id="sym-144724"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectsAfterStreamChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 357 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectsAfterStreamChange(const FConcertReplication_ChangeStream_Request & Request)
```

AST с фрагментами · строки 357–390

```
359 Вызывает OnPreStreamsChangedDelegate.Broadcast()
360 Операция — ON_SCOPE_EXIT{ OnPostStreamsChangedDelegate.Broadcast(); }
363 Объявляет — TMap<FSoftObjectPath, TArray<FGuid>> BundledModifiedObjects;
364 Перебор — for (const TPair<FConcertObjectInStreamID, FConcertReplication_ChangeStream_PutObject>& PutObject : Request.ObjectsToPut)
366   Объявляет — const FConcertObjectInStreamID ObjectInfo = PutObject.Key;
367   Объявляет — const FSoftObjectPath Object = ObjectInfo.Object;
368   Объявляет — const FGuid StreamId = ObjectInfo.StreamId;
370   Объявляет — const FConcertReplicationStream* StreamDescription = RegisteredStreams.FindByPredicate([&StreamId](const FConcertReplicationStream& Stream) { return Stream.BaseDescription.Identifier == StreamId; });
376   Объявляет — const bool bWasAddedByRequest = !ensure(StreamDescription) || !StreamDescription->BaseDescription.ReplicationMap.ReplicatedObjects.Contains(Object);
377   Если (!bWasAddedByRequest)
379     Вызывает BundledModifiedObjects.FindOrAdd(Object).Add(StreamId)
384 Вызывает ConcertSyncCore::Replication::ChangeStreamUtils::ApplyValidatedRequest(Request, RegisteredStreams)
386 Перебор — for (const TPair<FSoftObjectPath, TArray<FGuid>>& ModifiedObject : BundledModifiedObjects)
388   Вызывает ReplicationDataSource.OnObjectStreamModified(ModifiedObject.Key, ModifiedObject.Value)
```

<a id="sym-144725"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectsAfterStreamChange::__anonab9604ca0b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 371 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectsAfterStreamChange::__anonab9604ca0b02(const FConcertReplicationStream& Stream)
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — [&StreamId]
372 Возвращает Stream.BaseDescription.Identifier == StreamId
```

<a id="sym-144726"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ApplyAuthorityChangeRemovedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 392 · function

```
TMap<FSoftObjectPath,TArray<FGuid>> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ApplyAuthorityChangeRemovedObjects(const FConcertReplication_ChangeAuthority_Request & Request)
```

Возвращает результат RemoveObjectsFromAuthority с аргументами Request.ReleaseAuthority. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–397

```
396 Возвращает RemoveObjectsFromAuthority(Request.ReleaseAuthority)
```

<a id="sym-144727"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RevertAuthorityChangeReleasedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 399 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RevertAuthorityChangeReleasedObjects(const TMap<FSoftObjectPath,TArray<FGuid>> & PredictedChange)
```

AST · строки 399–407

```
401 Вызывает OnPreAuthorityChangedDelegate.Broadcast()
402 Перебор — for (const TPair<FSoftObjectPath, TArray<FGuid>>& ReleaseAuthority : PredictedChange)
404   Вызывает ReplicationDataSource.AddReplicatedObjectStreams(ReleaseAuthority.Key, ReleaseAuthority.Value)
406 Вызывает OnPostAuthorityChangedDelegate.Broadcast()
```

<a id="sym-144728"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::FinalizePredictedAuthorityChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 409 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::FinalizePredictedAuthorityChange(const FConcertReplication_ChangeAuthority_Request & AuthorityChange,const TMap<FSoftObjectPath,FConcertStreamArray> & RejectedObjects,const FConcertReplication_ChangeSyncControl & SyncControlChange)
```

AST · строки 409–417

```
415 Вызывает SyncControl.ProcessAuthorityChange(AuthorityChange, SyncControlChange)
416 Вызывает UpdateReplicatedObjectsAfterAuthorityChange(AuthorityChange, RejectedObjects)
```

<a id="sym-144729"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectsAfterAuthorityChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 419 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectsAfterAuthorityChange(const FConcertReplication_ChangeAuthority_Request & Request,const TMap<FSoftObjectPath,FConcertStreamArray> & RejectedObjects)
```

AST с фрагментами · строки 419–448

```
424 Вызывает OnPreAuthorityChangedDelegate.Broadcast()
425 Операция — ON_SCOPE_EXIT{ OnPostAuthorityChangedDelegate.Broadcast(); }
427 Перебор — for (const TPair<FSoftObjectPath, FConcertStreamArray>& TakeAuthority : Request.TakeAuthority)
429   Объявляет — const FSoftObjectPath& ReplicatedObject = TakeAuthority.Key;
430   Объявляет — FConcertStreamArray ReplicatedStreams = TakeAuthority.Value;
432   Вызывает UE_CLOGF(ReplicatedStreams.StreamIds.IsEmpty(), LogConcert, Warning, "Your FConcertReplication_ChangeAuthority_Request::TakeAuthority request contained empty stream ID array for object %ls", *ReplicatedObject.ToString())
433   Объявляет — const FConcertStreamArray* RejectedStreams = RejectedObjects.Find(ReplicatedObject);
434   Если (RejectedStreams)
436     Вызывает ReplicatedStreams.StreamIds.SetNum(Algo::RemoveIf(ReplicatedStreams.StreamIds, [RejectedStreams](const FGuid& Stream) { return RejectedStreams->StreamIds.Contains(Stream); }))
442   Объявляет — const bool bWasFullyRejected = ReplicatedStreams.StreamIds.IsEmpty();
443   Если (!bWasFullyRejected)
445     Вызывает ReplicationDataSource.AddReplicatedObjectStreams(TakeAuthority.Key, ReplicatedStreams.StreamIds)
```

<a id="sym-144730"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectsAfterAuthorityChange::__anonab9604ca0c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 437 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectsAfterAuthorityChange::__anonab9604ca0c02(const FGuid& Stream)
```

Лямбда AST · строки 437–439

```
436 Захват лямбды — [RejectedStreams]
438 Возвращает RejectedStreams->StreamIds.Contains(Stream)
```

<a id="sym-144731"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectAfterServerSideChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 450 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectAfterServerSideChange(const FConcertQueriedClientInfo & NewState)
```

AST · строки 450–480

```
452 Если (!AreStreamsEquivalent(NewState.Streams, RegisteredStreams))
454   Вызывает OnPreStreamsChangedDelegate.Broadcast()
456   Вызывает RegisteredStreams.Empty(NewState.Streams.Num())
457   Вызывает Algo::Transform(NewState.Streams, RegisteredStreams, [](const FConcertBaseStreamInfo& Info) { return FConcertReplicationStream{ Info }; })
462   Вызывает OnPostStreamsChangedDelegate.Broadcast()
465 Если (!IsAuthorityEquivalent(NewState.Authority, ReplicationDataSource))
467   Вызывает OnPreAuthorityChangedDelegate.Broadcast()
469   Вызывает ReplicationDataSource.ClearReplicatedObjects()
470   Перебор — for (const FConcertAuthorityClientInfo& AuthorityState : NewState.Authority)
472     Перебор — for (const FSoftObjectPath& ObjectPath : AuthorityState.AuthoredObjects)
474       Вызывает ReplicationDataSource.AddReplicatedObjectStreams(ObjectPath, { AuthorityState.StreamId })
478   Вызывает OnPostAuthorityChangedDelegate.Broadcast()
```

<a id="sym-144732"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectAfterServerSideChange::__anonab9604ca0d02

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 458 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectAfterServerSideChange::__anonab9604ca0d02(const FConcertBaseStreamInfo& Info)
```

Лямбда AST · строки 458–460

```
457 Захват лямбды — []
459 Возвращает FConcertReplicationStream{ Info }
```

<a id="sym-144733"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::GetObjectFrequencySettings

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 482 · function

```
FConcertObjectReplicationSettings UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::GetObjectFrequencySettings(const FConcertReplicatedObjectId & Object) const
```

AST · строки 482–496

```
484 Объявляет — const FConcertReplicationStream* Stream = RegisteredStreams.FindByPredicate([&Object](const FConcertReplicationStream& Description) { return Description.BaseDescription.Identifier == Object.StreamId; });
489 Если (!ensureMsgf(Stream, TEXT("Caller of GetObjectFrequencySettings is trying to send an object that is not registered with the client")))
491   Вызывает UE_LOGF(LogConcert, Warning, "Requested frequency settings for unknown stream %ls and object %ls", *Object.StreamId.ToString(), *Object.Object.ToString())
492   Возвращает {}
495 Возвращает Stream->BaseDescription.FrequencySettings.GetSettingsFor(Object.Object)
```

<a id="sym-144734"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::GetObjectFrequencySettings::__anonab9604ca0e02

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.cpp, строка 485 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::GetObjectFrequencySettings::__anonab9604ca0e02(const FConcertReplicationStream& Description)
```

Лямбда AST · строки 485–487

```
484 Захват лямбды — [&Object]
486 Возвращает Description.BaseDescription.Identifier == Object.StreamId
```

<a id="sym-144735"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::FReplicationManagerState_Connected

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 43 · prototype

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::FReplicationManagerState_Connected(TSharedRef<IConcertClientSession> InLiveSession,IConcertClientReplicationBridge & ReplicationBridge UE_LIFETIMEBOUND,FReplicationManager & Owner UE_LIFETIMEBOUND,EConcertSyncSessionFlags SessionFlags,TArray<FConcertReplicationStream> InitialStreams,const FConcertReplication_ChangeSyncControl & InitialSyncControl)
```

Реализация для этой записи пока не установлена.

<a id="sym-144736"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::JoinReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 54 · prototype

```
TFuture<FJoinReplicatedSessionResult> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::JoinReplicationSession(FJoinReplicatedSessionArgs Args)
```

[Разбор связанной реализации](symbols-0145.md#sym-144699)

Комментарий исходника

```
~ Begin IConcertClientReplicationManager Interface
```

<a id="sym-144737"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::LeaveReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 55 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::LeaveReplicationSession()
```

[Разбор связанной реализации](symbols-0145.md#sym-144700)

<a id="sym-144738"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::CanJoin

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 56 · function

```
bool UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::CanJoin()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-144739"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::IsConnectedToReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 57 · function

```
bool UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::IsConnectedToReplicationSession()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-144740"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ForEachRegisteredStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 58 · prototype

```
EStreamEnumerationResult UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ForEachRegisteredStream(TFunctionRef<EBreakBehavior (const FConcertReplicationStream & Stream)> Callback) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144701)

<a id="sym-144741"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RequestAuthorityChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 59 · prototype

```
TFuture<FConcertReplication_ChangeAuthority_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RequestAuthorityChange(FConcertReplication_ChangeAuthority_Request Args)
```

[Разбор связанной реализации](symbols-0145.md#sym-144702)

<a id="sym-144742"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::QueryClientInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 60 · prototype

```
TFuture<FConcertReplication_QueryReplicationInfo_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::QueryClientInfo(FConcertReplication_QueryReplicationInfo_Request Args)
```

[Разбор связанной реализации](symbols-0145.md#sym-144704)

<a id="sym-144743"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ChangeStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 61 · prototype

```
TFuture<FConcertReplication_ChangeStream_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ChangeStream(FConcertReplication_ChangeStream_Request Args)
```

[Разбор связанной реализации](symbols-0145.md#sym-144706)

<a id="sym-144744"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ForEachClientOwnedObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 62 · prototype

```
EAuthorityEnumerationResult UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ForEachClientOwnedObject(TFunctionRef<EBreakBehavior (const FSoftObjectPath & Object,TSet<FGuid> && OwningStreams)> Callback) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144708)

<a id="sym-144745"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::GetClientOwnedStreamsForObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 63 · prototype

```
TSet<FGuid> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::GetClientOwnedStreamsForObject(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144710)

<a id="sym-144746"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::HasAuthorityOver

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 64 · prototype

```
bool UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::HasAuthorityOver(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144711)

<a id="sym-144747"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ForEachSyncControlledObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 65 · prototype

```
ESyncControlEnumerationResult UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ForEachSyncControlledObject(TFunctionRef<EBreakBehavior (const FConcertObjectInStreamID & Object)> Callback) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144712)

<a id="sym-144748"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::NumSyncControlledObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 66 · function

```
uint32 UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::NumSyncControlledObjects() const
```

Возвращает результат SyncControl.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает SyncControl.Num()
```

<a id="sym-144749"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::HasSyncControl

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 67 · function

```
bool UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::HasSyncControl(const FConcertObjectInStreamID & Object) const
```

Возвращает результат SyncControl.IsObjectAllowed с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает SyncControl.IsObjectAllowed(Object)
```

<a id="sym-144750"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ChangeMuteState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 68 · prototype

```
TFuture<FConcertReplication_ChangeMuteState_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ChangeMuteState(FConcertReplication_ChangeMuteState_Request)
```

[Разбор связанной реализации](symbols-0145.md#sym-144713)

<a id="sym-144751"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::QueryMuteState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 69 · prototype

```
TFuture<FConcertReplication_QueryMuteState_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::QueryMuteState(FConcertReplication_QueryMuteState_Request Request)
```

[Разбор связанной реализации](symbols-0145.md#sym-144715)

<a id="sym-144752"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RestoreContent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 70 · prototype

```
TFuture<FConcertReplication_RestoreContent_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RestoreContent(FConcertReplication_RestoreContent_Request Request)
```

[Разбор связанной реализации](symbols-0145.md#sym-144716)

<a id="sym-144753"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::PutClientState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 71 · prototype

```
TFuture<FConcertReplication_PutState_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::PutClientState(FConcertReplication_PutState_Request Request)
```

[Разбор связанной реализации](symbols-0145.md#sym-144776)

<a id="sym-144754"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::OnEnterState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 110 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::OnEnterState()
```

[Разбор связанной реализации](symbols-0145.md#sym-144719)

Комментарий исходника

```
~ Begin FReplicationManagerState Interface
```

<a id="sym-144755"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::Tick

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 123 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::Tick(IConcertClientSession & Session,float DeltaTime)
```

[Разбор связанной реализации](symbols-0145.md#sym-144720)

Комментарий исходника

```
Ticks this client.

This processes:
 - data that is to be sent
 - data that was received

The tasks have a time budget so that the frame rate remains stable.
It is configured in the project settings TODO: Add config
```

<a id="sym-144756"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::HandleChangeClientEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 126 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::HandleChangeClientEvent(const FConcertSessionContext & Context,const FConcertReplication_ChangeClientEvent & Event)
```

[Разбор связанной реализации](symbols-0145.md#sym-144778)

Комментарий исходника

```
Handle the server telling us that our state has changed.
```

<a id="sym-144757"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::PredictAndApplyStreamChangeRemovedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 129 · prototype

```
FChangeStreamPredictedChange UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::PredictAndApplyStreamChangeRemovedObjects(const FConcertReplication_ChangeStream_Request & Request)
```

[Разбор связанной реализации](symbols-0145.md#sym-144721)

Комментарий исходника

```
Changes the local state assuming that Request will succeed.
```

<a id="sym-144758"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RevertPredictedStreamChangeRemovedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 131 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RevertPredictedStreamChangeRemovedObjects(const FChangeStreamPredictedChange & PredictedChange)
```

[Разбор связанной реализации](symbols-0145.md#sym-144722)

Комментарий исходника

```
Reverts changes previously made by PredictStreamChangeRemovedObjects.
```

<a id="sym-144759"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::FinalizePredictedStreamChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 133 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::FinalizePredictedStreamChange(const FConcertReplication_ChangeStream_Request & StreamChange)
```

[Разбор связанной реализации](symbols-0145.md#sym-144723)

Комментарий исходника

```
Applies stream changes that we previously predicted using PredictStreamChangeRemovedObjects.
```

<a id="sym-144760"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectsAfterStreamChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 135 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectsAfterStreamChange(const FConcertReplication_ChangeStream_Request & Request)
```

[Разбор связанной реализации](symbols-0145.md#sym-144724)

Комментарий исходника

```
Updates replicated objects affected by the change request.
```

<a id="sym-144761"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ApplyAuthorityChangeRemovedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 138 · prototype

```
TMap<FSoftObjectPath,TArray<FGuid>> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::ApplyAuthorityChangeRemovedObjects(const FConcertReplication_ChangeAuthority_Request & Request)
```

[Разбор связанной реализации](symbols-0145.md#sym-144726)

Комментарий исходника

```
Changes the local state assuming that Request will succeed.
```

<a id="sym-144762"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RevertAuthorityChangeReleasedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 140 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::RevertAuthorityChangeReleasedObjects(const TMap<FSoftObjectPath,TArray<FGuid>> & PredictedChange)
```

[Разбор связанной реализации](symbols-0145.md#sym-144727)

Комментарий исходника

```
Reverts changes previously made by PredictAuthorityChangeReleasedObjects.
```

<a id="sym-144763"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::FinalizePredictedAuthorityChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 142 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::FinalizePredictedAuthorityChange(const FConcertReplication_ChangeAuthority_Request & AuthorityChange,const TMap<FSoftObjectPath,FConcertStreamArray> & RejectedObjects,const FConcertReplication_ChangeSyncControl & SyncControlChange)
```

[Разбор связанной реализации](symbols-0145.md#sym-144728)

Комментарий исходника

```
Applies authority changes that we previously predicted using PredictAuthorityChangeReleasedObjects.
```

<a id="sym-144764"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectsAfterAuthorityChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 144 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectsAfterAuthorityChange(const FConcertReplication_ChangeAuthority_Request & Request,const TMap<FSoftObjectPath,FConcertStreamArray> & RejectedObjects)
```

[Разбор связанной реализации](symbols-0145.md#sym-144729)

Комментарий исходника

```
Updates the objects which should be replicated after changing authority.
```

<a id="sym-144765"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectAfterServerSideChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 154 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::UpdateReplicatedObjectAfterServerSideChange(const FConcertQueriedClientInfo & NewState)
```

[Разбор связанной реализации](symbols-0145.md#sym-144731)

Комментарий исходника

```
Updates the objects which should be replicated after they have been reset to a completely new state (e.g. when restoring session content manually).
```

<a id="sym-144766"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::GetObjectFrequencySettings

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 157 · prototype

```
FConcertObjectReplicationSettings UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::GetObjectFrequencySettings(const FConcertReplicatedObjectId & Object) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144733)

Комментарий исходника

```
Callback to Sender for obtaining an object's frequency settings.
```

<a id="sym-144767"></a>

## UE::ConcertSyncClient::Replication::Broadcast

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected.h, строка 173 · prototype

```
OnPreAuthorityChangedDelegate. UE::ConcertSyncClient::Replication::Broadcast()
```

Реализация для этой записи пока не установлена.

<a id="sym-144768"></a>

## UE::ConcertSyncClient::Replication::Private::BuildDeltaStreamChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected_PutState.cpp, строка 23 · function

```
TOptional<FConcertReplication_ChangeStream_Request> UE::ConcertSyncClient::Replication::Private::BuildDeltaStreamChange(const FGuid & EndpointId,const TConstArrayView<FConcertReplicationStream> & Streams,const FConcertReplication_PutState_Request & Request)
```

AST · строки 23–39

```
29 Объявляет — const FConcertReplicationStreamArray* LocallyNewStreams = Request.NewStreams.Find(EndpointId);
30 Если (!LocallyNewStreams)
32   Возвращает {}
35 Объявляет — FConcertReplication_ChangeStream_Request StreamRequest;
36 Вызывает Algo::Transform(Streams, StreamRequest.StreamsToRemove, [](const FConcertReplicationStream& Stream){ return Stream.BaseDescription.Identifier; })
37 Записывает в StreamRequest.StreamsToAdd значение LocallyNewStreams->Streams
38 Возвращает StreamRequest
```

<a id="sym-144769"></a>

## UE::ConcertSyncClient::Replication::Private::BuildDeltaStreamChange::__anonbbdeda030102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected_PutState.cpp, строка 36 · function

```
UE::ConcertSyncClient::Replication::Private::BuildDeltaStreamChange::__anonbbdeda030102(const FConcertReplicationStream& Stream)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — []
36 Возвращает Stream.BaseDescription.Identifier
```

<a id="sym-144770"></a>

## UE::ConcertSyncClient::Replication::Private::BuildDeltaAuthorityChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected_PutState.cpp, строка 41 · function

```
TOptional<FConcertReplication_ChangeAuthority_Request> UE::ConcertSyncClient::Replication::Private::BuildDeltaAuthorityChange(const FGuid & EndpointId,const FConcertReplication_PutState_Request & Request)
```

AST · строки 41–55

```
43 Объявляет — const FConcertObjectInStreamArray* LocallyNewAuthority = Request.NewAuthorityState.Find(EndpointId);
44 Если (!LocallyNewAuthority)
46   Возвращает {}
49 Объявляет — FConcertReplication_ChangeAuthority_Request AuthorityRequest;
50 Перебор — for (const FConcertObjectInStreamID& ObjectId : LocallyNewAuthority->Objects)
52   Вызывает AuthorityRequest.TakeAuthority.FindOrAdd(ObjectId.Object).StreamIds.AddUnique(ObjectId.StreamId)
54 Возвращает AuthorityRequest
```

<a id="sym-144771"></a>

## UE::ConcertSyncClient::Replication::Private::BuildRetainedSyncControl

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected_PutState.cpp, строка 57 · function

```
FConcertReplication_ChangeSyncControl UE::ConcertSyncClient::Replication::Private::BuildRetainedSyncControl(const FGuid & EndpointId,const FLocalSyncControl & SyncControl,const FConcertReplication_PutState_Request & Request)
```

AST · строки 57–85

```
63 Объявляет — FConcertReplication_ChangeSyncControl RetainedSyncControl;
65 Объявляет — const FConcertObjectInStreamArray* LocallyNewAuthority = Request.NewAuthorityState.Find(EndpointId);
66 Если (!LocallyNewAuthority)
69   Вызывает SyncControl.EnumerateAllowedObjects([&RetainedSyncControl](const FConcertObjectInStreamID& ObjectId) { RetainedSyncControl.NewControlStates.Add(ObjectId, true); return EBreakBehavior::Continue; })
74   Возвращает RetainedSyncControl
77 Перебор — for (const FConcertObjectInStreamID& ObjectId : LocallyNewAuthority->Objects)
79   Если (SyncControl.IsObjectAllowed(ObjectId))
81     Вызывает RetainedSyncControl.NewControlStates.Add(ObjectId, true)
84 Возвращает RetainedSyncControl
```

<a id="sym-144772"></a>

## UE::ConcertSyncClient::Replication::Private::BuildRetainedSyncControl::__anonbbdeda030202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected_PutState.cpp, строка 70 · function

```
UE::ConcertSyncClient::Replication::Private::BuildRetainedSyncControl::__anonbbdeda030202(const FConcertObjectInStreamID& ObjectId)
```

Лямбда AST · строки 70–73

```
69 Захват лямбды — [&RetainedSyncControl]
71 Вызывает RetainedSyncControl.NewControlStates.Add(ObjectId, true)
72 Возвращает EBreakBehavior::Continue
```

<a id="sym-144773"></a>

## UE::ConcertSyncClient::Replication::Private::RemoveEntriesThatShouldNotBeRetained

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected_PutState.cpp, строка 87 · function

```
void UE::ConcertSyncClient::Replication::Private::RemoveEntriesThatShouldNotBeRetained(const FConcertReplication_ChangeSyncControl & ResponseSyncControl,const TConstArrayView<FConcertReplicationStream> & RegisteredStreams,FConcertReplication_ChangeSyncControl & OutRetainedSyncControl)
```

AST · строки 87–112

```
93 Цикл — for (auto It = OutRetainedSyncControl.NewControlStates.CreateIterator(); It; ++It)
95   Объявляет — const FConcertObjectInStreamID& ObjectId = It->Key;
97   Объявляет — const bool bIsOverridenByResponse = ResponseSyncControl.NewControlStates.Contains(ObjectId);
98   Объявляет — const bool bIsRegistered = RegisteredStreams.ContainsByPredicate([&ObjectId](const FConcertReplicationStream& Stream) { const bool bIsSameStream = Stream.BaseDescription.Identifier == ObjectId.StreamId; const bool bIsContainedInStream = Stream.BaseDescription.ReplicationMap.ReplicatedObjects.Contains(ObjectId.Object); return bIsSameStream && bIsContainedInStream; });
107   Если (bIsOverridenByResponse || !bIsRegistered)
109     Вызывает It.RemoveCurrent()
```

<a id="sym-144774"></a>

## UE::ConcertSyncClient::Replication::Private::RemoveEntriesThatShouldNotBeRetained::__anonbbdeda030302

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected_PutState.cpp, строка 99 · function

```
UE::ConcertSyncClient::Replication::Private::RemoveEntriesThatShouldNotBeRetained::__anonbbdeda030302(const FConcertReplicationStream& Stream)
```

Лямбда AST · строки 99–103

```
98 Захват лямбды — [&ObjectId]
100 Объявляет — const bool bIsSameStream = Stream.BaseDescription.Identifier == ObjectId.StreamId;
101 Объявляет — const bool bIsContainedInStream = Stream.BaseDescription.ReplicationMap.ReplicatedObjects.Contains(ObjectId.Object);
102 Возвращает bIsSameStream && bIsContainedInStream
```

<a id="sym-144775"></a>

## UE::ConcertSyncClient::Replication::Private::FPutStateChange::FPutStateChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected_PutState.cpp, строка 125 · function

```
UE::ConcertSyncClient::Replication::Private::FPutStateChange::FPutStateChange(const TConstArrayView<FConcertReplicationStream> & RegisteredStreams,FLocalSyncControl::FPredictedObjectRemoval PredictedMuteChange,const FLocalSyncControl & SyncControl,const FGuid & ClientId,const FConcertReplication_PutState_Request & Request)
```

AST · строки 125–136

```
132 Инициализирует — : StreamChange(BuildDeltaStreamChange(ClientId, RegisteredStreams, Request)) , AuthorityChange(BuildDeltaAuthorityChange(ClientId, Request)) , PredictedMuteChange(MoveTemp(PredictedMuteChange)) , RetainedSyncControl(BuildRetainedSyncControl(ClientId, SyncControl, Request))
136 Пустое тело функции.
```

<a id="sym-144776"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::PutClientState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected_PutState.cpp, строка 140 · function

```
TFuture<FConcertReplication_PutState_Response> UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::PutClientState(FConcertReplication_PutState_Request Request)
```

AST · строки 140–213

```
142 Объявляет — using namespace Private;
143 Если (!EnumHasAnyFlags(SessionFlags, EConcertSyncSessionFlags::ShouldEnableRemoteEditing))
145   Возвращает MakeFulfilledPromise<FConcertReplication_PutState_Response>(FConcertReplication_PutState_Response{ EConcertReplicationPutStateResponseCode::FeatureDisabled }).GetFuture()
150 Объявляет — const FGuid& ClientId = LiveSession->GetSessionClientEndpointId();
151 Объявляет — FLocalSyncControl::FPredictedObjectRemoval PredictedMuteChange = SyncControl.PredictAndApplyMuteChanges(Request.MuteChange);
152 Объявляет — FPutStateChange Change(RegisteredStreams, MoveTemp(PredictedMuteChange), SyncControl, ClientId, Request);
153 Если (Change.StreamChange)
155   Записывает в Change.StreamChangeToRevert значение PredictAndApplyStreamChangeRemovedObjects(*Change.StreamChange)
157 Если (Change.AuthorityChange)
159   Записывает в Change.AuthorityChangeToRevert значение ApplyAuthorityChangeRemovedObjects(*Change.AuthorityChange)
162 Вызывает LogNetworkMessage(CVarLogChangeClientsRequestsAndResponsesOnClient, Request)
163 Возвращает LiveSession->SendCustomRequest<FConcertReplication_PutState_Request, FConcertReplication_PutState_Response>(Request, LiveSession->GetSessionServerEndpointId()) .Next([WeakThis = TWeakPtr<FReplicationManagerState_Connected>(SharedThis(this)), Change = MoveTemp(Change)](FConcertReplication_PutState_Response&& Response) mutable { LogNetworkMessage(CVarLogChangeClientsRequestsAndResponsesOnClient, Response); const TSharedPtr<FReplicationManagerState_Connected> ThisPin = WeakThis.Pin(); if (!ThisPin) { return Response; } const bool bIsSuccess = Response.IsSuccess(); if (bIsSuccess) { // We treat PutState as a separate stream operation followed by an authority operation. // Applying the stream bit removes sync control... [2] if (Change.StreamChange) { ThisPin->FinalizePredictedStreamChange(*Change.StreamChange); } // [2]... but we need to add back sync control for those objects that we retained sync control over. // The server tells us which objects have changed sync control; those unchanged we must retain, so add them back now. RemoveEntriesThatShouldNotBeRetained(Response.SyncControl, ThisPin->RegisteredStreams, Change.RetainedSyncControl); ThisPin->SyncControl.ProcessSyncControlChange(Change.RetainedSyncControl); if (Change.AuthorityChange) { ThisPin->FinalizePredictedAuthorityChange(*Change.AuthorityChange, {}, Response.SyncControl); } } else { // [1]... and we may have to revert predictive changes if (Change.StreamChange) { ThisPin->RevertPredictedStreamChangeRemovedObjects(Change.StreamChangeToRevert); } if (Change.AuthorityChange) { ThisPin->RevertAuthorityChangeReleasedObjects(Change.AuthorityChangeToRevert); } ThisPin->SyncControl.ApplyOrRevertMuteResponse(Change.PredictedMuteChange, { .ErrorCode = EConcertReplicationMuteErrorCode::Rejected }); } const EConcertReplicationMuteErrorCode DummyMuteResponseCode = bIsSuccess ? EConcertReplicationMuteErrorCode::Accepted : EConcertReplicationMuteErrorCode::Rejected; ThisPin->SyncControl.ApplyOrRevertMuteResponse(Change.PredictedMuteChange, { .ErrorCode = DummyMuteResponseCode }); return Response; })
```

<a id="sym-144777"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::PutClientState::__anonbbdeda030402

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected_PutState.cpp, строка 165 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::PutClientState::__anonbbdeda030402(FConcertReplication_PutState_Response&& Response)
```

Лямбда AST · строки 165–212

```
164 Захват лямбды — [WeakThis = TWeakPtr<FReplicationManagerState_Connected>(SharedThis(this)), Change = MoveTemp(Change)]
166 Вызывает LogNetworkMessage(CVarLogChangeClientsRequestsAndResponsesOnClient, Response)
167 Объявляет — const TSharedPtr<FReplicationManagerState_Connected> ThisPin = WeakThis.Pin();
168 Если (!ThisPin)
170   Возвращает Response
173 Объявляет — const bool bIsSuccess = Response.IsSuccess();
174 Если (bIsSuccess)
178   Если (Change.StreamChange)
180     Вызывает ThisPin->FinalizePredictedStreamChange(*Change.StreamChange)
185   Вызывает RemoveEntriesThatShouldNotBeRetained(Response.SyncControl, ThisPin->RegisteredStreams, Change.RetainedSyncControl)
186   Вызывает ThisPin->SyncControl.ProcessSyncControlChange(Change.RetainedSyncControl)
188   Если (Change.AuthorityChange)
190     Вызывает ThisPin->FinalizePredictedAuthorityChange(*Change.AuthorityChange, {}, Response.SyncControl)
193 Иначе
196   Если (Change.StreamChange)
198     Вызывает ThisPin->RevertPredictedStreamChangeRemovedObjects(Change.StreamChangeToRevert)
200   Если (Change.AuthorityChange)
202     Вызывает ThisPin->RevertAuthorityChangeReleasedObjects(Change.AuthorityChangeToRevert)
205   Вызывает ThisPin->SyncControl.ApplyOrRevertMuteResponse(Change.PredictedMuteChange, { .ErrorCode = EConcertReplicationMuteErrorCode::Rejected })
208 Объявляет — const EConcertReplicationMuteErrorCode DummyMuteResponseCode = bIsSuccess ? EConcertReplicationMuteErrorCode::Accepted : EConcertReplicationMuteErrorCode::Rejected;
209 Вызывает ThisPin->SyncControl.ApplyOrRevertMuteResponse(Change.PredictedMuteChange, { .ErrorCode = DummyMuteResponseCode })
211 Возвращает Response
```

<a id="sym-144778"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::HandleChangeClientEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Connected_PutState.cpp, строка 215 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Connected::HandleChangeClientEvent(const FConcertSessionContext & Context,const FConcertReplication_ChangeClientEvent & Event)
```

AST с фрагментами · строки 215–238

```
217 Вызывает LogNetworkMessage(CVarLogChangeClientEventsOnClient, Event)
220 Если (!ensure(Context.SourceEndpointId == LiveSession->GetSessionServerEndpointId()))
222   Вызывает UE_LOGF(LogConcert, Warning, "The FConcertReplication_ChangeClientEvent is only supposed to be sent by the server.")
226 Объявляет — const FRemoteEditEvent EditEvent { Event.Reason, Event.ChangeData };
227 Вызывает OnPreRemoteEditAppliedDelegate.Broadcast(EditEvent)
229 Объявляет — const FConcertReplication_ChangeStream_Request& StreamChange = Event.ChangeData.StreamChange;
230 Вызывает PredictAndApplyStreamChangeRemovedObjects(StreamChange)
231 Вызывает FinalizePredictedStreamChange(StreamChange)
233 Объявляет — const FConcertReplication_ChangeAuthority_Request& AuthorityChange = Event.ChangeData.AuthorityChange;
234 Вызывает ApplyAuthorityChangeRemovedObjects(AuthorityChange)
235 Вызывает FinalizePredictedAuthorityChange(AuthorityChange, {}, Event.ChangeData.SyncControlChange)
237 Вызывает OnPostRemoteEditAppliedDelegate.Broadcast(EditEvent)
```

<a id="sym-144779"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Disconnected::FReplicationManagerState_Disconnected

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Disconnected.cpp, строка 18 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Disconnected::FReplicationManagerState_Disconnected(TSharedRef<IConcertClientSession> LiveSession,IConcertClientReplicationBridge & ReplicationBridge,FReplicationManager & Owner,EConcertSyncSessionFlags SessionFlags)
```

AST · строки 18–28

```
24 Инициализирует — : FReplicationManagerState(Owner) , LiveSession(MoveTemp(LiveSession)) , ReplicationBridge(ReplicationBridge) , SessionFlags(SessionFlags)
28 Пустое тело функции.
```

<a id="sym-144780"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Disconnected::JoinReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Disconnected.cpp, строка 30 · function

```
TFuture<FJoinReplicatedSessionResult> UE::ConcertSyncClient::Replication::FReplicationManagerState_Disconnected::JoinReplicationSession(FJoinReplicatedSessionArgs Args)
```

AST · строки 30–41

```
32 Если (CVarSimulateJoinTimeouts.GetValueOnGameThread())
34   Возвращает MakeFulfilledPromise<FJoinReplicatedSessionResult>(FJoinReplicatedSessionResult{ EJoinReplicationErrorCode::NetworkError }).GetFuture()
37 Объявляет — TPromise<FJoinReplicatedSessionResult> JoinPromise;
38 Объявляет — TFuture<FJoinReplicatedSessionResult> JoinFuture = JoinPromise.GetFuture();
39 Вызывает ChangeState(MakeShared<FReplicationManagerState_Handshaking>(MoveTemp(Args), MoveTemp(JoinPromise), LiveSession, ReplicationBridge, GetOwner(), SessionFlags))
40 Возвращает JoinFuture
```

<a id="sym-144781"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Disconnected::LeaveReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Disconnected.cpp, строка 43 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Disconnected::LeaveReplicationSession()
```

Передаёт управление UE_LOGF с аргументами LogConcert, Warning, "LeaveReplicationSession: Already disconnected.". Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает UE_LOGF(LogConcert, Warning, "LeaveReplicationSession: Already disconnected.")
```

<a id="sym-144782"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Disconnected::FReplicationManagerState_Disconnected

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Disconnected.h, строка 18 · prototype

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Disconnected::FReplicationManagerState_Disconnected(TSharedRef<IConcertClientSession> LiveSession,IConcertClientReplicationBridge & ReplicationBridge UE_LIFETIMEBOUND,FReplicationManager & Owner UE_LIFETIMEBOUND,EConcertSyncSessionFlags SessionFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-144783"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Disconnected::JoinReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Disconnected.h, строка 26 · prototype

```
TFuture<FJoinReplicatedSessionResult> UE::ConcertSyncClient::Replication::FReplicationManagerState_Disconnected::JoinReplicationSession(FJoinReplicatedSessionArgs Args)
```

[Разбор связанной реализации](symbols-0145.md#sym-144780)

Комментарий исходника

```
~ Begin IConcertClientReplicationManager Interface
```

<a id="sym-144784"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Disconnected::LeaveReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Disconnected.h, строка 27 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Disconnected::LeaveReplicationSession()
```

[Разбор связанной реализации](symbols-0145.md#sym-144781)

<a id="sym-144785"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Disconnected::CanJoin

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Disconnected.h, строка 28 · function

```
bool UE::ConcertSyncClient::Replication::FReplicationManagerState_Disconnected::CanJoin()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-144786"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Disconnected::IsConnectedToReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Disconnected.h, строка 29 · function

```
bool UE::ConcertSyncClient::Replication::FReplicationManagerState_Disconnected::IsConnectedToReplicationSession()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-144787"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::FReplicationManagerState_Handshaking

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Handshaking.cpp, строка 14 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::FReplicationManagerState_Handshaking(FJoinReplicatedSessionArgs RequestArgs,TPromise<FJoinReplicatedSessionResult> JoinSessionPromise,TSharedRef<IConcertClientSession> LiveSession,IConcertClientReplicationBridge & ReplicationBridge,FReplicationManager & Owner,EConcertSyncSessionFlags SessionFlags)
```

AST · строки 14–28

```
22 Инициализирует — : FReplicationManagerState(Owner) , RequestArgs(MoveTemp(RequestArgs)) , JoinSessionPromise(MoveTemp(JoinSessionPromise)) , LiveSession(MoveTemp(LiveSession)) , ReplicationBridge(ReplicationBridge) , SessionFlags(SessionFlags)
28 Пустое тело функции.
```

<a id="sym-144788"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::~FReplicationManagerState_Handshaking

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Handshaking.cpp, строка 30 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::~FReplicationManagerState_Handshaking()
```

AST · строки 30–36

```
32 Если (!bFulfilledPromise)
34   Вызывает JoinSessionPromise.EmplaceValue(FJoinReplicatedSessionResult{ EJoinReplicationErrorCode::Cancelled })
```

<a id="sym-144789"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::JoinReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Handshaking.cpp, строка 38 · function

```
TFuture<FJoinReplicatedSessionResult> UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::JoinReplicationSession(FJoinReplicatedSessionArgs Args)
```

AST · строки 38–41

```
40 Возвращает MakeFulfilledPromise<FJoinReplicatedSessionResult>(FJoinReplicatedSessionResult{ EJoinReplicationErrorCode::AlreadyInProgress }).GetFuture()
```

<a id="sym-144790"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::LeaveReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Handshaking.cpp, строка 43 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::LeaveReplicationSession()
```

AST · строки 43–48

```
46 Вызывает LiveSession->SendCustomEvent(FConcertReplication_LeaveEvent{}, LiveSession->GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
47 Вызывает ReturnToDisconnectedState()
```

<a id="sym-144791"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::OnEnterState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Handshaking.cpp, строка 50 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::OnEnterState()
```

AST · строки 50–80

```
52 Объявляет — const FConcertReplication_Join_Request Request{ RequestArgs.Streams };
53 Вызывает LiveSession->SendCustomRequest<FConcertReplication_Join_Request, FConcertReplication_Join_Response>(Request, LiveSession->GetSessionServerEndpointId()) .Next([WeakThis = TWeakPtr<FReplicationManagerState_Handshaking>(SharedThis(this))](const FConcertReplication_Join_Response& Response) { // If we're still in the same state, this is valid. If we've left the state, this is invalid. const TSharedPtr<FReplicationManagerState_Handshaking> This = WeakThis.Pin(); const bool bHasLeftState = !This.IsValid(); if (bHasLeftState) { return; } if (Response.JoinErrorCode == EJoinReplicationErrorCode::Success) { This->ChangeState( MakeShared<FReplicationManagerState_Connected>( This->LiveSession, This->ReplicationBridge, This->GetOwner(), This->SessionFlags, MoveTemp(This->RequestArgs.Streams), Response.SyncControl ) ); } else { This->ReturnToDisconnectedState(); } This->bFulfilledPromise = true; This->JoinSessionPromise.EmplaceValue(Response.JoinErrorCode, Response.DetailedErrorMessage); })
```

<a id="sym-144792"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::OnEnterState::__anon4c7171770102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Handshaking.cpp, строка 55 · function

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::OnEnterState::__anon4c7171770102(const FConcertReplication_Join_Response& Response)
```

Лямбда AST · строки 55–79

```
54 Захват лямбды — [WeakThis = TWeakPtr<FReplicationManagerState_Handshaking>(SharedThis(this))]
57 Объявляет — const TSharedPtr<FReplicationManagerState_Handshaking> This = WeakThis.Pin();
58 Объявляет — const bool bHasLeftState = !This.IsValid();
59 Если (bHasLeftState)
61   Завершает вызов без значения
64 Если (Response.JoinErrorCode == EJoinReplicationErrorCode::Success)
66   Вызывает This->ChangeState( MakeShared<FReplicationManagerState_Connected>( This->LiveSession, This->ReplicationBridge, This->GetOwner(), This->SessionFlags, MoveTemp(This->RequestArgs.Streams), Response.SyncControl ) )
72 Иначе
74   Вызывает This->ReturnToDisconnectedState()
77 Записывает в This->bFulfilledPromise значение true
78 Вызывает This->JoinSessionPromise.EmplaceValue(Response.JoinErrorCode, Response.DetailedErrorMessage)
```

<a id="sym-144793"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::ReturnToDisconnectedState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Handshaking.cpp, строка 82 · function

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::ReturnToDisconnectedState()
```

AST · строки 82–87

```
84 Вызывает ChangeState( MakeShared<FReplicationManagerState_Disconnected>(LiveSession, ReplicationBridge, GetOwner(), SessionFlags) )
```

<a id="sym-144794"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::FReplicationManagerState_Handshaking

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Handshaking.h, строка 18 · prototype

```
UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::FReplicationManagerState_Handshaking(FJoinReplicatedSessionArgs RequestArgs,TPromise<FJoinReplicatedSessionResult> JoinSessionPromise,TSharedRef<IConcertClientSession> LiveSession,IConcertClientReplicationBridge & ReplicationBridge UE_LIFETIMEBOUND,FReplicationManager & Owner UE_LIFETIMEBOUND,EConcertSyncSessionFlags SessionFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-144795"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::JoinReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Handshaking.h, строка 29 · prototype

```
TFuture<FJoinReplicatedSessionResult> UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::JoinReplicationSession(FJoinReplicatedSessionArgs Args)
```

[Разбор связанной реализации](symbols-0145.md#sym-144789)

Комментарий исходника

```
~ Begin IConcertClientReplicationManager Interface
```

<a id="sym-144796"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::LeaveReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Handshaking.h, строка 30 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::LeaveReplicationSession()
```

[Разбор связанной реализации](symbols-0145.md#sym-144790)

<a id="sym-144797"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::CanJoin

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Handshaking.h, строка 31 · function

```
bool UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::CanJoin()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-144798"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::IsConnectedToReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Handshaking.h, строка 32 · function

```
bool UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::IsConnectedToReplicationSession()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-144799"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::OnEnterState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Handshaking.h, строка 51 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::OnEnterState()
```

[Разбор связанной реализации](symbols-0145.md#sym-144791)

Комментарий исходника

```
~ Begin FReplicationManagerState Interface
```

<a id="sym-144800"></a>

## UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::ReturnToDisconnectedState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/ReplicationManagerState_Handshaking.h, строка 54 · prototype

```
void UE::ConcertSyncClient::Replication::FReplicationManagerState_Handshaking::ReturnToDisconnectedState()
```

[Разбор связанной реализации](symbols-0145.md#sym-144793)

<a id="sym-144801"></a>

## UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthorityGeneric

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 23 · prototype

```
requires std::is_invocable_r_v<const TArray<FGuid> &,TProjectStreamArray,const TStreamArrayType &> TMap<FSoftObjectPath,TArray<FGuid>> UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthorityGeneric(FClientReplicationDataCollector & ReplicationDataSource,const TMap<FSoftObjectPath,TStreamArrayType> & ObjectsToRemove,TProjectStreamArray && Project)
```

[Разбор связанной реализации](symbols-0145.md#sym-144807)

Комментарий исходника

```
Removes ObjectsToRemove and returns the authority that was actually removed, possibly to be reverted later.
```

<a id="sym-144802"></a>

## UE::ConcertSyncClient::Replication::HasAuthorityChangesGeneric

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 31 · prototype

```
requires std::is_invocable_r_v<const TArray<FGuid> &,TProjectStreamArray,const TStreamArrayType &> bool UE::ConcertSyncClient::Replication::HasAuthorityChangesGeneric(FClientReplicationDataCollector & ReplicationDataSource,const TMap<FSoftObjectPath,TStreamArrayType> & ObjectsToRemove,TProjectStreamArray && Project)
```

[Разбор связанной реализации](symbols-0145.md#sym-144809)

Комментарий исходника

```
@return Whether RemoveObjectsAndTrackRemovedAuthority would make any changes. This is useful for avoiding broadcasting change events.
```

<a id="sym-144803"></a>

## UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthority

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 38 · prototype

```
TMap<FSoftObjectPath,TArray<FGuid>> UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthority(FClientReplicationDataCollector & ReplicationDataSource,const TMap<FSoftObjectPath,FConcertStreamArray> & ObjectsToRemove)
```

[Разбор связанной реализации](symbols-0145.md#sym-144812)

Комментарий исходника

```
Inline version for FConcertStreamArray & TArray<FGuid>
```

<a id="sym-144804"></a>

## UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthority

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 41 · prototype

```
TMap<FSoftObjectPath,TArray<FGuid>> UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthority(FClientReplicationDataCollector & ReplicationDataSource,const TMap<FSoftObjectPath,TArray<FGuid>> & ObjectsToRemove)
```

[Разбор связанной реализации](symbols-0145.md#sym-144814)

<a id="sym-144805"></a>

## UE::ConcertSyncClient::Replication::HasAuthorityChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 44 · prototype

```
bool UE::ConcertSyncClient::Replication::HasAuthorityChanges(FClientReplicationDataCollector & ReplicationDataSource,const TMap<FSoftObjectPath,TArray<FGuid>> & ObjectsToRemove)
```

[Разбор связанной реализации](symbols-0145.md#sym-144816)

<a id="sym-144806"></a>

## UE::ConcertSyncClient::Replication::HasAuthorityChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 45 · prototype

```
bool UE::ConcertSyncClient::Replication::HasAuthorityChanges(FClientReplicationDataCollector & ReplicationDataSource,const TMap<FSoftObjectPath,FConcertStreamArray> & ObjectsToRemove)
```

[Разбор связанной реализации](symbols-0145.md#sym-144818)

<a id="sym-144807"></a>

## UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthorityGeneric

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 52 · function

```
requires std::is_invocable_r_v<const TArray<FGuid> &,TProjectStreamArray,const TStreamArrayType &> TMap<FSoftObjectPath,TArray<FGuid>> UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthorityGeneric(FClientReplicationDataCollector & ReplicationDataSource,const TMap<FSoftObjectPath,TStreamArrayType> & ObjectsToRemove,TProjectStreamArray && Project)
```

AST · строки 52–75

```
58 Объявляет — TMap<FSoftObjectPath, TArray<FGuid>> RevertedContent;
59 Перебор — for (const TPair<FSoftObjectPath, TStreamArrayType>& ReleaseAuthority : ObjectsToRemove)
61   Объявляет — const FSoftObjectPath& ObjectPath = ReleaseAuthority.Key;
62   Объявляет — const TArray<FGuid>& StreamsToRemove = Project(ReleaseAuthority.Value);
65   Объявляет — TArray<FGuid> StreamsActuallyRemoved = ReplicationDataSource.GetStreamsOwningObject(ObjectPath);
66   Вызывает StreamsActuallyRemoved.SetNum(Algo::RemoveIf(StreamsActuallyRemoved, [&StreamsToRemove](const FGuid& StreamId) { return !StreamsToRemove.Contains(StreamId); }))
70   Вызывает RevertedContent.Add(ObjectPath, StreamsActuallyRemoved)
72   Вызывает ReplicationDataSource.RemoveReplicatedObjectStreams(ObjectPath, StreamsToRemove)
74 Возвращает RevertedContent
```

<a id="sym-144808"></a>

## UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthorityGeneric::__anonf6297a570102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 67 · function

```
UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthorityGeneric::__anonf6297a570102(const FGuid& StreamId)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [&StreamsToRemove]
68 Возвращает !StreamsToRemove.Contains(StreamId)
```

<a id="sym-144809"></a>

## UE::ConcertSyncClient::Replication::HasAuthorityChangesGeneric

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 79 · function

```
requires std::is_invocable_r_v<const TArray<FGuid> &,TProjectStreamArray,const TStreamArrayType &> bool UE::ConcertSyncClient::Replication::HasAuthorityChangesGeneric(FClientReplicationDataCollector & ReplicationDataSource,const TMap<FSoftObjectPath,TStreamArrayType> & ObjectsToRemove,TProjectStreamArray && Project)
```

AST · строки 79–93

```
85 Возвращает Algo::AnyOf(ObjectsToRemove, [&ReplicationDataSource, &Project](const TPair<FSoftObjectPath, TStreamArrayType>& Pair) { const FSoftObjectPath& ObjectPath = Pair.Key; return Algo::AnyOf(Project(Pair.Value), [&ObjectPath, &ReplicationDataSource](const FGuid& StreamId) { return ReplicationDataSource.OwnsObjectInStream(ObjectPath, StreamId); }); })
```

<a id="sym-144810"></a>

## UE::ConcertSyncClient::Replication::HasAuthorityChangesGeneric::__anonf6297a570202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 86 · function

```
UE::ConcertSyncClient::Replication::HasAuthorityChangesGeneric::__anonf6297a570202(const TPair<FSoftObjectPath, TStreamArrayType>& Pair)
```

Лямбда AST · строки 86–92

```
85 Захват лямбды — [&ReplicationDataSource, &Project]
87 Объявляет — const FSoftObjectPath& ObjectPath = Pair.Key;
88 Возвращает Algo::AnyOf(Project(Pair.Value), [&ObjectPath, &ReplicationDataSource](const FGuid& StreamId) { return ReplicationDataSource.OwnsObjectInStream(ObjectPath, StreamId); })
```

<a id="sym-144811"></a>

## UE::ConcertSyncClient::Replication::HasAuthorityChangesGeneric::__anonf6297a570202::__anonf6297a570302

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 89 · function

```
UE::ConcertSyncClient::Replication::HasAuthorityChangesGeneric::__anonf6297a570202::__anonf6297a570302(const FGuid& StreamId)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [&ObjectPath, &ReplicationDataSource]
90 Возвращает ReplicationDataSource.OwnsObjectInStream(ObjectPath, StreamId)
```

<a id="sym-144812"></a>

## UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthority

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 95 · function

```
TMap<FSoftObjectPath,TArray<FGuid>> UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthority(FClientReplicationDataCollector & ReplicationDataSource,const TMap<FSoftObjectPath,FConcertStreamArray> & ObjectsToRemove)
```

AST · строки 95–104

```
100 Возвращает RemoveObjectsAndTrackRemovedAuthorityGeneric<FConcertStreamArray>( ReplicationDataSource, ObjectsToRemove, [](const FConcertStreamArray& StreamArray)-> const TArray<FGuid>& { return StreamArray.StreamIds; } )
```

<a id="sym-144813"></a>

## UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthority::__anonf6297a570402

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 102 · function

```
const TArray<FGuid> & UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthority::__anonf6297a570402(const FConcertStreamArray& StreamArray)
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — []
102 Возвращает StreamArray.StreamIds
```

<a id="sym-144814"></a>

## UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthority

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 106 · function

```
TMap<FSoftObjectPath,TArray<FGuid>> UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthority(FClientReplicationDataCollector & ReplicationDataSource,const TMap<FSoftObjectPath,TArray<FGuid>> & ObjectsToRemove)
```

AST · строки 106–115

```
111 Возвращает RemoveObjectsAndTrackRemovedAuthorityGeneric<TArray<FGuid>>( ReplicationDataSource, ObjectsToRemove, [](const TArray<FGuid>& StreamArray)-> const TArray<FGuid>& { return StreamArray; } )
```

<a id="sym-144815"></a>

## UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthority::__anonf6297a570502

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 113 · function

```
const TArray<FGuid> & UE::ConcertSyncClient::Replication::RemoveObjectsAndTrackRemovedAuthority::__anonf6297a570502(const TArray<FGuid>& StreamArray)
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — []
113 Возвращает StreamArray
```

<a id="sym-144816"></a>

## UE::ConcertSyncClient::Replication::HasAuthorityChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 117 · function

```
bool UE::ConcertSyncClient::Replication::HasAuthorityChanges(FClientReplicationDataCollector & ReplicationDataSource,const TMap<FSoftObjectPath,TArray<FGuid>> & ObjectsToRemove)
```

AST · строки 117–122

```
119 Возвращает HasAuthorityChangesGeneric<TArray<FGuid>>(ReplicationDataSource, ObjectsToRemove, [](const TArray<FGuid>& StreamArray)-> const TArray<FGuid>& { return StreamArray; } )
```

<a id="sym-144817"></a>

## UE::ConcertSyncClient::Replication::HasAuthorityChanges::__anonf6297a570602

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 120 · function

```
const TArray<FGuid> & UE::ConcertSyncClient::Replication::HasAuthorityChanges::__anonf6297a570602(const TArray<FGuid>& StreamArray)
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — []
120 Возвращает StreamArray
```

<a id="sym-144818"></a>

## UE::ConcertSyncClient::Replication::HasAuthorityChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 124 · function

```
bool UE::ConcertSyncClient::Replication::HasAuthorityChanges(FClientReplicationDataCollector & ReplicationDataSource,const TMap<FSoftObjectPath,FConcertStreamArray> & ObjectsToRemove)
```

AST · строки 124–129

```
126 Возвращает HasAuthorityChangesGeneric<FConcertStreamArray>(ReplicationDataSource, ObjectsToRemove, [](const FConcertStreamArray& StreamArray)-> const TArray<FGuid>& { return StreamArray.StreamIds; } )
```

<a id="sym-144819"></a>

## UE::ConcertSyncClient::Replication::HasAuthorityChanges::__anonf6297a570702

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/AuthorityRemovalPrediction.h, строка 127 · function

```
const TArray<FGuid> & UE::ConcertSyncClient::Replication::HasAuthorityChanges::__anonf6297a570702(const FConcertStreamArray& StreamArray)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — []
127 Возвращает StreamArray.StreamIds
```

<a id="sym-144820"></a>

## UE::ConcertSyncClient::Replication::AreStreamsEquivalent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/ContentComparisionUtils.cpp, строка 11 · function

```
bool UE::ConcertSyncClient::Replication::AreStreamsEquivalent(TConstArrayView<FConcertBaseStreamInfo> NewStreams,TConstArrayView<FConcertReplicationStream> RegisteredStreams)
```

AST · строки 11–38

```
13 Если (NewStreams.Num() != RegisteredStreams.Num())
15   Возвращает false
18 Цикл — for (int32 i = 0; i < NewStreams.Num(); i++)
20   Объявляет — const FConcertBaseStreamInfo& NewStream = NewStreams[i];
21   Объявляет — const FGuid& StreamId = NewStream.Identifier;
22   Объявляет — const FConcertReplicationStream* StreamInfo = RegisteredStreams.FindByPredicate([&StreamId](const FConcertReplicationStream& Stream) { return Stream.BaseDescription.Identifier == StreamId; });
26   Если (!StreamInfo)
28     Возвращает false
31   Если (NewStream != StreamInfo->BaseDescription)
33     Возвращает false
37 Возвращает true
```

<a id="sym-144821"></a>

## UE::ConcertSyncClient::Replication::AreStreamsEquivalent::__anon9de7c7520102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/ContentComparisionUtils.cpp, строка 23 · function

```
UE::ConcertSyncClient::Replication::AreStreamsEquivalent::__anon9de7c7520102(const FConcertReplicationStream& Stream)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — [&StreamId]
24 Возвращает Stream.BaseDescription.Identifier == StreamId
```

<a id="sym-144822"></a>

## UE::ConcertSyncClient::Replication::IsAuthorityEquivalent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/ContentComparisionUtils.cpp, строка 40 · function

```
bool UE::ConcertSyncClient::Replication::IsAuthorityEquivalent(TConstArrayView<FConcertAuthorityClientInfo> NewAuthority,const FClientReplicationDataCollector & Replicator)
```

AST · строки 40–68

```
42 Объявляет — bool bIsEquivalent = true;
45 Перебор — for (const FConcertAuthorityClientInfo& Authority : NewAuthority)
47   Перебор — for (const FSoftObjectPath& ObjectPath : Authority.AuthoredObjects)
49     Если (!Replicator.OwnsObjectInStream(ObjectPath, Authority.StreamId))
51       Возвращает false
57 Вызывает Replicator.ForEachOwnedObjectAndStream([&NewAuthority, &bIsEquivalent](const FSoftObjectPath& ReplicatedObject, const FGuid& StreamId) { const FConcertAuthorityClientInfo* ClientInfo = NewAuthority.FindByPredicate([&StreamId](const FConcertAuthorityClientInfo& Info) { return Info.StreamId == StreamId; }); bIsEquivalent &= ClientInfo && ClientInfo->AuthoredObjects.Contains(ReplicatedObject); return bIsEquivalent ? EBreakBehavior::Continue : EBreakBehavior::Break; })
67 Возвращает bIsEquivalent
```

<a id="sym-144823"></a>

## UE::ConcertSyncClient::Replication::IsAuthorityEquivalent::__anon9de7c7520202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/ContentComparisionUtils.cpp, строка 58 · function

```
UE::ConcertSyncClient::Replication::IsAuthorityEquivalent::__anon9de7c7520202(const FSoftObjectPath& ReplicatedObject, const FGuid& StreamId)
```

Лямбда AST · строки 58–65

```
57 Захват лямбды — [&NewAuthority, &bIsEquivalent]
59 Объявляет — const FConcertAuthorityClientInfo* ClientInfo = NewAuthority.FindByPredicate([&StreamId](const FConcertAuthorityClientInfo& Info) { return Info.StreamId == StreamId; });
63 Обновляет bIsEquivalent операцией &= с ClientInfo && ClientInfo->AuthoredObjects.Contains(ReplicatedObject)
64 Возвращает bIsEquivalent ? EBreakBehavior::Continue : EBreakBehavior::Break
```

<a id="sym-144824"></a>

## UE::ConcertSyncClient::Replication::IsAuthorityEquivalent::__anon9de7c7520202::__anon9de7c7520302

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/ContentComparisionUtils.cpp, строка 60 · function

```
UE::ConcertSyncClient::Replication::IsAuthorityEquivalent::__anon9de7c7520202::__anon9de7c7520302(const FConcertAuthorityClientInfo& Info)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [&StreamId]
61 Возвращает Info.StreamId == StreamId
```

<a id="sym-144825"></a>

## UE::ConcertSyncClient::Replication::AreStreamsEquivalent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/ContentComparisionUtils.h, строка 16 · prototype

```
bool UE::ConcertSyncClient::Replication::AreStreamsEquivalent(TConstArrayView<FConcertBaseStreamInfo> NewStreams,TConstArrayView<FConcertReplicationStream> RegisteredStreams)
```

[Разбор связанной реализации](symbols-0145.md#sym-144820)

Комментарий исходника

```
@return Whether NewStreams would change nothing about RegisteredStreams if replaced.
```

<a id="sym-144826"></a>

## UE::ConcertSyncClient::Replication::IsAuthorityEquivalent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/ContentComparisionUtils.h, строка 19 · prototype

```
bool UE::ConcertSyncClient::Replication::IsAuthorityEquivalent(TConstArrayView<FConcertAuthorityClientInfo> NewAuthority,const FClientReplicationDataCollector & Replicator)
```

[Разбор связанной реализации](symbols-0145.md#sym-144822)

Комментарий исходника

```
@return Whether assigning NewAuthority to Replicator would change any authority.
```

<a id="sym-144827"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::FLocalSyncControl

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 27 · function

```
UE::ConcertSyncClient::Replication::FLocalSyncControl::FLocalSyncControl(IConcertSession & InSession UE_LIFETIMEBOUND)
```

AST · строки 27–31

```
28 Инициализирует — : Session(InSession)
30 Вызывает Session.RegisterCustomEventHandler<FConcertReplication_ChangeSyncControl>(this, &FLocalSyncControl::OnChangeSyncControl)
```

<a id="sym-144828"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::~FLocalSyncControl

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 33 · function

```
UE::ConcertSyncClient::Replication::FLocalSyncControl::~FLocalSyncControl()
```

AST · строки 33–36

```
35 Вызывает Session.UnregisterCustomEventHandler<FConcertReplication_ChangeSyncControl>(this)
```

<a id="sym-144829"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::ProcessSyncControlChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 46 · function

```
void UE::ConcertSyncClient::Replication::FLocalSyncControl::ProcessSyncControlChange(const FConcertReplication_ChangeSyncControl & Event)
```

AST · строки 46–51

```
48 Вызывает OnPreSyncControlChangedDelegate.Broadcast()
49 Вызывает AppendChanges(Event)
50 Вызывает OnPostSyncControlChangedDelegate.Broadcast()
```

<a id="sym-144830"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::ProcessAuthorityChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 54 · function

```
void UE::ConcertSyncClient::Replication::FLocalSyncControl::ProcessAuthorityChange(const FConcertReplication_ChangeAuthority_Request & Request,const FConcertReplication_ChangeSyncControl & Response)
```

AST · строки 54–59

```
56 Вызывает OnPreSyncControlChangedDelegate.Broadcast()
57 Вызывает AppendAuthorityChange(Request, Response)
58 Вызывает OnPostSyncControlChangedDelegate.Broadcast()
```

<a id="sym-144831"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::ProcessStreamChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 65 · function

```
void UE::ConcertSyncClient::Replication::FLocalSyncControl::ProcessStreamChange(const FConcertReplication_ChangeStream_Request & Request)
```

AST · строки 65–70

```
67 Вызывает OnPreSyncControlChangedDelegate.Broadcast()
68 Вызывает AppendStreamChange(Request)
69 Вызывает OnPostSyncControlChangedDelegate.Broadcast()
```

<a id="sym-144832"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::PredictAndApplyMuteChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 76 · function

```
FPredictedObjectRemoval UE::ConcertSyncClient::Replication::FLocalSyncControl::PredictAndApplyMuteChanges(const FConcertReplication_ChangeMuteState_Request & Request)
```

AST · строки 76–93

```
78 Объявляет — bool bMadeChange = false;
79 Объявляет — FPredictedObjectRemoval Predicition = Detail::PredictAndApplyMuteChanges(Request, [this, &bMadeChange](const FConcertObjectInStreamID&) { if (!bMadeChange) { OnPreSyncControlChangedDelegate.Broadcast(); } bMadeChange = true; });
87 Если (bMadeChange)
89   Вызывает OnPostSyncControlChangedDelegate.Broadcast()
92 Возвращает Predicition
```

<a id="sym-144833"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::PredictAndApplyMuteChanges::__anonae24fa300102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 80 · function

```
UE::ConcertSyncClient::Replication::FLocalSyncControl::PredictAndApplyMuteChanges::__anonae24fa300102(const FConcertObjectInStreamID&)
```

Лямбда AST · строки 80–86

```
79 Захват лямбды — [this, &bMadeChange]
81 Если (!bMadeChange)
83   Вызывает OnPreSyncControlChangedDelegate.Broadcast()
85 Записывает в bMadeChange значение true
```

<a id="sym-144834"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::ApplyOrRevertMuteResponse

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 96 · function

```
void UE::ConcertSyncClient::Replication::FLocalSyncControl::ApplyOrRevertMuteResponse(const FPredictedObjectRemoval & RemovedByRequest,const FConcertReplication_ChangeMuteState_Response & Response)
```

AST · строки 96–111

```
98 Объявляет — bool bMadeChange = false;
99 Вызывает Detail::ApplyOrRevertMuteResponse(RemovedByRequest, Response, [this, &bMadeChange](const FConcertObjectInStreamID&) { if (!bMadeChange) { OnPreSyncControlChangedDelegate.Broadcast(); } bMadeChange = true; })
107 Если (bMadeChange)
109   Вызывает OnPostSyncControlChangedDelegate.Broadcast()
```

<a id="sym-144835"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::ApplyOrRevertMuteResponse::__anonae24fa300202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 100 · function

```
UE::ConcertSyncClient::Replication::FLocalSyncControl::ApplyOrRevertMuteResponse::__anonae24fa300202(const FConcertObjectInStreamID&)
```

Лямбда AST · строки 100–106

```
99 Захват лямбды — [this, &bMadeChange]
101 Если (!bMadeChange)
103   Вызывает OnPreSyncControlChangedDelegate.Broadcast()
105 Записывает в bMadeChange значение true
```

<a id="sym-144836"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::PredictAndApplyRestoreContentChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 118 · function

```
FPredictedObjectRemoval UE::ConcertSyncClient::Replication::FLocalSyncControl::PredictAndApplyRestoreContentChanges(const FConcertReplication_RestoreContent_Request & Request)
```

AST · строки 118–135

```
120 Объявляет — bool bMadeChange = false;
121 Объявляет — FPredictedObjectRemoval Predicition = Detail::PredictAndApplyRestoreContentChanges(Request, [this, &bMadeChange](const FConcertObjectInStreamID&) { if (!bMadeChange) { OnPreSyncControlChangedDelegate.Broadcast(); } bMadeChange = true; });
129 Если (bMadeChange)
131   Вызывает OnPostSyncControlChangedDelegate.Broadcast()
134 Возвращает Predicition
```

<a id="sym-144837"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::PredictAndApplyRestoreContentChanges::__anonae24fa300302

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 122 · function

```
UE::ConcertSyncClient::Replication::FLocalSyncControl::PredictAndApplyRestoreContentChanges::__anonae24fa300302(const FConcertObjectInStreamID&)
```

Лямбда AST · строки 122–128

```
121 Захват лямбды — [this, &bMadeChange]
123 Если (!bMadeChange)
125   Вызывает OnPreSyncControlChangedDelegate.Broadcast()
127 Записывает в bMadeChange значение true
```

<a id="sym-144838"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::ApplyOrRevertRestoreContentResponse

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 138 · function

```
void UE::ConcertSyncClient::Replication::FLocalSyncControl::ApplyOrRevertRestoreContentResponse(const FPredictedObjectRemoval & RemovedByRequest,const FConcertReplication_RestoreContent_Response & Response)
```

AST · строки 138–155

```
140 Объявляет — bool bMadeChange = false;
141 Объявляет — const auto OnChange = [this, &bMadeChange](const FConcertObjectInStreamID&) { if (!bMadeChange) { OnPreSyncControlChangedDelegate.Broadcast(); } bMadeChange = true; };
149 Вызывает Detail::ApplyOrRevertRestoreContentResponse(RemovedByRequest, Response, OnChange, OnChange)
151 Если (bMadeChange)
153   Вызывает OnPostSyncControlChangedDelegate.Broadcast()
```

<a id="sym-144839"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::ApplyOrRevertRestoreContentResponse::__anonae24fa300402

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 142 · function

```
UE::ConcertSyncClient::Replication::FLocalSyncControl::ApplyOrRevertRestoreContentResponse::__anonae24fa300402(const FConcertObjectInStreamID&)
```

Лямбда AST · строки 142–148

```
141 Захват лямбды — [this, &bMadeChange]
143 Если (!bMadeChange)
145   Вызывает OnPreSyncControlChangedDelegate.Broadcast()
147 Записывает в bMadeChange значение true
```

<a id="sym-144840"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::PredictAndApplyPutStateChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 157 · prototype

```
void UE::ConcertSyncClient::Replication::FLocalSyncControl::PredictAndApplyPutStateChanges(const FConcertReplication_RestoreContent_Request & Request)
```

Реализация для этой записи пока не установлена.

<a id="sym-144841"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 160 · prototype

```
UE::ConcertSyncClient::Replication::FLocalSyncControl::DECLARE_MULTICAST_DELEGATE(FSyncControlChanged)
```

Явное объявление · строки 160–160

```
Объявляет многоадресный делегат. Аргументы объявления — (FSyncControlChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-144842"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::OnPreSyncControlChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 161 · function

```
FSyncControlChanged & UE::ConcertSyncClient::Replication::FLocalSyncControl::OnPreSyncControlChanged()
```

Границы Ctags · строки 161–161

```
161 Возвращает OnPreSyncControlChangedDelegate
```

<a id="sym-144843"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::OnPostSyncControlChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 162 · function

```
FSyncControlChanged & UE::ConcertSyncClient::Replication::FLocalSyncControl::OnPostSyncControlChanged()
```

Границы Ctags · строки 162–162

```
162 Возвращает OnPostSyncControlChangedDelegate
```

<a id="sym-144844"></a>

## UE::ConcertSyncClient::Replication::FLocalSyncControl::OnChangeSyncControl

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/LocalSyncControl.h, строка 172 · function

```
void UE::ConcertSyncClient::Replication::FLocalSyncControl::OnChangeSyncControl(const FConcertSessionContext &,const FConcertReplication_ChangeSyncControl & Event)
```

Передаёт управление ProcessSyncControlChange с аргументами Event. Сам вызов записан как отдельная инструкция.

AST · строки 172–172

```
172 Вызывает ProcessSyncControlChange(Event)
```

<a id="sym-144845"></a>

## UE::ConcertSyncClient::Replication::LogNetworkMessage

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/NetworkMessageLogging.h, строка 38 · function

```
void UE::ConcertSyncClient::Replication::LogNetworkMessage(const TAutoConsoleVariable<bool> & ShouldLog,const TMessage & Message)
```

AST · строки 38–46

```
40 Если (ShouldLog.GetValueOnAnyThread())
42   Объявляет — FString JsonString;
43   Вызывает FJsonObjectConverter::UStructToJsonObjectString(TMessage::StaticStruct(), &Message, JsonString, 0, 0)
44   Вызывает UE_LOGF(LogConcert, Log, "%ls\n%ls", *TMessage::StaticStruct()->GetName(), *JsonString)
```

<a id="sym-144846"></a>

## UE::ConcertSyncClient::Replication::RejectAll

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/ReplicationManagerUtils.cpp, строка 12 · function

```
TFuture<FConcertReplication_ChangeAuthority_Response> UE::ConcertSyncClient::Replication::RejectAll(FConcertReplication_ChangeAuthority_Request && Args)
```

AST · строки 12–17

```
14 Возвращает MakeFulfilledPromise<FConcertReplication_ChangeAuthority_Response>( FConcertReplication_ChangeAuthority_Response{ EReplicationResponseErrorCode::Handled, MoveTemp(Args.TakeAuthority) } ).GetFuture()
```

<a id="sym-144847"></a>

## UE::ConcertSyncClient::Replication::ComputeRemovedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/ReplicationManagerUtils.cpp, строка 19 · function

```
TMap<FSoftObjectPath,TArray<FGuid>> UE::ConcertSyncClient::Replication::ComputeRemovedObjects(const TConstArrayView<FConcertReplicationStream> RegisteredStreams,const FConcertReplication_ChangeStream_Request & Request)
```

AST · строки 19–41

```
23 Объявляет — TMap<FSoftObjectPath, TArray<FGuid>> BundledRemovedObjects;
24 Перебор — for (const FConcertObjectInStreamID& RemovedObject : Request.ObjectsToRemove)
26   Вызывает BundledRemovedObjects.FindOrAdd(RemovedObject.Object).AddUnique(RemovedObject.StreamId)
28 Перебор — for (const FConcertReplicationStream& Stream : RegisteredStreams)
30   Объявляет — const FGuid& StreamId = Stream.BaseDescription.Identifier;
31   Если (!Request.StreamsToRemove.Contains(StreamId))
33     Переходит к следующей итерации — continue;
35   Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& Pair : Stream.BaseDescription.ReplicationMap.ReplicatedObjects)
37     Вызывает BundledRemovedObjects.FindOrAdd(Pair.Key).AddUnique(StreamId)
40 Возвращает BundledRemovedObjects
```

<a id="sym-144848"></a>

## UE::ConcertSyncClient::Replication::RejectAll

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/ReplicationManagerUtils.h, строка 15 · prototype

```
TFuture<FConcertReplication_ChangeAuthority_Response> UE::ConcertSyncClient::Replication::RejectAll(FConcertReplication_ChangeAuthority_Request && Args)
```

[Разбор связанной реализации](symbols-0145.md#sym-144846)

Комментарий исходника

```
Creates a fulfilled future which rejects all items in FConcertChangeAuthority_Request::TakeAuthority.
```

<a id="sym-144849"></a>

## UE::ConcertSyncClient::Replication::ComputeRemovedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Manager/Utils/ReplicationManagerUtils.h, строка 18 · prototype

```
TMap<FSoftObjectPath,TArray<FGuid>> UE::ConcertSyncClient::Replication::ComputeRemovedObjects(const TConstArrayView<FConcertReplicationStream> RegisteredStreams,const FConcertReplication_ChangeStream_Request & Request)
```

[Разбор связанной реализации](symbols-0145.md#sym-144847)

Комментарий исходника

```
Enumerates the objects that will be removed by Request.
```

<a id="sym-144850"></a>

## UE::ConcertSyncClient::Replication::IncrementalBacktrackActivityHistoryForActivityThatSetsContent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Misc/ClientPredictionUtils.cpp, строка 11 · function

```
TOptional<int64> UE::ConcertSyncClient::Replication::IncrementalBacktrackActivityHistoryForActivityThatSetsContent(const IConcertClientWorkspace & Workspace,const FConcertClientInfo & ClientInfo,TArray<FConcertBaseStreamInfo> & OutStreams,TArray<FConcertObjectInStreamID> & OutAuthority,int64 MaxToFetch,int64 MinActivityIdCutoff)
```

AST · строки 11–65

```
20 Объявляет — const int64 LastActivityId = Workspace.GetLastActivityId();
21 Если (MinActivityIdCutoff > LastActivityId)
23   Возвращает {}
26 Записывает в MaxToFetch значение FMath::Max(1, MaxToFetch)
27 Записывает в MinActivityIdCutoff значение FMath::Max(1, MinActivityIdCutoff)
28 Объявляет — int64 LastFirstToFetch = LastActivityId + 1;
30 Объявляет — bool bShouldStop = false;
32 Цикл с условием — while (!bShouldStop)
35   Объявляет — const int64 NextFirstToFetch = FMath::Max(MinActivityIdCutoff, LastFirstToFetch - MaxToFetch);
36   Объявляет — const int64 NumToFetch = FMath::Max(MinActivityIdCutoff, LastFirstToFetch - NextFirstToFetch);
37   Записывает в LastFirstToFetch значение NextFirstToFetch
38   Записывает в bShouldStop значение NextFirstToFetch == MinActivityIdCutoff
40   Объявляет — TArray<FConcertSessionActivity> Activities;
41   Объявляет — TMap<FGuid, FConcertClientInfo> Endpoints;
42   Вызывает Workspace.GetActivities(NextFirstToFetch, NumToFetch, Endpoints, Activities)
44   Объявляет — const auto IsEquivalentClient = [&ClientInfo, &Endpoints](const FGuid& EndpointId) { return ConcertSyncCore::Replication::AreLogicallySameClients(ClientInfo, Endpoints[EndpointId]); };
48   Объявляет — const auto GetReplicationEvent = [&Workspace](const int64 EventId, TFunctionRef<void(const FConcertSyncReplicationEvent&)> Callback) { FConcertSyncReplicationEvent Event; if (Workspace.FindReplicationEvent(EventId, Event)) { Callback(Event); } };
56   Объявляет — const TOptional<int64> UsedActivityId = ConcertSyncCore::Replication::BacktrackActivityHistoryForActivityThatSetsContent( Activities, IsEquivalentClient, GetReplicationEvent, OutStreams, OutAuthority );
59   Если (UsedActivityId.IsSet())
61     Возвращает UsedActivityId
64 Возвращает {}
```

<a id="sym-144851"></a>

## UE::ConcertSyncClient::Replication::IncrementalBacktrackActivityHistoryForActivityThatSetsContent::__anonb26084b40102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Misc/ClientPredictionUtils.cpp, строка 45 · function

```
UE::ConcertSyncClient::Replication::IncrementalBacktrackActivityHistoryForActivityThatSetsContent::__anonb26084b40102(const FGuid& EndpointId)
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [&ClientInfo, &Endpoints]
46 Возвращает ConcertSyncCore::Replication::AreLogicallySameClients(ClientInfo, Endpoints[EndpointId])
```

<a id="sym-144852"></a>

## UE::ConcertSyncClient::Replication::IncrementalBacktrackActivityHistoryForActivityThatSetsContent::__anonb26084b40202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Misc/ClientPredictionUtils.cpp, строка 49 · function

```
UE::ConcertSyncClient::Replication::IncrementalBacktrackActivityHistoryForActivityThatSetsContent::__anonb26084b40202(const int64 EventId, TFunctionRef<void(const FConcertSyncReplicationEvent&)> Callback)
```

Лямбда AST · строки 49–55

```
48 Захват лямбды — [&Workspace]
50 Объявляет — FConcertSyncReplicationEvent Event;
51 Если (Workspace.FindReplicationEvent(EventId, Event))
53   Вызывает Callback(Event)
```

<a id="sym-144853"></a>

## UE::ConcertSyncClient::Replication::DataCollector::FDataCollectorItem::FDataCollectorItem

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 31 · function

```
UE::ConcertSyncClient::Replication::DataCollector::FDataCollectorItem::FDataCollectorItem(FObjectInfo & ObjectInfo UE_LIFETIMEBOUND,const FConcertReplicatedObjectId & ObjectToProcess UE_LIFETIMEBOUND,IConcertClientReplicationBridge & Bridge UE_LIFETIMEBOUND,const FLocalSyncControl & SyncControl UE_LIFETIMEBOUND,ConcertSyncCore::IObjectReplicationFormat & ReplicationFormat UE_LIFETIMEBOUND)
```

AST · строки 31–43

```
38 Инициализирует — : ObjectInfo(ObjectInfo) , ObjectToProcess(ObjectToProcess) , Bridge(Bridge) , SyncControl(SyncControl) , ReplicationFormat(ReplicationFormat)
43 Пустое тело функции.
```

<a id="sym-144854"></a>

## UE::ConcertSyncClient::Replication::DataCollector::FDataCollectorItem::ExtractReplicationDataForObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 45 · function

```
void UE::ConcertSyncClient::Replication::DataCollector::FDataCollectorItem::ExtractReplicationDataForObject(TFunctionRef<void (const FConcertSessionSerializedPayload & Payload)> ProcessCopyable,TFunctionRef<void (FConcertSessionSerializedPayload && Payload)> ProcessMoveable)
```

AST · строки 45–71

```
50 Объявляет — UObject* Object = Bridge.FindObjectIfAvailable(ObjectToProcess.Object);
53 Если (!ensure(Object) || !ensure(SyncControl.IsObjectAllowed(ObjectToProcess)))
55   Завершает вызов без значения
58 Объявляет — ConcertSyncCore::FReplicationPropertyFilter Filter(ObjectInfo.SelectedProperties);
59 Объявляет — TOptional<FConcertSessionSerializedPayload> Payload = ReplicationFormat.CreateReplicationEvent( *Object, [&Filter](const FArchiveSerializedPropertyChain* Chain, const FProperty& Property) { return Filter.ShouldSerializeProperty(Chain, Property); } );
66 Если (Payload)
68   Вызывает ProcessMoveable(MoveTemp(*Payload))
69   Операция — ++ObjectInfo.ReplicationSequenceId
```

<a id="sym-144855"></a>

## UE::ConcertSyncClient::Replication::DataCollector::FDataCollectorItem::ExtractReplicationDataForObject::__anonc2c9c95e0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 62 · function

```
UE::ConcertSyncClient::Replication::DataCollector::FDataCollectorItem::ExtractReplicationDataForObject::__anonc2c9c95e0102(const FArchiveSerializedPropertyChain* Chain, const FProperty& Property)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [&Filter]
63 Возвращает Filter.ShouldSerializeProperty(Chain, Property)
```

<a id="sym-144856"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::FClientReplicationDataCollector

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 75 · function

```
UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::FClientReplicationDataCollector(IConcertClientReplicationBridge & InReplicationBridge,ConcertSyncCore::IObjectReplicationFormat & InReplicationFormat,const FLocalSyncControl & SyncControl,FGetClientStreams InGetStreamsDelegate,const FGuid & InClientId)
```

AST · строки 75–91

```
82 Инициализирует — : Bridge(InReplicationBridge) , ReplicationFormat(InReplicationFormat) , SyncControl(SyncControl) , GetStreamsDelegate(MoveTemp(InGetStreamsDelegate)) , ClientId(InClientId)
88 Вызывает check(GetStreamsDelegate.IsBound())
89 Вызывает Bridge.OnObjectDiscovered().AddRaw(this, &FClientReplicationDataCollector::StartTrackingObject)
90 Вызывает Bridge.OnObjectHidden().AddRaw(this, &FClientReplicationDataCollector::StopTrackingObject)
```

<a id="sym-144857"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::~FClientReplicationDataCollector

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 93 · function

```
UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::~FClientReplicationDataCollector()
```

AST · строки 93–102

```
95 Вызывает Bridge.OnObjectDiscovered().RemoveAll(this)
96 Вызывает Bridge.OnObjectHidden().RemoveAll(this)
98 Перебор — for (const TPair<FSoftObjectPath, TArray<FObjectInfo>>& Pair : ObjectsToReplicate)
100   Вызывает Bridge.PopTrackedObjects({ Pair.Key })
```

<a id="sym-144858"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::AddReplicatedObjectStreams

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 104 · function

```
void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::AddReplicatedObjectStreams(const FSoftObjectPath & Object,TArrayView<const FGuid> AddedStreams)
```

AST · строки 104–134

```
106 Если (AddedStreams.IsEmpty())
108   Завершает вызов без значения
111 Объявляет — TArray<FObjectInfo>& ReplicatedObjectInfo = ObjectsToReplicate.FindOrAdd(Object);
112 Объявляет — const bool bIsNewReplicatedObject = ReplicatedObjectInfo.IsEmpty();
114 Объявляет — const TArray<FConcertReplicationStream>& RegisteredStreams = *GetStreamsDelegate.Execute();
115 Вызывает ReplicatedObjectInfo.Reserve(ReplicatedObjectInfo.Num() + AddedStreams.Num())
116 Перебор — for (const FGuid& StreamId : AddedStreams)
118   Объявляет — const FConcertReplicationStream* Stream = RegisteredStreams.FindByPredicate([&StreamId](const FConcertReplicationStream& Stream) { return Stream.BaseDescription.Identifier == StreamId; });
122   Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = Stream ? Stream->BaseDescription.ReplicationMap.ReplicatedObjects.Find(Object) : nullptr;
123   Если (ensureAlwaysMsgf(ObjectInfo, TEXT("Client's registered streams cache is out of sync")))
125     Вызывает ReplicatedObjectInfo.Add({ StreamId, ObjectInfo->PropertySelection })
130 Если (bIsNewReplicatedObject)
132   Вызывает Bridge.PushTrackedObjects({ Object })
```

<a id="sym-144859"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::AddReplicatedObjectStreams::__anonc2c9c95e0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 119 · function

```
UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::AddReplicatedObjectStreams::__anonc2c9c95e0202(const FConcertReplicationStream& Stream)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [&StreamId]
120 Возвращает Stream.BaseDescription.Identifier == StreamId
```

<a id="sym-144860"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::RemoveReplicatedObjectStreams

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 136 · function

```
void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::RemoveReplicatedObjectStreams(const FSoftObjectPath & Object,TArrayView<const FGuid> RemovedStreams)
```

AST · строки 136–155

```
138 Объявляет — TArray<FObjectInfo>* ReplicatedObjectInfo = ObjectsToReplicate.Find(Object);
139 Если (!ReplicatedObjectInfo)
142   Завершает вызов без значения
145 Вызывает ReplicatedObjectInfo->SetNum(Algo::RemoveIf(*ReplicatedObjectInfo, [&RemovedStreams](const FObjectInfo& ObjectInfo) { return RemovedStreams.Contains(ObjectInfo.StreamId); }))
150 Если (ReplicatedObjectInfo->IsEmpty())
152   Вызывает ObjectsToReplicate.Remove(Object)
153   Вызывает Bridge.PopTrackedObjects({ Object })
```

<a id="sym-144861"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::RemoveReplicatedObjectStreams::__anonc2c9c95e0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 146 · function

```
UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::RemoveReplicatedObjectStreams::__anonc2c9c95e0302(const FObjectInfo& ObjectInfo)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [&RemovedStreams]
147 Возвращает RemovedStreams.Contains(ObjectInfo.StreamId)
```

<a id="sym-144862"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OnObjectStreamModified

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 157 · function

```
void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OnObjectStreamModified(const FSoftObjectPath & Object,TArrayView<const FGuid> PutStreams)
```

AST · строки 157–195

```
159 Объявляет — TArray<FObjectInfo>* ReplicatedObjectInfo = ObjectsToReplicate.Find(Object);
160 Если (!ReplicatedObjectInfo)
163   Завершает вызов без значения
166 Объявляет — const TArray<FConcertReplicationStream>& RegisteredStreams = *GetStreamsDelegate.Execute();
167 Перебор — for (const FGuid& StreamId : PutStreams)
169   Объявляет — const FConcertReplicationStream* Stream = RegisteredStreams.FindByPredicate([&StreamId](const FConcertReplicationStream& Stream) { return Stream.BaseDescription.Identifier == StreamId; });
173   Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = Stream ? Stream->BaseDescription.ReplicationMap.ReplicatedObjects.Find(Object) : nullptr;
174   Если (!ensureAlwaysMsgf(ObjectInfo, TEXT("Client's registered streams cache is out of sync")))
176     Переходит к следующей итерации — continue;
180   Объявляет — FObjectInfo* ReplicatedObject = ReplicatedObjectInfo->FindByPredicate([&](const FObjectInfo& Existing) { return Existing.StreamId == StreamId; });
184   Если (ReplicatedObject)
187     Записывает в ReplicatedObject->SelectedProperties значение ObjectInfo->PropertySelection
189   Иначе
192     Вызывает ReplicatedObjectInfo->Add({ StreamId, ObjectInfo->PropertySelection })
```

<a id="sym-144863"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OnObjectStreamModified::__anonc2c9c95e0402

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 170 · function

```
UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OnObjectStreamModified::__anonc2c9c95e0402(const FConcertReplicationStream& Stream)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [&StreamId]
171 Возвращает Stream.BaseDescription.Identifier == StreamId
```

<a id="sym-144864"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OnObjectStreamModified::__anonc2c9c95e0502

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 181 · function

```
UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OnObjectStreamModified::__anonc2c9c95e0502(const FObjectInfo& Existing)
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [&]
182 Возвращает Existing.StreamId == StreamId
```

<a id="sym-144865"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::ClearReplicatedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 197 · function

```
void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::ClearReplicatedObjects()
```

AST · строки 197–204

```
199 Перебор — for (const TPair<FSoftObjectPath, TArray<FObjectInfo>>& Pair : ObjectsToReplicate)
201   Вызывает Bridge.PopTrackedObjects({ Pair.Key })
203 Вызывает ObjectsToReplicate.Reset()
```

<a id="sym-144866"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::AppendOwningStreamsForObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 206 · function

```
void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::AppendOwningStreamsForObject(const FSoftObjectPath & ObjectPath,TSet<FGuid> & Paths) const
```

AST · строки 206–218

```
211 Если (const TArray<FObjectInfo>* ObjectInfo = ObjectsToReplicate.Find(ObjectPath))
213   Вызывает Algo::Transform(*ObjectInfo, Paths, [](const FObjectInfo& ObjectInfo) { return ObjectInfo.StreamId; })
```

<a id="sym-144867"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::AppendOwningStreamsForObject::__anonc2c9c95e0602

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 214 · function

```
UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::AppendOwningStreamsForObject::__anonc2c9c95e0602(const FObjectInfo& ObjectInfo)
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — []
215 Возвращает ObjectInfo.StreamId
```

<a id="sym-144868"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OwnsObjectInStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 220 · function

```
bool UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OwnsObjectInStream(const FSoftObjectPath & ObjectPath,const FGuid & StreamId) const
```

AST · строки 220–224

```
222 Объявляет — const TArray<FObjectInfo>* ObjectInfo = ObjectsToReplicate.Find(ObjectPath);
223 Возвращает ObjectInfo && ObjectInfo->ContainsByPredicate([&StreamId](const FObjectInfo& ObjectInfo){ return ObjectInfo.StreamId == StreamId; })
```

<a id="sym-144869"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OwnsObjectInStream::__anonc2c9c95e0702

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 223 · function

```
UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OwnsObjectInStream::__anonc2c9c95e0702(const FObjectInfo& ObjectInfo)
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — [&StreamId]
223 Возвращает ObjectInfo.StreamId == StreamId
```

<a id="sym-144870"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OwnsObjectInAnyStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 226 · function

```
bool UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OwnsObjectInAnyStream(const FSoftObjectPath & ObjectPath) const
```

Возвращает результат ObjectsToReplicate.Contains с аргументами ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает ObjectsToReplicate.Contains(ObjectPath)
```

<a id="sym-144871"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::GetStreamsOwningObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 231 · function

```
TArray<FGuid> UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::GetStreamsOwningObject(const FSoftObjectPath & ObjectPath) const
```

AST · строки 231–242

```
233 Объявляет — const TArray<FObjectInfo>* ObjectInfo = ObjectsToReplicate.Find(ObjectPath);
234 Если (!ObjectInfo)
236   Возвращает {}
239 Объявляет — TArray<FGuid> Result;
240 Вызывает Algo::Transform(*ObjectInfo, Result, [](const FObjectInfo& ObjectInfo){ return ObjectInfo.StreamId; })
241 Возвращает Result
```

<a id="sym-144872"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::GetStreamsOwningObject::__anonc2c9c95e0802

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 240 · function

```
UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::GetStreamsOwningObject::__anonc2c9c95e0802(const FObjectInfo& ObjectInfo)
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — []
240 Возвращает ObjectInfo.StreamId
```

<a id="sym-144873"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::ConsumePendingObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 244 · function

```
void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::ConsumePendingObjects(TFunctionRef<void (const ConcertSyncCore::FPendingObjectReplicationInfo & Info,ConcertSyncCore::IReplicationDataItem & Item)> InProcess)
```

AST · строки 244–281

```
248 Перебор — for (TPair<FSoftObjectPath, TArray<FObjectInfo>>& Pair : ObjectsToReplicate)
250   Перебор — for (FObjectInfo& ObjectInfo : Pair.Value)
252     Объявляет — const FConcertReplicatedObjectId ObjectId{ FConcertObjectInStreamID{ ObjectInfo.StreamId, Pair.Key }, ClientId };
256     Если (!SyncControl.IsObjectAllowed(ObjectId))
258       Переходит к следующей итерации — continue;
265     Объявляет — const UObject* Object = Bridge.FindObjectIfAvailable(Pair.Key);
267     Объявляет — const FSoftObjectPath ObjectPath = Object;
268     Если (Object && ensureMsgf(ObjectPath == Object, TEXT("Sanity check: the bridge gave us an object with a different path!")))
270       Объявляет — ConcertSyncCore::FPendingObjectReplicationInfo Info { FConcertReplicatedObjectId {FConcertObjectInStreamID{ ObjectInfo.StreamId, Object },ClientId }, ObjectInfo.ReplicationSequenceId };
276       Объявляет — DataCollector::FDataCollectorItem Item(ObjectInfo, Info.ObjectId, Bridge, SyncControl, ReplicationFormat);
277       Вызывает InProcess(Info, Item)
```

<a id="sym-144874"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::StartTrackingObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 283 · function

```
void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::StartTrackingObject(UObject & Object)
```

AST · строки 283–289

```
285 Если (TArray<FObjectInfo>* ObjectInfos = ObjectsToReplicate.Find(&Object))
287   Операция — ++NumTrackedObjects
```

<a id="sym-144875"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::StopTrackingObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.cpp, строка 291 · function

```
void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::StopTrackingObject(const FSoftObjectPath & ObjectPath)
```

AST · строки 291–297

```
293 Если (TArray<FObjectInfo>* ObjectInfos = ObjectsToReplicate.Find(ObjectPath))
295   Операция — --NumTrackedObjects
```

<a id="sym-144876"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::DECLARE_DELEGATE_RetVal

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.h, строка 40 · prototype

```
UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::DECLARE_DELEGATE_RetVal(const TArray<FConcertReplicationStream> *,FGetClientStreams)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (const TArray<FConcertReplicationStream> *,FGetClientStreams). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-144877"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::FClientReplicationDataCollector

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.h, строка 42 · prototype

```
UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::FClientReplicationDataCollector(IConcertClientReplicationBridge & InReplicationBridge UE_LIFETIMEBOUND,ConcertSyncCore::IObjectReplicationFormat & InReplicationFormat UE_LIFETIMEBOUND,const FLocalSyncControl & SyncControl UE_LIFETIMEBOUND,FGetClientStreams InGetStreamsDelegate,const FGuid & InClientId)
```

Реализация для этой записи пока не установлена.

<a id="sym-144878"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::AddReplicatedObjectStreams

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.h, строка 56 · prototype

```
void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::AddReplicatedObjectStreams(const FSoftObjectPath & Object,TArrayView<const FGuid> AddedStreams)
```

[Разбор связанной реализации](symbols-0145.md#sym-144858)

Комментарий исходника

```
Indicates that this object should start replicating for the given streams.
@param Object The object that should start replicating
@param AddedStreams The streams determine which properties are to be replicated
```

<a id="sym-144879"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::RemoveReplicatedObjectStreams

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.h, строка 62 · prototype

```
void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::RemoveReplicatedObjectStreams(const FSoftObjectPath & Object,TArrayView<const FGuid> RemovedStreams)
```

[Разбор связанной реализации](symbols-0145.md#sym-144860)

Комментарий исходника

```
Indicates that certain properties of an object should no longer be replicated.
@param Object The object that should is affected by the stream change
@param RemovedStreams The properties in these streams will no longer be replicated
```

<a id="sym-144880"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OnObjectStreamModified

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.h, строка 68 · prototype

```
void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OnObjectStreamModified(const FSoftObjectPath & Object,TArrayView<const FGuid> PutStreams)
```

[Разбор связанной реализации](symbols-0145.md#sym-144862)

Комментарий исходника

```
Called when the client modifies pre-existing object. Adjusts any inflight replication if needed.
@param Object The object that should start replicating
@param PutStreams The streams determine which properties are to be replicated
```

<a id="sym-144881"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::ClearReplicatedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.h, строка 71 · prototype

```
void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::ClearReplicatedObjects()
```

[Разбор связанной реализации](symbols-0145.md#sym-144865)

Комментарий исходника

```
Clears all currently replicated objects.
```

<a id="sym-144882"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::ForEachOwnedObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.h, строка 75 · prototype

```
requires std::is_invocable_r_v<EBreakBehavior,TCallback,const FSoftObjectPath &> void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::ForEachOwnedObject(TCallback && Callback) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144891)

Комментарий исходника

```
Iterates every object for which there is at least one owning stream.
```

<a id="sym-144883"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::ForEachOwnedObjectAndStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.h, строка 78 · prototype

```
requires std::is_invocable_r_v<EBreakBehavior,TCallback,const FSoftObjectPath &,const FGuid &> void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::ForEachOwnedObjectAndStream(TCallback && Callback) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144892)

Комментарий исходника

```
Iterates every object and stream assigned to it.
```

<a id="sym-144884"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::AppendOwningStreamsForObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.h, строка 80 · prototype

```
void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::AppendOwningStreamsForObject(const FSoftObjectPath & ObjectPath,TSet<FGuid> & Paths) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144866)

Комментарий исходника

```
Writes all owning streams for ObjectPath into Paths.
```

<a id="sym-144885"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OwnsObjectInStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.h, строка 83 · prototype

```
bool UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OwnsObjectInStream(const FSoftObjectPath & ObjectPath,const FGuid & StreamId) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144868)

Комментарий исходника

```
@return Whether ObjectPath is owned with StreamId.
```

<a id="sym-144886"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OwnsObjectInAnyStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.h, строка 85 · prototype

```
bool UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::OwnsObjectInAnyStream(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144870)

Комментарий исходника

```
@return Whether ObjectPath owns ObjectPath in any stream.
```

<a id="sym-144887"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::GetStreamsOwningObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.h, строка 88 · prototype

```
TArray<FGuid> UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::GetStreamsOwningObject(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144871)

Комментарий исходника

```
@return All streams containing ObjectPath that we have authority over within that stream.
```

<a id="sym-144888"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::ConsumePendingObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.h, строка 91 · prototype

```
void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::ConsumePendingObjects(TFunctionRef<void (const ConcertSyncCore::FPendingObjectReplicationInfo & Info,ConcertSyncCore::IReplicationDataItem & Item)> InProcess)
```

[Разбор связанной реализации](symbols-0145.md#sym-144873)

Комментарий исходника

```
~ Begin IReplicationDataSource Interface
```

<a id="sym-144889"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::StartTrackingObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.h, строка 116 · prototype

```
void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::StartTrackingObject(UObject & Object)
```

[Разбор связанной реализации](symbols-0145.md#sym-144874)

Комментарий исходника

```
Handle events from bridge
```

<a id="sym-144890"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::StopTrackingObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.h, строка 117 · prototype

```
void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::StopTrackingObject(const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-0145.md#sym-144875)

<a id="sym-144891"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::ForEachOwnedObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.h, строка 121 · function

```
requires std::is_invocable_r_v<EBreakBehavior,TCallback,const FSoftObjectPath &> void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::ForEachOwnedObject(TCallback && Callback) const
```

AST · строки 121–130

```
123 Перебор — for (const TPair<FSoftObjectPath, TArray<FObjectInfo>>& Pair : ObjectsToReplicate)
125   Если (Callback(Pair.Key) == EBreakBehavior::Break)
127     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-144892"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::ForEachOwnedObjectAndStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataCollector.h, строка 133 · function

```
requires std::is_invocable_r_v<EBreakBehavior,TCallback,const FSoftObjectPath &,const FGuid &> void UE::ConcertSyncClient::Replication::FClientReplicationDataCollector::ForEachOwnedObjectAndStream(TCallback && Callback) const
```

AST · строки 133–145

```
135 Перебор — for (const TPair<FSoftObjectPath, TArray<FObjectInfo>>& Pair : ObjectsToReplicate)
137   Перебор — for (const FObjectInfo& ObjectInfo : Pair.Value)
139     Если (Callback(Pair.Key, ObjectInfo.StreamId) == EBreakBehavior::Break)
141       Завершает вызов без значения
```

<a id="sym-144893"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataQueuer::Make

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataQueuer.cpp, строка 9 · function

```
TSharedRef<FClientReplicationDataQueuer> UE::ConcertSyncClient::Replication::FClientReplicationDataQueuer::Make(IConcertClientReplicationBridge & ReplicationBridge,ConcertSyncCore::FObjectReplicationCache & InReplicationCache)
```

AST · строки 9–17

```
14 Объявляет — TSharedRef<FClientReplicationDataQueuer> Result = MakeShared<FClientReplicationDataQueuer>(ReplicationBridge);
15 Вызывает Result->BindToCache(InReplicationCache)
16 Возвращает Result
```

<a id="sym-144894"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataQueuer::FClientReplicationDataQueuer

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataQueuer.cpp, строка 19 · function

```
UE::ConcertSyncClient::Replication::FClientReplicationDataQueuer::FClientReplicationDataQueuer(IConcertClientReplicationBridge & ReplicationBridge)
```

AST · строки 19–21

```
20 Инициализирует — : ReplicationBridge(ReplicationBridge)
21 Пустое тело функции.
```

<a id="sym-144895"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataQueuer::WantsToAcceptObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataQueuer.cpp, строка 23 · function

```
bool UE::ConcertSyncClient::Replication::FClientReplicationDataQueuer::WantsToAcceptObject(const FConcertReplicatedObjectId & Object) const
```

AST · строки 23–28

```
26 Объявляет — const bool bIsAvailable = ReplicationBridge.IsObjectAvailable(Object.Object);
27 Возвращает bIsAvailable
```

<a id="sym-144896"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataQueuer::Make

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataQueuer.h, строка 19 · prototype

```
TSharedRef<FClientReplicationDataQueuer> UE::ConcertSyncClient::Replication::FClientReplicationDataQueuer::Make(IConcertClientReplicationBridge & ReplicationBridge UE_LIFETIMEBOUND,ConcertSyncCore::FObjectReplicationCache & InReplicationCache UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-144897"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataQueuer::WantsToAcceptObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataQueuer.h, строка 22 · prototype

```
bool UE::ConcertSyncClient::Replication::FClientReplicationDataQueuer::WantsToAcceptObject(const FConcertReplicatedObjectId & Object) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144895)

Комментарий исходника

```
~ Begin IReplicationCacheUser Interface
```

<a id="sym-144898"></a>

## UE::ConcertSyncClient::Replication::FClientReplicationDataQueuer::FClientReplicationDataQueuer

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ClientReplicationDataQueuer.h, строка 27 · prototype

```
UE::ConcertSyncClient::Replication::FClientReplicationDataQueuer::FClientReplicationDataQueuer(IConcertClientReplicationBridge & ReplicationBridge UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-144899"></a>

## UE::ConcertSyncClient::Replication::FObjectReplicationApplierProcessor::FObjectReplicationApplierProcessor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ObjectReplicationApplierProcessor.cpp, строка 22 · function

```
UE::ConcertSyncClient::Replication::FObjectReplicationApplierProcessor::FObjectReplicationApplierProcessor(IConcertClientReplicationBridge & ReplicationBridge,ConcertSyncCore::IObjectReplicationFormat & ReplicationFormat,ConcertSyncCore::IReplicationDataSource & DataSource)
```

AST · строки 22–30

```
27 Инициализирует — : FObjectReplicationProcessor(DataSource) , ReplicationBridge(ReplicationBridge) , ReplicationFormat(ReplicationFormat)
30 Пустое тело функции.
```

<a id="sym-144900"></a>

## UE::ConcertSyncClient::Replication::FObjectReplicationApplierProcessor::ProcessObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ObjectReplicationApplierProcessor.cpp, строка 32 · function

```
void UE::ConcertSyncClient::Replication::FObjectReplicationApplierProcessor::ProcessObject(const FObjectProcessArgs & Args)
```

AST · строки 32–74

```
34 Вызывает CONCERT_TRACE_REPLICATION_OBJECT_SCOPE(ApplyReceivedObject, Args.ObjectInfo.ObjectId.Object, Args.ObjectInfo.SequenceId)
35 Объявляет — UObject* Object = ReplicationBridge.FindObjectIfAvailable(Args.ObjectInfo.ObjectId.Object);
36 Если (!Object)
38   Вызывает UE_LOGF(LogConcert, Error, "Replication: Object %ls is unavailable. The data source should not have reported it.", *Args.ObjectInfo.ObjectId.Object.ToString())
39   Завершает вызов без значения
43 Объявляет — const TArray<FConcertReplicationActionEntry> DummyActions;
44 Объявляет — const TArray<FConcertReplicationActionEntry>& Actions = UConcertSyncConfig::Get()->PostReplicateActions;
45 Объявляет — const bool bDebugActions = CVarDebugReplicationActions.GetValueOnGameThread();
47 Объявляет — bool bAppliedData = false;
48 Вызывает Args.Item.ExtractReplicationDataForObject( [this, &Args, Object, Actions, bDebugActions, &bAppliedData](const FConcertSessionSerializedPayload& Payload) { CONCERT_TRACE_REPLICATION_OBJECT_SCOPE(SerializeReceivedObject, Args.ObjectInfo.ObjectId.Object, Args.ObjectInfo.SequenceId); bAppliedData = true; // We're technically modifying the package so mark it modified. This will make Concert / Multi-User revert the changes on leaving the session. // This could be made faster by caching the package. For now leave it and possibly profile in future if needed. Object->MarkPackageDirty(); ConcertSyncCore::FReplicationActionDispatcher ReplicationActionDispatcher(Actions, bDebugActions); UE_CLOGF(bDebugActions, LogConcert, Log, "===== %ls actions ====", *Object->GetPathName()); const auto ProcessReplicatedProperty = [&ReplicationActionDispatcher](const FArchiveSerializedPropertyChain& Chain, FProperty& Property) { ReplicationActionDispatcher.OnReplicateProperty(Property); }; ReplicationFormat.ApplyReplicationEvent(*Object, Payload, ProcessReplicatedProperty); // Execute any property dependent conditions, such as UpdateComponentToWorld for RelativeLocation, etc. const ConcertSyncCore::FReplicationActionArgs PostReplicationArgs(Args.ObjectInfo.ObjectId, Object); ReplicationActionDispatcher.ExecuteActions(PostReplicationArgs); })
72 Вызывает UE_CLOGF(!bAppliedData, LogConcert, Warning, "Replication: Server sent data that could not be applied (likely it was empty) for object %ls from stream %ls", *Args.ObjectInfo.ObjectId.Object.ToString(), *Args.ObjectInfo.ObjectId.StreamId.ToString())
73 Вызывает CONCERT_TRACE_REPLICATION_OBJECT_SINK(Processed, Args.ObjectInfo.ObjectId.Object, Args.ObjectInfo.SequenceId)
```

<a id="sym-144901"></a>

## UE::ConcertSyncClient::Replication::FObjectReplicationApplierProcessor::ProcessObject::__anon152c89020102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ObjectReplicationApplierProcessor.cpp, строка 50 · function

```
UE::ConcertSyncClient::Replication::FObjectReplicationApplierProcessor::ProcessObject::__anon152c89020102(const FConcertSessionSerializedPayload& Payload)
```

Лямбда AST · строки 50–69

```
49 Захват лямбды — [this, &Args, Object, Actions, bDebugActions, &bAppliedData]
51 Вызывает CONCERT_TRACE_REPLICATION_OBJECT_SCOPE(SerializeReceivedObject, Args.ObjectInfo.ObjectId.Object, Args.ObjectInfo.SequenceId)
52 Записывает в bAppliedData значение true
56 Вызывает Object->MarkPackageDirty()
58 Объявляет — ConcertSyncCore::FReplicationActionDispatcher ReplicationActionDispatcher(Actions, bDebugActions);
59 Вызывает UE_CLOGF(bDebugActions, LogConcert, Log, "===== %ls actions ====", *Object->GetPathName())
60 Объявляет — const auto ProcessReplicatedProperty = [&ReplicationActionDispatcher](const FArchiveSerializedPropertyChain& Chain, FProperty& Property) { ReplicationActionDispatcher.OnReplicateProperty(Property); };
64 Вызывает ReplicationFormat.ApplyReplicationEvent(*Object, Payload, ProcessReplicatedProperty)
67 Объявляет — const ConcertSyncCore::FReplicationActionArgs PostReplicationArgs(Args.ObjectInfo.ObjectId, Object);
68 Вызывает ReplicationActionDispatcher.ExecuteActions(PostReplicationArgs)
```

<a id="sym-144902"></a>

## UE::ConcertSyncClient::Replication::FObjectReplicationApplierProcessor::ProcessObject::__anon152c89020102::__anon152c89020202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ObjectReplicationApplierProcessor.cpp, строка 61 · function

```
UE::ConcertSyncClient::Replication::FObjectReplicationApplierProcessor::ProcessObject::__anon152c89020102::__anon152c89020202(const FArchiveSerializedPropertyChain& Chain, FProperty& Property)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [&ReplicationActionDispatcher]
62 Вызывает ReplicationActionDispatcher.OnReplicateProperty(Property)
```

<a id="sym-144903"></a>

## UE::ConcertSyncClient::Replication::FObjectReplicationApplierProcessor::FObjectReplicationApplierProcessor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ObjectReplicationApplierProcessor.h, строка 18 · prototype

```
UE::ConcertSyncClient::Replication::FObjectReplicationApplierProcessor::FObjectReplicationApplierProcessor(IConcertClientReplicationBridge & ReplicationBridge UE_LIFETIMEBOUND,ConcertSyncCore::IObjectReplicationFormat & ReplicationFormat UE_LIFETIMEBOUND,ConcertSyncCore::IReplicationDataSource & DataSource UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-144904"></a>

## UE::ConcertSyncClient::Replication::FObjectReplicationApplierProcessor::ProcessObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/Processing/ObjectReplicationApplierProcessor.h, строка 27 · prototype

```
void UE::ConcertSyncClient::Replication::FObjectReplicationApplierProcessor::ProcessObject(const FObjectProcessArgs & Args)
```

[Разбор связанной реализации](symbols-0145.md#sym-144900)

Комментарий исходника

```
~ Begin FObjectReplicationProcessor Interface
```

<a id="sym-144905"></a>

## UE::ConcertSyncClient::TestInterface::CreateClientReplicationManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ReplicationTestInterface.cpp, строка 17 · function

```
TSharedRef<IConcertClientReplicationManager> UE::ConcertSyncClient::TestInterface::CreateClientReplicationManager(TSharedRef<IConcertClientSession> InLiveSession,IConcertClientReplicationBridge & InBridge,EConcertSyncSessionFlags SessionFlags)
```

AST · строки 17–26

```
23 Объявляет — const TSharedRef<Replication::FReplicationManager> Result = MakeShared<Replication::FReplicationManager>(MoveTemp(InLiveSession), InBridge, SessionFlags);
24 Вызывает Result->StartAcceptingJoinRequests()
25 Возвращает Result
```

<a id="sym-144906"></a>

## UE::ConcertSyncClient::TestInterface::CreateClientReplicationBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Replication/ReplicationTestInterface.cpp, строка 28 · function

```
TSharedRef<IConcertClientReplicationBridge> UE::ConcertSyncClient::TestInterface::CreateClientReplicationBridge()
```

AST · строки 28–31

```
30 Возвращает MakeShared<Replication::FConcertClientReplicationBridge>()
```

<a id="sym-144907"></a>

## UE::ConcertSyncClient::FConcertPackageReloadHandler::FConcertPackageReloadHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertPackageReloadHandler.h, строка 21 · function

```
UE::ConcertSyncClient::FConcertPackageReloadHandler::FConcertPackageReloadHandler(FConcertClientPackageManager & InPackageManager UE_LIFETIMEBOUND)
```

AST · строки 21–23

```
22 Инициализирует — : PackageManager(InPackageManager)
23 Пустое тело функции.
```

<a id="sym-144908"></a>

## UE::ConcertSyncClient::FConcertPackageReloadHandler::PurgePackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertPackageReloadHandler.h, строка 25 · function

```
void UE::ConcertSyncClient::FConcertPackageReloadHandler::PurgePackages(const FileSandboxCore::FPurgePackageArgs & InArgs)
```

AST · строки 25–44

```
27 Выбор ветви — switch (InArgs.Phase)
29   Ветка FileSandboxCore::ESandboxPackageReloadPhase::Startup
31     Выходит из ближайшего цикла или switch — break;
33   Ветка FileSandboxCore::ESandboxPackageReloadPhase::Sandboxed
34     Вызывает FDefaultPackageReloadHandler::PurgePackages(InArgs)
35     Выходит из ближайшего цикла или switch — break;
37   Ветка FileSandboxCore::ESandboxPackageReloadPhase::Shutdown
38     Перебор — for (const FName& Package : InArgs.PackageNames)
40       Вызывает PackageManager.EnqueuePurge(Package)
42     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-144909"></a>

## UE::ConcertSyncClient::FConcertPackageReloadHandler::HotReloadPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertPackageReloadHandler.h, строка 45 · function

```
void UE::ConcertSyncClient::FConcertPackageReloadHandler::HotReloadPackages(const FileSandboxCore::FHotReloadPackageArgs & InArgs)
```

AST · строки 45–64

```
47 Выбор ветви — switch (InArgs.Phase)
49   Ветка FileSandboxCore::ESandboxPackageReloadPhase::Startup
51     Выходит из ближайшего цикла или switch — break;
53   Ветка FileSandboxCore::ESandboxPackageReloadPhase::Sandboxed
54     Вызывает FDefaultPackageReloadHandler::HotReloadPackages(InArgs)
55     Выходит из ближайшего цикла или switch — break;
57   Ветка FileSandboxCore::ESandboxPackageReloadPhase::Shutdown
58     Перебор — for (const FName& Package : InArgs.PackageNames)
60       Вызывает PackageManager.EnqueueHotReload(Package)
62     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-144910"></a>

## UE::ConcertSyncClient::Private::CreateNewSandbox

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertPackageSandbox.cpp, строка 25 · function

```
bool UE::ConcertSyncClient::Private::CreateNewSandbox(FileSandboxCore::ISandboxManager & InSandboxManager,const FileSandboxCore::FSandboxInitArgs & InInitArgs,const FString & InSandboxName,const FString & InWorkspaceDirectory)
```

AST · строки 25–41

```
30 Объявляет — using namespace FileSandboxCore;
32 Объявляет — FNewSandboxArgs Args(InSandboxName);
33 Записывает в Args.SandboxBasePath значение InWorkspaceDirectory
34 Записывает в Args.InitArgs значение InInitArgs
36 Объявляет — const FNewSandboxResult Result = InSandboxManager.CreateNewSandbox(Args);
38 Объявляет — const bool bIsSuccess = Result.HasValue();
39 Вызывает UE_CLOGF(!bIsSuccess, LogConcert, Error, "Failed to create sandbox. Reason: %ls", *LexToString(Result.GetError().Reason))
40 Возвращает bIsSuccess
```

<a id="sym-144911"></a>

## UE::ConcertSyncClient::Private::LoadSandbox

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertPackageSandbox.cpp, строка 43 · function

```
bool UE::ConcertSyncClient::Private::LoadSandbox(FileSandboxCore::ISandboxManager & InSandboxManager,const FileSandboxCore::FSandboxInitArgs & InInitArgs,const FString & InSandboxName,const FString & InWorkspaceDirectory)
```

AST · строки 43–58

```
48 Объявляет — using namespace FileSandboxCore;
50 Объявляет — FLoadSandboxByNameArgs Args(InSandboxName, InWorkspaceDirectory);
51 Записывает в Args.InitArgs значение InInitArgs
53 Объявляет — const FLoadSandboxResult Result = InSandboxManager.LoadNamedSandbox(Args);
55 Объявляет — const bool bIsSuccess = Result.HasValue();
56 Вызывает UE_CLOGF(!bIsSuccess, LogConcert, Error, "Failed to load sandbox. Reason: %ls", *LexToString(Result.GetError().Reason))
57 Возвращает bIsSuccess
```

<a id="sym-144912"></a>

## UE::ConcertSyncClient::FConcertPackageSandbox::CreateOrLoad

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertPackageSandbox.cpp, строка 61 · function

```
TUniquePtr<FConcertPackageSandbox> UE::ConcertSyncClient::FConcertPackageSandbox::CreateOrLoad(FConcertClientPackageManager & InPackageManager,const TSharedRef<FConcertSyncClientLiveSession> & InLiveSession,const FString & InClientRole)
```

AST · строки 61–102

```
67 Объявляет — using namespace FileSandboxCore;
68 Объявляет — ISandboxManager& SandboxManager = IFileSandboxCoreModule::Get().GetSandboxManager();
71 Если (SandboxManager.HasActiveSandbox())
73   Вызывает SandboxManager.LeaveSandbox()
76 Объявляет — const FString SandboxName(TEXT("Sandbox"));
77 Объявляет — const FString WorkspaceDirectory = InLiveSession->GetSession().GetSessionWorkingDirectory();
78 Объявляет — const TOptional<FString> ExistingDirectory = FindSandboxByName(SandboxName, WorkspaceDirectory);
80 Объявляет — const TSharedRef<FConcertSandboxLock> Lock = MakeShared<FConcertSandboxLock>(InClientRole);
81 Объявляет — const FSandboxInitArgs InitArgs { // This causes ISourceControlState::IsLocal to return false. // Concert live propagates assets to other clients, so no assets can be local // This is used to determine whether redirector assets are left when things are renamed .Flags = ESandboxInitFlags::ForceRedirectorsOnRenameInSourceControl, .Lock = Lock, .ReloadHandler = MakeShared<FConcertPackageReloadHandler>(InPackageManager) };
91 Если (ExistingDirectory && Private::LoadSandbox(SandboxManager, InitArgs, SandboxName, WorkspaceDirectory))
93   Возвращает MakeUnique<FConcertPackageSandbox>(Lock)
96 Если (Private::CreateNewSandbox(SandboxManager, InitArgs, SandboxName, WorkspaceDirectory))
98   Возвращает MakeUnique<FConcertPackageSandbox>(Lock)
101 Возвращает nullptr
```

<a id="sym-144913"></a>

## UE::ConcertSyncClient::FConcertPackageSandbox::FConcertPackageSandbox

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertPackageSandbox.cpp, строка 104 · function

```
UE::ConcertSyncClient::FConcertPackageSandbox::FConcertPackageSandbox(const TSharedRef<FConcertSandboxLock> InLock)
```

AST · строки 104–106

```
105 Инициализирует — : Lock(InLock)
106 Пустое тело функции.
```

<a id="sym-144914"></a>

## UE::ConcertSyncClient::FConcertPackageSandbox::~FConcertPackageSandbox

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertPackageSandbox.cpp, строка 108 · function

```
UE::ConcertSyncClient::FConcertPackageSandbox::~FConcertPackageSandbox()
```

AST · строки 108–112

```
110 Вызывает Lock->ReleaseLock()
111 Вызывает FileSandboxCore::IFileSandboxCoreModule::Get().GetSandboxManager().LeaveSandbox()
```

<a id="sym-144915"></a>

## UE::ConcertSyncClient::FConcertPackageSandbox::PersistSandbox

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertPackageSandbox.cpp, строка 114 · function

```
FPersistResult UE::ConcertSyncClient::FConcertPackageSandbox::PersistSandbox(TArrayView<const FString> InFiles,FPersistParameters InParams)
```

AST · строки 114–128

```
116 Объявляет — using namespace FileSandboxCore;
118 Объявляет — ISandboxManager& SandboxManager = IFileSandboxCoreModule::Get().GetSandboxManager();
119 Если (ISandboxInstance* Sandbox = SandboxManager.GetActiveSandboxInstance())
121   Объявляет — FAppendTextPersistFeedback ErrorAsTextFeedback;
122   Объявляет — const FPersistArgs Args { InFiles, InParams.bShouldMakeWritableIfNoSourceControl, &ErrorAsTextFeedback };
123   Объявляет — const FPersistResult Result = Sandbox->PersistSandbox(Args);
124   Возвращает ::FPersistResult(ErrorAsTextFeedback.AllErrors, static_cast<::EPersistStatus>(Result.PersistStatus))
127 Возвращает ::FPersistResult { .PersistStatus = ::EPersistStatus::Failure }
```

<a id="sym-144916"></a>

## UE::ConcertSyncClient::FConcertPackageSandbox::DeletedPackageExistsInNonSandbox

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertPackageSandbox.cpp, строка 130 · function

```
bool UE::ConcertSyncClient::FConcertPackageSandbox::DeletedPackageExistsInNonSandbox(FString InFilename) const
```

AST · строки 130–136

```
132 Объявляет — using namespace FileSandboxCore;
133 Объявляет — ISandboxManager& SandboxManager = IFileSandboxCoreModule::Get().GetSandboxManager();
134 Объявляет — ISandboxInstance* Sandbox = SandboxManager.GetActiveSandboxInstance();
135 Возвращает Sandbox && Sandbox->DeletedPackageExistsInNonSandbox(InFilename)
```

<a id="sym-144917"></a>

## UE::ConcertSyncClient::FConcertPackageSandbox::CreateOrLoad

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertPackageSandbox.h, строка 26 · prototype

```
TUniquePtr<FConcertPackageSandbox> UE::ConcertSyncClient::FConcertPackageSandbox::CreateOrLoad(FConcertClientPackageManager & InPackageManager UE_LIFETIMEBOUND,const TSharedRef<FConcertSyncClientLiveSession> & InLiveSession,const FString & InClientRole)
```

Комментарий исходника

```
Creates a file sandbox.
```

<a id="sym-144918"></a>

## UE::ConcertSyncClient::FConcertPackageSandbox::FConcertPackageSandbox

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertPackageSandbox.h, строка 31 · prototype

```
UE::ConcertSyncClient::FConcertPackageSandbox::FConcertPackageSandbox(const TSharedRef<FConcertSandboxLock> InLock)
```

[Разбор связанной реализации](symbols-0145.md#sym-144913)

<a id="sym-144919"></a>

## UE::ConcertSyncClient::FConcertPackageSandbox::PersistSandbox

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertPackageSandbox.h, строка 35 · prototype

```
FPersistResult UE::ConcertSyncClient::FConcertPackageSandbox::PersistSandbox(TArrayView<const FString> InFiles,FPersistParameters InParams)
```

[Разбор связанной реализации](symbols-0145.md#sym-144915)

Комментарий исходника

```
~ Begin IConcertSandbox Interface
```

<a id="sym-144920"></a>

## UE::ConcertSyncClient::FConcertPackageSandbox::DeletedPackageExistsInNonSandbox

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertPackageSandbox.h, строка 36 · prototype

```
bool UE::ConcertSyncClient::FConcertPackageSandbox::DeletedPackageExistsInNonSandbox(FString InFilename) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144916)

<a id="sym-144921"></a>

## UE::ConcertSyncClient::LockDetail::RoleToReason

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertSandboxLock.cpp, строка 12 · function

```
FText UE::ConcertSyncClient::LockDetail::RoleToReason(const FString & InString)
```

AST · строки 12–21

```
15 Если (InString.Equals(TEXT("MultiUser")))
17   Возвращает NSLOCTEXT("FConcertSandboxLock", "LockReason", "The active Multi-User session is sandboxing the engine.")
20 Возвращает NSLOCTEXT("FConcertSandboxLock", "LockReason.Concert", "The active Concert session is sandboxing the engine.")
```

<a id="sym-144922"></a>

## UE::ConcertSyncClient::FConcertSandboxLock::FConcertSandboxLock

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertSandboxLock.cpp, строка 24 · function

```
UE::ConcertSyncClient::FConcertSandboxLock::FConcertSandboxLock(const FString & InClientRole)
```

AST · строки 24–26

```
25 Инициализирует — : ClientRole(InClientRole)
26 Пустое тело функции.
```

<a id="sym-144923"></a>

## UE::ConcertSyncClient::FConcertSandboxLock::ReleaseLock

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertSandboxLock.cpp, строка 28 · function

```
void UE::ConcertSyncClient::FConcertSandboxLock::ReleaseLock()
```

AST · строки 28–32

```
30 Вызывает check(bIsLocked)
31 Записывает в bIsLocked значение false
```

<a id="sym-144924"></a>

## UE::ConcertSyncClient::FConcertSandboxLock::CanLeaveSandbox

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertSandboxLock.cpp, строка 35 · function

```
bool UE::ConcertSyncClient::FConcertSandboxLock::CanLeaveSandbox(FText * OutReason) const
```

AST · строки 35–44

```
37 Если (bIsLocked)
39   Вызывает SET_REASON(LockDetail::RoleToReason(ClientRole))
40   Возвращает false
43 Возвращает true
```

<a id="sym-144925"></a>

## UE::ConcertSyncClient::FConcertSandboxLock::RequestLiftLock

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertSandboxLock.cpp, строка 46 · function

```
bool UE::ConcertSyncClient::FConcertSandboxLock::RequestLiftLock(FText * OutReason)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–51

```
50 Возвращает false
```

<a id="sym-144926"></a>

## UE::ConcertSyncClient::FConcertSandboxLock::SupportsLiftingLock

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertSandboxLock.cpp, строка 53 · function

```
bool UE::ConcertSyncClient::FConcertSandboxLock::SupportsLiftingLock() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–58

```
57 Возвращает false
```

<a id="sym-144927"></a>

## UE::ConcertSyncClient::FConcertSandboxLock::FConcertSandboxLock

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertSandboxLock.h, строка 18 · prototype

```
UE::ConcertSyncClient::FConcertSandboxLock::FConcertSandboxLock(const FString & InClientRole)
```

[Разбор связанной реализации](symbols-0145.md#sym-144922)

<a id="sym-144928"></a>

## UE::ConcertSyncClient::FConcertSandboxLock::ReleaseLock

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertSandboxLock.h, строка 21 · prototype

```
void UE::ConcertSyncClient::FConcertSandboxLock::ReleaseLock()
```

[Разбор связанной реализации](symbols-0145.md#sym-144923)

Комментарий исходника

```
Lifts the lock. Called when the session stops.
```

<a id="sym-144929"></a>

## UE::ConcertSyncClient::FConcertSandboxLock::CanLeaveSandbox

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertSandboxLock.h, строка 24 · prototype

```
bool UE::ConcertSyncClient::FConcertSandboxLock::CanLeaveSandbox(FText * OutReason) const
```

[Разбор связанной реализации](symbols-0145.md#sym-144924)

Комментарий исходника

```
~ Begin ISandboxLock Interface
```

<a id="sym-144930"></a>

## UE::ConcertSyncClient::FConcertSandboxLock::RequestLiftLock

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertSandboxLock.h, строка 25 · prototype

```
bool UE::ConcertSyncClient::FConcertSandboxLock::RequestLiftLock(FText * OutReason)
```

[Разбор связанной реализации](symbols-0145.md#sym-144925)

<a id="sym-144931"></a>

## UE::ConcertSyncClient::FConcertSandboxLock::SupportsLiftingLock

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/ConcertSandboxLock.h, строка 26 · prototype

```
bool UE::ConcertSyncClient::FConcertSandboxLock::SupportsLiftingLock() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144926)

<a id="sym-144932"></a>

## UE::ConcertSyncClient::IConcertSandbox::PersistSandbox

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/IConcertSandbox.h, строка 28 · prototype

```
FPersistResult UE::ConcertSyncClient::IConcertSandbox::PersistSandbox(TArrayView<const FString> InFiles,FPersistParameters InParams)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-144933"></a>

## UE::ConcertSyncClient::IConcertSandbox::DeletedPackageExistsInNonSandbox

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/IConcertSandbox.h, строка 31 · prototype

```
bool UE::ConcertSyncClient::IConcertSandbox::DeletedPackageExistsInNonSandbox(FString InFilename) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-144934"></a>

## UE::ConcertSyncClient::IConcertSandbox::~IConcertSandbox

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Private/Sandbox/IConcertSandbox.h, строка 33 · prototype

```
UE::ConcertSyncClient::IConcertSandbox::~IConcertSandbox()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-144935"></a>

## DECLARE_DELEGATE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertActionDefinition.h, строка 8 · prototype

```
DECLARE_DELEGATE(FOnExecuteAction)
```

Явное объявление · строки 8–8

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExecuteAction). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-144936"></a>

## FConcertActionDefinition::FConcertActionDefinition

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertActionDefinition.h, строка 28 · function

```
FConcertActionDefinition::FConcertActionDefinition()
```

AST · строки 28–28

```
28 Инициализирует — : IsVisible(true), IsEnabled(true)
28 Пустое тело функции.
```

<a id="sym-144937"></a>

## FConcertActivityStream::FConcertActivityStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertActivityStream.h, строка 29 · prototype

```
UE_API FConcertActivityStream::FConcertActivityStream(TWeakPtr<IConcertClient,ESPMode::ThreadSafe> InConcertClient,const FGuid & InAdminEndpointId,const FGuid & InSessionId,bool bInIncludeActivityDetails,uint32 InBufferSize=1024)
```

[Разбор связанной реализации](symbols-0144.md#sym-143581)

Комментарий исходника

```
Construct a input activity stream used to read a Concert session activities from the most recent to the oldest.
@param InConcertClient The client used to request the session to the server.
@param InAdminEndpointId The server hosting the session from which the activities should be streamed.
@param InSessionId The session ID from which the activity should be streamed.
@param bInIncludeActivityDetails Includes extra information to inspect the activity. If true, the FConcertClientSessionActivity::EventPayload field will be set for transaction and package activity.
@param InBufferSize The stream buffer cache size. The stream will fill its buffer and stop pulling them from the server until some activities are consumed.
@see FConcertClientSessionActivity
```

<a id="sym-144938"></a>

## FConcertActivityStream::Read

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertActivityStream.h, строка 40 · prototype

```
UE_API bool FConcertActivityStream::Read(TArray<TSharedPtr<FConcertSessionActivity>> & InOutActivities,int32 & OutReadCount,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0144.md#sym-143582)

Комментарий исходника

```
Reads all buffered activities. Call this function periodically (between frames, not in a tight loop). Every times this function is called,
all buffered activities are consumed (appended to InOutActivities buffer) and a new request is fired to refill the internal buffer. The activities
are streamed from the most recent to the oldest.
@param InOutActivities The array to which the activities should be appended.
@param OutReadCount The number of activities consumed and appended to InOutActivities. Can be 0 if consumed faster than received form the server.
@param OutErrorMsg Contains the last error message, if any or an empty text.
@return True if all activities were consumed, false otherwise.
```

<a id="sym-144939"></a>

## FConcertActivityStream::GetActivityClientInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertActivityStream.h, строка 43 · function

```
const FConcertClientInfo * FConcertActivityStream::GetActivityClientInfo(const FGuid & ActivityEndpointId) const
```

Возвращает результат EndpointClientInfoMap.Find с аргументами ActivityEndpointId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает EndpointClientInfoMap.Find(ActivityEndpointId)
```

<a id="sym-144940"></a>

## FConcertActivityStream::Fetch

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertActivityStream.h, строка 47 · prototype

```
UE_API void FConcertActivityStream::Fetch(int64 ActivityCount)
```

[Разбор связанной реализации](symbols-0144.md#sym-143583)

Комментарий исходника

```
Run asynchronous requests in background and caches the activities until consumed.
```

<a id="sym-144941"></a>

## FConcertActivityStream::GetRequestBatchSize

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertActivityStream.h, строка 50 · function

```
int64 FConcertActivityStream::GetRequestBatchSize()
```

AST · строки 50–50

```
50 Возвращает BufferSize
```

<a id="sym-144942"></a>

## AConcertClientDesktopPresenceActor::BeginDestroy

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientDesktopPresenceActor.h, строка 26 · prototype

```
void AConcertClientDesktopPresenceActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0144.md#sym-143616)

Комментарий исходника

```
UObject interface
```

<a id="sym-144943"></a>

## AConcertClientDesktopPresenceActor::SetPresenceColor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientDesktopPresenceActor.h, строка 29 · prototype

```
void AConcertClientDesktopPresenceActor::SetPresenceColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0144.md#sym-143617)

Комментарий исходника

```
Set color of presence mesh
```

<a id="sym-144944"></a>

## AConcertClientDesktopPresenceActor::InitPresence

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientDesktopPresenceActor.h, строка 32 · prototype

```
void AConcertClientDesktopPresenceActor::InitPresence(const class UConcertAssetContainer & InAssetContainer,FName DeviceType)
```

[Разбор связанной реализации](symbols-0144.md#sym-143618)

Комментарий исходника

```
AConcertClientPresenceActor Interface
```

<a id="sym-144945"></a>

## AConcertClientDesktopPresenceActor::HandleEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientDesktopPresenceActor.h, строка 35 · prototype

```
void AConcertClientDesktopPresenceActor::HandleEvent(const FStructOnScope & InEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143619)

Комментарий исходника

```
Handle presence update events
```

<a id="sym-144946"></a>

## AConcertClientDesktopPresenceActor::Tick

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientDesktopPresenceActor.h, строка 37 · prototype

```
void AConcertClientDesktopPresenceActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0144.md#sym-143622)

<a id="sym-144947"></a>

## AConcertClientDesktopPresenceActor::HideLaser

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientDesktopPresenceActor.h, строка 39 · prototype

```
void AConcertClientDesktopPresenceActor::HideLaser()
```

[Разбор связанной реализации](symbols-0144.md#sym-143623)

<a id="sym-144948"></a>

## AConcertClientDesktopPresenceActor::ShowLaser

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientDesktopPresenceActor.h, строка 40 · prototype

```
void AConcertClientDesktopPresenceActor::ShowLaser()
```

[Разбор связанной реализации](symbols-0144.md#sym-143624)

<a id="sym-144949"></a>

## AConcertClientDesktopPresenceActor::SetLaserTimer

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientDesktopPresenceActor.h, строка 44 · prototype

```
void AConcertClientDesktopPresenceActor::SetLaserTimer(FTimerManager & InTimerManager,bool bLaserShouldShow)
```

[Разбор связанной реализации](symbols-0144.md#sym-143621)

<a id="sym-144950"></a>

## FConcertClientLocalDataStore::FConcertClientLocalDataStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientLocalDataStore.h, строка 40 · prototype

```
FConcertClientLocalDataStore::FConcertClientLocalDataStore()
```

[Разбор связанной реализации](symbols-0144.md#sym-143637)

Комментарий исходника

```
Constructs the data store map.
```

<a id="sym-144951"></a>

## FConcertClientLocalDataStore::FetchOrAdd

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientLocalDataStore.h, строка 58 · function

```
TConcertDataStoreResult<T> FConcertClientLocalDataStore::FetchOrAdd(const FName & Key,const T & InitialValue)
```

AST · строки 58–68

```
61 Объявляет — FConcertDataStoreResult Result = InternalFetch(Key, TConcertDataStoreType<T>::GetFName());
62 Если (Result.Code == EConcertDataStoreResultCode::Fetched)
64   Возвращает TConcertDataStoreResult<T>(MoveTemp(Result))
67 Возвращает Store<T>(Key, InitialValue)
```

<a id="sym-144952"></a>

## FConcertClientLocalDataStore::FetchAs

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientLocalDataStore.h, строка 83 · function

```
TConcertDataStoreResult<T> FConcertClientLocalDataStore::FetchAs(const FName & Key) const
```

AST · строки 83–86

```
85 Возвращает TConcertDataStoreResult<T>(InternalFetch(Key, TConcertDataStoreType<T>::GetFName()))
```

<a id="sym-144953"></a>

## FConcertClientLocalDataStore::Store

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientLocalDataStore.h, строка 103 · function

```
TConcertDataStoreResult<T> FConcertClientLocalDataStore::Store(const FName & Key,const T & Value)
```

AST · строки 103–109

```
105 Объявляет — const typename TConcertDataStoreType<T>::StructType& StructWrappedValue = TConcertDataStoreType<T>::AsStructType(Value);
106 Объявляет — FConcertSessionSerializedPayload SerializedValue;
107 Вызывает SerializedValue.SetPayload(TConcertDataStoreType<T>::StructType::StaticStruct(), &StructWrappedValue)
108 Возвращает TConcertDataStoreResult<T>(InternalStore(Key, TConcertDataStoreType<T>::GetFName(), SerializedValue))
```

<a id="sym-144954"></a>

## FConcertClientLocalDataStore::CompareExchange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientLocalDataStore.h, строка 127 · function

```
TConcertDataStoreResult<T> FConcertClientLocalDataStore::CompareExchange(const FName & Key,const T & Expected,const T & Desired)
```

AST · строки 127–145

```
130 Объявляет — FConcertDataStoreResult Result = InternalFetch(Key, TConcertDataStoreType<T>::GetFName());
131 Если (Result.Code == EConcertDataStoreResultCode::Fetched)
133   Объявляет — const typename TConcertDataStoreType<T>::StructType& StructWrappedExpected = TConcertDataStoreType<T>::AsStructType(Expected);
134   Объявляет — FConcertSessionSerializedPayload ExpectedValueSerialized;
135   Вызывает ExpectedValueSerialized.SetPayload(TConcertDataStoreType<T>::StructType::StaticStruct(), &StructWrappedExpected)
138   Если (Result.Value->SerializedValue.PayloadBytes.Bytes == ExpectedValueSerialized.PayloadBytes.Bytes )
140     Возвращает Store<T>(Key, Desired)
144 Возвращает TConcertDataStoreResult<T>(MoveTemp(Result))
```

<a id="sym-144955"></a>

## FConcertClientLocalDataStore::InternalFetch

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientLocalDataStore.h, строка 149 · prototype

```
FConcertDataStoreResult FConcertClientLocalDataStore::InternalFetch(const FName & Key,const FName & TypeName) const
```

[Разбор связанной реализации](symbols-0144.md#sym-143638)

Комментарий исходника

```
Wraps calls to FConcertDataStore to avoid leaking the type publicly.
```

<a id="sym-144956"></a>

## FConcertClientLocalDataStore::InternalStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientLocalDataStore.h, строка 150 · prototype

```
FConcertDataStoreResult FConcertClientLocalDataStore::InternalStore(const FName & Key,const FName & TypeName,const FConcertSessionSerializedPayload & Value)
```

[Разбор связанной реализации](symbols-0144.md#sym-143639)

<a id="sym-144957"></a>

## FConcertClientMovement::FConcertClientMovement

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientMovement.h, строка 12 · prototype

```
FConcertClientMovement::FConcertClientMovement(double InUpdateFrequencyTimeSeconds,double InCurrentTimestamp,const FVector & InPosition)
```

[Разбор связанной реализации](symbols-0144.md#sym-143662)

Комментарий исходника

```
Constructor
```

<a id="sym-144958"></a>

## FConcertClientMovement::FConcertClientMovement

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientMovement.h, строка 15 · prototype

```
FConcertClientMovement::FConcertClientMovement(double InUpdateFrequencyTimeSeconds,double InCurrentTimestamp,const FVector & InPosition,const FQuat & InOrientation)
```

[Разбор связанной реализации](symbols-0144.md#sym-143663)

Комментарий исходника

```
Constructor
```

<a id="sym-144959"></a>

## FConcertClientMovement::~FConcertClientMovement

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientMovement.h, строка 18 · prototype

```
FConcertClientMovement::~FConcertClientMovement()
```

[Разбор связанной реализации](symbols-0144.md#sym-143664)

Комментарий исходника

```
Destructor
```

<a id="sym-144960"></a>

## FConcertClientMovement::MoveSmooth

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientMovement.h, строка 27 · prototype

```
void FConcertClientMovement::MoveSmooth(double InDeltaTimeSeconds,FVector & OutPosition,FQuat * OutOrientation=nullptr)
```

[Разбор связанной реализации](symbols-0144.md#sym-143666)

Комментарий исходника

```
Move smoothly over time based on previous and last known positions.

@param InDeltaTimeSeconds:	Time passed since previous call to MoveSmooth.
@param OutPosition:			New position after moving
@param OutOrientation:		New orientation after moving
```

<a id="sym-144961"></a>

## FConcertClientMovement::UpdateLastKnownLocation

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientMovement.h, строка 30 · prototype

```
void FConcertClientMovement::UpdateLastKnownLocation(double InUpdateTimestampSeconds,const FVector & InPosition,const FQuat * InOrientation=nullptr)
```

[Разбор связанной реализации](symbols-0144.md#sym-143665)

Комментарий исходника

```
Update last known location.
```

<a id="sym-144962"></a>

## UConcertClientObjectFactory::PostInitProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientObjectFactory.h, строка 21 · prototype

```
void UConcertClientObjectFactory::PostInitProperties()
```

[Разбор связанной реализации](symbols-0144.md#sym-143671)

Комментарий исходника

```
~ UObject
```

<a id="sym-144963"></a>

## UConcertClientObjectFactory::BeginDestroy

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientObjectFactory.h, строка 22 · prototype

```
void UConcertClientObjectFactory::BeginDestroy()
```

[Разбор связанной реализации](symbols-0144.md#sym-143672)

<a id="sym-144964"></a>

## UConcertClientObjectFactory::FindFactoryForClass

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientObjectFactory.h, строка 28 · prototype

```
const UConcertClientObjectFactory * UConcertClientObjectFactory::FindFactoryForClass(const UClass * Class)
```

[Разбор связанной реализации](symbols-0144.md#sym-143673)

Комментарий исходника

```
Attempt to find a factory that supports the given class.
@note If multiple factories support the given class then the result isn't guaranteed to be deterministic.
```

<a id="sym-144965"></a>

## UConcertClientObjectFactory::SupportsClass

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientObjectFactory.h, строка 33 · function

```
bool UConcertClientObjectFactory::SupportsClass(const UClass * Class) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–36

```
35 Возвращает false
```

<a id="sym-144966"></a>

## UConcertClientObjectFactory::CreateOuter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientObjectFactory.h, строка 42 · function

```
bool UConcertClientObjectFactory::CreateOuter(UObject * & OutOuter,const FString & OuterPathName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-144967"></a>

## UConcertClientObjectFactory::CreateObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientObjectFactory.h, строка 51 · function

```
bool UConcertClientObjectFactory::CreateObject(UObject * & OutObject,UObject * Outer,const UClass * Class,const FName Name,const EObjectFlags Flags) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–54

```
53 Возвращает false
```

<a id="sym-144968"></a>

## UConcertClientObjectFactory::DuplicateObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientObjectFactory.h, строка 60 · function

```
bool UConcertClientObjectFactory::DuplicateObject(UObject * & OutObject,const UObject * SourceObject,UObject * Outer,const UClass * Class,const FName Name,const EObjectFlags Flags) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–63

```
62 Возвращает false
```

<a id="sym-144969"></a>

## UConcertClientObjectFactory::ShouldInitializeObjectsBefore

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientObjectFactory.h, строка 69 · function

```
bool UConcertClientObjectFactory::ShouldInitializeObjectsBefore(const UConcertClientObjectFactory * OtherFactory) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–72

```
71 Возвращает false
```

<a id="sym-144970"></a>

## UConcertClientObjectFactory::InitializeObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientObjectFactory.h, строка 78 · function

```
void UConcertClientObjectFactory::InitializeObjects(TArrayView<UObject * const> Objects) const
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-144971"></a>

## UConcertClientObjectFactory::DestroyObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientObjectFactory.h, строка 86 · function

```
bool UConcertClientObjectFactory::DestroyObject(UObject * Object) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–89

```
88 Возвращает false
```

<a id="sym-144972"></a>

## AConcertClientPresenceActor::AConcertClientPresenceActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientPresenceActor.h, строка 27 · prototype

```
AConcertClientPresenceActor::AConcertClientPresenceActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0144.md#sym-143787)

<a id="sym-144973"></a>

## AConcertClientPresenceActor::IsEditorOnly

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientPresenceActor.h, строка 30 · prototype

```
bool AConcertClientPresenceActor::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143790)

Комментарий исходника

```
AActor interface
```

<a id="sym-144974"></a>

## AConcertClientPresenceActor::IsSelectable

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientPresenceActor.h, строка 33 · function

```
bool AConcertClientPresenceActor::IsSelectable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–36

```
35 Возвращает false
```

<a id="sym-144975"></a>

## AConcertClientPresenceActor::IsListedInSceneOutliner

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientPresenceActor.h, строка 38 · function

```
bool AConcertClientPresenceActor::IsListedInSceneOutliner() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–41

```
40 Возвращает false
```

<a id="sym-144976"></a>

## AConcertClientPresenceActor::SetPresenceName

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientPresenceActor.h, строка 49 · prototype

```
void AConcertClientPresenceActor::SetPresenceName(const FString & InName)
```

[Разбор связанной реализации](symbols-0144.md#sym-143791)

Комментарий исходника

```
Set the presence name.
Called by the presence manager to set the display name of the client on the actor.
@param InName the display name of the client represented by this actor.
```

<a id="sym-144977"></a>

## AConcertClientPresenceActor::SetPresenceColor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientPresenceActor.h, строка 56 · prototype

```
void AConcertClientPresenceActor::SetPresenceColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0144.md#sym-143792)

Комментарий исходника

```
Set the presence color.
Called by the presence manager to set the color of the client on the actor.
@param InColor the color of the client represented by this actor.
```

<a id="sym-144978"></a>

## AConcertClientPresenceActor::HandleEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientPresenceActor.h, строка 62 · prototype

```
void AConcertClientPresenceActor::HandleEvent(const FStructOnScope & InEvent)
```

[Разбор связанной реализации](symbols-0144.md#sym-143793)

Комментарий исходника

```
Handle presence event received from the session for this actor
@param InEvent a concert presence event
```

<a id="sym-144979"></a>

## AConcertClientPresenceActor::InitPresence

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientPresenceActor.h, строка 70 · prototype

```
void AConcertClientPresenceActor::InitPresence(const class UConcertAssetContainer & InAssetContainer,FName DeviceType)
```

[Разбор связанной реализации](symbols-0144.md#sym-143795)

Комментарий исходника

```
Initialize the presence actor from a set of assets representing
HMD, controllers and desktops
@param InAssetContainer the asset container for controller, HMD and laser meshes
@param DeviceType The device type this actor is representing.
```

<a id="sym-144980"></a>

## AConcertClientPresenceActor::ShouldTickIfViewportsOnly

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientPresenceActor.h, строка 72 · prototype

```
bool AConcertClientPresenceActor::ShouldTickIfViewportsOnly() const
```

[Разбор связанной реализации](symbols-0144.md#sym-143788)

<a id="sym-144981"></a>

## AConcertClientPresenceActor::Tick

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientPresenceActor.h, строка 74 · prototype

```
void AConcertClientPresenceActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0144.md#sym-143794)

<a id="sym-144982"></a>

## AConcertClientPresenceActor::UpdateVisibleInGameState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientPresenceActor.h, строка 101 · prototype

```
void AConcertClientPresenceActor::UpdateVisibleInGameState()
```

[Разбор связанной реализации](symbols-0144.md#sym-143789)

<a id="sym-144983"></a>

## AConcertClientVRPresenceActor::HandleEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientVRPresenceActor.h, строка 24 · prototype

```
void AConcertClientVRPresenceActor::HandleEvent(const FStructOnScope & InEvent)
```

[Разбор связанной реализации](symbols-0145.md#sym-144237)

<a id="sym-144984"></a>

## AConcertClientVRPresenceActor::InitPresence

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientVRPresenceActor.h, строка 26 · prototype

```
void AConcertClientVRPresenceActor::InitPresence(const class UConcertAssetContainer & InAssetContainer,FName DeviceType)
```

[Разбор связанной реализации](symbols-0145.md#sym-144240)

<a id="sym-144985"></a>

## AConcertClientVRPresenceActor::SetPresenceColor

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientVRPresenceActor.h, строка 28 · prototype

```
void AConcertClientVRPresenceActor::SetPresenceColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0145.md#sym-144242)

<a id="sym-144986"></a>

## AConcertClientVRPresenceActor::Tick

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientVRPresenceActor.h, строка 30 · prototype

```
void AConcertClientVRPresenceActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0145.md#sym-144239)

<a id="sym-144987"></a>

## AConcertClientVRPresenceActor::UpdateSplineLaser

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientVRPresenceActor.h, строка 53 · prototype

```
void AConcertClientVRPresenceActor::UpdateSplineLaser(class USplineComponent * LaserSplineComponent,const TArray<class USplineMeshComponent * > & LaserSplineMeshComponents,const FVector & InStartLocation,const FVector & InEndLocation)
```

[Разбор связанной реализации](symbols-0145.md#sym-144243)

Комментарий исходника

```
Updates all the segments of the curved laser
```

<a id="sym-144988"></a>

## AConcertClientVRPresenceActor::HideLeftController

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientVRPresenceActor.h, строка 55 · prototype

```
void AConcertClientVRPresenceActor::HideLeftController()
```

[Разбор связанной реализации](symbols-0145.md#sym-144244)

<a id="sym-144989"></a>

## AConcertClientVRPresenceActor::ShowLeftController

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientVRPresenceActor.h, строка 56 · prototype

```
void AConcertClientVRPresenceActor::ShowLeftController()
```

[Разбор связанной реализации](symbols-0145.md#sym-144245)

<a id="sym-144990"></a>

## AConcertClientVRPresenceActor::HideRightController

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientVRPresenceActor.h, строка 58 · prototype

```
void AConcertClientVRPresenceActor::HideRightController()
```

[Разбор связанной реализации](symbols-0145.md#sym-144246)

<a id="sym-144991"></a>

## AConcertClientVRPresenceActor::ShowRightController

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientVRPresenceActor.h, строка 59 · prototype

```
void AConcertClientVRPresenceActor::ShowRightController()
```

[Разбор связанной реализации](symbols-0145.md#sym-144247)

<a id="sym-144992"></a>

## AConcertClientVRPresenceActor::HideLeftLaser

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientVRPresenceActor.h, строка 61 · prototype

```
void AConcertClientVRPresenceActor::HideLeftLaser()
```

[Разбор связанной реализации](symbols-0145.md#sym-144248)

<a id="sym-144993"></a>

## AConcertClientVRPresenceActor::ShowLeftLaser

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientVRPresenceActor.h, строка 62 · prototype

```
void AConcertClientVRPresenceActor::ShowLeftLaser()
```

[Разбор связанной реализации](symbols-0145.md#sym-144249)

<a id="sym-144994"></a>

## AConcertClientVRPresenceActor::HideRightLaser

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientVRPresenceActor.h, строка 64 · prototype

```
void AConcertClientVRPresenceActor::HideRightLaser()
```

[Разбор связанной реализации](symbols-0145.md#sym-144250)

<a id="sym-144995"></a>

## AConcertClientVRPresenceActor::ShowRightLaser

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/ConcertClientVRPresenceActor.h, строка 65 · prototype

```
void AConcertClientVRPresenceActor::ShowRightLaser()
```

[Разбор связанной реализации](symbols-0145.md#sym-144251)

<a id="sym-144996"></a>

## IConcertClientDataStore::~IConcertClientDataStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientDataStore.h, строка 131 · prototype

```
IConcertClientDataStore::~IConcertClientDataStore()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-144997"></a>

## IConcertClientDataStore::FetchOrAdd

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientDataStore.h, строка 149 · function

```
TFuture<TConcertDataStoreResult<T>> IConcertClientDataStore::FetchOrAdd(const FName & Key,const T & InitialValue)
```

AST · строки 149–157

```
153 Возвращает InternalFetchOrAdd<T>(Key, TConcertDataStoreType<T>::AsStructType(InitialValue)).Next([](const FConcertDataStoreResult& Result) { return TConcertDataStoreResult<T>(Result); })
```

<a id="sym-144998"></a>

## IConcertClientDataStore::FetchOrAdd::__anon26a2f3950102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientDataStore.h, строка 154 · function

```
IConcertClientDataStore::FetchOrAdd::__anon26a2f3950102(const FConcertDataStoreResult& Result)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — []
155 Возвращает TConcertDataStoreResult<T>(Result)
```

<a id="sym-144999"></a>

## IConcertClientDataStore::FetchAs

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientDataStore.h, строка 172 · function

```
TFuture<TConcertDataStoreResult<T>> IConcertClientDataStore::FetchAs(const FName & Key) const
```

AST · строки 172–178

```
174 Возвращает InternalFetchAs(Key, TConcertDataStoreType<T>::StructType::StaticStruct(), TConcertDataStoreType<T>::GetFName()).Next([](const FConcertDataStoreResult& Result) { return TConcertDataStoreResult<T>(Result); })
```

<a id="sym-145000"></a>

## IConcertClientDataStore::FetchAs::__anon26a2f3950202

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientDataStore.h, строка 175 · function

```
IConcertClientDataStore::FetchAs::__anon26a2f3950202(const FConcertDataStoreResult& Result)
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — []
176 Возвращает TConcertDataStoreResult<T>(Result)
```


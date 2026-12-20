# Записи 1349001–1350000

[По модулям](README.md) · [Предыдущий том](symbols-1349.md) · [Следующий том](symbols-1351.md)

<a id="sym-1349001"></a>

## FReplayHelper::ResetLevelMap

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 1311 · function

```
void FReplayHelper::ResetLevelMap()
```

AST · строки 1311–1329

```
1313 Вызывает ClearLevelMap()
1315 Вызывает check(World.Get())
1317 Вызывает WeakLevelsByName.Add(World->PersistentLevel->GetOutermost()->GetFName(), World->PersistentLevel)
1319 Перебор — for (ULevelStreaming* LevelStreaming : World->GetStreamingLevels())
1321   Если (LevelStreaming && LevelStreaming->IsLevelVisible())
1323     Если (ULevel* Level = LevelStreaming->GetLoadedLevel())
1325       Вызывает WeakLevelsByName.Add(Level->GetOutermost()->GetFName(), Level)
```

<a id="sym-1349002"></a>

## FReplayHelper::WriteDemoFrame

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 1331 · function

```
void FReplayHelper::WriteDemoFrame(UNetConnection * Connection,FArchive & Ar,TArray<FQueuedDemoPacket> & QueuedPackets,float FrameTime,EWriteDemoFrameFlags Flags)
```

AST · строки 1331–1422

```
1333 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Replay write frame time"), STAT_ReplayWriteDemoFrame, STATGROUP_Net)
1335 Вызывает check(Connection)
1337 Операция — Ar << CurrentLevelIndex
1340 Операция — Ar << FrameTime
1342 Вызывает Cast<UPackageMapClient>(Connection->PackageMap)->AppendExportData(Ar)
1344 Если (HasLevelStreamingFixes())
1346   Объявляет — uint32 NumStreamingLevels = AllLevelStatuses.Num();
1347   Вызывает Ar.SerializeIntPacked(NumLevelsAddedThisFrame)
1349   Цикл — for (uint32 i = NumStreamingLevels - NumLevelsAddedThisFrame; i < NumStreamingLevels; i++)
1351     Операция — Ar << AllLevelStatuses[i].LevelName
1354   Записывает в NumLevelsAddedThisFrame значение 0
1356 Иначе
1359   Объявляет — uint32 NumStreamingLevels = NewStreamingLevelsThisFrame.Num();
1360   Вызывает Ar.SerializeIntPacked(NumStreamingLevels)
1362   Цикл — for (uint32 i = 0; i < NumStreamingLevels; i++)
1364     Объявляет — ULevelStreaming* StreamingLevel = World->GetStreamingLevels()[i];
1367     Объявляет — FString PackageName = StreamingLevel->GetWorldAssetPackageName();
1368     Объявляет — FString PackageNameToLoad = StreamingLevel->PackageNameToLoad.ToString();
1370     Операция — Ar << PackageName
1371     Операция — Ar << PackageNameToLoad
1372     Операция — Ar << StreamingLevel->LevelTransform
1374     Вызывает UE_LOGF(LogDemo, Log, "WriteDemoFrame: StreamingLevel: %ls, %ls", *PackageName, *PackageNameToLoad)
1377   Вызывает NewStreamingLevelsThisFrame.Empty()
1381 Объявляет — TUniquePtr<FScopedStoreArchiveOffset> ScopedOffset(HasLevelStreamingFixes() ? new FScopedStoreArchiveOffset(Ar) : nullptr);
1384 Вызывает SaveExternalData(Connection, Ar)
1387 Если (HasGameSpecificFrameData())
1389   Объявляет — FScopedStoreArchiveOffset ScopedOffset(Ar);
1391   Если (!EnumHasAnyFlags(Flags, EWriteDemoFrameFlags::SkipGameSpecific))
1393     Объявляет — FDemoFrameDataMap Data;
1394     Вызывает FNetworkReplayDelegates::OnWriteGameSpecificFrameData.Broadcast(World.Get(), FrameTime, Data)
1396     Операция — Ar << Data
1400 Перебор — for (FQueuedDemoPacket& DemoPacket : QueuedPackets)
1402   Если (HasLevelStreamingFixes())
1404     Вызывает ensureAlways(DemoPacket.SeenLevelIndex)
1405     Вызывает Ar.SerializeIntPacked(DemoPacket.SeenLevelIndex)
1408   Вызывает WritePacket(Ar, DemoPacket.Data.GetData(), DemoPacket.Data.Num())
1411 Вызывает QueuedPackets.Empty()
1413 Если (HasLevelStreamingFixes())
1415   Объявляет — uint32 EndCountUnsigned = 0;
1416   Вызывает Ar.SerializeIntPacked(EndCountUnsigned)
1420 Объявляет — int32 EndCount = 0;
1421 Операция — Ar << EndCount
```

<a id="sym-1349003"></a>

## FReplayHelper::WritePacket

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 1424 · function

```
void FReplayHelper::WritePacket(FArchive & Ar,uint8 * Data,int32 Count)
```

AST · строки 1424–1428

```
1426 Операция — Ar << Count
1427 Вызывает Ar.Serialize(Data, Count)
```

<a id="sym-1349004"></a>

## FReplayHelper::SaveExternalData

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 1430 · function

```
void FReplayHelper::SaveExternalData(UNetConnection * Connection,FArchive & Ar)
```

AST · строки 1430–1477

```
1432 Вызывает check(Connection && Connection->Driver)
1434 Вызывает SCOPED_NAMED_EVENT(FReplayHelper_SaveExternalData, FColor::Blue)
1435 Перебор — for (TPair<TWeakObjectPtr<UObject>, FNetworkGUID>& Pair : ObjectsWithExternalDataMap)
1437   Если (UObject* Object = Pair.Key.Get())
1439     Если (FExternalDataWrapper* ExternalData = ExternalDataMap.Find(Object))
1441       Если (ExternalData->NumBits > 0)
1443         Объявляет — FNetworkGUID NetworkGUID = ExternalData->NetGUID;
1444         Если (!NetworkGUID.IsValid())
1447           Записывает в NetworkGUID значение Connection->Driver->GetNetGuidCache()->NetGUIDLookup.FindRef(Object)
1450         Если (NetworkGUID.IsValid())
1453           Объявляет — uint32 NumBits = ExternalData->NumBits;
1454           Вызывает Ar.SerializeIntPacked(NumBits)
1457           Операция — Ar << NetworkGUID
1460           Вызывает Ar.Serialize(ExternalData->Data.GetData(), ExternalData->Data.Num())
1462         Иначе
1464           Вызывает UE_LOGF(LogDemo, Warning, "SaveExternalData: Discarding external data for object with no net guid: %ls", *GetNameSafe(Object))
1472 Вызывает ObjectsWithExternalDataMap.Reset()
1473 Вызывает ExternalDataMap.Reset()
1475 Объявляет — uint32 StopCount = 0;
1476 Вызывает Ar.SerializeIntPacked(StopCount)
```

<a id="sym-1349005"></a>

## FReplayHelper::GetLevelPackageName

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 1479 · function

```
FString FReplayHelper::GetLevelPackageName(const ULevel & InLevel)
```

AST · строки 1479–1483

```
1481 Объявляет — FString PathName = InLevel.GetOutermost()->GetFName().ToString();
1482 Возвращает UWorld::RemovePIEPrefix(PathName)
```

<a id="sym-1349006"></a>

## FReplayHelper::GetClampedDeltaSeconds

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 1485 · function

```
float FReplayHelper::GetClampedDeltaSeconds(UWorld * World,const float DeltaSeconds)
```

AST · строки 1485–1497

```
1487 Вызывает check(World != nullptr)
1489 Объявляет — const float RealDeltaSeconds = DeltaSeconds;
1492 Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings();
1493 Объявляет — const float ClampedDeltaSeconds = WorldSettings->FixupDeltaSeconds(DeltaSeconds * WorldSettings->GetEffectiveTimeDilation(), RealDeltaSeconds);
1494 Вызывает check(ClampedDeltaSeconds >= 0.0f)
1496 Возвращает ClampedDeltaSeconds
```

<a id="sym-1349007"></a>

## FReplayHelper::CacheNetGuids

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 1499 · function

```
void FReplayHelper::CacheNetGuids(UNetConnection * Connection)
```

AST · строки 1499–1535

```
1501 Если (Connection && Connection->Driver)
1503   Объявляет — int32 NumValues = 0;
1504   Объявляет — const bool bDeltaCheckpoint = HasDeltaCheckpoints();
1505   Объявляет — const double StartTime = FPlatformTime::Seconds();
1508   Вызывает CheckpointSaveContext.NetGuidCacheSnapshot.Reset()
1509   Записывает в CheckpointSaveContext.NextAmortizedItem значение 0
1510   Записывает в CheckpointSaveContext.NumNetGuidsForRecording значение 0
1512   Цикл — for (auto It = Connection->Driver->GetNetGuidCache()->ObjectLookup.CreateIterator(); It; ++It)
1514     Объявляет — FNetworkGUID& NetworkGUID = It.Key();
1515     Объявляет — FNetGuidCacheObject& CacheObject = It.Value();
1517     Если (bDeltaCheckpoint && !CacheObject.bDirtyForReplay)
1519       Переходит к следующей итерации — continue;
1523     Если (NetworkGUID.IsValid() && CacheObject.Object.Get() && (NetworkGUID.IsStatic() || CacheObject.Object->IsNameStableForNetworking()))
1525       Вызывает CheckpointSaveContext.NetGuidCacheSnapshot.Add({ NetworkGUID, CacheObject })
1527       Записывает в CacheObject.bDirtyForReplay значение false
1529       Операция — ++NumValues
1533   Вызывает UE_LOGF(LogDemo, Verbose, "CacheNetGuids: %d, %.1f ms", NumValues, (FPlatformTime::Seconds() - StartTime) * 1000)
```

<a id="sym-1349008"></a>

## FReplayHelper::ReplicateCheckpointActor

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 1537 · function

```
bool FReplayHelper::ReplicateCheckpointActor(AActor * ToReplicate,UNetConnection * Connection,class FRepActorsCheckpointParams & Params)
```

AST · строки 1537–1588

```
1540 Если (ToReplicate == nullptr || ToReplicate->GetWorld() == nullptr)
1542   Возвращает true
1545 Объявляет — bool bOpenedChannelForDormancy = false;
1547 Объявляет — UActorChannel* ActorChannel = Connection->FindActorChannelRef(ToReplicate);
1549 Если (ActorChannel == nullptr && ToReplicate->NetDormancy > DORM_Awake)
1552   Записывает в ActorChannel значение Cast<UActorChannel>(Connection->CreateChannelByName(NAME_Actor, EChannelCreateFlags::OpenedLocally))
1553   Если (ActorChannel != nullptr)
1555     Вызывает ActorChannel->SetChannelActor(ToReplicate, ESetChannelActorFlags::SkipMarkActive)
1557     Записывает в bOpenedChannelForDormancy значение true
1561 Если (ActorChannel)
1563   Объявляет — const bool bReplicated = ReplicateActor(ToReplicate, Connection, true);
1565   Если (bOpenedChannelForDormancy)
1567     Записывает в ActorChannel->bPendingDormancy значение false
1568     Записывает в ActorChannel->bIsInDormancyHysteresis значение false
1569     Записывает в ActorChannel->Dormant значение true
1571     Если (bReplicated)
1573       Вызывает ActorChannel->Close(EChannelCloseReason::Dormancy)
1576     Вызывает ActorChannel->ConditionalCleanUp(false, EChannelCloseReason::Dormancy)
1579   Объявляет — const double CheckpointTime = FPlatformTime::Seconds();
1581   Если (Params.CheckpointMaxUploadTimePerFrame > 0 && CheckpointTime - Params.StartCheckpointTime > Params.CheckpointMaxUploadTimePerFrame)
1583     Возвращает false
1587 Возвращает true
```

<a id="sym-1349009"></a>

## FReplayHelper::LoadExternalData

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 1590 · function

```
void FReplayHelper::LoadExternalData(FArchive & Ar,const float TimeSeconds)
```

AST · строки 1590–1623

```
1592 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Demo_LoadExternalData"), Demo_LoadExternalData, STATGROUP_Net)
1594 Цикл с условием — while (true)
1596   Объявляет — uint32 ExternalDataNumBits;
1599   Вызывает Ar.SerializeIntPacked(ExternalDataNumBits)
1601   Если (ExternalDataNumBits == 0)
1603     Завершает вызов без значения
1606   Объявляет — FNetworkGUID NetGUID;
1609   Операция — Ar << NetGUID
1611   Объявляет — const int64 ExternalDataNumBytes = ((int64)ExternalDataNumBits + 7) >> 3;
1613   Объявляет — FBitReader Reader(nullptr, ExternalDataNumBits);
1615   Вызывает Ar.Serialize(Reader.GetData(), ExternalDataNumBytes)
1617   Вызывает SetPlaybackNetworkVersions(Reader)
1619   Объявляет — FReplayExternalDataArray& ExternalDataArray = ExternalDataToObjectMap.FindOrAdd(NetGUID);
1621   Вызывает ExternalDataArray.Add(new FReplayExternalData(MoveTemp(Reader), TimeSeconds))
```

<a id="sym-1349010"></a>

## FReplayHelper::SetExternalDataForObject

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 1626 · function

```
bool FReplayHelper::SetExternalDataForObject(UNetConnection * Connection,UObject * OwningObject,const uint8 * Src,const int32 NumBits)
```

AST · строки 1626–1655

```
1628 Вызывает check(Connection && Connection->Driver)
1631 Объявляет — FNetworkGUID NetworkGUID = Connection->Driver->GetNetGuidCache()->NetGUIDLookup.FindRef(OwningObject);
1633 Если (!ExternalDataMap.Contains(OwningObject))
1635   Вызывает ObjectsWithExternalDataMap.Add(OwningObject, NetworkGUID)
1637   Объявляет — FExternalDataWrapper ExternalData;
1638   Записывает в ExternalData.NetGUID значение NetworkGUID
1639   Записывает в ExternalData.NumBits значение NumBits
1641   Объявляет — const int32 NumBytes = (NumBits + 7) >> 3;
1643   Вызывает ExternalData.Data.AddUninitialized(NumBytes)
1644   Вызывает FMemory::Memcpy(ExternalData.Data.GetData(), Src, NumBytes)
1646   Вызывает ExternalDataMap.Emplace(OwningObject, MoveTemp(ExternalData))
1647   Возвращает true
1649 Иначе
1651   Вызывает UE_LOGF(LogDemo, Warning, "SetExternalDataForObject: Discarding external data for object, already exists: %ls", *GetNameSafe(OwningObject))
1654 Возвращает false
```

<a id="sym-1349011"></a>

## FReplayHelper::FCheckpointSaveStateContext::CountBytes

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 1657 · function

```
void FReplayHelper::FCheckpointSaveStateContext::CountBytes(FArchive & Ar) const
```

Границы Ctags · строки 1657–1669

```
1659 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "FCheckpointSaveStateContext::CountBytes")
1661 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("CheckpointAckState", CheckpointAckState.CountBytes(Ar))
1662 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("PendingCheckpointActors", PendingCheckpointActors.CountBytes(Ar))
1663 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("PendingActorToIndex", PendingActorToIndex.CountBytes(Ar))
1664 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("DeltaCheckpointData", DeltaCheckpointData.CountBytes(Ar))
1665 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("DeltaChannelCloseKeys", DeltaChannelCloseKeys.CountBytes(Ar))
1666 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("NetGuidCacheSnapshot", NetGuidCacheSnapshot.CountBytes(Ar))
1667 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("CheckpointDeletedNetStartupActors", CheckpointDeletedNetStartupActors.CountBytes(Ar))
1668 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("NameTableMap", NameTableMap.CountBytes(Ar))
```

<a id="sym-1349012"></a>

## FReplayHelper::Serialize

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 1671 · function

```
void FReplayHelper::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 1671–1763

```
1673 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "FReplayHelper::Serialize")
1675 Если (Ar.IsCountingMemory())
1677   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("UniqueStreamingLevels", UniqueStreamingLevels.CountBytes(Ar))
1678   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("NewStreamingLevelsThisFrame", NewStreamingLevelsThisFrame.CountBytes(Ar))
1680   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("PlaybackDemoHeader", PlaybackDemoHeader.CountBytes(Ar))
1682   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("LevelNamesAndTimes", LevelNamesAndTimes.CountBytes(Ar)
1684   Перебор — for (const FLevelNameAndTime& LevelNameAndTime : LevelNamesAndTimes)
1686     Вызывает LevelNameAndTime.CountBytes(Ar)
1688   Фрагмент с неоднозначным синтаксисом — )
1688   Операция — ;
1690   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("AllLevelStatuses", AllLevelStatuses.CountBytes(Ar)
1692   Перебор — for (const FLevelStatus& LevelStatus : AllLevelStatuses)
1694     Вызывает LevelStatus.CountBytes(Ar)
1696   Фрагмент с неоднозначным синтаксисом — )
1696   Операция — ;
1698   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("LevelStatusesByName", LevelStatusesByName.CountBytes(Ar)
1700   Перебор — for (const auto& LevelStatusNamePair : LevelStatusesByName)
1702     Вызывает LevelStatusNamePair.Key.CountBytes(Ar)
1704   Фрагмент с неоднозначным синтаксисом — )
1704   Операция — ;
1706   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("LevelStatusIndexByLevel", LevelStatusIndexByLevel.CountBytes(Ar))
1707   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("SeenLevelStatuses", SeenLevelStatuses.CountBytes(Ar))
1708   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("LevelsPendingFastForward", LevelsPendingFastForward.CountBytes(Ar))
1709   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("ObjectsWithExternalDataMap", ObjectsWithExternalDataMap.CountBytes(Ar))
1710   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("ExternalDataMap", ExternalDataMap.CountBytes(Ar))
1711   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("CheckpointSaveContext", CheckpointSaveContext.CountBytes(Ar))
1713   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("QueuedDemoPackets", QueuedDemoPackets.CountBytes(Ar)
1715   Перебор — for (const FQueuedDemoPacket& QueuedPacket : QueuedDemoPackets)
1717     Вызывает QueuedPacket.CountBytes(Ar)
1719   Фрагмент с неоднозначным синтаксисом — )
1719   Операция — ;
1721   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("QueuedCheckpointPackets", QueuedCheckpointPackets.CountBytes(Ar)
1723   Перебор — for (const FQueuedDemoPacket& QueuedPacket : QueuedCheckpointPackets)
1725     Вызывает QueuedPacket.CountBytes(Ar)
1727   Фрагмент с неоднозначным синтаксисом — )
1727   Операция — ;
1729   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("ExternalDataToObjectMap", ExternalDataToObjectMap.CountBytes(Ar)
1731   Перебор — for (const auto& ExternalDataToObjectPair : ExternalDataToObjectMap)
1733     Вызывает ExternalDataToObjectPair.Value.CountBytes(Ar)
1735   Фрагмент с неоднозначным синтаксисом — )
1735   Операция — ;
1737   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("PlaybackFrames", PlaybackFrames.CountBytes(Ar)
1739   Перебор — for (auto& Frame : PlaybackFrames)
1741     Вызывает Frame.Value.CountBytes(Ar)
1743   Фрагмент с неоднозначным синтаксисом — )
1743   Операция — ;
1745   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("RecordingDeletedNetStartupActors", RecordingDeletedNetStartupActors.CountBytes(Ar)
1747   Перебор — for (FString& ActorString : RecordingDeletedNetStartupActors)
1749     Операция — Ar << ActorString
1751   Фрагмент с неоднозначным синтаксисом — )
1751   Операция — ;
1753   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("RecordingDeletedNetStartupActors", RecordingDeletedNetStartupActors.CountBytes(Ar)
1755   Перебор — for (FString& ActorString : RecordingDeletedNetStartupActors)
1757     Операция — Ar << ActorString
1759   Фрагмент с неоднозначным синтаксисом — )
1759   Операция — ;
1761   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("WeakLevelsByName", WeakLevelsByName.CountBytes(Ar))
```

<a id="sym-1349013"></a>

## FReplayHelper::ReplicateActor

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 1765 · function

```
bool FReplayHelper::ReplicateActor(AActor * Actor,UNetConnection * Connection,bool bMustReplicate)
```

AST · строки 1765–1824

```
1767 Если (UNetDriver::IsDormInitialStartupActor(Actor))
1769   Возвращает false
1772 Вызывает check(Connection && Connection->Driver)
1774 Объявляет — const int32 OriginalOutBunches = Connection->Driver->OutBunches;
1776 Объявляет — bool bDidReplicateActor = false;
1778 Вызывает Actor->CallPreReplication(Connection->Driver)
1781 Объявляет — FScopedActorRoleSwap RoleSwap(Actor);
1783 Если ((Actor->GetRemoteRole() != ROLE_None || Actor->GetTearOff()) && (Actor == Connection->PlayerController || Cast<APlayerController>(Actor) == nullptr))
1785   Объявляет — const bool bShouldHaveChannel = Actor->bRelevantForNetworkReplays && !Actor->GetTearOff() && (!Actor->IsNetStartupActor() || Connection->ClientHasInitializedLevel(Actor->GetLevel()));
1790   Объявляет — UActorChannel* Channel = Connection->FindActorChannelRef(Actor);
1792   Если (bShouldHaveChannel && Channel == nullptr)
1795     Записывает в Channel значение (UActorChannel*)Connection->CreateChannelByName(NAME_Actor, EChannelCreateFlags::OpenedLocally)
1796     Если (Channel != nullptr)
1798       Вызывает Channel->SetChannelActor(Actor, ESetChannelActorFlags::None)
1802   Если (Channel != nullptr && !Channel->Closing)
1805     Записывает в bDidReplicateActor значение (Channel->ReplicateActor() > 0)
1808     Если (!bShouldHaveChannel)
1810       Если (Connection->ResendAllDataState == EResendAllDataState::None)
1812         Вызывает Channel->Close(Actor->GetTearOff() ? EChannelCloseReason::TearOff : EChannelCloseReason::Destroyed)
1818 Если (bMustReplicate && !HasDeltaCheckpoints() && Connection->Driver->OutBunches == OriginalOutBunches)
1820   Вызывает UE_LOGF(LogDemo, Error, "DemoReplicateActor: bMustReplicate is true but nothing was sent: %ls", *GetNameSafe(Actor))
1823 Возвращает bDidReplicateActor
```

<a id="sym-1349014"></a>

## FReplayHelper::ReadDemoFrame

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 1826 · function

```
bool FReplayHelper::ReadDemoFrame(UNetConnection * Connection,FArchive & Ar,TArray<FPlaybackPacket> & InPlaybackPackets,const bool bForLevelFastForward,const FArchivePos MaxArchiveReadPos,float * OutTime)
```

AST · строки 1826–2061

```
1828 Вызывает SCOPED_NAMED_EVENT(FReplayHelper_ReadDemoFrame, FColor::Purple)
1830 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ReadDemoFrame"), ReadDemoFrame, STATGROUP_Net)
1832 Вызывает check(!bForLevelFastForward || HasLevelStreamingFixes())
1833 Вызывает check(Connection)
1835 Если (Ar.IsError())
1837   Вызывает UE_LOGF(LogDemo, Error, "FReplayHelper::ReadDemoFrame: Archive Error")
1838   Вызывает NotifyReplayError(EReplayResult::Serialization)
1839   Возвращает false
1842 Если (Ar.AtEnd())
1844   Возвращает false
1847 Если (UE::Net::EHandleNetResult::Handled == ReplayStreamer->HandleLastError(ResultManager))
1849   Вызывает NotifyReplayError(EReplayResult::StreamerError)
1850   Возвращает false
1856 Если (!bIsLoadingCheckpoint && !ReplayStreamer->IsDataAvailable())
1858   Возвращает false
1861 Объявляет — int32 ReadCurrentLevelIndex = 0;
1863 Операция — Ar << ReadCurrentLevelIndex
1865 Объявляет — float TimeSeconds = 0.0f;
1867 Операция — Ar << TimeSeconds
1869 Если (OutTime)
1871   Записывает в *OutTime значение TimeSeconds
1875 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Demo_ReceiveExports"), Demo_ReceiveExports, STATGROUP_Net)
1876 Вызывает CastChecked<UPackageMapClient>(Connection->PackageMap)->ReceiveExportData(Ar)
1881 Объявляет — const bool bAppendPackets = bIsLoadingCheckpoint || bForLevelFastForward || LatestReadFrameTime < TimeSeconds;
1883 Записывает в LatestReadFrameTime значение FMath::Max(LatestReadFrameTime, TimeSeconds)
1885 Если (HasLevelStreamingFixes())
1887   Объявляет — uint32 NumStreamingLevels = 0;
1888   Вызывает Ar.SerializeIntPacked(NumStreamingLevels)
1892   Объявляет — const bool bAddToSeenList = bAppendPackets && !bForLevelFastForward;
1894   Цикл — for (uint32 i = 0; i < NumStreamingLevels; i++)
1896     Объявляет — FString NameTemp;
1897     Операция — Ar << NameTemp
1899     Если (bAddToSeenList)
1903       Объявляет — const FLevelStatus& LevelStatus = FindOrAddLevelStatus(MoveTemp(NameTemp));
1904       Вызывает SeenLevelStatuses.Add(LevelStatus.LevelIndex)
1908 Иначе
1911   Объявляет — uint32 NumStreamingLevels = 0;
1912   Вызывает Ar.SerializeIntPacked(NumStreamingLevels)
1914   Цикл — for (uint32 i = 0; i < NumStreamingLevels; ++i)
1916     Объявляет — FString PackageName;
1917     Объявляет — FString PackageNameToLoad;
1918     Объявляет — FTransform LevelTransform;
1920     Операция — Ar << PackageName
1921     Операция — Ar << PackageNameToLoad
1922     Операция — Ar << LevelTransform
1925     Объявляет — bool bFound = false;
1927     Перебор — for (ULevelStreaming* StreamingLevel : World->GetStreamingLevels())
1929       Объявляет — FString SrcPackageName = StreamingLevel->GetWorldAssetPackageName();
1930       Объявляет — FString SrcPackageNameToLoad = StreamingLevel->PackageNameToLoad.ToString();
1932       Если (SrcPackageName == PackageName && SrcPackageNameToLoad == PackageNameToLoad)
1934         Записывает в bFound значение true
1935         Выходит из ближайшего цикла или switch — break;
1939     Если (bFound)
1941       Переходит к следующей итерации — continue;
1944     Объявляет — ULevelStreamingDynamic* StreamingLevel = NewObject<ULevelStreamingDynamic>(World.Get(), NAME_None, RF_NoFlags, nullptr);
1946     Вызывает StreamingLevel->SetShouldBeLoaded(true)
1947     Вызывает StreamingLevel->SetShouldBeVisible(true)
1948     Записывает в StreamingLevel->bShouldBlockOnLoad значение false
1949     Записывает в StreamingLevel->bInitiallyLoaded значение true
1950     Записывает в StreamingLevel->bInitiallyVisible значение true
1951     Записывает в StreamingLevel->LevelTransform значение LevelTransform
1953     Записывает в StreamingLevel->PackageNameToLoad значение FName(*PackageNameToLoad)
1954     Вызывает StreamingLevel->SetWorldAssetByPackageName(FName(*PackageName))
1956     Вызывает World->AddStreamingLevel(StreamingLevel)
1958     Вызывает UE_LOGF(LogDemo, Log, "ReadDemoFrame: Loading streamingLevel: %ls, %ls", *PackageName, *PackageNameToLoad)
1962 Если (Ar.IsError())
1964   Вызывает UE_LOGF(LogDemo, Error, "FReplayHelper::ReadDemoFrame: Failed to read demo ServerDeltaTime")
1965   Вызывает NotifyReplayError(EReplayResult::Serialization)
1966   Возвращает false
1969 Объявляет — FArchivePos SkipExternalOffset = 0;
1970 Если (HasLevelStreamingFixes())
1972   Операция — Ar << SkipExternalOffset
1975 Если (!bForLevelFastForward)
1978   Вызывает LoadExternalData(Ar, TimeSeconds)
1980 Иначе
1982   Вызывает Ar.Seek(Ar.Tell() + SkipExternalOffset)
1985 Объявляет — FArchivePos SkipGameSpecificOffset = 0;
1986 Если (HasGameSpecificFrameData())
1988   Операция — Ar << SkipGameSpecificOffset
1990   Если ((SkipGameSpecificOffset > 0) && !bForLevelFastForward)
1992     Объявляет — FDemoFrameDataMap Data;
1993     Операция — Ar << Data
1995     Если (Data.Num() > 0)
1997       Вызывает PlaybackFrames.Emplace(TimeSeconds, MoveTemp(Data))
2000   Иначе
2002     Вызывает Ar.Seek(Ar.Tell() + SkipGameSpecificOffset)
2007 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Demo_ReadPackets"), Demo_ReadPackets, STATGROUP_Net)
2009 Объявляет — FPlaybackPacket ScratchPacket;
2010 Записывает в ScratchPacket.TimeSeconds значение TimeSeconds
2011 Записывает в ScratchPacket.LevelIndex значение ReadCurrentLevelIndex
2012 Записывает в ScratchPacket.SeenLevelIndex значение INDEX_NONE
2014 Объявляет — const EReadPacketMode ReadPacketMode = bAppendPackets ? EReadPacketMode::Default : EReadPacketMode::SkipData;
2016 Цикл с условием — while ((MaxArchiveReadPos == 0) || (Ar.Tell() < MaxArchiveReadPos))
2018   Если (HasLevelStreamingFixes())
2020     Вызывает Ar.SerializeIntPacked(ScratchPacket.SeenLevelIndex)
2023   Выбор ветви — switch (ReadPacket(Ar, ScratchPacket.Data, ReadPacketMode))
2025     Ветка EReadPacketState::Error
2027       Вызывает UE_LOGF(LogDemo, Error, "FReplayHelper::ReadDemoFrame: ReadPacket failed.")
2028       Вызывает NotifyReplayError(EReplayResult::Serialization)
2029       Возвращает false
2032     Ветка EReadPacketState::Success
2034       Если (EReadPacketMode::SkipData == ReadPacketMode)
2036         Переходит к следующей итерации — continue;
2039       Вызывает InPlaybackPackets.Emplace(MoveTemp(ScratchPacket))
2040       Записывает в ScratchPacket.Data значение TArray<uint8>()
2041       Выходит из ближайшего цикла или switch — break;
2044     Ветка EReadPacketState::End
2046       Возвращает true
2049     Ветка default
2051       Вызывает check(false)
2052       Возвращает false
2059 Вызывает check(false)
2060 Возвращает false
```

<a id="sym-1349015"></a>

## FReplayHelper::ReadPacket

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 2063 · function

```
const FReplayHelper::EReadPacketState FReplayHelper::ReadPacket(FArchive & Archive,TArray<uint8> & OutBuffer,const EReadPacketMode Mode)
```

AST · строки 2063–2109

```
2065 Объявляет — const bool bSkipData = (EReadPacketMode::SkipData == Mode);
2067 Объявляет — int32 BufferSize = 0;
2068 Операция — Archive << BufferSize
2070 Если (UNLIKELY(Archive.IsError()))
2072   Вызывает UE_LOGF(LogDemo, Error, "FReplayHelper::ReadPacket: Failed to read demo OutBufferSize")
2073   Возвращает EReadPacketState::Error
2076 Если (BufferSize == 0)
2078   Возвращает EReadPacketState::End
2081 Иначе
2081   Если (UNLIKELY(BufferSize > FReplayHelper::MAX_DEMO_READ_WRITE_BUFFER))
2083     Вызывает UE_LOG(LogDemo, Error, TEXT("FReplayHelper::ReadPacket: OutBufferSize > MAX_DEMO_READ_WRITE_BUFFER"))
2084     Возвращает EReadPacketState::Error
2086   Иначе
2086     Если (UNLIKELY(BufferSize < 0))
2088       Вызывает UE_LOGF(LogDemo, Error, "FReplayHelper::ReadPacket: OutBufferSize < 0")
2089       Возвращает EReadPacketState::Error
2092 Если (bSkipData)
2094   Вызывает Archive.Seek(Archive.Tell() + static_cast<int64>(BufferSize))
2096 Иначе
2098   Вызывает OutBuffer.SetNumUninitialized(BufferSize, EAllowShrinking::No)
2099   Вызывает Archive.Serialize(OutBuffer.GetData(), BufferSize)
2102 Если (UNLIKELY(Archive.IsError()))
2104   Вызывает UE_LOGF(LogDemo, Error, "FReplayHelper::ReadPacket: Failed to read demo file packet")
2105   Возвращает EReadPacketState::Error
2108 Возвращает EReadPacketState::Success
```

<a id="sym-1349016"></a>

## FReplayHelper::ShouldSaveCheckpoint

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 2111 · function

```
bool FReplayHelper::ShouldSaveCheckpoint() const
```

AST · строки 2111–2116

```
2113 Объявляет — const double CHECKPOINT_DELAY = CVarCheckpointUploadDelayInSeconds.GetValueOnAnyThread();
2115 Возвращает (bPendingCheckpointRequest || ((DemoCurrentTime - LastCheckpointTime) > CHECKPOINT_DELAY))
```

<a id="sym-1349017"></a>

## FReplayHelper::GetCheckpointSaveMaxMSPerFrame

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 2118 · function

```
float FReplayHelper::GetCheckpointSaveMaxMSPerFrame() const
```

AST · строки 2118–2127

```
2120 Объявляет — const float CVarValue = CVarCheckpointSaveMaxMSPerFrameOverride.GetValueOnAnyThread();
2121 Если (CVarValue >= 0.0f)
2123   Возвращает CVarValue
2126 Возвращает CheckpointSaveMaxMSPerFrame
```

<a id="sym-1349018"></a>

## FReplayHelper::ResetState

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 2129 · function

```
void FReplayHelper::ResetState()
```

AST · строки 2129–2139

```
2131 Записывает в DemoFrameNum значение 0
2132 Записывает в LatestReadFrameTime значение 0.0f
2133 Записывает в bIsLoadingCheckpoint значение false
2134 Записывает в LastCheckpointTime значение 0.0f
2135 Вызывает ExternalDataToObjectMap.Empty()
2136 Вызывает PlaybackFrames.Empty()
2138 Вызывает ClearLevelStreamingState()
```

<a id="sym-1349019"></a>

## FReplayHelper::OnLevelAddedToWorld

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 2141 · function

```
void FReplayHelper::OnLevelAddedToWorld(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 2141–2167

```
2143 Вызывает LLM_SCOPE(ELLMTag::Replays)
2145 Если (InLevel && !InLevel->bClientOnlyVisible && (World == InWorld) && InWorld->IsPlayingReplay())
2147   Если (HasLevelStreamingFixes() && !NewStreamingLevelsThisFrame.Contains(InLevel) && !LevelsPendingFastForward.Contains(InLevel))
2149     Объявляет — FLevelStatus& LevelStatus = FindOrAddLevelStatus(*InLevel);
2152     Если (!LevelStatus.bHasBeenSeen)
2154       Записывает в LevelStatus.bIsReady значение true
2159     Иначе
2159       Если (!LevelStatus.bIsReady)
2161         Вызывает NewStreamingLevelsThisFrame.Add(InLevel)
2165   Вызывает WeakLevelsByName.Add(InLevel->GetOutermost()->GetFName(), InLevel)
```

<a id="sym-1349020"></a>

## FReplayHelper::OnLevelRemovedFromWorld

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 2169 · function

```
void FReplayHelper::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 2169–2192

```
2171 Если (InLevel && !InLevel->bClientOnlyVisible && (World == InWorld) && InWorld->IsPlayingReplay())
2173   Если (HasLevelStreamingFixes())
2175     Объявляет — const FString LevelPackageName = GetLevelPackageName(*InLevel);
2176     Если (LevelStatusesByName.Contains(LevelPackageName))
2178       Объявляет — FLevelStatus& LevelStatus = GetLevelStatus(LevelPackageName);
2179       Записывает в LevelStatus.bIsReady значение false
2182       Вызывает LevelsPendingFastForward.Remove(InLevel)
2183       Вызывает NewStreamingLevelsThisFrame.Remove(InLevel)
2187   Вызывает WeakLevelsByName.Remove(InLevel->GetOutermost()->GetFName())
2191 Вызывает LevelStatusIndexByLevel.Remove(InLevel)
```

<a id="sym-1349021"></a>

## FReplayHelper::AddOrUpdateEvent

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 2194 · function

```
void FReplayHelper::AddOrUpdateEvent(const FString & Name,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

AST · строки 2194–2204

```
2196 Объявляет — const uint32 SavedTimeMS = GetDemoCurrentTimeInMS();
2198 Если (ReplayStreamer.IsValid())
2200   Вызывает ReplayStreamer->AddOrUpdateEvent(Name, SavedTimeMS, Group, Meta, Data)
2203 Вызывает UE_LOGF(LogDemo, Verbose, "AddOrUpdateEvent %ls.%ls. Total: %i, Time: %2.2f", *Group, *Name, Data.Num(), float(SavedTimeMS))
```

<a id="sym-1349022"></a>

## FReplayHelper::ReadDeletedStartupActors

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 2206 · function

```
void FReplayHelper::ReadDeletedStartupActors(UNetConnection * Connection,FArchive & Ar,TSet<FString> & DeletedStartupActors)
```

AST · строки 2206–2219

```
2208 Объявляет — TArray<FString> TempList;
2209 Операция — Ar << TempList
2211 Вызывает DeletedStartupActors.Reserve(TempList.Num())
2213 Перебор — for (FString& Path : TempList)
2215   Вызывает GEngine->NetworkRemapPath(Connection, Path, true)
2217   Вызывает DeletedStartupActors.Emplace(MoveTemp(Path))
```

<a id="sym-1349023"></a>

## FReplayHelper::SetAnalyticsProvider

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 2221 · function

```
void FReplayHelper::SetAnalyticsProvider(TSharedPtr<IAnalyticsProvider> InProvider)
```

AST · строки 2221–2229

```
2223 Записывает в AnalyticsProvider значение InProvider
2225 Если (ReplayStreamer.IsValid())
2227   Вызывает ReplayStreamer->SetAnalyticsProvider(InProvider)
```

<a id="sym-1349024"></a>

## LexToString

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 2231 · function

```
const TCHAR * LexToString(EReplayHeaderFlags Flag)
```

AST · строки 2231–2255

```
2233 Выбор ветви — switch (Flag)
2235   Ветка EReplayHeaderFlags::ClientRecorded
2236     Возвращает TEXT("ClientRecorded")
2237   Ветка EReplayHeaderFlags::HasStreamingFixes
2238     Возвращает TEXT("HasStreamingFixes")
2239   Ветка EReplayHeaderFlags::DeltaCheckpoints
2240     Возвращает TEXT("DeltaCheckpoints")
2241   Ветка EReplayHeaderFlags::GameSpecificFrameData
2242     Возвращает TEXT("GameSpecificFrameData")
2243   Ветка EReplayHeaderFlags::ReplayConnection
2244     Возвращает TEXT("ReplayConnection")
2245   Ветка EReplayHeaderFlags::ActorPrioritizationEnabled
2246     Возвращает TEXT("ActorPrioritizationEnabled")
2247   Ветка EReplayHeaderFlags::NetRelevancyEnabled
2248     Возвращает TEXT("NetRelevancyEnabled")
2249   Ветка EReplayHeaderFlags::AsyncRecorded
2250     Возвращает TEXT("AsyncRecorded")
2251   Ветка default
2252     Вызывает check(false)
2253     Возвращает TEXT("Unknown")
```

<a id="sym-1349025"></a>

## FReplayHelper::RequestCheckpoint

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 2257 · function

```
void FReplayHelper::RequestCheckpoint()
```

Выполняет присваивание bPendingCheckpointRequest из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2257–2260

```
2259 Записывает в bPendingCheckpointRequest значение true
```

<a id="sym-1349026"></a>

## FReplayHelper::RemoveActorFromCheckpoint

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 2262 · function

```
void FReplayHelper::RemoveActorFromCheckpoint(UNetConnection * Connection,AActor * Actor)
```

AST · строки 2262–2306

```
2264 Вызывает check(Connection)
2267 Если (CheckpointSaveContext.CheckpointSaveState == ECheckpointSaveState::ProcessCheckpointActors)
2270   Если (UActorChannel* Channel = Connection->FindActorChannelRef(Actor))
2272     Если (Channel->ChIndex != INDEX_NONE)
2275       Если (int32* PendingIndex = CheckpointSaveContext.PendingActorToIndex.Find(Actor))
2277         Если (CheckpointSaveContext.PendingCheckpointActors.IsValidIndex(*PendingIndex) && (*PendingIndex >= CheckpointSaveContext.NextAmortizedItem) && (CheckpointSaveContext.PendingCheckpointActors[*PendingIndex].Actor.Get() == Actor))
2281           Вызывает UE_LOGF(LogDemo, Verbose, "Removing actor while it is still in the PendingCheckpointActors list: %ls", *GetNameSafe(Actor))
2283           Объявляет — FRepActorsCheckpointParams Params { FPlatformTime::Seconds(), (double)GetCheckpointSaveMaxMSPerFrame() / 1000 };
2290           Объявляет — TArrayView<FPendingCheckPointActor> PendingView(CheckpointSaveContext.PendingCheckpointActors);
2291           Объявляет — int32 ActorIndex = 0;
2294           Вызывает ProcessCheckpointActors(Connection, PendingView.Slice(*PendingIndex, 1), ActorIndex, Params)
2297           Записывает в CheckpointSaveContext.PendingCheckpointActors[*PendingIndex].Actor значение nullptr
2300           Вызывает Connection->AddReservedChannel(Channel->ChIndex)
```

<a id="sym-1349027"></a>

## FReplayHelper::NotifyActorDestroyed

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 2308 · function

```
void FReplayHelper::NotifyActorDestroyed(UNetConnection * Connection,AActor * Actor)
```

AST · строки 2308–2344

```
2310 Вызывает check(Actor)
2311 Вызывает check(Connection)
2313 Объявляет — const bool bNetStartup = Actor->IsNetStartupActor();
2314 Объявляет — const bool bActorRewindable = Actor->bReplayRewindable;
2315 Объявляет — const bool bDeltaCheckpoint = HasDeltaCheckpoints();
2317 Если (bNetStartup)
2319   Объявляет — const FString FullName = Actor->GetFullName();
2323   Вызывает UE_CLOGF(bActorRewindable, LogDemo, Warning, "Replay Rewindable Actor destroyed during recording. Replay may show artifacts (%ls)", *FullName)
2325   Вызывает UE_LOGF(LogDemo, VeryVerbose, "NotifyActorDestroyed: adding actor to deleted startup list: %ls", *FullName)
2326   Вызывает RecordingDeletedNetStartupActors.Add(FullName)
2328   Если (bDeltaCheckpoint)
2330     Вызывает RecordingDeltaCheckpointData.RecordingDeletedNetStartupActors.Add(FullName)
2333 Иначе
2335   Если (bDeltaCheckpoint)
2337     Объявляет — FNetworkGUID NetGUID = Connection->Driver->GetNetGuidCache()->NetGUIDLookup.FindRef(Actor);
2338     Если (NetGUID.IsValid())
2340       Вызывает RecordingDeltaCheckpointData.DestroyedDynamicActors.Add(NetGUID)
```

<a id="sym-1349028"></a>

## FReplayHelper::NotifyReplayError

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 2346 · function

```
void FReplayHelper::NotifyReplayError(UE::Net::TNetResult<EReplayResult> && Result)
```

AST · строки 2346–2349

```
2348 Вызывает ResultManager.HandleNetResult(MoveTemp(Result))
```

<a id="sym-1349029"></a>

## FReplayHelper::ResetDeltaCheckpointTracking

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 2351 · function

```
void FReplayHelper::ResetDeltaCheckpointTracking(UNetConnection * Connection)
```

AST · строки 2351–2379

```
2353 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ReplayResetDeltaCheckpoint time"), STAT_ReplayResetDeltaCheckpoint, STATGROUP_Net)
2355 Если (Connection)
2357   Если (UNetDriver* Driver = Connection->GetDriver())
2360     Объявляет — FNetworkObjectList& NetworkObjects = Driver->GetNetworkObjectList();
2361     Вызывает NetworkObjects.ResetReplayDirtyTracking()
2364     Если (FNetGUIDCache* GuidCache = Connection->Driver->GetNetGuidCache().Get())
2366       Вызывает GuidCache->ResetReplayDirtyTracking()
2370     Перебор — for (FObjectReplicator* Replicator : Driver->AllOwnedReplicators)
2372       Если (Replicator)
2374         Вызывает Replicator->ResetReplayDirtyTracking()
```

<a id="sym-1349030"></a>

## FReplayResultHandler::InitResultHandler

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 2381 · function

```
void FReplayResultHandler::InitResultHandler(FReplayHelper * InReplayHelper)
```

Выполняет присваивание ReplayHelper из InReplayHelper. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2381–2384

```
2383 Записывает в ReplayHelper значение InReplayHelper
```

<a id="sym-1349031"></a>

## FReplayResultHandler::HandleNetResult

Source/Runtime/Engine/Private/ReplayHelper.cpp, строка 2386 · function

```
UE::Net::EHandleNetResult FReplayResultHandler::HandleNetResult(UE::Net::FNetResult && InResult)
```

AST · строки 2386–2412

```
2388 Объявляет — using namespace UE::Net;
2390 Вызывает UE_LOGF(LogDemo, Error, "FReplayResultHandler::HandleNetResult:")
2392 Цикл — for (FNetResult::FConstIterator It(InResult); It; ++It)
2394   Вызывает UE_LOGF(LogDemo, Error, " - %ls", ToCStr(It->DynamicToString()))
2397 Объявляет — TNetResult<EReplayResult>* CastedResult = Cast<EReplayResult>(&InResult);
2399 Если (CastedResult && ReplayHelper)
2401   Если (ReplayHelper->bRecording)
2403     Вызывает ReplayHelper->OnReplayRecordError.ExecuteIfBound(*CastedResult)
2405   Иначе
2407     Вызывает ReplayHelper->OnReplayPlaybackError.ExecuteIfBound(*CastedResult)
2411 Возвращает EHandleNetResult::Handled
```

<a id="sym-1349032"></a>

## UReplayNetConnection::UReplayNetConnection

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 18 · function

```
UReplayNetConnection::UReplayNetConnection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–25

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в MaxPacket значение MAX_REPLAY_PACKET
21 Вызывает SetInternalAck(true)
22 Вызывает SetReplay(true)
23 Вызывает SetAutoFlush(true)
24 Вызывает SetUnlimitedBunchSizeAllowed(true)
```

<a id="sym-1349033"></a>

## UReplayNetConnection::InitConnection

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 27 · function

```
void UReplayNetConnection::InitConnection(UNetDriver * InDriver,EConnectionState InState,const FURL & InURL,int32 InConnectionSpeed,int32 InMaxPacket)
```

AST · строки 27–43

```
30 Вызывает Super::InitConnection(InDriver, InState, InURL, InConnectionSpeed)
32 Записывает в MaxPacket значение (InMaxPacket == 0 || InMaxPacket > MAX_REPLAY_PACKET) ? MAX_REPLAY_PACKET : InMaxPacket
34 Вызывает SetInternalAck(true)
35 Вызывает SetReplay(true)
36 Вызывает SetAutoFlush(true)
37 Вызывает SetUnlimitedBunchSizeAllowed(true)
39 Вызывает InitSendBuffer()
41 Вызывает ReplayHelper.Init(InURL)
42 Записывает в ReplayHelper.bRecording значение true
```

<a id="sym-1349034"></a>

## UReplayNetConnection::CleanUp

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 45 · function

```
void UReplayNetConnection::CleanUp()
```

AST · строки 45–53

```
47 Вызывает Super::CleanUp()
49 Вызывает ReplayHelper.StopReplay()
51 Вызывает FWorldDelegates::LevelRemovedFromWorld.Remove(OnLevelRemovedFromWorldHandle)
52 Вызывает FWorldDelegates::LevelAddedToWorld.Remove(OnLevelAddedToWorldHandle)
```

<a id="sym-1349035"></a>

## UReplayNetConnection::StartRecording

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 55 · function

```
void UReplayNetConnection::StartRecording()
```

AST · строки 55–80

```
57 Если (UWorld* World = GetWorld())
59   Перебор — for (ULevelStreaming* LevelStreaming : World->GetStreamingLevels())
61     Если (LevelStreaming)
63       Объявляет — const ULevel* Level = LevelStreaming->GetLoadedLevel();
64       Если (Level && Level->bIsVisible && !Level->bClientOnlyVisible)
66         Объявляет — FUpdateLevelVisibilityLevelInfo LevelVisibility(Level, true);
67         Записывает в LevelVisibility.PackageName значение NetworkRemapPath(LevelVisibility.PackageName, true)
69         Вызывает UpdateLevelVisibility(LevelVisibility)
75 Записывает в OnLevelRemovedFromWorldHandle значение FWorldDelegates::LevelRemovedFromWorld.AddUObject(this, &ThisClass::OnLevelRemovedFromWorld)
76 Записывает в OnLevelAddedToWorldHandle значение FWorldDelegates::LevelAddedToWorld.AddUObject(this, &ThisClass::OnLevelAddedToWorld)
78 Вызывает ReplayHelper.StartRecording(this)
79 Вызывает ReplayHelper.CreateSpectatorController(this)
```

<a id="sym-1349036"></a>

## UReplayNetConnection::Tick

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 82 · function

```
void UReplayNetConnection::Tick(float DeltaSeconds)
```

AST · строки 82–89

```
84 Вызывает Super::Tick(DeltaSeconds)
86 Операция — DemoFrameNum++
88 Вызывает ReplayHelper.TickRecording(DeltaSeconds, this)
```

<a id="sym-1349037"></a>

## UReplayNetConnection::Serialize

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 91 · function

```
void UReplayNetConnection::Serialize(FArchive & Ar)
```

AST · строки 91–101

```
93 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "UReplayNetConnection::Serialize")
95 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("Super", Super::Serialize(Ar))
97 Если (Ar.IsCountingMemory())
99   Вызывает ReplayHelper.Serialize(Ar)
```

<a id="sym-1349038"></a>

## UReplayNetConnection::LowLevelGetRemoteAddress

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 103 · function

```
FString UReplayNetConnection::LowLevelGetRemoteAddress(bool bAppendPort)
```

Возвращает результат TEXT с аргументами "UReplayNetConnection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает TEXT("UReplayNetConnection")
```

<a id="sym-1349039"></a>

## UReplayNetConnection::LowLevelSend

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 108 · function

```
void UReplayNetConnection::LowLevelSend(void * Data,int32 CountBits,FOutPacketTraits & Traits)
```

AST · строки 108–147

```
110 Объявляет — uint32 CountBytes = FMath::DivideAndRoundUp(CountBits, 8);
112 Если (CountBytes == 0)
114   Вызывает UE_LOGF(LogDemo, Warning, "UReplayNetConnection::LowLevelSend: Ignoring empty packet.")
115   Завершает вызов без значения
118 Если (CountBytes > MAX_REPLAY_PACKET)
120   Вызывает UE_LOGF(LogDemo, Fatal, "UReplayNetConnection::LowLevelSend: CountBytes > MAX_REPLAY_PACKET.")
123 Вызывает TrackSendForProfiler(Data, CountBytes)
125 Объявляет — const bool bCheckpoint = (ResendAllDataState != EResendAllDataState::None);
127 Объявляет — TArray<FQueuedDemoPacket>& QueuedPackets = bCheckpoint ? ReplayHelper.QueuedCheckpointPackets : ReplayHelper.QueuedDemoPackets;
129 Объявляет — int32 NewIndex = QueuedPackets.Emplace((uint8*)Data, CountBits, Traits);
131 Если (ULevel* Level = GetRepContextLevel())
133   Записывает в QueuedPackets[NewIndex].SeenLevelIndex значение ReplayHelper.FindOrAddLevelStatus(*Level).LevelIndex + 1
135   Если (AActor* Actor = GetRepContextActor())
137     Если (!bCheckpoint && ReplayHelper.bHasDeltaCheckpoints && Driver)
139       Вызывает Driver->GetNetworkObjectList().MarkDirtyForReplay(Actor)
143 Иначе
145   Вызывает UE_LOGF(LogDemo, Warning, "UReplayNetConnection::LowLevelSend - Missing rep context.")
```

<a id="sym-1349040"></a>

## UReplayNetConnection::TrackSendForProfiler

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 149 · function

```
void UReplayNetConnection::TrackSendForProfiler(const void * Data,int32 NumBytes)
```

AST · строки 149–155

```
151 Вызывает NETWORK_PROFILER(GNetworkProfiler.FlushOutgoingBunches(this))
154 Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackSocketSendToCore(TEXT("Unreal"), Data, NumBytes, NumPacketIdBits, NumBunchBits, NumAckBits, NumPaddingBits, this))
```

<a id="sym-1349041"></a>

## UReplayNetConnection::LowLevelDescribe

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 157 · function

```
FString UReplayNetConnection::LowLevelDescribe()
```

Возвращает результат TEXT с аргументами "Replay recording connection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает TEXT("Replay recording connection")
```

<a id="sym-1349042"></a>

## UReplayNetConnection::IsNetReady

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 162 · function

```
int32 UReplayNetConnection::IsNetReady(bool Saturate)
```

AST · строки 162–165

```
164 Возвращает 1
```

<a id="sym-1349043"></a>

## UReplayNetConnection::IsReplayReady

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 167 · function

```
bool UReplayNetConnection::IsReplayReady() const
```

AST · строки 167–170

```
169 Возвращает (ResendAllDataState == EResendAllDataState::None)
```

<a id="sym-1349044"></a>

## UReplayNetConnection::NetworkRemapPath

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 173 · function

```
FName UReplayNetConnection::NetworkRemapPath(FName InPackageName,bool bReading)
```

AST · строки 173–179

```
176 Объявляет — FString PackageNameStr = InPackageName.ToString();
177 Вызывает GEngine->NetworkRemapPath(this, PackageNameStr, bReading)
178 Возвращает FName(*PackageNameStr)
```

<a id="sym-1349045"></a>

## UReplayNetConnection::HandleClientPlayer

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 181 · function

```
void UReplayNetConnection::HandleClientPlayer(APlayerController * PC,UNetConnection * NetConnection)
```

AST · строки 181–184

```
182 Пустое тело функции.
```

<a id="sym-1349046"></a>

## UReplayNetConnection::OnLevelRemovedFromWorld

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 186 · function

```
void UReplayNetConnection::OnLevelRemovedFromWorld(ULevel * Level,UWorld * World)
```

AST · строки 186–198

```
188 Если (GetWorld() == World)
190   Если (Level && !Level->bClientOnlyVisible)
192     Объявляет — FUpdateLevelVisibilityLevelInfo LevelVisibility(Level, false);
193     Записывает в LevelVisibility.PackageName значение NetworkRemapPath(LevelVisibility.PackageName, false)
195     Вызывает UpdateLevelVisibility(LevelVisibility)
```

<a id="sym-1349047"></a>

## UReplayNetConnection::OnLevelAddedToWorld

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 200 · function

```
void UReplayNetConnection::OnLevelAddedToWorld(ULevel * Level,UWorld * World)
```

AST · строки 200–212

```
202 Если (GetWorld() == World)
204   Если (Level && !Level->bClientOnlyVisible)
206     Объявляет — FUpdateLevelVisibilityLevelInfo LevelVisibility(Level, true);
207     Записывает в LevelVisibility.PackageName значение NetworkRemapPath(LevelVisibility.PackageName, false)
209     Вызывает UpdateLevelVisibility(LevelVisibility)
```

<a id="sym-1349048"></a>

## UReplayNetConnection::GetRemoteAddr

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 214 · function

```
TSharedPtr<const FInternetAddr> UReplayNetConnection::GetRemoteAddr()
```

AST · строки 214–217

```
216 Возвращает FInternetAddrDemo::DemoInternetAddr
```

<a id="sym-1349049"></a>

## UReplayNetConnection::ClientHasInitializedLevel

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 219 · function

```
bool UReplayNetConnection::ClientHasInitializedLevel(const ULevel * TestLevel) const
```

AST · строки 219–222

```
221 Возвращает (DemoFrameNum > 2 || Super::ClientHasInitializedLevel(TestLevel))
```

<a id="sym-1349050"></a>

## UReplayNetConnection::AddEvent

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 224 · function

```
void UReplayNetConnection::AddEvent(const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

AST · строки 224–227

```
226 Вызывает AddOrUpdateEvent(FString(), Group, Meta, Data)
```

<a id="sym-1349051"></a>

## UReplayNetConnection::AddOrUpdateEvent

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 229 · function

```
void UReplayNetConnection::AddOrUpdateEvent(const FString & EventName,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

Передаёт управление ReplayHelper.AddOrUpdateEvent с аргументами EventName, Group, Meta, Data. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает ReplayHelper.AddOrUpdateEvent(EventName, Group, Meta, Data)
```

<a id="sym-1349052"></a>

## UReplayNetConnection::IsSavingCheckpoint

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 234 · function

```
bool UReplayNetConnection::IsSavingCheckpoint() const
```

AST · строки 234–237

```
236 Возвращает (ResendAllDataState != EResendAllDataState::None)
```

<a id="sym-1349053"></a>

## UReplayNetConnection::AddUserToReplay

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 239 · function

```
void UReplayNetConnection::AddUserToReplay(const FString & UserString)
```

AST · строки 239–245

```
241 Если (ReplayHelper.ReplayStreamer.IsValid())
243   Вызывает ReplayHelper.ReplayStreamer->AddUserToReplay(UserString)
```

<a id="sym-1349054"></a>

## UReplayNetConnection::OnSeamlessTravelStart

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 247 · function

```
void UReplayNetConnection::OnSeamlessTravelStart(UWorld * CurrentWorld,const FString & LevelName)
```

Передаёт управление ReplayHelper.OnSeamlessTravelStart с аргументами CurrentWorld, LevelName, this. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает ReplayHelper.OnSeamlessTravelStart(CurrentWorld, LevelName, this)
```

<a id="sym-1349055"></a>

## UReplayNetConnection::NotifyActorDestroyed

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 252 · function

```
void UReplayNetConnection::NotifyActorDestroyed(AActor * Actor,bool IsSeamlessTravel)
```

AST · строки 252–260

```
254 Если (!IsSeamlessTravel)
256   Вызывает ReplayHelper.NotifyActorDestroyed(this, Actor)
259 Вызывает Super::NotifyActorDestroyed(Actor, IsSeamlessTravel)
```

<a id="sym-1349056"></a>

## UReplayNetConnection::SetAnalyticsProvider

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 262 · function

```
void UReplayNetConnection::SetAnalyticsProvider(TSharedPtr<IAnalyticsProvider> InProvider)
```

Передаёт управление ReplayHelper.SetAnalyticsProvider с аргументами InProvider. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает ReplayHelper.SetAnalyticsProvider(InProvider)
```

<a id="sym-1349057"></a>

## UReplayNetConnection::SetCheckpointSaveMaxMSPerFrame

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 267 · function

```
void UReplayNetConnection::SetCheckpointSaveMaxMSPerFrame(const float InCheckpointSaveMaxMSPerFrame)
```

Выполняет присваивание ReplayHelper.CheckpointSaveMaxMSPerFrame из InCheckpointSaveMaxMSPerFrame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 267–270

```
269 Записывает в ReplayHelper.CheckpointSaveMaxMSPerFrame значение InCheckpointSaveMaxMSPerFrame
```

<a id="sym-1349058"></a>

## UReplayNetConnection::NotifyActorChannelCleanedUp

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 272 · function

```
void UReplayNetConnection::NotifyActorChannelCleanedUp(UActorChannel * Channel,EChannelCloseReason CloseReason)
```

AST · строки 272–283

```
274 Вызывает Super::NotifyActorChannelCleanedUp(Channel, CloseReason)
276 Если (ReplayHelper.HasDeltaCheckpoints() && (ReplayHelper.GetCheckpointSaveState() == FReplayHelper::ECheckpointSaveState::Idle))
278   Если (Channel && Channel->bOpenedForCheckpoint)
280     Вызывает ReplayHelper.RecordingDeltaCheckpointData.ChannelsToClose.Add(Channel->ActorNetGUID, CloseReason)
```

<a id="sym-1349059"></a>

## UReplayNetConnection::RequestCheckpoint

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 285 · function

```
void UReplayNetConnection::RequestCheckpoint()
```

Передаёт управление ReplayHelper.RequestCheckpoint без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает ReplayHelper.RequestCheckpoint()
```

<a id="sym-1349060"></a>

## UReplayNetConnection::SetExternalDataForObject

Source/Runtime/Engine/Private/ReplayNetConnection.cpp, строка 290 · function

```
bool UReplayNetConnection::SetExternalDataForObject(UObject * OwningObject,const uint8 * Src,const int32 NumBits)
```

Возвращает результат ReplayHelper.SetExternalDataForObject с аргументами this, OwningObject, Src, NumBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает ReplayHelper.SetExternalDataForObject(this, OwningObject, Src, NumBits)
```

<a id="sym-1349061"></a>

## UReplaySubsystem::Initialize

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 19 · function

```
void UReplaySubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 19–26

```
21 Вызывает Super::Initialize(Collection)
23 Вызывает FWorldDelegates::OnSeamlessTravelStart.AddUObject(this, &UReplaySubsystem::OnSeamlessTravelStart)
24 Вызывает FWorldDelegates::OnSeamlessTravelTransition.AddUObject(this, &UReplaySubsystem::OnSeamlessLevelTransition)
25 Вызывает FWorldDelegates::OnCopyWorldData.AddUObject(this, &UReplaySubsystem::OnCopyWorldData)
```

<a id="sym-1349062"></a>

## UReplaySubsystem::Deinitialize

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 28 · function

```
void UReplaySubsystem::Deinitialize()
```

AST · строки 28–34

```
30 Вызывает FWorldDelegates::OnCopyWorldData.RemoveAll(this)
31 Вызывает FWorldDelegates::OnSeamlessTravelTransition.RemoveAll(this)
33 Вызывает Super::Deinitialize()
```

<a id="sym-1349063"></a>

## UReplaySubsystem::OnCopyWorldData

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 37 · function

```
void UReplaySubsystem::OnCopyWorldData(UWorld * CurrentWorld,UWorld * LoadedWorld)
```

AST · строки 37–68

```
39 Если (CurrentWorld == GetWorld())
41   Объявляет — UDemoNetDriver* DemoNetDriver = CurrentWorld->GetDemoNetDriver();
43   Объявляет — FLevelCollection* const CurrentCollection = CurrentWorld->FindCollectionByType(ELevelCollectionType::DynamicSourceLevels);
44   Объявляет — FLevelCollection* const LoadedCollection = LoadedWorld->FindCollectionByType(ELevelCollectionType::DynamicSourceLevels);
46   Если (DemoNetDriver && (DemoNetDriver->IsPlaying() || DemoNetDriver->IsRecordingMapChanges()))
48     Вызывает CurrentWorld->SetDemoNetDriver(nullptr)
49     Вызывает DemoNetDriver->SetWorld(LoadedWorld)
50     Вызывает LoadedWorld->SetDemoNetDriver(DemoNetDriver)
52     Если (CurrentCollection && LoadedCollection)
54       Вызывает LoadedCollection->SetDemoNetDriver(DemoNetDriver)
55       Вызывает CurrentCollection->SetDemoNetDriver(nullptr)
58   Иначе
60     Вызывает StopExistingReplays(CurrentWorld)
62     Если (CurrentCollection)
64       Вызывает CurrentCollection->SetNetDriver(nullptr)
```

<a id="sym-1349064"></a>

## UReplaySubsystem::OnSeamlessTravelStart

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 70 · function

```
void UReplaySubsystem::OnSeamlessTravelStart(UWorld * CurrentWorld,const FString & LevelName)
```

AST · строки 70–84

```
72 Если (CurrentWorld == GetWorld())
74   Если (UDemoNetDriver* DemoNetDriver = CurrentWorld->GetDemoNetDriver())
76     Вызывает DemoNetDriver->OnSeamlessTravelStartDuringRecording(LevelName)
79   Если (UReplayNetConnection* Connection = ReplayConnection.Get())
81     Вызывает Connection->OnSeamlessTravelStart(CurrentWorld, LevelName)
```

<a id="sym-1349065"></a>

## UReplaySubsystem::OnSeamlessLevelTransition

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 86 · function

```
void UReplaySubsystem::OnSeamlessLevelTransition(UWorld * CurrentWorld)
```

AST · строки 86–103

```
88 Если (CurrentWorld == GetWorld())
91   Если (UDemoNetDriver* DemoNetDriver = CurrentWorld->GetDemoNetDriver())
93     Если (!DemoNetDriver->IsPlaying() && !DemoNetDriver->IsRecordingMapChanges())
95       Вызывает StopExistingReplays(CurrentWorld)
98   Иначе
100     Вызывает StopExistingReplays(CurrentWorld)
```

<a id="sym-1349066"></a>

## UReplaySubsystem::RecordReplay

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 105 · function

```
void UReplaySubsystem::RecordReplay(const FString & Name,const FString & FriendlyName,const TArray<FString> & AdditionalOptions,TSharedPtr<IAnalyticsProvider> AnalyticsProvider)
```

AST · строки 105–222

```
107 Вызывает LLM_SCOPE(ELLMTag::Replays)
109 Если (FParse::Param(FCommandLine::Get(), TEXT("NOREPLAYS")))
111   Вызывает UE_LOGF(LogDemo, Warning, "UReplaySubsystem::RecordReplay: Rejected due to -noreplays option")
112   Завершает вызов без значения
115 Объявляет — UWorld* CurrentWorld = GetWorld();
117 Если (CurrentWorld == nullptr)
119   Вызывает UE_LOGF(LogDemo, Warning, "UReplaySubsystem::RecordReplay: GetWorld() is null")
120   Завершает вызов без значения
123 Если (CurrentWorld->IsPlayingReplay())
125   Вызывает UE_LOGF(LogDemo, Warning, "UReplaySubsystem::RecordReplay: A replay is already playing, cannot begin recording another one.")
126   Завершает вызов без значения
129 Объявляет — FURL DemoURL;
130 Объявляет — FString DemoName = Name;
132 Вызывает DemoName.ReplaceInline(TEXT("%m"), *CurrentWorld->GetMapName())
135 Записывает в DemoURL.Map значение DemoName
136 Вызывает DemoURL.AddOption(*FString::Printf(TEXT("DemoFriendlyName=%s"), *FriendlyName))
138 Перебор — for (const FString& Option : AdditionalOptions)
140   Вызывает DemoURL.AddOption(*Option)
143 Объявляет — const UE::ReplaySubsystem::EStopReplayFlags StopExistingFlags = DemoURL.HasOption(TEXT("flush")) ? UE::ReplaySubsystem::EStopReplayFlags::Flush : UE::ReplaySubsystem::EStopReplayFlags::None;
145 Объявляет — UNetDriver* NetDriver = CurrentWorld->GetNetDriver();
148 Если (NetDriver && NetDriver->IsServer() && NetDriver->GetReplicationDriver() && ReplaySubsystem::CVarUseReplayConnection.GetValueOnAnyThread())
150   Вызывает StopExistingReplays(CurrentWorld, StopExistingFlags)
152   Объявляет — UReplayNetConnection* Connection = NewObject<UReplayNetConnection>();
154   Записывает в ReplayConnection значение Connection
156   Вызывает Connection->InitConnection(NetDriver, USOCK_Open, DemoURL, 1000000)
157   Вызывает Connection->SetAnalyticsProvider(AnalyticsProvider)
159   Вызывает NetDriver->AddClientConnection(Connection)
161   Вызывает UE_LOGF(LogDemo, Log, "UReplaySubsystem::RecordReplay: Starting recording with replay connection.  Name: %ls FriendlyName: %ls", *Name, *FriendlyName)
163   Вызывает Connection->StartRecording()
165   Завершает вызов без значения
168 Объявляет — bool bDestroyedDemoNetDriver = false;
170 Объявляет — UDemoNetDriver* DemoNetDriver = CurrentWorld->GetDemoNetDriver();
172 Если (!DemoNetDriver || !DemoNetDriver->IsRecordingMapChanges() || !DemoNetDriver->IsRecordingPaused())
174   Вызывает StopExistingReplays(CurrentWorld, StopExistingFlags)
176   Записывает в bDestroyedDemoNetDriver значение true
178   Если (!GEngine->CreateNamedNetDriver(CurrentWorld, NAME_DemoNetDriver, NAME_DemoNetDriver))
180     Вызывает UE_LOGF(LogDemo, Warning, "RecordReplay: failed to create demo net driver!")
181     Завершает вызов без значения
184   Записывает в DemoNetDriver значение Cast<UDemoNetDriver>(GEngine->FindNamedNetDriver(CurrentWorld, NAME_DemoNetDriver))
186   Вызывает CurrentWorld->SetDemoNetDriver(DemoNetDriver)
189 Вызывает check(DemoNetDriver != nullptr)
191 Вызывает DemoNetDriver->SetAnalyticsProvider(AnalyticsProvider)
192 Вызывает DemoNetDriver->SetWorld(CurrentWorld)
195 Объявляет — FLevelCollection* CurrentLevelCollection = CurrentWorld->FindCollectionByType(ELevelCollectionType::DynamicSourceLevels);
196 Если (CurrentLevelCollection)
198   Вызывает CurrentLevelCollection->SetDemoNetDriver(DemoNetDriver)
201 Вызывает UE_LOGF(LogDemo, Log, "UReplaySubsystem::RecordReplay: Starting recording with demo driver.  Name: %ls FriendlyName: %ls", *Name, *FriendlyName)
203 Объявляет — FString Error;
205 Если (bDestroyedDemoNetDriver)
207   Если (!DemoNetDriver->InitListen(CurrentWorld, DemoURL, false, Error))
209     Вызывает UE_LOGF(LogDemo, Warning, "Demo recording - InitListen failed: %ls", *Error)
210     Вызывает CurrentWorld->SetDemoNetDriver(nullptr)
211     Завершает вызов без значения
214 Иначе
214   Если (!DemoNetDriver->ContinueListen(DemoURL))
216     Вызывает UE_LOGF(LogDemo, Warning, "Demo recording - ContinueListen failed")
217     Вызывает CurrentWorld->SetDemoNetDriver(nullptr)
218     Завершает вызов без значения
221 Вызывает UE_LOGF(LogDemo, Verbose, "Num Network Actors: %i", DemoNetDriver->GetNetworkObjectList().GetActiveObjects().Num())
```

<a id="sym-1349067"></a>

## UReplaySubsystem::PlayReplay

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 224 · function

```
bool UReplaySubsystem::PlayReplay(const FString & Name,UWorld * WorldOverride,const TArray<FString> & AdditionalOptions)
```

AST · строки 224–276

```
226 Вызывает LLM_SCOPE(ELLMTag::Replays)
228 Объявляет — UWorld* CurrentWorld = WorldOverride != nullptr ? WorldOverride : GetWorld();
230 Если (CurrentWorld == nullptr)
232   Вызывает UE_LOGF(LogDemo, Warning, "UReplaySubsystem::PlayReplay: GetWorld() is null")
233   Возвращает false
236 Объявляет — FURL DemoURL;
237 Записывает в DemoURL.Map значение Name
239 Перебор — for (const FString& Option : AdditionalOptions)
241   Вызывает DemoURL.AddOption(*Option)
244 Вызывает StopExistingReplays(CurrentWorld, DemoURL.HasOption(TEXT("flush")) ? UE::ReplaySubsystem::EStopReplayFlags::Flush : UE::ReplaySubsystem::EStopReplayFlags::None)
246 Вызывает UE_LOGF(LogDemo, Log, "PlayReplay: Attempting to play demo %ls", *Name)
248 Если (!GEngine->CreateNamedNetDriver(CurrentWorld, NAME_DemoNetDriver, NAME_DemoNetDriver))
250   Вызывает UE_LOGF(LogDemo, Warning, "PlayReplay: failed to create demo net driver!")
251   Возвращает false
254 Вызывает CurrentWorld->SetDemoNetDriver(Cast<UDemoNetDriver>(GEngine->FindNamedNetDriver(CurrentWorld, NAME_DemoNetDriver)))
256 Объявляет — UDemoNetDriver* DemoNetDriver = CurrentWorld->GetDemoNetDriver();
258 Вызывает check(DemoNetDriver != nullptr)
260 Вызывает DemoNetDriver->SetWorld(CurrentWorld)
262 Объявляет — FString Error;
264 Если (!DemoNetDriver->InitConnect(CurrentWorld, DemoURL, Error))
266   Вызывает UE_LOGF(LogDemo, Warning, "Demo playback failed: %ls", *Error)
267   Вызывает CurrentWorld->DestroyDemoNetDriver()
268   Возвращает false
270 Иначе
272   Вызывает FCoreUObjectDelegates::PostDemoPlay.Broadcast()
275 Возвращает true
```

<a id="sym-1349068"></a>

## UReplaySubsystem::StopReplay

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 278 · function

```
void UReplaySubsystem::StopReplay()
```

AST · строки 278–298

```
280 Если (UWorld* CurrentWorld = GetWorld())
282   Объявляет — const bool bWasReplaying = CurrentWorld->IsPlayingReplay();
284   Вызывает StopExistingReplays(CurrentWorld)
286   Если (UGameInstance* GameInstance = GetGameInstance())
288     Если (bWasReplaying && bLoadDefaultMapOnStop)
290       Вызывает GEngine->BrowseToDefaultMap(*GameInstance->GetWorldContext())
294 Иначе
296   Вызывает UE_LOGF(LogDemo, Warning, "UReplaySubsystem::StopRecordingReplay: GetWorld() is null")
```

<a id="sym-1349069"></a>

## UReplaySubsystem::StopExistingReplays

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 300 · function

```
void UReplaySubsystem::StopExistingReplays(UWorld * InWorld,UE::ReplaySubsystem::EStopReplayFlags Flags)
```

AST · строки 300–320

```
302 Объявляет — UWorld* CurrentWorld = InWorld ? InWorld : GetWorld();
304 Если (CurrentWorld)
306   Вызывает CurrentWorld->DestroyDemoNetDriver()
309 Если (UReplayNetConnection* Connection = ReplayConnection.Get())
311   Вызывает Connection->CleanUp()
312   Записывает в ReplayConnection значение nullptr
315 Если (EnumHasAnyFlags(Flags, UE::ReplaySubsystem::EStopReplayFlags::Flush))
318   Вызывает FNetworkReplayStreaming::Get().Flush()
```

<a id="sym-1349070"></a>

## UReplaySubsystem::GetActiveReplayName

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 322 · function

```
FString UReplaySubsystem::GetActiveReplayName() const
```

AST · строки 322–337

```
324 Объявляет — UWorld* CurrentWorld = GetWorld();
326 Если (CurrentWorld != nullptr && CurrentWorld->GetDemoNetDriver() != nullptr)
328   Возвращает CurrentWorld->GetDemoNetDriver()->GetActiveReplayName()
331 Если (UReplayNetConnection* Connection = ReplayConnection.Get())
333   Возвращает Connection->GetActiveReplayName()
336 Возвращает FString()
```

<a id="sym-1349071"></a>

## UReplaySubsystem::GetReplayTotalTime

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 339 · function

```
float UReplaySubsystem::GetReplayTotalTime() const
```

AST · строки 339–354

```
341 Объявляет — UWorld* CurrentWorld = GetWorld();
343 Если (CurrentWorld != nullptr && CurrentWorld->GetDemoNetDriver() != nullptr)
345   Возвращает CurrentWorld->GetDemoNetDriver()->GetDemoTotalTime()
348 Если (UReplayNetConnection* Connection = ReplayConnection.Get())
350   Возвращает Connection->GetReplayTotalTime()
353 Возвращает 0.0f
```

<a id="sym-1349072"></a>

## UReplaySubsystem::GetReplayCurrentTime

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 356 · function

```
float UReplaySubsystem::GetReplayCurrentTime() const
```

AST · строки 356–371

```
358 Объявляет — UWorld* CurrentWorld = GetWorld();
360 Если (CurrentWorld != nullptr && CurrentWorld->GetDemoNetDriver() != nullptr)
362   Возвращает CurrentWorld->GetDemoNetDriver()->GetDemoCurrentTime()
365 Если (UReplayNetConnection* Connection = ReplayConnection.Get())
367   Возвращает Connection->GetReplayCurrentTime()
370 Возвращает 0.0f
```

<a id="sym-1349073"></a>

## UReplaySubsystem::AddUserToReplay

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 373 · function

```
void UReplaySubsystem::AddUserToReplay(const FString & UserString)
```

AST · строки 373–386

```
375 Объявляет — UWorld* CurrentWorld = GetWorld();
377 Если (CurrentWorld != nullptr && CurrentWorld->GetDemoNetDriver() != nullptr)
379   Вызывает CurrentWorld->GetDemoNetDriver()->AddUserToReplay(UserString)
382 Если (UReplayNetConnection* Connection = ReplayConnection.Get())
384   Вызывает Connection->AddUserToReplay(UserString)
```

<a id="sym-1349074"></a>

## UReplaySubsystem::IsRecording

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 388 · function

```
bool UReplaySubsystem::IsRecording() const
```

AST · строки 388–398

```
390 Объявляет — UWorld* CurrentWorld = GetWorld();
392 Если (CurrentWorld != nullptr && CurrentWorld->GetDemoNetDriver() != nullptr)
394   Возвращает CurrentWorld->GetDemoNetDriver()->IsRecording()
397 Возвращает (ReplayConnection.Get() != nullptr)
```

<a id="sym-1349075"></a>

## UReplaySubsystem::IsPlaying

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 400 · function

```
bool UReplaySubsystem::IsPlaying() const
```

AST · строки 400–410

```
402 Объявляет — UWorld* CurrentWorld = GetWorld();
404 Если (CurrentWorld != nullptr && CurrentWorld->GetDemoNetDriver() != nullptr)
406   Возвращает CurrentWorld->GetDemoNetDriver()->IsPlaying()
409 Возвращает false
```

<a id="sym-1349076"></a>

## UReplaySubsystem::AddEvent

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 412 · function

```
void UReplaySubsystem::AddEvent(const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

AST · строки 412–427

```
414 Вызывает LLM_SCOPE(ELLMTag::Replays)
416 Объявляет — UWorld* CurrentWorld = GetWorld();
418 Если (CurrentWorld != nullptr && CurrentWorld->GetDemoNetDriver() != nullptr)
420   Вызывает CurrentWorld->GetDemoNetDriver()->AddEvent(Group, Meta, Data)
423 Если (UReplayNetConnection* Connection = ReplayConnection.Get())
425   Вызывает Connection->AddEvent(Group, Meta, Data)
```

<a id="sym-1349077"></a>

## UReplaySubsystem::AddOrUpdateEvent

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 429 · function

```
void UReplaySubsystem::AddOrUpdateEvent(const FString & EventName,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

AST · строки 429–444

```
431 Вызывает LLM_SCOPE(ELLMTag::Replays)
433 Объявляет — UWorld* CurrentWorld = GetWorld();
435 Если (CurrentWorld != nullptr && CurrentWorld->GetDemoNetDriver() != nullptr)
437   Вызывает CurrentWorld->GetDemoNetDriver()->AddOrUpdateEvent(EventName, Group, Meta, Data)
440 Если (UReplayNetConnection* Connection = ReplayConnection.Get())
442   Вызывает Connection->AddOrUpdateEvent(EventName, Group, Meta, Data)
```

<a id="sym-1349078"></a>

## UReplaySubsystem::IsSavingCheckpoint

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 446 · function

```
bool UReplaySubsystem::IsSavingCheckpoint() const
```

AST · строки 446–461

```
448 Объявляет — UWorld* CurrentWorld = GetWorld();
450 Если (CurrentWorld != nullptr && CurrentWorld->GetDemoNetDriver() != nullptr)
452   Возвращает CurrentWorld->GetDemoNetDriver()->IsSavingCheckpoint()
455 Если (UReplayNetConnection* Connection = ReplayConnection.Get())
457   Возвращает Connection->IsSavingCheckpoint()
460 Возвращает false
```

<a id="sym-1349079"></a>

## UReplaySubsystem::IsReplayDeferred

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 463 · function

```
bool UReplaySubsystem::IsReplayDeferred(const FString & ReplayName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 463–467

```
466 Возвращает false
```

<a id="sym-1349080"></a>

## UReplaySubsystem::SetCheckpointSaveMaxMSPerFrame

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 469 · function

```
void UReplaySubsystem::SetCheckpointSaveMaxMSPerFrame(const float InCheckpointSaveMaxMSPerFrame)
```

AST · строки 469–482

```
471 Объявляет — UWorld* CurrentWorld = GetWorld();
473 Если (CurrentWorld != nullptr && CurrentWorld->GetDemoNetDriver() != nullptr)
475   Возвращает CurrentWorld->GetDemoNetDriver()->SetCheckpointSaveMaxMSPerFrame(InCheckpointSaveMaxMSPerFrame)
478 Если (UReplayNetConnection* Connection = ReplayConnection.Get())
480   Возвращает Connection->SetCheckpointSaveMaxMSPerFrame(InCheckpointSaveMaxMSPerFrame)
```

<a id="sym-1349081"></a>

## UReplaySubsystem::RequestCheckpoint

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 484 · function

```
void UReplaySubsystem::RequestCheckpoint()
```

AST · строки 484–497

```
486 Объявляет — UWorld* CurrentWorld = GetWorld();
488 Если (CurrentWorld != nullptr && CurrentWorld->GetDemoNetDriver() != nullptr)
490   Возвращает CurrentWorld->GetDemoNetDriver()->RequestCheckpoint()
493 Если (UReplayNetConnection* Connection = ReplayConnection.Get())
495   Возвращает Connection->RequestCheckpoint()
```

<a id="sym-1349082"></a>

## UReplaySubsystem::SetExternalDataForObject

Source/Runtime/Engine/Private/ReplaySubsystem.cpp, строка 499 · function

```
void UReplaySubsystem::SetExternalDataForObject(UObject * OwningObject,const uint8 * Src,const int32 NumBits)
```

AST · строки 499–514

```
501 Вызывает LLM_SCOPE(ELLMTag::Replays)
503 Объявляет — UWorld* CurrentWorld = GetWorld();
505 Если (CurrentWorld != nullptr && CurrentWorld->GetDemoNetDriver() != nullptr)
507   Вызывает CurrentWorld->GetDemoNetDriver()->SetExternalDataForObject(OwningObject, Src, NumBits)
510 Если (UReplayNetConnection* Connection = ReplayConnection.Get())
512   Вызывает Connection->SetExternalDataForObject(OwningObject, Src, NumBits)
```

<a id="sym-1349083"></a>

## FDeltaCheckpointData::CountBytes

Source/Runtime/Engine/Private/ReplayTypes.cpp, строка 12 · function

```
void FDeltaCheckpointData::CountBytes(FArchive & Ar) const
```

AST · строки 12–20

```
14 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "FDeltaCheckpointData::CountBytes")
16 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("RecordingDeletedNetStartupActors", RecordingDeletedNetStartupActors.CountBytes(Ar))
17 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("DestroyedNetStartupActors", DestroyedNetStartupActors.CountBytes(Ar))
18 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("DestroyedDynamicActors", DestroyedDynamicActors.CountBytes(Ar))
19 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("ChannelsToClose", ChannelsToClose.CountBytes(Ar))
```

<a id="sym-1349084"></a>

## FNetworkDemoHeader::FNetworkDemoHeader

Source/Runtime/Engine/Private/ReplayTypes.cpp, строка 23 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FNetworkDemoHeader::FNetworkDemoHeader()
```

AST · строки 23–41

```
23 Инициализирует — : Magic(NETWORK_DEMO_MAGIC), Version((uint32)FReplayCustomVersion::CustomVersions), NetworkChecksum(0), EngineNetworkProtocolVersion(FEngineNetworkCustomVersion::LatestVersion), GameNetworkProtocolVersion(FGameNetworkCustomVersion::LatestVersion), Guid(), MinRecordHz(0.0f), MaxRecordHz(0.0f), FrameLimitInMS(0.0f), CheckpointLimitInMS(0.0f), BuildConfig(EBuildConfiguration::Unknown), BuildTarget(EBuildTargetType::Unknown), EngineVersion(FEngineVersion::Current()), HeaderFlags(EReplayHeaderFlags::None), PackageVersionUE(GPackageFileUEVersion), PackageVersionLicenseeUE(GPackageFileLicenseeUEVersion)
40 Пустое тело функции.
```

<a id="sym-1349085"></a>

## FNetworkDemoHeader::SetDefaultNetworkVersions

Source/Runtime/Engine/Private/ReplayTypes.cpp, строка 43 · function

```
void FNetworkDemoHeader::SetDefaultNetworkVersions()
```

AST · строки 43–51

```
45 Записывает в NetworkChecksum значение FNetworkVersion::GetLocalNetworkVersion()
46 Записывает в EngineNetworkProtocolVersion значение FNetworkVersion::GetNetworkProtocolVersion(FEngineNetworkCustomVersion::Guid)
47 Записывает в GameNetworkProtocolVersion значение FNetworkVersion::GetNetworkProtocolVersion(FGameNetworkCustomVersion::Guid)
49 Записывает в CustomVersions значение FNetworkVersion::GetNetworkCustomVersions()
50 Вызывает CustomVersions.SetVersion(FReplayCustomVersion::Guid, FReplayCustomVersion::LatestVersion, TEXT("Replay"))
```

<a id="sym-1349086"></a>

## FNetworkDemoHeader::GetCustomVersion

Source/Runtime/Engine/Private/ReplayTypes.cpp, строка 54 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS uint32 FNetworkDemoHeader::GetCustomVersion(const FGuid & VersionGuid) const
```

AST · строки 54–58

```
56 Объявляет — const FCustomVersion* CustomVer = CustomVersions.GetVersion(VersionGuid);
57 Возвращает CustomVer != nullptr ? CustomVer->Version : 0
```

<a id="sym-1349087"></a>

## FNetworkDemoHeader::CountBytes

Source/Runtime/Engine/Private/ReplayTypes.cpp, строка 60 · function

```
void FNetworkDemoHeader::CountBytes(FArchive & Ar) const
```

AST с фрагментами · строки 60–79

```
62 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "FNetworkDemoHeader::CountBytes")
64 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("LevelNamesAndTimes", LevelNamesAndTimes.CountBytes(Ar)
66 Перебор — for (const FLevelNameAndTime& LevelNameAndTime : LevelNamesAndTimes)
68   Вызывает LevelNameAndTime.CountBytes(Ar)
70 Фрагмент с неоднозначным синтаксисом — )
70 Операция — ;
72 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("GameSpecificData", GameSpecificData.CountBytes(Ar)
74 Перебор — for (const FString& Datum : GameSpecificData)
76   Вызывает Datum.CountBytes(Ar)
78 Фрагмент с неоднозначным синтаксисом — )
78 Операция — ;
```

<a id="sym-1349088"></a>

## operator <<

Source/Runtime/Engine/Private/ReplayTypes.cpp, строка 81 · function

```
FArchive & operator <<(FArchive & Ar,FNetworkDemoHeader & Header)
```

Границы Ctags с фрагментами · строки 81–232

```
83 Операция — Ar << Header.Magic
86 Если (Header.Magic != NETWORK_DEMO_MAGIC)
88   Вызывает UE_LOGF(LogDemo, Error, "Header.Magic != NETWORK_DEMO_MAGIC")
89   Вызывает Ar.SetError()
90   Возвращает Ar
93 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Ar << Header.Version;
97 Если (Header.Version < (uint32)FReplayCustomVersion::MinSupportedVersion)
99   Вызывает UE_LOGF(LogDemo, Error, "Header.Version < MinSupportedVersion. Header.Version: %i, MinSupportedVersion: %i", Header.Version, FReplayCustomVersion::MinSupportedVersion)
100   Вызывает Ar.SetError()
101   Возвращает Ar
104 Объявляет — FReplayCustomVersion::Type ReplayVersion = (FReplayCustomVersion::Type)Header.Version;
106 Если (Ar.IsLoading())
108   Вызывает Header.CustomVersions.Empty()
111 Если (ReplayVersion >= FReplayCustomVersion::CustomVersions)
113   Вызывает checkf(!Ar.IsSaving() || Header.CustomVersions.GetVersion(FReplayCustomVersion::Guid) != nullptr, TEXT("A valid replay custom version should exist when saving."))
115   Вызывает Header.CustomVersions.Serialize(Ar)
117   Если (Ar.IsLoading())
119     Вызывает Ar.SetCustomVersions(Header.CustomVersions)
121     Записывает в ReplayVersion значение (FReplayCustomVersion::Type)Ar.CustomVer(FReplayCustomVersion::Guid)
123   Иначе
125     Вызывает Ar.UsingCustomVersion(FReplayCustomVersion::Guid)
126     Вызывает Ar.UsingCustomVersion(FEngineNetworkCustomVersion::Guid)
127     Вызывает Ar.UsingCustomVersion(FGameNetworkCustomVersion::Guid)
131 Операция — Ar << Header.NetworkChecksum
132 Операция — Ar << Header.EngineNetworkProtocolVersion
133 Операция — Ar << Header.GameNetworkProtocolVersion
135 Если (ReplayVersion < FReplayCustomVersion::CustomVersions)
137   Если (Ar.IsLoading())
139     Вызывает Ar.SetCustomVersion(FReplayCustomVersion::Guid, Header.Version, TEXT("Replay"))
140     Вызывает Ar.SetCustomVersion(FEngineNetworkCustomVersion::Guid, Header.EngineNetworkProtocolVersion, TEXT("EngineNetwork"))
141     Вызывает Ar.SetCustomVersion(FGameNetworkCustomVersion::Guid, Header.GameNetworkProtocolVersion, TEXT("GameNetwork"))
143     Вызывает Header.CustomVersions.SetVersion(FReplayCustomVersion::Guid, Header.Version, TEXT("Replay"))
144     Вызывает Header.CustomVersions.SetVersion(FEngineNetworkCustomVersion::Guid, Header.EngineNetworkProtocolVersion, TEXT("EngineNetwork"))
145     Вызывает Header.CustomVersions.SetVersion(FGameNetworkCustomVersion::Guid, Header.GameNetworkProtocolVersion, TEXT("GameNetwork"))
148 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Ar.IsLoading())
152 Объявляет — TArray<FCustomVersionDifference> VersionDiffs = FCurrentCustomVersions::Compare(Header.CustomVersions.GetAllVersions(), TEXT("Replay"));
153 Перебор — for (const FCustomVersionDifference& Diff : VersionDiffs)
155   Если (Diff.Type == ECustomVersionDifference::Missing)
157     Вызывает UE_LOGF(LogDemo, Error, "Replay was saved with a custom version that is not present. Tag %ls Version %d", *Diff.Version->Key.ToString(), Diff.Version->Version)
158     Вызывает Ar.SetError()
159     Возвращает Ar
161   Иначе
161     Если (Diff.Type == ECustomVersionDifference::Invalid)
163       Вызывает UE_LOGF(LogDemo, Error, "Replay was saved with an invalid custom version. Tag %ls Version %d", *Diff.Version->Key.ToString(), Diff.Version->Version)
164       Вызывает Ar.SetError()
165       Возвращает Ar
167     Иначе
167       Если (Diff.Type == ECustomVersionDifference::Newer)
169         Объявляет — FCustomVersion MaxExpectedVersion = FCurrentCustomVersions::Get(Diff.Version->Key).GetValue();
171         Вызывает UE_LOGF(LogDemo, Error, "Replay was saved with a newer custom version than the current. Tag %ls Name '%ls' ReplayVersion %d  MaxExpected %d", *Diff.Version->Key.ToString(), *MaxExpectedVersion.GetFriendlyName().ToString(), Diff.Version->Version, MaxExpectedVersion.Version)
173         Вызывает Ar.SetError()
174         Возвращает Ar
179 Операция — Ar << Header.Guid
180 Операция — Ar << Header.EngineVersion
182 Если (Ar.CustomVer(FReplayCustomVersion::Guid) >= FReplayCustomVersion::SavePackageVersionUE)
184   Операция — Ar << Header.PackageVersionUE
185   Операция — Ar << Header.PackageVersionLicenseeUE
187 Иначе
189   Если (Ar.IsLoading())
204     Если (Ar.EngineNetVer() < FEngineNetworkCustomVersion::SerializeDoubleVectorsAsDoubles)
209       Записывает в Header.PackageVersionUE значение FPackageFileVersion(VER_LATEST_ENGINE_UE4, EUnrealEngineObjectUE5Version::OPTIONAL_RESOURCES)
214 Операция — Ar << Header.LevelNamesAndTimes
215 Операция — Ar << Header.HeaderFlags
216 Операция — Ar << Header.GameSpecificData
218 Если (Ar.CustomVer(FReplayCustomVersion::Guid) >= FReplayCustomVersion::RecordingMetadata)
220   Операция — Ar << Header.MinRecordHz
221   Операция — Ar << Header.MaxRecordHz
223   Операция — Ar << Header.FrameLimitInMS
224   Операция — Ar << Header.CheckpointLimitInMS
226   Операция — Ar << Header.Platform
227   Операция — Ar << Header.BuildConfig
228   Операция — Ar << Header.BuildTarget
231 Возвращает Ar
```

<a id="sym-1349089"></a>

## FOverridableReplayVersionData::GetCustomVersion

Source/Runtime/Engine/Private/ReplayTypes.cpp, строка 234 · function

```
uint32 FOverridableReplayVersionData::GetCustomVersion(const FGuid & VersionGuid) const
```

AST · строки 234–238

```
236 Объявляет — const FCustomVersion* CustomVer = CustomVersions.GetVersion(VersionGuid);
237 Возвращает CustomVer != nullptr ? CustomVer->Version : 0
```

<a id="sym-1349090"></a>

## FSavedFadeState::FSavedFadeState

Source/Runtime/Engine/Private/Replication.cpp, строка 18 · function

```
FSavedFadeState::FSavedFadeState(APlayerCameraManager * InCamera)
```

AST · строки 18–20

```
19 Инициализирует — : Camera(InCamera), bEnableFading(InCamera->bEnableFading), FadeAmount(InCamera->FadeAmount), FadeTimeRemaining(InCamera->FadeTimeRemaining)
20 Пустое тело функции.
```

<a id="sym-1349091"></a>

## FSavedFadeState::~FSavedFadeState

Source/Runtime/Engine/Private/Replication.cpp, строка 21 · function

```
FSavedFadeState::~FSavedFadeState()
```

AST · строки 21–26

```
23 Записывает в Camera->bEnableFading значение bEnableFading
24 Записывает в Camera->FadeAmount значение FadeAmount
25 Записывает в Camera->FadeTimeRemaining значение FadeTimeRemaining
```

<a id="sym-1349092"></a>

## UReverbEffect::UReverbEffect

Source/Runtime/Engine/Private/ReverbEffect.cpp, строка 7 · function

```
UReverbEffect::UReverbEffect(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–27

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в bBypassEarlyReflections значение true
11 Записывает в bBypassLateReflections значение false
12 Записывает в Density значение 1.0f
13 Записывает в Diffusion значение 1.0f
14 Записывает в Gain значение 0.32f
15 Записывает в GainHF значение 0.89f
16 Записывает в DecayTime значение 1.49f
17 Записывает в DecayHFRatio значение 0.83f
18 Записывает в ReflectionsGain значение 0.05f
19 Записывает в ReflectionsDelay значение 0.007f
20 Записывает в LateGain значение 1.26f
21 Записывает в LateDelay значение 0.011f
22 Записывает в AirAbsorptionGainHF значение 0.994f
24 Ветка препроцессора — #if WITH_EDITORONLY_DATA
25   Записывает в bChanged значение false
```

<a id="sym-1349093"></a>

## UReverbEffect::PostEditChangeProperty

Source/Runtime/Engine/Private/ReverbEffect.cpp, строка 30 · function

```
void UReverbEffect::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Выполняет присваивание bChanged из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в bChanged значение true
```

<a id="sym-1349094"></a>

## FReverbSettings::operator ==

Source/Runtime/Engine/Private/ReverbSettings.cpp, строка 10 · function

```
bool FReverbSettings::operator ==(const FReverbSettings & Other) const
```

AST · строки 10–17

```
12 Возвращает (bApplyReverb == Other.bApplyReverb && ReverbEffect == Other.ReverbEffect && ReverbPluginEffect == Other.ReverbPluginEffect && Volume == Other.Volume && FadeTime == Other.FadeTime)
```

<a id="sym-1349095"></a>

## FReverbSettings::PostSerialize

Source/Runtime/Engine/Private/ReverbSettings.cpp, строка 20 · function

```
void FReverbSettings::PostSerialize(const FArchive & Ar)
```

AST · строки 20–128

```
22 Если (Ar.UEVer() < VER_UE4_REVERB_EFFECT_ASSET_TYPE)
24   Объявляет — FString ReverbAssetName;
25   Выбор ветви — switch (ReverbType_DEPRECATED)
27     Ветка REVERB_Default
29       Завершает вызов без значения
31     Ветка REVERB_Bathroom
32       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/Bathroom.Bathroom")
33       Выходит из ближайшего цикла или switch — break;
35     Ветка REVERB_StoneRoom
36       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/StoneRoom.StoneRoom")
37       Выходит из ближайшего цикла или switch — break;
39     Ветка REVERB_Auditorium
40       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/Auditorium.Auditorium")
41       Выходит из ближайшего цикла или switch — break;
43     Ветка REVERB_ConcertHall
44       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/ConcertHall.ConcertHall")
45       Выходит из ближайшего цикла или switch — break;
47     Ветка REVERB_Cave
48       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/Cave.Cave")
49       Выходит из ближайшего цикла или switch — break;
51     Ветка REVERB_Hallway
52       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/Hallway.Hallway")
53       Выходит из ближайшего цикла или switch — break;
55     Ветка REVERB_StoneCorridor
56       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/StoneCorridor.StoneCorridor")
57       Выходит из ближайшего цикла или switch — break;
59     Ветка REVERB_Alley
60       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/Alley.Alley")
61       Выходит из ближайшего цикла или switch — break;
63     Ветка REVERB_Forest
64       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/Forest.Forest")
65       Выходит из ближайшего цикла или switch — break;
67     Ветка REVERB_City
68       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/City.City")
69       Выходит из ближайшего цикла или switch — break;
71     Ветка REVERB_Mountains
72       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/Mountains.Mountains")
73       Выходит из ближайшего цикла или switch — break;
75     Ветка REVERB_Quarry
76       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/Quarry.Quarry")
77       Выходит из ближайшего цикла или switch — break;
79     Ветка REVERB_Plain
80       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/Plain.Plain")
81       Выходит из ближайшего цикла или switch — break;
83     Ветка REVERB_ParkingLot
84       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/ParkingLot.ParkingLot")
85       Выходит из ближайшего цикла или switch — break;
87     Ветка REVERB_SewerPipe
88       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/SewerPipe.SewerPipe")
89       Выходит из ближайшего цикла или switch — break;
91     Ветка REVERB_Underwater
92       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/Underwater.Underwater")
93       Выходит из ближайшего цикла или switch — break;
95     Ветка REVERB_SmallRoom
96       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/SmallRoom.SmallRoom")
97       Выходит из ближайшего цикла или switch — break;
99     Ветка REVERB_MediumRoom
100       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/MediumRoom.MediumRoom")
101       Выходит из ближайшего цикла или switch — break;
103     Ветка REVERB_LargeRoom
104       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/LargeRoom.LargeRoom")
105       Выходит из ближайшего цикла или switch — break;
107     Ветка REVERB_MediumHall
108       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/MediumHall.MediumHall")
109       Выходит из ближайшего цикла или switch — break;
111     Ветка REVERB_LargeHall
112       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/LargeHall.LargeHall")
113       Выходит из ближайшего цикла или switch — break;
115     Ветка REVERB_Plate
116       Записывает в ReverbAssetName значение TEXT("/Engine/EngineSounds/ReverbSettings/Plate.Plate")
117       Выходит из ближайшего цикла или switch — break;
119     Ветка default
121       Вызывает checkNoEntry()
122       Выходит из ближайшего цикла или switch — break;
125   Записывает в ReverbEffect значение LoadObject<UReverbEffect>(NULL, *ReverbAssetName)
126   Вызывает check(ReverbEffect)
```

<a id="sym-1349096"></a>

## ARigidBodyBase::ARigidBodyBase

Source/Runtime/Engine/Private/RigidBodyBase.cpp, строка 7 · function

```
ARigidBodyBase::ARigidBodyBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1349097"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/RuntimeOptionsBase.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogRuntimeOptionsBase,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1349098"></a>

## URuntimeOptionsBase::URuntimeOptionsBase

Source/Runtime/Engine/Private/RuntimeOptionsBase.cpp, строка 16 · function

```
URuntimeOptionsBase::URuntimeOptionsBase()
```

AST · строки 16–19

```
18 Записывает в OptionCommandPrefix значение TEXT("ro")
```

<a id="sym-1349099"></a>

## URuntimeOptionsBase::InitializeRuntimeOptions

Source/Runtime/Engine/Private/RuntimeOptionsBase.cpp, строка 21 · function

```
void URuntimeOptionsBase::InitializeRuntimeOptions()
```

AST · строки 21–46

```
23 Вызывает check(HasAnyFlags(RF_ClassDefaultObject))
24 Вызывает check(!OptionCommandPrefix.IsEmpty())
26 Если (!GetClass()->HasAnyClassFlags(CLASS_Abstract))
29   Объявляет — int32 NumNonAbstractVersions = 0;
30   Цикл — for (UClass* CurrentClass = GetClass(); CurrentClass != URuntimeOptionsBase::StaticClass(); CurrentClass = CurrentClass->GetSuperClass())
32     Если (!CurrentClass->HasAnyClassFlags(CLASS_Abstract))
34       Операция — ++NumNonAbstractVersions
37   Вызывает ensureAlwaysMsgf(NumNonAbstractVersions == 1, TEXT("Error in %s hierarchy; properties should only be introduced in leaf non-abstract subclasses of URuntimeOptionsBase"), *GetClass()->GetName())
40   Вызывает FConfigContext::ReadIntoGConfig().Load(*GetClass()->ClassConfigName.ToString())
43   Вызывает ApplyCommandlineOverrides()
44   Вызывает RegisterSupportedConsoleVariables(false)
```

<a id="sym-1349100"></a>

## URuntimeOptionsBase::ApplyCommandlineOverrides

Source/Runtime/Engine/Private/RuntimeOptionsBase.cpp, строка 48 · function

```
void URuntimeOptionsBase::ApplyCommandlineOverrides()
```

AST · строки 48–63

```
50 Ветка препроцессора — #if UE_RUNTIMEOPTIONSBASE_SUPPORT_COMMANDLINE
52   Перебор — for (const FProperty* Property : TFieldRange<const FProperty>(GetClass()))
54     Объявляет — const FString FullyQualifiedName = FString::Printf(TEXT("%s.%s"), *OptionCommandPrefix, *Property->GetName());
56     Объявляет — FString CommandLineOverride;
57     Если (FParse::Value(FCommandLine::Get(), *FString::Printf(TEXT("%s="), *FullyQualifiedName), /*out*/ CommandLineOverride))
59       Вызывает Property->ImportText_InContainer(*CommandLineOverride, this, this, PPF_None)
```

<a id="sym-1349101"></a>

## URuntimeOptionsBase::RegisterSupportedConsoleVariables

Source/Runtime/Engine/Private/RuntimeOptionsBase.cpp, строка 65 · function

```
void URuntimeOptionsBase::RegisterSupportedConsoleVariables(bool bDuringReload)
```

AST · строки 65–116

```
67 Ветка препроцессора — #if UE_RUNTIMEOPTIONSBASE_SUPPORT_CVARS
68   Перебор — for (const FProperty* Property : TFieldRange<const FProperty>(GetClass()))
70     Объявляет — const FString FullyQualifiedName = FString::Printf(TEXT("%s.%s"), *OptionCommandPrefix, *Property->GetName());
72     Объявляет — uint8* DataPtr = Property->ContainerPtrToValuePtr<uint8>(this, 0);
74     Объявляет — FString DisplayName;
75     Ветка препроцессора — #if WITH_EDITOR
76       Записывает в DisplayName значение Property->GetMetaData("DisplayName")
79     Если (bDuringReload)
81       Вызывает IConsoleManager::Get().UnregisterConsoleObject(*FullyQualifiedName, /*bKeepState=*/ false)
84     Если (IConsoleObject* ExistingObj = IConsoleManager::Get().FindConsoleObject(*FullyQualifiedName, /*bTrackFrequentCalls=*/ false))
86       Вызывает UE_LOGF(LogRuntimeOptionsBase, Error, "A conflicting CVar '%ls' already exists when trying to register a runtime option for the property %ls%ls::%ls", *FullyQualifiedName, GetClass()->GetPrefixCPP(), *GetClass()->GetName(), *Property->GetName())
92     Иначе
94       Если (const FNumericProperty* NumericProperty = CastField<const FNumericProperty>(Property))
96         Если (NumericProperty->IsFloatingPoint())
98           Вызывает IConsoleManager::Get().RegisterConsoleVariableRef(*FullyQualifiedName, *(float*)DataPtr, *DisplayName, ECVF_Default)
100         Иначе
100           Если (NumericProperty->IsInteger())
102             Вызывает IConsoleManager::Get().RegisterConsoleVariableRef(*FullyQualifiedName, *(int32*)DataPtr, *DisplayName, ECVF_Default)
105       Иначе
105         Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
107           Вызывает IConsoleManager::Get().RegisterConsoleVariableRef(*FullyQualifiedName, *(bool*)DataPtr, *DisplayName, ECVF_Default)
109         Иначе
109           Если (const FStrProperty* StringProperty = CastField<FStrProperty>(Property))
111             Вызывает IConsoleManager::Get().RegisterConsoleVariableRef(*FullyQualifiedName, *(FString*)DataPtr, *DisplayName, ECVF_Default)
```

<a id="sym-1349102"></a>

## URuntimeOptionsBase::PostInitProperties

Source/Runtime/Engine/Private/RuntimeOptionsBase.cpp, строка 118 · function

```
void URuntimeOptionsBase::PostInitProperties()
```

AST · строки 118–125

```
120 Вызывает Super::PostInitProperties()
121 Если (HasAnyFlags(RF_ClassDefaultObject))
123   Вызывает InitializeRuntimeOptions()
```

<a id="sym-1349103"></a>

## URuntimeOptionsBase::PostReloadConfig

Source/Runtime/Engine/Private/RuntimeOptionsBase.cpp, строка 127 · function

```
void URuntimeOptionsBase::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

AST · строки 127–147

```
130 Вызывает ApplyCommandlineOverrides()
133 Вызывает RegisterSupportedConsoleVariables(true)
136 Если (UE_LOG_ACTIVE(LogRuntimeOptionsBase, Verbose))
138   Вызывает UE_LOGF(LogRuntimeOptionsBase, Verbose, "After %ls%ls::PostReloadConfig:", GetClass()->GetPrefixCPP(), *GetClass()->GetName())
139   Перебор — for (const FProperty* Property : TFieldRange<const FProperty>(GetClass()))
141     Объявляет — FString Value;
142     Вызывает Property->ExportText_InContainer(0, Value, this, this, this, 0)
144     Вызывает UE_LOGF(LogRuntimeOptionsBase, Verbose, "\t%ls%ls::%ls = %ls", GetClass()->GetPrefixCPP(), *GetClass()->GetName(), *Property->GetName(), *Value)
```

<a id="sym-1349104"></a>

## USCS_Node::USCS_Node

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 15 · function

```
USCS_Node::USCS_Node(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–27

```
16 Инициализирует — : Super(ObjectInitializer)
18 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19   Записывает в bIsNative_DEPRECATED значение false
22 Записывает в bIsParentComponentNative значение false
24 Ветка препроцессора — #if WITH_EDITOR
25   Записывает в EditorComponentInstance значение nullptr
```

<a id="sym-1349105"></a>

## USCS_Node::GetActualComponentTemplate

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 29 · function

```
UActorComponent * USCS_Node::GetActualComponentTemplate(UBlueprintGeneratedClass * ActualBPGC) const
```

AST · строки 29–54

```
31 Объявляет — UActorComponent* OverridenComponentTemplate = nullptr;
32 Объявляет — static const FBoolConfigValueHelper EnableInheritableComponents(TEXT("Kismet"), TEXT("bEnableInheritableComponents"), GEngineIni);
33 Если (EnableInheritableComponents)
35   Объявляет — const USimpleConstructionScript* SCS = GetSCS();
36   Если (SCS != ActualBPGC->SimpleConstructionScript)
38     Объявляет — const FComponentKey ComponentKey(this);
40     Тело цикла — do
42       Объявляет — UInheritableComponentHandler* InheritableComponentHandler = ActualBPGC->GetInheritableComponentHandler();
43       Если (InheritableComponentHandler)
45         Записывает в OverridenComponentTemplate значение InheritableComponentHandler->GetOverridenComponentTemplate(ComponentKey)
48       Записывает в ActualBPGC значение Cast<UBlueprintGeneratedClass>(ActualBPGC->GetSuperClass())
40     Условие продолжения — (!OverridenComponentTemplate && ActualBPGC && SCS != ActualBPGC->SimpleConstructionScript)
53 Возвращает OverridenComponentTemplate ? OverridenComponentTemplate : ToRawPtr(ComponentTemplate)
```

<a id="sym-1349106"></a>

## USCS_Node::GetActualComponentTemplateData

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 56 · function

```
const FBlueprintCookedComponentInstancingData * USCS_Node::GetActualComponentTemplateData(UBlueprintGeneratedClass * ActualBPGC) const
```

AST · строки 56–82

```
58 Объявляет — const FBlueprintCookedComponentInstancingData* OverridenComponentTemplateData = nullptr;
59 Объявляет — static const FBoolConfigValueHelper EnableInheritableComponents(TEXT("Kismet"), TEXT("bEnableInheritableComponents"), GEngineIni);
60 Если (EnableInheritableComponents)
62   Объявляет — const USimpleConstructionScript* SCS = GetSCS();
63   Если (SCS != ActualBPGC->SimpleConstructionScript)
65     Объявляет — const FComponentKey ComponentKey(this);
67     Тело цикла — do
69       Объявляет — UInheritableComponentHandler* InheritableComponentHandler = ActualBPGC->GetInheritableComponentHandler();
70       Если (InheritableComponentHandler)
72         Записывает в OverridenComponentTemplateData значение InheritableComponentHandler->GetOverridenComponentTemplateData(ComponentKey)
75       Записывает в ActualBPGC значение Cast<UBlueprintGeneratedClass>(ActualBPGC->GetSuperClass())
67     Условие продолжения — (!OverridenComponentTemplateData && ActualBPGC && SCS != ActualBPGC->SimpleConstructionScript)
81 Возвращает OverridenComponentTemplateData ? OverridenComponentTemplateData : &CookedComponentInstancingData
```

<a id="sym-1349107"></a>

## USCS_Node::ExecuteNodeOnActor

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 84 · function

```
UActorComponent * USCS_Node::ExecuteNodeOnActor(AActor * Actor,USceneComponent * ParentComponent,const FTransform * RootTransform,const FRotationConversionCache * RootRelativeRotationCache,bool bIsDefaultTransform,ESpawnActorScaleMethod TransformScaleMethod)
```

AST · строки 84–227

```
86 Вызывает check(Actor != nullptr)
87 Вызывает check(IsValid(ParentComponent) || (RootTransform != nullptr))
90 Объявляет — UActorComponent* NewActorComp = nullptr;
91 Объявляет — UBlueprintGeneratedClass* ActualBPGC = CastChecked<UBlueprintGeneratedClass>(Actor->GetClass());
92 Объявляет — const FBlueprintCookedComponentInstancingData* ActualComponentTemplateData = ActualBPGC->UseFastPathComponentInstancing() ? GetActualComponentTemplateData(ActualBPGC) : nullptr;
93 Если (ActualComponentTemplateData && ActualComponentTemplateData->bHasValidCookedData && ensureMsgf(ActualComponentTemplateData->ComponentTemplateClass != nullptr, TEXT("SCS fast path (%s.%s): Cooked data is valid, but runtime support data is not initialized. Using the slow path instead."), *ActualBPGC->GetName(), *InternalVariableName.ToString()))
97   Записывает в NewActorComp значение Actor->CreateComponentFromTemplateData(ActualComponentTemplateData, InternalVariableName)
99 Иначе
99   Если (UActorComponent* ActualComponentTemplate = GetActualComponentTemplate(ActualBPGC))
101     Записывает в NewActorComp значение Actor->CreateComponentFromTemplate(ActualComponentTemplate, InternalVariableName)
104 Если (NewActorComp != nullptr)
106   Записывает в NewActorComp->CreationMethod значение EComponentCreationMethod::SimpleConstructionScript
109   Вызывает NewActorComp->SetNetAddressable()
111   Если (!NewActorComp->HasBeenCreated())
114     Вызывает NewActorComp->OnComponentCreated()
118   Объявляет — USceneComponent* NewSceneComp = Cast<USceneComponent>(NewActorComp);
119   Если (NewSceneComp != nullptr)
122     Объявляет — UWorld* World = Actor->GetWorld();
123     Объявляет — bool bRegisterComponent = World && World->bIsWorldInitialized;
128     Если (!IsValid(ParentComponent) || ParentComponent == NewSceneComp)
130       Объявляет — FTransform WorldTransform = *RootTransform;
131       Выбор ветви — switch(TransformScaleMethod)
133         Ветка ESpawnActorScaleMethod::OverrideRootScale
134         Ветка ESpawnActorScaleMethod::SelectDefaultAtRuntime
136           Выходит из ближайшего цикла или switch — break;
137         Ветка ESpawnActorScaleMethod::MultiplyWithRoot
138           Записывает в WorldTransform значение NewSceneComp->GetRelativeTransform() * WorldTransform
139           Выходит из ближайшего цикла или switch — break;
142       Если (bIsDefaultTransform)
147         Вызывает WorldTransform.SetScale3D(NewSceneComp->GetRelativeScale3D())
150       Если (RootRelativeRotationCache)
152         Вызывает NewSceneComp->SetRelativeRotationCache(*RootRelativeRotationCache)
155       Вызывает NewSceneComp->SetWorldTransform(WorldTransform)
156       Вызывает Actor->SetRootComponent(NewSceneComp)
159       Если (Actor->HasDeferredComponentRegistration() && bRegisterComponent)
162         Вызывает Actor->RegisterAllComponents()
166     Иначе
168       Вызывает NewSceneComp->SetupAttachment(ParentComponent, AttachToName)
172     Если (bRegisterComponent)
174       Объявляет — FStaticMeshComponentBulkReregisterContext* ReregisterContext = Cast<USimpleConstructionScript>(GetOuter())->GetReregisterContext();
175       Если (ReregisterContext)
177         Вызывает ReregisterContext->AddConstructedComponent(NewSceneComp)
179       Вызывает USimpleConstructionScript::RegisterInstancedComponent(NewSceneComp)
184   Объявляет — FName VarName = InternalVariableName;
185   Если (VarName != NAME_None)
187     Объявляет — UClass* ActorClass = Actor->GetClass();
188     Если (FObjectPropertyBase* Prop = FindFProperty<FObjectPropertyBase>(ActorClass, VarName))
191       Если (Prop->PropertyClass == nullptr || NewActorComp->IsA(Prop->PropertyClass))
193         Вызывает Prop->SetObjectPropertyValue_InContainer(Actor, NewActorComp)
195       Иначе
197         Вызывает UE_LOGF(LogBlueprint, Log, "ExecuteNodeOnActor: Property '%ls' on '%ls' is of type '%ls'. Could not assign '%ls' to it.", *VarName.ToString(), *Actor->GetName(), *Prop->PropertyClass->GetName(), *NewActorComp->GetName())
200     Иначе
202       Вызывает UE_LOGF(LogBlueprint, Log, "ExecuteNodeOnActor: Couldn't find property '%ls' on '%ls'", *VarName.ToString(), *Actor->GetName())
203       Ветка препроцессора — #if WITH_EDITOR
205         Объявляет — USimpleConstructionScript* SCS = GetSCS();
206         Если (SCS != nullptr && (SCS->IsConstructingEditorComponents() || SCS->GetComponentEditorActorInstance() == Actor))
208           Записывает в EditorComponentInstance значение NewSceneComp
215   Объявляет — USceneComponent* ParentSceneComponentOfChildren = (NewSceneComp != nullptr) ? NewSceneComp : ParentComponent;
218   Цикл — for (int32 NodeIdx = 0; NodeIdx < ChildNodes.Num(); NodeIdx++)
220     Объявляет — USCS_Node* Node = ChildNodes[NodeIdx];
221     Вызывает check(Node != nullptr)
222     Вызывает Node->ExecuteNodeOnActor(Actor, ParentSceneComponentOfChildren, nullptr, nullptr, false)
226 Возвращает NewActorComp
```

<a id="sym-1349108"></a>

## USCS_Node::GetAllNodes

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 229 · function

```
TArray<USCS_Node * > USCS_Node::GetAllNodes()
```

AST · строки 229–245

```
231 Объявляет — TArray<USCS_Node*> AllNodes;
234 Вызывает AllNodes.Add(this)
237 Цикл — for(int32 ChildIdx=0; ChildIdx<ChildNodes.Num(); ChildIdx++)
239   Объявляет — USCS_Node* ChildNode = ChildNodes[ChildIdx];
240   Вызывает check(ChildNode != NULL)
241   Вызывает AllNodes.Append( ChildNode->GetAllNodes() )
244 Возвращает AllNodes
```

<a id="sym-1349109"></a>

## USCS_Node::AddChildNode

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 247 · function

```
void USCS_Node::AddChildNode(USCS_Node * InNode,bool bAddToAllNodes)
```

AST · строки 247–259

```
249 Если (InNode != NULL && !ChildNodes.Contains(InNode))
251   Вызывает Modify()
253   Вызывает ChildNodes.Add(InNode)
254   Если (bAddToAllNodes)
256     Вызывает FSCSAllNodesHelper::Add(GetSCS(), InNode)
```

<a id="sym-1349110"></a>

## USCS_Node::RemoveChildNodeAt

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 261 · function

```
void USCS_Node::RemoveChildNodeAt(int32 ChildIndex,bool bRemoveFromAllNodes)
```

AST · строки 261–274

```
263 Если (ChildIndex >= 0 && ChildIndex < ChildNodes.Num())
265   Вызывает Modify()
267   Объявляет — USCS_Node* ChildNode = ChildNodes[ChildIndex];
268   Вызывает ChildNodes.RemoveAt(ChildIndex)
269   Если (bRemoveFromAllNodes)
271     Вызывает FSCSAllNodesHelper::Remove(GetSCS(), ChildNode)
```

<a id="sym-1349111"></a>

## USCS_Node::RemoveChildNode

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 276 · function

```
void USCS_Node::RemoveChildNode(USCS_Node * InNode,bool bRemoveFromAllNodes)
```

AST · строки 276–283

```
278 Вызывает Modify()
279 Если (ChildNodes.Remove(InNode) != INDEX_NONE && bRemoveFromAllNodes)
281   Вызывает FSCSAllNodesHelper::Remove(GetSCS(), InNode)
```

<a id="sym-1349112"></a>

## USCS_Node::MoveChildNodes

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 285 · function

```
void USCS_Node::MoveChildNodes(USCS_Node * SourceNode,int32 InsertLocation)
```

AST · строки 285–312

```
287 Если (SourceNode)
289   Вызывает Modify()
290   Вызывает SourceNode->Modify()
292   Объявляет — USimpleConstructionScript* SourceSCS = SourceNode->GetSCS();
293   Объявляет — USimpleConstructionScript* MySCS = GetSCS();
294   Если (SourceSCS != MySCS)
296     Перебор — for (USCS_Node* SCSNode : SourceNode->ChildNodes)
298       Вызывает FSCSAllNodesHelper::Remove(SourceSCS, SCSNode)
299       Вызывает FSCSAllNodesHelper::Add(MySCS, SCSNode)
302   Если (InsertLocation == INDEX_NONE)
304     Вызывает ChildNodes.Append(SourceNode->ChildNodes)
306   Иначе
308     Вызывает ChildNodes.Insert(SourceNode->ChildNodes, InsertLocation)
310   Вызывает SourceNode->ChildNodes.Empty()
```

<a id="sym-1349113"></a>

## USCS_Node::GetAllNodes

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 314 · function

```
TArray<const USCS_Node * > USCS_Node::GetAllNodes() const
```

AST · строки 314–330

```
316 Объявляет — TArray<const USCS_Node*> AllNodes;
319 Вызывает AllNodes.Add(this)
322 Цикл — for(int32 ChildIdx=0; ChildIdx<ChildNodes.Num(); ChildIdx++)
324   Объявляет — const USCS_Node* ChildNode = ChildNodes[ChildIdx];
325   Вызывает check(ChildNode != NULL)
326   Вызывает AllNodes.Append( ChildNode->GetAllNodes() )
329 Возвращает AllNodes
```

<a id="sym-1349114"></a>

## USCS_Node::IsChildOf

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 332 · function

```
bool USCS_Node::IsChildOf(USCS_Node * TestParent)
```

AST · строки 332–340

```
334 Объявляет — TArray<USCS_Node*> AllNodes;
335 Если (TestParent != NULL)
337   Записывает в AllNodes значение TestParent->GetAllNodes()
339 Возвращает AllNodes.Contains(this)
```

<a id="sym-1349115"></a>

## USCS_Node::PreloadChain

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 342 · function

```
void USCS_Node::PreloadChain()
```

AST · строки 342–369

```
344 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USCS_Node::PreloadChain)
346 Вызывает ConditionalPreload()
348 Если (ComponentTemplate)
350   Вызывает ComponentTemplate->ConditionalPreload()
352   Объявляет — TArray<UObject*> Children;
353   Вызывает GetObjectsWithOuter(ComponentTemplate, Children, EGetObjectsFlags::IncludeNestedObjects)
355   Перебор — for (UObject* Obj : Children)
357     Вызывает Obj->ConditionalPreload()
361 Цикл — for( decltype(ChildNodes)::TIterator ChildIt(ChildNodes); ChildIt; ++ChildIt )
363   Объявляет — USCS_Node* CurrentChild = *ChildIt;
364   Если ( CurrentChild )
366     Вызывает CurrentChild->PreloadChain()
```

<a id="sym-1349116"></a>

## USCS_Node::IsRootNode

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 371 · function

```
bool USCS_Node::IsRootNode() const
```

AST · строки 371–375

```
373 Объявляет — USimpleConstructionScript* SCS = GetSCS();
374 Возвращает (SCS->GetRootNodes().Contains(const_cast<USCS_Node*>(this)))
```

<a id="sym-1349117"></a>

## USCS_Node::RenameComponentTemplate

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 377 · function

```
void USCS_Node::RenameComponentTemplate(UActorComponent * ComponentTemplate,const FName & NewName)
```

AST · строки 377–409

```
379 Если (ComponentTemplate != nullptr && ComponentTemplate->HasAllFlags(RF_ArchetypeObject))
382   Объявляет — TArray<UObject*> ArchetypeInstances;
383   Вызывает ComponentTemplate->GetArchetypeInstances(ArchetypeInstances)
386   Объявляет — const FString NewComponentName = NewName.ToString();
387   Вызывает ComponentTemplate->Rename(*(NewComponentName + USimpleConstructionScript::ComponentTemplateNameSuffix), nullptr, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
390   Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
393     Если (ArchetypeInstance->HasAllFlags(RF_ArchetypeObject | RF_InheritableComponentTemplate))
395       Вызывает RenameComponentTemplate(CastChecked<UActorComponent>(ArchetypeInstance), NewName)
397     Иначе
400       Если (AActor* Actor = Cast<AActor>(ArchetypeInstance->GetOuter()))
402         Вызывает Actor->CheckComponentInstanceName(NewName)
405       Вызывает ArchetypeInstance->Rename(*NewComponentName, nullptr, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
```

<a id="sym-1349118"></a>

## USCS_Node::SetVariableName

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 411 · function

```
void USCS_Node::SetVariableName(const FName & NewName,bool bRenameTemplate)
```

AST · строки 411–423

```
416 Если (bRenameTemplate && ComponentTemplate != nullptr)
419   Вызывает RenameComponentTemplate(ComponentTemplate, NewName)
422 Записывает в InternalVariableName значение NewName
```

<a id="sym-1349119"></a>

## USCS_Node::NameWasModified

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 426 · function

```
void USCS_Node::NameWasModified()
```

Передаёт управление OnNameChangedExternal.ExecuteIfBound с аргументами InternalVariableName. Сам вызов записан как отдельная инструкция.

AST · строки 426–429

```
428 Вызывает OnNameChangedExternal.ExecuteIfBound(InternalVariableName)
```

<a id="sym-1349120"></a>

## USCS_Node::SetOnNameChanged

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 431 · function

```
void USCS_Node::SetOnNameChanged(const FSCSNodeNameChanged & OnChange)
```

Выполняет присваивание OnNameChangedExternal из OnChange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 431–434

```
433 Записывает в OnNameChangedExternal значение OnChange
```

<a id="sym-1349121"></a>

## USCS_Node::FindMetaDataEntryIndexForKey

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 437 · function

```
int32 USCS_Node::FindMetaDataEntryIndexForKey(const FName Key) const
```

AST · строки 437–447

```
439 Цикл — for(int32 i=0; i<MetaDataArray.Num(); i++)
441   Если (MetaDataArray[i].DataKey == Key)
443     Возвращает i
446 Возвращает INDEX_NONE
```

<a id="sym-1349122"></a>

## USCS_Node::GetMetaData

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 449 · function

```
const FString & USCS_Node::GetMetaData(const FName Key) const
```

Границы Ctags · строки 449–454

```
451 Объявляет — int32 EntryIndex = FindMetaDataEntryIndexForKey(Key);
452 Вызывает check(EntryIndex != INDEX_NONE)
453 Возвращает MetaDataArray[EntryIndex].DataValue
```

<a id="sym-1349123"></a>

## USCS_Node::SetMetaData

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 456 · function

```
void USCS_Node::SetMetaData(const FName Key,FString Value)
```

AST · строки 456–467

```
458 Объявляет — int32 EntryIndex = FindMetaDataEntryIndexForKey(Key);
459 Если (EntryIndex != INDEX_NONE)
461   Записывает в MetaDataArray[EntryIndex].DataValue значение MoveTemp(Value)
463 Иначе
465   Вызывает MetaDataArray.Emplace( FBPVariableMetaDataEntry(Key, MoveTemp(Value)) )
```

<a id="sym-1349124"></a>

## USCS_Node::RemoveMetaData

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 469 · function

```
void USCS_Node::RemoveMetaData(const FName Key)
```

AST · строки 469–476

```
471 Объявляет — int32 EntryIndex = FindMetaDataEntryIndexForKey(Key);
472 Если (EntryIndex != INDEX_NONE)
474   Вызывает MetaDataArray.RemoveAt(EntryIndex)
```

<a id="sym-1349125"></a>

## USCS_Node::Serialize

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 478 · function

```
void USCS_Node::Serialize(FArchive & Ar)
```

AST · строки 478–501

```
480 Вызывает Super::Serialize(Ar)
482 Если (Ar.IsLoading())
484   Если (Ar.IsPersistent() && !Ar.HasAnyPortFlags(PPF_Duplicate | PPF_DuplicateForPIE))
488     Если (ComponentClass == nullptr && ComponentTemplate != nullptr)
490       Записывает в ComponentClass значение ComponentTemplate->GetClass()
495     Если (ComponentTemplate != nullptr)
497       Вызывает ComponentTemplate->ClearFlags(RF_InheritableComponentTemplate)
```

<a id="sym-1349126"></a>

## USCS_Node::PostLoad

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 503 · function

```
void USCS_Node::PostLoad()
```

AST · строки 503–510

```
505 Вызывает Super::PostLoad()
507 Ветка препроцессора — #if WITH_EDITOR
508   Вызывает ValidateGuid()
```

<a id="sym-1349127"></a>

## USCS_Node::SetParent

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 514 · function

```
void USCS_Node::SetParent(USCS_Node * InParentNode)
```

AST · строки 514–538

```
516 Вызывает ensure(InParentNode)
517 Объявляет — USimpleConstructionScript* ParentSCS = InParentNode ? InParentNode->GetSCS() : nullptr;
518 Вызывает ensure(ParentSCS)
519 Объявляет — UClass* ParentBlueprintGeneratedClass = ParentSCS ? ParentSCS->GetOwnerClass() : nullptr;
521 Если (ParentBlueprintGeneratedClass && InParentNode)
523   Объявляет — const FName NewParentComponentOrVariableName = InParentNode->GetVariableName();
524   Объявляет — const FName NewParentComponentOwnerClassName = ParentBlueprintGeneratedClass->GetFName();
527   Если (bIsParentComponentNative || ParentComponentOrVariableName != NewParentComponentOrVariableName || ParentComponentOwnerClassName != NewParentComponentOwnerClassName)
531     Вызывает Modify()
533     Записывает в bIsParentComponentNative значение false
534     Записывает в ParentComponentOrVariableName значение NewParentComponentOrVariableName
535     Записывает в ParentComponentOwnerClassName значение NewParentComponentOwnerClassName
```

<a id="sym-1349128"></a>

## USCS_Node::SetParent

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 540 · function

```
void USCS_Node::SetParent(const USceneComponent * InParentComponent)
```

AST · строки 540–558

```
542 Вызывает check(InParentComponent != NULL)
544 Объявляет — const FName NewParentComponentOrVariableName = InParentComponent->GetFName();
545 Объявляет — const FName NewParentComponentOwnerClassName = NAME_None;
548 Если (!bIsParentComponentNative || ParentComponentOrVariableName != NewParentComponentOrVariableName || ParentComponentOwnerClassName != NewParentComponentOwnerClassName)
552   Вызывает Modify()
554   Записывает в bIsParentComponentNative значение true
555   Записывает в ParentComponentOrVariableName значение NewParentComponentOrVariableName
556   Записывает в ParentComponentOwnerClassName значение NewParentComponentOwnerClassName
```

<a id="sym-1349129"></a>

## USCS_Node::GetParentComponentTemplate

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 560 · function

```
USceneComponent * USCS_Node::GetParentComponentTemplate(UBlueprint * InBlueprint) const
```

AST · строки 560–564

```
562 Вызывает check(InBlueprint && InBlueprint->GeneratedClass)
563 Возвращает GetParentComponentTemplate(CastChecked<UBlueprintGeneratedClass>(InBlueprint->GeneratedClass))
```

<a id="sym-1349130"></a>

## USCS_Node::GetParentComponentTemplate

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 566 · function

```
USceneComponent * USCS_Node::GetParentComponentTemplate(UBlueprintGeneratedClass * BPGC) const
```

AST · строки 566–625

```
568 Объявляет — USceneComponent* ParentComponentTemplate = nullptr;
569 Если (ParentComponentOrVariableName != NAME_None)
571   Вызывает check(BPGC)
574   Если (bIsParentComponentNative)
577     Объявляет — AActor* CDO = BPGC->GetDefaultObject<AActor>();
578     Если (CDO != nullptr)
581       Перебор — for (UActorComponent* ActorComp : CDO->GetComponents())
583         Объявляет — USceneComponent* CompTemplate = Cast<USceneComponent>(ActorComp);
584         Если (CompTemplate && CompTemplate->GetFName() == ParentComponentOrVariableName)
587           Записывает в ParentComponentTemplate значение CompTemplate
588           Выходит из ближайшего цикла или switch — break;
594   Иначе
597     Объявляет — TArray<UBlueprintGeneratedClass*> ParentBPStack;
598     Вызывает UBlueprint::GetBlueprintHierarchyFromClass(BPGC, ParentBPStack)
601     Цикл — for (int32 StackIndex = ParentBPStack.Num() - 1; StackIndex > 0 && !ParentComponentTemplate; --StackIndex)
603       Объявляет — UBlueprintGeneratedClass* ParentBPGC = ParentBPStack[StackIndex];
604       Если (ParentBPGC && ParentBPGC->SimpleConstructionScript && ParentBPGC->GetFName() == ParentComponentOwnerClassName)
609         Перебор — for (USCS_Node* Node : ParentBPGC->SimpleConstructionScript->GetAllNodes())
611           Объявляет — USceneComponent* CompTemplate = Cast<USceneComponent>(Node->ComponentTemplate);
612           Если (CompTemplate && Node->GetVariableName() == ParentComponentOrVariableName)
615             Записывает в ParentComponentTemplate значение Cast<USceneComponent>(Node->GetActualComponentTemplate(Cast<UBlueprintGeneratedClass>(BPGC)))
616             Выходит из ближайшего цикла или switch — break;
624 Возвращает ParentComponentTemplate
```

<a id="sym-1349131"></a>

## USCS_Node::SaveToTransactionBuffer

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 627 · function

```
void USCS_Node::SaveToTransactionBuffer()
```

AST · строки 627–638

```
629 Вызывает Modify()
631 Перебор — for (USCS_Node* ChildNode : GetChildNodes())
633   Если (ChildNode)
635     Вызывает ChildNode->SaveToTransactionBuffer()
```

<a id="sym-1349132"></a>

## USCS_Node::ValidateGuid

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 640 · function

```
void USCS_Node::ValidateGuid()
```

AST · строки 640–655

```
645 Если (!VariableGuid.IsValid() && (InternalVariableName != NAME_None))
647   Объявляет — const FString HashString = InternalVariableName.ToString();
648   Вызывает ensure(HashString.Len())
650   Объявляет — const uint32 BufferLength = HashString.Len() * sizeof(HashString[0]);
651   Объявляет — uint32 HashBuffer[5];
652   Вызывает FSHA1::HashBuffer(*HashString, BufferLength, reinterpret_cast<uint8*>(HashBuffer))
653   Записывает в VariableGuid значение FGuid(HashBuffer[1], HashBuffer[2], HashBuffer[3], HashBuffer[4])
```

<a id="sym-1349133"></a>

## USCS_Node::IsDataValid

Source/Runtime/Engine/Private/SCS_Node.cpp, строка 657 · function

```
EDataValidationResult USCS_Node::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 657–680

```
659 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
660 Записывает в Result значение (Result == EDataValidationResult::NotValidated) ? EDataValidationResult::Valid : Result
663 Если (ComponentTemplate)
665   Объявляет — EDataValidationResult ComponentResult = AsConst(*ComponentTemplate).IsDataValid(Context);
666   Записывает в Result значение CombineDataValidationResults(Result, ComponentResult)
670 Перебор — for (USCS_Node* Child : ChildNodes)
672   Если (Child)
674     Объявляет — EDataValidationResult ChildResult = Child->IsDataValid(Context);
675     Записывает в Result значение CombineDataValidationResults(Result, ChildResult)
679 Возвращает Result
```

<a id="sym-1349134"></a>

## Audio::FSoundWavePCMLoader::FSoundWavePCMLoader

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 15 · function

```
Audio::FSoundWavePCMLoader::FSoundWavePCMLoader()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1349135"></a>

## Audio::FSoundWavePCMLoader::LoadSoundWave

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 19 · function

```
void Audio::FSoundWavePCMLoader::LoadSoundWave(USoundWave * InSoundWave,TFunction<void (const USoundWave * SoundWave,const Audio::FSampleBuffer & OutSampleBuffer)> OnLoaded,bool bSynchronous)
```

AST · строки 19–63

```
21 Объявляет — FAudioDeviceHandle AudioDevice = FAudioDevice::GetMainAudioDevice();
23 Если (!AudioDevice || !InSoundWave)
25   Завершает вызов без значения
28 Объявляет — FLoadingSoundWaveInfo LoadingSoundWaveInfo;
30 Объявляет — const bool bRequestPrecache = InSoundWave->GetPrecacheState() != ESoundWavePrecacheState::Done || !InSoundWave->RawPCMData || InSoundWave->RawPCMDataSize == 0;
33 Если (bRequestPrecache)
35   Записывает в LoadingSoundWaveInfo.Status значение FLoadingSoundWaveInfo::LoadStatus::Loading
38   Вызывает AudioDevice->Precache(InSoundWave, bSynchronous, false, true)
40 Иначе
42   Записывает в LoadingSoundWaveInfo.Status значение FLoadingSoundWaveInfo::LoadStatus::Loaded
45 Если (bSynchronous)
47   Вызывает check(InSoundWave->GetPrecacheState() == ESoundWavePrecacheState::Done)
49   Объявляет — const Audio::DefaultUSoundWaveSampleType* RawPCMData = reinterpret_cast<const Audio::DefaultUSoundWaveSampleType*>(InSoundWave->RawPCMData);
50   Объявляет — const int32 NumSamples = InSoundWave->RawPCMDataSize / sizeof(Audio::DefaultUSoundWaveSampleType);
52   Объявляет — TSampleBuffer<> SampleBuffer(RawPCMData, NumSamples, InSoundWave->NumChannels, InSoundWave->GetSampleRateForCurrentPlatform());
53   Вызывает OnLoaded(InSoundWave, SampleBuffer)
56 Иначе
58   Записывает в LoadingSoundWaveInfo.SoundWave значение InSoundWave
59   Записывает в LoadingSoundWaveInfo.OnLoaded значение MoveTemp(OnLoaded)
61   Вызывает LoadingSoundWaves.Add(LoadingSoundWaveInfo)
```

<a id="sym-1349136"></a>

## Audio::FSoundWavePCMLoader::Update

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 66 · function

```
void Audio::FSoundWavePCMLoader::Update()
```

AST · строки 66–89

```
68 Цикл — for (int32 i = LoadingSoundWaves.Num() - 1; i >= 0; --i)
70   Объявляет — FLoadingSoundWaveInfo& LoadingSoundWaveInfo = LoadingSoundWaves[i];
71   Если (USoundWave* SoundWave = LoadingSoundWaveInfo.SoundWave)
73     Если (SoundWave->GetPrecacheState() == ESoundWavePrecacheState::Done)
75       Записывает в LoadingSoundWaveInfo.Status значение FLoadingSoundWaveInfo::LoadStatus::Loaded
78     Если (LoadingSoundWaveInfo.Status == FLoadingSoundWaveInfo::LoadStatus::Loaded)
80       Объявляет — const Audio::DefaultUSoundWaveSampleType* RawPCMData = reinterpret_cast<const Audio::DefaultUSoundWaveSampleType*>(SoundWave->RawPCMData);
81       Объявляет — const int32 NumSamples = SoundWave->RawPCMDataSize / sizeof(Audio::DefaultUSoundWaveSampleType);
83       Объявляет — TSampleBuffer<> SampleBuffer(RawPCMData, NumSamples, SoundWave->NumChannels, SoundWave->GetSampleRateForCurrentPlatform());
84       Вызывает LoadingSoundWaveInfo.OnLoaded(SoundWave, SampleBuffer)
85       Вызывает LoadingSoundWaves.RemoveAtSwap(i, EAllowShrinking::No)
```

<a id="sym-1349137"></a>

## Audio::FSoundWavePCMLoader::AddReferencedObjects

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 91 · function

```
void Audio::FSoundWavePCMLoader::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 91–98

```
93 Перебор — for (FLoadingSoundWaveInfo& LoadingSoundWave : LoadingSoundWaves)
95   Вызывает check(LoadingSoundWave.SoundWave)
96   Вызывает Collector.AddReferencedObject(LoadingSoundWave.SoundWave)
```

<a id="sym-1349138"></a>

## Audio::FSoundWavePCMLoader::GetReferencerName

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 100 · function

```
FString Audio::FSoundWavePCMLoader::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSoundWavePCMLoader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает TEXT("FSoundWavePCMLoader")
```

<a id="sym-1349139"></a>

## Audio::FSoundWavePCMWriter::FSoundWavePCMWriter

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 105 · function

```
Audio::FSoundWavePCMWriter::FSoundWavePCMWriter(int32 InChunkSize)
```

AST · строки 105–112

```
106 Инициализирует — : CurrentSoundWave(0) , CurrentState(ESoundWavePCMWriterState::Idle) , bWasPreviouslyAddedToRoot(false) , ChunkSize(InChunkSize) , CurrentPackage(nullptr)
111 Пустое тело функции.
```

<a id="sym-1349140"></a>

## Audio::FSoundWavePCMWriter::~FSoundWavePCMWriter

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 115 · function

```
Audio::FSoundWavePCMWriter::~FSoundWavePCMWriter()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает Reset()
```

<a id="sym-1349141"></a>

## Audio::FSoundWavePCMWriter::BeginGeneratingSoundWaveFromBuffer

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 120 · function

```
bool Audio::FSoundWavePCMWriter::BeginGeneratingSoundWaveFromBuffer(const TSampleBuffer<> & InSampleBuffer,USoundWave * SoundWaveToSaveTo,TFunction<void (const USoundWave *)> OnSuccess)
```

AST · строки 120–161

```
122 Если (!IsDone())
124   Вызывает UE_LOGF(LogAudio, Error, "This instance of FSoundWavePCMWriter is already processing another write operation.")
125   Возвращает false
128 Записывает в CurrentState значение ESoundWavePCMWriterState::Generating
131 Если (SoundWaveToSaveTo == nullptr)
133   Записывает в CurrentSoundWave значение NewObject<USoundWave>()
134   Вызывает CurrentSoundWave->AddToRoot()
136 Иначе
138   Записывает в CurrentSoundWave значение SoundWaveToSaveTo
139   Записывает в bWasPreviouslyAddedToRoot значение CurrentSoundWave->IsRooted()
140   Вызывает CurrentSoundWave->AddToRoot()
142   Объявляет — FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager();
143   Если (AudioDeviceManager)
145     Вызывает AudioDeviceManager->StopSoundsUsingResource(CurrentSoundWave)
149 Записывает в CurrentBuffer значение InSampleBuffer
152 Если (CurrentBuffer.GetNumChannels() > 2)
154   Вызывает CurrentBuffer.MixBufferToChannels(2)
157 Вызывает CurrentOperation.Reset(new FAsyncSoundWavePCMWriterTask(this, ESoundWavePCMWriteTaskType::GenerateAndWriteSoundWave, OnSuccess))
158 Вызывает CurrentOperation->StartBackgroundTask()
160 Возвращает true
```

<a id="sym-1349142"></a>

## Audio::FSoundWavePCMWriter::BeginWriteToSoundWave

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 163 · function

```
bool Audio::FSoundWavePCMWriter::BeginWriteToSoundWave(const FString & FileName,const TSampleBuffer<> & InSampleBuffer,FString InPath,TFunction<void (const USoundWave *)> OnSuccess,TObjectPtr<USoundWave> InSoundWaveTransformationTarget)
```

AST · строки 163–241

```
165 Если (!IsDone())
167   Вызывает UE_LOGF(LogAudio, Error, "This instance of FSoundWavePCMWriter is already processing another write operation.")
168   Возвращает false
171 Если (!GIsEditor)
173   Вызывает UE_LOGF(LogAudio, Error, "Writing to a SoundWave is only available in the editor.")
174   Возвращает false
177 Записывает в CurrentState значение ESoundWavePCMWriterState::Generating
179 Вызывает FPaths::NormalizeDirectoryName(InPath)
181 Записывает в AbsoluteFilePath значение TEXT("/Game/") + InPath + FString("/") + FileName
183 Записывает в AbsoluteFilePath значение AbsoluteFilePath.Replace(TEXT("//"), TEXT("/"), ESearchCase::CaseSensitive)
185 Объявляет — FText InvalidPathReason;
186 Объявляет — bool const bValidPackageName = FPackageName::IsValidLongPackageName(AbsoluteFilePath, false, &InvalidPathReason);
188 Если (!bValidPackageName)
190   Вызывает UE_LOGF(LogAudio, Warning, "File path given was not valid (%ls): the recording output will be saved to a USoundWave at the root of the Content folder.", *InvalidPathReason.ToString())
191   Записывает в AbsoluteFilePath значение TEXT("/Game/") + FString("/") + FileName
192   Записывает в AbsoluteFilePath значение AbsoluteFilePath.Replace(TEXT("//"), TEXT("/"), ESearchCase::CaseSensitive)
196 Записывает в CurrentPackage значение CreatePackage( *AbsoluteFilePath)
199 Записывает в CurrentSoundWave значение NewObject<USoundWave>(CurrentPackage, *FileName, RF_Public | RF_Standalone | RF_Transactional, InSoundWaveTransformationTarget)
200 Вызывает CurrentSoundWave->AddToRoot()
202 Ветка препроцессора — #if WITH_EDITOR
203   Вызывает CurrentSoundWave->ResetInvalidTemplateArguments()
206   Вызывает check(CurrentSoundWave->Transformations.IsEmpty())
209 Записывает в CurrentBuffer значение InSampleBuffer
212 Если (CurrentBuffer.GetNumChannels() > 2)
214   Вызывает CurrentBuffer.MixBufferToChannels(2)
217 Вызывает CurrentOperation.Reset(new FAsyncSoundWavePCMWriterTask(this, ESoundWavePCMWriteTaskType::GenerateAndWriteSoundWave, [this, OnSuccess, InSoundWaveTransformationTarget](const USoundWave* InSoundWave) { if (!IsValid(CurrentSoundWave)) { UE_LOGF(LogAudio, Error, "CurrentSoundWave is not valid in GenerateAndWriteSoundWave."); return; } // Invalidate compressed data on new soundwave so that it gets refreshed or the soundwave is not seekable // and causes this error: FMixerBuffer::CreateStreamingBuffer failed to StreamCompressedInfo on SoundWave CurrentSoundWave->InvalidateCompressedData(true); // calls CurrentSoundWave->FreeResources(), note the game thread is the audio thread in the editor #if WITH_EDITOR if (InSoundWaveTransformationTarget && InSoundWaveTransformationTarget->Transformations.Num() > 0) { CurrentSoundWave->OverwriteSoundWaveDataWithTransformationData(InSoundWaveTransformationTarget->Transformations); } #endif //WITH_EDITOR OnSuccess(InSoundWave); }))
238 Вызывает CurrentOperation->StartBackgroundTask()
240 Возвращает true
```

<a id="sym-1349143"></a>

## Audio::FSoundWavePCMWriter::BeginWriteToSoundWave::__anon7a73ba0c0102

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 218 · function

```
Audio::FSoundWavePCMWriter::BeginWriteToSoundWave::__anon7a73ba0c0102(const USoundWave* InSoundWave)
```

Лямбда AST · строки 218–237

```
217 Захват лямбды — [this, OnSuccess, InSoundWaveTransformationTarget]
219 Если (!IsValid(CurrentSoundWave))
221   Вызывает UE_LOGF(LogAudio, Error, "CurrentSoundWave is not valid in GenerateAndWriteSoundWave.")
222   Завершает вызов без значения
227 Вызывает CurrentSoundWave->InvalidateCompressedData(true)
229 Ветка препроцессора — #if WITH_EDITOR
230   Если (InSoundWaveTransformationTarget && InSoundWaveTransformationTarget->Transformations.Num() > 0)
232     Вызывает CurrentSoundWave->OverwriteSoundWaveDataWithTransformationData(InSoundWaveTransformationTarget->Transformations)
236 Вызывает OnSuccess(InSoundWave)
```

<a id="sym-1349144"></a>

## Audio::FSoundWavePCMWriter::PrepWavFileOutput

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 243 · function

```
bool Audio::FSoundWavePCMWriter::PrepWavFileOutput(const TSampleBuffer<> & InSampleBuffer,const FString & FileName,const FString & FilePath)
```

AST · строки 243–277

```
245 Объявляет — const bool bIsRelativePath = FPaths::IsRelative(FilePath);
246 Если (bIsRelativePath)
248   Записывает в AbsoluteFilePath значение FPaths::ProjectSavedDir() + TEXT("BouncedWavFiles/") + FilePath
249   Записывает в AbsoluteFilePath значение FPaths::ConvertRelativePathToFull(AbsoluteFilePath)
251 Иначе
253   Записывает в AbsoluteFilePath значение FilePath
257 Вызывает FPaths::NormalizeDirectoryName(AbsoluteFilePath)
260 Вызывает FPaths::CollapseRelativeDirectories(AbsoluteFilePath)
262 Записывает в CurrentState значение ESoundWavePCMWriterState::Generating
264 Если (!CreateDirectoryIfNeeded(AbsoluteFilePath))
266   Вызывает UE_LOGF(LogAudio, Error, "Write to Wav File failed: Invalid directory path %ls", *AbsoluteFilePath)
267   Записывает в CurrentState значение ESoundWavePCMWriterState::Failed
268   Возвращает false
272 Записывает в AbsoluteFilePath значение AbsoluteFilePath + TEXT("/") + FileName + TEXT(".wav")
274 Записывает в CurrentBuffer значение InSampleBuffer
276 Возвращает true
```

<a id="sym-1349145"></a>

## Audio::FSoundWavePCMWriter::BeginWriteToWavFile

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 279 · function

```
bool Audio::FSoundWavePCMWriter::BeginWriteToWavFile(const TSampleBuffer<> & InSampleBuffer,const FString & FileName,const FString & FilePath,TFunction<void ()> OnSuccess)
```

AST · строки 279–302

```
281 Если (!IsDone())
283   Вызывает UE_LOGF(LogAudio, Error, "This instance of FSoundWavePCMWriter is already processing another write operation.")
284   Возвращает false
287 Если (!PrepWavFileOutput(InSampleBuffer, FileName, FilePath))
289   Возвращает false
293 Объявляет — TFunction<void(const USoundWave*)> WrappedCallback = [OnSuccess](const USoundWave*) { OnSuccess(); };
298 Вызывает CurrentOperation.Reset(new FAsyncSoundWavePCMWriterTask(this, ESoundWavePCMWriteTaskType::WriteWavFile, WrappedCallback))
299 Вызывает CurrentOperation->StartBackgroundTask()
301 Возвращает true
```

<a id="sym-1349146"></a>

## Audio::FSoundWavePCMWriter::BeginWriteToWavFile::__anon7a73ba0c0202

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 294 · function

```
Audio::FSoundWavePCMWriter::BeginWriteToWavFile::__anon7a73ba0c0202(const USoundWave*)
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — [OnSuccess]
295 Вызывает OnSuccess()
```

<a id="sym-1349147"></a>

## Audio::FSoundWavePCMWriter::SynchronouslyWriteToWavFile

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 304 · function

```
bool Audio::FSoundWavePCMWriter::SynchronouslyWriteToWavFile(const TSampleBuffer<> & InSampleBuffer,const FString & FileName,const FString & FilePath,FString * OutFilePathName)
```

AST · строки 304–326

```
306 Если (!IsDone())
308   Вызывает UE_LOGF(LogAudio, Error, "This instance of FSoundWavePCMWriter is already processing another write operation.")
309   Возвращает false
312 Если (!PrepWavFileOutput(InSampleBuffer, FileName, FilePath))
314   Возвращает false
317 Вызывает CurrentOperation.Reset(new FAsyncSoundWavePCMWriterTask(this, ESoundWavePCMWriteTaskType::WriteWavFile, [](const USoundWave*){}))
318 Вызывает CurrentOperation->StartSynchronousTask()
320 Если (OutFilePathName != nullptr)
322   Записывает в *OutFilePathName значение AbsoluteFilePath
325 Возвращает true
```

<a id="sym-1349148"></a>

## Audio::FSoundWavePCMWriter::SynchronouslyWriteToWavFile::__anon7a73ba0c0302

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 317 · function

```
Audio::FSoundWavePCMWriter::SynchronouslyWriteToWavFile::__anon7a73ba0c0302(const USoundWave*)
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — []
317 Пустое тело функции.
```

<a id="sym-1349149"></a>

## Audio::FSoundWavePCMWriter::SynchronouslyWriteSoundWave

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 328 · function

```
USoundWave * Audio::FSoundWavePCMWriter::SynchronouslyWriteSoundWave(const TSampleBuffer<> & InSampleBuffer,const FString * FileName,const FString * FilePath,TObjectPtr<USoundWave> InSoundWaveTransformationTarget)
```

AST · строки 328–411

```
330 Если (!IsDone())
332   Вызывает UE_LOGF(LogAudio, Error, "This instance of FSoundWavePCMWriter is already processing another write operation.")
333   Возвращает nullptr
336 Записывает в CurrentState значение ESoundWavePCMWriterState::Generating
338 Объявляет — bool bWillWriteToDisk = false;
340 Если (GIsEditor && FileName != nullptr)
342   Если (FilePath != nullptr)
344     Записывает в AbsoluteFilePath значение TEXT("/Game/") + *FilePath + FString("/") + *FileName
346   Иначе
348     Записывает в AbsoluteFilePath значение TEXT("/Game/") + *FileName
352   Вызывает FPaths::NormalizeDirectoryName(AbsoluteFilePath)
353   Записывает в AbsoluteFilePath значение AbsoluteFilePath.Replace(TEXT("//"), TEXT("/"), ESearchCase::CaseSensitive)
355   Объявляет — FText InvalidPathReason;
356   Объявляет — bool const bValidPackageName = FPackageName::IsValidLongPackageName(AbsoluteFilePath, false, &InvalidPathReason);
358   Если (!bValidPackageName)
360     Вызывает UE_LOGF(LogAudio, Warning, "File path given was not valid (%ls): the recording output will be saved to a USoundWave at the root of the Content folder.", *InvalidPathReason.ToString())
361     Записывает в AbsoluteFilePath значение TEXT("/Game/") + *FileName
362     Вызывает FPaths::NormalizeDirectoryName(AbsoluteFilePath)
363     Записывает в AbsoluteFilePath значение AbsoluteFilePath.Replace(TEXT("//"), TEXT("/"), ESearchCase::CaseSensitive)
367   Записывает в CurrentPackage значение CreatePackage( *AbsoluteFilePath)
370   Записывает в CurrentSoundWave значение NewObject<USoundWave>(CurrentPackage, **FileName, RF_Public | RF_Standalone)
371   Записывает в bWillWriteToDisk значение true
373 Иначе
375   Записывает в CurrentSoundWave значение NewObject<USoundWave>()
379 Записывает в CurrentBuffer значение InSampleBuffer
382 Если (CurrentBuffer.GetNumChannels() > 2)
384   Вызывает CurrentBuffer.MixBufferToChannels(2)
387 Если (bWillWriteToDisk)
389   Вызывает CurrentOperation.Reset(new FAsyncSoundWavePCMWriterTask(this, ESoundWavePCMWriteTaskType::GenerateAndWriteSoundWave, [](const USoundWave* InSoundWave) {}))
391 Иначе
393   Вызывает CurrentOperation.Reset(new FAsyncSoundWavePCMWriterTask(this, ESoundWavePCMWriteTaskType::GenerateSoundWave, [](const USoundWave* InSoundWave) {}))
396 Вызывает CurrentOperation->StartSynchronousTask()
400 Вызывает CurrentSoundWave->InvalidateCompressedData(true)
403 Ветка препроцессора — #if WITH_EDITOR
404   Если (InSoundWaveTransformationTarget && InSoundWaveTransformationTarget->Transformations.Num() > 0)
406     Вызывает CurrentSoundWave->OverwriteSoundWaveDataWithTransformationData(InSoundWaveTransformationTarget->Transformations)
410 Возвращает CurrentSoundWave
```

<a id="sym-1349150"></a>

## Audio::FSoundWavePCMWriter::SynchronouslyWriteSoundWave::__anon7a73ba0c0402

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 389 · function

```
Audio::FSoundWavePCMWriter::SynchronouslyWriteSoundWave::__anon7a73ba0c0402(const USoundWave* InSoundWave)
```

Лямбда AST · строки 389–389

```
389 Захват лямбды — []
389 Пустое тело функции.
```

<a id="sym-1349151"></a>

## Audio::FSoundWavePCMWriter::SynchronouslyWriteSoundWave::__anon7a73ba0c0502

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 393 · function

```
Audio::FSoundWavePCMWriter::SynchronouslyWriteSoundWave::__anon7a73ba0c0502(const USoundWave* InSoundWave)
```

Лямбда AST · строки 393–393

```
393 Захват лямбды — []
393 Пустое тело функции.
```

<a id="sym-1349152"></a>

## Audio::FSoundWavePCMWriter::CheckStatus

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 413 · function

```
float Audio::FSoundWavePCMWriter::CheckStatus(ESoundWavePCMWriterState * OutCurrentState)
```

AST · строки 413–421

```
415 Если (OutCurrentState)
417   Записывает в *OutCurrentState значение CurrentState
420 Возвращает ((float)Progress.GetValue()) / (SerializedWavData.Num() + 1)
```

<a id="sym-1349153"></a>

## Audio::FSoundWavePCMWriter::CancelWrite

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 423 · function

```
void Audio::FSoundWavePCMWriter::CancelWrite()
```

AST · строки 423–435

```
425 Если (CurrentOperation.IsValid())
427   Если (!CurrentOperation->Cancel())
429     Вызывает CurrentOperation->EnsureCompletion(true)
432   Вызывает CurrentOperation.Reset()
434 Записывает в CurrentState значение ESoundWavePCMWriterState::Cancelled
```

<a id="sym-1349154"></a>

## Audio::FSoundWavePCMWriter::IsDone

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 437 · function

```
bool Audio::FSoundWavePCMWriter::IsDone()
```

AST · строки 437–449

```
439 Объявляет — bool bCurrentOperationDone = true;
440 Если (CurrentOperation.IsValid())
442   Записывает в bCurrentOperationDone значение CurrentOperation->IsDone()
445 Возвращает ((CurrentState == ESoundWavePCMWriterState::Suceeded || CurrentState == ESoundWavePCMWriterState::Failed || CurrentState == ESoundWavePCMWriterState::Cancelled || CurrentState == ESoundWavePCMWriterState::Idle) && bCurrentOperationDone)
```

<a id="sym-1349155"></a>

## Audio::FSoundWavePCMWriter::Reset

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 451 · function

```
void Audio::FSoundWavePCMWriter::Reset()
```

AST · строки 451–465

```
453 Вызывает CancelWrite()
455 Если (CurrentSoundWave && CurrentSoundWave->IsValidLowLevel() && !bWasPreviouslyAddedToRoot)
457   Вызывает CurrentSoundWave->RemoveFromRoot()
460 Записывает в CurrentSoundWave значение nullptr
461 Записывает в CurrentPackage значение nullptr
463 Вызывает Progress.Set(0)
464 Записывает в CurrentState значение ESoundWavePCMWriterState::Idle
```

<a id="sym-1349156"></a>

## Audio::FSoundWavePCMWriter::GetFinishedSoundWave

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 467 · function

```
USoundWave * Audio::FSoundWavePCMWriter::GetFinishedSoundWave()
```

AST · строки 467–496

```
469 Если (!IsDone())
471   Вызывает UE_LOGF(LogAudio, Warning, "Failed to get finished soundwave: write operation currently still in progress.")
472   Возвращает nullptr
474 Иначе
474   Если (CurrentState != ESoundWavePCMWriterState::Suceeded)
476     Вызывает UE_LOGF(LogAudio, Warning, "Failed to get finished soundwave: write operation failed.")
477     Возвращает nullptr
480 Если (CurrentSoundWave)
482   Если (!bWasPreviouslyAddedToRoot)
484     Вызывает CurrentSoundWave->RemoveFromRoot()
487   Возвращает CurrentSoundWave
491 Вызывает check(CurrentSoundWave == nullptr)
492 Записывает в CurrentSoundWave значение NewObject<USoundWave>()
493 Вызывает ApplyBufferToSoundWave()
495 Возвращает CurrentSoundWave
```

<a id="sym-1349157"></a>

## Audio::FSoundWavePCMWriter::SaveFinishedSoundWaveToPath

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 498 · function

```
void Audio::FSoundWavePCMWriter::SaveFinishedSoundWaveToPath(const FString & FileName,FString InPath)
```

AST · строки 498–526

```
501 Если (!GIsEditor)
503   Вызывает UE_LOGF(LogAudio, Warning, "SoundWave assets can only be saved with the editor.")
504   Завершает вызов без значения
506 Иначе
506   Если (!IsDone())
508     Вызывает UE_LOGF(LogAudio, Warning, "Failed to kick off save: write operation still in progress.")
509     Завершает вызов без значения
511   Иначе
511     Если (CurrentState != ESoundWavePCMWriterState::Suceeded)
513       Вызывает UE_LOGF(LogAudio, Warning, "Failed to kick off save: write operation failed.")
514       Завершает вызов без значения
517 Если (!CreateDirectoryIfNeeded(InPath))
519   Вызывает UE_LOGF(LogAudio, Warning, "Failed to kick off save: invalid directory %ls", *InPath)
520   Завершает вызов без значения
523 Записывает в AbsoluteFilePath значение InPath + FString("/") + FileName
524 Записывает в AbsoluteFilePath значение AbsoluteFilePath.Replace(TEXT("//"), TEXT("/"), ESearchCase::CaseSensitive)
525 Вызывает SerializeSoundWaveToAsset()
```

<a id="sym-1349158"></a>

## Audio::FSoundWavePCMWriter::ApplyBufferToSoundWave

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 530 · function

```
void Audio::FSoundWavePCMWriter::ApplyBufferToSoundWave()
```

AST · строки 530–549

```
533 Вызывает CurrentSoundWave->InvalidateCompressedData(false /* bFreeResources */, false /* bRebuildStreamingChunk */)
535 Вызывает CurrentSoundWave->SetSampleRate(CurrentBuffer.GetSampleRate())
536 Записывает в CurrentSoundWave->NumChannels значение CurrentBuffer.GetNumChannels()
537 Записывает в CurrentSoundWave->RawPCMDataSize значение CurrentBuffer.GetNumSamples() * sizeof(int16)
538 Записывает в CurrentSoundWave->Duration значение (float) CurrentBuffer.GetNumFrames() / CurrentBuffer.GetSampleRate()
539 Записывает в CurrentSoundWave->TotalSamples значение CurrentBuffer.GetNumSamples()
541 Если (CurrentSoundWave->RawPCMData != nullptr)
543   Вызывает FMemory::Free(CurrentSoundWave->RawPCMData)
544   Записывает в CurrentSoundWave->RawPCMData значение nullptr
547 Записывает в CurrentSoundWave->RawPCMData значение (uint8*)FMemory::Malloc(CurrentSoundWave->RawPCMDataSize)
548 Вызывает FMemory::Memcpy(CurrentSoundWave->RawPCMData, CurrentBuffer.GetData(), CurrentSoundWave->RawPCMDataSize)
```

<a id="sym-1349159"></a>

## Audio::FSoundWavePCMWriter::SerializeSoundWaveToAsset

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 551 · function

```
void Audio::FSoundWavePCMWriter::SerializeSoundWaveToAsset()
```

AST · строки 551–587

```
553 Вызывает check(CurrentSoundWave != nullptr)
554 Записывает в CurrentState значение ESoundWavePCMWriterState::Generating
556 Если (CurrentBuffer.GetNumSamples() == 0)
558   Вызывает UE_LOGF(LogAudio, Error, "Writing out wav file failed- There was no audio data to write.")
559   Записывает в CurrentState значение ESoundWavePCMWriterState::Failed
560   Завершает вызов без значения
563 Вызывает SerializedWavData.Reset()
564 Вызывает SerializeWaveFile(SerializedWavData, (const uint8*)CurrentBuffer.GetData(), CurrentBuffer.GetNumSamples() * sizeof(int16), CurrentBuffer.GetNumChannels(), CurrentBuffer.GetSampleRate())
566 Вызывает UE_LOGF(LogAudio, Verbose, "Serializing %d sample file (%d bytes) to sound asset at %ls", CurrentBuffer.GetNumSamples(), SerializedWavData.Num(), *AbsoluteFilePath)
571 Объявляет — FSharedBuffer Buffer = FSharedBuffer::Clone(SerializedWavData.GetData(), SerializedWavData.Num());
573 Ветка препроцессора — #if WITH_EDITORONLY_DATA
574   Вызывает CurrentSoundWave->RawData.UpdatePayload(Buffer)
575   Ветка препроцессора — #else //WITH_EDITORONLY_DATA
576     Вызывает checkNoEntry()
579 Объявляет — USoundWave* SavedSoundWave = CurrentSoundWave;
581 Вызывает AsyncTask(ENamedThreads::GameThread, [SavedSoundWave]() { FAssetRegistryModule::AssetCreated(SavedSoundWave); SavedSoundWave->MarkPackageDirty(); })
586 Записывает в CurrentState значение ESoundWavePCMWriterState::Suceeded
```

<a id="sym-1349160"></a>

## Audio::FSoundWavePCMWriter::SerializeSoundWaveToAsset::__anon7a73ba0c0602

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 581 · function

```
Audio::FSoundWavePCMWriter::SerializeSoundWaveToAsset::__anon7a73ba0c0602()
```

Лямбда AST · строки 581–584

```
581 Захват лямбды — [SavedSoundWave]
582 Вызывает FAssetRegistryModule::AssetCreated(SavedSoundWave)
583 Вызывает SavedSoundWave->MarkPackageDirty()
```

<a id="sym-1349161"></a>

## Audio::FSoundWavePCMWriter::SerializeBufferToWavFile

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 589 · function

```
void Audio::FSoundWavePCMWriter::SerializeBufferToWavFile()
```

AST · строки 589–655

```
591 Записывает в CurrentState значение ESoundWavePCMWriterState::Generating
593 Если (CurrentBuffer.GetNumSamples() == 0)
595   Вызывает UE_LOGF(LogAudio, Error, "Writing out wav file failed- There was no audio data to write.")
596   Записывает в CurrentState значение ESoundWavePCMWriterState::Failed
597   Завершает вызов без значения
601 Вызывает CurrentBuffer.Clamp(0.9999f)
602 Вызывает SerializeWaveFile(SerializedWavData, (const uint8*) CurrentBuffer.GetData(), CurrentBuffer.GetNumSamples() * sizeof(int16), CurrentBuffer.GetNumChannels(), CurrentBuffer.GetSampleRate())
603 Вызывает UE_LOGF(LogAudio, Verbose, "Serializing %d sample file (%d bytes) to %ls", CurrentBuffer.GetNumSamples(), SerializedWavData.Num(), *AbsoluteFilePath)
604 Если (SerializedWavData.Num() == 0)
606   Вызывает UE_LOGF(LogAudio, Error, "Wave serialize operation failed: failiure in SerializeWaveFile")
607   Записывает в CurrentState значение ESoundWavePCMWriterState::Failed
608   Завершает вызов без значения
610 Иначе
612   Записывает в CurrentState значение ESoundWavePCMWriterState::WritingToDisk
613   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
615   Объявляет — IFileHandle* FileHandle = PlatformFile.OpenWrite(*AbsoluteFilePath);
616   Если (FileHandle)
618     Объявляет — int32 NumChunks = FMath::CeilToInt((float)SerializedWavData.Num() / ChunkSize);
619     Вызывает UE_LOGF(LogAudio, Verbose, "Writing wav file in %d chunks...", NumChunks)
620     Цикл — for (int32 ChunkIndex = 0; ChunkIndex < NumChunks; ChunkIndex++)
622       Объявляет — int32 BufferIndex = ChunkIndex * ChunkSize;
623       Объявляет — uint8* BufferPtr = &(SerializedWavData.GetData()[BufferIndex]);
626       Объявляет — int32 CurrentChunkSize = FMath::Min(ChunkSize, SerializedWavData.Num() - BufferIndex);
628       Если (!FileHandle->Write(BufferPtr, CurrentChunkSize))
630         Вызывает UE_LOGF(LogAudio, Error, "Wave serialize operation failed: failiure in SerializeWaveFile. Chunk: %d Index: %d ChunkSize: %d", ChunkIndex, BufferIndex, CurrentChunkSize)
631         Вызывает SerializedWavData.Reset()
632         Операция — delete FileHandle
633         Записывает в CurrentState значение ESoundWavePCMWriterState::Failed
634         Завершает вызов без значения
638       Вызывает Progress.Add(CurrentChunkSize)
643     Операция — delete FileHandle
645   Иначе
647     Вызывает UE_LOGF(LogAudio, Error, "Wave serialize operation failed: failiure in SerializeWaveFile")
648     Вызывает SerializedWavData.Reset()
649     Записывает в CurrentState значение ESoundWavePCMWriterState::Failed
650     Завершает вызов без значения
653 Вызывает UE_LOGF(LogAudio, Verbose, "Succeeded in writing wav file.")
654 Записывает в CurrentState значение ESoundWavePCMWriterState::Suceeded
```

<a id="sym-1349162"></a>

## Audio::FSoundWavePCMWriter::CreateDirectoryIfNeeded

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 657 · function

```
bool Audio::FSoundWavePCMWriter::CreateDirectoryIfNeeded(FString & DirectoryPath)
```

AST · строки 657–669

```
659 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
661 Если (!PlatformFile.DirectoryExists(*DirectoryPath))
663   Если (!PlatformFile.CreateDirectoryTree(*DirectoryPath))
665     Возвращает false
668 Возвращает true
```

<a id="sym-1349163"></a>

## Audio::FAsyncSoundWavePCMWriteWorker::FAsyncSoundWavePCMWriteWorker

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 671 · function

```
Audio::FAsyncSoundWavePCMWriteWorker::FAsyncSoundWavePCMWriteWorker(FSoundWavePCMWriter * InWriter,ESoundWavePCMWriteTaskType InTaskType,TFunction<void (const USoundWave *)> OnSuccess)
```

AST · строки 671–676

```
672 Инициализирует — : Writer(InWriter) , TaskType(InTaskType) , CallbackOnSuccess(OnSuccess)
675 Пустое тело функции.
```

<a id="sym-1349164"></a>

## Audio::FAsyncSoundWavePCMWriteWorker::~FAsyncSoundWavePCMWriteWorker

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 678 · function

```
Audio::FAsyncSoundWavePCMWriteWorker::~FAsyncSoundWavePCMWriteWorker()
```

AST · строки 678–682

```
680 Объявляет — FScopeLock AbandonLock(&NonAbandonableSection);
681 Вызывает Abandon()
```

<a id="sym-1349165"></a>

## Audio::FAsyncSoundWavePCMWriteWorker::DoWork

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 684 · function

```
void Audio::FAsyncSoundWavePCMWriteWorker::DoWork()
```

AST · строки 684–777

```
686 Вызывает check (Writer)
688 Выбор ветви — switch (TaskType)
690   Ветка Audio::ESoundWavePCMWriteTaskType::GenerateSoundWave
692     Если (Writer->CurrentSoundWave == nullptr)
694       Записывает в Writer->CurrentState значение ESoundWavePCMWriterState::Failed
695       Завершает вызов без значения
698     Объявляет — FScopeLock AbandonLock(&NonAbandonableSection);
699     Записывает в Writer->CurrentState значение ESoundWavePCMWriterState::Generating
700     Вызывает Writer->ApplyBufferToSoundWave()
701     Записывает в Writer->CurrentState значение ESoundWavePCMWriterState::Suceeded
702     Выходит из ближайшего цикла или switch — break;
705   Ветка Audio::ESoundWavePCMWriteTaskType::GenerateAndWriteSoundWave
707     Если (Writer->CurrentSoundWave == nullptr)
709       Записывает в Writer->CurrentState значение ESoundWavePCMWriterState::Failed
710       Завершает вызов без значения
714     Объявляет — FScopeLock AbandonLock(&NonAbandonableSection);
715     Записывает в Writer->CurrentState значение ESoundWavePCMWriterState::Generating
716     Вызывает Writer->ApplyBufferToSoundWave()
720     Объявляет — FScopeLock AbandonLock(&NonAbandonableSection);
721     Записывает в Writer->CurrentState значение ESoundWavePCMWriterState::WritingToDisk
722     Вызывает Writer->SerializeSoundWaveToAsset()
725     Выходит из ближайшего цикла или switch — break;
727   Ветка Audio::ESoundWavePCMWriteTaskType::WriteSoundWave
729     Если (Writer->CurrentSoundWave == nullptr)
731       Записывает в Writer->CurrentState значение ESoundWavePCMWriterState::Failed
732       Завершает вызов без значения
735     Объявляет — FScopeLock AbandonLock(&NonAbandonableSection);
736     Записывает в Writer->CurrentState значение ESoundWavePCMWriterState::WritingToDisk
737     Вызывает Writer->SerializeSoundWaveToAsset()
738     Выходит из ближайшего цикла или switch — break;
741   Ветка Audio::ESoundWavePCMWriteTaskType::WriteWavFile
743     Объявляет — FScopeLock AbandonLock(&NonAbandonableSection);
744     Записывает в Writer->CurrentState значение ESoundWavePCMWriterState::WritingToDisk
745     Вызывает Writer->SerializeBufferToWavFile()
746     Выходит из ближайшего цикла или switch — break;
749   Ветка default
750     Выходит из ближайшего цикла или switch — break;
753 Вызывает check (Writer)
754 Если (Writer->CurrentSoundWave)
757   Если (IsInAudioThread())
759     Вызывает Writer->CurrentSoundWave->SetSoundAssetCompressionType(ESoundAssetCompressionType::PCM)
763   Если (Writer->CurrentSoundWave->RawPCMData)
765     Вызывает FMemory::Free(Writer->CurrentSoundWave->RawPCMData)
766     Записывает в Writer->CurrentSoundWave->RawPCMData значение nullptr
771 Объявляет — const USoundWave* SoundWave = Writer->CurrentSoundWave;
772 Объявляет — TFunction<void(const USoundWave*)> Callback = MoveTemp(CallbackOnSuccess);
774 Вызывает AsyncTask(ENamedThreads::GameThread, [Callback, SoundWave]() { Callback(SoundWave); })
```

<a id="sym-1349166"></a>

## Audio::FAsyncSoundWavePCMWriteWorker::DoWork::__anon7a73ba0c0702

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 774 · function

```
Audio::FAsyncSoundWavePCMWriteWorker::DoWork::__anon7a73ba0c0702()
```

Лямбда AST · строки 774–776

```
774 Захват лямбды — [Callback, SoundWave]
775 Вызывает Callback(SoundWave)
```

<a id="sym-1349167"></a>

## Audio::FAsyncSoundWavePCMWriteWorker::Abandon

Source/Runtime/Engine/Private/SampleBufferIO.cpp, строка 779 · function

```
void Audio::FAsyncSoundWavePCMWriteWorker::Abandon()
```

AST · строки 779–785

```
781 Объявляет — FScopeLock AbandonLock(&NonAbandonableSection);
784 Записывает в Writer->CurrentState значение ESoundWavePCMWriterState::Cancelled
```

<a id="sym-1349168"></a>

## ISaveGameSystem::DoesSaveGameExistAsync

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 13 · function

```
void ISaveGameSystem::DoesSaveGameExistAsync(const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncExistsCallback Callback)
```

AST · строки 13–37

```
15 Объявляет — FString SlotName(Name);
18 Вызывает AsyncTaskPipe.Launch(UE_SOURCE_LOCATION, [this, SlotName, PlatformUserId, Callback]() { // check if the savegame exists int32 UserIndex = FPlatformMisc::GetUserIndexForPlatformUser(PlatformUserId); const ESaveExistsResult Result = DoesSaveGameExistWithResult(*SlotName, UserIndex); // trigger the callback on the game thread. if (Callback) { OnAsyncComplete( [SlotName, PlatformUserId, Result, Callback]() { Callback(SlotName, PlatformUserId, Result); } ); } } )
```

<a id="sym-1349169"></a>

## ISaveGameSystem::DoesSaveGameExistAsync::__anon1b0244c60102

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 20 · function

```
ISaveGameSystem::DoesSaveGameExistAsync::__anon1b0244c60102()
```

Лямбда AST · строки 20–35

```
19 Захват лямбды — [this, SlotName, PlatformUserId, Callback]
22 Объявляет — int32 UserIndex = FPlatformMisc::GetUserIndexForPlatformUser(PlatformUserId);
23 Объявляет — const ESaveExistsResult Result = DoesSaveGameExistWithResult(*SlotName, UserIndex);
26 Если (Callback)
28   Вызывает OnAsyncComplete( [SlotName, PlatformUserId, Result, Callback]() { Callback(SlotName, PlatformUserId, Result); } )
```

<a id="sym-1349170"></a>

## ISaveGameSystem::DoesSaveGameExistAsync::__anon1b0244c60102::__anon1b0244c60202

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 30 · function

```
ISaveGameSystem::DoesSaveGameExistAsync::__anon1b0244c60102::__anon1b0244c60202()
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — [SlotName, PlatformUserId, Result, Callback]
31 Вызывает Callback(SlotName, PlatformUserId, Result)
```

<a id="sym-1349171"></a>

## ISaveGameSystem::SaveGameAsync

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 40 · function

```
void ISaveGameSystem::SaveGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,TSharedRef<const TArray<uint8>> Data,FSaveGameAsyncOpCompleteCallback Callback)
```

AST · строки 40–67

```
42 Объявляет — FString SlotName(Name);
45 Вызывает AsyncTaskPipe.Launch(UE_SOURCE_LOCATION, [this, bAttemptToUseUI, SlotName, PlatformUserId, Data, Callback]() { // save the savegame int32 UserIndex = FPlatformMisc::GetUserIndexForPlatformUser(PlatformUserId); const bool bResult = SaveGame(bAttemptToUseUI, *SlotName, UserIndex, *Data); // trigger the callback on the game thread if (Callback) { OnAsyncComplete( [SlotName, PlatformUserId, bResult, Callback]() { Callback(SlotName, PlatformUserId, bResult); } ); } }, UE::Tasks::ETaskPriority::Default, UE::Tasks::EExtendedTaskPriority::None, UE::Tasks::ETaskFlags::DoNotRunInsideBusyWait // it's a long running task )
```

<a id="sym-1349172"></a>

## ISaveGameSystem::SaveGameAsync::__anon1b0244c60302

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 47 · function

```
ISaveGameSystem::SaveGameAsync::__anon1b0244c60302()
```

Лямбда AST · строки 47–62

```
46 Захват лямбды — [this, bAttemptToUseUI, SlotName, PlatformUserId, Data, Callback]
49 Объявляет — int32 UserIndex = FPlatformMisc::GetUserIndexForPlatformUser(PlatformUserId);
50 Объявляет — const bool bResult = SaveGame(bAttemptToUseUI, *SlotName, UserIndex, *Data);
53 Если (Callback)
55   Вызывает OnAsyncComplete( [SlotName, PlatformUserId, bResult, Callback]() { Callback(SlotName, PlatformUserId, bResult); } )
```

<a id="sym-1349173"></a>

## ISaveGameSystem::SaveGameAsync::__anon1b0244c60302::__anon1b0244c60402

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 57 · function

```
ISaveGameSystem::SaveGameAsync::__anon1b0244c60302::__anon1b0244c60402()
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [SlotName, PlatformUserId, bResult, Callback]
58 Вызывает Callback(SlotName, PlatformUserId, bResult)
```

<a id="sym-1349174"></a>

## ISaveGameSystem::LoadGameAsync

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 70 · function

```
void ISaveGameSystem::LoadGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncLoadCompleteCallback Callback)
```

AST · строки 70–95

```
72 Объявляет — FString SlotName(Name);
75 Вызывает AsyncTaskPipe.Launch(UE_SOURCE_LOCATION, [this, bAttemptToUseUI, SlotName, PlatformUserId, Callback]() { // load the savegame TSharedRef<TArray<uint8>> Data = MakeShared<TArray<uint8>>(); int32 UserIndex = FPlatformMisc::GetUserIndexForPlatformUser(PlatformUserId); const bool bResult = LoadGame(bAttemptToUseUI, *SlotName, UserIndex, Data.Get()); // trigger the callback on the game thread if (Callback) { OnAsyncComplete( [SlotName, PlatformUserId, bResult, Callback, Data]() { Callback(SlotName, PlatformUserId, bResult, Data.Get()); } ); } } )
```

<a id="sym-1349175"></a>

## ISaveGameSystem::LoadGameAsync::__anon1b0244c60502

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 77 · function

```
ISaveGameSystem::LoadGameAsync::__anon1b0244c60502()
```

Лямбда AST · строки 77–93

```
76 Захват лямбды — [this, bAttemptToUseUI, SlotName, PlatformUserId, Callback]
79 Объявляет — TSharedRef<TArray<uint8>> Data = MakeShared<TArray<uint8>>();
80 Объявляет — int32 UserIndex = FPlatformMisc::GetUserIndexForPlatformUser(PlatformUserId);
81 Объявляет — const bool bResult = LoadGame(bAttemptToUseUI, *SlotName, UserIndex, Data.Get());
84 Если (Callback)
86   Вызывает OnAsyncComplete( [SlotName, PlatformUserId, bResult, Callback, Data]() { Callback(SlotName, PlatformUserId, bResult, Data.Get()); } )
```

<a id="sym-1349176"></a>

## ISaveGameSystem::LoadGameAsync::__anon1b0244c60502::__anon1b0244c60602

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 88 · function

```
ISaveGameSystem::LoadGameAsync::__anon1b0244c60502::__anon1b0244c60602()
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — [SlotName, PlatformUserId, bResult, Callback, Data]
89 Вызывает Callback(SlotName, PlatformUserId, bResult, Data.Get())
```

<a id="sym-1349177"></a>

## ISaveGameSystem::LoadGameIfExistsAsync

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 97 · function

```
void ISaveGameSystem::LoadGameIfExistsAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncLoadCompleteCallback Callback)
```

AST · строки 97–129

```
99 Объявляет — FString SlotName(Name);
102 Вызывает AsyncTaskPipe.Launch(UE_SOURCE_LOCATION, [this, bAttemptToUseUI, SlotName, PlatformUserId, Callback]() { // load the savegame if it exists TSharedRef<TArray<uint8>> Data = MakeShared<TArray<uint8>>(); int32 UserIndex = FPlatformMisc::GetUserIndexForPlatformUser(PlatformUserId); const ESaveExistsResult ExistsResult = DoesSaveGameExistWithResult(*SlotName, UserIndex); bool bResult = false; if (ExistsResult == ESaveExistsResult::OK) { bResult = LoadGame(bAttemptToUseUI, *SlotName, UserIndex, Data.Get()); } // trigger the callback on the game thread if (Callback) { OnAsyncComplete( [SlotName, PlatformUserId, bResult, Callback, Data]() { Callback(SlotName, PlatformUserId, bResult, Data.Get()); } ); } } )
```

<a id="sym-1349178"></a>

## ISaveGameSystem::LoadGameIfExistsAsync::__anon1b0244c60702

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 104 · function

```
ISaveGameSystem::LoadGameIfExistsAsync::__anon1b0244c60702()
```

Лямбда AST · строки 104–127

```
103 Захват лямбды — [this, bAttemptToUseUI, SlotName, PlatformUserId, Callback]
106 Объявляет — TSharedRef<TArray<uint8>> Data = MakeShared<TArray<uint8>>();
107 Объявляет — int32 UserIndex = FPlatformMisc::GetUserIndexForPlatformUser(PlatformUserId);
109 Объявляет — const ESaveExistsResult ExistsResult = DoesSaveGameExistWithResult(*SlotName, UserIndex);
110 Объявляет — bool bResult = false;
112 Если (ExistsResult == ESaveExistsResult::OK)
114   Записывает в bResult значение LoadGame(bAttemptToUseUI, *SlotName, UserIndex, Data.Get())
118 Если (Callback)
120   Вызывает OnAsyncComplete( [SlotName, PlatformUserId, bResult, Callback, Data]() { Callback(SlotName, PlatformUserId, bResult, Data.Get()); } )
```

<a id="sym-1349179"></a>

## ISaveGameSystem::LoadGameIfExistsAsync::__anon1b0244c60702::__anon1b0244c60802

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 122 · function

```
ISaveGameSystem::LoadGameIfExistsAsync::__anon1b0244c60702::__anon1b0244c60802()
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [SlotName, PlatformUserId, bResult, Callback, Data]
123 Вызывает Callback(SlotName, PlatformUserId, bResult, Data.Get())
```

<a id="sym-1349180"></a>

## ISaveGameSystem::DeleteGameAsync

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 132 · function

```
void ISaveGameSystem::DeleteGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncOpCompleteCallback Callback)
```

AST · строки 132–156

```
134 Объявляет — FString SlotName(Name);
137 Вызывает AsyncTaskPipe.Launch(UE_SOURCE_LOCATION, [this, bAttemptToUseUI, SlotName, PlatformUserId, Callback]() { // delete the savegame int32 UserIndex = FPlatformMisc::GetUserIndexForPlatformUser(PlatformUserId); const bool bResult = DeleteGame(bAttemptToUseUI, *SlotName, UserIndex); // trigger the callback on the game thread if (Callback) { OnAsyncComplete( [SlotName, PlatformUserId, bResult, Callback]() { Callback(SlotName, PlatformUserId, bResult); } ); } } )
```

<a id="sym-1349181"></a>

## ISaveGameSystem::DeleteGameAsync::__anon1b0244c60902

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 139 · function

```
ISaveGameSystem::DeleteGameAsync::__anon1b0244c60902()
```

Лямбда AST · строки 139–154

```
138 Захват лямбды — [this, bAttemptToUseUI, SlotName, PlatformUserId, Callback]
141 Объявляет — int32 UserIndex = FPlatformMisc::GetUserIndexForPlatformUser(PlatformUserId);
142 Объявляет — const bool bResult = DeleteGame(bAttemptToUseUI, *SlotName, UserIndex);
145 Если (Callback)
147   Вызывает OnAsyncComplete( [SlotName, PlatformUserId, bResult, Callback]() { Callback(SlotName, PlatformUserId, bResult); } )
```

<a id="sym-1349182"></a>

## ISaveGameSystem::DeleteGameAsync::__anon1b0244c60902::__anon1b0244c60a02

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 149 · function

```
ISaveGameSystem::DeleteGameAsync::__anon1b0244c60902::__anon1b0244c60a02()
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [SlotName, PlatformUserId, bResult, Callback]
150 Вызывает Callback(SlotName, PlatformUserId, bResult)
```

<a id="sym-1349183"></a>

## ISaveGameSystem::GetSaveGameNamesAsync

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 158 · function

```
void ISaveGameSystem::GetSaveGameNamesAsync(FPlatformUserId PlatformUserId,FSaveGameAsyncGetNamesCallback Callback)
```

AST · строки 158–182

```
161 Вызывает AsyncTaskPipe.Launch(UE_SOURCE_LOCATION, [this, PlatformUserId, Callback]() { // get the list of savegames TArray<FString> FoundSaves; int32 UserIndex = FPlatformMisc::GetUserIndexForPlatformUser(PlatformUserId); const bool bResult = GetSaveGameNames(FoundSaves, UserIndex); // trigger the callback on the game thread if (Callback) { OnAsyncComplete( [PlatformUserId, bResult, FoundSaves = MoveTemp(FoundSaves), Callback]() { Callback(PlatformUserId, bResult, FoundSaves); } ); } } )
```

<a id="sym-1349184"></a>

## ISaveGameSystem::GetSaveGameNamesAsync::__anon1b0244c60b02

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 163 · function

```
ISaveGameSystem::GetSaveGameNamesAsync::__anon1b0244c60b02()
```

Лямбда AST · строки 163–179

```
162 Захват лямбды — [this, PlatformUserId, Callback]
165 Объявляет — TArray<FString> FoundSaves;
166 Объявляет — int32 UserIndex = FPlatformMisc::GetUserIndexForPlatformUser(PlatformUserId);
167 Объявляет — const bool bResult = GetSaveGameNames(FoundSaves, UserIndex);
170 Если (Callback)
172   Вызывает OnAsyncComplete( [PlatformUserId, bResult, FoundSaves = MoveTemp(FoundSaves), Callback]() { Callback(PlatformUserId, bResult, FoundSaves); } )
```

<a id="sym-1349185"></a>

## ISaveGameSystem::GetSaveGameNamesAsync::__anon1b0244c60b02::__anon1b0244c60c02

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 174 · function

```
ISaveGameSystem::GetSaveGameNamesAsync::__anon1b0244c60b02::__anon1b0244c60c02()
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — [PlatformUserId, bResult, FoundSaves = MoveTemp(FoundSaves), Callback]
175 Вызывает Callback(PlatformUserId, bResult, FoundSaves)
```

<a id="sym-1349186"></a>

## ISaveGameSystem::InitAsync

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 185 · function

```
void ISaveGameSystem::InitAsync(bool bAttemptToUseUI,FPlatformUserId PlatformUserId,FSaveGameAsyncInitCompleteCallback Callback)
```

AST · строки 185–197

```
188 Если (Callback)
190   Вызывает OnAsyncComplete( [PlatformUserId, Callback]() { Callback(PlatformUserId, true); } )
```

<a id="sym-1349187"></a>

## ISaveGameSystem::InitAsync::__anon1b0244c60d02

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 192 · function

```
ISaveGameSystem::InitAsync::__anon1b0244c60d02()
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — [PlatformUserId, Callback]
193 Вызывает Callback(PlatformUserId, true)
```

<a id="sym-1349188"></a>

## ISaveGameSystem::OnAsyncComplete

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 200 · function

```
void ISaveGameSystem::OnAsyncComplete(TFunction<void ()> Callback)
```

AST · строки 200–210

```
203 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [Callback = MoveTemp(Callback)](float) -> bool { Callback(); return false; } ))
```

<a id="sym-1349189"></a>

## ISaveGameSystem::OnAsyncComplete::__anon1b0244c60e02

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 205 · function

```
bool ISaveGameSystem::OnAsyncComplete::__anon1b0244c60e02(float)
```

Лямбда AST · строки 205–208

```
204 Захват лямбды — [Callback = MoveTemp(Callback)]
206 Вызывает Callback()
207 Возвращает false
```

<a id="sym-1349190"></a>

## FBaseAsyncSaveGameSystem::DoesSaveGameExistWithResult

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 219 · function

```
ISaveGameSystem::ESaveExistsResult FBaseAsyncSaveGameSystem::DoesSaveGameExistWithResult(const TCHAR * Name,const int32 UserIndex)
```

AST · строки 219–229

```
221 Объявляет — TSharedPtr<ESaveExistsResult> Result = MakeShared<ESaveExistsResult>(ESaveExistsResult::UnspecifiedError);
223 Объявляет — const FPlatformUserId PlatformUserId = FPlatformMisc::GetPlatformUserForUserIndex(UserIndex);
225 Объявляет — UE::Tasks::FTask Op = InternalDoesSaveGameExistAsync(Name, PlatformUserId, nullptr, Result);
226 Вызывает WaitForAsyncTask(Op)
228 Возвращает *Result
```

<a id="sym-1349191"></a>

## FBaseAsyncSaveGameSystem::SaveGame

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 231 · function

```
bool FBaseAsyncSaveGameSystem::SaveGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex,const TArray<uint8> & Data)
```

AST · строки 231–241

```
233 Объявляет — TSharedPtr<bool> Result = MakeShared<bool>(false);
234 Объявляет — TSharedRef<const TArray<uint8>> DataPtr = MakeShared<const TArray<uint8>>(Data);
236 Объявляет — const FPlatformUserId PlatformUserId = FPlatformMisc::GetPlatformUserForUserIndex(UserIndex);
237 Объявляет — UE::Tasks::FTask Op = InternalSaveGameAsync(bAttemptToUseUI, Name, PlatformUserId, DataPtr, nullptr, Result);
238 Вызывает WaitForAsyncTask(Op)
240 Возвращает *Result
```

<a id="sym-1349192"></a>

## FBaseAsyncSaveGameSystem::LoadGame

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 243 · function

```
bool FBaseAsyncSaveGameSystem::LoadGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex,TArray<uint8> & Data)
```

AST · строки 243–254

```
245 Объявляет — TSharedPtr<bool> Result = MakeShared<bool>(false);
246 Объявляет — TSharedRef<TArray<uint8>> DataPtr = MakeShared<TArray<uint8>>(Data);
248 Объявляет — const FPlatformUserId PlatformUserId = FPlatformMisc::GetPlatformUserForUserIndex(UserIndex);
249 Объявляет — UE::Tasks::FTask Op = InternalLoadGameAsync(bAttemptToUseUI, Name, PlatformUserId, DataPtr, nullptr, Result);
250 Вызывает WaitForAsyncTask(Op)
252 Записывает в Data значение MoveTemp(*DataPtr)
253 Возвращает *Result
```

<a id="sym-1349193"></a>

## FBaseAsyncSaveGameSystem::DeleteGame

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 256 · function

```
bool FBaseAsyncSaveGameSystem::DeleteGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex)
```

AST · строки 256–265

```
258 Объявляет — TSharedPtr<bool> Result = MakeShared<bool>(false);
260 Объявляет — const FPlatformUserId PlatformUserId = FPlatformMisc::GetPlatformUserForUserIndex(UserIndex);
261 Объявляет — UE::Tasks::FTask Op = InternalDeleteGameAsync(bAttemptToUseUI, Name, PlatformUserId, nullptr, Result);
262 Вызывает WaitForAsyncTask(Op)
264 Возвращает *Result
```

<a id="sym-1349194"></a>

## FBaseAsyncSaveGameSystem::GetSaveGameNames

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 267 · function

```
bool FBaseAsyncSaveGameSystem::GetSaveGameNames(TArray<FString> & FoundSaves,const int32 UserIndex)
```

AST · строки 267–278

```
269 Объявляет — TSharedPtr<bool> Result = MakeShared<bool>(false);
270 Объявляет — TSharedRef<TArray<FString>> FoundSavesPtr = MakeShared<TArray<FString>>();
272 Объявляет — const FPlatformUserId PlatformUserId = FPlatformMisc::GetPlatformUserForUserIndex(UserIndex);
273 Объявляет — UE::Tasks::FTask Op = InternalGetSaveGameNamesAsync(PlatformUserId, FoundSavesPtr, nullptr, Result);
274 Вызывает WaitForAsyncTask(Op)
276 Записывает в FoundSaves значение MoveTemp(*FoundSavesPtr)
277 Возвращает *Result
```

<a id="sym-1349195"></a>

## FBaseAsyncSaveGameSystem::DoesSaveGameExistAsync

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 282 · function

```
void FBaseAsyncSaveGameSystem::DoesSaveGameExistAsync(const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncExistsCallback Callback)
```

Передаёт управление InternalDoesSaveGameExistAsync с аргументами Name, PlatformUserId, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает InternalDoesSaveGameExistAsync(Name, PlatformUserId, Callback)
```

<a id="sym-1349196"></a>

## FBaseAsyncSaveGameSystem::SaveGameAsync

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 287 · function

```
void FBaseAsyncSaveGameSystem::SaveGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,TSharedRef<const TArray<uint8>> Data,FSaveGameAsyncOpCompleteCallback Callback)
```

Передаёт управление InternalSaveGameAsync с аргументами bAttemptToUseUI, Name, PlatformUserId, Data, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 287–290

```
289 Вызывает InternalSaveGameAsync(bAttemptToUseUI, Name, PlatformUserId, Data, Callback)
```

<a id="sym-1349197"></a>

## FBaseAsyncSaveGameSystem::LoadGameAsync

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 292 · function

```
void FBaseAsyncSaveGameSystem::LoadGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncLoadCompleteCallback Callback)
```

AST · строки 292–296

```
294 Объявляет — TSharedRef<TArray<uint8>> Data = MakeShared<TArray<uint8>>();
295 Вызывает InternalLoadGameAsync(bAttemptToUseUI, Name, PlatformUserId, Data, Callback)
```

<a id="sym-1349198"></a>

## FBaseAsyncSaveGameSystem::LoadGameIfExistsAsync

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 298 · function

```
void FBaseAsyncSaveGameSystem::LoadGameIfExistsAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncLoadCompleteCallback Callback)
```

Передаёт управление LoadGameAsync с аргументами bAttemptToUseUI, Name, PlatformUserId, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 298–303

```
302 Вызывает LoadGameAsync(bAttemptToUseUI, Name, PlatformUserId, Callback)
```

<a id="sym-1349199"></a>

## FBaseAsyncSaveGameSystem::DeleteGameAsync

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 305 · function

```
void FBaseAsyncSaveGameSystem::DeleteGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncOpCompleteCallback Callback)
```

Передаёт управление InternalDeleteGameAsync с аргументами bAttemptToUseUI, Name, PlatformUserId, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает InternalDeleteGameAsync(bAttemptToUseUI, Name, PlatformUserId, Callback)
```

<a id="sym-1349200"></a>

## FBaseAsyncSaveGameSystem::GetSaveGameNamesAsync

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 310 · function

```
void FBaseAsyncSaveGameSystem::GetSaveGameNamesAsync(FPlatformUserId PlatformUserId,FSaveGameAsyncGetNamesCallback Callback)
```

AST · строки 310–314

```
312 Объявляет — TSharedRef<TArray<FString>> FoundSavesPtr = MakeShared<TArray<FString>>();
313 Вызывает InternalGetSaveGameNamesAsync(PlatformUserId, FoundSavesPtr, Callback)
```

<a id="sym-1349201"></a>

## FBaseAsyncSaveGameSystem::WaitForAsyncTask

Source/Runtime/Engine/Private/SaveGameSystem.cpp, строка 319 · function

```
void FBaseAsyncSaveGameSystem::WaitForAsyncTask(UE::Tasks::FTask AsyncSaveTask)
```

AST · строки 319–338

```
322 Если (IsInGameThread())
325   Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
326   Объявляет — FDisableHitchDetectorScope SuspendGameThreadHitch;
328   Цикл с условием — while (!AsyncSaveTask.IsCompleted())
330     Вызывает FPlatformMisc::PumpMessagesOutsideMainLoop()
333 Иначе
336   Вызывает AsyncSaveTask.Wait()
```

<a id="sym-1349202"></a>

## Scalability::GScalabilityBackupQualityLevels

Source/Runtime/Engine/Private/Scalability.cpp, строка 199 · prototype

```
FQualityLevels Scalability::GScalabilityBackupQualityLevels(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1349203"></a>

## Scalability::GScalabilityQualityLevelsOverride

Source/Runtime/Engine/Private/Scalability.cpp, строка 200 · prototype

```
FQualityLevels Scalability::GScalabilityQualityLevelsOverride(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1349204"></a>

## Scalability::ComputeOptionFromPerfIndex

Source/Runtime/Engine/Private/Scalability.cpp, строка 205 · function

```
int32 Scalability::ComputeOptionFromPerfIndex(const FString & GroupName,float CPUPerfIndex,float GPUPerfIndex)
```

AST · строки 205–265

```
208 Объявляет — float PerfIndex = FMath::Min(CPUPerfIndex, GPUPerfIndex);
210 Объявляет — TArray<float, TInlineAllocator<4>> Thresholds;
211 Вызывает Thresholds.Add(20.0f)
212 Вызывает Thresholds.Add(50.0f)
213 Вызывает Thresholds.Add(70.0f)
215 Если (GConfig)
217   Объявляет — const FString ArrayKey = FString("PerfIndexThresholds_") + GroupName;
218   Объявляет — TArray<FString> PerfIndexThresholds;
219   Вызывает GConfig->GetSingleLineArray(TEXT("ScalabilitySettings"), *ArrayKey, PerfIndexThresholds, GScalabilityIni)
222   Если (PerfIndexThresholds.Num() > 1)
224     Объявляет — const FString TypeString = PerfIndexThresholds[0];
225     Объявляет — bool bTypeValid = false;
226     Если (TypeString == TEXT("CPU"))
228       Записывает в PerfIndex значение CPUPerfIndex
229       Записывает в bTypeValid значение true
231     Иначе
231       Если (TypeString == TEXT("GPU"))
233         Записывает в PerfIndex значение GPUPerfIndex
234         Записывает в bTypeValid значение true
236       Иначе
236         Если (TypeString == TEXT("Min"))
238           Записывает в PerfIndex значение FMath::Min(CPUPerfIndex, GPUPerfIndex)
239           Записывает в bTypeValid значение true
242     Если (bTypeValid)
244       Вызывает Thresholds.Reset()
245       Цикл — for (int32 ParseIndex = 1; ParseIndex < PerfIndexThresholds.Num(); ++ParseIndex)
247         Объявляет — const float Threshold = FCString::Atof(*PerfIndexThresholds[ParseIndex]);
248         Вызывает Thresholds.Add(Threshold)
255 Объявляет — int32 ResultIndex = 0;
256 Перебор — for (float Threshold : Thresholds)
258   Если (PerfIndex < Threshold)
260     Выходит из ближайшего цикла или switch — break;
262   Операция — ++ResultIndex
264 Возвращает ResultIndex
```

<a id="sym-1349205"></a>

## Scalability::SplitSectionName

Source/Runtime/Engine/Private/Scalability.cpp, строка 268 · function

```
bool Scalability::SplitSectionName(const FString & InSectionName,FString & OutSectionGroupName,int32 & OutQualityLevel)
```

AST · строки 268–281

```
270 Объявляет — bool bSuccess = false;
271 Объявляет — FString Left, Right;
273 Если (InSectionName.Split(TEXT("@"), &Left, &Right))
275   Записывает в OutSectionGroupName значение Left
276   Записывает в OutQualityLevel значение FCString::Atoi(*Right)
277   Записывает в bSuccess значение true
280 Возвращает bSuccess
```

<a id="sym-1349206"></a>

## Scalability::InferCurrentQualityLevel

Source/Runtime/Engine/Private/Scalability.cpp, строка 284 · function

```
void Scalability::InferCurrentQualityLevel(const FString & InGroupName,int32 & OutQualityLevel,TArray<FString> * OutCVars)
```

AST · строки 284–337

```
286 Объявляет — TArray<FString> SectionNames;
287 Вызывает GConfig->GetSectionNames(GScalabilityIni, SectionNames)
288 Записывает в OutQualityLevel значение -1
290 Цикл — for (int32 SectionNameIndex = 0; SectionNameIndex < SectionNames.Num(); ++SectionNameIndex)
292   Объявляет — FString GroupName;
293   Объявляет — int32 GroupQualityLevel;
295   Если (SplitSectionName(SectionNames[SectionNameIndex], GroupName, GroupQualityLevel))
297     Если (GroupName == FString(InGroupName))
299       Объявляет — TArray<FString> CVarData;
300       Вызывает GConfig->GetSection(*SectionNames[SectionNameIndex], CVarData, GScalabilityIni)
302       Объявляет — bool bAllMatch = true;
305       Цикл — for (int32 DataIndex = 0; DataIndex < CVarData.Num(); ++DataIndex)
307         Объявляет — const FString& CVarString = CVarData[DataIndex];
308         Объявляет — FString CVarName, CVarValue;
309         Если (CVarString.Split(TEXT("="), &CVarName, &CVarValue))
311           Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*CVarName);
312           Если (CVar)
314             Объявляет — float CurrentValue = CVar->GetFloat();
315             Объявляет — float ValueToCheck = FCString::Atof(*CVarValue);
317             Если (ValueToCheck != CurrentValue)
319               Записывает в bAllMatch значение false
320               Выходит из ближайшего цикла или switch — break;
326       Если (bAllMatch)
328         Записывает в OutQualityLevel значение FMath::Max(OutQualityLevel, GroupQualityLevel)
329         Если (OutCVars)
331           Записывает в *OutCVars значение CVarData
```

<a id="sym-1349207"></a>

## Scalability::GetScalabilitySectionString

Source/Runtime/Engine/Private/Scalability.cpp, строка 340 · function

```
FString Scalability::GetScalabilitySectionString(const TCHAR * InGroupName,int32 InQualityLevel,int32 InNumLevels)
```

AST · строки 340–357

```
342 Вызывает check(InNumLevels > 0)
343 Объявляет — const int32 MaxLevel = InNumLevels - 1;
344 Записывает в InQualityLevel значение FMath::Clamp(InQualityLevel, 0, MaxLevel)
345 Объявляет — FString Result;
347 Если (InQualityLevel == MaxLevel)
349   Записывает в Result значение FString::Printf(TEXT("%s@Cine"), InGroupName)
351 Иначе
353   Записывает в Result значение FString::Printf(TEXT("%s@%d"), InGroupName, InQualityLevel)
356 Возвращает Result
```

<a id="sym-1349208"></a>

## Scalability::UndoPlatformScalability

Source/Runtime/Engine/Private/Scalability.cpp, строка 370 · function

```
void Scalability::UndoPlatformScalability()
```

AST · строки 370–378

```
373 Цикл — for (auto It = PlatformScalabilityCVarBackup.CreateIterator(); It; ++It)
375   Вызывает It.Key()->Set(*It.Value(), ECVF_SetByScalability)
377 Вызывает PlatformScalabilityCVarBackup.Empty()
```

<a id="sym-1349209"></a>

## Scalability::ApplyScalabilityGroupFromPlatformIni

Source/Runtime/Engine/Private/Scalability.cpp, строка 380 · function

```
void Scalability::ApplyScalabilityGroupFromPlatformIni(const TCHAR * InSectionName,const TCHAR * InIniFilename)
```

AST · строки 380–402

```
382 Вызывает UE_LOGF(LogConfig, Log, "Applying CVar settings from Section [%ls] File [%ls]", InSectionName, InIniFilename)
384 Объявляет — TFunction<void(IConsoleVariable*, const FString&, const FString&)> Func = [&](IConsoleVariable* CVar, const FString& KeyString, const FString& ValueString) { // Check the allow/deny lists if (!PlatformScalabilityCVarDenyList.Contains(CVar) && (PlatformScalabilityCVarAllowList.Num() == 0 || PlatformScalabilityCVarAllowList.Contains(CVar))) { // Backup cvar we're going to overwrite with the platform specific if (!PlatformScalabilityCVarBackup.Contains(CVar)) { PlatformScalabilityCVarBackup.Add(CVar, CVar->GetString()); } // Apply the platform override UE_LOGF(LogConfig, Verbose, "Setting scalability CVar [[%ls:%ls]]", *KeyString, *ValueString); CVar->Set(*ValueString, ECVF_SetByScalability); } };
401 Вызывает UE::ConfigUtilities::ForEachCVarInSectionFromIni(InSectionName, InIniFilename, Func)
```

<a id="sym-1349210"></a>

## Scalability::ApplyScalabilityGroupFromPlatformIni::__anonfd2766e90102

Source/Runtime/Engine/Private/Scalability.cpp, строка 385 · function

```
Scalability::ApplyScalabilityGroupFromPlatformIni::__anonfd2766e90102(IConsoleVariable* CVar, const FString& KeyString, const FString& ValueString)
```

Лямбда AST · строки 385–399

```
384 Захват лямбды — [&]
387 Если (!PlatformScalabilityCVarDenyList.Contains(CVar) && (PlatformScalabilityCVarAllowList.Num() == 0 || PlatformScalabilityCVarAllowList.Contains(CVar)))
390   Если (!PlatformScalabilityCVarBackup.Contains(CVar))
392     Вызывает PlatformScalabilityCVarBackup.Add(CVar, CVar->GetString())
396   Вызывает UE_LOGF(LogConfig, Verbose, "Setting scalability CVar [[%ls:%ls]]", *KeyString, *ValueString)
397   Вызывает CVar->Set(*ValueString, ECVF_SetByScalability)
```

<a id="sym-1349211"></a>

## Scalability::ChangeScalabilityPreviewPlatform

Source/Runtime/Engine/Private/Scalability.cpp, строка 404 · function

```
void Scalability::ChangeScalabilityPreviewPlatform(FName NewPlatformScalabilityName,const EShaderPlatform & ShaderPlatform)
```

AST · строки 404–409

```
406 Записывает в PlatformScalabilityName значение NewPlatformScalabilityName
407 Записывает в bScalabilityShaderPlatformHasBeenChanged значение ScalabilityShaderPlatform != ShaderPlatform
408 Записывает в ScalabilityShaderPlatform значение ShaderPlatform
```

<a id="sym-1349212"></a>

## Scalability::SetGroupQualityLevel

Source/Runtime/Engine/Private/Scalability.cpp, строка 412 · function

```
void Scalability::SetGroupQualityLevel(const TCHAR * InGroupName,int32 InQualityLevel,int32 InNumLevels)
```

AST с фрагментами · строки 412–448

```
415 Объявляет — FString Section = GetScalabilitySectionString(InGroupName, InQualityLevel, InNumLevels);
417 Ветка препроцессора — #if WITH_EDITOR
418   Если (PlatformScalabilityName != NAME_None)
420     Если (FConfigCacheIni* PlatformIni = FConfigCacheIni::ForPlatform(PlatformScalabilityName))
422       Объявляет — TArray<FString> CVarData;
423       Вызывает PlatformIni->GetSection(*Section, CVarData, GScalabilityIni)
426       Цикл — for (int32 DataIndex = 0; DataIndex < CVarData.Num(); ++DataIndex)
428         Объявляет — const FString& CVarString = CVarData[DataIndex];
429         Объявляет — FString CVarName, CVarValue;
430         Если (CVarString.Split(TEXT("="), &CVarName, &CVarValue))
432           Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*CVarName))
434             Объявляет — EConsoleVariableFlags MaxPriority = ECVF_SetByPreview;
435             Объявляет — EConsoleVariableFlags MinPriority = ECVF_SetByScalability;
436             Вызывает CVar->ReplaceCurrentPriorityAndTag(*CVarValue, MaxPriority, MinPriority)
443   Фрагмент с неоднозначным синтаксисом — else
446 Вызывает UE::ConfigUtilities::ApplyCVarSettingsFromIni(*Section, *GScalabilityIni, ECVF_SetByScalability)
```

<a id="sym-1349213"></a>

## Scalability::ApplyCachedQualityLevels

Source/Runtime/Engine/Private/Scalability.cpp, строка 451 · function

```
void Scalability::ApplyCachedQualityLevels()
```

AST · строки 451–469

```
454 Если (ScalabilityShaderPlatform != EShaderPlatform::SP_NumPlatforms && UDeviceProfileManager::DeviceProfileManagerSingleton)
456   Объявляет — const UDeviceProfile* PreviewDeviceProfile = UDeviceProfileManager::DeviceProfileManagerSingleton->GetPreviewDeviceProfile();
457   Если (PreviewDeviceProfile)
459     Объявляет — TTuple<EShaderPlatform, FName> PreviewShaderPlatformKey = MakeTuple(ScalabilityShaderPlatform, PreviewDeviceProfile->GetFName());
461     Записывает в DefaultPreviewShaderPlatformToCachedQualityLevels.FindOrAdd(PreviewShaderPlatformKey) значение Scalability::GetQualityLevels()
462     Если (Scalability::FQualityLevels* CachedQualityLevel = PreviewShaderPlatformToCachedQualityLevels.Find(PreviewShaderPlatformKey))
464       Вызывает Scalability::SetQualityLevels(*CachedQualityLevel)
465       Вызывает Scalability::SaveState(GEditorSettingsIni)
```

<a id="sym-1349214"></a>

## Scalability::GetDefaultQualityLevels

Source/Runtime/Engine/Private/Scalability.cpp, строка 471 · function

```
FQualityLevels Scalability::GetDefaultQualityLevels()
```

AST · строки 471–489

```
474 Если (ScalabilityShaderPlatform != EShaderPlatform::SP_NumPlatforms && UDeviceProfileManager::DeviceProfileManagerSingleton)
476   Объявляет — const UDeviceProfile* PreviewDeviceProfile = UDeviceProfileManager::DeviceProfileManagerSingleton->GetPreviewDeviceProfile();
477   Если (PreviewDeviceProfile)
479     Если (Scalability::FQualityLevels* DefaultQualityLevels = DefaultPreviewShaderPlatformToCachedQualityLevels.Find(MakeTuple(ScalabilityShaderPlatform, PreviewDeviceProfile->GetFName())))
481       Возвращает *DefaultQualityLevels
486 Объявляет — FQualityLevels QualityLevels;
487 Вызывает QualityLevels.SetFromSingleQualityLevelRelativeToMax(1)
488 Возвращает QualityLevels
```

<a id="sym-1349215"></a>

## Scalability::ResetQualityLevelsToDefault

Source/Runtime/Engine/Private/Scalability.cpp, строка 491 · function

```
void Scalability::ResetQualityLevelsToDefault()
```

AST · строки 491–494

```
493 Вызывает SetQualityLevels(GetDefaultQualityLevels())
```

<a id="sym-1349216"></a>

## Scalability::GetResolutionScreenPercentage

Source/Runtime/Engine/Private/Scalability.cpp, строка 497 · function

```
float Scalability::GetResolutionScreenPercentage()
```

AST · строки 497–501

```
499 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ScreenPercentage"));
500 Возвращает FMath::Clamp(CVar->GetFloat(), MinResolutionScale, MaxResolutionScale)
```

<a id="sym-1349217"></a>

## Scalability::GetScalabilityNameFromQualityLevel

Source/Runtime/Engine/Private/Scalability.cpp, строка 503 · function

```
FText Scalability::GetScalabilityNameFromQualityLevel(int32 QualityLevel)
```

AST · строки 503–530

```
505 Операция — #define LOCTEXT_NAMESPACE "EngineScalabiltySettings"
506 Объявляет — static const FText NamesLow(LOCTEXT("QualityLowLabel", "Low"));
507 Объявляет — static const FText NamesMedium(LOCTEXT("QualityMediumLabel", "Medium"));
508 Объявляет — static const FText NamesHigh(LOCTEXT("QualityHighLabel", "High"));
509 Объявляет — static const FText NamesEpic(LOCTEXT("QualityEpicLabel", "Epic"));
510 Объявляет — static const FText NamesCine(LOCTEXT("QualityCineLabel", "Cinematic"));
512 Выбор ветви — switch (QualityLevel)
514   Ветка 0
515     Возвращает NamesLow
516   Ветка 1
517     Возвращает NamesMedium
518   Ветка 2
519     Возвращает NamesHigh
520   Ветка 3
521     Возвращает NamesEpic
522   Ветка 4
523     Возвращает NamesCine
524   Ветка default
525     Вызывает ensureMsgf(false, TEXT("Scalability Level %d needs a display name"), QualityLevel)
526     Возвращает FText::GetEmpty()
529 Операция — #undef LOCTEXT_NAMESPACE
```

<a id="sym-1349218"></a>

## Scalability::SetResolutionQualityLevel

Source/Runtime/Engine/Private/Scalability.cpp, строка 532 · function

```
void Scalability::SetResolutionQualityLevel(float InResolutionQualityLevel)
```

AST · строки 532–552

```
534 Если (InResolutionQualityLevel == 0.0)
537   Завершает вызов без значения
539 Иначе
541   Записывает в InResolutionQualityLevel значение FMath::Clamp(InResolutionQualityLevel, Scalability::MinResolutionScale, Scalability::MaxResolutionScale)
546 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ScreenPercentage"));
549 Вызывает check(CVar)
551 Вызывает CVar->Set(InResolutionQualityLevel, ECVF_SetByScalability)
```

<a id="sym-1349219"></a>

## Scalability::OnChangeResolutionQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 554 · function

```
void Scalability::OnChangeResolutionQuality(IConsoleVariable * Var)
```

AST · строки 554–557

```
556 Вызывает SetResolutionQualityLevel(Var->GetFloat())
```

<a id="sym-1349220"></a>

## Scalability::OnChangeViewDistanceQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 559 · function

```
void Scalability::OnChangeViewDistanceQuality(IConsoleVariable * Var)
```

AST · строки 559–562

```
561 Вызывает SetGroupQualityLevel(TEXT("ViewDistanceQuality"), Var->GetInt(), CVarViewDistanceQuality_NumLevels->GetInt())
```

<a id="sym-1349221"></a>

## Scalability::OnChangeAntiAliasingQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 564 · function

```
void Scalability::OnChangeAntiAliasingQuality(IConsoleVariable * Var)
```

AST · строки 564–567

```
566 Вызывает SetGroupQualityLevel(TEXT("AntiAliasingQuality"), Var->GetInt(), CVarAntiAliasingQuality_NumLevels->GetInt())
```

<a id="sym-1349222"></a>

## Scalability::OnChangeShadowQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 569 · function

```
void Scalability::OnChangeShadowQuality(IConsoleVariable * Var)
```

AST · строки 569–572

```
571 Вызывает SetGroupQualityLevel(TEXT("ShadowQuality"), Var->GetInt(), CVarShadowQuality_NumLevels->GetInt())
```

<a id="sym-1349223"></a>

## Scalability::OnChangeGlobalIlluminationQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 574 · function

```
void Scalability::OnChangeGlobalIlluminationQuality(IConsoleVariable * Var)
```

AST · строки 574–577

```
576 Вызывает SetGroupQualityLevel(TEXT("GlobalIlluminationQuality"), Var->GetInt(), CVarGlobalIlluminationQuality_NumLevels->GetInt())
```

<a id="sym-1349224"></a>

## Scalability::OnChangeReflectionQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 579 · function

```
void Scalability::OnChangeReflectionQuality(IConsoleVariable * Var)
```

AST · строки 579–582

```
581 Вызывает SetGroupQualityLevel(TEXT("ReflectionQuality"), Var->GetInt(), CVarReflectionQuality_NumLevels->GetInt())
```

<a id="sym-1349225"></a>

## Scalability::OnChangePostProcessQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 584 · function

```
void Scalability::OnChangePostProcessQuality(IConsoleVariable * Var)
```

AST · строки 584–587

```
586 Вызывает SetGroupQualityLevel(TEXT("PostProcessQuality"), Var->GetInt(), CVarPostProcessQuality_NumLevels->GetInt())
```

<a id="sym-1349226"></a>

## Scalability::OnChangeTextureQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 589 · function

```
void Scalability::OnChangeTextureQuality(IConsoleVariable * Var)
```

AST · строки 589–592

```
591 Вызывает SetGroupQualityLevel(TEXT("TextureQuality"), Var->GetInt(), CVarTextureQuality_NumLevels->GetInt())
```

<a id="sym-1349227"></a>

## Scalability::OnChangeEffectsQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 594 · function

```
void Scalability::OnChangeEffectsQuality(IConsoleVariable * Var)
```

AST · строки 594–597

```
596 Вызывает SetGroupQualityLevel(TEXT("EffectsQuality"), Var->GetInt(), CVarEffectsQuality_NumLevels->GetInt())
```

<a id="sym-1349228"></a>

## Scalability::OnChangeFoliageQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 599 · function

```
void Scalability::OnChangeFoliageQuality(IConsoleVariable * Var)
```

AST · строки 599–602

```
601 Вызывает SetGroupQualityLevel(TEXT("FoliageQuality"), Var->GetInt(), CVarFoliageQuality_NumLevels->GetInt())
```

<a id="sym-1349229"></a>

## Scalability::OnChangeShadingQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 604 · function

```
void Scalability::OnChangeShadingQuality(IConsoleVariable * Var)
```

AST · строки 604–607

```
606 Вызывает SetGroupQualityLevel(TEXT("ShadingQuality"), Var->GetInt(), CVarShadingQuality_NumLevels->GetInt())
```

<a id="sym-1349230"></a>

## Scalability::OnChangeLandscapeQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 609 · function

```
void Scalability::OnChangeLandscapeQuality(IConsoleVariable * Var)
```

AST · строки 609–612

```
611 Вызывает SetGroupQualityLevel(TEXT("LandscapeQuality"), Var->GetInt(), CVarLandscapeQuality_NumLevels->GetInt())
```

<a id="sym-1349231"></a>

## Scalability::InitScalabilitySystem

Source/Runtime/Engine/Private/Scalability.cpp, строка 614 · function

```
void Scalability::InitScalabilitySystem()
```

AST · строки 614–645

```
617 Если (bIsInitialized)
619   Завершает вызов без значения
622 Вызывает CVarResolutionQuality.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnChangeResolutionQuality))
623 Вызывает CVarViewDistanceQuality.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnChangeViewDistanceQuality))
624 Вызывает CVarAntiAliasingQuality.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnChangeAntiAliasingQuality))
625 Вызывает CVarShadowQuality.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnChangeShadowQuality))
626 Вызывает CVarGlobalIlluminationQuality.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnChangeGlobalIlluminationQuality))
627 Вызывает CVarReflectionQuality.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnChangeReflectionQuality))
628 Вызывает CVarPostProcessQuality.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnChangePostProcessQuality))
629 Вызывает CVarTextureQuality.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnChangeTextureQuality))
630 Вызывает CVarEffectsQuality.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnChangeEffectsQuality))
631 Вызывает CVarFoliageQuality.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnChangeFoliageQuality))
632 Вызывает CVarShadingQuality.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnChangeShadingQuality))
633 Вызывает CVarLandscapeQuality.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnChangeLandscapeQuality))
635 Ветка препроцессора — #if WITH_EDITOR
636   Записывает в ScalabilityShaderPlatform значение GMaxRHIShaderPlatform
637   Записывает в bScalabilityShaderPlatformHasBeenChanged значение false
640 Вызывает SetQualityLevels(FQualityLevels())
641 Записывает в GScalabilityBackupQualityLevels значение FQualityLevels()
642 Записывает в GScalabilityQualityLevelsOverride значение FQualityLevels()
643 Записывает в GScalabilityUsingTemporaryQualityLevels значение false
644 Записывает в bIsInitialized значение true
```

<a id="sym-1349232"></a>

## Scalability::GetRenderScaleLevelFromQualityLevel

Source/Runtime/Engine/Private/Scalability.cpp, строка 648 · function

```
float Scalability::GetRenderScaleLevelFromQualityLevel(int32 InQualityLevel,EQualityLevelBehavior Behavior=EQualityLevelBehavior::EAbsolute)
```

AST · строки 648–671

```
650 Объявляет — TArray<FString> ResolutionValueStrings;
651 Вызывает GConfig->GetSingleLineArray(TEXT("ScalabilitySettings"), TEXT("PerfIndexValues_ResolutionQuality"), ResolutionValueStrings, GScalabilityIni)
653 Если (ResolutionValueStrings.Num() == 0)
655   Вызывает UE_LOGF(LogConsoleResponse, Display, "Failed to find resolution value strings in scalability ini. Falling back to default.")
656   Возвращает 100.0f
660 Записывает в InQualityLevel значение FMath::Max(0, InQualityLevel)
661 Если (Behavior == EQualityLevelBehavior::ERelativeToMax)
663   Записывает в InQualityLevel значение FMath::Max(ResolutionValueStrings.Num() - 1 - InQualityLevel, 0)
665 Иначе
667   Записывает в InQualityLevel значение FMath::Clamp(InQualityLevel, 0, ResolutionValueStrings.Num() - 1)
670 Возвращает FCString::Atof(*ResolutionValueStrings[InQualityLevel])
```

<a id="sym-1349233"></a>

## Scalability::GetResolutionPresets

Source/Runtime/Engine/Private/Scalability.cpp, строка 673 · function

```
TArray<FResolutionPreset> Scalability::GetResolutionPresets()
```

AST · строки 673–706

```
675 Объявляет — TArray<FResolutionPreset> Presets;
676 Объявляет — TArray<FString> AllPresetStrings;
677 Вызывает GConfig->GetArray(TEXT("ResolutionQuality"), TEXT("ResolutionPresets"), /* out */ AllPresetStrings, GScalabilityIni)
678 Перебор — for (FString PresetString : AllPresetStrings)
681   Вызывает PresetString.TrimStartAndEndInline()
682   Вызывает PresetString.ReplaceInline(TEXT("("), TEXT(""))
683   Вызывает PresetString.ReplaceInline(TEXT(")"), TEXT(""))
686   Объявляет — FResolutionPreset Preset;
687   Объявляет — bool bSuccess = true;
689   Обновляет bSuccess операцией &= с FParse::Value(*PresetString, TEXT("Name="), /* out */ Preset.Name)
690   Вызывает ensure(bSuccess)
691   Обновляет bSuccess операцией &= с FParse::Value(*PresetString, TEXT("ResolutionQuality="), /* out */ Preset.ResolutionQuality)
692   Вызывает ensure(bSuccess)
694   Если (bSuccess)
696     Записывает в Preset.Id значение Presets.Num()
697     Вызывает Presets.Add(Preset)
699   Иначе
701     Вызывает ensure(false)
705 Возвращает Presets
```

<a id="sym-1349234"></a>

## Scalability::GetResolutionQualityFromGPUPerfIndex

Source/Runtime/Engine/Private/Scalability.cpp, строка 708 · function

```
float Scalability::GetResolutionQualityFromGPUPerfIndex(float GPUPerfIndex)
```

AST · строки 708–711

```
710 Возвращает GetRenderScaleLevelFromQualityLevel(ComputeOptionFromPerfIndex(TEXT("ResolutionQuality"), 0, GPUPerfIndex))
```

<a id="sym-1349235"></a>

## Scalability::ComputeQualityLevelsFromPerfIndex

Source/Runtime/Engine/Private/Scalability.cpp, строка 713 · function

```
FQualityLevels Scalability::ComputeQualityLevelsFromPerfIndex(float CPUPerfIndex,float GPUPerfIndex)
```

AST · строки 713–731

```
715 Объявляет — FQualityLevels Results;
716 Записывает в Results.ResolutionQuality значение GetResolutionQualityFromGPUPerfIndex(GPUPerfIndex)
717 Записывает в Results.ViewDistanceQuality значение ComputeOptionFromPerfIndex(TEXT("ViewDistanceQuality"), CPUPerfIndex, GPUPerfIndex)
718 Записывает в Results.AntiAliasingQuality значение ComputeOptionFromPerfIndex(TEXT("AntiAliasingQuality"), CPUPerfIndex, GPUPerfIndex)
719 Записывает в Results.ShadowQuality значение ComputeOptionFromPerfIndex(TEXT("ShadowQuality"), CPUPerfIndex, GPUPerfIndex)
720 Записывает в Results.GlobalIlluminationQuality значение ComputeOptionFromPerfIndex(TEXT("GlobalIlluminationQuality"), CPUPerfIndex, GPUPerfIndex)
721 Записывает в Results.ReflectionQuality значение ComputeOptionFromPerfIndex(TEXT("ReflectionQuality"), CPUPerfIndex, GPUPerfIndex)
722 Записывает в Results.PostProcessQuality значение ComputeOptionFromPerfIndex(TEXT("PostProcessQuality"), CPUPerfIndex, GPUPerfIndex)
723 Записывает в Results.TextureQuality значение ComputeOptionFromPerfIndex(TEXT("TextureQuality"), CPUPerfIndex, GPUPerfIndex)
724 Записывает в Results.EffectsQuality значение ComputeOptionFromPerfIndex(TEXT("EffectsQuality"), CPUPerfIndex, GPUPerfIndex)
725 Записывает в Results.FoliageQuality значение ComputeOptionFromPerfIndex(TEXT("FoliageQuality"), CPUPerfIndex, GPUPerfIndex)
726 Записывает в Results.ShadingQuality значение ComputeOptionFromPerfIndex(TEXT("ShadingQuality"), CPUPerfIndex, GPUPerfIndex)
727 Записывает в Results.LandscapeQuality значение ComputeOptionFromPerfIndex( TEXT("LandscapeQuality"), CPUPerfIndex, GPUPerfIndex)
728 Записывает в Results.CPUBenchmarkResults значение CPUPerfIndex
729 Записывает в Results.GPUBenchmarkResults значение GPUPerfIndex
730 Возвращает Results
```

<a id="sym-1349236"></a>

## Scalability::BenchmarkQualityLevels

Source/Runtime/Engine/Private/Scalability.cpp, строка 733 · function

```
FQualityLevels Scalability::BenchmarkQualityLevels(uint32 WorkScale,float CPUMultiplier,float GPUMultiplier)
```

AST · строки 733–765

```
735 Вызывает ensure((CPUMultiplier > 0.0f) && (GPUMultiplier > 0.0f))
739 Объявляет — TArray<float> CPUBenchmarkSteps;
740 Объявляет — TArray<float> GPUBenchmarkSteps;
742 Объявляет — FSynthBenchmarkResults SynthBenchmark;
743 Вызывает ISynthBenchmark::Get().Run(SynthBenchmark, true, WorkScale)
745 Объявляет — float CPUPerfIndex = SynthBenchmark.ComputeCPUPerfIndex(/*out*/ &CPUBenchmarkSteps) * CPUMultiplier;
746 Объявляет — float GPUPerfIndex = SynthBenchmark.ComputeGPUPerfIndex(/*out*/ &GPUBenchmarkSteps) * GPUMultiplier;
748 Ветка препроцессора — #if !UE_BUILD_SHIPPING
749   Если (CVarTestCPUPerfIndexOverride.GetValueOnAnyThread() > 0.0f)
751     Записывает в CPUPerfIndex значение CVarTestCPUPerfIndexOverride.GetValueOnAnyThread()
753   Если (CVarTestGPUPerfIndexOverride.GetValueOnAnyThread() > 0.0f)
755     Записывает в GPUPerfIndex значение CVarTestGPUPerfIndexOverride.GetValueOnAnyThread()
760 Объявляет — FQualityLevels Results = ComputeQualityLevelsFromPerfIndex(CPUPerfIndex, GPUPerfIndex);
761 Записывает в Results.CPUBenchmarkSteps значение MoveTemp(CPUBenchmarkSteps)
762 Записывает в Results.GPUBenchmarkSteps значение MoveTemp(GPUBenchmarkSteps)
764 Возвращает Results
```

<a id="sym-1349237"></a>

## Scalability::PrintGroupInfo

Source/Runtime/Engine/Private/Scalability.cpp, строка 767 · function

```
void Scalability::PrintGroupInfo(const TCHAR * InGroupName,bool bInInfoMode)
```

AST · строки 767–787

```
769 Объявляет — int32 QualityLevel = -1;
770 Объявляет — TArray<FString> CVars;
771 Вызывает InferCurrentQualityLevel(InGroupName, QualityLevel, &CVars)
773 Объявляет — FString GroupQualityLevelDisplayName = QualityLevel == -1 ? TEXT("(custom)") : FString::FromInt(QualityLevel);
775 Вызывает UE_LOGF(LogConsoleResponse, Display, "  %ls (0..3): %ls", InGroupName, *GroupQualityLevelDisplayName)
777 Если (bInInfoMode)
779   Если (QualityLevel != -1)
781     Цикл — for (int32 CVarDataIndex = 0; CVarDataIndex < CVars.Num(); ++CVarDataIndex)
783       Вызывает UE_LOGF(LogConsoleResponse, Display, "    %ls", *CVars[CVarDataIndex])
```

<a id="sym-1349238"></a>

## Scalability::ProcessCommand

Source/Runtime/Engine/Private/Scalability.cpp, строка 789 · function

```
void Scalability::ProcessCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 789–879

```
791 Объявляет — bool bPrintUsage = true;
792 Объявляет — bool bPrintCurrentSettings = true;
793 Объявляет — bool bInfoMode = false;
794 Объявляет — FString Token;
796 Объявляет — float CPUBenchmarkValue = -1.0f;
797 Объявляет — float GPUBenchmarkValue = -1.0f;
800 Если (FParse::Token(Cmd, Token, true))
802   Если (Token == TEXT("auto"))
804     Объявляет — FQualityLevels State = Scalability::BenchmarkQualityLevels();
805     Вызывает Scalability::SetQualityLevels(State)
806     Вызывает Scalability::SaveState(GIsEditor ? GEditorSettingsIni : GGameUserSettingsIni)
807     Записывает в bPrintUsage значение false
808     Записывает в bPrintCurrentSettings значение true
809     Записывает в CPUBenchmarkValue значение State.CPUBenchmarkResults
810     Записывает в GPUBenchmarkValue значение State.GPUBenchmarkResults
812   Иначе
812     Если (Token == TEXT("reapply"))
814       Объявляет — FQualityLevels State = Scalability::GetQualityLevels();
815       Вызывает Scalability::SetQualityLevels(State)
816       Записывает в bPrintUsage значение false
818     Иначе
818       Если (Token == TEXT("cine"))
820         Объявляет — FQualityLevels QualityLevels;
821         Вызывает QualityLevels.SetFromSingleQualityLevel(MAX_int32)
822         Вызывает SetQualityLevels(QualityLevels)
823         Вызывает Scalability::SaveState(GIsEditor ? GEditorSettingsIni : GGameUserSettingsIni)
825         Записывает в bPrintUsage значение false
827       Иначе
827         Если (Token.IsNumeric())
829           Объявляет — FQualityLevels QualityLevels;
831           Объявляет — int32 RequestedQualityLevel = FCString::Atoi(*Token);
832           Вызывает QualityLevels.SetFromSingleQualityLevel(RequestedQualityLevel)
833           Вызывает SetQualityLevels(QualityLevels)
834           Вызывает Scalability::SaveState(GIsEditor ? GEditorSettingsIni : GGameUserSettingsIni)
836           Записывает в bPrintUsage значение false
838         Иначе
840           Вызывает UE_LOGF(LogConsoleResponse, Error, "Scalability unknown parameter")
841           Записывает в bPrintCurrentSettings значение false
845 Если (bPrintUsage)
847   Вызывает UE_LOGF(LogConsoleResponse, Display, "Scalability Usage:")
848   Вызывает UE_LOGF(LogConsoleResponse, Display, "  \"Scalability\" (Print scalability usage and information)")
849   Вызывает UE_LOGF(LogConsoleResponse, Display, "  \"Scalability [0..3]\" (Set all scalability groups to the specified quality level and save state)")
850   Вызывает UE_LOGF(LogConsoleResponse, Display, "  \"Scalability reapply\" (apply the state of the scalability group (starting with 'sg.') console variables)")
851   Вызывает UE_LOGF(LogConsoleResponse, Display, "  \"Scalability auto\" (Run synth benchmark and adjust the scalability levels for your system and save state)")
854 Если (bPrintCurrentSettings)
856   Вызывает UE_LOGF(LogConsoleResponse, Display, "Current Scalability Settings:")
858   Вызывает PrintGroupInfo(TEXT("ResolutionQuality"), bInfoMode)
859   Вызывает PrintGroupInfo(TEXT("ViewDistanceQuality"), bInfoMode)
860   Вызывает PrintGroupInfo(TEXT("AntiAliasingQuality"), bInfoMode)
861   Вызывает PrintGroupInfo(TEXT("ShadowQuality"), bInfoMode)
862   Вызывает PrintGroupInfo(TEXT("GlobalIlluminationQuality"), bInfoMode)
863   Вызывает PrintGroupInfo(TEXT("ReflectionQuality"), bInfoMode)
864   Вызывает PrintGroupInfo(TEXT("PostProcessQuality"), bInfoMode)
865   Вызывает PrintGroupInfo(TEXT("TextureQuality"), bInfoMode)
866   Вызывает PrintGroupInfo(TEXT("EffectsQuality"), bInfoMode)
867   Вызывает PrintGroupInfo(TEXT("FoliageQuality"), bInfoMode)
868   Вызывает PrintGroupInfo(TEXT("ShadingQuality"), bInfoMode)
870   Если (CPUBenchmarkValue >= 0.0f)
872     Вызывает UE_LOGF(LogConsoleResponse, Display, "CPU benchmark value: %f", CPUBenchmarkValue)
874   Если (GPUBenchmarkValue >= 0.0f)
876     Вызывает UE_LOGF(LogConsoleResponse, Display, "GPU benchmark value: %f", GPUBenchmarkValue)
```

<a id="sym-1349239"></a>

## Scalability::SetQualityLevelCVar

Source/Runtime/Engine/Private/Scalability.cpp, строка 881 · function

```
void Scalability::SetQualityLevelCVar(TAutoConsoleVariable<T> & CVarToEdit,const T DesiredValue,const T OverrideValue,bool bForce)
```

AST с фрагментами · строки 881–910

```
883 Если (!bForce && GScalabilityUsingTemporaryQualityLevels && (OverrideValue >= T(0)))
886   Завершает вызов без значения
889 Если (bForce)
891   Вызывает CVarToEdit.AsVariable()->SetWithCurrentPriority(DesiredValue)
893 Ветка препроцессора — #if WITH_EDITOR
894   Объявляет — else if (GEditor && GEditor->IsPreviewPlatformActive())
896   Объявляет — EConsoleVariableFlags MaxPriority = ECVF_SetByPreview;
897   Объявляет — EConsoleVariableFlags MinPriority = ECVF_SetByScalability;
898   Вызывает CVarToEdit.AsVariable()->ReplaceCurrentPriorityAndTag(DesiredValue, MaxPriority, MinPriority)
901 Операция — else { T PreviousValue; CVarToEdit.AsVariable()->GetValue(PreviousValue)
905 Если (DesiredValue != PreviousValue || !bIsInitialized)
907   Вызывает CVarToEdit.AsVariable()->Set(DesiredValue, ECVF_SetByScalability)
```

<a id="sym-1349240"></a>

## Scalability::SetQualityLevels

Source/Runtime/Engine/Private/Scalability.cpp, строка 912 · function

```
void Scalability::SetQualityLevels(const FQualityLevels & QualityLevels,bool bForce)
```

AST · строки 912–967

```
915 Объявляет — FQualityLevels ClampedLevels;
916 Записывает в ClampedLevels.ResolutionQuality значение QualityLevels.ResolutionQuality
917 Вызывает ClampedLevels.SetViewDistanceQuality(QualityLevels.ViewDistanceQuality)
918 Вызывает ClampedLevels.SetAntiAliasingQuality(QualityLevels.AntiAliasingQuality)
919 Вызывает ClampedLevels.SetShadowQuality(QualityLevels.ShadowQuality)
920 Вызывает ClampedLevels.SetGlobalIlluminationQuality(QualityLevels.GlobalIlluminationQuality)
921 Вызывает ClampedLevels.SetReflectionQuality(QualityLevels.ReflectionQuality)
922 Вызывает ClampedLevels.SetPostProcessQuality(QualityLevels.PostProcessQuality)
923 Вызывает ClampedLevels.SetTextureQuality(QualityLevels.TextureQuality)
924 Вызывает ClampedLevels.SetEffectsQuality(QualityLevels.EffectsQuality)
925 Вызывает ClampedLevels.SetFoliageQuality(QualityLevels.FoliageQuality)
926 Вызывает ClampedLevels.SetShadingQuality(QualityLevels.ShadingQuality)
927 Вызывает ClampedLevels.SetLandscapeQuality(QualityLevels.LandscapeQuality)
929 Если (GScalabilityUsingTemporaryQualityLevels && !bForce)
933   Записывает в GScalabilityBackupQualityLevels значение ClampedLevels
937 Если (GetQualityLevels() != ClampedLevels || bForce || !bIsInitialized)
939   Вызывает SetQualityLevelCVar(CVarResolutionQuality, ClampedLevels.ResolutionQuality, GScalabilityQualityLevelsOverride.ResolutionQuality, bForce)
940   Вызывает SetQualityLevelCVar(CVarViewDistanceQuality, ClampedLevels.ViewDistanceQuality, GScalabilityQualityLevelsOverride.ViewDistanceQuality, bForce)
941   Вызывает SetQualityLevelCVar(CVarAntiAliasingQuality, ClampedLevels.AntiAliasingQuality, GScalabilityQualityLevelsOverride.AntiAliasingQuality, bForce)
942   Вызывает SetQualityLevelCVar(CVarShadowQuality, ClampedLevels.ShadowQuality, GScalabilityQualityLevelsOverride.ShadowQuality, bForce)
943   Вызывает SetQualityLevelCVar(CVarGlobalIlluminationQuality, ClampedLevels.GlobalIlluminationQuality, GScalabilityQualityLevelsOverride.GlobalIlluminationQuality, bForce)
944   Вызывает SetQualityLevelCVar(CVarReflectionQuality, ClampedLevels.ReflectionQuality, GScalabilityQualityLevelsOverride.ReflectionQuality, bForce)
945   Вызывает SetQualityLevelCVar(CVarPostProcessQuality, ClampedLevels.PostProcessQuality, GScalabilityQualityLevelsOverride.PostProcessQuality, bForce)
946   Вызывает SetQualityLevelCVar(CVarTextureQuality, ClampedLevels.TextureQuality, GScalabilityQualityLevelsOverride.TextureQuality, bForce)
947   Вызывает SetQualityLevelCVar(CVarEffectsQuality, ClampedLevels.EffectsQuality, GScalabilityQualityLevelsOverride.EffectsQuality, bForce)
948   Вызывает SetQualityLevelCVar(CVarFoliageQuality, ClampedLevels.FoliageQuality, GScalabilityQualityLevelsOverride.FoliageQuality, bForce)
949   Вызывает SetQualityLevelCVar(CVarShadingQuality, ClampedLevels.ShadingQuality, GScalabilityQualityLevelsOverride.ShadingQuality, bForce)
950   Вызывает SetQualityLevelCVar(CVarLandscapeQuality, ClampedLevels.LandscapeQuality, GScalabilityQualityLevelsOverride.LandscapeQuality, bForce)
952   Вызывает OnScalabilitySettingsChanged.Broadcast(ClampedLevels)
955 Ветка препроцессора — #if WITH_EDITOR
957   Если (ScalabilityShaderPlatform != EShaderPlatform::SP_NumPlatforms && UDeviceProfileManager::DeviceProfileManagerSingleton)
959     Объявляет — const UDeviceProfile* PreviewDeviceProfile = UDeviceProfileManager::DeviceProfileManagerSingleton->GetPreviewDeviceProfile();
960     Если (PreviewDeviceProfile)
962       Записывает в PreviewShaderPlatformToCachedQualityLevels.FindOrAdd(MakeTuple(ScalabilityShaderPlatform, PreviewDeviceProfile->GetFName())) значение ClampedLevels
965   Записывает в bScalabilityShaderPlatformHasBeenChanged значение false
```

<a id="sym-1349241"></a>

## Scalability::GetQualityLevels

Source/Runtime/Engine/Private/Scalability.cpp, строка 969 · function

```
FQualityLevels Scalability::GetQualityLevels()
```

AST · строки 969–995

```
971 Объявляет — FQualityLevels Ret;
974 Если (!GScalabilityUsingTemporaryQualityLevels)
976   Записывает в Ret.ResolutionQuality значение CVarResolutionQuality.GetValueOnGameThread()
977   Записывает в Ret.ViewDistanceQuality значение CVarViewDistanceQuality.GetValueOnGameThread()
978   Записывает в Ret.AntiAliasingQuality значение CVarAntiAliasingQuality.GetValueOnGameThread()
979   Записывает в Ret.ShadowQuality значение CVarShadowQuality.GetValueOnGameThread()
980   Записывает в Ret.GlobalIlluminationQuality значение CVarGlobalIlluminationQuality.GetValueOnGameThread()
981   Записывает в Ret.ReflectionQuality значение CVarReflectionQuality.GetValueOnGameThread()
982   Записывает в Ret.PostProcessQuality значение CVarPostProcessQuality.GetValueOnGameThread()
983   Записывает в Ret.TextureQuality значение CVarTextureQuality.GetValueOnGameThread()
984   Записывает в Ret.EffectsQuality значение CVarEffectsQuality.GetValueOnGameThread()
985   Записывает в Ret.FoliageQuality значение CVarFoliageQuality.GetValueOnGameThread()
986   Записывает в Ret.ShadingQuality значение CVarShadingQuality.GetValueOnGameThread()
987   Записывает в Ret.LandscapeQuality значение CVarLandscapeQuality.GetValueOnGameThread()
989 Иначе
991   Записывает в Ret значение GScalabilityBackupQualityLevels
994 Возвращает Ret
```

<a id="sym-1349242"></a>

## Scalability::ToggleTemporaryQualityLevels

Source/Runtime/Engine/Private/Scalability.cpp, строка 997 · function

```
void Scalability::ToggleTemporaryQualityLevels(bool bEnable,const FQualityLevels & QualityLevelsOverride)
```

AST · строки 997–1014

```
999 Если (bEnable != GScalabilityUsingTemporaryQualityLevels)
1001   Если (!GScalabilityUsingTemporaryQualityLevels)
1003     Записывает в GScalabilityBackupQualityLevels значение GetQualityLevels()
1004     Записывает в GScalabilityQualityLevelsOverride значение QualityLevelsOverride
1005     Записывает в GScalabilityUsingTemporaryQualityLevels значение true
1007   Иначе
1009     Записывает в GScalabilityUsingTemporaryQualityLevels значение false
1010     Записывает в GScalabilityQualityLevelsOverride значение FQualityLevels()
1011     Вызывает SetQualityLevels(GScalabilityBackupQualityLevels, true)
```

<a id="sym-1349243"></a>

## Scalability::IsTemporaryQualityLevelActive

Source/Runtime/Engine/Private/Scalability.cpp, строка 1016 · function

```
bool Scalability::IsTemporaryQualityLevelActive()
```

AST · строки 1016–1019

```
1018 Возвращает GScalabilityUsingTemporaryQualityLevels
```

<a id="sym-1349244"></a>

## Scalability::GetEffectsQualityDirect

Source/Runtime/Engine/Private/Scalability.cpp, строка 1021 · function

```
int32 Scalability::GetEffectsQualityDirect(bool bGameThread)
```

AST · строки 1021–1031

```
1023 Если (bGameThread)
1025   Возвращает CVarEffectsQuality.GetValueOnAnyThread(true)
1027 Иначе
1029   Возвращает CVarEffectsQuality.GetValueOnRenderThread()
```

<a id="sym-1349245"></a>

## Scalability::FQualityLevels::SetBenchmarkFallback

Source/Runtime/Engine/Private/Scalability.cpp, строка 1033 · function

```
void Scalability::FQualityLevels::SetBenchmarkFallback()
```

Выполняет присваивание ResolutionQuality из 100.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1033–1036

```
1035 Записывает в ResolutionQuality значение 100.0f
```

<a id="sym-1349246"></a>

## Scalability::FQualityLevels::SetDefaults

Source/Runtime/Engine/Private/Scalability.cpp, строка 1038 · function

```
void Scalability::FQualityLevels::SetDefaults()
```

AST · строки 1038–1043

```
1041 Вызывает SetFromSingleQualityLevelRelativeToMax(1)
1042 Записывает в ResolutionQuality значение 0.0f
```

<a id="sym-1349247"></a>

## Scalability::FQualityLevels::SetFromSingleQualityLevel

Source/Runtime/Engine/Private/Scalability.cpp, строка 1045 · function

```
void Scalability::FQualityLevels::SetFromSingleQualityLevel(int32 Value)
```

AST · строки 1045–1059

```
1047 Записывает в ResolutionQuality значение GetRenderScaleLevelFromQualityLevel(Value, EQualityLevelBehavior::EAbsolute)
1048 Записывает в ViewDistanceQuality значение FMath::Clamp(Value, 0, CVarViewDistanceQuality_NumLevels->GetInt() - 1)
1049 Записывает в AntiAliasingQuality значение FMath::Clamp(Value, 0, CVarAntiAliasingQuality_NumLevels->GetInt() - 1)
1050 Записывает в ShadowQuality значение FMath::Clamp(Value, 0, CVarShadowQuality_NumLevels->GetInt() - 1)
1051 Записывает в GlobalIlluminationQuality значение FMath::Clamp(Value, 0, CVarGlobalIlluminationQuality_NumLevels->GetInt() - 1)
1052 Записывает в ReflectionQuality значение FMath::Clamp(Value, 0, CVarReflectionQuality_NumLevels->GetInt() - 1)
1053 Записывает в PostProcessQuality значение FMath::Clamp(Value, 0, CVarPostProcessQuality_NumLevels->GetInt() - 1)
1054 Записывает в TextureQuality значение FMath::Clamp(Value, 0, CVarTextureQuality_NumLevels->GetInt() - 1)
1055 Записывает в EffectsQuality значение FMath::Clamp(Value, 0, CVarEffectsQuality_NumLevels->GetInt() - 1)
1056 Записывает в FoliageQuality значение FMath::Clamp(Value, 0, CVarFoliageQuality_NumLevels->GetInt() - 1)
1057 Записывает в ShadingQuality значение FMath::Clamp(Value, 0, CVarShadingQuality_NumLevels->GetInt() - 1)
1058 Записывает в LandscapeQuality значение FMath::Clamp(Value, 0, CVarLandscapeQuality_NumLevels->GetInt() - 1)
```

<a id="sym-1349248"></a>

## Scalability::FQualityLevels::SetFromSingleQualityLevelRelativeToMax

Source/Runtime/Engine/Private/Scalability.cpp, строка 1061 · function

```
void Scalability::FQualityLevels::SetFromSingleQualityLevelRelativeToMax(int32 Value)
```

AST · строки 1061–1079

```
1063 Записывает в ResolutionQuality значение GetRenderScaleLevelFromQualityLevel(Value, EQualityLevelBehavior::ERelativeToMax)
1066 Обновляет Value операцией += с 1
1068 Записывает в ViewDistanceQuality значение FMath::Max(CVarViewDistanceQuality_NumLevels->GetInt() - Value, 0)
1069 Записывает в AntiAliasingQuality значение FMath::Max(CVarAntiAliasingQuality_NumLevels->GetInt() - Value, 0)
1070 Записывает в ShadowQuality значение FMath::Max(CVarShadowQuality_NumLevels->GetInt() - Value, 0)
1071 Записывает в GlobalIlluminationQuality значение FMath::Max(CVarGlobalIlluminationQuality_NumLevels->GetInt() - Value, 0)
1072 Записывает в ReflectionQuality значение FMath::Max(CVarReflectionQuality_NumLevels->GetInt() - Value, 0)
1073 Записывает в PostProcessQuality значение FMath::Max(CVarPostProcessQuality_NumLevels->GetInt() - Value, 0)
1074 Записывает в TextureQuality значение FMath::Max(CVarTextureQuality_NumLevels->GetInt() - Value, 0)
1075 Записывает в EffectsQuality значение FMath::Max(CVarEffectsQuality_NumLevels->GetInt() - Value, 0)
1076 Записывает в FoliageQuality значение FMath::Max(CVarFoliageQuality_NumLevels->GetInt() - Value, 0)
1077 Записывает в ShadingQuality значение FMath::Max(CVarShadingQuality_NumLevels->GetInt() - Value, 0)
1078 Записывает в LandscapeQuality значение FMath::Max(CVarLandscapeQuality_NumLevels->GetInt() - Value, 0)
```

<a id="sym-1349249"></a>

## Scalability::FQualityLevels::GetSingleQualityLevel

Source/Runtime/Engine/Private/Scalability.cpp, строка 1083 · function

```
int32 Scalability::FQualityLevels::GetSingleQualityLevel() const
```

AST · строки 1083–1097

```
1085 Объявляет — int32 Result = ViewDistanceQuality;
1087 Объявляет — const int32 Target = ViewDistanceQuality;
1088 Если ((Target == AntiAliasingQuality) && (Target == ShadowQuality) && (Target == GlobalIlluminationQuality) && (Target == ReflectionQuality) && (Target == PostProcessQuality) && (Target == TextureQuality) && (Target == EffectsQuality) && (Target == FoliageQuality) && (Target == ShadingQuality) && (Target == LandscapeQuality))
1090   Если (GetRenderScaleLevelFromQualityLevel(Target) == ResolutionQuality)
1092     Возвращает Target
1096 Возвращает -1
```

<a id="sym-1349250"></a>

## Scalability::FQualityLevels::GetMinQualityLevel

Source/Runtime/Engine/Private/Scalability.cpp, строка 1099 · function

```
int32 Scalability::FQualityLevels::GetMinQualityLevel() const
```

AST · строки 1099–1115

```
1101 Объявляет — int32 Level = ViewDistanceQuality;
1103 Записывает в Level значение FMath::Min(Level, AntiAliasingQuality)
1104 Записывает в Level значение FMath::Min(Level, ShadowQuality)
1105 Записывает в Level значение FMath::Min(Level, GlobalIlluminationQuality)
1106 Записывает в Level значение FMath::Min(Level, ReflectionQuality)
1107 Записывает в Level значение FMath::Min(Level, PostProcessQuality)
1108 Записывает в Level значение FMath::Min(Level, TextureQuality)
1109 Записывает в Level значение FMath::Min(Level, EffectsQuality)
1110 Записывает в Level значение FMath::Min(Level, FoliageQuality)
1111 Записывает в Level значение FMath::Min(Level, ShadingQuality)
1112 Записывает в Level значение FMath::Min(Level, LandscapeQuality)
1114 Возвращает Level
```

<a id="sym-1349251"></a>

## Scalability::FQualityLevels::SetViewDistanceQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 1117 · function

```
void Scalability::FQualityLevels::SetViewDistanceQuality(int32 Value)
```

AST · строки 1117–1120

```
1119 Записывает в ViewDistanceQuality значение FMath::Clamp(Value, 0, CVarViewDistanceQuality_NumLevels->GetInt() - 1)
```

<a id="sym-1349252"></a>

## Scalability::FQualityLevels::SetAntiAliasingQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 1122 · function

```
void Scalability::FQualityLevels::SetAntiAliasingQuality(int32 Value)
```

AST · строки 1122–1125

```
1124 Записывает в AntiAliasingQuality значение FMath::Clamp(Value, 0, CVarAntiAliasingQuality_NumLevels->GetInt() - 1)
```

<a id="sym-1349253"></a>

## Scalability::FQualityLevels::SetShadowQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 1127 · function

```
void Scalability::FQualityLevels::SetShadowQuality(int32 Value)
```

AST · строки 1127–1130

```
1129 Записывает в ShadowQuality значение FMath::Clamp(Value, 0, CVarShadowQuality_NumLevels->GetInt() - 1)
```

<a id="sym-1349254"></a>

## Scalability::FQualityLevels::SetGlobalIlluminationQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 1132 · function

```
void Scalability::FQualityLevels::SetGlobalIlluminationQuality(int32 Value)
```

AST · строки 1132–1135

```
1134 Записывает в GlobalIlluminationQuality значение FMath::Clamp(Value, 0, CVarGlobalIlluminationQuality_NumLevels->GetInt() - 1)
```

<a id="sym-1349255"></a>

## Scalability::FQualityLevels::SetReflectionQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 1137 · function

```
void Scalability::FQualityLevels::SetReflectionQuality(int32 Value)
```

AST · строки 1137–1140

```
1139 Записывает в ReflectionQuality значение FMath::Clamp(Value, 0, CVarReflectionQuality_NumLevels->GetInt() - 1)
```

<a id="sym-1349256"></a>

## Scalability::FQualityLevels::SetPostProcessQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 1142 · function

```
void Scalability::FQualityLevels::SetPostProcessQuality(int32 Value)
```

AST · строки 1142–1145

```
1144 Записывает в PostProcessQuality значение FMath::Clamp(Value, 0, CVarPostProcessQuality_NumLevels->GetInt() - 1)
```

<a id="sym-1349257"></a>

## Scalability::FQualityLevels::SetTextureQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 1147 · function

```
void Scalability::FQualityLevels::SetTextureQuality(int32 Value)
```

AST · строки 1147–1150

```
1149 Записывает в TextureQuality значение FMath::Clamp(Value, 0, CVarTextureQuality_NumLevels->GetInt() - 1)
```

<a id="sym-1349258"></a>

## Scalability::FQualityLevels::SetEffectsQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 1152 · function

```
void Scalability::FQualityLevels::SetEffectsQuality(int32 Value)
```

AST · строки 1152–1155

```
1154 Записывает в EffectsQuality значение FMath::Clamp(Value, 0, CVarEffectsQuality_NumLevels->GetInt() - 1)
```

<a id="sym-1349259"></a>

## Scalability::FQualityLevels::SetFoliageQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 1157 · function

```
void Scalability::FQualityLevels::SetFoliageQuality(int32 Value)
```

AST · строки 1157–1160

```
1159 Записывает в FoliageQuality значение FMath::Clamp(Value, 0, CVarFoliageQuality_NumLevels->GetInt() - 1)
```

<a id="sym-1349260"></a>

## Scalability::FQualityLevels::SetShadingQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 1162 · function

```
void Scalability::FQualityLevels::SetShadingQuality(int32 Value)
```

AST · строки 1162–1165

```
1164 Записывает в ShadingQuality значение FMath::Clamp(Value, 0, CVarShadingQuality_NumLevels->GetInt() - 1)
```

<a id="sym-1349261"></a>

## Scalability::FQualityLevels::SetLandscapeQuality

Source/Runtime/Engine/Private/Scalability.cpp, строка 1167 · function

```
void Scalability::FQualityLevels::SetLandscapeQuality(int32 Value)
```

AST · строки 1167–1170

```
1169 Записывает в LandscapeQuality значение FMath::Clamp(Value, 0, CVarLandscapeQuality_NumLevels->GetInt() - 1)
```

<a id="sym-1349262"></a>

## Scalability::LoadState

Source/Runtime/Engine/Private/Scalability.cpp, строка 1172 · function

```
void Scalability::LoadState(const FString & IniName)
```

AST · строки 1172–1175

```
1174 Вызывает LoadState(IniName, TEXT("ScalabilityGroups"))
```

<a id="sym-1349263"></a>

## Scalability::LoadState

Source/Runtime/Engine/Private/Scalability.cpp, строка 1177 · function

```
void Scalability::LoadState(const FString & IniName,const TCHAR * Section)
```

AST · строки 1177–1210

```
1179 Вызывает check(!IniName.IsEmpty())
1182 Вызывает InitScalabilitySystem()
1185 Объявляет — FQualityLevels State = GetQualityLevels();
1188 Вызывает GConfig->GetFloat(Section, TEXT("sg.ResolutionQuality"), State.ResolutionQuality, IniName)
1189 Вызывает GConfig->GetInt(Section, TEXT("sg.ViewDistanceQuality"), State.ViewDistanceQuality, IniName)
1190 Вызывает GConfig->GetInt(Section, TEXT("sg.AntiAliasingQuality"), State.AntiAliasingQuality, IniName)
1191 Вызывает GConfig->GetInt(Section, TEXT("sg.ShadowQuality"), State.ShadowQuality, IniName)
1192 Вызывает GConfig->GetInt(Section, TEXT("sg.GlobalIlluminationQuality"), State.GlobalIlluminationQuality, IniName)
1193 Вызывает GConfig->GetInt(Section, TEXT("sg.ReflectionQuality"), State.ReflectionQuality, IniName)
1194 Вызывает GConfig->GetInt(Section, TEXT("sg.PostProcessQuality"), State.PostProcessQuality, IniName)
1195 Вызывает GConfig->GetInt(Section, TEXT("sg.TextureQuality"), State.TextureQuality, IniName)
1196 Вызывает GConfig->GetInt(Section, TEXT("sg.EffectsQuality"), State.EffectsQuality, IniName)
1197 Вызывает GConfig->GetInt(Section, TEXT("sg.FoliageQuality"), State.FoliageQuality, IniName)
1198 Вызывает GConfig->GetInt(Section, TEXT("sg.ShadingQuality"), State.ShadingQuality, IniName)
1199 Вызывает GConfig->GetInt(Section, TEXT("sg.LandscapeQuality"), State.LandscapeQuality, IniName)
1202 Если (!GScalabilityUsingTemporaryQualityLevels)
1204   Вызывает SetQualityLevels(State)
1206 Иначе
1208   Записывает в GScalabilityBackupQualityLevels значение State
```

<a id="sym-1349264"></a>

## Scalability::SaveState

Source/Runtime/Engine/Private/Scalability.cpp, строка 1212 · function

```
void Scalability::SaveState(const FString & IniName)
```

AST · строки 1212–1216

```
1215 Вызывает SaveState(IniName, TEXT("ScalabilityGroups"))
```

<a id="sym-1349265"></a>

## Scalability::SaveState

Source/Runtime/Engine/Private/Scalability.cpp, строка 1218 · function

```
void Scalability::SaveState(const FString & IniName,const TCHAR * Section)
```

AST · строки 1218–1238

```
1220 Вызывает check(!IniName.IsEmpty())
1223 Объявляет — FQualityLevels State = GScalabilityUsingTemporaryQualityLevels ? GScalabilityBackupQualityLevels : GetQualityLevels();
1226 Вызывает GConfig->SetFloat(Section, TEXT("sg.ResolutionQuality"), State.ResolutionQuality, IniName)
1227 Вызывает GConfig->SetInt(Section, TEXT("sg.ViewDistanceQuality"), State.ViewDistanceQuality, IniName)
1228 Вызывает GConfig->SetInt(Section, TEXT("sg.AntiAliasingQuality"), State.AntiAliasingQuality, IniName)
1229 Вызывает GConfig->SetInt(Section, TEXT("sg.ShadowQuality"), State.ShadowQuality, IniName)
1230 Вызывает GConfig->SetInt(Section, TEXT("sg.GlobalIlluminationQuality"), State.GlobalIlluminationQuality, IniName)
1231 Вызывает GConfig->SetInt(Section, TEXT("sg.ReflectionQuality"), State.ReflectionQuality, IniName)
1232 Вызывает GConfig->SetInt(Section, TEXT("sg.PostProcessQuality"), State.PostProcessQuality, IniName)
1233 Вызывает GConfig->SetInt(Section, TEXT("sg.TextureQuality"), State.TextureQuality, IniName)
1234 Вызывает GConfig->SetInt(Section, TEXT("sg.EffectsQuality"), State.EffectsQuality, IniName)
1235 Вызывает GConfig->SetInt(Section, TEXT("sg.FoliageQuality"), State.FoliageQuality, IniName)
1236 Вызывает GConfig->SetInt(Section, TEXT("sg.ShadingQuality"), State.ShadingQuality, IniName)
1237 Вызывает GConfig->SetInt(Section, TEXT("sg.LandscapeQuality"), State.LandscapeQuality, IniName)
```

<a id="sym-1349266"></a>

## Scalability::RecordQualityLevelsAnalytics

Source/Runtime/Engine/Private/Scalability.cpp, строка 1240 · function

```
void Scalability::RecordQualityLevelsAnalytics(bool bAutoApplied)
```

AST · строки 1240–1265

```
1242 Если ( FEngineAnalytics::IsAvailable() )
1244   Объявляет — FQualityLevels State = GetQualityLevels();
1246   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1248   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ResolutionQuality"), State.ResolutionQuality))
1249   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ViewDistanceQuality"), State.ViewDistanceQuality))
1250   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("AntiAliasingQuality"), State.AntiAliasingQuality))
1251   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ShadowQuality"), State.ShadowQuality))
1252   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("GlobalIlluminationQuality"), State.GlobalIlluminationQuality))
1253   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ReflectionQuality"), State.ReflectionQuality))
1254   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("PostProcessQuality"), State.PostProcessQuality))
1255   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("TextureQuality"), State.TextureQuality))
1256   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("EffectsQuality"), State.EffectsQuality))
1257   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("FoliageQuality"), State.FoliageQuality))
1258   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ShadingQuality"), State.ShadingQuality))
1259   Вызывает Attributes.Add( FAnalyticsEventAttribute(TEXT("LandscapeQuality"), State.LandscapeQuality))
1260   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("AutoAppliedSettings"), bAutoApplied))
1261   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Enterprise"), IProjectManager::Get().IsEnterpriseProject()))
1263   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Performance.ScalabiltySettings"), Attributes)
```

<a id="sym-1349267"></a>

## Scalability::GetQualityLevelCounts

Source/Runtime/Engine/Private/Scalability.cpp, строка 1267 · function

```
FQualityLevels Scalability::GetQualityLevelCounts()
```

AST · строки 1267–1283

```
1269 Объявляет — FQualityLevels Result;
1270 Записывает в Result.ResolutionQuality значение 100.0f
1271 Записывает в Result.ViewDistanceQuality значение CVarViewDistanceQuality_NumLevels->GetInt()
1272 Записывает в Result.AntiAliasingQuality значение CVarAntiAliasingQuality_NumLevels->GetInt()
1273 Записывает в Result.ShadowQuality значение CVarShadowQuality_NumLevels->GetInt()
1274 Записывает в Result.GlobalIlluminationQuality значение CVarGlobalIlluminationQuality_NumLevels->GetInt()
1275 Записывает в Result.ReflectionQuality значение CVarReflectionQuality_NumLevels->GetInt()
1276 Записывает в Result.PostProcessQuality значение CVarPostProcessQuality_NumLevels->GetInt()
1277 Записывает в Result.TextureQuality значение CVarTextureQuality_NumLevels->GetInt()
1278 Записывает в Result.EffectsQuality значение CVarEffectsQuality_NumLevels->GetInt()
1279 Записывает в Result.FoliageQuality значение CVarFoliageQuality_NumLevels->GetInt()
1280 Записывает в Result.ShadingQuality значение CVarShadingQuality_NumLevels->GetInt()
1281 Записывает в Result.LandscapeQuality значение CVarLandscapeQuality_NumLevels->GetInt()
1282 Возвращает Result
```

<a id="sym-1349268"></a>

## Scalability::LoadPlatformScalability

Source/Runtime/Engine/Private/Scalability.cpp, строка 1285 · function

```
void Scalability::LoadPlatformScalability(FString PlatformName)
```

AST · строки 1285–1287

```
1286 Пустое тело функции.
```

<a id="sym-1349269"></a>

## Scalability::GetQualityLevelText

Source/Runtime/Engine/Private/Scalability.cpp, строка 1291 · function

```
FText Scalability::GetQualityLevelText(int32 QualityLevel,int32 NumLevels)
```

AST · строки 1291–1312

```
1294 Объявляет — const FText Names[5] = { LOCTEXT("QualityLowLabel", "Low"), LOCTEXT("QualityMediumLabel", "Medium"), LOCTEXT("QualityHighLabel", "High"), LOCTEXT("QualityEpicLabel", "Epic"), LOCTEXT("QualityCineLabel", "Cinematic") };
1296 Записывает в QualityLevel значение FMath::Clamp(QualityLevel, 0, NumLevels - 1)
1297 Если (NumLevels == 5)
1299   Возвращает Names[QualityLevel]
1301 Иначе
1303   Если (QualityLevel == NumLevels - 1)
1305     Возвращает Names[4]
1307   Иначе
1309     Возвращает FText::AsNumber(QualityLevel)
```

<a id="sym-1349270"></a>

## FColorGradingSettings::ExportToPostProcessSettings

Source/Runtime/Engine/Private/Scene.cpp, строка 16 · function

```
void FColorGradingSettings::ExportToPostProcessSettings(FPostProcessSettings * OutPostProcessSettings) const
```

AST · строки 16–73

```
18 Записывает в OutPostProcessSettings->bOverride_ColorSaturation значение true
19 Записывает в OutPostProcessSettings->bOverride_ColorContrast значение true
20 Записывает в OutPostProcessSettings->bOverride_ColorGamma значение true
21 Записывает в OutPostProcessSettings->bOverride_ColorGain значение true
22 Записывает в OutPostProcessSettings->bOverride_ColorOffset значение true
24 Записывает в OutPostProcessSettings->bOverride_ColorSaturationShadows значение true
25 Записывает в OutPostProcessSettings->bOverride_ColorContrastShadows значение true
26 Записывает в OutPostProcessSettings->bOverride_ColorGammaShadows значение true
27 Записывает в OutPostProcessSettings->bOverride_ColorGainShadows значение true
28 Записывает в OutPostProcessSettings->bOverride_ColorOffsetShadows значение true
30 Записывает в OutPostProcessSettings->bOverride_ColorSaturationMidtones значение true
31 Записывает в OutPostProcessSettings->bOverride_ColorContrastMidtones значение true
32 Записывает в OutPostProcessSettings->bOverride_ColorGammaMidtones значение true
33 Записывает в OutPostProcessSettings->bOverride_ColorGainMidtones значение true
34 Записывает в OutPostProcessSettings->bOverride_ColorOffsetMidtones значение true
36 Записывает в OutPostProcessSettings->bOverride_ColorSaturationHighlights значение true
37 Записывает в OutPostProcessSettings->bOverride_ColorContrastHighlights значение true
38 Записывает в OutPostProcessSettings->bOverride_ColorGammaHighlights значение true
39 Записывает в OutPostProcessSettings->bOverride_ColorGainHighlights значение true
40 Записывает в OutPostProcessSettings->bOverride_ColorOffsetHighlights значение true
42 Записывает в OutPostProcessSettings->bOverride_ColorCorrectionShadowsMax значение true
43 Записывает в OutPostProcessSettings->bOverride_ColorCorrectionHighlightsMin значение true
44 Записывает в OutPostProcessSettings->bOverride_ColorCorrectionHighlightsMax значение true
46 Записывает в OutPostProcessSettings->ColorSaturation значение Global.Saturation
47 Записывает в OutPostProcessSettings->ColorContrast значение Global.Contrast
48 Записывает в OutPostProcessSettings->ColorGamma значение Global.Gamma
49 Записывает в OutPostProcessSettings->ColorGain значение Global.Gain
50 Записывает в OutPostProcessSettings->ColorOffset значение Global.Offset
52 Записывает в OutPostProcessSettings->ColorSaturationShadows значение Shadows.Saturation
53 Записывает в OutPostProcessSettings->ColorContrastShadows значение Shadows.Contrast
54 Записывает в OutPostProcessSettings->ColorGammaShadows значение Shadows.Gamma
55 Записывает в OutPostProcessSettings->ColorGainShadows значение Shadows.Gain
56 Записывает в OutPostProcessSettings->ColorOffsetShadows значение Shadows.Offset
58 Записывает в OutPostProcessSettings->ColorSaturationMidtones значение Midtones.Saturation
59 Записывает в OutPostProcessSettings->ColorContrastMidtones значение Midtones.Contrast
60 Записывает в OutPostProcessSettings->ColorGammaMidtones значение Midtones.Gamma
61 Записывает в OutPostProcessSettings->ColorGainMidtones значение Midtones.Gain
62 Записывает в OutPostProcessSettings->ColorOffsetMidtones значение Midtones.Offset
64 Записывает в OutPostProcessSettings->ColorSaturationHighlights значение Highlights.Saturation
65 Записывает в OutPostProcessSettings->ColorContrastHighlights значение Highlights.Contrast
66 Записывает в OutPostProcessSettings->ColorGammaHighlights значение Highlights.Gamma
67 Записывает в OutPostProcessSettings->ColorGainHighlights значение Highlights.Gain
68 Записывает в OutPostProcessSettings->ColorOffsetHighlights значение Highlights.Offset
70 Записывает в OutPostProcessSettings->ColorCorrectionShadowsMax значение ShadowsMax
71 Записывает в OutPostProcessSettings->ColorCorrectionHighlightsMin значение HighlightsMin
72 Записывает в OutPostProcessSettings->ColorCorrectionHighlightsMax значение HighlightsMax
```

<a id="sym-1349271"></a>

## FFilmStockSettings::ExportToPostProcessSettings

Source/Runtime/Engine/Private/Scene.cpp, строка 75 · function

```
void FFilmStockSettings::ExportToPostProcessSettings(FPostProcessSettings * OutPostProcessSettings) const
```

AST · строки 75–88

```
77 Записывает в OutPostProcessSettings->bOverride_FilmSlope значение true
78 Записывает в OutPostProcessSettings->bOverride_FilmToe значение true
79 Записывает в OutPostProcessSettings->bOverride_FilmShoulder значение true
80 Записывает в OutPostProcessSettings->bOverride_FilmBlackClip значение true
81 Записывает в OutPostProcessSettings->bOverride_FilmWhiteClip значение true
83 Записывает в OutPostProcessSettings->FilmSlope значение Slope
84 Записывает в OutPostProcessSettings->FilmToe значение Toe
85 Записывает в OutPostProcessSettings->FilmShoulder значение Shoulder
86 Записывает в OutPostProcessSettings->FilmBlackClip значение BlackClip
87 Записывает в OutPostProcessSettings->FilmWhiteClip значение WhiteClip
```

<a id="sym-1349272"></a>

## FGaussianSumBloomSettings::ExportToPostProcessSettings

Source/Runtime/Engine/Private/Scene.cpp, строка 90 · function

```
void FGaussianSumBloomSettings::ExportToPostProcessSettings(FPostProcessSettings * OutPostProcessSettings) const
```

AST · строки 90–123

```
92 Записывает в OutPostProcessSettings->bOverride_BloomGaussianIntensity значение true
93 Записывает в OutPostProcessSettings->bOverride_BloomThreshold значение true
94 Записывает в OutPostProcessSettings->bOverride_BloomSizeScale значение true
95 Записывает в OutPostProcessSettings->bOverride_Bloom1Tint значение true
96 Записывает в OutPostProcessSettings->bOverride_Bloom1Size значение true
97 Записывает в OutPostProcessSettings->bOverride_Bloom2Tint значение true
98 Записывает в OutPostProcessSettings->bOverride_Bloom2Size значение true
99 Записывает в OutPostProcessSettings->bOverride_Bloom3Tint значение true
100 Записывает в OutPostProcessSettings->bOverride_Bloom3Size значение true
101 Записывает в OutPostProcessSettings->bOverride_Bloom4Tint значение true
102 Записывает в OutPostProcessSettings->bOverride_Bloom4Size значение true
103 Записывает в OutPostProcessSettings->bOverride_Bloom5Tint значение true
104 Записывает в OutPostProcessSettings->bOverride_Bloom5Size значение true
105 Записывает в OutPostProcessSettings->bOverride_Bloom6Tint значение true
106 Записывает в OutPostProcessSettings->bOverride_Bloom6Size значение true
108 Записывает в OutPostProcessSettings->BloomGaussianIntensity значение Intensity
109 Записывает в OutPostProcessSettings->BloomThreshold значение Threshold
110 Записывает в OutPostProcessSettings->BloomSizeScale значение SizeScale
111 Записывает в OutPostProcessSettings->Bloom1Tint значение Filter1Tint
112 Записывает в OutPostProcessSettings->Bloom1Size значение Filter1Size
113 Записывает в OutPostProcessSettings->Bloom2Tint значение Filter2Tint
114 Записывает в OutPostProcessSettings->Bloom2Size значение Filter2Size
115 Записывает в OutPostProcessSettings->Bloom3Tint значение Filter3Tint
116 Записывает в OutPostProcessSettings->Bloom3Size значение Filter3Size
117 Записывает в OutPostProcessSettings->Bloom4Tint значение Filter4Tint
118 Записывает в OutPostProcessSettings->Bloom4Size значение Filter4Size
119 Записывает в OutPostProcessSettings->Bloom5Tint значение Filter5Tint
120 Записывает в OutPostProcessSettings->Bloom5Size значение Filter5Size
121 Записывает в OutPostProcessSettings->Bloom6Tint значение Filter6Tint
122 Записывает в OutPostProcessSettings->Bloom6Size значение Filter6Size
```

<a id="sym-1349273"></a>

## FConvolutionBloomSettings::ExportToPostProcessSettings

Source/Runtime/Engine/Private/Scene.cpp, строка 125 · function

```
void FConvolutionBloomSettings::ExportToPostProcessSettings(FPostProcessSettings * OutPostProcessSettings) const
```

AST · строки 125–146

```
127 Записывает в OutPostProcessSettings->bOverride_BloomConvolutionIntensity значение true
128 Записывает в OutPostProcessSettings->bOverride_BloomConvolutionTexture значение true
129 Записывает в OutPostProcessSettings->bOverride_BloomConvolutionSize значение true
130 Записывает в OutPostProcessSettings->bOverride_BloomConvolutionScatterDispersion значение true
131 Записывает в OutPostProcessSettings->bOverride_BloomConvolutionCenterUV значение true
132 Записывает в OutPostProcessSettings->bOverride_BloomConvolutionPreFilterMin значение true
133 Записывает в OutPostProcessSettings->bOverride_BloomConvolutionPreFilterMax значение true
134 Записывает в OutPostProcessSettings->bOverride_BloomConvolutionPreFilterMult значение true
135 Записывает в OutPostProcessSettings->bOverride_BloomConvolutionBufferScale значение true
137 Записывает в OutPostProcessSettings->BloomConvolutionIntensity значение Intensity
138 Записывает в OutPostProcessSettings->BloomConvolutionTexture значение Texture
139 Записывает в OutPostProcessSettings->BloomConvolutionSize значение Size
140 Записывает в OutPostProcessSettings->BloomConvolutionScatterDispersion значение ScatterDispersion
141 Записывает в OutPostProcessSettings->BloomConvolutionCenterUV значение CenterUV
142 Записывает в OutPostProcessSettings->BloomConvolutionPreFilterMin значение PreFilterMin
143 Записывает в OutPostProcessSettings->BloomConvolutionPreFilterMax значение PreFilterMax
144 Записывает в OutPostProcessSettings->BloomConvolutionPreFilterMult значение PreFilterMult
145 Записывает в OutPostProcessSettings->BloomConvolutionBufferScale значение BufferScale
```

<a id="sym-1349274"></a>

## FLensBloomSettings::ExportToPostProcessSettings

Source/Runtime/Engine/Private/Scene.cpp, строка 148 · function

```
void FLensBloomSettings::ExportToPostProcessSettings(FPostProcessSettings * OutPostProcessSettings) const
```

AST · строки 148–158

```
150 Записывает в OutPostProcessSettings->bOverride_BloomIntensity значение true
151 Записывает в OutPostProcessSettings->BloomIntensity значение Intensity
153 Вызывает GaussianSum.ExportToPostProcessSettings(OutPostProcessSettings)
154 Вызывает Convolution.ExportToPostProcessSettings(OutPostProcessSettings)
156 Записывает в OutPostProcessSettings->bOverride_BloomMethod значение true
157 Записывает в OutPostProcessSettings->BloomMethod значение Method
```

<a id="sym-1349275"></a>

## FLensBloomSettings::Serialize

Source/Runtime/Engine/Private/Scene.cpp, строка 160 · function

```
bool FLensBloomSettings::Serialize(FArchive & Ar)
```

AST · строки 160–164

```
162 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
163 Возвращает false
```

<a id="sym-1349276"></a>

## FLensBloomSettings::PostSerialize

Source/Runtime/Engine/Private/Scene.cpp, строка 166 · function

```
void FLensBloomSettings::PostSerialize(const FArchive & Ar)
```

AST · строки 166–177

```
168 Если (Ar.IsLoading())
170   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::SpecializeBloomIntensity)
172     Записывает в Intensity значение GaussianSum.Intensity
173     Записывает в GaussianSum.Intensity значение 1.0f
174     Записывает в Convolution.Intensity значение 1.0f
```

<a id="sym-1349277"></a>

## FLensImperfectionSettings::ExportToPostProcessSettings

Source/Runtime/Engine/Private/Scene.cpp, строка 179 · function

```
void FLensImperfectionSettings::ExportToPostProcessSettings(FPostProcessSettings * OutPostProcessSettings) const
```

AST · строки 179–188

```
181 Записывает в OutPostProcessSettings->bOverride_BloomDirtMask значение true
182 Записывает в OutPostProcessSettings->bOverride_BloomDirtMaskIntensity значение true
183 Записывает в OutPostProcessSettings->bOverride_BloomDirtMaskTint значение true
185 Записывает в OutPostProcessSettings->BloomDirtMask значение DirtMask
186 Записывает в OutPostProcessSettings->BloomDirtMaskIntensity значение DirtMaskIntensity
187 Записывает в OutPostProcessSettings->BloomDirtMaskTint значение DirtMaskTint
```

<a id="sym-1349278"></a>

## FLensSettings::ExportToPostProcessSettings

Source/Runtime/Engine/Private/Scene.cpp, строка 190 · function

```
void FLensSettings::ExportToPostProcessSettings(FPostProcessSettings * OutPostProcessSettings) const
```

AST · строки 190–197

```
192 Вызывает Bloom.ExportToPostProcessSettings(OutPostProcessSettings)
193 Вызывает Imperfections.ExportToPostProcessSettings(OutPostProcessSettings)
195 Записывает в OutPostProcessSettings->bOverride_SceneFringeIntensity значение true
196 Записывает в OutPostProcessSettings->SceneFringeIntensity значение ChromaticAberration
```

<a id="sym-1349279"></a>

## FCameraExposureSettings::FCameraExposureSettings

Source/Runtime/Engine/Private/Scene.cpp, строка 199 · function

```
FCameraExposureSettings::FCameraExposureSettings()
```

AST · строки 199–234

```
201 Объявляет — static const auto VarDefaultAutoExposureExtendDefaultLuminanceRange = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultFeature.AutoExposure.ExtendDefaultLuminanceRange"));
202 Объявляет — const bool bExtendedLuminanceRange = VarDefaultAutoExposureExtendDefaultLuminanceRange->GetValueOnAnyThread() == 1;
204 Объявляет — static const auto VarDefaultAutoExposureBias = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.DefaultFeature.AutoExposure.Bias"));
205 Объявляет — const float BaseAutoExposureBias = VarDefaultAutoExposureBias->GetValueOnAnyThread();
208 Записывает в Method значение AEM_Histogram
209 Записывает в LowPercent значение 10.0f
210 Записывает в HighPercent значение 90.0f
212 Если (bExtendedLuminanceRange)
215   Записывает в MinBrightness значение -10.0f
216   Записывает в MaxBrightness значение 20.0f
217   Записывает в HistogramLogMin значение -10.0f
218   Записывает в HistogramLogMax значение 20.0f
220 Иначе
222   Записывает в MinBrightness значение 0.03f
223   Записывает в MaxBrightness значение 8.0f
224   Записывает в HistogramLogMin значение -8.0f
225   Записывает в HistogramLogMax значение 4.0f
228 Записывает в SpeedUp значение 3.0f
229 Записывает в SpeedDown значение 1.0f
230 Записывает в Bias значение BaseAutoExposureBias
231 Записывает в CalibrationConstant значение 18.0
233 Записывает в ApplyPhysicalCameraExposure значение 0
```

<a id="sym-1349280"></a>

## FCameraExposureSettings::ExportToPostProcessSettings

Source/Runtime/Engine/Private/Scene.cpp, строка 236 · function

```
void FCameraExposureSettings::ExportToPostProcessSettings(FPostProcessSettings * OutPostProcessSettings) const
```

AST · строки 236–264

```
238 Записывает в OutPostProcessSettings->bOverride_AutoExposureMethod значение true
239 Записывает в OutPostProcessSettings->bOverride_AutoExposureLowPercent значение true
240 Записывает в OutPostProcessSettings->bOverride_AutoExposureHighPercent значение true
241 Записывает в OutPostProcessSettings->bOverride_AutoExposureMinBrightness значение true
242 Записывает в OutPostProcessSettings->bOverride_AutoExposureMaxBrightness значение true
243 Записывает в OutPostProcessSettings->bOverride_AutoExposureSpeedUp значение true
244 Записывает в OutPostProcessSettings->bOverride_AutoExposureSpeedDown значение true
245 Записывает в OutPostProcessSettings->bOverride_AutoExposureBias значение true
246 Записывает в OutPostProcessSettings->bOverride_AutoExposureBiasCurve значение true
247 Записывает в OutPostProcessSettings->bOverride_AutoExposureMeterMask значение true
248 Записывает в OutPostProcessSettings->bOverride_HistogramLogMin значение true
249 Записывает в OutPostProcessSettings->bOverride_HistogramLogMax значение true
250 Записывает в OutPostProcessSettings->bOverride_AutoExposureApplyPhysicalCameraExposure значение true
252 Записывает в OutPostProcessSettings->AutoExposureLowPercent значение LowPercent
253 Записывает в OutPostProcessSettings->AutoExposureHighPercent значение HighPercent
254 Записывает в OutPostProcessSettings->AutoExposureMinBrightness значение MinBrightness
255 Записывает в OutPostProcessSettings->AutoExposureMaxBrightness значение MaxBrightness
256 Записывает в OutPostProcessSettings->AutoExposureSpeedUp значение SpeedUp
257 Записывает в OutPostProcessSettings->AutoExposureSpeedDown значение SpeedDown
258 Записывает в OutPostProcessSettings->AutoExposureBias значение Bias
259 Записывает в OutPostProcessSettings->AutoExposureBiasCurve значение BiasCurve
260 Записывает в OutPostProcessSettings->AutoExposureMeterMask значение MeterMask
261 Записывает в OutPostProcessSettings->HistogramLogMin значение HistogramLogMin
262 Записывает в OutPostProcessSettings->HistogramLogMax значение HistogramLogMax
263 Записывает в OutPostProcessSettings->AutoExposureApplyPhysicalCameraExposure значение ApplyPhysicalCameraExposure
```

<a id="sym-1349281"></a>

## VerifyPostProcessingProperties

Source/Runtime/Engine/Private/Scene.cpp, строка 270 · function

```
void VerifyPostProcessingProperties(const FString & PropertyPrefix,const TArray<const UStruct * > & NewStructs,const TArray<FString> & NewStructPrefixes,const TMap<FString,FString> & RenameMap)
```

AST · строки 270–328

```
276 Вызывает check(NewStructs.Num() == NewStructPrefixes.Num())
277 Объявляет — const UStruct* LegacyStruct = FPostProcessSettings::StaticStruct();
279 Объявляет — TMap<FString, const FProperty*> NewPropertySet;
282 Цикл — for (int Index = 0; Index < NewStructs.Num(); ++Index)
284   Объявляет — const UStruct* NewStruct = NewStructs[Index];
285   Объявляет — const FString& NewStructPrefix = NewStructPrefixes[Index];
287   Цикл — for (FProperty* Property = NewStruct->PropertyLink; Property; Property = Property->PropertyLinkNext)
290     Объявляет — FString Name = NewStructPrefix + Property->GetNameCPP();
291     Вызывает check(!NewPropertySet.Contains(Name))
292     Вызывает NewPropertySet.Add(Name, Property)
297 Цикл — for (FProperty* Property = LegacyStruct->PropertyLink; Property; Property = Property->PropertyLinkNext)
299   Если (!Property->GetNameCPP().StartsWith(PropertyPrefix))
301     Переходит к следующей итерации — continue;
304   Объявляет — FString OldPropertyName = Property->GetName();
305   Объявляет — FString NewPropertyName = OldPropertyName.Mid(PropertyPrefix.Len());
307   Если (RenameMap.Contains(Property->GetNameCPP()))
309     Если (RenameMap.FindChecked(Property->GetNameCPP()) == TEXT(""))
312       Вызывает check(!NewPropertySet.Contains(NewPropertyName))
313       Переходит к следующей итерации — continue;
316     Записывает в NewPropertyName значение RenameMap.FindChecked(Property->GetNameCPP())
319   Если (Property->GetNameCPP().EndsWith(TEXT("_DEPRECATED")))
321     Вызывает check(!NewPropertySet.Contains(NewPropertyName))
323   Иначе
325     Вызывает check(Property->SameType(NewPropertySet.FindChecked(NewPropertyName)))
```

<a id="sym-1349282"></a>

## DoPostProcessSettingsSanityCheck

Source/Runtime/Engine/Private/Scene.cpp, строка 330 · function

```
void DoPostProcessSettingsSanityCheck()
```

AST · строки 330–394

```
333 Объявляет — TMap<FString, FString> RenameMap;
334 Вызывает RenameMap.Add(TEXT("BloomThreshold"), TEXT("GaussianThreshold"))
335 Вызывает RenameMap.Add(TEXT("BloomSizeScale"), TEXT("GaussianSizeScale"))
336 Вызывает RenameMap.Add(TEXT("Bloom1Size"), TEXT("GaussianFilter1Size"))
337 Вызывает RenameMap.Add(TEXT("Bloom2Size"), TEXT("GaussianFilter2Size"))
338 Вызывает RenameMap.Add(TEXT("Bloom3Size"), TEXT("GaussianFilter3Size"))
339 Вызывает RenameMap.Add(TEXT("Bloom4Size"), TEXT("GaussianFilter4Size"))
340 Вызывает RenameMap.Add(TEXT("Bloom5Size"), TEXT("GaussianFilter5Size"))
341 Вызывает RenameMap.Add(TEXT("Bloom6Size"), TEXT("GaussianFilter6Size"))
342 Вызывает RenameMap.Add(TEXT("Bloom1Tint"), TEXT("GaussianFilter1Tint"))
343 Вызывает RenameMap.Add(TEXT("Bloom2Tint"), TEXT("GaussianFilter2Tint"))
344 Вызывает RenameMap.Add(TEXT("Bloom3Tint"), TEXT("GaussianFilter3Tint"))
345 Вызывает RenameMap.Add(TEXT("Bloom4Tint"), TEXT("GaussianFilter4Tint"))
346 Вызывает RenameMap.Add(TEXT("Bloom5Tint"), TEXT("GaussianFilter5Tint"))
347 Вызывает RenameMap.Add(TEXT("Bloom6Tint"), TEXT("GaussianFilter6Tint"))
349 Вызывает VerifyPostProcessingProperties(TEXT("Bloom"), TArray<const UStruct*>({ FGaussianSumBloomSettings::StaticStruct(), FConvolutionBloomSettings::StaticStruct(), FLensBloomSettings::StaticStruct(), FLensImperfectionSettings::StaticStruct()}), TArray<FString>({ TEXT("Gaussian"), TEXT("Convolution"), TEXT(""), TEXT(""), }), RenameMap)
365 Объявляет — TMap<FString, FString> RenameMap;
366 Вызывает VerifyPostProcessingProperties(TEXT("Exposure"), TArray<const UStruct*>({ FCameraExposureSettings::StaticStruct()}), TArray<FString>({ TEXT(""), }), RenameMap)
376 Объявляет — TMap<FString, FString> RenameMap;
378 Вызывает RenameMap.Add(TEXT("FilmGrainIntensity"), TEXT(""))
379 Вызывает RenameMap.Add(TEXT("FilmGrainIntensityShadows"), TEXT(""))
380 Вызывает RenameMap.Add(TEXT("FilmGrainIntensityMidtones"), TEXT(""))
381 Вызывает RenameMap.Add(TEXT("FilmGrainIntensityHighlights"), TEXT(""))
382 Вызывает RenameMap.Add(TEXT("FilmGrainShadowsMax"), TEXT(""))
383 Вызывает RenameMap.Add(TEXT("FilmGrainHighlightsMin"), TEXT(""))
384 Вызывает RenameMap.Add(TEXT("FilmGrainHighlightsMax"), TEXT(""))
385 Вызывает RenameMap.Add(TEXT("FilmGrainScale"), TEXT(""))
386 Вызывает RenameMap.Add(TEXT("FilmGrainTexture"), TEXT(""))
387 Вызывает VerifyPostProcessingProperties(TEXT("Film"), TArray<const UStruct*>({FFilmStockSettings::StaticStruct()}), TArray<FString>({ TEXT(""), }), RenameMap)
```

<a id="sym-1349283"></a>

## FPostProcessSettings::FPostProcessSettings

Source/Runtime/Engine/Private/Scene.cpp, строка 398 · function

```
FPostProcessSettings::FPostProcessSettings()
```

AST с фрагментами · строки 398–705

```
401 Вызывает FMemory::Memzero(this, sizeof(FPostProcessSettings))
403 Записывает в TemperatureType значение ETemperatureMethod::TEMP_WhiteBalance
404 Записывает в WhiteTemp значение 6500.0f
405 Записывает в WhiteTint значение 0.0f
408 Записывает в ColorSaturation значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
409 Записывает в ColorContrast значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
410 Записывает в ColorGamma значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
411 Записывает в ColorGain значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
412 Записывает в ColorOffset значение FVector4(0.0f, 0.0f, 0.0f, 0.0f)
414 Записывает в ColorSaturationShadows значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
415 Записывает в ColorContrastShadows значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
416 Записывает в ColorGammaShadows значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
417 Записывает в ColorGainShadows значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
418 Записывает в ColorOffsetShadows значение FVector4(0.0f, 0.0f, 0.0f, 0.0f)
420 Записывает в ColorSaturationMidtones значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
421 Записывает в ColorContrastMidtones значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
422 Записывает в ColorGammaMidtones значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
423 Записывает в ColorGainMidtones значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
424 Записывает в ColorOffsetMidtones значение FVector4(0.f, 0.0f, 0.0f, 0.0f)
426 Записывает в ColorSaturationHighlights значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
427 Записывает в ColorContrastHighlights значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
428 Записывает в ColorGammaHighlights значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
429 Записывает в ColorGainHighlights значение FVector4(1.0f, 1.0f, 1.0f, 1.0f)
430 Записывает в ColorOffsetHighlights значение FVector4(0.0f, 0.0f, 0.0f, 0.0f)
432 Записывает в ColorCorrectionShadowsMax значение 0.09f
433 Записывает в ColorCorrectionHighlightsMin значение 0.5f
434 Записывает в ColorCorrectionHighlightsMax значение 1.0f
436 Записывает в BlueCorrection значение 0.6f
437 Записывает в ExpandGamut значение 1.0f
438 Записывает в ToneCurveAmount значение 1.0
440 Записывает в TonemappingMethod значение ETonemappingMethod::Filmic
445 Записывает в FilmSlope значение 0.88f
446 Записывает в FilmToe значение 0.55f
447 Записывает в FilmShoulder значение 0.26f
448 Записывает в FilmBlackClip значение 0.0f
449 Записывает в FilmWhiteClip значение 0.04f
451 Записывает в SceneColorTint значение FLinearColor(1, 1, 1)
452 Записывает в SceneFringeIntensity значение 0.0f
453 Записывает в BloomMethod значение BM_SOG
455 Записывает в BloomIntensity значение 0.675f
456 Записывает в BloomGaussianIntensity значение 1.0f
457 Записывает в BloomThreshold значение -1.0f
459 Записывает в BloomSizeScale значение 4.0
460 Записывает в Bloom1Tint значение FLinearColor(0.3465f, 0.3465f, 0.3465f)
461 Записывает в Bloom1Size значение 0.3f
462 Записывает в Bloom2Tint значение FLinearColor(0.138f, 0.138f, 0.138f)
463 Записывает в Bloom2Size значение 1.0f
464 Записывает в Bloom3Tint значение FLinearColor(0.1176f, 0.1176f, 0.1176f)
465 Записывает в Bloom3Size значение 2.0f
466 Записывает в Bloom4Tint значение FLinearColor(0.066f, 0.066f, 0.066f)
467 Записывает в Bloom4Size значение 10.0f
468 Записывает в Bloom5Tint значение FLinearColor(0.066f, 0.066f, 0.066f)
469 Записывает в Bloom5Size значение 30.0f
470 Записывает в Bloom6Tint значение FLinearColor(0.061f, 0.061f, 0.061f)
471 Записывает в Bloom6Size значение 64.0f
472 Записывает в BloomConvolutionIntensity значение 1.0f
473 Записывает в BloomConvolutionScatterDispersion значение 1.f
474 Записывает в BloomConvolutionSize значение 1.f
475 Записывает в BloomConvolutionCenterUV значение FVector2D(0.5f, 0.5f)
476 Ветка препроцессора — #if WITH_EDITORONLY_DATA
477   Записывает в BloomConvolutionPreFilter_DEPRECATED значение FVector3f(-1.f, -1.f, -1.f)
478   Записывает в DepthOfFieldMethod_DEPRECATED значение EDepthOfFieldMethod::DOFM_MAX
480 Записывает в BloomConvolutionPreFilterMin значение 7.f
481 Записывает в BloomConvolutionPreFilterMax значение 15000.f
482 Записывает в BloomConvolutionPreFilterMult значение 15.f
483 Записывает в BloomConvolutionBufferScale значение 0.133f
484 Записывает в BloomDirtMaskIntensity значение 0.0f
485 Записывает в BloomDirtMaskTint значение FLinearColor(0.5f, 0.5f, 0.5f)
486 Записывает в bMegaLights значение true
487 Записывает в MegaLightsFrontLayerTranslucency значение false
488 Записывает в AmbientCubemapIntensity значение 1.0f
489 Записывает в AmbientCubemapTint значение FLinearColor(1, 1, 1)
490 Записывает в CameraShutterSpeed значение 60.f
491 Записывает в CameraISO значение 100.f
492 Записывает в AutoExposureCalibrationConstant_DEPRECATED значение 16.f
494 Записывает в AutoExposureMethod значение AEM_Histogram
495 Записывает в AutoExposureLowPercent значение 10.0f
496 Записывает в AutoExposureHighPercent значение 90.0f
499 Объявляет — static const auto VarDefaultAutoExposureExtendDefaultLuminanceRange = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultFeature.AutoExposure.ExtendDefaultLuminanceRange"));
500 Если (VarDefaultAutoExposureExtendDefaultLuminanceRange->GetValueOnAnyThread() != 0)
503   Записывает в AutoExposureMinBrightness значение -10.0f
504   Записывает в AutoExposureMaxBrightness значение 20.0f
505   Записывает в HistogramLogMin значение -10.0f
506   Записывает в HistogramLogMax значение 20.0f
508 Иначе
510   Записывает в AutoExposureMinBrightness значение 0.03f
511   Записывает в AutoExposureMaxBrightness значение 8.0f
512   Записывает в HistogramLogMin значение -8.0f
513   Записывает в HistogramLogMax значение 4.0f
516 Объявляет — static const auto VarDefaultAutoExposureBias = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.DefaultFeature.AutoExposure.Bias"));
517 Объявляет — const float BaseAutoExposureBias = VarDefaultAutoExposureBias->GetValueOnAnyThread();
519 Записывает в AutoExposureBias значение BaseAutoExposureBias
520 Записывает в AutoExposureSpeedUp значение 3.0f
521 Записывает в AutoExposureSpeedDown значение 1.0f
523 Записывает в AutoExposureApplyPhysicalCameraExposure значение 1
525 Записывает в LocalExposureMethod значение ELocalExposureMethod::Bilateral
526 Записывает в LocalExposureContrastScale_DEPRECATED значение 1.0f
527 Записывает в LocalExposureHighlightContrastScale значение 1.0f
528 Записывает в LocalExposureShadowContrastScale значение 1.0f
529 Записывает в LocalExposureDetailStrength значение 1.0f
530 Записывает в LocalExposureBlurredLuminanceBlend значение 0.6f
531 Записывает в LocalExposureBlurredLuminanceKernelSizePercent значение 50.0f
532 Записывает в LocalExposureHighlightThresholdStrength значение 1.0f
533 Записывает в LocalExposureShadowThresholdStrength значение 1.0f
534 Записывает в LocalExposureMiddleGreyBias значение 0.0f
537 Записывает в LensFlareIntensity значение 1.0f
538 Записывает в LensFlareTint значение FLinearColor(1.0f, 1.0f, 1.0f)
539 Записывает в LensFlareBokehSize значение 3.0f
540 Записывает в LensFlareThreshold значение 8.0f
541 Записывает в VignetteIntensity значение 0.4f
542 Записывает в VignetteType значение EVignetteType::CosineFourthLaw
543 Записывает в VignetteCenter значение FVector2f(0.5f, 0.5f)
544 Записывает в VignetteColor значение FLinearColor::Black
545 Записывает в VignetteSize значение FVector2f(1.0f, 1.0f)
546 Записывает в VignetteSoftness значение 5.0f
547 Записывает в Sharpen значение 0.0f
548 Записывает в GrainIntensity_DEPRECATED значение 0.0f
549 Записывает в GrainJitter_DEPRECATED значение 0.0f
552 Записывает в FilmGrainIntensity значение 0.0f
553 Записывает в FilmGrainIntensityShadows значение 1.0f
554 Записывает в FilmGrainIntensityMidtones значение 1.0f
555 Записывает в FilmGrainIntensityHighlights значение 1.0f
556 Записывает в FilmGrainShadowsMax значение 0.09f
557 Записывает в FilmGrainHighlightsMin значение 0.5f
558 Записывает в FilmGrainHighlightsMax значение 1.0f
559 Ветка препроцессора — #if WITH_EDITORONLY_DATA
560   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FilmGrainTexelSize_DEPRECATED = 1.0f;
562   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS #endif FilmGrainScale = FVector2f{1.0f, 1.0f};
567   Записывает в AmbientOcclusionIntensity значение .5f
569   Записывает в AmbientOcclusionStaticFraction значение 1.0f
570   Записывает в AmbientOcclusionRadius значение 200.0f
571   Записывает в AmbientOcclusionDistance_DEPRECATED значение 80.0f
572   Записывает в AmbientOcclusionFadeDistance значение 8000.0f
573   Записывает в AmbientOcclusionFadeRadius значение 5000.0f
574   Записывает в AmbientOcclusionPower значение 2.0f
575   Записывает в AmbientOcclusionBias значение 3.0f
576   Записывает в AmbientOcclusionQuality значение 50.0f
577   Записывает в AmbientOcclusionMipBlend значение 0.6f
578   Записывает в AmbientOcclusionMipScale значение 1.7f
579   Записывает в AmbientOcclusionMipThreshold значение 0.01f
580   Записывает в AmbientOcclusionRadiusInWS значение false
581   Записывает в AmbientOcclusionTemporalBlendWeight значение 0.1f
582   Записывает в RayTracingAO значение 0
583   Записывает в RayTracingAOSamplesPerPixel значение 1
584   Записывает в RayTracingAOIntensity значение 1.0
585   Записывает в RayTracingAORadius значение 200.0f
586   Записывает в DynamicGlobalIlluminationMethod значение EDynamicGlobalIlluminationMethod::Lumen
587   Записывает в IndirectLightingColor значение FLinearColor(1.0f, 1.0f, 1.0f)
588   Записывает в IndirectLightingIntensity значение 1.0f
589   Записывает в LumenSurfaceCacheResolution значение 1.0f
590   Записывает в LumenSceneLightingQuality значение 1
591   Записывает в LumenSceneDetail значение 1.0f
592   Записывает в LumenSceneViewDistance значение 20000.0f
593   Записывает в LumenSceneLightingUpdateSpeed значение 1
594   Записывает в LumenFinalGatherQuality значение 1
595   Записывает в LumenFinalGatherLightingUpdateSpeed значение 1
596   Записывает в LumenFinalGatherScreenTraces значение 1
597   Записывает в LumenMaxTraceDistance значение 20000.0f
598   Записывает в LumenDiffuseColorBoost значение 1.0f
599   Записывает в LumenAmbientOcclusionIntensity значение 1.0f
600   Записывает в LumenSkylightLeaking значение 0.0f
601   Записывает в LumenSkylightLeakingTint значение FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
602   Записывает в LumenFullSkylightLeakingDistance значение 1000.0f
604   Записывает в ColorGradingIntensity значение 1.0f
606   Записывает в DepthOfFieldFocalDistance значение 0
607   Записывает в DepthOfFieldFstop значение 4.0f
608   Записывает в DepthOfFieldMinFstop значение 1.2f
609   Записывает в DepthOfFieldBladeCount значение FPostProcessSettings::kDefaultDepthOfFieldBladeCount
610   Записывает в DepthOfFieldEnabled значение true
611   Записывает в DepthOfFieldSensorWidth значение 24.576f
612   Записывает в DepthOfFieldSqueezeFactor значение 1.0f
613   Записывает в DepthOfFieldDepthBlurAmount значение 1.0f
614   Записывает в DepthOfFieldDepthBlurRadius значение 0.0f
615   Записывает в DepthOfFieldUseHairDepth значение 0
616   Записывает в DepthOfFieldPetzvalBokeh значение 0
617   Записывает в DepthOfFieldPetzvalBokehFalloff значение 1.0f
618   Записывает в DepthOfFieldPetzvalExclusionBoxExtents значение FVector2f::ZeroVector
619   Записывает в DepthOfFieldPetzvalExclusionBoxRadius значение 0.0f
620   Записывает в DepthOfFieldAspectRatioScalar значение 1.0f
621   Записывает в DepthOfFieldBarrelRadius значение 5
622   Записывает в DepthOfFieldBarrelLength значение 0
623   Цикл — for (int Index = 0; Index < UE_ARRAY_COUNT(DepthOfFieldMatteBoxFlags); ++Index)
625     Записывает в DepthOfFieldMatteBoxFlags[Index] значение {}
627   Записывает в DepthOfFieldFocalRegion значение 0.0f
628   Записывает в DepthOfFieldNearTransitionRegion значение 300.0f
629   Записывает в DepthOfFieldFarTransitionRegion значение 500.0f
630   Записывает в DepthOfFieldScale значение 0.0f
631   Записывает в DepthOfFieldNearBlurSize значение 15.0f
632   Записывает в DepthOfFieldFarBlurSize значение 15.0f
633   Записывает в DepthOfFieldOcclusion значение 0.4f
634   Записывает в DepthOfFieldSkyFocusDistance значение 0.0f
636   Записывает в DepthOfFieldVignetteSize значение 200.0f
637   Записывает в LensFlareTints[0] значение FLinearColor(1.0f, 0.8f, 0.4f, 0.6f)
638   Записывает в LensFlareTints[1] значение FLinearColor(1.0f, 1.0f, 0.6f, 0.53f)
639   Записывает в LensFlareTints[2] значение FLinearColor(0.8f, 0.8f, 1.0f, 0.46f)
640   Записывает в LensFlareTints[3] значение FLinearColor(0.5f, 1.0f, 0.4f, 0.39f)
641   Записывает в LensFlareTints[4] значение FLinearColor(0.5f, 0.8f, 1.0f, 0.31f)
642   Записывает в LensFlareTints[5] значение FLinearColor(0.9f, 1.0f, 0.8f, 0.27f)
643   Записывает в LensFlareTints[6] значение FLinearColor(1.0f, 0.8f, 0.4f, 0.22f)
644   Записывает в LensFlareTints[7] значение FLinearColor(0.9f, 0.7f, 0.7f, 0.15f)
646   Записывает в MotionBlurAmount значение 0.5f
647   Записывает в MotionBlurMax значение 5.0f
648   Записывает в MotionBlurTargetFPS значение 30
649   Записывает в MotionBlurPerObjectSize значение 0.f
650   Записывает в ScreenPercentage_DEPRECATED значение 100.0f
651   Записывает в ReflectionsType_DEPRECATED значение EReflectionsType::RayTracing
653   Записывает в ReflectionMethod значение EReflectionMethod::Lumen
654   Записывает в LumenReflectionQuality значение 1
655   Записывает в LumenRayLightingMode значение ELumenRayLightingModeOverride::Default
656   Записывает в LumenReflectionsScreenTraces значение 1
657   Записывает в LumenFrontLayerTranslucencyReflections значение false
658   Записывает в LumenMaxRoughnessToTraceReflections значение 0.4f
659   Записывает в LumenMaxReflectionBounces значение 1
661   Записывает в LumenMaxRefractionBounces значение 0
663   Записывает в ScreenSpaceReflectionIntensity значение 100.0f
664   Записывает в ScreenSpaceReflectionQuality значение 50.0f
665   Записывает в ScreenSpaceReflectionMaxRoughness значение 0.6f
667   Записывает в TranslucencyType значение ETranslucencyType::Raster
668   Записывает в RayTracingTranslucencyMaxRoughness значение 0.6f
669   Записывает в RayTracingTranslucencyRefractionRays значение 3
670   Записывает в RayTracingTranslucencySamplesPerPixel значение 1
671   Записывает в RayTracingTranslucencyShadows значение EReflectedAndRefractedRayTracedShadows::Hard_shadows
672   Записывает в RayTracingTranslucencyRefraction значение 1
673   Записывает в RayTracingTranslucencyMaxPrimaryHitEvents значение 4
674   Записывает в RayTracingTranslucencyMaxSecondaryHitEvents значение 2
675   Записывает в RayTracingTranslucencyUseRayTracedRefraction значение 0
677   Записывает в PathTracingMaxBounces значение 32
678   Записывает в PathTracingSamplesPerPixel значение 2048
679   Записывает в PathTracingMaxPathIntensity значение 24.0f
680   Записывает в PathTracingEnableEmissiveMaterials значение 1
681   Записывает в PathTracingEnableReferenceDOF значение 0
682   Записывает в PathTracingEnableReferenceAtmosphere значение 0
683   Записывает в PathTracingEnableDenoiser значение 1
685   Записывает в PathTracingIncludeEmissive значение 1
686   Записывает в PathTracingIncludeDiffuse значение 1
687   Записывает в PathTracingIncludeIndirectDiffuse значение 1
688   Записывает в PathTracingIncludeSpecular значение 1
689   Записывает в PathTracingIncludeIndirectSpecular значение 1
690   Записывает в PathTracingIncludeVolume значение 1
691   Записывает в PathTracingIncludeIndirectVolume значение 1
693   Записывает в bMobileHQGaussian значение false
695   Записывает в UserFlags значение 0
697   Ветка препроцессора — #if DO_CHECK && WITH_EDITOR
698     Объявляет — static bool bCheckedMembers = false;
699     Если (!bCheckedMembers)
701       Записывает в bCheckedMembers значение true
702       Вызывает DoPostProcessSettingsSanityCheck()
```

<a id="sym-1349284"></a>

## FPostProcessSettings::Serialize

Source/Runtime/Engine/Private/Scene.cpp, строка 709 · function

```
bool FPostProcessSettings::Serialize(FArchive & Ar)
```

AST · строки 709–717

```
711 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
712 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
713 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
716 Возвращает false
```

<a id="sym-1349285"></a>

## CalculateEyeAdaptationExposureVersionUpdate

Source/Runtime/Engine/Private/Scene.cpp, строка 721 · function

```
float CalculateEyeAdaptationExposureVersionUpdate(const FPostProcessSettings & Settings,const bool bExtendedLuminanceRange)
```

AST · строки 721–809

```
723 Объявляет — float ExtraExposureCompensation = 0.0f;
726 Объявляет — const float CurrLuminanceMax = 1.0f;
727 Объявляет — const float PrevLuminanceMax = bExtendedLuminanceRange ? 1.2f : 1.0f;
743 Если (Settings.AutoExposureMinBrightness >= Settings.AutoExposureMaxBrightness)
747 Иначе
749   Если (Settings.AutoExposureMethod == EAutoExposureMethod::AEM_Basic)
751     Если (bExtendedLuminanceRange)
754       Обновляет ExtraExposureCompensation операцией += с FMath::Log2(18.0f / Settings.AutoExposureCalibrationConstant_DEPRECATED)
756     Иначе
759       Обновляет ExtraExposureCompensation операцией += с FMath::Log2(18 / FMath::Max(16.0f, Settings.AutoExposureCalibrationConstant_DEPRECATED))
762   Иначе
762     Если (Settings.AutoExposureMethod == EAutoExposureMethod::AEM_Histogram)
764       Если (bExtendedLuminanceRange)
770         Если (Settings.AutoExposureMinBrightness < Settings.AutoExposureMaxBrightness)
775           Объявляет — const float Average = ((Settings.AutoExposureLowPercent + Settings.AutoExposureHighPercent) * .5f);
776           Объявляет — const float X0 = 50.00f;
777           Объявляет — const float X1 = 89.15f;
778           Объявляет — const float Y0 = 1.0f;
779           Объявляет — const float Y1 = 1.5f;
784           Объявляет — const float T = (Average - X0) / (X1 - X0);
785           Обновляет ExtraExposureCompensation операцией += с FMath::Lerp(Y0, Y1, T)
787         Иначе
792       Иначе
798     Иначе
806 Обновляет ExtraExposureCompensation операцией += с FMath::Log2(PrevLuminanceMax/ CurrLuminanceMax)
808 Возвращает ExtraExposureCompensation
```

<a id="sym-1349286"></a>

## FPostProcessSettings::PostSerialize

Source/Runtime/Engine/Private/Scene.cpp, строка 811 · function

```
void FPostProcessSettings::PostSerialize(const FArchive & Ar)
```

AST · строки 811–980

```
813 Если (Ar.IsLoading())
815   Объявляет — const int32 RenderingObjectVersion = Ar.CustomVer(FRenderingObjectVersion::GUID);
816   Объявляет — const int32 ReleaseObjectVersion = Ar.CustomVer(FReleaseObjectVersion::GUID);
818   Если (RenderingObjectVersion < FRenderingObjectVersion::DiaphragmDOFOnlyForDeferredShadingRenderer)
821     Вызывает check(ReleaseObjectVersion < FReleaseObjectVersion::FocalDistanceDisablesDOF)
824     Если (DepthOfFieldFocalDistance == 0.0f && DepthOfFieldMethod_DEPRECATED == DOFM_CircleDOF)
826       Записывает в DepthOfFieldFocalDistance значение 1000.0f
828     Иначе
828       Если (DepthOfFieldMethod_DEPRECATED != DOFM_CircleDOF)
832         Записывает в DepthOfFieldFocalDistance значение 0.0f
836     Если (DepthOfFieldMethod_DEPRECATED != DOFM_Gaussian)
838       Записывает в DepthOfFieldScale значение 0.0f
841   Иначе
841     Если (ReleaseObjectVersion < FReleaseObjectVersion::FocalDistanceDisablesDOF)
844       Записывает в DepthOfFieldFocalDistance значение 0.0f
847   Если (RenderingObjectVersion < FRenderingObjectVersion::AutoExposureChanges)
850     Записывает в AutoExposureBiasBackup значение AutoExposureBias
853     Объявляет — const bool bIsAnyNonDefault = bOverride_AutoExposureBias || bOverride_AutoExposureLowPercent || bOverride_AutoExposureHighPercent || bOverride_AutoExposureBiasCurve || bOverride_AutoExposureMethod || bOverride_AutoExposureMinBrightness || bOverride_AutoExposureMaxBrightness;
862     Если (bIsAnyNonDefault)
864       Объявляет — static const auto VarDefaultAutoExposureExtendDefaultLuminanceRange = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultFeature.AutoExposure.ExtendDefaultLuminanceRange"));
865       Объявляет — bool bExtendedLuminanceRange = (VarDefaultAutoExposureExtendDefaultLuminanceRange->GetValueOnAnyThread() == 1);
867       Объявляет — const float ExtraAutoExposureBias = CalculateEyeAdaptationExposureVersionUpdate(*this, bExtendedLuminanceRange);
869       Обновляет AutoExposureBias операцией += с ExtraAutoExposureBias
873   Если (RenderingObjectVersion < FRenderingObjectVersion::AutoExposureForceOverrideBiasFlag)
876     Записывает в bOverride_AutoExposureBiasBackup значение bOverride_AutoExposureBias
879     Объявляет — const bool bIsAnyNonDefault = bOverride_AutoExposureBias || bOverride_AutoExposureLowPercent || bOverride_AutoExposureHighPercent || bOverride_AutoExposureBiasCurve || bOverride_AutoExposureMethod || bOverride_AutoExposureMinBrightness || bOverride_AutoExposureMaxBrightness;
889     Если (bIsAnyNonDefault)
891       Записывает в bOverride_AutoExposureBias значение true
895   Если (RenderingObjectVersion < FRenderingObjectVersion::AutoExposureDefaultFix)
910     Объявляет — const bool bIsAnyNonDefault = bOverride_AutoExposureBias || bOverride_AutoExposureLowPercent || bOverride_AutoExposureHighPercent || bOverride_AutoExposureBiasCurve || bOverride_AutoExposureMethod || bOverride_AutoExposureMinBrightness || bOverride_AutoExposureMaxBrightness;
918     Если (bIsAnyNonDefault)
920       Объявляет — static const auto VarDefaultAutoExposureExtendDefaultLuminanceRange = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultFeature.AutoExposure.ExtendDefaultLuminanceRange"));
921       Объявляет — bool bExtendedLuminanceRange = (VarDefaultAutoExposureExtendDefaultLuminanceRange->GetValueOnAnyThread() == 1);
923       Объявляет — const float ExtraAutoExposureBias = CalculateEyeAdaptationExposureVersionUpdate(*this, bExtendedLuminanceRange);
925       Объявляет — static const auto VarDefaultAutoExposureBias = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.DefaultFeature.AutoExposure.Bias"));
926       Объявляет — const float BaseAutoExposureBias = VarDefaultAutoExposureBias->GetValueOnAnyThread();
934       Если (!bOverride_AutoExposureBiasBackup && bOverride_AutoExposureBias && (AutoExposureBiasBackup == 0.0f || AutoExposureBiasBackup == BaseAutoExposureBias) && AutoExposureBias != 0.0f)
940         Записывает в AutoExposureBias значение ExtraAutoExposureBias
945   Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::ReflectionMethodEnum)
947     Если (bOverride_ReflectionsType_DEPRECATED)
949       Записывает в bOverride_ReflectionMethod значение true
951       Если (ReflectionsType_DEPRECATED == EReflectionsType::ScreenSpace)
953         Записывает в ReflectionMethod значение EReflectionMethod::ScreenSpace
960   Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::ConvolutionBloomIntensity)
962     Если (BloomMethod == BM_FFT && BloomIntensity > 0.0)
964       Записывает в BloomIntensity значение 1.0f
969   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::LumenRayLightingModeOverrideEnum)
971     Если (bOverride_LumenRayLightingMode)
973       Если (LumenRayLightingMode == ELumenRayLightingModeOverride::HitLighting)
975         Записывает в LumenRayLightingMode значение ELumenRayLightingModeOverride::HitLightingForReflections
```

<a id="sym-1349287"></a>

## FPostProcessSettings::GetDefault

Source/Runtime/Engine/Private/Scene.cpp, строка 983 · function

```
const FPostProcessSettings & FPostProcessSettings::GetDefault()
```

Границы Ctags · строки 983–988

```
985 Объявляет — static const FPostProcessSettings DefaultSettings;
987 Возвращает DefaultSettings
```

<a id="sym-1349288"></a>

## UScene::UScene

Source/Runtime/Engine/Private/Scene.cpp, строка 990 · function

```
UScene::UScene(const FObjectInitializer & ObjectInitializer)
```

AST · строки 990–993

```
991 Инициализирует — : Super(ObjectInitializer)
992 Пустое тело функции.
```

<a id="sym-1349289"></a>

## FSceneInterface::IPrimitiveTransformUpdater::SetInstanceTLS

Source/Runtime/Engine/Private/SceneInterface.cpp, строка 10 · function

```
FSceneInterface::IPrimitiveTransformUpdater * FSceneInterface::IPrimitiveTransformUpdater::SetInstanceTLS(IPrimitiveTransformUpdater * Instance)
```

Границы Ctags · строки 10–15

```
12 Объявляет — IPrimitiveTransformUpdater* PreviousInstance = PrimitiveTransformUpdaterInstanceTLS;
13 Записывает в PrimitiveTransformUpdaterInstanceTLS значение Instance
14 Возвращает PreviousInstance
```

<a id="sym-1349290"></a>

## FSceneInterface::IPrimitiveTransformUpdater::GetInstanceTLS

Source/Runtime/Engine/Private/SceneInterface.cpp, строка 17 · function

```
FSceneInterface::IPrimitiveTransformUpdater * FSceneInterface::IPrimitiveTransformUpdater::GetInstanceTLS()
```

Границы Ctags · строки 17–20

```
19 Возвращает PrimitiveTransformUpdaterInstanceTLS
```

<a id="sym-1349291"></a>

## FSceneInterface::FSceneInterface

Source/Runtime/Engine/Private/SceneInterface.cpp, строка 22 · function

```
FSceneInterface::FSceneInterface(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 22–26

```
23 Инициализирует — : FeatureLevel(InFeatureLevel) , ShaderPlatform(GShaderPlatformForFeatureLevel[InFeatureLevel])
25 Пустое тело функции.
```

<a id="sym-1349292"></a>

## FSceneInterface::UpdateAllPrimitiveSceneInfos

Source/Runtime/Engine/Private/SceneInterface.cpp, строка 28 · function

```
void FSceneInterface::UpdateAllPrimitiveSceneInfos(FRHICommandListImmediate & RHICmdList)
```

AST · строки 28–33

```
30 Объявляет — FRDGBuilder GraphBuilder(RHICmdList, FRDGEventName(TEXT("UpdateAllPrimitiveSceneInfos")));
31 Вызывает UpdateAllPrimitiveSceneInfos(GraphBuilder)
32 Вызывает GraphBuilder.Execute()
```

<a id="sym-1349293"></a>

## FSceneInterface::GetShadingPath

Source/Runtime/Engine/Private/SceneInterface.cpp, строка 36 · function

```
EShadingPath FSceneInterface::GetShadingPath(ERHIFeatureLevel::Type InFeatureLevel)
```

Возвращает результат GetFeatureLevelShadingPath с аргументами InFeatureLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает GetFeatureLevelShadingPath(InFeatureLevel)
```

<a id="sym-1349294"></a>

## AreCompressedTransformsSupported

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 41 · function

```
bool AreCompressedTransformsSupported()
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportSceneDataCompressedTransforms с аргументами GMaxRHIShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает FDataDrivenShaderPlatformInfo::GetSupportSceneDataCompressedTransforms(GMaxRHIShaderPlatform)
```

<a id="sym-1349295"></a>

## DoesPlatformSupportDistanceFields

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 46 · function

```
bool DoesPlatformSupportDistanceFields(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsDistanceFields с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsDistanceFields(Platform)
```

<a id="sym-1349296"></a>

## DoesPlatformSupportDistanceFieldShadowing

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 51 · function

```
bool DoesPlatformSupportDistanceFieldShadowing(EShaderPlatform Platform)
```

Возвращает результат DoesPlatformSupportDistanceFields с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает DoesPlatformSupportDistanceFields(Platform)
```

<a id="sym-1349297"></a>

## DoesPlatformSupportDistanceFieldAO

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 56 · function

```
bool DoesPlatformSupportDistanceFieldAO(EShaderPlatform Platform)
```

AST · строки 56–59

```
58 Возвращает DoesPlatformSupportDistanceFields(Platform) && (!IsMobilePlatform(Platform) || IsMobileDistanceFieldAOEnabled(Platform))
```

<a id="sym-1349298"></a>

## DoesProjectSupportDistanceFields

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 61 · function

```
bool DoesProjectSupportDistanceFields()
```

AST · строки 61–69

```
63 Объявляет — static const auto CVarGenerateDF = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.GenerateMeshDistanceFields"));
64 Объявляет — static const auto CVarDFIfNoHWRT = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DistanceFields.SupportEvenIfHardwareRayTracingSupported"));
66 Возвращает DoesPlatformSupportDistanceFields(GMaxRHIShaderPlatform) && CVarGenerateDF->GetValueOnAnyThread() != 0 && (CVarDFIfNoHWRT->GetValueOnAnyThread() != 0 || !IsRayTracingAllowed())
```

<a id="sym-1349299"></a>

## ShouldAllPrimitivesHaveDistanceField

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 71 · function

```
bool ShouldAllPrimitivesHaveDistanceField(EShaderPlatform ShaderPlatform)
```

AST · строки 71–76

```
73 Возвращает (DoesPlatformSupportDistanceFieldAO(ShaderPlatform) || DoesPlatformSupportDistanceFieldShadowing(ShaderPlatform)) && IsUsingDistanceFields(ShaderPlatform) && DoesProjectSupportDistanceFields()
```

<a id="sym-1349300"></a>

## ShouldCompileDistanceFieldShaders

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 78 · function

```
bool ShouldCompileDistanceFieldShaders(EShaderPlatform ShaderPlatform)
```

AST · строки 78–85

```
80 Объявляет — static const auto CVarGenerateDF = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.GenerateMeshDistanceFields"));
82 Возвращает DoesPlatformSupportDistanceFields(ShaderPlatform) && IsUsingDistanceFields(ShaderPlatform) && CVarGenerateDF->GetValueOnAnyThread() != 0
```

<a id="sym-1349301"></a>

## ShouldCompileDistanceFieldAOShaders

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 87 · function

```
bool ShouldCompileDistanceFieldAOShaders(EShaderPlatform ShaderPlatform)
```

AST · строки 87–91

```
89 Возвращает ShouldCompileDistanceFieldShaders(ShaderPlatform) && DoesPlatformSupportDistanceFieldAO(ShaderPlatform)
```

<a id="sym-1349302"></a>

## FTemporalLODState::GetTemporalLODTransition

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 93 · function

```
float FTemporalLODState::GetTemporalLODTransition(float LastRenderTime) const
```

AST · строки 93–106

```
95 Если (GDebugLODDitherSpeed > 0.0f)
97   Возвращает FMath::Frac(LastRenderTime * GDebugLODDitherSpeed)
100 Если (TemporalLODLag == 0.0)
102   Возвращает 0.0f
105 Возвращает FMath::Clamp((LastRenderTime - TemporalLODLag - TemporalLODTime[0]) / (TemporalLODTime[1] - TemporalLODTime[0]), 0.0f, 1.0f)
```

<a id="sym-1349303"></a>

## FTemporalLODState::UpdateTemporalLODTransition

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 108 · function

```
void FTemporalLODState::UpdateTemporalLODTransition(const FSceneView & View,float LastRenderTime)
```

AST · строки 108–138

```
110 Объявляет — bool bOk = false;
111 Если (!View.bDisableDistanceBasedFadeTransitions)
113   Записывает в bOk значение true
114   Записывает в TemporalLODLag значение CVarLODTemporalLag.GetValueOnRenderThread()
115   Если (TemporalLODTime[1] < LastRenderTime - TemporalLODLag)
117     Если (TemporalLODTime[0] < TemporalLODTime[1])
119       Записывает в TemporalLODViewOrigin[0] значение TemporalLODViewOrigin[1]
120       Записывает в TemporalLODTime[0] значение TemporalLODTime[1]
122     Записывает в TemporalLODViewOrigin[1] значение View.ViewMatrices.GetViewOrigin()
123     Записывает в TemporalLODTime[1] значение LastRenderTime
124     Если (TemporalLODTime[1] <= TemporalLODTime[0])
126       Записывает в bOk значение false
130 Если (!bOk)
132   Записывает в TemporalLODViewOrigin[0] значение View.ViewMatrices.GetViewOrigin()
133   Записывает в TemporalLODViewOrigin[1] значение View.ViewMatrices.GetViewOrigin()
134   Записывает в TemporalLODTime[0] значение LastRenderTime
135   Записывает в TemporalLODTime[1] значение LastRenderTime
136   Записывает в TemporalLODLag значение 0.0f
```

<a id="sym-1349304"></a>

## IMPLEMENT_STATIC_UNIFORM_BUFFER_SLOT

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 140 · prototype

```
IMPLEMENT_STATIC_UNIFORM_BUFFER_SLOT(WorkingColorSpace)
```

[Одноимённые определения макроса](macros.md#macro-676)

<a id="sym-1349305"></a>

## FDefaultWorkingColorSpaceUniformBuffer::Update

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 143 · function

```
void FDefaultWorkingColorSpaceUniformBuffer::Update(FRHICommandListBase & RHICmdList,const UE::Color::FColorSpace & InColorSpace)
```

AST · строки 143–163

```
145 Объявляет — using namespace UE::Color;
147 Объявляет — const FVector2d& White = InColorSpace.GetWhiteChromaticity();
148 Объявляет — const FVector2d ACES_D60 = GetWhitePoint(EWhitePoint::ACES_D60);
150 Объявляет — FWorkingColorSpaceShaderParameters Parameters;
151 Записывает в Parameters.ToXYZ значение Transpose<float>(InColorSpace.GetRgbToXYZ())
152 Записывает в Parameters.FromXYZ значение Transpose<float>(InColorSpace.GetXYZToRgb())
154 Записывает в Parameters.ToAP1 значение Transpose<float>(FColorSpaceTransform(InColorSpace, FColorSpace(EColorSpace::ACESAP1)))
155 Записывает в Parameters.FromAP1 значение Parameters.ToAP1.Inverse()
157 Записывает в Parameters.ToAP0 значение Transpose<float>(FColorSpaceTransform(InColorSpace, FColorSpace(EColorSpace::ACESAP0)))
158 Записывает в Parameters.FromAP0 значение Parameters.ToAP0.Inverse()
160 Записывает в Parameters.bIsSRGB значение InColorSpace.IsSRGB()
162 Вызывает SetContents(RHICmdList, Parameters)
```

<a id="sym-1349306"></a>

## FSimpleElementCollector::FSimpleElementCollector

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 168 · function

```
FSimpleElementCollector::FSimpleElementCollector()
```

AST · строки 168–170

```
168 Инициализирует — : FPrimitiveDrawInterface(nullptr)
170 Пустое тело функции.
```

<a id="sym-1349307"></a>

## FSimpleElementCollector::~FSimpleElementCollector

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 172 · function

```
FSimpleElementCollector::~FSimpleElementCollector()
```

AST · строки 172–180

```
175 Цикл — for(int32 ResourceIndex = 0;ResourceIndex < DynamicResources.Num();ResourceIndex++)
178   Вызывает DynamicResources[ResourceIndex]->ReleasePrimitiveResource()
```

<a id="sym-1349308"></a>

## FSimpleElementCollector::SetHitProxy

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 182 · function

```
void FSimpleElementCollector::SetHitProxy(HHitProxy * HitProxy)
```

AST · строки 182–192

```
184 Если (HitProxy)
186   Записывает в HitProxyId значение HitProxy->Id
188 Иначе
190   Записывает в HitProxyId значение FHitProxyId()
```

<a id="sym-1349309"></a>

## FSimpleElementCollector::DrawSprite

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 194 · function

```
void FSimpleElementCollector::DrawSprite(const FVector & Position,float SizeX,float SizeY,const FTexture * Sprite,const FLinearColor & Color,uint8 DepthPriorityGroup,float U,float UL,float V,float VL,uint8 BlendMode,float OpacityMaskRefVal)
```

AST · строки 194–225

```
209 Объявляет — FBatchedElements& Elements = DepthPriorityGroup == SDPG_World ? BatchedElements : TopBatchedElements;
211 Вызывает Elements.AddSprite( Position, SizeX, SizeY, Sprite, Color, HitProxyId, U, UL, V, VL, BlendMode, OpacityMaskRefVal )
```

<a id="sym-1349310"></a>

## FSimpleElementCollector::DrawLine

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 227 · function

```
void FSimpleElementCollector::DrawLine(const FVector & Start,const FVector & End,const FLinearColor & Color,uint8 DepthPriorityGroup,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 227–248

```
237 Объявляет — FBatchedElements& Elements = DepthPriorityGroup == SDPG_World ? BatchedElements : TopBatchedElements;
239 Вызывает Elements.AddLine( Start, End, Color, HitProxyId, Thickness, DepthBias, bScreenSpace )
```

<a id="sym-1349311"></a>

## FSimpleElementCollector::DrawTranslucentLine

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 251 · function

```
void FSimpleElementCollector::DrawTranslucentLine(const FVector & Start,const FVector & End,const FLinearColor & Color,uint8 DepthPriorityGroup,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 251–272

```
261 Объявляет — FBatchedElements& Elements = DepthPriorityGroup == SDPG_World ? BatchedElements : TopBatchedElements;
263 Вызывает Elements.AddTranslucentLine( Start, End, Color, HitProxyId, Thickness, DepthBias, bScreenSpace )
```

<a id="sym-1349312"></a>

## FSimpleElementCollector::DrawPoint

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 275 · function

```
void FSimpleElementCollector::DrawPoint(const FVector & Position,const FLinearColor & Color,float PointSize,uint8 DepthPriorityGroup)
```

AST · строки 275–290

```
282 Объявляет — FBatchedElements& Elements = DepthPriorityGroup == SDPG_World ? BatchedElements : TopBatchedElements;
284 Вызывает Elements.AddPoint( Position, PointSize, Color, HitProxyId )
```

<a id="sym-1349313"></a>

## FDynamicPrimitiveResource::InitPrimitiveResource

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 292 · function

```
void FDynamicPrimitiveResource::InitPrimitiveResource()
```

AST · строки 292–295

```
294 Вызывает InitPrimitiveResource(FRHICommandListImmediate::Get())
```

<a id="sym-1349314"></a>

## FSimpleElementCollector::RegisterDynamicResource

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 297 · function

```
void FSimpleElementCollector::RegisterDynamicResource(FDynamicPrimitiveResource * DynamicResource)
```

AST · строки 297–304

```
300 Вызывает DynamicResources.Add(DynamicResource)
303 Вызывает DynamicResource->InitPrimitiveResource(FRHICommandListImmediate::Get())
```

<a id="sym-1349315"></a>

## FSimpleElementCollector::DrawBatchedElements

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 306 · function

```
void FSimpleElementCollector::DrawBatchedElements(FRHICommandList & RHICmdList,const FMeshPassProcessorRenderState & DrawRenderState,const FSceneView & InView,EBlendModeFilter::Type Filter,ESceneDepthPriorityGroup DepthPriorityGroup,uint32 NumInstances) const
```

AST · строки 306–321

```
308 Объявляет — const FBatchedElements& Elements = DepthPriorityGroup == SDPG_World ? BatchedElements : TopBatchedElements;
311 Вызывает Elements.Draw( RHICmdList, DrawRenderState, InView.GetFeatureLevel(), InView, InView.Family->EngineShowFlags.HitProxies, 1.0f, Filter, NumInstances )
```

<a id="sym-1349316"></a>

## FSimpleElementCollector::AddAllocationInfo

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 323 · function

```
void FSimpleElementCollector::AddAllocationInfo(FAllocationInfo & AllocationInfo) const
```

AST · строки 323–328

```
325 Вызывает BatchedElements.AddAllocationInfo(AllocationInfo.BatchedElements)
326 Вызывает TopBatchedElements.AddAllocationInfo(AllocationInfo.TopBatchedElements)
327 Обновляет AllocationInfo.NumDynamicResources операцией += с DynamicResources.Num()
```

<a id="sym-1349317"></a>

## FSimpleElementCollector::Reserve

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 330 · function

```
void FSimpleElementCollector::Reserve(const FAllocationInfo & AllocationInfo)
```

AST · строки 330–335

```
332 Вызывает BatchedElements.Reserve(AllocationInfo.BatchedElements)
333 Вызывает TopBatchedElements.Reserve(AllocationInfo.TopBatchedElements)
334 Вызывает DynamicResources.Reserve(AllocationInfo.NumDynamicResources)
```

<a id="sym-1349318"></a>

## FSimpleElementCollector::Append

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 337 · function

```
void FSimpleElementCollector::Append(FSimpleElementCollector & Other)
```

AST · строки 337–343

```
339 Вызывает BatchedElements.Append(Other.BatchedElements)
340 Вызывает TopBatchedElements.Append(Other.TopBatchedElements)
341 Вызывает DynamicResources.Append(Other.DynamicResources)
342 Вызывает Other.DynamicResources.Empty()
```

<a id="sym-1349319"></a>

## FMeshBatchAndRelevance::FMeshBatchAndRelevance

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 345 · function

```
FMeshBatchAndRelevance::FMeshBatchAndRelevance(const FMeshBatch & InMesh,const FPrimitiveSceneProxy * InPrimitiveSceneProxy,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 345–362

```
345 Инициализирует — : Mesh(&InMesh), PrimitiveSceneProxy(InPrimitiveSceneProxy)
349 Если (InMesh.MaterialRenderProxy)
351   Объявляет — const FMaterial& Material = InMesh.MaterialRenderProxy->GetIncompleteMaterialWithFallback(FeatureLevel);
352   Записывает в bHasOpaqueMaterial значение IsOpaqueBlendMode(Material)
353   Записывает в bHasMaskedMaterial значение IsMaskedBlendMode(Material)
355 Иначе
357   Записывает в bHasOpaqueMaterial значение false
358   Записывает в bHasMaskedMaterial значение false
361 Записывает в bRenderInMainPass значение PrimitiveSceneProxy ? PrimitiveSceneProxy->ShouldRenderInMainPass() : false
```

<a id="sym-1349320"></a>

## FRayTracingInstanceCollector::FRayTracingInstanceCollector

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 366 · function

```
FRayTracingInstanceCollector::FRayTracingInstanceCollector(ERHIFeatureLevel::Type InFeatureLevel,FSceneRenderingBulkObjectAllocator & InBulkAllocator,bool bInTrackReferencedGeometry)
```

AST · строки 366–373

```
370 Инициализирует — : FMeshElementCollector(InFeatureLevel, InBulkAllocator, FMeshElementCollector::ECommitFlags::DeferAll) , bTrackReferencedGeometry(bInTrackReferencedGeometry)
372 Пустое тело функции.
```

<a id="sym-1349321"></a>

## FRayTracingInstanceCollector::AddViewMeshArrays

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 375 · function

```
void FRayTracingInstanceCollector::AddViewMeshArrays(const FSceneView * InView,FGPUScenePrimitiveCollector * DynamicPrimitiveCollector)
```

AST с фрагментами · строки 375–391

```
379 Вызывает Views.Add(InView)
380 Вызывает RDGPooledBuffers.Add({})
382 Вызывает FMeshElementCollector::AddViewMeshArrays( InView, nullptr, nullptr, DynamicPrimitiveCollector #if UE_ENABLE_DEBUG_DRAWING , nullptr #endif )
```

<a id="sym-1349322"></a>

## FRayTracingInstanceCollector::SetVisibilityMap

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 393 · function

```
void FRayTracingInstanceCollector::SetVisibilityMap(uint32 InVisibilityMap)
```

Выполняет присваивание VisibilityMap из InVisibilityMap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 393–396

```
395 Записывает в VisibilityMap значение InVisibilityMap
```

<a id="sym-1349323"></a>

## FRayTracingInstanceCollector::AddRayTracingInstance

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 398 · function

```
void FRayTracingInstanceCollector::AddRayTracingInstance(FRayTracingInstance Instance)
```

AST · строки 398–401

```
400 Вызывает AddRayTracingInstance(0, MoveTemp(Instance))
```

<a id="sym-1349324"></a>

## FRayTracingInstanceCollector::AddRayTracingInstance

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 403 · function

```
void FRayTracingInstanceCollector::AddRayTracingInstance(int32 ViewIndex,FRayTracingInstance Instance)
```

AST · строки 403–410

```
405 Объявляет — FRayTracingInstanceAndViewIndex Tmp;
406 Записывает в Tmp.Instance значение MoveTemp(Instance)
407 Записывает в Tmp.ViewIndex значение ViewIndex
409 Вызывает RayTracingInstances.AddElement(MoveTemp(Tmp))
```

<a id="sym-1349325"></a>

## FRayTracingInstanceCollector::AddReferencedGeometry

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 412 · function

```
void FRayTracingInstanceCollector::AddReferencedGeometry(RayTracing::FGeometryHandle Geometry)
```

AST · строки 412–418

```
414 Если (bTrackReferencedGeometry)
416   Вызывает ReferencedGeometries.Add(Geometry)
```

<a id="sym-1349326"></a>

## FRayTracingInstanceCollector::AddReferencedGeometryGroup

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 420 · function

```
void FRayTracingInstanceCollector::AddReferencedGeometryGroup(RayTracing::FGeometryGroupHandle GeometryGroup)
```

AST · строки 420–426

```
422 Если (bTrackReferencedGeometry)
424   Вызывает ReferencedGeometryGroups.Add(GeometryGroup)
```

<a id="sym-1349327"></a>

## FRayTracingInstanceCollector::AddReferencedGeometryGroupForDynamicUpdate

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 428 · function

```
void FRayTracingInstanceCollector::AddReferencedGeometryGroupForDynamicUpdate(RayTracing::FGeometryGroupHandle GeometryGroup)
```

AST · строки 428–434

```
430 Если (bTrackReferencedGeometry)
432   Вызывает ReferencedGeometryGroupsForDynamicUpdate.Add(GeometryGroup)
```

<a id="sym-1349328"></a>

## FRayTracingInstanceCollector::AddRayTracingGeometryUpdate

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 436 · function

```
void FRayTracingInstanceCollector::AddRayTracingGeometryUpdate(FRayTracingDynamicGeometryUpdateParams Params)
```

AST · строки 436–439

```
438 Вызывает AddRayTracingGeometryUpdate(0, MoveTemp(Params))
```

<a id="sym-1349329"></a>

## FRayTracingInstanceCollector::AddRayTracingGeometryUpdate

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 441 · function

```
void FRayTracingInstanceCollector::AddRayTracingGeometryUpdate(int32 ViewIndex,FRayTracingDynamicGeometryUpdateParams Params)
```

AST · строки 441–448

```
443 Объявляет — FRayTracingDynamicGeometryUpdateRequest UpdateRequest;
444 Записывает в UpdateRequest.Params значение MoveTemp(Params)
445 Записывает в UpdateRequest.ViewIndex значение ViewIndex
447 Вызывает RayTracingGeometriesToUpdate.AddElement(MoveTemp(UpdateRequest))
```

<a id="sym-1349330"></a>

## FMeshElementCollector::FMeshElementCollector

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 452 · function

```
FMeshElementCollector::FMeshElementCollector(ERHIFeatureLevel::Type InFeatureLevel,FSceneRenderingBulkObjectAllocator & InBulkAllocator,ECommitFlags InCommitFlags)
```

AST · строки 452–460

```
452 Инициализирует — : OneFrameResources(InBulkAllocator), PrimitiveSceneProxy(NULL), DynamicReadBuffer(nullptr), FeatureLevel(InFeatureLevel), CommitFlags(InCommitFlags), bUseGPUScene(UseGPUScene(GShaderPlatformForFeatureLevel[FeatureLevel]))
459 Пустое тело функции.
```

<a id="sym-1349331"></a>

## FMeshElementCollector::~FMeshElementCollector

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 462 · function

```
FMeshElementCollector::~FMeshElementCollector()
```

AST · строки 462–469

```
464 Перебор — for (FMaterialRenderProxy* Proxy : MaterialProxiesToDelete)
466   Операция — delete Proxy
468 Вызывает MaterialProxiesToDelete.Empty()
```

<a id="sym-1349332"></a>

## FMeshElementCollector::RegisterOneFrameMaterialProxy

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 471 · function

```
void FMeshElementCollector::RegisterOneFrameMaterialProxy(FMaterialRenderProxy * Proxy)
```

AST · строки 471–476

```
473 Вызывает check(Proxy)
474 Вызывает Proxy->MarkTransient()
475 Вызывает MaterialProxiesToDelete.Add(Proxy)
```

<a id="sym-1349333"></a>

## FMeshElementCollector::GetPDI

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 478 · function

```
FPrimitiveDrawInterface * FMeshElementCollector::GetPDI(int32 ViewIndex)
```

Возвращает результат индексирования SimpleElementCollectors значением ViewIndex. Проверка допустимости индекса внутри оператора [] зависит от типа SimpleElementCollectors.

AST · строки 478–481

```
480 Возвращает SimpleElementCollectors[ViewIndex]
```

<a id="sym-1349334"></a>

## FMeshElementCollector::GetDebugPDI

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 484 · function

```
FPrimitiveDrawInterface * FMeshElementCollector::GetDebugPDI(int32 ViewIndex)
```

Возвращает результат индексирования DebugSimpleElementCollectors значением ViewIndex. Проверка допустимости индекса внутри оператора [] зависит от типа DebugSimpleElementCollectors.

AST · строки 484–487

```
486 Возвращает DebugSimpleElementCollectors[ViewIndex]
```

<a id="sym-1349335"></a>

## FMeshElementCollector::SetPrimitive

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 490 · function

```
void FMeshElementCollector::SetPrimitive(const FPrimitiveSceneProxy * InPrimitiveSceneProxy,const FHitProxyId & DefaultHitProxyId)
```

AST · строки 490–514

```
492 Вызывает check(InPrimitiveSceneProxy)
493 Записывает в PrimitiveSceneProxy значение InPrimitiveSceneProxy
495 Цикл — for (int32 ViewIndex = 0; ViewIndex < SimpleElementCollectors.Num(); ViewIndex++)
497   Если (SimpleElementCollectors[ViewIndex])
499     Записывает в SimpleElementCollectors[ViewIndex]->HitProxyId значение DefaultHitProxyId
503 Цикл — for (int32 ViewIndex = 0; ViewIndex < MeshIdInPrimitivePerView.Num(); ++ViewIndex)
505   Записывает в MeshIdInPrimitivePerView[ViewIndex] значение 0
508 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
509   Цикл — for (int32 ViewIndex = 0; ViewIndex < DebugSimpleElementCollectors.Num(); ViewIndex++)
511     Записывает в DebugSimpleElementCollectors[ViewIndex]->HitProxyId значение DefaultHitProxyId
```

<a id="sym-1349336"></a>

## FMeshElementCollector::Start

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 516 · function

```
void FMeshElementCollector::Start(FRHICommandList & InRHICmdList,FGlobalDynamicVertexBuffer & InDynamicVertexBuffer,FGlobalDynamicIndexBuffer & InDynamicIndexBuffer,FGlobalDynamicReadBuffer & InDynamicReadBuffer)
```

AST · строки 516–527

```
522 Вызывает check(!RHICmdList)
523 Записывает в RHICmdList значение &InRHICmdList
524 Записывает в DynamicVertexBuffer значение &InDynamicVertexBuffer
525 Записывает в DynamicIndexBuffer значение &InDynamicIndexBuffer
526 Записывает в DynamicReadBuffer значение &InDynamicReadBuffer
```

<a id="sym-1349337"></a>

## FMeshElementCollector::AddViewMeshArrays

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 529 · function

```
void FMeshElementCollector::AddViewMeshArrays(const FSceneView * InView,TArray<FMeshBatchAndRelevance,SceneRenderingAllocator> * ViewMeshes,FSimpleElementCollector * ViewSimpleElementCollector,FGPUScenePrimitiveCollector * DynamicPrimitiveCollector,FSimpleElementCollector * DebugSimpleElementCollector)
```

AST · строки 529–555

```
539 Вызывает check(RHICmdList)
541 Вызывает Views.Add(InView)
542 Вызывает MeshIdInPrimitivePerView.Add(0)
543 Вызывает MeshBatches.Add(ViewMeshes)
544 Вызывает NumMeshBatchElementsPerView.Add(0)
545 Вызывает SimpleElementCollectors.Add(ViewSimpleElementCollector)
546 Вызывает DynamicPrimitiveCollectorPerView.Add(DynamicPrimitiveCollector)
548 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
550   Если (DebugSimpleElementCollector)
552     Вызывает DebugSimpleElementCollectors.Add(DebugSimpleElementCollector)
```

<a id="sym-1349338"></a>

## FMeshElementCollector::ClearViewMeshArrays

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 557 · function

```
void FMeshElementCollector::ClearViewMeshArrays()
```

AST · строки 557–568

```
559 Вызывает Views.Reset()
560 Вызывает MeshIdInPrimitivePerView.Reset()
561 Вызывает MeshBatches.Reset()
562 Вызывает NumMeshBatchElementsPerView.Reset()
563 Вызывает SimpleElementCollectors.Reset()
564 Вызывает DynamicPrimitiveCollectorPerView.Reset()
565 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
566   Вызывает DebugSimpleElementCollectors.Reset()
```

<a id="sym-1349339"></a>

## FMeshElementCollector::Commit

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 570 · function

```
void FMeshElementCollector::Commit()
```

AST · строки 570–593

```
572 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshElementCollector::Commit)
573 Вызывает check(RHICmdList)
575 Перебор — for (TPair<FGPUScenePrimitiveCollector*, FMeshBatch*> Pair : MeshBatchesForGPUScene)
577   Вызывает GetRendererModule().AddMeshBatchToGPUScene(Pair.Key, *Pair.Value)
580 Перебор — for (TPair<FMaterialRenderProxy*, bool> Parameters : MaterialProxiesToInvalidate)
582   Вызывает Parameters.Key->InvalidateUniformExpressionCache(Parameters.Value)
585 Перебор — for (const FMaterialRenderProxy* Proxy : MaterialProxiesToUpdate)
587   Вызывает Proxy->UpdateUniformExpressionCacheIfNeeded(*RHICmdList, FeatureLevel)
590 Вызывает MeshBatchesForGPUScene.Empty()
591 Вызывает MaterialProxiesToInvalidate.Empty()
592 Вызывает MaterialProxiesToUpdate.Empty()
```

<a id="sym-1349340"></a>

## FMeshElementCollector::Finish

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 595 · function

```
void FMeshElementCollector::Finish()
```

AST · строки 595–605

```
597 Вызывает SCOPED_NAMED_EVENT(FMeshElementCollector_Finish, FColor::Magenta)
599 Вызывает Commit()
600 Вызывает ClearViewMeshArrays()
601 Записывает в DynamicIndexBuffer значение nullptr
602 Записывает в DynamicVertexBuffer значение nullptr
603 Записывает в DynamicReadBuffer значение nullptr
604 Записывает в RHICmdList значение nullptr
```

<a id="sym-1349341"></a>

## FMeshElementCollector::CacheUniformExpressions

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 607 · function

```
void FMeshElementCollector::CacheUniformExpressions(FMaterialRenderProxy * Proxy,bool bRecreateUniformBuffer)
```

AST · строки 607–618

```
609 Вызывает check(Proxy)
610 Если (EnumHasAnyFlags(CommitFlags, ECommitFlags::DeferMaterials))
612   Вызывает MaterialProxiesToInvalidate.Emplace(Proxy, bRecreateUniformBuffer)
614 Иначе
616   Вызывает Proxy->InvalidateUniformExpressionCache(bRecreateUniformBuffer)
```

<a id="sym-1349342"></a>

## FMeshElementCollector::AddMesh

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 620 · function

```
void FMeshElementCollector::AddMesh(int32 ViewIndex,FMeshBatch & MeshBatch)
```

AST · строки 620–675

```
622 Вызывает DEFINE_LOG_CATEGORY_STATIC(FMeshElementCollector_AddMesh, Warning, All)
624 Если (MeshBatch.bCanApplyViewModeOverrides)
626   Объявляет — const FSceneView* View = Views[ViewIndex];
628   Вызывает ApplyViewModeOverrides( ViewIndex, View->Family->EngineShowFlags, View->GetFeatureLevel(), PrimitiveSceneProxy, MeshBatch.bUseWireframeSelectionColoring, MeshBatch, *this)
638 Если (!MeshBatch.Validate(PrimitiveSceneProxy, FeatureLevel))
640   Завершает вызов без значения
643 Вызывает MeshBatch.PreparePrimitiveUniformBuffer(PrimitiveSceneProxy, FeatureLevel)
645 Если (bUseGPUScene && MeshBatch.VertexFactory->GetPrimitiveIdStreamIndex(FeatureLevel, EVertexInputStreamType::Default) >= 0)
647   Если (EnumHasAnyFlags(CommitFlags, ECommitFlags::DeferGPUScene))
649     Вызывает MeshBatchesForGPUScene.Emplace(DynamicPrimitiveCollectorPerView[ViewIndex], &MeshBatch)
651   Иначе
653     Вызывает GetRendererModule().AddMeshBatchToGPUScene(DynamicPrimitiveCollectorPerView[ViewIndex], MeshBatch)
657 Если (EnumHasAnyFlags(CommitFlags, ECommitFlags::DeferMaterials))
659   Вызывает MaterialProxiesToUpdate.Emplace(MeshBatch.MaterialRenderProxy)
661 Иначе
663   Вызывает MeshBatch.MaterialRenderProxy->UpdateUniformExpressionCacheIfNeeded(*RHICmdList, FeatureLevel)
666 Записывает в MeshBatch.MeshIdInPrimitive значение MeshIdInPrimitivePerView[ViewIndex]
667 Операция — ++MeshIdInPrimitivePerView[ViewIndex]
669 Обновляет NumMeshBatchElementsPerView[ViewIndex] операцией += с MeshBatch.Elements.Num()
671 Если (MeshBatches[ViewIndex])
673   Вызывает MeshBatches[ViewIndex]->Emplace(MeshBatch, PrimitiveSceneProxy, FeatureLevel)
```

<a id="sym-1349343"></a>

## FDynamicPrimitiveUniformBuffer::FDynamicPrimitiveUniformBuffer

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 677 · prototype

```
FDynamicPrimitiveUniformBuffer::FDynamicPrimitiveUniformBuffer()
```

Явное объявление · строки 677–677

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1349344"></a>

## FDynamicPrimitiveUniformBuffer::~FDynamicPrimitiveUniformBuffer

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 678 · function

```
FDynamicPrimitiveUniformBuffer::~FDynamicPrimitiveUniformBuffer()
```

Передаёт управление UniformBuffer.ReleaseResource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 678–681

```
680 Вызывает UniformBuffer.ReleaseResource()
```

<a id="sym-1349345"></a>

## FDynamicPrimitiveUniformBuffer::Set

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 684 · function

```
void FDynamicPrimitiveUniformBuffer::Set(FRHICommandListBase & RHICmdList,FPrimitiveUniformShaderParametersBuilder & Builder)
```

AST · строки 684–689

```
686 Записывает в UniformBuffer.BufferUsage значение UniformBuffer_SingleFrame
687 Вызывает UniformBuffer.SetContents(RHICmdList, Builder.Build())
688 Вызывает UniformBuffer.InitResource(RHICmdList)
```

<a id="sym-1349346"></a>

## FDynamicPrimitiveUniformBuffer::Set

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 691 · function

```
void FDynamicPrimitiveUniformBuffer::Set(FRHICommandListBase & RHICmdList,const FMatrix & LocalToWorld,const FMatrix & PreviousLocalToWorld,const FVector & ActorPositionWS,const FBoxSphereBounds & WorldBounds,const FBoxSphereBounds & LocalBounds,const FBoxSphereBounds & PreSkinnedLocalBounds,bool bReceivesDecals,bool bHasPrecomputedVolumetricLightmap,bool bOutputVelocity,const FCustomPrimitiveData * CustomPrimitiveData)
```

AST · строки 691–719

```
704 Вызывает Set( RHICmdList, FPrimitiveUniformShaderParametersBuilder{} .Defaults() .LocalToWorld(LocalToWorld) .PreviousLocalToWorld(PreviousLocalToWorld) .ActorWorldPosition(ActorPositionWS) .WorldBounds(WorldBounds) .LocalBounds(LocalBounds) .PreSkinnedLocalBounds(PreSkinnedLocalBounds) .ReceivesDecals(bReceivesDecals) .OutputVelocity(bOutputVelocity) .UseVolumetricLightmap(bHasPrecomputedVolumetricLightmap) .CustomPrimitiveData(CustomPrimitiveData) )
```

<a id="sym-1349347"></a>

## FDynamicPrimitiveUniformBuffer::Set

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 721 · function

```
void FDynamicPrimitiveUniformBuffer::Set(FRHICommandListBase & RHICmdList,const FMatrix & LocalToWorld,const FMatrix & PreviousLocalToWorld,const FBoxSphereBounds & WorldBounds,const FBoxSphereBounds & LocalBounds,const FBoxSphereBounds & PreSkinnedLocalBounds,bool bReceivesDecals,bool bHasPrecomputedVolumetricLightmap,bool bOutputVelocity,const FCustomPrimitiveData * CustomPrimitiveData)
```

Передаёт управление Set с аргументами RHICmdList, LocalToWorld, PreviousLocalToWorld, WorldBounds.Origin, WorldBounds, LocalBounds, PreSkinnedLocalBounds, bReceivesDecals, bHasPrecomputedVolumetricLightmap, bOutputVelocity, CustomPrimitiveData. Сам вызов записан как отдельная инструкция.

AST · строки 721–734

```
733 Вызывает Set(RHICmdList, LocalToWorld, PreviousLocalToWorld, WorldBounds.Origin, WorldBounds, LocalBounds, PreSkinnedLocalBounds, bReceivesDecals, bHasPrecomputedVolumetricLightmap, bOutputVelocity, CustomPrimitiveData)
```

<a id="sym-1349348"></a>

## FDynamicPrimitiveUniformBuffer::Set

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 736 · function

```
void FDynamicPrimitiveUniformBuffer::Set(FRHICommandListBase & RHICmdList,const FMatrix & LocalToWorld,const FMatrix & PreviousLocalToWorld,const FBoxSphereBounds & WorldBounds,const FBoxSphereBounds & LocalBounds,const FBoxSphereBounds & PreSkinnedLocalBounds,bool bReceivesDecals,bool bHasPrecomputedVolumetricLightmap,bool bOutputVelocity)
```

Передаёт управление Set с аргументами RHICmdList, LocalToWorld, PreviousLocalToWorld, WorldBounds, LocalBounds, PreSkinnedLocalBounds, bReceivesDecals, bHasPrecomputedVolumetricLightmap, bOutputVelocity, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 736–748

```
747 Вызывает Set(RHICmdList, LocalToWorld, PreviousLocalToWorld, WorldBounds, LocalBounds, PreSkinnedLocalBounds, bReceivesDecals, bHasPrecomputedVolumetricLightmap, bOutputVelocity, nullptr)
```

<a id="sym-1349349"></a>

## FDynamicPrimitiveUniformBuffer::Set

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 750 · function

```
void FDynamicPrimitiveUniformBuffer::Set(FRHICommandListBase & RHICmdList,const FMatrix & LocalToWorld,const FMatrix & PreviousLocalToWorld,const FBoxSphereBounds & WorldBounds,const FBoxSphereBounds & LocalBounds,bool bReceivesDecals,bool bHasPrecomputedVolumetricLightmap,bool bOutputVelocity)
```

Передаёт управление Set с аргументами RHICmdList, LocalToWorld, PreviousLocalToWorld, WorldBounds, LocalBounds, LocalBounds, bReceivesDecals, bHasPrecomputedVolumetricLightmap, bOutputVelocity, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 750–761

```
760 Вызывает Set(RHICmdList, LocalToWorld, PreviousLocalToWorld, WorldBounds, LocalBounds, LocalBounds, bReceivesDecals, bHasPrecomputedVolumetricLightmap, bOutputVelocity, nullptr)
```

<a id="sym-1349350"></a>

## FDynamicPrimitiveUniformBuffer::Set

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 763 · function

```
void FDynamicPrimitiveUniformBuffer::Set(const FMatrix & LocalToWorld,const FMatrix & PreviousLocalToWorld,const FVector & ActorPositionWS,const FBoxSphereBounds & WorldBounds,const FBoxSphereBounds & LocalBounds,const FBoxSphereBounds & PreSkinnedLocalBounds,bool bReceivesDecals,bool bHasPrecomputedVolumetricLightmap,bool bOutputVelocity,const FCustomPrimitiveData * CustomPrimitiveData)
```

AST · строки 763–776

```
775 Вызывает Set(FRHICommandListImmediate::Get(), LocalToWorld, PreviousLocalToWorld, ActorPositionWS, WorldBounds, LocalBounds, PreSkinnedLocalBounds, bReceivesDecals, bHasPrecomputedVolumetricLightmap, bOutputVelocity, CustomPrimitiveData)
```

<a id="sym-1349351"></a>

## FDynamicPrimitiveUniformBuffer::Set

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 778 · function

```
void FDynamicPrimitiveUniformBuffer::Set(const FMatrix & LocalToWorld,const FMatrix & PreviousLocalToWorld,const FBoxSphereBounds & WorldBounds,const FBoxSphereBounds & LocalBounds,const FBoxSphereBounds & PreSkinnedLocalBounds,bool bReceivesDecals,bool bHasPrecomputedVolumetricLightmap,bool bOutputVelocity,const FCustomPrimitiveData * CustomPrimitiveData)
```

AST · строки 778–790

```
789 Вызывает Set(FRHICommandListImmediate::Get(), LocalToWorld, PreviousLocalToWorld, WorldBounds.Origin, WorldBounds, LocalBounds, PreSkinnedLocalBounds, bReceivesDecals, bHasPrecomputedVolumetricLightmap, bOutputVelocity, CustomPrimitiveData)
```

<a id="sym-1349352"></a>

## FDynamicPrimitiveUniformBuffer::Set

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 792 · function

```
void FDynamicPrimitiveUniformBuffer::Set(const FMatrix & LocalToWorld,const FMatrix & PreviousLocalToWorld,const FBoxSphereBounds & WorldBounds,const FBoxSphereBounds & LocalBounds,const FBoxSphereBounds & PreSkinnedLocalBounds,bool bReceivesDecals,bool bHasPrecomputedVolumetricLightmap,bool bOutputVelocity)
```

AST · строки 792–803

```
802 Вызывает Set(FRHICommandListImmediate::Get(), LocalToWorld, PreviousLocalToWorld, WorldBounds, LocalBounds, PreSkinnedLocalBounds, bReceivesDecals, bHasPrecomputedVolumetricLightmap, bOutputVelocity, nullptr)
```

<a id="sym-1349353"></a>

## FDynamicPrimitiveUniformBuffer::Set

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 805 · function

```
void FDynamicPrimitiveUniformBuffer::Set(const FMatrix & LocalToWorld,const FMatrix & PreviousLocalToWorld,const FBoxSphereBounds & WorldBounds,const FBoxSphereBounds & LocalBounds,bool bReceivesDecals,bool bHasPrecomputedVolumetricLightmap,bool bOutputVelocity)
```

AST · строки 805–815

```
814 Вызывает Set(FRHICommandListImmediate::Get(), LocalToWorld, PreviousLocalToWorld, WorldBounds, LocalBounds, LocalBounds, bReceivesDecals, bHasPrecomputedVolumetricLightmap, bOutputVelocity, nullptr)
```

<a id="sym-1349354"></a>

## FLightMapInteraction::Texture

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 817 · function

```
FLightMapInteraction FLightMapInteraction::Texture(const class ULightMapTexture2D * const * InTextures,const ULightMapTexture2D * InSkyOcclusionTexture,const ULightMapTexture2D * InAOMaterialMaskTexture,const FVector4f * InCoefficientScales,const FVector4f * InCoefficientAdds,const FVector2D & InCoordinateScale,const FVector2D & InCoordinateBias,bool bUseHighQualityLightMaps)
```

AST · строки 817–875

```
827 Объявляет — FLightMapInteraction Result;
828 Записывает в Result.Type значение LMIT_Texture
830 Ветка препроцессора — #if ALLOW_LQ_LIGHTMAPS && ALLOW_HQ_LIGHTMAPS
833   Записывает в Result.bAllowHighQualityLightMaps значение bUseHighQualityLightMaps
834   Если (bUseHighQualityLightMaps)
836     Записывает в Result.NumLightmapCoefficients значение NUM_HQ_LIGHTMAP_COEF
838   Иначе
840     Записывает в Result.NumLightmapCoefficients значение NUM_LQ_LIGHTMAP_COEF
845 Если (bUseHighQualityLightMaps)
847   Ветка препроцессора — #if ALLOW_HQ_LIGHTMAPS
848     Записывает в Result.HighQualityTexture значение InTextures[0]
849     Записывает в Result.SkyOcclusionTexture значение InSkyOcclusionTexture
850     Записывает в Result.AOMaterialMaskTexture значение InAOMaterialMaskTexture
851     Цикл — for(uint32 CoefficientIndex = 0;CoefficientIndex < NUM_HQ_LIGHTMAP_COEF;CoefficientIndex++)
853       Записывает в Result.HighQualityCoefficientScales[CoefficientIndex] значение InCoefficientScales[CoefficientIndex]
854       Записывает в Result.HighQualityCoefficientAdds[CoefficientIndex] значение InCoefficientAdds[CoefficientIndex]
860 Если ( GIsEditor || !bUseHighQualityLightMaps )
862   Ветка препроцессора — #if ALLOW_LQ_LIGHTMAPS
863     Записывает в Result.LowQualityTexture значение InTextures[1]
864     Цикл — for(uint32 CoefficientIndex = 0;CoefficientIndex < NUM_LQ_LIGHTMAP_COEF;CoefficientIndex++)
866       Записывает в Result.LowQualityCoefficientScales[CoefficientIndex] значение InCoefficientScales[ LQ_LIGHTMAP_COEF_INDEX + CoefficientIndex ]
867       Записывает в Result.LowQualityCoefficientAdds[CoefficientIndex] значение InCoefficientAdds[ LQ_LIGHTMAP_COEF_INDEX + CoefficientIndex ]
872 Записывает в Result.CoordinateScale значение InCoordinateScale
873 Записывает в Result.CoordinateBias значение InCoordinateBias
874 Возвращает Result
```

<a id="sym-1349355"></a>

## FLightMapInteraction::InitVirtualTexture

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 877 · function

```
FLightMapInteraction FLightMapInteraction::InitVirtualTexture(const ULightMapVirtualTexture2D * VirtualTexture,const FVector4f * InCoefficientScales,const FVector4f * InCoefficientAdds,const FVector2D & InCoordinateScale,const FVector2D & InCoordinateBias,bool bAllowHighQualityLightMaps)
```

AST · строки 877–931

```
885 Объявляет — FLightMapInteraction Result;
886 Записывает в Result.Type значение LMIT_Texture
888 Ветка препроцессора — #if ALLOW_LQ_LIGHTMAPS && ALLOW_HQ_LIGHTMAPS
891   Записывает в Result.bAllowHighQualityLightMaps значение bAllowHighQualityLightMaps
892   Если (bAllowHighQualityLightMaps)
894     Записывает в Result.NumLightmapCoefficients значение NUM_HQ_LIGHTMAP_COEF
896   Иначе
898     Записывает в Result.NumLightmapCoefficients значение NUM_LQ_LIGHTMAP_COEF
903 Если (bAllowHighQualityLightMaps)
905   Ветка препроцессора — #if ALLOW_HQ_LIGHTMAPS
906     Записывает в Result.VirtualTexture значение VirtualTexture
907     Цикл — for (uint32 CoefficientIndex = 0; CoefficientIndex < NUM_HQ_LIGHTMAP_COEF; CoefficientIndex++)
909       Записывает в Result.HighQualityCoefficientScales[CoefficientIndex] значение InCoefficientScales[CoefficientIndex]
910       Записывает в Result.HighQualityCoefficientAdds[CoefficientIndex] значение InCoefficientAdds[CoefficientIndex]
916 Если (GIsEditor || !bAllowHighQualityLightMaps)
918   Ветка препроцессора — #if ALLOW_LQ_LIGHTMAPS
919     Записывает в Result.VirtualTexture значение VirtualTexture
920     Цикл — for (uint32 CoefficientIndex = 0; CoefficientIndex < NUM_LQ_LIGHTMAP_COEF; CoefficientIndex++)
922       Записывает в Result.LowQualityCoefficientScales[CoefficientIndex] значение InCoefficientScales[LQ_LIGHTMAP_COEF_INDEX + CoefficientIndex]
923       Записывает в Result.LowQualityCoefficientAdds[CoefficientIndex] значение InCoefficientAdds[LQ_LIGHTMAP_COEF_INDEX + CoefficientIndex]
928 Записывает в Result.CoordinateScale значение InCoordinateScale
929 Записывает в Result.CoordinateBias значение InCoordinateBias
930 Возвращает Result
```

<a id="sym-1349356"></a>

## ComputeBoundsScreenRadiusSquared

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 933 · function

```
float ComputeBoundsScreenRadiusSquared(const FVector4 & BoundsOrigin,const float SphereRadius,const FVector4 & ViewOrigin,const FMatrix & ProjMatrix)
```

AST · строки 933–943

```
936 Объявляет — const float DistSqr = FVector::DistSquared(BoundsOrigin, ViewOrigin) * ProjMatrix.M[2][3];
939 Объявляет — const float ScreenMultiple = FMath::Max(0.5f * ProjMatrix.M[0][0], 0.5f * ProjMatrix.M[1][1]);
942 Возвращает FMath::Square(ScreenMultiple * SphereRadius) / FMath::Max(1.0f, DistSqr)
```

<a id="sym-1349357"></a>

## ComputeTemporalLODBoundsScreenRadiusSquared

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 946 · function

```
float ComputeTemporalLODBoundsScreenRadiusSquared(const FVector & Origin,const float SphereRadius,const FSceneView & View,int32 SampleIndex)
```

AST · строки 946–949

```
948 Возвращает ComputeBoundsScreenRadiusSquared(Origin, SphereRadius, View.GetTemporalLODOrigin(SampleIndex), View.ViewMatrices.GetViewToClip())
```

<a id="sym-1349358"></a>

## ComputeBoundsScreenRadiusSquared

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 951 · function

```
float ComputeBoundsScreenRadiusSquared(const FVector4 & Origin,const float SphereRadius,const FSceneView & View)
```

AST · строки 951–954

```
953 Возвращает ComputeBoundsScreenRadiusSquared(Origin, SphereRadius, View.ViewMatrices.GetViewOrigin(), View.ViewMatrices.GetViewToClip())
```

<a id="sym-1349359"></a>

## ComputeBoundsScreenSize

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 956 · function

```
float ComputeBoundsScreenSize(const FVector4 & Origin,const float SphereRadius,const FSceneView & View)
```

AST · строки 956–959

```
958 Возвращает ComputeBoundsScreenSize(Origin, SphereRadius, View.ViewMatrices.GetViewOrigin(), View.ViewMatrices.GetViewToClip())
```

<a id="sym-1349360"></a>

## ComputeTemporalLODBoundsScreenSize

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 961 · function

```
float ComputeTemporalLODBoundsScreenSize(const FVector & Origin,const float SphereRadius,const FSceneView & View,int32 SampleIndex)
```

AST · строки 961–964

```
963 Возвращает ComputeBoundsScreenSize(Origin, SphereRadius, View.GetTemporalLODOrigin(SampleIndex), View.ViewMatrices.GetViewToClip())
```

<a id="sym-1349361"></a>

## ComputeBoundsScreenSize

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 966 · function

```
float ComputeBoundsScreenSize(const FVector4 & BoundsOrigin,const float SphereRadius,const FVector4 & ViewOrigin,const FMatrix & ProjMatrix)
```

AST · строки 966–978

```
968 Объявляет — const float Dist = FVector::Dist(BoundsOrigin, ViewOrigin);
971 Объявляет — const float ScreenMultiple = FMath::Max(0.5f * ProjMatrix.M[0][0], 0.5f * ProjMatrix.M[1][1]);
974 Объявляет — const float ScreenRadius = ScreenMultiple * SphereRadius / FMath::Max(1.0f, Dist);
977 Возвращает ScreenRadius * 2.0f
```

<a id="sym-1349362"></a>

## ComputeBoundsDrawDistance

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 980 · function

```
float ComputeBoundsDrawDistance(const float ScreenSize,const float SphereRadius,const FMatrix & ProjMatrix)
```

AST · строки 980–990

```
983 Объявляет — const float ScreenMultiple = FMath::Max(0.5f * ProjMatrix.M[0][0], 0.5f * ProjMatrix.M[1][1]);
986 Объявляет — const float ScreenRadius = FMath::Max(UE_SMALL_NUMBER, ScreenSize * 0.5f);
989 Возвращает (ScreenMultiple * SphereRadius) / ScreenRadius
```

<a id="sym-1349363"></a>

## ComputeTemporalStaticMeshLOD

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 992 · function

```
int8 ComputeTemporalStaticMeshLOD(const FStaticMeshRenderData * RenderData,const FVector4 & Origin,const float SphereRadius,const FSceneView & View,int32 MinLOD,float FactorScale,int32 SampleIndex)
```

AST · строки 992–1011

```
994 Объявляет — const int32 NumLODs = MAX_STATIC_MESH_LODS;
996 Объявляет — const float ScreenRadiusSquared = ComputeTemporalLODBoundsScreenRadiusSquared(Origin, SphereRadius, View, SampleIndex);
997 Объявляет — const float ScreenSizeScale = FactorScale * View.LODDistanceFactor;
1000 Цикл — for(int32 LODIndex = NumLODs - 1 ; LODIndex >= 0 ; --LODIndex)
1002   Объявляет — const float MeshScreenSize = RenderData->ScreenSize[LODIndex].GetValue() * ScreenSizeScale;
1004   Если (FMath::Square(MeshScreenSize * 0.5f) > ScreenRadiusSquared)
1006     Возвращает FMath::Max(LODIndex, MinLOD)
1010 Возвращает MinLOD
```

<a id="sym-1349364"></a>

## GetLODView

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1014 · function

```
const FSceneView & GetLODView(const FSceneView & InView)
```

Границы Ctags · строки 1014–1026

```
1016 Если (UNLIKELY(IStereoRendering::IsStereoEyeView(InView) && GEngine->StereoRenderingDevice.IsValid()))
1018   Объявляет — uint32 LODViewIndex = GEngine->StereoRenderingDevice->GetLODViewIndex();
1019   Если (InView.Family && InView.Family->Views.IsValidIndex(LODViewIndex))
1021     Возвращает *InView.Family->Views[LODViewIndex]
1025 Возвращает InView
```

<a id="sym-1349365"></a>

## ComputeStaticMeshLOD

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1028 · function

```
int8 ComputeStaticMeshLOD(const FStaticMeshRenderData * RenderData,const FVector4 & Origin,const float SphereRadius,const FSceneView & View,int32 MinLOD,float FactorScale)
```

AST · строки 1028–1050

```
1030 Если (RenderData)
1032   Объявляет — const int32 NumLODs = MAX_STATIC_MESH_LODS;
1033   Объявляет — const FSceneView& LODView = GetLODView(View);
1034   Объявляет — const float ScreenRadiusSquared = ComputeBoundsScreenRadiusSquared(Origin, SphereRadius, LODView);
1035   Объявляет — const float ScreenSizeScale = FactorScale * LODView.LODDistanceFactor;
1038   Цикл — for (int32 LODIndex = NumLODs - 1; LODIndex >= 0; --LODIndex)
1040     Объявляет — float MeshScreenSize = RenderData->ScreenSize[LODIndex].GetValue() * ScreenSizeScale;
1042     Если (FMath::Square(MeshScreenSize * 0.5f) > ScreenRadiusSquared)
1044       Возвращает FMath::Max(LODIndex, MinLOD)
1049 Возвращает MinLOD
```

<a id="sym-1349366"></a>

## ComputeLODForMeshes

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1052 · function

```
FLODMask ComputeLODForMeshes(const TArray<class FStaticMeshBatchRelevance> & StaticMeshRelevances,const FSceneView & View,const FVector4 & Origin,float SphereRadius,int32 ForcedLODLevel,float & OutScreenRadiusSquared,int8 CurFirstLODIdx,float ScreenSizeScale,bool bDitheredLODTransition)
```

AST · строки 1052–1166

```
1054 Объявляет — FLODMask LODToRender;
1055 Объявляет — const FSceneView& LODView = GetLODView(View);
1057 Объявляет — const int32 NumMeshes = StaticMeshRelevances.Num();
1060 Если (ForcedLODLevel >= 0)
1062   Записывает в OutScreenRadiusSquared значение 0.0f
1064   Объявляет — int32 MinLOD = 127, MaxLOD = 0;
1065   Цикл — for (int32 MeshIndex = 0; MeshIndex < StaticMeshRelevances.Num(); ++MeshIndex)
1067     Объявляет — const FStaticMeshBatchRelevance& Mesh = StaticMeshRelevances[MeshIndex];
1068     Если (Mesh.ScreenSize > 0.0f && !Mesh.bOverlayMaterial)
1070       Записывает в MinLOD значение FMath::Min(MinLOD, (int32)Mesh.GetLODIndex())
1071       Записывает в MaxLOD значение FMath::Max(MaxLOD, (int32)Mesh.GetLODIndex())
1074   Записывает в MinLOD значение FMath::Max(MinLOD, (int32)CurFirstLODIdx)
1077   Если (GDebugLODDitherSpeed > 0.0f && NumMeshes > 0 && bDitheredLODTransition && StaticMeshRelevances[0].bDitheredLODTransition && MaxLOD != 0)
1079     Объявляет — int32 LOD0 = FMath::Clamp(ForcedLODLevel, MinLOD, MaxLOD);
1080     Объявляет — int32 LOD1 = FMath::Clamp(LOD0 + 1, MinLOD, MaxLOD);
1081     Вызывает LODToRender.SetLODSample(LOD0, 0)
1082     Вызывает LODToRender.SetLODSample(LOD1, 1)
1084   Иначе
1086     Вызывает LODToRender.SetLOD(FMath::Clamp(ForcedLODLevel, MinLOD, MaxLOD))
1089 Иначе
1089   Если (LODView.Family->EngineShowFlags.LOD && NumMeshes)
1091     Если (bDitheredLODTransition && StaticMeshRelevances[0].bDitheredLODTransition)
1093       Цикл — for (int32 SampleIndex = 0; SampleIndex < 2; SampleIndex++)
1095         Объявляет — int32 MinLODFound = INT_MAX;
1096         Объявляет — int32 MaxLOD = 0;
1098         Объявляет — bool bFoundLOD = false;
1099         Записывает в OutScreenRadiusSquared значение ComputeTemporalLODBoundsScreenRadiusSquared(Origin, SphereRadius, LODView, SampleIndex)
1101         Цикл — for (int32 MeshIndex = NumMeshes - 1; MeshIndex >= 0; --MeshIndex)
1103           Объявляет — const FStaticMeshBatchRelevance& Mesh = StaticMeshRelevances[MeshIndex];
1105           Если (Mesh.ScreenSize > 0.0f && !Mesh.bOverlayMaterial)
1107             Объявляет — float MeshScreenSize = Mesh.ScreenSize * ScreenSizeScale;
1109             Если (FMath::Square(MeshScreenSize * 0.5f) >= OutScreenRadiusSquared)
1111               Вызывает LODToRender.SetLODSample(Mesh.GetLODIndex(), SampleIndex)
1112               Записывает в bFoundLOD значение true
1113               Выходит из ближайшего цикла или switch — break;
1116             Записывает в MinLODFound значение FMath::Min<int32>(MinLODFound, Mesh.GetLODIndex())
1117             Записывает в MaxLOD значение FMath::Max<int32>(MaxLOD, Mesh.GetLODIndex())
1121         Если (!bFoundLOD)
1123           Вызывает LODToRender.SetLODSample(MinLODFound, SampleIndex)
1127         Если (GDebugLODDitherSpeed > 0.0f && LODToRender.IsValid() && LODToRender.LODIndex0 == LODToRender.LODIndex1)
1129           Объявляет — int32 LOD0 = LODToRender.LODIndex0;
1130           Объявляет — int32 LOD1 = FMath::Min(LOD0 + 1, MaxLOD);
1131           Вызывает LODToRender.SetLODSample(LOD0, 0)
1132           Вызывает LODToRender.SetLODSample(LOD1, 1)
1136     Иначе
1138       Объявляет — int32 MinLODFound = INT_MAX;
1139       Объявляет — bool bFoundLOD = false;
1140       Записывает в OutScreenRadiusSquared значение ComputeBoundsScreenRadiusSquared(Origin, SphereRadius, LODView)
1142       Цикл — for (int32 MeshIndex = NumMeshes - 1; MeshIndex >= 0; --MeshIndex)
1144         Объявляет — const FStaticMeshBatchRelevance& Mesh = StaticMeshRelevances[MeshIndex];
1146         Объявляет — float MeshScreenSize = Mesh.ScreenSize * ScreenSizeScale;
1148         Если (FMath::Square(MeshScreenSize * 0.5f) >= OutScreenRadiusSquared && !Mesh.bOverlayMaterial)
1150           Вызывает LODToRender.SetLOD(Mesh.GetLODIndex())
1151           Записывает в bFoundLOD значение true
1152           Выходит из ближайшего цикла или switch — break;
1155         Записывает в MinLODFound значение FMath::Min<int32>(MinLODFound, Mesh.GetLODIndex())
1158       Если (!bFoundLOD)
1160         Вызывает LODToRender.SetLOD(MinLODFound)
1163     Вызывает LODToRender.ClampToFirstLOD(CurFirstLODIdx)
1165 Возвращает LODToRender
```

<a id="sym-1349367"></a>

## ComputeLODForMeshes

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1168 · function

```
FLODMask ComputeLODForMeshes(const TArray<class FStaticMeshBatchRelevance> & StaticMeshRelevances,const FSceneView & View,const FVector4 & BoundsOrigin,float BoundsSphereRadius,float InstanceSphereRadius,int32 ForcedLODLevel,float & OutScreenRadiusSquared,int8 CurFirstLODIdx,float ScreenSizeScale)
```

AST · строки 1168–1193

```
1170 Если (ForcedLODLevel >= 0 || InstanceSphereRadius <= 0.f)
1172   Возвращает ComputeLODForMeshes(StaticMeshRelevances, View, BoundsOrigin, BoundsSphereRadius, ForcedLODLevel, OutScreenRadiusSquared, CurFirstLODIdx, ScreenSizeScale)
1178 Объявляет — const FSceneView& LODView = GetLODView(View);
1179 Объявляет — const FVector CameraPosition = LODView.ViewMatrices.GetViewOrigin();
1180 Объявляет — const FVector BoundsOriginToCamera = CameraPosition - BoundsOrigin;
1181 Объявляет — const float Distance = BoundsOriginToCamera.Length();
1182 Объявляет — const FVector BoundsOriginToCameraNorm = BoundsOriginToCamera / Distance;
1183 Объявляет — const float AdjustedBoundsSphereRadius = FMath::Max(BoundsSphereRadius - InstanceSphereRadius, 0.f);
1184 Объявляет — const FVector FarInstanceOrigin = BoundsOrigin - AdjustedBoundsSphereRadius * BoundsOriginToCameraNorm;
1185 Объявляет — const FVector NearInstanceOrigin = (Distance <= AdjustedBoundsSphereRadius) ? CameraPosition : (FVector)BoundsOrigin + AdjustedBoundsSphereRadius * BoundsOriginToCameraNorm;
1187 Объявляет — FLODMask MaxLod = ComputeLODForMeshes(StaticMeshRelevances, View, FarInstanceOrigin, InstanceSphereRadius, -1, OutScreenRadiusSquared, CurFirstLODIdx, ScreenSizeScale, false);
1188 Объявляет — FLODMask MinLod = ComputeLODForMeshes(StaticMeshRelevances, View, NearInstanceOrigin, InstanceSphereRadius, -1, OutScreenRadiusSquared, CurFirstLODIdx, ScreenSizeScale, false);
1190 Объявляет — FLODMask Result;
1191 Вызывает Result.SetLODRange(MinLod.LODIndex0, MaxLod.LODIndex0)
1192 Возвращает Result
```

<a id="sym-1349368"></a>

## FMobileDirectionalLightShaderParameters::FMobileDirectionalLightShaderParameters

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1195 · function

```
FMobileDirectionalLightShaderParameters::FMobileDirectionalLightShaderParameters()
```

AST · строки 1195–1216

```
1197 Вызывает FMemory::Memzero(*this)
1200 Записывает в DirectionalLightColor значение FLinearColor::Black
1201 Записывает в DirectionalLightDirectionAndShadowTransition значение FVector4f(EForceInit::ForceInitToZero)
1202 Записывает в DirectionalLightShadowMapChannelMask значение 0xFF
1205 Записывает в DirectionalLightShadowTexture значение GWhiteTexture->TextureRHI
1206 Записывает в DirectionalLightShadowSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1207 Записывает в DirectionalLightShadowSize значение FVector4f(EForceInit::ForceInitToZero)
1208 Записывает в DirectionalLightDistanceFadeMADAndSpecularScale значение FVector4f(EForceInit::ForceInitToZero)
1209 Записывает в DirectionalLightNumCascades значение 0
1210 Цикл — for (int32 i = 0; i < MAX_MOBILE_SHADOWCASCADES; ++i)
1212   Вызывает DirectionalLightScreenToShadow[i].SetIdentity()
1213   Записывает в DirectionalLightShadowDistances[i] значение FLT_MAX
1215 Записывает в ShadowedBits значение 0
```

<a id="sym-1349369"></a>

## FViewUniformShaderParameters::FViewUniformShaderParameters

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1218 · function

```
FViewUniformShaderParameters::FViewUniformShaderParameters()
```

AST · строки 1218–1386

```
1220 Вызывает FMemory::Memzero(*this)
1222 Объявляет — FRHITexture* BlackVolume = (GBlackVolumeTexture && GBlackVolumeTexture->TextureRHI) ? GBlackVolumeTexture->TextureRHI : GBlackTexture->TextureRHI;
1223 Объявляет — FRHITexture* BlackUintVolume = (GBlackUintVolumeTexture && GBlackUintVolumeTexture->TextureRHI) ? GBlackUintVolumeTexture->TextureRHI : GBlackTexture->TextureRHI;
1224 Вызывает check(GBlackVolumeTexture)
1226 Записывает в MaterialTextureBilinearClampedSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1227 Записывает в MaterialTextureBilinearWrapedSampler значение TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
1229 Записывает в VolumetricLightmapIndirectionTexture значение BlackUintVolume
1230 Записывает в VolumetricLightmapBrickAmbientVector значение BlackVolume
1231 Записывает в VolumetricLightmapBrickSHCoefficients0 значение BlackVolume
1232 Записывает в VolumetricLightmapBrickSHCoefficients1 значение BlackVolume
1233 Записывает в VolumetricLightmapBrickSHCoefficients2 значение BlackVolume
1234 Записывает в VolumetricLightmapBrickSHCoefficients3 значение BlackVolume
1235 Записывает в VolumetricLightmapBrickSHCoefficients4 значение BlackVolume
1236 Записывает в VolumetricLightmapBrickSHCoefficients5 значение BlackVolume
1237 Записывает в SkyBentNormalBrickTexture значение BlackVolume
1238 Записывает в DirectionalLightShadowingBrickTexture значение BlackVolume
1240 Записывает в VolumetricLightmapBrickAmbientVectorSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1241 Записывает в VolumetricLightmapTextureSampler0 значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1242 Записывает в VolumetricLightmapTextureSampler1 значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1243 Записывает в VolumetricLightmapTextureSampler2 значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1244 Записывает в VolumetricLightmapTextureSampler3 значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1245 Записывает в VolumetricLightmapTextureSampler4 значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1246 Записывает в VolumetricLightmapTextureSampler5 значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1247 Записывает в SkyBentNormalTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1248 Записывает в DirectionalLightShadowingTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1250 Записывает в AtmosphereTransmittanceTexture значение GWhiteTexture->TextureRHI
1251 Записывает в AtmosphereTransmittanceTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1252 Записывает в AtmosphereIrradianceTexture значение GWhiteTexture->TextureRHI
1253 Записывает в AtmosphereIrradianceTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1254 Записывает в AtmosphereInscatterTexture значение BlackVolume
1255 Записывает в AtmosphereInscatterTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1257 Записывает в PerlinNoiseGradientTexture значение GWhiteTexture->TextureRHI
1258 Записывает в PerlinNoiseGradientTextureSampler значение TStaticSamplerState<SF_Point, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
1260 Записывает в PerlinNoise3DTexture значение BlackVolume
1261 Записывает в PerlinNoise3DTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
1263 Записывает в SobolSamplingTexture значение GWhiteTexture->TextureRHI
1265 Записывает в GlobalDistanceFieldPageAtlasTexture значение BlackVolume
1266 Записывает в GlobalDistanceFieldCoverageAtlasTexture значение BlackVolume
1267 Записывает в GlobalDistanceFieldPageTableTexture значение BlackUintVolume
1268 Записывает в GlobalDistanceFieldMipTexture значение BlackVolume
1270 Записывает в GlobalDistanceFieldPageAtlasTextureSampler значение TStaticSamplerState<SF_Trilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
1271 Записывает в GlobalDistanceFieldCoverageAtlasTextureSampler значение TStaticSamplerState<SF_Trilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
1272 Записывает в GlobalDistanceFieldMipTextureSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1274 Записывает в SharedPointWrappedSampler значение TStaticSamplerState<SF_Point, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
1275 Записывает в SharedPointClampedSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1276 Записывает в SharedBilinearWrappedSampler значение TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
1277 Записывает в SharedBilinearClampedSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1278 Записывает в SharedBilinearAnisoClampedSampler значение TStaticSamplerState<SF_AnisotropicLinear, AM_Clamp, AM_Clamp, AM_Clamp, 0, 0>::GetRHI()
1279 Записывает в SharedTrilinearWrappedSampler значение TStaticSamplerState<SF_Trilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
1280 Записывает в SharedTrilinearClampedSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1282 Записывает в PreIntegratedBRDF значение GWhiteTexture->TextureRHI
1283 Записывает в PreIntegratedBRDFSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1285 Записывает в TransmittanceLutTexture значение GWhiteTexture->TextureRHI
1286 Записывает в TransmittanceLutTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1288 Записывает в SkyViewLutTexture значение GBlackTexture->TextureRHI
1289 Записывает в SkyViewLutTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1291 Записывает в DistantSkyLightLutBufferSRV значение GBlackFloat4StructuredBufferWithSRV->ShaderResourceViewRHI
1292 Записывает в MobileDistantSkyLightLutBufferSRV значение GBlackFloat4VertexBufferWithSRV->ShaderResourceViewRHI
1294 Записывает в CameraAerialPerspectiveVolume значение GBlackAlpha1VolumeTexture->TextureRHI
1295 Записывает в CameraAerialPerspectiveVolumeSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1296 Записывает в CameraAerialPerspectiveVolumeMieOnly значение GBlackAlpha1VolumeTexture->TextureRHI
1297 Записывает в CameraAerialPerspectiveVolumeMieOnlySampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1298 Записывает в CameraAerialPerspectiveVolumeRayOnly значение GBlackAlpha1VolumeTexture->TextureRHI
1299 Записывает в CameraAerialPerspectiveVolumeRayOnlySampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1301 Записывает в SkyIrradianceEnvironmentMap значение GIdentityPrimitiveBuffer.SkyIrradianceEnvironmentMapSRV
1304 Записывает в PhysicsFieldClipmapBuffer значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
1305 Записывает в PhysicsFieldNodesParams значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
1306 Записывает в PhysicsFieldNodesOffsets значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
1307 Записывает в PhysicsFieldTargetsOffsets значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
1310 Записывает в WaterIndirection значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
1311 Записывает в WaterData значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
1314 Записывает в LandscapeWeightmapSampler значение TStaticSamplerState<SF_AnisotropicPoint, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1315 Записывает в LandscapeIndirection значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
1316 Записывает в LandscapePerComponentData значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
1319 Записывает в HairScatteringLUTTexture значение BlackVolume
1320 Записывает в HairScatteringLUTSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1323 Записывает в GGXLTCMatTexture значение GBlackTextureWithSRV->TextureRHI
1324 Записывает в GGXLTCMatSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1325 Записывает в GGXLTCAmpTexture значение GBlackTextureWithSRV->TextureRHI
1326 Записывает в GGXLTCAmpSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1327 Записывает в SheenLTCTexture значение GBlackTextureWithSRV->TextureRHI
1328 Записывает в SheenLTCSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1331 Записывает в bShadingEnergyConservation значение 0u
1332 Записывает в bShadingEnergyPreservation значение 0u
1333 Записывает в ShadingEnergySampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1334 Записывает в ShadingEnergyGGXSpecTexture значение GBlackTextureWithSRV->TextureRHI
1335 Записывает в ShadingEnergyGGXMaxSpecTexture значение GWhiteTextureWithSRV->TextureRHI
1336 Записывает в ShadingEnergyGGXGlassTexture значение BlackVolume
1337 Записывает в ShadingEnergyClothSpecTexture значение GBlackTextureWithSRV->TextureRHI
1338 Записывает в ShadingEnergyDiffuseTexture значение GBlackTextureWithSRV->TextureRHI
1341 Записывает в GlintTexture значение GBlackArrayTexture->TextureRHI
1342 Записывает в GlintSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1345 Записывает в SimpleVolumeTexture значение GBlackVolumeTexture->TextureRHI
1346 Записывает в SimpleVolumeTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1347 Записывает в SimpleVolumeEnvTexture значение GBlackVolumeTexture->TextureRHI
1348 Записывает в SimpleVolumeEnvTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1351 Записывает в RectLightAtlasMaxMipLevel значение 1
1352 Записывает в RectLightAtlasSizeAndInvSize значение FVector4f(1, 1, 1, 1)
1353 Записывает в RectLightAtlasTexture значение GBlackTextureWithSRV->TextureRHI
1354 Записывает в RectLightAtlasSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1357 Записывает в IESAtlasSizeAndInvSize значение FVector4f(1, 1, 1, 1)
1358 Записывает в IESAtlasTexture значение GBlackTextureWithSRV->TextureRHI
1359 Записывает в IESAtlasSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1362 Записывает в SSProfilesTextureSizeAndInvSize значение FVector4f(1.f,1.f,1.f,1.f)
1363 Записывает в SSProfilesTexture значение GBlackTextureWithSRV->TextureRHI
1364 Записывает в SSProfilesSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1364 Операция — ;
1365 Записывает в SSProfilesTransmissionSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1368 Записывает в SSProfilesPreIntegratedTextureSizeAndInvSize значение FVector4f(1.f,1.f,1.f,1.f)
1369 Записывает в SSProfilesPreIntegratedTexture значение GBlackArrayTexture->TextureRHI
1370 Записывает в SSProfilesPreIntegratedSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1373 Записывает в SpecularProfileTextureSizeAndInvSize значение FVector4f(1.f,1.f,1.f,1.f)
1374 Записывает в SpecularProfileTexture значение GBlackArrayTexture->TextureRHI
1375 Записывает в SpecularProfileSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1378 Записывает в ToonProfileTextureSizeAndInvSize значение FVector4f(1.f, 1.f, 1.f, 1.f)
1379 Записывает в ToonProfileDitherPatternSizeAndInvSize значение FVector2f(1.f, 1.f)
1380 Записывает в ToonProfileTexture значение GBlackArrayTexture->TextureRHI
1381 Записывает в ToonProfileSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1383 Записывает в VTFeedbackBuffer значение GEmptyStructuredBufferWithUAV->UnorderedAccessViewRHI
1385 Записывает в BlueNoiseScalarTexture значение GBlackTextureWithSRV->TextureRHI
```

<a id="sym-1349370"></a>

## FInstancedViewUniformShaderParameters::FInstancedViewUniformShaderParameters

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1388 · function

```
FInstancedViewUniformShaderParameters::FInstancedViewUniformShaderParameters()
```

Передаёт управление FMemory::Memzero с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 1388–1391

```
1390 Вызывает FMemory::Memzero(*this)
```

<a id="sym-1349371"></a>

## FSharedSamplerState::InitRHI

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1393 · function

```
void FSharedSamplerState::InitRHI(FRHICommandListBase &)
```

AST · строки 1393–1408

```
1395 Объявляет — const float MipMapBias = UTexture2D::GetGlobalMipMapLODBias();
1397 Объявляет — const UTextureLODSettings* TextureLODSettings = UDeviceProfileManager::Get().GetActiveProfile()->GetTextureLODSettings();
1398 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer ( (ESamplerFilter)TextureLODSettings->GetSamplerFilter(TEXTUREGROUP_World), bWrap ? AM_Wrap : AM_Clamp, bWrap ? AM_Wrap : AM_Clamp, bWrap ? AM_Wrap : AM_Clamp, MipMapBias, TextureLODSettings->GetTextureLODGroup(TEXTUREGROUP_World).MaxAniso );
1407 Записывает в SamplerStateRHI значение RHICreateSamplerState(SamplerStateInitializer)
```

<a id="sym-1349372"></a>

## InitializeSharedSamplerStates

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1413 · function

```
void InitializeSharedSamplerStates()
```

AST · строки 1413–1422

```
1415 Если (!Wrap_WorldGroupSettings && FApp::CanEverRender())
1417   Записывает в Wrap_WorldGroupSettings значение new FSharedSamplerState(true)
1418   Записывает в Clamp_WorldGroupSettings значение new FSharedSamplerState(false)
1419   Вызывает BeginInitResource(Wrap_WorldGroupSettings)
1420   Вызывает BeginInitResource(Clamp_WorldGroupSettings)
```

<a id="sym-1349373"></a>

## FLightCacheInterface::CreatePrecomputedLightingUniformBuffer_RenderingThread

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1424 · function

```
void FLightCacheInterface::CreatePrecomputedLightingUniformBuffer_RenderingThread(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 1424–1443

```
1426 Объявляет — const bool bPrecomputedLightingParametersFromGPUScene = UseGPUScene(GShaderPlatformForFeatureLevel[FeatureLevel]) && bCanUsePrecomputedLightingParametersFromGPUScene;
1429 Если (!bPrecomputedLightingParametersFromGPUScene && (LightMap || ShadowMap))
1431   Объявляет — FPrecomputedLightingUniformParameters Parameters;
1432   Вызывает GetPrecomputedLightingParameters(FeatureLevel, Parameters, this)
1433   Если (PrecomputedLightingUniformBuffer)
1436     Вызывает FRHICommandListImmediate::Get().UpdateUniformBuffer(PrecomputedLightingUniformBuffer, &Parameters)
1438   Иначе
1440     Записывает в PrecomputedLightingUniformBuffer значение FPrecomputedLightingUniformParameters::CreateUniformBuffer(Parameters, UniformBuffer_MultiFrame)
```

<a id="sym-1349374"></a>

## FLightCacheInterface::GetVirtualTextureLightmapProducer

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1445 · function

```
bool FLightCacheInterface::GetVirtualTextureLightmapProducer(ERHIFeatureLevel::Type FeatureLevel,FVirtualTextureProducerHandle & OutProducerHandle)
```

AST · строки 1445–1460

```
1447 Объявляет — const FLightMapInteraction LightMapInteraction = GetLightMapInteraction(FeatureLevel);
1448 Если (LightMapInteraction.GetType() == LMIT_Texture)
1450   Объявляет — const ULightMapVirtualTexture2D* VirtualTexture = LightMapInteraction.GetVirtualTexture();
1452   Если (VirtualTexture && !VirtualTexture->bPreviewLightmap)
1454     Объявляет — FVirtualTexture2DResource* Resource = (FVirtualTexture2DResource*)VirtualTexture->GetResource();
1455     Записывает в OutProducerHandle значение Resource->GetProducerHandle()
1456     Возвращает true
1459 Возвращает false
```

<a id="sym-1349375"></a>

## GetTextureSamplerState

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1464 · function

```
FRHISamplerState * GetTextureSamplerState(const UTexture * Texture,FRHISamplerState * Default)
```

AST · строки 1464–1472

```
1466 Объявляет — FRHISamplerState* Result = nullptr;
1467 Если (Texture && Texture->GetResource())
1469   Записывает в Result значение Texture->GetResource()->SamplerStateRHI
1471 Возвращает Result ? Result : Default
```

<a id="sym-1349376"></a>

## GetLightmapClusterResourceParameters

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1474 · function

```
void GetLightmapClusterResourceParameters(ERHIFeatureLevel::Type FeatureLevel,const FLightmapClusterResourceInput & Input,const IAllocatedVirtualTexture * AllocatedVT,FLightmapResourceClusterShaderParameters & Parameters)
```

AST · строки 1474–1577

```
1480 Объявляет — const bool bAllowHighQualityLightMaps = AllowHighQualityLightmaps(FeatureLevel);
1482 Объявляет — const bool bUseVirtualTextures = UseVirtualTextureLightmap(GetFeatureLevelShaderPlatform(FeatureLevel));
1484 Записывает в Parameters.LightMapTexture значение GBlackTexture->TextureRHI
1485 Записывает в Parameters.SkyOcclusionTexture значение GWhiteTexture->TextureRHI
1486 Записывает в Parameters.AOMaterialMaskTexture значение GBlackTexture->TextureRHI
1487 Записывает в Parameters.StaticShadowTexture значение GWhiteTexture->TextureRHI
1488 Записывает в Parameters.VTLightMapTexture значение GBlackTextureWithSRV->ShaderResourceViewRHI
1489 Записывает в Parameters.VTLightMapTexture_1 значение GBlackTextureWithSRV->ShaderResourceViewRHI
1490 Записывает в Parameters.VTSkyOcclusionTexture значение GWhiteTextureWithSRV->ShaderResourceViewRHI
1491 Записывает в Parameters.VTAOMaterialMaskTexture значение GBlackTextureWithSRV->ShaderResourceViewRHI
1492 Записывает в Parameters.VTStaticShadowTexture значение GWhiteTextureWithSRV->ShaderResourceViewRHI
1493 Записывает в Parameters.LightmapVirtualTexturePageTable0 значение GBlackUintTexture->TextureRHI
1494 Записывает в Parameters.LightmapVirtualTexturePageTable1 значение GBlackUintTexture->TextureRHI
1495 Записывает в Parameters.LightMapSampler значение GBlackTexture->SamplerStateRHI
1496 Записывает в Parameters.LightMapSampler_1 значение GBlackTexture->SamplerStateRHI
1497 Записывает в Parameters.SkyOcclusionSampler значение GWhiteTexture->SamplerStateRHI
1498 Записывает в Parameters.AOMaterialMaskSampler значение GBlackTexture->SamplerStateRHI
1499 Записывает в Parameters.StaticShadowTextureSampler значение GWhiteTexture->SamplerStateRHI
1501 Если (bUseVirtualTextures)
1504   Объявляет — const ULightMapVirtualTexture2D* VirtualTexture = Input.LightMapVirtualTextures[bAllowHighQualityLightMaps ? 0 : 1];
1505   Если (VirtualTexture && AllocatedVT)
1508     Записывает в Parameters.VTLightMapTexture значение AllocatedVT->GetPhysicalTextureSRV((uint32)ELightMapVirtualTextureType::LightmapLayer0, false)
1509     Записывает в Parameters.VTLightMapTexture_1 значение AllocatedVT->GetPhysicalTextureSRV((uint32)ELightMapVirtualTextureType::LightmapLayer1, false)
1511     Если (VirtualTexture->HasLayerForType(ELightMapVirtualTextureType::SkyOcclusion))
1513       Записывает в Parameters.VTSkyOcclusionTexture значение AllocatedVT->GetPhysicalTextureSRV((uint32)ELightMapVirtualTextureType::SkyOcclusion, false)
1515     Иначе
1517       Записывает в Parameters.VTSkyOcclusionTexture значение GWhiteTextureWithSRV->ShaderResourceViewRHI
1520     Если (VirtualTexture->HasLayerForType(ELightMapVirtualTextureType::AOMaterialMask))
1522       Записывает в Parameters.VTAOMaterialMaskTexture значение AllocatedVT->GetPhysicalTextureSRV((uint32)ELightMapVirtualTextureType::AOMaterialMask, false)
1524     Иначе
1526       Записывает в Parameters.VTAOMaterialMaskTexture значение GBlackTextureWithSRV->ShaderResourceViewRHI
1529     Если (VirtualTexture->HasLayerForType(ELightMapVirtualTextureType::ShadowMask))
1531       Записывает в Parameters.VTStaticShadowTexture значение AllocatedVT->GetPhysicalTextureSRV((uint32)ELightMapVirtualTextureType::ShadowMask, false)
1533     Иначе
1535       Записывает в Parameters.VTStaticShadowTexture значение GWhiteTextureWithSRV->ShaderResourceViewRHI
1538     Объявляет — FRHITexture* PageTable0 = AllocatedVT->GetPageTableTexture(0u);
1539     Записывает в Parameters.LightmapVirtualTexturePageTable0 значение PageTable0
1540     Если (AllocatedVT->GetNumPageTableTextures() > 1u)
1542       Вызывает check(AllocatedVT->GetNumPageTableTextures() == 2u)
1543       Записывает в Parameters.LightmapVirtualTexturePageTable1 значение AllocatedVT->GetPageTableTexture(1u)
1545     Иначе
1547       Записывает в Parameters.LightmapVirtualTexturePageTable1 значение PageTable0
1550     Объявляет — const uint32 MaxAniso = 4;
1551     Записывает в Parameters.LightMapSampler значение TStaticSamplerState<SF_AnisotropicLinear, AM_Clamp, AM_Clamp, AM_Clamp, 0, MaxAniso>::GetRHI()
1552     Записывает в Parameters.LightMapSampler_1 значение TStaticSamplerState<SF_AnisotropicLinear, AM_Clamp, AM_Clamp, AM_Clamp, 0, MaxAniso>::GetRHI()
1553     Записывает в Parameters.SkyOcclusionSampler значение TStaticSamplerState<SF_AnisotropicLinear, AM_Clamp, AM_Clamp, AM_Clamp, 0, MaxAniso>::GetRHI()
1554     Записывает в Parameters.AOMaterialMaskSampler значение TStaticSamplerState<SF_AnisotropicLinear, AM_Clamp, AM_Clamp, AM_Clamp, 0, MaxAniso>::GetRHI()
1555     Записывает в Parameters.StaticShadowTextureSampler значение TStaticSamplerState<SF_AnisotropicLinear, AM_Clamp, AM_Clamp, AM_Clamp, 0, MaxAniso>::GetRHI()
1558 Иначе
1560   Объявляет — const UTexture2D* LightMapTexture = Input.LightMapTextures[bAllowHighQualityLightMaps ? 0 : 1];
1562   Записывает в Parameters.LightMapTexture значение LightMapTexture ? LightMapTexture->TextureReference.TextureReferenceRHI.GetReference() : GBlackTexture->TextureRHI
1563   Записывает в Parameters.SkyOcclusionTexture значение Input.SkyOcclusionTexture ? Input.SkyOcclusionTexture->TextureReference.TextureReferenceRHI.GetReference() : GWhiteTexture->TextureRHI
1564   Записывает в Parameters.AOMaterialMaskTexture значение Input.AOMaterialMaskTexture ? Input.AOMaterialMaskTexture->TextureReference.TextureReferenceRHI.GetReference() : GBlackTexture->TextureRHI
1566   Записывает в Parameters.LightMapSampler значение GetTextureSamplerState(LightMapTexture, GBlackTexture->SamplerStateRHI)
1567   Записывает в Parameters.LightMapSampler_1 значение GetTextureSamplerState(LightMapTexture, GBlackTexture->SamplerStateRHI)
1568   Записывает в Parameters.SkyOcclusionSampler значение GetTextureSamplerState(Input.SkyOcclusionTexture, GWhiteTexture->SamplerStateRHI)
1569   Записывает в Parameters.AOMaterialMaskSampler значение GetTextureSamplerState(Input.AOMaterialMaskTexture, GBlackTexture->SamplerStateRHI)
1571   Записывает в Parameters.StaticShadowTexture значение Input.ShadowMapTexture ? Input.ShadowMapTexture->TextureReference.TextureReferenceRHI.GetReference() : GWhiteTexture->TextureRHI
1572   Записывает в Parameters.StaticShadowTextureSampler значение GetTextureSamplerState(Input.ShadowMapTexture, GWhiteTexture->SamplerStateRHI)
1574   Записывает в Parameters.LightmapVirtualTexturePageTable0 значение GBlackUintTexture->TextureRHI
1575   Записывает в Parameters.LightmapVirtualTexturePageTable1 значение GBlackUintTexture->TextureRHI
```

<a id="sym-1349377"></a>

## FDefaultLightmapResourceClusterUniformBuffer::InitRHI

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1579 · function

```
void FDefaultLightmapResourceClusterUniformBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 1579–1585

```
1581 Объявляет — FLightmapResourceClusterShaderParameters Parameters;
1582 Вызывает GetLightmapClusterResourceParameters(GMaxRHIFeatureLevel, FLightmapClusterResourceInput(), nullptr, Parameters)
1583 Вызывает SetContentsNoUpdate(Parameters)
1584 Вызывает Super::InitRHI(RHICmdList)
```

<a id="sym-1349378"></a>

## FLightCacheInterface::GetLightMapInteraction

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1590 · function

```
FLightMapInteraction FLightCacheInterface::GetLightMapInteraction(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 1590–1598

```
1592 Если (bGlobalVolumeLightmap)
1594   Возвращает FLightMapInteraction::GlobalVolume()
1597 Возвращает LightMap ? LightMap->GetInteraction(InFeatureLevel) : FLightMapInteraction()
```

<a id="sym-1349379"></a>

## FLightCacheInterface::GetShadowMapInteraction

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1600 · function

```
FShadowMapInteraction FLightCacheInterface::GetShadowMapInteraction(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 1600–1620

```
1602 Если (bGlobalVolumeLightmap)
1604   Возвращает FShadowMapInteraction::GlobalVolume()
1607 Объявляет — FShadowMapInteraction Interaction;
1608 Если (LightMap)
1612   Записывает в Interaction значение LightMap->GetShadowInteraction(InFeatureLevel)
1614 Если (Interaction.GetType() == SMIT_None && ShadowMap)
1616   Записывает в Interaction значение ShadowMap->GetInteraction()
1619 Возвращает Interaction
```

<a id="sym-1349380"></a>

## FLightCacheInterface::GetStaticInteraction

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1622 · function

```
ELightInteractionType FLightCacheInterface::GetStaticInteraction(const FLightSceneProxy * LightSceneProxy,const TArray<FGuid> & IrrelevantLights) const
```

AST · строки 1622–1662

```
1624 Если (bGlobalVolumeLightmap)
1626   Если (LightSceneProxy->HasStaticLighting())
1628     Возвращает LIT_CachedLightMap
1630   Иначе
1630     Если (LightSceneProxy->HasStaticShadowing())
1632       Возвращает LIT_CachedSignedDistanceFieldShadowMap2D
1634     Иначе
1636       Возвращает LIT_MAX
1640 Объявляет — ELightInteractionType Ret = LIT_MAX;
1643 Если (LightSceneProxy->HasStaticShadowing())
1645   Объявляет — const FGuid LightGuid = LightSceneProxy->GetLightGuid();
1647   Если (IrrelevantLights.Contains(LightGuid))
1649     Записывает в Ret значение LIT_CachedIrrelevant
1651   Иначе
1651     Если (LightMap && LightMap->ContainsLight(LightGuid))
1653       Записывает в Ret значение LIT_CachedLightMap
1655     Иначе
1655       Если (ShadowMap && ShadowMap->ContainsLight(LightGuid))
1657         Записывает в Ret значение LIT_CachedSignedDistanceFieldShadowMap2D
1661 Возвращает Ret
```

<a id="sym-1349381"></a>

## FMeshBatch::PreparePrimitiveUniformBuffer

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1664 · function

```
void FMeshBatch::PreparePrimitiveUniformBuffer(const FPrimitiveSceneProxy * PrimitiveSceneProxy,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 1664–1680

```
1668 Если (!UseGPUScene(GShaderPlatformForFeatureLevel[FeatureLevel]) || FeatureLevel == ERHIFeatureLevel::ES3_1)
1670   Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ElementIndex++)
1672     Объявляет — FMeshBatchElement& MeshElement = Elements[ElementIndex];
1674     Если (!MeshElement.PrimitiveUniformBuffer && !MeshElement.PrimitiveUniformBufferResource)
1676       Записывает в MeshElement.PrimitiveUniformBuffer значение PrimitiveSceneProxy->GetUniformBuffer()
```

<a id="sym-1349382"></a>

## FMeshBatch::Validate

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1683 · function

```
bool FMeshBatch::Validate(const FPrimitiveSceneProxy * PrimitiveSceneProxy,ERHIFeatureLevel::Type FeatureLevel) const
```

AST с фрагментами · строки 1683–1804

```
1685 Вызывает check(PrimitiveSceneProxy)
1687 Объявляет — const auto LogMeshError = [&](const FString& Error) -> bool { const FString VertexFactoryName = VertexFactory ? VertexFactory->GetType()->GetFName().ToString() : TEXT("nullptr"); const uint32 bVertexFactoryInitialized = (VertexFactory && VertexFactory->IsInitialized()) ? 1 : 0; ensureMsgf(false, TEXT("FMeshBatch was not properly setup. %s.\n\tVertexFactory[Name: %s, Initialized: %u]\n\tPrimitiveSceneProxy[Level: %s, Owner: %s, Resource: %s]"), *Error, *VertexFactoryName, bVertexFactoryInitialized, *PrimitiveSceneProxy->GetLevelName().ToString(), *PrimitiveSceneProxy->GetOwnerName().ToString(), *PrimitiveSceneProxy->GetResourceName().ToString()); return false; };
1704 Если (!MaterialRenderProxy)
1706   Возвращает LogMeshError(TEXT("Mesh has a null material render proxy!"))
1709 Если (!PrimitiveSceneProxy->VerifyUsedMaterial(MaterialRenderProxy))
1711   Возвращает LogMeshError(TEXT("Mesh material is not marked as used by the primitive scene proxy."))
1714 Если (!VertexFactory)
1716   Возвращает LogMeshError(TEXT("Mesh has a null vertex factory!"))
1719 Если (!VertexFactory->IsInitialized())
1721   Возвращает LogMeshError(TEXT("Mesh has an uninitialized vertex factory!"))
1724 Цикл — for (int32 Index = 0; Index < Elements.Num(); ++Index)
1726   Объявляет — const FMeshBatchElement& MeshBatchElement = Elements[Index];
1728   Если (MeshBatchElement.IndexBuffer)
1730     Если (const FRHIBuffer* IndexBufferRHI = MeshBatchElement.IndexBuffer->IndexBufferRHI)
1732       Объявляет — const uint32 IndexCount = GetVertexCountForPrimitiveCount(MeshBatchElement.NumPrimitives, Type);
1733       Объявляет — const uint32 IndexBufferSize = IndexBufferRHI->GetSize();
1736       Если (IndexBufferSize != 0 && (MeshBatchElement.FirstIndex + IndexCount) * IndexBufferRHI->GetStride() > IndexBufferSize)
1738         Возвращает LogMeshError(FString::Printf( TEXT("MeshBatchElement %d, Material '%s', index range extends past index buffer bounds: Start %u, Count %u, Buffer Size %u, Buffer stride %u"), Index, MaterialRenderProxy ? *MaterialRenderProxy->GetFriendlyName() : TEXT("nullptr"), MeshBatchElement.FirstIndex, IndexCount, IndexBufferRHI->GetSize(), IndexBufferRHI->GetStride()))
1744     Иначе
1746       Возвращает LogMeshError(FString::Printf( TEXT("FMeshElementCollector::AddMesh - On MeshBatchElement %d, Material '%s', index buffer object has null RHI resource"), Index, MaterialRenderProxy ? *MaterialRenderProxy->GetFriendlyName() : TEXT("nullptr")))
1753 Объявляет — const bool bVFSupportsPrimitiveIdStream = VertexFactory->GetType()->SupportsPrimitiveIdStream();
1754 Объявляет — const bool bVFRequiresPrimitiveUniformBuffer = PrimitiveSceneProxy->DoesVFRequirePrimitiveUniformBuffer();
1756 Если (!bVFRequiresPrimitiveUniformBuffer && !bVFSupportsPrimitiveIdStream)
1758   Возвращает LogMeshError(TEXT("PrimitiveSceneProxy has bVFRequiresPrimitiveUniformBuffer disabled yet tried to draw with a vertex factory that did not support PrimitiveIdStream"))
1762 Если (PrimitiveSceneProxy->SupportsGPUScene() && !(VertexFactory->SupportsGPUScene(FeatureLevel) || bVFRequiresPrimitiveUniformBuffer))
1764   Возвращает LogMeshError(TEXT("PrimitiveSceneProxy has SupportsGPUScene() does not match VertexFactory->SupportsGPUScene() or bVFRequiresPrimitiveUniformBuffer"))
1766 Объявляет — const bool bUseGPUScene = UseGPUScene(GShaderPlatformForFeatureLevel[FeatureLevel]);
1768 Объявляет — const bool bPrimitiveShaderDataComesFromSceneBuffer = bUseGPUScene && VertexFactory->GetPrimitiveIdStreamIndex(FeatureLevel, EVertexInputStreamType::Default) >= 0;
1770 Объявляет — const bool bPrimitiveHasUniformBuffer = PrimitiveSceneProxy->GetUniformBuffer() != nullptr;
1772 Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ElementIndex++)
1774   Объявляет — const FMeshBatchElement& MeshElement = Elements[ElementIndex];
1778   Если (bPrimitiveShaderDataComesFromSceneBuffer && Elements[ElementIndex].PrimitiveUniformBuffer && !bVFRequiresPrimitiveUniformBuffer)
1781     Если (FeatureLevel > ERHIFeatureLevel::ES3_1)
1784       Вызывает LogMeshError( TEXT("FMeshBatch was assigned a PrimitiveUniformBuffer even though the vertex factory fetches primitive shader data through the GPUScene buffer. ") TEXT("The assigned PrimitiveUniformBuffer cannot be respected. Use PrimitiveUniformBufferResource instead for dynamic primitive data, or leave ") TEXT("both null to get FPrimitiveSceneProxy->UniformBuffer"))
1791   Объявляет — const bool bValidPrimitiveData = bPrimitiveShaderDataComesFromSceneBuffer || bPrimitiveHasUniformBuffer || Elements[ElementIndex].PrimitiveUniformBuffer || Elements[ElementIndex].PrimitiveUniformBufferResource;
1797   Если (!bValidPrimitiveData)
1799     Возвращает LogMeshError(TEXT("No primitive uniform buffer was specified and the vertex factory does not have a valid primitive id stream"))
1803 Возвращает true
```

<a id="sym-1349383"></a>

## FMeshBatch::Validate::__anonbb34f1030102

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1688 · function

```
bool FMeshBatch::Validate::__anonbb34f1030102(const FString& Error)
```

Лямбда AST · строки 1688–1702

```
1687 Захват лямбды — [&]
1689 Объявляет — const FString VertexFactoryName = VertexFactory ? VertexFactory->GetType()->GetFName().ToString() : TEXT("nullptr");
1690 Объявляет — const uint32 bVertexFactoryInitialized = (VertexFactory && VertexFactory->IsInitialized()) ? 1 : 0;
1692 Вызывает ensureMsgf(false, TEXT("FMeshBatch was not properly setup. %s.\n\tVertexFactory[Name: %s, Initialized: %u]\n\tPrimitiveSceneProxy[Level: %s, Owner: %s, Resource: %s]"), *Error, *VertexFactoryName, bVertexFactoryInitialized, *PrimitiveSceneProxy->GetLevelName().ToString(), *PrimitiveSceneProxy->GetOwnerName().ToString(), *PrimitiveSceneProxy->GetResourceName().ToString())
1701 Возвращает false
```

<a id="sym-1349384"></a>

## FDefaultMobileReflectionCaptureUniformBuffer::InitRHI

Source/Runtime/Engine/Private/SceneManagement.cpp, строка 1809 · function

```
void FDefaultMobileReflectionCaptureUniformBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 1809–1819

```
1811 Объявляет — FMobileReflectionCaptureShaderParameters Parameters;
1812 Записывает в Parameters.Params значение FVector4f(1.f, 0.f, 0.f, 0.f)
1813 Записывает в Parameters.Texture значение GBlackTextureCube->TextureRHI
1814 Записывает в Parameters.TextureSampler значение GBlackTextureCube->SamplerStateRHI
1815 Записывает в Parameters.TextureBlend значение Parameters.Texture
1816 Записывает в Parameters.TextureBlendSampler значение Parameters.TextureSampler
1817 Вызывает SetContentsNoUpdate(Parameters)
1818 Вызывает Super::InitRHI(RHICmdList)
```

<a id="sym-1349385"></a>

## FRelativeViewMatrices::Create

Source/Runtime/Engine/Private/SceneRelativeViewMatrices.cpp, строка 8 · function

```
FRelativeViewMatrices FRelativeViewMatrices::Create(const FViewMatrices & Matrices,const FViewMatrices & PrevMatrices)
```

AST · строки 8–18

```
10 Объявляет — FInitializer Initializer;
11 Записывает в Initializer.ViewToWorld значение Matrices.GetViewToWorld()
12 Записывает в Initializer.WorldToView значение Matrices.GetWorldToView()
13 Записывает в Initializer.ViewToClip значение Matrices.GetViewToClip()
14 Записывает в Initializer.ClipToView значение Matrices.GetClipToView()
15 Записывает в Initializer.PrevViewToWorld значение PrevMatrices.GetViewToWorld()
16 Записывает в Initializer.PrevClipToView значение PrevMatrices.GetClipToView()
17 Возвращает Create(Initializer)
```

<a id="sym-1349386"></a>

## FRelativeViewMatrices::Create

Source/Runtime/Engine/Private/SceneRelativeViewMatrices.cpp, строка 20 · function

```
FRelativeViewMatrices FRelativeViewMatrices::Create(const FInitializer & Initializer)
```

AST · строки 20–45

```
22 Объявляет — const double TileSize = FLargeWorldRenderScalar::GetTileSize();
29 Объявляет — const FVector ViewOrigin = Initializer.ViewToWorld.GetOrigin();
30 Объявляет — const FVector ViewOriginTile = FLargeWorldRenderScalar::MakeQuantizedTile(ViewOrigin, 8.0);
32 Объявляет — FRelativeViewMatrices Result;
33 Записывает в Result.TilePosition значение (FVector3f)ViewOriginTile
34 Записывает в Result.RelativeWorldToView значение FLargeWorldRenderScalar::MakeFromRelativeWorldMatrix(ViewOriginTile * TileSize, Initializer.WorldToView)
35 Записывает в Result.ViewToRelativeWorld значение FLargeWorldRenderScalar::MakeToRelativeWorldMatrix(ViewOriginTile * TileSize, Initializer.ViewToWorld)
36 Записывает в Result.ViewToClip значение FMatrix44f(Initializer.ViewToClip)
37 Записывает в Result.ClipToView значение FMatrix44f(Initializer.ClipToView)
38 Записывает в Result.RelativeWorldToClip значение Result.RelativeWorldToView * Result.ViewToClip
39 Записывает в Result.ClipToRelativeWorld значение Result.ClipToView * Result.ViewToRelativeWorld
41 Записывает в Result.PrevViewToRelativeWorld значение FLargeWorldRenderScalar::MakeClampedToRelativeWorldMatrix(ViewOriginTile * TileSize, Initializer.PrevViewToWorld)
42 Записывает в Result.PrevClipToView значение FMatrix44f(Initializer.PrevClipToView)
43 Записывает в Result.PrevClipToRelativeWorld значение Result.PrevClipToView * Result.PrevViewToRelativeWorld
44 Возвращает Result
```

<a id="sym-1349387"></a>

## FDFRelativeViewMatrices::Create

Source/Runtime/Engine/Private/SceneRelativeViewMatrices.cpp, строка 48 · function

```
FDFRelativeViewMatrices FDFRelativeViewMatrices::Create(const FViewMatrices & Matrices,const FViewMatrices & PrevMatrices)
```

AST · строки 48–59

```
50 Объявляет — FInitializer Initializer;
51 Записывает в Initializer.ViewOrigin значение Matrices.GetViewOrigin()
52 Записывает в Initializer.ViewToWorld значение Matrices.GetViewToWorld()
53 Записывает в Initializer.WorldToView значение Matrices.GetWorldToView()
54 Записывает в Initializer.ViewToClip значение Matrices.GetViewToClip()
55 Записывает в Initializer.ClipToView значение Matrices.GetClipToView()
56 Записывает в Initializer.PrevViewToWorld значение PrevMatrices.GetViewToWorld()
57 Записывает в Initializer.PrevClipToView значение PrevMatrices.GetClipToView()
58 Возвращает Create(Initializer)
```

<a id="sym-1349388"></a>

## FDFRelativeViewMatrices::Create

Source/Runtime/Engine/Private/SceneRelativeViewMatrices.cpp, строка 61 · function

```
FDFRelativeViewMatrices FDFRelativeViewMatrices::Create(const FInitializer & Initializer)
```

AST · строки 61–78

```
63 Объявляет — FDFVector3 ViewOrigin(Initializer.ViewOrigin);
65 Объявляет — FDFRelativeViewMatrices Result;
66 Записывает в Result.PositionHigh значение ViewOrigin.High
67 Записывает в Result.RelativeWorldToView значение FDFInverseMatrix::MakeFromRelativeWorldMatrix(ViewOrigin.High, Initializer.WorldToView).M
68 Записывает в Result.ViewToRelativeWorld значение FDFMatrix::MakeToRelativeWorldMatrix(ViewOrigin.High, Initializer.ViewToWorld).M
69 Записывает в Result.ViewToClip значение FMatrix44f(Initializer.ViewToClip)
70 Записывает в Result.ClipToView значение FMatrix44f(Initializer.ClipToView)
71 Записывает в Result.RelativeWorldToClip значение Result.RelativeWorldToView * Result.ViewToClip
72 Записывает в Result.ClipToRelativeWorld значение Result.ClipToView * Result.ViewToRelativeWorld
74 Записывает в Result.PrevViewToRelativeWorld значение FDFMatrix::MakeClampedToRelativeWorldMatrix(ViewOrigin.High, Initializer.PrevViewToWorld).M
75 Записывает в Result.PrevClipToView значение FMatrix44f(Initializer.PrevClipToView)
76 Записывает в Result.PrevClipToRelativeWorld значение Result.PrevClipToView * Result.PrevViewToRelativeWorld
77 Возвращает Result
```

<a id="sym-1349389"></a>

## ISceneRenderBuilder::Create

Source/Runtime/Engine/Private/SceneRenderBuilderInterface.cpp, строка 8 · function

```
TUniquePtr<ISceneRenderBuilder> ISceneRenderBuilder::Create(FSceneInterface * SceneInterface)
```

AST · строки 8–11

```
10 Возвращает GetRendererModule().CreateSceneRenderBuilder(SceneInterface)
```

<a id="sym-1349390"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSceneTextures,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1349391"></a>

## IMPLEMENT_STATIC_UNIFORM_BUFFER_SLOT

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 15 · prototype

```
IMPLEMENT_STATIC_UNIFORM_BUFFER_SLOT(SceneTextures)
```

[Одноимённые определения макроса](macros.md#macro-676)

<a id="sym-1349392"></a>

## GetSceneTextureShaderParameters

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 19 · function

```
FSceneTextureShaderParameters GetSceneTextureShaderParameters(TRDGUniformBufferRef<FSceneTextureUniformParameters> UniformBuffer)
```

AST · строки 19–24

```
21 Объявляет — FSceneTextureShaderParameters Parameters;
22 Записывает в Parameters.SceneTextures значение UniformBuffer
23 Возвращает Parameters
```

<a id="sym-1349393"></a>

## GetSceneTextureShaderParameters

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 26 · function

```
FSceneTextureShaderParameters GetSceneTextureShaderParameters(TRDGUniformBufferRef<FMobileSceneTextureUniformParameters> UniformBuffer)
```

AST · строки 26–31

```
28 Объявляет — FSceneTextureShaderParameters Parameters;
29 Записывает в Parameters.MobileSceneTextures значение UniformBuffer
30 Возвращает Parameters
```

<a id="sym-1349394"></a>

## GetDefaultMobileSceneColorLowPrecisionFormat

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 33 · function

```
EPixelFormat GetDefaultMobileSceneColorLowPrecisionFormat(bool bRequiresAlphaChannel)
```

AST · строки 33–55

```
35 Объявляет — bool bShouldUseRGBRT = !bRequiresAlphaChannel && GPixelFormats[PF_R8G8B8].Supported && !!(GPixelFormats[PF_R8G8B8].Capabilities & EPixelFormatCapabilities::RenderTarget);
37 Если (UNLIKELY(GEngine && GEngine->XRSystem.IsValid() && GEngine->StereoRenderingDevice.IsValid()))
39   Объявляет — IStereoRenderTargetManager* RTManager = GEngine->StereoRenderingDevice->GetRenderTargetManager();
40   Если (LIKELY(RTManager))
42     Объявляет — EPixelFormat ActualFormat = RTManager->GetActualColorSwapchainFormat();
43     Если (LIKELY(ActualFormat != PF_Unknown))
45       Возвращает ActualFormat
49   Если (GEngine->StereoRenderingDevice->IsStandaloneStereoOnlyDevice())
51     Возвращает bShouldUseRGBRT ? PF_R8G8B8 : PF_R8G8B8A8
54 Возвращает bShouldUseRGBRT ? PF_R8G8B8 : PF_B8G8R8A8
```

<a id="sym-1349395"></a>

## GetMobileSceneColorFormat

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 57 · function

```
EPixelFormat GetMobileSceneColorFormat(bool bRequiresAlphaChannel)
```

AST · строки 57–98

```
59 Объявляет — EPixelFormat DefaultColorFormat;
60 Объявляет — const bool bUseLowPrecisionFormat = !IsMobileHDR() || !GSupportsRenderTargetFormat_PF_FloatRGBA;
61 Если (bUseLowPrecisionFormat)
63   Записывает в DefaultColorFormat значение GetDefaultMobileSceneColorLowPrecisionFormat(bRequiresAlphaChannel)
65 Иначе
67   Записывает в DefaultColorFormat значение bRequiresAlphaChannel ? PF_FloatRGBA : PF_FloatR11G11B10
70 Вызывает check(GPixelFormats[DefaultColorFormat].Supported)
72 Объявляет — EPixelFormat Format = DefaultColorFormat;
73 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.SceneColorFormat"));
74 Объявляет — int32 MobileSceneColor = CVar->GetValueOnAnyThread();
75 Выбор ветви — switch (MobileSceneColor)
77   Ветка 1
78     Записывает в Format значение PF_FloatRGBA
78     Выходит из ближайшего цикла или switch — break;
79   Ветка 2
80     Записывает в Format значение PF_FloatR11G11B10
80     Выходит из ближайшего цикла или switch — break;
81   Ветка 3
82     Если (bUseLowPrecisionFormat)
85       Вызывает checkSlow(DefaultColorFormat == GetDefaultMobileSceneColorLowPrecisionFormat(bRequiresAlphaChannel))
86       Записывает в Format значение DefaultColorFormat
88     Иначе
90       Записывает в Format значение GetDefaultMobileSceneColorLowPrecisionFormat(bRequiresAlphaChannel)
92     Выходит из ближайшего цикла или switch — break;
93   Ветка default
94     Выходит из ближайшего цикла или switch — break;
97 Возвращает GPixelFormats[Format].Supported ? Format : DefaultColorFormat
```

<a id="sym-1349396"></a>

## GetSceneColorFormat

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 100 · function

```
EPixelFormat GetSceneColorFormat(bool bRequiresAlphaChannel)
```

AST · строки 100–140

```
102 Объявляет — EPixelFormat Format = PF_FloatRGBA;
104 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SceneColorFormat"));
106 Выбор ветви — switch (CVar->GetValueOnAnyThread())
108   Ветка 0
109     Записывает в Format значение PF_R8G8B8A8
109     Выходит из ближайшего цикла или switch — break;
110   Ветка 1
111     Записывает в Format значение PF_A2B10G10R10
111     Выходит из ближайшего цикла или switch — break;
112   Ветка 2
113     Записывает в Format значение PF_FloatR11G11B10
113     Выходит из ближайшего цикла или switch — break;
114   Ветка 3
115     Записывает в Format значение PF_FloatRGB
115     Выходит из ближайшего цикла или switch — break;
116   Ветка 4
118     Выходит из ближайшего цикла или switch — break;
119   Ветка 5
120     Записывает в Format значение PF_A32B32G32R32F
120     Выходит из ближайшего цикла или switch — break;
124 Если (!GPixelFormats[Format].Supported)
126   Записывает в Format значение PF_FloatRGBA
129 Если (bRequiresAlphaChannel && !(Format == PF_FloatRGBA || Format == PF_A32B32G32R32F))
131   Вызывает UE_CALL_ONCE([]() { UE_LOGF(LogSceneTextures, Display, "Enforcing FloatRGBA scene color format due to alpha channel requirement."); } )
136   Записывает в Format значение PF_FloatRGBA
139 Возвращает Format
```

<a id="sym-1349397"></a>

## GetSceneColorFormat::__anon9fffbfe00102

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 132 · function

```
GetSceneColorFormat::__anon9fffbfe00102()
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — []
133 Вызывает UE_LOGF(LogSceneTextures, Display, "Enforcing FloatRGBA scene color format due to alpha channel requirement.")
```

<a id="sym-1349398"></a>

## GetSceneColorFormatAndCreateFlags

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 142 · function

```
void GetSceneColorFormatAndCreateFlags(ERHIFeatureLevel::Type FeatureLevel,bool bRequiresAlphaChannel,ETextureCreateFlags ExtraSceneColorCreateFlags,uint32 NumSamples,bool bMemorylessMSAA,EPixelFormat & SceneColorFormat,ETextureCreateFlags & SceneColorCreateFlags)
```

AST · строки 142–176

```
144 Объявляет — EShadingPath ShadingPath = GetFeatureLevelShadingPath(FeatureLevel);
145 Выбор ветви — switch (ShadingPath)
147   Ветка EShadingPath::Deferred
149     Записывает в SceneColorFormat значение GetSceneColorFormat(bRequiresAlphaChannel)
150     Выходит из ближайшего цикла или switch — break;
153   Ветка EShadingPath::Mobile
155     Записывает в SceneColorFormat значение GetMobileSceneColorFormat(bRequiresAlphaChannel)
156     Выходит из ближайшего цикла или switch — break;
159   Ветка default
160     Вызывает checkNoEntry()
163 Объявляет — const bool bIsMobilePlatform = ShadingPath == EShadingPath::Mobile;
165 Записывает в SceneColorCreateFlags значение TexCreate_RenderTargetable | TexCreate_ShaderResource | ExtraSceneColorCreateFlags
166 Объявляет — const ETextureCreateFlags sRGBFlag = (bIsMobilePlatform && IsMobileColorsRGB()) ? TexCreate_SRGB : TexCreate_None;
167 Если (FeatureLevel >= ERHIFeatureLevel::SM5 && NumSamples == 1)
169   Обновляет SceneColorCreateFlags операцией |= с TexCreate_UAV
171 Если (NumSamples > 1 && bMemorylessMSAA)
173   Обновляет SceneColorCreateFlags операцией |= с TexCreate_Memoryless
175 Обновляет SceneColorCreateFlags операцией |= с sRGBFlag
```

<a id="sym-1349399"></a>

## GetSceneDepthStencilCreateFlags

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 178 · function

```
ETextureCreateFlags GetSceneDepthStencilCreateFlags(uint32 NumSamples,bool bKeepDepthContent,bool bMemorylessMSAA,EShaderPlatform ShaderPlatform,ETextureCreateFlags ExtraSceneDepthCreateFlags)
```

AST · строки 178–191

```
180 Объявляет — ETextureCreateFlags DepthCreateFlags = TexCreate_DepthStencilTargetable | TexCreate_ShaderResource | TexCreate_InputAttachmentRead | ExtraSceneDepthCreateFlags;
182 Если (!bKeepDepthContent || (NumSamples > 1 && bMemorylessMSAA && (!IsMobilePlatform(ShaderPlatform) || !MobileUsesFullDepthPrepass(ShaderPlatform))))
184   Обновляет DepthCreateFlags операцией |= с TexCreate_Memoryless
186 Если (NumSamples == 1 && GRHISupportsDepthUAV)
188   Обновляет DepthCreateFlags операцией |= с TexCreate_UAV
190 Возвращает DepthCreateFlags
```

<a id="sym-1349400"></a>

## FSceneTexturesConfig::GetEditorPrimitiveNumSamples

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 193 · function

```
uint32 FSceneTexturesConfig::GetEditorPrimitiveNumSamples(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 193–222

```
195 Объявляет — uint32 SampleCount = 1;
197 Если (FeatureLevel >= ERHIFeatureLevel::SM5 && GRHISupportsMSAADepthSampleAccess)
199   Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.MSAA.CompositingSampleCount"));
201   Записывает в SampleCount значение CVar->GetValueOnAnyThread()
203   Если (SampleCount <= 1)
205     Записывает в SampleCount значение 1
207   Иначе
207     Если (SampleCount <= 2)
209       Записывает в SampleCount значение 2
211     Иначе
211       Если (SampleCount <= 4)
213         Записывает в SampleCount значение 4
215       Иначе
217         Записывает в SampleCount значение 8
221 Возвращает SampleCount
```

<a id="sym-1349401"></a>

## SetupMobileGBufferFlags

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 224 · function

```
void SetupMobileGBufferFlags(FGBufferBindings GBufferBindings[GBL_Num],bool bRequiresMultiPass)
```

AST · строки 224–265

```
226 Объявляет — ETextureCreateFlags AddFlags = TexCreate_InputAttachmentRead;
227 Объявляет — ETextureCreateFlags RemoveFlags = TexCreate_None;
229 Если (!bRequiresMultiPass)
232   Обновляет AddFlags операцией |= с TexCreate_Memoryless
234   Обновляет RemoveFlags операцией |= с TexCreate_UAV
236 Иначе
238   Обновляет RemoveFlags операцией |= с TexCreate_Memoryless
241 Цикл — for (uint32 Layout = 0; Layout < GBL_Num; ++Layout)
243   Объявляет — FGBufferBindings& Bindings = GBufferBindings[Layout];
245   Обновляет Bindings.GBufferA.Flags операцией |= с AddFlags
246   Обновляет Bindings.GBufferB.Flags операцией |= с AddFlags
247   Обновляет Bindings.GBufferC.Flags операцией |= с AddFlags
248   Обновляет Bindings.GBufferD.Flags операцией |= с AddFlags
249   Обновляет Bindings.GBufferE.Flags операцией |= с AddFlags
251   Обновляет Bindings.GBufferA.Flags операцией &= с (~RemoveFlags)
252   Обновляет Bindings.GBufferB.Flags операцией &= с (~RemoveFlags)
253   Обновляет Bindings.GBufferC.Flags операцией &= с (~RemoveFlags)
254   Обновляет Bindings.GBufferD.Flags операцией &= с (~RemoveFlags)
255   Обновляет Bindings.GBufferE.Flags операцией &= с (~RemoveFlags)
258   Объявляет — auto OverrideB8G8R8A8 = [](FGBufferBinding& Binding) { if (Binding.Format == PF_B8G8R8A8) Binding.Format = PF_R8G8B8A8; };
259   Вызывает OverrideB8G8R8A8(Bindings.GBufferA)
260   Вызывает OverrideB8G8R8A8(Bindings.GBufferB)
261   Вызывает OverrideB8G8R8A8(Bindings.GBufferC)
262   Вызывает OverrideB8G8R8A8(Bindings.GBufferD)
263   Вызывает OverrideB8G8R8A8(Bindings.GBufferE)
```

<a id="sym-1349402"></a>

## SetupMobileGBufferFlags::__anon9fffbfe00202

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 258 · function

```
SetupMobileGBufferFlags::__anon9fffbfe00202(FGBufferBinding& Binding)
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — []
258 Если (Binding.Format == PF_B8G8R8A8)
258   Записывает в Binding.Format значение PF_R8G8B8A8
```

<a id="sym-1349403"></a>

## MobileRequiresPreciseSceneDepthAux

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 267 · function

```
bool MobileRequiresPreciseSceneDepthAux(EShaderPlatform ShaderPlatform)
```

AST · строки 267–275

```
269 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.SceneDepthAux"));
270 Если (IsMobileDeferredShadingEnabled(ShaderPlatform) || CVar->GetValueOnAnyThread() == 2)
272   Возвращает true
274 Возвращает false
```

<a id="sym-1349404"></a>

## FSceneTexturesConfig::Init

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 277 · function

```
void FSceneTexturesConfig::Init(const FSceneTexturesConfigInitSettings & InitSettings)
```

AST · строки 277–356

```
279 Записывает в FeatureLevel значение InitSettings.FeatureLevel
280 Записывает в ShadingPath значение GetFeatureLevelShadingPath(FeatureLevel)
281 Записывает в ShaderPlatform значение GetFeatureLevelShaderPlatform(FeatureLevel)
282 Записывает в Extent значение InitSettings.Extent
287 Записывает в NumSamples значение GetDefaultMSAACount(FeatureLevel, GDynamicRHI->RHIGetPlatformTextureMaxSampleCount())
289 Записывает в EditorPrimitiveNumSamples значение GetEditorPrimitiveNumSamples(FeatureLevel)
290 Записывает в ColorFormat значение PF_Unknown
291 Записывает в ColorClearValue значение FClearValueBinding::Black
292 Записывает в DepthClearValue значение FClearValueBinding::DepthFar
293 Записывает в bRequiresAlphaChannel значение InitSettings.bRequiresAlphaChannel
294 Записывает в bRequireMultiView значение InitSettings.bRequireMultiView
295 Записывает в bIsUsingGBuffers значение IsUsingGBuffers(ShaderPlatform)
296 Записывает в bSupportsXRTargetManagerDepthAlloc значение InitSettings.bSupportsXRTargetManagerDepthAlloc
297 Записывает в ExtraSceneColorCreateFlags значение InitSettings.ExtraSceneColorCreateFlags
298 Записывает в ExtraSceneDepthCreateFlags значение InitSettings.ExtraSceneDepthCreateFlags
300 Вызывает BuildSceneColorAndDepthFlags()
302 Если (bIsUsingGBuffers)
304   Объявляет — FGBufferParams DefaultParams = FShaderCompileUtilities::FetchGBufferParamsRuntime(ShaderPlatform, GBL_Default);
307   Операция — struct FGBufferBindingCache { FGBufferParams GBufferParams; FGBufferBindings Bindings[GBL_Num]; bool bInitialized = false; }
313   Объявляет — static FGBufferBindingCache BindingCache;
315   Если (!BindingCache.bInitialized || BindingCache.GBufferParams != DefaultParams)
317     Цикл — for (uint32 Layout = 0; Layout < GBL_Num; ++Layout)
319       Записывает в GBufferParams[Layout] значение (Layout == GBL_Default) ? DefaultParams : FShaderCompileUtilities::FetchGBufferParamsRuntime(ShaderPlatform, (EGBufferLayout)Layout)
320       Объявляет — const FGBufferInfo GBufferInfo = FetchFullGBufferInfo(GBufferParams[Layout]);
322       Записывает в BindingCache.Bindings[Layout].GBufferA значение FindGBufferBindingByName(GBufferInfo, TEXT("GBufferA"), ShaderPlatform)
323       Записывает в BindingCache.Bindings[Layout].GBufferB значение FindGBufferBindingByName(GBufferInfo, TEXT("GBufferB"), ShaderPlatform)
324       Записывает в BindingCache.Bindings[Layout].GBufferC значение FindGBufferBindingByName(GBufferInfo, TEXT("GBufferC"), ShaderPlatform)
325       Записывает в BindingCache.Bindings[Layout].GBufferD значение FindGBufferBindingByName(GBufferInfo, TEXT("GBufferD"), ShaderPlatform)
326       Записывает в BindingCache.Bindings[Layout].GBufferE значение FindGBufferBindingByName(GBufferInfo, TEXT("GBufferE"), ShaderPlatform)
327       Записывает в BindingCache.Bindings[Layout].GBufferVelocity значение FindGBufferBindingByName(GBufferInfo, TEXT("Velocity"), ShaderPlatform)
331       Вызывает EnumRemoveFlags(BindingCache.Bindings[Layout].GBufferVelocity.Flags, TexCreate_DisableDCC)
334     Записывает в BindingCache.GBufferParams значение DefaultParams
335     Записывает в BindingCache.bInitialized значение true
337     Если (ShadingPath == EShadingPath::Mobile)
339       Объявляет — bool bRequiresMultiPass = false;
340       Вызывает ::SetupMobileGBufferFlags(BindingCache.Bindings, bRequiresMultiPass)
344   Цикл — for (uint32 Layout = 0; Layout < GBL_Num; ++Layout)
346     Записывает в GBufferBindings[Layout] значение BindingCache.Bindings[Layout]
350 Если (ShadingPath == EShadingPath::Mobile)
352   Записывает в bRequiresDepthAux значение MobileRequiresSceneDepthAux(ShaderPlatform) && !IsMobileTonemapSubpassEnabled(ShaderPlatform, InitSettings.bRequireMultiView)
353   Записывает в bPreciseDepthAux значение bPreciseDepthAux || MobileRequiresPreciseSceneDepthAux(ShaderPlatform)
354   Записывает в bCustomResolveSubpass значение IsMobileTonemapSubpassEnabledInline(ShaderPlatform, InitSettings.bRequireMultiView, NumSamples)
```

<a id="sym-1349405"></a>

## FSceneTexturesConfig::SetupMobileGBufferFlags

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 358 · function

```
void FSceneTexturesConfig::SetupMobileGBufferFlags(bool bRequiresMultiPass)
```

AST · строки 358–361

```
360 Вызывает ::SetupMobileGBufferFlags(GBufferBindings, bRequiresMultiPass)
```

<a id="sym-1349406"></a>

## FSceneTexturesConfig::BuildSceneColorAndDepthFlags

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 363 · function

```
void FSceneTexturesConfig::BuildSceneColorAndDepthFlags()
```

AST · строки 363–367

```
365 Вызывает GetSceneColorFormatAndCreateFlags(FeatureLevel, bRequiresAlphaChannel, ExtraSceneColorCreateFlags, NumSamples, bMemorylessMSAA, ColorFormat, ColorCreateFlags)
366 Записывает в DepthCreateFlags значение GetSceneDepthStencilCreateFlags(NumSamples, bKeepDepthContent, bMemorylessMSAA, ShaderPlatform, ExtraSceneDepthCreateFlags)
```

<a id="sym-1349407"></a>

## FSceneTexturesConfig::GetGBufferRenderTargetsInfo

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 369 · function

```
uint32 FSceneTexturesConfig::GetGBufferRenderTargetsInfo(FGraphicsPipelineRenderTargetsInfo & RenderTargetsInfo,EGBufferLayout Layout) const
```

AST · строки 369–430

```
371 Записывает в RenderTargetsInfo.NumSamples значение NumSamples
373 Объявляет — uint32 RenderTargetCount = 0;
376 Записывает в RenderTargetsInfo.RenderTargetFormats[RenderTargetCount] значение ColorFormat
377 Записывает в RenderTargetsInfo.RenderTargetFlags[RenderTargetCount++] значение ColorCreateFlags
380 Если (bIsUsingGBuffers)
382   Объявляет — const auto IncludeBindingIfValid = [&RenderTargetsInfo, &RenderTargetCount](const FGBufferBinding& GBufferBinding) { if (GBufferBinding.Index > 0) { RenderTargetsInfo.RenderTargetFormats[GBufferBinding.Index] = GBufferBinding.Format; RenderTargetsInfo.RenderTargetFlags[GBufferBinding.Index] = GBufferBinding.Flags; RenderTargetCount = FMath::Max(RenderTargetCount, (uint32)GBufferBinding.Index + 1); } };
392   Объявляет — const FGBufferBindings& Bindings = GBufferBindings[Layout];
393   Вызывает IncludeBindingIfValid(Bindings.GBufferA)
394   Вызывает IncludeBindingIfValid(Bindings.GBufferB)
395   Вызывает IncludeBindingIfValid(Bindings.GBufferC)
396   Вызывает IncludeBindingIfValid(Bindings.GBufferD)
397   Вызывает IncludeBindingIfValid(Bindings.GBufferE)
398   Вызывает IncludeBindingIfValid(Bindings.GBufferVelocity)
401 Иначе
401   Если (IsUsingBasePassVelocity(ShaderPlatform))
403     Объявляет — const FGBufferBinding& GBufferVelocity = GBufferBindings[GBL_Default].GBufferVelocity;
404     Записывает в RenderTargetsInfo.RenderTargetFormats[RenderTargetCount] значение GBufferVelocity.Format
405     Записывает в RenderTargetsInfo.RenderTargetFlags[RenderTargetCount++] значение GBufferVelocity.Flags
408 Если (bRequiresDepthAux)
410   Записывает в RenderTargetsInfo.RenderTargetFormats[RenderTargetCount] значение bPreciseDepthAux ? PF_R32_FLOAT : PF_R16F
411   Записывает в RenderTargetsInfo.RenderTargetFlags[RenderTargetCount++] значение TexCreate_RenderTargetable | TexCreate_ShaderResource | TexCreate_InputAttachmentRead
414 Если (bCustomResolveSubpass)
418   Записывает в RenderTargetsInfo.RenderTargetFormats[RenderTargetCount] значение IsAndroidPlatform(ShaderPlatform) ? PF_R8G8B8A8 : PF_B8G8R8A8
419   Записывает в RenderTargetsInfo.RenderTargetFlags[RenderTargetCount++] значение TexCreate_RenderTargetable | TexCreate_ShaderResource
423 Записывает в RenderTargetsInfo.RenderTargetsEnabled значение RenderTargetCount
426 Записывает в RenderTargetsInfo.MultiViewCount значение 0
427 Записывает в RenderTargetsInfo.bHasFragmentDensityAttachment значение false
429 Возвращает RenderTargetCount
```

<a id="sym-1349408"></a>

## FSceneTexturesConfig::GetGBufferRenderTargetsInfo::__anon9fffbfe00302

Source/Runtime/Engine/Private/SceneTexturesConfig.cpp, строка 383 · function

```
FSceneTexturesConfig::GetGBufferRenderTargetsInfo::__anon9fffbfe00302(const FGBufferBinding& GBufferBinding)
```

Лямбда AST · строки 383–390

```
382 Захват лямбды — [&RenderTargetsInfo, &RenderTargetCount]
384 Если (GBufferBinding.Index > 0)
386   Записывает в RenderTargetsInfo.RenderTargetFormats[GBufferBinding.Index] значение GBufferBinding.Format
387   Записывает в RenderTargetsInfo.RenderTargetFlags[GBufferBinding.Index] значение GBufferBinding.Flags
388   Записывает в RenderTargetCount значение FMath::Max(RenderTargetCount, (uint32)GBufferBinding.Index + 1)
```

<a id="sym-1349409"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/SceneUtils.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogSceneUtils)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1349410"></a>

## OnCustomDepthChanged

Source/Runtime/Engine/Private/SceneUtils.cpp, строка 25 · function

```
void OnCustomDepthChanged(IConsoleVariable * Var)
```

AST · строки 25–31

```
28 Вызывает FlushRenderingCommands()
29 Объявляет — FGlobalComponentReregisterContext ReregisterContext;
30 Записывает в GCustomDepthMode значение CVarCustomDepth.GetValueOnAnyThread()
```

<a id="sym-1349411"></a>

## InitCustomDepth

Source/Runtime/Engine/Private/SceneUtils.cpp, строка 33 · function

```
void InitCustomDepth()
```

AST · строки 33–36

```
35 Вызывает CVarCustomDepth.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnCustomDepthChanged))
```

<a id="sym-1349412"></a>

## GetCustomDepthMode

Source/Runtime/Engine/Private/SceneUtils.cpp, строка 38 · function

```
ECustomDepthMode GetCustomDepthMode()
```

AST · строки 38–47

```
40 Выбор ветви — switch (GCustomDepthMode)
42   Ветка 1
43   Ветка 2
43     Возвращает ECustomDepthMode::Enabled
44   Ветка 3
44     Возвращает ECustomDepthMode::EnabledWithStencil
46 Возвращает ECustomDepthMode::Disabled
```

<a id="sym-1349413"></a>

## IsMobilePropagateAlphaEnabled

Source/Runtime/Engine/Private/SceneUtils.cpp, строка 49 · function

```
bool IsMobilePropagateAlphaEnabled(EShaderPlatform Platform)
```

AST · строки 49–52

```
51 Возвращает IsMobilePlatform(Platform) && (FPlatformMisc::GetMobilePropagateAlphaSetting() > 0)
```

<a id="sym-1349414"></a>

## IsMobileTonemapSubpassEnabled

Source/Runtime/Engine/Private/SceneUtils.cpp, строка 54 · function

```
bool IsMobileTonemapSubpassEnabled(EShaderPlatform Platform,bool bMultiViewRendering)
```

AST · строки 54–58

```
56 Объявляет — static auto* MobileTonemapSubpassPathCvar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.TonemapSubpass"));
57 Возвращает ((MobileTonemapSubpassPathCvar && (MobileTonemapSubpassPathCvar->GetValueOnAnyThread() == 1)) || bMultiViewRendering) && IsMobileHDR() && !IsMobileDeferredShadingEnabled(Platform)
```

<a id="sym-1349415"></a>

## IsMobileTonemapSubpassEnabledInline

Source/Runtime/Engine/Private/SceneUtils.cpp, строка 60 · function

```
bool IsMobileTonemapSubpassEnabledInline(EShaderPlatform Platform,bool bMultiViewRendering,uint32 NumMSAASamples)
```

AST · строки 60–64

```
63 Возвращает IsMobileTonemapSubpassEnabled(Platform, bMultiViewRendering) && IsVulkanPlatform(Platform) && (GRHISupportsMSAAShaderResolve || NumMSAASamples <= 1u)
```

<a id="sym-1349416"></a>

## IsMobileColorsRGB

Source/Runtime/Engine/Private/SceneUtils.cpp, строка 66 · function

```
bool IsMobileColorsRGB()
```

AST · строки 66–72

```
68 Объявляет — static auto* MobileUseHWsRGBEncodingCVAR = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.UseHWsRGBEncoding"));
69 Объявляет — const bool bMobileUseHWsRGBEncoding = (MobileUseHWsRGBEncodingCVAR && MobileUseHWsRGBEncodingCVAR->GetValueOnAnyThread() == 1);
71 Возвращает !IsMobileHDR() && bMobileUseHWsRGBEncoding
```

<a id="sym-1349417"></a>

## GetDefaultAntiAliasingMethod

Source/Runtime/Engine/Private/SceneUtils.cpp, строка 74 · function

```
EAntiAliasingMethod GetDefaultAntiAliasingMethod(const FStaticFeatureLevel InFeatureLevel)
```

AST · строки 74–148

```
76 Объявляет — EAntiAliasingMethod AntiAliasingMethod = EAntiAliasingMethod::AAM_None;
78 Если (InFeatureLevel == ERHIFeatureLevel::ES3_1)
80   Объявляет — static auto* MobileAntiAliasingCvar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.AntiAliasing"));
81   Записывает в AntiAliasingMethod значение EAntiAliasingMethod(FMath::Clamp<int32>(MobileAntiAliasingCvar->GetValueOnAnyThread(), 0, AAM_MAX))
84   Если (!IsMobileHDR() && AntiAliasingMethod != EAntiAliasingMethod::AAM_MSAA)
86     Записывает в AntiAliasingMethod значение EAntiAliasingMethod::AAM_None
89 Иначе
91   Объявляет — static auto* DefaultAntiAliasingCvar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.AntiAliasingMethod"));
92   Записывает в AntiAliasingMethod значение EAntiAliasingMethod(FMath::Clamp<int32>(DefaultAntiAliasingCvar->GetValueOnAnyThread(), 0, AAM_MAX))
95 Если (AntiAliasingMethod == AAM_MAX)
97   Вызывает ensureMsgf(false, TEXT("Unknown anti-aliasing method."))
98   Записывает в AntiAliasingMethod значение AAM_None
101 Объявляет — static auto* MSAACountCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.MSAACount"));
103 Объявляет — EShaderPlatform ShaderPlatform = GetFeatureLevelShaderPlatform(InFeatureLevel);
105 Если (AntiAliasingMethod == EAntiAliasingMethod::AAM_None)
109 Иначе
109   Если (AntiAliasingMethod == EAntiAliasingMethod::AAM_FXAA)
113   Иначе
113     Если (AntiAliasingMethod == EAntiAliasingMethod::AAM_TemporalAA)
117     Иначе
117       Если (AntiAliasingMethod == EAntiAliasingMethod::AAM_MSAA)
119         Если (MSAACountCVar->GetValueOnAnyThread() <= 0)
121           Записывает в AntiAliasingMethod значение EAntiAliasingMethod::AAM_None
123         Иначе
123           Если ((InFeatureLevel >= ERHIFeatureLevel::SM5 && !IsForwardShadingEnabled(ShaderPlatform)) || (IsMobilePlatform(ShaderPlatform) && IsMobileDeferredShadingEnabled(ShaderPlatform)))
127             Записывает в AntiAliasingMethod значение EAntiAliasingMethod::AAM_None
130       Иначе
130         Если (AntiAliasingMethod == EAntiAliasingMethod::AAM_TSR)
132           Если (!SupportsTSR(ShaderPlatform))
135             Записывает в AntiAliasingMethod значение AAM_TemporalAA
138         Иначе
138           Если (AntiAliasingMethod == EAntiAliasingMethod::AAM_SMAA)
142           Иначе
144             Вызывает unimplemented()
147 Возвращает AntiAliasingMethod
```

<a id="sym-1349418"></a>

## GetShortAntiAliasingName

Source/Runtime/Engine/Private/SceneUtils.cpp, строка 150 · function

```
const TCHAR * GetShortAntiAliasingName(EAntiAliasingMethod AntiAliasingMethod)
```

AST · строки 150–182

```
152 Если (AntiAliasingMethod == AAM_None)
154   Возвращает TEXT("None")
156 Иначе
156   Если (AntiAliasingMethod == AAM_FXAA)
158     Возвращает TEXT("FXAA")
160   Иначе
160     Если (AntiAliasingMethod == AAM_TemporalAA)
162       Возвращает TEXT("TAA")
164     Иначе
164       Если (AntiAliasingMethod == AAM_MSAA)
166         Возвращает TEXT("MSAA")
168       Иначе
168         Если (AntiAliasingMethod == AAM_TSR)
170           Возвращает TEXT("TSR")
172         Иначе
172           Если (AntiAliasingMethod == AAM_SMAA)
174             Возвращает TEXT("SMAA")
176           Иначе
178             Вызывает ensure(0)
181 Возвращает TEXT("UnknownAA")
```

<a id="sym-1349419"></a>

## GetDefaultMSAACount

Source/Runtime/Engine/Private/SceneUtils.cpp, строка 184 · function

```
uint32 GetDefaultMSAACount(const FStaticFeatureLevel InFeatureLevel,uint32 PlatformMaxSampleCount)
```

AST · строки 184–243

```
186 Объявляет — uint32 NumSamples = 1;
188 Объявляет — EAntiAliasingMethod AntiAliasingMethod = GetDefaultAntiAliasingMethod(InFeatureLevel);
190 Если (AntiAliasingMethod == EAntiAliasingMethod::AAM_MSAA)
192   Объявляет — static auto* MSAACountCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.MSAACount"));
194   Объявляет — EShaderPlatform ShaderPlatform = GetFeatureLevelShaderPlatform(InFeatureLevel);
196   Если (IsForwardShadingEnabled(ShaderPlatform) || (IsMobilePlatform(ShaderPlatform) && !IsMobileDeferredShadingEnabled(ShaderPlatform)))
198     Записывает в NumSamples значение FMath::Max(1, MSAACountCVar->GetValueOnAnyThread())
201     Записывает в NumSamples значение FMath::Min(NumSamples, PlatformMaxSampleCount)
203     Если (NumSamples != 1 && NumSamples != 2 && NumSamples != 4 && NumSamples != 8)
205       Вызывает UE_LOGF(LogSceneUtils, Warning, "Requested %d samples for MSAA, but this is not supported; falling back to 1 sample", NumSamples)
206       Записывает в NumSamples значение 1
210   Если (NumSamples > 1)
212     Объявляет — bool bRendererSupportMSAA = false;
214     Объявляет — FString FailedReason;
216     Объявляет — bool bRHISupportsMSAA = RHISupportsMSAA(ShaderPlatform);
219     Записывает в bRendererSupportMSAA значение bRHISupportsMSAA
221     Если (!bRendererSupportMSAA)
223       Записывает в FailedReason значение FString::Printf(TEXT("RHISupportsMSAA %d"), bRHISupportsMSAA ? 1 : 0)
227     Если (!bRendererSupportMSAA)
229       Объявляет — static bool bWarned = false;
231       Если (!bWarned)
233         Записывает в bWarned значение true
234         Вызывает UE_LOGF(LogSceneUtils, Log, "Requested %d samples for MSAA, but the platform doesn't support MSAA, failed reason : %ls", NumSamples, *FailedReason)
237       Записывает в NumSamples значение 1
242 Возвращает NumSamples
```

<a id="sym-1349420"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/SceneView.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY(LogBufferVisualization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1349421"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/SceneView.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY(LogNaniteVisualization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1349422"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/SceneView.cpp, строка 38 · prototype

```
DEFINE_LOG_CATEGORY(LogLumenVisualization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1349423"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/SceneView.cpp, строка 39 · prototype

```
DEFINE_LOG_CATEGORY(LogVirtualShadowMapVisualization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1349424"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/SceneView.cpp, строка 40 · prototype

```
DEFINE_LOG_CATEGORY(LogMultiView)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1349425"></a>

## IMPLEMENT_STATIC_UNIFORM_BUFFER_SLOT

Source/Runtime/Engine/Private/SceneView.cpp, строка 45 · prototype

```
IMPLEMENT_STATIC_UNIFORM_BUFFER_SLOT(View)
```

[Одноимённые определения макроса](macros.md#macro-676)

<a id="sym-1349426"></a>

## IMPLEMENT_STATIC_UNIFORM_BUFFER_SLOT

Source/Runtime/Engine/Private/SceneView.cpp, строка 46 · prototype

```
IMPLEMENT_STATIC_UNIFORM_BUFFER_SLOT(InstancedView)
```

[Одноимённые определения макроса](macros.md#macro-676)

<a id="sym-1349427"></a>

## GetHairStrandsDepthOfFieldUseHairDepth

Source/Runtime/Engine/Private/SceneView.cpp, строка 392 · function

```
bool GetHairStrandsDepthOfFieldUseHairDepth()
```

AST · строки 392–395

```
394 Возвращает GHairStrandsComposeDOFDepth > 0 ? 1 : 0
```

<a id="sym-1349428"></a>

## FSceneViewStateReference::~FSceneViewStateReference

Source/Runtime/Engine/Private/SceneView.cpp, строка 409 · function

```
FSceneViewStateReference::~FSceneViewStateReference()
```

AST · строки 409–420

```
411 Вызывает checkf(ShareOriginRefCount == 0, TEXT("FSceneViewStateReference:  ShareOrigin view states must be destroyed before their target."))
413 Если (ShareOriginTarget)
415   Операция — ShareOriginTarget->ShareOriginRefCount--
416   Записывает в ShareOriginTarget значение nullptr
419 Вызывает Destroy()
```

<a id="sym-1349429"></a>

## FSceneViewStateReference::AllocateInternal

Source/Runtime/Engine/Private/SceneView.cpp, строка 422 · function

```
void FSceneViewStateReference::AllocateInternal(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 422–432

```
424 Объявляет — FSceneViewStateInterface* ShareOriginInterface = nullptr;
425 Если (ShareOriginTarget)
427   Вызывает check(ShareOriginTarget->Reference)
428   Записывает в ShareOriginInterface значение ShareOriginTarget->Reference
431 Записывает в Reference значение GetRendererModule().AllocateViewState(FeatureLevel, ShareOriginInterface)
```

<a id="sym-1349430"></a>

## FSceneViewStateReference::Allocate

Source/Runtime/Engine/Private/SceneView.cpp, строка 434 · function

```
void FSceneViewStateReference::Allocate(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 434–442

```
436 Вызывает check(!Reference)
438 Вызывает AllocateInternal(FeatureLevel)
440 Записывает в GlobalListLink значение TLinkedList<FSceneViewStateReference*>(this)
441 Вызывает GlobalListLink.LinkHead(GetSceneViewStateList())
```

<a id="sym-1349431"></a>

## FSceneViewStateReference::ShareOrigin

Source/Runtime/Engine/Private/SceneView.cpp, строка 444 · function

```
void FSceneViewStateReference::ShareOrigin(FSceneViewStateReference * Target)
```

AST · строки 444–452

```
446 Вызывает checkf(ShareOriginTarget == nullptr, TEXT("FSceneViewStateReference:  Cannot call ShareOrigin twice."))
447 Вызывает checkf(ShareOriginRefCount == 0 && Target->ShareOriginTarget == nullptr, TEXT("FSceneViewStateReference:  ShareOrigin references cannot nest."))
448 Вызывает checkf(Reference == nullptr, TEXT("FSceneViewStateReference:  Must call ShareOrigin before calling Allocate."))
450 Записывает в ShareOriginTarget значение Target
451 Операция — Target->ShareOriginRefCount++
```

<a id="sym-1349432"></a>

## FSceneViewStateReference::Destroy

Source/Runtime/Engine/Private/SceneView.cpp, строка 454 · function

```
void FSceneViewStateReference::Destroy()
```

AST · строки 454–463

```
456 Вызывает GlobalListLink.Unlink()
458 Если (Reference)
460   Вызывает Reference->Destroy()
461   Записывает в Reference значение NULL
```

<a id="sym-1349433"></a>

## FSceneViewStateReference::GetSceneViewStateList

Source/Runtime/Engine/Private/SceneView.cpp, строка 465 · function

```
TLinkedList<FSceneViewStateReference * > * & FSceneViewStateReference::GetSceneViewStateList()
```

Границы Ctags · строки 465–469

```
467 Объявляет — static TLinkedList<FSceneViewStateReference*>* List = NULL;
468 Возвращает List
```

<a id="sym-1349434"></a>

## LexToString

Source/Runtime/Engine/Private/SceneView.cpp, строка 471 · function

```
FString LexToString(EMaterialQualityLevel::Type QualityLevel)
```

AST · строки 471–489

```
473 Выбор ветви — switch (QualityLevel)
475   Ветка EMaterialQualityLevel::Low
476     Возвращает TEXT("Low")
477   Ветка EMaterialQualityLevel::High
478     Возвращает TEXT("High")
479   Ветка EMaterialQualityLevel::Medium
480     Возвращает TEXT("Medium")
481   Ветка EMaterialQualityLevel::Epic
482     Возвращает TEXT("Epic")
483   Ветка EMaterialQualityLevel::Num
484     Возвращает TEXT("Default")
485   Ветка default
486     Выходит из ближайшего цикла или switch — break;
488 Возвращает TEXT("UnknownMaterialQualityLevel")
```

<a id="sym-1349435"></a>

## CreateInvDeviceZToWorldZTransform

Source/Runtime/Engine/Private/SceneView.cpp, строка 498 · function

```
FVector4f CreateInvDeviceZToWorldZTransform(const FMatrix & ProjMatrix)
```

AST · строки 498–575

```
519 Объявляет — float DepthMul = (float)ProjMatrix.M[2][2];
520 Объявляет — float DepthAdd = (float)ProjMatrix.M[3][2];
522 Если (DepthAdd == 0.f)
525   Записывает в DepthAdd значение 0.00000001f
549 Объявляет — bool bIsPerspectiveProjection = ProjMatrix.M[3][3] < 1.0f;
551 Если (bIsPerspectiveProjection)
553   Объявляет — float SubtractValue = DepthMul / DepthAdd;
557   Обновляет SubtractValue операцией -= с CVarSceneDepthFudgeFactor.GetValueOnAnyThread()
559   Возвращает FVector4f( 0.0f, 0.0f, 1.0f / DepthAdd, SubtractValue )
566 Иначе
568   Возвращает FVector4f( (float)(1.0f / ProjMatrix.M[2][2]), (float)(-ProjMatrix.M[3][2] / ProjMatrix.M[2][2] + 1.0f), 0.0f, 1.0f )
```

<a id="sym-1349436"></a>

## FSceneViewProjectionData::UpdateOrthoPlanes

Source/Runtime/Engine/Private/SceneView.cpp, строка 577 · function

```
bool FSceneViewProjectionData::UpdateOrthoPlanes(FSceneViewProjectionData * InOutProjectionData,float & NearPlane,float & FarPlane,float HalfOrthoWidth,bool bUseCameraHeightAsViewTarget)
```

AST · строки 577–615

```
579 Если (!InOutProjectionData || !CVarAllowOrthoNearPlaneCorrection.GetValueOnAnyThread())
581   Возвращает false
585 Объявляет — FVector ViewForward = InOutProjectionData->ViewRotationMatrix.GetColumn(2);
586 Вызывает ViewForward.Normalize()
588 Объявляет — float PlaneDifference = FarPlane - NearPlane;
589 Если (InOutProjectionData->CameraToViewTarget.Length() > 0)
592   Объявляет — FVector ViewTargetLocation = InOutProjectionData->ViewOrigin + InOutProjectionData->CameraToViewTarget;
594   Обновляет InOutProjectionData->ViewOrigin операцией += с InOutProjectionData->CameraToViewTarget +(ViewForward * NearPlane)
596   Записывает в InOutProjectionData->CameraToViewTarget значение ViewTargetLocation - InOutProjectionData->ViewOrigin
598 Иначе
604   Объявляет — float CameraHeightAdjustment = 0.0f;
605   Если (CVarOrthoCameraHeightAsViewTarget.GetValueOnAnyThread() && bUseCameraHeightAsViewTarget)
607     Записывает в CameraHeightAdjustment значение FMath::Abs(FMath::Min(InOutProjectionData->ViewOrigin.Z, HalfOrthoWidth)) * FMath::Abs(ViewForward.Z)
609   Обновляет InOutProjectionData->ViewOrigin операцией += с ViewForward * (CameraHeightAdjustment + NearPlane)
611 Записывает в NearPlane значение GDefaultUpdateOrthoNearPlane
612 Записывает в FarPlane значение NearPlane + PlaneDifference
614 Возвращает true
```

<a id="sym-1349437"></a>

## FSceneViewProjectionData::UpdateOrthoPlanes

Source/Runtime/Engine/Private/SceneView.cpp, строка 617 · function

```
bool FSceneViewProjectionData::UpdateOrthoPlanes(FMinimalViewInfo & MinimalViewInfo)
```

AST · строки 617–624

```
619 Если (MinimalViewInfo.bUpdateOrthoPlanes)
621   Возвращает UpdateOrthoPlanes(MinimalViewInfo.OrthoNearClipPlane, MinimalViewInfo.OrthoFarClipPlane, MinimalViewInfo.OrthoWidth/2.0f, MinimalViewInfo.bUseCameraHeightAsViewTarget)
623 Возвращает false
```

<a id="sym-1349438"></a>

## FSceneViewProjectionData::UpdateOrthoPlanes

Source/Runtime/Engine/Private/SceneView.cpp, строка 626 · function

```
bool FSceneViewProjectionData::UpdateOrthoPlanes(bool bUseCameraHeightAsViewTarget)
```

AST · строки 626–664

```
632 Если (IsPerspectiveProjection() || !CVarAllowOrthoNearPlaneCorrection.GetValueOnAnyThread() || ProjectionMatrix.M[2][2] == 0.0 || ProjectionMatrix.M[2][2] == ProjectionMatrix.M[2][3])
637   Возвращает false
641 Объявляет — float NearPlane = static_cast<float>(ProjectionMatrix.M[3][3] - ProjectionMatrix.M[3][2]) / (ProjectionMatrix.M[2][2] - ProjectionMatrix.M[2][3]);
642 Объявляет — float FarPlane = NearPlane - 1.0f/static_cast<float>(ProjectionMatrix.M[2][2]);
643 Объявляет — float PlaneDifference = FarPlane - NearPlane;
644 Если (FarPlane - NearPlane == 0.0f)
646   Возвращает false
649 Объявляет — float HalfInvOrthoWidth = static_cast<float>(ProjectionMatrix.M[0][0]);
650 Если (HalfInvOrthoWidth == 0.0f)
652   Возвращает false
654 Вызывает UpdateOrthoPlanes(NearPlane, FarPlane, 1.0f / HalfInvOrthoWidth, bUseCameraHeightAsViewTarget)
656 Объявляет — const float ZScale = 1.0f / (FarPlane - NearPlane);
657 Объявляет — const float ZOffset = -NearPlane;
660 Записывает в ProjectionMatrix.M[2][2] значение -ZScale
661 Записывает в ProjectionMatrix.M[3][2] значение 1.0f - (ZOffset * ZScale)
663 Возвращает true
```

<a id="sym-1349439"></a>

## FViewMatrices::Init

Source/Runtime/Engine/Private/SceneView.cpp, строка 666 · function

```
void FViewMatrices::Init(const FMinimalInitializer & Initializer)
```

AST · строки 666–758

```
668 Объявляет — FMatrix ViewRotationMatrix = Initializer.ViewRotationMatrix;
669 Объявляет — const FVector ViewRotationScaling = ViewRotationMatrix.ExtractScaling();
670 Вызывает ensureMsgf(FVector::Distance(ViewRotationScaling, FVector::OneVector) < UE_KINDA_SMALL_NUMBER, TEXT("ViewRotation matrix accumulated scaling (%f, %f, %f)"), ViewRotationScaling.X, ViewRotationScaling.Y, ViewRotationScaling.Z)
673 Записывает в ViewToClip значение AdjustProjectionMatrixForRHI(Initializer.ProjectionMatrix)
674 Записывает в ClipToView значение InvertProjectionMatrix(ViewToClip)
675 Записывает в ScreenToClipMatrix значение ScreenToClipProjectionMatrix()
677 Объявляет — FVector LocalViewOrigin = Initializer.ViewOrigin;
678 Если (!ViewRotationMatrix.GetOrigin().IsNearlyZero(0.0f))
680   Обновляет LocalViewOrigin операцией += с ViewRotationMatrix.InverseTransformPosition(FVector::ZeroVector)
681   Записывает в ViewRotationMatrix значение ViewRotationMatrix.RemoveTranslation()
684 Записывает в WorldToView значение FTranslationMatrix(-LocalViewOrigin) * ViewRotationMatrix
685 Записывает в HMDViewMatrixNoRoll значение Initializer.ViewRotationMatrix
688 Записывает в WorldToClip значение GetWorldToView() * GetViewToClip()
691 Записывает в ViewToWorld значение ViewRotationMatrix.GetTransposed() * FTranslationMatrix(LocalViewOrigin)
692 Записывает в ClipToWorld значение ClipToView * ViewToWorld
695 Записывает в ViewOrigin значение LocalViewOrigin
696 Записывает в PreViewTranslation значение -LocalViewOrigin
697 Записывает в CameraToViewTarget значение Initializer.CameraToViewTarget
699 Объявляет — FMatrix LocalTranslatedViewMatrix = ViewRotationMatrix;
700 Объявляет — FMatrix LocalInvTranslatedViewMatrix = LocalTranslatedViewMatrix.GetTransposed();
703 Записывает в TranslatedViewMatrix значение LocalTranslatedViewMatrix
704 Записывает в InvTranslatedViewMatrix значение LocalInvTranslatedViewMatrix
706 Записывает в OverriddenTranslatedViewMatrix значение LocalTranslatedViewMatrix
707 Записывает в OverriddenInvTranslatedViewMatrix значение LocalInvTranslatedViewMatrix
709 Записывает в TranslatedWorldToClip значение LocalTranslatedViewMatrix * ViewToClip
710 Записывает в ClipToTranslatedWorld значение ClipToView * LocalInvTranslatedViewMatrix
714 Объявляет — const bool bStereo = IStereoRendering::IsStereoEyePass(Initializer.StereoPass);
715 Объявляет — const float ScreenXScale = bStereo ? 2.0f : 1.0f;
716 Если (IsPerspectiveProjection())
718   Записывает в ProjectionScale.X значение ScreenXScale * FMath::Abs(ViewToClip.M[0][0])
719   Записывает в ProjectionScale.Y значение FMath::Abs(ViewToClip.M[1][1])
720   Записывает в PerProjectionDepthThicknessScale значение 1.0f
722 Иначе
725   Записывает в ProjectionScale значение FVector2D(ScreenXScale, 1.0f)
727   Если (CVarOrthoCalculateDepthThicknessScaling.GetValueOnAnyThread())
729     Объявляет — int8 Exponent = -FMath::Clamp(FMath::LogX(10, FMath::Abs(ClipToView.M[2][2])), 0, 9);
730     Записывает в PerProjectionDepthThicknessScale значение FMath::Pow(10, (float)Exponent)
732   Иначе
734     Записывает в PerProjectionDepthThicknessScale значение GOrthographicDepthThicknessScale
737 Записывает в ScreenScale значение FMath::Max( Initializer.ConstrainedViewRect.Size().X * 0.5f * ProjectionScale.X, Initializer.ConstrainedViewRect.Size().Y * 0.5f * ProjectionScale.Y )
742 Записывает в FirstPersonParams значение Initializer.FirstPersonParams
744 Если (FirstPersonParams.bUseParameters)
753   Объявляет — const float FOVCorrectionFactor = FirstPersonParams.FOVCorrectionFactor;
754   Объявляет — const FVector ScaleVector = FVector(FOVCorrectionFactor, FOVCorrectionFactor, 1.0f) * FirstPersonParams.Scale;
755   Записывает в WorldToFirstPerson значение TranslatedViewMatrix * FScaleMatrix(ScaleVector) * InvTranslatedViewMatrix
756   Записывает в FirstPersonToWorld значение TranslatedViewMatrix * FScaleMatrix(ScaleVector.Reciprocal()) * InvTranslatedViewMatrix
```

<a id="sym-1349440"></a>

## FViewMatrices::FViewMatrices

Source/Runtime/Engine/Private/SceneView.cpp, строка 760 · function

```
FViewMatrices::FViewMatrices(const FSceneViewInitOptions & InitOptions)
```

AST · строки 760–773

```
760 Инициализирует — : FViewMatrices()
762 Объявляет — FMinimalInitializer Initializer;
764 Записывает в Initializer.ViewRotationMatrix значение InitOptions.ViewRotationMatrix
765 Записывает в Initializer.ProjectionMatrix значение InitOptions.ProjectionMatrix
766 Записывает в Initializer.ViewOrigin значение InitOptions.ViewOrigin
767 Записывает в Initializer.CameraToViewTarget значение InitOptions.CameraToViewTarget
768 Записывает в Initializer.ConstrainedViewRect значение InitOptions.GetConstrainedViewRect()
769 Записывает в Initializer.StereoPass значение InitOptions.StereoPass
770 Записывает в Initializer.FirstPersonParams значение InitOptions.FirstPersonParams
772 Вызывает Init(Initializer)
```

<a id="sym-1349441"></a>

## FViewMatrices::FViewMatrices

Source/Runtime/Engine/Private/SceneView.cpp, строка 775 · function

```
FViewMatrices::FViewMatrices(const FMinimalInitializer & Initializer)
```

AST · строки 775–778

```
775 Инициализирует — : FViewMatrices()
777 Вызывает Init(Initializer)
```

<a id="sym-1349442"></a>

## FSceneViewOwner::FSceneViewOwner

Source/Runtime/Engine/Private/SceneView.cpp, строка 780 · function

```
FSceneViewOwner::FSceneViewOwner(const AActor * InActor)
```

AST · строки 780–786

```
781 Инициализирует — : ActorUniqueId(InActor ? InActor->GetUniqueID() : 0) #if !WITH_STATE_STREAM , Actor(InActor)
785 Пустое тело функции.
```

<a id="sym-1349443"></a>

## FSceneViewOwner::operator =

Source/Runtime/Engine/Private/SceneView.cpp, строка 789 · function

```
void FSceneViewOwner::operator =(const AActor * InActor)
```

AST · строки 789–793

```
791 Записывает в Actor значение InActor
792 Записывает в ActorUniqueId значение InActor ? InActor->GetUniqueID() : 0
```

<a id="sym-1349444"></a>

## FSceneView::SetupViewFrustum

Source/Runtime/Engine/Private/SceneView.cpp, строка 796 · function

```
void FSceneView::SetupViewFrustum()
```

AST · строки 796–850

```
798 Если (SceneViewInitOptions.OverrideFarClippingPlaneDistance > 0.0f)
800   Объявляет — const FPlane FarPlane(ViewMatrices.GetViewOrigin() + GetViewDirection() * SceneViewInitOptions.OverrideFarClippingPlaneDistance, GetViewDirection());
802   Вызывает GetViewFrustumBounds(ViewFrustum, ViewMatrices.GetWorldToClip(), FarPlane, true, false)
804 Иначе
807   Вызывает GetViewFrustumBounds(ViewFrustum, ViewMatrices.GetWorldToClip(), false)
812 Если (bIsSinglePassStereo && IStereoRendering::IsStereoEyeView(*this) && GEngine->StereoRenderingDevice.IsValid())
814   Записывает в StereoCullingFrustum значение MakeShared<FConvexVolume>()
816   Объявляет — FVector MonoLocation = ViewLocation;
817   Объявляет — FRotator MonoRotation = ViewRotation;
818   Вызывает GEngine->StereoRenderingDevice->CalculateStereoViewOffset(eSSE_MONOSCOPIC, MonoRotation, WorldToMetersScale, MonoLocation)
819   Объявляет — const FMatrix ViewRotationMatrix = FInverseRotationMatrix(MonoRotation) * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1));
824   Объявляет — const FMatrix ViewMatrixForCulling = FTranslationMatrix(-MonoLocation) * ViewRotationMatrix;
825   Объявляет — const FMatrix ViewProjForCulling = ViewMatrixForCulling * GEngine->StereoRenderingDevice->GetStereoProjectionMatrix(eSSE_MONOSCOPIC);
827   Если (SceneViewInitOptions.OverrideFarClippingPlaneDistance > 0.0f)
829     Объявляет — const FPlane FarPlane(ViewMatrices.GetViewOrigin() + GetViewDirection() * SceneViewInitOptions.OverrideFarClippingPlaneDistance, GetViewDirection());
831     Вызывает GetViewFrustumBounds(*StereoCullingFrustum, ViewProjForCulling, FarPlane, true, false)
833   Иначе
836     Вызывает GetViewFrustumBounds(*StereoCullingFrustum, ViewProjForCulling, false)
839   Записывает в CullingOrigin значение MonoLocation
841 Иначе
843   Записывает в StereoCullingFrustum значение nullptr
844   Записывает в CullingOrigin значение ViewMatrices.GetViewOrigin()
848 Записывает в bHasNearClippingPlane значение ViewMatrices.GetWorldToClip().GetFrustumNearPlane(NearClippingPlane)
849 Записывает в NearClippingDistance значение ViewMatrices.ComputeNearPlane()
```

<a id="sym-1349445"></a>

## ShadowFreezeCamera::Init

Source/Runtime/Engine/Private/SceneView.cpp, строка 857 · function

```
void ShadowFreezeCamera::Init(const FViewMatrices & Matrices)
```

AST · строки 857–872

```
859 Объявляет — const bool bShadowFreezeCamera = CVarShadowFreezeCamera.GetValueOnAnyThread() != 0;
861 Если (bShadowFreezeCamera)
863   Если (!Backup)
865     Вызывает Backup.Emplace(Matrices)
868 Иначе
870   Вызывает Backup.Reset()
```

<a id="sym-1349446"></a>

## FSceneView::FSceneView

Source/Runtime/Engine/Private/SceneView.cpp, строка 876 · function

```
FSceneView::FSceneView(const FSceneViewInitOptions & InitOptions)
```

AST с фрагментами · строки 876–1103

```
877 Инициализирует — : Family(InitOptions.ViewFamily) , State(InitOptions.SceneViewStateInterface) , DynamicMeshElementsShadowCullFrustum(nullptr) , PreShadowTranslation(FVector::ZeroVector) , ViewActor(InitOptions.ViewActor) , PlayerIndex(InitOptions.PlayerIndex) , Drawer(InitOptions.ViewElementDrawer) , UnscaledViewRect(InitOptions.GetConstrainedViewRect()) , UnconstrainedViewRect(InitOptions.GetViewRect()) , MaxShadowCascades(10) , ViewMatrices(InitOptions) , ViewLocation(InitOptions.ViewLocation) , ViewRotation(InitOptions.ViewRotation) , BaseHmdOrientation(EForceInit::ForceInit) , BaseHmdLocation(ForceInitToZero) , WorldToMetersScale(InitOptions.WorldToMetersScale) , ProjectionMatrixUnadjustedForRHI(InitOptions.ProjectionMatrix) , BackgroundColor(InitOptions.BackgroundColor) , OverlayColor(InitOptions.OverlayColor) , ColorScale(InitOptions.ColorScale) , SkylightScale(InitOptions.SkylightScale) , StereoPass(InitOptions.StereoPass) , StereoViewIndex(InitOptions.StereoViewIndex) , PrimaryViewIndex(INDEX_NONE) , bAllowCrossGPUTransfer(true) , bOverrideGPUMask(false) , GPUMask(FRHIGPUMask::GPU0()) , bRenderFirstInstanceOnly(false) , DiffuseOverrideParameter(FVector4(0,0,0,1)) , SpecularOverrideParameter(FVector4(0,0,0,1)) , NormalOverrideParameter(FVector4(0,0,0,1)) , RoughnessOverrideParameter(FVector2f(0,1)) , AmbientOcclusionOverrideParameter(0.0f, 1.0f) , MaterialTextureMipBias(0.f) , HiddenPrimitives(InitOptions.HiddenPrimitives) , ShowOnlyPrimitives(InitOptions.ShowOnlyPrimitives) , OriginOffsetThisFrame(InitOptions.OriginOffsetThisFrame) , LODDistanceFactor(InitOptions.LODDistanceFactor) , bCameraCut(InitOptions.bInCameraCut) , CursorPos(InitOptions.CursorPos) , bIsGameView(false) , bIsViewInfo(false) , bIsSceneCapture(InitOptions.bIsSceneCapture) , bIsSceneCaptureCube(InitOptions.bIsSceneCaptureCube) , bEyeAdaptationAllViewPixels(false) , bSceneCaptureUsesRayTracing(InitOptions.bSceneCaptureUsesRayTracing) , bIsReflectionCapture(InitOptions.bIsReflectionCapture) , bIsPlanarReflection(InitOptions.bIsPlanarReflection) , bIsVirtualTexture(false) , bIsOfflineRender(false) , bRenderSceneTwoSided(false) , bIsLocked(false) , bStaticSceneOnly(false) , bIsInstancedStereoEnabled(false) , bIsMultiViewportEnabled(false) , bIsMobileMultiViewEnabled(false) , bShouldBindInstancedViewUB(false) , bIsSinglePassStereo(false) , bForceCameraVisibilityReset(false) , bDisableDistanceBasedFadeTransitions(false) , bExcludeFromSceneTextureExtents(InitOptions.bExcludeFromSceneTextureExtents) , bForcePathTracerReset(false) , PathTracerSeedOffset(0) , UnderwaterDepth(-1.0f) , GlobalClippingPlane(FPlane(0, 0, 0, 0)) , LensPrincipalPointOffsetScale(0.0f, 0.0f, 1.0f, 1.0f) #if WITH_EDITOR , bAllowTranslucentPrimitivesInHitProxy( true ) , bHasSelectedComponents( false ) #endif , AntiAliasingMethod(AAM_None) , PrimaryScreenPercentageMethod(EPrimaryScreenPercentageMethod::SpatialUpscale) , FeatureLevel(InitOptions.ViewFamily ? InitOptions.ViewFamily->GetFeatureLevel() : GMaxRHIFeatureLevel)
951 Записывает в SceneViewInitOptions значение FSceneViewInitOptions(InitOptions)
953 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
954   Вызывает ShadowFreezeCamera::Init(ViewMatrices)
957 Объявляет — auto ShaderPlatform = GShaderPlatformForFeatureLevel[FeatureLevel];
963 Записывает в Aspects значение UE::StereoRenderUtils::FStereoShaderAspects(ShaderPlatform)
964 Записывает в bShouldBindInstancedViewUB значение Aspects.IsInstancedStereoEnabled() || Aspects.IsMobileMultiViewEnabled()
966 Если (Family && Family->bRequireMultiView && !Aspects.IsMobileMultiViewEnabled())
968   Вызывает UE_LOGF(LogMultiView, Fatal, "Family requires Mobile Multi-View, but it is not supported by the RHI and no fallback is available.")
971 Если (Aspects.IsSinglePassStereoEnabled())
973   Вызывает checkf((Aspects.IsInstancedStereoEnabled() || Aspects.IsMobileMultiViewEnabled()) && !(Aspects.IsInstancedStereoEnabled() && Aspects.IsMobileMultiViewEnabled()), TEXT("If single pass stereo is enabled, either instanced stereo or mobile multi-view needs to be enabled as well but not both."))
978   Объявляет — const bool bIsSingleViewCapture = (bIsSceneCapture || bIsReflectionCapture) && !bIsPlanarReflection;
979   Записывает в bIsInstancedStereoEnabled значение !bIsSingleViewCapture && Aspects.IsInstancedStereoEnabled()
982   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bIsMultiViewportEnabled = !bIsSingleViewCapture && Aspects.IsInstancedMultiViewportEnabled();
984   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Aspects.IsMobileMultiViewEnabled())
988   Записывает в bIsMobileMultiViewEnabled значение !bIsSingleViewCapture && Family && Family->bRequireMultiView
989   Записывает в MultiViewCount значение bIsMobileMultiViewEnabled ? 2 : 1
992   Записывает в bIsSinglePassStereo значение bIsInstancedStereoEnabled || bIsMobileMultiViewEnabled
997 Вызывает SetupViewFrustum()
1000 Записывает в bReverseCulling значение (Family && Family->Scene) ? ViewMatrices.GetWorldToView().Determinant() < 0.0f : false
1004 Записывает в InvDeviceZToWorldZTransform значение CreateInvDeviceZToWorldZTransform(ProjectionMatrixUnadjustedForRHI)
1006 Объявляет — static TConsoleVariableData<int32>* SortPolicyCvar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.TranslucentSortPolicy"));
1007 Записывает в TranslucentSortPolicy значение static_cast<ETranslucentSortPolicy::Type>(SortPolicyCvar->GetValueOnAnyThread())
1009 Записывает в TranslucentSortAxis значение GetDefault<URendererSettings>()->TranslucentSortAxis
1013 Если (IsInGameThread())
1015   Записывает в bIsGameView значение (Family && Family->Scene && Family->Scene->GetWorld() ) ? Family->Scene->GetWorld()->IsGameWorld() : false
1018 Если (ViewMatrices.IsPerspectiveProjection())
1020   Записывает в bUseFieldOfViewForLOD значение InitOptions.bUseFieldOfViewForLOD
1021   Записывает в FOV значение InitOptions.FOV
1022   Записывает в DesiredFOV значение InitOptions.DesiredFOV
1024 Иначе
1026   Записывает в bUseFieldOfViewForLOD значение false
1027   Записывает в FOV значение 0.0f
1028   Записывает в DesiredFOV значение 0.0f
1031 Записывает в DrawDynamicFlags значение EDrawDynamicFlags::None
1032 Записывает в bAllowTemporalJitter значение true
1034 Ветка препроцессора — #if WITH_EDITOR
1035   Записывает в bUsePixelInspector значение false
1037   Записывает в EditorViewBitflag значение InitOptions.EditorViewBitflag
1039   Записывает в SelectionOutlineColor значение GEngine->GetSelectionOutlineColor()
1040   Записывает в SubduedSelectionOutlineColor значение GEngine->GetSubduedSelectionOutlineColor()
1043 Вызывает SetupAntiAliasingMethod()
1045 Если (AntiAliasingMethod == AAM_TSR)
1047   Записывает в PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::TemporalUpscale
1049 Иначе
1049   Если (AntiAliasingMethod == AAM_TemporalAA && CVarEnableTemporalUpsample.GetValueOnAnyThread() != 0)
1051     Записывает в PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::TemporalUpscale
1054 Если (Family)
1057   Записывает в PrimaryViewIndex значение Family->Views.Num()
1058   Если (IStereoRendering::IsASecondaryView(*this))
1060     Вызывает check(Family->Views.Num() >= 1)
1061     Цикл с условием — while (--PrimaryViewIndex >= 0)
1063       Объявляет — const FSceneView* PrimaryView = Family->Views[PrimaryViewIndex];
1064       Если (IStereoRendering::IsAPrimaryView(*PrimaryView))
1066         Выходит из ближайшего цикла или switch — break;
1071   Если (Family->bResolveScene && Family->EngineShowFlags.PostProcessing)
1073     Записывает в EyeAdaptationViewState значение State
1076     Если (IStereoRendering::IsASecondaryView(*this))
1078       Вызывает check(Family->Views.Num() >= 1)
1079       Объявляет — const FSceneView* PrimaryView = Family->Views[PrimaryViewIndex];
1080       Если (IStereoRendering::IsAPrimaryView(*PrimaryView))
1082         Записывает в EyeAdaptationViewState значение PrimaryView->State
1088   Если (bIsSceneCaptureCube && Family->EngineShowFlags.PostProcessing && Family->Views.Num())
1090     Записывает в EyeAdaptationViewState значение Family->Views[0]->State
1094   Если (InitOptions.ExposureSceneViewStateInterface)
1096     Записывает в EyeAdaptationViewState значение InitOptions.ExposureSceneViewStateInterface
1100 Ветка препроцессора — #if DO_CHECK || USING_CODE_ANALYSIS
1101   Вызывает check(VerifyMembersChecks())
```

<a id="sym-1349447"></a>

## FSceneView::~FSceneView

Source/Runtime/Engine/Private/SceneView.cpp, строка 1105 · prototype

```
FSceneView::~FSceneView()
```

Явное объявление · строки 1105–1105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1349448"></a>

## FSceneView::GetShadowViewMatrices

Source/Runtime/Engine/Private/SceneView.cpp, строка 1108 · function

```
const FViewMatrices & FSceneView::GetShadowViewMatrices() const
```

Границы Ctags · строки 1108–1111

```
1110 Возвращает ShadowFreezeCamera::Backup ? *ShadowFreezeCamera::Backup : ViewMatrices
```

<a id="sym-1349449"></a>

## FSceneView::GetMultiViewCount

Source/Runtime/Engine/Private/SceneView.cpp, строка 1114 · function

```
int32 FSceneView::GetMultiViewCount() const
```

AST · строки 1114–1117

```
1116 Возвращает MultiViewCount
```

<a id="sym-1349450"></a>

## FSceneView::UsesMobileMultiViewShaders

Source/Runtime/Engine/Private/SceneView.cpp, строка 1119 · function

```
bool FSceneView::UsesMobileMultiViewShaders() const
```

Возвращает результат Aspects.IsMobileMultiViewEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1119–1122

```
1121 Возвращает Aspects.IsMobileMultiViewEnabled()
```

<a id="sym-1349451"></a>

## FSceneView::UsesInstancedStereoShaders

Source/Runtime/Engine/Private/SceneView.cpp, строка 1124 · function

```
bool FSceneView::UsesInstancedStereoShaders() const
```

Возвращает результат Aspects.IsInstancedStereoEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1124–1127

```
1126 Возвращает Aspects.IsInstancedStereoEnabled()
```

<a id="sym-1349452"></a>

## FSceneView::IsInstancedStereo

Source/Runtime/Engine/Private/SceneView.cpp, строка 1129 · function

```
bool FSceneView::IsInstancedStereo() const
```

AST · строки 1129–1132

```
1131 Возвращает bIsInstancedStereoEnabled && IStereoRendering::IsStereoEyeView(*this)
```

<a id="sym-1349453"></a>

## FSceneView::CreateStereoTextureDesc

Source/Runtime/Engine/Private/SceneView.cpp, строка 1134 · function

```
FRDGTextureDesc FSceneView::CreateStereoTextureDesc(FIntPoint Size,EPixelFormat Format,FClearValueBinding Clear,ETextureCreateFlags Flags) const
```

AST · строки 1134–1140

```
1136 Возвращает UsesMobileMultiViewShaders() ? FRDGTextureDesc::Create2DArray(Size, Format, Clear, Flags, MultiViewCount) : FRDGTextureDesc::Create2D(Size, Format, Clear, Flags)
```

<a id="sym-1349454"></a>

## FSceneView::VerifyMembersChecks

Source/Runtime/Engine/Private/SceneView.cpp, строка 1143 · function

```
bool FSceneView::VerifyMembersChecks() const
```

AST · строки 1143–1158

```
1145 Объявляет — bool bIsTemporalAccumulation = IsTemporalAccumulationBasedMethod(AntiAliasingMethod);
1147 Если (PrimaryScreenPercentageMethod == EPrimaryScreenPercentageMethod::TemporalUpscale)
1149   Вызывает checkf(bIsTemporalAccumulation, TEXT("ScreenPercentageMethod == EPrimaryScreenPercentageMethod::TemporalUpscale requires TAA, TSR or custom Temporal Upscaler"))
1152 Если (bIsTemporalAccumulation)
1154   Вызывает checkf(State, TEXT("TemporalAA requires the view to have a valid state."))
1157 Возвращает true
```

<a id="sym-1349455"></a>

## FSceneView::SetupAntiAliasingMethod

Source/Runtime/Engine/Private/SceneView.cpp, строка 1162 · function

```
void FSceneView::SetupAntiAliasingMethod()
```

AST · строки 1162–1205

```
1165 Объявляет — int32 Value = GetDefaultAntiAliasingMethod(FeatureLevel);
1166 Если (Value >= 0 && Value < AAM_MAX)
1168   Записывает в AntiAliasingMethod значение (EAntiAliasingMethod)Value
1172 Если (Family)
1174   Объявляет — const bool bWillApplyTemporalAA = Family->EngineShowFlags.PostProcessing || bIsPlanarReflection;
1176   Если (!bWillApplyTemporalAA || !Family->EngineShowFlags.AntiAliasing)
1178     Записывает в AntiAliasingMethod значение AAM_None
1181   Если (AntiAliasingMethod == AAM_TemporalAA)
1183     Если (!Family->EngineShowFlags.TemporalAA || !Family->bRealtimeUpdate || !SupportsGen4TAA(GetShaderPlatform()))
1185       Записывает в AntiAliasingMethod значение AAM_FXAA
1188   Иначе
1188     Если (AntiAliasingMethod == AAM_TSR)
1191       Если (!Family->EngineShowFlags.TemporalAA || !Family->bRealtimeUpdate || !SupportsTSR(GetShaderPlatform()))
1193         Записывает в AntiAliasingMethod значение AAM_FXAA
1197   Вызывает checkf(Family->GetTemporalUpscalerInterface() == nullptr, TEXT("ITemporalUpscaler should be set up in FSceneViewExtensionBase::BeginRenderViewFamily()"))
1201 Если (IsTemporalAccumulationBasedMethod(AntiAliasingMethod) && !State)
1203   Записывает в AntiAliasingMethod значение AAM_None
```

<a id="sym-1349456"></a>

## FSceneView::GetTemporalLODOrigin

Source/Runtime/Engine/Private/SceneView.cpp, строка 1207 · function

```
FVector FSceneView::GetTemporalLODOrigin(int32 Index,bool bUseLaggedLODTransition) const
```

AST · строки 1207–1218

```
1209 Если (bUseLaggedLODTransition && State)
1211   Объявляет — const FTemporalLODState& LODState = State->GetTemporalLODState();
1212   Если (LODState.TemporalLODLag != 0.0f)
1214     Возвращает LODState.TemporalLODViewOrigin[Index]
1217 Возвращает ViewMatrices.GetViewOrigin()
```

<a id="sym-1349457"></a>

## FSceneView::GetTemporalLODTransition

Source/Runtime/Engine/Private/SceneView.cpp, строка 1220 · function

```
float FSceneView::GetTemporalLODTransition() const
```

AST · строки 1220–1227

```
1222 Если (State)
1224   Возвращает State->GetTemporalLODTransition()
1226 Возвращает 0.0f
```

<a id="sym-1349458"></a>

## FSceneView::GetDistanceFieldTemporalSampleIndex

Source/Runtime/Engine/Private/SceneView.cpp, строка 1229 · function

```
uint32 FSceneView::GetDistanceFieldTemporalSampleIndex() const
```

AST · строки 1229–1236

```
1231 Если (State)
1233   Возвращает State->GetDistanceFieldTemporalSampleIndex()
1235 Возвращает 0
```

<a id="sym-1349459"></a>

## FSceneView::GetViewKey

Source/Runtime/Engine/Private/SceneView.cpp, строка 1238 · function

```
uint32 FSceneView::GetViewKey() const
```

AST · строки 1238–1245

```
1240 Если (State)
1242   Возвращает State->GetViewKey()
1244 Возвращает 0
```

<a id="sym-1349460"></a>

## FSceneView::GetOcclusionFrameCounter

Source/Runtime/Engine/Private/SceneView.cpp, строка 1247 · function

```
uint32 FSceneView::GetOcclusionFrameCounter() const
```

AST · строки 1247–1254

```
1249 Если (State)
1251   Возвращает State->GetOcclusionFrameCounter()
1253 Возвращает MAX_uint32
```

<a id="sym-1349461"></a>

## FSceneView::UpdateProjectionMatrix

Source/Runtime/Engine/Private/SceneView.cpp, строка 1256 · function

```
void FSceneView::UpdateProjectionMatrix(const FMatrix & NewProjectionMatrix)
```

AST · строки 1256–1269

```
1258 Записывает в ProjectionMatrixUnadjustedForRHI значение NewProjectionMatrix
1259 Записывает в InvDeviceZToWorldZTransform значение CreateInvDeviceZToWorldZTransform(ProjectionMatrixUnadjustedForRHI)
1262 Записывает в SceneViewInitOptions.ProjectionMatrix значение NewProjectionMatrix
1265 Объявляет — FViewMatrices NewViewMatrices = FViewMatrices(SceneViewInitOptions);
1266 Записывает в ViewMatrices значение NewViewMatrices
1268 Вызывает SetupViewFrustum()
```

<a id="sym-1349462"></a>

## FViewMatrices::UpdateViewMatrix

Source/Runtime/Engine/Private/SceneView.cpp, строка 1271 · function

```
void FViewMatrices::UpdateViewMatrix(const FVector & ViewLocation,const FRotator & ViewRotation)
```

AST · строки 1271–1300

```
1273 Записывает в ViewOrigin значение ViewLocation
1275 Объявляет — FMatrix ViewPlanesMatrix = FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1));
1281 Объявляет — const FMatrix ViewRotationMatrix = FInverseRotationMatrix(ViewRotation) * ViewPlanesMatrix;
1283 Записывает в WorldToView значение FTranslationMatrix(-ViewLocation) * ViewRotationMatrix
1284 Записывает в ViewToWorld значение ViewRotationMatrix.GetTransposed() * FTranslationMatrix(ViewLocation)
1287 Объявляет — FRotator HMDViewRotation = ViewRotation;
1288 Записывает в HMDViewRotation.Roll значение 0.f
1289 Записывает в HMDViewMatrixNoRoll значение FInverseRotationMatrix(HMDViewRotation) * ViewPlanesMatrix
1291 Записывает в PreViewTranslation значение -ViewOrigin
1293 Записывает в TranslatedViewMatrix значение ViewRotationMatrix
1294 Записывает в InvTranslatedViewMatrix значение TranslatedViewMatrix.GetTransposed()
1296 Записывает в OverriddenTranslatedViewMatrix значение ViewRotationMatrix
1297 Записывает в OverriddenInvTranslatedViewMatrix значение OverriddenTranslatedViewMatrix.GetTransposed()
1297 Операция — ;
1299 Вызывает RecomputeDerivedMatrices()
```

<a id="sym-1349463"></a>

## FViewMatrices::ScreenToClipProjectionMatrix

Source/Runtime/Engine/Private/SceneView.cpp, строка 1302 · function

```
FMatrix FViewMatrices::ScreenToClipProjectionMatrix() const
```

AST · строки 1302–1321

```
1305 Если (IsPerspectiveProjection())
1307   Возвращает FMatrix( FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, ViewToClip.M[2][2], 1.0f), FPlane(0, 0, ViewToClip.M[3][2], 0.0f))
1313 Иначе
1315   Возвращает FMatrix( FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, ViewToClip.M[2][2], 0.0f), FPlane(0, 0, ViewToClip.M[3][2], 1.0f))
```

<a id="sym-1349464"></a>

## FViewMatrices::HackOverrideViewMatrixForShadows

Source/Runtime/Engine/Private/SceneView.cpp, строка 1323 · function

```
void FViewMatrices::HackOverrideViewMatrixForShadows(const FMatrix & InViewMatrix)
```

AST · строки 1323–1329

```
1325 Записывает в OverriddenTranslatedViewMatrix значение InViewMatrix
1326 Записывает в WorldToView значение FTranslationMatrix(-ViewOrigin) * InViewMatrix
1327 Записывает в ViewToWorld значение WorldToView.Inverse()
1328 Записывает в OverriddenInvTranslatedViewMatrix значение OverriddenTranslatedViewMatrix.Inverse()
```

<a id="sym-1349465"></a>

## FSceneView::UpdateViewMatrix

Source/Runtime/Engine/Private/SceneView.cpp, строка 1331 · function

```
void FSceneView::UpdateViewMatrix()
```

AST · строки 1331–1344

```
1333 Объявляет — FVector StereoViewLocation = ViewLocation;
1334 Объявляет — FRotator StereoViewRotation = ViewRotation;
1335 Если (GEngine->StereoRenderingDevice.IsValid() && IStereoRendering::IsStereoEyePass(StereoPass))
1337   Вызывает GEngine->StereoRenderingDevice->CalculateStereoViewOffset(StereoViewIndex, StereoViewRotation, WorldToMetersScale, StereoViewLocation)
1338   Записывает в ViewLocation значение StereoViewLocation
1339   Записывает в ViewRotation значение StereoViewRotation
1342 Вызывает ViewMatrices.UpdateViewMatrix(StereoViewLocation, StereoViewRotation)
1343 Вызывает GetViewFrustumBounds(ViewFrustum, ViewMatrices.GetWorldToClip(), false)
```

<a id="sym-1349466"></a>

## FViewMatrices::UpdatePlanarReflectionViewMatrix

Source/Runtime/Engine/Private/SceneView.cpp, строка 1346 · function

```
void FViewMatrices::UpdatePlanarReflectionViewMatrix(const FSceneView & SourceView,const FMirrorMatrix & MirrorMatrix)
```

AST · строки 1346–1368

```
1349 Объявляет — const FMatrix LocalViewMatrix(MirrorMatrix * SourceView.ViewMatrices.GetWorldToView());
1350 Записывает в HMDViewMatrixNoRoll значение LocalViewMatrix.RemoveTranslation()
1352 Записывает в ViewOrigin значение LocalViewMatrix.InverseTransformPosition(FVector::ZeroVector)
1353 Записывает в PreViewTranslation значение -ViewOrigin
1355 Записывает в WorldToView значение FTranslationMatrix(-ViewOrigin) * HMDViewMatrixNoRoll
1358 Записывает в ViewToWorld значение HMDViewMatrixNoRoll.GetTransposed() * FTranslationMatrix(ViewOrigin)
1360 Записывает в WorldToClip значение GetWorldToView() * GetViewToClip()
1361 Записывает в ClipToWorld значение GetClipToView() * ViewToWorld
1363 Записывает в OverriddenTranslatedViewMatrix значение TranslatedViewMatrix = HMDViewMatrixNoRoll
1364 Записывает в OverriddenInvTranslatedViewMatrix значение InvTranslatedViewMatrix = HMDViewMatrixNoRoll.GetTransposed()
1366 Записывает в TranslatedWorldToClip значение GetTranslatedViewMatrix() * GetViewToClip()
1367 Записывает в ClipToTranslatedWorld значение GetClipToView() * GetInvTranslatedViewMatrix()
```

<a id="sym-1349467"></a>

## FSceneView::UpdatePlanarReflectionViewMatrix

Source/Runtime/Engine/Private/SceneView.cpp, строка 1370 · function

```
void FSceneView::UpdatePlanarReflectionViewMatrix(const FSceneView & SourceView,const FMirrorMatrix & MirrorMatrix)
```

AST · строки 1370–1376

```
1372 Вызывает ViewMatrices.UpdatePlanarReflectionViewMatrix(SourceView, MirrorMatrix)
1375 Вызывает GetViewFrustumBounds(ViewFrustum, ViewMatrices.GetWorldToClip(), false)
```

<a id="sym-1349468"></a>

## FSceneView::WorldToScreen

Source/Runtime/Engine/Private/SceneView.cpp, строка 1378 · function

```
FVector4 FSceneView::WorldToScreen(const FVector & WorldPoint) const
```

AST · строки 1378–1381

```
1380 Возвращает ViewMatrices.GetWorldToClip().TransformFVector4(FVector4(WorldPoint,1))
```

<a id="sym-1349469"></a>

## FSceneView::ScreenToWorld

Source/Runtime/Engine/Private/SceneView.cpp, строка 1383 · function

```
FVector FSceneView::ScreenToWorld(const FVector4 & ScreenPoint) const
```

AST · строки 1383–1386

```
1385 Возвращает ViewMatrices.GetClipToWorld().TransformFVector4(ScreenPoint)
```

<a id="sym-1349470"></a>

## FSceneView::ScreenToPixel

Source/Runtime/Engine/Private/SceneView.cpp, строка 1388 · function

```
bool FSceneView::ScreenToPixel(const FVector4 & ScreenPoint,FVector2D & OutPixelLocation) const
```

AST · строки 1388–1405

```
1390 Если (ScreenPoint.W != 0.0f)
1393   Объявляет — float InvW = (ScreenPoint.W > 0.0f ? 1.0f : -1.0f) / ScreenPoint.W;
1394   Объявляет — float Y = (GProjectionSignY > 0.0f) ? ScreenPoint.Y : 1.0f - ScreenPoint.Y;
1395   Записывает в OutPixelLocation значение FVector2D( UnscaledViewRect.Min.X + (0.5f + ScreenPoint.X * 0.5f * InvW) * UnscaledViewRect.Width(), UnscaledViewRect.Min.Y + (0.5f - Y * 0.5f * InvW) * UnscaledViewRect.Height() )
1399   Возвращает true
1401 Иначе
1403   Возвращает false
```

<a id="sym-1349471"></a>

## FSceneView::PixelToScreen

Source/Runtime/Engine/Private/SceneView.cpp, строка 1407 · function

```
FVector4 FSceneView::PixelToScreen(float InX,float InY,float Z) const
```

AST · строки 1407–1427

```
1409 Если (GProjectionSignY > 0.0f)
1411   Возвращает FVector4( -1.0f + InX / UnscaledViewRect.Width() * +2.0f, +1.0f + InY / UnscaledViewRect.Height() * -2.0f, Z, 1 )
1418 Иначе
1420   Возвращает FVector4( -1.0f + InX / UnscaledViewRect.Width() * +2.0f, 1.0f - (+1.0f + InY / UnscaledViewRect.Height() * -2.0f), Z, 1 )
```

<a id="sym-1349472"></a>

## FSceneView::CursorToScreen

Source/Runtime/Engine/Private/SceneView.cpp, строка 1431 · function

```
FVector4 FSceneView::CursorToScreen(float InX,float InY,float Z,bool bClamped) const
```

AST · строки 1431–1443

```
1433 Объявляет — float X = InX - UnscaledViewRect.Min.X;
1434 Объявляет — float Y = InY - UnscaledViewRect.Min.Y;
1436 Если (bClamped)
1438   Записывает в X значение FMath::Clamp(X, 0.0f, UnscaledViewRect.Width())
1439   Записывает в Y значение FMath::Clamp(Y, 0.0f, UnscaledViewRect.Height())
1442 Возвращает PixelToScreen(X, Y, Z)
```

<a id="sym-1349473"></a>

## FSceneView::WorldToPixel

Source/Runtime/Engine/Private/SceneView.cpp, строка 1446 · function

```
bool FSceneView::WorldToPixel(const FVector & WorldPoint,FVector2D & OutPixelLocation) const
```

AST · строки 1446–1450

```
1448 Объявляет — const FVector4 ScreenPoint = WorldToScreen(WorldPoint);
1449 Возвращает ScreenToPixel(ScreenPoint, OutPixelLocation)
```

<a id="sym-1349474"></a>

## FSceneView::PixelToWorld

Source/Runtime/Engine/Private/SceneView.cpp, строка 1453 · function

```
FVector4 FSceneView::PixelToWorld(float X,float Y,float Z) const
```

AST · строки 1453–1457

```
1455 Объявляет — const FVector4 ScreenPoint = PixelToScreen(X, Y, Z);
1456 Возвращает ScreenToWorld(ScreenPoint)
```

<a id="sym-1349475"></a>

## FSceneView::Project

Source/Runtime/Engine/Private/SceneView.cpp, строка 1463 · function

```
FPlane FSceneView::Project(const FVector & WorldPoint) const
```

AST · строки 1463–1475

```
1465 Объявляет — FPlane Result = WorldToScreen(WorldPoint);
1467 Если (Result.W == 0)
1469   Записывает в Result.W значение UE_KINDA_SMALL_NUMBER
1472 Объявляет — const float RHW = 1.0f / Result.W;
1474 Возвращает FPlane(Result.X * RHW,Result.Y * RHW,Result.Z * RHW,Result.W)
```

<a id="sym-1349476"></a>

## FSceneView::Deproject

Source/Runtime/Engine/Private/SceneView.cpp, строка 1481 · function

```
FVector FSceneView::Deproject(const FPlane & ScreenPoint) const
```

AST · строки 1481–1484

```
1483 Возвращает ViewMatrices.GetClipToWorld().TransformFVector4(FPlane(ScreenPoint.X * ScreenPoint.W,ScreenPoint.Y * ScreenPoint.W,ScreenPoint.Z * ScreenPoint.W,ScreenPoint.W))
```

<a id="sym-1349477"></a>

## FSceneView::DeprojectFVector2D

Source/Runtime/Engine/Private/SceneView.cpp, строка 1486 · function

```
void FSceneView::DeprojectFVector2D(const FVector2D & ScreenPos,FVector & out_WorldOrigin,FVector & out_WorldDirection) const
```

AST · строки 1486–1490

```
1488 Объявляет — const FMatrix InvViewProjectionMatrix = ViewMatrices.GetClipToWorld();
1489 Вызывает DeprojectScreenToWorld(ScreenPos, UnscaledViewRect, InvViewProjectionMatrix, out_WorldOrigin, out_WorldDirection)
```

<a id="sym-1349478"></a>

## FSceneView::DeprojectScreenToWorld

Source/Runtime/Engine/Private/SceneView.cpp, строка 1492 · function

```
void FSceneView::DeprojectScreenToWorld(const FVector2D & ScreenPos,const FIntRect & ViewRect,const FMatrix & InvViewMatrix,const FMatrix & InvProjectionMatrix,FVector & out_WorldOrigin,FVector & out_WorldDirection)
```

AST · строки 1492–1540

```
1494 Объявляет — int32 PixelX = FMath::TruncToInt(ScreenPos.X);
1495 Объявляет — int32 PixelY = FMath::TruncToInt(ScreenPos.Y);
1501 Объявляет — const float NormalizedX = (PixelX - ViewRect.Min.X) / ((float)ViewRect.Width());
1502 Объявляет — const float NormalizedY = (PixelY - ViewRect.Min.Y) / ((float)ViewRect.Height());
1505 Объявляет — const float ScreenSpaceX = (NormalizedX - 0.5f) * 2.0f;
1506 Объявляет — const float ScreenSpaceY = ((1.0f - NormalizedY) - 0.5f) * 2.0f;
1510 Объявляет — const FVector4 RayStartProjectionSpace = FVector4(ScreenSpaceX, ScreenSpaceY, 1.0f, 1.0f);
1511 Объявляет — const FVector4 RayEndProjectionSpace = FVector4(ScreenSpaceX, ScreenSpaceY, 0.01f, 1.0f);
1515 Объявляет — const FVector4 HGRayStartViewSpace = InvProjectionMatrix.TransformFVector4(RayStartProjectionSpace);
1516 Объявляет — const FVector4 HGRayEndViewSpace = InvProjectionMatrix.TransformFVector4(RayEndProjectionSpace);
1517 Объявляет — FVector RayStartViewSpace(HGRayStartViewSpace.X, HGRayStartViewSpace.Y, HGRayStartViewSpace.Z);
1518 Объявляет — FVector RayEndViewSpace(HGRayEndViewSpace.X, HGRayEndViewSpace.Y, HGRayEndViewSpace.Z);
1520 Если (HGRayStartViewSpace.W != 0.0f)
1522   Обновляет RayStartViewSpace операцией /= с HGRayStartViewSpace.W
1524 Если (HGRayEndViewSpace.W != 0.0f)
1526   Обновляет RayEndViewSpace операцией /= с HGRayEndViewSpace.W
1528 Объявляет — FVector RayDirViewSpace = RayEndViewSpace - RayStartViewSpace;
1529 Записывает в RayDirViewSpace значение RayDirViewSpace.GetSafeNormal()
1533 Объявляет — const FVector RayStartWorldSpace = InvViewMatrix.TransformPosition(RayStartViewSpace);
1534 Объявляет — const FVector RayDirWorldSpace = InvViewMatrix.TransformVector(RayDirViewSpace);
1538 Записывает в out_WorldOrigin значение RayStartWorldSpace
1539 Записывает в out_WorldDirection значение RayDirWorldSpace.GetSafeNormal()
```

<a id="sym-1349479"></a>

## FSceneView::DeprojectScreenToWorld

Source/Runtime/Engine/Private/SceneView.cpp, строка 1542 · function

```
void FSceneView::DeprojectScreenToWorld(const FVector2D & ScreenPos,const FIntRect & ViewRect,const FMatrix & InvViewProjMatrix,FVector & out_WorldOrigin,FVector & out_WorldDirection)
```

AST · строки 1542–1583

```
1544 Объявляет — float PixelX = FMath::TruncToFloat(ScreenPos.X);
1545 Объявляет — float PixelY = FMath::TruncToFloat(ScreenPos.Y);
1551 Объявляет — const float NormalizedX = (PixelX - ViewRect.Min.X) / ((float)ViewRect.Width());
1552 Объявляет — const float NormalizedY = (PixelY - ViewRect.Min.Y) / ((float)ViewRect.Height());
1555 Объявляет — const float ScreenSpaceX = (NormalizedX - 0.5f) * 2.0f;
1556 Объявляет — const float ScreenSpaceY = ((1.0f - NormalizedY) - 0.5f) * 2.0f;
1560 Объявляет — const FVector4 RayStartProjectionSpace = FVector4(ScreenSpaceX, ScreenSpaceY, 1.0f, 1.0f);
1561 Объявляет — const FVector4 RayEndProjectionSpace = FVector4(ScreenSpaceX, ScreenSpaceY, 0.01f, 1.0f);
1565 Объявляет — const FVector4 HGRayStartWorldSpace = InvViewProjMatrix.TransformFVector4(RayStartProjectionSpace);
1566 Объявляет — const FVector4 HGRayEndWorldSpace = InvViewProjMatrix.TransformFVector4(RayEndProjectionSpace);
1567 Объявляет — FVector RayStartWorldSpace(HGRayStartWorldSpace.X, HGRayStartWorldSpace.Y, HGRayStartWorldSpace.Z);
1568 Объявляет — FVector RayEndWorldSpace(HGRayEndWorldSpace.X, HGRayEndWorldSpace.Y, HGRayEndWorldSpace.Z);
1570 Если (HGRayStartWorldSpace.W != 0.0f)
1572   Обновляет RayStartWorldSpace операцией /= с HGRayStartWorldSpace.W
1574 Если (HGRayEndWorldSpace.W != 0.0f)
1576   Обновляет RayEndWorldSpace операцией /= с HGRayEndWorldSpace.W
1578 Объявляет — const FVector RayDirWorldSpace = (RayEndWorldSpace - RayStartWorldSpace).GetSafeNormal();
1581 Записывает в out_WorldOrigin значение RayStartWorldSpace
1582 Записывает в out_WorldDirection значение RayDirWorldSpace
```

<a id="sym-1349480"></a>

## FSceneView::ProjectWorldToScreen

Source/Runtime/Engine/Private/SceneView.cpp, строка 1585 · function

```
bool FSceneView::ProjectWorldToScreen(const FVector & WorldPosition,const FIntRect & ViewRect,const FMatrix & ViewProjectionMatrix,FVector2D & out_ScreenPos,bool bShouldCalcOutsideViewPosition)
```

AST · строки 1585–1619

```
1587 Объявляет — FPlane Result = ViewProjectionMatrix.TransformFVector4(FVector4(WorldPosition, 1.f));
1588 Объявляет — bool bIsInsideView = Result.W > 0.0f;
1589 Объявляет — double W = Result.W;
1592 Если (!bIsInsideView && !bShouldCalcOutsideViewPosition)
1594   Возвращает false
1598 Если (bShouldCalcOutsideViewPosition)
1600   Записывает в W значение FMath::Abs(Result.W)
1604 Объявляет — const float RHW = 1.0f / W;
1605 Объявляет — FPlane PosInScreenSpace = FPlane(Result.X * RHW, Result.Y * RHW, Result.Z * RHW, W);
1608 Объявляет — const float NormalizedX = ( PosInScreenSpace.X / 2.f ) + 0.5f;
1609 Объявляет — const float NormalizedY = 1.f - ( PosInScreenSpace.Y / 2.f ) - 0.5f;
1611 Объявляет — FVector2D RayStartViewRectSpace( ( NormalizedX * (float)ViewRect.Width() ), ( NormalizedY * (float)ViewRect.Height() ) );
1616 Записывает в out_ScreenPos значение RayStartViewRectSpace + FVector2D(static_cast<float>(ViewRect.Min.X), static_cast<float>(ViewRect.Min.Y))
1618 Возвращает bIsInsideView
```

<a id="sym-1349481"></a>

## FSceneView::OverridePostProcessSettings

Source/Runtime/Engine/Private/SceneView.cpp, строка 1627 · function

```
void FSceneView::OverridePostProcessSettings(const FPostProcessSettings & Src,float Weight,bool bAllowBlendables)
```

AST с фрагментами · строки 1627–2029

```
1629 Вызывает SCOPE_CYCLE_COUNTER(STAT_OverridePostProcessSettings)
1631 Если (Weight <= 0.0f)
1634   Завершает вызов без значения
1637 Если (Weight > 1.0f)
1639   Записывает в Weight значение 1.0f
1643 Объявляет — FFinalPostProcessSettings& Dest = FinalPostProcessSettings;
1646 Вызывает SET_PP(TemperatureType)
1647 Вызывает LERP_PP(WhiteTemp)
1648 Вызывает LERP_PP(WhiteTint)
1650 Вызывает LERP_PP(ColorSaturation)
1651 Вызывает LERP_PP(ColorContrast)
1652 Вызывает LERP_PP(ColorGamma)
1653 Вызывает LERP_PP(ColorGain)
1654 Вызывает LERP_PP(ColorOffset)
1656 Вызывает LERP_PP(ColorSaturationShadows)
1657 Вызывает LERP_PP(ColorContrastShadows)
1658 Вызывает LERP_PP(ColorGammaShadows)
1659 Вызывает LERP_PP(ColorGainShadows)
1660 Вызывает LERP_PP(ColorOffsetShadows)
1662 Вызывает LERP_PP(ColorSaturationMidtones)
1663 Вызывает LERP_PP(ColorContrastMidtones)
1664 Вызывает LERP_PP(ColorGammaMidtones)
1665 Вызывает LERP_PP(ColorGainMidtones)
1666 Вызывает LERP_PP(ColorOffsetMidtones)
1668 Вызывает LERP_PP(ColorSaturationHighlights)
1669 Вызывает LERP_PP(ColorContrastHighlights)
1670 Вызывает LERP_PP(ColorGammaHighlights)
1671 Вызывает LERP_PP(ColorGainHighlights)
1672 Вызывает LERP_PP(ColorOffsetHighlights)
1674 Вызывает LERP_PP(ColorCorrectionShadowsMax)
1675 Вызывает LERP_PP(ColorCorrectionHighlightsMin)
1676 Вызывает LERP_PP(ColorCorrectionHighlightsMax)
1678 Вызывает LERP_PP(BlueCorrection)
1679 Вызывает LERP_PP(ExpandGamut)
1680 Вызывает LERP_PP(ToneCurveAmount)
1682 Вызывает SET_PP(TonemappingMethod)
1683 Вызывает LERP_PP(FilmSlope)
1684 Вызывает LERP_PP(FilmToe)
1685 Вызывает LERP_PP(FilmShoulder)
1686 Вызывает LERP_PP(FilmBlackClip)
1687 Вызывает LERP_PP(FilmWhiteClip)
1689 Вызывает LERP_PP(SceneColorTint)
1690 Вызывает LERP_PP(SceneFringeIntensity)
1691 Вызывает LERP_PP(ChromaticAberrationStartOffset)
1692 Вызывает LERP_PP(BloomIntensity)
1693 Вызывает LERP_PP(BloomGaussianIntensity)
1694 Вызывает LERP_PP(BloomThreshold)
1695 Вызывает LERP_PP(Bloom1Tint)
1696 Вызывает LERP_PP(BloomSizeScale)
1697 Вызывает LERP_PP(Bloom1Size)
1698 Вызывает LERP_PP(Bloom2Tint)
1699 Вызывает LERP_PP(Bloom2Size)
1700 Вызывает LERP_PP(Bloom3Tint)
1701 Вызывает LERP_PP(Bloom3Size)
1702 Вызывает LERP_PP(Bloom4Tint)
1703 Вызывает LERP_PP(Bloom4Size)
1704 Вызывает LERP_PP(Bloom5Tint)
1705 Вызывает LERP_PP(Bloom5Size)
1706 Вызывает LERP_PP(Bloom6Tint)
1707 Вызывает LERP_PP(Bloom6Size)
1708 Вызывает LERP_PP(BloomDirtMaskIntensity)
1709 Вызывает LERP_PP(BloomDirtMaskTint)
1710 Вызывает LERP_PP(BloomConvolutionIntensity)
1711 Вызывает LERP_PP(BloomConvolutionScatterDispersion)
1712 Вызывает LERP_PP(BloomConvolutionSize)
1713 Вызывает LERP_PP(BloomConvolutionCenterUV)
1714 Вызывает LERP_PP(BloomConvolutionPreFilterMin)
1715 Вызывает LERP_PP(BloomConvolutionPreFilterMax)
1716 Вызывает LERP_PP(BloomConvolutionPreFilterMult)
1717 Вызывает SET_PP(bMegaLights)
1718 Вызывает SET_PP(MegaLightsFrontLayerTranslucency)
1719 Вызывает LERP_PP(AmbientCubemapIntensity)
1720 Вызывает LERP_PP(AmbientCubemapTint)
1721 Вызывает LERP_PP(CameraShutterSpeed)
1722 Вызывает LERP_PP(CameraISO)
1723 Вызывает LERP_PP(AutoExposureLowPercent)
1724 Вызывает LERP_PP(AutoExposureHighPercent)
1725 Вызывает LERP_PP(AutoExposureMinBrightness)
1726 Вызывает LERP_PP(AutoExposureMaxBrightness)
1727 Вызывает LERP_PP(AutoExposureSpeedUp)
1728 Вызывает LERP_PP(AutoExposureSpeedDown)
1729 Вызывает LERP_PP(AutoExposureBias)
1730 Вызывает LERP_PP(HistogramLogMin)
1731 Вызывает LERP_PP(HistogramLogMax)
1732 Вызывает SET_PP(LocalExposureMethod)
1733 Вызывает LERP_PP(LocalExposureContrastScale_DEPRECATED)
1734 Вызывает LERP_PP(LocalExposureHighlightContrastScale)
1735 Вызывает LERP_PP(LocalExposureShadowContrastScale)
1736 Вызывает LERP_PP(LocalExposureHighlightThreshold)
1737 Вызывает LERP_PP(LocalExposureShadowThreshold)
1738 Вызывает LERP_PP(LocalExposureDetailStrength)
1739 Вызывает LERP_PP(LocalExposureBlurredLuminanceBlend)
1740 Вызывает LERP_PP(LocalExposureBlurredLuminanceKernelSizePercent)
1741 Вызывает LERP_PP(LocalExposureHighlightThresholdStrength)
1742 Вызывает LERP_PP(LocalExposureShadowThresholdStrength)
1743 Вызывает LERP_PP(LocalExposureMiddleGreyBias)
1744 Вызывает LERP_PP(LensFlareIntensity)
1745 Вызывает LERP_PP(LensFlareTint)
1746 Вызывает LERP_PP(LensFlareBokehSize)
1747 Вызывает LERP_PP(LensFlareThreshold)
1748 Вызывает LERP_PP(VignetteIntensity)
1749 Вызывает SET_PP(VignetteType)
1750 Вызывает LERP_PP(VignetteCenter)
1751 Вызывает LERP_PP(VignetteColor)
1752 Вызывает LERP_PP(VignetteSize)
1753 Вызывает LERP_PP(VignetteSoftness)
1754 Вызывает SET_PP(VignetteTexture)
1755 Вызывает LERP_PP(Sharpen)
1756 Вызывает LERP_PP(FilmGrainIntensity)
1757 Вызывает LERP_PP(FilmGrainIntensityShadows)
1758 Вызывает LERP_PP(FilmGrainIntensityMidtones)
1759 Вызывает LERP_PP(FilmGrainIntensityHighlights)
1760 Вызывает LERP_PP(FilmGrainShadowsMax)
1761 Вызывает LERP_PP(FilmGrainHighlightsMin)
1762 Вызывает LERP_PP(FilmGrainHighlightsMax)
1763 Вызывает LERP_PP(FilmGrainScale)
1764 Вызывает LERP_PP(AmbientOcclusionIntensity)
1765 Вызывает LERP_PP(AmbientOcclusionStaticFraction)
1766 Вызывает LERP_PP(AmbientOcclusionRadius)
1767 Вызывает LERP_PP(AmbientOcclusionFadeDistance)
1768 Вызывает LERP_PP(AmbientOcclusionFadeRadius)
1769 Вызывает LERP_PP(AmbientOcclusionDistance_DEPRECATED)
1770 Вызывает LERP_PP(AmbientOcclusionPower)
1771 Вызывает LERP_PP(AmbientOcclusionBias)
1772 Вызывает LERP_PP(AmbientOcclusionQuality)
1773 Вызывает LERP_PP(AmbientOcclusionMipBlend)
1774 Вызывает LERP_PP(AmbientOcclusionMipScale)
1775 Вызывает LERP_PP(AmbientOcclusionMipThreshold)
1776 Вызывает LERP_PP(AmbientOcclusionTemporalBlendWeight)
1777 Вызывает LERP_PP(IndirectLightingColor)
1778 Вызывает LERP_PP(IndirectLightingIntensity)
1780 Если (Src.bOverride_DepthOfFieldFocalDistance)
1782   Если (Dest.DepthOfFieldFocalDistance == 0.0f || Src.DepthOfFieldFocalDistance == 0.0f)
1784     Записывает в Dest.DepthOfFieldFocalDistance значение Src.DepthOfFieldFocalDistance
1786   Иначе
1788     Записывает в Dest.DepthOfFieldFocalDistance значение FMath::Lerp(Dest.DepthOfFieldFocalDistance, Src.DepthOfFieldFocalDistance, Weight)
1791 Вызывает LERP_PP(DepthOfFieldFstop)
1792 Вызывает LERP_PP(DepthOfFieldMinFstop)
1793 Вызывает SET_PP(DepthOfFieldEnabled)
1794 Вызывает LERP_PP(DepthOfFieldSensorWidth)
1795 Вызывает LERP_PP(DepthOfFieldSqueezeFactor)
1796 Вызывает LERP_PP(DepthOfFieldDepthBlurRadius)
1797 Вызывает SET_PP(DepthOfFieldUseHairDepth)
1798 Вызывает LERP_PP(DepthOfFieldPetzvalBokeh)
1799 Вызывает LERP_PP(DepthOfFieldPetzvalBokehFalloff)
1800 Вызывает LERP_PP(DepthOfFieldPetzvalExclusionBoxExtents)
1801 Вызывает LERP_PP(DepthOfFieldPetzvalExclusionBoxRadius)
1802 Вызывает LERP_PP(DepthOfFieldBarrelRadius)
1803 Вызывает LERP_PP(DepthOfFieldBarrelLength)
1804 Если (Src.bOverride_DepthOfFieldMatteBoxFlags)
1806   Цикл — for (uint32 Index = 0; Index < UE_ARRAY_COUNT(Src.DepthOfFieldMatteBoxFlags); ++Index)
1808     Объявляет — const FMatteBoxFlag& SrcFlag = Src.DepthOfFieldMatteBoxFlags[Index];
1809     Объявляет — FMatteBoxFlag& DestFlag = Dest.DepthOfFieldMatteBoxFlags[Index];
1810     Записывает в DestFlag.Pitch значение FMath::Lerp(DestFlag.Pitch, SrcFlag.Pitch, Weight)
1811     Записывает в DestFlag.Roll значение FMath::Lerp(DestFlag.Roll, SrcFlag.Roll, Weight)
1812     Записывает в DestFlag.Length значение FMath::Lerp(DestFlag.Length, SrcFlag.Length, Weight)
1815 Вызывает LERP_PP(DepthOfFieldDepthBlurAmount)
1816 Вызывает LERP_PP(DepthOfFieldFocalRegion)
1817 Вызывает LERP_PP(DepthOfFieldNearTransitionRegion)
1818 Вызывает LERP_PP(DepthOfFieldFarTransitionRegion)
1819 Вызывает LERP_PP(DepthOfFieldScale)
1820 Вызывает LERP_PP(DepthOfFieldNearBlurSize)
1821 Вызывает LERP_PP(DepthOfFieldFarBlurSize)
1822 Вызывает LERP_PP(DepthOfFieldOcclusion)
1823 Вызывает LERP_PP(DepthOfFieldSkyFocusDistance)
1824 Вызывает LERP_PP(DepthOfFieldVignetteSize)
1825 Вызывает LERP_PP(DepthOfFieldAspectRatioScalar)
1826 Вызывает LERP_PP(MotionBlurAmount)
1827 Вызывает LERP_PP(MotionBlurMax)
1828 Вызывает LERP_PP(MotionBlurPerObjectSize)
1829 Вызывает LERP_PP(ScreenSpaceReflectionQuality)
1830 Вызывает LERP_PP(ScreenSpaceReflectionIntensity)
1831 Вызывает LERP_PP(ScreenSpaceReflectionMaxRoughness)
1833 Вызывает SET_PP(TranslucencyType)
1834 Вызывает SET_PP(RayTracingTranslucencyMaxRoughness)
1835 Вызывает SET_PP(RayTracingTranslucencyRefractionRays)
1836 Вызывает SET_PP(RayTracingTranslucencySamplesPerPixel)
1837 Вызывает SET_PP(RayTracingTranslucencyShadows)
1838 Вызывает SET_PP(RayTracingTranslucencyRefraction)
1839 Вызывает SET_PP(RayTracingTranslucencyMaxPrimaryHitEvents)
1840 Вызывает SET_PP(RayTracingTranslucencyMaxSecondaryHitEvents)
1841 Вызывает SET_PP(RayTracingTranslucencyUseRayTracedRefraction)
1843 Вызывает SET_PP(DynamicGlobalIlluminationMethod)
1844 Вызывает SET_PP(LumenSurfaceCacheResolution)
1845 Вызывает SET_PP(LumenSceneLightingQuality)
1846 Вызывает SET_PP(LumenSceneDetail)
1847 Вызывает SET_PP(LumenSceneViewDistance)
1848 Вызывает SET_PP(LumenSceneLightingUpdateSpeed)
1849 Вызывает SET_PP(LumenFinalGatherQuality)
1850 Вызывает SET_PP(LumenFinalGatherLightingUpdateSpeed)
1851 Вызывает SET_PP(LumenFinalGatherScreenTraces)
1852 Вызывает SET_PP(LumenMaxTraceDistance)
1854 Вызывает LERP_PP(LumenDiffuseColorBoost)
1855 Вызывает LERP_PP(LumenAmbientOcclusionIntensity)
1856 Вызывает LERP_PP(LumenSkylightLeaking)
1857 Вызывает LERP_PP(LumenSkylightLeakingTint)
1858 Вызывает LERP_PP(LumenFullSkylightLeakingDistance)
1860 Вызывает SET_PP(LumenRayLightingMode)
1861 Вызывает SET_PP(LumenReflectionsScreenTraces)
1862 Вызывает SET_PP(LumenFrontLayerTranslucencyReflections)
1863 Вызывает SET_PP(LumenMaxRoughnessToTraceReflections)
1864 Вызывает SET_PP(LumenMaxReflectionBounces)
1865 Вызывает SET_PP(LumenMaxRefractionBounces)
1866 Вызывает SET_PP(ReflectionMethod)
1867 Вызывает SET_PP(LumenReflectionQuality)
1868 Вызывает SET_PP(RayTracingAO)
1869 Вызывает SET_PP(RayTracingAOSamplesPerPixel)
1870 Вызывает SET_PP(RayTracingAOIntensity)
1871 Вызывает SET_PP(RayTracingAORadius)
1874 Вызывает SET_PP(PathTracingMaxBounces)
1875 Вызывает SET_PP(PathTracingSamplesPerPixel)
1876 Вызывает LERP_PP(PathTracingMaxPathIntensity)
1877 Вызывает SET_PP(PathTracingEnableEmissiveMaterials)
1878 Вызывает SET_PP(PathTracingEnableReferenceDOF)
1879 Вызывает SET_PP(PathTracingEnableReferenceAtmosphere)
1880 Вызывает SET_PP(PathTracingEnableDenoiser)
1881 Вызывает SET_PP(PathTracingIncludeEmissive)
1882 Вызывает SET_PP(PathTracingIncludeDiffuse)
1883 Вызывает SET_PP(PathTracingIncludeIndirectDiffuse)
1884 Вызывает SET_PP(PathTracingIncludeSpecular)
1885 Вызывает SET_PP(PathTracingIncludeIndirectSpecular)
1886 Вызывает SET_PP(PathTracingIncludeVolume)
1887 Вызывает SET_PP(PathTracingIncludeIndirectVolume)
1889 Вызывает SET_PP(DepthOfFieldBladeCount)
1892 Если (Src.AmbientCubemap && Src.bOverride_AmbientCubemapIntensity)
1894   Объявляет — FFinalPostProcessSettings::FCubemapEntry Entry;
1896   Записывает в Entry.AmbientCubemapTintMulScaleValue значение FLinearColor(1, 1, 1, 1) * Src.AmbientCubemapIntensity
1898   Если (Src.bOverride_AmbientCubemapTint)
1900     Обновляет Entry.AmbientCubemapTintMulScaleValue операцией *= с Src.AmbientCubemapTint
1903   Записывает в Entry.AmbientCubemap значение Src.AmbientCubemap
1904   Вызывает Dest.UpdateEntry(Entry, Weight)
1907 Вложенное определение — IF_PP(ColorGradingLUT)
1914 Вложенное определение — IF_PP(BloomDirtMask)
1919 Вызывает SET_PP(BloomMethod)
1922 Вложенное определение — IF_PP(BloomConvolutionTexture)
1928 Вложенное определение — IF_PP(FilmGrainTexture)
1934 Вложенное определение — IF_PP(BloomConvolutionBufferScale)
1940 Вложенное определение — IF_PP(AutoExposureBiasCurve)
1946 Вложенное определение — IF_PP(AutoExposureMeterMask)
1952 Вложенное определение — IF_PP(LocalExposureHighlightContrastCurve)
1958 Вложенное определение — IF_PP(LocalExposureShadowContrastCurve)
1964 Вложенное определение — IF_PP(LensFlareBokehShape)
1969 Если (Src.bOverride_LensFlareTints)
1971   Цикл — for (uint32 i = 0; i < 8; ++i)
1973     Записывает в Dest.LensFlareTints[i] значение FMath::Lerp(Dest.LensFlareTints[i], Src.LensFlareTints[i], Weight)
1977 Если (Src.bOverride_MobileHQGaussian)
1979   Записывает в Dest.bMobileHQGaussian значение Src.bMobileHQGaussian
1982 Вызывает SET_PP(AutoExposureMethod)
1984 Вызывает SET_PP(AmbientOcclusionRadiusInWS)
1986 Вызывает SET_PP(MotionBlurTargetFPS)
1988 Вызывает SET_PP(AutoExposureApplyPhysicalCameraExposure)
1990 Вызывает SET_PP(UserFlags)
1994 Если (bAllowBlendables)
1996   Объявляет — uint32 Count = Src.WeightedBlendables.Array.Num();
1998   Цикл — for(uint32 i = 0; i < Count; ++i)
2000     Объявляет — UObject* Object = Src.WeightedBlendables.Array[i].Object;
2002     Если (!Object || !Object->IsValidLowLevel())
2004       Переходит к следующей итерации — continue;
2007     Объявляет — IBlendableInterface* BlendableInterface = Cast<IBlendableInterface>(Object);
2009     Если (!BlendableInterface)
2011       Переходит к следующей итерации — continue;
2014     Объявляет — float LocalWeight = FMath::Min(1.0f, Src.WeightedBlendables.Array[i].Weight) * Weight;
2016     Если (LocalWeight > 0.0f)
2018       Вызывает BlendableInterface->OverrideBlendableSettings(*this, LocalWeight)
2022   Ветка препроцессора — #if WITH_EDITOR
2023     Если (Src.PreviewBlendable)
2025       Записывает в FinalPostProcessSettings.PreviewBlendable значение Src.PreviewBlendable
```

<a id="sym-1349482"></a>

## UBlendableInterface::UBlendableInterface

Source/Runtime/Engine/Private/SceneView.cpp, строка 2032 · function

```
UBlendableInterface::UBlendableInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2032–2034

```
2032 Инициализирует — : Super(ObjectInitializer)
2033 Пустое тело функции.
```

<a id="sym-1349483"></a>

## FSceneView::StartFinalPostprocessSettings

Source/Runtime/Engine/Private/SceneView.cpp, строка 2038 · function

```
void FSceneView::StartFinalPostprocessSettings(FVector InViewLocation)
```

AST · строки 2038–2157

```
2040 Вызывает SCOPE_CYCLE_COUNTER(STAT_StartFinalPostprocessSettings)
2042 Вызывает check(IsInGameThread())
2048 Вызывает FinalPostProcessSettings.SetBaseValues()
2052 Если (!CVarDefaultBloom.GetValueOnGameThread())
2054   Записывает в FinalPostProcessSettings.BloomIntensity значение 0
2056 Если (!CVarDefaultAmbientOcclusion.GetValueOnGameThread())
2058   Записывает в FinalPostProcessSettings.AmbientOcclusionIntensity значение 0
2060 Если (!CVarDefaultAutoExposure.GetValueOnGameThread())
2062   Записывает в FinalPostProcessSettings.AutoExposureMinBrightness значение 1
2063   Записывает в FinalPostProcessSettings.AutoExposureMaxBrightness значение 1
2064   Если (CVarDefaultAutoExposureExtendDefaultLuminanceRange.GetValueOnGameThread())
2066     Объявляет — const float MaxLuminance = 1.2f;
2067     Записывает в FinalPostProcessSettings.AutoExposureMinBrightness значение LuminanceToEV100(MaxLuminance, FinalPostProcessSettings.AutoExposureMinBrightness)
2068     Записывает в FinalPostProcessSettings.AutoExposureMaxBrightness значение LuminanceToEV100(MaxLuminance, FinalPostProcessSettings.AutoExposureMaxBrightness)
2071 Иначе
2073   Объявляет — int32 Value = CVarDefaultAutoExposureMethod.GetValueOnGameThread();
2074   Если (Value >= 0 && Value < AEM_MAX)
2076     Записывает в FinalPostProcessSettings.AutoExposureMethod значение (EAutoExposureMethod)Value
2081 Объявляет — const float HighlightContrast = FMath::Clamp(CVarDefaultLocalExposureHighlightContrast.GetValueOnGameThread(), 0.0f, 1.0f);
2083 Записывает в FinalPostProcessSettings.LocalExposureHighlightContrastScale значение HighlightContrast
2087 Объявляет — const float ShadowContrast = FMath::Clamp(CVarDefaultLocalExposureShadowContrast.GetValueOnGameThread(), 0.0f, 1.0f);
2089 Записывает в FinalPostProcessSettings.LocalExposureShadowContrastScale значение ShadowContrast
2092 Если (!CVarDefaultMotionBlur.GetValueOnGameThread())
2094   Записывает в FinalPostProcessSettings.MotionBlurAmount значение 0
2096 Если (!CVarDefaultLensFlare.GetValueOnGameThread())
2098   Записывает в FinalPostProcessSettings.LensFlareIntensity значение 0
2102 Объявляет — int32 Value = CVarDefaultAmbientOcclusionStaticFraction.GetValueOnGameThread();
2104 Если (!Value)
2106   Записывает в FinalPostProcessSettings.AmbientOcclusionStaticFraction значение 0.0f
2111 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.MegaLights.EnableForProject"));
2112 Записывает в FinalPostProcessSettings.bMegaLights значение CVar->GetValueOnGameThread() != 0
2116 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("r.MegaLights.FrontLayerTranslucency.EnableForProject"));
2117 Записывает в FinalPostProcessSettings.MegaLightsFrontLayerTranslucency значение CVar->GetValueOnGameThread()
2121 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DynamicGlobalIlluminationMethod"));
2122 Записывает в FinalPostProcessSettings.DynamicGlobalIlluminationMethod значение (EDynamicGlobalIlluminationMethod::Type)CVar->GetValueOnGameThread()
2126 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.ReflectionMethod"));
2127 Записывает в FinalPostProcessSettings.ReflectionMethod значение (EReflectionMethod::Type)CVar->GetValueOnGameThread()
2131 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Lumen.TranslucencyReflections.FrontLayer.EnableForProject"));
2132 Записывает в FinalPostProcessSettings.LumenFrontLayerTranslucencyReflections значение CVar->GetValueOnGameThread() != 0
2135 Записывает в FinalPostProcessSettings.DepthOfFieldUseHairDepth значение GetHairStrandsDepthOfFieldUseHairDepth()
2139 Если (GEngine->StereoRenderingDevice.IsValid())
2141   Вызывает GEngine->StereoRenderingDevice->StartFinalPostprocessSettings(&FinalPostProcessSettings, StereoPass, StereoViewIndex)
2145 Если (State != nullptr)
2147   Вызывает State->OnStartPostProcessing(*this)
2150 Объявляет — UWorld* World = ((Family != nullptr) && (Family->Scene != nullptr)) ? Family->Scene->GetWorld() : nullptr;
2153 Если (World != nullptr)
2155   Вызывает World->AddPostProcessingSettings(InViewLocation, this)
```

<a id="sym-1349484"></a>

## FSceneView::EndFinalPostprocessSettings

Source/Runtime/Engine/Private/SceneView.cpp, строка 2159 · function

```
void FSceneView::EndFinalPostprocessSettings(const FSceneViewInitOptions & ViewInitOptions)
```

AST · строки 2159–2454

```
2161 Объявляет — const auto SceneViewFeatureLevel = GetFeatureLevel();
2164 Объявляет — static const auto SceneColorFringeQualityCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SceneColorFringeQuality"));
2166 Объявляет — int32 FringeQuality = SceneColorFringeQualityCVar->GetValueOnGameThread();
2167 Если (FringeQuality <= 0)
2169   Записывает в FinalPostProcessSettings.SceneFringeIntensity значение 0
2174 Объявляет — static const auto LocalExposureCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.LocalExposure"));
2176 Объявляет — const int LocalExposureCVarValue = LocalExposureCVar->GetValueOnGameThread();
2178 Если (LocalExposureCVarValue <= 0 || !Family->EngineShowFlags.LocalExposure)
2180   Записывает в FinalPostProcessSettings.LocalExposureHighlightContrastScale значение 1.0f
2181   Записывает в FinalPostProcessSettings.LocalExposureShadowContrastScale значение 1.0f
2182   Записывает в FinalPostProcessSettings.LocalExposureHighlightContrastCurve значение nullptr
2183   Записывает в FinalPostProcessSettings.LocalExposureShadowContrastCurve значение nullptr
2184   Записывает в FinalPostProcessSettings.LocalExposureDetailStrength значение 1.0f
2189 Объявляет — static const auto BloomQualityCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.BloomQuality"));
2191 Объявляет — int Value = BloomQualityCVar->GetValueOnGameThread();
2193 Если (Value <= 0)
2195   Записывает в FinalPostProcessSettings.BloomIntensity значение 0.0f
2199 Если (!Family->EngineShowFlags.Bloom)
2201   Записывает в FinalPostProcessSettings.BloomIntensity значение 0.0f
2206 Объявляет — int32 Quality = CVarTonemapperQuality.GetValueOnGameThread();
2208 Если (Quality < 2)
2210   Записывает в FinalPostProcessSettings.VignetteIntensity значение 0
2213 Если (Quality < 4)
2215   Записывает в FinalPostProcessSettings.FilmGrainIntensity значение 0
2220 Объявляет — static const auto DepthOfFieldQualityCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DepthOfFieldQuality"));
2222 Объявляет — int Value = DepthOfFieldQualityCVar->GetValueOnGameThread();
2224 Если (Value <= 0)
2226   Записывает в FinalPostProcessSettings.DepthOfFieldScale значение 0.0f
2230 Если (!Family->EngineShowFlags.DepthOfField)
2232   Записывает в FinalPostProcessSettings.DepthOfFieldScale значение 0
2235 Если (!Family->EngineShowFlags.Vignette)
2237   Записывает в FinalPostProcessSettings.VignetteIntensity значение 0
2240 Если (!Family->EngineShowFlags.Grain)
2242   Записывает в FinalPostProcessSettings.FilmGrainIntensity значение 0.0f
2245 Если (!Family->EngineShowFlags.CameraImperfections)
2247   Записывает в FinalPostProcessSettings.BloomDirtMaskIntensity значение 0
2250 Если (!Family->EngineShowFlags.AmbientCubemap)
2252   Вызывает FinalPostProcessSettings.ContributingCubemaps.Reset()
2255 Если (!Family->EngineShowFlags.LensFlares)
2257   Записывает в FinalPostProcessSettings.LensFlareIntensity значение 0
2260 Если (!Family->EngineShowFlags.ToneCurve)
2262   Записывает в FinalPostProcessSettings.ToneCurveAmount значение 0
2266 Объявляет — float Value = CVarExposureOffset.GetValueOnGameThread();
2267 Обновляет FinalPostProcessSettings.AutoExposureBias операцией += с Value
2270 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2272   Объявляет — float& DepthBlurAmount = FinalPostProcessSettings.DepthOfFieldDepthBlurAmount;
2274   Объявляет — float CVarAmount = CVarDepthOfFieldDepthBlurAmount.GetValueOnGameThread();
2276   Записывает в DepthBlurAmount значение (CVarAmount > 0.0f) ? (DepthBlurAmount * CVarAmount) : -CVarAmount
2280   Объявляет — float& DepthBlurRadius = FinalPostProcessSettings.DepthOfFieldDepthBlurRadius;
2282   Объявляет — float CVarResScale = FMath::Max(1.0f, CVarDepthOfFieldDepthBlurResolutionScale.GetValueOnGameThread());
2284   Объявляет — float Factor = FMath::Max(UnscaledViewRect.Width() / 1920.0f - 1.0f, 0.0f);
2286   Обновляет DepthBlurRadius операцией *= с 1.0f + Factor * (CVarResScale - 1.0f)
2289   Объявляет — float CVarScale = CVarDepthOfFieldDepthBlurScale.GetValueOnGameThread();
2291   Записывает в DepthBlurRadius значение (CVarScale > 0.0f) ? (DepthBlurRadius * CVarScale) : -CVarScale
2297 Если (GEngine->StereoRenderingDevice.IsValid())
2299   Вызывает GEngine->StereoRenderingDevice->EndFinalPostprocessSettings(&FinalPostProcessSettings, StereoPass, StereoViewIndex)
2304 Объявляет — float Value = CVarSSRMaxRoughness.GetValueOnGameThread();
2306 Если (Value >= 0.0f)
2308   Записывает в FinalPostProcessSettings.ScreenSpaceReflectionMaxRoughness значение Value
2313 Объявляет — static const auto AmbientOcclusionStaticFractionCVar = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.AmbientOcclusionStaticFraction"));
2315 Объявляет — float Value = AmbientOcclusionStaticFractionCVar->GetValueOnGameThread();
2317 Если (Value >= 0.0)
2319   Записывает в FinalPostProcessSettings.AmbientOcclusionStaticFraction значение Value
2323 Если (!Family->EngineShowFlags.AmbientOcclusion || !Family->EngineShowFlags.ScreenSpaceAO)
2325   Записывает в FinalPostProcessSettings.AmbientOcclusionIntensity значение 0
2329 Объявляет — static const auto AmbientOcclusionRadiusScaleCVar = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.AmbientOcclusionRadiusScale"));
2331 Объявляет — float Scale = FMath::Clamp(AmbientOcclusionRadiusScaleCVar->GetValueOnGameThread(), 0.1f, 15.0f);
2333 Обновляет FinalPostProcessSettings.AmbientOcclusionRadius операцией *= с Scale
2337 Объявляет — float Scale = FMath::Clamp(CVarSSAOFadeRadiusScale.GetValueOnGameThread(), 0.01f, 50.0f);
2339 Обновляет FinalPostProcessSettings.AmbientOcclusionDistance_DEPRECATED операцией *= с Scale
2343 Объявляет — float Value = FMath::Clamp(CVarMotionBlurScale.GetValueOnGameThread(), 0.0f, 50.0f);
2345 Обновляет FinalPostProcessSettings.MotionBlurAmount операцией *= с Value
2349 Объявляет — float Value = CVarMotionBlurAmount.GetValueOnGameThread();
2351 Если (Value >= 0.0f)
2353   Записывает в FinalPostProcessSettings.MotionBlurAmount значение Value
2358 Объявляет — float Value = CVarMotionBlurMax.GetValueOnGameThread();
2360 Если (Value >= 0.0f)
2362   Записывает в FinalPostProcessSettings.MotionBlurMax значение Value
2367 Объявляет — int32 TargetFPS = CVarMotionBlurTargetFPS.GetValueOnGameThread();
2369 Если (TargetFPS >= 0)
2371   Записывает в FinalPostProcessSettings.MotionBlurTargetFPS значение TargetFPS
2376 Объявляет — float Value = CVarSceneColorFringeMax.GetValueOnGameThread();
2378 Если (Value >= 0.0f)
2380   Записывает в FinalPostProcessSettings.SceneFringeIntensity значение FMath::Min(FinalPostProcessSettings.SceneFringeIntensity, Value)
2382 Иначе
2382   Если (Value == -2.0f)
2384     Записывает в FinalPostProcessSettings.SceneFringeIntensity значение 5.0f
2387 Если (!Family->EngineShowFlags.SceneColorFringe || !Family->EngineShowFlags.CameraImperfections)
2389   Записывает в FinalPostProcessSettings.SceneFringeIntensity значение 0
2393 Если (!Family->EngineShowFlags.Lighting || !Family->EngineShowFlags.GlobalIllumination)
2395   Записывает в FinalPostProcessSettings.IndirectLightingColor значение FLinearColor(0,0,0,0)
2396   Записывает в FinalPostProcessSettings.IndirectLightingIntensity значение 0.0f
2399 Если (AllowDebugViewmodes())
2401   Вызывает ConfigureBufferVisualizationSettings()
2404 Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
2405   Если (Family->EngineShowFlags.IsVisualizeCalibrationEnabled())
2407     Вызывает ConfigureVisualizeCalibrationSettings()
2411 Ветка препроцессора — #if WITH_EDITOR
2412   Объявляет — FHighResScreenshotConfig& Config = GetHighResScreenshotConfig();
2415   Записывает в FinalPostProcessSettings.HighResScreenshotMaterial значение Config.HighResScreenshotMaterial
2416   Записывает в FinalPostProcessSettings.HighResScreenshotMaskMaterial значение Config.HighResScreenshotMaskMaterial
2417   Записывает в FinalPostProcessSettings.HighResScreenshotCaptureRegionMaterial значение NULL
2420   Если (Config.bDisplayCaptureRegion && !GIsHighResScreenshot)
2423     Если ((Config.UnscaledCaptureRegion != UnscaledViewRect) && (Config.UnscaledCaptureRegion.Area() > 0) && (State != NULL))
2426       Объявляет — auto ConfigViewport = Config.TargetViewport.Pin();
2427       Если (ConfigViewport.IsValid() && Family->RenderTarget == ConfigViewport.Get())
2429         Объявляет — static const FName ParamName = "RegionRect";
2430         Объявляет — FLinearColor NormalizedCaptureRegion;
2433         Записывает в NormalizedCaptureRegion.R значение (float)Config.UnscaledCaptureRegion.Min.X / (float)UnscaledViewRect.Width()
2434         Записывает в NormalizedCaptureRegion.G значение (float)Config.UnscaledCaptureRegion.Min.Y / (float)UnscaledViewRect.Height()
2435         Записывает в NormalizedCaptureRegion.B значение (float)Config.UnscaledCaptureRegion.Max.X / (float)UnscaledViewRect.Width()
2436         Записывает в NormalizedCaptureRegion.A значение (float)Config.UnscaledCaptureRegion.Max.Y / (float)UnscaledViewRect.Height()
2439         Записывает в FinalPostProcessSettings.HighResScreenshotCaptureRegionMaterial значение State->GetReusableMID(Config.HighResScreenshotCaptureRegionMaterial)
2440         Вызывает FinalPostProcessSettings.HighResScreenshotCaptureRegionMaterial->SetVectorParameterValue(ParamName, NormalizedCaptureRegion)
2446 Если (State != nullptr)
2448   Вызывает State->SetExposureCompensationCurve(FinalPostProcessSettings.AutoExposureBiasCurve)
2451 Ветка препроцессора — #if DO_CHECK || USING_CODE_ANALYSIS
2452   Вызывает check(VerifyMembersChecks())
```

<a id="sym-1349485"></a>

## FSceneView::ConfigureBufferVisualizationSettings

Source/Runtime/Engine/Private/SceneView.cpp, строка 2456 · function

```
void FSceneView::ConfigureBufferVisualizationSettings()
```

AST · строки 2456–2523

```
2458 Объявляет — bool bBufferDumpingRequired = (FScreenshotRequest::IsScreenshotRequested() || GIsHighResScreenshot || GIsDumpingMovie);
2459 Объявляет — bool bVisualizationRequired = Family->EngineShowFlags.VisualizeBuffer;
2461 Если (bVisualizationRequired || bBufferDumpingRequired)
2463   Записывает в FinalPostProcessSettings.bBufferVisualizationDumpRequired значение bBufferDumpingRequired
2464   Вызывает FinalPostProcessSettings.BufferVisualizationOverviewMaterials.Empty()
2466   Если (bBufferDumpingRequired)
2468     Записывает в FinalPostProcessSettings.BufferVisualizationDumpBaseFilename значение FPaths::GetBaseFilename(FScreenshotRequest::GetFilename(), false)
2472   Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.BufferVisualizationOverviewTargets"));
2473   Объявляет — FString SelectedMaterialNames = CVar->GetString();
2475   Объявляет — FBufferVisualizationData& BufferVisualizationData = GetBufferVisualizationData();
2477   Если (BufferVisualizationData.IsDifferentToCurrentOverviewMaterialNames(SelectedMaterialNames))
2479     Объявляет — FString Left, Right;
2482     Вызывает BufferVisualizationData.SetCurrentOverviewMaterialNames(SelectedMaterialNames)
2483     Вызывает BufferVisualizationData.GetOverviewMaterials().Empty()
2486     Цикл с условием — while (SelectedMaterialNames.Len())
2489       Если (!SelectedMaterialNames.Split(TEXT(","), &Left, &Right))
2491         Записывает в Left значение SelectedMaterialNames
2492         Записывает в Right значение FString()
2496       Вызывает Left.TrimStartInline()
2497       Объявляет — UMaterialInterface* Material = BufferVisualizationData.GetMaterial(*Left);
2499       Если (Material == NULL && Left.Len() > 0)
2501         Вызывает UE_LOGF(LogBufferVisualization, Warning, "Unknown material '%ls'", *Left)
2506       Вызывает BufferVisualizationData.GetOverviewMaterials().Add(Material)
2508       Записывает в SelectedMaterialNames значение Right
2513   Цикл — for (TArray<UMaterialInterface*>::TConstIterator It = BufferVisualizationData.GetOverviewMaterials().CreateConstIterator(); It; ++It)
2515     Объявляет — UMaterialInterface* VisMat = *It;
2516     Если (VisMat && bBufferDumpingRequired)
2518       Вызывает VisMat->EnsureIsComplete()
2520     Вызывает FinalPostProcessSettings.BufferVisualizationOverviewMaterials.Add(VisMat)
```

<a id="sym-1349486"></a>

## FSceneView::ConfigureVisualizeCalibrationSettings

Source/Runtime/Engine/Private/SceneView.cpp, строка 2527 · function

```
void FSceneView::ConfigureVisualizeCalibrationSettings()
```

AST · строки 2527–2562

```
2529 Объявляет — const URendererSettings* Settings = GetDefault<URendererSettings>();
2530 Вызывает check(Settings)
2532 Объявляет — auto ConfigureCalibrationSettings = [](const FSoftObjectPath& InPath, UMaterialInterface*& OutMaterialInterface, FName& OutMaterialName) { if (InPath.IsValid()) { if (UMaterial* Material = Cast<UMaterial>(InPath.TryLoad())) { OutMaterialInterface = Material; OutMaterialName = *Material->GetPathName(); } else { UE_LOGF(LogBufferVisualization, Warning, "Error loading material '%ls'", *InPath.ToString()); OutMaterialInterface = nullptr; OutMaterialName = NAME_None; } } };
2550 Если (Family->EngineShowFlags.VisualizeCalibrationColor)
2552   Вызывает ConfigureCalibrationSettings(Settings->VisualizeCalibrationColorMaterialPath, FinalPostProcessSettings.VisualizeCalibrationColorMaterial, CurrentVisualizeCalibrationColorMaterialName)
2554 Иначе
2554   Если (Family->EngineShowFlags.VisualizeCalibrationGrayscale)
2556     Вызывает ConfigureCalibrationSettings(Settings->VisualizeCalibrationGrayscaleMaterialPath, FinalPostProcessSettings.VisualizeCalibrationGrayscaleMaterial, CurrentVisualizeCalibrationGrayscaleMaterialName)
2558   Иначе
2558     Если (Family->EngineShowFlags.VisualizeCalibrationCustom)
2560       Вызывает ConfigureCalibrationSettings(Settings->VisualizeCalibrationCustomMaterialPath, FinalPostProcessSettings.VisualizeCalibrationCustomMaterial, CurrentVisualizeCalibrationCustomMaterialName)
```

<a id="sym-1349487"></a>

## FSceneView::ConfigureVisualizeCalibrationSettings::__anon7f1605a10102

Source/Runtime/Engine/Private/SceneView.cpp, строка 2533 · function

```
FSceneView::ConfigureVisualizeCalibrationSettings::__anon7f1605a10102(const FSoftObjectPath& InPath, UMaterialInterface*& OutMaterialInterface, FName& OutMaterialName)
```

Лямбда AST · строки 2533–2548

```
2532 Захват лямбды — []
2534 Если (InPath.IsValid())
2536   Если (UMaterial* Material = Cast<UMaterial>(InPath.TryLoad()))
2538     Записывает в OutMaterialInterface значение Material
2539     Записывает в OutMaterialName значение *Material->GetPathName()
2541   Иначе
2543     Вызывает UE_LOGF(LogBufferVisualization, Warning, "Error loading material '%ls'", *InPath.ToString())
2544     Записывает в OutMaterialInterface значение nullptr
2545     Записывает в OutMaterialName значение NAME_None
```

<a id="sym-1349488"></a>

## FSceneView::GetShaderPlatform

Source/Runtime/Engine/Private/SceneView.cpp, строка 2566 · function

```
EShaderPlatform FSceneView::GetShaderPlatform() const
```

AST · строки 2566–2569

```
2568 Возвращает GShaderPlatformForFeatureLevel[GetFeatureLevel()]
```

<a id="sym-1349489"></a>

## FSceneView::IsInstancedStereoPass

Source/Runtime/Engine/Private/SceneView.cpp, строка 2571 · function

```
bool FSceneView::IsInstancedStereoPass() const
```

AST · строки 2571–2574

```
2573 Возвращает IsInstancedStereo() && IStereoRendering::IsAPrimaryView(*this)
```

<a id="sym-1349490"></a>

## FSceneView::GetScreenPositionScaleBias

Source/Runtime/Engine/Private/SceneView.cpp, строка 2576 · function

```
FVector4f FSceneView::GetScreenPositionScaleBias(const FIntPoint & BufferSize,const FIntRect & ViewRect)
```

AST · строки 2576–2589

```
2578 Объявляет — const float InvBufferSizeX = 1.0f / BufferSize.X;
2579 Объявляет — const float InvBufferSizeY = 1.0f / BufferSize.Y;
2582 Возвращает FVector4f( ViewRect.Width() * InvBufferSizeX / +2.0f, ViewRect.Height() * InvBufferSizeY / (-2.0f * GProjectionSignY), // Warning: note legacy flipped Y and X (ViewRect.Height() / 2.0f + ViewRect.Min.Y) * InvBufferSizeY, (ViewRect.Width() / 2.0f + ViewRect.Min.X) * InvBufferSizeX )
```

<a id="sym-1349491"></a>

## SetupViewRectUniformBufferParameters

Source/Runtime/Engine/Private/SceneView.cpp, строка 2591 · function

```
void SetupViewRectUniformBufferParameters(FViewUniformShaderParameters & ViewUniformShaderParameters,const FIntPoint & BufferSize,const FIntRect & EffectiveViewRect,const FViewMatrices & InViewMatrices,const FViewMatrices & InPrevViewMatrices,const FSetupViewUniformParametersInputs & Inputs)
```

AST · строки 2591–2700

```
2599 Вызывает checkfSlow(EffectiveViewRect.Area() > 0, TEXT("Invalid-size EffectiveViewRect passed to CreateUniformBufferParameters [%d * %d]."), EffectiveViewRect.Width(), EffectiveViewRect.Height())
2600 Вызывает ensureMsgf((BufferSize.X > 0 && BufferSize.Y > 0), TEXT("Invalid-size BufferSize passed to CreateUniformBufferParameters [%d * %d]."), BufferSize.X, BufferSize.Y)
2602 Записывает в ViewUniformShaderParameters.ViewRectMin значение FVector4f(EffectiveViewRect.Min.X, EffectiveViewRect.Min.Y, 0.0f, 0.0f)
2603 Записывает в ViewUniformShaderParameters.ViewSizeAndInvSize значение FVector4f(EffectiveViewRect.Width(), EffectiveViewRect.Height(), 1.0f / float(EffectiveViewRect.Width()), 1.0f / float(EffectiveViewRect.Height()))
2604 Записывает в ViewUniformShaderParameters.ViewRectMinAndSize значение FUintVector4(EffectiveViewRect.Min.X, EffectiveViewRect.Min.Y, EffectiveViewRect.Width(), EffectiveViewRect.Height())
2607 Записывает в ViewUniformShaderParameters.LightProbeSizeRatioAndInvSizeRatio значение FVector4f(1.0f, 1.0f, 1.0f, 1.0f)
2610 Объявляет — const float InvBufferSizeX = 1.0f / BufferSize.X;
2611 Объявляет — const float InvBufferSizeY = 1.0f / BufferSize.Y;
2613 Записывает в ViewUniformShaderParameters.ScreenPositionScaleBias значение FSceneView::GetScreenPositionScaleBias(BufferSize, EffectiveViewRect)
2615 Записывает в ViewUniformShaderParameters.BufferSizeAndInvSize значение FVector4f(BufferSize.X, BufferSize.Y, InvBufferSizeX, InvBufferSizeY)
2616 Записывает в ViewUniformShaderParameters.BufferBilinearUVMinMax значение FVector4f( InvBufferSizeX * (EffectiveViewRect.Min.X + 0.5), InvBufferSizeY * (EffectiveViewRect.Min.Y + 0.5), InvBufferSizeX * (EffectiveViewRect.Max.X - 0.5), InvBufferSizeY * (EffectiveViewRect.Max.Y - 0.5))
2623 Если (Inputs.FOV != 0)
2625   Объявляет — float RadFOV = (UE_PI / 180.0f) * Inputs.FOV;
2626   Записывает в ViewUniformShaderParameters.EyeToPixelSpreadAngle значение FPlatformMath::Atan((2.0f * FPlatformMath::Tan(RadFOV * 0.5f)) / BufferSize.Y)
2628 Иначе
2630   Записывает в ViewUniformShaderParameters.EyeToPixelSpreadAngle значение 0
2633 Записывает в ViewUniformShaderParameters.MotionBlurNormalizedToPixel значение Inputs.MotionBlurMax * EffectiveViewRect.Width() / 100.0f
2635 Если (Inputs.bNullifyWorldSpacePosition)
2638   Записывает в ViewUniformShaderParameters.SVPositionToTranslatedWorld значение FMatrix44f( FMatrix(FPlane(0, 0, 0, 0), FPlane(0, 0, 0, 0), FPlane(0, 0, 0, 0), FPlane(0, 0, 1, 1)))
2644 Иначе
2652   Объявляет — float Mx = 2.0f * ViewUniformShaderParameters.ViewSizeAndInvSize.Z;
2653   Объявляет — float My = -2.0f * ViewUniformShaderParameters.ViewSizeAndInvSize.W;
2654   Объявляет — float Ax = -1.0f - 2.0f * EffectiveViewRect.Min.X * ViewUniformShaderParameters.ViewSizeAndInvSize.Z;
2655   Объявляет — float Ay = 1.0f + 2.0f * EffectiveViewRect.Min.Y * ViewUniformShaderParameters.ViewSizeAndInvSize.W;
2659   Записывает в ViewUniformShaderParameters.SVPositionToTranslatedWorld значение FMatrix44f( FMatrix(FPlane(Mx, 0, 0, 0), FPlane(0, My, 0, 0), FPlane(0, 0, 1, 0), FPlane(Ax, Ay, 0, 1)) * InViewMatrices.GetClipToTranslatedWorld())
2672 Объявляет — FVector4f TanAndInvTanFOV = InViewMatrices.GetTanAndInvTanHalfFOV();
2673 Записывает в ViewUniformShaderParameters.TanAndInvTanHalfFOV значение TanAndInvTanFOV
2674 Записывает в ViewUniformShaderParameters.PrevTanAndInvTanHalfFOV значение InPrevViewMatrices.GetTanAndInvTanHalfFOV()
2675 Записывает в ViewUniformShaderParameters.FirstPersonTanAndInvTanHalfFOV значение InViewMatrices.GetFirstPersonTanAndInvTanHalfFOV()
2676 Записывает в ViewUniformShaderParameters.PrevFirstPersonTanAndInvTanHalfFOV значение InPrevViewMatrices.GetFirstPersonTanAndInvTanHalfFOV()
2678 Если (InViewMatrices.IsPerspectiveProjection())
2680   Записывает в ViewUniformShaderParameters.WorldDepthToPixelWorldRadius значение FVector2f(TanAndInvTanFOV.X / float(EffectiveViewRect.Width()), 0.0f)
2681   Записывает в ViewUniformShaderParameters.ScreenRayLengthMultiplier значение FVector4f(TanAndInvTanFOV.X, TanAndInvTanFOV.Y, 0, 0)
2683 Иначе
2685   Записывает в ViewUniformShaderParameters.WorldDepthToPixelWorldRadius значение FVector2f(0.0f, TanAndInvTanFOV.X)
2686   Записывает в ViewUniformShaderParameters.ScreenRayLengthMultiplier значение FVector4f(0,0,TanAndInvTanFOV.X, TanAndInvTanFOV.Y)
2690 Объявляет — float FovFixX = ViewUniformShaderParameters.TanAndInvTanHalfFOV.X;
2691 Объявляет — float FovFixY = ViewUniformShaderParameters.TanAndInvTanHalfFOV.Y;
2693 Записывает в ViewUniformShaderParameters.ScreenToViewSpace.X значение BufferSize.X * ViewUniformShaderParameters.ViewSizeAndInvSize.Z * 2 * FovFixX
2694 Записывает в ViewUniformShaderParameters.ScreenToViewSpace.Y значение BufferSize.Y * ViewUniformShaderParameters.ViewSizeAndInvSize.W * -2 * FovFixY
2696 Записывает в ViewUniformShaderParameters.ScreenToViewSpace.Z значение -((ViewUniformShaderParameters.ViewRectMin.X * ViewUniformShaderParameters.ViewSizeAndInvSize.Z * 2 * FovFixX) + FovFixX)
2697 Записывает в ViewUniformShaderParameters.ScreenToViewSpace.W значение (ViewUniformShaderParameters.ViewRectMin.Y * ViewUniformShaderParameters.ViewSizeAndInvSize.W * 2 * FovFixY) + FovFixY
2699 Записывает в ViewUniformShaderParameters.ViewResolutionFraction значение EffectiveViewRect.Width() / (float)Inputs.UnscaledViewRect.Width()
```

<a id="sym-1349492"></a>

## SetupCommonViewUniformBufferParameters

Source/Runtime/Engine/Private/SceneView.cpp, строка 2702 · function

```
void SetupCommonViewUniformBufferParameters(FViewUniformShaderParameters & ViewUniformShaderParameters,const FIntPoint & BufferSize,int32 NumMSAASamples,const FIntRect & EffectiveViewRect,const FViewMatrices & InViewMatrices,const FViewMatrices & InPrevViewMatrices,const FSetupViewUniformParametersInputs & Inputs)
```

AST с фрагментами · строки 2702–2925

```
2711 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SetupCommonViewUniformBufferParameters)
2712 Объявляет — FVector4f LocalDiffuseOverrideParameter = Inputs.DiffuseOverrideParameter;
2713 Объявляет — FVector2f LocalRoughnessOverrideParameter = Inputs.RoughnessOverrideParameter;
2715 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2718   Объявляет — float MinValue = LocalDiffuseOverrideParameter.X;
2719   Объявляет — float MaxValue = MinValue + LocalDiffuseOverrideParameter.W;
2721   Объявляет — float NewMinValue = FMath::Max(MinValue, CVarDiffuseColorMin.GetValueOnRenderThread());
2722   Объявляет — float NewMaxValue = FMath::Min(MaxValue, CVarDiffuseColorMax.GetValueOnRenderThread());
2724   Записывает в LocalDiffuseOverrideParameter.X значение LocalDiffuseOverrideParameter.Y = LocalDiffuseOverrideParameter.Z = NewMinValue
2725   Записывает в LocalDiffuseOverrideParameter.W значение NewMaxValue - NewMinValue
2728   Объявляет — float MinValue = LocalRoughnessOverrideParameter.X;
2729   Объявляет — float MaxValue = MinValue + LocalRoughnessOverrideParameter.Y;
2731   Объявляет — float NewMinValue = FMath::Max(MinValue, CVarRoughnessMin.GetValueOnRenderThread());
2732   Объявляет — float NewMaxValue = FMath::Min(MaxValue, CVarRoughnessMax.GetValueOnRenderThread());
2734   Записывает в LocalRoughnessOverrideParameter.X значение NewMinValue
2735   Записывает в LocalRoughnessOverrideParameter.Y значение NewMaxValue - NewMinValue
2739 Объявляет — const FDFRelativeViewMatrices RelativeMatrices = FDFRelativeViewMatrices::Create(InViewMatrices, InPrevViewMatrices);
2740 Объявляет — const FDFVector3 AbsoluteViewOrigin(InViewMatrices.GetViewOrigin());
2741 Объявляет — const FVector ViewOriginHigh(AbsoluteViewOrigin.High);
2742 Объявляет — const FDFVector3 AbsolutePreViewTranslation(InViewMatrices.GetPreViewTranslation());
2744 Записывает в ViewUniformShaderParameters.NumSceneColorMSAASamples значение NumMSAASamples
2745 Записывает в ViewUniformShaderParameters.ViewToTranslatedWorld значение FMatrix44f(InViewMatrices.GetOverriddenInvTranslatedViewMatrix())
2746 Записывает в ViewUniformShaderParameters.TranslatedWorldToClip значение FMatrix44f(InViewMatrices.GetTranslatedWorldToClip())
2747 Записывает в ViewUniformShaderParameters.RelativeWorldToClip значение RelativeMatrices.RelativeWorldToClip
2748 Записывает в ViewUniformShaderParameters.ClipToRelativeWorld значение RelativeMatrices.ClipToRelativeWorld
2749 Записывает в ViewUniformShaderParameters.TranslatedWorldToView значение FMatrix44f(InViewMatrices.GetOverriddenTranslatedViewMatrix())
2750 Записывает в ViewUniformShaderParameters.TranslatedWorldToCameraView значение FMatrix44f(InViewMatrices.GetTranslatedViewMatrix())
2751 Записывает в ViewUniformShaderParameters.CameraViewToTranslatedWorld значение FMatrix44f(InViewMatrices.GetInvTranslatedViewMatrix())
2752 Записывает в ViewUniformShaderParameters.ViewToClip значение RelativeMatrices.ViewToClip
2753 Записывает в ViewUniformShaderParameters.ViewToClipNoAA значение FMatrix44f(InViewMatrices.GetViewToClipNoAA())
2754 Записывает в ViewUniformShaderParameters.ClipToView значение RelativeMatrices.ClipToView
2755 Записывает в ViewUniformShaderParameters.ClipToTranslatedWorld значение FMatrix44f(InViewMatrices.GetClipToTranslatedWorld())
2756 Записывает в ViewUniformShaderParameters.ViewForward значение (FVector3f)InViewMatrices.GetOverriddenTranslatedViewMatrix().GetColumn(2)
2757 Записывает в ViewUniformShaderParameters.ViewUp значение (FVector3f)InViewMatrices.GetOverriddenTranslatedViewMatrix().GetColumn(1)
2758 Записывает в ViewUniformShaderParameters.ViewRight значение (FVector3f)InViewMatrices.GetOverriddenTranslatedViewMatrix().GetColumn(0)
2759 Записывает в ViewUniformShaderParameters.HMDViewNoRollUp значение (FVector3f)InViewMatrices.GetHMDViewMatrixNoRoll().GetColumn(1)
2760 Записывает в ViewUniformShaderParameters.HMDViewNoRollRight значение (FVector3f)InViewMatrices.GetHMDViewMatrixNoRoll().GetColumn(0)
2761 Записывает в ViewUniformShaderParameters.InvDeviceZToWorldZTransform значение Inputs.InvDeviceZToWorldZTransform
2762 Объявляет — FDFVector4 WorldViewOriginDF { (FVector4f)(InViewMatrices.GetOverriddenInvTranslatedViewMatrix().TransformPosition(FVector(0)) - InViewMatrices.GetPreViewTranslation()) };
2763 Записывает в ViewUniformShaderParameters.WorldViewOriginHigh значение WorldViewOriginDF.High
2764 Записывает в ViewUniformShaderParameters.WorldViewOriginLow значение WorldViewOriginDF.Low
2765 Записывает в ViewUniformShaderParameters.ViewOriginHigh значение AbsoluteViewOrigin.High
2766 Записывает в ViewUniformShaderParameters.ViewOriginLow значение AbsoluteViewOrigin.Low
2767 Записывает в ViewUniformShaderParameters.TranslatedWorldCameraOrigin значение FVector3f(InViewMatrices.GetViewOrigin() + InViewMatrices.GetPreViewTranslation())
2768 Записывает в ViewUniformShaderParameters.PreViewTranslationHigh значение AbsolutePreViewTranslation.High
2769 Записывает в ViewUniformShaderParameters.PreViewTranslationLow значение AbsolutePreViewTranslation.Low
2770 Записывает в ViewUniformShaderParameters.PrevViewToClip значение FMatrix44f(InPrevViewMatrices.GetViewToClip())
2771 Записывает в ViewUniformShaderParameters.PrevClipToView значение RelativeMatrices.PrevClipToView
2772 Записывает в ViewUniformShaderParameters.PrevTranslatedWorldToClip значение FMatrix44f(InPrevViewMatrices.GetTranslatedWorldToClip())
2777 Записывает в ViewUniformShaderParameters.PrevTranslatedWorldToView значение FMatrix44f(InPrevViewMatrices.GetOverriddenTranslatedViewMatrix())
2778 Записывает в ViewUniformShaderParameters.PrevViewToTranslatedWorld значение FMatrix44f(InPrevViewMatrices.GetOverriddenInvTranslatedViewMatrix())
2779 Записывает в ViewUniformShaderParameters.PrevTranslatedWorldToCameraView значение FMatrix44f(InPrevViewMatrices.GetTranslatedViewMatrix())
2780 Записывает в ViewUniformShaderParameters.PrevCameraViewToTranslatedWorld значение FMatrix44f(InPrevViewMatrices.GetInvTranslatedViewMatrix())
2781 Объявляет — FDFVector3 PrevWorldCameraOriginDF { InPrevViewMatrices.GetViewOrigin() };
2782 Записывает в ViewUniformShaderParameters.PrevWorldCameraOriginHigh значение PrevWorldCameraOriginDF.High
2783 Записывает в ViewUniformShaderParameters.PrevWorldCameraOriginLow значение PrevWorldCameraOriginDF.Low
2786 Записывает в ViewUniformShaderParameters.PrevWorldViewOriginHigh значение ViewUniformShaderParameters.PrevWorldCameraOriginHigh
2787 Записывает в ViewUniformShaderParameters.PrevWorldViewOriginLow значение ViewUniformShaderParameters.PrevWorldCameraOriginLow
2788 Записывает в ViewUniformShaderParameters.PrevTranslatedWorldCameraOrigin значение FVector3f(InPrevViewMatrices.GetViewOrigin() + InPrevViewMatrices.GetPreViewTranslation())
2789 Объявляет — FDFVector3 PrevPreViewTranslationDF { InPrevViewMatrices.GetPreViewTranslation() };
2790 Записывает в ViewUniformShaderParameters.PrevPreViewTranslationHigh значение PrevPreViewTranslationDF.High
2791 Записывает в ViewUniformShaderParameters.PrevPreViewTranslationLow значение PrevPreViewTranslationDF.Low
2792 Записывает в ViewUniformShaderParameters.PrevClipToRelativeWorld значение RelativeMatrices.PrevClipToRelativeWorld
2795 Объявляет — const FLargeWorldRenderPosition AbsoluteViewOriginTO(InViewMatrices.GetViewOrigin());
2796 Объявляет — const FVector ViewTileOffset = AbsoluteViewOriginTO.GetTileOffset();
2797 Записывает в ViewUniformShaderParameters.ViewTilePosition значение AbsoluteViewOriginTO.GetTile()
2798 Записывает в ViewUniformShaderParameters.RelativeWorldCameraOriginTO значение FVector3f(InViewMatrices.GetViewOrigin() - ViewTileOffset)
2799 Записывает в ViewUniformShaderParameters.RelativeWorldViewOriginTO значение (FVector4f)(InViewMatrices.GetOverriddenInvTranslatedViewMatrix().TransformPosition(FVector(0)) - InViewMatrices.GetPreViewTranslation() - ViewTileOffset)
2800 Записывает в ViewUniformShaderParameters.RelativePreViewTranslationTO значение FVector3f(InViewMatrices.GetPreViewTranslation() + ViewTileOffset)
2801 Записывает в ViewUniformShaderParameters.PrevRelativeWorldCameraOriginTO значение FVector3f(InPrevViewMatrices.GetViewOrigin() - ViewTileOffset)
2802 Записывает в ViewUniformShaderParameters.PrevRelativeWorldViewOriginTO значение ViewUniformShaderParameters.PrevRelativeWorldCameraOriginTO
2803 Записывает в ViewUniformShaderParameters.RelativePrevPreViewTranslationTO значение FVector3f(InPrevViewMatrices.GetPreViewTranslation() + ViewTileOffset)
2806 Объявляет — const FPlane4f TranslatedGlobalClippingPlane(Inputs.GlobalClippingPlane.TranslateBy(InViewMatrices.GetPreViewTranslation()));
2808 Записывает в ViewUniformShaderParameters.GlobalClippingPlane значение FVector4f(TranslatedGlobalClippingPlane.X, TranslatedGlobalClippingPlane.Y, TranslatedGlobalClippingPlane.Z, -TranslatedGlobalClippingPlane.W)
2810 Записывает в ViewUniformShaderParameters.FieldOfViewWideAngles значение FVector2f(2.f * InViewMatrices.ComputeHalfFieldOfViewPerAxis())
2811 Записывает в ViewUniformShaderParameters.PrevFieldOfViewWideAngles значение FVector2f(2.f * InPrevViewMatrices.ComputeHalfFieldOfViewPerAxis())
2812 Записывает в ViewUniformShaderParameters.FirstPersonFieldOfViewWideAngles значение FVector2f(2.f * InViewMatrices.GetFirstPersonHalfFieldOfViewPerAxis())
2813 Записывает в ViewUniformShaderParameters.PrevFirstPersonFieldOfViewWideAngles значение FVector2f(2.f * InPrevViewMatrices.GetFirstPersonHalfFieldOfViewPerAxis())
2814 Записывает в ViewUniformShaderParameters.FirstPersonScale значение InViewMatrices.GetFirstPersonScale()
2815 Записывает в ViewUniformShaderParameters.PrevFirstPersonScale значение InPrevViewMatrices.GetFirstPersonScale()
2816 Записывает в ViewUniformShaderParameters.DiffuseOverrideParameter значение LocalDiffuseOverrideParameter
2817 Записывает в ViewUniformShaderParameters.SpecularOverrideParameter значение Inputs.SpecularOverrideParameter
2818 Записывает в ViewUniformShaderParameters.NormalOverrideParameter значение Inputs.NormalOverrideParameter
2819 Записывает в ViewUniformShaderParameters.RoughnessOverrideParameter значение LocalRoughnessOverrideParameter
2820 Записывает в ViewUniformShaderParameters.AmbientOcclusionOverrideParameter значение Inputs.AmbientOcclusionOverrideParameter
2821 Записывает в ViewUniformShaderParameters.WorldCameraMovementSinceLastFrame значение FVector3f(InViewMatrices.GetViewOrigin() - InPrevViewMatrices.GetViewOrigin())
2822 Записывает в ViewUniformShaderParameters.CullingSign значение Inputs.bReverseCulling ? -1.0f : 1.0f
2823 Записывает в ViewUniformShaderParameters.NearPlane значение InViewMatrices.ComputeNearPlane()
2824 Записывает в ViewUniformShaderParameters.OrthoFarPlane значение InViewMatrices.ComputeOrthoFarPlane()
2825 Записывает в ViewUniformShaderParameters.MaterialTextureMipBias значение 0.0f
2826 Записывает в ViewUniformShaderParameters.MaterialTextureDerivativeMultiply значение 1.0f
2827 Записывает в ViewUniformShaderParameters.ResolutionFractionAndInv значение FVector2f(1.0f, 1.0f)
2828 Записывает в ViewUniformShaderParameters.ProjectionDepthThicknessScale значение InViewMatrices.GetPerProjectionDepthThicknessScale()
2830 Записывает в ViewUniformShaderParameters.bCheckerboardSubsurfaceProfileRendering значение 0
2832 Записывает в ViewUniformShaderParameters.ScreenToRelativeWorld значение FMatrix44f(InViewMatrices.GetScreenToClipMatrix()) * ViewUniformShaderParameters.ClipToRelativeWorld
2835 Записывает в ViewUniformShaderParameters.ScreenToTranslatedWorld значение FMatrix44f(InViewMatrices.GetScreenToClipMatrix() * InViewMatrices.GetClipToTranslatedWorld())
2838 Записывает в ViewUniformShaderParameters.MobileMultiviewShadowTransform значение FMatrix44f(InViewMatrices.GetScreenToClipMatrix() * InViewMatrices.GetClipToTranslatedWorld() * FTranslationMatrix(-InViewMatrices.GetPreViewTranslation()))
2841 Записывает в ViewUniformShaderParameters.MobileMultiviewDecalTransform значение FMatrix44f(FTranslationMatrix(InViewMatrices.GetPreViewTranslation()) * InViewMatrices.GetTranslatedWorldToClip())
2844 Записывает в ViewUniformShaderParameters.PrevScreenToTranslatedWorld значение FMatrix44f(InPrevViewMatrices.GetScreenToClipMatrix() * InPrevViewMatrices.GetClipToTranslatedWorld())
2848 Объявляет — FVector DeltaTranslation = InPrevViewMatrices.GetPreViewTranslation() - InViewMatrices.GetPreViewTranslation();
2849 Объявляет — FMatrix InvViewProj = InViewMatrices.ComputeInvProjectionNoAAMatrix() * InViewMatrices.GetTranslatedViewMatrix().GetTransposed();
2850 Объявляет — FMatrix PrevViewProj = FTranslationMatrix(DeltaTranslation) * InPrevViewMatrices.GetTranslatedViewMatrix() * InPrevViewMatrices.ComputeProjectionNoAAMatrix();
2852 Записывает в ViewUniformShaderParameters.ClipToPrevClip значение FMatrix44f(InvViewProj * PrevViewProj)
2856 Объявляет — FVector DeltaTranslation = InPrevViewMatrices.GetPreViewTranslation() - InViewMatrices.GetPreViewTranslation();
2857 Объявляет — FMatrix InvViewProj = InViewMatrices.GetClipToView() * InViewMatrices.GetTranslatedViewMatrix().GetTransposed();
2858 Объявляет — FMatrix PrevViewProj = FTranslationMatrix(DeltaTranslation) * InPrevViewMatrices.GetTranslatedViewMatrix() * InPrevViewMatrices.GetViewToClip();
2860 Записывает в ViewUniformShaderParameters.ClipToPrevClipWithAA значение FMatrix44f(InvViewProj * PrevViewProj)
2863 Записывает в ViewUniformShaderParameters.FirstPersonTransform значение FMatrix44f(InViewMatrices.GetWorldToFirstPerson())
2864 Записывает в ViewUniformShaderParameters.PrevFirstPersonTransform значение FMatrix44f(InPrevViewMatrices.GetWorldToFirstPerson())
2865 Записывает в ViewUniformShaderParameters.InvFirstPersonTransform значение FMatrix44f(InViewMatrices.GetFirstPersonToWorld())
2868 Записывает в ViewUniformShaderParameters.TemporalAAJitter значение FVector4f( (float)InViewMatrices.GetTemporalAAJitter().X, (float)InViewMatrices.GetTemporalAAJitter().Y, (float)InPrevViewMatrices.GetTemporalAAJitter().X, (float)InPrevViewMatrices.GetTemporalAAJitter().Y )
2872 Записывает в ViewUniformShaderParameters.DebugViewModeMask значение Inputs.DebugViewShaderMode != DVSM_None ? 1 : 0
2873 Записывает в ViewUniformShaderParameters.UnlitViewmodeMask значение Inputs.EngineShowFlags && ((!Inputs.EngineShowFlags->Lighting && Inputs.EngineShowFlags->UnlitViewmode) || Inputs.EngineShowFlags->PathTracing) ? 1 : 0
2874 Записывает в ViewUniformShaderParameters.OutOfBoundsMask значение Inputs.EngineShowFlags && Inputs.EngineShowFlags->VisualizeOutOfBoundsPixels ? 1 : 0
2876 Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
2877   Объявляет — float OverrideTimeMaterialExpression = CVarOverrideTimeMaterialExpressions.GetValueOnRenderThread();
2878   Если (OverrideTimeMaterialExpression >= 0.0f)
2880     Записывает в ViewUniformShaderParameters.PrevFrameGameTime значение OverrideTimeMaterialExpression
2881     Записывает в ViewUniformShaderParameters.PrevFrameRealTime значение OverrideTimeMaterialExpression
2882     Записывает в ViewUniformShaderParameters.GameTime значение OverrideTimeMaterialExpression
2883     Записывает в ViewUniformShaderParameters.RealTime значение OverrideTimeMaterialExpression
2884     Записывает в ViewUniformShaderParameters.DeltaTime значение 0.0f
2886   Фрагмент с неоднозначным синтаксисом — else
2889 Записывает в ViewUniformShaderParameters.PrevFrameGameTime значение Inputs.Time.GetWorldTimeSeconds() - Inputs.Time.GetDeltaWorldTimeSeconds()
2890 Записывает в ViewUniformShaderParameters.PrevFrameRealTime значение Inputs.Time.GetRealTimeSeconds() - Inputs.Time.GetDeltaRealTimeSeconds()
2891 Записывает в ViewUniformShaderParameters.GameTime значение Inputs.Time.GetWorldTimeSeconds()
2892 Записывает в ViewUniformShaderParameters.RealTime значение Inputs.Time.GetRealTimeSeconds()
2893 Записывает в ViewUniformShaderParameters.DeltaTime значение Inputs.Time.GetDeltaWorldTimeSeconds()
2896 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2897   Объявляет — static FIntPoint LockedCursorPos = Inputs.CursorPosition;
2898   Если (CVarFreezeMouseCursor.GetValueOnRenderThread() == 0 && Inputs.CursorPosition.X >= 0 && Inputs.CursorPosition.Y >= 0)
2900     Записывает в LockedCursorPos значение Inputs.CursorPosition
2903   Если (CVarMouseCursorX.GetValueOnRenderThread() >= 0 && CVarMouseCursorY.GetValueOnRenderThread() >= 0)
2905     Записывает в LockedCursorPos.X значение CVarMouseCursorX.GetValueOnRenderThread()
2906     Записывает в LockedCursorPos.Y значение CVarMouseCursorY.GetValueOnRenderThread()
2909   Записывает в ViewUniformShaderParameters.CursorPosition значение LockedCursorPos
2912 Записывает в ViewUniformShaderParameters.Random значение FMath::Rand()
2914 Записывает в ViewUniformShaderParameters.FrameNumber значение Inputs.FrameNumber
2916 Записывает в ViewUniformShaderParameters.FrameCounter значение Inputs.FrameCounter
2917 Записывает в ViewUniformShaderParameters.WorldIsPaused значение Inputs.bWorldIsPaused
2919 Записывает в ViewUniformShaderParameters.CameraCut значение Inputs.bCameraCut ? 1 : (InViewMatrices.IsPerspectiveProjection() != InPrevViewMatrices.IsPerspectiveProjection())
2921 Записывает в ViewUniformShaderParameters.MinRoughness значение FMath::Clamp(CVarGlobalMinRoughnessOverride.GetValueOnRenderThread(), 0.02f, 1.0f)
2924 Вызывает SetupViewRectUniformBufferParameters(ViewUniformShaderParameters, BufferSize, EffectiveViewRect, InViewMatrices, InPrevViewMatrices, Inputs)
```

<a id="sym-1349493"></a>

## FSceneView::SetupViewRectUniformBufferParameters

Source/Runtime/Engine/Private/SceneView.cpp, строка 2927 · function

```
void FSceneView::SetupViewRectUniformBufferParameters(FViewUniformShaderParameters & ViewUniformShaderParameters,const FIntPoint & InBufferSize,const FIntRect & InEffectiveViewRect,const FViewMatrices & InViewMatrices,const FViewMatrices & InPrevViewMatrices) const
```

AST · строки 2927–2935

```
2934 Вызывает ::SetupViewRectUniformBufferParameters(ViewUniformShaderParameters, InBufferSize, InEffectiveViewRect, InViewMatrices, InPrevViewMatrices, FSetupViewUniformParametersInputs::Create(*this))
```

<a id="sym-1349494"></a>

## FSceneView::SetupCommonViewUniformBufferParameters

Source/Runtime/Engine/Private/SceneView.cpp, строка 2937 · function

```
void FSceneView::SetupCommonViewUniformBufferParameters(FViewUniformShaderParameters & ViewUniformShaderParameters,const FIntPoint & BufferSize,int32 NumMSAASamples,const FIntRect & EffectiveViewRect,const FViewMatrices & InViewMatrices,const FViewMatrices & InPrevViewMatrices) const
```

AST · строки 2937–2946

```
2945 Вызывает ::SetupCommonViewUniformBufferParameters(ViewUniformShaderParameters, BufferSize, NumMSAASamples, EffectiveViewRect, InViewMatrices, InPrevViewMatrices, FSetupViewUniformParametersInputs::Create(*this))
```

<a id="sym-1349495"></a>

## FSceneView::HasValidEyeAdaptationBuffer

Source/Runtime/Engine/Private/SceneView.cpp, строка 2948 · function

```
bool FSceneView::HasValidEyeAdaptationBuffer() const
```

AST · строки 2948–2955

```
2950 Если (EyeAdaptationViewState)
2952   Возвращает EyeAdaptationViewState->HasValidEyeAdaptationBuffer()
2954 Возвращает false
```

<a id="sym-1349496"></a>

## FSceneView::GetEyeAdaptationBuffer

Source/Runtime/Engine/Private/SceneView.cpp, строка 2957 · function

```
FRDGPooledBuffer * FSceneView::GetEyeAdaptationBuffer() const
```

AST · строки 2957–2964

```
2959 Если (EyeAdaptationViewState)
2961   Возвращает EyeAdaptationViewState->GetCurrentEyeAdaptationBuffer()
2963 Возвращает nullptr
```

<a id="sym-1349497"></a>

## FSceneView::GetLastEyeAdaptationExposure

Source/Runtime/Engine/Private/SceneView.cpp, строка 2967 · function

```
float FSceneView::GetLastEyeAdaptationExposure() const
```

AST · строки 2967–2974

```
2969 Если (EyeAdaptationViewState)
2971   Возвращает EyeAdaptationViewState->GetLastEyeAdaptationExposure()
2973 Возвращает 0.0f
```

<a id="sym-1349498"></a>

## FSceneView::GetLastAverageSceneLuminance

Source/Runtime/Engine/Private/SceneView.cpp, строка 2977 · function

```
float FSceneView::GetLastAverageSceneLuminance() const
```

AST · строки 2977–2984

```
2979 Если (EyeAdaptationViewState)
2981   Возвращает EyeAdaptationViewState->GetLastAverageSceneLuminance()
2983 Возвращает 0.0f
```

<a id="sym-1349499"></a>

## FSceneView::GetPrimarySceneView

Source/Runtime/Engine/Private/SceneView.cpp, строка 2986 · function

```
const FSceneView * FSceneView::GetPrimarySceneView() const
```

AST · строки 2986–2994

```
2989 Если (Family && Family->Views.IsValidIndex(PrimaryViewIndex))
2991   Возвращает Family->Views[PrimaryViewIndex]
2993 Возвращает this
```

<a id="sym-1349500"></a>

## FSceneView::GetInstancedSceneView

Source/Runtime/Engine/Private/SceneView.cpp, строка 2996 · function

```
const FSceneView * FSceneView::GetInstancedSceneView() const
```

AST · строки 2996–3009

```
2999 Если (bIsSinglePassStereo && StereoPass != EStereoscopicPass::eSSP_FULL)
3002   Если (Family && Family->Views.IsValidIndex(PrimaryViewIndex + 1))
3004     Объявляет — const FSceneView* SecondaryView = Family->Views[PrimaryViewIndex + 1];
3005     Возвращает IStereoRendering::IsASecondaryView(*SecondaryView) ? SecondaryView : nullptr
3008 Возвращает nullptr
```

<a id="sym-1349501"></a>

## FSceneView::GetSecondaryViews

Source/Runtime/Engine/Private/SceneView.cpp, строка 3011 · function

```
TArray<const FSceneView * > FSceneView::GetSecondaryViews() const
```

AST · строки 3011–3022

```
3014 Объявляет — TArray<const FSceneView*> Views;
3015 Вызывает Views.Reserve(Family->Views.Num())
3016 Цикл — for (int32 ViewIndex = PrimaryViewIndex + 1; ViewIndex < Family->Views.Num() && IStereoRendering::IsASecondaryView(*Family->Views[ViewIndex]); ViewIndex++)
3019   Вызывает Views.Add(Family->Views[ViewIndex])
3021 Возвращает Views
```

<a id="sym-1349502"></a>

## FSceneViewFamily::ConstructionValues::ConstructionValues

Source/Runtime/Engine/Private/SceneView.cpp, строка 3024 · function

```
FSceneViewFamily::ConstructionValues::ConstructionValues(const FRenderTarget * InRenderTarget,FSceneInterface * InScene,const FEngineShowFlags & InEngineShowFlags)
```

Границы Ctags · строки 3024–3050

```
3041 Если ( InScene != NULL )
3043   Объявляет — UWorld* World = InScene->GetWorld();
3045   Если ( World && IsInGameThread() )
3047     Вызывает SetTime(World->GetTime())
```

<a id="sym-1349503"></a>

## FSceneViewFamily::FSceneViewFamily

Source/Runtime/Engine/Private/SceneView.cpp, строка 3052 · function

```
FSceneViewFamily::FSceneViewFamily(const ConstructionValues & CVS)
```

AST с фрагментами · строки 3052–3138

```
3053 Инициализирует — : ViewMode(VMI_Lit), RenderTarget(CVS.RenderTarget), RenderTargetDepth(CVS.RenderTargetDepth), Scene(CVS.Scene), EngineShowFlags(CVS.EngineShowFlags), Time(CVS.Time), FrameNumber(UINT_MAX), bAdditionalViewFamily(CVS.bAdditionalViewFamily), bRealtimeUpdate(CVS.bRealtimeUpdate), bDeferClear(CVS.bDeferClear), bResolveScene(CVS.bResolveScene), bMultiGPUForkAndJoin(false), SceneCaptureSource(SCS_FinalColorLDR), SceneCaptureCompositeMode(SCCM_Overwrite), bWorldIsPaused(false), bIsHDR(false), bRequireMultiView(CVS.bRequireMultiView), SecondaryViewFraction(1.0f), SecondaryScreenPercentageMethod(ESecondaryScreenPercentageMethod::LowerPixelDensitySimulation), SceneRenderer(nullptr), ScreenPercentageInterface(nullptr), TemporalUpscalerInterface(nullptr), MegaFiltersInterface(nullptr), PrimarySpatialUpscalerInterface(nullptr), SecondarySpatialUpscalerInterface(nullptr)
3081 Вызывает ensure(CVS.bTimesSet)
3083 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3084   Объявляет — int32 Value = CVarRenderTimeFrozen.GetValueOnAnyThread();
3085   Если (Value)
3087     Записывает в Time значение FGameTime::CreateDilated(0.0, Time.GetDeltaRealTimeSeconds(), 0.0, Time.GetDeltaWorldTimeSeconds())
3091 Ветка препроцессора — #if WITH_DEBUG_VIEW_MODES
3092   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ViewModeParam = CVS.ViewModeParam;
3094   Записывает в ViewModeParamName значение CVS.ViewModeParamName
3095   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3098 Записывает в bCurrentlyBeingEdited значение false
3100 Записывает в bOverrideVirtualTextureThrottle значение false
3101 Записывает в VirtualTextureFeedbackFactor значение VirtualTextureScalability::GetVirtualTextureFeedbackFactor()
3103 Если (IsDefaultBackBufferLinearSDR())
3107   Записывает в SceneCaptureSource значение SCS_FinalToneCurveHDR
3110 Ветка препроцессора — #if !WITH_EDITOR
3111   Вызывает check(!EngineShowFlags.StationaryLightOverlap)
3112   Ветка препроцессора — #else
3116     Если (IsInGameThread() && Scene)
3118       Объявляет — UWorld* World = Scene->GetWorld();
3120       Если (World)
3122         Если (World->IsGameWorld())
3124           Записывает в EngineShowFlags.LOD значение 1
3128         Записывает в bWorldIsPaused значение !(World->IsCameraMoveable() || World->bDebugFrameStepExecutedThisFrame || World->bToggledBetweenPIEandSIEThisFrame)
3132     Записывает в bDrawBaseInfo значение true
3133     Записывает в bNullifyWorldSpacePosition значение false
3135 Записывает в LandscapeLODOverride значение -1
3137 Записывает в EngineShowFlags.ScreenPercentage значение SupportsScreenPercentage()
```

<a id="sym-1349504"></a>

## FSceneViewFamily::~FSceneViewFamily

Source/Runtime/Engine/Private/SceneView.cpp, строка 3140 · function

```
FSceneViewFamily::~FSceneViewFamily()
```

AST · строки 3140–3171

```
3143 Если (ScreenPercentageInterface)
3145   Операция — delete ScreenPercentageInterface
3148 Если (TemporalUpscalerInterface)
3151   Операция — delete reinterpret_cast<ISceneViewFamilyExtention*>(TemporalUpscalerInterface)
3154 Если (MegaFiltersInterface)
3157   Операция — delete reinterpret_cast<ISceneViewFamilyExtention*>(MegaFiltersInterface)
3160 Если (PrimarySpatialUpscalerInterface)
3163   Операция — delete reinterpret_cast<ISceneViewFamilyExtention*>(PrimarySpatialUpscalerInterface)
3166 Если (SecondarySpatialUpscalerInterface)
3169   Операция — delete reinterpret_cast<ISceneViewFamilyExtention*>(SecondarySpatialUpscalerInterface)
```

<a id="sym-1349505"></a>

## FSceneViewFamily::FSceneViewFamily

Source/Runtime/Engine/Private/SceneView.cpp, строка 3173 · function

```
FSceneViewFamily::FSceneViewFamily(FSceneViewFamily && InViewFamily)
```

AST · строки 3173–3181

```
3174 Инициализирует — : FSceneViewFamily(static_cast<const FSceneViewFamily&>(InViewFamily))
3176 Вызывает check(ScreenPercentageInterface == nullptr)
3177 Вызывает check(TemporalUpscalerInterface == nullptr)
3178 Вызывает check(MegaFiltersInterface == nullptr)
3179 Вызывает check(PrimarySpatialUpscalerInterface == nullptr)
3180 Вызывает check(SecondarySpatialUpscalerInterface == nullptr)
```

<a id="sym-1349506"></a>

## FSceneViewFamily::FSceneViewFamily

Source/Runtime/Engine/Private/SceneView.cpp, строка 3184 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSceneViewFamily::FSceneViewFamily(const FSceneViewFamily &)
```

Явное объявление · строки 3184–3184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1349507"></a>

## FSceneViewFamily::GetFeatureLevel

Source/Runtime/Engine/Private/SceneView.cpp, строка 3187 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS ERHIFeatureLevel::Type FSceneViewFamily::GetFeatureLevel() const
```

AST · строки 3187–3197

```
3189 Если (Scene)
3191   Возвращает Scene->GetFeatureLevel()
3193 Иначе
3195   Возвращает GMaxRHIFeatureLevel
```

<a id="sym-1349508"></a>

## FSceneViewFamily::SupportsScreenPercentage

Source/Runtime/Engine/Private/SceneView.cpp, строка 3199 · function

```
bool FSceneViewFamily::SupportsScreenPercentage() const
```

AST · строки 3199–3221

```
3201 Если (Views.Num() && Views[0]->PrimaryScreenPercentageMethod == EPrimaryScreenPercentageMethod::RawOutput)
3203   Возвращает true
3206 Если (Scene != nullptr)
3208   Если (GetFeatureLevelShadingPath(Scene->GetFeatureLevel()) == EShadingPath::Mobile)
3210     Объявляет — const EShaderPlatform ShaderPlatform = Scene->GetShaderPlatform();
3211     Объявляет — const UE::StereoRenderUtils::FStereoShaderAspects Aspects(ShaderPlatform);
3214     Возвращает IsMobileHDR() && !IsMobileTonemapSubpassEnabled(ShaderPlatform, Aspects.IsMobileMultiViewEnabled())
3217   Возвращает true
3220 Возвращает false
```

<a id="sym-1349509"></a>

## FSceneViewFamilyContext::FSceneViewFamilyContext

Source/Runtime/Engine/Private/SceneView.cpp, строка 3223 · function

```
FSceneViewFamilyContext::FSceneViewFamilyContext(const ConstructionValues & CVS)
```

AST · строки 3223–3226

```
3224 Инициализирует — : FSceneViewFamily(CVS)
3225 Пустое тело функции.
```

<a id="sym-1349510"></a>

## FSceneViewFamilyContext::~FSceneViewFamilyContext

Source/Runtime/Engine/Private/SceneView.cpp, строка 3228 · function

```
FSceneViewFamilyContext::~FSceneViewFamilyContext()
```

AST · строки 3228–3235

```
3231 Цикл — for(int32 ViewIndex = 0;ViewIndex < Views.Num();ViewIndex++)
3233   Операция — delete Views[ViewIndex]
```

<a id="sym-1349511"></a>

## FSceneViewFamily::ChooseDebugViewShaderMode

Source/Runtime/Engine/Private/SceneView.cpp, строка 3239 · function

```
EDebugViewShaderMode FSceneViewFamily::ChooseDebugViewShaderMode() const
```

AST · строки 3239–3300

```
3241 Если (EngineShowFlags.ShaderComplexity)
3243   Если (EngineShowFlags.QuadOverdraw)
3245     Возвращает DVSM_QuadComplexity
3247   Иначе
3247     Если (EngineShowFlags.ShaderComplexityWithQuadOverdraw)
3249       Возвращает DVSM_ShaderComplexityContainedQuadOverhead
3251     Иначе
3253       Возвращает DVSM_ShaderComplexity
3256 Иначе
3256   Если (EngineShowFlags.PrimitiveDistanceAccuracy)
3258     Возвращает DVSM_PrimitiveDistanceAccuracy
3260   Иначе
3260     Если (EngineShowFlags.MeshUVDensityAccuracy)
3262       Возвращает DVSM_MeshUVDensityAccuracy
3264     Иначе
3264       Если (EngineShowFlags.OutputMaterialTextureScales)
3266         Возвращает DVSM_OutputMaterialTextureScales
3268       Иначе
3268         Если (EngineShowFlags.MaterialTextureScaleAccuracy)
3270           Возвращает DVSM_MaterialTextureScaleAccuracy
3272         Иначе
3272           Если (EngineShowFlags.RequiredTextureResolution)
3274             Возвращает DVSM_RequiredTextureResolution
3276           Иначе
3276             Если (EngineShowFlags.LODColoration || EngineShowFlags.HLODColoration)
3278               Возвращает DVSM_LODColoration
3280             Иначе
3280               Если (EngineShowFlags.VisualizeGPUSkinCache)
3282                 Возвращает DVSM_VisualizeGPUSkinCache
3284               Иначе
3284                 Если (EngineShowFlags.VisualizeLWCComplexity)
3286                   Возвращает DVSM_LWCComplexity
3288                 Иначе
3288                   Если (EngineShowFlags.VisualizeShadowCasters)
3290                     Возвращает DVSM_ShadowCasters
3292                   Иначе
3292                     Если (EngineShowFlags.StreamingTextureDeficit || EngineShowFlags.StreamingTextureResidency || EngineShowFlags.StreamingMeshLODDeficit || EngineShowFlags.StreamingMeshLODResidency)
3297                       Возвращает DVSM_StreamingDeficit
3299 Возвращает DVSM_None
```

<a id="sym-1349512"></a>

## FSceneViewFamily::GetDebugViewShaderMode

Source/Runtime/Engine/Private/SceneView.cpp, строка 3302 · function

```
EDebugViewShaderMode FSceneViewFamily::GetDebugViewShaderMode() const
```

AST с фрагментами · строки 3302–3317

```
3304 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (DebugViewShaderMode == DVSM_MAX)
3307 Записывает в DebugViewShaderMode значение ChooseDebugViewShaderMode()
3309 Если (!AllowDebugViewShaderMode(DebugViewShaderMode, GetShaderPlatform(), GetFeatureLevel()))
3311   Записывает в DebugViewShaderMode значение DVSM_None
3315 Возвращает DebugViewShaderMode
3316 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1349513"></a>

## FSceneViewStateInterface::SystemMemoryMirrorAllocate

Source/Runtime/Engine/Private/SceneView.cpp, строка 3321 · function

```
TPimplPtr<FSceneViewStateSystemMemoryMirror> FSceneViewStateInterface::SystemMemoryMirrorAllocate()
```

AST · строки 3321–3324

```
3323 Возвращает MakePimpl<FSceneViewStateSystemMemoryMirror>()
```

<a id="sym-1349514"></a>

## FSceneViewExtensionBase::FSceneViewExtensionBase

Source/Runtime/Engine/Private/SceneViewExtension.cpp, строка 11 · function

```
FSceneViewExtensionBase::FSceneViewExtensionBase(const FAutoRegister &)
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1349515"></a>

## FSceneViewExtensionBase::~FSceneViewExtensionBase

Source/Runtime/Engine/Private/SceneViewExtension.cpp, строка 15 · function

```
FSceneViewExtensionBase::~FSceneViewExtensionBase()
```

AST · строки 15–19

```
16 Пустое тело функции.
```

<a id="sym-1349516"></a>

## FSceneViewExtensionBase::IsActiveThisFrame

Source/Runtime/Engine/Private/SceneViewExtension.cpp, строка 21 · function

```
bool FSceneViewExtensionBase::IsActiveThisFrame(const FSceneViewExtensionContext & Context) const
```

AST · строки 21–37

```
24 Перебор — for (const FSceneViewExtensionIsActiveFunctor& IsActiveFunction : IsActiveThisFrameFunctions)
26   Объявляет — TOptional<bool> IsActive = IsActiveFunction(this, Context);
29   Если (IsActive.IsSet())
31     Возвращает IsActive.GetValue()
36 Возвращает IsActiveThisFrame_Internal(Context)
```

<a id="sym-1349517"></a>

## FWorldSceneViewExtension::FWorldSceneViewExtension

Source/Runtime/Engine/Private/SceneViewExtension.cpp, строка 43 · function

```
FWorldSceneViewExtension::FWorldSceneViewExtension(const FAutoRegister & AutoReg,UWorld * InWorld)
```

AST · строки 43–48

```
44 Инициализирует — : FSceneViewExtensionBase(AutoReg) , World(InWorld)
47 Вызывает check(InWorld != nullptr)
```

<a id="sym-1349518"></a>

## FWorldSceneViewExtension::IsActiveThisFrame_Internal

Source/Runtime/Engine/Private/SceneViewExtension.cpp, строка 50 · function

```
bool FWorldSceneViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

AST · строки 50–53

```
52 Возвращает World == Context.GetWorld()
```

<a id="sym-1349519"></a>

## FHMDSceneViewExtension::IsActiveThisFrame_Internal

Source/Runtime/Engine/Private/SceneViewExtension.cpp, строка 59 · function

```
bool FHMDSceneViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

AST · строки 59–62

```
61 Возвращает Context.IsHMDSupported() && Context.IsStereoSupported()
```

<a id="sym-1349520"></a>

## FSceneViewExtensions::RegisterExtension

Source/Runtime/Engine/Private/SceneViewExtension.cpp, строка 68 · function

```
void FSceneViewExtensions::RegisterExtension(const FSceneViewExtensionRef & RegisterMe)
```

AST · строки 68–88

```
70 Если (ensure(GEngine))
72   Объявляет — auto& KnownExtensions = GEngine->ViewExtensions->KnownExtensions;
74   Цикл — for (int32 i = 0; i < KnownExtensions.Num(); )
76     Если (KnownExtensions[i].IsValid())
78       Операция — i++
80     Иначе
82       Вызывает KnownExtensions.RemoveAtSwap(i)
86   Вызывает KnownExtensions.AddUnique(RegisterMe)
```

<a id="sym-1349521"></a>

## FSceneViewExtensions::ForEachActiveViewExtension

Source/Runtime/Engine/Private/SceneViewExtension.cpp, строка 90 · function

```
void FSceneViewExtensions::ForEachActiveViewExtension(const TArray<TWeakPtr<ISceneViewExtension,ESPMode::ThreadSafe>> & InExtensions,const FSceneViewExtensionContext & InContext,const TFunctionRef<void (const FSceneViewExtensionRef &)> & Func)
```

AST · строки 90–103

```
95 Перебор — for (const TWeakPtr<ISceneViewExtension, ESPMode::ThreadSafe>& ViewExtPtr : InExtensions)
97   Объявляет — TSharedPtr<ISceneViewExtension, ESPMode::ThreadSafe> ViewExt = ViewExtPtr.Pin();
98   Если (ViewExt.IsValid() && ViewExt->IsActiveThisFrame(InContext))
100     Вызывает Func(ViewExt.ToSharedRef())
```

<a id="sym-1349522"></a>

## FSceneViewExtensions::GatherActiveExtensions

Source/Runtime/Engine/Private/SceneViewExtension.cpp, строка 106 · function

```
const TArray<FSceneViewExtensionRef> FSceneViewExtensions::GatherActiveExtensions(const FSceneViewExtensionContext & InContext) const
```

AST · строки 106–119

```
108 Объявляет — TArray<FSceneViewExtensionRef> ActiveExtensions;
109 Вызывает ActiveExtensions.Reserve(KnownExtensions.Num())
111 Вызывает ForEachActiveViewExtension(KnownExtensions, InContext, [&ActiveExtensions](const FSceneViewExtensionRef& ActiveExtension) { ActiveExtensions.Add(ActiveExtension); })
116 Вызывает Algo::SortBy(ActiveExtensions, &ISceneViewExtension::GetPriority, TGreater<>())
118 Возвращает ActiveExtensions
```

<a id="sym-1349523"></a>

## FSceneViewExtensions::GatherActiveExtensions::__anon724c343e0102

Source/Runtime/Engine/Private/SceneViewExtension.cpp, строка 112 · function

```
FSceneViewExtensions::GatherActiveExtensions::__anon724c343e0102(const FSceneViewExtensionRef& ActiveExtension)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [&ActiveExtensions]
113 Вызывает ActiveExtensions.Add(ActiveExtension)
```

<a id="sym-1349524"></a>

## FScopedSuspendRerunConstructionScripts::FScopedSuspendRerunConstructionScripts

Source/Runtime/Engine/Private/ScopedSuspendRerunConstructionScripts.cpp, строка 10 · function

```
FScopedSuspendRerunConstructionScripts::FScopedSuspendRerunConstructionScripts()
```

AST · строки 10–13

```
12 Операция — ++SuspensionCount
```

<a id="sym-1349525"></a>

## FScopedSuspendRerunConstructionScripts::~FScopedSuspendRerunConstructionScripts

Source/Runtime/Engine/Private/ScopedSuspendRerunConstructionScripts.cpp, строка 15 · function

```
FScopedSuspendRerunConstructionScripts::~FScopedSuspendRerunConstructionScripts()
```

AST · строки 15–34

```
17 Операция — --SuspensionCount
19 Если (SuspensionCount == 0 && PendingActors.Num() > 0)
23   Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsToRerun = PendingActors.Array();
24   Вызывает PendingActors.Empty()
26   Перебор — for (TWeakObjectPtr<AActor> WeakActor : ActorsToRerun)
28     Если (AActor* Actor = WeakActor.Get())
30       Вызывает Actor->RerunConstructionScripts()
```

<a id="sym-1349526"></a>

## FScopedSuspendRerunConstructionScripts::DeferRerun

Source/Runtime/Engine/Private/ScopedSuspendRerunConstructionScripts.cpp, строка 36 · function

```
void FScopedSuspendRerunConstructionScripts::DeferRerun(AActor * Actor)
```

AST · строки 36–42

```
38 Если (Actor)
40   Вызывает PendingActors.Add(Actor)
```

<a id="sym-1349527"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogScriptPlatformInterface,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1349528"></a>

## UPlatformInterfaceBase::UPlatformInterfaceBase

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 27 · function

```
UPlatformInterfaceBase::UPlatformInterfaceBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–30

```
28 Инициализирует — : Super(ObjectInitializer)
29 Пустое тело функции.
```

<a id="sym-1349529"></a>

## UPlatformInterfaceBase::HasDelegates

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 33 · function

```
bool UPlatformInterfaceBase::HasDelegates(int32 DelegateType)
```

AST · строки 33–46

```
36 Если (AllDelegates.Num() > DelegateType)
39   Если (AllDelegates[DelegateType].Delegates.Num() > 0)
41     Возвращает true
45 Возвращает false
```

<a id="sym-1349530"></a>

## UPlatformInterfaceBase::CallDelegates

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 49 · function

```
void UPlatformInterfaceBase::CallDelegates(int32 DelegateType,FPlatformInterfaceDelegateResult & Result)
```

AST · строки 49–66

```
52 Если (AllDelegates.Num() <= DelegateType)
54   Завершает вызов без значения
58 Объявляет — FDelegateArray& DelegateArray = AllDelegates[DelegateType];
61 Объявляет — TArray<FPlatformInterfaceDelegate> ArrayCopy = DelegateArray.Delegates;
62 Цикл — for (int32 DelegateIndex = 0; DelegateIndex < ArrayCopy.Num(); DelegateIndex++)
64   Вызывает ArrayCopy[ DelegateIndex ].ExecuteIfBound( Result )
```

<a id="sym-1349531"></a>

## UPlatformInterfaceBase::StaticExec

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 69 · function

```
bool UPlatformInterfaceBase::StaticExec(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 69–92

```
73 Если (FParse::Command( &Cmd, TEXT("Ad")))
75   Объявляет — UInGameAdManager* AdManager = UPlatformInterfaceBase::GetInGameAdManagerSingleton();
76   Если (FParse::Command(&Cmd, TEXT("Show")))
78     Вызывает AdManager->ShowBanner(!!FCString::Atoi(Cmd))
80   Иначе
80     Если (FParse::Command(&Cmd, TEXT("Hide")))
82       Вызывает AdManager->HideBanner()
84     Иначе
84       Если (FParse::Command(&Cmd, TEXT("Close")))
86         Вызывает AdManager->ForceCloseAd()
88   Возвращает true
91 Возвращает false
```

<a id="sym-1349532"></a>

## UPlatformInterfaceBase::AddDelegate

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 95 · function

```
void UPlatformInterfaceBase::AddDelegate(int32 DelegateType,FPlatformInterfaceDelegate InDelegate)
```

AST · строки 95–109

```
97 Если (AllDelegates.Num() < DelegateType + 1)
99   Цикл — for (int32 i = 0; i < DelegateType + 1 - AllDelegates.Num(); ++i)
101     Вызывает AllDelegates.Add(FDelegateArray())
105 Если (AllDelegates[DelegateType].Delegates.Find(InDelegate) == INDEX_NONE)
107   Вызывает AllDelegates[DelegateType].Delegates.Add(InDelegate)
```

<a id="sym-1349533"></a>

## UPlatformInterfaceBase::ClearDelegate

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 112 · function

```
void UPlatformInterfaceBase::ClearDelegate(int32 DelegateType,FPlatformInterfaceDelegate InDelegate)
```

AST · строки 112–125

```
114 Объявляет — int32 RemoveIndex;
116 Если (DelegateType < AllDelegates.Num())
119   Записывает в RemoveIndex значение AllDelegates[DelegateType].Delegates.Find(InDelegate)
120   Если (RemoveIndex != INDEX_NONE)
122     Вызывает AllDelegates[DelegateType].Delegates.RemoveAt(RemoveIndex,1)
```

<a id="sym-1349534"></a>

## IMPLEMENT_PLATFORM_INTERFACE_SINGLETON

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 171 · function

```
IMPLEMENT_PLATFORM_INTERFACE_SINGLETON(UCloudStorageBase,CloudStorageInterface)
```

Границы Ctags · строки 171–185

```
184 Пустое тело функции.
```

<a id="sym-1349535"></a>

## UCloudStorageBase::Init

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 188 · function

```
void UCloudStorageBase::Init()
```

AST · строки 188–191

```
189 Пустое тело функции.
```

<a id="sym-1349536"></a>

## UCloudStorageBase::ReadKeyValue

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 193 · function

```
bool UCloudStorageBase::ReadKeyValue(const FString & KeyName,EPlatformInterfaceDataType Type,class UObject * SerializedObj)
```

AST · строки 193–229

```
196 Объявляет — FPlatformInterfaceDelegateResult Result;
197 Вызывает FMemory::Memzero(&Result, sizeof(Result))
199 Записывает в Result.bSuccessful значение true
200 Записывает в Result.Data.Type значение Type
202 Вызывает GConfig->EnableFileOperations()
203 Объявляет — static FString CloudStorageIni(FPaths::CloudDir() + TEXT("CloudStorage.ini"));
204 Выбор ветви — switch (Type)
206   Ветка PIDT_Int
207     Вызывает GConfig->GetInt(TEXT("CloudStorageEmulation"), *KeyName, Result.Data.IntValue, *CloudStorageIni)
208     Выходит из ближайшего цикла или switch — break;
209   Ветка PIDT_Float
210     Вызывает GConfig->GetFloat(TEXT("CloudStorageEmulation"), *KeyName, Result.Data.FloatValue, *CloudStorageIni)
211     Выходит из ближайшего цикла или switch — break;
212   Ветка PIDT_String
213     Вызывает GConfig->GetString(TEXT("CloudStorageEmulation"), *KeyName, Result.Data.StringValue, *CloudStorageIni)
214     Выходит из ближайшего цикла или switch — break;
215   Ветка PIDT_Object
217     Вызывает UE_LOGF(LogScriptPlatformInterface, Log, "CONVERT SOME uint8 ARRAY TO UOBJECT HERE?")
219     Выходит из ближайшего цикла или switch — break;
220   Ветка PIDT_Custom
221     Выходит из ближайшего цикла или switch — break;
223 Вызывает GConfig->DisableFileOperations()
226 Вызывает CallDelegates(CSD_KeyValueReadComplete, Result)
228 Возвращает true
```

<a id="sym-1349537"></a>

## UCloudStorageBase::WriteKeyValue

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 231 · function

```
bool UCloudStorageBase::WriteKeyValue(const FString & KeyName,const FPlatformInterfaceData & Value)
```

AST · строки 231–265

```
233 Объявляет — static FString CloudStorageIni(FPaths::CloudDir() + TEXT("CloudStorage.ini"));
235 Вызывает GConfig->EnableFileOperations()
236 Выбор ветви — switch (Value.Type)
238   Ветка PIDT_Int
239     Вызывает GConfig->SetInt(TEXT("CloudStorageEmulation"), *KeyName, Value.IntValue, *CloudStorageIni)
240     Выходит из ближайшего цикла или switch — break;
241   Ветка PIDT_Float
242     Вызывает GConfig->SetFloat(TEXT("CloudStorageEmulation"), *KeyName, Value.FloatValue, *CloudStorageIni)
243     Выходит из ближайшего цикла или switch — break;
244   Ветка PIDT_String
245     Вызывает GConfig->SetString(TEXT("CloudStorageEmulation"), *KeyName, *Value.StringValue, *CloudStorageIni)
246     Выходит из ближайшего цикла или switch — break;
247   Ветка PIDT_Object
249     Вызывает UE_LOGF(LogScriptPlatformInterface, Log, "CONVERT SOME uint8 ARRAY TO UOBJECT HERE")
251     Выходит из ближайшего цикла или switch — break;
252 Операция — ;
254 Вызывает GConfig->Flush(false, *CloudStorageIni)
255 Вызывает GConfig->DisableFileOperations()
257 Объявляет — FPlatformInterfaceDelegateResult Result;
258 Записывает в Result.bSuccessful значение true
259 Записывает в Result.Data значение Value
262 Вызывает CallDelegates(CSD_KeyValueWriteComplete, Result)
264 Возвращает true
```

<a id="sym-1349538"></a>

## UCloudStorageBase::QueryForCloudDocuments

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 268 · function

```
bool UCloudStorageBase::QueryForCloudDocuments()
```

AST · строки 268–281

```
271 Вызывает IFileManager::Get().FindFilesRecursive(LocalCloudFiles, *FPaths::CloudDir(), TEXT("*.*"), true, false)
273 Если (!bSuppressDelegateCalls)
276   Объявляет — FPlatformInterfaceDelegateResult Result;
277   Записывает в Result.bSuccessful значение true
278   Вызывает CallDelegates(CSD_DocumentQueryComplete, Result)
280 Возвращает true
```

<a id="sym-1349539"></a>

## UCloudStorageBase::GetNumCloudDocuments

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 284 · function

```
int32 UCloudStorageBase::GetNumCloudDocuments(bool bIsForConflict)
```

AST · строки 284–291

```
286 Если (bIsForConflict)
288   Возвращает 0
290 Возвращает LocalCloudFiles.Num()
```

<a id="sym-1349540"></a>

## UCloudStorageBase::GetCloudDocumentName

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 294 · function

```
FString UCloudStorageBase::GetCloudDocumentName(int32 Index)
```

AST · строки 294–304

```
297 Если (Index >= LocalCloudFiles.Num())
299   Возвращает FString()
303 Возвращает FPaths::GetCleanFilename(LocalCloudFiles[Index])
```

<a id="sym-1349541"></a>

## UCloudStorageBase::CreateCloudDocument

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 307 · function

```
int32 UCloudStorageBase::CreateCloudDocument(const FString & Filename)
```

AST · строки 307–311

```
309 Объявляет — FString FinalFilename = FPaths::CloudDir() + Filename;
310 Возвращает LocalCloudFiles.Add(FinalFilename)
```

<a id="sym-1349542"></a>

## UCloudStorageBase::ReadCloudDocument

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 314 · function

```
bool UCloudStorageBase::ReadCloudDocument(int32 Index,bool bIsForConflict)
```

AST · строки 314–338

```
317 Если (bIsForConflict || Index >= LocalCloudFiles.Num())
319   Возвращает false
323 Если (IFileManager::Get().FileSize(*LocalCloudFiles[Index]) != -1)
325   Если (!bSuppressDelegateCalls)
327     Объявляет — FPlatformInterfaceDelegateResult Result;
328     Записывает в Result.bSuccessful значение true
330     Записывает в Result.Data.Type значение PIDT_Int
331     Записывает в Result.Data.IntValue значение Index
332     Вызывает CallDelegates(CSD_DocumentReadComplete, Result)
335   Возвращает true
337 Возвращает false
```

<a id="sym-1349543"></a>

## UCloudStorageBase::ParseDocumentAsString

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 341 · function

```
FString UCloudStorageBase::ParseDocumentAsString(int32 Index,bool bIsForConflict)
```

AST · строки 341–352

```
344 Если (bIsForConflict || Index >= LocalCloudFiles.Num())
346   Возвращает FString()
349 Объявляет — FString Result;
350 Вызывает FFileHelper::LoadFileToString(Result, *LocalCloudFiles[Index])
351 Возвращает Result
```

<a id="sym-1349544"></a>

## UCloudStorageBase::ParseDocumentAsBytes

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 355 · function

```
void UCloudStorageBase::ParseDocumentAsBytes(int32 Index,TArray<uint8> & ByteData,bool bIsForConflict)
```

AST · строки 355–367

```
358 Вызывает ByteData.Empty()
361 Если (bIsForConflict || Index >= LocalCloudFiles.Num())
363   Завершает вызов без значения
366 Вызывает FFileHelper::LoadFileToArray(ByteData, *LocalCloudFiles[Index])
```

<a id="sym-1349545"></a>

## UCloudStorageBase::ParseDocumentAsObject

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 370 · function

```
UObject * UCloudStorageBase::ParseDocumentAsObject(int32 Index,TSubclassOf<class UObject> ObjectClass,int32 ExpectedVersion,bool bIsForConflict)
```

AST · строки 370–408

```
372 Объявляет — TArray<uint8> ObjectBytes;
374 Вызывает ParseDocumentAsBytes(Index, ObjectBytes, bIsForConflict)
377 Если (ObjectBytes.Num() == 0)
379   Возвращает NULL
382 Объявляет — FMemoryReader MemoryReader(ObjectBytes, true);
385 Объявляет — int32 SavedVersion;
386 Операция — MemoryReader << SavedVersion
389 Если (SavedVersion != ExpectedVersion)
392   Вызывает UE_LOGF(LogScriptPlatformInterface, Log, "Load failed: Cloud document was saved with an incompatibly version (%d, expected %d).", SavedVersion, ExpectedVersion)
393   Возвращает NULL
397 Объявляет — FObjectAndNameAsStringProxyArchive Ar(MemoryReader, false);
401 Объявляет — UObject* Obj = NewObject<UObject>(GetTransientPackage(), ObjectClass);
404 Вызывает Obj->Serialize(Ar)
407 Возвращает Obj
```

<a id="sym-1349546"></a>

## UCloudStorageBase::WriteCloudDocument

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 413 · function

```
bool UCloudStorageBase::WriteCloudDocument(int32 Index)
```

AST · строки 413–432

```
416 Если (Index >= LocalCloudFiles.Num())
418   Возвращает false
421 Если (!bSuppressDelegateCalls)
424   Объявляет — FPlatformInterfaceDelegateResult Result;
425   Записывает в Result.bSuccessful значение true
427   Записывает в Result.Data.Type значение PIDT_Int
428   Записывает в Result.Data.IntValue значение Index
429   Вызывает CallDelegates(CSD_DocumentWriteComplete, Result)
431 Возвращает true
```

<a id="sym-1349547"></a>

## UCloudStorageBase::SaveDocumentWithString

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 435 · function

```
bool UCloudStorageBase::SaveDocumentWithString(int32 Index,const FString & StringData)
```

AST · строки 435–444

```
438 Если (Index >= LocalCloudFiles.Num())
440   Возвращает false
443 Возвращает FFileHelper::SaveStringToFile(StringData, *LocalCloudFiles[Index])
```

<a id="sym-1349548"></a>

## UCloudStorageBase::SaveDocumentWithBytes

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 448 · function

```
bool UCloudStorageBase::SaveDocumentWithBytes(int32 Index,const TArray<uint8> & ByteData)
```

AST · строки 448–457

```
451 Если (Index >= LocalCloudFiles.Num())
453   Возвращает false
456 Возвращает FFileHelper::SaveArrayToFile(ByteData, *LocalCloudFiles[Index])
```

<a id="sym-1349549"></a>

## UCloudStorageBase::SaveDocumentWithObject

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 460 · function

```
bool UCloudStorageBase::SaveDocumentWithObject(int32 Index,UObject * ObjectData,int32 SaveVersion)
```

AST · строки 460–484

```
463 Если (GetCloudDocumentName(Index) == TEXT(""))
465   Возвращает false
468 Объявляет — TArray<uint8> ObjectBytes;
469 Объявляет — FMemoryWriter MemoryWriter(ObjectBytes);
472 Операция — MemoryWriter << SaveVersion
475 Объявляет — FObjectAndNameAsStringProxyArchive Ar(MemoryWriter, false);
478 Вызывает ObjectData->Serialize(Ar)
481 Вызывает SaveDocumentWithBytes(Index, ObjectBytes)
483 Возвращает true
```

<a id="sym-1349550"></a>

## UCloudStorageBase::ResolveConflictWithNewestDocument

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 487 · function

```
bool UCloudStorageBase::ResolveConflictWithNewestDocument()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 487–490

```
489 Возвращает false
```

<a id="sym-1349551"></a>

## UCloudStorageBase::ResolveConflictWithVersionIndex

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 493 · function

```
bool UCloudStorageBase::ResolveConflictWithVersionIndex(int32)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 493–496

```
495 Возвращает false
```

<a id="sym-1349552"></a>

## UMicroTransactionBase::UMicroTransactionBase

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 507 · function

```
UMicroTransactionBase::UMicroTransactionBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 507–510

```
508 Инициализирует — : Super(ObjectInitializer)
509 Пустое тело функции.
```

<a id="sym-1349553"></a>

## UMicroTransactionBase::Init

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 512 · function

```
void UMicroTransactionBase::Init()
```

AST · строки 512–515

```
513 Пустое тело функции.
```

<a id="sym-1349554"></a>

## UMicroTransactionBase::QueryForAvailablePurchases

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 517 · function

```
bool UMicroTransactionBase::QueryForAvailablePurchases()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 517–520

```
519 Возвращает false
```

<a id="sym-1349555"></a>

## UMicroTransactionBase::IsAllowedToMakePurchases

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 523 · function

```
bool UMicroTransactionBase::IsAllowedToMakePurchases()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 523–526

```
525 Возвращает false
```

<a id="sym-1349556"></a>

## UMicroTransactionBase::BeginPurchase

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 529 · function

```
bool UMicroTransactionBase::BeginPurchase(int Index)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 529–532

```
531 Возвращает false
```

<a id="sym-1349557"></a>

## UTwitterIntegrationBase::UTwitterIntegrationBase

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 539 · function

```
UTwitterIntegrationBase::UTwitterIntegrationBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 539–542

```
540 Инициализирует — : Super(ObjectInitializer)
541 Пустое тело функции.
```

<a id="sym-1349558"></a>

## UTwitterIntegrationBase::Init

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 545 · function

```
void UTwitterIntegrationBase::Init()
```

AST · строки 545–547

```
546 Пустое тело функции.
```

<a id="sym-1349559"></a>

## UTwitterIntegrationBase::AuthorizeAccounts

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 550 · function

```
bool UTwitterIntegrationBase::AuthorizeAccounts()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 550–553

```
552 Возвращает false
```

<a id="sym-1349560"></a>

## UTwitterIntegrationBase::GetNumAccounts

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 556 · function

```
int32 UTwitterIntegrationBase::GetNumAccounts()
```

AST · строки 556–559

```
558 Возвращает 0
```

<a id="sym-1349561"></a>

## UTwitterIntegrationBase::GetAccountName

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 562 · function

```
FString UTwitterIntegrationBase::GetAccountName(int AccountIndex)
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает TEXT("")
```

<a id="sym-1349562"></a>

## UTwitterIntegrationBase::CanShowTweetUI

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 568 · function

```
bool UTwitterIntegrationBase::CanShowTweetUI()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 568–571

```
570 Возвращает false
```

<a id="sym-1349563"></a>

## UTwitterIntegrationBase::ShowTweetUI

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 574 · function

```
bool UTwitterIntegrationBase::ShowTweetUI(const FString & InitialMessage,const FString & URL,const FString & Picture)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 574–577

```
576 Возвращает false
```

<a id="sym-1349564"></a>

## UTwitterIntegrationBase::TwitterRequest

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 580 · function

```
bool UTwitterIntegrationBase::TwitterRequest(const FString & URL,const TArray<FString> & ParamKeysAndValues,ETwitterRequestMethod RequestMethod,int32 AccountIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 580–583

```
582 Возвращает false
```

<a id="sym-1349565"></a>

## UPlatformInterfaceWebResponse::UPlatformInterfaceWebResponse

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 589 · function

```
UPlatformInterfaceWebResponse::UPlatformInterfaceWebResponse(const FObjectInitializer & ObjectInitializer)
```

AST · строки 589–592

```
590 Инициализирует — : Super(ObjectInitializer)
591 Пустое тело функции.
```

<a id="sym-1349566"></a>

## UPlatformInterfaceWebResponse::GetNumHeaders

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 595 · function

```
int32 UPlatformInterfaceWebResponse::GetNumHeaders()
```

Возвращает результат Headers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–598

```
597 Возвращает Headers.Num()
```

<a id="sym-1349567"></a>

## UPlatformInterfaceWebResponse::GetHeader

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 601 · function

```
void UPlatformInterfaceWebResponse::GetHeader(int32 HeaderIndex,FString & Header,FString & Value)
```

AST · строки 601–614

```
604 Объявляет — int32 Index = 0;
605 Цикл — for (TMap<FString,FString>::TIterator It(Headers); It && Index < Headers.Num(); ++It, ++Index)
608   Если (Index == HeaderIndex)
610     Записывает в Header значение It.Key()
611     Записывает в Value значение It.Value()
```

<a id="sym-1349568"></a>

## UPlatformInterfaceWebResponse::GetHeaderValue

Source/Runtime/Engine/Private/ScriptPlatformInterface.cpp, строка 617 · function

```
FString UPlatformInterfaceWebResponse::GetHeaderValue(const FString & HeaderName)
```

AST · строки 617–627

```
620 Объявляет — FString* Val = Headers.Find(HeaderName);
621 Если (Val)
624   Возвращает *Val
626 Возвращает TEXT("")
```

<a id="sym-1349569"></a>

## UScriptViewportClient::UScriptViewportClient

Source/Runtime/Engine/Private/ScriptViewportClient.cpp, строка 7 · function

```
UScriptViewportClient::UScriptViewportClient(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1349570"></a>

## UScriptViewportClient::GetWorld

Source/Runtime/Engine/Private/ScriptViewportClient.cpp, строка 12 · function

```
UWorld * UScriptViewportClient::GetWorld() const
```

Возвращает результат Super::GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает Super::GetWorld()
```

<a id="sym-1349571"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 15 · prototype

```
IMPLEMENT_TYPE_LAYOUT(UE::Shader::FPreshaderData)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1349572"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 16 · prototype

```
IMPLEMENT_TYPE_LAYOUT(UE::Shader::FPreshaderStructType)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1349573"></a>

## UE::Shader::FPreshaderDebugStack::Push

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 82 · function

```
void UE::Shader::FPreshaderDebugStack::Push(FString Text,EPreshaderDebugStackType DebugStackType)
```

AST · строки 82–85

```
84 Вызывает Elements.Push({ MoveTemp(Text), DebugStackType })
```

<a id="sym-1349574"></a>

## UE::Shader::FPreshaderDebugStack::Reset

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 87 · function

```
void UE::Shader::FPreshaderDebugStack::Reset()
```

Передаёт управление Elements.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–91

```
89 Вызывает Elements.Reset()
```

<a id="sym-1349575"></a>

## UE::Shader::FPreshaderType::FPreshaderType

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 94 · function

```
UE::Shader::FPreshaderType::FPreshaderType(EValueType InType)
```

AST · строки 94–96

```
94 Инициализирует — : ValueType(InType)
95 Пустое тело функции.
```

<a id="sym-1349576"></a>

## UE::Shader::FPreshaderType::GetComponentType

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 98 · function

```
EValueComponentType UE::Shader::FPreshaderType::GetComponentType(int32 Index) const
```

AST · строки 98–102

```
100 Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(ValueType);
101 Возвращает (Index >= 0 && Index < TypeDesc.NumComponents) ? TypeDesc.ComponentType : EValueComponentType::Void
```

<a id="sym-1349577"></a>

## UE::Shader::FPreshaderStack::PushValue

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 104 · function

```
void UE::Shader::FPreshaderStack::PushValue(const FValue & InValue)
```

AST · строки 104–109

```
106 Вызывает check(InValue.Component.Num() == InValue.Type.GetNumComponents())
107 Вызывает Values.Emplace(InValue.Type)
108 Вызывает Components.Append(InValue.Component)
```

<a id="sym-1349578"></a>

## UE::Shader::FPreshaderStack::PushValue

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 111 · function

```
void UE::Shader::FPreshaderStack::PushValue(const FPreshaderValue & InValue)
```

AST · строки 111–116

```
113 Вызывает check(InValue.Component.Num() == InValue.Type.GetNumComponents())
114 Вызывает Values.Add(InValue.Type)
115 Вызывает Components.Append(InValue.Component.GetData(), InValue.Component.Num())
```

<a id="sym-1349579"></a>

## UE::Shader::FPreshaderStack::PushValue

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 118 · function

```
void UE::Shader::FPreshaderStack::PushValue(const FPreshaderType & InType,TArrayView<const FValueComponent> InComponents)
```

AST · строки 118–123

```
120 Вызывает check(InComponents.Num() == InType.GetNumComponents())
121 Вызывает Values.Add(InType)
122 Вызывает Components.Append(InComponents.GetData(), InComponents.Num())
```

<a id="sym-1349580"></a>

## UE::Shader::FPreshaderStack::PushEmptyValue

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 125 · function

```
TArrayView<FValueComponent> UE::Shader::FPreshaderStack::PushEmptyValue(const FPreshaderType & InType)
```

AST · строки 125–131

```
127 Вызывает Values.Add(InType)
128 Объявляет — const int32 NumComponents = InType.GetNumComponents();
129 Объявляет — const int32 ComponentIndex = Components.AddZeroed(NumComponents);
130 Возвращает MakeArrayView(Components.GetData() + ComponentIndex, NumComponents)
```

<a id="sym-1349581"></a>

## UE::Shader::FPreshaderStack::PushEmptyValue

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 133 · function

```
FValueComponent * UE::Shader::FPreshaderStack::PushEmptyValue(EValueType InType,int32 NumComponents)
```

AST · строки 133–139

```
135 Вызывает Values.Add(InType)
136 Вызывает checkSlow(NumComponents == Values.Last().GetNumComponents())
137 Объявляет — const int32 ComponentIndex = Components.AddZeroed(NumComponents);
138 Возвращает Components.GetData() + ComponentIndex
```

<a id="sym-1349582"></a>

## UE::Shader::FPreshaderStack::PopValue

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 141 · function

```
FPreshaderValue UE::Shader::FPreshaderStack::PopValue()
```

AST · строки 141–153

```
143 Объявляет — FPreshaderValue Value;
144 Записывает в Value.Type значение Values.Pop(EAllowShrinking::No)
146 Объявляет — const int32 NumComponents = Value.Type.GetNumComponents();
147 Объявляет — const int32 ComponentIndex = Components.Num() - NumComponents;
149 Записывает в Value.Component значение MakeArrayView(Components.GetData() + ComponentIndex, NumComponents)
150 Вызывает Components.RemoveAt(ComponentIndex, NumComponents, EAllowShrinking::No)
152 Возвращает Value
```

<a id="sym-1349583"></a>

## UE::Shader::FPreshaderStack::PopResult

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 155 · function

```
void UE::Shader::FPreshaderStack::PopResult(FPreshaderValue & OutValue)
```

AST · строки 155–169

```
157 Если (Values.Num() > 0)
159   Вызывает check(Values.Num() == 1)
160   Вызывает check(Values[0].GetNumComponents() == Components.Num())
162   Записывает в OutValue.Type значение Values[0]
163   Записывает в OutValue.Component значение Components
166   Вызывает Values.Reset()
167   Вызывает Components.Reset()
```

<a id="sym-1349584"></a>

## UE::Shader::FPreshaderStack::PeekValue

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 171 · function

```
FPreshaderValue UE::Shader::FPreshaderStack::PeekValue(int32 Offset)
```

AST · строки 171–187

```
173 Объявляет — FPreshaderValue Value;
174 Записывает в Value.Type значение Values.Last(Offset)
176 Объявляет — int32 OffsetComponents = 0;
177 Цикл — for (int32 OffsetIndex = 0; OffsetIndex < Offset; OffsetIndex++)
179   Обновляет OffsetComponents операцией += с Values.Last(OffsetIndex).GetNumComponents()
182 Объявляет — const int32 NumComponents = Value.Type.GetNumComponents();
183 Объявляет — const int32 ComponentIndex = Components.Num() - NumComponents - OffsetComponents;
184 Вызывает check(ComponentIndex >= 0)
185 Записывает в Value.Component значение MakeArrayView(Components.GetData() + ComponentIndex, NumComponents)
186 Возвращает Value
```

<a id="sym-1349585"></a>

## UE::Shader::FPreshaderValue::AsShaderValue

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 189 · function

```
FValue UE::Shader::FPreshaderValue::AsShaderValue(const FStructTypeRegistry * TypeRegistry) const
```

AST · строки 189–195

```
191 Объявляет — FValue Result;
192 Записывает в Result.Type значение Type.ValueType
193 Вызывает Result.Component.Append(Component.GetData(), Component.Num())
194 Возвращает Result
```

<a id="sym-1349586"></a>

## UE::Shader::FPreshaderData::WriteData

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 197 · function

```
void UE::Shader::FPreshaderData::WriteData(const void * Value,uint32 Size)
```

AST · строки 197–200

```
199 Вызывает Data.Append((uint8*)Value, Size)
```

<a id="sym-1349587"></a>

## UE::Shader::FPreshaderData::WriteName

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 202 · function

```
void UE::Shader::FPreshaderData::WriteName(const FScriptName & Name)
```

AST · строки 202–212

```
204 Объявляет — int32 Index = Names.Find(Name);
205 Если (Index == INDEX_NONE)
207   Записывает в Index значение Names.Add(Name)
210 Вызывает check(Index >= 0 && Index <= 0xffff)
211 Вызывает Write((uint16)Index)
```

<a id="sym-1349588"></a>

## UE::Shader::FPreshaderData::WriteValue

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 214 · function

```
void UE::Shader::FPreshaderData::WriteValue(const FValue & Value)
```

AST · строки 214–228

```
216 Объявляет — const int32 NumComponents = Value.Type.GetNumComponents();
218 Вызывает check(!Value.Type.IsObject() && !Value.Type.IsStruct())
220 Вызывает Write(Value.Type.ValueType)
221 Цикл — for (int32 Index = 0; Index < NumComponents; ++Index)
223   Объявляет — const EValueComponentType ComponentType = Value.Type.GetComponentType(Index);
224   Объявляет — const int32 ComponentSize = GetComponentTypeSizeInBytes(ComponentType);
225   Объявляет — const FValueComponent Component = Value.GetComponent(Index);
226   Вызывает WriteData(&Component.Packed, ComponentSize)
```

<a id="sym-1349589"></a>

## UE::Shader::FPreshaderDataContext::FPreshaderDataContext

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 230 · function

```
UE::Shader::FPreshaderDataContext::FPreshaderDataContext(const FPreshaderData & InData,TArrayView<float> InResultsBuffer)
```

AST · строки 230–235

```
231 Инициализирует — : Ptr(InData.Data.GetData()) , EndPtr(Ptr + InData.Data.Num()) , Names(InData.Names) , ResultsBuffer(InResultsBuffer)
235 Пустое тело функции.
```

<a id="sym-1349590"></a>

## UE::Shader::FPreshaderDataContext::FPreshaderDataContext

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 237 · function

```
UE::Shader::FPreshaderDataContext::FPreshaderDataContext(const FPreshaderDataContext & InContext,uint32 InOffset,uint32 InSize)
```

AST · строки 237–244

```
238 Инициализирует — : Ptr(InContext.Ptr + InOffset) , EndPtr(Ptr + InSize) , Names(InContext.Names)
243 Вызывает check(InContext.IsPreshader2() == false)
```

<a id="sym-1349591"></a>

## UE::Shader::ReadPreshaderData

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 246 · function

```
void UE::Shader::ReadPreshaderData(FPreshaderDataContext & RESTRICT Data,int32 Size,void * Result)
```

Границы Ctags · строки 246–251

```
248 Вызывает FMemory::Memcpy(Result, Data.Ptr, Size)
249 Обновляет Data.Ptr операцией += с Size
250 Вызывает checkSlow(Data.Ptr <= Data.EndPtr)
```

<a id="sym-1349592"></a>

## UE::Shader::ReadPreshaderValue

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 254 · function

```
T UE::Shader::ReadPreshaderValue(FPreshaderDataContext & RESTRICT Data)
```

Границы Ctags · строки 254–259

```
256 Объявляет — T Result;
257 Вызывает ReadPreshaderData(Data, sizeof(T), &Result)
258 Возвращает Result
```

<a id="sym-1349593"></a>

## UE::Shader::ReadPreshaderValue

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 262 · function

```
uint8 UE::Shader::ReadPreshaderValue(FPreshaderDataContext & RESTRICT Data)
```

Границы Ctags · строки 262–266

```
264 Вызывает checkSlow(Data.Ptr < Data.EndPtr)
265 Возвращает *Data.Ptr++
```

<a id="sym-1349594"></a>

## UE::Shader::ReadPreshaderValue

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 269 · function

```
FScriptName UE::Shader::ReadPreshaderValue(FPreshaderDataContext & RESTRICT Data)
```

Границы Ctags · строки 269–273

```
271 Объявляет — const int32 Index = ReadPreshaderValue<uint16>(Data);
272 Возвращает Data.Names[Index]
```

<a id="sym-1349595"></a>

## UE::Shader::ReadPreshaderValue

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 276 · function

```
FPreshaderType UE::Shader::ReadPreshaderValue(FPreshaderDataContext & RESTRICT Data)
```

Границы Ctags · строки 276–281

```
278 Объявляет — FPreshaderType Result;
279 Записывает в Result.ValueType значение ReadPreshaderValue<EValueType>(Data)
280 Возвращает Result
```

<a id="sym-1349596"></a>

## UE::Shader::ReadPreshaderValue

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 284 · prototype

```
FName UE::Shader::ReadPreshaderValue(FPreshaderDataContext & RESTRICT Data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1349597"></a>

## UE::Shader::ReadPreshaderValue

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 287 · function

```
FHashedMaterialParameterInfo UE::Shader::ReadPreshaderValue(FPreshaderDataContext & RESTRICT Data)
```

Границы Ctags · строки 287–293

```
289 Объявляет — const FScriptName Name = ReadPreshaderValue<FScriptName>(Data);
290 Объявляет — const int32 Index = ReadPreshaderValue<int32>(Data);
291 Объявляет — const TEnumAsByte<EMaterialParameterAssociation> Association = ReadPreshaderValue<TEnumAsByte<EMaterialParameterAssociation>>(Data);
292 Возвращает FHashedMaterialParameterInfo(Name, Association, Index)
```

<a id="sym-1349598"></a>

## UE::Shader::EvaluateConstantZero

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 295 · function

```
void UE::Shader::EvaluateConstantZero(FPreshaderStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 295–299

```
297 Объявляет — const FPreshaderType Type = ReadPreshaderValue<FPreshaderType>(Data);
298 Вызывает Stack.PushEmptyValue(Type)
```

<a id="sym-1349599"></a>

## UE::Shader::EvaluateConstantZero

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 301 · function

```
void UE::Shader::EvaluateConstantZero(FPreshaderDebugStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 301–315

```
303 Операция — Stack.OpCount++
305 Объявляет — FPreshaderStack TempStack;
306 Вызывает EvaluateConstantZero(TempStack, Data)
308 Если (Stack.bGenerateString)
311   Объявляет — bool bIsScalar = TempStack.PeekValue().Type.ValueType == EValueType::Float1;
312   Объявляет — TStringBuilder<256> ValueBuffer;
313   Вызывает Stack.Push(TempStack.PeekValue().AsShaderValue().ToString(bIsScalar ? EValueStringFormat::Description : EValueStringFormat::HLSL, ValueBuffer), EPreshaderDebugStackType::Singular)
```

<a id="sym-1349600"></a>

## UE::Shader::EvaluateConstant

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 317 · function

```
void UE::Shader::EvaluateConstant(FPreshaderStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 317–328

```
319 Объявляет — const FPreshaderType Type = ReadPreshaderValue<FPreshaderType>(Data);
320 Объявляет — TArrayView<FValueComponent> Component = Stack.PushEmptyValue(Type);
322 Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(Type.ValueType);
323 Объявляет — const int32 ComponmentSizeInBytes = TypeDesc.ComponentSizeInBytes;
324 Цикл — for (int32 Index = 0; Index < Component.Num(); ++Index)
326   Вызывает ReadPreshaderData(Data, ComponmentSizeInBytes, &Component[Index].Packed)
```

<a id="sym-1349601"></a>

## UE::Shader::EvaluateConstant

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 330 · function

```
void UE::Shader::EvaluateConstant(FPreshaderDebugStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 330–344

```
332 Операция — Stack.OpCount++
334 Объявляет — FPreshaderStack TempStack;
335 Вызывает EvaluateConstant(TempStack, Data)
337 Если (Stack.bGenerateString)
340   Объявляет — bool bIsScalar = TempStack.PeekValue().Type.ValueType == EValueType::Float1;
341   Объявляет — TStringBuilder<256> ValueBuffer;
342   Вызывает Stack.Push(TempStack.PeekValue().AsShaderValue().ToString(bIsScalar ? EValueStringFormat::Description : EValueStringFormat::HLSL, ValueBuffer), EPreshaderDebugStackType::Singular)
```

<a id="sym-1349602"></a>

## UE::Shader::EvaluatePushValue

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 346 · function

```
void UE::Shader::EvaluatePushValue(FPreshaderStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 346–353

```
348 Объявляет — const int32 StackOffset = ReadPreshaderValue<uint16>(Data);
349 Объявляет — const FPreshaderValue Value = Stack.PeekValue(StackOffset);
351 Объявляет — const TArray<FValueComponent, TInlineAllocator<64>> LocalComponent(Value.Component);
352 Вызывает Stack.PushValue(Value.Type, LocalComponent)
```

<a id="sym-1349603"></a>

## UE::Shader::EvaluatePushValue

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 355 · function

```
void UE::Shader::EvaluatePushValue(FPreshaderDebugStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 355–364

```
357 Операция — Stack.OpCount++
359 Объявляет — const int32 StackOffset = ReadPreshaderValue<uint16>(Data);
360 Если (Stack.bGenerateString)
362   Вызывает Stack.Elements.Push(Stack.Elements[StackOffset])
```

<a id="sym-1349604"></a>

## UE::Shader::EvaluateAssign

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 366 · function

```
void UE::Shader::EvaluateAssign(FPreshaderStack & Stack)
```

AST · строки 366–376

```
368 Объявляет — const FPreshaderValue Value = Stack.PopValue();
370 Объявляет — const TArray<FValueComponent, TInlineAllocator<64>> LocalComponent(Value.Component);
373 Вызывает Stack.PopValue()
375 Вызывает Stack.PushValue(Value.Type, LocalComponent)
```

<a id="sym-1349605"></a>

## UE::Shader::EvaluateAssign

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 378 · function

```
void UE::Shader::EvaluateAssign(FPreshaderDebugStack & Stack)
```

AST · строки 378–388

```
380 Операция — Stack.OpCount++
382 Если (Stack.bGenerateString)
384   Объявляет — FPreshaderDebugStackElement Value = Stack.Elements.Pop();
385   Вызывает Stack.Elements.Pop()
386   Вызывает Stack.Elements.Push(Value)
```

<a id="sym-1349606"></a>

## UE::Shader::EvaluateParameter

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 390 · function

```
void UE::Shader::EvaluateParameter(FPreshaderStack & Stack,const FUniformExpressionSet * UniformExpressionSet,uint32 ParameterIndex,const FMaterialRenderContext & Context)
```

AST · строки 390–466

```
392 Если (!UniformExpressionSet)
395   Вызывает Stack.PushEmptyValue(EValueType::Float1)
396   Завершает вызов без значения
399 Объявляет — const FMaterialNumericParameterInfo& Parameter = UniformExpressionSet->GetNumericParameter(ParameterIndex);
400 Объявляет — bool bFoundParameter = false;
403 Если (Context.MaterialRenderProxy)
405   Объявляет — UE::Shader::FValue ParameterShaderValue;
406   Если (Context.MaterialRenderProxy->GetParameterShaderValue(Parameter.ParameterType, Parameter.ParameterInfo, ParameterShaderValue, Context))
408     Вызывает Stack.PushValue(ParameterShaderValue)
409     Записывает в bFoundParameter значение true
414 Ветка препроцессора — #if WITH_EDITOR
415   Если (!bFoundParameter)
417     Объявляет — FValue OverrideValue;
418     Если (Context.Material.TransientOverrides.GetNumericOverride(Parameter.ParameterType, Parameter.ParameterInfo, OverrideValue))
420       Вызывает Stack.PushValue(OverrideValue)
421       Записывает в bFoundParameter значение true
427 Если (!bFoundParameter)
431   Если (Parameter.ParameterType <= EMaterialParameterType::DoubleVector)
434     Операция — static_assert((int32)EMaterialParameterType::Scalar == 0);
435     Операция — static_assert((int32)EMaterialParameterType::Vector == 1);
436     Операция — static_assert((int32)EMaterialParameterType::DoubleVector == 2);
437     Операция — static_assert(sizeof(FValueComponent) == sizeof(double));
440     Объявляет — static const int8 GParameterCopyLookup[3][3] = { { (int8)EValueType::Float1, 1, sizeof(float) }, // EMaterialParameterType::Scalar { (int8)EValueType::Float4, 4, sizeof(float) }, // EMaterialParameterType::Vector { (int8)EValueType::Double4, 4, sizeof(double) }, // EMaterialParameterType::DoubleVector };
446     Объявляет — const int8* ParameterLookup = GParameterCopyLookup[(int32)Parameter.ParameterType];
447     Объявляет — int32 NumComponents = ParameterLookup[1];
448     Объявляет — int32 ComponentSizeInBytes = ParameterLookup[2];
450     Объявляет — FValueComponent* Components = Stack.PushEmptyValue((EValueType)ParameterLookup[0], NumComponents);
451     Объявляет — const uint8* ParameterData = UniformExpressionSet->GetDefaultParameterData(Parameter.DefaultValueOffset);
455     Цикл — for (int32 ComponentIndex = 0; ComponentIndex < NumComponents; ComponentIndex++)
457       Вызывает FMemory::Memcpy(&Components[ComponentIndex].Packed, ParameterData, ComponentSizeInBytes)
458       Обновляет ParameterData операцией += с ComponentSizeInBytes
461   Иначе
463     Вызывает Stack.PushValue(UniformExpressionSet->GetDefaultParameterValue(Parameter.ParameterType, Parameter.DefaultValueOffset))
```

<a id="sym-1349607"></a>

## UE::Shader::EvaluateParameter

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 468 · function

```
void UE::Shader::EvaluateParameter(FPreshaderDebugStack & Stack,const FUniformExpressionSet * UniformExpressionSet,uint32 ParameterIndex,const FMaterialRenderContext & Context)
```

AST · строки 468–500

```
470 Операция — Stack.OpCount++
471 Операция — Stack.ParameterCount++
473 Если (!Stack.bGenerateString && !Stack.ParameterReferences)
475   Завершает вызов без значения
478 Объявляет — const FMaterialNumericParameterInfo& Parameter = UniformExpressionSet->GetNumericParameter(ParameterIndex);
479 Объявляет — FString ParameterName = Parameter.ParameterInfo.Name.ToString();
482 Если (Stack.ParameterReferences)
484   Объявляет — uint32 ParameterNameHash = GetTypeHash(ParameterName);
485   Объявляет — uint32* ParameterCount = Stack.ParameterReferences->FindByHash(ParameterNameHash, ParameterName);
486   Если (ParameterCount)
488     Операция — (*ParameterCount)++
490   Иначе
492     Вызывает Stack.ParameterReferences->AddByHash(ParameterNameHash, ParameterName, 1)
496 Если (Stack.bGenerateString)
498   Вызывает Stack.Push(FString::Printf(TEXT("Param[\"%s\"]"), *ParameterName), EPreshaderDebugStackType::Singular)
```

<a id="sym-1349608"></a>

## UE::Shader::NormalizeInPlace

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 503 · function

```
EValueType UE::Shader::NormalizeInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 503–591

```
505 Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(Type);
506 Если (TypeDesc.ComponentType == EValueComponentType::Double)
509   Объявляет — double MagnitudeSquared = 0.0;
510   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < TypeDesc.NumComponents; ComponentIndex++)
512     Объявляет — double Value = Component[ComponentIndex].Double;
513     Обновляет MagnitudeSquared операцией += с Value * Value
519   Записывает в MagnitudeSquared значение FMath::Max(MagnitudeSquared, UE_DOUBLE_DELTA * UE_DOUBLE_DELTA)
521   Объявляет — double InverseMagnitude = FMath::InvSqrt(MagnitudeSquared);
524   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < TypeDesc.NumComponents; ComponentIndex++)
526     Обновляет Component[ComponentIndex].Double операцией *= с InverseMagnitude
530   Возвращает Type
532 Иначе
535   Если (TypeDesc.ComponentType != EValueComponentType::Float)
537     Если (TypeDesc.ComponentType == EValueComponentType::Int)
539       Цикл — for (int32 ComponentIndex = 0; ComponentIndex < TypeDesc.NumComponents; ComponentIndex++)
541         Записывает в Component[ComponentIndex].Float значение (float)Component[ComponentIndex].Int
545       Вызывает check(Type >= EValueType::Int1 && Type <= EValueType::Int4)
546       Записывает в Type значение (EValueType)((int32)Type - (int32)EValueType::Int1 + (int32)EValueType::Float1)
548     Иначе
548       Если (TypeDesc.ComponentType == EValueComponentType::Bool)
550         Цикл — for (int32 ComponentIndex = 0; ComponentIndex < TypeDesc.NumComponents; ComponentIndex++)
552           Записывает в Component[ComponentIndex].Float значение (float)Component[ComponentIndex].Bool
556         Вызывает check(Type >= EValueType::Bool1 && Type <= EValueType::Bool4)
557         Записывает в Type значение (EValueType)((int32)Type - (int32)EValueType::Bool1 + (int32)EValueType::Float1)
559       Иначе
563         Возвращает Type
568   Объявляет — float MagnitudeSquared = 0.0;
569   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < TypeDesc.NumComponents; ComponentIndex++)
571     Объявляет — float Value = Component[ComponentIndex].Float;
572     Обновляет MagnitudeSquared операцией += с Value * Value
578   Записывает в MagnitudeSquared значение FMath::Max(MagnitudeSquared, UE_DELTA * UE_DELTA)
580   Объявляет — float InverseMagnitude = FMath::InvSqrt(MagnitudeSquared);
583   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < TypeDesc.NumComponents; ComponentIndex++)
585     Обновляет Component[ComponentIndex].Float операцией *= с InverseMagnitude
589   Возвращает Type
```

<a id="sym-1349609"></a>

## UE::Shader::EvaluateUnaryOp

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 594 · function

```
void UE::Shader::EvaluateUnaryOp(FPreshaderStack & Stack,const Operation & Op)
```

AST · строки 594–598

```
596 Объявляет — const FValue Value = Stack.PopValue().AsShaderValue();
597 Вызывает Stack.PushValue(Op(Value))
```

<a id="sym-1349610"></a>

## UE::Shader::EvaluateUnaryOpDebug

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 600 · function

```
void UE::Shader::EvaluateUnaryOpDebug(FPreshaderDebugStack & Stack,const TCHAR * Op)
```

AST · строки 600–610

```
602 Операция — Stack.OpCount++
604 Если (Stack.bGenerateString)
607   Записывает в Stack.Elements.Last().Text значение FString::Printf(TEXT("%s( %s )"), FCString::Strstr(Op, TEXT("Sqrt(Dot(")) ? TEXT("Length") : Op, *Stack.Elements.Last().Text)
608   Записывает в Stack.Elements.Last().DebugStackType значение EPreshaderDebugStackType::Singular
```

<a id="sym-1349611"></a>

## UE::Shader::EvaluateUnaryOpInPlace

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 613 · function

```
void UE::Shader::EvaluateUnaryOpInPlace(FPreshaderStack & Stack,const Operation & Op)
```

AST · строки 613–622

```
620 Объявляет — FPreshaderValue Top = Stack.PeekValue();
621 Вызывает Stack.OverrideTopType(Op(Top.Type.ValueType, Top.Component))
```

<a id="sym-1349612"></a>

## UE::Shader::EvaluateUnaryOpInPlaceDebug

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 624 · function

```
void UE::Shader::EvaluateUnaryOpInPlaceDebug(FPreshaderDebugStack & Stack,const TCHAR * Op)
```

AST · строки 624–635

```
626 Операция — Stack.OpCount++
628 Если (Stack.bGenerateString)
630   Объявляет — FString LocalOp = Op;
631   Вызывает LocalOp.RemoveFromEnd("InPlace")
632   Записывает в Stack.Elements.Last().Text значение FString::Printf(TEXT("%s( %s )"), *LocalOp, *Stack.Elements.Last().Text)
633   Записывает в Stack.Elements.Last().DebugStackType значение EPreshaderDebugStackType::Singular
```

<a id="sym-1349613"></a>

## UE::Shader::EvaluateBinaryOp

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 638 · function

```
void UE::Shader::EvaluateBinaryOp(FPreshaderStack & Stack,const Operation & Op)
```

AST · строки 638–643

```
640 Объявляет — const FValue Value1 = Stack.PopValue().AsShaderValue();
641 Объявляет — const FValue Value0 = Stack.PopValue().AsShaderValue();
642 Вызывает Stack.PushValue(Op(Value0, Value1))
```

<a id="sym-1349614"></a>

## UE::Shader::EvaluateBinaryOpDebug

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 645 · function

```
void UE::Shader::EvaluateBinaryOpDebug(FPreshaderDebugStack & Stack,const TCHAR * Op)
```

AST · строки 645–707

```
647 Операция — Stack.OpCount++
649 Если (Stack.bGenerateString)
651   Объявляет — FPreshaderDebugStackElement Value1 = Stack.Elements.Pop();
652   Объявляет — FPreshaderDebugStackElement Value0 = Stack.Elements.Pop();
654   Объявляет — EPreshaderOperatorType PreshaderOperator = EPreshaderOperatorType::None;
655   Если (!FCString::Strcmp(Op, TEXT("Add")))
657     Записывает в PreshaderOperator значение EPreshaderOperatorType::Add
659   Иначе
659     Если (!FCString::Strcmp(Op, TEXT("Sub")))
661       Записывает в PreshaderOperator значение EPreshaderOperatorType::Sub
663     Иначе
663       Если (!FCString::Strcmp(Op, TEXT("Mul")))
665         Записывает в PreshaderOperator значение EPreshaderOperatorType::Mul
667       Иначе
667         Если (!FCString::Strcmp(Op, TEXT("Div")))
669           Записывает в PreshaderOperator значение EPreshaderOperatorType::Div
672   Если (PreshaderOperator != EPreshaderOperatorType::None)
674     Объявляет — static const TCHAR PreshaderOperatorChars[4] = { '+', '-', '*', '/' };
676     Объявляет — TCHAR OperatorChar = PreshaderOperatorChars[(uint8)PreshaderOperator];
677     Объявляет — EPreshaderDebugStackType NewDebugStackType = PreshaderOperator >= EPreshaderOperatorType::Mul ? EPreshaderDebugStackType::ProductTerms : EPreshaderDebugStackType::SumTerms;
678     Объявляет — EPreshaderOperatorType MaxOperatorValid = PreshaderDebugStackLookup[(uint8)Value0.DebugStackType][(uint8)Value1.DebugStackType];
680     Если (PreshaderOperator <= MaxOperatorValid)
683       Вызывает Stack.Push(FString::Printf(TEXT("%s %c %s"), *Value0.Text, OperatorChar, *Value1.Text), NewDebugStackType)
685     Иначе
688       Если (Value0.DebugStackType == EPreshaderDebugStackType::Singular)
690         Вызывает Stack.Push(FString::Printf(TEXT("%s %c (%s)"), *Value0.Text, OperatorChar, *Value1.Text), NewDebugStackType)
692       Иначе
692         Если (Value1.DebugStackType == EPreshaderDebugStackType::Singular)
694           Вызывает Stack.Push(FString::Printf(TEXT("(%s) %c %s"), *Value0.Text, OperatorChar, *Value1.Text), NewDebugStackType)
696         Иначе
698           Вызывает Stack.Push(FString::Printf(TEXT("(%s) %c (%s)"), *Value0.Text, OperatorChar, *Value1.Text), NewDebugStackType)
702   Иначе
704     Вызывает Stack.Push(FString::Printf(TEXT("%s(%s, %s)"), Op, *Value0.Text, *Value1.Text), EPreshaderDebugStackType::Singular)
```

<a id="sym-1349615"></a>

## UE::Shader::EvaluateBinaryOpInPlace

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 710 · function

```
void UE::Shader::EvaluateBinaryOpInPlace(FPreshaderStack & Stack,const Operation & Op,const OperationFallback & FallbackOp)
```

AST · строки 710–720

```
713 Объявляет — FPreshaderValue Lhs = Stack.PeekValue(1);
714 Объявляет — FPreshaderValue Rhs = Stack.PeekValue(0);
717 Объявляет — int32 ComponentsConsumed = 0;
718 Объявляет — EValueType ResultType = Op(Lhs.Type.ValueType, Rhs.Type.ValueType, TArrayView<FValueComponent>(Lhs.Component.GetData(), Lhs.Component.Num() + Rhs.Component.Num()), ComponentsConsumed);
719 Вызывает Stack.MergeTopTwoValues(ResultType, ComponentsConsumed)
```

<a id="sym-1349616"></a>

## UE::Shader::EvaluateTernaryOp

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 723 · function

```
void UE::Shader::EvaluateTernaryOp(FPreshaderStack & Stack,const Operation & Op)
```

AST · строки 723–729

```
725 Объявляет — const FValue Value2 = Stack.PopValue().AsShaderValue();
726 Объявляет — const FValue Value1 = Stack.PopValue().AsShaderValue();
727 Объявляет — const FValue Value0 = Stack.PopValue().AsShaderValue();
728 Вызывает Stack.PushValue(Op(Value0, Value1, Value2))
```

<a id="sym-1349617"></a>

## UE::Shader::EvaluateTernaryOpDebug

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 731 · function

```
void UE::Shader::EvaluateTernaryOpDebug(FPreshaderDebugStack & Stack,const TCHAR * Op)
```

AST · строки 731–742

```
733 Операция — Stack.OpCount++
735 Если (Stack.bGenerateString)
737   Объявляет — FString Value2 = Stack.Elements.Pop().Text;
738   Объявляет — FString Value1 = Stack.Elements.Pop().Text;
739   Объявляет — FString Value0 = Stack.Elements.Pop().Text;
740   Вызывает Stack.Push(FString::Printf(TEXT("%s(%s, %s, %s)"), Op, *Value0, *Value1, *Value2), EPreshaderDebugStackType::Singular)
```

<a id="sym-1349618"></a>

## UE::Shader::EvaluateComponentSwizzle

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 745 · function

```
void UE::Shader::EvaluateComponentSwizzle(FPreshaderStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 745–819

```
750 Объявляет — const FPreshaderType& OriginalType = Stack.PeekType();
752 Объявляет — const int32 OriginalNumComponents = GetValueTypeDescription(OriginalType.ValueType).NumComponents;
753 Объявляет — const int32 NumElements = (int32)ReadPreshaderValue<uint8>(Data);
755 Объявляет — auto ReadNextSourceComponentIndex = [&Data, OriginalNumComponents]() { uint8 SourceComponentIndex = ReadPreshaderValue<uint8>(Data); if (OriginalNumComponents == 1 && SourceComponentIndex != uint8(INDEX_NONE)) { // Replicate scalar SourceComponentIndex = 0; } return (int32)SourceComponentIndex; };
765 Объявляет — const int32 IndexR = ReadNextSourceComponentIndex();
766 Объявляет — const int32 IndexG = ReadNextSourceComponentIndex();
767 Объявляет — const int32 IndexB = ReadNextSourceComponentIndex();
768 Объявляет — const int32 IndexA = ReadNextSourceComponentIndex();
770 Вызывает Stack.AdjustComponentCount(NumElements - OriginalNumComponents)
771 Вызывает Stack.OverrideTopType(UE::Shader::MakeValueType(OriginalType.ValueType, NumElements))
775 Объявляет — FValueComponent* Components = Stack.PeekComponents(NumElements);
777 Выбор ветви — switch (NumElements)
779   Ветка 4
781     Объявляет — uint64 PackedR = IndexR < OriginalNumComponents ? Components[IndexR].Packed : 0;
782     Объявляет — uint64 PackedG = IndexG < OriginalNumComponents ? Components[IndexG].Packed : 0;
783     Объявляет — uint64 PackedB = IndexB < OriginalNumComponents ? Components[IndexB].Packed : 0;
784     Объявляет — uint64 PackedA = IndexA < OriginalNumComponents ? Components[IndexA].Packed : 0;
785     Записывает в Components[0].Packed значение PackedR
786     Записывает в Components[1].Packed значение PackedG
787     Записывает в Components[2].Packed значение PackedB
788     Записывает в Components[3].Packed значение PackedA
790     Выходит из ближайшего цикла или switch — break;
791   Ветка 3
793     Объявляет — uint64 PackedR = IndexR < OriginalNumComponents ? Components[IndexR].Packed : 0;
794     Объявляет — uint64 PackedG = IndexG < OriginalNumComponents ? Components[IndexG].Packed : 0;
795     Объявляет — uint64 PackedB = IndexB < OriginalNumComponents ? Components[IndexB].Packed : 0;
796     Записывает в Components[0].Packed значение PackedR
797     Записывает в Components[1].Packed значение PackedG
798     Записывает в Components[2].Packed значение PackedB
800     Выходит из ближайшего цикла или switch — break;
801   Ветка 2
803     Объявляет — uint64 PackedR = IndexR < OriginalNumComponents ? Components[IndexR].Packed : 0;
804     Объявляет — uint64 PackedG = IndexG < OriginalNumComponents ? Components[IndexG].Packed : 0;
805     Записывает в Components[0].Packed значение PackedR
806     Записывает в Components[1].Packed значение PackedG
808     Выходит из ближайшего цикла или switch — break;
809   Ветка 1
811     Объявляет — uint64 PackedR = IndexR < OriginalNumComponents ? Components[IndexR].Packed : 0;
812     Записывает в Components[0].Packed значение PackedR
814     Выходит из ближайшего цикла или switch — break;
815   Ветка default
816     Вызывает UE_LOGF(LogMaterial, Fatal, "Invalid number of swizzle elements: %d", NumElements)
817     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1349619"></a>

## UE::Shader::EvaluateComponentSwizzle::__anon315bdcfc0102

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 756 · function

```
UE::Shader::EvaluateComponentSwizzle::__anon315bdcfc0102()
```

Лямбда AST · строки 756–764

```
755 Захват лямбды — [&Data, OriginalNumComponents]
757 Объявляет — uint8 SourceComponentIndex = ReadPreshaderValue<uint8>(Data);
758 Если (OriginalNumComponents == 1 && SourceComponentIndex != uint8(INDEX_NONE))
761   Записывает в SourceComponentIndex значение 0
763 Возвращает (int32)SourceComponentIndex
```

<a id="sym-1349620"></a>

## UE::Shader::EvaluateComponentSwizzle

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 821 · function

```
void UE::Shader::EvaluateComponentSwizzle(FPreshaderDebugStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 821–857

```
823 Операция — Stack.OpCount++
825 Объявляет — const uint8 NumElements = ReadPreshaderValue<uint8>(Data);
826 Объявляет — const uint8 IndexR = FMath::Min(ReadPreshaderValue<uint8>(Data), (uint8)3);
827 Объявляет — const uint8 IndexG = FMath::Min(ReadPreshaderValue<uint8>(Data), (uint8)3);
828 Объявляет — const uint8 IndexB = FMath::Min(ReadPreshaderValue<uint8>(Data), (uint8)3);
829 Объявляет — const uint8 IndexA = FMath::Min(ReadPreshaderValue<uint8>(Data), (uint8)3);
831 Если (Stack.bGenerateString)
833   Если (Stack.Elements.Last().DebugStackType != EPreshaderDebugStackType::Singular)
835     Записывает в Stack.Elements.Last().Text значение FString::Printf(TEXT("(%s)"), *Stack.Elements.Last().Text)
836     Записывает в Stack.Elements.Last().DebugStackType значение EPreshaderDebugStackType::Singular
839   Объявляет — static const TCHAR ComponentChars[4] = { 'x', 'y', 'z', 'w' };
841   Выбор ветви — switch (NumElements)
843     Ветка 4
844       Записывает в Stack.Elements.Last().Text значение FString::Printf(TEXT("%s.%c%c%c%c"), *Stack.Elements.Last().Text, ComponentChars[IndexR], ComponentChars[IndexG], ComponentChars[IndexB], ComponentChars[IndexA])
845       Выходит из ближайшего цикла или switch — break;
846     Ветка 3
847       Записывает в Stack.Elements.Last().Text значение FString::Printf(TEXT("%s.%c%c%c"), *Stack.Elements.Last().Text, ComponentChars[IndexR], ComponentChars[IndexG], ComponentChars[IndexB])
848       Выходит из ближайшего цикла или switch — break;
849     Ветка 2
850       Записывает в Stack.Elements.Last().Text значение FString::Printf(TEXT("%s.%c%c"), *Stack.Elements.Last().Text, ComponentChars[IndexR], ComponentChars[IndexG])
851       Выходит из ближайшего цикла или switch — break;
852     Ветка 1
853       Записывает в Stack.Elements.Last().Text значение FString::Printf(TEXT("%s.%c"), *Stack.Elements.Last().Text, ComponentChars[IndexR])
854       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1349621"></a>

## UE::Shader::GetTextureParameter

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 859 · function

```
void UE::Shader::GetTextureParameter(const FMaterialRenderContext & Context,FPreshaderDataContext & RESTRICT Data,const UTexture * & OutTexture,const USparseVolumeTexture * & OutSparseVolumeTexture)
```

AST · строки 859–872

```
861 Объявляет — const FHashedMaterialParameterInfo ParameterInfo = ReadPreshaderValue<FHashedMaterialParameterInfo>(Data);
862 Объявляет — const int32 TextureIndex = ReadPreshaderValue<int32>(Data);
864 Записывает в OutTexture значение nullptr
865 Записывает в OutSparseVolumeTexture значение nullptr
867 Вызывает Context.GetTextureParameterValue(ParameterInfo, TextureIndex, OutTexture)
868 Если (!OutTexture)
870   Вызывает Context.GetTextureParameterValue(ParameterInfo, TextureIndex, OutSparseVolumeTexture)
```

<a id="sym-1349622"></a>

## UE::Shader::EvaluateTextureSize

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 874 · function

```
void UE::Shader::EvaluateTextureSize(const FMaterialRenderContext & Context,FPreshaderStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 874–897

```
876 Объявляет — const UTexture* Texture = nullptr;
877 Объявляет — const USparseVolumeTexture* SparseVolumeTexture = nullptr;
878 Вызывает GetTextureParameter(Context, Data, Texture, SparseVolumeTexture)
879 Если (Texture && Texture->GetResource())
881   Объявляет — const uint32 SizeX = Texture->GetResource()->GetSizeX();
882   Объявляет — const uint32 SizeY = Texture->GetResource()->GetSizeY();
883   Объявляет — const uint32 SizeZ = Texture->GetResource()->GetSizeZ();
884   Вызывает Stack.PushValue(FValue((float)SizeX, (float)SizeY, (float)SizeZ))
886 Иначе
886   Если (SparseVolumeTexture)
888     Объявляет — const uint32 SizeX = SparseVolumeTexture->GetSizeX();
889     Объявляет — const uint32 SizeY = SparseVolumeTexture->GetSizeY();
890     Объявляет — const uint32 SizeZ = SparseVolumeTexture->GetSizeZ();
891     Вызывает Stack.PushValue(FValue((float)SizeX, (float)SizeY, (float)SizeZ))
893   Иначе
895     Вызывает Stack.PushValue(FValue(0.0f, 0.0f, 0.0f))
```

<a id="sym-1349623"></a>

## UE::Shader::EvaluateTextureSize

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 899 · function

```
void UE::Shader::EvaluateTextureSize(const FMaterialRenderContext & Context,FPreshaderDebugStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 899–909

```
901 Операция — Stack.OpCount++
903 Объявляет — const FHashedMaterialParameterInfo ParameterInfo = ReadPreshaderValue<FHashedMaterialParameterInfo>(Data);
904 Объявляет — const int32 TextureIndex = ReadPreshaderValue<int32>(Data);
905 Если (Stack.bGenerateString)
907   Вызывает Stack.Push(FString::Printf(TEXT("TEX[\"%s\"][%d].TextureSize"), *ParameterInfo.GetName().ToString(), TextureIndex), EPreshaderDebugStackType::Singular)
```

<a id="sym-1349624"></a>

## UE::Shader::EvaluateTexelSize

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 911 · function

```
void UE::Shader::EvaluateTexelSize(const FMaterialRenderContext & Context,FPreshaderStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 911–934

```
913 Объявляет — const UTexture* Texture = nullptr;
914 Объявляет — const USparseVolumeTexture* SparseVolumeTexture = nullptr;
915 Вызывает GetTextureParameter(Context, Data, Texture, SparseVolumeTexture)
916 Если (Texture && Texture->GetResource())
918   Объявляет — const uint32 SizeX = Texture->GetResource()->GetSizeX();
919   Объявляет — const uint32 SizeY = Texture->GetResource()->GetSizeY();
920   Объявляет — const uint32 SizeZ = Texture->GetResource()->GetSizeZ();
921   Вызывает Stack.PushValue(FValue(1.0f / (float)SizeX, 1.0f / (float)SizeY, (SizeZ > 0 ? 1.0f / (float)SizeZ : 0.0f)))
923 Иначе
923   Если (SparseVolumeTexture)
925     Объявляет — const uint32 SizeX = SparseVolumeTexture->GetSizeX();
926     Объявляет — const uint32 SizeY = SparseVolumeTexture->GetSizeY();
927     Объявляет — const uint32 SizeZ = SparseVolumeTexture->GetSizeZ();
928     Вызывает Stack.PushValue(FValue(1.0f / (float)SizeX, 1.0f / (float)SizeY, 1.0f / (float)SizeZ))
930   Иначе
932     Вызывает Stack.PushValue(FValue(0.0f, 0.0f, 0.0f))
```

<a id="sym-1349625"></a>

## UE::Shader::EvaluateTexelSize

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 936 · function

```
void UE::Shader::EvaluateTexelSize(const FMaterialRenderContext & Context,FPreshaderDebugStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 936–946

```
938 Операция — Stack.OpCount++
940 Объявляет — const FHashedMaterialParameterInfo ParameterInfo = ReadPreshaderValue<FHashedMaterialParameterInfo>(Data);
941 Объявляет — const int32 TextureIndex = ReadPreshaderValue<int32>(Data);
942 Если (Stack.bGenerateString)
944   Вызывает Stack.Push(FString::Printf(TEXT("TEX[\"%s\"][%d].TexelSize"), *ParameterInfo.GetName().ToString(), TextureIndex), EPreshaderDebugStackType::Singular)
```

<a id="sym-1349626"></a>

## UE::Shader::GetExternalTextureGuid

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 948 · function

```
FGuid UE::Shader::GetExternalTextureGuid(const FMaterialRenderContext & Context,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 948–954

```
950 Объявляет — const FScriptName ParameterName = ReadPreshaderValue<FScriptName>(Data);
951 Объявляет — const FGuid ExternalTextureGuid = ReadPreshaderValue<FGuid>(Data);
952 Объявляет — const int32 TextureIndex = ReadPreshaderValue<int32>(Data);
953 Возвращает Context.GetExternalTextureGuid(ExternalTextureGuid, ScriptNameToName(ParameterName), TextureIndex)
```

<a id="sym-1349627"></a>

## UE::Shader::EvaluateExternalTextureCoordinateScaleRotation

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 956 · function

```
void UE::Shader::EvaluateExternalTextureCoordinateScaleRotation(const FMaterialRenderContext & Context,FPreshaderStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 956–965

```
958 Объявляет — const FGuid GuidToLookup = GetExternalTextureGuid(Context, Data);
959 Объявляет — FLinearColor Result(1.f, 0.f, 0.f, 1.f);
960 Если (GuidToLookup.IsValid())
962   Вызывает FExternalTextureRegistry::Get().GetExternalTextureCoordinateScaleRotation(GuidToLookup, Result)
964 Вызывает Stack.PushValue(Result)
```

<a id="sym-1349628"></a>

## UE::Shader::EvaluateExternalTextureCoordinateOffset

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 967 · function

```
void UE::Shader::EvaluateExternalTextureCoordinateOffset(const FMaterialRenderContext & Context,FPreshaderStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 967–976

```
969 Объявляет — const FGuid GuidToLookup = GetExternalTextureGuid(Context, Data);
970 Объявляет — FLinearColor Result(0.f, 0.f, 0.f, 0.f);
971 Если (GuidToLookup.IsValid())
973   Вызывает FExternalTextureRegistry::Get().GetExternalTextureCoordinateOffset(GuidToLookup, Result)
975 Вызывает Stack.PushValue(Result)
```

<a id="sym-1349629"></a>

## UE::Shader::EvaluateExternalTextureCoordinateScaleRotation

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 978 · function

```
void UE::Shader::EvaluateExternalTextureCoordinateScaleRotation(const FMaterialRenderContext & Context,FPreshaderDebugStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 978–990

```
980 Операция — Stack.OpCount++
982 Объявляет — const FScriptName ParameterName = ReadPreshaderValue<FScriptName>(Data);
983 Объявляет — const FGuid ExternalTextureGuid = ReadPreshaderValue<FGuid>(Data);
984 Объявляет — const int32 TextureIndex = ReadPreshaderValue<int32>(Data);
986 Если (Stack.bGenerateString)
988   Вызывает Stack.Push(FString::Printf(TEXT("TEX[\"%s\"].ExternalTextureScaleRotation"), *ParameterName.ToString()), EPreshaderDebugStackType::Singular)
```

<a id="sym-1349630"></a>

## UE::Shader::EvaluateExternalTextureCoordinateOffset

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 992 · function

```
void UE::Shader::EvaluateExternalTextureCoordinateOffset(const FMaterialRenderContext & Context,FPreshaderDebugStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 992–1004

```
994 Операция — Stack.OpCount++
996 Объявляет — const FScriptName ParameterName = ReadPreshaderValue<FScriptName>(Data);
997 Объявляет — const FGuid ExternalTextureGuid = ReadPreshaderValue<FGuid>(Data);
998 Объявляет — const int32 TextureIndex = ReadPreshaderValue<int32>(Data);
1000 Если (Stack.bGenerateString)
1002   Вызывает Stack.Push(FString::Printf(TEXT("TEX[\"%s\"].ExternalTextureOffset"), *ParameterName.ToString()), EPreshaderDebugStackType::Singular)
```

<a id="sym-1349631"></a>

## UE::Shader::EvaluateRuntimeVirtualTextureUniform

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 1006 · function

```
void UE::Shader::EvaluateRuntimeVirtualTextureUniform(const FMaterialRenderContext & Context,FPreshaderStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 1006–1025

```
1008 Объявляет — const FHashedMaterialParameterInfo ParameterInfo = ReadPreshaderValue<FHashedMaterialParameterInfo>(Data);
1009 Объявляет — const int32 TextureIndex = ReadPreshaderValue<int32>(Data);
1010 Объявляет — const int32 VectorIndex = ReadPreshaderValue<int32>(Data);
1012 Объявляет — const URuntimeVirtualTexture* Texture = nullptr;
1013 Если (ParameterInfo.Name.IsNone() || !Context.MaterialRenderProxy || !Context.MaterialRenderProxy->GetTextureValue(ParameterInfo, &Texture, Context))
1015   Записывает в Texture значение GetIndexedTexture<URuntimeVirtualTexture>(Context.Material, TextureIndex)
1017 Если (Texture != nullptr && VectorIndex != INDEX_NONE)
1019   Вызывает Stack.PushValue(FValue(Texture->GetUniformParameter(VectorIndex)))
1021 Иначе
1023   Вызывает Stack.PushValue(FValue(0.f, 0.f, 0.f, 0.f))
```

<a id="sym-1349632"></a>

## UE::Shader::EvaluateRuntimeVirtualTextureUniform

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 1027 · function

```
void UE::Shader::EvaluateRuntimeVirtualTextureUniform(const FMaterialRenderContext & Context,FPreshaderDebugStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 1027–1039

```
1029 Операция — Stack.OpCount++
1031 Объявляет — const FHashedMaterialParameterInfo ParameterInfo = ReadPreshaderValue<FHashedMaterialParameterInfo>(Data);
1032 Объявляет — const int32 TextureIndex = ReadPreshaderValue<int32>(Data);
1033 Объявляет — const int32 VectorIndex = ReadPreshaderValue<int32>(Data);
1035 Если (Stack.bGenerateString)
1037   Вызывает Stack.Push(FString::Printf(TEXT("TEX[\"%s\"].VirtualTextureUniform[%d]"), *ParameterInfo.Name.ToString(), VectorIndex), EPreshaderDebugStackType::Singular)
```

<a id="sym-1349633"></a>

## UE::Shader::EvaluateSparseTextureUniform

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 1041 · function

```
void UE::Shader::EvaluateSparseTextureUniform(const FMaterialRenderContext & Context,FPreshaderStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 1041–1060

```
1043 Объявляет — const FHashedMaterialParameterInfo ParameterInfo = ReadPreshaderValue<FHashedMaterialParameterInfo>(Data);
1044 Объявляет — const int32 TextureIndex = ReadPreshaderValue<int32>(Data);
1045 Объявляет — const int32 VectorIndex = ReadPreshaderValue<int32>(Data);
1047 Объявляет — const USparseVolumeTexture* Texture = nullptr;
1048 Если (ParameterInfo.Name.IsNone() || !Context.MaterialRenderProxy || !Context.MaterialRenderProxy->GetTextureValue(ParameterInfo, &Texture, Context))
1050   Записывает в Texture значение GetIndexedTexture<USparseVolumeTexture>(Context.Material, TextureIndex)
1052 Если (Texture != nullptr && VectorIndex != INDEX_NONE)
1054   Вызывает Stack.PushValue(FValue(Texture->GetUniformParameter(VectorIndex)))
1056 Иначе
1058   Вызывает Stack.PushValue(FValue(0.f, 0.f, 0.f, 0.f))
```

<a id="sym-1349634"></a>

## UE::Shader::EvaluateSparseTextureUniform

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 1062 · function

```
void UE::Shader::EvaluateSparseTextureUniform(const FMaterialRenderContext & Context,FPreshaderDebugStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 1062–1074

```
1064 Операция — Stack.OpCount++
1066 Объявляет — const FHashedMaterialParameterInfo ParameterInfo = ReadPreshaderValue<FHashedMaterialParameterInfo>(Data);
1067 Объявляет — const int32 TextureIndex = ReadPreshaderValue<int32>(Data);
1068 Объявляет — const int32 VectorIndex = ReadPreshaderValue<int32>(Data);
1070 Если (Stack.bGenerateString)
1072   Вызывает Stack.Push(FString::Printf(TEXT("TEX[\"%s\"].SparseTextureUniform[%d]"), *ParameterInfo.Name.ToString(), VectorIndex), EPreshaderDebugStackType::Singular)
```

<a id="sym-1349635"></a>

## UE::Shader::EvaluatePreshader

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 1076 · function

```
FPreshaderValue UE::Shader::EvaluatePreshader(const FUniformExpressionSet * UniformExpressionSet,const FMaterialRenderContext & Context,FPreshaderStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 1076–1152

```
1078 Объявляет — uint8 const* const DataEnd = Data.EndPtr;
1080 Вызывает Stack.Reset()
1081 Цикл с условием — while (Data.Ptr < DataEnd)
1083   Объявляет — const EPreshaderOpcode Opcode = (EPreshaderOpcode)ReadPreshaderValue<uint8>(Data);
1084   Выбор ветви — switch (Opcode)
1086     Ветка EPreshaderOpcode::ConstantZero
1086       Вызывает EvaluateConstantZero(Stack, Data)
1086       Выходит из ближайшего цикла или switch — break;
1087     Ветка EPreshaderOpcode::Constant
1087       Вызывает EvaluateConstant(Stack, Data)
1087       Выходит из ближайшего цикла или switch — break;
1088     Ветка EPreshaderOpcode::Parameter
1089       Вызывает EvaluateParameter(Stack, UniformExpressionSet, ReadPreshaderValue<uint16>(Data), Context)
1090       Выходит из ближайшего цикла или switch — break;
1091     Ветка EPreshaderOpcode::PushValue
1091       Вызывает EvaluatePushValue(Stack, Data)
1091       Выходит из ближайшего цикла или switch — break;
1092     Ветка EPreshaderOpcode::Assign
1092       Вызывает EvaluateAssign(Stack)
1092       Выходит из ближайшего цикла или switch — break;
1093     Ветка EPreshaderOpcode::Add
1093       Вызывает EvaluateBinaryOpInPlace(Stack, AddInPlace, Add)
1093       Выходит из ближайшего цикла или switch — break;
1094     Ветка EPreshaderOpcode::Sub
1094       Вызывает EvaluateBinaryOpInPlace(Stack, SubInPlace, Sub)
1094       Выходит из ближайшего цикла или switch — break;
1095     Ветка EPreshaderOpcode::Mul
1095       Вызывает EvaluateBinaryOpInPlace(Stack, MulInPlace, Mul)
1095       Выходит из ближайшего цикла или switch — break;
1096     Ветка EPreshaderOpcode::Div
1096       Вызывает EvaluateBinaryOpInPlace(Stack, DivInPlace, Div)
1096       Выходит из ближайшего цикла или switch — break;
1097     Ветка EPreshaderOpcode::Less
1097       Вызывает EvaluateBinaryOp(Stack, Less)
1097       Выходит из ближайшего цикла или switch — break;
1098     Ветка EPreshaderOpcode::Greater
1098       Вызывает EvaluateBinaryOp(Stack, Greater)
1098       Выходит из ближайшего цикла или switch — break;
1099     Ветка EPreshaderOpcode::LessEqual
1099       Вызывает EvaluateBinaryOp(Stack, LessEqual)
1099       Выходит из ближайшего цикла или switch — break;
1100     Ветка EPreshaderOpcode::GreaterEqual
1100       Вызывает EvaluateBinaryOp(Stack, GreaterEqual)
1100       Выходит из ближайшего цикла или switch — break;
1101     Ветка EPreshaderOpcode::Fmod
1101       Вызывает EvaluateBinaryOpInPlace(Stack, FmodInPlace, Fmod)
1101       Выходит из ближайшего цикла или switch — break;
1102     Ветка EPreshaderOpcode::Modulo
1102       Вызывает EvaluateBinaryOpInPlace(Stack, ModuloInPlace, Modulo)
1102       Выходит из ближайшего цикла или switch — break;
1103     Ветка EPreshaderOpcode::Min
1103       Вызывает EvaluateBinaryOpInPlace(Stack, MinInPlace, Min)
1103       Выходит из ближайшего цикла или switch — break;
1104     Ветка EPreshaderOpcode::Max
1104       Вызывает EvaluateBinaryOpInPlace(Stack, MaxInPlace, Max)
1104       Выходит из ближайшего цикла или switch — break;
1105     Ветка EPreshaderOpcode::Clamp
1105       Вызывает EvaluateTernaryOp(Stack, Clamp)
1105       Выходит из ближайшего цикла или switch — break;
1106     Ветка EPreshaderOpcode::Dot
1106       Вызывает EvaluateBinaryOp(Stack, Dot)
1106       Выходит из ближайшего цикла или switch — break;
1107     Ветка EPreshaderOpcode::Cross
1107       Вызывает EvaluateBinaryOp(Stack, Cross)
1107       Выходит из ближайшего цикла или switch — break;
1108     Ветка EPreshaderOpcode::Neg
1108       Вызывает EvaluateUnaryOpInPlace(Stack, NegInPlace)
1108       Выходит из ближайшего цикла или switch — break;
1109     Ветка EPreshaderOpcode::Sqrt
1109       Вызывает EvaluateUnaryOpInPlace(Stack, SqrtInPlace)
1109       Выходит из ближайшего цикла или switch — break;
1110     Ветка EPreshaderOpcode::Rcp
1110       Вызывает EvaluateUnaryOpInPlace(Stack, RcpInPlace)
1110       Выходит из ближайшего цикла или switch — break;
1111     Ветка EPreshaderOpcode::Length
1111       Вызывает EvaluateUnaryOp(Stack, [](const FValue& Value) { return Sqrt(Dot(Value, Value)); })
1111       Выходит из ближайшего цикла или switch — break;
1112     Ветка EPreshaderOpcode::Normalize
1112       Вызывает EvaluateUnaryOpInPlace(Stack, NormalizeInPlace)
1112       Выходит из ближайшего цикла или switch — break;
1113     Ветка EPreshaderOpcode::Sin
1113       Вызывает EvaluateUnaryOpInPlace(Stack, SinInPlace)
1113       Выходит из ближайшего цикла или switch — break;
1114     Ветка EPreshaderOpcode::Cos
1114       Вызывает EvaluateUnaryOpInPlace(Stack, CosInPlace)
1114       Выходит из ближайшего цикла или switch — break;
1115     Ветка EPreshaderOpcode::Tan
1115       Вызывает EvaluateUnaryOpInPlace(Stack, TanInPlace)
1115       Выходит из ближайшего цикла или switch — break;
1116     Ветка EPreshaderOpcode::Asin
1116       Вызывает EvaluateUnaryOpInPlace(Stack, AsinInPlace)
1116       Выходит из ближайшего цикла или switch — break;
1116       Операция — ;
1117     Ветка EPreshaderOpcode::Acos
1117       Вызывает EvaluateUnaryOpInPlace(Stack, AcosInPlace)
1117       Выходит из ближайшего цикла или switch — break;
1118     Ветка EPreshaderOpcode::Atan
1118       Вызывает EvaluateUnaryOpInPlace(Stack, AtanInPlace)
1118       Выходит из ближайшего цикла или switch — break;
1119     Ветка EPreshaderOpcode::Atan2
1119       Вызывает EvaluateBinaryOpInPlace(Stack, Atan2InPlace, Atan2)
1119       Выходит из ближайшего цикла или switch — break;
1120     Ветка EPreshaderOpcode::Abs
1120       Вызывает EvaluateUnaryOpInPlace(Stack, AbsInPlace)
1120       Выходит из ближайшего цикла или switch — break;
1121     Ветка EPreshaderOpcode::Saturate
1121       Вызывает EvaluateUnaryOpInPlace(Stack, SaturateInPlace)
1121       Выходит из ближайшего цикла или switch — break;
1122     Ветка EPreshaderOpcode::Floor
1122       Вызывает EvaluateUnaryOpInPlace(Stack, FloorInPlace)
1122       Выходит из ближайшего цикла или switch — break;
1123     Ветка EPreshaderOpcode::Ceil
1123       Вызывает EvaluateUnaryOpInPlace(Stack, CeilInPlace)
1123       Выходит из ближайшего цикла или switch — break;
1124     Ветка EPreshaderOpcode::Round
1124       Вызывает EvaluateUnaryOpInPlace(Stack, RoundInPlace)
1124       Выходит из ближайшего цикла или switch — break;
1125     Ветка EPreshaderOpcode::Trunc
1125       Вызывает EvaluateUnaryOpInPlace(Stack, TruncInPlace)
1125       Выходит из ближайшего цикла или switch — break;
1126     Ветка EPreshaderOpcode::Sign
1126       Вызывает EvaluateUnaryOpInPlace(Stack, SignInPlace)
1126       Выходит из ближайшего цикла или switch — break;
1127     Ветка EPreshaderOpcode::Frac
1127       Вызывает EvaluateUnaryOpInPlace(Stack, FracInPlace)
1127       Выходит из ближайшего цикла или switch — break;
1128     Ветка EPreshaderOpcode::Fractional
1128       Вызывает EvaluateUnaryOpInPlace(Stack, FractionalInPlace)
1128       Выходит из ближайшего цикла или switch — break;
1129     Ветка EPreshaderOpcode::Exp
1129       Вызывает EvaluateUnaryOpInPlace(Stack, ExpInPlace)
1129       Выходит из ближайшего цикла или switch — break;
1130     Ветка EPreshaderOpcode::Exp2
1130       Вызывает EvaluateUnaryOpInPlace(Stack, Exp2InPlace)
1130       Выходит из ближайшего цикла или switch — break;
1131     Ветка EPreshaderOpcode::Log
1131       Вызывает EvaluateUnaryOpInPlace(Stack, LogInPlace)
1131       Выходит из ближайшего цикла или switch — break;
1132     Ветка EPreshaderOpcode::Log2
1132       Вызывает EvaluateUnaryOpInPlace(Stack, Log2InPlace)
1132       Выходит из ближайшего цикла или switch — break;
1133     Ветка EPreshaderOpcode::Log10
1133       Вызывает EvaluateUnaryOpInPlace(Stack, Log10InPlace)
1133       Выходит из ближайшего цикла или switch — break;
1134     Ветка EPreshaderOpcode::ComponentSwizzle
1134       Вызывает EvaluateComponentSwizzle(Stack, Data)
1134       Выходит из ближайшего цикла или switch — break;
1135     Ветка EPreshaderOpcode::AppendVector
1135       Вызывает EvaluateBinaryOpInPlace(Stack, AppendInPlace, Append)
1135       Выходит из ближайшего цикла или switch — break;
1136     Ветка EPreshaderOpcode::TextureSize
1136       Вызывает EvaluateTextureSize(Context, Stack, Data)
1136       Выходит из ближайшего цикла или switch — break;
1137     Ветка EPreshaderOpcode::TexelSize
1137       Вызывает EvaluateTexelSize(Context, Stack, Data)
1137       Выходит из ближайшего цикла или switch — break;
1138     Ветка EPreshaderOpcode::ExternalTextureCoordinateScaleRotation
1138       Вызывает EvaluateExternalTextureCoordinateScaleRotation(Context, Stack, Data)
1138       Выходит из ближайшего цикла или switch — break;
1139     Ветка EPreshaderOpcode::ExternalTextureCoordinateOffset
1139       Вызывает EvaluateExternalTextureCoordinateOffset(Context, Stack, Data)
1139       Выходит из ближайшего цикла или switch — break;
1140     Ветка EPreshaderOpcode::RuntimeVirtualTextureUniform
1140       Вызывает EvaluateRuntimeVirtualTextureUniform(Context, Stack, Data)
1140       Выходит из ближайшего цикла или switch — break;
1141     Ветка EPreshaderOpcode::SparseVolumeTextureUniform
1141       Вызывает EvaluateSparseTextureUniform(Context, Stack, Data)
1141       Выходит из ближайшего цикла или switch — break;
1142     Ветка default
1143       Вызывает UE_LOGF(LogMaterial, Fatal, "Unknown preshader opcode %d", (uint8)Opcode)
1144       Выходит из ближайшего цикла или switch — break;
1147 Вызывает check(Data.Ptr == DataEnd)
1149 Объявляет — FPreshaderValue Result;
1150 Вызывает Stack.PopResult(Result)
1151 Возвращает Result
```

<a id="sym-1349636"></a>

## UE::Shader::EvaluatePreshader::__anon315bdcfc0202

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 1111 · function

```
UE::Shader::EvaluatePreshader::__anon315bdcfc0202(const FValue& Value)
```

Лямбда AST · строки 1111–1111

```
1111 Захват лямбды — []
1111 Возвращает Sqrt(Dot(Value, Value))
```

<a id="sym-1349637"></a>

## UE::Shader::EvaluatePreshaderDebug

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 1163 · function

```
void UE::Shader::EvaluatePreshaderDebug(const FUniformExpressionSet * UniformExpressionSet,const FMaterialRenderContext & Context,FPreshaderDebugStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

AST · строки 1163–1235

```
1165 Объявляет — uint8 const* const DataEnd = Data.EndPtr;
1167 Вызывает Stack.Reset()
1168 Цикл с условием — while (Data.Ptr < DataEnd)
1170   Объявляет — const EPreshaderOpcode Opcode = (EPreshaderOpcode)ReadPreshaderValue<uint8>(Data);
1171   Выбор ветви — switch (Opcode)
1173     Ветка EPreshaderOpcode::ConstantZero
1173       Вызывает EvaluateConstantZero(Stack, Data)
1173       Выходит из ближайшего цикла или switch — break;
1174     Ветка EPreshaderOpcode::Constant
1174       Вызывает EvaluateConstant(Stack, Data)
1174       Выходит из ближайшего цикла или switch — break;
1175     Ветка EPreshaderOpcode::Parameter
1176       Вызывает EvaluateParameter(Stack, UniformExpressionSet, ReadPreshaderValue<uint16>(Data), Context)
1177       Выходит из ближайшего цикла или switch — break;
1178     Ветка EPreshaderOpcode::PushValue
1178       Вызывает EvaluatePushValue(Stack, Data)
1178       Выходит из ближайшего цикла или switch — break;
1179     Ветка EPreshaderOpcode::Assign
1179       Вызывает EvaluateAssign(Stack)
1179       Выходит из ближайшего цикла или switch — break;
1180     Ветка EPreshaderOpcode::Add
1180       Вызывает EvaluateBinaryOpInPlace(Stack, AddInPlace, Add)
1180       Выходит из ближайшего цикла или switch — break;
1181     Ветка EPreshaderOpcode::Sub
1181       Вызывает EvaluateBinaryOpInPlace(Stack, SubInPlace, Sub)
1181       Выходит из ближайшего цикла или switch — break;
1182     Ветка EPreshaderOpcode::Mul
1182       Вызывает EvaluateBinaryOpInPlace(Stack, MulInPlace, Mul)
1182       Выходит из ближайшего цикла или switch — break;
1183     Ветка EPreshaderOpcode::Div
1183       Вызывает EvaluateBinaryOpInPlace(Stack, DivInPlace, Div)
1183       Выходит из ближайшего цикла или switch — break;
1184     Ветка EPreshaderOpcode::Less
1184       Вызывает EvaluateBinaryOp(Stack, Less)
1184       Выходит из ближайшего цикла или switch — break;
1185     Ветка EPreshaderOpcode::Greater
1185       Вызывает EvaluateBinaryOp(Stack, Greater)
1185       Выходит из ближайшего цикла или switch — break;
1186     Ветка EPreshaderOpcode::LessEqual
1186       Вызывает EvaluateBinaryOp(Stack, LessEqual)
1186       Выходит из ближайшего цикла или switch — break;
1187     Ветка EPreshaderOpcode::GreaterEqual
1187       Вызывает EvaluateBinaryOp(Stack, GreaterEqual)
1187       Выходит из ближайшего цикла или switch — break;
1188     Ветка EPreshaderOpcode::Fmod
1188       Вызывает EvaluateBinaryOpInPlace(Stack, FmodInPlace, Fmod)
1188       Выходит из ближайшего цикла или switch — break;
1189     Ветка EPreshaderOpcode::Modulo
1189       Вызывает EvaluateBinaryOpInPlace(Stack, ModuloInPlace, Modulo)
1189       Выходит из ближайшего цикла или switch — break;
1190     Ветка EPreshaderOpcode::Min
1190       Вызывает EvaluateBinaryOpInPlace(Stack, MinInPlace, Min)
1190       Выходит из ближайшего цикла или switch — break;
1191     Ветка EPreshaderOpcode::Max
1191       Вызывает EvaluateBinaryOpInPlace(Stack, MaxInPlace, Max)
1191       Выходит из ближайшего цикла или switch — break;
1192     Ветка EPreshaderOpcode::Clamp
1192       Вызывает EvaluateTernaryOp(Stack, Clamp)
1192       Выходит из ближайшего цикла или switch — break;
1193     Ветка EPreshaderOpcode::Dot
1193       Вызывает EvaluateBinaryOp(Stack, Dot)
1193       Выходит из ближайшего цикла или switch — break;
1194     Ветка EPreshaderOpcode::Cross
1194       Вызывает EvaluateBinaryOp(Stack, Cross)
1194       Выходит из ближайшего цикла или switch — break;
1195     Ветка EPreshaderOpcode::Neg
1195       Вызывает EvaluateUnaryOpInPlace(Stack, NegInPlace)
1195       Выходит из ближайшего цикла или switch — break;
1196     Ветка EPreshaderOpcode::Sqrt
1196       Вызывает EvaluateUnaryOpInPlace(Stack, SqrtInPlace)
1196       Выходит из ближайшего цикла или switch — break;
1197     Ветка EPreshaderOpcode::Rcp
1197       Вызывает EvaluateUnaryOpInPlace(Stack, RcpInPlace)
1197       Выходит из ближайшего цикла или switch — break;
1198     Ветка EPreshaderOpcode::Length
1198       Вызывает EvaluateUnaryOp(Stack, [](const FValue& Value) { return Sqrt(Dot(Value, Value)); })
1198       Выходит из ближайшего цикла или switch — break;
1199     Ветка EPreshaderOpcode::Normalize
1199       Вызывает EvaluateUnaryOpInPlace(Stack, NormalizeInPlace)
1199       Выходит из ближайшего цикла или switch — break;
1200     Ветка EPreshaderOpcode::Sin
1200       Вызывает EvaluateUnaryOpInPlace(Stack, SinInPlace)
1200       Выходит из ближайшего цикла или switch — break;
1201     Ветка EPreshaderOpcode::Cos
1201       Вызывает EvaluateUnaryOpInPlace(Stack, CosInPlace)
1201       Выходит из ближайшего цикла или switch — break;
1202     Ветка EPreshaderOpcode::Tan
1202       Вызывает EvaluateUnaryOpInPlace(Stack, TanInPlace)
1202       Выходит из ближайшего цикла или switch — break;
1203     Ветка EPreshaderOpcode::Asin
1203       Вызывает EvaluateUnaryOpInPlace(Stack, AsinInPlace)
1203       Выходит из ближайшего цикла или switch — break;
1203       Операция — ;
1204     Ветка EPreshaderOpcode::Acos
1204       Вызывает EvaluateUnaryOpInPlace(Stack, AcosInPlace)
1204       Выходит из ближайшего цикла или switch — break;
1205     Ветка EPreshaderOpcode::Atan
1205       Вызывает EvaluateUnaryOpInPlace(Stack, AtanInPlace)
1205       Выходит из ближайшего цикла или switch — break;
1206     Ветка EPreshaderOpcode::Atan2
1206       Вызывает EvaluateBinaryOpInPlace(Stack, Atan2InPlace, Atan2)
1206       Выходит из ближайшего цикла или switch — break;
1207     Ветка EPreshaderOpcode::Abs
1207       Вызывает EvaluateUnaryOpInPlace(Stack, AbsInPlace)
1207       Выходит из ближайшего цикла или switch — break;
1208     Ветка EPreshaderOpcode::Saturate
1208       Вызывает EvaluateUnaryOpInPlace(Stack, SaturateInPlace)
1208       Выходит из ближайшего цикла или switch — break;
1209     Ветка EPreshaderOpcode::Floor
1209       Вызывает EvaluateUnaryOpInPlace(Stack, FloorInPlace)
1209       Выходит из ближайшего цикла или switch — break;
1210     Ветка EPreshaderOpcode::Ceil
1210       Вызывает EvaluateUnaryOpInPlace(Stack, CeilInPlace)
1210       Выходит из ближайшего цикла или switch — break;
1211     Ветка EPreshaderOpcode::Round
1211       Вызывает EvaluateUnaryOpInPlace(Stack, RoundInPlace)
1211       Выходит из ближайшего цикла или switch — break;
1212     Ветка EPreshaderOpcode::Trunc
1212       Вызывает EvaluateUnaryOpInPlace(Stack, TruncInPlace)
1212       Выходит из ближайшего цикла или switch — break;
1213     Ветка EPreshaderOpcode::Sign
1213       Вызывает EvaluateUnaryOpInPlace(Stack, SignInPlace)
1213       Выходит из ближайшего цикла или switch — break;
1214     Ветка EPreshaderOpcode::Frac
1214       Вызывает EvaluateUnaryOpInPlace(Stack, FracInPlace)
1214       Выходит из ближайшего цикла или switch — break;
1215     Ветка EPreshaderOpcode::Fractional
1215       Вызывает EvaluateUnaryOpInPlace(Stack, FractionalInPlace)
1215       Выходит из ближайшего цикла или switch — break;
1216     Ветка EPreshaderOpcode::Exp
1216       Вызывает EvaluateUnaryOpInPlace(Stack, ExpInPlace)
1216       Выходит из ближайшего цикла или switch — break;
1217     Ветка EPreshaderOpcode::Exp2
1217       Вызывает EvaluateUnaryOpInPlace(Stack, Exp2InPlace)
1217       Выходит из ближайшего цикла или switch — break;
1218     Ветка EPreshaderOpcode::Log
1218       Вызывает EvaluateUnaryOpInPlace(Stack, LogInPlace)
1218       Выходит из ближайшего цикла или switch — break;
1219     Ветка EPreshaderOpcode::Log2
1219       Вызывает EvaluateUnaryOpInPlace(Stack, Log2InPlace)
1219       Выходит из ближайшего цикла или switch — break;
1220     Ветка EPreshaderOpcode::Log10
1220       Вызывает EvaluateUnaryOpInPlace(Stack, Log10InPlace)
1220       Выходит из ближайшего цикла или switch — break;
1221     Ветка EPreshaderOpcode::ComponentSwizzle
1221       Вызывает EvaluateComponentSwizzle(Stack, Data)
1221       Выходит из ближайшего цикла или switch — break;
1222     Ветка EPreshaderOpcode::AppendVector
1222       Вызывает EvaluateBinaryOpInPlace(Stack, AppendInPlace, Append)
1222       Выходит из ближайшего цикла или switch — break;
1223     Ветка EPreshaderOpcode::TextureSize
1223       Вызывает EvaluateTextureSize(Context, Stack, Data)
1223       Выходит из ближайшего цикла или switch — break;
1224     Ветка EPreshaderOpcode::TexelSize
1224       Вызывает EvaluateTexelSize(Context, Stack, Data)
1224       Выходит из ближайшего цикла или switch — break;
1225     Ветка EPreshaderOpcode::ExternalTextureCoordinateScaleRotation
1225       Вызывает EvaluateExternalTextureCoordinateScaleRotation(Context, Stack, Data)
1225       Выходит из ближайшего цикла или switch — break;
1226     Ветка EPreshaderOpcode::ExternalTextureCoordinateOffset
1226       Вызывает EvaluateExternalTextureCoordinateOffset(Context, Stack, Data)
1226       Выходит из ближайшего цикла или switch — break;
1227     Ветка EPreshaderOpcode::RuntimeVirtualTextureUniform
1227       Вызывает EvaluateRuntimeVirtualTextureUniform(Context, Stack, Data)
1227       Выходит из ближайшего цикла или switch — break;
1228     Ветка EPreshaderOpcode::SparseVolumeTextureUniform
1228       Вызывает EvaluateSparseTextureUniform(Context, Stack, Data)
1228       Выходит из ближайшего цикла или switch — break;
1229     Ветка default
1230       Вызывает UE_LOGF(LogMaterial, Fatal, "Unknown preshader opcode %d", (uint8)Opcode)
1231       Выходит из ближайшего цикла или switch — break;
1234 Вызывает check(Data.Ptr == DataEnd)
```

<a id="sym-1349638"></a>

## UE::Shader::EvaluatePreshaderDebug::__anon315bdcfc0302

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 1198 · function

```
UE::Shader::EvaluatePreshaderDebug::__anon315bdcfc0302(const FValue& Value)
```

Лямбда AST · строки 1198–1198

```
1198 Захват лямбды — []
1198 Возвращает Sqrt(Dot(Value, Value))
```

<a id="sym-1349639"></a>

## UE::Shader::PreshaderGenerateDebugString

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 1243 · function

```
FString UE::Shader::PreshaderGenerateDebugString(const FUniformExpressionSet & UniformExpressionSet,const FMaterialRenderContext & Context,FPreshaderDataContext & RESTRICT Data,TMap<FString,uint32> * ParameterReferences)
```

AST · строки 1243–1250

```
1245 Объявляет — FPreshaderDebugStack Stack;
1246 Записывает в Stack.ParameterReferences значение ParameterReferences
1247 Вызывает EvaluatePreshaderDebug(&UniformExpressionSet, Context, Stack, Data)
1249 Возвращает Stack.Elements.Pop().Text
```

<a id="sym-1349640"></a>

## UE::Shader::PreshaderComputeDebugStats

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 1252 · function

```
void UE::Shader::PreshaderComputeDebugStats(const FUniformExpressionSet & UniformExpressionSet,const FMaterialRenderContext & Context,FPreshaderDataContext & RESTRICT Data,uint32 & TotalParameters,uint32 & TotalOps)
```

AST · строки 1252–1260

```
1254 Объявляет — FPreshaderDebugStack Stack;
1255 Записывает в Stack.bGenerateString значение false
1256 Вызывает EvaluatePreshaderDebug(&UniformExpressionSet, Context, Stack, Data)
1258 Обновляет TotalParameters операцией += с Stack.ParameterCount
1259 Обновляет TotalOps операцией += с Stack.OpCount
```

<a id="sym-1349641"></a>

## UE::Shader::FPreshaderData::Evaluate

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 1262 · function

```
FPreshaderValue UE::Shader::FPreshaderData::Evaluate(FUniformExpressionSet * UniformExpressionSet,const struct FMaterialRenderContext & Context,FPreshaderStack & Stack) const
```

AST · строки 1262–1266

```
1264 Объявляет — FPreshaderDataContext PreshaderContext(*this);
1265 Возвращает EvaluatePreshader(UniformExpressionSet, Context, Stack, PreshaderContext)
```

<a id="sym-1349642"></a>

## UE::Shader::FPreshaderData::EvaluateConstant

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 1268 · function

```
FPreshaderValue UE::Shader::FPreshaderData::EvaluateConstant(const FMaterial & Material,FPreshaderStack & Stack) const
```

AST · строки 1268–1272

```
1270 Объявляет — FPreshaderDataContext PreshaderContext(*this);
1271 Возвращает EvaluatePreshader(nullptr, FMaterialRenderContext(nullptr, Material, nullptr), Stack, PreshaderContext)
```

<a id="sym-1349643"></a>

## UE::Shader::FPreshaderData::AppendHash

Source/Runtime/Engine/Private/Shader/Preshader.cpp, строка 1274 · function

```
void UE::Shader::FPreshaderData::AppendHash(FXxHash64Builder & OutHasher) const
```

AST · строки 1274–1279

```
1276 Вызывает OutHasher.Update(&bPreshader2, sizeof(bPreshader2))
1277 Вызывает OutHasher.Update(Names.GetData(), Names.Num() * Names.GetTypeSize())
1278 Вызывает OutHasher.Update(Data.GetData(), Data.Num() * Data.GetTypeSize())
```

<a id="sym-1349644"></a>

## UE::Preshader2::GetSafeDivisor

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 80 · function

```
FORCENOINLINE T UE::Preshader2::GetSafeDivisor(T Number)
```

AST · строки 80–87

```
82 Если (FMath::Abs(Number) < (T)UE_DELTA)
84   Возвращает (Number < 0) ? -(T)UE_DELTA : (T)UE_DELTA
86 Возвращает Number
```

<a id="sym-1349645"></a>

## UE::Preshader2::GetSafeDivisor

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 90 · function

```
FORCENOINLINE int32 UE::Preshader2::GetSafeDivisor(int32 Number)
```

AST · строки 90–93

```
92 Возвращает Number != 0 ? Number : 1
```

<a id="sym-1349646"></a>

## UE::Preshader2::FOpAbs::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 95 · function

```
T UE::Preshader2::FOpAbs::Call(T Value)
```

Возвращает результат FMath::Abs с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает FMath::Abs(Value)
```

<a id="sym-1349647"></a>

## UE::Preshader2::FOpACos::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 96 · function

```
T UE::Preshader2::FOpACos::Call(T Value)
```

Возвращает результат FMath::Acos с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает FMath::Acos(Value)
```

<a id="sym-1349648"></a>

## UE::Preshader2::FOpASin::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 97 · function

```
T UE::Preshader2::FOpASin::Call(T Value)
```

Возвращает результат FMath::Asin с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает FMath::Asin(Value)
```

<a id="sym-1349649"></a>

## UE::Preshader2::FOpATan::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 98 · function

```
T UE::Preshader2::FOpATan::Call(T Value)
```

Возвращает результат FMath::Atan с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает FMath::Atan(Value)
```

<a id="sym-1349650"></a>

## UE::Preshader2::FOpCeil::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 99 · function

```
T UE::Preshader2::FOpCeil::Call(T Value)
```

Возвращает результат FMath::CeilToFloat с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает FMath::CeilToFloat(Value)
```

<a id="sym-1349651"></a>

## UE::Preshader2::FOpCos::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 100 · function

```
T UE::Preshader2::FOpCos::Call(T Value)
```

Возвращает результат FMath::Cos с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает FMath::Cos(Value)
```

<a id="sym-1349652"></a>

## UE::Preshader2::FOpExponential::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 101 · function

```
T UE::Preshader2::FOpExponential::Call(T Value)
```

Возвращает результат FMath::Exp с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает FMath::Exp(Value)
```

<a id="sym-1349653"></a>

## UE::Preshader2::FOpExponential2::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 102 · function

```
T UE::Preshader2::FOpExponential2::Call(T Value)
```

Возвращает результат FMath::Exp2 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает FMath::Exp2(Value)
```

<a id="sym-1349654"></a>

## UE::Preshader2::FOpFloor::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 103 · function

```
T UE::Preshader2::FOpFloor::Call(T Value)
```

Возвращает результат FMath::FloorToFloat с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает FMath::FloorToFloat(Value)
```

<a id="sym-1349655"></a>

## UE::Preshader2::FOpFrac::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 104 · function

```
T UE::Preshader2::FOpFrac::Call(T Value)
```

Возвращает результат FMath::Frac с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает FMath::Frac(Value)
```

<a id="sym-1349656"></a>

## UE::Preshader2::FOpFractional::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 105 · function

```
T UE::Preshader2::FOpFractional::Call(T Value)
```

Возвращает результат FMath::Fractional с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает FMath::Fractional(Value)
```

<a id="sym-1349657"></a>

## UE::Preshader2::FOpLogarithm::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 106 · function

```
T UE::Preshader2::FOpLogarithm::Call(T Value)
```

Возвращает результат FMath::Loge с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает FMath::Loge(Value)
```

<a id="sym-1349658"></a>

## UE::Preshader2::FOpLogarithm2::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 107 · function

```
T UE::Preshader2::FOpLogarithm2::Call(T Value)
```

Возвращает результат FMath::Log2 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает FMath::Log2(Value)
```

<a id="sym-1349659"></a>

## UE::Preshader2::FOpLogarithm10::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 108 · function

```
T UE::Preshader2::FOpLogarithm10::Call(T Value)
```

AST · строки 108–112

```
110 Объявляет — static const T LogToLog10 = (T)1.0 / FMath::Loge((T)10);
111 Возвращает FMath::Loge(Value) * LogToLog10
```

<a id="sym-1349660"></a>

## UE::Preshader2::FOpNegate::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 113 · function

```
T UE::Preshader2::FOpNegate::Call(T Value)
```

AST · строки 113–113

```
113 Возвращает -Value
```

<a id="sym-1349661"></a>

## UE::Preshader2::FOpReciprocal::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 114 · function

```
T UE::Preshader2::FOpReciprocal::Call(T Value)
```

AST · строки 114–114

```
114 Возвращает (T)1 / GetSafeDivisor(Value)
```

<a id="sym-1349662"></a>

## UE::Preshader2::FOpRound::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 115 · function

```
T UE::Preshader2::FOpRound::Call(T Value)
```

Возвращает результат FMath::RoundToFloat с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает FMath::RoundToFloat(Value)
```

<a id="sym-1349663"></a>

## UE::Preshader2::FOpSaturate::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 116 · function

```
T UE::Preshader2::FOpSaturate::Call(T Value)
```

AST · строки 116–116

```
116 Возвращает FMath::Clamp(Value, (T)0, (T)1)
```

<a id="sym-1349664"></a>

## UE::Preshader2::FOpSign::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 117 · function

```
T UE::Preshader2::FOpSign::Call(T Value)
```

Возвращает результат FMath::Sign с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает FMath::Sign(Value)
```

<a id="sym-1349665"></a>

## UE::Preshader2::FOpSin::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 118 · function

```
T UE::Preshader2::FOpSin::Call(T Value)
```

Возвращает результат FMath::Sin с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает FMath::Sin(Value)
```

<a id="sym-1349666"></a>

## UE::Preshader2::FOpSqrt::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 119 · function

```
T UE::Preshader2::FOpSqrt::Call(T Value)
```

Возвращает результат FMath::Sqrt с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает FMath::Sqrt(Value)
```

<a id="sym-1349667"></a>

## UE::Preshader2::FOpTan::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 120 · function

```
T UE::Preshader2::FOpTan::Call(T Value)
```

Возвращает результат FMath::Tan с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает FMath::Tan(Value)
```

<a id="sym-1349668"></a>

## UE::Preshader2::FOpTruncate::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 121 · function

```
T UE::Preshader2::FOpTruncate::Call(T Value)
```

Возвращает результат FMath::TruncToFloat с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает FMath::TruncToFloat(Value)
```

<a id="sym-1349669"></a>

## UE::Preshader2::FOpAdd::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 123 · function

```
T UE::Preshader2::FOpAdd::Call(T A,T B)
```

AST · строки 123–123

```
123 Возвращает A + B
```

<a id="sym-1349670"></a>

## UE::Preshader2::FOpSubtract::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 124 · function

```
T UE::Preshader2::FOpSubtract::Call(T A,T B)
```

AST · строки 124–124

```
124 Возвращает A - B
```

<a id="sym-1349671"></a>

## UE::Preshader2::FOpMultiply::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 125 · function

```
T UE::Preshader2::FOpMultiply::Call(T A,T B)
```

AST · строки 125–125

```
125 Возвращает A * B
```

<a id="sym-1349672"></a>

## UE::Preshader2::FOpDivide::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 126 · function

```
T UE::Preshader2::FOpDivide::Call(T A,T B)
```

AST · строки 126–126

```
126 Возвращает A / GetSafeDivisor(B)
```

<a id="sym-1349673"></a>

## UE::Preshader2::FOpMin::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 127 · function

```
T UE::Preshader2::FOpMin::Call(T A,T B)
```

Возвращает результат FMath::Min с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает FMath::Min(A, B)
```

<a id="sym-1349674"></a>

## UE::Preshader2::FOpMax::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 128 · function

```
T UE::Preshader2::FOpMax::Call(T A,T B)
```

Возвращает результат FMath::Max с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает FMath::Max(A, B)
```

<a id="sym-1349675"></a>

## UE::Preshader2::FOpATan2::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 129 · function

```
T UE::Preshader2::FOpATan2::Call(T A,T B)
```

Возвращает результат FMath::Atan2 с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает FMath::Atan2(A, B)
```

<a id="sym-1349676"></a>

## UE::Preshader2::FOpFmod::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 134 · function

```
float UE::Preshader2::FOpFmod::Call(float A,float B)
```

AST · строки 134–134

```
134 Возвращает FMath::Fmod(A, GetSafeDivisor(B))
```

<a id="sym-1349677"></a>

## UE::Preshader2::FOpFmod::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 135 · function

```
double UE::Preshader2::FOpFmod::Call(double A,double B)
```

AST · строки 135–135

```
135 Возвращает FMath::Fmod(A, GetSafeDivisor(B))
```

<a id="sym-1349678"></a>

## UE::Preshader2::FOpFmod::Call

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 136 · function

```
int32 UE::Preshader2::FOpFmod::Call(int32 A,int32 B)
```

AST · строки 136–136

```
136 Возвращает A % GetSafeDivisor(B)
```

<a id="sym-1349679"></a>

## UE::Preshader2::AppendOffset

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 163 · prototype

```
void UE::Preshader2::AppendOffset(TMemoryImageArray<uint8> & Opcodes,uint16 Offset)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349722)

Комментарий исходника

```
Forward declarations.
```

<a id="sym-1349680"></a>

## UE::Preshader2::EnablePreshader2

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 164 · prototype

```
void UE::Preshader2::EnablePreshader2(UE::Shader::FPreshaderData & PreshaderData)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349724)

<a id="sym-1349681"></a>

## UE::Preshader2::AsFloat

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 166 · function

```
float & UE::Preshader2::AsFloat(void * Buffer,int32 Offset,int32 Index)
```

Границы Ctags · строки 166–169

```
168 Возвращает ((float*)Buffer)[Offset + Index]
```

<a id="sym-1349682"></a>

## UE::Preshader2::AsDouble

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 171 · function

```
double & UE::Preshader2::AsDouble(void * Buffer,int32 Offset,int32 Index)
```

Границы Ctags · строки 171–175

```
174 Возвращает (double&)((int32*)Buffer)[Offset + Index*2]
```

<a id="sym-1349683"></a>

## UE::Preshader2::AsInt

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 177 · function

```
int32 & UE::Preshader2::AsInt(void * Buffer,int32 Offset,int32 Index)
```

Границы Ctags · строки 177–180

```
179 Возвращает ((int32*)Buffer)[Offset + Index]
```

<a id="sym-1349684"></a>

## UE::Preshader2::FetchOffset

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 182 · function

```
uint16 UE::Preshader2::FetchOffset(const uint8 * Ptr)
```

AST · строки 182–185

```
184 Возвращает (uint16)Ptr[0] | ((uint16)Ptr[1] << 8)
```

<a id="sym-1349685"></a>

## UE::Preshader2::FetchDataValue

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 189 · function

```
void UE::Preshader2::FetchDataValue(const uint8 * & OpcodePtr,T & Value)
```

AST · строки 189–193

```
191 Вызывает FMemory::Memcpy(&Value, OpcodePtr, sizeof(T))
192 Обновляет OpcodePtr операцией += с sizeof(T)
```

<a id="sym-1349686"></a>

## UE::Preshader2::BoundsCheck

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 196 · function

```
void UE::Preshader2::BoundsCheck(TArrayView<float> Buffer,int32 Offset,int32 Dimension,bool bDouble=false)
```

AST · строки 196–203

```
198 Если (bDouble)
200   Обновляет Dimension операцией *= с 2
202 Вызывает check(Offset + Dimension <= Buffer.Num())
```

<a id="sym-1349687"></a>

## UE::Preshader2::BoundsCheck

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 205 · function

```
void UE::Preshader2::BoundsCheck(TArrayView<float> Buffer,int32 ResultOffset,int32 AOffset,int32 Dimension,bool bDouble=false)
```

AST · строки 205–212

```
207 Если (bDouble)
209   Обновляет Dimension операцией *= с 2
211 Вызывает check(FMath::Max(AOffset, ResultOffset) + Dimension <= Buffer.Num())
```

<a id="sym-1349688"></a>

## UE::Preshader2::BoundsCheck

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 214 · function

```
void UE::Preshader2::BoundsCheck(TArrayView<float> Buffer,int32 ResultOffset,int32 AOffset,int32 BOffset,int32 Dimension,bool bAScalar,bool bBScalar,bool bDouble=false)
```

AST · строки 214–221

```
216 Если (bDouble)
218   Обновляет Dimension операцией *= с 2
220 Вызывает check(FMath::Max3(ResultOffset + Dimension, AOffset + (bAScalar ? 1 : Dimension), BOffset + (bBScalar ? 1 : Dimension)) <= Buffer.Num())
```

<a id="sym-1349689"></a>

## UE::Preshader2::UnaryEvaluate

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 225 · function

```
void UE::Preshader2::UnaryEvaluate(TArrayView<float> Buffer,EPreshader2Type & Type,int32 Dimension,int32 ResultOffset,int32 AOffset)
```

AST · строки 225–286

```
229 Объявляет — int32 LocalDimension = Dimension & 0x7;
230 Объявляет — float* BufferData = Buffer.GetData();
232 Если (LIKELY(Type == EPreshader2Type::Float))
234   Вызывает BoundsCheck(Buffer, ResultOffset, AOffset, LocalDimension)
237   Объявляет — float A = TOp::Call(AsFloat(BufferData, AOffset, 0));
238   Если (LocalDimension >= 3)
240     Объявляет — float B = TOp::Call(AsFloat(BufferData, AOffset, 1));
241     Объявляет — float C = TOp::Call(AsFloat(BufferData, AOffset, 2));
242     Если (LocalDimension == 4)
244       Записывает в AsFloat(BufferData, ResultOffset, 3) значение TOp::Call(AsFloat(BufferData, AOffset, 3))
246     Записывает в AsFloat(BufferData, ResultOffset, 1) значение B
247     Записывает в AsFloat(BufferData, ResultOffset, 2) значение C
249   Иначе
249     Если (LocalDimension == 2)
251       Записывает в AsFloat(BufferData, ResultOffset, 1) значение TOp::Call(AsFloat(BufferData, AOffset, 1))
253   Записывает в AsFloat(BufferData, ResultOffset, 0) значение A
255 Иначе
255   Если (!bAllowInt || Type == EPreshader2Type::Double)
257     Вызывает BoundsCheck(Buffer, ResultOffset, AOffset, LocalDimension, /*bDouble=*/ true)
259     Объявляет — double A = TOp::Call(AsDouble(BufferData, AOffset, 0));
260     Если (LocalDimension >= 3)
262       Объявляет — double B = TOp::Call(AsDouble(BufferData, AOffset, 1));
263       Объявляет — double C = TOp::Call(AsDouble(BufferData, AOffset, 2));
264       Если (LocalDimension == 4)
266         Записывает в AsDouble(BufferData, ResultOffset, 3) значение TOp::Call(AsDouble(BufferData, AOffset, 3))
268       Записывает в AsDouble(BufferData, ResultOffset, 1) значение B
269       Записывает в AsDouble(BufferData, ResultOffset, 2) значение C
271     Иначе
271       Если (LocalDimension == 2)
273         Записывает в AsDouble(BufferData, ResultOffset, 1) значение TOp::Call(AsDouble(BufferData, AOffset, 1))
275     Записывает в AsDouble(BufferData, ResultOffset, 0) значение A
277   Иначе
277     Если (bAllowInt)
279       Вызывает BoundsCheck(Buffer, ResultOffset, AOffset, LocalDimension)
281       Цикл — for (int32 Index = 0; Index < LocalDimension; ++Index)
283         Записывает в AsInt(BufferData, ResultOffset, Index) значение TOp::Call(AsInt(BufferData, AOffset, Index))
```

<a id="sym-1349690"></a>

## UE::Preshader2::UnaryEvaluate

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 290 · function

```
void UE::Preshader2::UnaryEvaluate(TArrayView<float> Buffer,EPreshader2Type & Type,int32 Dimension,int32 ResultOffset,int32 AOffset)
```

AST · строки 290–335

```
294 Объявляет — int32 LocalDimension = Dimension & 0x7;
295 Объявляет — float* BufferData = Buffer.GetData();
297 Если (LIKELY(Type == EPreshader2Type::Float))
299   Вызывает BoundsCheck(Buffer, ResultOffset, AOffset, LocalDimension)
301   Объявляет — float MagnitudeScale = 0.0f;
302   Цикл — for (int32 Index = 0; Index < LocalDimension; ++Index)
304     Обновляет MagnitudeScale операцией += с FMath::Square(AsFloat(BufferData, AOffset, Index))
306   Записывает в MagnitudeScale значение FMath::InvSqrt(FMath::Max(MagnitudeScale, (float)UE_DELTA))
308   Цикл — for (int32 Index = 0; Index < LocalDimension; ++Index)
310     Записывает в AsFloat(BufferData, ResultOffset, Index) значение AsFloat(BufferData, AOffset, Index) * MagnitudeScale
313 Иначе
316   Вызывает BoundsCheck(Buffer, ResultOffset, LocalDimension)
317   Вызывает BoundsCheck(Buffer, AOffset, LocalDimension, /*bDouble=*/ true)
320   Объявляет — double MagnitudeScale = 0.0f;
321   Цикл — for (int32 Index = 0; Index < LocalDimension; ++Index)
323     Обновляет MagnitudeScale операцией += с FMath::Square(AsDouble(BufferData, AOffset, Index))
325   Записывает в MagnitudeScale значение FMath::InvSqrt(FMath::Max(MagnitudeScale, (double)UE_DELTA))
327   Цикл — for (int32 Index = 0; Index < LocalDimension; ++Index)
329     Записывает в AsFloat(BufferData, ResultOffset, Index) значение (float)(AsDouble(BufferData, AOffset, Index) * MagnitudeScale)
333   Записывает в Type значение EPreshader2Type::Float
```

<a id="sym-1349691"></a>

## UE::Preshader2::UnaryEvaluate

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 339 · function

```
void UE::Preshader2::UnaryEvaluate(TArrayView<float> Buffer,EPreshader2Type & Type,int32 Dimension,int32 ResultOffset,int32 AOffset)
```

AST · строки 339–453

```
343 Объявляет — int32 LocalDimension = Dimension & 0x7;
344 Объявляет — float* BufferData = Buffer.GetData();
347 Объявляет — EPreshader2Type DestType = EPreshader2Type((Dimension >> 4) & 0x3);
349 Если (DestType == EPreshader2Type::Float)
351   Если (Type == EPreshader2Type::Double)
354     Вызывает BoundsCheck(Buffer, ResultOffset, LocalDimension)
355     Вызывает BoundsCheck(Buffer, AOffset, LocalDimension, /*bDouble=*/ true)
357     Цикл — for (int32 Index = 0; Index < LocalDimension; ++Index)
359       Записывает в AsFloat(BufferData, ResultOffset, Index) значение (float)AsDouble(BufferData, AOffset, Index)
362   Иначе
364     Вызывает BoundsCheck(Buffer, ResultOffset, AOffset, LocalDimension)
367     Цикл — for (int32 Index = 0; Index < LocalDimension; ++Index)
369       Записывает в AsFloat(BufferData, ResultOffset, Index) значение (float)AsInt(BufferData, AOffset, Index)
373 Иначе
373   Если (DestType == EPreshader2Type::LWC || DestType == EPreshader2Type::Double)
377     Объявляет — double Temp[4];
378     Если (Type == EPreshader2Type::Float)
380       Вызывает BoundsCheck(Buffer, AOffset, LocalDimension)
382       Цикл — for (int32 Index = 0; Index < LocalDimension; ++Index)
384         Записывает в Temp[Index] значение AsFloat(BufferData, AOffset, Index)
387     Иначе
387       Если (Type == EPreshader2Type::Double)
389         Вызывает BoundsCheck(Buffer, AOffset, LocalDimension, /*bDouble=*/ true)
391         Цикл — for (int32 Index = 0; Index < LocalDimension; ++Index)
393           Записывает в Temp[Index] значение AsDouble(BufferData, AOffset, Index)
396       Иначе
399         Вызывает BoundsCheck(Buffer, AOffset, LocalDimension)
401         Цикл — for (int32 Index = 0; Index < LocalDimension; ++Index)
403           Записывает в Temp[Index] значение AsInt(BufferData, AOffset, Index)
407     Вызывает BoundsCheck(Buffer, ResultOffset, LocalDimension, /*bDouble=*/ true)
409     Если (DestType == EPreshader2Type::LWC)
411       Цикл — for (int32 Index = 0; Index < LocalDimension; ++Index)
413         Объявляет — FLargeWorldRenderScalar LWCValue(Temp[Index]);
414         Записывает в AsFloat(BufferData, ResultOffset, Index*2 + 0) значение LWCValue.GetTile()
415         Записывает в AsFloat(BufferData, ResultOffset, Index*2 + 1) значение LWCValue.GetOffset()
418     Иначе
420       Цикл — for (int32 Index = 0; Index < LocalDimension; ++Index)
422         Записывает в AsDouble(BufferData, ResultOffset, Index) значение Temp[Index]
426   Иначе
426     Если (DestType == EPreshader2Type::Integer)
428       Если (Type == EPreshader2Type::Float)
430         Вызывает BoundsCheck(Buffer, ResultOffset, AOffset, LocalDimension)
432         Цикл — for (int32 Index = 0; Index < LocalDimension; ++Index)
434           Записывает в AsInt(BufferData, ResultOffset, Index) значение (int32)AsFloat(BufferData, AOffset, Index)
437       Иначе
441         Вызывает BoundsCheck(Buffer, ResultOffset, LocalDimension)
442         Вызывает BoundsCheck(Buffer, AOffset, LocalDimension, /*bDouble=*/ true)
444         Цикл — for (int32 Index = 0; Index < LocalDimension; ++Index)
446           Записывает в AsInt(BufferData, ResultOffset, Index) значение (int32)AsDouble(BufferData, AOffset, Index)
452 Записывает в Type значение DestType
```

<a id="sym-1349692"></a>

## UE::Preshader2::UnaryEvaluate

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 456 · function

```
void UE::Preshader2::UnaryEvaluate(const FOpLength &,TArrayView<float> Buffer,EPreshader2Type Type,int32 & Dimension,int32 ResultOffset,int32 AOffset)
```

AST · строки 456–490

```
460 Объявляет — int32 LocalDimension = Dimension & 0x7;
461 Объявляет — float* BufferData = Buffer.GetData();
464 Записывает в Dimension значение 1
466 Если (LIKELY(Type == EPreshader2Type::Float))
468   Вызывает BoundsCheck(Buffer, AOffset, LocalDimension)
469   Вызывает BoundsCheck(Buffer, ResultOffset, 1)
471   Объявляет — float MagnitudeScale = 0.0f;
472   Цикл — for (int32 Index = 0; Index < LocalDimension; ++Index)
474     Обновляет MagnitudeScale операцией += с FMath::Square(AsFloat(BufferData, AOffset, Index))
476   Записывает в AsFloat(BufferData, ResultOffset, 0) значение FMath::Sqrt(MagnitudeScale)
478 Иначе
480   Вызывает BoundsCheck(Buffer, AOffset, LocalDimension, /*bDouble=*/ true)
481   Вызывает BoundsCheck(Buffer, ResultOffset, 1, /*bDouble=*/ true)
483   Объявляет — double MagnitudeScale = 0.0f;
484   Цикл — for (int32 Index = 0; Index < LocalDimension; ++Index)
486     Обновляет MagnitudeScale операцией += с FMath::Square(AsDouble(BufferData, AOffset, Index))
488   Записывает в AsDouble(BufferData, ResultOffset, 0) значение FMath::Sqrt(MagnitudeScale)
```

<a id="sym-1349693"></a>

## UE::Preshader2::BinaryEvaluate

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 495 · function

```
void UE::Preshader2::BinaryEvaluate(TArrayView<float> Buffer,EPreshader2Type Type,int32 Dimension,int32 ResultOffset,int32 AOffset,int32 BOffset,int32 AInc,int32 BInc)
```

AST · строки 495–530

```
497 Объявляет — float* BufferData = Buffer.GetData();
499 Если (LIKELY(Type == EPreshader2Type::Float))
501   Вызывает BoundsCheck(Buffer, ResultOffset, AOffset, BOffset, Dimension, AInc == 0, BInc == 0)
504   Цикл — for (int32 Index = 1; Index < Dimension; ++Index)
506     Записывает в AsFloat(BufferData, ResultOffset, Index) значение TOp::Call(AsFloat(BufferData, AOffset, AInc*Index), AsFloat(BufferData, BOffset, BInc*Index))
508   Записывает в AsFloat(BufferData, ResultOffset, 0) значение TOp::Call(AsFloat(BufferData, AOffset, 0), AsFloat(BufferData, BOffset, 0))
510 Иначе
510   Если (!bAllowInt || Type == EPreshader2Type::Double)
512     Вызывает BoundsCheck(Buffer, ResultOffset, AOffset, BOffset, Dimension, AInc == 0, BInc == 0, /*bDouble=*/ true)
514     Цикл — for (int32 Index = 1; Index < Dimension; ++Index)
516       Записывает в AsDouble(BufferData, ResultOffset, Index) значение TOp::Call(AsDouble(BufferData, AOffset, AInc*Index), AsDouble(BufferData, BOffset, BInc*Index))
518     Записывает в AsDouble(BufferData, ResultOffset, 0) значение TOp::Call(AsDouble(BufferData, AOffset, 0), AsDouble(BufferData, BOffset, 0))
520   Иначе
520     Если (bAllowInt)
522       Вызывает BoundsCheck(Buffer, ResultOffset, AOffset, BOffset, Dimension, AInc == 0, BInc == 0)
524       Цикл — for (int32 Index = 1; Index < Dimension; ++Index)
526         Записывает в AsInt(BufferData, ResultOffset, Index) значение TOp::Call(AsInt(BufferData, AOffset, AInc*Index), AsInt(BufferData, BOffset, BInc*Index))
528       Записывает в AsInt(BufferData, ResultOffset, 0) значение TOp::Call(AsInt(BufferData, AOffset, 0), AsInt(BufferData, BOffset, 0))
```

<a id="sym-1349694"></a>

## UE::Preshader2::BinaryEvaluateConst

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 534 · function

```
void UE::Preshader2::BinaryEvaluateConst(TArrayView<float> Buffer,EPreshader2Type Type,int32 Dimension,int32 ResultOffset,int32 AOffset,const uint8 * & BData,int32 AInc,int32 BInc)
```

AST · строки 534–581

```
536 Объявляет — float* BufferData = Buffer.GetData();
539 Объявляет — double BDataCopy[4];
540 Объявляет — int32 CopyNum = BInc ? Dimension : 1;
541 Объявляет — int32 CopySize = CopyNum * (Type == EPreshader2Type::Double ? 8 : 4);
542 Вызывает FMemory::Memcpy(BDataCopy, BData, CopySize)
545 Обновляет BData операцией += с CopySize
547 Если (LIKELY(Type == EPreshader2Type::Float))
549   Вызывает BoundsCheck(Buffer, AOffset, AInc ? Dimension : 1)
550   Вызывает BoundsCheck(Buffer, ResultOffset, Dimension)
553   Цикл — for (int32 Index = 1; Index < Dimension; ++Index)
555     Записывает в AsFloat(BufferData, ResultOffset, Index) значение TOp::Call(AsFloat(BufferData, AOffset, AInc*Index), AsFloat(BDataCopy, 0, BInc*Index))
557   Записывает в AsFloat(BufferData, ResultOffset, 0) значение TOp::Call(AsFloat(BufferData, AOffset, 0), AsFloat(BDataCopy, 0, 0))
559 Иначе
559   Если (!bAllowInt || Type == EPreshader2Type::Double)
561     Вызывает BoundsCheck(Buffer, AOffset, AInc ? Dimension : 1, /*bDouble=*/ true)
562     Вызывает BoundsCheck(Buffer, ResultOffset, Dimension, /*bDouble=*/ true)
564     Цикл — for (int32 Index = 1; Index < Dimension; ++Index)
566       Записывает в AsDouble(BufferData, ResultOffset, Index) значение TOp::Call(AsDouble(BufferData, AOffset, AInc*Index), AsDouble(BDataCopy, 0, BInc*Index))
568     Записывает в AsDouble(BufferData, ResultOffset, 0) значение TOp::Call(AsDouble(BufferData, AOffset, 0), AsDouble(BDataCopy, 0, 0))
570   Иначе
570     Если (bAllowInt)
572       Вызывает BoundsCheck(Buffer, AOffset, AInc ? Dimension : 1)
573       Вызывает BoundsCheck(Buffer, ResultOffset, Dimension)
575       Цикл — for (int32 Index = 1; Index < Dimension; ++Index)
577         Записывает в AsInt(BufferData, ResultOffset, Index) значение TOp::Call(AsInt(BufferData, AOffset, AInc*Index), AsInt(BDataCopy, 0, BInc*Index))
579       Записывает в AsInt(BufferData, ResultOffset, 0) значение TOp::Call(AsInt(BufferData, AOffset, 0), AsInt(BDataCopy, 0, 0))
```

<a id="sym-1349695"></a>

## UE::Preshader2::CrossCompute

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 584 · function

```
void UE::Preshader2::CrossCompute(T * Result,T * A,T * B,int32 AInc,int32 BInc)
```

AST · строки 584–593

```
586 Объявляет — T Temp[3];
587 Записывает в Temp[0] значение A[1*AInc] * B[2*BInc] - A[2*AInc] * B[1*BInc]
588 Записывает в Temp[1] значение A[2*AInc] * B[0*BInc] - A[0*AInc] * B[2*BInc]
589 Записывает в Temp[2] значение A[0*AInc] * B[1*BInc] - A[1*AInc] * B[0*BInc]
590 Записывает в Result[0] значение Temp[0]
591 Записывает в Result[1] значение Temp[1]
592 Записывает в Result[2] значение Temp[2]
```

<a id="sym-1349696"></a>

## UE::Preshader2::BinaryEvaluate

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 596 · function

```
void UE::Preshader2::BinaryEvaluate(const FOpCross &,TArrayView<float> Buffer,EPreshader2Type Type,int32 Dimension,int32 ResultOffset,int32 AOffset,int32 BOffset,int32 AInc,int32 BInc)
```

AST · строки 596–616

```
598 Объявляет — float* BufferData = Buffer.GetData();
601 Если (LIKELY(Type == EPreshader2Type::Float))
603   Вызывает BoundsCheck(Buffer, ResultOffset, AOffset, BOffset, 3, AInc == 0, BInc == 0)
604   Вызывает CrossCompute(&AsFloat(BufferData, ResultOffset, 0), &AsFloat(BufferData, AOffset, 0), &AsFloat(BufferData, BOffset, 0), AInc, BInc)
606 Иначе
606   Если (Type == EPreshader2Type::Double)
608     Вызывает BoundsCheck(Buffer, ResultOffset, AOffset, BOffset, 3, AInc == 0, BInc == 0, /*bDouble=*/ true)
609     Вызывает CrossCompute(&AsDouble(BufferData, ResultOffset, 0), &AsDouble(BufferData, AOffset, 0), &AsDouble(BufferData, BOffset, 0), AInc, BInc)
611   Иначе
613     Вызывает BoundsCheck(Buffer, ResultOffset, AOffset, BOffset, 3, AInc == 0, BInc == 0)
614     Вызывает CrossCompute(&AsInt(BufferData, ResultOffset, 0), &AsInt(BufferData, AOffset, 0), &AsInt(BufferData, BOffset, 0), AInc, BInc)
```

<a id="sym-1349697"></a>

## UE::Preshader2::BinaryEvaluate

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 619 · function

```
void UE::Preshader2::BinaryEvaluate(const FOpDot &,TArrayView<float> Buffer,EPreshader2Type Type,int32 & Dimension,int32 ResultOffset,int32 AOffset,int32 BOffset,int32 AInc,int32 BInc)
```

AST · строки 619–652

```
621 Объявляет — float* BufferData = Buffer.GetData();
623 Если (LIKELY(Type == EPreshader2Type::Float))
625   Вызывает BoundsCheck(Buffer, AOffset, AInc ? Dimension : 1)
626   Вызывает BoundsCheck(Buffer, BOffset, BInc ? Dimension : 1)
627   Вызывает BoundsCheck(Buffer, ResultOffset, 1)
629   Объявляет — float DotSum = 0.0f;
630   Цикл — for (int32 Index = 0; Index < Dimension; ++Index)
632     Обновляет DotSum операцией += с AsFloat(BufferData, AOffset, AInc*Index) * AsFloat(BufferData, BOffset, BInc*Index)
634   Записывает в AsFloat(BufferData, ResultOffset, 0) значение DotSum
636 Иначе
638   Вызывает BoundsCheck(Buffer, AOffset, AInc ? Dimension : 1, /*bDouble=*/ true)
639   Вызывает BoundsCheck(Buffer, BOffset, BInc ? Dimension : 1, /*bDouble=*/ true)
640   Вызывает BoundsCheck(Buffer, ResultOffset, 1, /*bDouble=*/ true)
642   Объявляет — double DotSum = 0.0;
643   Цикл — for (int32 Index = 0; Index < Dimension; ++Index)
645     Обновляет DotSum операцией += с AsDouble(BufferData, AOffset, AInc*Index) * AsDouble(BufferData, BOffset, BInc*Index)
647   Записывает в AsDouble(BufferData, ResultOffset, 0) значение DotSum
651 Записывает в Dimension значение 1
```

<a id="sym-1349698"></a>

## UE::Preshader2::OpEvaluate

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 655 · function

```
void UE::Preshader2::OpEvaluate(const FOpConstant &,const FMaterialRenderContext * Context,TArrayView<const FScriptName> Names,TArrayView<float> Buffer,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

AST · строки 655–669

```
658 Записывает в ResultOffset значение FetchOffset(OpcodePtr)
659 Записывает в Dimension значение OpcodePtr[2]
660 Записывает в Type значение (EPreshader2Type)(Dimension >> 6)
661 Записывает в Dimension значение Dimension & 0x7
663 Объявляет — const uint8* DataPtr = OpcodePtr + 3;
664 Объявляет — int32 ElementSize = Type == EPreshader2Type::Double ? 8 : 4;
665 Объявляет — int32 CopySize = Dimension * ElementSize;
666 Вызывает FMemory::Memcpy(&Buffer[ResultOffset], DataPtr, CopySize)
668 Записывает в OpcodePtr значение DataPtr + CopySize
```

<a id="sym-1349699"></a>

## UE::Preshader2::OpFixup

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 671 · function

```
void UE::Preshader2::OpFixup(const FOpConstant &,UE::Shader::FPreshaderData & PreshaderOut,TConstArrayView<uint16> Remap,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

AST · строки 671–686

```
674 Записывает в ResultOffset значение Remap[FetchOffset(OpcodePtr)]
675 Записывает в Dimension значение OpcodePtr[2]
676 Записывает в Type значение (EPreshader2Type)(Dimension >> 6)
677 Записывает в Dimension значение Dimension & 0x7
679 Объявляет — const uint8* DataPtr = OpcodePtr + 3;
680 Объявляет — int32 ElementSize = Type == EPreshader2Type::Double ? 8 : 4;
681 Объявляет — int32 CopySize = Dimension * ElementSize;
683 Вызывает EmitConstantOp(PreshaderOut, Type, Dimension, ResultOffset, DataPtr)
685 Записывает в OpcodePtr значение DataPtr + CopySize
```

<a id="sym-1349700"></a>

## UE::Preshader2::OpEvaluate

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 688 · function

```
void UE::Preshader2::OpEvaluate(const FOpMove &,const FMaterialRenderContext * Context,TArrayView<const FScriptName> Names,TArrayView<float> Buffer,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

AST · строки 688–751

```
690 Объявляет — float* BufferData = Buffer.GetData();
692 Объявляет — uint8 CountData = OpcodePtr[0];
693 Записывает в ResultOffset значение FetchOffset(OpcodePtr + 1)
694 Обновляет OpcodePtr операцией += с 3
697 Объявляет — uint8 MoveNum = (CountData & 0x3);
698 Объявляет — uint8 MoveSizes[4] = { ((CountData >> 2) & 0x3), // 2 bit first move size ((CountData >> 4) & 0x3), // 2 bit second move size ((ResultOffset >> 15) & 0x1), // 1 bit third move size 0 // 0 bit implicit fourth move size };
705 Записывает в Type значение (EPreshader2Type)(CountData >> 6)
706 Обновляет ResultOffset операцией &= с 0x7fff
707 Записывает в Dimension значение 0
709 Если (UNLIKELY(Type == EPreshader2Type::Double))
712   Объявляет — double Temp[4];
715   Цикл — for (int32 MoveIndex = 0; MoveIndex <= MoveNum; ++MoveIndex, OpcodePtr += 2)
717     Объявляет — int32 SourceOffset = FetchOffset(OpcodePtr);
718     Вызывает BoundsCheck(Buffer, SourceOffset, MoveSizes[MoveIndex] + 1, /*bDouble=*/ true)
720     Цикл — for (int32 MoveWord = 0; MoveWord <= MoveSizes[MoveIndex]; ++MoveWord)
722       Записывает в Temp[Dimension] значение AsDouble(BufferData, SourceOffset, MoveWord)
723       Операция — Dimension++
727   Вызывает BoundsCheck(Buffer, ResultOffset, Dimension, /*bDouble=*/ true)
728   Вызывает FMemory::Memcpy(BufferData + ResultOffset, Temp, Dimension * sizeof(double))
730 Иначе
733   Объявляет — float Temp[4];
736   Цикл — for (int32 MoveIndex = 0; MoveIndex <= MoveNum; ++MoveIndex, OpcodePtr += 2)
738     Объявляет — int32 SourceOffset = FetchOffset(OpcodePtr);
739     Вызывает BoundsCheck(Buffer, SourceOffset, MoveSizes[MoveIndex] + 1)
741     Цикл — for (int32 MoveWord = 0; MoveWord <= MoveSizes[MoveIndex]; ++MoveWord)
743       Записывает в Temp[Dimension] значение AsFloat(BufferData, SourceOffset, MoveWord)
744       Операция — Dimension++
748   Вызывает BoundsCheck(Buffer, ResultOffset, Dimension)
749   Вызывает FMemory::Memcpy(Buffer.GetData() + ResultOffset, Temp, Dimension * sizeof(float))
```

<a id="sym-1349701"></a>

## UE::Preshader2::OpFixup

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 753 · function

```
void UE::Preshader2::OpFixup(const FOpMove &,UE::Shader::FPreshaderData & PreshaderOut,TConstArrayView<uint16> Remap,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

AST · строки 753–757

```
755 Вызывает check(!"Attempting to fixup wrong version of Move op!  Use EmitMoveOpForFixup when using FixupAndCompress.")
756 Вызывает UE_ASSUME(false)
```

<a id="sym-1349702"></a>

## UE::Preshader2::OpEvaluate

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 759 · function

```
void UE::Preshader2::OpEvaluate(const FOpMoveForFixup &,const FMaterialRenderContext * Context,TArrayView<const FScriptName> Names,TArrayView<float> Buffer,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

AST · строки 759–763

```
761 Вызывает check(!"Attempting to evaluate wrong version of Move op!  Must call FixupAndCompress after using EmitMoveOpForFixup.")
762 Вызывает UE_ASSUME(false)
```

<a id="sym-1349703"></a>

## UE::Preshader2::OpFixup

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 765 · function

```
void UE::Preshader2::OpFixup(const FOpMoveForFixup &,UE::Shader::FPreshaderData & PreshaderOut,TConstArrayView<uint16> Remap,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

AST · строки 765–789

```
767 Записывает в Dimension значение OpcodePtr[0]
768 Записывает в ResultOffset значение Remap[FetchOffset(OpcodePtr + 1)]
769 Объявляет — uint8 ComponentStart = OpcodePtr[3];
770 Записывает в Type значение (EPreshader2Type)(Dimension >> 6)
771 Записывает в Dimension значение Dimension & 0x7
772 Обновляет OpcodePtr операцией += с 4
774 Объявляет — int32 ElementSizeInWords = Type == EPreshader2Type::Double ? 2 : 1;
775 Обновляет ResultOffset операцией += с ElementSizeInWords * ComponentStart
777 Объявляет — TArray<uint16, TFixedAllocator<4>> SourceOffsets;
778 Вызывает SourceOffsets.SetNumUninitialized(Dimension)
779 Цикл — for (int32 RegisterIndex = 0; RegisterIndex < Dimension; RegisterIndex++, OpcodePtr += 2)
781   Записывает в SourceOffsets[RegisterIndex] значение Remap[FetchOffset(OpcodePtr)]
783 Цикл — for (int32 RegisterIndex = 0; RegisterIndex < Dimension; RegisterIndex++, OpcodePtr++)
785   Обновляет SourceOffsets[RegisterIndex] операцией += с ElementSizeInWords * OpcodePtr[0]
788 Вызывает EmitMoveOp(PreshaderOut, Type, ResultOffset, SourceOffsets)
```

<a id="sym-1349704"></a>

## UE::Preshader2::FetchHashedMaterialParameterInfo

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 791 · function

```
const uint8 * UE::Preshader2::FetchHashedMaterialParameterInfo(TArrayView<const FScriptName> Names,const uint8 * OpcodePtr,FHashedMaterialParameterInfo & OutParameterInfo)
```

AST · строки 791–803

```
794 Объявляет — uint16 NameIndex16;
795 Вызывает FetchDataValue(OpcodePtr, NameIndex16)
796 Записывает в OutParameterInfo.Name значение Names[NameIndex16]
799 Вызывает FetchDataValue(OpcodePtr, OutParameterInfo.Index)
800 Вызывает FetchDataValue(OpcodePtr, OutParameterInfo.Association)
802 Возвращает OpcodePtr
```

<a id="sym-1349705"></a>

## UE::Preshader2::SkipHashedMaterialParameterInfo

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 806 · function

```
const uint8 * UE::Preshader2::SkipHashedMaterialParameterInfo(const uint8 * OpcodePtr)
```

AST · строки 806–810

```
808 Объявляет — const FHashedMaterialParameterInfo* Dummy = (const FHashedMaterialParameterInfo*)nullptr;
809 Возвращает OpcodePtr + sizeof(uint16) + sizeof(Dummy->Index) + sizeof(Dummy->Association)
```

<a id="sym-1349706"></a>

## UE::Preshader2::GetTextureParameter

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 812 · function

```
const uint8 * UE::Preshader2::GetTextureParameter(const FMaterialRenderContext * Context,TArrayView<const FScriptName> Names,const uint8 * OpcodePtr,const UTexture * & OutTexture,const USparseVolumeTexture * & OutSparseVolumeTexture)
```

AST · строки 812–833

```
815 Объявляет — FHashedMaterialParameterInfo ParameterInfo;
816 Записывает в OpcodePtr значение FetchHashedMaterialParameterInfo(Names, OpcodePtr, ParameterInfo)
819 Объявляет — int32 TextureIndex;
820 Вызывает FetchDataValue(OpcodePtr, TextureIndex)
822 Записывает в OutTexture значение nullptr
823 Записывает в OutSparseVolumeTexture значение nullptr
825 Вызывает Context->GetTextureParameterValue(ParameterInfo, TextureIndex, OutTexture)
826 Если (!OutTexture)
828   Вызывает Context->GetTextureParameterValue(ParameterInfo, TextureIndex, OutSparseVolumeTexture)
832 Возвращает OpcodePtr
```

<a id="sym-1349707"></a>

## UE::Preshader2::SkipTextureParameter

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 835 · function

```
const uint8 * UE::Preshader2::SkipTextureParameter(const uint8 * OpcodePtr)
```

AST · строки 835–839

```
837 Записывает в OpcodePtr значение SkipHashedMaterialParameterInfo(OpcodePtr)
838 Возвращает OpcodePtr + sizeof(int32)
```

<a id="sym-1349708"></a>

## UE::Preshader2::OpEvaluate

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 841 · function

```
void UE::Preshader2::OpEvaluate(const FOpRuntimeVirtualTextureUniform &,const FMaterialRenderContext * Context,TArrayView<const FScriptName> Names,TArrayView<float> Buffer,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

AST · строки 841–890

```
843 Вызывает check(Context)
845 Записывает в ResultOffset значение FetchOffset(OpcodePtr)
846 Записывает в Dimension значение OpcodePtr[2]
847 Записывает в Type значение (EPreshader2Type)(Dimension >> 6)
848 Записывает в Dimension значение Dimension & 0x7
850 Объявляет — int32 WordCount = Dimension * (Type == EPreshader2Type::Float ? 1 : 2);
851 Вызывает BoundsCheck(Buffer, ResultOffset, WordCount)
854 Объявляет — FHashedMaterialParameterInfo ParameterInfo;
855 Записывает в OpcodePtr значение FetchHashedMaterialParameterInfo(Names, OpcodePtr + 3, ParameterInfo)
858 Объявляет — int32 TextureIndex;
859 Объявляет — int32 VectorIndex;
860 Вызывает FetchDataValue(OpcodePtr, TextureIndex)
861 Вызывает FetchDataValue(OpcodePtr, VectorIndex)
863 Объявляет — const URuntimeVirtualTexture* Texture = nullptr;
864 Если (ParameterInfo.Name.IsNone() || !Context->MaterialRenderProxy || !Context->MaterialRenderProxy->GetTextureValue(ParameterInfo, &Texture, *Context))
866   Записывает в Texture значение GetIndexedTexture<URuntimeVirtualTexture>(Context->Material, TextureIndex)
868 Если (Texture && VectorIndex != INDEX_NONE)
870   Объявляет — FVector4 Value = Texture->GetUniformParameter(VectorIndex);
871   Если (Type == EPreshader2Type::Float)
873     Объявляет — FVector4f ValueF = FVector4f(Value);
874     Вызывает FMemory::Memcpy(Buffer.GetData() + ResultOffset, &ValueF, Dimension * sizeof(float))
876   Иначе
879     Вызывает check(Type == EPreshader2Type::LWC)
881     Объявляет — FDFVector4 ValueDF(Value);
882     Вызывает FMemory::Memcpy(Buffer.GetData() + ResultOffset, &ValueDF.High[0], Dimension * sizeof(float))
883     Вызывает FMemory::Memcpy(Buffer.GetData() + ResultOffset + Dimension, &ValueDF.Low[0], Dimension * sizeof(float))
886 Иначе
888   Вызывает FMemory::Memset(Buffer.GetData() + ResultOffset, 0, WordCount * sizeof(float))
```

<a id="sym-1349709"></a>

## UE::Preshader2::OpFixup

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 892 · function

```
void UE::Preshader2::OpFixup(const FOpRuntimeVirtualTextureUniform &,UE::Shader::FPreshaderData & PreshaderOut,TConstArrayView<uint16> Remap,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

AST · строки 892–913

```
895 Вызывает EnablePreshader2(PreshaderOut)
897 Записывает в ResultOffset значение Remap[FetchOffset(OpcodePtr)]
898 Объявляет — uint8 DimensionAndType = OpcodePtr[2];
899 Записывает в Type значение (EPreshader2Type)(DimensionAndType >> 6)
900 Записывает в Dimension значение DimensionAndType & 0x7
901 Обновляет OpcodePtr операцией += с 3
904 Объявляет — const uint8* PayloadStart = OpcodePtr;
906 Записывает в OpcodePtr значение SkipHashedMaterialParameterInfo(OpcodePtr)
907 Обновляет OpcodePtr операцией += с sizeof(int32) + sizeof(int32)
909 Вызывает PreshaderOut.Data.Add((uint8)EPreshader2Opcode::RuntimeVirtualTextureUniform)
910 Вызывает AppendOffset(PreshaderOut.Data, ResultOffset)
911 Вызывает PreshaderOut.Data.Add(DimensionAndType)
912 Вызывает PreshaderOut.Data.Append(PayloadStart, OpcodePtr - PayloadStart)
```

<a id="sym-1349710"></a>

## UE::Preshader2::OpEvaluate

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 915 · function

```
void UE::Preshader2::OpEvaluate(const FOpTexelSize &,const FMaterialRenderContext * Context,TArrayView<const FScriptName> Names,TArrayView<float> Buffer,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

AST · строки 915–958

```
917 Вызывает check(Context)
919 Объявляет — float* BufferData = Buffer.GetData();
921 Записывает в ResultOffset значение FetchOffset(OpcodePtr)
922 Записывает в Dimension значение OpcodePtr[2]
923 Записывает в Type значение (EPreshader2Type)(Dimension >> 6)
924 Записывает в Dimension значение Dimension & 0x7
926 Вызывает BoundsCheck(Buffer, ResultOffset, Dimension)
928 Объявляет — const UTexture* Texture;
929 Объявляет — const USparseVolumeTexture* SparseVolumeTexture;
930 Записывает в OpcodePtr значение GetTextureParameter(Context, Names, OpcodePtr + 3, Texture, SparseVolumeTexture)
932 Объявляет — uint32 Sizes[3];
933 Если (Texture && Texture->GetResource())
935   Записывает в Sizes[0] значение Texture->GetResource()->GetSizeX()
936   Записывает в Sizes[1] значение Texture->GetResource()->GetSizeY()
937   Записывает в Sizes[2] значение Texture->GetResource()->GetSizeZ()
939 Иначе
939   Если (SparseVolumeTexture)
941     Записывает в Sizes[0] значение SparseVolumeTexture->GetSizeX()
942     Записывает в Sizes[1] значение SparseVolumeTexture->GetSizeY()
943     Записывает в Sizes[2] значение SparseVolumeTexture->GetSizeZ()
945   Иначе
947     Цикл — for (int32 Index = 0; Index < Dimension; Index++)
949       Записывает в AsFloat(BufferData, ResultOffset, Index) значение 0.0f
951     Завершает вызов без значения
954 Цикл — for (int32 Index = 0; Index < Dimension; Index++)
956   Записывает в AsFloat(BufferData, ResultOffset, Index) значение 1.0f / (float)Sizes[Index]
```

<a id="sym-1349711"></a>

## UE::Preshader2::OpEvaluate

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 960 · function

```
void UE::Preshader2::OpEvaluate(const FOpTextureSize &,const FMaterialRenderContext * Context,TArrayView<const FScriptName> Names,TArrayView<float> Buffer,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

AST · строки 960–1003

```
962 Вызывает check(Context)
964 Объявляет — float* BufferData = Buffer.GetData();
966 Записывает в ResultOffset значение FetchOffset(OpcodePtr)
967 Записывает в Dimension значение OpcodePtr[2]
968 Записывает в Type значение (EPreshader2Type)(Dimension >> 6)
969 Записывает в Dimension значение Dimension & 0x7
971 Вызывает BoundsCheck(Buffer, ResultOffset, Dimension)
973 Объявляет — const UTexture* Texture;
974 Объявляет — const USparseVolumeTexture* SparseVolumeTexture;
975 Записывает в OpcodePtr значение GetTextureParameter(Context, Names, OpcodePtr + 3, Texture, SparseVolumeTexture)
977 Объявляет — uint32 Sizes[3];
978 Если (Texture && Texture->GetResource())
980   Записывает в Sizes[0] значение Texture->GetResource()->GetSizeX()
981   Записывает в Sizes[1] значение Texture->GetResource()->GetSizeY()
982   Записывает в Sizes[2] значение Texture->GetResource()->GetSizeZ()
984 Иначе
984   Если (SparseVolumeTexture)
986     Записывает в Sizes[0] значение SparseVolumeTexture->GetSizeX()
987     Записывает в Sizes[1] значение SparseVolumeTexture->GetSizeY()
988     Записывает в Sizes[2] значение SparseVolumeTexture->GetSizeZ()
990   Иначе
992     Цикл — for (int32 Index = 0; Index < Dimension; Index++)
994       Записывает в AsFloat(BufferData, ResultOffset, Index) значение 0.0f
996     Завершает вызов без значения
999 Цикл — for (int32 Index = 0; Index < Dimension; Index++)
1001   Записывает в AsFloat(BufferData, ResultOffset, Index) значение (float)Sizes[Index]
```

<a id="sym-1349712"></a>

## UE::Preshader2::FixupTextureOp

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1005 · function

```
void UE::Preshader2::FixupTextureOp(EPreshader2Opcode Opcode,UE::Shader::FPreshaderData & PreshaderOut,TConstArrayView<uint16> Remap,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

AST · строки 1005–1025

```
1008 Вызывает EnablePreshader2(PreshaderOut)
1010 Записывает в ResultOffset значение Remap[FetchOffset(OpcodePtr)]
1011 Объявляет — uint8 DimensionAndType = OpcodePtr[2];
1012 Записывает в Type значение (EPreshader2Type)(DimensionAndType >> 6)
1013 Записывает в Dimension значение DimensionAndType & 0x7
1014 Обновляет OpcodePtr операцией += с 3
1017 Объявляет — const uint8* PayloadStart = OpcodePtr;
1019 Записывает в OpcodePtr значение SkipTextureParameter(OpcodePtr)
1021 Вызывает PreshaderOut.Data.Add((uint8)Opcode)
1022 Вызывает AppendOffset(PreshaderOut.Data, ResultOffset)
1023 Вызывает PreshaderOut.Data.Add(DimensionAndType)
1024 Вызывает PreshaderOut.Data.Append(PayloadStart, OpcodePtr - PayloadStart)
```

<a id="sym-1349713"></a>

## UE::Preshader2::OpFixup

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1027 · function

```
void UE::Preshader2::OpFixup(const FOpTexelSize &,UE::Shader::FPreshaderData & PreshaderOut,TConstArrayView<uint16> Remap,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

Передаёт управление FixupTextureOp с аргументами EPreshader2Opcode::TexelSize, PreshaderOut, Remap, OpcodePtr, Type, Dimension, ResultOffset. Сам вызов записан как отдельная инструкция.

AST · строки 1027–1030

```
1029 Вызывает FixupTextureOp(EPreshader2Opcode::TexelSize, PreshaderOut, Remap, OpcodePtr, Type, Dimension, ResultOffset)
```

<a id="sym-1349714"></a>

## UE::Preshader2::OpFixup

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1032 · function

```
void UE::Preshader2::OpFixup(const FOpTextureSize &,UE::Shader::FPreshaderData & PreshaderOut,TConstArrayView<uint16> Remap,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

Передаёт управление FixupTextureOp с аргументами EPreshader2Opcode::TextureSize, PreshaderOut, Remap, OpcodePtr, Type, Dimension, ResultOffset. Сам вызов записан как отдельная инструкция.

AST · строки 1032–1035

```
1034 Вызывает FixupTextureOp(EPreshader2Opcode::TextureSize, PreshaderOut, Remap, OpcodePtr, Type, Dimension, ResultOffset)
```

<a id="sym-1349715"></a>

## UE::Preshader2::OpEvaluate

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1038 · function

```
void UE::Preshader2::OpEvaluate(const FOpExternalTextureCoordinateOffset &,const FMaterialRenderContext * Context,TArrayView<const FScriptName> Names,TArrayView<float> Buffer,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1038–1038

```
1038 Вызывает checkNoEntry()
```

<a id="sym-1349716"></a>

## UE::Preshader2::OpEvaluate

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1039 · function

```
void UE::Preshader2::OpEvaluate(const FOpExternalTextureCoordinateScaleRotation &,const FMaterialRenderContext * Context,TArrayView<const FScriptName> Names,TArrayView<float> Buffer,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1039–1039

```
1039 Вызывает checkNoEntry()
```

<a id="sym-1349717"></a>

## UE::Preshader2::OpEvaluate

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1040 · function

```
void UE::Preshader2::OpEvaluate(const FOpSparseVolumeTextureUniform &,const FMaterialRenderContext * Context,TArrayView<const FScriptName> Names,TArrayView<float> Buffer,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1040–1040

```
1040 Вызывает checkNoEntry()
```

<a id="sym-1349718"></a>

## UE::Preshader2::OpFixup

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1042 · function

```
void UE::Preshader2::OpFixup(const FOpExternalTextureCoordinateOffset &,UE::Shader::FPreshaderData & PreshaderOut,TConstArrayView<uint16> Remap,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1042–1042

```
1042 Вызывает checkNoEntry()
```

<a id="sym-1349719"></a>

## UE::Preshader2::OpFixup

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1043 · function

```
void UE::Preshader2::OpFixup(const FOpExternalTextureCoordinateScaleRotation &,UE::Shader::FPreshaderData & PreshaderOut,TConstArrayView<uint16> Remap,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1043–1043

```
1043 Вызывает checkNoEntry()
```

<a id="sym-1349720"></a>

## UE::Preshader2::OpFixup

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1044 · function

```
void UE::Preshader2::OpFixup(const FOpSparseVolumeTextureUniform &,UE::Shader::FPreshaderData & PreshaderOut,TConstArrayView<uint16> Remap,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1044–1044

```
1044 Вызывает checkNoEntry()
```

<a id="sym-1349721"></a>

## UE::Preshader2::Evaluate

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1165 · function

```
void UE::Preshader2::Evaluate(UE::Shader::FPreshaderDataContext & DataContext,const FMaterialRenderContext * MaterialContext)
```

AST · строки 1165–1200

```
1167 Объявляет — const uint8* OpcodePtr = DataContext.Ptr;
1168 Объявляет — const uint8* OpcodeEnd = DataContext.EndPtr;
1171 Объявляет — EPreshader2Type Type = EPreshader2Type::Float;
1172 Объявляет — int32 Dimension = 0;
1173 Объявляет — int32 ResultOffset = 0;
1175 Цикл с условием — while (OpcodePtr < OpcodeEnd)
1177   Объявляет — const EPreshader2Opcode Opcode = (EPreshader2Opcode)*OpcodePtr;
1178   Операция — OpcodePtr++
1182   Объявляет — int32 AOffset = ResultOffset;
1188   Объявляет — const uint8* ResultSrc = OpcodePtr;
1191   Объявляет — int32 BOffset;
1192   Объявляет — int32 AInc;
1193   Объявляет — int32 BInc;
1195   Выбор ветви — switch (Opcode)
1197     Операция — #include "Shader/Preshader2Opcodes.inl"
```

<a id="sym-1349722"></a>

## UE::Preshader2::AppendOffset

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1216 · function

```
void UE::Preshader2::AppendOffset(TMemoryImageArray<uint8> & Opcodes,uint16 Offset)
```

AST · строки 1216–1220

```
1218 Вызывает Opcodes.Add((uint8)Offset)
1219 Вызывает Opcodes.Add((uint8)(Offset >> 8))
```

<a id="sym-1349723"></a>

## UE::Preshader2::AppendImmediateConstant

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1222 · function

```
int32 UE::Preshader2::AppendImmediateConstant(TMemoryImageArray<uint8> & Opcodes,EPreshader2Type Type,uint8 Dimension,const void * Data)
```

AST · строки 1222–1227

```
1224 Объявляет — int32 TypeSize = Type == EPreshader2Type::Double ? 8 : 4;
1225 Вызывает Opcodes.Append((const uint8*)Data, TypeSize * Dimension)
1226 Возвращает TypeSize * Dimension
```

<a id="sym-1349724"></a>

## UE::Preshader2::EnablePreshader2

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1229 · function

```
void UE::Preshader2::EnablePreshader2(UE::Shader::FPreshaderData & PreshaderData)
```

AST · строки 1229–1238

```
1231 Если (!PreshaderData.bPreshader2)
1234   Вызывает check(PreshaderData.Data.IsEmpty())
1236   Записывает в PreshaderData.bPreshader2 значение true
```

<a id="sym-1349725"></a>

## UE::Preshader2::EmitUnaryOp

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1241 · function

```
void UE::Preshader2::EmitUnaryOp(UE::Shader::FPreshaderData & PreshaderData,EPreshader2Opcode Op,EPreshader2Type Type,uint8 Dimension,uint16 ResultOffset,uint16 AOffset,bool bReuse,EPreshader2Type DestType)
```

AST · строки 1241–1300

```
1243 Вызывает EnablePreshader2(PreshaderData)
1247 Вызывает check(Op >= EPreshader2Opcode::UnaryFirst && Op <= EPreshader2Opcode::UnaryLast)
1248 Вызывает check(Op >= EPreshader2Opcode::UnaryCustom || (((int32)Op - (int32)EPreshader2Opcode::UnaryFirst) % 3 == 0))
1249 Вызывает check((Op < EPreshader2Opcode::UnaryNoInt || Type != EPreshader2Type::Integer))
1250 Вызывает check(Type != EPreshader2Type::LWC)
1253 Если (Op == EPreshader2Opcode::Length && Dimension == 1)
1255   Записывает в Op значение EPreshader2Opcode::Abs
1258 Если (Op == EPreshader2Opcode::Length)
1260   Вызывает PreshaderData.Data.Add((uint8)Op)
1261   Вызывает AppendOffset(PreshaderData.Data, ResultOffset)
1262   Вызывает AppendOffset(PreshaderData.Data, AOffset)
1263   Вызывает PreshaderData.Data.Add(Dimension | ((uint8)Type << 6))
1265 Иначе
1265   Если (bReuse)
1267     Если (Op == EPreshader2Opcode::Cast)
1269       Вызывает PreshaderData.Data.Add((uint8)Op + 2 + (uint8)DestType)
1271     Иначе
1273       Вызывает PreshaderData.Data.Add((uint8)Op + 2)
1276   Иначе
1278     Если (ResultOffset != AOffset || PreshaderData.bPreFixup)
1280       Вызывает PreshaderData.Data.Add((uint8)Op)
1281       Вызывает AppendOffset(PreshaderData.Data, ResultOffset)
1283     Иначе
1285       Вызывает PreshaderData.Data.Add((uint8)Op + 1)
1287     Вызывает AppendOffset(PreshaderData.Data, AOffset)
1289     Если (Op == EPreshader2Opcode::Cast)
1292       Вызывает check(Type != DestType)
1293       Вызывает PreshaderData.Data.Add((uint8)Dimension | ((uint8)Type << 6) | ((uint8)DestType << 4))
1295     Иначе
1297       Вызывает PreshaderData.Data.Add((uint8)Dimension | ((uint8)Type << 6))
```

<a id="sym-1349726"></a>

## UE::Preshader2::EmitBinaryOp

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1302 · function

```
void UE::Preshader2::EmitBinaryOp(UE::Shader::FPreshaderData & PreshaderData,EPreshader2Opcode Op,EPreshader2Type Type,uint8 Dimension,uint16 ResultOffset,uint16 AOffset,uint16 BOffset,bool bAScalar,bool bBScalar,bool bReuse)
```

AST · строки 1302–1347

```
1304 Вызывает EnablePreshader2(PreshaderData)
1308 Вызывает check(Op >= EPreshader2Opcode::BinaryFirst && Op <= EPreshader2Opcode::BinaryLast)
1309 Вызывает check(Op >= EPreshader2Opcode::BinaryCustom || (((int32)Op - (int32)EPreshader2Opcode::BinaryFirst) % 7 == 0))
1310 Вызывает check((Op < EPreshader2Opcode::BinaryNoInt || Type != EPreshader2Type::Integer))
1311 Вызывает check(Type != EPreshader2Type::LWC)
1313 Если (Op == EPreshader2Opcode::Dot || Op == EPreshader2Opcode::Cross)
1316   Вызывает check(Op != EPreshader2Opcode::Cross || Dimension == 3)
1318   Вызывает PreshaderData.Data.Add((uint8)Op)
1319   Вызывает AppendOffset(PreshaderData.Data, ResultOffset)
1320   Вызывает AppendOffset(PreshaderData.Data, AOffset)
1321   Вызывает AppendOffset(PreshaderData.Data, BOffset)
1322   Вызывает PreshaderData.Data.Add(Dimension | ((uint8)Type << 6) | (bAScalar ? 0 : (uint8)1 << 5) | (bBScalar ? 0 : (uint8)1 << 4))
1324 Иначе
1324   Если (bReuse)
1327     Вызывает check(bAScalar == false)
1329     Вызывает PreshaderData.Data.Add((uint8)Op + 2)
1330     Вызывает AppendOffset(PreshaderData.Data, BOffset | (bBScalar ? 0 : 1u << 15))
1332   Иначе
1334     Если (ResultOffset != AOffset || PreshaderData.bPreFixup)
1336       Вызывает PreshaderData.Data.Add((uint8)Op)
1337       Вызывает AppendOffset(PreshaderData.Data, ResultOffset)
1339     Иначе
1341       Вызывает PreshaderData.Data.Add((uint8)Op + 1)
1343     Вызывает AppendOffset(PreshaderData.Data, AOffset)
1344     Вызывает AppendOffset(PreshaderData.Data, BOffset | (bBScalar ? 0 : 1u << 15))
1345     Вызывает PreshaderData.Data.Add(Dimension | ((uint8)Type << 6) | (bAScalar ? 0 : 1u << 5))
```

<a id="sym-1349727"></a>

## UE::Preshader2::EmitBinaryConstOp

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1349 · function

```
int32 UE::Preshader2::EmitBinaryConstOp(UE::Shader::FPreshaderData & PreshaderData,EPreshader2Opcode Op,EPreshader2Type Type,uint8 Dimension,uint16 ResultOffset,uint16 AOffset,const void * BData,bool bAScalar,bool bBScalar,bool bReuse)
```

AST · строки 1349–1390

```
1351 Объявляет — int32 ResultConstantSize;
1353 Вызывает EnablePreshader2(PreshaderData)
1357 Вызывает check(Op >= EPreshader2Opcode::BinaryFirst && Op < EPreshader2Opcode::BinaryCustom)
1358 Вызывает check(Op >= EPreshader2Opcode::BinaryCustom || (((int32)Op - (int32)EPreshader2Opcode::BinaryFirst) % 7 == 0))
1359 Вызывает check((Op < EPreshader2Opcode::BinaryNoInt || Type != EPreshader2Type::Integer))
1360 Вызывает check(Type != EPreshader2Type::LWC)
1362 Если (bReuse)
1365   Вызывает check(bAScalar == false)
1367   Вызывает PreshaderData.Data.Add((uint8)Op + (bBScalar ? 6 : 5))
1368   Записывает в ResultConstantSize значение AppendImmediateConstant(PreshaderData.Data, Type, bBScalar ? 1 : Dimension, BData)
1370 Иначе
1372   Если (ResultOffset != AOffset || PreshaderData.bPreFixup)
1374     Вызывает PreshaderData.Data.Add((uint8)Op + 3)
1375     Вызывает AppendOffset(PreshaderData.Data, ResultOffset)
1377   Иначе
1379     Вызывает PreshaderData.Data.Add((uint8)Op + 4)
1381   Вызывает AppendOffset(PreshaderData.Data, AOffset)
1384   Вызывает PreshaderData.Data.Add((uint8)Dimension | ((uint8)Type << 6) | (bAScalar ? 0 : 1u << 5) | (bBScalar ? 0 : 1u << 4))
1386   Записывает в ResultConstantSize значение AppendImmediateConstant(PreshaderData.Data, Type, bBScalar ? 1 : Dimension, BData)
1389 Возвращает ResultConstantSize
```

<a id="sym-1349728"></a>

## UE::Preshader2::EmitConstantOp

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1392 · function

```
void UE::Preshader2::EmitConstantOp(UE::Shader::FPreshaderData & PreshaderData,EPreshader2Type Type,uint8 Dimension,uint16 ResultOffset,const void * Data)
```

AST · строки 1392–1404

```
1394 Вызывает EnablePreshader2(PreshaderData)
1396 Вызывает check(Dimension <= 4 && Dimension >= 1)
1397 Вызывает check(Type != EPreshader2Type::LWC)
1399 Вызывает PreshaderData.Data.Add((uint8)EPreshader2Opcode::Constant)
1400 Вызывает AppendOffset(PreshaderData.Data, ResultOffset)
1401 Вызывает PreshaderData.Data.Add((uint8)Dimension | ((uint8)Type << 6))
1403 Вызывает AppendImmediateConstant(PreshaderData.Data, Type, Dimension, Data)
```

<a id="sym-1349729"></a>

## UE::Preshader2::EmitMoveOp

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1407 · function

```
void UE::Preshader2::EmitMoveOp(UE::Shader::FPreshaderData & PreshaderData,EPreshader2Type Type,uint16 ResultOffset,TConstArrayView<uint16> SourceOffsets)
```

AST · строки 1407–1466

```
1409 Вызывает EnablePreshader2(PreshaderData)
1410 Вызывает check(!PreshaderData.bPreFixup)
1412 Вызывает check(SourceOffsets.Num() <= 4 && SourceOffsets.Num() >= 1)
1413 Вызывает check(Type != EPreshader2Type::LWC)
1415 Объявляет — int32 ElementSizeInWords = Type == EPreshader2Type::Double ? 2 : 1;
1418 Если (Type == EPreshader2Type::Double)
1420   Вызывает check((ResultOffset & 1) == 0)
1422   Цикл — for (int32 Index = 0; Index < SourceOffsets.Num(); ++Index)
1424     Вызывает check((SourceOffsets[Index] & 1) == 0)
1429 Объявляет — uint8 MoveSizes[4] = { 1, 1, 1, 1 };
1430 Объявляет — uint16 MoveOffsets[4];
1431 Объявляет — uint8 MoveNum = 0;
1434 Записывает в MoveSizes[0] значение 1
1435 Записывает в MoveOffsets[0] значение SourceOffsets[0]
1436 Операция — MoveNum++
1438 Цикл — for (int32 Index = 1; Index < SourceOffsets.Num(); ++Index)
1440   Если (SourceOffsets[Index] == MoveOffsets[MoveNum - 1] + ElementSizeInWords * MoveSizes[MoveNum - 1])
1443     Операция — MoveSizes[MoveNum - 1]++
1445   Иначе
1448     Записывает в MoveSizes[MoveNum] значение 1
1449     Записывает в MoveOffsets[MoveNum] значение SourceOffsets[Index]
1450     Операция — MoveNum++
1454 Вызывает PreshaderData.Data.Add((uint8)EPreshader2Opcode::Move)
1458 Вызывает PreshaderData.Data.Add(((uint8)Type << 6) | (MoveNum - 1) | ((MoveSizes[0] - 1) << 2) | ((MoveSizes[1] - 1) << 4))
1460 Вызывает AppendOffset(PreshaderData.Data, ResultOffset | ((MoveSizes[2] - 1u) << 15))
1462 Цикл — for (int32 Index = 0; Index < MoveNum; ++Index)
1464   Вызывает AppendOffset(PreshaderData.Data, MoveOffsets[Index])
```

<a id="sym-1349730"></a>

## UE::Preshader2::EmitMoveOpForFixup

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1468 · function

```
void UE::Preshader2::EmitMoveOpForFixup(UE::Shader::FPreshaderData & PreshaderData,EPreshader2Type Type,uint16 ResultRegister,uint8 ResultComponent,TConstArrayView<uint16> Registers,TConstArrayView<uint8> Components)
```

AST · строки 1468–1487

```
1470 Вызывает EnablePreshader2(PreshaderData)
1471 Вызывает check(PreshaderData.bPreFixup)
1473 Вызывает check(Registers.Num() <= 4 && Registers.Num() >= 1 && Registers.Num() == Components.Num())
1474 Вызывает check(Type != EPreshader2Type::LWC)
1476 Вызывает PreshaderData.Data.Add((uint8)EPreshader2Opcode::MoveForFixup)
1477 Вызывает PreshaderData.Data.Add(((uint8)Type << 6) | Registers.Num())
1479 Вызывает AppendOffset(PreshaderData.Data, ResultRegister)
1480 Вызывает PreshaderData.Data.Add(ResultComponent)
1482 Цикл — for (int32 Index = 0; Index < Registers.Num(); ++Index)
1484   Вызывает AppendOffset(PreshaderData.Data, Registers[Index])
1486 Вызывает PreshaderData.Data.Append(Components)
```

<a id="sym-1349731"></a>

## UE::Preshader2::EmitTextureOp

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1489 · function

```
void UE::Preshader2::EmitTextureOp(UE::Shader::FPreshaderData & PreshaderData,EPreshader2Opcode Op,EPreshader2Type Type,uint8 Dimension,uint16 ResultOffset,const FHashedMaterialParameterInfo & HashedSourceParameterInfo,int32 TextureIndex,int32 UniformIndex)
```

AST · строки 1489–1508

```
1491 Вызывает EnablePreshader2(PreshaderData)
1493 Вызывает check(Op >= EPreshader2Opcode::TextureFirst && Op <= EPreshader2Opcode::TextureLast)
1494 Вызывает PreshaderData.Data.Add((uint8)Op)
1495 Вызывает AppendOffset(PreshaderData.Data, ResultOffset)
1496 Вызывает PreshaderData.Data.Add(Dimension | ((uint8)Type << 6))
1499 Вызывает PreshaderData.Write(HashedSourceParameterInfo)
1502 Вызывает PreshaderData.Write(TextureIndex)
1504 Если (Op == EPreshader2Opcode::RuntimeVirtualTextureUniform)
1506   Вызывает PreshaderData.Write(UniformIndex)
```

<a id="sym-1349732"></a>

## UE::Preshader2::FixupAndCompress

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1586 · function

```
void UE::Preshader2::FixupAndCompress(UE::Shader::FPreshaderData & PreshaderOut,const UE::Shader::FPreshaderData & PreshaderIn,TConstArrayView<uint16> Remap)
```

AST · строки 1586–1635

```
1588 Вызывает check(&PreshaderOut != &PreshaderIn && PreshaderOut.Data.IsEmpty())
1591 Вызывает check(PreshaderIn.bPreshader2 || PreshaderIn.Data.IsEmpty())
1593 Объявляет — const uint8* OpcodePtr = PreshaderIn.Data.GetData();
1594 Объявляет — const uint8* OpcodeEnd = OpcodePtr + PreshaderIn.Data.Num();
1597 Объявляет — EPreshader2Type PreviousType = EPreshader2Type::Float;
1598 Объявляет — int32 PreviousDimension = 0;
1599 Объявляет — int32 PreviousResultOffset = 0;
1601 Цикл с условием — while (OpcodePtr < OpcodeEnd)
1603   Объявляет — const EPreshader2Opcode Opcode = (EPreshader2Opcode)*OpcodePtr;
1604   Операция — OpcodePtr++
1607   Объявляет — EPreshader2Type Type = EPreshader2Type::Float;
1608   Объявляет — int32 Dimension = 0;
1609   Объявляет — int32 ResultOffset = 0;
1610   Объявляет — int32 AOffset;
1611   Объявляет — int32 BOffset;
1612   Объявляет — int32 AInc;
1613   Объявляет — int32 BInc;
1614   Объявляет — bool bReuse;
1615   Объявляет — EPreshader2Type DestType;
1617   Выбор ветви — switch (Opcode)
1619     Операция — #include "Shader/Preshader2Opcodes.inl"
1621     Ветка default
1622       Вызывает check(!"Invalid in-place or reuse opcode variant passed to UE::Preshader2::FixupAndCompress!")
1623       Вызывает UE_ASSUME(false)
1626   Записывает в PreviousType значение Type
1627   Записывает в PreviousDimension значение Dimension
1628   Записывает в PreviousResultOffset значение ResultOffset
1632 Записывает в PreshaderOut.bPreshader2 значение PreshaderIn.bPreshader2
1633 Записывает в PreshaderOut.Preshader2TemporarySize значение PreshaderIn.Preshader2TemporarySize
1634 Записывает в PreshaderOut.Names значение PreshaderIn.Names
```

<a id="sym-1349733"></a>

## UE::Preshader2::FPrintContext::FPrintContext

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1655 · function

```
UE::Preshader2::FPrintContext::FPrintContext(TConstArrayView<FPrintParameterInfo> InParameterInfos,TConstArrayView<FScriptName> InNames,bool bInPreFixup,TArray<FString> & OutInstructions)
```

AST · строки 1655–1677

```
1656 Инициализирует — : ParameterInfos(InParameterInfos), Names(InNames), bPreFixup(bInPreFixup), Instructions(OutInstructions)
1658 Объявляет — uint16 MaxParameterOffset = 0;
1659 Перебор — for (const FPrintParameterInfo& ParameterInfo : ParameterInfos)
1661   Записывает в MaxParameterOffset значение FMath::Max(MaxParameterOffset, (uint16)(ParameterInfo.Offset + ParameterInfo.ComponentCount * (ParameterInfo.bDouble ? 2 : 1)))
1664 Вызывает ParameterLookup.SetNumUninitialized(MaxParameterOffset)
1665 Вызывает FMemory::Memset(ParameterLookup.GetData(), 0xff, ParameterLookup.Num() * sizeof(uint16))
1667 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < ParameterInfos.Num(); ParameterIndex++)
1669   Объявляет — const FPrintParameterInfo& ParameterInfo = ParameterInfos[ParameterIndex];
1670   Объявляет — int32 WordCount = ParameterInfo.ComponentCount * (ParameterInfo.bDouble ? 2 : 1);
1672   Цикл — for (int32 WordIndex = 0; WordIndex < WordCount; WordIndex++)
1674     Записывает в ParameterLookup[ParameterInfo.Offset + WordIndex] значение (uint16)ParameterIndex
```

<a id="sym-1349734"></a>

## UE::Preshader2::FPrintContext::MarkOffsetWritten

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1679 · function

```
void UE::Preshader2::FPrintContext::MarkOffsetWritten(int32 Offset,int32 Dimension,bool bDouble)
```

AST · строки 1679–1692

```
1681 Если (bDouble)
1683   Обновляет Dimension операцией *= с 2
1685 Цикл — for (int32 Index = 0; Index < Dimension; Index++)
1687   Если (Offset + Index < ParameterLookup.Num())
1689     Записывает в ParameterLookup[Offset + Index] значение UINT16_MAX
```

<a id="sym-1349735"></a>

## UE::Preshader2::FPrintContext::GetParameterAtOffset

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1695 · function

```
const FScriptName UE::Preshader2::FPrintContext::GetParameterAtOffset(int32 Offset,int32 & OutComponentStart)
```

AST · строки 1695–1706

```
1697 Если (Offset < ParameterLookup.Num() && ParameterLookup[Offset] != UINT16_MAX)
1699   Объявляет — FPrintParameterInfo ParameterInfo = ParameterInfos[ParameterLookup[Offset]];
1700   Записывает в OutComponentStart значение ParameterInfo.bDouble ? (Offset - ParameterInfo.Offset) / 2 : Offset - ParameterInfo.Offset
1701   Возвращает ParameterInfo.Name
1704 Записывает в OutComponentStart значение 0
1705 Возвращает FScriptName()
```

<a id="sym-1349736"></a>

## UE::Preshader2::FPrintContext::AppendUniformLocation

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1708 · function

```
void UE::Preshader2::FPrintContext::AppendUniformLocation(EPreshader2Type Type,int32 Dimension,int32 Offset,int32 ComponentStart,FString & InoutResult,FScriptName ParameterName={})
```

AST · строки 1708–1748

```
1710 Если (bPreFixup)
1713   Вызывает InoutResult.Appendf(TEXT("_%d%s"), Offset, GPreshader2LinearSwizzles[ComponentStart][Dimension])
1715 Иначе
1723   Объявляет — int32 WordCount = Type == EPreshader2Type::Double || Type == EPreshader2Type::LWC ? Dimension * 2 : Dimension;
1724   Объявляет — bool bNeedComma = false;
1725   Цикл с условием — while (WordCount > 0)
1727     Если (bNeedComma)
1729       Вызывает InoutResult.Append(TEXT(", "))
1731     Записывает в bNeedComma значение true
1734     Объявляет — int32 WordsToPrint = FMath::Min(4 - Offset % 4, WordCount);
1735     Вызывает InoutResult.Appendf(TEXT("[%d]%s"), Offset / 4, GPreshader2LinearSwizzles[Offset % 4][WordsToPrint])
1737     Обновляет WordCount операцией -= с WordsToPrint
1738     Обновляет Offset операцией += с WordsToPrint
1742 Если (!ParameterName.IsNone())
1744   Вызывает InoutResult.Append(TEXT(" \""))
1745   Вызывает InoutResult.Append(*ParameterName.ToString())
1746   Вызывает InoutResult.AppendChar(TEXT('\"'))
```

<a id="sym-1349737"></a>

## UE::Preshader2::UnaryPrint

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1764 · function

```
void UE::Preshader2::UnaryPrint(FPrintContext & Context,EPreshader2Opcode Opcode,EPreshader2Type & Type,int32 Dimension,int32 ResultOffset,int32 AOffset)
```

AST · строки 1764–1783

```
1768 Обновляет Dimension операцией &= с 0x7
1770 Объявляет — int32 ComponentStart;
1771 Объявляет — FScriptName ParameterName = Context.GetParameterAtOffset(AOffset, ComponentStart);
1772 Объявляет — const TCHAR* TypeName = GPreshader2TypeNames[(int32)Type];
1773 Объявляет — const TCHAR* DimensionName = GPreshader2DimensionNames[Dimension];
1775 Объявляет — FString Result;
1776 Вызывает Context.AppendUniformLocation(Type, Opcode == EPreshader2Opcode::Length ? 1 : Dimension, ResultOffset, 0, Result)
1777 Вызывает Result.Appendf(TEXT(" = %s("), GPreshader2OpcodeNames[(int32)Opcode])
1778 Вызывает Context.AppendUniformLocation(Type, Dimension, AOffset, 0, Result, ParameterName)
1779 Вызывает Result.Appendf(TEXT(")  %s%s"), TypeName, DimensionName)
1781 Вызывает Context.Instructions.Add(Result)
1782 Вызывает Context.MarkOffsetWritten(ResultOffset, Dimension, Type == EPreshader2Type::Double)
```

<a id="sym-1349738"></a>

## UE::Preshader2::BinaryPrint

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1785 · function

```
void UE::Preshader2::BinaryPrint(FPrintContext & Context,EPreshader2Opcode Opcode,EPreshader2Type Type,int32 Dimension,int32 ResultOffset,int32 AOffset,int32 BOffset,int32 AInc,int32 BInc)
```

AST · строки 1785–1804

```
1787 Объявляет — int32 AComponent;
1788 Объявляет — int32 BComponent;
1789 Объявляет — FScriptName AParameter = Context.GetParameterAtOffset(AOffset, AComponent);
1790 Объявляет — FScriptName BParameter = Context.GetParameterAtOffset(BOffset, BComponent);
1791 Объявляет — const TCHAR* TypeName = GPreshader2TypeNames[(int32)Type];
1792 Объявляет — const TCHAR* DimensionName = GPreshader2DimensionNames[Dimension];
1794 Объявляет — FString Result;
1795 Вызывает Context.AppendUniformLocation(Type, Opcode == EPreshader2Opcode::Dot ? 1 : Dimension, ResultOffset, 0, Result)
1796 Вызывает Result.Appendf(TEXT(" = %s("), GPreshader2OpcodeNames[(int32)Opcode])
1797 Вызывает Context.AppendUniformLocation(Type, AInc ? Dimension : 1, AOffset, 0, Result, AParameter)
1798 Вызывает Result.Append(TEXT(", "))
1799 Вызывает Context.AppendUniformLocation(Type, BInc ? Dimension : 1, BOffset, 0, Result, BParameter)
1800 Вызывает Result.Appendf(TEXT(")  %s%s"), TypeName, DimensionName)
1802 Вызывает Context.Instructions.Add(Result)
1803 Вызывает Context.MarkOffsetWritten(ResultOffset, Dimension, Type == EPreshader2Type::Double)
```

<a id="sym-1349739"></a>

## UE::Preshader2::BinaryPrintConst

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1806 · function

```
void UE::Preshader2::BinaryPrintConst(FPrintContext & Context,EPreshader2Opcode Opcode,EPreshader2Type Type,int32 Dimension,int32 ResultOffset,int32 AOffset,const uint8 * & BData,int32 AInc,int32 BInc)
```

AST · строки 1806–1848

```
1809 Объявляет — double BDataCopy[4];
1810 Объявляет — int32 CopyNum = BInc ? Dimension : 1;
1811 Объявляет — int32 CopySize = CopyNum * (Type == EPreshader2Type::Double ? 8 : 4);
1812 Вызывает FMemory::Memcpy(BDataCopy, BData, CopySize)
1815 Обновляет BData операцией += с CopySize
1817 Объявляет — int32 AComponent;
1818 Объявляет — FScriptName AParameter = Context.GetParameterAtOffset(AOffset, AComponent);
1819 Объявляет — const TCHAR* TypeName = GPreshader2TypeNames[(int32)Type];
1820 Объявляет — const TCHAR* DimensionName = GPreshader2DimensionNames[Dimension];
1821 Объявляет — const TCHAR* ADimension = GPreshader2DimensionNames[AInc ? Dimension : 1];
1823 Объявляет — FString Result;
1824 Вызывает Context.AppendUniformLocation(Type, Dimension, ResultOffset, 0, Result)
1825 Вызывает Result.Appendf(TEXT(" = %s("), GPreshader2OpcodeNames[(int32)Opcode])
1826 Вызывает Context.AppendUniformLocation(Type, AInc ? Dimension : 1, AOffset, 0, Result, AParameter)
1827 Вызывает Result.Append(TEXT(", { "))
1829 Объявляет — int32 BNum = BInc ? Dimension : 1;
1830 Цикл — for (int32 Index = 0; Index < BNum; Index++)
1832   Если (Index)
1834     Вызывает Result.Append(TEXT(", "))
1836   Выбор ветви — switch (Type)
1838     Ветка EPreshader2Type::Float
1838       Вызывает Result.Appendf(TEXT("%ff"), AsFloat(BDataCopy, 0, Index))
1838       Выходит из ближайшего цикла или switch — break;
1839     Ветка EPreshader2Type::Integer
1839       Вызывает Result.Appendf(TEXT("%d"), AsInt(BDataCopy, 0, Index))
1839       Выходит из ближайшего цикла или switch — break;
1840     Ветка EPreshader2Type::Double
1841     Ветка EPreshader2Type::LWC
1841       Вызывает Result.Appendf(TEXT("%lf"), AsDouble(BDataCopy, 0, Index))
1841       Выходит из ближайшего цикла или switch — break;
1844 Вызывает Result.Appendf(TEXT(" })  %s%s"), TypeName, DimensionName)
1846 Вызывает Context.Instructions.Add(Result)
1847 Вызывает Context.MarkOffsetWritten(ResultOffset, Dimension, Type == EPreshader2Type::Double)
```

<a id="sym-1349740"></a>

## UE::Preshader2::OpPrint

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1850 · function

```
void UE::Preshader2::OpPrint(const FOpMove &,FPrintContext & Context,EPreshader2Opcode Opcode,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

AST · строки 1850–1904

```
1852 Объявляет — uint8 CountData = OpcodePtr[0];
1853 Записывает в ResultOffset значение FetchOffset(OpcodePtr + 1)
1854 Обновляет OpcodePtr операцией += с 3
1857 Объявляет — uint8 MoveNum = (CountData & 0x3);
1858 Объявляет — uint8 MoveSizes[4] = { ((CountData >> 2) & 0x3), // 2 bit first move size ((CountData >> 4) & 0x3), // 2 bit second move size ((ResultOffset >> 15) & 0x1), // 1 bit third move size 0 // 0 bit implicit fourth move size };
1865 Записывает в Type значение (EPreshader2Type)(CountData >> 6)
1866 Обновляет ResultOffset операцией &= с 0x7fff
1869 Записывает в Dimension значение 0
1870 Цикл — for (int32 MoveIndex = 0; MoveIndex <= MoveNum; ++MoveIndex)
1872   Обновляет Dimension операцией += с MoveSizes[MoveIndex] + 1
1875 Объявляет — int32 ElementSizeInWords = Type == EPreshader2Type::Double ? 2 : 1;
1877 Объявляет — const TCHAR* TypeName = GPreshader2TypeNames[(int32)Type];
1878 Объявляет — const TCHAR* DimensionName = GPreshader2DimensionNames[MoveNum + 1];
1880 Объявляет — FString Result;
1881 Вызывает Context.AppendUniformLocation(Type, Dimension, ResultOffset, 0, Result)
1882 Вызывает Result.Append(TEXT(" = Move("))
1884 Объявляет — bool bFirstElement = true;
1885 Цикл — for (int32 MoveIndex = 0; MoveIndex <= MoveNum; ++MoveIndex, OpcodePtr += 2)
1887   Объявляет — int32 SourceOffset = FetchOffset(OpcodePtr);
1889   Цикл — for (int32 MoveWord = 0; MoveWord <= MoveSizes[MoveIndex]; ++MoveWord)
1891     Если (!bFirstElement)
1893       Вызывает Result.Append(TEXT(", "))
1895     Записывает в bFirstElement значение false
1897     Вызывает Context.AppendUniformLocation(Type, ElementSizeInWords, SourceOffset + MoveWord * ElementSizeInWords, 0, Result)
1900 Вызывает Result.Appendf(TEXT(")  %s%s"), TypeName, DimensionName)
1902 Вызывает Context.Instructions.Add(Result)
1903 Вызывает Context.MarkOffsetWritten(ResultOffset, Dimension, Type == EPreshader2Type::Double)
```

<a id="sym-1349741"></a>

## UE::Preshader2::OpPrint

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1906 · function

```
void UE::Preshader2::OpPrint(const FOpMoveForFixup &,FPrintContext & Context,EPreshader2Opcode Opcode,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

AST · строки 1906–1943

```
1908 Записывает в Dimension значение OpcodePtr[0]
1909 Записывает в ResultOffset значение FetchOffset(OpcodePtr + 1)
1910 Объявляет — uint8 ComponentStart = OpcodePtr[3];
1911 Записывает в Type значение (EPreshader2Type)(Dimension >> 6)
1912 Записывает в Dimension значение Dimension & 0x7
1913 Обновляет OpcodePtr операцией += с 4
1915 Объявляет — const TCHAR* TypeName = GPreshader2TypeNames[(int32)Type];
1916 Объявляет — const TCHAR* DimensionName = GPreshader2DimensionNames[Dimension];
1918 Объявляет — TArray<uint16, TFixedAllocator<4>> SourceOffsets;
1919 Вызывает SourceOffsets.SetNumUninitialized(Dimension)
1920 Цикл — for (int32 RegisterIndex = 0; RegisterIndex < Dimension; RegisterIndex++, OpcodePtr += 2)
1922   Записывает в SourceOffsets[RegisterIndex] значение FetchOffset(OpcodePtr)
1924 Объявляет — TConstArrayView<uint8> SourceRegisters(OpcodePtr, Dimension);
1925 Обновляет OpcodePtr операцией += с Dimension
1927 Объявляет — FString Result;
1928 Вызывает Context.AppendUniformLocation(Type, Dimension, ResultOffset, ComponentStart, Result)
1929 Вызывает Result.Append(TEXT(" = MoveForFixup("))
1931 Цикл — for (int32 Index = 0; Index < Dimension; ++Index)
1933   Если (Index)
1935     Вызывает Result.Append(TEXT(", "))
1937   Вызывает Result.Appendf(TEXT("_%d%s"), (int32)SourceOffsets[Index], GPreshader2LinearSwizzles[SourceRegisters[Index]][1])
1939 Вызывает Result.Appendf(TEXT(")  %s%s"), TypeName, DimensionName)
1941 Вызывает Context.Instructions.Add(Result)
1942 Вызывает Context.MarkOffsetWritten(ResultOffset, Dimension, Type == EPreshader2Type::Double)
```

<a id="sym-1349742"></a>

## UE::Preshader2::OpPrint

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1945 · function

```
void UE::Preshader2::OpPrint(const FOpConstant &,FPrintContext & Context,EPreshader2Opcode Opcode,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

AST · строки 1945–1987

```
1948 Записывает в ResultOffset значение FetchOffset(OpcodePtr)
1949 Записывает в Dimension значение OpcodePtr[2]
1950 Записывает в Type значение (EPreshader2Type)(Dimension >> 6)
1951 Записывает в Dimension значение Dimension & 0x7
1954 Объявляет — double DataCopy[4];
1955 Объявляет — const uint8* DataPtr = OpcodePtr + 3;
1956 Объявляет — int32 ElementSize = Type == EPreshader2Type::Double ? 8 : 4;
1957 Объявляет — int32 CopySize = Dimension * ElementSize;
1958 Вызывает FMemory::Memcpy(DataCopy, DataPtr, CopySize)
1960 Записывает в OpcodePtr значение DataPtr + CopySize
1962 Объявляет — const TCHAR* TypeName = GPreshader2TypeNames[(int32)Type];
1963 Объявляет — const TCHAR* DimensionName = GPreshader2DimensionNames[Dimension];
1965 Объявляет — FString Result;
1966 Вызывает Context.AppendUniformLocation(Type, Dimension, ResultOffset, 0, Result)
1967 Вызывает Result.Append(TEXT(" = Constant({ "))
1969 Цикл — for (int32 Index = 0; Index < Dimension; Index++)
1971   Если (Index)
1973     Вызывает Result.Append(TEXT(", "))
1975   Выбор ветви — switch (Type)
1977     Ветка EPreshader2Type::Float
1977       Вызывает Result.Appendf(TEXT("%ff"), AsFloat(DataCopy, 0, Index))
1977       Выходит из ближайшего цикла или switch — break;
1978     Ветка EPreshader2Type::Integer
1978       Вызывает Result.Appendf(TEXT("%d"), AsInt(DataCopy, 0, Index))
1978       Выходит из ближайшего цикла или switch — break;
1979     Ветка EPreshader2Type::Double
1980     Ветка EPreshader2Type::LWC
1980       Вызывает Result.Appendf(TEXT("%lf"), AsDouble(DataCopy, 0, Index))
1980       Выходит из ближайшего цикла или switch — break;
1983 Вызывает Result.Appendf(TEXT(" })  %s%s"), TypeName, DimensionName)
1985 Вызывает Context.Instructions.Add(Result)
1986 Вызывает Context.MarkOffsetWritten(ResultOffset, Dimension, Type == EPreshader2Type::Double)
```

<a id="sym-1349743"></a>

## UE::Preshader2::OpPrint

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 1989 · function

```
void UE::Preshader2::OpPrint(const FOpRuntimeVirtualTextureUniform &,FPrintContext & Context,EPreshader2Opcode Opcode,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

AST · строки 1989–2012

```
1991 Записывает в ResultOffset значение FetchOffset(OpcodePtr)
1992 Записывает в Dimension значение OpcodePtr[2]
1993 Записывает в Type значение (EPreshader2Type)(Dimension >> 6)
1994 Записывает в Dimension значение Dimension & 0x7
1997 Объявляет — FHashedMaterialParameterInfo ParameterInfo;
1998 Записывает в OpcodePtr значение FetchHashedMaterialParameterInfo(Context.Names, OpcodePtr + 3, ParameterInfo)
2001 Объявляет — int32 TextureIndex;
2002 Объявляет — int32 VectorIndex;
2003 Вызывает FetchDataValue(OpcodePtr, TextureIndex)
2004 Вызывает FetchDataValue(OpcodePtr, VectorIndex)
2006 Объявляет — FString Result;
2007 Вызывает Context.AppendUniformLocation(Type, Dimension, ResultOffset, 0, Result)
2008 Вызывает Result.Appendf(TEXT(" = RuntimeVirtualTexture(\"%s\", %d, %d)  %s%d"), *ParameterInfo.GetName().ToString(), TextureIndex, VectorIndex, GPreshader2TypeNames[(int32)Type], (int32)Dimension)
2010 Вызывает Context.Instructions.Add(Result)
2011 Вызывает Context.MarkOffsetWritten(ResultOffset, 8, false)
```

<a id="sym-1349744"></a>

## UE::Preshader2::PrintTextureOp

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2014 · function

```
void UE::Preshader2::PrintTextureOp(FPrintContext & Context,EPreshader2Opcode Opcode,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

AST · строки 2014–2038

```
2016 Записывает в ResultOffset значение FetchOffset(OpcodePtr)
2017 Записывает в Dimension значение OpcodePtr[2]
2018 Записывает в Type значение (EPreshader2Type)(Dimension >> 6)
2019 Записывает в Dimension значение Dimension & 0x7
2022 Объявляет — FHashedMaterialParameterInfo ParameterInfo;
2023 Записывает в OpcodePtr значение FetchHashedMaterialParameterInfo(Context.Names, OpcodePtr + 3, ParameterInfo)
2026 Объявляет — int32 TextureIndex;
2027 Вызывает FetchDataValue(OpcodePtr, TextureIndex)
2030 Записывает в Type значение EPreshader2Type::Float
2032 Объявляет — FString Result;
2033 Вызывает Context.AppendUniformLocation(Type, Dimension, ResultOffset, 0, Result)
2034 Вызывает Result.Appendf(TEXT(" = %s(\"%s\", %d)  %s%d"), GPreshader2OpcodeNames[(int32)Opcode], *ParameterInfo.GetName().ToString(), TextureIndex, GPreshader2TypeNames[(int32)Type], (int32)Dimension)
2036 Вызывает Context.Instructions.Add(Result)
2037 Вызывает Context.MarkOffsetWritten(ResultOffset, Dimension, false)
```

<a id="sym-1349745"></a>

## UE::Preshader2::OpPrint

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2040 · function

```
void UE::Preshader2::OpPrint(const FOpTexelSize &,FPrintContext & Context,EPreshader2Opcode Opcode,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

Передаёт управление PrintTextureOp с аргументами Context, Opcode, OpcodePtr, Type, Dimension, ResultOffset. Сам вызов записан как отдельная инструкция.

AST · строки 2040–2043

```
2042 Вызывает PrintTextureOp(Context, Opcode, OpcodePtr, Type, Dimension, ResultOffset)
```

<a id="sym-1349746"></a>

## UE::Preshader2::OpPrint

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2045 · function

```
void UE::Preshader2::OpPrint(const FOpTextureSize &,FPrintContext & Context,EPreshader2Opcode Opcode,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

Передаёт управление PrintTextureOp с аргументами Context, Opcode, OpcodePtr, Type, Dimension, ResultOffset. Сам вызов записан как отдельная инструкция.

AST · строки 2045–2048

```
2047 Вызывает PrintTextureOp(Context, Opcode, OpcodePtr, Type, Dimension, ResultOffset)
```

<a id="sym-1349747"></a>

## UE::Preshader2::OpPrint

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2050 · function

```
void UE::Preshader2::OpPrint(const FOpExternalTextureCoordinateScaleRotation &,FPrintContext & Context,EPreshader2Opcode Opcode,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2050–2050

```
2050 Вызывает checkNoEntry()
```

<a id="sym-1349748"></a>

## UE::Preshader2::OpPrint

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2051 · function

```
void UE::Preshader2::OpPrint(const FOpExternalTextureCoordinateOffset &,FPrintContext & Context,EPreshader2Opcode Opcode,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2051–2051

```
2051 Вызывает checkNoEntry()
```

<a id="sym-1349749"></a>

## UE::Preshader2::OpPrint

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2052 · function

```
void UE::Preshader2::OpPrint(const FOpSparseVolumeTextureUniform &,FPrintContext & Context,EPreshader2Opcode Opcode,const uint8 * & OpcodePtr,EPreshader2Type & Type,int32 & Dimension,int32 & ResultOffset)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2052–2052

```
2052 Вызывает checkNoEntry()
```

<a id="sym-1349750"></a>

## UE::Preshader2::Print

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2153 · function

```
void UE::Preshader2::Print(const UE::Shader::FPreshaderData & Preshader,TConstArrayView<FPrintParameterInfo> ParameterMap,TArray<FString> & OutInstructions)
```

AST · строки 2153–2191

```
2155 Объявляет — FPrintContext Context(ParameterMap, Preshader.Names, Preshader.bPreFixup, OutInstructions);
2158 Объявляет — const uint8* OpcodePtr = Preshader.Data.GetData();
2159 Объявляет — const uint8* OpcodeEnd = OpcodePtr + Preshader.Data.Num();
2162 Объявляет — EPreshader2Type Type = EPreshader2Type::Float;
2163 Объявляет — int32 Dimension = 0;
2164 Объявляет — int32 ResultOffset = 0;
2166 Цикл с условием — while (OpcodePtr < OpcodeEnd)
2168   Объявляет — const EPreshader2Opcode Opcode = (EPreshader2Opcode)*OpcodePtr;
2169   Операция — OpcodePtr++
2173   Объявляет — int32 AOffset = ResultOffset;
2179   Объявляет — const uint8* ResultSrc = OpcodePtr;
2182   Объявляет — int32 BOffset;
2183   Объявляет — int32 AInc;
2184   Объявляет — int32 BInc;
2186   Выбор ветви — switch (Opcode)
2188     Операция — #include "Shader/Preshader2Opcodes.inl"
```

<a id="sym-1349751"></a>

## UE::Preshader2::FUnitTestValue::GetData

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2215 · function

```
void * UE::Preshader2::FUnitTestValue::GetData(EPreshader2Type Type)
```

AST · строки 2215–2224

```
2217 Выбор ветви — switch (Type)
2219   Ветка EPreshader2Type::Float
2219     Возвращает &Float
2220   Ветка EPreshader2Type::Double
2220     Возвращает &Double
2221   Ветка EPreshader2Type::Integer
2221     Возвращает &Integer[0]
2222   Ветка default
2222     Возвращает &LWC[0]
```

<a id="sym-1349752"></a>

## UE::Preshader2::FUnitTestValue::GetData

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2226 · function

```
const void * UE::Preshader2::FUnitTestValue::GetData(EPreshader2Type Type) const
```

AST · строки 2226–2229

```
2228 Возвращает const_cast<FUnitTestValue*>(this)->GetData(Type)
```

<a id="sym-1349753"></a>

## UE::Preshader2::FUnitTestValue::GetElementSize

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2231 · function

```
int32 UE::Preshader2::FUnitTestValue::GetElementSize(EPreshader2Type Type)
```

AST · строки 2231–2234

```
2233 Возвращает ((Type == EPreshader2Type::Double) || (Type == EPreshader2Type::LWC)) ? 8 : 4
```

<a id="sym-1349754"></a>

## UE::Preshader2::FUnitTestValue::InitLWCData

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2237 · function

```
void UE::Preshader2::FUnitTestValue::InitLWCData()
```

AST · строки 2237–2246

```
2239 Цикл — for (int32 Index = 0; Index < 4; ++Index)
2241   Объявляет — FLargeWorldRenderScalar LWCValue(Double[Index]);
2243   Записывает в LWC[Index*2 + 0] значение LWCValue.GetTile()
2244   Записывает в LWC[Index*2 + 1] значение LWCValue.GetOffset()
```

<a id="sym-1349755"></a>

## UE::Preshader2::FUnitTestContext::FUnitTestContext

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2259 · function

```
UE::Preshader2::FUnitTestContext::FUnitTestContext(EPreshader2Opcode InOp)
```

AST · строки 2259–2264

```
2260 Инициализирует — : Op(InOp)
2262 Вызывает FMemory::Memset(UnusedMemoryPattern, UnusedByte)
2263 Вызывает FMemory::Memset(ResultsBuffer, UnusedByte)
```

<a id="sym-1349756"></a>

## UE::Preshader2::FUnitTestContext::SetInput

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2266 · function

```
void UE::Preshader2::FUnitTestContext::SetInput(uint16 Offset,EPreshader2Type Type,int32 InputDimension,const FUnitTestValue & Input)
```

AST · строки 2266–2269

```
2268 Вызывает FMemory::Memcpy(&ResultsBuffer[Offset], Input.GetData(Type), InputDimension * FUnitTestValue::GetElementSize(Type))
```

<a id="sym-1349757"></a>

## UE::Preshader2::FUnitTestContext::EvaluateTest

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2271 · function

```
void UE::Preshader2::FUnitTestContext::EvaluateTest(FUnitTestValue & ExpectedOutput,EPreshader2Type Type,int32 InputDimension,int32 OutputDimension=INDEX_NONE,bool bCheckUnused=true)
```

AST · строки 2271–2293

```
2273 Объявляет — UE::Shader::FPreshaderDataContext DataContext(PreshaderData, ResultsBuffer);
2276 Записывает в OutputDimension значение (OutputDimension == INDEX_NONE) ? InputDimension : OutputDimension
2278 Объявляет — uint32 DataSize = OutputDimension * FUnitTestValue::GetElementSize(Type);
2280 Вызывает Evaluate(DataContext)
2282 Вызывает checkf(FMemory::Memcmp(ResultsBuffer.GetData(), ExpectedOutput.GetData(Type), DataSize) == 0, TEXT("Unit Test Fail:  %s  %d  %d"), GPreshader2OpcodeNames[(int32)Op], (int32)Type, InputDimension)
2285 Если (bCheckUnused)
2287   Вызывает checkf(FMemory::Memcmp((uint8*)ResultsBuffer.GetData() + DataSize, UnusedMemoryPattern, 32 - DataSize) == 0, TEXT("Unit Test Failed:  %s  %d  %d"), GPreshader2OpcodeNames[(int32)Op], (int32)Type, InputDimension)
2291 Вызывает FMemory::Memset(ResultsBuffer, UnusedByte)
2292 Вызывает PreshaderData.Data.Empty()
```

<a id="sym-1349758"></a>

## UE::Preshader2::UnitTestUnaryOp

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2296 · function

```
void UE::Preshader2::UnitTestUnaryOp(EPreshader2Opcode Op,FUnitTestValue & Input,FUnitTestValue & ExpectedOutput)
```

AST · строки 2296–2327

```
2298 Объявляет — FUnitTestContext Context(Op);
2299 Объявляет — int32 TypesToTest = Op < EPreshader2Opcode::UnaryNoInt ? 3 : 2;
2301 Цикл — for (int32 Dimension = 1; Dimension <= 4; ++Dimension)
2303   Цикл — for (int32 TypeIndex = 0; TypeIndex < TypesToTest; ++TypeIndex)
2305     Объявляет — EPreshader2Type Type = (EPreshader2Type)TypeIndex;
2306     Объявляет — uint32 DataSize = Dimension * FUnitTestValue::GetElementSize(Type);
2309     Вызывает EmitUnaryOp(Context.PreshaderData, Op, Type, Dimension, 0, 8, false)
2311     Вызывает Context.SetInput(8, Type, Dimension, Input)
2312     Вызывает Context.EvaluateTest(ExpectedOutput, Type, Dimension)
2315     Вызывает EmitUnaryOp(Context.PreshaderData, Op, Type, Dimension, 0, 0, false)
2317     Вызывает Context.SetInput(0, Type, Dimension, Input)
2318     Вызывает Context.EvaluateTest(ExpectedOutput, Type, Dimension)
2321     Вызывает EmitConstantOp(Context.PreshaderData, Type, Dimension, 0, Input.GetData(Type))
2322     Вызывает EmitUnaryOp(Context.PreshaderData, Op, Type, Dimension, 0, 0, true)
2324     Вызывает Context.EvaluateTest(ExpectedOutput, Type, Dimension)
```

<a id="sym-1349759"></a>

## UE::Preshader2::UnitTestBinaryOp

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2329 · function

```
void UE::Preshader2::UnitTestBinaryOp(EPreshader2Opcode Op,FUnitTestValue & InputA,FUnitTestValue & InputB,bool bScalarA,bool bScalarB,FUnitTestValue & ExpectedOutput)
```

AST · строки 2329–2391

```
2331 Объявляет — FUnitTestContext Context(Op);
2332 Объявляет — int32 TypesToTest = Op < EPreshader2Opcode::BinaryNoInt ? 3 : 2;
2334 Цикл — for (int32 Dimension = 1; Dimension <= 4; ++Dimension)
2336   Цикл — for (int32 TypeIndex = 0; TypeIndex < TypesToTest; ++TypeIndex)
2338     Объявляет — EPreshader2Type Type = (EPreshader2Type)TypeIndex;
2339     Объявляет — uint32 DataSize = Dimension * FUnitTestValue::GetElementSize(Type);
2342     Вызывает EmitBinaryOp(Context.PreshaderData, Op, Type, Dimension, 0, 8, 16, bScalarA, bScalarB)
2344     Вызывает Context.SetInput(8, Type, bScalarA ? 1 : Dimension, InputA)
2345     Вызывает Context.SetInput(16, Type, bScalarB ? 1 : Dimension, InputB)
2346     Вызывает Context.EvaluateTest(ExpectedOutput, Type, Dimension)
2349     Вызывает EmitBinaryOp(Context.PreshaderData, Op, Type, Dimension, 0, 0, 16, bScalarA, bScalarB)
2351     Вызывает Context.SetInput(0, Type, bScalarA ? 1 : Dimension, InputA)
2352     Вызывает Context.SetInput(16, Type, bScalarB ? 1 : Dimension, InputB)
2353     Вызывает Context.EvaluateTest(ExpectedOutput, Type, Dimension)
2356     Если (bScalarA == false)
2359       Вызывает EmitConstantOp(Context.PreshaderData, Type, bScalarA ? 1 : Dimension, 0, InputA.GetData(Type))
2360       Вызывает EmitBinaryOp(Context.PreshaderData, Op, Type, Dimension, 0, 0, 16, bScalarA, bScalarB, true)
2362       Вызывает Context.SetInput(16, Type, bScalarB ? 1 : Dimension, InputB)
2363       Вызывает Context.EvaluateTest(ExpectedOutput, Type, Dimension)
2369     Вызывает EmitBinaryConstOp(Context.PreshaderData, Op, Type, Dimension, 0, 8, InputB.GetData(Type), bScalarA, bScalarB)
2371     Вызывает Context.SetInput(8, Type, bScalarA ? 1 : Dimension, InputA)
2372     Вызывает Context.EvaluateTest(ExpectedOutput, Type, Dimension)
2375     Вызывает EmitBinaryConstOp(Context.PreshaderData, Op, Type, Dimension, 0, 0, InputB.GetData(Type), bScalarA, bScalarB)
2377     Вызывает Context.SetInput(0, Type, bScalarA ? 1 : Dimension, InputA)
2378     Вызывает Context.EvaluateTest(ExpectedOutput, Type, Dimension)
2381     Если (bScalarA == false)
2384       Вызывает EmitConstantOp(Context.PreshaderData, Type, bScalarA ? 1 : Dimension, 0, InputA.GetData(Type))
2385       Вызывает EmitBinaryConstOp(Context.PreshaderData, Op, Type, Dimension, 0, 0, InputB.GetData(Type), bScalarA, bScalarB, true)
2387       Вызывает Context.EvaluateTest(ExpectedOutput, Type, Dimension)
```

<a id="sym-1349760"></a>

## UE::Preshader2::UnitTestCast

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2393 · function

```
void UE::Preshader2::UnitTestCast()
```

AST · строки 2393–2442

```
2395 Объявляет — FUnitTestContext Context(EPreshader2Opcode::Cast);
2396 Объявляет — FUnitTestValue Input { FVector4f(10000000, 10, 100, 1000), FVector4(10000000, 10, 100, 1000), { 10000000, 10, 100, 1000 }, };
2402 Вызывает Input.InitLWCData()
2404 Цикл — for (int32 Dimension = 1; Dimension <= 4; ++Dimension)
2406   Цикл — for (int32 DestTypeIndex = 0; DestTypeIndex <= (int32)EPreshader2Type::LWC; ++DestTypeIndex)
2408     Объявляет — EPreshader2Type DestType = (EPreshader2Type)DestTypeIndex;
2409     Объявляет — int32 DestDataSize = Dimension * (DestType == EPreshader2Type::LWC ? 8 : FUnitTestValue::GetElementSize(DestType));
2411     Цикл — for (int32 SrcTypeIndex = 0; SrcTypeIndex <= (int32)EPreshader2Type::Integer; ++SrcTypeIndex)
2413       Объявляет — EPreshader2Type SrcType = (EPreshader2Type)SrcTypeIndex;
2416       Если (SrcType == DestType)
2418         Переходит к следующей итерации — continue;
2421       Вызывает EmitUnaryOp(Context.PreshaderData, EPreshader2Opcode::Cast, SrcType, Dimension, 0, 8, false, DestType)
2423       Вызывает Context.SetInput(8, SrcType, Dimension, Input)
2424       Вызывает Context.EvaluateTest(Input, DestType, Dimension)
2427       Вызывает EmitUnaryOp(Context.PreshaderData, EPreshader2Opcode::Cast, SrcType, Dimension, 0, 0, false, DestType)
2430       Объявляет — bool bCheckUnused = FUnitTestValue::GetElementSize(SrcType) <= FUnitTestValue::GetElementSize(DestType);
2431       Вызывает Context.SetInput(0, SrcType, Dimension, Input)
2432       Вызывает Context.EvaluateTest(Input, DestType, Dimension, Dimension, bCheckUnused)
2435       Вызывает EmitConstantOp(Context.PreshaderData, SrcType, Dimension, 0, Input.GetData(SrcType))
2436       Вызывает EmitUnaryOp(Context.PreshaderData, EPreshader2Opcode::Cast, SrcType, Dimension, 0, 0, true, DestType)
2438       Вызывает Context.EvaluateTest(Input, DestType, Dimension, Dimension, bCheckUnused)
```

<a id="sym-1349761"></a>

## UE::Preshader2::UnitTestLength

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2444 · function

```
void UE::Preshader2::UnitTestLength()
```

AST · строки 2444–2491

```
2446 Объявляет — FUnitTestContext Context(EPreshader2Opcode::Length);
2447 Объявляет — FUnitTestValue Input { FVector4f(10, 20, 30, 40), FVector4(10, 20, 30, 40), };
2452 Объявляет — FUnitTestValue ExpectedResult;
2455 Объявляет — const int32 OutputDimension = 1;
2457 Цикл — for (int32 Dimension = 2; Dimension <= 4; ++Dimension)
2459   Выбор ветви — switch (Dimension)
2461     Ветка 2
2462       Записывает в ExpectedResult.Float[0] значение FVector2f(Input.Float).Length()
2463       Записывает в ExpectedResult.Double[0] значение FVector2d(Input.Double).Length()
2464       Выходит из ближайшего цикла или switch — break;
2465     Ветка 3
2466       Записывает в ExpectedResult.Float[0] значение FVector3f(Input.Float).Length()
2467       Записывает в ExpectedResult.Double[0] значение FVector3d(Input.Double).Length()
2468       Выходит из ближайшего цикла или switch — break;
2469     Ветка 4
2470       Записывает в ExpectedResult.Float[0] значение FMath::Sqrt(Dot4(Input.Float, Input.Float))
2471       Записывает в ExpectedResult.Double[0] значение FMath::Sqrt(Dot4(Input.Double, Input.Double))
2472       Выходит из ближайшего цикла или switch — break;
2475   Цикл — for (int32 TypeIndex = 0; TypeIndex <= 1; ++TypeIndex)
2477     Объявляет — EPreshader2Type Type = (EPreshader2Type)TypeIndex;
2479     Вызывает EmitUnaryOp(Context.PreshaderData, EPreshader2Opcode::Length, Type, Dimension, 0, 8, false)
2481     Вызывает Context.SetInput(8, Type, Dimension, Input)
2482     Вызывает Context.EvaluateTest(ExpectedResult, Type, Dimension, OutputDimension)
2485     Вызывает EmitUnaryOp(Context.PreshaderData, EPreshader2Opcode::Length, Type, Dimension, 0, 0, false)
2487     Вызывает Context.SetInput(0, Type, Dimension, Input)
2488     Вызывает Context.EvaluateTest(ExpectedResult, Type, Dimension, OutputDimension, /*bCheckUnused=*/ false)
```

<a id="sym-1349762"></a>

## UE::Preshader2::UnitTestNormalize

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2493 · function

```
void UE::Preshader2::UnitTestNormalize()
```

AST · строки 2493–2584

```
2495 Объявляет — FUnitTestContext Context(EPreshader2Opcode::Normalize);
2496 Объявляет — FUnitTestValue Input { FVector4f(10, 20, 30, 40), FVector4(10, 20, 30, 40), };
2503 Объявляет — const EPreshader2Type OutputType = EPreshader2Type::Float;
2505 Цикл — for (int32 Dimension = 2; Dimension <= 4; ++Dimension)
2507   Цикл — for (int32 TypeIndex = 0; TypeIndex <= 1; ++TypeIndex)
2509     Объявляет — EPreshader2Type Type = (EPreshader2Type)TypeIndex;
2512     Объявляет — FUnitTestValue ExpectedOutput;
2513     Если (Type == EPreshader2Type::Float)
2515       Выбор ветви — switch (Dimension)
2517         Ветка 2
2519           Объявляет — FVector2f Input2(Input.Float);
2520           Вызывает Input2.Normalize()
2521           Записывает в ExpectedOutput.Float значение FVector4f(Input2, FVector2f{})
2522           Выходит из ближайшего цикла или switch — break;
2524         Ветка 3
2526           Объявляет — FVector3f Input3(Input.Float);
2527           Вызывает Input3.Normalize()
2528           Записывает в ExpectedOutput.Float значение FVector4f(Input3, 0.0f)
2529           Выходит из ближайшего цикла или switch — break;
2531         Ветка default
2534           Объявляет — FQuat4f TempQuat = FQuat4f(Input.Float.X, Input.Float.Y, Input.Float.Z, Input.Float.W);
2535           Вызывает TempQuat.Normalize()
2536           Записывает в ExpectedOutput.Float значение FVector4f(TempQuat.X, TempQuat.Y, TempQuat.Z, TempQuat.W)
2537           Выходит из ближайшего цикла или switch — break;
2541     Иначе
2544       Выбор ветви — switch (Dimension)
2546         Ветка 2
2548           Объявляет — FVector2d Input2(Input.Double);
2549           Вызывает Input2.Normalize()
2550           Записывает в ExpectedOutput.Float значение FVector4f(FVector4(Input2, FVector2d{}))
2551           Выходит из ближайшего цикла или switch — break;
2553         Ветка 3
2555           Объявляет — FVector3d Input3(Input.Double);
2556           Вызывает Input3.Normalize()
2557           Записывает в ExpectedOutput.Float значение FVector4f(FVector4(Input3, 0.0))
2558           Выходит из ближайшего цикла или switch — break;
2560         Ветка default
2563           Объявляет — FQuat4d TempQuat = FQuat4d(Input.Double.X, Input.Double.Y, Input.Double.Z, Input.Double.W);
2564           Вызывает TempQuat.Normalize()
2565           Записывает в ExpectedOutput.Float значение FVector4f(FVector4(TempQuat.X, TempQuat.Y, TempQuat.Z, TempQuat.W))
2566           Выходит из ближайшего цикла или switch — break;
2572     Вызывает EmitUnaryOp(Context.PreshaderData, EPreshader2Opcode::Normalize, Type, Dimension, 0, 8, false)
2574     Вызывает Context.SetInput(8, Type, Dimension, Input)
2575     Вызывает Context.EvaluateTest(ExpectedOutput, OutputType, Dimension)
2578     Вызывает EmitUnaryOp(Context.PreshaderData, EPreshader2Opcode::Normalize, Type, Dimension, 0, 0, false)
2580     Вызывает Context.SetInput(0, Type, Dimension, Input)
2581     Вызывает Context.EvaluateTest(ExpectedOutput, OutputType, Dimension, Dimension, /*bCheckUnused=*/ Type == OutputType)
```

<a id="sym-1349763"></a>

## UE::Preshader2::UnitTestCross

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2586 · function

```
void UE::Preshader2::UnitTestCross(FUnitTestValue & InputA,FUnitTestValue & InputB)
```

AST · строки 2586–2613

```
2588 Объявляет — FUnitTestContext Context(EPreshader2Opcode::Cross);
2589 Объявляет — FUnitTestValue ExpectedOutput;
2590 Записывает в ExpectedOutput.Float значение InputA.Float ^ InputB.Float
2591 Записывает в ExpectedOutput.Double значение InputA.Double ^ InputB.Double
2593 Цикл — for (int32 TypeIndex = 0; TypeIndex < 2; ++TypeIndex)
2596   Объявляет — const int32 Dimension = 3;
2597   Объявляет — EPreshader2Type Type = (EPreshader2Type)TypeIndex;
2600   Вызывает EmitBinaryOp(Context.PreshaderData, EPreshader2Opcode::Cross, Type, Dimension, 0, 8, 16, false, false)
2602   Вызывает Context.SetInput(8, Type, Dimension, InputA)
2603   Вызывает Context.SetInput(16, Type, Dimension, InputB)
2604   Вызывает Context.EvaluateTest(ExpectedOutput, Type, Dimension)
2607   Вызывает EmitBinaryOp(Context.PreshaderData, EPreshader2Opcode::Cross, Type, Dimension, 0, 0, 16, false, false)
2609   Вызывает Context.SetInput(0, Type, Dimension, InputA)
2610   Вызывает Context.SetInput(16, Type, Dimension, InputB)
2611   Вызывает Context.EvaluateTest(ExpectedOutput, Type, Dimension)
```

<a id="sym-1349764"></a>

## UE::Preshader2::UnitTestDot

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2615 · function

```
void UE::Preshader2::UnitTestDot(FUnitTestValue & InputA,FUnitTestValue & InputB)
```

AST · строки 2615–2664

```
2617 Объявляет — FUnitTestContext Context(EPreshader2Opcode::Dot);
2620 Объявляет — const int32 OutputDimension = 1;
2622 Цикл — for (int32 Dimension = 1; Dimension <= 4; ++Dimension)
2624   Объявляет — FUnitTestValue ExpectedOutput;
2625   Выбор ветви — switch (Dimension)
2627     Ветка 1
2628       Записывает в ExpectedOutput.Float значение FVector4f(InputA.Float[0] * InputB.Float[0])
2629       Записывает в ExpectedOutput.Double значение FVector4(InputA.Double[0] * InputB.Double[0])
2630       Выходит из ближайшего цикла или switch — break;
2631     Ветка 2
2632       Записывает в ExpectedOutput.Float значение FVector4f(InputA.Float[0] * InputB.Float[0] + InputA.Float[1] * InputB.Float[1])
2633       Записывает в ExpectedOutput.Double значение FVector4(InputA.Double[0] * InputB.Double[0] + InputA.Double[1] * InputB.Double[1])
2634       Выходит из ближайшего цикла или switch — break;
2635     Ветка 3
2636       Записывает в ExpectedOutput.Float значение FVector4f(Dot3(InputA.Float, InputB.Float))
2637       Записывает в ExpectedOutput.Double значение FVector4(Dot3(InputA.Double, InputB.Double))
2638       Выходит из ближайшего цикла или switch — break;
2639     Ветка default
2640       Записывает в ExpectedOutput.Float значение FVector4f(Dot4(InputA.Float, InputB.Float))
2641       Записывает в ExpectedOutput.Double значение FVector4(Dot4(InputA.Double, InputB.Double))
2642       Выходит из ближайшего цикла или switch — break;
2645   Цикл — for (int32 TypeIndex = 0; TypeIndex < 2; ++TypeIndex)
2647     Объявляет — EPreshader2Type Type = (EPreshader2Type)TypeIndex;
2650     Вызывает EmitBinaryOp(Context.PreshaderData, EPreshader2Opcode::Dot, Type, Dimension, 0, 8, 16, false, false)
2652     Вызывает Context.SetInput(8, Type, Dimension, InputA)
2653     Вызывает Context.SetInput(16, Type, Dimension, InputB)
2654     Вызывает Context.EvaluateTest(ExpectedOutput, Type, Dimension, OutputDimension)
2657     Вызывает EmitBinaryOp(Context.PreshaderData, EPreshader2Opcode::Dot, Type, Dimension, 0, 0, 16, false, false)
2659     Вызывает Context.SetInput(0, Type, Dimension, InputA)
2660     Вызывает Context.SetInput(16, Type, Dimension, InputB)
2661     Вызывает Context.EvaluateTest(ExpectedOutput, Type, Dimension, OutputDimension, /*bCheckUnused=*/ false)
```

<a id="sym-1349765"></a>

## UE::Preshader2::UnitTestMove

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2667 · function

```
void UE::Preshader2::UnitTestMove(TConstArrayView<uint16> Pattern)
```

AST · строки 2667–2762

```
2669 Объявляет — int32 Dimension = Pattern.Num();
2671 Объявляет — TStaticArray<float, 32> ResultsBuffer;
2672 Объявляет — UE::Shader::FPreshaderData PreshaderData;
2674 Объявляет — const uint8 UnusedByte = 0xeb;
2675 Объявляет — uint64 UnusedMemoryPattern;
2676 Вызывает FMemory::Memset(UnusedMemoryPattern, UnusedByte)
2678 Объявляет — int32 DataSize;
2679 Объявляет — FUnitTestValue ExpectedOutput;
2680 Вызывает FMemory::Memset(ExpectedOutput, UnusedByte)
2682 Объявляет — EPreshader2Type Type = EPreshader2Type::Float;
2684 Вызывает FMemory::Memset(ResultsBuffer, UnusedByte)
2688 Цикл — for (int32 Index = 0; Index < Pattern.Num(); ++Index)
2690   Записывает в AsFloat(ResultsBuffer.GetData(), Pattern[Index], 0) значение Pattern[Index]
2691   Записывает в ExpectedOutput.Float[Index] значение Pattern[Index]
2695 Вызывает PreshaderData.Data.Empty()
2696 Вызывает EmitMoveOp(PreshaderData, Type, 0, Pattern)
2698 Объявляет — UE::Shader::FPreshaderDataContext DataContext(PreshaderData, ResultsBuffer);
2699 Вызывает Evaluate(DataContext)
2701 Записывает в DataSize значение Pattern.Num() * FUnitTestValue::GetElementSize(Type)
2702 Вызывает check(FMemory::Memcmp(ResultsBuffer.GetData(), ExpectedOutput.GetData(Type), DataSize) == 0)
2705 Цикл — for (uint16 Index = Pattern.Num(); Index < 8; ++Index)
2707   Если (Pattern.Contains(Index))
2710     Вызывает check(AsFloat(ResultsBuffer.GetData(), Index, 0) == (float)Index)
2712   Иначе
2715     Вызывает check(FMemory::Memcmp(&ResultsBuffer[Index], &UnusedMemoryPattern, sizeof(float)) == 0)
2722 Объявляет — TArray<uint16> PatternDouble;
2723 Перебор — for (uint16 PatternOffset : Pattern)
2725   Вызывает PatternDouble.Add(PatternOffset * 2)
2728 Записывает в Type значение EPreshader2Type::Double
2730 Вызывает FMemory::Memset(ResultsBuffer, UnusedByte)
2732 Цикл — for (int32 Index = 0; Index < PatternDouble.Num(); ++Index)
2734   Записывает в AsDouble(ResultsBuffer.GetData(), PatternDouble[Index], 0) значение PatternDouble[Index]
2735   Записывает в ExpectedOutput.Double[Index] значение PatternDouble[Index]
2738 Вызывает PreshaderData.Data.Empty()
2739 Вызывает EmitMoveOp(PreshaderData, Type, 0, PatternDouble)
2741 Объявляет — UE::Shader::FPreshaderDataContext DataContext(PreshaderData, ResultsBuffer);
2742 Вызывает Evaluate(DataContext)
2744 Записывает в DataSize значение PatternDouble.Num() * FUnitTestValue::GetElementSize(Type)
2745 Вызывает check(FMemory::Memcmp(ResultsBuffer.GetData(), ExpectedOutput.GetData(Type), DataSize) == 0)
2748 Цикл — for (uint16 Index = PatternDouble.Num() * 2; Index < 16; Index += 2)
2750   Если (PatternDouble.Contains(Index))
2753     Вызывает check(AsDouble(ResultsBuffer.GetData(), Index, 0) == (double)Index)
2755   Иначе
2758     Вызывает check(FMemory::Memcmp(&ResultsBuffer[Index], &UnusedMemoryPattern, sizeof(double)) == 0)
```

<a id="sym-1349766"></a>

## UE::Preshader2::UnitTest

Source/Runtime/Engine/Private/Shader/Preshader2.cpp, строка 2846 · function

```
void UE::Preshader2::UnitTest()
```

AST · строки 2846–2936

```
2848 Вызывает UNIT_TEST_UNARY(-1, 2, -3, 4, Abs, FMath::Abs)
2849 Вызывает UNIT_TEST_UNARY(5, -6, 7, -8, Abs, FMath::Abs)
2850 Вызывает UNIT_TEST_UNARY(-1, 2, -3, 4, Negate, FOpNegate::Call)
2851 Вызывает UNIT_TEST_UNARY(5, -6, 7, -8, Negate, FOpNegate::Call)
2852 Вызывает UNIT_TEST_UNARY(-1, 0, 1, 2, Saturate, FOpSaturate::Call)
2853 Вызывает UNIT_TEST_UNARY(2, 1, 0, -1, Saturate, FOpSaturate::Call)
2854 Вызывает UNIT_TEST_UNARY_NOINT(-0.125, 0.125, -0.875, 0.875, Saturate, FOpSaturate::Call)
2855 Вызывает UNIT_TEST_UNARY_NOINT(0.75, 1.25, 0.75, 1.25, Saturate, FOpSaturate::Call)
2856 Вызывает UNIT_TEST_UNARY(-1, 2, -3, 4, Sign, FMath::Sign)
2857 Вызывает UNIT_TEST_UNARY(5, -6, 7, -8, Sign, FMath::Sign)
2859 Вызывает UNIT_TEST_UNARY_NOINT(-1.25, -1.0, -0.75, -0.5, ACos, FMath::Acos)
2860 Вызывает UNIT_TEST_UNARY_NOINT(-0.25, 0.0, 0.25, 0.5, ACos, FMath::Acos)
2861 Вызывает UNIT_TEST_UNARY_NOINT(0.5, 0.75, 1.0, 1.25, ACos, FMath::Acos)
2862 Вызывает UNIT_TEST_UNARY_NOINT(-1.25, -1.0, -0.75, -0.5, ASin, FMath::Asin)
2863 Вызывает UNIT_TEST_UNARY_NOINT(-0.25, 0.0, 0.25, 0.5, ASin, FMath::Asin)
2864 Вызывает UNIT_TEST_UNARY_NOINT(0.5, 0.75, 1.0, 1.25, ASin, FMath::Asin)
2865 Вызывает UNIT_TEST_UNARY_NOINT(-1.25, -1.0, -0.75, -0.5, ATan, FMath::Atan)
2866 Вызывает UNIT_TEST_UNARY_NOINT(-0.25, 0.0, 0.25, 0.5, ATan, FMath::Atan)
2867 Вызывает UNIT_TEST_UNARY_NOINT(0.5, 0.75, 1.0, 1.25, ATan, FMath::Atan)
2868 Вызывает UNIT_TEST_UNARY_NOINT(-0.125, 0.125, -0.875, 0.875, Ceil, FMath::CeilToFloat)
2869 Вызывает UNIT_TEST_UNARY_NOINT(0.75, 1.25, 0.75, 1.25, Ceil, FMath::CeilToFloat)
2870 Вызывает UNIT_TEST_UNARY_NOINT(1, 2, 3, 4, Cos, FMath::Cos)
2871 Вызывает UNIT_TEST_UNARY_NOINT(1, 2, 3, 4, Exponential, FMath::Exp)
2872 Вызывает UNIT_TEST_UNARY_NOINT(1, 2, 3, 4, Exponential2, FMath::Exp2)
2873 Вызывает UNIT_TEST_UNARY_NOINT(-0.125, 0.125, -0.875, 0.875, Floor, FMath::FloorToFloat)
2874 Вызывает UNIT_TEST_UNARY_NOINT(0.75, 1.25, 0.75, 1.25, Floor, FMath::FloorToFloat)
2875 Вызывает UNIT_TEST_UNARY_NOINT(-0.125, 0.125, -0.875, 0.875, Frac, FMath::Frac)
2876 Вызывает UNIT_TEST_UNARY_NOINT(0.75, 1.25, 0.75, 1.25, Frac, FMath::Frac)
2877 Вызывает UNIT_TEST_UNARY_NOINT(-0.125, 0.125, -0.875, 0.875, Fractional, FMath::Fractional)
2878 Вызывает UNIT_TEST_UNARY_NOINT(0.75, 1.25, 0.75, 1.25, Fractional, FMath::Fractional)
2879 Вызывает UNIT_TEST_UNARY_NOINT(0.5, 1.0, 1.5, 2.0, Logarithm, FMath::Loge)
2880 Вызывает UNIT_TEST_UNARY_NOINT(0.5, 1.0, 1.5, 2.0, Logarithm10, FOpLogarithm10::Call)
2881 Вызывает UNIT_TEST_UNARY_NOINT(0.5, 1.0, 1.5, 2.0, Logarithm2, FMath::Log2)
2882 Вызывает UNIT_TEST_UNARY_NOINT(-0.125, 0.125, -0.875, 0.875, Reciprocal, FOpReciprocal::Call)
2883 Вызывает UNIT_TEST_UNARY_NOINT(-0.000000000000001f, 0.0f, 0.000000000000001f, 2.0f, Reciprocal, FOpReciprocal::Call)
2884 Вызывает UNIT_TEST_UNARY_NOINT(-0.125, 0.125, -0.875, 0.875, Round, FMath::RoundToFloat)
2885 Вызывает UNIT_TEST_UNARY_NOINT(0.75, 1.25, 0.75, 1.25, Round, FMath::RoundToFloat)
2886 Вызывает UNIT_TEST_UNARY_NOINT(1, 2, 3, 4, Sin, FMath::Sin)
2887 Вызывает UNIT_TEST_UNARY_NOINT(1, 2, 3, 4, Sqrt, FMath::Sqrt)
2888 Вызывает UNIT_TEST_UNARY_NOINT(1, 2, 3, 4, Tan, FMath::Tan)
2889 Вызывает UNIT_TEST_UNARY_NOINT(-0.125, 0.125, -0.875, 0.875, Truncate, FMath::TruncToFloat)
2890 Вызывает UNIT_TEST_UNARY_NOINT(0.75, 1.25, 0.75, 1.25, Truncate, FMath::TruncToFloat)
2892 Вызывает UNIT_TEST_BINARY(2, 3, 40, 50, 60, 70, 8, 9, Add, FOpAdd::Call)
2893 Вызывает UNIT_TEST_BINARY(2, 3, 40, 50, 60, 70, 8, 9, Divide, FOpDivide::Call)
2894 Вызывает UNIT_TEST_BINARY(2, 3, 40, 50, 60, 70, 8, 9, Fmod, FOpFmod::Call)
2895 Вызывает UNIT_TEST_BINARY(2, 3, 40, 50, 60, 70, 8, 9, Max, FMath::Max)
2896 Вызывает UNIT_TEST_BINARY(2, 3, 40, 50, 60, 70, 8, 9, Min, FMath::Min)
2897 Вызывает UNIT_TEST_BINARY(2, 3, 40, 50, 60, 70, 8, 9, Multiply, FOpMultiply::Call)
2898 Вызывает UNIT_TEST_BINARY(2, 3, 40, 50, 60, 70, 8, 9, Subtract, FOpSubtract::Call)
2900 Вызывает UNIT_TEST_BINARY_NOINT(2, 3, 40, 50, 60, 70, 8, 9, ATan2, FMath::Atan2)
2902 Вызывает UNIT_TEST_BINARY_CROSS(1, -2, 3, -4, 5, -6)
2903 Вызывает UNIT_TEST_BINARY_DOT(0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0)
2905 Вызывает UnitTestCast()
2906 Вызывает UnitTestLength()
2907 Вызывает UnitTestNormalize()
2910 Цикл — for (uint16 IndexA = 0; IndexA < 8; ++IndexA)
2913   Вызывает UnitTestMove({ IndexA })
2915   Цикл — for (uint16 IndexB = 0; IndexB < 8; ++IndexB)
2918     Вызывает UnitTestMove({ IndexA, IndexB })
2920     Цикл — for (uint16 IndexC = 0; IndexC < 8; ++IndexC)
2923       Вызывает UnitTestMove({ IndexA, IndexB, IndexC })
2925       Цикл — for (uint16 IndexD = 0; IndexD < 8; ++IndexD)
2928         Вызывает UnitTestMove({ IndexA, IndexB, IndexC, IndexD })
```

<a id="sym-1349767"></a>

## UE::Shader::FPreshaderDataContext::FPreshaderDataContext

Source/Runtime/Engine/Private/Shader/PreshaderEvaluate.h, строка 19 · prototype

```
UE::Shader::FPreshaderDataContext::FPreshaderDataContext(const FPreshaderData & InData,TArrayView<float> InResultsBuffer={})
```

[Разбор связанной реализации](symbols-1350.md#sym-1349589)

<a id="sym-1349768"></a>

## UE::Shader::FPreshaderDataContext::FPreshaderDataContext

Source/Runtime/Engine/Private/Shader/PreshaderEvaluate.h, строка 20 · prototype

```
UE::Shader::FPreshaderDataContext::FPreshaderDataContext(const FPreshaderDataContext & InContext,uint32 InOffset,uint32 InSize)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349590)

<a id="sym-1349769"></a>

## UE::Shader::FPreshaderDataContext::IsPreshader2

Source/Runtime/Engine/Private/Shader/PreshaderEvaluate.h, строка 27 · function

```
bool UE::Shader::FPreshaderDataContext::IsPreshader2() const
```

AST · строки 27–27

```
27 Возвращает !ResultsBuffer.IsEmpty()
```

<a id="sym-1349770"></a>

## UE::Shader::EvaluatePreshader

Source/Runtime/Engine/Private/Shader/PreshaderEvaluate.h, строка 30 · prototype

```
FPreshaderValue UE::Shader::EvaluatePreshader(const FUniformExpressionSet * UniformExpressionSet,const FMaterialRenderContext & Context,FPreshaderStack & Stack,FPreshaderDataContext & RESTRICT Data)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349635)

<a id="sym-1349771"></a>

## UE::Shader::PreshaderGenerateDebugString

Source/Runtime/Engine/Private/Shader/PreshaderEvaluate.h, строка 32 · prototype

```
FString UE::Shader::PreshaderGenerateDebugString(const FUniformExpressionSet & UniformExpressionSet,const FMaterialRenderContext & Context,FPreshaderDataContext & RESTRICT Data,TMap<FString,uint32> * ParameterReferences=nullptr)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349639)

<a id="sym-1349772"></a>

## UE::Shader::PreshaderComputeDebugStats

Source/Runtime/Engine/Private/Shader/PreshaderEvaluate.h, строка 33 · prototype

```
void UE::Shader::PreshaderComputeDebugStats(const FUniformExpressionSet & UniformExpressionSet,const FMaterialRenderContext & Context,FPreshaderDataContext & RESTRICT Data,uint32 & TotalParameters,uint32 & TotalOps)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349640)

<a id="sym-1349773"></a>

## UE::Shader::UE_ARRAY_COUNT

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 44 · prototype

```
static_assert (==(int32)EValueType::Num+1,"Missing entry from shader value description table") UE::Shader::UE_ARRAY_COUNT(GValueTypeDescriptions)
```

[Одноимённые определения макроса](macros.md#macro-1896)

<a id="sym-1349774"></a>

## UE::Shader::FValidateShaderValueTypeDescriptionTable::FValidateShaderValueTypeDescriptionTable

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 50 · function

```
UE::Shader::FValidateShaderValueTypeDescriptionTable::FValidateShaderValueTypeDescriptionTable()
```

AST · строки 50–60

```
52 Цикл — for (int32 DescriptionIndex = 0; DescriptionIndex <= (int32)EValueType::Num; DescriptionIndex++)
55   Вызывает check((int32)GValueTypeDescriptions[DescriptionIndex].ValueType == DescriptionIndex)
58   Вызывает check(GValueTypeDescriptions[DescriptionIndex].ComponentSizeInBytes == GetComponentTypeSizeInBytes(GValueTypeDescriptions[DescriptionIndex].ComponentType))
```

<a id="sym-1349775"></a>

## UE::Shader::GetValueTypeDescription

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 66 · function

```
const FValueTypeDescription & UE::Shader::GetValueTypeDescription(EValueType Type)
```

Границы Ctags · строки 66–72

```
68 Объявляет — uint32 TypeIndex = (uint32)Type;
69 Вызывает check((uint32)Type < NumValueTypes)
71 Возвращает GValueTypeDescriptions[FMath::Min(TypeIndex, (uint32)NumValueTypes)]
```

<a id="sym-1349776"></a>

## UE::Shader::FType::GetName

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 74 · function

```
const TCHAR * UE::Shader::FType::GetName() const
```

AST · строки 74–86

```
76 Если (IsStruct())
78   Вызывает check(ValueType == EValueType::Struct)
79   Возвращает StructType->Name
83 Вызывает check(ValueType != EValueType::Struct)
84 Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(ValueType);
85 Возвращает TypeDesc.Name
```

<a id="sym-1349777"></a>

## UE::Shader::FType::GetDerivativeType

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 88 · function

```
FType UE::Shader::FType::GetDerivativeType() const
```

AST · строки 88–102

```
90 Если (IsStruct())
92   Вызывает check(ValueType == EValueType::Struct)
93   Возвращает StructType->DerivativeType
95 Иначе
95   Если (IsObject())
97     Возвращает *this
100 Вызывает check(ValueType != EValueType::Struct)
101 Возвращает MakeDerivativeType(ValueType)
```

<a id="sym-1349778"></a>

## UE::Shader::FType::GetNumComponents

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 104 · function

```
int32 UE::Shader::FType::GetNumComponents() const
```

AST · строки 104–119

```
106 Если (IsStruct())
108   Вызывает check(ValueType == EValueType::Struct)
109   Возвращает StructType->ComponentTypes.Num()
111 Иначе
111   Если (IsObject())
113     Возвращает 1
116 Вызывает check(ValueType != EValueType::Struct)
117 Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(ValueType);
118 Возвращает TypeDesc.NumComponents
```

<a id="sym-1349779"></a>

## UE::Shader::FType::GetNumFlatFields

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 121 · function

```
int32 UE::Shader::FType::GetNumFlatFields() const
```

AST · строки 121–131

```
123 Если (IsStruct())
125   Вызывает check(ValueType == EValueType::Struct)
126   Возвращает StructType->FlatFieldTypes.Num()
129 Вызывает check(ValueType != EValueType::Struct)
130 Возвращает 1
```

<a id="sym-1349780"></a>

## UE::Shader::FType::GetComponentType

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 133 · function

```
EValueComponentType UE::Shader::FType::GetComponentType(int32 Index) const
```

AST · строки 133–159

```
135 Если (Index < 0)
137   Возвращает EValueComponentType::Void
140 Если (IsStruct())
142   Вызывает check(ValueType == EValueType::Struct)
143   Если (Index < StructType->ComponentTypes.Num())
145     Возвращает StructType->ComponentTypes[Index]
148 Иначе
148   Если (IsNumeric())
150     Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(ValueType);
152     Если ((TypeDesc.NumComponents == 1 && Index < 4) || Index < TypeDesc.NumComponents)
154       Возвращает TypeDesc.ComponentType
158 Возвращает EValueComponentType::Void
```

<a id="sym-1349781"></a>

## UE::Shader::FType::GetFlatFieldType

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 161 · function

```
EValueType UE::Shader::FType::GetFlatFieldType(int32 Index) const
```

AST · строки 161–172

```
163 Если (IsStruct())
165   Вызывает check(ValueType == EValueType::Struct)
166   Возвращает StructType->FlatFieldTypes.IsValidIndex(Index) ? StructType->FlatFieldTypes[Index] : EValueType::Void
168 Иначе
170   Возвращает (Index == 0) ? ValueType : EValueType::Void
```

<a id="sym-1349782"></a>

## UE::Shader::CombineTypes

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 174 · function

```
FType UE::Shader::CombineTypes(const FType & Lhs,const FType & Rhs,bool bMergeMatrixTypes)
```

AST · строки 174–206

```
176 Если (Lhs.IsVoid() || Lhs.IsAny())
178   Возвращает Rhs
180 Если (Rhs.IsVoid() || Rhs.IsAny())
182   Возвращает Lhs
185 Если ((Lhs.IsNumericVector() && Rhs.IsNumericVector()) || (bMergeMatrixTypes && Lhs.IsNumericMatrix() && Rhs.IsNumericMatrix()))
187   Объявляет — const FValueTypeDescription& LhsDesc = GetValueTypeDescription(Lhs);
188   Объявляет — const FValueTypeDescription& RhsDesc = GetValueTypeDescription(Rhs);
189   Объявляет — const EValueComponentType ComponentType = CombineComponentTypes(LhsDesc.ComponentType, RhsDesc.ComponentType);
190   Если (ComponentType == EValueComponentType::Void)
192     Возвращает Shader::EValueType::Void
195   Объявляет — const int8 NumComponents = FMath::Max(LhsDesc.NumComponents, RhsDesc.NumComponents);
196   Возвращает MakeValueType(ComponentType, NumComponents)
200 Если (Lhs == Rhs)
202   Возвращает Lhs
205 Возвращает Shader::EValueType::Void
```

<a id="sym-1349783"></a>

## UE::Shader::FStructType::FindFieldByName

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 208 · function

```
const FStructField * UE::Shader::FStructType::FindFieldByName(const TCHAR * InName) const
```

AST · строки 208–219

```
210 Перебор — for (const FStructField& Field : Fields)
212   Если (FCString::Strcmp(Field.Name, InName) == 0)
214     Возвращает &Field
218 Возвращает nullptr
```

<a id="sym-1349784"></a>

## UE::Shader::Private::FCastFloat::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 226 · function

```
float UE::Shader::Private::FCastFloat::operator ()(EValueComponentType Type,const FValueComponent & Component) const
```

AST · строки 226–236

```
228 Выбор ветви — switch (Type)
230   Ветка EValueComponentType::Float
230     Возвращает Component.Float
231   Ветка EValueComponentType::Double
231     Возвращает (float)Component.Double
232   Ветка EValueComponentType::Int
232     Возвращает (float)Component.Int
233   Ветка EValueComponentType::Bool
233     Возвращает (float)Component.Bool
234   Ветка default
234     Возвращает 0.0f
```

<a id="sym-1349785"></a>

## UE::Shader::Private::FCastDouble::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 242 · function

```
double UE::Shader::Private::FCastDouble::operator ()(EValueComponentType Type,const FValueComponent & Component) const
```

AST · строки 242–252

```
244 Выбор ветви — switch (Type)
246   Ветка EValueComponentType::Float
246     Возвращает (double)Component.Float
247   Ветка EValueComponentType::Double
247     Возвращает Component.Double
248   Ветка EValueComponentType::Int
248     Возвращает (double)Component.Int
249   Ветка EValueComponentType::Bool
249     Возвращает (double)Component.Bool
250   Ветка default
250     Возвращает 0.0f
```

<a id="sym-1349786"></a>

## UE::Shader::Private::FCastInt::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 258 · function

```
int32 UE::Shader::Private::FCastInt::operator ()(EValueComponentType Type,const FValueComponent & Component) const
```

AST · строки 258–268

```
260 Выбор ветви — switch (Type)
262   Ветка EValueComponentType::Float
262     Возвращает (int32)Component.Float
263   Ветка EValueComponentType::Double
263     Возвращает (int32)Component.Double
264   Ветка EValueComponentType::Int
264     Возвращает Component.Int
265   Ветка EValueComponentType::Bool
265     Возвращает Component.Bool ? 1 : 0
266   Ветка default
266     Возвращает false
```

<a id="sym-1349787"></a>

## UE::Shader::Private::FCastBool::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 274 · function

```
bool UE::Shader::Private::FCastBool::operator ()(EValueComponentType Type,const FValueComponent & Component) const
```

AST · строки 274–284

```
276 Выбор ветви — switch (Type)
278   Ветка EValueComponentType::Float
278     Возвращает Component.Float != 0.0f
279   Ветка EValueComponentType::Double
279     Возвращает Component.Double != 0.0
280   Ветка EValueComponentType::Int
280     Возвращает Component.Int != 0
281   Ветка EValueComponentType::Bool
281     Возвращает Component.AsBool()
282   Ветка default
282     Возвращает false
```

<a id="sym-1349788"></a>

## UE::Shader::Private::AsType

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 288 · function

```
void UE::Shader::Private::AsType(const Operation & Op,const FValue & Value,ResultType & OutResult)
```

AST · строки 288–312

```
290 Операция — using FComponentType = typename Operation::FComponentType;
291 Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(Value.Type);
292 Если (TypeDesc.NumComponents == 1)
294   Объявляет — const FComponentType Component = Op(TypeDesc.ComponentType, Value.Component[0]);
295   Цикл — for (int32 i = 0; i < 4; ++i)
297     Записывает в OutResult[i] значение Component
300 Иначе
302   Объявляет — const int32 NumComponents = FMath::Min<int32>(TypeDesc.NumComponents, 4);
303   Цикл — for (int32 i = 0; i < NumComponents; ++i)
305     Записывает в OutResult[i] значение Op(TypeDesc.ComponentType, Value.Component[i])
307   Цикл — for (int32 i = NumComponents; i < 4; ++i)
309     Записывает в OutResult[i] значение (FComponentType)0
```

<a id="sym-1349789"></a>

## UE::Shader::Private::AsTypeInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 316 · function

```
void UE::Shader::Private::AsTypeInPlace(const Operation & Op,EValueType Type,TArrayView<FValueComponent> Component,ResultType & OutResult)
```

AST · строки 316–340

```
318 Операция — using FComponentType = typename Operation::FComponentType;
319 Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(Type);
320 Если (TypeDesc.NumComponents == 1)
322   Объявляет — const FComponentType ComponentCast = Op(TypeDesc.ComponentType, Component[0]);
323   Цикл — for (int32 i = 0; i < 4; ++i)
325     Записывает в OutResult[i] значение ComponentCast
328 Иначе
330   Объявляет — const int32 NumComponents = FMath::Min<int32>(TypeDesc.NumComponents, 4);
331   Цикл — for (int32 i = 0; i < NumComponents; ++i)
333     Записывает в OutResult[i] значение Op(TypeDesc.ComponentType, Component[i])
335   Цикл — for (int32 i = NumComponents; i < 4; ++i)
337     Записывает в OutResult[i] значение (FComponentType)0
```

<a id="sym-1349790"></a>

## UE::Shader::Private::Cast

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 343 · function

```
void UE::Shader::Private::Cast(const Operation & Op,const FValue & Value,FValue & OutResult)
```

AST · строки 343–372

```
345 Операция — using FComponentType = typename Operation::FComponentType;
346 Объявляет — const FValueTypeDescription& ValueTypeDesc = GetValueTypeDescription(Value.Type);
347 Объявляет — const FValueTypeDescription& ResultTypeDesc = GetValueTypeDescription(OutResult.Type);
348 Объявляет — const int32 NumCopyComponents = FMath::Min<int32>(ValueTypeDesc.NumComponents, ResultTypeDesc.NumComponents);
349 Цикл — for (int32 i = 0; i < NumCopyComponents; ++i)
351   Вызывает OutResult.Component.Add(Op(ValueTypeDesc.ComponentType, Value.Component[i]))
354 Если (NumCopyComponents < ResultTypeDesc.NumComponents)
356   Если (NumCopyComponents == 1)
358     Объявляет — const FValueComponent Component = OutResult.Component[0];
359     Цикл — for (int32 i = 1; i < ResultTypeDesc.NumComponents; ++i)
361       Вызывает OutResult.Component.Add(Component)
364   Иначе
366     Цикл — for (int32 i = NumCopyComponents; i < ResultTypeDesc.NumComponents; ++i)
368       Вызывает OutResult.Component.AddDefaulted()
```

<a id="sym-1349791"></a>

## UE::Shader::Private::FormatComponent_Double

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 374 · function

```
void UE::Shader::Private::FormatComponent_Double(double Value,int32 NumComponents,EValueStringFormat Format,FStringBuilderBase & OutResult)
```

AST · строки 374–391

```
376 Если (Format == EValueStringFormat::HLSL)
378   Вызывает OutResult.Appendf(TEXT("%0.8f"), Value)
380 Иначе
383   Выбор ветви — switch (NumComponents)
385     Ветка default
385       Вызывает OutResult.Appendf(TEXT("%.2g"), Value)
385       Выходит из ближайшего цикла или switch — break;
386     Ветка 3
386       Вызывает OutResult.Appendf(TEXT("%.3g"), Value)
386       Выходит из ближайшего цикла или switch — break;
387     Ветка 2
387       Вызывает OutResult.Appendf(TEXT("%.3g"), Value)
387       Выходит из ближайшего цикла или switch — break;
388     Ветка 1
388       Вызывает OutResult.Appendf(TEXT("%.4g"), Value)
388       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1349792"></a>

## UE::Shader::FValue::FromMemoryImage

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 395 · function

```
FValue UE::Shader::FValue::FromMemoryImage(EValueType Type,const void * Data,uint32 * OutSizeInBytes)
```

AST · строки 395–416

```
397 Вызывает check(IsNumericType(Type))
398 Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(Type);
400 Объявляет — FValue Result(TypeDesc.ComponentType, TypeDesc.NumComponents);
401 Объявляет — const uint8* Bytes = static_cast<const uint8*>(Data);
402 Объявляет — const uint32 ComponentSizeInBytes = TypeDesc.ComponentSizeInBytes;
403 Если (ComponentSizeInBytes > 0u)
405   Цикл — for (int32 i = 0u; i < TypeDesc.NumComponents; ++i)
407     Вызывает FMemory::Memcpy(&Result.Component[i].Packed, Bytes, ComponentSizeInBytes)
408     Обновляет Bytes операцией += с ComponentSizeInBytes
411 Если (OutSizeInBytes)
413   Записывает в *OutSizeInBytes значение (uint32)(Bytes - static_cast<const uint8*>(Data))
415 Возвращает Result
```

<a id="sym-1349793"></a>

## UE::Shader::FValue::AsMemoryImage

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 418 · function

```
FMemoryImageValue UE::Shader::FValue::AsMemoryImage() const
```

AST · строки 418–437

```
420 Вызывает check(Type.IsNumeric())
421 Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(Type);
423 Объявляет — FMemoryImageValue Result;
424 Объявляет — uint8* Bytes = Result.Bytes;
425 Объявляет — const uint32 ComponentSizeInBytes = TypeDesc.ComponentSizeInBytes;
426 Если (ComponentSizeInBytes > 0u)
428   Цикл — for (int32 i = 0u; i < TypeDesc.NumComponents; ++i)
430     Вызывает FMemory::Memcpy(Bytes, &Component[i].Packed, ComponentSizeInBytes)
431     Обновляет Bytes операцией += с ComponentSizeInBytes
434 Записывает в Result.Size значение (uint32)(Bytes - Result.Bytes)
435 Вызывает check(Result.Size <= FMemoryImageValue::MaxSize)
436 Возвращает Result
```

<a id="sym-1349794"></a>

## UE::Shader::FValue::AsFloat

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 439 · function

```
FFloatValue UE::Shader::FValue::AsFloat() const
```

AST · строки 439–444

```
441 Объявляет — FFloatValue Result;
442 Вызывает Private::AsType(Private::FCastFloat(), *this, Result)
443 Возвращает Result
```

<a id="sym-1349795"></a>

## UE::Shader::FValue::AsDouble

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 446 · function

```
FDoubleValue UE::Shader::FValue::AsDouble() const
```

AST · строки 446–451

```
448 Объявляет — FDoubleValue Result;
449 Вызывает Private::AsType(Private::FCastDouble(), *this, Result)
450 Возвращает Result
```

<a id="sym-1349796"></a>

## UE::Shader::FValue::AsLinearColor

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 453 · function

```
FLinearColor UE::Shader::FValue::AsLinearColor() const
```

AST · строки 453–457

```
455 Объявляет — const FFloatValue Result = AsFloat();
456 Возвращает FLinearColor(Result.Component[0], Result.Component[1], Result.Component[2], Result.Component[3])
```

<a id="sym-1349797"></a>

## UE::Shader::FValue::AsVector4d

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 459 · function

```
FVector4d UE::Shader::FValue::AsVector4d() const
```

AST · строки 459–463

```
461 Объявляет — const FDoubleValue Result = AsDouble();
462 Возвращает FVector4d(Result.Component[0], Result.Component[1], Result.Component[2], Result.Component[3])
```

<a id="sym-1349798"></a>

## UE::Shader::FValue::AsInt

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 465 · function

```
FIntValue UE::Shader::FValue::AsInt() const
```

AST · строки 465–470

```
467 Объявляет — FIntValue Result;
468 Вызывает Private::AsType(Private::FCastInt(), *this, Result)
469 Возвращает Result
```

<a id="sym-1349799"></a>

## UE::Shader::FValue::AsBool

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 472 · function

```
FBoolValue UE::Shader::FValue::AsBool() const
```

AST · строки 472–477

```
474 Объявляет — FBoolValue Result;
475 Вызывает Private::AsType(Private::FCastBool(), *this, Result)
476 Возвращает Result
```

<a id="sym-1349800"></a>

## UE::Shader::FValue::AsFloatScalar

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 479 · function

```
float UE::Shader::FValue::AsFloatScalar() const
```

AST · строки 479–484

```
481 Объявляет — FFloatValue Result;
482 Вызывает Private::AsType(Private::FCastFloat(), *this, Result)
483 Возвращает Result[0]
```

<a id="sym-1349801"></a>

## UE::Shader::FValue::AsBoolScalar

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 486 · function

```
bool UE::Shader::FValue::AsBoolScalar() const
```

AST · строки 486–497

```
488 Объявляет — const FBoolValue Result = AsBool();
489 Цикл — for (int32 i = 0; i < 4; ++i)
491   Если (Result.Component[i])
493     Возвращает true
496 Возвращает false
```

<a id="sym-1349802"></a>

## UE::Shader::FValue::IsZero

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 499 · function

```
bool UE::Shader::FValue::IsZero() const
```

AST · строки 499–514

```
501 Объявляет — bool bIsZero = Type.IsNumeric();
502 Если (bIsZero)
504   Перебор — for (const FValueComponent& Comp : Component)
506     Если (Comp.Packed)
508       Записывает в bIsZero значение false
509       Выходит из ближайшего цикла или switch — break;
513 Возвращает bIsZero
```

<a id="sym-1349803"></a>

## UE::Shader::GetValueComponentTypeDescription

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 516 · function

```
FValueComponentTypeDescription UE::Shader::GetValueComponentTypeDescription(EValueComponentType Type)
```

AST с фрагментами · строки 516–528

```
518 Выбор ветви — switch (Type)
520   Ветка EValueComponentType::Void
520     Возвращает FValueComponentTypeDescription(TEXT("void"), 0u, EComponentBound::Zero, EComponentBound::Zero)
521   Ветка EValueComponentType::Float
521     Возвращает FValueComponentTypeDescription(TEXT("float"), sizeof(float), EComponentBound::NegFloatMax, EComponentBound::FloatMax)
522   Ветка EValueComponentType::Double
522     Возвращает FValueComponentTypeDescription(TEXT("double"), sizeof(double), EComponentBound::NegDoubleMax, EComponentBound::DoubleMax)
523   Ветка EValueComponentType::Int
523     Возвращает FValueComponentTypeDescription(TEXT("int"), sizeof(int32), EComponentBound::IntMin, EComponentBound::IntMax)
524   Ветка EValueComponentType::Bool
524     Возвращает FValueComponentTypeDescription(TEXT("bool"), 1u, EComponentBound::Zero, EComponentBound::One)
525   Ветка EValueComponentType::Numeric
525     Возвращает FValueComponentTypeDescription(TEXT("Numeric"), sizeof(double), EComponentBound::NegDoubleMax, EComponentBound::DoubleMax)
526   Ветка default
526     Вызывает checkNoEntry()
526     Возвращает FValueComponentTypeDescription()
```

<a id="sym-1349804"></a>

## UE::Shader::CombineComponentTypes

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 530 · function

```
EValueComponentType UE::Shader::CombineComponentTypes(EValueComponentType Lhs,EValueComponentType Rhs)
```

AST · строки 530–564

```
532 Если (Lhs == Rhs)
534   Возвращает Lhs
536 Иначе
536   Если (Lhs == EValueComponentType::Void)
538     Возвращает Rhs
540   Иначе
540     Если (Rhs == EValueComponentType::Void)
542       Возвращает Lhs
544     Иначе
544       Если (Lhs == EValueComponentType::Numeric && Rhs == EValueComponentType::Numeric)
546         Возвращает EValueComponentType::Numeric
548       Иначе
548         Если (Lhs == EValueComponentType::Double || Rhs == EValueComponentType::Double)
550           Возвращает EValueComponentType::Double
552         Иначе
552           Если (Lhs == EValueComponentType::Float || Rhs == EValueComponentType::Float)
554             Возвращает EValueComponentType::Float
556           Иначе
556             Если (IsNumericType(Lhs) && IsNumericType(Rhs))
558               Возвращает EValueComponentType::Int
560             Иначе
562               Возвращает EValueComponentType::Void
```

<a id="sym-1349805"></a>

## UE::Shader::FValueComponent::ToString

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 566 · function

```
const TCHAR * UE::Shader::FValueComponent::ToString(EValueComponentType Type,FStringBuilderBase & OutString) const
```

AST · строки 566–576

```
568 Выбор ветви — switch (Type)
570   Ветка EValueComponentType::Int
570     Вызывает OutString.Appendf(TEXT("%d"), Int)
570     Выходит из ближайшего цикла или switch — break;
571   Ветка EValueComponentType::Bool
571     Вызывает OutString.Append(AsBool() ? TEXT("true") : TEXT("false"))
571     Выходит из ближайшего цикла или switch — break;
572   Ветка EValueComponentType::Float
572     Вызывает OutString.Appendf(TEXT("%#.9gf"), Float)
572     Выходит из ближайшего цикла или switch — break;
573   Ветка default
573     Вызывает checkNoEntry()
573     Выходит из ближайшего цикла или switch — break;
575 Возвращает OutString.ToString()
```

<a id="sym-1349806"></a>

## UE::Shader::FValue::ToString

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 578 · function

```
const TCHAR * UE::Shader::FValue::ToString(EValueStringFormat Format,FStringBuilderBase & OutString) const
```

AST · строки 578–628

```
580 Объявляет — const int32 NumComponents = Type.GetNumComponents();
581 Объявляет — const TCHAR* TypeName = Type.GetName();
582 Объявляет — const TCHAR* ClosingSuffix = nullptr;
584 Если (Format == EValueStringFormat::HLSL)
586   Если (Type.IsStruct())
588     Вызывает OutString.Append(TEXT("{ "))
589     Записывает в ClosingSuffix значение TEXT(" }")
591   Иначе
593     Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(Type.ValueType);
594     Вызывает check(TypeDesc.ComponentType != EValueComponentType::Numeric)
595     Если (TypeDesc.ComponentType != EValueComponentType::Double)
597       Вызывает OutString.Appendf(TEXT("%s("), TypeDesc.Name)
598       Записывает в ClosingSuffix значение TEXT(")")
603 Цикл — for (int32 Index = 0; Index < NumComponents; ++Index)
605   Если (Index > 0)
607     Вызывает OutString.Append(TEXT(", "))
609   Объявляет — const EValueComponentType ComponentType = Type.GetComponentType(Index);
610   Выбор ветви — switch (ComponentType)
612     Ветка EValueComponentType::Int
612       Вызывает OutString.Appendf(TEXT("%d"), Component[Index].Int)
612       Выходит из ближайшего цикла или switch — break;
613     Ветка EValueComponentType::Bool
613       Вызывает OutString.Append(Component[Index].Bool ? TEXT("true") : TEXT("false"))
613       Выходит из ближайшего цикла или switch — break;
614     Ветка EValueComponentType::Float
614       Вызывает Private::FormatComponent_Double((double)Component[Index].Float, NumComponents, Format, OutString)
614       Выходит из ближайшего цикла или switch — break;
615     Ветка EValueComponentType::Double
616     Ветка EValueComponentType::Numeric
617       Вызывает Private::FormatComponent_Double(Component[Index].Double, NumComponents, Format, OutString)
617       Выходит из ближайшего цикла или switch — break;
618     Ветка default
618       Вызывает checkNoEntry()
618       Выходит из ближайшего цикла или switch — break;
622 Если (ClosingSuffix)
624   Вызывает OutString.Append(ClosingSuffix)
627 Возвращает OutString.ToString()
```

<a id="sym-1349807"></a>

## UE::Shader::FindValueType

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 630 · function

```
EValueType UE::Shader::FindValueType(FName Name)
```

AST · строки 630–642

```
632 Цикл — for (int32 TypeIndex = 1; TypeIndex < NumValueTypes; ++TypeIndex)
634   Объявляет — const EValueType Type = (EValueType)TypeIndex;
635   Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(Type);
636   Если (Name == TypeDesc.Name)
638     Возвращает Type
641 Возвращает EValueType::Void
```

<a id="sym-1349808"></a>

## UE::Shader::MakeValueType

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 644 · function

```
EValueType UE::Shader::MakeValueType(EValueComponentType ComponentType,int32 NumComponents)
```

AST · строки 644–714

```
646 Если (ComponentType == EValueComponentType::Void || NumComponents == 0)
648   Возвращает EValueType::Void
651 Выбор ветви — switch (ComponentType)
653   Ветка EValueComponentType::Float
654     Выбор ветви — switch (NumComponents)
656       Ветка 1
656         Возвращает EValueType::Float1
657       Ветка 2
657         Возвращает EValueType::Float2
658       Ветка 3
658         Возвращает EValueType::Float3
659       Ветка 4
659         Возвращает EValueType::Float4
660       Ветка 16
660         Возвращает EValueType::Float4x4
661       Ветка default
661         Выходит из ближайшего цикла или switch — break;
663     Выходит из ближайшего цикла или switch — break;
664   Ветка EValueComponentType::Double
665     Выбор ветви — switch (NumComponents)
667       Ветка 1
667         Возвращает EValueType::Double1
668       Ветка 2
668         Возвращает EValueType::Double2
669       Ветка 3
669         Возвращает EValueType::Double3
670       Ветка 4
670         Возвращает EValueType::Double4
671       Ветка 16
671         Возвращает EValueType::Double4x4
672       Ветка default
672         Выходит из ближайшего цикла или switch — break;
674     Выходит из ближайшего цикла или switch — break;
675   Ветка EValueComponentType::Numeric
676     Выбор ветви — switch (NumComponents)
678       Ветка 1
678         Возвращает EValueType::Numeric1
679       Ветка 2
679         Возвращает EValueType::Numeric2
680       Ветка 3
680         Возвращает EValueType::Numeric3
681       Ветка 4
681         Возвращает EValueType::Numeric4
682       Ветка 16
682         Возвращает EValueType::Numeric4x4
683       Ветка default
683         Выходит из ближайшего цикла или switch — break;
685     Выходит из ближайшего цикла или switch — break;
686   Ветка EValueComponentType::Int
687     Выбор ветви — switch (NumComponents)
689       Ветка 1
689         Возвращает EValueType::Int1
690       Ветка 2
690         Возвращает EValueType::Int2
691       Ветка 3
691         Возвращает EValueType::Int3
692       Ветка 4
692         Возвращает EValueType::Int4
693       Ветка 16
693         Возвращает EValueType::Float4x4
694       Ветка default
694         Выходит из ближайшего цикла или switch — break;
696     Выходит из ближайшего цикла или switch — break;
697   Ветка EValueComponentType::Bool
698     Выбор ветви — switch (NumComponents)
700       Ветка 1
700         Возвращает EValueType::Bool1
701       Ветка 2
701         Возвращает EValueType::Bool2
702       Ветка 3
702         Возвращает EValueType::Bool3
703       Ветка 4
703         Возвращает EValueType::Bool4
704       Ветка 16
704         Возвращает EValueType::Float4x4
705       Ветка default
705         Выходит из ближайшего цикла или switch — break;
707     Выходит из ближайшего цикла или switch — break;
708   Ветка default
709     Выходит из ближайшего цикла или switch — break;
712 Вызывает checkNoEntry()
713 Возвращает EValueType::Void
```

<a id="sym-1349809"></a>

## UE::Shader::MakeValueType

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 716 · function

```
EValueType UE::Shader::MakeValueType(EValueType BaseType,int32 NumComponents)
```

AST · строки 716–719

```
718 Возвращает MakeValueType(GetValueTypeDescription(BaseType).ComponentType, NumComponents)
```

<a id="sym-1349810"></a>

## UE::Shader::MakeValueTypeWithRequestedNumComponents

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 721 · function

```
EValueType UE::Shader::MakeValueTypeWithRequestedNumComponents(EValueType BaseType,int8 RequestedNumComponents)
```

AST · строки 721–725

```
723 Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(BaseType);
724 Возвращает MakeValueType(TypeDesc.ComponentType, FMath::Min(TypeDesc.NumComponents, RequestedNumComponents))
```

<a id="sym-1349811"></a>

## UE::Shader::MakeNonLWCType

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 727 · function

```
EValueType UE::Shader::MakeNonLWCType(EValueType Type)
```

AST · строки 727–736

```
729 Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(Type);
730 Вызывает check(IsNumericType(TypeDesc.ComponentType))
731 Если (TypeDesc.ComponentType == EValueComponentType::Double)
733   Возвращает MakeValueType(MakeNonLWCType(TypeDesc.ComponentType), TypeDesc.NumComponents)
735 Возвращает Type
```

<a id="sym-1349812"></a>

## UE::Shader::MakeConcreteType

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 738 · function

```
EValueType UE::Shader::MakeConcreteType(EValueType Type)
```

AST · строки 738–747

```
740 Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(Type);
741 Вызывает check(IsNumericType(TypeDesc.ComponentType))
742 Если (TypeDesc.ComponentType == EValueComponentType::Numeric)
744   Возвращает MakeValueType(MakeConcreteType(TypeDesc.ComponentType), TypeDesc.NumComponents)
746 Возвращает Type
```

<a id="sym-1349813"></a>

## UE::Shader::MakeDerivativeType

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 749 · function

```
EValueType UE::Shader::MakeDerivativeType(EValueType Type)
```

AST · строки 749–757

```
751 Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(Type);
752 Если (IsNumericType(TypeDesc.ComponentType))
754   Возвращает MakeValueType(EValueComponentType::Float, TypeDesc.NumComponents)
756 Возвращает EValueType::Void
```

<a id="sym-1349814"></a>

## UE::Shader::FStructTypeRegistry::FStructTypeRegistry

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 759 · function

```
UE::Shader::FStructTypeRegistry::FStructTypeRegistry(FMemStackBase & InAllocator)
```

AST · строки 759–762

```
760 Инициализирует — : Allocator(&InAllocator)
761 Пустое тело функции.
```

<a id="sym-1349815"></a>

## UE::Shader::FStructTypeRegistry::EmitDeclarationsCode

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 764 · function

```
void UE::Shader::FStructTypeRegistry::EmitDeclarationsCode(FStringBuilderBase & OutCode) const
```

AST · строки 764–788

```
766 Перебор — for (const auto& It : Types)
768   Объявляет — const FStructType* StructType = It.Value;
770   Если (!StructType->IsExternal())
772     Вызывает OutCode.Appendf(TEXT("struct %s\n"), StructType->Name)
773     Вызывает OutCode.Append(TEXT("{\n"))
774     Перебор — for (const FStructField& Field : StructType->Fields)
776       Вызывает OutCode.Appendf(TEXT("\t%s %s;\n"), Field.Type.GetName(), Field.Name)
778     Вызывает OutCode.Append(TEXT("};\n"))
780     Перебор — for (const FStructField& Field : StructType->Fields)
782       Вызывает OutCode.Appendf(TEXT("%s %s_Set%s(%s Self, %s Value) { Self.%s = Value; return Self; }\n"), StructType->Name, StructType->Name, Field.Name, StructType->Name, Field.Type.GetName(), Field.Name)
785     Вызывает OutCode.Append(TEXT("\n"))
```

<a id="sym-1349816"></a>

## UE::Shader::Private::SetFieldType

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 792 · function

```
void UE::Shader::Private::SetFieldType(EValueType * FieldTypes,EValueComponentType * ComponentTypes,int32 FieldIndex,int32 ComponentIndex,const FType & Type)
```

AST · строки 792–810

```
794 Если (Type.IsStruct())
796   Перебор — for (const FStructField& Field : Type.StructType->Fields)
798     Вызывает SetFieldType(FieldTypes, ComponentTypes, FieldIndex + Field.FlatFieldIndex, ComponentIndex + Field.ComponentIndex, Field.Type)
801 Иначе
803   Записывает в FieldTypes[FieldIndex] значение Type.ValueType
804   Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(Type.ValueType);
805   Цикл — for (int32 i = 0; i < TypeDesc.NumComponents; ++i)
807     Записывает в ComponentTypes[ComponentIndex + i] значение TypeDesc.ComponentType
```

<a id="sym-1349817"></a>

## UE::Shader::FStructTypeRegistry::NewType

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 813 · function

```
const FStructType * UE::Shader::FStructTypeRegistry::NewType(const FStructTypeInitializer & Initializer)
```

AST · строки 813–895

```
815 Объявляет — TArray<FStructFieldInitializer, TInlineAllocator<16>> DerivativeFields;
817 Объявляет — const int32 NumFields = Initializer.Fields.Num();
818 Объявляет — FStructField* Fields = new(*Allocator) FStructField[NumFields];
819 Объявляет — int32 ComponentIndex = 0;
820 Объявляет — int32 FlatFieldIndex = 0;
821 Объявляет — uint64 Hash = 0u;
823 Объявляет — FXxHash64Builder Hasher;
824 Вызывает Hasher.Update(Initializer.Name.GetData(), Initializer.Name.Len() * sizeof(TCHAR))
826 Цикл — for (int32 FieldIndex = 0; FieldIndex < NumFields; ++FieldIndex)
828   Объявляет — const FStructFieldInitializer& FieldInitializer = Initializer.Fields[FieldIndex];
829   Объявляет — const FType& FieldType = FieldInitializer.Type;
831   Вызывает Hasher.Update(FieldInitializer.Name.GetData(), FieldInitializer.Name.Len() * sizeof(TCHAR))
832   Если (FieldType.IsStruct())
834     Вызывает Hasher.Update(&FieldType.StructType->Hash, sizeof(FieldType.StructType->Hash))
836   Иначе
838     Вызывает Hasher.Update(&FieldType.ValueType, sizeof(FieldType.ValueType))
841   Объявляет — FStructField& Field = Fields[FieldIndex];
842   Записывает в Field.Name значение MemStack::AllocateString(*Allocator, FieldInitializer.Name)
843   Записывает в Field.Type значение FieldType
844   Записывает в Field.ComponentIndex значение ComponentIndex
845   Записывает в Field.FlatFieldIndex значение FlatFieldIndex
846   Обновляет ComponentIndex операцией += с FieldType.GetNumComponents()
847   Обновляет FlatFieldIndex операцией += с FieldType.GetNumFlatFields()
849   Если (!Initializer.bIsDerivativeType)
851     Объявляет — const FType FieldDerivativeType = FieldType.GetDerivativeType();
852     Если (!FieldDerivativeType.IsVoid())
854       Вызывает DerivativeFields.Emplace(FieldInitializer.Name, FieldDerivativeType)
858 Записывает в Hash значение Hasher.Finalize().Hash
861 Объявляет — FStructType const* const* PrevStructType = Types.Find(Hash);
862 Если (PrevStructType)
864   Возвращает *PrevStructType
867 Объявляет — EValueComponentType* ComponentTypes = new(*Allocator) EValueComponentType[ComponentIndex];
868 Объявляет — EValueType* FlatFieldTypes = new(*Allocator) EValueType[FlatFieldIndex];
869 Цикл — for (int32 FieldIndex = 0; FieldIndex < NumFields; ++FieldIndex)
871   Объявляет — const FStructField& Field = Fields[FieldIndex];
872   Вызывает Private::SetFieldType(FlatFieldTypes, ComponentTypes, Field.FlatFieldIndex, Field.ComponentIndex, Field.Type)
875 Объявляет — FStructType* StructType = new(*Allocator) FStructType();
876 Записывает в StructType->Name значение MemStack::AllocateString(*Allocator, Initializer.Name)
877 Записывает в StructType->Hash значение Hash
878 Записывает в StructType->Fields значение MakeArrayView(Fields, NumFields)
879 Записывает в StructType->ComponentTypes значение MakeArrayView(ComponentTypes, ComponentIndex)
880 Записывает в StructType->FlatFieldTypes значение MakeArrayView(FlatFieldTypes, FlatFieldIndex)
882 Вызывает Types.Add(Hash, StructType)
884 Если (DerivativeFields.Num() > 0)
886   Объявляет — const FString DerivativeTypeName = FString(Initializer.Name) + TEXT("_Deriv");
887   Объявляет — FStructTypeInitializer DerivativeTypeInitializer;
888   Записывает в DerivativeTypeInitializer.Name значение DerivativeTypeName
889   Записывает в DerivativeTypeInitializer.Fields значение DerivativeFields
890   Записывает в DerivativeTypeInitializer.bIsDerivativeType значение true
891   Записывает в StructType->DerivativeType значение NewType(DerivativeTypeInitializer)
894 Возвращает StructType
```

<a id="sym-1349818"></a>

## UE::Shader::FStructTypeRegistry::NewExternalType

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 897 · function

```
const FStructType * UE::Shader::FStructTypeRegistry::NewExternalType(FStringView Name)
```

AST · строки 897–911

```
899 Объявляет — uint64 Hash = 0u;
901 Объявляет — FXxHash64Builder Hasher;
902 Вызывает Hasher.Update(Name.GetData(), Name.Len() * sizeof(TCHAR))
903 Записывает в Hash значение Hasher.Finalize().Hash
906 Объявляет — FStructType* StructType = new(*Allocator) FStructType();
907 Записывает в StructType->Name значение MemStack::AllocateString(*Allocator, Name)
908 Записывает в StructType->Hash значение Hash
909 Вызывает Types.Add(Hash, StructType)
910 Возвращает StructType
```

<a id="sym-1349819"></a>

## UE::Shader::FStructTypeRegistry::FindType

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 913 · function

```
const FStructType * UE::Shader::FStructTypeRegistry::FindType(uint64 Hash) const
```

AST · строки 913–917

```
915 Объявляет — FStructType const* const* PrevType = Types.Find(Hash);
916 Возвращает PrevType ? *PrevType : nullptr
```

<a id="sym-1349820"></a>

## UE::Shader::Private::GetSafeDivisor

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 929 · function

```
FORCENOINLINE T UE::Shader::Private::GetSafeDivisor(T Number)
```

AST · строки 929–946

```
931 Если (FMath::Abs(Number) < (T)UE_DELTA)
933   Если (Number < 0)
935     Возвращает -(T)UE_DELTA
937   Иначе
939     Возвращает (T)UE_DELTA
942 Иначе
944   Возвращает Number
```

<a id="sym-1349821"></a>

## UE::Shader::Private::GetSafeDivisor

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 949 · function

```
FORCENOINLINE int32 UE::Shader::Private::GetSafeDivisor(int32 Number)
```

AST · строки 949–952

```
951 Возвращает Number != 0 ? Number : 1
```

<a id="sym-1349822"></a>

## UE::Shader::Private::FOpNeg::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 965 · function

```
T UE::Shader::Private::FOpNeg::operator ()(T Value) const
```

AST · строки 965–965

```
965 Возвращает -Value
```

<a id="sym-1349823"></a>

## UE::Shader::Private::FOpAbs::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 966 · function

```
T UE::Shader::Private::FOpAbs::operator ()(T Value) const
```

Возвращает результат FMath::Abs с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 966–966

```
966 Возвращает FMath::Abs(Value)
```

<a id="sym-1349824"></a>

## UE::Shader::Private::FOpSign::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 967 · function

```
T UE::Shader::Private::FOpSign::operator ()(T Value) const
```

Возвращает результат FMath::Sign с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 967–967

```
967 Возвращает FMath::Sign(Value)
```

<a id="sym-1349825"></a>

## UE::Shader::Private::FOpSaturate::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 968 · function

```
T UE::Shader::Private::FOpSaturate::operator ()(T Value) const
```

AST · строки 968–968

```
968 Возвращает FMath::Clamp(Value, (T)0, (T)1)
```

<a id="sym-1349826"></a>

## UE::Shader::Private::FOpFloor::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 969 · function

```
T UE::Shader::Private::FOpFloor::operator ()(T Value) const
```

Возвращает результат FMath::FloorToFloat с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 969–969

```
969 Возвращает FMath::FloorToFloat(Value)
```

<a id="sym-1349827"></a>

## UE::Shader::Private::FOpCeil::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 970 · function

```
T UE::Shader::Private::FOpCeil::operator ()(T Value) const
```

Возвращает результат FMath::CeilToFloat с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 970–970

```
970 Возвращает FMath::CeilToFloat(Value)
```

<a id="sym-1349828"></a>

## UE::Shader::Private::FOpRound::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 971 · function

```
T UE::Shader::Private::FOpRound::operator ()(T Value) const
```

Возвращает результат FMath::RoundToFloat с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 971–971

```
971 Возвращает FMath::RoundToFloat(Value)
```

<a id="sym-1349829"></a>

## UE::Shader::Private::FOpTrunc::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 972 · function

```
T UE::Shader::Private::FOpTrunc::operator ()(T Value) const
```

Возвращает результат FMath::TruncToFloat с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 972–972

```
972 Возвращает FMath::TruncToFloat(Value)
```

<a id="sym-1349830"></a>

## UE::Shader::Private::FOpFrac::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 973 · function

```
T UE::Shader::Private::FOpFrac::operator ()(T Value) const
```

Возвращает результат FMath::Frac с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 973–973

```
973 Возвращает FMath::Frac(Value)
```

<a id="sym-1349831"></a>

## UE::Shader::Private::FOpFractional::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 974 · function

```
T UE::Shader::Private::FOpFractional::operator ()(T Value) const
```

Возвращает результат FMath::Fractional с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 974–974

```
974 Возвращает FMath::Fractional(Value)
```

<a id="sym-1349832"></a>

## UE::Shader::Private::FOpSqrt::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 975 · function

```
T UE::Shader::Private::FOpSqrt::operator ()(T Value) const
```

Возвращает результат FMath::Sqrt с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 975–975

```
975 Возвращает FMath::Sqrt(Value)
```

<a id="sym-1349833"></a>

## UE::Shader::Private::FOpRcp::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 976 · function

```
T UE::Shader::Private::FOpRcp::operator ()(T Value) const
```

AST · строки 976–976

```
976 Возвращает (T)1 / GetSafeDivisor(Value)
```

<a id="sym-1349834"></a>

## UE::Shader::Private::FOpExp::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 977 · function

```
T UE::Shader::Private::FOpExp::operator ()(T Value) const
```

Возвращает результат FMath::Exp с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 977–977

```
977 Возвращает FMath::Exp(Value)
```

<a id="sym-1349835"></a>

## UE::Shader::Private::FOpExp2::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 978 · function

```
T UE::Shader::Private::FOpExp2::operator ()(T Value) const
```

Возвращает результат FMath::Exp2 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 978–978

```
978 Возвращает FMath::Exp2(Value)
```

<a id="sym-1349836"></a>

## UE::Shader::Private::FOpLog::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 979 · function

```
T UE::Shader::Private::FOpLog::operator ()(T Value) const
```

Возвращает результат FMath::Loge с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 979–979

```
979 Возвращает FMath::Loge(Value)
```

<a id="sym-1349837"></a>

## UE::Shader::Private::FOpLog2::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 980 · function

```
T UE::Shader::Private::FOpLog2::operator ()(T Value) const
```

Возвращает результат FMath::Log2 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 980–980

```
980 Возвращает FMath::Log2(Value)
```

<a id="sym-1349838"></a>

## UE::Shader::Private::FOpLog10::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 983 · function

```
T UE::Shader::Private::FOpLog10::operator ()(T Value) const
```

AST · строки 983–987

```
985 Объявляет — static const T LogToLog10 = (T)1.0 / FMath::Loge((T)10);
986 Возвращает FMath::Loge(Value) * LogToLog10
```

<a id="sym-1349839"></a>

## UE::Shader::Private::FOpSin::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 989 · function

```
T UE::Shader::Private::FOpSin::operator ()(T Value) const
```

Возвращает результат FMath::Sin с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 989–989

```
989 Возвращает FMath::Sin(Value)
```

<a id="sym-1349840"></a>

## UE::Shader::Private::FOpCos::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 990 · function

```
T UE::Shader::Private::FOpCos::operator ()(T Value) const
```

Возвращает результат FMath::Cos с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 990–990

```
990 Возвращает FMath::Cos(Value)
```

<a id="sym-1349841"></a>

## UE::Shader::Private::FOpTan::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 991 · function

```
T UE::Shader::Private::FOpTan::operator ()(T Value) const
```

Возвращает результат FMath::Tan с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 991–991

```
991 Возвращает FMath::Tan(Value)
```

<a id="sym-1349842"></a>

## UE::Shader::Private::FOpAsin::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 992 · function

```
T UE::Shader::Private::FOpAsin::operator ()(T Value) const
```

Возвращает результат FMath::Asin с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 992–992

```
992 Возвращает FMath::Asin(Value)
```

<a id="sym-1349843"></a>

## UE::Shader::Private::FOpAcos::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 993 · function

```
T UE::Shader::Private::FOpAcos::operator ()(T Value) const
```

Возвращает результат FMath::Acos с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 993–993

```
993 Возвращает FMath::Acos(Value)
```

<a id="sym-1349844"></a>

## UE::Shader::Private::FOpAtan::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 994 · function

```
T UE::Shader::Private::FOpAtan::operator ()(T Value) const
```

Возвращает результат FMath::Atan с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 994–994

```
994 Возвращает FMath::Atan(Value)
```

<a id="sym-1349845"></a>

## UE::Shader::Private::FOpAdd::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 995 · function

```
T UE::Shader::Private::FOpAdd::operator ()(T Lhs,T Rhs) const
```

AST · строки 995–995

```
995 Возвращает Lhs + Rhs
```

<a id="sym-1349846"></a>

## UE::Shader::Private::FOpSub::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 996 · function

```
T UE::Shader::Private::FOpSub::operator ()(T Lhs,T Rhs) const
```

AST · строки 996–996

```
996 Возвращает Lhs - Rhs
```

<a id="sym-1349847"></a>

## UE::Shader::Private::FOpMul::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 997 · function

```
T UE::Shader::Private::FOpMul::operator ()(T Lhs,T Rhs) const
```

AST · строки 997–997

```
997 Возвращает Lhs * Rhs
```

<a id="sym-1349848"></a>

## UE::Shader::Private::FOpDiv::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 998 · function

```
T UE::Shader::Private::FOpDiv::operator ()(T Lhs,T Rhs) const
```

AST · строки 998–998

```
998 Возвращает Lhs / GetSafeDivisor(Rhs)
```

<a id="sym-1349849"></a>

## UE::Shader::Private::FOpMin::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 999 · function

```
T UE::Shader::Private::FOpMin::operator ()(T Lhs,T Rhs) const
```

Возвращает результат FMath::Min с аргументами Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 999–999

```
999 Возвращает FMath::Min(Lhs, Rhs)
```

<a id="sym-1349850"></a>

## UE::Shader::Private::FOpMax::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1000 · function

```
T UE::Shader::Private::FOpMax::operator ()(T Lhs,T Rhs) const
```

Возвращает результат FMath::Max с аргументами Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1000–1000

```
1000 Возвращает FMath::Max(Lhs, Rhs)
```

<a id="sym-1349851"></a>

## UE::Shader::Private::FOpFmod::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1001 · function

```
T UE::Shader::Private::FOpFmod::operator ()(T Lhs,T Rhs) const
```

AST · строки 1001–1001

```
1001 Возвращает FMath::Fmod(Lhs, GetSafeDivisor(Rhs))
```

<a id="sym-1349852"></a>

## UE::Shader::Private::FOpModulo::ModuloImpl

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1004 · function

```
float UE::Shader::Private::FOpModulo::ModuloImpl(float Lhs,float Rhs)
```

Возвращает результат FMath::Fmod с аргументами Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1004–1004

```
1004 Возвращает FMath::Fmod(Lhs, Rhs)
```

<a id="sym-1349853"></a>

## UE::Shader::Private::FOpModulo::ModuloImpl

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1005 · function

```
double UE::Shader::Private::FOpModulo::ModuloImpl(double Lhs,double Rhs)
```

Возвращает результат FMath::Fmod с аргументами Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1005–1005

```
1005 Возвращает FMath::Fmod(Lhs, Rhs)
```

<a id="sym-1349854"></a>

## UE::Shader::Private::FOpModulo::ModuloImpl

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1006 · function

```
int32 UE::Shader::Private::FOpModulo::ModuloImpl(int32 Lhs,int32 Rhs)
```

AST · строки 1006–1006

```
1006 Возвращает Lhs % Rhs
```

<a id="sym-1349855"></a>

## UE::Shader::Private::FOpModulo::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1008 · function

```
T UE::Shader::Private::FOpModulo::operator ()(T Lhs,T Rhs) const
```

AST · строки 1008–1011

```
1010 Возвращает ModuloImpl(Lhs, GetSafeDivisor(Rhs))
```

<a id="sym-1349856"></a>

## UE::Shader::Private::FOpAtan2::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1013 · function

```
T UE::Shader::Private::FOpAtan2::operator ()(T Lhs,T Rhs) const
```

Возвращает результат FMath::Atan2 с аргументами Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1013–1013

```
1013 Возвращает FMath::Atan2(Lhs, Rhs)
```

<a id="sym-1349857"></a>

## UE::Shader::Private::FOpLess::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1014 · function

```
bool UE::Shader::Private::FOpLess::operator ()(T Lhs,T Rhs) const
```

Результат определяет оператор < для левого операнда Lhs и правого операнда Rhs.

AST · строки 1014–1014

```
1014 Возвращает Lhs < Rhs
```

<a id="sym-1349858"></a>

## UE::Shader::Private::FOpGreater::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1015 · function

```
bool UE::Shader::Private::FOpGreater::operator ()(T Lhs,T Rhs) const
```

Результат определяет оператор > для левого операнда Lhs и правого операнда Rhs.

AST · строки 1015–1015

```
1015 Возвращает Lhs > Rhs
```

<a id="sym-1349859"></a>

## UE::Shader::Private::FOpLessEqual::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1016 · function

```
bool UE::Shader::Private::FOpLessEqual::operator ()(T Lhs,T Rhs) const
```

Результат определяет оператор <= для левого операнда Lhs и правого операнда Rhs.

AST · строки 1016–1016

```
1016 Возвращает Lhs <= Rhs
```

<a id="sym-1349860"></a>

## UE::Shader::Private::FOpGreaterEqual::operator ()

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1017 · function

```
bool UE::Shader::Private::FOpGreaterEqual::operator ()(T Lhs,T Rhs) const
```

Результат определяет оператор >= для левого операнда Lhs и правого операнда Rhs.

AST · строки 1017–1017

```
1017 Возвращает Lhs >= Rhs
```

<a id="sym-1349861"></a>

## UE::Shader::Private::UnaryOp

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1020 · function

```
FValue UE::Shader::Private::UnaryOp(const Operation & Op,const FValue & Value)
```

AST · строки 1020–1066

```
1022 Если (Value.Type.IsStruct())
1024   Возвращает FValue()
1026 Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(Value.Type);
1027 Вызывает check(TypeDesc.ComponentType != EValueComponentType::Numeric)
1028 Объявляет — const int8 NumComponents = TypeDesc.NumComponents;
1030 Объявляет — FValue Result;
1031 Если (Operation::SupportsDouble)
1033   Если (TypeDesc.ComponentType == EValueComponentType::Double)
1035     Записывает в Result.Type значение MakeValueType(EValueComponentType::Double, NumComponents)
1036     Объявляет — const FDoubleValue Cast = Value.AsDouble();
1037     Цикл — for (int32 i = 0; i < NumComponents; ++i)
1039       Вызывает Result.Component.Add(Op(Cast.Component[i]))
1041     Возвращает Result
1045 Если (Operation::SupportsInt)
1047   Если (TypeDesc.ComponentType != EValueComponentType::Float)
1049     Записывает в Result.Type значение MakeValueType(EValueComponentType::Int, NumComponents)
1050     Объявляет — const FIntValue Cast = Value.AsInt();
1051     Цикл — for (int32 i = 0; i < NumComponents; ++i)
1053       Вызывает Result.Component.Add(Op(Cast.Component[i]))
1055     Возвращает Result
1059 Записывает в Result.Type значение MakeValueType(EValueComponentType::Float, NumComponents)
1060 Объявляет — const FFloatValue Cast = Value.AsFloat();
1061 Цикл — for (int32 i = 0; i < NumComponents; ++i)
1063   Вызывает Result.Component.Add(Op(Cast.Component[i]))
1065 Возвращает Result
```

<a id="sym-1349862"></a>

## UE::Shader::Private::UnaryOpInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1071 · function

```
EValueType UE::Shader::Private::UnaryOpInPlace(const Operation & Op,EValueType Type,TArrayView<FValueComponent> & Component)
```

AST · строки 1071–1127

```
1073 Объявляет — const FValueTypeDescription& TypeDesc = GetValueTypeDescription(Type);
1074 Вызывает check(TypeDesc.ComponentType != EValueComponentType::Numeric)
1075 Объявляет — const int8 NumComponents = TypeDesc.NumComponents;
1077 Объявляет — EValueType ResultType;
1080 Если (TypeDesc.ComponentType == EValueComponentType::Float)
1083   Записывает в ResultType значение Type
1084   Цикл — for (int32 i = 0; i < NumComponents; ++i)
1086     Записывает в Component[i].Float значение Op(Component[i].Float)
1088   Возвращает ResultType
1091 Если (Operation::SupportsDouble)
1093   Если (TypeDesc.ComponentType == EValueComponentType::Double)
1096     Записывает в ResultType значение Type
1097     Цикл — for (int32 i = 0; i < NumComponents; ++i)
1099       Записывает в Component[i].Double значение Op(Component[i].Double)
1101     Возвращает ResultType
1105 Если (Operation::SupportsInt)
1108   Записывает в ResultType значение MakeValueType(EValueComponentType::Int, NumComponents)
1109   Объявляет — const FCastInt Cast;
1110   Цикл — for (int32 i = 0; i < NumComponents; ++i)
1112     Записывает в Component[i].Int значение Op(Cast(TypeDesc.ComponentType,Component[i]))
1114   Возвращает ResultType
1116 Иначе
1119   Записывает в ResultType значение MakeValueType(EValueComponentType::Float, NumComponents)
1120   Объявляет — const FCastFloat Cast;
1121   Цикл — for (int32 i = 0; i < NumComponents; ++i)
1123     Записывает в Component[i].Float значение Op(Cast(TypeDesc.ComponentType, Component[i]))
1125   Возвращает ResultType
```

<a id="sym-1349863"></a>

## UE::Shader::Private::GetNumComponentsResult

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1129 · function

```
int8 UE::Shader::Private::GetNumComponentsResult(int8 Lhs,int8 Rhs)
```

AST · строки 1129–1134

```
1133 Возвращает (Lhs == 1 || Rhs == 1) ? FMath::Max(Lhs, Rhs) : FMath::Min(Lhs, Rhs)
```

<a id="sym-1349864"></a>

## UE::Shader::Private::BinaryOp

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1137 · function

```
FValue UE::Shader::Private::BinaryOp(const Operation & Op,const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1137–1188

```
1139 Если (Lhs.Type.IsStruct() || Rhs.Type.IsStruct())
1141   Возвращает FValue()
1143 Объявляет — const FValueTypeDescription& LhsDesc = GetValueTypeDescription(Lhs.Type);
1144 Объявляет — const FValueTypeDescription& RhsDesc = GetValueTypeDescription(Rhs.Type);
1145 Вызывает check(LhsDesc.ComponentType != EValueComponentType::Numeric)
1146 Вызывает check(RhsDesc.ComponentType != EValueComponentType::Numeric)
1147 Объявляет — const int8 NumComponents = GetNumComponentsResult(LhsDesc.NumComponents, RhsDesc.NumComponents);
1149 Объявляет — FValue Result;
1150 Если (Operation::SupportsDouble)
1152   Если (LhsDesc.ComponentType == EValueComponentType::Double || RhsDesc.ComponentType == EValueComponentType::Double)
1154     Записывает в Result.Type значение MakeValueType(EValueComponentType::Double, NumComponents)
1155     Объявляет — const FDoubleValue LhsCast = Lhs.AsDouble();
1156     Объявляет — const FDoubleValue RhsCast = Rhs.AsDouble();
1157     Цикл — for (int32 i = 0; i < NumComponents; ++i)
1159       Вызывает Result.Component.Add(Op(LhsCast.Component[i], RhsCast.Component[i]))
1161     Возвращает Result
1165 Если (Operation::SupportsInt)
1167   Если (LhsDesc.ComponentType != EValueComponentType::Float && RhsDesc.ComponentType != EValueComponentType::Float)
1169     Записывает в Result.Type значение MakeValueType(EValueComponentType::Int, NumComponents)
1170     Объявляет — const FIntValue LhsCast = Lhs.AsInt();
1171     Объявляет — const FIntValue RhsCast = Rhs.AsInt();
1172     Цикл — for (int32 i = 0; i < NumComponents; ++i)
1174       Вызывает Result.Component.Add(Op(LhsCast.Component[i], RhsCast.Component[i]))
1176     Возвращает Result
1180 Записывает в Result.Type значение MakeValueType(EValueComponentType::Float, NumComponents)
1181 Объявляет — const FFloatValue LhsCast = Lhs.AsFloat();
1182 Объявляет — const FFloatValue RhsCast = Rhs.AsFloat();
1183 Цикл — for (int32 i = 0; i < NumComponents; ++i)
1185   Вызывает Result.Component.Add(Op(LhsCast.Component[i], RhsCast.Component[i]))
1187 Возвращает Result
```

<a id="sym-1349865"></a>

## UE::Shader::Private::BinaryOpInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1196 · function

```
EValueType UE::Shader::Private::BinaryOpInPlace(const Operation & Op,EValueType LhsType,EValueType RhsType,TArrayView<FValueComponent> & Component,int32 & OutComponentsConsumed)
```

AST · строки 1196–1284

```
1198 Объявляет — const FValueTypeDescription& LhsDesc = GetValueTypeDescription(LhsType);
1199 Объявляет — const FValueTypeDescription& RhsDesc = GetValueTypeDescription(RhsType);
1200 Вызывает check(LhsDesc.ComponentType != EValueComponentType::Numeric)
1201 Вызывает check(RhsDesc.ComponentType != EValueComponentType::Numeric)
1202 Объявляет — const int8 NumComponents = GetNumComponentsResult(LhsDesc.NumComponents, RhsDesc.NumComponents);
1204 Записывает в OutComponentsConsumed значение LhsDesc.NumComponents + RhsDesc.NumComponents - NumComponents
1205 Вызывает check(OutComponentsConsumed >= 0)
1207 Объявляет — EValueType ResultType;
1210 Если (LhsDesc.ComponentType == EValueComponentType::Float && RhsDesc.ComponentType == EValueComponentType::Float)
1212   Записывает в ResultType значение MakeValueType(EValueComponentType::Float, NumComponents)
1215   Объявляет — int32 LhsIncrement = (LhsDesc.NumComponents == 1) ? 0 : 1;
1216   Объявляет — int32 RhsIncrement = (RhsDesc.NumComponents == 1) ? 0 : 1;
1217   Объявляет — int32 LhsComponent = 0;
1218   Объявляет — int32 RhsComponent = LhsDesc.NumComponents;
1221   Объявляет — FFloatValue TempResult;
1222   Цикл — for (int32 i = 0; i < NumComponents; i++, LhsComponent += LhsIncrement, RhsComponent += RhsIncrement)
1224     Записывает в TempResult.Component[i] значение Op(Component[LhsComponent].Float, Component[RhsComponent].Float)
1226   Цикл — for (int32 i = 0; i < NumComponents; i++)
1228     Записывает в Component[i].Float значение TempResult.Component[i]
1231   Возвращает ResultType
1234 Если (Operation::SupportsDouble)
1236   Если (LhsDesc.ComponentType == EValueComponentType::Double || RhsDesc.ComponentType == EValueComponentType::Double)
1238     Записывает в ResultType значение MakeValueType(EValueComponentType::Double, NumComponents)
1240     Объявляет — FDoubleValue LhsCast;
1241     Объявляет — FDoubleValue RhsCast;
1242     Вызывает Private::AsTypeInPlace(Private::FCastDouble(), LhsType, TArrayView<FValueComponent>(Component.GetData(), LhsDesc.NumComponents), LhsCast)
1243     Вызывает Private::AsTypeInPlace(Private::FCastDouble(), RhsType, TArrayView<FValueComponent>(Component.GetData() + LhsDesc.NumComponents, RhsDesc.NumComponents), RhsCast)
1245     Цикл — for (int32 i = 0; i < NumComponents; ++i)
1247       Записывает в Component[i].Double значение Op(LhsCast.Component[i], RhsCast.Component[i])
1249     Возвращает ResultType
1253 Если (Operation::SupportsInt)
1255   Если (LhsDesc.ComponentType != EValueComponentType::Float && RhsDesc.ComponentType != EValueComponentType::Float)
1257     Записывает в ResultType значение MakeValueType(EValueComponentType::Int, NumComponents)
1259     Объявляет — FIntValue LhsCast;
1260     Объявляет — FIntValue RhsCast;
1261     Вызывает Private::AsTypeInPlace(Private::FCastInt(), LhsType, TArrayView<FValueComponent>(Component.GetData(), LhsDesc.NumComponents), LhsCast)
1262     Вызывает Private::AsTypeInPlace(Private::FCastInt(), RhsType, TArrayView<FValueComponent>(Component.GetData() + LhsDesc.NumComponents, RhsDesc.NumComponents), RhsCast)
1264     Цикл — for (int32 i = 0; i < NumComponents; ++i)
1266       Записывает в Component[i].Int значение Op(LhsCast.Component[i], RhsCast.Component[i])
1268     Возвращает ResultType
1272 Записывает в ResultType значение MakeValueType(EValueComponentType::Float, NumComponents)
1274 Объявляет — FFloatValue LhsCast;
1275 Объявляет — FFloatValue RhsCast;
1276 Вызывает Private::AsTypeInPlace(Private::FCastFloat(), LhsType, TArrayView<FValueComponent>(Component.GetData(), LhsDesc.NumComponents), LhsCast)
1277 Вызывает Private::AsTypeInPlace(Private::FCastFloat(), RhsType, TArrayView<FValueComponent>(Component.GetData() + LhsDesc.NumComponents, RhsDesc.NumComponents), RhsCast)
1279 Цикл — for (int32 i = 0; i < NumComponents; ++i)
1281   Записывает в Component[i].Float значение Op(LhsCast.Component[i], RhsCast.Component[i])
1283 Возвращает ResultType
```

<a id="sym-1349866"></a>

## UE::Shader::Private::CompareOp

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1287 · function

```
FValue UE::Shader::Private::CompareOp(const Operation & Op,const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1287–1336

```
1289 Если (Lhs.Type.IsStruct() || Rhs.Type.IsStruct())
1291   Возвращает FValue()
1293 Объявляет — const FValueTypeDescription& LhsDesc = GetValueTypeDescription(Lhs.Type);
1294 Объявляет — const FValueTypeDescription& RhsDesc = GetValueTypeDescription(Rhs.Type);
1295 Вызывает check(LhsDesc.ComponentType != EValueComponentType::Numeric)
1296 Вызывает check(RhsDesc.ComponentType != EValueComponentType::Numeric)
1297 Объявляет — const int8 NumComponents = GetNumComponentsResult(LhsDesc.NumComponents, RhsDesc.NumComponents);
1299 Объявляет — FValue Result;
1300 Записывает в Result.Type значение MakeValueType(EValueComponentType::Bool, NumComponents)
1301 Если (Operation::SupportsDouble)
1303   Если (LhsDesc.ComponentType == EValueComponentType::Double || RhsDesc.ComponentType == EValueComponentType::Double)
1305     Объявляет — const FDoubleValue LhsCast = Lhs.AsDouble();
1306     Объявляет — const FDoubleValue RhsCast = Rhs.AsDouble();
1307     Цикл — for (int32 i = 0; i < NumComponents; ++i)
1309       Вызывает Result.Component.Add(Op(LhsCast.Component[i], RhsCast.Component[i]))
1311     Возвращает Result
1315 Если (Operation::SupportsInt)
1317   Если (LhsDesc.ComponentType != EValueComponentType::Float && RhsDesc.ComponentType != EValueComponentType::Float)
1319     Объявляет — const FIntValue LhsCast = Lhs.AsInt();
1320     Объявляет — const FIntValue RhsCast = Rhs.AsInt();
1321     Цикл — for (int32 i = 0; i < NumComponents; ++i)
1323       Вызывает Result.Component.Add(Op(LhsCast.Component[i], RhsCast.Component[i]))
1325     Возвращает Result
1329 Объявляет — const FFloatValue LhsCast = Lhs.AsFloat();
1330 Объявляет — const FFloatValue RhsCast = Rhs.AsFloat();
1331 Цикл — for (int32 i = 0; i < NumComponents; ++i)
1333   Вызывает Result.Component.Add(Op(LhsCast.Component[i], RhsCast.Component[i]))
1335 Возвращает Result
```

<a id="sym-1349867"></a>

## UE::Shader::operator ==

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1340 · function

```
bool UE::Shader::operator ==(const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1340–1356

```
1342 Если (Lhs.Type != Rhs.Type)
1344   Возвращает false
1347 Вызывает check(Lhs.Component.Num() == Rhs.Component.Num())
1348 Цикл — for (int32 i = 0u; i < Lhs.Component.Num(); ++i)
1350   Если (Lhs.Component[i].Packed != Rhs.Component[i].Packed)
1352     Возвращает false
1355 Возвращает true
```

<a id="sym-1349868"></a>

## UE::Shader::GetTypeHash

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1358 · function

```
uint32 UE::Shader::GetTypeHash(const FType & Type)
```

AST · строки 1358–1366

```
1360 Объявляет — uint32 Result = ::GetTypeHash(Type.ValueType);
1361 Если (Type.IsStruct())
1363   Записывает в Result значение HashCombine(Result, ::GetTypeHash(Type.StructType))
1365 Возвращает Result
```

<a id="sym-1349869"></a>

## UE::Shader::GetTypeHash

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1368 · function

```
uint32 UE::Shader::GetTypeHash(const FValue & Value)
```

AST · строки 1368–1387

```
1370 Объявляет — uint32 Result = GetTypeHash(Value.Type);
1371 Объявляет — const int32 NumComponents = Value.Type.GetNumComponents();
1372 Цикл — for(int32 Index = 0; Index < NumComponents; ++Index)
1374   Объявляет — uint32 ComponentHash = 0u;
1375   Выбор ветви — switch (Value.Type.GetComponentType(Index))
1377     Ветка EValueComponentType::Float
1377       Записывает в ComponentHash значение ::GetTypeHash(Value.Component[Index].Float)
1377       Выходит из ближайшего цикла или switch — break;
1378     Ветка EValueComponentType::Double
1378       Записывает в ComponentHash значение ::GetTypeHash(Value.Component[Index].Double)
1378       Выходит из ближайшего цикла или switch — break;
1379     Ветка EValueComponentType::Int
1379       Записывает в ComponentHash значение ::GetTypeHash(Value.Component[Index].Int)
1379       Выходит из ближайшего цикла или switch — break;
1380     Ветка EValueComponentType::Bool
1380       Записывает в ComponentHash значение ::GetTypeHash(Value.Component[Index].Bool)
1380       Выходит из ближайшего цикла или switch — break;
1381     Ветка EValueComponentType::Numeric
1381       Записывает в ComponentHash значение ::GetTypeHash(Value.Component[Index].Double)
1381       Выходит из ближайшего цикла или switch — break;
1382     Ветка default
1382       Вызывает checkNoEntry()
1382       Выходит из ближайшего цикла или switch — break;
1384   Записывает в Result значение HashCombine(Result, ComponentHash)
1386 Возвращает Result
```

<a id="sym-1349870"></a>

## UE::Shader::Neg

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1389 · function

```
FValue UE::Shader::Neg(const FValue & Value)
```

AST · строки 1389–1392

```
1391 Возвращает Private::UnaryOp(Private::FOpNeg(), Value)
```

<a id="sym-1349871"></a>

## UE::Shader::Abs

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1394 · function

```
FValue UE::Shader::Abs(const FValue & Value)
```

AST · строки 1394–1397

```
1396 Возвращает Private::UnaryOp(Private::FOpAbs(), Value)
```

<a id="sym-1349872"></a>

## UE::Shader::Saturate

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1399 · function

```
FValue UE::Shader::Saturate(const FValue & Value)
```

AST · строки 1399–1402

```
1401 Возвращает Private::UnaryOp(Private::FOpSaturate(), Value)
```

<a id="sym-1349873"></a>

## UE::Shader::Floor

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1404 · function

```
FValue UE::Shader::Floor(const FValue & Value)
```

AST · строки 1404–1407

```
1406 Возвращает Private::UnaryOp(Private::FOpFloor(), Value)
```

<a id="sym-1349874"></a>

## UE::Shader::Ceil

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1409 · function

```
FValue UE::Shader::Ceil(const FValue & Value)
```

AST · строки 1409–1412

```
1411 Возвращает Private::UnaryOp(Private::FOpCeil(), Value)
```

<a id="sym-1349875"></a>

## UE::Shader::Round

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1414 · function

```
FValue UE::Shader::Round(const FValue & Value)
```

AST · строки 1414–1417

```
1416 Возвращает Private::UnaryOp(Private::FOpRound(), Value)
```

<a id="sym-1349876"></a>

## UE::Shader::Trunc

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1419 · function

```
FValue UE::Shader::Trunc(const FValue & Value)
```

AST · строки 1419–1422

```
1421 Возвращает Private::UnaryOp(Private::FOpTrunc(), Value)
```

<a id="sym-1349877"></a>

## UE::Shader::Sign

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1424 · function

```
FValue UE::Shader::Sign(const FValue & Value)
```

AST · строки 1424–1427

```
1426 Возвращает Private::UnaryOp(Private::FOpSign(), Value)
```

<a id="sym-1349878"></a>

## UE::Shader::Frac

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1429 · function

```
FValue UE::Shader::Frac(const FValue & Value)
```

AST · строки 1429–1432

```
1431 Возвращает Private::UnaryOp(Private::FOpFrac(), Value)
```

<a id="sym-1349879"></a>

## UE::Shader::Fractional

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1434 · function

```
FValue UE::Shader::Fractional(const FValue & Value)
```

AST · строки 1434–1437

```
1436 Возвращает Private::UnaryOp(Private::FOpFractional(), Value)
```

<a id="sym-1349880"></a>

## UE::Shader::Sqrt

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1439 · function

```
FValue UE::Shader::Sqrt(const FValue & Value)
```

AST · строки 1439–1442

```
1441 Возвращает Private::UnaryOp(Private::FOpSqrt(), Value)
```

<a id="sym-1349881"></a>

## UE::Shader::Rcp

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1444 · function

```
FValue UE::Shader::Rcp(const FValue & Value)
```

AST · строки 1444–1447

```
1446 Возвращает Private::UnaryOp(Private::FOpRcp(), Value)
```

<a id="sym-1349882"></a>

## UE::Shader::Exp

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1449 · function

```
FValue UE::Shader::Exp(const FValue & Value)
```

AST · строки 1449–1452

```
1451 Возвращает Private::UnaryOp(Private::FOpExp(), Value)
```

<a id="sym-1349883"></a>

## UE::Shader::Exp2

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1454 · function

```
FValue UE::Shader::Exp2(const FValue & Value)
```

AST · строки 1454–1457

```
1456 Возвращает Private::UnaryOp(Private::FOpExp2(), Value)
```

<a id="sym-1349884"></a>

## UE::Shader::Log

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1459 · function

```
FValue UE::Shader::Log(const FValue & Value)
```

AST · строки 1459–1462

```
1461 Возвращает Private::UnaryOp(Private::FOpLog(), Value)
```

<a id="sym-1349885"></a>

## UE::Shader::Log2

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1464 · function

```
FValue UE::Shader::Log2(const FValue & Value)
```

AST · строки 1464–1467

```
1466 Возвращает Private::UnaryOp(Private::FOpLog2(), Value)
```

<a id="sym-1349886"></a>

## UE::Shader::Log10

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1469 · function

```
FValue UE::Shader::Log10(const FValue & Value)
```

AST · строки 1469–1472

```
1471 Возвращает Private::UnaryOp(Private::FOpLog10(), Value)
```

<a id="sym-1349887"></a>

## UE::Shader::Sin

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1474 · function

```
FValue UE::Shader::Sin(const FValue & Value)
```

AST · строки 1474–1477

```
1476 Возвращает Private::UnaryOp(Private::FOpSin(), Value)
```

<a id="sym-1349888"></a>

## UE::Shader::Cos

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1479 · function

```
FValue UE::Shader::Cos(const FValue & Value)
```

AST · строки 1479–1482

```
1481 Возвращает Private::UnaryOp(Private::FOpCos(), Value)
```

<a id="sym-1349889"></a>

## UE::Shader::Tan

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1484 · function

```
FValue UE::Shader::Tan(const FValue & Value)
```

AST · строки 1484–1487

```
1486 Возвращает Private::UnaryOp(Private::FOpTan(), Value)
```

<a id="sym-1349890"></a>

## UE::Shader::Asin

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1489 · function

```
FValue UE::Shader::Asin(const FValue & Value)
```

AST · строки 1489–1492

```
1491 Возвращает Private::UnaryOp(Private::FOpAsin(), Value)
```

<a id="sym-1349891"></a>

## UE::Shader::Acos

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1494 · function

```
FValue UE::Shader::Acos(const FValue & Value)
```

AST · строки 1494–1497

```
1496 Возвращает Private::UnaryOp(Private::FOpAcos(), Value)
```

<a id="sym-1349892"></a>

## UE::Shader::Atan

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1499 · function

```
FValue UE::Shader::Atan(const FValue & Value)
```

AST · строки 1499–1502

```
1501 Возвращает Private::UnaryOp(Private::FOpAtan(), Value)
```

<a id="sym-1349893"></a>

## UE::Shader::Add

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1504 · function

```
FValue UE::Shader::Add(const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1504–1507

```
1506 Возвращает Private::BinaryOp(Private::FOpAdd(), Lhs, Rhs)
```

<a id="sym-1349894"></a>

## UE::Shader::Sub

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1509 · function

```
FValue UE::Shader::Sub(const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1509–1512

```
1511 Возвращает Private::BinaryOp(Private::FOpSub(), Lhs, Rhs)
```

<a id="sym-1349895"></a>

## UE::Shader::Mul

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1514 · function

```
FValue UE::Shader::Mul(const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1514–1517

```
1516 Возвращает Private::BinaryOp(Private::FOpMul(), Lhs, Rhs)
```

<a id="sym-1349896"></a>

## UE::Shader::Div

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1519 · function

```
FValue UE::Shader::Div(const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1519–1522

```
1521 Возвращает Private::BinaryOp(Private::FOpDiv(), Lhs, Rhs)
```

<a id="sym-1349897"></a>

## UE::Shader::Less

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1524 · function

```
FValue UE::Shader::Less(const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1524–1527

```
1526 Возвращает Private::CompareOp(Private::FOpLess(), Lhs, Rhs)
```

<a id="sym-1349898"></a>

## UE::Shader::Greater

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1529 · function

```
FValue UE::Shader::Greater(const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1529–1532

```
1531 Возвращает Private::CompareOp(Private::FOpGreater(), Lhs, Rhs)
```

<a id="sym-1349899"></a>

## UE::Shader::LessEqual

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1534 · function

```
FValue UE::Shader::LessEqual(const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1534–1537

```
1536 Возвращает Private::CompareOp(Private::FOpLessEqual(), Lhs, Rhs)
```

<a id="sym-1349900"></a>

## UE::Shader::GreaterEqual

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1539 · function

```
FValue UE::Shader::GreaterEqual(const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1539–1542

```
1541 Возвращает Private::CompareOp(Private::FOpGreaterEqual(), Lhs, Rhs)
```

<a id="sym-1349901"></a>

## UE::Shader::Min

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1544 · function

```
FValue UE::Shader::Min(const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1544–1547

```
1546 Возвращает Private::BinaryOp(Private::FOpMin(), Lhs, Rhs)
```

<a id="sym-1349902"></a>

## UE::Shader::Max

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1549 · function

```
FValue UE::Shader::Max(const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1549–1552

```
1551 Возвращает Private::BinaryOp(Private::FOpMax(), Lhs, Rhs)
```

<a id="sym-1349903"></a>

## UE::Shader::Fmod

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1554 · function

```
FValue UE::Shader::Fmod(const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1554–1557

```
1556 Возвращает Private::BinaryOp(Private::FOpFmod(), Lhs, Rhs)
```

<a id="sym-1349904"></a>

## UE::Shader::Modulo

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1559 · function

```
FValue UE::Shader::Modulo(const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1559–1562

```
1561 Возвращает Private::BinaryOp(Private::FOpModulo(), Lhs, Rhs)
```

<a id="sym-1349905"></a>

## UE::Shader::Atan2

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1564 · function

```
FValue UE::Shader::Atan2(const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1564–1567

```
1566 Возвращает Private::BinaryOp(Private::FOpAtan2(), Lhs, Rhs)
```

<a id="sym-1349906"></a>

## UE::Shader::Clamp

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1569 · function

```
FValue UE::Shader::Clamp(const FValue & Value,const FValue & Low,const FValue & High)
```

AST · строки 1569–1572

```
1571 Возвращает Min(Max(Value, Low), High)
```

<a id="sym-1349907"></a>

## UE::Shader::Dot

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1574 · function

```
FValue UE::Shader::Dot(const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1574–1622

```
1576 Если (Lhs.Type.IsStruct() || Rhs.Type.IsStruct())
1578   Возвращает FValue()
1580 Объявляет — const FValueTypeDescription& LhsDesc = GetValueTypeDescription(Lhs.Type);
1581 Объявляет — const FValueTypeDescription& RhsDesc = GetValueTypeDescription(Rhs.Type);
1582 Объявляет — const int8 NumComponents = Private::GetNumComponentsResult(LhsDesc.NumComponents, RhsDesc.NumComponents);
1584 Объявляет — FValue Result;
1585 Если (LhsDesc.ComponentType == EValueComponentType::Double || RhsDesc.ComponentType == EValueComponentType::Double)
1587   Записывает в Result.Type значение EValueType::Double1
1588   Объявляет — const FDoubleValue LhsValue = Lhs.AsDouble();
1589   Объявляет — const FDoubleValue RhsValue = Rhs.AsDouble();
1590   Объявляет — double ComponentValue = 0.0;
1591   Цикл — for (int32 i = 0; i < NumComponents; ++i)
1593     Обновляет ComponentValue операцией += с LhsValue.Component[i] * RhsValue.Component[i]
1595   Вызывает Result.Component.Add(ComponentValue)
1597 Иначе
1597   Если (LhsDesc.ComponentType == EValueComponentType::Float || RhsDesc.ComponentType == EValueComponentType::Float)
1599     Записывает в Result.Type значение EValueType::Float1
1600     Объявляет — const FFloatValue LhsValue = Lhs.AsFloat();
1601     Объявляет — const FFloatValue RhsValue = Rhs.AsFloat();
1602     Объявляет — float ComponentValue = 0.0f;
1603     Цикл — for (int32 i = 0; i < NumComponents; ++i)
1605       Обновляет ComponentValue операцией += с LhsValue.Component[i] * RhsValue.Component[i]
1607     Вызывает Result.Component.Add(ComponentValue)
1609   Иначе
1611     Записывает в Result.Type значение EValueType::Int1
1612     Объявляет — const FIntValue LhsValue = Lhs.AsInt();
1613     Объявляет — const FIntValue RhsValue = Rhs.AsInt();
1614     Объявляет — int32 ComponentValue = 0;
1615     Цикл — for (int32 i = 0; i < NumComponents; ++i)
1617       Обновляет ComponentValue операцией += с LhsValue.Component[i] * RhsValue.Component[i]
1619     Вызывает Result.Component.Add(ComponentValue)
1621 Возвращает Result
```

<a id="sym-1349908"></a>

## UE::Shader::Cross

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1624 · function

```
FValue UE::Shader::Cross(const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1624–1665

```
1626 Если (Lhs.Type.IsStruct() || Rhs.Type.IsStruct())
1628   Возвращает FValue()
1630 Объявляет — const FValueTypeDescription& LhsDesc = GetValueTypeDescription(Lhs.Type);
1631 Объявляет — const FValueTypeDescription& RhsDesc = GetValueTypeDescription(Rhs.Type);
1633 Объявляет — FValue Result;
1634 Если (LhsDesc.ComponentType == EValueComponentType::Double || RhsDesc.ComponentType == EValueComponentType::Double)
1636   Записывает в Result.Type значение EValueType::Double3
1637   Объявляет — const FDoubleValue LhsValue = Lhs.AsDouble();
1638   Объявляет — const FDoubleValue RhsValue = Rhs.AsDouble();
1640   Вызывает Result.Component.Add(LhsValue.Component[1] * RhsValue.Component[2] - LhsValue.Component[2] * RhsValue.Component[1])
1641   Вызывает Result.Component.Add(LhsValue.Component[2] * RhsValue.Component[0] - LhsValue.Component[0] * RhsValue.Component[2])
1642   Вызывает Result.Component.Add(LhsValue.Component[0] * RhsValue.Component[1] - LhsValue.Component[1] * RhsValue.Component[0])
1644 Иначе
1644   Если (LhsDesc.ComponentType == EValueComponentType::Float || RhsDesc.ComponentType == EValueComponentType::Float)
1646     Записывает в Result.Type значение EValueType::Float3
1647     Объявляет — const FFloatValue LhsValue = Lhs.AsFloat();
1648     Объявляет — const FFloatValue RhsValue = Rhs.AsFloat();
1650     Вызывает Result.Component.Add(LhsValue.Component[1] * RhsValue.Component[2] - LhsValue.Component[2] * RhsValue.Component[1])
1651     Вызывает Result.Component.Add(LhsValue.Component[2] * RhsValue.Component[0] - LhsValue.Component[0] * RhsValue.Component[2])
1652     Вызывает Result.Component.Add(LhsValue.Component[0] * RhsValue.Component[1] - LhsValue.Component[1] * RhsValue.Component[0])
1654   Иначе
1656     Записывает в Result.Type значение EValueType::Int3
1657     Объявляет — const FIntValue LhsValue = Lhs.AsInt();
1658     Объявляет — const FIntValue RhsValue = Rhs.AsInt();
1660     Вызывает Result.Component.Add(LhsValue.Component[1] * RhsValue.Component[2] - LhsValue.Component[2] * RhsValue.Component[1])
1661     Вызывает Result.Component.Add(LhsValue.Component[2] * RhsValue.Component[0] - LhsValue.Component[0] * RhsValue.Component[2])
1662     Вызывает Result.Component.Add(LhsValue.Component[0] * RhsValue.Component[1] - LhsValue.Component[1] * RhsValue.Component[0])
1664 Возвращает Result
```

<a id="sym-1349909"></a>

## UE::Shader::Append

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1667 · function

```
FValue UE::Shader::Append(const FValue & Lhs,const FValue & Rhs)
```

AST · строки 1667–1736

```
1669 Если (Lhs.Type.IsStruct() || Rhs.Type.IsStruct())
1671   Возвращает FValue()
1673 Объявляет — const FValueTypeDescription& LhsDesc = GetValueTypeDescription(Lhs.Type);
1674 Объявляет — const FValueTypeDescription& RhsDesc = GetValueTypeDescription(Rhs.Type);
1676 Объявляет — FValue Result;
1677 Объявляет — const int32 NumComponents = FMath::Min<int32>(LhsDesc.NumComponents + RhsDesc.NumComponents, 4);
1678 Если (LhsDesc.ComponentType == RhsDesc.ComponentType)
1683   Записывает в Result.Type значение MakeValueType(LhsDesc.ComponentType, NumComponents)
1684   Цикл — for (int32 i = 0; i < LhsDesc.NumComponents && Result.Component.Num() < NumComponents; ++i)
1686     Вызывает Result.Component.Add(Lhs.Component[i])
1688   Цикл — for (int32 i = 0; i < RhsDesc.NumComponents && Result.Component.Num() < NumComponents; ++i)
1690     Вызывает Result.Component.Add(Rhs.Component[i])
1693 Иначе
1693   Если (LhsDesc.ComponentType == EValueComponentType::Double || RhsDesc.ComponentType == EValueComponentType::Double)
1695     Записывает в Result.Type значение MakeValueType(EValueComponentType::Double, NumComponents)
1696     Объявляет — const FDoubleValue LhsValue = Lhs.AsDouble();
1697     Объявляет — const FDoubleValue RhsValue = Rhs.AsDouble();
1698     Цикл — for (int32 i = 0; i < LhsDesc.NumComponents && Result.Component.Num() < NumComponents; ++i)
1700       Вызывает Result.Component.Add(LhsValue.Component[i])
1702     Цикл — for (int32 i = 0; i < RhsDesc.NumComponents && Result.Component.Num() < NumComponents; ++i)
1704       Вызывает Result.Component.Add(RhsValue.Component[i])
1707   Иначе
1707     Если (LhsDesc.ComponentType == EValueComponentType::Float || RhsDesc.ComponentType == EValueComponentType::Float)
1709       Записывает в Result.Type значение MakeValueType(EValueComponentType::Float, NumComponents)
1710       Объявляет — const FFloatValue LhsValue = Lhs.AsFloat();
1711       Объявляет — const FFloatValue RhsValue = Rhs.AsFloat();
1712       Цикл — for (int32 i = 0; i < LhsDesc.NumComponents && Result.Component.Num() < NumComponents; ++i)
1714         Вызывает Result.Component.Add(LhsValue.Component[i])
1716       Цикл — for (int32 i = 0; i < RhsDesc.NumComponents && Result.Component.Num() < NumComponents; ++i)
1718         Вызывает Result.Component.Add(RhsValue.Component[i])
1721     Иначе
1723       Записывает в Result.Type значение MakeValueType(EValueComponentType::Int, NumComponents)
1724       Объявляет — const FIntValue LhsValue = Lhs.AsInt();
1725       Объявляет — const FIntValue RhsValue = Rhs.AsInt();
1726       Цикл — for (int32 i = 0; i < LhsDesc.NumComponents && Result.Component.Num() < NumComponents; ++i)
1728         Вызывает Result.Component.Add(LhsValue.Component[i])
1730       Цикл — for (int32 i = 0; i < RhsDesc.NumComponents && Result.Component.Num() < NumComponents; ++i)
1732         Вызывает Result.Component.Add(RhsValue.Component[i])
1735 Возвращает Result
```

<a id="sym-1349910"></a>

## UE::Shader::Cast

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1738 · function

```
FValue UE::Shader::Cast(const FValue & Value,EValueType Type)
```

AST · строки 1738–1759

```
1740 Объявляет — const EValueType SourceType = Value.GetType();
1741 Если (Type == SourceType)
1743   Возвращает Value
1746 Объявляет — FValue Result;
1747 Записывает в Result.Type значение Type
1749 Выбор ветви — switch (GetValueTypeDescription(Type).ComponentType)
1751   Ветка EValueComponentType::Float
1751     Вызывает Private::Cast(Private::FCastFloat(), Value, Result)
1751     Выходит из ближайшего цикла или switch — break;
1752   Ветка EValueComponentType::Double
1752     Вызывает Private::Cast(Private::FCastDouble(), Value, Result)
1752     Выходит из ближайшего цикла или switch — break;
1753   Ветка EValueComponentType::Int
1753     Вызывает Private::Cast(Private::FCastInt(), Value, Result)
1753     Выходит из ближайшего цикла или switch — break;
1754   Ветка EValueComponentType::Bool
1754     Вызывает Private::Cast(Private::FCastBool(), Value, Result)
1754     Выходит из ближайшего цикла или switch — break;
1755   Ветка default
1755     Вызывает checkNoEntry()
1755     Выходит из ближайшего цикла или switch — break;
1758 Возвращает Result
```

<a id="sym-1349911"></a>

## UE::Shader::NegInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1762 · function

```
EValueType UE::Shader::NegInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1762–1765

```
1764 Возвращает Private::UnaryOpInPlace(Private::FOpNeg(), Type, Component)
```

<a id="sym-1349912"></a>

## UE::Shader::AbsInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1767 · function

```
EValueType UE::Shader::AbsInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1767–1770

```
1769 Возвращает Private::UnaryOpInPlace(Private::FOpAbs(), Type, Component)
```

<a id="sym-1349913"></a>

## UE::Shader::SaturateInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1772 · function

```
EValueType UE::Shader::SaturateInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1772–1775

```
1774 Возвращает Private::UnaryOpInPlace(Private::FOpSaturate(), Type, Component)
```

<a id="sym-1349914"></a>

## UE::Shader::FloorInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1777 · function

```
EValueType UE::Shader::FloorInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1777–1780

```
1779 Возвращает Private::UnaryOpInPlace(Private::FOpFloor(), Type, Component)
```

<a id="sym-1349915"></a>

## UE::Shader::CeilInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1782 · function

```
EValueType UE::Shader::CeilInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1782–1785

```
1784 Возвращает Private::UnaryOpInPlace(Private::FOpCeil(), Type, Component)
```

<a id="sym-1349916"></a>

## UE::Shader::RoundInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1787 · function

```
EValueType UE::Shader::RoundInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1787–1790

```
1789 Возвращает Private::UnaryOpInPlace(Private::FOpRound(), Type, Component)
```

<a id="sym-1349917"></a>

## UE::Shader::TruncInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1792 · function

```
EValueType UE::Shader::TruncInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1792–1795

```
1794 Возвращает Private::UnaryOpInPlace(Private::FOpTrunc(), Type, Component)
```

<a id="sym-1349918"></a>

## UE::Shader::SignInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1797 · function

```
EValueType UE::Shader::SignInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1797–1800

```
1799 Возвращает Private::UnaryOpInPlace(Private::FOpSign(), Type, Component)
```

<a id="sym-1349919"></a>

## UE::Shader::FracInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1802 · function

```
EValueType UE::Shader::FracInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1802–1805

```
1804 Возвращает Private::UnaryOpInPlace(Private::FOpFrac(), Type, Component)
```

<a id="sym-1349920"></a>

## UE::Shader::FractionalInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1807 · function

```
EValueType UE::Shader::FractionalInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1807–1810

```
1809 Возвращает Private::UnaryOpInPlace(Private::FOpFractional(), Type, Component)
```

<a id="sym-1349921"></a>

## UE::Shader::SqrtInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1812 · function

```
EValueType UE::Shader::SqrtInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1812–1815

```
1814 Возвращает Private::UnaryOpInPlace(Private::FOpSqrt(), Type, Component)
```

<a id="sym-1349922"></a>

## UE::Shader::RcpInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1817 · function

```
EValueType UE::Shader::RcpInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1817–1820

```
1819 Возвращает Private::UnaryOpInPlace(Private::FOpRcp(), Type, Component)
```

<a id="sym-1349923"></a>

## UE::Shader::ExpInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1822 · function

```
EValueType UE::Shader::ExpInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1822–1825

```
1824 Возвращает Private::UnaryOpInPlace(Private::FOpExp(), Type, Component)
```

<a id="sym-1349924"></a>

## UE::Shader::Exp2InPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1827 · function

```
EValueType UE::Shader::Exp2InPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1827–1830

```
1829 Возвращает Private::UnaryOpInPlace(Private::FOpExp2(), Type, Component)
```

<a id="sym-1349925"></a>

## UE::Shader::LogInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1832 · function

```
EValueType UE::Shader::LogInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1832–1835

```
1834 Возвращает Private::UnaryOpInPlace(Private::FOpLog(), Type, Component)
```

<a id="sym-1349926"></a>

## UE::Shader::Log2InPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1837 · function

```
EValueType UE::Shader::Log2InPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1837–1840

```
1839 Возвращает Private::UnaryOpInPlace(Private::FOpLog2(), Type, Component)
```

<a id="sym-1349927"></a>

## UE::Shader::Log10InPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1842 · function

```
EValueType UE::Shader::Log10InPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1842–1845

```
1844 Возвращает Private::UnaryOpInPlace(Private::FOpLog10(), Type, Component)
```

<a id="sym-1349928"></a>

## UE::Shader::SinInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1847 · function

```
EValueType UE::Shader::SinInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1847–1850

```
1849 Возвращает Private::UnaryOpInPlace(Private::FOpSin(), Type, Component)
```

<a id="sym-1349929"></a>

## UE::Shader::CosInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1852 · function

```
EValueType UE::Shader::CosInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1852–1855

```
1854 Возвращает Private::UnaryOpInPlace(Private::FOpCos(), Type, Component)
```

<a id="sym-1349930"></a>

## UE::Shader::TanInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1857 · function

```
EValueType UE::Shader::TanInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1857–1860

```
1859 Возвращает Private::UnaryOpInPlace(Private::FOpTan(), Type, Component)
```

<a id="sym-1349931"></a>

## UE::Shader::AsinInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1862 · function

```
EValueType UE::Shader::AsinInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1862–1865

```
1864 Возвращает Private::UnaryOpInPlace(Private::FOpAsin(), Type, Component)
```

<a id="sym-1349932"></a>

## UE::Shader::AcosInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1867 · function

```
EValueType UE::Shader::AcosInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1867–1870

```
1869 Возвращает Private::UnaryOpInPlace(Private::FOpAcos(), Type, Component)
```

<a id="sym-1349933"></a>

## UE::Shader::AtanInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1872 · function

```
EValueType UE::Shader::AtanInPlace(EValueType Type,TArrayView<FValueComponent> Component)
```

AST · строки 1872–1875

```
1874 Возвращает Private::UnaryOpInPlace(Private::FOpAtan(), Type, Component)
```

<a id="sym-1349934"></a>

## UE::Shader::AddInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1877 · function

```
EValueType UE::Shader::AddInPlace(EValueType LhsType,EValueType RhsType,TArrayView<FValueComponent> Component,int32 & OutComponentsConsumed)
```

AST · строки 1877–1880

```
1879 Возвращает Private::BinaryOpInPlace(Private::FOpAdd(), LhsType, RhsType, Component, OutComponentsConsumed)
```

<a id="sym-1349935"></a>

## UE::Shader::SubInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1882 · function

```
EValueType UE::Shader::SubInPlace(EValueType LhsType,EValueType RhsType,TArrayView<FValueComponent> Component,int32 & OutComponentsConsumed)
```

AST · строки 1882–1885

```
1884 Возвращает Private::BinaryOpInPlace(Private::FOpSub(), LhsType, RhsType, Component, OutComponentsConsumed)
```

<a id="sym-1349936"></a>

## UE::Shader::MulInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1887 · function

```
EValueType UE::Shader::MulInPlace(EValueType LhsType,EValueType RhsType,TArrayView<FValueComponent> Component,int32 & OutComponentsConsumed)
```

AST · строки 1887–1890

```
1889 Возвращает Private::BinaryOpInPlace(Private::FOpMul(), LhsType, RhsType, Component, OutComponentsConsumed)
```

<a id="sym-1349937"></a>

## UE::Shader::DivInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1892 · function

```
EValueType UE::Shader::DivInPlace(EValueType LhsType,EValueType RhsType,TArrayView<FValueComponent> Component,int32 & OutComponentsConsumed)
```

AST · строки 1892–1895

```
1894 Возвращает Private::BinaryOpInPlace(Private::FOpDiv(), LhsType, RhsType, Component, OutComponentsConsumed)
```

<a id="sym-1349938"></a>

## UE::Shader::MinInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1897 · function

```
EValueType UE::Shader::MinInPlace(EValueType LhsType,EValueType RhsType,TArrayView<FValueComponent> Component,int32 & OutComponentsConsumed)
```

AST · строки 1897–1900

```
1899 Возвращает Private::BinaryOpInPlace(Private::FOpMin(), LhsType, RhsType, Component, OutComponentsConsumed)
```

<a id="sym-1349939"></a>

## UE::Shader::MaxInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1902 · function

```
EValueType UE::Shader::MaxInPlace(EValueType LhsType,EValueType RhsType,TArrayView<FValueComponent> Component,int32 & OutComponentsConsumed)
```

AST · строки 1902–1905

```
1904 Возвращает Private::BinaryOpInPlace(Private::FOpMax(), LhsType, RhsType, Component, OutComponentsConsumed)
```

<a id="sym-1349940"></a>

## UE::Shader::FmodInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1907 · function

```
EValueType UE::Shader::FmodInPlace(EValueType LhsType,EValueType RhsType,TArrayView<FValueComponent> Component,int32 & OutComponentsConsumed)
```

AST · строки 1907–1910

```
1909 Возвращает Private::BinaryOpInPlace(Private::FOpFmod(), LhsType, RhsType, Component, OutComponentsConsumed)
```

<a id="sym-1349941"></a>

## UE::Shader::ModuloInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1912 · function

```
EValueType UE::Shader::ModuloInPlace(EValueType LhsType,EValueType RhsType,TArrayView<FValueComponent> Component,int32 & OutComponentsConsumed)
```

AST · строки 1912–1915

```
1914 Возвращает Private::BinaryOpInPlace(Private::FOpModulo(), LhsType, RhsType, Component, OutComponentsConsumed)
```

<a id="sym-1349942"></a>

## UE::Shader::Atan2InPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1917 · function

```
EValueType UE::Shader::Atan2InPlace(EValueType LhsType,EValueType RhsType,TArrayView<FValueComponent> Component,int32 & OutComponentsConsumed)
```

AST · строки 1917–1920

```
1919 Возвращает Private::BinaryOpInPlace(Private::FOpAtan2(), LhsType, RhsType, Component, OutComponentsConsumed)
```

<a id="sym-1349943"></a>

## UE::Shader::AppendInPlace

Source/Runtime/Engine/Private/Shader/ShaderValue.cpp, строка 1922 · function

```
EValueType UE::Shader::AppendInPlace(EValueType LhsType,EValueType RhsType,TArrayView<FValueComponent> Component,int32 & OutComponentsConsumed)
```

AST · строки 1922–1993

```
1924 Объявляет — const FValueTypeDescription& LhsDesc = GetValueTypeDescription(LhsType);
1925 Объявляет — const FValueTypeDescription& RhsDesc = GetValueTypeDescription(RhsType);
1926 Объявляет — const int32 NumComponents = FMath::Min<int32>(LhsDesc.NumComponents + RhsDesc.NumComponents, 4);
1928 Записывает в OutComponentsConsumed значение LhsDesc.NumComponents + RhsDesc.NumComponents - NumComponents
1930 Если (LhsDesc.ComponentType == RhsDesc.ComponentType)
1932   Возвращает MakeValueType(LhsDesc.ComponentType, NumComponents)
1934 Иначе
1934   Если (LhsDesc.ComponentType == EValueComponentType::Double || RhsDesc.ComponentType == EValueComponentType::Double)
1937     Объявляет — const Private::FCastDouble Cast;
1938     Если (LhsDesc.ComponentType != EValueComponentType::Double)
1941       Объявляет — int32 LhsClampedComponents = FMath::Min(LhsDesc.NumComponents, 4);
1942       Цикл — for (int32 i = 0; i < LhsClampedComponents; ++i)
1944         Записывает в Component[i].Double значение Cast(LhsDesc.ComponentType, Component[i])
1947     Иначе
1949       Цикл — for (int32 i = LhsDesc.NumComponents; i < NumComponents; ++i)
1951         Записывает в Component[i].Double значение Cast(RhsDesc.ComponentType, Component[i])
1954     Возвращает MakeValueType(EValueComponentType::Double, NumComponents)
1956   Иначе
1956     Если (LhsDesc.ComponentType == EValueComponentType::Float || RhsDesc.ComponentType == EValueComponentType::Float)
1959       Объявляет — const Private::FCastFloat Cast;
1960       Если (LhsDesc.ComponentType != EValueComponentType::Float)
1963         Объявляет — int32 LhsClampedComponents = FMath::Min(LhsDesc.NumComponents, 4);
1964         Цикл — for (int32 i = 0; i < LhsClampedComponents; ++i)
1966           Записывает в Component[i].Float значение Cast(LhsDesc.ComponentType, Component[i])
1969       Иначе
1971         Цикл — for (int32 i = LhsDesc.NumComponents; i < NumComponents; ++i)
1973           Записывает в Component[i].Float значение Cast(RhsDesc.ComponentType, Component[i])
1976       Возвращает MakeValueType(EValueComponentType::Float, NumComponents)
1978     Иначе
1981       Объявляет — const Private::FCastInt Cast;
1982       Объявляет — int32 LhsClampedComponents = FMath::Min(LhsDesc.NumComponents, 4);
1983       Цикл — for (int32 i = 0; i < LhsClampedComponents; ++i)
1985         Записывает в Component[i].Int значение Cast(LhsDesc.ComponentType, Component[i])
1987       Цикл — for (int32 i = LhsDesc.NumComponents; i < NumComponents; ++i)
1989         Записывает в Component[i].Int значение Cast(RhsDesc.ComponentType, Component[i])
1991       Возвращает MakeValueType(EValueComponentType::Int, NumComponents)
```

<a id="sym-1349944"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 86 · prototype

```
DEFINE_LOG_CATEGORY(LogShaderCompilers)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1349945"></a>

## LLM_DEFINE_TAG

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 88 · prototype

```
LLM_DEFINE_TAG(ShaderCompiler)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1349946"></a>

## UseMaterialVSUniformBuffer

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 200 · function

```
bool UseMaterialVSUniformBuffer()
```

AST · строки 200–203

```
202 Возвращает GUseMaterialVSUniformBuffer
```

<a id="sym-1349947"></a>

## AreShaderErrorsFatal

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 205 · function

```
bool AreShaderErrorsFatal()
```

Возвращает результат CVarAreShaderErrorsFatal.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает CVarAreShaderErrorsFatal.GetValueOnAnyThread()
```

<a id="sym-1349948"></a>

## ShaderCompiler::GetTargetPlatformName

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 213 · function

```
FString ShaderCompiler::GetTargetPlatformName(const ITargetPlatform * TargetPlatform)
```

AST · строки 213–221

```
215 Если (TargetPlatform)
217   Возвращает TargetPlatform->PlatformName()
220 Возвращает TEXT("(current)")
```

<a id="sym-1349949"></a>

## ShaderCompiler::IsRemoteCompilingAllowed

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 223 · function

```
bool ShaderCompiler::IsRemoteCompilingAllowed()
```

AST · строки 223–233

```
226 Объявляет — static bool bDisabledFromCommandline = FParse::Param(FCommandLine::Get(), TEXT("NoRemoteShaderCompile"));
227 Если (bDisabledFromCommandline)
229   Возвращает false
232 Возвращает GShaderCompilerAllowDistributedCompilation != 0
```

<a id="sym-1349950"></a>

## GlobalShaderCookStats::__anond0b763eb0102

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 250 · function

```
GlobalShaderCookStats::__anond0b763eb0102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 250–255

```
249 Захват лямбды — []
251 Вызывает UsageStats.LogStats(AddStat, TEXT("GlobalShader.Usage"), TEXT(""))
252 Вызывает AddStat(TEXT("GlobalShader.Misc"), FCookStatsManager::CreateKeyValueArray( TEXT("ShadersCompiled"), ShadersCompiled ))
```

<a id="sym-1349951"></a>

## GetGlobalShaderMapDDCGuid

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 259 · function

```
const FGuid & GetGlobalShaderMapDDCGuid()
```

Границы Ctags · строки 259–263

```
261 Объявляет — static FGuid GlobalShaderMapDDCGuid = FDevSystemGuids::GetSystemGuid(FDevSystemGuids::Get().GLOBALSHADERMAP_DERIVEDDATA_VER);
262 Возвращает GlobalShaderMapDDCGuid
```

<a id="sym-1349952"></a>

## GetMaterialShaderMapDDCGuid

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 265 · function

```
const FGuid & GetMaterialShaderMapDDCGuid()
```

Границы Ctags · строки 265–269

```
267 Объявляет — static FGuid MaterialShaderMapDDCGuid = FDevSystemGuids::GetSystemGuid(FDevSystemGuids::Get().MATERIALSHADERMAP_DERIVEDDATA_VER);
268 Возвращает MaterialShaderMapDDCGuid
```

<a id="sym-1349953"></a>

## ShouldDumpShaderDDCKeys

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 271 · function

```
bool ShouldDumpShaderDDCKeys()
```

Возвращает результат CVarShaderCompilerDumpDDCKeys.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает CVarShaderCompilerDumpDDCKeys.GetValueOnAnyThread()
```

<a id="sym-1349954"></a>

## DumpShaderDDCKeyToFile

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 276 · function

```
void DumpShaderDDCKeyToFile(const EShaderPlatform InPlatform,bool bWithEditor,const FString & FileName,const FString & DDCKey)
```

AST · строки 276–288

```
279 Объявляет — const FString SubDirectory = bWithEditor ? TEXT("Editor") : TEXT("Game");
280 Объявляет — const FString TempPath = FPaths::ProjectSavedDir() / TEXT("ShaderDDCKeys") / SubDirectory / LexToString(InPlatform);
281 Вызывает IFileManager::Get().MakeDirectory(*TempPath, true)
283 Объявляет — const FString TempFile = TempPath / FileName;
285 Объявляет — TUniquePtr<FArchive> DumpAr(IFileManager::Get().CreateFileWriter(*TempFile));
287 Вызывает DumpAr->Serialize(const_cast<TCHAR*>(*DDCKey), DDCKey.Len() * sizeof(TCHAR))
```

<a id="sym-1349955"></a>

## DumpShaderDDCKeyToFile

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 290 · function

```
void DumpShaderDDCKeyToFile(const EShaderPlatform InPlatform,bool bEditorOnly,const TCHAR * DebugGroupName,const FString & DDCKey)
```

AST · строки 290–300

```
292 Объявляет — const FString FileName = FString::Printf(TEXT("DDCKey-%s.txt"), bEditorOnly ? TEXT("Editor") : TEXT("Game"));
294 Объявляет — const FString TempPath = GShaderCompilingManager->GetAbsoluteShaderDebugInfoDirectory() / FGenericDataDrivenShaderPlatformInfo::GetName(InPlatform).ToString() / DebugGroupName;
295 Вызывает IFileManager::Get().MakeDirectory(*TempPath, true)
297 Объявляет — const FString TempFile = TempPath / FileName;
299 Вызывает FFileHelper::SaveStringToFile(DDCKey, *TempFile)
```

<a id="sym-1349956"></a>

## CastEnumToUnderlyingTypeReference

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 308 · function

```
auto & CastEnumToUnderlyingTypeReference(EnumType & Type)
```

Границы Ctags · строки 308–313

```
310 Операция — static_assert(TIsEnum<EnumType>::Value, "");
311 Операция — using UnderType = __underlying_type(EnumType);
312 Возвращает reinterpret_cast<UnderType&>(Type)
```

<a id="sym-1349957"></a>

## CreateShadersOnLoad

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 546 · function

```
bool CreateShadersOnLoad()
```

Результат определяет оператор != для левого операнда GCreateShadersOnLoad и правого операнда 0.

AST · строки 546–549

```
548 Возвращает GCreateShadersOnLoad != 0
```

<a id="sym-1349958"></a>

## ShaderCompiler::IsDumpShaderDebugInfoAlwaysEnabled

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 568 · function

```
bool ShaderCompiler::IsDumpShaderDebugInfoAlwaysEnabled()
```

Результат определяет оператор != для левого операнда GDumpShaderDebugInfo и правого операнда FShaderCompilingManager::EDumpShaderDebugInfo::Always.

AST · строки 568–571

```
570 Возвращает GDumpShaderDebugInfo != FShaderCompilingManager::EDumpShaderDebugInfo::Always
```

<a id="sym-1349959"></a>

## ShaderCompilerCookStats::__anond0b763eb0202

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 585 · function

```
ShaderCompilerCookStats::__anond0b763eb0202(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 585–593

```
584 Захват лямбды — []
586 Вызывает AddStat(TEXT("ShaderCompiler"), FCookStatsManager::CreateKeyValueArray( TEXT("BlockingTimeSec"), BlockingTimeSec.load(std::memory_order_relaxed), TEXT("AsyncCompileTimeSec"), AsyncCompileTimeSec.load(std::memory_order_relaxed), TEXT("GlobalBeginCompileShaderTimeSec"), GlobalBeginCompileShaderTimeSec.load(std::memory_order_relaxed), TEXT("GlobalBeginCompileShaderCalls"), GlobalBeginCompileShaderCalls.load(std::memory_order_relaxed), TEXT("ProcessAsyncResultsTimeSec"), ProcessAsyncResultsTimeSec.load(std::memory_order_relaxed) ))
```

<a id="sym-1349960"></a>

## CheckSingleJob

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 598 · function

```
bool CheckSingleJob(const FShaderCompileJob & SingleJob,TArray<FString> & OutErrors)
```

AST · строки 598–631

```
600 Если (SingleJob.bSucceeded)
602   Вызывает checkf(SingleJob.Output.ShaderCode.GetShaderCodeSize() > 0, TEXT("Abnormal shader code size for a successful job: %d bytes"), SingleJob.Output.ShaderCode.GetShaderCodeSize())
605 Объявляет — bool bSucceeded = SingleJob.bSucceeded;
607 Если (SingleJob.Key.ShaderType)
610   Объявляет — const bool bValidationResult = SingleJob.Key.ShaderType->ValidateCompiledResult( (EShaderPlatform)SingleJob.Input.Target.Platform, SingleJob.Output.ParameterMap, OutErrors);
614   Записывает в bSucceeded значение bValidationResult && bSucceeded
617 Если (SingleJob.Key.VFType)
619   Объявляет — const int32 OriginalNumErrors = OutErrors.Num();
622   Вызывает SingleJob.Key.VFType->ValidateCompiledResult((EShaderPlatform)SingleJob.Input.Target.Platform, SingleJob.Output.ParameterMap, OutErrors)
624   Если (OutErrors.Num() > OriginalNumErrors)
626     Записывает в bSucceeded значение false
630 Возвращает bSucceeded
```

<a id="sym-1349961"></a>

## FShaderCompilingManager::AllTargetPlatformSupportsRemoteShaderCompiling

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 636 · function

```
bool FShaderCompilingManager::AllTargetPlatformSupportsRemoteShaderCompiling()
```

AST · строки 636–660

```
639 Если (!AllowShaderCompiling())
641   Возвращает false
644 Объявляет — ITargetPlatformManagerModule* TPM = GetTargetPlatformManager();
645 Если (!TPM)
647   Возвращает false
650 Объявляет — const TArray<ITargetPlatform*>& Platforms = TPM->GetActiveTargetPlatforms();
651 Цикл — for (int32 Index = 0; Index < Platforms.Num(); Index++)
653   Если (!Platforms[Index]->CanSupportRemoteShaderCompile())
655     Возвращает false
659 Возвращает true
```

<a id="sym-1349962"></a>

## GetShaderControllerPreferenceRank

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 663 · function

```
int32 GetShaderControllerPreferenceRank(IDistributedBuildController & Controller)
```

AST · строки 663–678

```
665 Объявляет — const FString Name = Controller.GetName();
666 Если (Name.StartsWith(TEXT("UBA")))
668   Возвращает 2
670 Иначе
670   Если (Name.StartsWith(TEXT("XGE")))
672     Возвращает 1
674   Иначе
676     Возвращает 0
```

<a id="sym-1349963"></a>

## FShaderCompilingManager::FindRemoteCompilerController

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 680 · function

```
IDistributedBuildController * FShaderCompilingManager::FindRemoteCompilerController() const
```

AST · строки 680–714

```
683 Если (!AllowShaderCompiling())
685   Возвращает nullptr
688 Объявляет — TArray<IDistributedBuildController*> AvailableControllers = IModularFeatures::Get().GetModularFeatureImplementations<IDistributedBuildController>(IDistributedBuildController::GetModularFeatureType());
691 Объявляет — int32 SupportedControllerPreferenceRank = 0;
692 Объявляет — IDistributedBuildController* SupportedController = nullptr;
694 Перебор — for (IDistributedBuildController* Controller : AvailableControllers)
696   Если (Controller != nullptr && Controller->IsSupported())
698     Объявляет — const int32 PreferenceRank = GetShaderControllerPreferenceRank(*Controller);
699     Если (SupportedController == nullptr || SupportedControllerPreferenceRank < PreferenceRank)
701       Записывает в SupportedController значение Controller
702       Записывает в SupportedControllerPreferenceRank значение PreferenceRank
707 Если (SupportedController != nullptr)
709   Вызывает SupportedController->InitializeController()
710   Возвращает SupportedController
713 Возвращает nullptr
```

<a id="sym-1349964"></a>

## FShaderCompilingManager::ReportMemoryUsage

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 716 · function

```
void FShaderCompilingManager::ReportMemoryUsage()
```

AST · строки 716–724

```
719 Объявляет — constexpr bool bAllowToWaitForLock = false;
720 Перебор — for (const TUniquePtr<FShaderCompileThreadRunnableBase>& ThreadPtr : Threads)
722   Вызывает ThreadPtr->PrintWorkerMemoryUsage(bAllowToWaitForLock)
```

<a id="sym-1349965"></a>

## FindShaderCompileWorkerExecutableInLaunchDir

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 727 · function

```
bool FindShaderCompileWorkerExecutableInLaunchDir(const FString & ExecutableName,FString & OutFilename)
```

AST · строки 727–742

```
729 Объявляет — FString LocalShaderCompileWorkerName = FPaths::Combine(FPaths::LaunchDir(), ExecutableName);
730 Если (!IFileManager::Get().FileExists(*LocalShaderCompileWorkerName))
732   Записывает в LocalShaderCompileWorkerName значение FPaths::Combine(FPaths::LaunchDir(), TEXT("../../../Engine/Binaries"), FPlatformProcess::GetBinariesSubdirectory(), ExecutableName)
734   Если (!IFileManager::Get().FileExists(*LocalShaderCompileWorkerName))
736     Возвращает false
740 Записывает в OutFilename значение LocalShaderCompileWorkerName
741 Возвращает true
```

<a id="sym-1349966"></a>

## FShaderCompilingManager::FShaderCompilingManager

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 744 · function

```
FShaderCompilingManager::FShaderCompilingManager()
```

AST · строки 744–1010

```
744 Инициализирует — : bCompilingDuringGame(false), NumExternalJobs(0), AllJobs(CompileQueueSection), NumSingleThreadedRunsBeforeRetry(GSingleThreadedRunsIdle), SuppressedShaderPlatforms(0), BuildDistributionController(nullptr), bNoShaderCompilation(false), bAllowForIncompleteShaderMaps(false), Notification(MakeUnique<FAsyncCompilationNotification>(GetAssetNameFormat()))
755 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderCompilingManager::FShaderCompilingManager)
758 Если (!AllowShaderCompiling())
761   Записывает в bNoShaderCompilation значение true
762   Завершает вызов без значения
765 Записывает в bIsEngineLoopInitialized значение false
766 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddLambda([&]() { bIsEngineLoopInitialized = true; } )
772 Записывает в WorkersBusyTime значение 0
774 Ветка препроцессора — #if PLATFORM_WINDOWS
775   Ветка препроцессора — #if PLATFORM_WINDOWS_ARM64EC
776     Объявляет — FString ExecutableName("ShaderCompileWorkerarm64ec.exe");
777     Ветка препроцессора — #elif PLATFORM_CPU_ARM_FAMILY
778       Объявляет — FString ExecutableName("ShaderCompileWorkerarm64.exe");
779       Ветка препроцессора — #else
780         Объявляет — FString ExecutableName("ShaderCompileWorker.exe");
782   Ветка препроцессора — #else
783     Объявляет — FString ExecutableName("ShaderCompileWorker");
787 Записывает в ShaderCompileWorkerName значение FPaths::Combine(FPaths::ProjectDir(), TEXT("Binaries"), FPlatformProcess::GetBinariesSubdirectory(), ExecutableName)
788 Если (!IFileManager::Get().FileExists(*ShaderCompileWorkerName))
791   Записывает в ShaderCompileWorkerName значение FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries"), FPlatformProcess::GetBinariesSubdirectory(), ExecutableName)
795 Объявляет — bool bUseShaderCompilerFromLaunchDir = false;
796 Если (GConfig->GetBool(TEXT("DevOptions.Shaders"), TEXT("bUseShaderCompilerFromLaunchDir"), bUseShaderCompilerFromLaunchDir, GEngineIni) && bUseShaderCompilerFromLaunchDir)
798   Объявляет — FString LocalShaderCompileWorkerName;
799   Если (FindShaderCompileWorkerExecutableInLaunchDir(ExecutableName, LocalShaderCompileWorkerName))
801     Записывает в ShaderCompileWorkerName значение LocalShaderCompileWorkerName
803   Иначе
805     Вызывает UE_LOGF(LogShaderCompilers, Warning, "Using bUseShaderCompilerFromLaunchDir but could not find shader compile worker in LaunchDir - '%ls'.", *FPaths::LaunchDir())
810 Записывает в ShaderCompileWorkerName значение FPaths::ConvertRelativePathToFull(ShaderCompileWorkerName)
813 Вызывает verify(GConfig->GetBool( TEXT("DevOptions.Shaders"), TEXT("bAllowCompilingThroughWorkers"), bAllowCompilingThroughWorkers, GEngineIni ))
814 Вызывает verify(GConfig->GetBool( TEXT("DevOptions.Shaders"), TEXT("bAllowAsynchronousShaderCompiling"), bAllowAsynchronousShaderCompiling, GEngineIni ))
817 Вызывает FModuleManager::LoadModuleChecked<IModuleInterface>(TEXT("ShaderPreprocessor"))
820 Объявляет — static const IConsoleVariable* CVarAllowCompilingThroughWorkers = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Shaders.AllowCompilingThroughWorkers"), false);
821 Если (!FPlatformProcess::SupportsMultithreading() || FParse::Param(FCommandLine::Get(), TEXT("noshaderworker")) || (CVarAllowCompilingThroughWorkers && CVarAllowCompilingThroughWorkers->GetInt() == 0))
823   Записывает в bAllowCompilingThroughWorkers значение false
826 Если (!FPlatformProcess::SupportsMultithreading())
828   Записывает в bAllowAsynchronousShaderCompiling значение false
831 Вызывает verify(GConfig->GetInt( TEXT("DevOptions.Shaders"), TEXT("MaxShaderJobBatchSize"), MaxShaderJobBatchSize, GEngineIni ))
832 Вызывает verify(GConfig->GetBool( TEXT("DevOptions.Shaders"), TEXT("bPromptToRetryFailedShaderCompiles"), bPromptToRetryFailedShaderCompiles, GEngineIni ))
833 Вызывает verify(GConfig->GetBool(TEXT("DevOptions.Shaders"), TEXT("bDebugBreakOnPromptToRetryShaderCompile"), bDebugBreakOnPromptToRetryShaderCompile, GEngineIni))
834 Вызывает verify(GConfig->GetBool( TEXT("DevOptions.Shaders"), TEXT("bLogJobCompletionTimes"), bLogJobCompletionTimes, GEngineIni ))
835 Вызывает GConfig->GetFloat(TEXT("DevOptions.Shaders"), TEXT("WorkerTimeToLive"), GRegularWorkerTimeToLive, GEngineIni)
836 Вызывает GConfig->GetFloat(TEXT("DevOptions.Shaders"), TEXT("BuildWorkerTimeToLive"), GBuildWorkerTimeToLive, GEngineIni)
838 Вызывает verify(GConfig->GetFloat( TEXT("DevOptions.Shaders"), TEXT("ProcessGameThreadTargetTime"), ProcessGameThreadTargetTime, GEngineIni ))
840 Ветка препроцессора — #if UE_BUILD_DEBUG
842   Обновляет ProcessGameThreadTargetTime операцией *= с 3
846 Записывает в ProcessId значение FPlatformProcess::GetCurrentProcessId()
854 Объявляет — FGuid Guid;
855 Записывает в Guid значение FGuid::NewGuid()
856 Объявляет — FString LegacyShaderWorkingDirectory = FPaths::ProjectIntermediateDir() / TEXT("Shaders/WorkingDirectory/") / FString::FromInt(ProcessId) + TEXT("/");
857 Записывает в ShaderBaseWorkingDirectory значение FPaths::ShaderWorkingDir() / *Guid.ToString(EGuidFormats::Digits) + TEXT("/")
858 Вызывает UE_LOGF(LogShaderCompilers, Log, "Guid format shader working directory is %d characters bigger than the processId version (%ls).", ShaderBaseWorkingDirectory.Len() - LegacyShaderWorkingDirectory.Len(), *LegacyShaderWorkingDirectory )
861 Если (!IFileManager::Get().DeleteDirectory(*ShaderBaseWorkingDirectory, false, true))
863   Вызывает UE_LOGF(LogShaderCompilers, Fatal, "Could not delete the shader compiler working directory '%ls'.", *ShaderBaseWorkingDirectory)
865 Иначе
867   Вызывает UE_LOGF(LogShaderCompilers, Log, "Cleaned the shader compiler working directory '%ls'.", *ShaderBaseWorkingDirectory)
869 Объявляет — FString AbsoluteBaseDirectory = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*ShaderBaseWorkingDirectory);
870 Вызывает FPaths::NormalizeDirectoryName(AbsoluteBaseDirectory)
871 Записывает в AbsoluteShaderBaseWorkingDirectory значение AbsoluteBaseDirectory + TEXT("/")
874 Вызывает GetShaderDebugInfoPath()
876 Вызывает CalculateNumberOfCompilingThreads(FPlatformMisc::NumberOfCores(), FPlatformMisc::NumberOfCoresIncludingHyperthreads())
880 Объявляет — constexpr bool bDelayCompileThreadsExecution = true;
881 Объявляет — FShaderCompileThreadRunnableBase* RemoteCompileThread = LaunchRemoteShaderCompilingThread(bDelayCompileThreadsExecution);
883 Вызывает GConfig->SetBool(TEXT("/Script/UnrealEd.UnrealEdOptions"), TEXT("UsingXGE"), RemoteCompileThread != nullptr, GEditorIni)
885 Если (!bUseOnlyDistributedCompilationThread)
887   Вызывает LaunchLocalShaderCompilingThread(bDelayCompileThreadsExecution)
890 Перебор — for (const auto& Thread : Threads)
892   Вызывает Thread->StartThread()
896 Записывает в OutOfMemoryDelegateHandle значение FCoreDelegates::GetOutOfMemoryDelegate().AddRaw(this, &FShaderCompilingManager::ReportMemoryUsage)
898 Вызывает FAssetCompilingManager::Get().RegisterManager(this)
901 Если (GDebugDumpWorkerCrashLog)
903   Объявляет — FString CustomCrashLogsDir;
904   Если (FParse::Value(FCommandLine::Get(), TEXT("ShaderCompileWorkerCrashLogsDir="), CustomCrashLogsDir))
906     Записывает в WorkerCrashLogBaseDirectory значение MoveTemp(CustomCrashLogsDir)
908   Иначе
908     Если (GIsBuildMachine)
910       Записывает в WorkerCrashLogBaseDirectory значение GetBuildMachineArtifactBasePath()
914   Если (!WorkerCrashLogBaseDirectory.IsEmpty() && !IFileManager::Get().DirectoryExists(*WorkerCrashLogBaseDirectory))
916     Если (!IFileManager::Get().MakeDirectory(*WorkerCrashLogBaseDirectory, true))
918       Объявляет — const uint32 ErrorCode = FPlatformMisc::GetLastError();
919       Вызывает UE_LOGF(LogShaderCompilers, Warning, "Failed to create directory for ShaderCompileWorker crash logs '%ls' (Error Code: %u)", *WorkerCrashLogBaseDirectory, ErrorCode)
924 Ветка препроцессора — #if WITH_EDITOR
925   Объявляет — static const bool bAllowShaderRecompileOnSave = CVarRecompileShadersOnSave.GetValueOnAnyThread();
926   Если (bAllowShaderRecompileOnSave)
928     Если (IDirectoryWatcher* DirectoryWatcher = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher")).Get())
932       Вызывает UE_LOGF(LogShaderCompilers, Display, "Register directory watchers for shader files.")
934       Объявляет — const TMap<FString, FString>& ShaderSourceDirectoryMappings = AllShaderSourceDirectoryMappings();
936       Вызывает DirectoryWatcherHandles.Reserve(ShaderSourceDirectoryMappings.Num())
938       Перебор — for (const auto& It : ShaderSourceDirectoryMappings)
940         Объявляет — FString DirectoryToWatch = It.Value;
941         Если (FPaths::IsRelative(DirectoryToWatch))
943           Записывает в DirectoryToWatch значение FPaths::ConvertRelativePathToFull(DirectoryToWatch)
946         Объявляет — FDelegateHandle& DirectoryWatcherHandle = DirectoryWatcherHandles.Add(DirectoryToWatch, FDelegateHandle());
948         Вызывает DirectoryWatcher->RegisterDirectoryChangedCallback_Handle( DirectoryToWatch, IDirectoryWatcher::FDirectoryChanged::CreateLambda([](const TArray<FFileChangeData>& InFileChangeDatas) { TRACE_CPUPROFILER_EVENT_SCOPE(HandleDirectoryChanged); if (!bAllowShaderRecompileOnSave) { return; } TArray<FString> ChangedShaderFiles; for (const FFileChangeData& It : InFileChangeDatas) { if (It.Filename.EndsWith(TEXT(".usf")) || It.Filename.EndsWith(TEXT(".ush")) || It.Filename.EndsWith(TEXT(".h"))) { UE_LOGF(LogShaderCompilers, Display, "Detected change on %ls", *It.Filename); ChangedShaderFiles.AddUnique(It.Filename); } } if (ChangedShaderFiles.Num()) { // Mappings from: // Key: /Engine to // Value: ../../../Engine/Shaders const TMap<FString, FString>& ShaderSourceDirectoryMappings = AllShaderSourceDirectoryMappings(); FString RemappedShaderFileName; for (const auto& It : ShaderSourceDirectoryMappings) { // ChangedShaderFiles will be of format: ../../../Engine/Shaders/Private/PostProcessGBufferHints.usf if (ChangedShaderFiles[0].StartsWith(It.Value)) { // Change from relative path to Engine absolute path. // i.e. change `../../../Engine/Shaders/Private/PostProcessGBufferHints.usf` to `/Engine/Shaders/Private/PostProcessGBufferHints.usf` RemappedShaderFileName = ChangedShaderFiles[0].Replace(*It.Value, *It.Key); } } // Issue a `recompileshaders /Engine/Shaders/Private/PostProcessGBufferHints.usf` command, which will just compile that shader source file. RecompileShaders(*RemappedShaderFileName, *GLog); UE_LOGF(LogShaderCompilers, Display, "Ready for new shader file changes"); } }), DirectoryWatcherHandle)
997         Если (DirectoryWatcherHandle.IsValid())
999           Вызывает UE_LOGF(LogShaderCompilers, Display, "Watching %ls -> %ls", *It.Key, *DirectoryToWatch)
1001         Иначе
1003           Вызывает UE_LOGF(LogShaderCompilers, Error, "Failed to set up directory watcher %ls -> %ls", *It.Key, *DirectoryToWatch)
```

<a id="sym-1349967"></a>

## FShaderCompilingManager::FShaderCompilingManager::__anond0b763eb0302

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 767 · function

```
FShaderCompilingManager::FShaderCompilingManager::__anond0b763eb0302()
```

Лямбда AST · строки 767–769

```
766 Захват лямбды — [&]
768 Записывает в bIsEngineLoopInitialized значение true
```

<a id="sym-1349968"></a>

## FShaderCompilingManager::FShaderCompilingManager::__anond0b763eb0402

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 950 · function

```
FShaderCompilingManager::FShaderCompilingManager::__anond0b763eb0402(const TArray<FFileChangeData>& InFileChangeDatas)
```

Лямбда AST · строки 950–994

```
950 Захват лямбды — []
952 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HandleDirectoryChanged)
954 Если (!bAllowShaderRecompileOnSave)
956   Завершает вызов без значения
959 Объявляет — TArray<FString> ChangedShaderFiles;
960 Перебор — for (const FFileChangeData& It : InFileChangeDatas)
962   Если (It.Filename.EndsWith(TEXT(".usf")) || It.Filename.EndsWith(TEXT(".ush")) || It.Filename.EndsWith(TEXT(".h")))
964     Вызывает UE_LOGF(LogShaderCompilers, Display, "Detected change on %ls", *It.Filename)
966     Вызывает ChangedShaderFiles.AddUnique(It.Filename)
970 Если (ChangedShaderFiles.Num())
975   Объявляет — const TMap<FString, FString>& ShaderSourceDirectoryMappings = AllShaderSourceDirectoryMappings();
977   Объявляет — FString RemappedShaderFileName;
978   Перебор — for (const auto& It : ShaderSourceDirectoryMappings)
981     Если (ChangedShaderFiles[0].StartsWith(It.Value))
985       Записывает в RemappedShaderFileName значение ChangedShaderFiles[0].Replace(*It.Value, *It.Key)
990   Вызывает RecompileShaders(*RemappedShaderFileName, *GLog)
992   Вызывает UE_LOGF(LogShaderCompilers, Display, "Ready for new shader file changes")
```

<a id="sym-1349969"></a>

## FShaderCompilingManager::LaunchShaderCompilingThread

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1012 · function

```
FShaderCompileThreadRunnableBase * FShaderCompilingManager::LaunchShaderCompilingThread(TUniquePtr<FShaderCompileThreadRunnableBase> && NewShaderCompilingThread,bool bDelayThreadExecution)
```

AST · строки 1012–1024

```
1015 Объявляет — FShaderCompileThreadRunnableBase* ThreadRef = NewShaderCompilingThread.Get();
1016 Вызывает Threads.Add(MoveTemp(NewShaderCompilingThread))
1018 Если (!bDelayThreadExecution)
1020   Вызывает ThreadRef->StartThread()
1023 Возвращает ThreadRef
```

<a id="sym-1349970"></a>

## FShaderCompilingManager::LaunchRemoteShaderCompilingThread

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1026 · function

```
FShaderCompileThreadRunnableBase * FShaderCompilingManager::LaunchRemoteShaderCompilingThread(bool bDelayThreadExecution)
```

AST · строки 1026–1069

```
1029 Если (FShaderCompileThreadRunnableBase* DistributedCompileThread = FindShaderCompilingThread(EShaderCompilerWorkerType::Distributed))
1031   Возвращает DistributedCompileThread
1035 Объявляет — const bool bCanUseRemoteCompiling = bAllowCompilingThroughWorkers && ShaderCompiler::IsRemoteCompilingAllowed() && AllTargetPlatformSupportsRemoteShaderCompiling();
1036 Записывает в BuildDistributionController значение bCanUseRemoteCompiling ? FindRemoteCompilerController() : nullptr
1038 Если (BuildDistributionController)
1041   Вызывает BuildDistributionController->SetMaxLocalWorkers(GetNumLocalWorkers())
1044   Вызывает UE_LOGF(LogShaderCompilers, Display, "Using %ls for shader compilation", *BuildDistributionController->GetName())
1045   Объявляет — TUniquePtr<FShaderCompileThreadRunnableBase> RemoteCompileThread = MakeUnique<FShaderCompileDistributedThreadRunnable_Interface>(this, *BuildDistributionController);
1047   Объявляет — const bool bExclusiveRemoteShaderCompiling = FParse::Param(FCommandLine::Get(), TEXT("ExclusiveRemoteShaderCompiling"));
1048   Объявляет — const bool bDistributedControllerSupportsLocalWorkers = BuildDistributionController->SupportsLocalWorkers();
1050   Записывает в bUseOnlyDistributedCompilationThread значение bDistributedControllerSupportsLocalWorkers || bExclusiveRemoteShaderCompiling
1051   Возвращает LaunchShaderCompilingThread(MoveTemp(RemoteCompileThread), bDelayThreadExecution)
1055 Если (bCanUseRemoteCompiling)
1057   Вызывает UE_LOGF(LogShaderCompilers, Display, "No distributed shader compiler controller found")
1059 Иначе
1059   Если (!AllTargetPlatformSupportsRemoteShaderCompiling())
1061     Вызывает UE_LOGF(LogShaderCompilers, Display, "Distributed shader compilation is not supported for all target platforms")
1063   Иначе
1065     Вызывает UE_LOGF(LogShaderCompilers, Display, "Distributed shader compilation is disabled")
1068 Возвращает nullptr
```

<a id="sym-1349971"></a>

## FShaderCompilingManager::LaunchLocalShaderCompilingThread

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1071 · function

```
FShaderCompileThreadRunnableBase * FShaderCompilingManager::LaunchLocalShaderCompilingThread(bool bDelayThreadExecution)
```

AST · строки 1071–1100

```
1074 Если (FShaderCompileThreadRunnableBase* LocalCompileThread = FindShaderCompilingThread(EShaderCompilerWorkerType::LocalThread))
1076   Возвращает LocalCompileThread
1080 Вызывает UE_LOGF(LogShaderCompilers, Display, "Using %d local workers for shader compilation", NumShaderCompilingThreads)
1081 Объявляет — TUniquePtr<FShaderCompileThreadRunnableBase> LocalThread = MakeUnique<FShaderCompileThreadRunnable>(this);
1083 Если (GIsBuildMachine)
1085   Объявляет — int32 MinSCWsToSpawnBeforeWarning = 8;
1086   Вызывает GConfig->GetInt(TEXT("DevOptions.Shaders"), TEXT("MinSCWsToSpawnBeforeWarning"), MinSCWsToSpawnBeforeWarning, GEngineIni)
1087   Если (NumShaderCompilingThreads < static_cast<uint32>(MinSCWsToSpawnBeforeWarning))
1089     Вызывает UE_LOGF(LogShaderCompilers, Warning, "Only %d SCWs will be spawned, which will result in longer shader compile times.", NumShaderCompilingThreads)
1093 Если (FShaderCompileThreadRunnableBase* Thread = LaunchShaderCompilingThread(MoveTemp(LocalThread), bDelayThreadExecution))
1095   Записывает в bUseOnlyDistributedCompilationThread значение false
1096   Возвращает Thread
1099 Возвращает nullptr
```

<a id="sym-1349972"></a>

## FShaderCompilingManager::FindShaderCompilingThread

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1102 · function

```
FShaderCompileThreadRunnableBase * FShaderCompilingManager::FindShaderCompilingThread(EShaderCompilerWorkerType InWorkerType)
```

AST · строки 1102–1112

```
1104 Перебор — for (const auto& Thread : Threads)
1106   Если (Thread->GetWorkerType() == InWorkerType)
1108     Возвращает Thread.Get()
1111 Возвращает nullptr
```

<a id="sym-1349973"></a>

## FShaderCompilingManager::OnShaderCompilingThreadStarted

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1114 · function

```
void FShaderCompilingManager::OnShaderCompilingThreadStarted(FShaderCompileThreadRunnableBase *)
```

Передаёт управление AssignShaderCompilingThreadJobPriorities без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1114–1118

```
1117 Вызывает AssignShaderCompilingThreadJobPriorities()
```

<a id="sym-1349974"></a>

## FShaderCompilingManager::OnShaderCompilingThreadStopped

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1120 · function

```
void FShaderCompilingManager::OnShaderCompilingThreadStopped(FShaderCompileThreadRunnableBase * Thread)
```

AST · строки 1120–1152

```
1123 Если (bIsManagerShuttingDown)
1125   Завершает вызов без значения
1129 Цикл — for (auto Iter = Threads.CreateIterator(); Iter; ++Iter)
1131   Если (Iter->Get() == Thread)
1135     Вызывает checkf((*Iter)->bForceFinish, TEXT("%s is signaled to have stopped but is not put into the right state"), (*Iter)->GetThreadName())
1137     Объявляет — const FString TaskName = FString::Printf(TEXT("ShutdownTask-%s"), Thread->GetThreadName());
1138     Вызывает UE::Tasks::Launch( *TaskName, [Thread = MoveTemp(*Iter)](){ Thread->WaitForCompletion(); } )
1145     Вызывает Iter.RemoveCurrent()
1146     Выходит из ближайшего цикла или switch — break;
1151 Вызывает AssignShaderCompilingThreadJobPriorities()
```

<a id="sym-1349975"></a>

## FShaderCompilingManager::OnShaderCompilingThreadStopped::__anond0b763eb0502

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1140 · function

```
FShaderCompilingManager::OnShaderCompilingThreadStopped::__anond0b763eb0502()
```

Лямбда AST · строки 1140–1142

```
1140 Захват лямбды — [Thread = MoveTemp(*Iter)]
1141 Вызывает Thread->WaitForCompletion()
```

<a id="sym-1349976"></a>

## FShaderCompilingManager::AssignShaderCompilingThreadJobPriorities

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1154 · function

```
void FShaderCompilingManager::AssignShaderCompilingThreadJobPriorities()
```

AST · строки 1154–1183

```
1157 Если (Threads.Num() >= 2)
1161   Перебор — for (const auto& Thread : Threads)
1163     Объявляет — FShaderCompileThreadRunnableBase* CompileThread = Thread.Get();
1164     Выбор ветви — switch (Thread->GetWorkerType())
1166       Ветка EShaderCompilerWorkerType::None
1167         Вызывает checkNoEntry()
1168         Выходит из ближайшего цикла или switch — break;
1169       Ветка EShaderCompilerWorkerType::LocalThread
1170         Вызывает CompileThread->SetPriorityRange(EShaderCompileJobPriority::Normal, EShaderCompileJobPriority::ForceLocal)
1171         Выходит из ближайшего цикла или switch — break;
1172       Ветка EShaderCompilerWorkerType::Distributed
1173         Вызывает CompileThread->SetPriorityRange(EShaderCompileJobPriority::Low, EShaderCompileJobPriority::ExtraHigh)
1174         Выходит из ближайшего цикла или switch — break;
1178 Иначе
1178   Если (Threads.Num() == 1)
1181     Вызывает Threads[0]->SetPriorityRange(EShaderCompileJobPriority::Low, EShaderCompileJobPriority::ForceLocal)
```

<a id="sym-1349977"></a>

## FShaderCompilingManager::~FShaderCompilingManager

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1185 · function

```
FShaderCompilingManager::~FShaderCompilingManager()
```

AST · строки 1185–1218

```
1187 Записывает в bIsManagerShuttingDown значение true
1190 Если (!AllowShaderCompiling())
1192   Завершает вызов без значения
1195 Перебор — for (const auto& Thread : Threads)
1197   Вызывает Thread->Stop()
1198   Вызывает Thread->WaitForCompletion()
1201 Вызывает FCoreDelegates::GetOutOfMemoryDelegate().Remove(OutOfMemoryDelegateHandle)
1203 Ветка препроцессора — #if WITH_EDITOR
1204   Объявляет — const bool bAllowShaderRecompileOnSave = CVarRecompileShadersOnSave.GetValueOnAnyThread();
1205   Если (bAllowShaderRecompileOnSave)
1207     Если (IDirectoryWatcher* DirectoryWatcher = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher")).Get())
1209       Перебор — for (const auto& It : DirectoryWatcherHandles)
1211         Вызывает DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(It.Key, It.Value)
1217 Вызывает FAssetCompilingManager::Get().UnregisterManager(this)
```

<a id="sym-1349978"></a>

## FShaderCompilingManager::CalculateNumberOfCompilingThreads

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1220 · function

```
void FShaderCompilingManager::CalculateNumberOfCompilingThreads(int32 NumberOfCores,int32 NumberOfCoresIncludingHyperthreads)
```

AST с фрагментами · строки 1220–1327

```
1222 Объявляет — const int32 NumVirtualCores = NumberOfCoresIncludingHyperthreads;
1224 Объявляет — int32 NumUnusedShaderCompilingThreads;
1225 Вызывает verify(GConfig->GetInt(TEXT("DevOptions.Shaders"), TEXT("NumUnusedShaderCompilingThreads"), NumUnusedShaderCompilingThreads, GEngineIni))
1227 Объявляет — int32 NumUnusedShaderCompilingThreadsDuringGame;
1228 Вызывает verify(GConfig->GetInt(TEXT("DevOptions.Shaders"), TEXT("NumUnusedShaderCompilingThreadsDuringGame"), NumUnusedShaderCompilingThreadsDuringGame, GEngineIni))
1230 Объявляет — int32 ShaderCompilerCoreCountThreshold;
1231 Вызывает verify(GConfig->GetInt(TEXT("DevOptions.Shaders"), TEXT("ShaderCompilerCoreCountThreshold"), ShaderCompilerCoreCountThreshold, GEngineIni))
1233 Объявляет — bool bForceUseSCWMemoryPressureLimits = false;
1234 Вызывает GConfig->GetBool(TEXT("DevOptions.Shaders"), TEXT("bForceUseSCWMemoryPressureLimits"), bForceUseSCWMemoryPressureLimits, GEngineIni)
1238 Если (!IsRunningCommandlet() && !GIsBuildMachine && NumVirtualCores > ShaderCompilerCoreCountThreshold)
1241   Объявляет — float PercentageUnusedShaderCompilingThreads;
1242   Вызывает verify(GConfig->GetFloat(TEXT("DevOptions.Shaders"), TEXT("PercentageUnusedShaderCompilingThreads"), PercentageUnusedShaderCompilingThreads, GEngineIni))
1245   Записывает в PercentageUnusedShaderCompilingThreads значение FMath::Clamp(PercentageUnusedShaderCompilingThreads, 0.0f, 100.0f) / 100.0f
1247   Записывает в NumUnusedShaderCompilingThreads значение FMath::CeilToInt(NumVirtualCores * PercentageUnusedShaderCompilingThreads)
1248   Записывает в NumUnusedShaderCompilingThreadsDuringGame значение NumUnusedShaderCompilingThreads
1252 Если (GForceAllCoresForShaderCompiling != 0)
1254   Записывает в NumUnusedShaderCompilingThreads значение 0
1257 Записывает в NumShaderCompilingThreads значение (bAllowCompilingThroughWorkers && NumVirtualCores > NumUnusedShaderCompilingThreads) ? (NumVirtualCores - NumUnusedShaderCompilingThreads) : 1
1260 Записывает в NumShaderCompilingThreadsDuringGame значение (bAllowCompilingThroughWorkers && NumVirtualCores > NumUnusedShaderCompilingThreadsDuringGame) ? (NumVirtualCores - NumUnusedShaderCompilingThreadsDuringGame) : 1
1263 Если (NumVirtualCores <= 4)
1265   Записывает в NumShaderCompilingThreads значение NumVirtualCores - 1
1266   Записывает в NumShaderCompilingThreadsDuringGame значение NumVirtualCores - 1
1268 Ветка препроцессора — #if PLATFORM_DESKTOP
1269   Объявляет — else if (GIsBuildMachine || bForceUseSCWMemoryPressureLimits)
1272   Объявляет — float CookerMemoryUsedInGB = 0.0f;
1273   Объявляет — float MemoryToLeaveForTheOSInGB = 0.0f;
1274   Объявляет — float MemoryUsedPerSCWProcessInGB = 0.0f;
1275   Объявляет — bool bFoundEntries = true;
1276   Записывает в bFoundEntries значение bFoundEntries && GConfig->GetFloat(TEXT("DevOptions.Shaders"), TEXT("CookerMemoryUsedInGB"), CookerMemoryUsedInGB, GEngineIni)
1277   Записывает в bFoundEntries значение bFoundEntries && GConfig->GetFloat(TEXT("DevOptions.Shaders"), TEXT("MemoryToLeaveForTheOSInGB"), MemoryToLeaveForTheOSInGB, GEngineIni)
1278   Записывает в bFoundEntries значение bFoundEntries && GConfig->GetFloat(TEXT("DevOptions.Shaders"), TEXT("MemoryUsedPerSCWProcessInGB"), MemoryUsedPerSCWProcessInGB, GEngineIni)
1279   Если (bFoundEntries)
1281     Объявляет — uint32 PhysicalGBRam = FPlatformMemory::GetPhysicalGBRam();
1282     Объявляет — float AvailableMemInGB = (float)PhysicalGBRam - CookerMemoryUsedInGB;
1283     Если (AvailableMemInGB > 0.0f)
1285       Если (AvailableMemInGB > MemoryToLeaveForTheOSInGB)
1287         Обновляет AvailableMemInGB операцией -= с MemoryToLeaveForTheOSInGB
1289       Иначе
1291         Вызывает UE_LOGF(LogShaderCompilers, Display, "Machine has %d GBs of RAM, cooker might take %f GBs, but not enough memory left for the OS! (Requested %f GBs for the OS)", PhysicalGBRam, CookerMemoryUsedInGB, MemoryToLeaveForTheOSInGB)
1294     Иначе
1296       Вызывает UE_LOGF(LogShaderCompilers, Display, "Machine has %d GBs of RAM, but cooker might take %f GBs!", PhysicalGBRam, CookerMemoryUsedInGB)
1298     Если (MemoryUsedPerSCWProcessInGB > 0.0f)
1300       Объявляет — float NumSCWs = AvailableMemInGB / MemoryUsedPerSCWProcessInGB;
1301       Записывает в NumShaderCompilingThreads значение FMath::RoundToInt(NumSCWs)
1303       Объявляет — bool bUseVirtualCores = true;
1304       Вызывает GConfig->GetBool(TEXT("DevOptions.Shaders"), TEXT("bUseVirtualCores"), bUseVirtualCores, GEngineIni)
1305       Объявляет — uint32 MaxNumCoresToUse = bUseVirtualCores ? NumVirtualCores : NumberOfCores;
1306       Записывает в NumShaderCompilingThreads значение FMath::Clamp<uint32>(NumShaderCompilingThreads, 1, MaxNumCoresToUse - 1)
1307       Записывает в NumShaderCompilingThreadsDuringGame значение FMath::Min<int32>(NumShaderCompilingThreads, NumShaderCompilingThreadsDuringGame)
1310   Иначе
1310     Если (bForceUseSCWMemoryPressureLimits)
1312       Вызывает UE_LOGF(LogShaderCompilers, Warning, "bForceUseSCWMemoryPressureLimits was set but missing one or more prerequisite setting(s): CookerMemoryUsedInGB, MemoryToLeaveForTheOSInGB, MemoryUsedPerSCWProcessInGB.  Ignoring bForceUseSCWMemoryPressureLimits")
1315   Если (GIsBuildMachine)
1318     Записывает в GCrashOnHungShaderMaps значение 1
1323 Записывает в NumShaderCompilingThreads значение FMath::Max<int32>(1, NumShaderCompilingThreads)
1324 Записывает в NumShaderCompilingThreadsDuringGame значение FMath::Max<int32>(1, NumShaderCompilingThreadsDuringGame)
1326 Записывает в NumShaderCompilingThreadsDuringGame значение FMath::Min<int32>(NumShaderCompilingThreadsDuringGame, NumShaderCompilingThreads)
```

<a id="sym-1349979"></a>

## FShaderCompilingManager::OnMachineResourcesChanged

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1329 · function

```
void FShaderCompilingManager::OnMachineResourcesChanged(int32 NumberOfCores,int32 NumberOfCoresIncludingHyperthreads)
```

AST · строки 1329–1342

```
1331 Вызывает CalculateNumberOfCompilingThreads(NumberOfCores, NumberOfCoresIncludingHyperthreads)
1333 Если (BuildDistributionController)
1335   Вызывает BuildDistributionController->SetMaxLocalWorkers(GetNumLocalWorkers())
1338 Перебор — for (const auto& Thread : Threads)
1340   Вызывает Thread->OnMachineResourcesChanged()
```

<a id="sym-1349980"></a>

## FShaderCompilingManager::OnDistributedShaderCompilingChanged

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1344 · function

```
void FShaderCompilingManager::OnDistributedShaderCompilingChanged()
```

AST · строки 1344–1359

```
1346 Если (BuildDistributionController)
1349   Объявляет — const bool bDistributedControllerSupportsLocalWorkers = BuildDistributionController->SupportsLocalWorkers();
1350   Если (bUseOnlyDistributedCompilationThread && !bDistributedControllerSupportsLocalWorkers)
1353     Если (LaunchLocalShaderCompilingThread() != nullptr)
1355       Записывает в bUseOnlyDistributedCompilationThread значение false
```

<a id="sym-1349981"></a>

## FShaderCompilingManager::GetStaticAssetTypeName

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1361 · function

```
FName FShaderCompilingManager::GetStaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "UE-Shader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1361–1364

```
1363 Возвращает TEXT("UE-Shader")
```

<a id="sym-1349982"></a>

## FShaderCompilingManager::GetAssetTypeName

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1366 · function

```
FName FShaderCompilingManager::GetAssetTypeName() const
```

Возвращает результат GetStaticAssetTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1366–1369

```
1368 Возвращает GetStaticAssetTypeName()
```

<a id="sym-1349983"></a>

## FShaderCompilingManager::GetAssetNameFormat

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1371 · function

```
FTextFormat FShaderCompilingManager::GetAssetNameFormat() const
```

AST · строки 1371–1374

```
1373 Возвращает LOCTEXT("ShaderNameFormat", "{0}|plural(one=Shader,other=Shaders)")
```

<a id="sym-1349984"></a>

## FShaderCompilingManager::GetDependentTypeNames

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1376 · function

```
TArrayView<FName> FShaderCompilingManager::GetDependentTypeNames() const
```

AST · строки 1376–1389

```
1378 Ветка препроцессора — #if WITH_EDITOR
1379   Объявляет — static FName DependentTypeNames[] = { // Texture can require materials to be updated, // they should be processed first to avoid unecessary material updates. FTextureCompilingManager::GetStaticAssetTypeName() };
1385   Возвращает TArrayView<FName>(DependentTypeNames)
1386   Ветка препроцессора — #else
1387     Возвращает TArrayView<FName>()
```

<a id="sym-1349985"></a>

## FShaderCompilingManager::GetNumRemainingAssets

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1391 · function

```
int32 FShaderCompilingManager::GetNumRemainingAssets() const
```

AST · строки 1391–1398

```
1397 Возвращает FMath::Max3(GetNumRemainingJobs(), ShaderMapJobs.Num() + PendingFinalizeShaderMaps.Num(), IsCompiling() ? 1 : 0)
```

<a id="sym-1349986"></a>

## FShaderCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1400 · function

```
void FShaderCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime)
```

Передаёт управление ProcessAsyncResults с аргументами bLimitExecutionTime, false. Сам вызов записан как отдельная инструкция.

AST · строки 1400–1403

```
1402 Вызывает ProcessAsyncResults(bLimitExecutionTime, false)
```

<a id="sym-1349987"></a>

## FShaderCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1405 · function

```
void FShaderCompilingManager::ProcessAsyncTasks(const AssetCompilation::FProcessAsyncTaskParams & Params)
```

AST · строки 1405–1414

```
1408 Если (Params.bPlayInEditorAssetsOnly)
1410   Завершает вызов без значения
1413 Вызывает ProcessAsyncResults(Params.bLimitExecutionTime, false)
```

<a id="sym-1349988"></a>

## FShaderCompilingManager::GetNumPendingJobs

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1416 · function

```
int32 FShaderCompilingManager::GetNumPendingJobs() const
```

Возвращает результат AllJobs.GetNumPendingJobs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1416–1419

```
1418 Возвращает AllJobs.GetNumPendingJobs()
```

<a id="sym-1349989"></a>

## FShaderCompilingManager::GetNumOutstandingJobs

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1421 · function

```
int32 FShaderCompilingManager::GetNumOutstandingJobs() const
```

Возвращает результат AllJobs.GetNumOutstandingJobs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1421–1424

```
1423 Возвращает AllJobs.GetNumOutstandingJobs()
```

<a id="sym-1349990"></a>

## FShaderCompilingManager::GetDumpShaderDebugInfo

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1426 · function

```
FShaderCompilingManager::EDumpShaderDebugInfo FShaderCompilingManager::GetDumpShaderDebugInfo() const
```

AST · строки 1426–1434

```
1428 Если (GDumpShaderDebugInfo < EDumpShaderDebugInfo::Never || GDumpShaderDebugInfo > EDumpShaderDebugInfo::OnErrorOrWarning)
1430   Возвращает EDumpShaderDebugInfo::Never
1433 Возвращает static_cast<FShaderCompilingManager::EDumpShaderDebugInfo>(GDumpShaderDebugInfo)
```

<a id="sym-1349991"></a>

## FShaderCompilingManager::GetDumpShaderDebugInfoFlags

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1436 · function

```
EShaderDebugInfoFlags FShaderCompilingManager::GetDumpShaderDebugInfoFlags() const
```

AST · строки 1436–1466

```
1438 Объявляет — EShaderDebugInfoFlags Flags = EShaderDebugInfoFlags::Default;
1440 Если (CVarDebugDumpJobInputHashes.GetValueOnAnyThread())
1442   Обновляет Flags операцией |= с EShaderDebugInfoFlags::InputHash
1445 Если (CVarDebugDumpJobDiagnostics.GetValueOnAnyThread())
1447   Обновляет Flags операцией |= с EShaderDebugInfoFlags::Diagnostics
1450 Если (CVarDebugDumpShaderCode.GetValueOnAnyThread())
1452   Обновляет Flags операцией |= с EShaderDebugInfoFlags::ShaderCodeBinary
1455 Если (CVarDebugDumpShaderCodePlatformHashes.GetValueOnAnyThread())
1457   Обновляет Flags операцией |= с EShaderDebugInfoFlags::ShaderCodePlatformHashes
1460 Если (CVarDebugDumpDetailedShaderSource.GetValueOnAnyThread())
1462   Обновляет Flags операцией |= с EShaderDebugInfoFlags::DetailedSource
1465 Возвращает Flags
```

<a id="sym-1349992"></a>

## FShaderCompilingManager::CreateShaderDebugInfoPath

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1468 · function

```
FString FShaderCompilingManager::CreateShaderDebugInfoPath(const FShaderCompilerInput & ShaderCompilerInput) const
```

Возвращает результат ShaderCompilerInput.GetOrCreateShaderDebugInfoPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1468–1471

```
1470 Возвращает ShaderCompilerInput.GetOrCreateShaderDebugInfoPath()
```

<a id="sym-1349993"></a>

## FShaderCompilingManager::ShouldRecompileToDumpShaderDebugInfo

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1473 · function

```
bool FShaderCompilingManager::ShouldRecompileToDumpShaderDebugInfo(const FShaderCompileJob & Job) const
```

Возвращает результат ShouldRecompileToDumpShaderDebugInfo с аргументами Job.Input, Job.Output, Job.bSucceeded. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1473–1476

```
1475 Возвращает ShouldRecompileToDumpShaderDebugInfo(Job.Input, Job.Output, Job.bSucceeded)
```

<a id="sym-1349994"></a>

## FShaderCompilingManager::ShouldRecompileToDumpShaderDebugInfo

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1478 · function

```
bool FShaderCompilingManager::ShouldRecompileToDumpShaderDebugInfo(const FShaderCompilerInput & Input,const FShaderCompilerOutput & Output,bool bSucceeded) const
```

AST · строки 1478–1504

```
1480 Если (Input.DumpDebugInfoPath.IsEmpty())
1482   Объявляет — const EDumpShaderDebugInfo DumpShaderDebugInfo = GetDumpShaderDebugInfo();
1483   Объявляет — const bool bErrors = !bSucceeded;
1484   Объявляет — const bool bWarnings = Output.Errors.Num() > 0;
1486   Объявляет — bool bShouldDump = true;
1487   Если (GIsBuildMachine)
1490     Записывает в bShouldDump значение (NumDumpedShaderSources < GMaxNumDumpedShaderSources)
1493   Если (DumpShaderDebugInfo == EDumpShaderDebugInfo::OnError)
1495     Возвращает bShouldDump && (bErrors)
1497   Иначе
1497     Если (DumpShaderDebugInfo == EDumpShaderDebugInfo::OnErrorOrWarning || Output.bForceDumpDebugInfo)
1499       Возвращает bShouldDump && (bErrors || bWarnings)
1503 Возвращает false
```

<a id="sym-1349995"></a>

## FShaderCompilingManager::ReleaseJob

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1506 · function

```
void FShaderCompilingManager::ReleaseJob(FShaderCommonCompileJobPtr & Job)
```

AST · строки 1506–1510

```
1508 Вызывает ReleaseJob(Job.GetReference())
1509 Вызывает Job.SafeRelease()
```

<a id="sym-1349996"></a>

## FShaderCompilingManager::ReleaseJob

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1512 · function

```
void FShaderCompilingManager::ReleaseJob(FShaderCommonCompileJob * Job)
```

AST · строки 1512–1517

```
1514 Вызывает Job->PendingShaderMap.SafeRelease()
1515 Вызывает Job->UpdateStatus(EShaderCompileJobStatus::Released)
1516 Вызывает AllJobs.RemoveJob(Job)
```

<a id="sym-1349997"></a>

## FShaderCompilingManager::SubmitJobs

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1519 · function

```
void FShaderCompilingManager::SubmitJobs(TArray<FShaderCommonCompileJobPtr> & NewJobs,const FString MaterialBasePath,const FString PermutationString)
```

AST · строки 1519–1572

```
1521 Вызывает LLM_SCOPE_BYTAG(ShaderCompiler)
1524 Если (!AllowShaderCompiling())
1526   Завершает вызов без значения
1529 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderCompilingManager::SubmitJobs)
1530 Вызывает check(!FPlatformProperties::RequiresCookedData())
1532 Если (NewJobs.Num() == 0)
1534   Завершает вызов без значения
1537 Вызывает check(GShaderCompilerStats)
1538 Если (FShaderCompileJob* SingleJob = NewJobs[0]->GetSingleShaderJob())
1540   Вызывает GShaderCompilerStats->RegisterCompiledShaders(NewJobs.Num(), SingleJob->Input.Target.GetPlatform(), MaterialBasePath, PermutationString)
1542 Иначе
1544   Вызывает GShaderCompilerStats->RegisterCompiledShaders(NewJobs.Num(), SP_NumPlatforms, MaterialBasePath, PermutationString)
1548 Объявляет — FScopeLock Lock(&CompileQueueSection);
1549 Перебор — for (auto& Job : NewJobs)
1551   Объявляет — FPendingShaderMapCompileResultsPtr& PendingShaderMap = ShaderMapJobs.FindOrAdd(Job->Id);
1552   Если (!PendingShaderMap)
1554     Записывает в PendingShaderMap значение new FPendingShaderMapCompileResults()
1556   Вызывает PendingShaderMap->NumPendingJobs.Increment()
1557   Записывает в Job->PendingShaderMap значение PendingShaderMap
1563 Если (IsInGameThread())
1565   Вызывает Lock.Unlock()
1568 Вызывает AllJobs.SubmitJobs(NewJobs)
1571 Вызывает UpdateNumRemainingAssets()
```

<a id="sym-1349998"></a>

## FShaderCompilingManager::TransferJobsToLocalWorker

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1574 · function

```
void FShaderCompilingManager::TransferJobsToLocalWorker(TArray<FShaderCommonCompileJobPtr> & JobsToTransfer)
```

AST · строки 1574–1584

```
1577 Если (FindShaderCompilingThread(EShaderCompilerWorkerType::LocalThread) == nullptr)
1579   Вызывает LaunchLocalShaderCompilingThread()
1582 Объявляет — FScopeLock Lock(&CompileQueueSection);
1583 Вызывает AllJobs.TransferJobsToLocalWorker(JobsToTransfer)
```

<a id="sym-1349999"></a>

## FShaderCompilingManager::IsCompilingShaderMap

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1586 · function

```
bool FShaderCompilingManager::IsCompilingShaderMap(uint32 Id)
```

AST · строки 1586–1604

```
1588 Если (Id != 0u)
1590   Объявляет — FScopeLock Lock(&CompileQueueSection);
1591   Объявляет — FPendingShaderMapCompileResultsPtr* PendingShaderMapPtr = ShaderMapJobs.Find(Id);
1592   Если (PendingShaderMapPtr)
1594     Возвращает true
1597   Объявляет — FShaderMapFinalizeResults* FinalizedShaderMapPtr = PendingFinalizeShaderMaps.Find(Id);
1598   Если (FinalizedShaderMapPtr)
1600     Возвращает true
1603 Возвращает false
```

<a id="sym-1350000"></a>

## FShaderCompilingManager::PrepareShaderCompileJob

Source/Runtime/Engine/Private/ShaderCompiler/ShaderCompiler.cpp, строка 1606 · function

```
FShaderCompileJob * FShaderCompilingManager::PrepareShaderCompileJob(uint32 Id,const FShaderCompileJobKey & Key,EShaderCompileJobPriority Priority)
```

AST · строки 1606–1622

```
1609 Если (!AllowShaderCompiling())
1611   Возвращает nullptr
1614 Ветка препроцессора — #if WITH_EDITOR
1616   Вызывает check(Key.ShaderType != nullptr)
1617   Объявляет — const EShaderCompileJobPriority OverrideJobPriority = Key.ShaderType->GetOverrideJobPriority();
1618   Записывает в Priority значение (OverrideJobPriority < EShaderCompileJobPriority::Num ? FMath::Max(OverrideJobPriority, Priority) : Priority)
1621 Возвращает AllJobs.PrepareJob(Id, Key, Priority)
```


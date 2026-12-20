# Записи 1119001–1120000

[По модулям](README.md) · [Предыдущий том](symbols-1119.md) · [Следующий том](symbols-1121.md)

<a id="sym-1119001"></a>

## UCookOnTheFlyServer::GenerateLocalizationReferences::__anon9479f7214302

Source/Editor/UnrealEd/Private/CookOnTheFlyServer.cpp, строка 12987 · function

```
UCookOnTheFlyServer::GenerateLocalizationReferences::__anon9479f7214302(int32 Index)
```

Лямбда AST · строки 12987–12992

```
12986 Захват лямбды — [&AssetDataForCultures, &FlatData]
12988 Объявляет — const FAssetData& AssetData = AssetDataForCultures[Index];
12989 Объявляет — const FName LocalizedPackageName = AssetData.PackageName;
12990 Объявляет — const FName SourcePackageName = *FPackageName::GetSourcePackagePath(LocalizedPackageName.ToString());
12991 Записывает в FlatData[Index] значение {SourcePackageName, LocalizedPackageName}
```

<a id="sym-1119002"></a>

## UCookOnTheFlyServer::RegisterLocalizationChunkDataGenerator

Source/Editor/UnrealEd/Private/CookOnTheFlyServer.cpp, строка 13001 · function

```
void UCookOnTheFlyServer::RegisterLocalizationChunkDataGenerator()
```

AST · строки 13001–13045

```
13003 Вызывает check(!IsCookWorkerMode())
13007 Если ((GetCookingDLC() == UE::Cook::ECookingDLC::Yes) || CookByTheBookOptions->AllCulturesToCook.IsEmpty())
13009   Завершает вызов без значения
13013 Объявляет — const UProjectPackagingSettings* const PackagingSettings = GetDefault<UProjectPackagingSettings>();
13014 Объявляет — TArray<FString> LocalizationTargetsToChunk = PackagingSettings->LocalizationTargetsToChunk;
13016 Объявляет — TArray<FString> BlocklistLocalizationTargets;
13017 Вызывает GConfig->GetArray(TEXT("Staging"), TEXT("DisallowedLocalizationTargets"), BlocklistLocalizationTargets, GGameIni)
13018 Если (BlocklistLocalizationTargets.Num() > 0)
13020   Вызывает LocalizationTargetsToChunk.RemoveAll([&BlocklistLocalizationTargets](const FString& InLocalizationTarget) { return BlocklistLocalizationTargets.Contains(InLocalizationTarget); })
13028 Если (LocalizationTargetsToChunk.IsEmpty())
13030   Завершает вызов без значения
13033 Перебор — for (const ITargetPlatform* TargetPlatform : PlatformManager->GetSessionPlatforms())
13035   Объявляет — FAssetRegistryGenerator& RegistryGenerator = *(PlatformManager->GetPlatformData(TargetPlatform)->RegistryGenerator);
13036   Объявляет — TSharedRef<FLocalizationChunkDataGenerator> LocalizationGenerator = MakeShared<FLocalizationChunkDataGenerator>(RegistryGenerator.GetPakchunkIndex(PackagingSettings->LocalizationTargetCatchAllChunkId), LocalizationTargetsToChunk, CookByTheBookOptions->AllCulturesToCook);
13039   Вызывает RegistryGenerator.RegisterChunkDataGenerator(MoveTemp(LocalizationGenerator))
13042 Объявляет — FLocalizationCookArtifact* LocalizationArtifact = new FLocalizationCookArtifact(CookByTheBookOptions->AllCulturesToCook);
13043 Объявляет — TRefCountPtr<UE::Cook::ICookArtifact> LocalizationRefCounter(LocalizationArtifact);
13044 Вызывает RegisterArtifact(LocalizationArtifact)
```

<a id="sym-1119003"></a>

## UCookOnTheFlyServer::RegisterLocalizationChunkDataGenerator::__anon9479f7214402

Source/Editor/UnrealEd/Private/CookOnTheFlyServer.cpp, строка 13021 · function

```
UCookOnTheFlyServer::RegisterLocalizationChunkDataGenerator::__anon9479f7214402(const FString& InLocalizationTarget)
```

Лямбда AST · строки 13021–13023

```
13020 Захват лямбды — [&BlocklistLocalizationTargets]
13022 Возвращает BlocklistLocalizationTargets.Contains(InLocalizationTarget)
```

<a id="sym-1119004"></a>

## UCookOnTheFlyServer::RouteBeginCacheForCookedPlatformData

Source/Editor/UnrealEd/Private/CookOnTheFlyServer.cpp, строка 13047 · function

```
void UCookOnTheFlyServer::RouteBeginCacheForCookedPlatformData(UE::Cook::FPackageData & PackageData,UObject * Obj,const ITargetPlatform * TargetPlatform,UE::Cook::ECachedCookedPlatformDataEvent * ExistingEvent)
```

AST с фрагментами · строки 13047–13082

```
13050 Объявляет — using namespace UE::Cook;
13052 Вызывает LLM_SCOPE_BYTAG(Cooker_CachedPlatformData)
13053 Вызывает UE_SCOPED_TEXT_COOKTIMER(*WriteToString<128>(GetClassTraceScope(Obj), TEXT("_BeginCacheForCookedPlatformData")))
13054 Объявляет — FName PackageName = PackageData.GetPackageName();
13055 Вызывает UE_SCOPED_COOK_STAT(PackageName, EPackageEventStatType::BeginCacheForCookedPlatformData)
13057 Если (!ExistingEvent)
13059   Объявляет — FCachedCookedPlatformDataState& CCPDState = PackageDatas->GetCachedCookedPlatformDataObjects().FindOrAdd(Obj);
13060   Вызывает CCPDState.AddRefFrom(&PackageData)
13061   Записывает в ExistingEvent значение &CCPDState.PlatformStates.FindOrAdd(TargetPlatform, ECachedCookedPlatformDataEvent::None)
13063 Если (*ExistingEvent != ECachedCookedPlatformDataEvent::None)
13066   Завершает вызов без значения
13072 Объявляет — UE::Cook::FScopedCookActivePackage ScopedActivePackage(PackageName, #if UE_WITH_OBJECT_HANDLE_TRACKING PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadScope() ? NAME_None : PackageAccessTrackingOps::NAME_CookerBuildObject #else FName() #endif );
13080 Вызывает Obj->BeginCacheForCookedPlatformData(TargetPlatform)
13081 Записывает в *ExistingEvent значение ECachedCookedPlatformDataEvent::BeginCacheForCookedPlatformDataCalled
```

<a id="sym-1119005"></a>

## UCookOnTheFlyServer::RouteIsCachedCookedPlatformDataLoaded

Source/Editor/UnrealEd/Private/CookOnTheFlyServer.cpp, строка 13084 · function

```
bool UCookOnTheFlyServer::RouteIsCachedCookedPlatformDataLoaded(UE::Cook::FPackageData & PackageData,UObject * Obj,const ITargetPlatform * TargetPlatform,UE::Cook::ECachedCookedPlatformDataEvent * ExistingEvent)
```

AST с фрагментами · строки 13084–13138

```
13087 Объявляет — using namespace UE::Cook;
13089 Вызывает LLM_SCOPE_BYTAG(Cooker_CachedPlatformData)
13090 Вызывает UE_SCOPED_TEXT_COOKTIMER(*WriteToString<128>(GetClassTraceScope(Obj), TEXT("_IsCachedCookedPlatformDataLoaded")))
13091 Объявляет — FName PackageName = PackageData.GetPackageName();
13092 Вызывает UE_SCOPED_COOK_STAT(Obj->GetPackage()->GetFName(), EPackageEventStatType::IsCachedCookedPlatformDataLoaded)
13094 Если (!ExistingEvent)
13096   Объявляет — FCachedCookedPlatformDataState& CCPDState = PackageDatas->GetCachedCookedPlatformDataObjects().FindOrAdd(Obj);
13097   Вызывает CCPDState.AddRefFrom(&PackageData)
13098   Записывает в ExistingEvent значение &CCPDState.PlatformStates.FindOrAdd(TargetPlatform, ECachedCookedPlatformDataEvent::None)
13104 Объявляет — UE::Cook::FScopedCookActivePackage ScopedActivePackage(PackageName, #if UE_WITH_OBJECT_HANDLE_TRACKING PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadScope() ? NAME_None : PackageAccessTrackingOps::NAME_CookerBuildObject #else FName() #endif );
13113 Если (*ExistingEvent != ECachedCookedPlatformDataEvent::BeginCacheForCookedPlatformDataCalled && *ExistingEvent != ECachedCookedPlatformDataEvent::IsCachedCookedPlatformDataLoadedCalled)
13125   Вызывает UE_LOGF(LogCook, Display, "%ls was reallocated after BeginCacheForCookedPlatformData and before IsCacheCookedPlatformData returned true. Calling BeginCacheForCookedPlatformData on it again.", *Obj->GetFullName())
13128   Вызывает Obj->BeginCacheForCookedPlatformData(TargetPlatform)
13129   Записывает в *ExistingEvent значение ECachedCookedPlatformDataEvent::BeginCacheForCookedPlatformDataCalled
13132 Объявляет — bool bResult = Obj->IsCachedCookedPlatformDataLoaded(TargetPlatform);
13133 Если (bResult)
13135   Записывает в *ExistingEvent значение ECachedCookedPlatformDataEvent::IsCachedCookedPlatformDataLoadedReturnedTrue
13137 Возвращает bResult
```

<a id="sym-1119006"></a>

## UCookOnTheFlyServer::SavePackageBeginCacheForCookedPlatformData

Source/Editor/UnrealEd/Private/CookOnTheFlyServer.cpp, строка 13140 · function

```
EPackageWriterResult UCookOnTheFlyServer::SavePackageBeginCacheForCookedPlatformData(FName PackageName,const ITargetPlatform * TargetPlatform,TConstArrayView<UObject * > SaveableObjects,uint32 SaveFlags)
```

AST · строки 13140–13246

```
13143 Объявляет — using namespace UE::Cook;
13145 Объявляет — FPackageData* PackageData = PackageDatas->FindPackageDataByPackageName(PackageName);
13146 Вызывает check(PackageData)
13148 Объявляет — TArray<FCachedObjectInOuter>& CachedObjectsInOuter = PackageData->GetCachedObjectsInOuter();
13149 Объявляет — int32& NextIndex = PackageData->GetCookedPlatformDataNextIndex();
13150 Объявляет — TArray<UObject*> PendingObjects;
13151 Перебор — for (UObject* Object : SaveableObjects)
13153   Объявляет — FCachedCookedPlatformDataState& CCPDState = PackageDatas->GetCachedCookedPlatformDataObjects().FindOrAdd(Object);
13154   Если (!CCPDState.PackageDatas.Contains(PackageData))
13156     Вызывает CCPDState.AddRefFrom(PackageData)
13162     Вызывает check(NextIndex >= 0)
13163     Вызывает CachedObjectsInOuter.Insert(FCachedObjectInOuter(Object), NextIndex)
13164     Операция — ++NextIndex
13167   Объявляет — ECachedCookedPlatformDataEvent& ExistingEvent = CCPDState.PlatformStates.FindOrAdd(TargetPlatform, ECachedCookedPlatformDataEvent::None);
13169   Если (ExistingEvent != ECachedCookedPlatformDataEvent::IsCachedCookedPlatformDataLoadedReturnedTrue)
13171     Если (ExistingEvent == ECachedCookedPlatformDataEvent::None)
13173       Вызывает RouteBeginCacheForCookedPlatformData(*PackageData, Object, TargetPlatform, &ExistingEvent)
13175     Если (bCallIsCachedOnSaveCreatedObjects)
13183       Если (!RouteIsCachedCookedPlatformDataLoaded(*PackageData, Object, TargetPlatform, &ExistingEvent))
13185         Вызывает PackageDatas->AddPendingCookedPlatformData(FPendingCookedPlatformData(Object, TargetPlatform, *PackageData, false /* bNeedsResourceRelease */, *this))
13187         Вызывает PendingObjects.Add(Object)
13193 Если (!PendingObjects.IsEmpty())
13195   Объявляет — constexpr float MaxWaitSeconds = 30.f;
13196   Объявляет — constexpr float SleepTimeSeconds = 0.010f;
13197   Объявляет — const double EndTimeSeconds = FPlatformTime::Seconds() + MaxWaitSeconds;
13198   Цикл — for (;;)
13200     Вызывает UE_SCOPED_HIERARCHICAL_COOKTIMER(PollPendingCookedPlatformDatas)
13205     Объявляет — int32 NumAsyncWorkRetired;
13206     Вызывает PackageDatas->PollPendingCookedPlatformDatas(true /* bForce */, LastCookableObjectTickTime, NumAsyncWorkRetired)
13208     Если (PackageData->GetNumPendingCookedPlatformData() == 0)
13210       Выходит из ближайшего цикла или switch — break;
13212     Если (SaveFlags & SAVE_AllowTimeout)
13214       Возвращает EPackageWriterResult::Timeout
13216     Если (FPlatformTime::Seconds() > EndTimeSeconds)
13218       Объявляет — UObject* Culprit = nullptr;
13219       Перебор — for (UObject* Object : PendingObjects)
13221         Объявляет — FCachedCookedPlatformDataState& CCPDState = PackageDatas->GetCachedCookedPlatformDataObjects().FindOrAdd(Object);
13222         Объявляет — ECachedCookedPlatformDataEvent& ExistingEvent = CCPDState.PlatformStates.FindOrAdd(TargetPlatform, ECachedCookedPlatformDataEvent::None);
13224         Если (ExistingEvent != ECachedCookedPlatformDataEvent::IsCachedCookedPlatformDataLoadedReturnedTrue)
13226           Записывает в Culprit значение Object
13227           Выходит из ближайшего цикла или switch — break;
13230       Если (!Culprit)
13232         Вызывает UE_LOGF(LogCook, Warning, "SavePackageBeginCacheForCookedPlatformData Error for package %ls: GetNumPendingCookedPlatformData() != 0 but no Culprit found. Ignoring it and continuing.", *PackageName.ToString())
13235         Выходит из ближайшего цикла или switch — break;
13237       Вызывает UE_LOGF(LogSavePackage, Error, "Save of %ls failed: timed out waiting for IsCachedCookedPlatformDataLoaded on %ls.", *PackageName.ToString(), *Culprit->GetFullName())
13239       Возвращает EPackageWriterResult::Error
13242     Вызывает FPlatformProcess::Sleep(SleepTimeSeconds)
13245 Возвращает EPackageWriterResult::Success
```

<a id="sym-1119007"></a>

## UCookOnTheFlyServer::OnDiscoveredPackageDebug

Source/Editor/UnrealEd/Private/CookOnTheFlyServer.cpp, строка 13248 · function

```
void UCookOnTheFlyServer::OnDiscoveredPackageDebug(FName PackageName,const UE::Cook::FInstigator & Instigator)
```

AST · строки 13248–13304

```
13250 Объявляет — using namespace UE::Cook;
13252 Если (!bHiddenDependenciesDebug)
13254   Завершает вызов без значения
13256 Выбор ветви — switch (Instigator.Category)
13258   Ветка EInstigator::StartupPackage
13258     Операция — [[fallthrough]];
13259   Ветка EInstigator::StartupPackageCookLoadScope
13259     Операция — [[fallthrough]];
13260   Ветка EInstigator::GeneratedPackage
13260     Операция — [[fallthrough]];
13261   Ветка EInstigator::ForceExplorableSaveTimeSoftDependency
13262   Ветка EInstigator::BuildDependency
13264     Завершает вызов без значения
13265   Ветка default
13266     Выходит из ближайшего цикла или switch — break;
13269 Объявляет — bool bShouldReport = true;
13270 Вызывает PackageDatas->UpdateThreadsafePackageData(PackageName, [&bShouldReport](FThreadsafePackageData& Value, bool bNew) { if (!bNew) { switch (Value.Instigator.Category) { case EInstigator::NotYetRequested: case EInstigator::InvalidCategory: break; default: // Discovered earlier; nothing to report now bShouldReport = false; return; } if (Value.bHasLoggedDiscoveryWarning) { // Discovered and warned earlier; has not yet completed the request phase so Instigator is not yet set // Do not log it again bShouldReport = false; return; } } bShouldReport = true; Value.bHasLoggedDiscoveryWarning = true; })
13299 Если (!bShouldReport)
13301   Завершает вызов без значения
13303 Вызывает ReportHiddenDependency(Instigator.Referencer, PackageName)
```

<a id="sym-1119008"></a>

## UCookOnTheFlyServer::OnDiscoveredPackageDebug::__anon9479f7214502

Source/Editor/UnrealEd/Private/CookOnTheFlyServer.cpp, строка 13272 · function

```
UCookOnTheFlyServer::OnDiscoveredPackageDebug::__anon9479f7214502(FThreadsafePackageData& Value, bool bNew)
```

Лямбда AST · строки 13272–13297

```
13271 Захват лямбды — [&bShouldReport]
13273 Если (!bNew)
13275   Выбор ветви — switch (Value.Instigator.Category)
13277     Ветка EInstigator::NotYetRequested
13278     Ветка EInstigator::InvalidCategory
13279       Выходит из ближайшего цикла или switch — break;
13280     Ветка default
13282       Записывает в bShouldReport значение false
13283       Завершает вызов без значения
13286   Если (Value.bHasLoggedDiscoveryWarning)
13290     Записывает в bShouldReport значение false
13291     Завершает вызов без значения
13295 Записывает в bShouldReport значение true
13296 Записывает в Value.bHasLoggedDiscoveryWarning значение true
```

<a id="sym-1119009"></a>

## UCookOnTheFlyServer::OnObjectHandleReadDebug

Source/Editor/UnrealEd/Private/CookOnTheFlyServer.cpp, строка 13308 · function

```
void UCookOnTheFlyServer::OnObjectHandleReadDebug(const TArrayView<const UObject * const> & ReadObjects)
```

AST · строки 13308–13407

```
13310 Объявляет — using namespace UE::Cook;
13311 Ветка препроцессора — #if UE_WITH_PACKAGE_ACCESS_TRACKING
13312   Если (ReadObjects.IsEmpty() || (ReadObjects.Num() == 1 && (!ReadObjects[0] || !ReadObjects[0]->HasAnyFlags(RF_Public))))
13314     Завершает вызов без значения
13317   Объявляет — PackageAccessTracking_Private::FTrackedData* AccumulatedScopeData = PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadAccumulatedData();
13318   Если (!AccumulatedScopeData || AccumulatedScopeData->BuildOpName.IsNone())
13320     Завершает вызов без значения
13323   Объявляет — FName ReferencerPackageName = AccumulatedScopeData->PackageName;
13324   Если (ReferencerPackageName.IsNone() || ReferencerPackageName == EngineTransientName)
13326     Завершает вызов без значения
13328   Объявляет — TStringBuilder<256> ReferencerPackageNameStr;
13329   Вызывает ReferencerPackageName.ToString(ReferencerPackageNameStr)
13330   Если (FPackageName::IsTempPackage(ReferencerPackageNameStr) || FPackageName::IsVersePackage(ReferencerPackageNameStr))
13333     Завершает вызов без значения
13338   Объявляет — static FName LastReferencer;
13339   Объявляет — static TSet<FName> HandledDependencies;
13341   Объявляет — TArray<FName, TInlineAllocator<16>> DependencyPackageNames;
13342   Перебор — for (const UObject* ReadObject : ReadObjects)
13344     Если (!ReadObject || !ReadObject->HasAnyFlags(RF_Public))
13346       Переходит к следующей итерации — continue;
13348     Объявляет — UPackage* DependencyPackage = ReadObject->GetOutermost();
13349     Если (DependencyPackage->HasAnyFlags(RF_Transient))
13351       Переходит к следующей итерации — continue;
13353     Объявляет — FName DependencyPackageName = DependencyPackage->GetFName();
13354     Если (ReferencerPackageName == DependencyPackageName)
13356       Переходит к следующей итерации — continue;
13358     Если (ReferencerPackageName != LastReferencer)
13360       Записывает в LastReferencer значение ReferencerPackageName
13361       Вызывает HandledDependencies.Reset()
13363     Объявляет — bool bAlreadyExists;
13364     Вызывает HandledDependencies.Add(DependencyPackageName, &bAlreadyExists)
13365     Если (bAlreadyExists)
13367       Переходит к следующей итерации — continue;
13370     Объявляет — TStringBuilder<256> DependencyPackageNameStr;
13371     Вызывает DependencyPackageName.ToString(DependencyPackageNameStr)
13372     Если (FPackageName::IsScriptPackage(DependencyPackageNameStr) || FPackageName::IsTempPackage(DependencyPackageNameStr))
13375       Переходит к следующей итерации — continue;
13377     Вызывает DependencyPackageNames.Add(DependencyPackageName)
13379   Вызывает DependencyPackageNames.RemoveAllSwap([this, ReferencerPackageName](FName DependencyPackageName) { return AssetRegistry->ContainsDependency(ReferencerPackageName, DependencyPackageName, UE::AssetRegistry::EDependencyCategory::Package); })
13384   Если (DependencyPackageNames.IsEmpty())
13386     Завершает вызов без значения
13390   Объявляет — bool bShouldReport = true;
13391   Вызывает PackageDatas->UpdateThreadsafePackageData(ReferencerPackageName, [&bShouldReport](FThreadsafePackageData& Value, bool bNew) { if (Value.bHasLoggedDependencyWarning) { bShouldReport = false; return; } Value.bHasLoggedDependencyWarning = true; })
13401   Если (!bShouldReport)
13403     Завершает вызов без значения
13405   Вызывает ReportHiddenDependency(ReferencerPackageName, DependencyPackageNames[0])
```

<a id="sym-1119010"></a>

## UCookOnTheFlyServer::OnObjectHandleReadDebug::__anon9479f7214602

Source/Editor/UnrealEd/Private/CookOnTheFlyServer.cpp, строка 13380 · function

```
UCookOnTheFlyServer::OnObjectHandleReadDebug::__anon9479f7214602(FName DependencyPackageName)
```

Лямбда AST · строки 13380–13383

```
13379 Захват лямбды — [this, ReferencerPackageName]
13381 Возвращает AssetRegistry->ContainsDependency(ReferencerPackageName, DependencyPackageName, UE::AssetRegistry::EDependencyCategory::Package)
```

<a id="sym-1119011"></a>

## UCookOnTheFlyServer::OnObjectHandleReadDebug::__anon9479f7214702

Source/Editor/UnrealEd/Private/CookOnTheFlyServer.cpp, строка 13393 · function

```
UCookOnTheFlyServer::OnObjectHandleReadDebug::__anon9479f7214702(FThreadsafePackageData& Value, bool bNew)
```

Лямбда AST · строки 13393–13400

```
13392 Захват лямбды — [&bShouldReport]
13394 Если (Value.bHasLoggedDependencyWarning)
13396   Записывает в bShouldReport значение false
13397   Завершает вызов без значения
13399 Записывает в Value.bHasLoggedDependencyWarning значение true
```

<a id="sym-1119012"></a>

## UCookOnTheFlyServer::ReportHiddenDependency

Source/Editor/UnrealEd/Private/CookOnTheFlyServer.cpp, строка 13409 · function

```
void UCookOnTheFlyServer::ReportHiddenDependency(FName Referencer,FName Dependency)
```

AST · строки 13409–13472

```
13411 Объявляет — using namespace UE::Cook;
13413 Объявляет — FScopeLock HiddenDependenciesScopeLock(&HiddenDependenciesLock);
13415 Если (!HiddenDependenciesClassPathFilterList.IsEmpty())
13417   Объявляет — TOptional<FAssetPackageData> AssetPackageData;
13419   Объявляет — bool bImportedClassInFilterList = false;
13420   Если (!Referencer.IsNone())
13422     Записывает в AssetPackageData значение AssetRegistry->GetAssetPackageDataCopy(Referencer)
13423     Если (AssetPackageData.IsSet())
13425       Перебор — for (FName ImportedClass : AssetPackageData->ImportedClasses)
13427         Если (HiddenDependenciesClassPathFilterList.Contains(ImportedClass))
13429           Записывает в bImportedClassInFilterList значение true
13430           Выходит из ближайшего цикла или switch — break;
13434     Если (!bImportedClassInFilterList)
13436       Объявляет — TOptional<FThreadsafePackageData> Data = PackageDatas->FindThreadsafePackageData(Referencer);
13437       Объявляет — FName Generator = Data ? Data->Generator : NAME_None;
13438       Если (!Generator.IsNone())
13440         Записывает в AssetPackageData значение AssetRegistry->GetAssetPackageDataCopy(Generator)
13441         Если (AssetPackageData.IsSet())
13443           Перебор — for (FName ImportedClass : AssetPackageData->ImportedClasses)
13445             Если (HiddenDependenciesClassPathFilterList.Contains(ImportedClass))
13447               Записывает в bImportedClassInFilterList значение true
13448               Выходит из ближайшего цикла или switch — break;
13456   Объявляет — bool bShouldReport = (bHiddenDependenciesClassPathFilterListIsAllowList ? bImportedClassInFilterList : !bImportedClassInFilterList);
13458   Если (!bShouldReport)
13460     Завершает вызов без значения
13464 Объявляет — FPackageData* ReferencerPackageData = PackageDatas->TryAddPackageDataByFileName(Referencer);
13465 Объявляет — FPackageData* DependencyPackageData = PackageDatas->TryAddPackageDataByFileName(Dependency);
13466 Если (!ReferencerPackageData || !DependencyPackageData)
13468   Завершает вызов без значения
13470 Вызывает ReferencerPackageData->AddDiscoveredDependency(EDiscoveredPlatformSet::CopyFromInstigator, DependencyPackageData, EInstigator::Unsolicited)
```

<a id="sym-1119013"></a>

## ConditionalWaitOnCommandFile

Source/Editor/UnrealEd/Private/CookOnTheFlyServer.cpp, строка 13475 · function

```
void ConditionalWaitOnCommandFile(FStringView GateName,TFunctionRef<void (FStringView)> CommandHandler)
```

AST · строки 13475–13508

```
13477 Объявляет — TStringBuilder<128> ArgPrefix(InPlace, TEXTVIEW("-"), GateName, TEXTVIEW("WaitOnCommandFile="));
13479 Объявляет — FString WaitOnCommandFile;
13480 Если (!FParse::Value(FCommandLine::Get(), *ArgPrefix, WaitOnCommandFile))
13482   Завершает вызов без значения
13485 Вызывает UE_LOGF(LogCook, Display, "---- Waiting For Content: Start ----")
13486 Объявляет — uint64 WaitStartTime = FPlatformTime::Cycles64();
13487 Объявляет — uint64 LastMessageTime = WaitStartTime;
13488 Объявляет — FString CommandContents;
13489 Если (!FLockFile::TryReadAndClear(*WaitOnCommandFile, CommandContents))
13491   Вызывает UE_LOGF(LogCook, Display, "Waiting for %.*ls command file at %ls...", GateName.Len(), GateName.GetData(), *WaitOnCommandFile)
13493   Цикл с условием — while (!FLockFile::TryReadAndClear(*WaitOnCommandFile, CommandContents))
13495     Объявляет — uint64 LoopTime = FPlatformTime::Cycles64();
13496     Если (FPlatformTime::ToSeconds64(LoopTime - LastMessageTime) > 60.f)
13498       Объявляет — double TimeSinceWaitStartTime = FPlatformTime::ToSeconds64(LoopTime - WaitStartTime);
13499       Вызывает UE_LOGF(LogCook, Display, "Waited %.1fs for %.*ls command file at %ls...", TimeSinceWaitStartTime, GateName.Len(), GateName.GetData(), *WaitOnCommandFile)
13500       Записывает в LastMessageTime значение LoopTime
13502     Вызывает FPlatformProcess::Sleep(20.f/1000.f)
13506 Вызывает CommandHandler(CommandContents)
13507 Вызывает UE_LOGF(LogCook, Display, "---- Waiting For Content: End ----")
```

<a id="sym-1119014"></a>

## UCookOnTheFlyServer::BroadcastCookStarted

Source/Editor/UnrealEd/Private/CookOnTheFlyServer.cpp, строка 13510 · function

```
void UCookOnTheFlyServer::BroadcastCookStarted()
```

AST · строки 13510–13527

```
13512 Вызывает UE_SCOPED_COOKTIMER(BroadcastCookStarted)
13513 Вызывает UE::Cook::FDelegates::CookStarted.Broadcast(*this)
13514 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
13515   Вызывает FLowLevelMemTracker::Get().UpdateStatsPerFrame()
13520 Если (GetProcessType() != UE::Cook::EProcessType::SingleProcess)
13522   Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
13523     Записывает в ConfigCollector значение new UE::ConfigAccessTracking::FConfigAccessTrackingCollector()
13524     Вызывает RegisterCollector(ConfigCollector)
```

<a id="sym-1119015"></a>

## UCookOnTheFlyServer::BroadcastCookFinished

Source/Editor/UnrealEd/Private/CookOnTheFlyServer.cpp, строка 13529 · function

```
void UCookOnTheFlyServer::BroadcastCookFinished()
```

AST · строки 13529–13541

```
13532 Если (GetProcessType() != UE::Cook::EProcessType::SingleProcess)
13534   Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
13535     Вызывает UnregisterCollector(ConfigCollector)
13536     Вызывает ConfigCollector.SafeRelease()
13540 Вызывает UE::Cook::FDelegates::CookFinished.Broadcast(*this)
```

<a id="sym-1119016"></a>

## UCookOnTheFlyServer::IsStalled

Source/Editor/UnrealEd/Private/CookOnTheFlyServer.cpp, строка 13543 · function

```
bool UCookOnTheFlyServer::IsStalled()
```

AST · строки 13543–13546

```
13545 Возвращает StallDetector->IsStalled(PackageDatas->GetNumCooked(), PackageDatas->GetMonitor().GetNumInProgress())
```

<a id="sym-1119017"></a>

## Algo::Graph::ConstructTransposeGraph

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphConvert.cpp, строка 14 · function

```
void Algo::Graph::ConstructTransposeGraph(TConstArrayView<TConstArrayView<FVertex>> Graph,TArray64<FVertex> & OutTransposeGraphBuffer,TArray<TConstArrayView<FVertex>> & OutTransposeGraph,EConvertToGraphOptions Options)
```

AST · строки 14–70

```
17 Объявляет — int32 NumVertices = Graph.Num();
19 Объявляет — TArray<TArray<FVertex>> TransposeGraph;
20 Вызывает TransposeGraph.SetNum(NumVertices)
22 Цикл — for (FVertex Vertex = 0; Vertex < NumVertices; ++Vertex)
24   Перебор — for (FVertex Edge : Graph[Vertex])
27     Если (Edge == Vertex)
29       Переходит к следующей итерации — continue;
32     Вызывает TransposeGraph[Edge].Add(Vertex)
38 Объявляет — int32 NumTotalEdges = 0;
39 Цикл — for (FVertex Vertex = 0; Vertex < NumVertices; ++Vertex)
41   Объявляет — TArray<FVertex>& Edges = TransposeGraph[Vertex];
43   Вызывает Algo::Sort(Edges)
45   Вызывает Edges.SetNum(Algo::Unique(Edges), EAllowShrinking::No)
46   Обновляет NumTotalEdges операцией += с Edges.Num()
50 Если (EnumHasAnyFlags(Options, EConvertToGraphOptions::Shrink))
52   Вызывает OutTransposeGraphBuffer.Empty(NumTotalEdges)
53   Вызывает OutTransposeGraph.Empty(NumVertices)
55 Иначе
57   Вызывает OutTransposeGraphBuffer.Reset(NumTotalEdges)
58   Вызывает OutTransposeGraph.Reset(NumVertices)
61 Объявляет — FVertex* BufferData = OutTransposeGraphBuffer.GetData();
62 Цикл — for (FVertex Vertex = 0; Vertex < NumVertices; ++Vertex)
64   Объявляет — TArray<FVertex>& Edges = TransposeGraph[Vertex];
65   Вызывает OutTransposeGraph.Emplace(BufferData + OutTransposeGraphBuffer.Num(), Edges.Num())
66   Вызывает OutTransposeGraphBuffer.Append(Edges)
68 Вызывает check(OutTransposeGraphBuffer.Num() == NumTotalEdges)
69 Вызывает check(BufferData == OutTransposeGraphBuffer.GetData())
```

<a id="sym-1119018"></a>

## Algo::Graph::TryConstructCondensationGraph

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphConvert.cpp, строка 72 · function

```
bool Algo::Graph::TryConstructCondensationGraph(TConstArrayView<TConstArrayView<FVertex>> Graph,TArray64<FVertex> & OutGraphBuffer,TArray<TConstArrayView<FVertex>> & OutGraph,TArray64<FVertex> * OutOutVertexToInVerticesBuffer,TArray<TConstArrayView<FVertex>> * OutOutVertexToInVertices,TArray<FVertex> * OutInVertexToOutVertex,EConvertToGraphOptions Options)
```

AST · строки 72–366

```
82 Вызывает checkf((OutOutVertexToInVerticesBuffer != nullptr) == (OutOutVertexToInVertices != nullptr), TEXT("OutOutVertexToInVerticesBuffer and OutOutVertexToInVertices must either both be null or both be non-null."))
84 Объявляет — TArray64<FVertex> LocalBufferOutVertexToInVerticesBuffer;
85 Объявляет — TArray<TConstArrayView<FVertex>> LocalBufferOutVertexToInVertices;
86 Объявляет — TArray<FVertex> LocalBufferInVertexToOutVertex;
88 Операция — TArray64<FVertex>& OutVertsBuffer(OutOutVertexToInVerticesBuffer ? *OutOutVertexToInVerticesBuffer : LocalBufferOutVertexToInVerticesBuffer)
90 Операция — TArray<TConstArrayView<FVertex>>& OutVertexToInVertices(OutOutVertexToInVertices ? *OutOutVertexToInVertices : LocalBufferOutVertexToInVertices)
92 Операция — TArray<FVertex>& InVertexToOutVertex(OutInVertexToOutVertex ? *OutInVertexToOutVertex : LocalBufferInVertexToOutVertex)
96 Объявляет — int32 NumVertices = Graph.Num();
97 Операция — enum class EVisitStatus : uint8 { NotVisited, InProgress, Visited, }
103 Операция — struct FVisitData { FVertex Vertex; int32 NextEdge; }
109 Объявляет — TArray<FVertex> DFSOutFirstToLast;
110 Объявляет — bool bHasCycle = false;
111 Объявляет — TArray<FVisitData> Stack;
112 Вызывает Stack.Reserve(NumVertices)
113 Объявляет — int32 NumEdges = 0;
118 Объявляет — TArray<EVisitStatus> VisitStatus;
119 Вызывает Stack.Reset()
120 Вызывает VisitStatus.SetNumUninitialized(NumVertices)
121 Вызывает DFSOutFirstToLast.Reserve(NumVertices)
123 Цикл — for (FVertex Vertex = 0; Vertex < NumVertices; ++Vertex)
125   Записывает в VisitStatus[Vertex] значение EVisitStatus::NotVisited
127 Цикл — for (FVertex Root = 0; Root < NumVertices; ++Root)
129   Если (VisitStatus[Root] != EVisitStatus::NotVisited)
131     Переходит к следующей итерации — continue;
133   Записывает в VisitStatus[Root] значение EVisitStatus::InProgress
134   Вызывает Stack.Add({ Root, 0 })
135   Цикл с условием — while (!Stack.IsEmpty())
137     Объявляет — FVisitData& VisitData = Stack.Last();
138     Объявляет — FVertex Vertex = VisitData.Vertex;
139     Объявляет — TConstArrayView<FVertex> Edges = Graph[Vertex];
140     Объявляет — bool bPushed = false;
141     Цикл с условием — while (VisitData.NextEdge < Edges.Num())
143       Объявляет — FVertex EdgeVertex = Edges[VisitData.NextEdge++];
144       Объявляет — EVisitStatus& EdgeVisitStatus = VisitStatus[EdgeVertex];
145       Если (EdgeVisitStatus == EVisitStatus::Visited)
148       Иначе
148         Если (EdgeVisitStatus == EVisitStatus::NotVisited)
150           Записывает в EdgeVisitStatus значение EVisitStatus::InProgress
151           Вызывает Stack.Add({ EdgeVertex, 0 })
152           Записывает в bPushed значение true
153           Выходит из ближайшего цикла или switch — break;
155         Иначе
158           Если (EdgeVertex != Vertex)
160             Записывает в bHasCycle значение true
164     Если (!bPushed)
166       Обновляет NumEdges операцией += с Edges.Num()
167       Вызывает DFSOutFirstToLast.Add(Vertex)
168       Записывает в VisitStatus[Vertex] значение EVisitStatus::Visited
169       Вызывает Stack.Pop()
176 Объявляет — bool bShrink = EnumHasAnyFlags(Options, EConvertToGraphOptions::Shrink);
177 Если (bHasCycle || OutOutVertexToInVertices || OutInVertexToOutVertex)
179   Если (bShrink)
181     Вызывает OutVertexToInVertices.Empty(NumVertices)
182     Вызывает OutVertsBuffer.Empty(NumVertices)
184   Иначе
186     Вызывает OutVertexToInVertices.Reset(NumVertices)
187     Вызывает OutVertsBuffer.Reset(NumVertices)
192 Если (!bHasCycle)
194   Вызывает OutGraphBuffer.Reset()
195   Вызывает OutGraph.Reset()
196   Если (OutOutVertexToInVertices || OutInVertexToOutVertex)
198     Если (bShrink)
200       Вызывает InVertexToOutVertex.Empty(NumVertices)
202     Иначе
204       Вызывает InVertexToOutVertex.Reset(NumVertices)
208     Вызывает OutVertexToInVertices.SetNum(NumVertices, EAllowShrinking::No)
209     Вызывает OutVertsBuffer.SetNum(NumVertices, EAllowShrinking::No)
210     Вызывает InVertexToOutVertex.SetNum(NumVertices, EAllowShrinking::No)
211     Цикл — for (FVertex OutVertex = 0; OutVertex < NumVertices; ++OutVertex)
213       Объявляет — FVertex InVertex = DFSOutFirstToLast[NumVertices - 1 - OutVertex];
214       Записывает в OutVertsBuffer[OutVertex] значение InVertex
215       Записывает в OutVertexToInVertices[OutVertex] значение TConstArrayView<FVertex>(OutVertsBuffer.GetData() + OutVertex, 1)
216       Записывает в InVertexToOutVertex[InVertex] значение OutVertex
219   Возвращает false
223 Объявляет — TArray64<FVertex> ReferenceGraphBuffer;
224 Объявляет — TArray<TConstArrayView<FVertex>> ReferenceGraph;
225 Вызывает ConstructTransposeGraph(Graph, ReferenceGraphBuffer, ReferenceGraph)
227 Объявляет — TBitArray<> Assigned;
234 Вызывает Stack.Reset()
235 Вызывает Assigned.Init(false, NumVertices)
236 Объявляет — FVertex* OutVertsData = OutVertsBuffer.GetData();
238 Цикл — for (int32 IndexOfRoot = NumVertices - 1; IndexOfRoot >= 0; --IndexOfRoot)
240   Объявляет — FVertex Root = DFSOutFirstToLast[IndexOfRoot];
241   Если (Assigned[Root])
243     Переходит к следующей итерации — continue;
245   Записывает в Assigned[Root] значение true
246   Объявляет — int64 InitialOffset = OutVertsBuffer.Num();
247   Вызывает OutVertsBuffer.Add(Root)
248   Вызывает Stack.Add({ Root, 0 })
249   Цикл с условием — while (!Stack.IsEmpty())
251     Объявляет — FVisitData& VisitData = Stack.Last();
252     Объявляет — TConstArrayView<FVertex> Edges = ReferenceGraph[VisitData.Vertex];
253     Объявляет — bool bPushed = false;
254     Цикл с условием — while (VisitData.NextEdge < Edges.Num())
256       Объявляет — FVertex EdgeVertex = Edges[VisitData.NextEdge++];
257       Если (Assigned[EdgeVertex])
260       Иначе
262         Записывает в Assigned[EdgeVertex] значение true
263         Вызывает OutVertsBuffer.Add(EdgeVertex)
264         Вызывает Stack.Add({ EdgeVertex, 0 })
265         Записывает в bPushed значение true
266         Выходит из ближайшего цикла или switch — break;
269     Если (!bPushed)
271       Вызывает Stack.Pop()
274   Вызывает OutVertexToInVertices.Emplace(OutVertsData + InitialOffset, OutVertsBuffer.Num() - InitialOffset)
277 Вызывает check(OutVertsBuffer.GetData() == OutVertsData)
279 Объявляет — int32 NumOutVertices = OutVertexToInVertices.Num();
282 Если (bShrink)
285   Если (OutOutVertexToInVertices)
287     Объявляет — TArray64<FVertex> CopyBuffer = OutVertsBuffer;
288     Объявляет — FVertex* OutVertsData = OutVertsBuffer.GetData();
289     Объявляет — FVertex* CopyData = CopyBuffer.GetData();
290     Вызывает OutVertexToInVertices.Shrink()
291     Перебор — for (TConstArrayView<FVertex>& InVertices : OutVertexToInVertices)
293       Записывает в InVertices значение TConstArrayView<FVertex>(CopyData + (InVertices.GetData() - OutVertsData), InVertices.Num())
295     Записывает в OutVertsBuffer значение MoveTemp(CopyBuffer)
297   Вызывает InVertexToOutVertex.Empty(NumVertices)
298   Вызывает OutGraph.Empty(NumOutVertices)
300 Иначе
302   Вызывает InVertexToOutVertex.Reset(NumVertices)
303   Вызывает OutGraph.Reset(NumOutVertices)
306 Вызывает OutGraphBuffer.Reset(NumEdges)
309 Вызывает InVertexToOutVertex.SetNumUninitialized(NumVertices)
310 Цикл — for (FVertex OutVertex = 0; OutVertex < NumOutVertices; ++OutVertex)
312   Перебор — for (FVertex InVertex : OutVertexToInVertices[OutVertex])
314     Записывает в InVertexToOutVertex[InVertex] значение OutVertex
321 Вызывает Assigned.SetRange(0, NumVertices, false)
322 Объявляет — FVertex* OutGraphData = OutGraphBuffer.GetData();
323 Цикл — for (FVertex OutVertex = 0; OutVertex < NumOutVertices; ++OutVertex)
326   Объявляет — int64 InitialOffset = OutGraphBuffer.Num();
327   Перебор — for (FVertex InVertex : OutVertexToInVertices[OutVertex])
329     Перебор — for (FVertex SourceEdgeVertex : Graph[InVertex])
331       Объявляет — FVertex OutEdgeVertex = InVertexToOutVertex[SourceEdgeVertex];
332       Если (!Assigned[OutEdgeVertex])
334         Записывает в Assigned[OutEdgeVertex] значение true
335         Вызывает OutGraphBuffer.Add(OutEdgeVertex)
340   Объявляет — TConstArrayView<FVertex>& OutEdges = OutGraph.Emplace_GetRef(OutGraphData + InitialOffset, OutGraphBuffer.Num() - InitialOffset);
344   Перебор — for (FVertex OutEdgeVertex : OutEdges)
346     Записывает в Assigned[OutEdgeVertex] значение false
350 Вызывает check(OutGraphBuffer.GetData() == OutGraphData)
353 Если (bShrink)
355   Объявляет — TArray64<FVertex> CopyBuffer = OutGraphBuffer;
356   Объявляет — FVertex* CopyData = CopyBuffer.GetData();
357   Перебор — for (TConstArrayView<FVertex>& Edges : OutGraph)
359     Записывает в Edges значение TConstArrayView<FVertex>(CopyData + (Edges.GetData() - OutGraphData), Edges.Num())
361   Записывает в OutGraphBuffer значение MoveTemp(CopyBuffer)
362   Вызывает check(OutGraphBuffer.GetData() == CopyData)
365 Возвращает true
```

<a id="sym-1119019"></a>

## Algo::Graph::ConstructPartialTransposeGraph

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphConvert.cpp, строка 368 · function

```
void Algo::Graph::ConstructPartialTransposeGraph(TConstArrayView<TConstArrayView<FVertex>> Graph,TArrayView<FVertex> InVertices,int64 MaxOutGraphEdges,TArray64<FVertex> & OutTransposeGraphBuffer,TArray<TConstArrayView<FVertex>> & OutTransposeGraph,TArray<FVertex> & OutInVerticesInOutGraph)
```

AST · строки 368–400

```
373 Вызывает OutInVerticesInOutGraph.Reset(InVertices.Num())
374 Вызывает Algo::Sort(InVertices, [Graph](FVertex A, FVertex B)\ { int32 NumA = Graph[A].Num(); int32 NumB = Graph[B].Num(); return NumA > NumB || (NumA == NumB && A < B); })
381 Объявляет — int32 NumVertices = Graph.Num();
382 Объявляет — TArray<TArray<FVertex>> TransposeGraph;
383 Вызывает TransposeGraph.SetNum(NumVertices)
384 Объявляет — int32 NumEdges = 0;
385 Перебор — for (FVertex InVertex : InVertices)
387   Обновляет NumEdges операцией += с Graph[InVertex].Num()
388   Если (NumEdges > MaxOutGraphEdges)
390     Обновляет NumEdges операцией -= с Graph[InVertex].Num()
391     Выходит из ближайшего цикла или switch — break;
393   Вызывает OutInVerticesInOutGraph.Add(InVertex)
394   Перебор — for (FVertex TargetVertex : Graph[InVertex])
396     Вызывает TransposeGraph[TargetVertex].Add(InVertex)
399 Вызывает ConvertToSingleBufferGraph(TransposeGraph, OutTransposeGraphBuffer, OutTransposeGraph)
```

<a id="sym-1119020"></a>

## Algo::Graph::ConstructPartialTransposeGraph::__anonb625162c0102

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphConvert.cpp, строка 375 · function

```
Algo::Graph::ConstructPartialTransposeGraph::__anonb625162c0102(FVertex A, FVertex B)
```

Лямбда AST · строки 375–379

```
374 Захват лямбды — [Graph]
376 Объявляет — int32 NumA = Graph[A].Num();
377 Объявляет — int32 NumB = Graph[B].Num();
378 Возвращает NumA > NumB || (NumA == NumB && A < B)
```

<a id="sym-1119021"></a>

## FCondensationGraphTest::RunTest

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphConvert.cpp, строка 407 · function

```
bool FCondensationGraphTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 407–876

```
409 Объявляет — using namespace Algo::Graph;
411 Объявляет — TArray<TArray<FVertex>> Buffer;
412 Объявляет — TArray<TConstArrayView<FVertex>> Graph;
413 Объявляет — TArray64<FVertex> CondensationBuffer;
414 Объявляет — TArray<TConstArrayView<FVertex>> CondensationGraph;
415 Объявляет — TArray64<FVertex> OutVertexToInVerticesBuffer;
416 Объявляет — TArray<TConstArrayView<FVertex>> OutVertexToInVertices;
417 Объявляет — TArray<FVertex> InVertexToOutVertex;
418 Объявляет — TArray64<TArray<FVertex>> ExpectedOutVertexToInVertices;
419 Объявляет — TArray<FVertex> ExpectedInVertexToOutVertex;
420 Объявляет — TArray<FVertex> ActualInVertexToOutVertex;
421 Объявляет — TArray<FVertex> ExpectedComponentVerticesScratch;
422 Объявляет — TArray<FVertex> ActualComponentVerticesScratch;
423 Объявляет — TArray<FVertex> ExpectedOutEdges;
424 Объявляет — TArray<FVertex> ActualOutEdges;
425 Объявляет — TArray<FVertex> Reachable;
426 Объявляет — TBitArray<> Assigned;
428 Объявляет — auto AddVertex = [&Buffer, &Graph](FVertex Vertex, TConstArrayView<FVertex> Edges) { if (Graph.Num() <= Vertex) { Graph.SetNum(Vertex + 1); Buffer.SetNum(Vertex + 1); } Buffer[Vertex] = Edges; Graph[Vertex] = Buffer[Vertex]; };
438 Объявляет — auto AddExpectedComponent = [&ExpectedOutVertexToInVertices](TConstArrayView<FVertex> InputVertices) { ExpectedOutVertexToInVertices.Emplace_GetRef().Append(InputVertices); };
442 Объявляет — auto Clear = [&Buffer, &Graph, &ExpectedOutVertexToInVertices]() { Buffer.Reset(); Graph.Reset(); ExpectedOutVertexToInVertices.Reset(); };
448 Объявляет — auto WriteArrayToString = [](TConstArrayView<FVertex> A) { TStringBuilder<256> Writer; Writer << TEXT("["); Writer.Join(A, TEXT(',')); Writer << TEXT("]"); return FString(Writer); };
456 Объявляет — auto ConfirmResults = [this, &Graph, &CondensationBuffer, &CondensationGraph, &OutVertexToInVerticesBuffer, &OutVertexToInVertices, &InVertexToOutVertex , &ExpectedOutVertexToInVertices, &ExpectedInVertexToOutVertex, &Assigned, &ActualInVertexToOutVertex, &ExpectedComponentVerticesScratch, &ActualComponentVerticesScratch, &WriteArrayToString, &ExpectedOutEdges, &ActualOutEdges, &Reachable] (const TCHAR* TestCaseName) { bool bResult = TryConstructCondensationGraph(Graph, CondensationBuffer, CondensationGraph, &OutVertexToInVerticesBuffer, &OutVertexToInVertices, &InVertexToOutVertex, EConvertToGraphOptions::Shrink); bool bExpectedResult = !ExpectedOutVertexToInVertices.IsEmpty(); if (bResult != bExpectedResult) { AddError(FString::Printf(TEXT("Failed for case \"%s\": expected ConstructCondensationGraph to return %s but it returned %s."), TestCaseName, bExpectedResult ? TEXT("true") : TEXT("false"), bResult ? TEXT("true") : TEXT("false"))); return; } int32 NumVertices = Graph.Num(); int32 NumOutVertices = CondensationGraph.Num(); Assigned.SetNumUninitialized(NumVertices); // Verify InVertexToOutVertex and OutVertexToInVertices match, cover all vertices, and do not put the same // invertex into two outvertices ActualInVertexToOutVertex.SetNumUninitialized(NumVertices, EAllowShrinking::No); Assigned.SetRange(0, NumVertices, false); int32 ComponentIndex = 0; for (TConstArrayView<FVertex> ActualComponentVertices : OutVertexToInVertices) { for (FVertex InVertex : ActualComponentVertices) { if (Assigned[InVertex]) { AddError(FString::Printf(TEXT("Failed for case \"%s\": OutVertexToInVertices has the same invertex %d in both outvertex %d and outvertex %d."), TestCaseName, (int32)InVertex, (int32)ActualInVertexToOutVertex[InVertex], (int32)ComponentIndex)); return; } Assigned[InVertex] = true; ActualInVertexToOutVertex[InVertex] = ComponentIndex; } ++ComponentIndex; } for (FVertex InVertex = 0; InVertex < NumVertices; ++InVertex) { if (!Assigned[InVertex]) { AddError(FString::Printf(TEXT("Failed for case \"%s\": OutVertexToInVertices is missing invertex %d; it did not assign that vertex to any outvertex."), TestCaseName, (int32) InVertex)); return; } if (ActualInVertexToOutVertex[InVertex] != InVertexToOutVertex[InVertex]) { AddError(FString::Printf(TEXT("Failed for case \"%s\": OutVertexToInVertices has outvertex %d <- invertex %d, but InVertexToOutVertex has invertex %d -> outvertex %d."), TestCaseName, (int32)ActualInVertexToOutVertex[InVertex], (int32)InVertex, (int32)InVertex, (int32)InVertexToOutVertex[InVertex])); } } // Finish the construction of ExpectedOutVertexToInVertices; it has the contract that any unmentioned vertex is in a // component by itself. Also construct its inverse - ExpectedInVertexToOutVertex. ExpectedInVertexToOutVertex.SetNumUninitialized(NumVertices, EAllowShrinking::No); Assigned.SetRange(0, NumVertices, false); ComponentIndex = 0; for (TArray<FVertex>& ExpectedComponentVertices : ExpectedOutVertexToInVertices) { for (FVertex InVertex : ExpectedComponentVertices) { Assigned[InVertex] = true; ExpectedInVertexToOutVertex[InVertex] = ComponentIndex; } ++ComponentIndex; } for (FVertex InVertex = 0; InVertex < NumVertices; ++InVertex) { if (!Assigned[InVertex]) { ExpectedInVertexToOutVertex[InVertex] = ComponentIndex++; ExpectedOutVertexToInVertices.Add({ InVertex }); } } // Verify that the actual components place every InVertex in a component with the same list of Inputvertices // as the expected components Assigned.SetRange(0, NumVertices, false); for (FVertex InVertex = 0; InVertex < NumVertices; ++InVertex) { if (Assigned[InVertex]) { continue; } FVertex ExpectedOutVertex = ExpectedInVertexToOutVertex[InVertex]; FVertex ActualOutVertex = ActualInVertexToOutVertex[InVertex]; ExpectedComponentVerticesScratch.Reset(); ExpectedComponentVerticesScratch.Append(ExpectedOutVertexToInVertices[ExpectedOutVertex]); ActualComponentVerticesScratch.Reset(); ActualComponentVerticesScratch.Append(OutVertexToInVertices[ActualOutVertex]); Algo::Sort(ExpectedComponentVerticesScratch); Algo::Sort(ActualComponentVerticesScratch); if (!Algo::Compare(ExpectedComponentVerticesScratch, ActualComponentVerticesScratch)) { AddError(FString::Printf(TEXT("Failed for case \"%s\": Input vertex %d was placed into a component with invertices %s, but it was expected in a component with invertices %s."), TestCaseName, (int32)InVertex, *WriteArrayToString(ActualComponentVerticesScratch), *WriteArrayToString(ExpectedComponentVerticesScratch))); return; } } // Verify that every edge in the input graph is a component edge in the output graph, or is inside the component if (bResult) { for (FVertex InSourceVertex = 0; InSourceVertex < NumVertices; ++InSourceVertex) { FVertex OutSourceVertex = ActualInVertexToOutVertex[InSourceVertex]; for (FVertex InEdgeVertex : Graph[InSourceVertex]) { FVertex ExpectedOutEdgeVertex = ActualInVertexToOutVertex[InEdgeVertex]; if (ExpectedOutEdgeVertex == OutSourceVertex) { continue; } if (!CondensationGraph[OutSourceVertex].Contains(ExpectedOutEdgeVertex)) { AddError(FString::Printf(TEXT("Failed for case \"%s\": Missing edge in the condensation graph: ") TEXT("expected edge from vertex %d in component %d to vertex %d in component %d, but this edge is missing."), TestCaseName, (int32)InSourceVertex, (int32)OutSourceVertex, (int32)InEdgeVertex, (int32)ExpectedOutEdgeVertex)); return; } } } // Verify that no component edge exists in the output graph unless there is a witness edge for it in the input graph // Create the expected edges of the condensationgraph by converting each source vertex edge vertex into the condensation // edge vertex and unioning all transformed edge vertices of all source vertices for the condensation root vertex for (FVertex OutVertex = 0; OutVertex < NumOutVertices; ++OutVertex) { Assigned.SetRange(0, NumOutVertices, false); ExpectedOutEdges.Reset(); for (FVertex InVertex : OutVertexToInVertices[OutVertex]) { for (FVertex SourceEdgeVertex : Graph[InVertex]) { FVertex OutEdgeVertex = ActualInVertexToOutVertex[SourceEdgeVertex]; if (!Assigned[OutEdgeVertex]) { Assigned[OutEdgeVertex] = true; ExpectedOutEdges.Add(OutEdgeVertex); } } } ActualOutEdges.Reset(); ActualOutEdges.Append(CondensationGraph[OutVertex]); Algo::Sort(ExpectedOutEdges); Algo::Sort(ActualOutEdges); if (!Algo::Compare(ActualOutEdges, ExpectedOutEdges)) { AddError(FString::Printf(TEXT("Failed for case \"%s\": Expected component %d to have edges %s, but it had %s."), TestCaseName, (int32)OutVertex, *WriteArrayToString(ActualOutEdges), *WriteArrayToString(ExpectedOutEdges))); return; } } // Verify the output is sorted from root to leaf for (FVertex Root = 0; Root < NumOutVertices; ++Root) { Assigned.SetRange(0, NumOutVertices, false); Reachable.Reset(NumOutVertices); Assigned[Root] = true; Reachable.Add(Root); int32 NextIndex = 0; while (NextIndex < Reachable.Num()) { FVertex Vertex = Reachable.Pop(EAllowShrinking::No); for (FVertex EdgeVertex : CondensationGraph[Vertex]) { if (!Assigned[EdgeVertex]) { Assigned[EdgeVertex] = true; Reachable.Add(EdgeVertex); } } } for (FVertex ReachableVertex : Reachable) //-V1078 { if (ReachableVertex < Root) { AddError(FString::Printf(TEXT("Failed for case \"%s\": Expected outgraph to be topologically sorted from root to leaf, but vertex %d is reachable from vertex %d."), TestCaseName, (int32)ReachableVertex, (int32)Root)); return; } } } } else // !if (bResult) { // Should have cleared the graph arguments if (!CondensationGraph.IsEmpty() || !CondensationBuffer.IsEmpty()) { AddError(FString::Printf(TEXT("Failed for case \"%s\": Expected outgraph to be cleared since result was false, but it is non-empty."), TestCaseName)); return; } } };
664 Вызывает Clear()
665 Вызывает AddVertex(0, { })
666 Вызывает AddVertex(1, { 0 })
667 Вызывает AddVertex(2, { 1 })
668 Вызывает ConfirmResults(TEXT("Each node depends on the previous one"))
671 Вызывает Clear()
672 Вызывает AddVertex(0, { 1 })
673 Вызывает AddVertex(1, { 2 })
674 Вызывает AddVertex(2, { })
675 Вызывает ConfirmResults(TEXT("Each node depends on the next one"))
678 Вызывает Clear()
679 Вызывает AddVertex(0, { 0 })
680 Вызывает AddVertex(1, { 0,1 })
681 Вызывает AddVertex(2, { 1,2 })
682 Вызывает ConfirmResults(TEXT("SelfReferences"))
696 Вызывает Clear()
697 Вызывает AddVertex(6, { 5,7 })
698 Вызывает AddVertex(5, { 0,1 })
699 Вызывает AddVertex(7, { 8 })
700 Вызывает AddVertex(0, { 3 })
701 Вызывает AddVertex(1, { 3,4 })
702 Вызывает AddVertex(8, { 9 })
703 Вызывает AddVertex(3, { 2 })
704 Вызывает AddVertex(4, { 9 })
705 Вызывает AddVertex(9, { 2 })
706 Вызывает AddVertex(2, { })
707 Вызывает ConfirmResults(TEXT("SketchedOutExample1"))
710 Вызывает Clear()
711 Вызывает AddVertex(0, { 0,1 })
712 Вызывает AddVertex(1, { 0,1 })
713 Вызывает AddExpectedComponent({ 0, 1 })
714 Вызывает ConfirmResults(TEXT("Simple cycle"))
717 Вызывает Clear()
718 Вызывает AddVertex(0, { 1 })
719 Вызывает AddVertex(1, { 0,1,2 })
720 Вызывает AddVertex(2, { 2,0 })
721 Вызывает AddExpectedComponent({ 0, 1, 2 })
722 Вызывает ConfirmResults(TEXT("Short cycle in a long cycle"))
725 Вызывает Clear()
726 Вызывает AddVertex(0, { 1 })
727 Вызывает AddVertex(1, { 0,2 })
728 Вызывает AddVertex(2, { 3 })
729 Вызывает AddVertex(3, { })
730 Вызывает AddExpectedComponent({ 0, 1 })
731 Вызывает ConfirmResults(TEXT("Cycle in the root and with the root cycle depending on a chain of non-cycle verts"))
734 Вызывает Clear()
735 Вызывает AddVertex(0, { })
736 Вызывает AddVertex(1, { 0 })
737 Вызывает AddVertex(2, { 1,3 })
738 Вызывает AddVertex(3, { 2 })
739 Вызывает AddExpectedComponent({ 2, 3 })
740 Вызывает ConfirmResults(TEXT("Cycle in the root and with the root cycle depending on a chain of non-cycle verts, submitted in reverse"))
743 Вызывает Clear()
744 Вызывает AddVertex(0, { 1 })
745 Вызывает AddVertex(1, { 2 })
746 Вызывает AddVertex(2, { 3 })
747 Вызывает AddVertex(3, { 2 })
748 Вызывает AddExpectedComponent({ 2,3 })
749 Вызывает ConfirmResults(TEXT("Cycle at a leaf and a chain from the root depending on that cycle"))
752 Вызывает Clear()
753 Вызывает AddVertex(0, { 1 })
754 Вызывает AddVertex(1, { 0 })
755 Вызывает AddVertex(2, { 1 })
756 Вызывает AddVertex(3, { 2 })
757 Вызывает AddExpectedComponent({ 0, 1 })
758 Вызывает ConfirmResults(TEXT("Cycle in the root and with the root cycle depending on a chain of non-cycle verts"))
761 Вызывает Clear()
762 Вызывает AddVertex(0, { 1 })
763 Вызывает AddVertex(1, { 2,3 })
764 Вызывает AddVertex(2, { 1,3 })
765 Вызывает AddVertex(3, { 1,2 })
766 Вызывает AddExpectedComponent({ 1,2,3 })
767 Вызывает ConfirmResults(TEXT("Vertex dependent upon a cycle"))
774 Вызывает Clear()
775 Вызывает AddVertex(0, { 1 })
776 Вызывает AddVertex(1, { 2 })
777 Вызывает AddVertex(2, { 3,5 })
778 Вызывает AddVertex(3, { 1 })
779 Вызывает AddVertex(4, { 5 })
780 Вызывает AddVertex(5, { 6 })
781 Вызывает AddVertex(6, { 4 })
782 Вызывает AddExpectedComponent({ 1,2,3 })
783 Вызывает AddExpectedComponent({ 4,5,6 })
784 Вызывает ConfirmResults(TEXT("One cycle dependent upon another"))
793 Вызывает Clear()
794 Вызывает AddVertex(0, { 1,3 })
795 Вызывает AddVertex(1, { 2 })
796 Вызывает AddVertex(2, { 1,5 })
797 Вызывает AddVertex(3, { 4 })
798 Вызывает AddVertex(4, { 3 })
799 Вызывает AddVertex(5, { 0 })
800 Вызывает AddExpectedComponent({ 0,1,2,5 })
801 Вызывает AddExpectedComponent({ 3,4 })
802 Вызывает ConfirmResults(TEXT("MutuallyReachableSet Problem1"))
805 Вызывает Clear()
806 Объявляет — TArray<FVertex> AllButItself;
807 Объявляет — TArray<FVertex> All;
808 Цикл — for (FVertex Vertex = 0; Vertex < 6; ++Vertex)
810   Вызывает AllButItself.Add(Vertex)
811   Вызывает All.Add(Vertex)
813 Цикл — for (FVertex Vertex = 0; Vertex < 6; ++Vertex)
815   Вызывает AllButItself.Remove(Vertex)
816   Вызывает AddVertex(Vertex, AllButItself)
817   Вызывает AllButItself.Add(Vertex)
819 Вызывает AddExpectedComponent(All)
820 Вызывает ConfirmResults(TEXT("FullyConnectedGraph"))
823 Вызывает Clear()
831 Вызывает AddVertex(0, { 1,3 })
832 Вызывает AddVertex(1, { 2 })
833 Вызывает AddVertex(2, { 0 })
834 Вызывает AddVertex(3, { 4 })
835 Вызывает AddVertex(4, { 5 })
836 Вызывает AddVertex(5, { 3,8 })
837 Вызывает AddVertex(6, { 7 })
838 Вызывает AddVertex(7, { 1,8 })
839 Вызывает AddVertex(8, { 6 })
840 Вызывает AddExpectedComponent({ 0,1,2,3,4,5,6,7,8 })
841 Вызывает ConfirmResults(TEXT("Cycle of cycles"))
844 Вызывает Clear()
856 Вызывает AddVertex(0, { 1,5 })
857 Вызывает AddVertex(1, { 0,2 })
858 Вызывает AddVertex(2, { 0,6 })
859 Вызывает AddVertex(3, { 5 })
860 Вызывает AddVertex(4, { 3,5,8 })
861 Вызывает AddVertex(5, { 4 })
862 Вызывает AddVertex(6, { 7 })
863 Вызывает AddVertex(7, { 6,11 })
864 Вызывает AddVertex(8, { 9,10 })
865 Вызывает AddVertex(9, { 8,10 })
866 Вызывает AddVertex(10, { 8,9 })
867 Вызывает AddVertex(11, { })
868 Вызывает AddExpectedComponent({ 0,1,2 })
869 Вызывает AddExpectedComponent({ 3,4,5 })
870 Вызывает AddExpectedComponent({ 6,7 })
871 Вызывает AddExpectedComponent({ 8,9,10 })
872 Вызывает ConfirmResults(TEXT("Tree of cycles"))
875 Возвращает true
```

<a id="sym-1119022"></a>

## FCondensationGraphTest::RunTest::__anonb625162c0202

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphConvert.cpp, строка 429 · function

```
FCondensationGraphTest::RunTest::__anonb625162c0202(FVertex Vertex, TConstArrayView<FVertex> Edges)
```

Лямбда AST · строки 429–437

```
428 Захват лямбды — [&Buffer, &Graph]
430 Если (Graph.Num() <= Vertex)
432   Вызывает Graph.SetNum(Vertex + 1)
433   Вызывает Buffer.SetNum(Vertex + 1)
435 Записывает в Buffer[Vertex] значение Edges
436 Записывает в Graph[Vertex] значение Buffer[Vertex]
```

<a id="sym-1119023"></a>

## FCondensationGraphTest::RunTest::__anonb625162c0302

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphConvert.cpp, строка 439 · function

```
FCondensationGraphTest::RunTest::__anonb625162c0302(TConstArrayView<FVertex> InputVertices)
```

Лямбда AST · строки 439–441

```
438 Захват лямбды — [&ExpectedOutVertexToInVertices]
440 Вызывает ExpectedOutVertexToInVertices.Emplace_GetRef().Append(InputVertices)
```

<a id="sym-1119024"></a>

## FCondensationGraphTest::RunTest::__anonb625162c0402

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphConvert.cpp, строка 443 · function

```
FCondensationGraphTest::RunTest::__anonb625162c0402()
```

Лямбда AST · строки 443–447

```
442 Захват лямбды — [&Buffer, &Graph, &ExpectedOutVertexToInVertices]
444 Вызывает Buffer.Reset()
445 Вызывает Graph.Reset()
446 Вызывает ExpectedOutVertexToInVertices.Reset()
```

<a id="sym-1119025"></a>

## FCondensationGraphTest::RunTest::__anonb625162c0502

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphConvert.cpp, строка 449 · function

```
FCondensationGraphTest::RunTest::__anonb625162c0502(TConstArrayView<FVertex> A)
```

Лямбда AST · строки 449–455

```
448 Захват лямбды — []
450 Объявляет — TStringBuilder<256> Writer;
451 Операция — Writer << TEXT("[")
452 Вызывает Writer.Join(A, TEXT(','))
453 Операция — Writer << TEXT("]")
454 Возвращает FString(Writer)
```

<a id="sym-1119026"></a>

## FCondensationGraphTest::RunTest::__anonb625162c0602

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphConvert.cpp, строка 462 · function

```
FCondensationGraphTest::RunTest::__anonb625162c0602(const TCHAR* TestCaseName)
```

Лямбда AST с фрагментами · строки 462–661

```
457 Захват лямбды — [this, &Graph, &CondensationBuffer, &CondensationGraph, &OutVertexToInVerticesBuffer, &OutVertexToInVertices, &InVertexToOutVertex , &ExpectedOutVertexToInVertices, &ExpectedInVertexToOutVertex, &Assigned, &ActualInVertexToOutVertex, &ExpectedComponentVerticesScratch, &ActualComponentVerticesScratch, &WriteArrayToString, &ExpectedOutEdges, &ActualOutEdges, &Reachable]
463 Объявляет — bool bResult = TryConstructCondensationGraph(Graph, CondensationBuffer, CondensationGraph, &OutVertexToInVerticesBuffer, &OutVertexToInVertices, &InVertexToOutVertex, EConvertToGraphOptions::Shrink);
465 Объявляет — bool bExpectedResult = !ExpectedOutVertexToInVertices.IsEmpty();
466 Если (bResult != bExpectedResult)
468   Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": expected ConstructCondensationGraph to return %s but it returned %s."), TestCaseName, bExpectedResult ? TEXT("true") : TEXT("false"), bResult ? TEXT("true") : TEXT("false")))
470   Завершает вызов без значения
473 Объявляет — int32 NumVertices = Graph.Num();
474 Объявляет — int32 NumOutVertices = CondensationGraph.Num();
475 Вызывает Assigned.SetNumUninitialized(NumVertices)
479 Вызывает ActualInVertexToOutVertex.SetNumUninitialized(NumVertices, EAllowShrinking::No)
480 Вызывает Assigned.SetRange(0, NumVertices, false)
481 Объявляет — int32 ComponentIndex = 0;
482 Перебор — for (TConstArrayView<FVertex> ActualComponentVertices : OutVertexToInVertices)
484   Перебор — for (FVertex InVertex : ActualComponentVertices)
486     Если (Assigned[InVertex])
488       Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": OutVertexToInVertices has the same invertex %d in both outvertex %d and outvertex %d."), TestCaseName, (int32)InVertex, (int32)ActualInVertexToOutVertex[InVertex], (int32)ComponentIndex))
490       Завершает вызов без значения
492     Записывает в Assigned[InVertex] значение true
493     Записывает в ActualInVertexToOutVertex[InVertex] значение ComponentIndex
495   Операция — ++ComponentIndex
497 Цикл — for (FVertex InVertex = 0; InVertex < NumVertices; ++InVertex)
499   Если (!Assigned[InVertex])
501     Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": OutVertexToInVertices is missing invertex %d; it did not assign that vertex to any outvertex."), TestCaseName, (int32) InVertex))
503     Завершает вызов без значения
505   Если (ActualInVertexToOutVertex[InVertex] != InVertexToOutVertex[InVertex])
507     Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": OutVertexToInVertices has outvertex %d <- invertex %d, but InVertexToOutVertex has invertex %d -> outvertex %d."), TestCaseName, (int32)ActualInVertexToOutVertex[InVertex], (int32)InVertex, (int32)InVertex, (int32)InVertexToOutVertex[InVertex]))
515 Вызывает ExpectedInVertexToOutVertex.SetNumUninitialized(NumVertices, EAllowShrinking::No)
516 Вызывает Assigned.SetRange(0, NumVertices, false)
517 Записывает в ComponentIndex значение 0
518 Перебор — for (TArray<FVertex>& ExpectedComponentVertices : ExpectedOutVertexToInVertices)
520   Перебор — for (FVertex InVertex : ExpectedComponentVertices)
522     Записывает в Assigned[InVertex] значение true
523     Записывает в ExpectedInVertexToOutVertex[InVertex] значение ComponentIndex
525   Операция — ++ComponentIndex
527 Цикл — for (FVertex InVertex = 0; InVertex < NumVertices; ++InVertex)
529   Если (!Assigned[InVertex])
531     Записывает в ExpectedInVertexToOutVertex[InVertex] значение ComponentIndex++
532     Вызывает ExpectedOutVertexToInVertices.Add({ InVertex })
538 Вызывает Assigned.SetRange(0, NumVertices, false)
539 Цикл — for (FVertex InVertex = 0; InVertex < NumVertices; ++InVertex)
541   Если (Assigned[InVertex])
543     Переходит к следующей итерации — continue;
545   Объявляет — FVertex ExpectedOutVertex = ExpectedInVertexToOutVertex[InVertex];
546   Объявляет — FVertex ActualOutVertex = ActualInVertexToOutVertex[InVertex];
547   Вызывает ExpectedComponentVerticesScratch.Reset()
548   Вызывает ExpectedComponentVerticesScratch.Append(ExpectedOutVertexToInVertices[ExpectedOutVertex])
549   Вызывает ActualComponentVerticesScratch.Reset()
550   Вызывает ActualComponentVerticesScratch.Append(OutVertexToInVertices[ActualOutVertex])
551   Вызывает Algo::Sort(ExpectedComponentVerticesScratch)
552   Вызывает Algo::Sort(ActualComponentVerticesScratch)
553   Если (!Algo::Compare(ExpectedComponentVerticesScratch, ActualComponentVerticesScratch))
555     Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": Input vertex %d was placed into a component with invertices %s, but it was expected in a component with invertices %s."), TestCaseName, (int32)InVertex, *WriteArrayToString(ActualComponentVerticesScratch), *WriteArrayToString(ExpectedComponentVerticesScratch)))
558     Завершает вызов без значения
563 Если (bResult)
565   Цикл — for (FVertex InSourceVertex = 0; InSourceVertex < NumVertices; ++InSourceVertex)
567     Объявляет — FVertex OutSourceVertex = ActualInVertexToOutVertex[InSourceVertex];
568     Перебор — for (FVertex InEdgeVertex : Graph[InSourceVertex])
570       Объявляет — FVertex ExpectedOutEdgeVertex = ActualInVertexToOutVertex[InEdgeVertex];
571       Если (ExpectedOutEdgeVertex == OutSourceVertex)
573         Переходит к следующей итерации — continue;
575       Если (!CondensationGraph[OutSourceVertex].Contains(ExpectedOutEdgeVertex))
577         Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": Missing edge in the condensation graph: ") TEXT("expected edge from vertex %d in component %d to vertex %d in component %d, but this edge is missing."), TestCaseName, (int32)InSourceVertex, (int32)OutSourceVertex, (int32)InEdgeVertex, (int32)ExpectedOutEdgeVertex))
581         Завершает вызов без значения
589   Цикл — for (FVertex OutVertex = 0; OutVertex < NumOutVertices; ++OutVertex)
591     Вызывает Assigned.SetRange(0, NumOutVertices, false)
592     Вызывает ExpectedOutEdges.Reset()
594     Перебор — for (FVertex InVertex : OutVertexToInVertices[OutVertex])
596       Перебор — for (FVertex SourceEdgeVertex : Graph[InVertex])
598         Объявляет — FVertex OutEdgeVertex = ActualInVertexToOutVertex[SourceEdgeVertex];
599         Если (!Assigned[OutEdgeVertex])
601           Записывает в Assigned[OutEdgeVertex] значение true
602           Вызывает ExpectedOutEdges.Add(OutEdgeVertex)
607     Вызывает ActualOutEdges.Reset()
608     Вызывает ActualOutEdges.Append(CondensationGraph[OutVertex])
609     Вызывает Algo::Sort(ExpectedOutEdges)
610     Вызывает Algo::Sort(ActualOutEdges)
611     Если (!Algo::Compare(ActualOutEdges, ExpectedOutEdges))
613       Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": Expected component %d to have edges %s, but it had %s."), TestCaseName, (int32)OutVertex, *WriteArrayToString(ActualOutEdges), *WriteArrayToString(ExpectedOutEdges)))
616       Завершает вызов без значения
621   Цикл — for (FVertex Root = 0; Root < NumOutVertices; ++Root)
623     Вызывает Assigned.SetRange(0, NumOutVertices, false)
624     Вызывает Reachable.Reset(NumOutVertices)
625     Записывает в Assigned[Root] значение true
626     Вызывает Reachable.Add(Root)
627     Объявляет — int32 NextIndex = 0;
628     Цикл с условием — while (NextIndex < Reachable.Num())
630       Объявляет — FVertex Vertex = Reachable.Pop(EAllowShrinking::No);
631       Перебор — for (FVertex EdgeVertex : CondensationGraph[Vertex])
633         Если (!Assigned[EdgeVertex])
635           Записывает в Assigned[EdgeVertex] значение true
636           Вызывает Reachable.Add(EdgeVertex)
640     Перебор — for (FVertex ReachableVertex : Reachable) //-V1078
642       Если (ReachableVertex < Root)
644         Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": Expected outgraph to be topologically sorted from root to leaf, but vertex %d is reachable from vertex %d."), TestCaseName, (int32)ReachableVertex, (int32)Root))
646         Завершает вызов без значения
651 Иначе
654   Если (!CondensationGraph.IsEmpty() || !CondensationBuffer.IsEmpty())
656     Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": Expected outgraph to be cleared since result was false, but it is non-empty."), TestCaseName))
658     Завершает вызов без значения
```

<a id="sym-1119027"></a>

## Algo::Graph::ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphConvert.h, строка 31 · prototype

```
Algo::Graph::ENUM_CLASS_FLAGS(EConvertToGraphOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1119028"></a>

## Algo::Graph::ConvertToGraph

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphConvert.h, строка 57 · function

```
void Algo::Graph::ConvertToGraph(const RangeType & UniqueKeys,GetKeyEdgesType GetKeyEdges,TArray64<FVertex> & OutGraphBuffer,TArray<TConstArrayView<FVertex>> & OutGraph,EConvertToGraphOptions Options=EConvertToGraphOptions::None)
```

AST · строки 57–130

```
61 Операция — using KeyType = TElementType_T<RangeType>;
64 Объявляет — int32 NumVertices = GetNum(UniqueKeys);
65 Объявляет — TMap<KeyType, FVertex> VertexOfKey;
66 Вызывает VertexOfKey.Reserve(NumVertices)
67 Объявляет — FVertex Vertex = 0;
68 Перебор — for (const KeyType& Key : UniqueKeys)
70   Объявляет — FVertex& ExistingHandle = VertexOfKey.FindOrAdd(Key, InvalidVertex);
71   Вызывает check(ExistingHandle == InvalidVertex)
72   Если (ExistingHandle == InvalidVertex)
74     Записывает в ExistingHandle значение Vertex++
78 Объявляет — TArray<TPair<int64, int32>> EdgeOffsets;
79 Вызывает EdgeOffsets.Reserve(NumVertices)
80 Вызывает OutGraphBuffer.Reset()
83 Записывает в Vertex значение 0
84 Перебор — for (const KeyType& Element : UniqueKeys)
86   Объявляет — int64 InitialOffset = OutGraphBuffer.Num();
87   Перебор — for (const KeyType& Dependency : Invoke(GetKeyEdges, Element))
89     Объявляет — FVertex* TargetVertex = VertexOfKey.Find(Dependency);
90     Если (!TargetVertex)
92       Переходит к следующей итерации — continue;
96     Если (*TargetVertex == Vertex)
98       Переходит к следующей итерации — continue;
100     Вызывает OutGraphBuffer.Add(*TargetVertex)
104   Объявляет — TArrayView<FVertex> VertexEdges = TArrayView<FVertex>(OutGraphBuffer).Mid(InitialOffset);
105   Вызывает Algo::Sort(VertexEdges)
108   Записывает в VertexEdges значение VertexEdges.Left(Algo::Unique(VertexEdges))
109   Вызывает OutGraphBuffer.SetNum(InitialOffset + VertexEdges.Num(), EAllowShrinking::No)
112   Вызывает EdgeOffsets.Emplace(InitialOffset, VertexEdges.Num())
113   Операция — ++Vertex
115 Если (EnumHasAnyFlags(Options, EConvertToGraphOptions::Shrink))
117   Вызывает OutGraphBuffer.Shrink()
118   Вызывает OutGraph.Empty(NumVertices)
120 Иначе
122   Вызывает OutGraph.Reset(NumVertices)
126 Перебор — for (const TPair<int64, int32>& EdgeOffset : EdgeOffsets)
128   Вызывает OutGraph.Add(TConstArrayView<FVertex>(OutGraphBuffer.GetData() + EdgeOffset.Key, EdgeOffset.Value))
```

<a id="sym-1119029"></a>

## Algo::Graph::ConvertToSingleBufferGraph

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphConvert.h, строка 148 · function

```
void Algo::Graph::ConvertToSingleBufferGraph(RangeType && Graph,TArray64<FVertex> & OutGraphBuffer,TArray<TConstArrayView<FVertex>> & OutGraph,ProjectionType Proj,EConvertToGraphOptions Options=EConvertToGraphOptions::None)
```

AST · строки 148–182

```
152 Операция — typedef TElementType_T<RangeType> InEdgeRangeType;
153 Операция — typedef decltype(Proj(std::declval<const InEdgeRangeType&>())) ProjectedEdgeRangeType;
155 Объявляет — int32 NumVertices = Graph.Num();
156 Объявляет — int64 NumEdges = 0;
157 Перебор — for (const InEdgeRangeType& VertexEdges : Graph)
159   Обновляет NumEdges операцией += с GetNum(Proj(VertexEdges))
162 Если (EnumHasAnyFlags(Options, EConvertToGraphOptions::Shrink))
164   Вызывает OutGraphBuffer.Empty(NumEdges)
165   Вызывает OutGraph.Empty(NumVertices)
167 Иначе
169   Вызывает OutGraphBuffer.Reset(NumEdges)
170   Вызывает OutGraph.Reset(NumVertices)
173 Объявляет — FVertex* OutBufferData = OutGraphBuffer.GetData();
174 Перебор — for (const InEdgeRangeType& InVertexEdges : Graph)
176   Объявляет — ProjectedEdgeRangeType VertexEdges = Proj(InVertexEdges);
177   Объявляет — int32 NumVertexEdges = GetNum(VertexEdges);
178   Вызывает OutGraph.Emplace(OutBufferData + OutGraphBuffer.Num(), NumVertexEdges)
179   Вызывает OutGraphBuffer.Append(GetData(VertexEdges), NumVertexEdges)
181 Вызывает check(OutGraphBuffer.GetData() == OutBufferData)
```

<a id="sym-1119030"></a>

## Algo::Graph::ConvertToSingleBufferGraph

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphConvert.h, строка 197 · function

```
void Algo::Graph::ConvertToSingleBufferGraph(RangeType Graph,TArray64<FVertex> & OutBuffer,TArray<TConstArrayView<FVertex>> & OutGraph,EConvertToGraphOptions Options=EConvertToGraphOptions::None)
```

AST · строки 197–201

```
200 Вызывает ConvertToSingleBufferGraph(Graph, OutBuffer, OutGraph, FIdentityFunctor(), Options)
```

<a id="sym-1119031"></a>

## Algo::Graph::ConstructTransposeGraph

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphConvert.h, строка 213 · prototype

```
void Algo::Graph::ConstructTransposeGraph(TConstArrayView<TConstArrayView<FVertex>> Graph,TArray64<FVertex> & OutTransposeGraphBuffer,TArray<TConstArrayView<FVertex>> & OutTransposeGraph,EConvertToGraphOptions Options=EConvertToGraphOptions::None)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119017)

Комментарий исходника

```
Return a new buffer and graph with the same vertices but with each edge reversed. If and only if (i,j) is an edge
in the input Graph, (j,i) is an edge in the output TransposeGraph.

@param Graph A standard GraphConvert-format Graph. @see ConvertToGraph for a description of the format.
@param OutTransposeGraphBuffer Output value that holds the memory used by the graph. This array must remain
       allocated and unmodified until OutTransposeGraph is no longer referenced.
@param OutTransposeGraph Output value that holds the graph. @see ConvertToGraph for a description of the format.
@param Options for the conversion, @see EConvertToGraphOptions.
```

<a id="sym-1119032"></a>

## Algo::Graph::TryConstructCondensationGraph

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphConvert.h, строка 245 · prototype

```
bool Algo::Graph::TryConstructCondensationGraph(TConstArrayView<TConstArrayView<FVertex>> Graph,TArray64<FVertex> & OutGraphBuffer,TArray<TConstArrayView<FVertex>> & OutGraph,TArray64<FVertex> * OutOutVertexToInVerticesBuffer,TArray<TConstArrayView<FVertex>> * OutOutVertexToInVertices,TArray<FVertex> * OutInVertexToOutVertex,EConvertToGraphOptions Options=EConvertToGraphOptions::None)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119018)

Комментарий исходника

```
Return a new graph with cycles in the input graph replaced by a single vertex. The new graph is topologically sorted
from root to leaf. If the input graph has no cycles, the function returns false and the OutGraph is reset to empty.

@param Graph The input graph, may contain cycles. @see ConvertToGraph for a description of the format.
@param OutGraphBuffer Output value that holds the memory used by OutGraph. The memory held by the array must remain
       allocated and unmodified until OutGraph is no longer referenced.
@param OutGraph The edges of the condensed graph, in a standard GraphConvert-format Graph. @see ConvertToGraph for a
       description of the format. It has no cycles and the vertices are topologically sorted from root to leaf.
@param OutOutVertexToInVerticesBuffer Output value, optional, can be null. If null, OutOutVertexToInVertices must
       also be null. If non-null, it is populated with the memory used by *OutOutVertexToInVertices. It must remain
       remain allocated and unmodified until *OutOutVertexToSourceVertex is no longer referenced. This out value
       is set even if the function returns false.
@param OutOutVertexToInVertices Output value, optional, can be null. If null, OutOutVertexToInVerticesBuffer must
       also be null. If non-null, it is populated with an array of arrayviews. The length of the array is equal to
       the length of OutGraph, which is the number of vertices in the condensed graph. THe nth element of the array
       contains the list of (not necessarily sorted) vertices from the input graph that are contained within vertex
       n of the condensed graph. Vertices in the outgraph that correspond to an input vertex that was not in a cycle
       will have an array of only a single element. This out value is set even if the function returns false.
@param OutInVertexToOutVertex Output value, optional, can be null. If non-null, it is populated with an array. The
       length of the array is the number of vertices in the input graph. The nth element of the array is the vertex of
       the condensed graph that contains the nth vertex of the input graph. This out value is set even if the function
       returns false.
@param Options for the conversion, @see EConvertToGraphOptions.

@return True if the input graph had and cycles, false otherwise. If false is returned, OutGraphBuffer and OutGraph
        are reset to empty, but the other output variables are still populated if present.
```

<a id="sym-1119033"></a>

## Algo::Graph::ConstructPartialTransposeGraph

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphConvert.h, строка 260 · prototype

```
void Algo::Graph::ConstructPartialTransposeGraph(TConstArrayView<TConstArrayView<FVertex>> Graph,TArrayView<FVertex> InVertices,int64 MaxOutGraphEdges,TArray64<FVertex> & OutTransposeGraphBuffer,TArray<TConstArrayView<FVertex>> & OutTransposeGraph,TArray<FVertex> & OutInVerticesInOutGraph)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119019)

Комментарий исходника

```
Construct the TransposeGraph (see @ConstructTransposeGraph), but only include edges in the original graph
from the given vertices (in the transpose graph, edges will be present to the given vertices).
Additionally, limit the number of edges in the returned graph, and report which InVertices were added.
This is used to create a partial ReachedBy graph from a large Reachability graph.

@param InVertices Vertices in the input graph, edges from which will be included in the output.
       This list will be modified: vertices will be sorted from largest number of edges to smallest.
```

<a id="sym-1119034"></a>

## Algo::Graph::FLoadBalanceBuilder::FLoadBalanceBuilder

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 20 · prototype

```
Algo::Graph::FLoadBalanceBuilder::FLoadBalanceBuilder(TConstArrayView<TConstArrayView<FVertex>> InGraph,int32 InNumBuckets,TConstArrayView<TConstArrayView<FVertex>> InTransposeGraph,TConstArrayView<TConstArrayView<FVertex>> InReachabilityGraph,TArray<TArray<FVertex>> & OutAssignments,TArray<TArray<FVertex>> & OutRootAssignments)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119049)

<a id="sym-1119035"></a>

## Algo::Graph::FLoadBalanceBuilder::LoadBalance

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 25 · prototype

```
void Algo::Graph::FLoadBalanceBuilder::LoadBalance()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119050)

<a id="sym-1119036"></a>

## Algo::Graph::FLoadBalanceBuilder::FBucket::CalculateSize

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 50 · prototype

```
void Algo::Graph::FLoadBalanceBuilder::FBucket::CalculateSize(TConstArrayView<FCluster> Clusters)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119053)

<a id="sym-1119037"></a>

## Algo::Graph::FLoadBalanceBuilder::FRootAndClusterMergeData::IsWorse

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 94 · prototype

```
bool Algo::Graph::FLoadBalanceBuilder::FRootAndClusterMergeData::IsWorse(FRootAndClusterMergeData & A,FRootAndClusterMergeData & B)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119066)

Комментарий исходника

```
Return whether A is a worse merge (e.g. lower reduction value) than B. We sort merges from worst to best
so we can pop the best merge off the back of a TArray without any shifts.
```

<a id="sym-1119038"></a>

## Algo::Graph::FLoadBalanceBuilder::FClusterMergeSelectionData::IsBetter

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 142 · prototype

```
bool Algo::Graph::FLoadBalanceBuilder::FClusterMergeSelectionData::IsBetter(const FClusterMergeSelectionData & A,const FClusterMergeSelectionData & B)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119067)

Комментарий исходника

```
Return whether A is a better merge to select than B
```

<a id="sym-1119039"></a>

## Algo::Graph::FLoadBalanceBuilder::FindDisjointSubgraphs

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 145 · prototype

```
void Algo::Graph::FLoadBalanceBuilder::FindDisjointSubgraphs(TArray<FCluster> & OutDisjointSubgraphs)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119051)

<a id="sym-1119040"></a>

## Algo::Graph::FLoadBalanceBuilder::FindRoots

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 146 · prototype

```
void Algo::Graph::FLoadBalanceBuilder::FindRoots(TArrayView<FCluster> InOutDisjointSubgraphs)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119052)

<a id="sym-1119041"></a>

## Algo::Graph::FLoadBalanceBuilder::PackClusters

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 147 · prototype

```
void Algo::Graph::FLoadBalanceBuilder::PackClusters(TArray<FCluster> && Clusters,TArray<FCluster> & OutBuckets)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119054)

<a id="sym-1119042"></a>

## Algo::Graph::FLoadBalanceBuilder::CreateBucketClusters

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 149 · prototype

```
void Algo::Graph::FLoadBalanceBuilder::CreateBucketClusters(TConstArrayView<FBucket> Buckets,TConstArrayView<FCluster> Clusters,TArray<FCluster> & OutBuckets)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119058)

Комментарий исходника

```
Merge the clusters listed in each bucket into a single merged cluster for the bucket.
```

<a id="sym-1119043"></a>

## Algo::Graph::FLoadBalanceBuilder::SplitCluster

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 151 · prototype

```
TArray<FLoadBalanceBuilder::FCluster> Algo::Graph::FLoadBalanceBuilder::SplitCluster(FCluster && InCluster,int32 SplitSize,int32 DesiredSpread)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119060)

<a id="sym-1119044"></a>

## Algo::Graph::FLoadBalanceBuilder::UpdateClusterMergeDatas

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 153 · prototype

```
void Algo::Graph::FLoadBalanceBuilder::UpdateClusterMergeDatas(FMergeCluster & Cluster,TBitArray<> & RootAssigned)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119063)

Комментарий исходника

```
After growing the cluster, update estimates in the cluster's sorted list of MergeDatas and resort the list.
```

<a id="sym-1119045"></a>

## Algo::Graph::FLoadBalanceBuilder::CalculateMergeResults

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 158 · prototype

```
int32 Algo::Graph::FLoadBalanceBuilder::CalculateMergeResults(FMergeCluster & Cluster,FVertex Root,bool bWriteResultsToCluster)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119064)

Комментарий исходника

```
Merges the vertices of the given cluster and root, optionally stores the merged results in cluster, and returns the
number of vertices from root that reduced (were already present in cluster).
```

<a id="sym-1119046"></a>

## Algo::Graph::FLoadBalanceBuilder::UpdateMergeDataEstimate

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 163 · prototype

```
void Algo::Graph::FLoadBalanceBuilder::UpdateMergeDataEstimate(FMergeCluster & Cluster,FRootAndClusterMergeData & MergeData,EEstimationType EstimationType,bool & bOutEstimateWasModified)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119065)

Комментарий исходника

```
Update the estimate for the given mergedata in the given cluster, using the given estimatetype, after growing
the cluster. Report whether the update changed the ReductionUpperBound.
```

<a id="sym-1119047"></a>

## Algo::Graph::ConstructLoadBalance

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 189 · function

```
void Algo::Graph::ConstructLoadBalance(TConstArrayView<TConstArrayView<FVertex>> Graph,int32 NumBuckets,TArray<TArray<FVertex>> & OutAssignments)
```

AST · строки 189–197

```
192 Объявляет — FLoadBalanceContext Context;
193 Записывает в Context.Graph значение Graph
194 Записывает в Context.NumBuckets значение NumBuckets
195 Записывает в Context.OutAssignments значение &OutAssignments
196 Вызывает ConstructLoadBalance(Context)
```

<a id="sym-1119048"></a>

## Algo::Graph::ConstructLoadBalance

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 199 · function

```
void Algo::Graph::ConstructLoadBalance(FLoadBalanceContext & Context)
```

AST · строки 199–232

```
201 Вызывает check(Context.OutAssignments != nullptr)
202 Вызывает check(Context.NumBuckets > 0)
204 Объявляет — TArray64<FVertex> ReachabilityGraphEdgesBuffer;
205 Объявляет — TArray<TConstArrayView<FVertex>> ReachabilityGraphBuffer;
206 Объявляет — TConstArrayView<TConstArrayView<FVertex>> ReachabilityGraph = Context.ReachabilityGraph;
207 Объявляет — TArray64<FVertex> TransposeGraphEdgesBuffer;
208 Объявляет — TArray<TConstArrayView<FVertex>> TransposeGraphBuffer;
209 Объявляет — TConstArrayView<TConstArrayView<FVertex>> TransposeGraph = Context.TransposeGraph;
210 Объявляет — TArray<TArray<FVertex>> RootAssignmentsBuffer;
211 Объявляет — TArray<TArray<FVertex>>* RootAssignments = Context.OutRootAssignments;
212 Объявляет — int32 NumVertices = Context.Graph.Num();
214 Если (ReachabilityGraph.Num() != NumVertices)
216   Вызывает ConstructReachabilityGraph(Context.Graph, ReachabilityGraphEdgesBuffer, ReachabilityGraphBuffer)
217   Записывает в ReachabilityGraph значение ReachabilityGraphBuffer
219 Если (TransposeGraph.Num() != NumVertices)
221   Вызывает ConstructTransposeGraph(Context.Graph, TransposeGraphEdgesBuffer, TransposeGraphBuffer)
222   Записывает в TransposeGraph значение TransposeGraphBuffer
224 Если (RootAssignments == nullptr)
226   Записывает в RootAssignments значение &RootAssignmentsBuffer
229 Объявляет — FLoadBalanceBuilder Builder(Context.Graph, Context.NumBuckets, TransposeGraph, ReachabilityGraph, *Context.OutAssignments, *RootAssignments);
231 Вызывает Builder.LoadBalance()
```

<a id="sym-1119049"></a>

## Algo::Graph::FLoadBalanceBuilder::FLoadBalanceBuilder

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 234 · function

```
Algo::Graph::FLoadBalanceBuilder::FLoadBalanceBuilder(TConstArrayView<TConstArrayView<FVertex>> InGraph,int32 InNumBuckets,TConstArrayView<TConstArrayView<FVertex>> InTransposeGraph,TConstArrayView<TConstArrayView<FVertex>> InReachabilityGraph,TArray<TArray<FVertex>> & OutAssignments,TArray<TArray<FVertex>> & OutRootAssignments)
```

AST · строки 234–246

```
238 Инициализирует — : Graph(InGraph) , TransposeGraph(InTransposeGraph) , ReachabilityGraph(InReachabilityGraph) , Assignments(OutAssignments) , RootAssignments(OutRootAssignments) , NumBuckets(InNumBuckets) , NumVertices(InGraph.Num())
245 Пустое тело функции.
```

<a id="sym-1119050"></a>

## Algo::Graph::FLoadBalanceBuilder::LoadBalance

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 248 · function

```
void Algo::Graph::FLoadBalanceBuilder::LoadBalance()
```

AST · строки 248–265

```
250 Объявляет — TArray<FCluster> DisjointSubgraphs;
251 Вызывает FindDisjointSubgraphs(DisjointSubgraphs)
253 Вызывает FindRoots(DisjointSubgraphs)
255 Объявляет — TArray<FCluster> Buckets;
256 Вызывает PackClusters(MoveTemp(DisjointSubgraphs), Buckets)
258 Вызывает Assignments.SetNum(NumBuckets, EAllowShrinking::No)
259 Вызывает RootAssignments.SetNum(NumBuckets, EAllowShrinking::No)
260 Цикл — for (int32 BucketIndex = 0; BucketIndex < NumBuckets; ++BucketIndex)
262   Записывает в Assignments[BucketIndex] значение MoveTemp(Buckets[BucketIndex].Vertices)
263   Записывает в RootAssignments[BucketIndex] значение MoveTemp(Buckets[BucketIndex].Roots)
```

<a id="sym-1119051"></a>

## Algo::Graph::FLoadBalanceBuilder::FindDisjointSubgraphs

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 267 · function

```
void Algo::Graph::FLoadBalanceBuilder::FindDisjointSubgraphs(TArray<FCluster> & OutDisjointSubgraphs)
```

AST · строки 267–315

```
269 Объявляет — TArray<FCluster>& Subgraphs = OutDisjointSubgraphs;
270 Вызывает Subgraphs.Reset()
271 Объявляет — TBitArray<>& Visited = VisitedScratch;
272 Объявляет — TArray<FVertex>& Stack = StackScratch;
274 Вызывает Visited.Init(false, NumVertices)
275 Вызывает Stack.Reset(NumVertices)
279 Цикл — for (FVertex RootVertex = 0; RootVertex < NumVertices; ++RootVertex)
281   Если (Visited[RootVertex])
283     Переходит к следующей итерации — continue;
286   Вызывает check(Stack.IsEmpty())
287   Объявляет — FCluster& Subgraph = Subgraphs.Emplace_GetRef();
288   Записывает в Visited[RootVertex] значение true
289   Вызывает Subgraph.Vertices.Add(RootVertex)
290   Вызывает Stack.Add(RootVertex)
292   Цикл с условием — while (!Stack.IsEmpty())
294     Объявляет — FVertex Vertex = Stack.Pop(EAllowShrinking::No);
295     Перебор — for (TConstArrayView<FVertex> Edges : { Graph[Vertex], TransposeGraph[Vertex] })
297       Перебор — for (FVertex Edge : Edges)
299         Если (!Visited[Edge])
301           Записывает в Visited[Edge] значение true
302           Вызывает Subgraph.Vertices.Add(Edge)
303           Вызывает Stack.Add(Edge)
311 Перебор — for (FCluster& Subgraph : Subgraphs)
313   Вызывает Algo::Sort(Subgraph.Vertices)
```

<a id="sym-1119052"></a>

## Algo::Graph::FLoadBalanceBuilder::FindRoots

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 317 · function

```
void Algo::Graph::FLoadBalanceBuilder::FindRoots(TArrayView<FCluster> InOutDisjointSubgraphs)
```

AST · строки 317–353

```
319 Объявляет — TBitArray<>& Visited = VisitedScratch;
323 Вызывает Visited.Init(false, NumVertices)
324 Объявляет — int32 NumMarkedVertices = 0;
326 Перебор — for (FCluster& Subgraph : InOutDisjointSubgraphs)
330   Объявляет — int32 NumSubgraphVertices = Subgraph.Vertices.Num();
331   Вызывает Subgraph.Roots.Reset(NumSubgraphVertices)
335   Перебор — for (FVertex Root : Subgraph.Vertices)
337     Если (Visited[Root])
339       Переходит к следующей итерации — continue;
341     Вызывает Subgraph.Roots.Add(Root)
342     Перебор — for (FVertex Reachable : ReachabilityGraph[Root])
344       Если (!Visited[Reachable])
346         Записывает в Visited[Reachable] значение true
347         Операция — ++NumMarkedVertices
352 Вызывает check(NumMarkedVertices == NumVertices)
```

<a id="sym-1119053"></a>

## Algo::Graph::FLoadBalanceBuilder::FBucket::CalculateSize

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 355 · function

```
void Algo::Graph::FLoadBalanceBuilder::FBucket::CalculateSize(TConstArrayView<FCluster> Clusters)
```

Границы Ctags · строки 355–362

```
357 Записывает в Size значение 0
358 Перебор — for (int32 ClusterIndex : ClusterIndices)
360   Обновляет Size операцией += с Clusters[ClusterIndex].Vertices.Num()
```

<a id="sym-1119054"></a>

## Algo::Graph::FLoadBalanceBuilder::PackClusters

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 364 · function

```
void Algo::Graph::FLoadBalanceBuilder::PackClusters(TArray<FCluster> && InDisjointSubgraphs,TArray<FCluster> & OutBuckets)
```

AST · строки 364–499

```
369 Объявляет — TArray<FCluster>& Clusters = InDisjointSubgraphs;
370 Объявляет — TArray<FBucket> Buckets;
371 Вызывает Buckets.SetNum(NumBuckets)
373 Если (NumBuckets < 2)
375   Записывает в Buckets[0].ClusterIndices значение Algo::RangeArray<TArray<int32>>(0, Clusters.Num())
376   Вызывает Buckets[0].CalculateSize(Clusters)
377   Вызывает CreateBucketClusters(Buckets, Clusters, OutBuckets)
378   Завершает вызов без значения
383 Объявляет — constexpr double MaxSpreadToNumVerticesRatio = .1;
384 Объявляет — int32 MaxSpread = MaxSpreadToNumVerticesRatio * NumVertices;
385 Объявляет — TArray<TArray<int32>> BucketsClusterIndices;
386 Объявляет — TArray<TArray<int32>> PackExclusionGroups;
387 Объявляет — TArray<int32> ClusterCosts;
388 Вызывает Algo::Transform(Clusters, ClusterCosts, [](const FCluster& Cluster) { return Cluster.Vertices.Num(); })
389 Объявляет — int32 SplitAttempts = 0;
391 Цикл — for (;;)
393   Вызывает Algo::ScheduleValues(ClusterCosts, NumBuckets, PackExclusionGroups, BucketsClusterIndices)
394   Цикл — for (int32 BucketIndex = 0; BucketIndex < NumBuckets; ++BucketIndex)
396     Объявляет — FBucket& Bucket = Buckets[BucketIndex];
397     Записывает в Bucket.ClusterIndices значение MoveTemp(BucketsClusterIndices[BucketIndex])
398     Вызывает Bucket.CalculateSize(Clusters)
400   Вызывает Algo::Sort(Buckets, [](const FBucket& A, const FBucket& B) { return A.Size > B.Size; })
401   Объявляет — FBucket& BiggestBucket = Buckets[0];
402   Объявляет — int32 Spread = BiggestBucket.Size - Buckets.Last().Size;
403   Если (Spread <= MaxSpread)
405     Выходит из ближайшего цикла или switch — break;
407   Если (SplitAttempts >= NumBuckets)
410     Выходит из ближайшего цикла или switch — break;
411   Операция — ;
413   Объявляет — int32 SplitSize = NumBuckets;
420   Объявляет — int32 IndexToSplit = *Algo::MinElement(BiggestBucket.ClusterIndices, [&Clusters, SplitSize](int32 A, int32 B) { FCluster& ClusterA = Clusters[A]; FCluster& ClusterB = Clusters[B]; if ((ClusterA.SplitGroup == INDEX_NONE) != (ClusterB.SplitGroup == INDEX_NONE)) { // Clusters resulting from a split are not allowed to be split a second time, because their fragments // would reduce when merged into a single cluster in a bucket and the bucket size would not match // the size we expected when packing. Push all clusters with a SplitGroup to the back of the sort. return ClusterA.SplitGroup == INDEX_NONE; } bool bAHasEnoughRoots = ClusterA.Roots.Num() >= SplitSize; if (bAHasEnoughRoots != (ClusterB.Roots.Num() >= SplitSize)) { return bAHasEnoughRoots; } if (!bAHasEnoughRoots && ClusterA.Roots.Num() != ClusterB.Roots.Num()) { return ClusterA.Roots.Num() < ClusterB.Roots.Num(); } return ClusterA.Vertices.Num() < ClusterB.Vertices.Num(); });
443   Объявляет — FCluster& ClusterToSplit = Clusters[IndexToSplit];
444   Если (ClusterToSplit.SplitGroup != INDEX_NONE)
448     Выходит из ближайшего цикла или switch — break;
450   Записывает в SplitSize значение FMath::Min(SplitSize, ClusterToSplit.Roots.Num())
451   Если (SplitSize < 2)
455     Выходит из ближайшего цикла или switch — break;
458   Объявляет — int32 NewBiggestBucketSize = BiggestBucket.Size - ClusterToSplit.Vertices.Num();
459   Объявляет — int32 NewMaximum = FMath::Max(NewBiggestBucketSize, Buckets[1].Size);
460   Объявляет — int32 NewMinimum = FMath::Min(NewBiggestBucketSize, Buckets.Last().Size);
461   Объявляет — int32 DesiredSpread = NewMaximum - NewMinimum + MaxSpread;
463   Объявляет — TArray<FCluster> NewClusters = SplitCluster(MoveTemp(ClusterToSplit), SplitSize, DesiredSpread);
467   Вызывает Clusters.RemoveAt(IndexToSplit)
468   Вызывает ClusterCosts.RemoveAt(IndexToSplit)
469   Перебор — for (TArray<int32>& ExclusionGroup : PackExclusionGroups)
471     Перебор — for (int32& ClusterIndex : ExclusionGroup)
474       Вызывает check(ClusterIndex != IndexToSplit)
475       Если (ClusterIndex > IndexToSplit)
477         Операция — --ClusterIndex
485   Объявляет — TArray<int32>& ExclusionGroup = PackExclusionGroups.Emplace_GetRef();
486   Вызывает check(NewClusters.Num() == SplitSize)
487   Перебор — for (FCluster& Cluster : NewClusters)
489     Вызывает ClusterCosts.Add(Cluster.Vertices.Num())
490     Объявляет — int32 ClusterIndex = Clusters.Num();
491     Записывает в Cluster.SplitGroup значение SplitAttempts
492     Вызывает ExclusionGroup.Add(ClusterIndex)
493     Вызывает Clusters.Add(MoveTemp(Cluster))
495   Операция — ++SplitAttempts
498 Вызывает CreateBucketClusters(Buckets, Clusters, OutBuckets)
```

<a id="sym-1119055"></a>

## Algo::Graph::FLoadBalanceBuilder::PackClusters::__anon3309fd510102

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 388 · function

```
Algo::Graph::FLoadBalanceBuilder::PackClusters::__anon3309fd510102(const FCluster& Cluster)
```

Лямбда AST · строки 388–388

```
388 Захват лямбды — []
388 Возвращает Cluster.Vertices.Num()
```

<a id="sym-1119056"></a>

## Algo::Graph::FLoadBalanceBuilder::PackClusters::__anon3309fd510202

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 400 · function

```
Algo::Graph::FLoadBalanceBuilder::PackClusters::__anon3309fd510202(const FBucket& A, const FBucket& B)
```

Лямбда AST · строки 400–400

```
400 Захват лямбды — []
400 Возвращает A.Size > B.Size
```

<a id="sym-1119057"></a>

## Algo::Graph::FLoadBalanceBuilder::PackClusters::__anon3309fd510302

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 422 · function

```
Algo::Graph::FLoadBalanceBuilder::PackClusters::__anon3309fd510302(int32 A, int32 B)
```

Лямбда AST · строки 422–442

```
421 Захват лямбды — [&Clusters, SplitSize]
423 Объявляет — FCluster& ClusterA = Clusters[A];
424 Объявляет — FCluster& ClusterB = Clusters[B];
425 Если ((ClusterA.SplitGroup == INDEX_NONE) != (ClusterB.SplitGroup == INDEX_NONE))
430   Возвращает ClusterA.SplitGroup == INDEX_NONE
432 Объявляет — bool bAHasEnoughRoots = ClusterA.Roots.Num() >= SplitSize;
433 Если (bAHasEnoughRoots != (ClusterB.Roots.Num() >= SplitSize))
435   Возвращает bAHasEnoughRoots
437 Если (!bAHasEnoughRoots && ClusterA.Roots.Num() != ClusterB.Roots.Num())
439   Возвращает ClusterA.Roots.Num() < ClusterB.Roots.Num()
441 Возвращает ClusterA.Vertices.Num() < ClusterB.Vertices.Num()
```

<a id="sym-1119058"></a>

## Algo::Graph::FLoadBalanceBuilder::CreateBucketClusters

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 501 · function

```
void Algo::Graph::FLoadBalanceBuilder::CreateBucketClusters(TConstArrayView<FBucket> Buckets,TConstArrayView<FCluster> Clusters,TArray<FCluster> & OutBuckets)
```

AST · строки 501–526

```
503 Вызывает OutBuckets.SetNum(NumBuckets, EAllowShrinking::No)
504 Цикл — for (int32 BucketIndex = 0; BucketIndex < NumBuckets; ++BucketIndex)
506   Объявляет — const FBucket& Bucket = Buckets[BucketIndex];
507   Объявляет — FCluster& OutBucket = OutBuckets[BucketIndex];
508   Объявляет — int32 NumRoots = 0;
509   Перебор — for (int32 ClusterIndex : Bucket.ClusterIndices)
511     Обновляет NumRoots операцией += с Clusters[ClusterIndex].Roots.Num()
513   Вызывает OutBucket.Vertices.Reset(Bucket.Size)
514   Вызывает OutBucket.Roots.Reset(NumRoots)
515   Перебор — for (int32 ClusterIndex : Bucket.ClusterIndices)
517     Объявляет — const FCluster& Cluster = Clusters[ClusterIndex];
518     Вызывает OutBucket.Vertices.Append(Cluster.Vertices)
519     Вызывает OutBucket.Roots.Append(Cluster.Roots)
521   Вызывает Algo::Sort(OutBucket.Vertices)
522   Вызывает OutBucket.Vertices.SetNum(Algo::Unique(OutBucket.Vertices), EAllowShrinking::No )
523   Вызывает Algo::Sort(OutBucket.Roots)
524   Вызывает OutBucket.Roots.SetNum(Algo::Unique(OutBucket.Roots), EAllowShrinking::No)
```

<a id="sym-1119059"></a>

## Algo::Graph::GetMaxAndMins

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 529 · function

```
void Algo::Graph::GetMaxAndMins(RangeType && Range,ProjectedElementType & OutMaximum,MinimumsRangeType && InOutMinimums,ProjectionType Proj)
```

AST · строки 529–555

```
532 Объявляет — int32 NumMinimums = GetNum(InOutMinimums);
533 Объявляет — int32 NumRange = GetNum(Range);
534 Вызывает check(NumRange >= NumMinimums && NumMinimums > 0)
535 Записывает в OutMaximum значение Proj(Range[0])
536 Записывает в InOutMinimums[0] значение OutMaximum
537 Объявляет — int32 Index;
538 Цикл — for (Index = 1; Index < NumMinimums; ++Index)
540   Объявляет — ProjectedElementType Element = Proj(Range[Index]);
541   Записывает в InOutMinimums[Index] значение Element
542   Записывает в OutMaximum значение FMath::Max(OutMaximum, Element)
544 Вызывает Algo::Sort(InOutMinimums)
545 Цикл — for (; Index < NumRange; ++Index)
547   Объявляет — ProjectedElementType Element = Proj(Range[Index]);
548   Если (Element < InOutMinimums.Last())
550     Записывает в InOutMinimums.Last() значение Element
551     Вызывает Algo::RestoreSort(InOutMinimums, NumMinimums - 1, TLess<ProjectedElementType>())
553   Записывает в OutMaximum значение FMath::Max(OutMaximum, Element)
```

<a id="sym-1119060"></a>

## Algo::Graph::FLoadBalanceBuilder::SplitCluster

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 557 · function

```
TArray<FLoadBalanceBuilder::FCluster> Algo::Graph::FLoadBalanceBuilder::SplitCluster(FCluster && InCluster,int32 SplitSize,int32 DesiredSpread)
```

AST с фрагментами · строки 557–708

```
559 Вызывает check(SplitSize >= 2)
564 Объявляет — constexpr int32 ReachableByRootEdgesPerVertexLimit = 1000;
565 Вызывает ReachableByRootGraph.Reset()
566 Вызывает ReachableByRootGraphBuffer.Reset()
567 Объявляет — TArray<FVertex> RootsInGraph;
568 Вызывает ConstructPartialTransposeGraph(ReachabilityGraph, InCluster.Roots, ReachableByRootEdgesPerVertexLimit * NumVertices, ReachableByRootGraphBuffer, ReachableByRootGraph, RootsInGraph)
571 Вызывает RootInReachableByRootSet.Init(false, NumVertices)
572 Перебор — for (FVertex Root : RootsInGraph)
574   Записывает в RootInReachableByRootSet[Root] значение true
576 Операция — ON_SCOPE_EXIT { ReachableByRootGraph.Empty()
579 Вызывает ReachableByRootGraphBuffer.Empty()
580 Вызывает RootInReachableByRootSet.Empty()
581 Вызывает UpdateMergeScratch.Empty()
```

<a id="sym-1119061"></a>

## Algo::Graph::FLoadBalanceBuilder::SplitCluster::__anon3309fd510402

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 606 · function

```
Algo::Graph::FLoadBalanceBuilder::SplitCluster::__anon3309fd510402(FVertex A, FVertex B)
```

Лямбда AST · строки 606–606

```
605 Захват лямбды — [this]
606 Возвращает ReachabilityGraph[A].Num() > ReachabilityGraph[B].Num()
```

<a id="sym-1119062"></a>

## Algo::Graph::FLoadBalanceBuilder::SplitCluster::__anon3309fd510502

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 650 · function

```
Algo::Graph::FLoadBalanceBuilder::SplitCluster::__anon3309fd510502(const FMergeCluster& Cluster)
```

Лямбда AST · строки 650–650

```
650 Захват лямбды — [&Clusters]
650 Возвращает Cluster.VertexInClusterCount
```

<a id="sym-1119063"></a>

## Algo::Graph::FLoadBalanceBuilder::UpdateClusterMergeDatas

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 710 · function

```
void Algo::Graph::FLoadBalanceBuilder::UpdateClusterMergeDatas(FMergeCluster & Cluster,TBitArray<> & RootAssigned)
```

AST · строки 710–846

```
712 Объявляет — TArray<FRootAndClusterMergeData>& MergeDatas = Cluster.MergeDatas;
713 Вызывает check(!MergeDatas.IsEmpty())
715 Объявляет — int32 OriginalMergeDataNum = MergeDatas.Num();
716 Объявляет — int32 RemovedMergedDataNum = 0;
720 Объявляет — FRootAndClusterMergeData BestMergeData = MergeDatas.Pop(EAllowShrinking::No);
721 Цикл с условием — while (RootAssigned[BestMergeData.Root])
723   Операция — ++RemovedMergedDataNum
724   Вызывает check(!MergeDatas.IsEmpty())
725   Записывает в BestMergeData значение MergeDatas.Pop(EAllowShrinking::No)
731 Объявляет — bool bModified;
732 Вызывает UpdateMergeDataEstimate(Cluster, BestMergeData, EEstimationType::Exact, bModified)
737 Вызывает UpdateMergeScratch.Reset(MergeDatas.Num())
738 Объявляет — TOptional<FRootAndClusterMergeData> WorstMergeData;
739 Цикл — for (;;)
742   Цикл с условием — while (!MergeDatas.IsEmpty() && RootAssigned[MergeDatas.Last().Root])
744     Операция — ++RemovedMergedDataNum
745     Вызывает MergeDatas.Pop(EAllowShrinking::No)
747   Если (MergeDatas.IsEmpty())
750     Выходит из ближайшего цикла или switch — break;
765   Объявляет — FRootAndClusterMergeData& CompareMergeData = MergeDatas.Last();
766   Объявляет — FRootAndClusterMergeData* WorstMergeDataPtr = WorstMergeData.IsSet() ? &WorstMergeData.GetValue() : &BestMergeData;
768   Вызывает UpdateMergeDataEstimate(Cluster, CompareMergeData, EEstimationType::LooseUpperBoundUniformIncrease, bModified)
770   Если (!FRootAndClusterMergeData::IsWorse(*WorstMergeDataPtr, CompareMergeData))
772     Выходит из ближайшего цикла или switch — break;
782   Объявляет — FRootAndClusterMergeData NewMergeData = MergeDatas.Pop(EAllowShrinking::No);
784   Объявляет — bool bIsNewBest = false;
785   Объявляет — bool bIsNewWorst = false;
788   Если (!WorstMergeData.IsSet() || FRootAndClusterMergeData::IsWorse(BestMergeData, NewMergeData))
791     Вызывает UpdateMergeDataEstimate(Cluster, NewMergeData, EEstimationType::TightUpperBound, bModified)
794     Если (!bModified || FRootAndClusterMergeData::IsWorse(BestMergeData, NewMergeData))
797       Вызывает UpdateMergeDataEstimate(Cluster, NewMergeData, EEstimationType::Exact, bModified)
798       Записывает в bIsNewBest значение !bModified || FRootAndClusterMergeData::IsWorse(BestMergeData, NewMergeData)
802     Записывает в bIsNewWorst значение !bIsNewBest && (!WorstMergeData.IsSet() || FRootAndClusterMergeData::IsWorse(NewMergeData, *WorstMergeData))
804   Если (bIsNewBest)
806     Если (!WorstMergeData.IsSet())
808       Вызывает WorstMergeData.Emplace(MoveTemp(BestMergeData))
810     Иначе
812       Вызывает UpdateMergeScratch.Add(MoveTemp(BestMergeData))
814     Записывает в BestMergeData значение MoveTemp(NewMergeData)
816   Иначе
816     Если (bIsNewWorst)
818       Если (WorstMergeData.IsSet())
820         Вызывает UpdateMergeScratch.Add(MoveTemp(*WorstMergeData))
822       Вызывает WorstMergeData.Emplace(MoveTemp(NewMergeData))
824     Иначе
826       Вызывает UpdateMergeScratch.Add(MoveTemp(NewMergeData))
831 Если (WorstMergeData.IsSet())
833   Вызывает MergeDatas.Add(*WorstMergeData)
835 Если (!UpdateMergeScratch.IsEmpty())
837   Вызывает Algo::Sort(UpdateMergeScratch, FRootAndClusterMergeData::IsWorse)
838   Перебор — for (FRootAndClusterMergeData& Updated : UpdateMergeScratch)
840     Вызывает MergeDatas.Add(MoveTemp(Updated))
842   Вызывает UpdateMergeScratch.Reset()
844 Вызывает MergeDatas.Add(MoveTemp(BestMergeData))
845 Вызывает check(MergeDatas.Num() == OriginalMergeDataNum - RemovedMergedDataNum)
```

<a id="sym-1119064"></a>

## Algo::Graph::FLoadBalanceBuilder::CalculateMergeResults

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 848 · function

```
int32 Algo::Graph::FLoadBalanceBuilder::CalculateMergeResults(FMergeCluster & Cluster,FVertex Root,bool bWriteResultsToCluster)
```

AST · строки 848–882

```
850 Объявляет — int32 Reduction = 0;
851 Если (bWriteResultsToCluster)
853   Объявляет — TArray<int32>& RootReductions = Cluster.RootReductions;
854   Перебор — for (FVertex Reachable : ReachabilityGraph[Root])
856     Если (!Cluster.VertexInCluster[Reachable])
858       Записывает в Cluster.VertexInCluster[Reachable] значение true
862       Перебор — for (FVertex ReachedByRoot : ReachableByRootGraph[Reachable])
864         Операция — ++RootReductions[ReachedByRoot]
867     Иначе
869       Операция — ++Reduction
872   Обновляет Cluster.VertexInClusterCount операцией += с ReachabilityGraph[Root].Num() - Reduction
874 Иначе
876   Перебор — for (FVertex Reachable : ReachabilityGraph[Root])
878     Обновляет Reduction операцией += с Cluster.VertexInCluster[Reachable] ? 1 : 0
881 Возвращает Reduction
```

<a id="sym-1119065"></a>

## Algo::Graph::FLoadBalanceBuilder::UpdateMergeDataEstimate

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 884 · function

```
void Algo::Graph::FLoadBalanceBuilder::UpdateMergeDataEstimate(FMergeCluster & Cluster,FRootAndClusterMergeData & MergeData,EEstimationType EstimationType,bool & bOutEstimateWasModified)
```

AST · строки 884–948

```
887 Объявляет — int32 ClusterSize = Cluster.VertexInClusterCount;
888 Записывает в MergeData.bExact значение MergeData.bExact & (ClusterSize == MergeData.ClusterSizeWhenEstimated)
889 Если (MergeData.bExact)
891   Записывает в bOutEstimateWasModified значение false
892   Завершает вызов без значения
895 Объявляет — int32 PreviousReductionUpperBound = MergeData.ReductionUpperBound;
896 Если (EstimationType == EEstimationType::Exact || (EstimationType != EEstimationType::LooseUpperBoundUniformIncrease && RootInReachableByRootSet[MergeData.Root]))
900   Если (RootInReachableByRootSet[MergeData.Root])
908     Объявляет — TArray<int32>& RootReductions = Cluster.RootReductions;
909     Записывает в MergeData.ReductionUpperBound значение MergeData.PreviousExactEstimate + RootReductions[MergeData.Root]
910     Записывает в RootReductions[MergeData.Root] значение 0
912   Иначе
916     Записывает в MergeData.ReductionUpperBound значение CalculateMergeResults(Cluster, MergeData.Root, false /* bWriteResultsToCluster */)
919   Записывает в MergeData.PreviousExactEstimate значение MergeData.ReductionUpperBound
920   Записывает в MergeData.bExact значение true
922 Иначе
924   Объявляет — int32 LooseEstimate = MergeData.ReductionUpperBound + ClusterSize - MergeData.ClusterSizeWhenEstimated;
925   Если (EstimationType == EEstimationType::TightUpperBound)
929     Записывает в MergeData.ReductionUpperBound значение FMath::Min(LooseEstimate, MergeData.RootSize)
931   Иначе
933     Вызывает check(EstimationType == EEstimationType::LooseUpperBoundUniformIncrease)
943     Записывает в MergeData.ReductionUpperBound значение LooseEstimate
946 Записывает в MergeData.ClusterSizeWhenEstimated значение ClusterSize
947 Записывает в bOutEstimateWasModified значение MergeData.ReductionUpperBound != PreviousReductionUpperBound
```

<a id="sym-1119066"></a>

## Algo::Graph::FLoadBalanceBuilder::FRootAndClusterMergeData::IsWorse

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 950 · function

```
bool Algo::Graph::FLoadBalanceBuilder::FRootAndClusterMergeData::IsWorse(FRootAndClusterMergeData & A,FRootAndClusterMergeData & B)
```

Границы Ctags · строки 950–967

```
952 Если (A.ReductionUpperBound != B.ReductionUpperBound)
955   Возвращает A.ReductionUpperBound < B.ReductionUpperBound
957 Если (A.RootSize != B.RootSize)
962   Возвращает A.RootSize > B.RootSize
966 Возвращает A.Root > B.Root
```

<a id="sym-1119067"></a>

## Algo::Graph::FLoadBalanceBuilder::FClusterMergeSelectionData::IsBetter

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.cpp, строка 969 · function

```
bool Algo::Graph::FLoadBalanceBuilder::FClusterMergeSelectionData::IsBetter(const FClusterMergeSelectionData & A,const FClusterMergeSelectionData & B)
```

Границы Ctags · строки 969–991

```
972 Если (A.bOverSpread != B.bOverSpread)
975   Возвращает !A.bOverSpread
977 Если (A.bOverSpread && A.Spread != B.Spread)
980   Возвращает A.Spread < B.Spread
982 Если (A.Reduction != B.Reduction)
985   Возвращает A.Reduction > B.Reduction
990 Возвращает A.NewSize < B.NewSize
```

<a id="sym-1119068"></a>

## Algo::Graph::ConstructLoadBalance

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.h, строка 31 · prototype

```
void Algo::Graph::ConstructLoadBalance(TConstArrayView<TConstArrayView<FVertex>> Graph,int32 NumBuckets,TArray<TArray<FVertex>> & OutAssignments)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119047)

Комментарий исходника

```
Attempt to create an assignment of transitively-closed sets of reachable vertices to buckets such that all vertices
are assigned to at least one bucket and the number of vertices assigned to each bucket is
longpoleandspread-minimized.

A transitively-closed set of vertices means that if a vertex is present in a bucket then all vertices reachable
from it are also present.

The definition of longpoleandspread-minimized is:
1) The size of the largest bucket is minimized.
2) If multiple assignments achieve that minimum, the difference in size between the largest bucket and smallest
   bucket is minimized.

This problem is NP-Complete and we do not have an exact solution. The result may fail to achieve the minimum.

@param Graph Input graph that will be loadbalanced. For format, @see ConvertToGraph.
       The implicit vertices of this graph (0 to Num-1) must be sorted in RootToLeaf order.
@param NumBuckets Number of buckets to divide vertices into. Must be >= 1.
@param OutAssignments Output array of buckets, of length NumBuckets. Each element is an array of vertices assigned
       to the corresponding bucket.
```

<a id="sym-1119069"></a>

## Algo::Graph::ConstructLoadBalance

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphLoadBalance.h, строка 70 · prototype

```
void Algo::Graph::ConstructLoadBalance(FLoadBalanceContext & Context)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119048)

Комментарий исходника

```
ConstructLoadBalance that takes extra arguments. @see FLoadBalanceContext for argument descriptions.
```

<a id="sym-1119070"></a>

## ReserveGrowth

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 22 · function

```
void ReserveGrowth(ArrayType & Array,NumToAddSizeType NumToAdd)
```

AST · строки 22–27

```
24 Объявляет — typename ArrayType::SizeType OriginalCount = Array.Num();
25 Вызывает Array.AddUninitialized(NumToAdd)
26 Вызывает Array.SetNum(OriginalCount, EAllowShrinking::No)
```

<a id="sym-1119071"></a>

## Algo::Graph::FReachabilityBuilder::FReachabilityBuilder

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 36 · prototype

```
Algo::Graph::FReachabilityBuilder::FReachabilityBuilder(TConstArrayView<TConstArrayView<FVertex>> InGraph,TArray64<FVertex> & OutReachabilityGraphBuffer,TArray<TConstArrayView<FVertex>> & OutGraph)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119082)

<a id="sym-1119072"></a>

## Algo::Graph::FReachabilityBuilder::Build

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 40 · prototype

```
void Algo::Graph::FReachabilityBuilder::Build()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119083)

Комментарий исходника

```
Calculate ReachabilityGraph for the current Graph, which might be cyclic or acyclic.
```

<a id="sym-1119073"></a>

## Algo::Graph::FReachabilityBuilder::FSliceOfArray::GetView

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 60 · function

```
TConstArrayView<FVertex> Algo::Graph::FReachabilityBuilder::FSliceOfArray::GetView() const
```

AST · строки 60–63

```
62 Возвращает TConstArrayView<FVertex>(Buffer->GetData() + Offset, Num)
```

<a id="sym-1119074"></a>

## Algo::Graph::FReachabilityBuilder::FSliceOfArray::Set

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 64 · function

```
void Algo::Graph::FReachabilityBuilder::FSliceOfArray::Set(TArray64<FVertex> * InBuffer,int64 InOffset,int32 InNum)
```

AST · строки 64–69

```
66 Записывает в Buffer значение InBuffer
67 Записывает в Offset значение InOffset
68 Записывает в Num значение InNum
```

<a id="sym-1119075"></a>

## Algo::Graph::FReachabilityBuilder::BuildAcyclic

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 117 · prototype

```
void Algo::Graph::FReachabilityBuilder::BuildAcyclic(bool bShrink)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119084)

Комментарий исходника

```
Calculate ReachabilityGraph for the current Graph. Assumes Graph is acyclic.
```

<a id="sym-1119076"></a>

## Algo::Graph::FReachabilityBuilder::StartVertex

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 123 · prototype

```
void Algo::Graph::FReachabilityBuilder::StartVertex(FVertex Vertex,TArray64<FVertex> * Buffer,TArray<FSliceOfArray * > * EmbeddedSlices)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119085)

Комментарий исходника

```
Push a vertex onto the graph search stack and initialize the data used to calculate its reachables.
Its reachables (and the list of ReachabilitySlices for all vertices using the buffer) will be stored in
Buffer and EmbeddedSlices.
```

<a id="sym-1119077"></a>

## Algo::Graph::FReachabilityBuilder::FinishVertex

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 131 · prototype

```
void Algo::Graph::FReachabilityBuilder::FinishVertex()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119086)

Комментарий исходника

```
Called after all directedges have recursively calculated their reachables (or were previously calculated.
Creates the list of reachables for the vertex, embeds the reachables of all possible direct edges into it,
stores the list in the Buffer that was passed into StartVertex, and records its VertexData's ReachabilitySlice
as (currently) pointing to that Buffer. The ReachabilitySlice will be updated as the Buffer moves around.
Also pops the vertex from the graph search stack.
```

<a id="sym-1119078"></a>

## Algo::Graph::FReachabilityBuilder::ReadRootToLeafOrderFromInputVertexToGraphVertex

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 134 · prototype

```
void Algo::Graph::FReachabilityBuilder::ReadRootToLeafOrderFromInputVertexToGraphVertex()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119090)

Комментарий исходника

```
Called when the input graph is already acyclic. Calculate RootToLeafOrder required by BuildAcyclic.
```

<a id="sym-1119079"></a>

## Algo::Graph::FReachabilityBuilder::TransformCondensationReachabilityToInputReachability

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 139 · prototype

```
void Algo::Graph::FReachabilityBuilder::TransformCondensationReachabilityToInputReachability()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119088)

Комментарий исходника

```
Called when the input graph has cycles and so BuildAcyclic was called on the CondensationGraph.
Transform the results from the CondensationGraph back into the results for the input graph.
```

<a id="sym-1119080"></a>

## Algo::Graph::FReachabilityBuilder::RelocateViews

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 145 · prototype

```
void Algo::Graph::FReachabilityBuilder::RelocateViews(TArray64<FVertex> & InOutTargetBuffer,TArray64<FVertex> & SourceBuffer,TArrayView<FSliceOfArray * > EmbeddedSlices)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119091)

Комментарий исходника

```
Append the given SourceBuffer onto the TargetBuffer, and update the EmbeddedSlices that were pointing to the
SourceBuffer to point to their new copy in the TargetBuffer.
```

<a id="sym-1119081"></a>

## Algo::Graph::ConstructReachabilityGraph

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 199 · function

```
void Algo::Graph::ConstructReachabilityGraph(TConstArrayView<TConstArrayView<FVertex>> InGraph,TArray64<FVertex> & OutReachabilityGraphBuffer,TArray<TConstArrayView<FVertex>> & OutGraph)
```

AST · строки 199–204

```
202 Объявляет — FReachabilityBuilder Builder(InGraph, OutReachabilityGraphBuffer, OutGraph);
203 Вызывает Builder.Build()
```

<a id="sym-1119082"></a>

## Algo::Graph::FReachabilityBuilder::FReachabilityBuilder

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 206 · function

```
Algo::Graph::FReachabilityBuilder::FReachabilityBuilder(TConstArrayView<TConstArrayView<FVertex>> InGraph,TArray64<FVertex> & OutReachabilityGraphBuffer,TArray<TConstArrayView<FVertex>> & OutGraph)
```

AST · строки 206–212

```
208 Инициализирует — : InputGraph(InGraph) , ReachabilityBuffer(OutReachabilityGraphBuffer) , ReachabilityGraph(OutGraph)
211 Пустое тело функции.
```

<a id="sym-1119083"></a>

## Algo::Graph::FReachabilityBuilder::Build

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 213 · function

```
void Algo::Graph::FReachabilityBuilder::Build()
```

AST · строки 213–234

```
218 Если (TryConstructCondensationGraph(InputGraph, CondensationGraphBuffer, GraphEdges, &CondensationVertexToInputVerticesBuffer, &GraphVertexToInputVertices, &InputVertexToGraphVertex))
221   Записывает в Graph значение GraphEdges
222   Записывает в RootToLeafOrder значение Algo::RangeArray<TArray<FVertex>>(0, Graph.Num())
223   Вызывает BuildAcyclic(false /* bShrink */)
224   Вызывает TransformCondensationReachabilityToInputReachability()
226 Иначе
230   Записывает в Graph значение InputGraph
231   Вызывает ReadRootToLeafOrderFromInputVertexToGraphVertex()
232   Вызывает BuildAcyclic(true /* bShrink */)
```

<a id="sym-1119084"></a>

## Algo::Graph::FReachabilityBuilder::BuildAcyclic

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 236 · function

```
void Algo::Graph::FReachabilityBuilder::BuildAcyclic(bool bShrink)
```

AST · строки 236–338

```
246 Объявляет — int32 NumVertices = Graph.Num();
247 Вызывает Stack.Reset(NumVertices)
248 Вызывает SeparateBuffers.Reset(NumVertices)
249 Вызывает VertexDatas.Reset(NumVertices)
250 Вызывает VertexDatas.SetNum(NumVertices, EAllowShrinking::No)
251 Вызывает ReachabilityBuffer.Reset()
252 Вызывает IsReachable.Init(false, NumVertices)
255 Перебор — for (FVertex RootVertex : RootToLeafOrder)
257   Объявляет — EVertexStatus RootStatus = VertexDatas[RootVertex].Status;
258   Вызывает check(RootStatus == EVertexStatus::NotStarted || RootStatus == EVertexStatus::Done)
259   Если (RootStatus == EVertexStatus::Done)
261     Переходит к следующей итерации — continue;
267   Вызывает check(Stack.IsEmpty())
268   Вызывает StartVertex(RootVertex, &ReachabilityBuffer, nullptr)
269   Цикл с условием — while (!Stack.IsEmpty())
271     Объявляет — FStackData& StackData = Stack.Last();
272     Объявляет — FVertex Vertex = StackData.Vertex;
273     Объявляет — TConstArrayView<FVertex> Edges = Graph[Vertex];
274     Объявляет — bool bPushed = false;
275     Цикл с условием — while (!bPushed && StackData.NextEdge < Edges.Num())
277       Объявляет — int32 NextEdge = StackData.NextEdge++;
278       Объявляет — FVertex EdgeVertex = Edges[NextEdge];
279       Если (EdgeVertex == Vertex)
281         Переходит к следующей итерации — continue;
283       Объявляет — FVertexData& EdgeData = VertexDatas[EdgeVertex];
284       Если (EdgeData.Status == EVertexStatus::NotStarted)
286         Объявляет — FStackEdgeData& StackEdgeData = StackData.StackEdgeDatas[NextEdge];
287         Вызывает StartVertex(EdgeVertex, &StackEdgeData.EdgeBuffer.Buffer, &StackEdgeData.EdgeBuffer.EmbeddedSlices)
288         Записывает в bPushed значение true
289         Выходит из ближайшего цикла или switch — break;
291       Иначе
294         Вызывает check(EdgeData.Status == EVertexStatus::Done)
297     Если (!bPushed)
299       Вызывает FinishVertex()
306   Перебор — for (FSeparateBuffer& Buffer : SeparateBuffers)
308     Вызывает RelocateViews(ReachabilityBuffer, Buffer.Buffer, Buffer.EmbeddedSlices)
310   Вызывает SeparateBuffers.Reset()
312 Вызывает check(SeparateBuffers.IsEmpty())
316 Если (bShrink)
318   Вызывает ReachabilityBuffer.Shrink()
322 Объявляет — FVertex* ReachabilityData = ReachabilityBuffer.GetData();
323 Вызывает ReachabilityGraph.Reset(NumVertices)
324 Цикл — for (FVertex Vertex = 0; Vertex < NumVertices; ++Vertex)
326   Объявляет — FVertexData& VertexData = VertexDatas[Vertex];
327   Вызывает check(VertexData.Status == EVertexStatus::Done)
328   Объявляет — FSliceOfArray& ReachablesSlice = VertexData.ReachablesSlice;
329   Вызывает check(ReachablesSlice.Buffer == &ReachabilityBuffer)
330   Вызывает ReachabilityGraph.Emplace(ReachablesSlice.GetView())
334 Вызывает Stack.Empty()
335 Вызывает VertexDatas.Empty()
336 Вызывает SeparateBuffers.Empty()
337 Вызывает IsReachable.Empty()
```

<a id="sym-1119085"></a>

## Algo::Graph::FReachabilityBuilder::StartVertex

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 340 · function

```
void Algo::Graph::FReachabilityBuilder::StartVertex(FVertex Vertex,TArray64<FVertex> * Buffer,TArray<FSliceOfArray * > * EmbeddedSlices)
```

AST · строки 340–359

```
342 Объявляет — FStackData* StackDataPointer = Stack.GetData();
343 Объявляет — FStackData& StackData = Stack.Emplace_GetRef();
344 Вызывает check(Stack.GetData() == StackDataPointer)
345 Записывает в StackData.Buffer значение Buffer
346 Записывает в StackData.EmbeddedSlices значение EmbeddedSlices
347 Записывает в StackData.Vertex значение Vertex
348 Записывает в StackData.NextEdge значение 0
349 Объявляет — TConstArrayView<FVertex> Edges = Graph[Vertex];
350 Объявляет — int32 NumEdges = Edges.Num();
351 Вызывает StackData.StackEdgeDatas.Reset(NumEdges)
352 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < NumEdges; ++EdgeIndex)
354   Объявляет — FStackEdgeData& StackEdgeData = StackData.StackEdgeDatas.Emplace_GetRef();
355   Записывает в StackEdgeData.EdgeVertex значение Edges[EdgeIndex]
357 Объявляет — FVertexData& VertexData = VertexDatas[Vertex];
358 Записывает в VertexData.Status значение EVertexStatus::InProgress
```

<a id="sym-1119086"></a>

## Algo::Graph::FReachabilityBuilder::FinishVertex

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 361 · function

```
void Algo::Graph::FReachabilityBuilder::FinishVertex()
```

AST · строки 361–531

```
363 Объявляет — FStackData& StackData = Stack.Last();
364 Объявляет — FVertex StackVertex = StackData.Vertex;
365 Объявляет — int32 NumVertices = Graph.Num();
366 Объявляет — int32 NumEdges = StackData.StackEdgeDatas.Num();
372 Объявляет — TArray<FStackEdgeData*> StackEdgeDatas;
373 Вызывает StackEdgeDatas.Reset(NumEdges)
374 Перебор — for (FStackEdgeData& StackEdgeData : StackData.StackEdgeDatas)
376   Вызывает StackEdgeDatas.Add(&StackEdgeData)
378 Вызывает Algo::Sort(StackEdgeDatas, [this, StackVertex](const FStackEdgeData* A, const FStackEdgeData* B) { bool bAIsEmpty = A->EdgeBuffer.Buffer.IsEmpty(); if (bAIsEmpty != B->EdgeBuffer.Buffer.IsEmpty()) { return !bAIsEmpty; } int32 NumA = VertexDatas[A->EdgeVertex].ReachablesSlice.Num; int32 NumB = VertexDatas[B->EdgeVertex].ReachablesSlice.Num; if (NumA != NumB) { return NumA > NumB; } return A->EdgeVertex < B->EdgeVertex; })
406 Объявляет — TArray<FVertex> NonEmbeddedReachables;
408 Объявляет — int32 NumReachables = 1;
409 Перебор — for (FStackEdgeData* StackEdgeData : StackEdgeDatas)
411   Объявляет — FVertex EdgeVertex = StackEdgeData->EdgeVertex;
412   Объявляет — FVertexData& EdgeData = VertexDatas[EdgeVertex];
413   Если (StackEdgeData->EdgeBuffer.Buffer.IsEmpty())
416     Записывает в StackEdgeData->bEmbeddable значение false
418   Иначе
420     Записывает в StackEdgeData->bEmbeddable значение true
421     Перебор — for (FVertex Vertex : EdgeData.ReachablesSlice.GetView())
423       Если (IsReachable[Vertex])
426         Записывает в StackEdgeData->bEmbeddable значение false
427         Выходит из ближайшего цикла или switch — break;
430     Если (StackEdgeData->bEmbeddable)
433       Перебор — for (FVertex Vertex : EdgeData.ReachablesSlice.GetView())
435         Записывает в IsReachable[Vertex] значение true
437       Обновляет NumReachables операцией += с EdgeData.ReachablesSlice.Num
443 Объявляет — TArray<FVertex> OverlappedReachables;
444 Перебор — for (FStackEdgeData* StackEdgeData : StackEdgeDatas)
446   Если (!StackEdgeData->bEmbeddable)
448     Если (StackEdgeData->EdgeVertex == StackVertex)
450       Переходит к следующей итерации — continue;
452     Объявляет — FVertex EdgeVertex = StackEdgeData->EdgeVertex;
453     Объявляет — FVertexData& EdgeData = VertexDatas[EdgeVertex];
454     Перебор — for (FVertex Vertex : EdgeData.ReachablesSlice.GetView())
456       Если (!IsReachable[Vertex])
458         Операция — ++NumReachables
459         Записывает в IsReachable[Vertex] значение true
460         Вызывает NonEmbeddedReachables.Add(Vertex)
467 Объявляет — int64 InitialBufferNum = StackData.Buffer->Num();
468 Объявляет — FVertexData& VertexData = VertexDatas[StackVertex];
469 Вызывает VertexData.ReachablesSlice.Set(StackData.Buffer, InitialBufferNum, NumReachables)
470 Если (StackData.EmbeddedSlices)
472   Вызывает StackData.EmbeddedSlices->Add(&VertexData.ReachablesSlice)
477 Вызывает ReserveGrowth(*StackData.Buffer, NumReachables)
478 Вызывает StackData.Buffer->Add(StackVertex)
479 Перебор — for (FStackEdgeData* StackEdgeData : StackEdgeDatas)
481   Объявляет — FVertex EdgeVertex = StackEdgeData->EdgeVertex;
482   Объявляет — FVertexData& EdgeData = VertexDatas[EdgeVertex];
483   Если (StackEdgeData->bEmbeddable)
486     Вызывает RelocateViews(*StackData.Buffer, StackEdgeData->EdgeBuffer.Buffer, StackEdgeData->EdgeBuffer.EmbeddedSlices)
488     Если (StackData.EmbeddedSlices)
490       Вызывает StackData.EmbeddedSlices->Append(StackEdgeData->EdgeBuffer.EmbeddedSlices)
493   Иначе
493     Если (!StackEdgeData->EdgeBuffer.Buffer.IsEmpty())
497       Объявляет — FSeparateBuffer* SeparateBuffersData = SeparateBuffers.GetData();
498       Вызывает SeparateBuffers.Add(MoveTemp(StackEdgeData->EdgeBuffer))
499       Вызывает check(SeparateBuffers.GetData() == SeparateBuffersData)
500       Объявляет — FSeparateBuffer& SeparateBuffer = SeparateBuffers.Last();
501       Перебор — for (FSliceOfArray* EmbeddedSlice : SeparateBuffer.EmbeddedSlices)
503         Записывает в EmbeddedSlice->Buffer значение &SeparateBuffer.Buffer
507 Вызывает StackData.Buffer->Append(NonEmbeddedReachables)
508 Вызывает check(StackData.Buffer->Num() == InitialBufferNum + NumReachables)
511 Объявляет — constexpr int32 FastClearFraction = 10;
512 Если (((int64)NumReachables) * FastClearFraction > NumVertices)
515   Вызывает IsReachable.Init(false, NumVertices)
517 Иначе
519   Перебор — for (FVertex Vertex : VertexData.ReachablesSlice.GetView())
521     Записывает в IsReachable[Vertex] значение false
526 Записывает в VertexData.Status значение EVertexStatus::Done
527 Объявляет — FStackData* StackDataPointer = Stack.GetData();
528 Вызывает Stack.Pop(EAllowShrinking::No)
530 Вызывает check(Stack.GetData() == StackDataPointer)
```

<a id="sym-1119087"></a>

## Algo::Graph::FReachabilityBuilder::FinishVertex::__anon0a7ffbdc0102

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 379 · function

```
Algo::Graph::FReachabilityBuilder::FinishVertex::__anon0a7ffbdc0102(const FStackEdgeData* A, const FStackEdgeData* B)
```

Лямбда AST · строки 379–392

```
378 Захват лямбды — [this, StackVertex]
380 Объявляет — bool bAIsEmpty = A->EdgeBuffer.Buffer.IsEmpty();
381 Если (bAIsEmpty != B->EdgeBuffer.Buffer.IsEmpty())
383   Возвращает !bAIsEmpty
385 Объявляет — int32 NumA = VertexDatas[A->EdgeVertex].ReachablesSlice.Num;
386 Объявляет — int32 NumB = VertexDatas[B->EdgeVertex].ReachablesSlice.Num;
387 Если (NumA != NumB)
389   Возвращает NumA > NumB
391 Возвращает A->EdgeVertex < B->EdgeVertex
```

<a id="sym-1119088"></a>

## Algo::Graph::FReachabilityBuilder::TransformCondensationReachabilityToInputReachability

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 533 · function

```
void Algo::Graph::FReachabilityBuilder::TransformCondensationReachabilityToInputReachability()
```

AST · строки 533–652

```
546 Объявляет — int32 NumVertices = ReachabilityGraph.Num();
547 Объявляет — TArray<TConstArrayView<FVertex>*> ViewsSortedByStart;
548 Вызывает ViewsSortedByStart.Reserve(NumVertices)
549 Цикл — for (FVertex Vertex = 0; Vertex < NumVertices; ++Vertex)
551   Вызывает ViewsSortedByStart.Add(&ReachabilityGraph[Vertex])
553 Вызывает Algo::Sort(ViewsSortedByStart, [](TConstArrayView<FVertex>* A, TConstArrayView<FVertex>* B) { if (A->GetData() != B->GetData()) { return A->GetData() < B->GetData(); } return A->Num() > B->Num(); })
561 Объявляет — int64 AddedSize = 0;
562 Перебор — for (FVertex Vertex : ReachabilityBuffer)
564   Обновляет AddedSize операцией += с GraphVertexToInputVertices[Vertex].Num() - 1
568 Объявляет — TArray64<FVertex> CopyBuffer;
569 Вызывает CopyBuffer.Reserve(AddedSize + ReachabilityBuffer.Num())
572 Объявляет — FVertex* SourceData = ReachabilityBuffer.GetData();
573 Объявляет — FVertex* SourceDataEnd = SourceData + ReachabilityBuffer.Num();
574 Объявляет — FVertex* CopyData = CopyBuffer.GetData();
577 Объявляет — int32 NextIndexInSortedViews = 0;
580 Объявляет — FBinaryHeap<const FVertex*, uint32> ActiveViews;
586 Объявляет — TArray<int64> CumulativeGrowthWhenAdded;
587 Вызывает CumulativeGrowthWhenAdded.SetNumUninitialized(NumVertices)
588 Объявляет — int64 CumulativeGrowth = 0;
590 Цикл — for (FVertex* NextVertex = SourceData; ; ++NextVertex)
593   Цикл с условием — while (!ActiveViews.IsEmpty())
595     Объявляет — uint32 IndexInSortedViewsUnsigned = ActiveViews.Top();
596     Объявляет — const FVertex* SourceViewEnd = ActiveViews.GetKey(IndexInSortedViewsUnsigned);
597     Если (SourceViewEnd != NextVertex)
599       Вызывает check(SourceViewEnd > NextVertex)
600       Выходит из ближайшего цикла или switch — break;
602     Объявляет — int32 IndexInSortedViews = static_cast<int32>(IndexInSortedViewsUnsigned);
603     Объявляет — TConstArrayView<FVertex>& View = *ViewsSortedByStart[IndexInSortedViews];
604     Записывает в View значение TConstArrayView<FVertex>(View.GetData(), View.Num() + CumulativeGrowth - CumulativeGrowthWhenAdded[IndexInSortedViews])
606     Вызывает ActiveViews.Pop()
609   Если (NextVertex == SourceDataEnd)
611     Выходит из ближайшего цикла или switch — break;
615   Цикл с условием — while (NextIndexInSortedViews < ViewsSortedByStart.Num() && ViewsSortedByStart[NextIndexInSortedViews]->GetData() == NextVertex)
618     Объявляет — TConstArrayView<FVertex>& View = *ViewsSortedByStart[NextIndexInSortedViews];
619     Записывает в CumulativeGrowthWhenAdded[NextIndexInSortedViews] значение CumulativeGrowth
620     Объявляет — const FVertex* ViewSourceData = View.GetData();
621     Объявляет — int32 ViewNum = View.Num();
622     Объявляет — const FVertex* ViewEndData = ViewSourceData + ViewNum;
623     Записывает в View значение TConstArrayView<FVertex>(CopyData + (ViewSourceData - SourceData) + CumulativeGrowth, ViewNum)
624     Вызывает ActiveViews.Add(ViewEndData, static_cast<uint32>(NextIndexInSortedViews))
625     Операция — ++NextIndexInSortedViews
627   Вызывает check(NextIndexInSortedViews == ViewsSortedByStart.Num() || ViewsSortedByStart[NextIndexInSortedViews]->GetData() > SourceData)
631   Объявляет — TConstArrayView<FVertex>& OutVertices = GraphVertexToInputVertices[*NextVertex];
632   Вызывает CopyBuffer.Append(OutVertices)
633   Обновляет CumulativeGrowth операцией += с OutVertices.Num() - 1
636 Записывает в ReachabilityBuffer значение MoveTemp(CopyBuffer)
637 Вызывает check(ReachabilityBuffer.GetData() == CopyData)
641 Объявляет — TArray<TConstArrayView<FVertex>> InputReachabilityGraph;
642 Объявляет — int32 NumInputVertices = InputGraph.Num();
643 Вызывает InputReachabilityGraph.Reserve(NumInputVertices)
644 Цикл — for (FVertex InputVertex = 0; InputVertex < NumInputVertices; ++InputVertex)
646   Объявляет — FVertex GraphVertex = InputVertexToGraphVertex[InputVertex];
647   Вызывает InputReachabilityGraph.Add(ReachabilityGraph[GraphVertex])
651 Записывает в ReachabilityGraph значение MoveTemp(InputReachabilityGraph)
```

<a id="sym-1119089"></a>

## Algo::Graph::FReachabilityBuilder::TransformCondensationReachabilityToInputReachability::__anon0a7ffbdc0202

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 554 · function

```
Algo::Graph::FReachabilityBuilder::TransformCondensationReachabilityToInputReachability::__anon0a7ffbdc0202(TConstArrayView<FVertex>* A, TConstArrayView<FVertex>* B)
```

Лямбда AST · строки 554–560

```
553 Захват лямбды — []
555 Если (A->GetData() != B->GetData())
557   Возвращает A->GetData() < B->GetData()
559 Возвращает A->Num() > B->Num()
```

<a id="sym-1119090"></a>

## Algo::Graph::FReachabilityBuilder::ReadRootToLeafOrderFromInputVertexToGraphVertex

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 654 · function

```
void Algo::Graph::FReachabilityBuilder::ReadRootToLeafOrderFromInputVertexToGraphVertex()
```

AST · строки 654–669

```
656 Объявляет — int32 NumVertices = Graph.Num();
657 Вызывает RootToLeafOrder.SetNumUninitialized(NumVertices)
658 Перебор — for (FVertex& Vertex : RootToLeafOrder)
660   Записывает в Vertex значение InvalidVertex
662 Вызывает check(InputVertexToGraphVertex.Num() == NumVertices)
663 Цикл — for (FVertex UnsortedVertex = 0; UnsortedVertex < NumVertices; ++UnsortedVertex)
665   Объявляет — int32 SortedIndex = (int32)InputVertexToGraphVertex[UnsortedVertex];
666   Вызывает check(SortedIndex < NumVertices && RootToLeafOrder[SortedIndex] == InvalidVertex)
667   Записывает в RootToLeafOrder[SortedIndex] значение UnsortedVertex
```

<a id="sym-1119091"></a>

## Algo::Graph::FReachabilityBuilder::RelocateViews

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 671 · function

```
void Algo::Graph::FReachabilityBuilder::RelocateViews(TArray64<FVertex> & InOutTargetBuffer,TArray64<FVertex> & SourceBuffer,TArrayView<FSliceOfArray * > EmbeddedSlices)
```

AST · строки 671–682

```
674 Объявляет — int64 InitialOffset = InOutTargetBuffer.Num();
675 Вызывает InOutTargetBuffer.Append(SourceBuffer)
676 Перебор — for (FSliceOfArray* EmbeddedSlize : EmbeddedSlices)
678   Вызывает check(EmbeddedSlize->Buffer == &SourceBuffer)
679   Записывает в EmbeddedSlize->Buffer значение &InOutTargetBuffer
680   Обновляет EmbeddedSlize->Offset операцией += с InitialOffset
```

<a id="sym-1119092"></a>

## FReachabilityTest::RunTest

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 691 · function

```
bool FReachabilityTest::RunTest(const FString & Parameters)
```

AST · строки 691–955

```
693 Объявляет — using namespace Algo::Graph;
695 Объявляет — TArray<TArray<FVertex>> Buffer;
696 Объявляет — TArray<TConstArrayView<FVertex>> Graph;
697 Объявляет — TArray64<FVertex> ReachabilityBuffer;
698 Объявляет — TArray<TConstArrayView<FVertex>> Reachability;
699 Объявляет — TArray<TArray<FVertex>> ExpectedReachability;
700 Объявляет — auto AddVertex = [&Buffer, &Graph, &ExpectedReachability](FVertex Vertex, TConstArrayView<FVertex> Edges, TConstArrayView<FVertex> ExpectedVertexReachability) { if (Graph.Num() <= Vertex) { Graph.SetNum(Vertex + 1); Buffer.SetNum(Vertex + 1); ExpectedReachability.SetNum(Vertex + 1); } Buffer[Vertex] = Edges; Graph[Vertex] = Buffer[Vertex]; ExpectedReachability[Vertex] = ExpectedVertexReachability; };
712 Объявляет — auto Clear = [&Buffer, &Graph, &ExpectedReachability]() { Buffer.Reset(); Graph.Reset(); ExpectedReachability.Reset(); };
718 Объявляет — auto WriteArrayToString = [](TConstArrayView<FVertex> A) { TStringBuilder<256> Writer; Writer << TEXT("["); Writer.Join(A, TEXT(',')); Writer << TEXT("]"); return FString(Writer); };
726 Объявляет — auto ConfirmResults = [&Reachability, &ExpectedReachability, &WriteArrayToString](FString& OutError) { int32 NumVertices = Reachability.Num(); if (NumVertices != ExpectedReachability.Num()) { OutError = FString::Printf(TEXT("reachability graph has incorrect number of vertices, Expected=%d, Actual=%d"), ExpectedReachability.Num(), NumVertices); return false; } for (int32 Vertex = 0; Vertex < NumVertices; ++Vertex) { TArray<FVertex> Expected = ExpectedReachability[Vertex]; TArray<FVertex> Actual(Reachability[Vertex]); Algo::Sort(Expected); Algo::Sort(Actual); if (Expected != Actual) { OutError = FString::Printf(TEXT("reachability for vertex %d does not match. Expected=%s, Actual=%s"), Vertex, *WriteArrayToString(Expected), *WriteArrayToString(Actual)); return false; } } return true; };
750 Объявляет — auto RunTrialsForCase = [&ConfirmResults, &Graph, &ReachabilityBuffer, &Reachability, this](const TCHAR* TestCaseName) { FString Error; { FReachabilityBuilder Builder(Graph, ReachabilityBuffer, Reachability); Builder.Build(); } if (!ConfirmResults(Error)) { AddError(FString::Printf(TEXT("Search failed for case \"%s\": %s."), TestCaseName, *Error)); } };
764 Вызывает Clear()
765 Вызывает AddVertex(0, { }, { 0 })
766 Вызывает AddVertex(1, { 0 }, { 0,1 })
767 Вызывает AddVertex(2, { 1 }, { 0,1,2 })
768 Вызывает RunTrialsForCase(TEXT("Each node depends on the previous one"))
771 Вызывает Clear()
772 Вызывает AddVertex(0, { 1 }, {0,1,2})
773 Вызывает AddVertex(1, { 2 }, { 1,2 })
774 Вызывает AddVertex(2, { }, { 2 })
775 Вызывает RunTrialsForCase(TEXT("Each node depends on the next one"))
778 Вызывает Clear()
779 Вызывает AddVertex(0, { 0 }, { 0 })
780 Вызывает AddVertex(1, { 0,1 }, { 0,1 })
781 Вызывает AddVertex(2, { 1,2 }, { 0,1,2 })
782 Вызывает RunTrialsForCase(TEXT("SelfReferences"))
785 Вызывает Clear()
786 Вызывает AddVertex(0, { 1 }, { 0,1 })
787 Вызывает AddVertex(1, { 0 }, { 0,1 })
788 Вызывает RunTrialsForCase(TEXT("Simple cycle"))
791 Вызывает Clear()
792 Цикл — for (FVertex Vertex = 0; Vertex < 10; ++Vertex)
794   Если (Vertex != 5)
796     Вызывает AddVertex(Vertex, { 5 }, { Vertex, 5 })
799 Вызывает AddVertex(5, { }, { 5 })
800 Вызывает RunTrialsForCase(TEXT("Every node has a dependency on a single node"))
814 Вызывает Clear()
815 Вызывает AddVertex(6, { 5,7 }, { 0,1,2,3,4,5,6,7,8,9 })
816 Вызывает AddVertex(5, { 0,1 }, { 5,0,1,3,4,9,2 })
817 Вызывает AddVertex(7, { 8 }, { 7,8,9,2 })
818 Вызывает AddVertex(0, { 3 }, { 0,3,2 })
819 Вызывает AddVertex(1, { 3,4 }, { 1,3,4,9,2 })
820 Вызывает AddVertex(8, { 9 }, { 8,9,2 })
821 Вызывает AddVertex(3, { 2 }, { 3,2 })
822 Вызывает AddVertex(4, { 9 }, { 4,9,2 })
823 Вызывает AddVertex(9, { 2 }, { 2,9 })
824 Вызывает AddVertex(2, { }, { 2 })
825 Вызывает RunTrialsForCase(TEXT("SketchedOutExample1"))
832 Вызывает Clear()
833 Вызывает AddVertex(0, { 1,2 }, { 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14 })
834 Вызывает AddVertex(1, { 3,4 }, { 1,3,4,7,8,9,10 })
835 Вызывает AddVertex(2, { 5,6 }, { 2,5,6,11,12,13,14 })
836 Вызывает AddVertex(3, { 7,8 }, { 3,7,8 })
837 Вызывает AddVertex(4, { 9,10 }, { 4,9,10 })
838 Вызывает AddVertex(5, { 11,12 }, { 5,11,12 })
839 Вызывает AddVertex(6, { 13,14 }, { 6,13,14 })
840 Цикл — for (FVertex Vertex = 7; Vertex <= 14; ++Vertex)
842   Вызывает AddVertex(Vertex, { }, { Vertex })
844 Вызывает RunTrialsForCase(TEXT("BinaryTree"))
851 Вызывает Clear()
852 Вызывает AddVertex(0, { 1,2 }, { 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14 })
853 Вызывает AddVertex(1, { 3,4 }, { 1,3,4,7,8,9,10,11,12,13,14 })
854 Вызывает AddVertex(2, { 5,6 }, { 2,5,6,7,8,9,10,11,12,13,14 })
855 Вызывает AddVertex(3, { 7,8,9,10,11,12,13,14 }, { 3,7,8,9,10,11,12,13,14 })
856 Вызывает AddVertex(4, { 7,8,9,10,11,12,13,14 }, { 4,7,8,9,10,11,12,13,14 })
857 Вызывает AddVertex(5, { 7,8,9,10,11,12,13,14 }, { 5,7,8,9,10,11,12,13,14 })
858 Вызывает AddVertex(6, { 7,8,9,10,11,12,13,14 }, { 6,7,8,9,10,11,12,13,14 })
859 Цикл — for (FVertex Vertex = 7; Vertex <= 14; ++Vertex)
861   Вызывает AddVertex(Vertex, { }, { Vertex })
863 Вызывает RunTrialsForCase(TEXT("BinaryTreeWithEverythingFromRow2ToRow3"))
866 Вызывает Clear()
867 Вызывает AddVertex(0, { 1 }, { 0,1,2,3 })
868 Вызывает AddVertex(1, { 0,2 }, { 0,1,2,3 })
869 Вызывает AddVertex(2, { 3 }, { 2,3 })
870 Вызывает AddVertex(3, { }, { 3 })
871 Вызывает RunTrialsForCase(TEXT("Cycle in the root and with the root cycle depending on a chain of non-cycle verts"))
874 Вызывает Clear()
875 Вызывает AddVertex(0, { }, { 0 })
876 Вызывает AddVertex(1, { 0 }, { 0,1 })
877 Вызывает AddVertex(2, { 1,3 }, { 0,1,2,3 })
878 Вызывает AddVertex(3, { 2 }, { 0,1,2,3 })
879 Вызывает RunTrialsForCase(TEXT("Cycle in the root and with the root cycle depending on a chain of non-cycle verts, submitted in reverse"))
882 Вызывает Clear()
883 Вызывает AddVertex(0, { 1 }, { 0,1,2,3 })
884 Вызывает AddVertex(1, { 2 }, { 1,2,3 })
885 Вызывает AddVertex(2, { 3 }, { 2,3 })
886 Вызывает AddVertex(3, { 2 }, { 2,3 })
887 Вызывает RunTrialsForCase(TEXT("Cycle at a leaf and a chain from the root depending on that cycle"))
890 Вызывает Clear()
891 Вызывает AddVertex(0, { 1 }, { 0,1 })
892 Вызывает AddVertex(1, { 0 }, { 0,1 })
893 Вызывает AddVertex(2, { 1 }, { 2,1,0 })
894 Вызывает AddVertex(3, { 2 }, { 3,2,1,0 })
895 Вызывает RunTrialsForCase(TEXT("Cycle in the root and with the root cycle depending on a chain of non-cycle verts"))
898 Вызывает Clear()
899 Вызывает AddVertex(0, { 1 }, { 0,1,2,3 })
900 Вызывает AddVertex(1, { 2,3 }, { 1,2,3 })
901 Вызывает AddVertex(2, { 1,3 }, { 1,2,3 })
902 Вызывает AddVertex(3, { 1,2 }, { 1,2,3 })
903 Вызывает RunTrialsForCase(TEXT("Vertex dependent upon a cycle"))
910 Вызывает Clear()
911 Вызывает AddVertex(0, { 1 }, { 0,1,2,3,4,5,6 })
912 Вызывает AddVertex(1, { 2 }, { 1,2,3,4,5,6 })
913 Вызывает AddVertex(2, { 3,5 }, { 1,2,3,4,5,6 })
914 Вызывает AddVertex(3, { 1 }, { 1,2,3,4,5,6 })
915 Вызывает AddVertex(4, { 5 }, { 4,5,6 })
916 Вызывает AddVertex(5, { 6 }, { 4,5,6 })
917 Вызывает AddVertex(6, { 4 }, { 4,5,6 })
918 Вызывает RunTrialsForCase(TEXT("One cycle dependent upon another"))
927 Вызывает Clear()
928 Вызывает AddVertex(0, { 1,3 }, { 0,1,2,3,4,5 })
929 Вызывает AddVertex(1, { 2 }, { 0,1,2,3,4,5 })
930 Вызывает AddVertex(2, { 1,5 }, { 0,1,2,3,4,5 })
931 Вызывает AddVertex(3, { 4 }, { 3,4 })
932 Вызывает AddVertex(4, { 3 }, { 3,4 })
933 Вызывает AddVertex(5, { 0 }, { 0,1,2,3,4,5 })
934 Вызывает RunTrialsForCase(TEXT("MutuallyReachableSet Problem1"))
937 Вызывает Clear()
938 Объявляет — TArray<FVertex> All;
939 Объявляет — TArray<FVertex> AllButItself;
940 Цикл — for (FVertex Vertex = 0; Vertex < 6; ++Vertex)
942   Вызывает All.Add(Vertex)
943   Вызывает AllButItself.Add(Vertex)
945 Цикл — for (FVertex Vertex = 0; Vertex < 6; ++Vertex)
947   Вызывает AllButItself.Remove(Vertex)
948   Вызывает AddVertex(Vertex, AllButItself, All)
949   Вызывает AllButItself.Add(Vertex)
951 Вызывает RunTrialsForCase(TEXT("FullyConnectedGraph"))
954 Возвращает true
```

<a id="sym-1119093"></a>

## FReachabilityTest::RunTest::__anon0a7ffbdc0302

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 701 · function

```
FReachabilityTest::RunTest::__anon0a7ffbdc0302(FVertex Vertex, TConstArrayView<FVertex> Edges, TConstArrayView<FVertex> ExpectedVertexReachability)
```

Лямбда AST · строки 701–711

```
700 Захват лямбды — [&Buffer, &Graph, &ExpectedReachability]
702 Если (Graph.Num() <= Vertex)
704   Вызывает Graph.SetNum(Vertex + 1)
705   Вызывает Buffer.SetNum(Vertex + 1)
706   Вызывает ExpectedReachability.SetNum(Vertex + 1)
708 Записывает в Buffer[Vertex] значение Edges
709 Записывает в Graph[Vertex] значение Buffer[Vertex]
710 Записывает в ExpectedReachability[Vertex] значение ExpectedVertexReachability
```

<a id="sym-1119094"></a>

## FReachabilityTest::RunTest::__anon0a7ffbdc0402

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 713 · function

```
FReachabilityTest::RunTest::__anon0a7ffbdc0402()
```

Лямбда AST · строки 713–717

```
712 Захват лямбды — [&Buffer, &Graph, &ExpectedReachability]
714 Вызывает Buffer.Reset()
715 Вызывает Graph.Reset()
716 Вызывает ExpectedReachability.Reset()
```

<a id="sym-1119095"></a>

## FReachabilityTest::RunTest::__anon0a7ffbdc0502

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 719 · function

```
FReachabilityTest::RunTest::__anon0a7ffbdc0502(TConstArrayView<FVertex> A)
```

Лямбда AST · строки 719–725

```
718 Захват лямбды — []
720 Объявляет — TStringBuilder<256> Writer;
721 Операция — Writer << TEXT("[")
722 Вызывает Writer.Join(A, TEXT(','))
723 Операция — Writer << TEXT("]")
724 Возвращает FString(Writer)
```

<a id="sym-1119096"></a>

## FReachabilityTest::RunTest::__anon0a7ffbdc0602

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 727 · function

```
FReachabilityTest::RunTest::__anon0a7ffbdc0602(FString& OutError)
```

Лямбда AST · строки 727–749

```
726 Захват лямбды — [&Reachability, &ExpectedReachability, &WriteArrayToString]
728 Объявляет — int32 NumVertices = Reachability.Num();
729 Если (NumVertices != ExpectedReachability.Num())
731   Записывает в OutError значение FString::Printf(TEXT("reachability graph has incorrect number of vertices, Expected=%d, Actual=%d"), ExpectedReachability.Num(), NumVertices)
733   Возвращает false
735 Цикл — for (int32 Vertex = 0; Vertex < NumVertices; ++Vertex)
737   Объявляет — TArray<FVertex> Expected = ExpectedReachability[Vertex];
738   Объявляет — TArray<FVertex> Actual(Reachability[Vertex]);
739   Вызывает Algo::Sort(Expected)
740   Вызывает Algo::Sort(Actual)
741   Если (Expected != Actual)
743     Записывает в OutError значение FString::Printf(TEXT("reachability for vertex %d does not match. Expected=%s, Actual=%s"), Vertex, *WriteArrayToString(Expected), *WriteArrayToString(Actual))
745     Возвращает false
748 Возвращает true
```

<a id="sym-1119097"></a>

## FReachabilityTest::RunTest::__anon0a7ffbdc0702

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.cpp, строка 751 · function

```
FReachabilityTest::RunTest::__anon0a7ffbdc0702(const TCHAR* TestCaseName)
```

Лямбда AST · строки 751–761

```
750 Захват лямбды — [&ConfirmResults, &Graph, &ReachabilityBuffer, &Reachability, this]
752 Объявляет — FString Error;
754 Объявляет — FReachabilityBuilder Builder(Graph, ReachabilityBuffer, Reachability);
755 Вызывает Builder.Build()
757 Если (!ConfirmResults(Error))
759   Вызывает AddError(FString::Printf(TEXT("Search failed for case \"%s\": %s."), TestCaseName, *Error))
```

<a id="sym-1119098"></a>

## Algo::Graph::ConstructReachabilityGraph

Source/Editor/UnrealEd/Private/Cooker/Algo/GraphReachability.h, строка 21 · prototype

```
void Algo::Graph::ConstructReachabilityGraph(TConstArrayView<TConstArrayView<FVertex>> InGraph,TArray64<FVertex> & OutReachabilityGraphBuffer,TArray<TConstArrayView<FVertex>> & OutGraph)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119081)

Комментарий исходника

```
Calculates the reachability graph for the given input graph: an edge exists in the reachability graph from vertex A
to vertex B if and only if B is reachable from A by following edges in the input graph.

@param InGraph The input graph
@param OutReachabilityGraphBuffer Buffer that holds memory for the output graph. It must not be deallocated or
       modified until OutReachabilityGraph is no longer referenced.
@param OutReachabilityGraph The reachability graph of the input graph. Note that it is in Graph Form but is
       unnormalized: edges for each vertex are arbitrarily ordered according to internal calculations to 
       reduce memory use.
```

<a id="sym-1119099"></a>

## Algo::ScheduleValues

Source/Editor/UnrealEd/Private/Cooker/Algo/Packing.cpp, строка 14 · function

```
void Algo::ScheduleValues(TConstArrayView<int32> Values,int32 NumBuckets,TConstArrayView<TArray<int32>> ExclusionGroups,TArray<TArray<int32>> & OutBucketsIndices)
```

AST · строки 14–134

```
18 Объявляет — int32 NumValues = Values.Num();
19 Объявляет — TArray<TArray<int32>>& Buckets = OutBucketsIndices;
20 Вызывает check(NumBuckets > 0)
21 Вызывает Buckets.SetNum(NumBuckets, EAllowShrinking::No)
22 Перебор — for (TArray<int32>& BucketIndices : Buckets)
24   Вызывает BucketIndices.Reset()
28 Перебор — for (const TArray<int32>& ExclusionGroup : ExclusionGroups)
30   Вызывает check(ExclusionGroup.Num() <= NumBuckets)
34 Если (NumBuckets == 1)
36   Вызывает Buckets[0].Append(RangeArray<TArray<int32>>(0, NumValues))
37   Завершает вызов без значения
41 Объявляет — TMap<int32, int32> ExclusionGroupOfValueIndex;
42 Объявляет — int32 NumExclusionGroups = ExclusionGroups.Num();
43 Цикл — for (int32 ExclusionGroupIndex = 0; ExclusionGroupIndex < NumExclusionGroups; ++ExclusionGroupIndex)
45   Перебор — for (int32 ValueIndex : ExclusionGroups[ExclusionGroupIndex])
47     Записывает в ExclusionGroupOfValueIndex.FindOrAdd(ValueIndex) значение ExclusionGroupIndex
53 Объявляет — TArray<int32> RemainingValueIndices = RangeArray<TArray<int32>>(0, NumValues);
55 Объявляет — auto ValueIndexSelectionOrder = [&Values, &ExclusionGroupOfValueIndex](int32 AValueIndex, int32 BValueIndex) { int32* AExclusionGroup = ExclusionGroupOfValueIndex.Find(AValueIndex); int32* BExclusionGroup = ExclusionGroupOfValueIndex.Find(BValueIndex); if ((AExclusionGroup != nullptr) != (BExclusionGroup != nullptr)) { // Place values in an exclusiongroup into a bucket before placing unconstrained values return AExclusionGroup != nullptr; } if (AExclusionGroup != BExclusionGroup) { // Place all members of one exclusiongroup before starting the next exclusiongroup return AExclusionGroup < BExclusionGroup; } // Place bigger pieces before smaller pieces return Values[AValueIndex] > Values[BValueIndex]; };
72 Вызывает Algo::Sort(RemainingValueIndices, ValueIndexSelectionOrder)
76 Операция — struct FBucketData { TArray<int32>* Bucket = nullptr; int32 Size = 0; TBitArray<> HasExclusionGroup; }
82 Объявляет — TArray<FBucketData> SortedBuckets;
83 Вызывает SortedBuckets.Reserve(NumBuckets)
84 Цикл — for (int32 BucketIndex = 0; BucketIndex < NumBuckets; ++BucketIndex)
86   Объявляет — FBucketData& BucketData = SortedBuckets.Emplace_GetRef();
87   Записывает в BucketData.Bucket значение &Buckets[BucketIndex]
88   Записывает в BucketData.Size значение 0
89   Вызывает BucketData.HasExclusionGroup.Init(false, NumExclusionGroups)
91 Объявляет — auto SortBucketDataDescending = [](const FBucketData& A, const FBucketData& B) { if (A.Size != B.Size) { return A.Size > B.Size; } // When buckets are equal, prefer to add to the earlier buckets, by pushing them to the back of the list return A.Bucket > B.Bucket; };
100 Вызывает Algo::Sort(SortedBuckets, SortBucketDataDescending)
104 Перебор — for (int32 ValueIndex : RemainingValueIndices)
106   Объявляет — int32* ExclusionGroupIndex = ExclusionGroupOfValueIndex.Find(ValueIndex);
107   Объявляет — int32 BestBucketIndex = INDEX_NONE;
108   Если (!ExclusionGroupIndex)
110     Записывает в BestBucketIndex значение NumBuckets - 1
112   Иначе
114     Цикл — for (int32 BucketIndex = NumBuckets - 1; BucketIndex >= 0; --BucketIndex)
116       Объявляет — FBucketData& Bucket = SortedBuckets[BucketIndex];
117       Если (!Bucket.HasExclusionGroup[*ExclusionGroupIndex])
119         Записывает в Bucket.HasExclusionGroup[*ExclusionGroupIndex] значение true
120         Записывает в BestBucketIndex значение BucketIndex
121         Выходит из ближайшего цикла или switch — break;
125     Вызывает check(BestBucketIndex != INDEX_NONE)
128   Объявляет — FBucketData& SmallestBucket = SortedBuckets[BestBucketIndex];
129   Вызывает SmallestBucket.Bucket->Add(ValueIndex)
130   Обновляет SmallestBucket.Size операцией += с Values[ValueIndex]
132   Вызывает RestoreSort(SortedBuckets, NumBuckets-1, SortBucketDataDescending)
```

<a id="sym-1119100"></a>

## Algo::ScheduleValues::__anon6f5e9fb60102

Source/Editor/UnrealEd/Private/Cooker/Algo/Packing.cpp, строка 56 · function

```
Algo::ScheduleValues::__anon6f5e9fb60102(int32 AValueIndex, int32 BValueIndex)
```

Лямбда AST · строки 56–71

```
55 Захват лямбды — [&Values, &ExclusionGroupOfValueIndex]
57 Объявляет — int32* AExclusionGroup = ExclusionGroupOfValueIndex.Find(AValueIndex);
58 Объявляет — int32* BExclusionGroup = ExclusionGroupOfValueIndex.Find(BValueIndex);
59 Если ((AExclusionGroup != nullptr) != (BExclusionGroup != nullptr))
62   Возвращает AExclusionGroup != nullptr
64 Если (AExclusionGroup != BExclusionGroup)
67   Возвращает AExclusionGroup < BExclusionGroup
70 Возвращает Values[AValueIndex] > Values[BValueIndex]
```

<a id="sym-1119101"></a>

## Algo::ScheduleValues::__anon6f5e9fb60202

Source/Editor/UnrealEd/Private/Cooker/Algo/Packing.cpp, строка 92 · function

```
Algo::ScheduleValues::__anon6f5e9fb60202(const FBucketData& A, const FBucketData& B)
```

Лямбда AST · строки 92–99

```
91 Захват лямбды — []
93 Если (A.Size != B.Size)
95   Возвращает A.Size > B.Size
98 Возвращает A.Bucket > B.Bucket
```

<a id="sym-1119102"></a>

## Algo::ScheduleValues

Source/Editor/UnrealEd/Private/Cooker/Algo/Packing.h, строка 22 · prototype

```
void Algo::ScheduleValues(TConstArrayView<int32> Values,int32 NumBuckets,TConstArrayView<TArray<int32>> ExclusionGroups,TArray<TArray<int32>> & OutBucketsIndices)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119099)

Комментарий исходника

```
Assign labeled values to N buckets such that the sum of the values in the maximum bucket is minimized.

@param Values Range of values to schedule.
@param NumBuckets How many buckets to divide the values into.
@param ExclusionGroups Each element is a range of indexes into Values. Each of the Values in an ExclusionGroup will
       be sorted into a different bucket. ExclusionGroups must not overlap, and the size of each ExclusionGroup
       must be <= the number of buckets.
@param OutBucketsIndices Filled with the output buckets; each element is a range of unsorted indices into Values.
```

<a id="sym-1119103"></a>

## Algo::MergeUniqueSortedRanges

Source/Editor/UnrealEd/Private/Cooker/Algo/SortSpecialCases.h, строка 19 · function

```
void Algo::MergeUniqueSortedRanges(RangeTypeA && A,RangeTypeB && B,RangeTypeMerged & OutMerged,PredicateType Pred)
```

AST · строки 19–56

```
22 Операция — typedef TElementType_T<RangeTypeA> ElementType;
23 Операция — typedef decltype(GetNum(A)) IndexType;
25 Объявляет — IndexType ANum = GetNum(A);
26 Объявляет — IndexType BNum = GetNum(B);
27 Вызывает OutMerged.Reset(ANum >= BNum ? BNum : ANum)
28 Объявляет — const ElementType* AData = GetData(A);
29 Объявляет — const ElementType* BData = GetData(B);
30 Объявляет — const ElementType* AEnd = AData + ANum;
31 Объявляет — const ElementType* BEnd = BData + BNum;
32 Цикл с условием — while (AData < AEnd && BData < BEnd)
34   Если (Pred(*AData, *BData))
36     Вызывает OutMerged.Add(*(AData++))
38   Иначе
38     Если (Pred(*BData, *AData))
40       Вызывает OutMerged.Add(*(BData++))
42     Иначе
44       Вызывает OutMerged.Add(*(AData++))
45       Операция — ++BData
48 Цикл с условием — while (AData < AEnd)
50   Вызывает OutMerged.Add(*(AData++))
52 Цикл с условием — while (BData < BEnd)
54   Вызывает OutMerged.Add(*(BData++))
```

<a id="sym-1119104"></a>

## Algo::MergeUniqueSortedRanges

Source/Editor/UnrealEd/Private/Cooker/Algo/SortSpecialCases.h, строка 60 · function

```
void Algo::MergeUniqueSortedRanges(RangeTypeA && A,RangeTypeB && B,RangeTypeMerged & OutMerged)
```

AST · строки 60–64

```
62 Вызывает MergeUniqueSortedRanges(Forward<RangeTypeA>(A), Forward<RangeTypeB>(B), OutMerged, TLess<TElementType_T<RangeTypeA>>())
```

<a id="sym-1119105"></a>

## Algo::MergeUniqueSortedRanges

Source/Editor/UnrealEd/Private/Cooker/Algo/SortSpecialCases.h, строка 68 · function

```
RangeTypeMerged Algo::MergeUniqueSortedRanges(RangeTypeA && A,RangeTypeB && B,PredicateType Pred)
```

AST · строки 68–73

```
70 Объявляет — RangeTypeMerged OutMerged;
71 Вызывает MergeUniqueSortedRanges(Forward<RangeTypeA>(A), Forward<RangeTypeB>(B), OutMerged, MoveTemp(Pred))
72 Возвращает OutMerged
```

<a id="sym-1119106"></a>

## Algo::MergeUniqueSortedRanges

Source/Editor/UnrealEd/Private/Cooker/Algo/SortSpecialCases.h, строка 77 · function

```
RangeTypeMerged Algo::MergeUniqueSortedRanges(RangeTypeA && A,RangeTypeB && B)
```

AST · строки 77–83

```
79 Объявляет — RangeTypeMerged OutMerged;
80 Вызывает MergeUniqueSortedRanges(Forward<RangeTypeA>(A), Forward<RangeTypeB>(B), OutMerged, TLess<TElementType_T<RangeTypeA>>())
82 Возвращает OutMerged
```

<a id="sym-1119107"></a>

## Algo::RestoreSort

Source/Editor/UnrealEd/Private/Cooker/Algo/SortSpecialCases.h, строка 90 · function

```
void Algo::RestoreSort(RangeType && Range,ModifiedIndexType ModifiedIndex,PredicateType Pred)
```

AST · строки 90–122

```
92 Операция — typedef TElementType_T<RangeType> ElementType;
93 Операция — typedef decltype(GetNum(Range)) IndexType;
94 Операция — typedef TArrayView<ElementType, IndexType> ArrayViewType;
96 Объявляет — ElementType* RangeData = GetData(Range);
97 Объявляет — IndexType RangeNum = GetNum(Range);
98 Объявляет — ArrayViewType RangeArray(RangeData, RangeNum);
99 Объявляет — ElementType& Modified = RangeData[ModifiedIndex];
100 Если (ModifiedIndex > 0 && Pred(Modified, RangeData[ModifiedIndex - 1]))
102   Объявляет — ArrayViewType LowerRange = RangeArray.Left(ModifiedIndex - 1);
103   Объявляет — IndexType DesiredIndex = Algo::UpperBound(LowerRange, Modified, Pred);
104   Объявляет — ElementType Swap = MoveTemp(Modified);
105   Цикл — for (IndexType SwapFromIndex = ModifiedIndex - 1; SwapFromIndex >= DesiredIndex; --SwapFromIndex)
107     Записывает в RangeData[SwapFromIndex + 1] значение MoveTemp(RangeData[SwapFromIndex])
109   Записывает в RangeData[DesiredIndex] значение MoveTemp(Swap)
111 Иначе
111   Если (ModifiedIndex < RangeNum - 1 && Pred(RangeData[ModifiedIndex + 1], Modified))
113     Объявляет — ArrayViewType UpperRange = RangeArray.RightChop(ModifiedIndex + 1);
114     Объявляет — IndexType DesiredIndex = ModifiedIndex + 1 + Algo::LowerBound(UpperRange, Modified, Pred);
115     Объявляет — ElementType Swap = MoveTemp(Modified);
116     Цикл — for (IndexType SwapFromIndex = ModifiedIndex + 1; SwapFromIndex <= DesiredIndex; ++SwapFromIndex)
118       Записывает в RangeData[SwapFromIndex - 1] значение MoveTemp(RangeData[SwapFromIndex])
120     Записывает в RangeData[DesiredIndex] значение MoveTemp(Swap)
```

<a id="sym-1119108"></a>

## Algo::RangeArray

Source/Editor/UnrealEd/Private/Cooker/Algo/SortSpecialCases.h, строка 126 · function

```
RangeType Algo::RangeArray(IntType Min,IntType MaxPlusOne)
```

AST · строки 126–136

```
128 Вызывает check(MaxPlusOne >= Min)
129 Объявляет — RangeType Result;
130 Вызывает Result.Reserve(MaxPlusOne - Min)
131 Цикл — for (IntType Value = Min; Value < MaxPlusOne; ++Value)
133   Вызывает Result.Add(Value)
135 Возвращает Result
```

<a id="sym-1119109"></a>

## FAsyncIODelete::FAsyncIODelete

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 21 · function

```
FAsyncIODelete::FAsyncIODelete(const FStringView & InOwnedTempRoot)
```

Передаёт управление SetTempRoot с аргументами InOwnedTempRoot. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает SetTempRoot(InOwnedTempRoot)
```

<a id="sym-1119110"></a>

## FAsyncIODelete::~FAsyncIODelete

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 26 · function

```
FAsyncIODelete::~FAsyncIODelete()
```

AST · строки 26–29

```
28 Вызывает SetTempRoot(FStringView())
```

<a id="sym-1119111"></a>

## FAsyncIODelete::SetTempRoot

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 31 · function

```
void FAsyncIODelete::SetTempRoot(FStringView InSharedTempRoot)
```

AST · строки 31–50

```
33 Вызывает Teardown()
35 Ветка препроцессора — #if WITH_ASYNCIODELETE_DEBUG
36   Если (!SharedTempRoot.IsEmpty())
38     Вызывает RemoveTempRoot(SharedTempRoot)
42 Записывает в SharedTempRoot значение InSharedTempRoot
44 Ветка препроцессора — #if WITH_ASYNCIODELETE_DEBUG
45   Если (!SharedTempRoot.IsEmpty())
47     Вызывает AddTempRoot(*SharedTempRoot)
```

<a id="sym-1119112"></a>

## FAsyncIODelete::SetDeletesPaused

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 52 · function

```
void FAsyncIODelete::SetDeletesPaused(bool bInPaused)
```

AST · строки 52–73

```
54 Записывает в bPaused значение bInPaused
55 Если (AsyncEnabled())
57   Если (!bPaused)
59     Объявляет — IFileManager& FileManager = IFileManager::Get();
60     Перебор — for (const FString& DeletePath : PausedDeletes)
62       Объявляет — const bool IsDirectory = FileManager.DirectoryExists(*DeletePath);
63       Объявляет — const bool IsFile = !IsDirectory && FileManager.FileExists(*DeletePath);
64       Если (!IsDirectory && !IsFile)
66         Переходит к следующей итерации — continue;
68       Вызывает CreateDeleteTask(DeletePath, IsDirectory ? EPathType::Directory : EPathType::File)
70     Вызывает PausedDeletes.Empty()
```

<a id="sym-1119113"></a>

## FAsyncIODelete::Setup

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 75 · function

```
void FAsyncIODelete::Setup()
```

AST · строки 75–121

```
77 Если (bInitialized)
79   Завершает вызов без значения
82 Записывает в bInitialized значение true
83 Если (SharedTempRoot.IsEmpty())
85   Вызывает checkf(false, TEXT("DeleteDirectory called without having first set a TempRoot"))
86   Завершает вызов без значения
89 Если (AsyncEnabled())
93   Объявляет — TArray<FDeleteRequest> OrphanedRootsToDelete;
94   Если (!TryPurgeOldAndCreateRoot(true, OrphanedRootsToDelete))
97     Завершает вызов без значения
101   Вызывает check(TasksComplete == nullptr)
102   Записывает в TasksComplete значение FPlatformProcess::GetSynchEventFromPool(true /* IsManualReset */)
103   Вызывает check(ActiveTaskCount == 0)
104   Вызывает TasksComplete->Trigger()
108   Вызывает check(PausedDeletes.Num() == 0)
109   Вызывает check(DeleteCounter == OrphanedRootsToDelete.Num())
110   Записывает в bAsyncInitialized значение true
113   Перебор — for (const FDeleteRequest& DeleteRequest : OrphanedRootsToDelete)
115     Если (!DeleteRequest.Path.IsEmpty())
117       Вызывает CreateDeleteTask(DeleteRequest.Path, DeleteRequest.PathType)
```

<a id="sym-1119114"></a>

## FAsyncIODelete::Teardown

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 123 · function

```
void FAsyncIODelete::Teardown()
```

AST · строки 123–152

```
125 Если (!bInitialized)
127   Завершает вызов без значения
130 Если (bAsyncInitialized)
133   Вызывает WaitForAllTasks()
134   Вызывает check(ActiveTaskCount == 0 && TasksComplete != nullptr && TasksComplete->Wait(0))
135   Вызывает FPlatformProcess::ReturnSynchEventToPool(TasksComplete)
136   Записывает в TasksComplete значение nullptr
139   Объявляет — TArray<FDeleteRequest> OrphanedRootsToDelete;
140   Вызывает TryPurgeOldAndCreateRoot(false, OrphanedRootsToDelete)
141   Вызывает check(OrphanedRootsToDelete.IsEmpty())
144   Вызывает PausedDeletes.Empty()
145   Записывает в DeleteCounter значение 0
146   Записывает в bAsyncInitialized значение false
148 Вызывает TempRoot.Reset()
151 Записывает в bInitialized значение false
```

<a id="sym-1119115"></a>

## FAsyncIODelete::WaitForAllTasks

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 154 · function

```
bool FAsyncIODelete::WaitForAllTasks(float TimeLimitSeconds)
```

AST · строки 154–174

```
156 Если (!bAsyncInitialized)
158   Возвращает true
161 Если (TimeLimitSeconds <= 0.f)
163   Вызывает TasksComplete->Wait()
165 Иначе
167   Если (!TasksComplete->Wait(FTimespan::FromSeconds(TimeLimitSeconds)))
169     Возвращает false
172 Вызывает check(ActiveTaskCount == 0)
173 Возвращает true
```

<a id="sym-1119116"></a>

## FAsyncIODelete::AsyncEnabled

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 176 · function

```
bool FAsyncIODelete::AsyncEnabled()
```

AST · строки 176–184

```
178 Ветка препроцессора — #if PLATFORM_LINUX
180   Возвращает false
181   Ветка препроцессора — #else
182     Возвращает FPlatformMisc::SupportsMultithreadedFileHandles()
```

<a id="sym-1119117"></a>

## FAsyncIODelete::Delete

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 187 · function

```
bool FAsyncIODelete::Delete(const FStringView & PathToDelete,EPathType ExpectedType)
```

AST · строки 187–253

```
189 Объявляет — IFileManager& FileManager = IFileManager::Get();
190 Объявляет — FString PathToDeleteStr(PathToDelete);
192 Объявляет — const bool IsDirectory = FileManager.DirectoryExists(*PathToDeleteStr);
193 Объявляет — const bool IsFile = !IsDirectory && FileManager.FileExists(*PathToDeleteStr);
194 Если (!IsDirectory && !IsFile)
196   Возвращает true
198 Если (ExpectedType == EPathType::Directory && !IsDirectory)
200   Вызывает checkf(false, TEXT("DeleteDirectory called on \"%.*s\" which is not a directory."), PathToDelete.Len(), PathToDelete.GetData())
201   Возвращает false
203 Если (ExpectedType == EPathType::File && !IsFile)
205   Вызывает checkf(false, TEXT("DeleteFile called on \"%.*s\" which is not a file."), PathToDelete.Len(), PathToDelete.GetData())
206   Возвращает false
209 Если (bAsyncInitialized)
211   Если (DeleteCounter == UINT32_MAX)
213     Вызывает Teardown()
216 Вызывает Setup()
218 Если (!SharedTempRoot.IsEmpty() && (FPaths::IsUnderDirectory(PathToDeleteStr, SharedTempRoot) || FPaths::IsUnderDirectory(SharedTempRoot, PathToDeleteStr)))
221   Возвращает false
223 Если (bAsyncInitialized)
225   Объявляет — const FString TempPath = FPaths::Combine(TempRoot, FString::Printf(TEXT("%u"), DeleteCounter));
226   Операция — DeleteCounter++
228   Объявляет — const bool bReplace = true;
229   Объявляет — const bool bEvenIfReadOnly = true;
230   Объявляет — const bool bMoveAttributes = false;
231   Объявляет — const bool bDoNotRetryOnError = true;
232   Если (!IFileManager::Get().Move(*TempPath, *PathToDeleteStr, bReplace, bEvenIfReadOnly, bMoveAttributes, bDoNotRetryOnError))
235     Вызывает UE_LOGF(LogCook, Warning, "Failed to move path '%.*ls' for async delete (LastError == %i); falling back to synchronous delete.", PathToDelete.Len(), PathToDelete.GetData(), FPlatformMisc::GetLastError())
236     Возвращает SynchronousDelete(*PathToDeleteStr, ExpectedType)
239   Если (bPaused)
241     Вызывает PausedDeletes.Add(TempPath)
243   Иначе
245     Вызывает CreateDeleteTask(TempPath, ExpectedType)
247   Возвращает true
249 Иначе
251   Возвращает SynchronousDelete(*PathToDeleteStr, ExpectedType)
```

<a id="sym-1119118"></a>

## FAsyncIODelete::CreateDeleteTask

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 255 · function

```
void FAsyncIODelete::CreateDeleteTask(const FStringView & InDeletePath,EPathType PathType)
```

AST · строки 255–267

```
258 Объявляет — FScopeLock Lock(&CriticalSection);
259 Вызывает TasksComplete->Reset()
260 Операция — ActiveTaskCount++
263 Вызывает AsyncThread( [this, DeletePath = FString(InDeletePath), PathType]() { SynchronousDelete(*DeletePath, PathType); }, 0, TPri_Normal, [this]() { OnTaskComplete(); })
```

<a id="sym-1119119"></a>

## FAsyncIODelete::CreateDeleteTask::__anon526def500102

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 264 · function

```
FAsyncIODelete::CreateDeleteTask::__anon526def500102()
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [this, DeletePath = FString(InDeletePath), PathType]
264 Вызывает SynchronousDelete(*DeletePath, PathType)
```

<a id="sym-1119120"></a>

## FAsyncIODelete::CreateDeleteTask::__anon526def500202

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 266 · function

```
FAsyncIODelete::CreateDeleteTask::__anon526def500202()
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — [this]
266 Вызывает OnTaskComplete()
```

<a id="sym-1119121"></a>

## FAsyncIODelete::OnTaskComplete

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 269 · function

```
void FAsyncIODelete::OnTaskComplete()
```

AST · строки 269–278

```
271 Объявляет — FScopeLock Lock(&CriticalSection);
272 Вызывает check(ActiveTaskCount > 0)
273 Операция — ActiveTaskCount--
274 Если (ActiveTaskCount == 0)
276   Вызывает TasksComplete->Trigger()
```

<a id="sym-1119122"></a>

## FAsyncIODelete::SynchronousDelete

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 280 · function

```
bool FAsyncIODelete::SynchronousDelete(const TCHAR * InDeletePath,EPathType PathType)
```

AST · строки 280–300

```
282 Объявляет — bool Result;
283 Объявляет — const bool bRequireExists = false;
284 Если (PathType == EPathType::Directory)
286   Объявляет — const bool bTree = true;
287   Записывает в Result значение IFileManager::Get().DeleteDirectory(InDeletePath, bRequireExists, bTree)
289 Иначе
291   Объявляет — const bool bEvenIfReadOnly = true;
292   Записывает в Result значение IFileManager::Get().Delete(InDeletePath, bRequireExists, bEvenIfReadOnly)
295 Если (!Result)
297   Вызывает UE_LOGF(LogCook, Warning, "Failed to asyncdelete %ls '%ls'. LastError == %i.", PathType == EPathType::Directory ? TEXT("directory") : TEXT("file"), InDeletePath, FPlatformMisc::GetLastError())
299 Возвращает Result
```

<a id="sym-1119123"></a>

## FAsyncIODelete::GetLockSuffix

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 302 · function

```
FStringView FAsyncIODelete::GetLockSuffix()
```

Возвращает результат TEXTVIEW с аргументами ".lock". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает TEXTVIEW(".lock")
```

<a id="sym-1119124"></a>

## FAsyncIODelete::SetMaxWaitSecondsForLock

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 314 · function

```
void FAsyncIODelete::SetMaxWaitSecondsForLock(float MaxWaitTimeSeconds)
```

AST · строки 314–321

```
316 Если (MaxWaitTimeSeconds < 0)
318   Записывает в MaxWaitTimeSeconds значение MaxWaitSecondsForLockDefault
320 Записывает в UE::AsyncIODelete::Private::MaxWaitSecondsForLock значение MaxWaitTimeSeconds
```

<a id="sym-1119125"></a>

## FAsyncIODelete::TryPurgeOldAndCreateRoot

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 323 · function

```
bool FAsyncIODelete::TryPurgeOldAndCreateRoot(bool bCreateRoot,TArray<FDeleteRequest> & OutOrphanedRootsToDelete)
```

AST с фрагментами · строки 323–531

```
325 Вызывает check(!SharedTempRoot.IsEmpty())
326 Вызывает check(bCreateRoot == TempRoot.IsEmpty())
327 Объявляет — IFileManager& FileManager = IFileManager::Get();
329 Объявляет — FString ParentDir = FPaths::GetPath(SharedTempRoot);
330 Если (!FileManager.DirectoryExists(*ParentDir))
332   Если (bCreateRoot)
334     Если (!FileManager.MakeDirectory(*ParentDir, true /* Tree */) && !FileManager.DirectoryExists(*ParentDir))
336       Вызывает UE_LOGF(LogCook, Error, "Could not create AsyncIoDelete parent directory %ls. LastError: %d. Falling back to synchronous delete.", *ParentDir, FPlatformMisc::GetLastError())
338       Возвращает false
341   Иначе
344     Возвращает true
348 Объявляет — bool bDirectoryEmpty = true;
349 Если (!TempRoot.IsEmpty())
352   Если (!FileManager.DeleteDirectory(*TempRoot, false /* bRequireExists */, true /* Tree */) && FileManager.DirectoryExists(*TempRoot))
355     Вызывает UE_LOGF(LogCook, Display, "AsyncIoDelete could not clean up its root %ls. LastError: %d.", *TempRoot, FPlatformMisc::GetLastError())
357     Записывает в bDirectoryEmpty значение false
362 Объявляет — FStringView LockSuffix = GetLockSuffix();
363 Объявляет — FString SharedTempRootLockFileName = SharedTempRoot + LockSuffix;
364 Объявляет — TUniquePtr<FArchive> SharedTempRootLockFile = nullptr;
365 Объявляет — double StartTimeSeconds = FPlatformTime::Seconds();
366 Тело цикла — do
368   Вызывает SharedTempRootLockFile.Reset(FileManager.CreateFileWriter(*SharedTempRootLockFileName))
369   Если (!SharedTempRootLockFile)
371     Если (FPlatformTime::Seconds() - StartTimeSeconds > UE::AsyncIODelete::Private::MaxWaitSecondsForLock)
373       Если (bCreateRoot)
375         Вызывает UE_LOGF(LogCook, Error, "AsyncIoDelete could not create LockFile %ls. Falling back to synchronous delete.", *SharedTempRootLockFileName)
378       Иначе
380         Вызывает UE_LOGF(LogCook, Display, "AsyncIoDelete could not clean up its root %ls, because another process has LockFile %ls locked. LastError: %d.", *TempRoot, *SharedTempRootLockFileName, FPlatformMisc::GetLastError())
382         Вызывает TempRootLockFile.Reset()
384       Возвращает false
386     Вызывает FPlatformProcess::Sleep(SleepSecondsForLock)
366 Условие продолжения — (!SharedTempRootLockFile)
389 Операция — ON_SCOPE_EXIT { SharedTempRootLockFile.Reset()
392 Вызывает FileManager.Delete(*SharedTempRootLockFileName, false /* bRequireExists*/, true /* bEvenIfReadOnly */, true /* Quiet */)
```

<a id="sym-1119126"></a>

## FAsyncIODelete::TryPurgeOldAndCreateRoot::__anon526def500302

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 411 · function

```
FAsyncIODelete::TryPurgeOldAndCreateRoot::__anon526def500302(const FString& BaseFileName)
```

Лямбда AST · строки 411–415

```
410 Захват лямбды — []
412 Объявляет — int32 IntValue;
413 Вызывает LexFromString(IntValue, *BaseFileName)
414 Возвращает IntValue
```

<a id="sym-1119127"></a>

## FAsyncIODelete::TryPurgeOldAndCreateRoot::__anon526def500402

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 424 · function

```
FAsyncIODelete::TryPurgeOldAndCreateRoot::__anon526def500402(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 424–450

```
422 Захват лямбды — [&ExistingLockFileLeafs, &ExistingDirLeafs, &bHasUnexpectedFiles, LockSuffix, &FirstUnusedCount, &GetCountFromFilename]
427 Объявляет — FStringView ExistingPath(FilenameOrDirectory);
428 Объявляет — FString ExistingLeaf = FString(FPathViews::GetPathLeaf(ExistingPath));
430 Если (!bIsDirectory)
432   Если (FStringView(ExistingLeaf).EndsWith(LockSuffix))
434     Записывает в FirstUnusedCount значение FMath::Max(FirstUnusedCount, 1+GetCountFromFilename(ExistingLeaf.LeftChop(LockSuffix.Len())))
435     Вызывает ExistingLockFileLeafs.Add(ExistingLeaf)
437   Иначе
439     Вызывает UE_LOGF(LogCook, Warning, "AsyncIoDelete found unexpected file '%ls' in its SharedTempRoot. This file will block cleanup of the SharedTempRoot, please delete it manually.", FilenameOrDirectory)
441     Записывает в bHasUnexpectedFiles значение true
444 Иначе
446   Вызывает ExistingDirLeafs.Add(ExistingLeaf)
447   Записывает в FirstUnusedCount значение FMath::Max(FirstUnusedCount, 1+GetCountFromFilename(ExistingLeaf))
449 Возвращает true
```

<a id="sym-1119128"></a>

## FAsyncIODelete::AddTempRoot

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 534 · function

```
void FAsyncIODelete::AddTempRoot(const FStringView & InTempRoot)
```

AST · строки 534–547

```
536 Объявляет — FString TempRoot(InTempRoot);
537 Перебор — for (FString& Existing : AllTempRoots)
539   Если (FPaths::IsSamePath(Existing, TempRoot))
541     Переходит к следующей итерации — continue;
543   Вызывает checkf(!FPaths::IsUnderDirectory(Existing, TempRoot), TEXT("New FAsyncIODelete has TempRoot \"%s\" that is a subdirectory of existing TempRoot \"%s\"."), *TempRoot, *Existing)
544   Вызывает checkf(!FPaths::IsUnderDirectory(TempRoot, Existing), TEXT("New FAsyncIODelete has TempRoot \"%s\" that is a parent directory of existing TempRoot \"%s\"."), *TempRoot, *Existing)
546 Вызывает AllTempRoots.Add(MoveTemp(TempRoot))
```

<a id="sym-1119129"></a>

## FAsyncIODelete::RemoveTempRoot

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.cpp, строка 549 · function

```
void FAsyncIODelete::RemoveTempRoot(const FStringView & InTempRoot)
```

AST · строки 549–552

```
551 Вызывает AllTempRoots.Remove(FString(InTempRoot))
```

<a id="sym-1119130"></a>

## FAsyncIODelete::FAsyncIODelete

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 41 · prototype

```
FAsyncIODelete::FAsyncIODelete(const FStringView & InOwnedTempRoot=FStringView ())
```

[Разбор связанной реализации](symbols-1120.md#sym-1119109)

Комментарий исходника

```
Quick constructor to create flags; does not take any IO action until Setup or a Delete function is used

@param InOwnedTempRoot - The FAsyncIODelete system takes ownership of this directory, and deletes it when done.
See SetTempRoot. The FAsyncIODelete will not be able to delete directories until a valid TempRoot has been set,
either in the constructor or in SetTempRoot
```

<a id="sym-1119131"></a>

## FAsyncIODelete::~FAsyncIODelete

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 44 · prototype

```
FAsyncIODelete::~FAsyncIODelete()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119110)

Комментарий исходника

```
Synchronously waits for all requested deletions to complete
```

<a id="sym-1119132"></a>

## FAsyncIODelete::SetTempRoot

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 55 · prototype

```
void FAsyncIODelete::SetTempRoot(FStringView InSharedRoot)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119111)

Комментарий исходника

```
Set a TempRoot directory to hold deleted directories from elsewhere, which is potentially shared with other
processes running other FAsyncIODelete. The AsyncIoDelete processes take ownership of this directory and will
delete it; do not pass in a directory shared with other systems, create a subdirectory for it.
Must not be a parent or child of any other FAsyncDelete's TempRoot, but is allowed to be the same.
Each new FAsyncIODelete process will negotiate with other proccesses using lock files, to delete the directory
when all processes are done.
If the FAsyncIODelete has already been used to delete files, this Set will block until all deletes are finished.
```

<a id="sym-1119133"></a>

## FAsyncIODelete::GetTempRoot

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 56 · function

```
FStringView FAsyncIODelete::GetTempRoot() const
```

AST · строки 56–56

```
56 Возвращает SharedTempRoot
```

<a id="sym-1119134"></a>

## FAsyncIODelete::GetDeletionRoot

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 61 · function

```
FStringView FAsyncIODelete::GetDeletionRoot() const
```

AST · строки 61–61

```
61 Возвращает TempRoot
```

<a id="sym-1119135"></a>

## FAsyncIODelete::SetDeletesPaused

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 67 · prototype

```
void FAsyncIODelete::SetDeletesPaused(bool bInPaused)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119112)

Комментарий исходника

```
Set whether new background deletes are paused.  If paused, paths will be moved immediately but will not be deleted from the temporary location until unpaused (or at the FAsyncIODelete's destruction).
Setting deletes paused does not affect deletes already in progress.
```

<a id="sym-1119136"></a>

## FAsyncIODelete::GetDeletesPaused

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 68 · function

```
bool FAsyncIODelete::GetDeletesPaused() const
```

AST · строки 68–68

```
68 Возвращает bPaused
```

<a id="sym-1119137"></a>

## FAsyncIODelete::Setup

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 74 · prototype

```
void FAsyncIODelete::Setup()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119113)

Комментарий исходника

```
Prepare the directory on disk.  Called OnDemand from the other interface functions.  Can also be called if desired by client code.
May take a long time to run if cleanup from a crashed previous process is required.
```

<a id="sym-1119138"></a>

## FAsyncIODelete::Teardown

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 77 · prototype

```
void FAsyncIODelete::Teardown()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119114)

Комментарий исходника

```
Synchronously wait for all tasks to complete, and remove the temproot.
```

<a id="sym-1119139"></a>

## FAsyncIODelete::DeleteDirectory

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 91 · function

```
bool FAsyncIODelete::DeleteDirectory(const FStringView & PathToDelete)
```

Возвращает результат Delete с аргументами PathToDelete, EPathType::Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает Delete(PathToDelete, EPathType::Directory)
```

<a id="sym-1119140"></a>

## FAsyncIODelete::DeleteFile

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 97 · function

```
bool FAsyncIODelete::DeleteFile(const FStringView & PathToDelete)
```

Возвращает результат Delete с аргументами PathToDelete, EPathType::File. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает Delete(PathToDelete, EPathType::File)
```

<a id="sym-1119141"></a>

## FAsyncIODelete::WaitForAllTasks

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 103 · prototype

```
bool FAsyncIODelete::WaitForAllTasks(float TimeLimitSeconds=0.0f)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119115)

Комментарий исходника

```
Synchronously wait for all deletes to complete.
```

<a id="sym-1119142"></a>

## FAsyncIODelete::AsyncEnabled

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 105 · prototype

```
bool FAsyncIODelete::AsyncEnabled()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119116)

<a id="sym-1119143"></a>

## FAsyncIODelete::GetLockSuffix

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 108 · prototype

```
FStringView FAsyncIODelete::GetLockSuffix()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119123)

Комментарий исходника

```
Internal accessors for unittests
```

<a id="sym-1119144"></a>

## FAsyncIODelete::SetMaxWaitSecondsForLock

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 109 · prototype

```
void FAsyncIODelete::SetMaxWaitSecondsForLock(float WaitSeconds=-1.f)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119124)

<a id="sym-1119145"></a>

## FAsyncIODelete::OnTaskComplete

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 113 · prototype

```
void FAsyncIODelete::OnTaskComplete()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119121)

Комментарий исходника

```
Update the ActiveTaskCount and events for a task completing
```

<a id="sym-1119146"></a>

## FAsyncIODelete::Delete

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 126 · prototype

```
bool FAsyncIODelete::Delete(const FStringView & PathToDelete,EPathType ExpectedType)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119117)

Комментарий исходника

```
Asynchronously delete a file or directory.  We handle both in the same function, but we want the interface to be explicit.
```

<a id="sym-1119147"></a>

## FAsyncIODelete::CreateDeleteTask

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 129 · prototype

```
void FAsyncIODelete::CreateDeleteTask(const FStringView & InDeletePath,EPathType PathType)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119118)

Комментарий исходника

```
Create and store the task to delete the given Directory or File
```

<a id="sym-1119148"></a>

## FAsyncIODelete::SynchronousDelete

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 132 · prototype

```
bool FAsyncIODelete::SynchronousDelete(const TCHAR * InDeletePath,EPathType PathType)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119122)

Комментарий исходника

```
Delete the given path synchronously; called from a task or in error fallback cases from the public thread
```

<a id="sym-1119149"></a>

## FAsyncIODelete::TryPurgeOldAndCreateRoot

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 134 · prototype

```
bool FAsyncIODelete::TryPurgeOldAndCreateRoot(bool bCreateRoot,TArray<FDeleteRequest> & OutHangingRootsToDelete)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119125)

<a id="sym-1119150"></a>

## FAsyncIODelete::AddTempRoot

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 150 · prototype

```
void FAsyncIODelete::AddTempRoot(const FStringView & InTempRoot)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119128)

<a id="sym-1119151"></a>

## FAsyncIODelete::RemoveTempRoot

Source/Editor/UnrealEd/Private/Cooker/AsyncIODelete.h, строка 151 · prototype

```
void FAsyncIODelete::RemoveTempRoot(const FStringView & InTempRoot)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119129)

<a id="sym-1119152"></a>

## FAsyncIODeleteTest::RunTest

Source/Editor/UnrealEd/Private/Cooker/AsyncIODeleteTest.cpp, строка 22 · function

```
bool FAsyncIODeleteTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 22–301

```
24 Объявляет — bool bAsyncEnabled = FAsyncIODelete::AsyncEnabled();
25 Вызывает UE_LOGF(LogCore, Display, "FAsyncIODeleteTest::RunTest, ASYNCIODELETE is %ls", bAsyncEnabled ? TEXT("ENABLED") : TEXT("DISABLED"))
27 Объявляет — FString TestRoot = FPaths::CreateTempFilename(FPlatformProcess::UserTempDir(), TEXT("AsyncIODelete"), TEXT(""));
28 Объявляет — IFileManager& FileManager = IFileManager::Get();
29 Объявляет — const bool bApplyToTreeTrue = true;
30 Операция — ON_SCOPE_EXIT { const bool bRequireExists = false; FileManager.DeleteDirectory(*TestRoot, bRequireExists, bApplyToTreeTrue); }
36 Объявляет — FString SharedTempRoot = FPaths::Combine(TestRoot, TEXT("TempRoot"));
37 Объявляет — FString SharedTempRoot2 = FPaths::Combine(TestRoot, TEXT("TempRoot2"));
38 Объявляет — FString SharedTempRoot3 = FPaths::Combine(TestRoot, TEXT("TempRoot3"));
39 Объявляет — FString SharedTempRoot4 = FPaths::Combine(TestRoot, TEXT("TempRoot4"));
40 Объявляет — FString TestFile1 = FPaths::Combine(TestRoot, TEXT("TestFile1"));
41 Объявляет — FString TestDir1 = FPaths::Combine(TestRoot, TEXT("TestDir1"));
42 Объявляет — int32 NumFiles = 0;
43 Объявляет — int32 NumDirs = 0;
44 Объявляет — const TCHAR* TestText = TEXT("Test");
45 Объявляет — auto CreateTestPathsToDelete = [=, &TestFile1, &TestDir1, &FileManager]() { FFileHelper::SaveStringToFile(TestText, *TestFile1); FileManager.MakeDirectory(*TestDir1, bApplyToTreeTrue); };
50 Объявляет — auto CountFilesAndDirs = [&NumFiles, &NumDirs](const TCHAR* VisitFilename, bool VisitIsDir) { NumFiles += VisitIsDir ? 1 : 0; NumDirs += VisitIsDir ? 0 : 1; return true; };
56 Объявляет — auto TestTempRootCountsEqual = [&](const FString& RootDir, int32 ExpectedFileCount, int32 ExpectedDirCount, const TCHAR* TestDescription) { NumFiles = 0; NumDirs = 0; FileManager.IterateDirectory(*RootDir, CountFilesAndDirs); TestTrue(TestDescription, NumFiles == ExpectedFileCount && NumDirs == ExpectedDirCount); };
63 Объявляет — auto TestRequestedPathsDeleted = [&](const TCHAR* TestDescription) { TestTrue(TestDescription, !FileManager.FileExists(*TestFile1) && !FileManager.DirectoryExists(*TestDir1)); };
68 Вызывает FileManager.MakeDirectory(*TestRoot)
70 Объявляет — const bool bVerbose = true;
71 Объявляет — auto StartSection = [bVerbose](const TCHAR* Section) { if (bVerbose) { UE_LOGF(LogCore, Display, "%ls", Section); } };
78 Объявляет — const float MaxWaitTime = 5.0f;
79 Объявляет — auto WaitForAllTasksAndVerify = [this, MaxWaitTime](FAsyncIODelete& InAsyncIODelete) { bool WaitResult = InAsyncIODelete.WaitForAllTasks(MaxWaitTime); TestTrue(TEXT("WaitForAllTasks timed out"), WaitResult); };
85 Вызывает StartSection(TEXT("Constructing first FAsyncIODelete"))
86 Объявляет — FAsyncIODelete AsyncIODelete(SharedTempRoot);
88 Вызывает StartSection(TEXT("Waiting for tasks to complete when none have been launched should succeed"))
89 Вызывает WaitForAllTasksAndVerify(AsyncIODelete)
91 Вызывает StartSection(TEXT("Moving file and directory from the source location should be finished by the time DeleteFile/DeleteDirectory returns"))
92 Вызывает CreateTestPathsToDelete()
93 Вызывает AsyncIODelete.DeleteFile(TestFile1)
94 Вызывает AsyncIODelete.DeleteDirectory(TestDir1)
95 Вызывает TestRequestedPathsDeleted(TEXT("AsyncIODelete::Delete should have moved the deleted paths before returning."))
97 Объявляет — FString DeletionRoot = FString(AsyncIODelete.GetDeletionRoot());
98 Вызывает StartSection(TEXT("Deleting the temporary files/directories should be finished before WaitForAllTasks returns"))
99 Вызывает WaitForAllTasksAndVerify(AsyncIODelete)
100 Если (bAsyncEnabled)
102   Вызывает TestTrue(TEXT("DeletionRoot is valid after deleting some files"), !DeletionRoot.IsEmpty())
103   Если (!DeletionRoot.IsEmpty())
105     Вызывает TestTempRootCountsEqual(DeletionRoot, 0, 0, TEXT("AsyncIODelete should have deleted the moved paths before WaitForAllTasks returned."))
109 Вызывает StartSection(TEXT("Two FAsyncIODelete constructed at once should be legal, as long as they have different TempRoots"))
110 Объявляет — FAsyncIODelete AsyncIODelete2(SharedTempRoot2);
112 Вызывает StartSection(TEXT("Use the pause feature to verify that the paths are indeed moved into the TempRoot"))
113 Вызывает AsyncIODelete2.SetDeletesPaused(true)
114 Вызывает CreateTestPathsToDelete()
115 Вызывает AsyncIODelete2.DeleteFile(TestFile1)
116 Вызывает AsyncIODelete2.DeleteDirectory(TestDir1)
117 Вызывает TestRequestedPathsDeleted(TEXT("AsyncIODelete::Delete should have moved the deleted paths before returning even when paused."))
118 Вызывает WaitForAllTasksAndVerify(AsyncIODelete2)
119 Объявляет — FString DeletionRoot2 = FString(AsyncIODelete2.GetDeletionRoot());
120 Если (bAsyncEnabled)
122   Вызывает TestTrue(TEXT("DeletionRoot is valid after deleting some files"), !DeletionRoot2.IsEmpty())
123   Если (!DeletionRoot2.IsEmpty())
125     Вызывает TestTempRootCountsEqual(DeletionRoot2, 1, 1, TEXT("AsyncIODelete should not have deleted the moved paths because it is paused."))
128 Вызывает AsyncIODelete2.SetDeletesPaused(false)
129 Вызывает WaitForAllTasksAndVerify(AsyncIODelete2)
130 Если (bAsyncEnabled)
132   Если (!DeletionRoot2.IsEmpty())
134     Вызывает TestTempRootCountsEqual(DeletionRoot2, 0, 0, TEXT("AsyncIODelete should have deleted the moved paths after unpausing."))
138 Вызывает StartSection(TEXT("Verify Teardown() deletes the TempRoot and Setup() creates it"))
139 Вызывает AsyncIODelete2.Teardown()
140 Если (bAsyncEnabled)
142   Вызывает TestTrue(TEXT("AsyncIODelete::Teardown should have deleted its TempRoot."), !FileManager.DirectoryExists(*SharedTempRoot2))
144 Вызывает AsyncIODelete2.Setup()
145 Записывает в DeletionRoot2 значение AsyncIODelete2.GetDeletionRoot()
146 Если (bAsyncEnabled)
148   Вызывает TestTrue(TEXT("AsyncIODelete::Setup should have created its TempRoot."), !DeletionRoot2.IsEmpty() && FileManager.DirectoryExists(*SharedTempRoot2) && FileManager.DirectoryExists(*DeletionRoot2))
152 Вызывает StartSection(TEXT("Manual setup works as long as you call SetTempRoot before Setup"))
153 Объявляет — FAsyncIODelete AsyncIODelete3;
154 Вызывает AsyncIODelete3.SetTempRoot(SharedTempRoot3)
155 Вызывает AsyncIODelete3.Setup()
156 Объявляет — FString DeletionRoot3 = FString(AsyncIODelete3.GetDeletionRoot());
157 Если (bAsyncEnabled)
159   Вызывает TestTrue(TEXT("Setup should have created the TempRoot."), !DeletionRoot3.IsEmpty() && FileManager.DirectoryExists(*SharedTempRoot3) && FileManager.DirectoryExists(*DeletionRoot3))
163 Вызывает StartSection(TEXT("Check that even after Setup, waiting for tasks to complete when none have been launched should succeed"))
164 Вызывает WaitForAllTasksAndVerify(AsyncIODelete)
166 Вызывает StartSection(TEXT("Changing TempRoot and then deleting a file works"))
167 Вызывает CreateTestPathsToDelete()
168 Вызывает AsyncIODelete3.DeleteFile(TestFile1)
169 Вызывает AsyncIODelete3.DeleteDirectory(TestDir1)
170 Вызывает AsyncIODelete3.SetTempRoot(SharedTempRoot4)
171 Если (bAsyncEnabled)
173   Вызывает TestTrue(TEXT("SetTempRoot should have deleted the old TempRoot."), !FileManager.DirectoryExists(*SharedTempRoot3))
176 Вызывает CreateTestPathsToDelete()
177 Вызывает AsyncIODelete3.DeleteFile(TestFile1)
178 Вызывает AsyncIODelete3.DeleteDirectory(TestDir1)
179 Вызывает TestRequestedPathsDeleted(TEXT("AsyncIODelete::Delete should have worked after changing the TempRoot."))
180 Объявляет — FString DeletionRoot4 = FString(AsyncIODelete3.GetDeletionRoot());
181 Если (bAsyncEnabled)
183   Вызывает TestTrue(TEXT("Delete should have created the new TempRoot after SetTempRoot."), !DeletionRoot4.IsEmpty() && FileManager.DirectoryExists(*SharedTempRoot4) && FileManager.DirectoryExists(*DeletionRoot4))
186 Вызывает WaitForAllTasksAndVerify(AsyncIODelete3)
187 Если (bAsyncEnabled)
189   Вызывает TestTempRootCountsEqual(DeletionRoot4, 0, 0, TEXT("AsyncIODelete::Delete should have created the tasks to delete moved files after changing the TempRoot."))
192 Вызывает StartSection(TEXT("Attempting to delete a parent directory of the temproot, the temproot itself, or a child inside of it fails"))
193 Если (bAsyncEnabled && !DeletionRoot4.IsEmpty())
195   Объявляет — FString SubDirInTempRoot4 = FPaths::Combine(DeletionRoot4, TEXT("SubDir"));
196   Вызывает FileManager.MakeDirectory(*SubDirInTempRoot4, bApplyToTreeTrue)
197   Вызывает TestFalse(TEXT("AsyncIODelete should refuse to delete a parent of its TempRoot."), AsyncIODelete3.DeleteDirectory(TestRoot))
198   Вызывает TestFalse(TEXT("AsyncIODelete should refuse to delete its TempRoot."), AsyncIODelete3.DeleteDirectory(DeletionRoot4))
199   Вызывает TestFalse(TEXT("AsyncIODelete should refuse to delete its SharedTempRoot."), AsyncIODelete3.DeleteDirectory(SharedTempRoot4))
200   Вызывает TestFalse(TEXT("AsyncIODelete should refuse to delete a child of its TempRoot."), AsyncIODelete3.DeleteDirectory(SubDirInTempRoot4))
203 Если (bAsyncEnabled)
205   Вызывает TestTrue(TEXT("AsyncIODelete destructor should have deleted its TempRoot."), !FileManager.DirectoryExists(*SharedTempRoot) && !FileManager.DirectoryExists(*SharedTempRoot2) && !FileManager.DirectoryExists(*SharedTempRoot3) && !FileManager.DirectoryExists(*SharedTempRoot4))
211 Объявляет — FString SharedTempRoot5 = FPaths::Combine(TestRoot, TEXT("TempRoot5"));
212 Если (bAsyncEnabled)
214   Вызывает StartSection(TEXT("Two AsyncIODeletes in the same SharedTempRoot do not delete each other's TempRoots."))
215   Объявляет — FAsyncIODelete Async1(SharedTempRoot5);
216   Вызывает Async1.Setup()
217   Объявляет — FString TempRoot1 = FString(Async1.GetDeletionRoot());
218   Вызывает TestTrue(TEXT("Async1 creates its root."), !TempRoot1.IsEmpty() && FileManager.DirectoryExists(*TempRoot1))
219   Объявляет — FString DeletionRoot2;
221   Объявляет — FAsyncIODelete Async2(SharedTempRoot5);
222   Вызывает Async2.Setup()
223   Записывает в DeletionRoot2 значение FString(Async2.GetDeletionRoot())
224   Вызывает TestTrue(TEXT("Async2 creates its root."), !DeletionRoot2.IsEmpty() && FileManager.DirectoryExists(*DeletionRoot2))
225   Вызывает TestTrue(TEXT("Async1's root still exists after Async2 Setup."), !TempRoot1.IsEmpty() && FileManager.DirectoryExists(*TempRoot1))
227   Вызывает TestTrue(TEXT("Async2 deletes its root."), DeletionRoot2.IsEmpty() || !FileManager.DirectoryExists(*DeletionRoot2))
228   Вызывает TestTrue(TEXT("Async1's root still exists after Async2 Teardown."), !TempRoot1.IsEmpty() && FileManager.DirectoryExists(*TempRoot1))
230   Вызывает CreateTestPathsToDelete()
231   Вызывает Async1.DeleteFile(TestFile1)
232   Объявляет — FString DeletionRoot3;
234   Объявляет — FAsyncIODelete Async3(SharedTempRoot5);
235   Вызывает Async3.DeleteDirectory(TestDir1)
236   Записывает в DeletionRoot3 значение FString(Async3.GetDeletionRoot())
237   Вызывает TestTrue(TEXT("Async3 creates its root."), !DeletionRoot3.IsEmpty() && FileManager.DirectoryExists(*DeletionRoot3))
238   Вызывает TestTrue(TEXT("Async1's root still exists after Async3 Setup."), !TempRoot1.IsEmpty() && FileManager.DirectoryExists(*TempRoot1))
240   Вызывает TestTrue(TEXT("Async3 deletes its root."), DeletionRoot3.IsEmpty() || !FileManager.DirectoryExists(*DeletionRoot3))
241   Вызывает TestTrue(TEXT("Async1's root still exists after Async3 Teardown."), !TempRoot1.IsEmpty() && FileManager.DirectoryExists(*TempRoot1))
243 Если (bAsyncEnabled)
245   Вызывает TestTrue(TEXT("AsyncIODelete destructor should have deleted its TempRoot."), !FileManager.DirectoryExists(*SharedTempRoot5))
249 Объявляет — FString SharedTempRoot6 = FPaths::Combine(TestRoot, TEXT("TempRoot6"));
250 Если (bAsyncEnabled)
252   Вызывает StartSection(TEXT("AsyncIODelete cleans up a hanging directory from a crashed process."))
253   Объявляет — FString HangingTempRoot = FPaths::Combine(SharedTempRoot6, TEXT("5"));
254   Объявляет — FString HangingTempRootLockFile = HangingTempRoot + FAsyncIODelete::GetLockSuffix();
255   Вызывает FileManager.MakeDirectory(*HangingTempRoot, true /* Tree */)
256   Объявляет — TUniquePtr<FArchive> LockFile(FileManager.CreateFileWriter(*HangingTempRootLockFile));
257   Вызывает LockFile.Reset()
258   Вызывает TestTrue(TEXT("Hanging directory was successfully created."), FileManager.DirectoryExists(*HangingTempRoot) && FileManager.FileExists(*HangingTempRootLockFile))
261   Объявляет — FAsyncIODelete Async(SharedTempRoot6);
262   Вызывает Async.Setup()
263   Объявляет — FString DeletionRoot = FString(Async.GetDeletionRoot());
264   Вызывает TestTrue(TEXT("Async creates its root."), !DeletionRoot.IsEmpty() && FileManager.DirectoryExists(*DeletionRoot))
266   Вызывает TestTrue(TEXT("Async deletes the hanging directory."), !FileManager.DirectoryExists(*SharedTempRoot6))
268 Если (bAsyncEnabled)
270   Вызывает TestTrue(TEXT("AsyncIODelete destructor should have deleted its TempRoot."), !FileManager.DirectoryExists(*SharedTempRoot6))
274 Объявляет — FString SharedTempRoot7 = FPaths::Combine(TestRoot, TEXT("TempRoot7"));
275 Если (bAsyncEnabled)
277   Вызывает StartSection(TEXT("A lock on the shared root prevents AsyncIODeletes from working with it."))
278   Вызывает FAsyncIODelete::SetMaxWaitSecondsForLock(0.02f)
279   Вызывает FileManager.MakeDirectory(*SharedTempRoot7, true /* Tree */)
280   Объявляет — FString SharedTempRoot7LockFileName = SharedTempRoot7 + FAsyncIODelete::GetLockSuffix();
281   Объявляет — TUniquePtr<FArchive> LockFile(FileManager.CreateFileWriter(*SharedTempRoot7LockFileName));
283   Объявляет — FAsyncIODelete AsyncFail(SharedTempRoot7);
284   Вызывает AddExpectedError(SharedTempRoot7, EAutomationExpectedErrorFlags::Contains)
285   Вызывает AsyncFail.Setup()
286   Вызывает TestTrue(TEXT("AsyncIODelete on a locked root is unable to create its deletion root."), AsyncFail.GetDeletionRoot().IsEmpty())
287   Вызывает CreateTestPathsToDelete()
288   Вызывает AsyncFail.DeleteFile(TestFile1)
289   Вызывает AsyncFail.DeleteDirectory(TestDir1)
290   Вызывает TestRequestedPathsDeleted(TEXT("AsyncIODelete that failed due to a locked root should delete its requested paths synchronously."))
291   Вызывает TestTrue(TEXT("AsyncIODelete on a locked root is unable to create its deletion root."), AsyncFail.GetDeletionRoot().IsEmpty())
292   Вызывает TestTempRootCountsEqual(SharedTempRoot7, 0, 0, TEXT("AsyncIODelete that failed due to a locked root should not have created a TempRoot in the locked root."))
294   Вызывает FAsyncIODelete::SetMaxWaitSecondsForLock(-1.f)
295   Вызывает LockFile.Reset()
296   Вызывает FileManager.DeleteDirectory(*SharedTempRoot7, false /* RequireEixsts */, true /* Tree */)
297   Вызывает FileManager.Delete(*SharedTempRoot7LockFileName, false /* RequireEixsts */, true/* EvenReadOnly */, true /* Quiet */)
300 Возвращает true
```

<a id="sym-1119153"></a>

## FAsyncIODeleteTest::RunTest::__anon5e91f3900102

Source/Editor/UnrealEd/Private/Cooker/AsyncIODeleteTest.cpp, строка 46 · function

```
FAsyncIODeleteTest::RunTest::__anon5e91f3900102()
```

Лямбда AST · строки 46–49

```
45 Захват лямбды — [=, &TestFile1, &TestDir1, &FileManager]
47 Вызывает FFileHelper::SaveStringToFile(TestText, *TestFile1)
48 Вызывает FileManager.MakeDirectory(*TestDir1, bApplyToTreeTrue)
```

<a id="sym-1119154"></a>

## FAsyncIODeleteTest::RunTest::__anon5e91f3900202

Source/Editor/UnrealEd/Private/Cooker/AsyncIODeleteTest.cpp, строка 51 · function

```
FAsyncIODeleteTest::RunTest::__anon5e91f3900202(const TCHAR* VisitFilename, bool VisitIsDir)
```

Лямбда AST · строки 51–55

```
50 Захват лямбды — [&NumFiles, &NumDirs]
52 Обновляет NumFiles операцией += с VisitIsDir ? 1 : 0
53 Обновляет NumDirs операцией += с VisitIsDir ? 0 : 1
54 Возвращает true
```

<a id="sym-1119155"></a>

## FAsyncIODeleteTest::RunTest::__anon5e91f3900302

Source/Editor/UnrealEd/Private/Cooker/AsyncIODeleteTest.cpp, строка 57 · function

```
FAsyncIODeleteTest::RunTest::__anon5e91f3900302(const FString& RootDir, int32 ExpectedFileCount, int32 ExpectedDirCount, const TCHAR* TestDescription)
```

Лямбда AST · строки 57–62

```
56 Захват лямбды — [&]
58 Записывает в NumFiles значение 0
59 Записывает в NumDirs значение 0
60 Вызывает FileManager.IterateDirectory(*RootDir, CountFilesAndDirs)
61 Вызывает TestTrue(TestDescription, NumFiles == ExpectedFileCount && NumDirs == ExpectedDirCount)
```

<a id="sym-1119156"></a>

## FAsyncIODeleteTest::RunTest::__anon5e91f3900402

Source/Editor/UnrealEd/Private/Cooker/AsyncIODeleteTest.cpp, строка 64 · function

```
FAsyncIODeleteTest::RunTest::__anon5e91f3900402(const TCHAR* TestDescription)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [&]
65 Вызывает TestTrue(TestDescription, !FileManager.FileExists(*TestFile1) && !FileManager.DirectoryExists(*TestDir1))
```

<a id="sym-1119157"></a>

## FAsyncIODeleteTest::RunTest::__anon5e91f3900502

Source/Editor/UnrealEd/Private/Cooker/AsyncIODeleteTest.cpp, строка 72 · function

```
FAsyncIODeleteTest::RunTest::__anon5e91f3900502(const TCHAR* Section)
```

Лямбда AST · строки 72–77

```
71 Захват лямбды — [bVerbose]
73 Если (bVerbose)
75   Вызывает UE_LOGF(LogCore, Display, "%ls", Section)
```

<a id="sym-1119158"></a>

## FAsyncIODeleteTest::RunTest::__anon5e91f3900602

Source/Editor/UnrealEd/Private/Cooker/AsyncIODeleteTest.cpp, строка 80 · function

```
FAsyncIODeleteTest::RunTest::__anon5e91f3900602(FAsyncIODelete& InAsyncIODelete)
```

Лямбда AST · строки 80–83

```
79 Захват лямбды — [this, MaxWaitTime]
81 Объявляет — bool WaitResult = InAsyncIODelete.WaitForAllTasks(MaxWaitTime);
82 Вызывает TestTrue(TEXT("WaitForAllTasks timed out"), WaitResult)
```

<a id="sym-1119159"></a>

## UE::CompactBinaryTCP::DescribeStatus

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 13 · function

```
const TCHAR * UE::CompactBinaryTCP::DescribeStatus(EConnectionStatus Status)
```

AST · строки 13–24

```
15 Выбор ветви — switch (Status)
17   Ветка EConnectionStatus::Okay
17     Возвращает TEXT("Connection is okay")
18   Ветка EConnectionStatus::Terminated
18     Возвращает TEXT("Connection terminated")
19   Ветка EConnectionStatus::FormatError
19     Возвращает TEXT("Connection received invalidly formatted bytes")
20   Ветка EConnectionStatus::Failed
20     Возвращает TEXT("Operation failed")
21   Ветка EConnectionStatus::Incomplete
21     Возвращает TEXT("Operation is incomplete")
22   Ветка default
22     Вызывает checkNoEntry()
22     Возвращает TEXT("InvalidConnectionStatus")
```

<a id="sym-1119160"></a>

## UE::CompactBinaryTCP::FReceiveBuffer::Reset

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 33 · function

```
void UE::CompactBinaryTCP::FReceiveBuffer::Reset()
```

AST · строки 33–38

```
35 Вызывает Payload.Reset()
36 Записывает в bParsedHeader значение false
37 Записывает в BytesRead значение 0
```

<a id="sym-1119161"></a>

## UE::CompactBinaryTCP::FSendBuffer::Reset

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 40 · function

```
void UE::CompactBinaryTCP::FSendBuffer::Reset()
```

AST · строки 40–47

```
42 Вызывает PendingMessages.Empty()
43 Вызывает Payload.Reset()
44 Записывает в BytesWritten значение 0
45 Записывает в bCreatedPayload значение false
46 Записывает в bSentHeader значение false
```

<a id="sym-1119162"></a>

## UE::CompactBinaryTCP::FCompactBinaryTCPImpl::TryReadPacket

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 52 · prototype

```
EConnectionStatus UE::CompactBinaryTCP::FCompactBinaryTCPImpl::TryReadPacket(FSocket * Socket,FReceiveBuffer & Buffer,TArray<FMarshalledMessage> & Messages,uint64 MaxPacketSize)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119167)

<a id="sym-1119163"></a>

## UE::CompactBinaryTCP::FCompactBinaryTCPImpl::TryCreatePayload

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 54 · prototype

```
bool UE::CompactBinaryTCP::FCompactBinaryTCPImpl::TryCreatePayload(TArray<FMarshalledMessage> & PendingMessages,uint64 MaxPacketSize,FUniqueBuffer & OutBuffer)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119168)

<a id="sym-1119164"></a>

## UE::CompactBinaryTCP::FCompactBinaryTCPImpl::PollSendBytes

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 56 · prototype

```
EConnectionStatus UE::CompactBinaryTCP::FCompactBinaryTCPImpl::PollSendBytes(FSocket * Socket,const void * Data,uint64 DataSize,uint64 & InOutBytesWritten)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119169)

<a id="sym-1119165"></a>

## UE::CompactBinaryTCP::FCompactBinaryTCPImpl::TryWritePacket

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 59 · prototype

```
EConnectionStatus UE::CompactBinaryTCP::FCompactBinaryTCPImpl::TryWritePacket(FSocket * Socket,FSendBuffer & Buffer,TArrayView<FMarshalledMessage> && AppendMessages,uint64 MaxPacketSize)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119170)

Комментарий исходника

```
Note that the elements in AppendMessages are mutated
```

<a id="sym-1119166"></a>

## UE::CompactBinaryTCP::FCompactBinaryTCPImpl::QueueMessage

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 61 · prototype

```
void UE::CompactBinaryTCP::FCompactBinaryTCPImpl::QueueMessage(FSendBuffer & Buffer,FMarshalledMessage && Message)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119171)

<a id="sym-1119167"></a>

## UE::CompactBinaryTCP::FCompactBinaryTCPImpl::TryReadPacket

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 64 · function

```
EConnectionStatus UE::CompactBinaryTCP::FCompactBinaryTCPImpl::TryReadPacket(FSocket * Socket,FReceiveBuffer & Buffer,TArray<FMarshalledMessage> & Messages,uint64 MaxPacketSize)
```

AST · строки 64–160

```
67 Объявляет — int32 BytesRead;
68 Если (!Buffer.bParsedHeader)
72   Объявляет — FPacketHeader MessageHeader;
73   Объявляет — bool bStillAlive = Socket->Recv(reinterpret_cast<uint8*>(&MessageHeader), sizeof(MessageHeader), BytesRead, ESocketReceiveFlags::Peek);
75   Вызывает check(BytesRead <= sizeof(FPacketHeader))
76   Если (BytesRead < sizeof(FPacketHeader))
78     Если (!bStillAlive)
80       Возвращает EConnectionStatus::Terminated
82     Иначе
84       Возвращает EConnectionStatus::Okay
88   Вызывает Socket->Recv(reinterpret_cast<uint8*>(&MessageHeader), sizeof(MessageHeader), BytesRead, ESocketReceiveFlags::None)
90   Вызывает check(BytesRead == sizeof(FPacketHeader))
91   Если (MessageHeader.Magic != MessageHeaderExpectedMagic || (MaxPacketSize > 0 && MessageHeader.Size > MaxPacketSize))
94     Возвращает EConnectionStatus::FormatError
97   Записывает в Buffer.Payload значение FUniqueBuffer::Alloc(MessageHeader.Size)
98   Записывает в Buffer.bParsedHeader значение true
99   Записывает в Buffer.BytesRead значение 0
103 Цикл с условием — while (Buffer.Payload.GetSize() > Buffer.BytesRead)
108   Объявляет — uint64 RemainingSize = Buffer.Payload.GetSize() - Buffer.BytesRead;
111   Объявляет — constexpr uint64 MaxReadSize = 1000 * 1000 * 64;
112   Объявляет — int32 ReadSize = static_cast<int32>(FMath::Min(RemainingSize, MaxReadSize));
113   Объявляет — uint8* ReadData = static_cast<uint8*>(Buffer.Payload.GetData()) + Buffer.BytesRead;
114   Объявляет — bool bConnectionAlive = Socket->Recv(ReadData, ReadSize, BytesRead);
115   Если (BytesRead <= 0)
117     Если (!bConnectionAlive)
119       Возвращает EConnectionStatus::Terminated
121     Иначе
123       Возвращает EConnectionStatus::Okay
127   Вызывает check(BytesRead <= ReadSize)
128   Обновляет Buffer.BytesRead операцией += с BytesRead
133 Объявляет — FSharedBuffer SharedBuffer = Buffer.Payload.MoveToShared();
134 Вызывает Buffer.Reset()
135 Если (ValidateCompactBinary(SharedBuffer, ECbValidateMode::Default) != ECbValidateError::None)
137   Возвращает EConnectionStatus::FormatError
140 Объявляет — FCbFieldIterator It = FCbFieldIterator::MakeRange(SharedBuffer);
141 Цикл с условием — while (It)
143   Объявляет — FMarshalledMessage& Message = Messages.Emplace_GetRef();
144   Объявляет — FCbFieldView MessageTypeView = *It;
145   Записывает в Message.MessageType значение MessageTypeView.AsUuid()
146   Если (MessageTypeView.HasError())
148     Возвращает EConnectionStatus::FormatError
150   Операция — ++It
151   Объявляет — FCbField ObjectField = *It;
152   Записывает в Message.Object значение ObjectField.AsObject()
153   Если (ObjectField.HasError())
155     Возвращает EConnectionStatus::FormatError
157   Операция — ++It
159 Возвращает EConnectionStatus::Okay
```

<a id="sym-1119168"></a>

## UE::CompactBinaryTCP::FCompactBinaryTCPImpl::TryCreatePayload

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 162 · function

```
bool UE::CompactBinaryTCP::FCompactBinaryTCPImpl::TryCreatePayload(TArray<FMarshalledMessage> & PendingMessages,uint64 MaxPacketSize,FUniqueBuffer & OutBuffer)
```

AST с фрагментами · строки 162–215

```
165 Объявляет — int32 NumMessages = PendingMessages.Num();
166 Вызывает checkSlow(NumMessages > 0)
168 Объявляет — int32 NumMessagesTaken = 0;
169 Объявляет — FCbWriter Writer;
170 Объявляет — int32 MaxNumMessagesTaken = NumMessages;
171 Объявляет — int32 RetryCount = 0;
172 Цикл — for (;;)
174   Цикл — for (NumMessagesTaken = 0; NumMessagesTaken < MaxNumMessagesTaken; ++NumMessagesTaken)
176     Объявляет — FMarshalledMessage& Message = PendingMessages[NumMessagesTaken];
177     Если (MaxPacketSize > 0 && RetryCount == 0)
184       Объявляет — constexpr uint64 EstimatedSize = 1000;
185       Если (NumMessagesTaken > 0 && Writer.GetSaveSize() + EstimatedSize > MaxPacketSize)
187         Выходит из ближайшего цикла или switch — break;
190     Операция — Writer << Message.MessageType
191     Операция — Writer << Message.Object
193   Объявляет — uint64 SaveSize = Writer.GetSaveSize();
194   Если (MaxPacketSize > 0 && Writer.GetSaveSize() > MaxPacketSize)
196     Если (NumMessagesTaken == 1)
198       Вызывает UE_LOG(LogSockets, Error, TEXT("Could not WritePacket to Socket. A single message with Guid %s is larger than MaxPacketSize %" UINT64_FMT "."), *PendingMessages[0].MessageType.ToString(), MaxPacketSize)
200       Возвращает false
202     Вызывает check(RetryCount < 1)
203     Записывает в MaxNumMessagesTaken значение NumMessagesTaken - 1
204     Вызывает Writer.Reset()
205     Операция — ++RetryCount
206     Переходит к следующей итерации — continue;
210   Записывает в OutBuffer значение FUniqueBuffer::Alloc(Writer.GetSaveSize())
211   Вызывает Writer.Save(OutBuffer.GetView())
212   Вызывает PendingMessages.RemoveAt(0, NumMessagesTaken)
213   Возвращает true
```

<a id="sym-1119169"></a>

## UE::CompactBinaryTCP::FCompactBinaryTCPImpl::PollSendBytes

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 217 · function

```
EConnectionStatus UE::CompactBinaryTCP::FCompactBinaryTCPImpl::PollSendBytes(FSocket * Socket,const void * Data,uint64 DataSize,uint64 & InOutBytesWritten)
```

AST · строки 217–265

```
220 Вызывает check(DataSize <= MAX_int32)
221 Вызывает check(InOutBytesWritten < DataSize)
223 Объявляет — int32 WriteSize = static_cast<int32>(DataSize - InOutBytesWritten);
224 Объявляет — const uint8* WriteData = static_cast<const uint8*>(Data) + InOutBytesWritten;
225 Объявляет — int32 BytesSent;
226 Объявляет — bool bResult = Socket->Send(WriteData, WriteSize, BytesSent);
227 Если (BytesSent < WriteSize)
229   Объявляет — ESocketErrors Error = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLastErrorCode();
230   Если (BytesSent >= 0)
232     Обновляет InOutBytesWritten операцией += с BytesSent
235   Если (!bResult)
237     Если (Socket->GetConnectionState() != SCS_ConnectionError && (Error == SE_EWOULDBLOCK || Error == SE_TRY_AGAIN))
242       Возвращает EConnectionStatus::Incomplete
245     Вызывает UE_LOGF(LogSockets, Log, "FCompactBinaryTCPImpl::PollSendBytes: Socket->Send(WriteSize==%d) failed with error %d and BytesSent == %d.", WriteSize, (int32)Error, BytesSent)
251     Если (Socket->GetConnectionState() == SCS_ConnectionError)
253       Вызывает UE_LOGF(LogSockets, Error, "Could not WritePacket to Socket. Socket is in the error state.")
254       Возвращает EConnectionStatus::Failed
261   Возвращает EConnectionStatus::Incomplete
263 Записывает в InOutBytesWritten значение 0
264 Возвращает EConnectionStatus::Okay
```

<a id="sym-1119170"></a>

## UE::CompactBinaryTCP::FCompactBinaryTCPImpl::TryWritePacket

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 267 · function

```
EConnectionStatus UE::CompactBinaryTCP::FCompactBinaryTCPImpl::TryWritePacket(FSocket * Socket,FSendBuffer & Buffer,TArrayView<FMarshalledMessage> && AppendMessages,uint64 MaxPacketSize)
```

AST · строки 267–330

```
272 Если (!AppendMessages.IsEmpty())
274   Вызывает Buffer.PendingMessages.Reserve(Buffer.PendingMessages.Num() + AppendMessages.Num())
275   Перебор — for (FMarshalledMessage& NewMessage : AppendMessages)
277     Вызывает Buffer.PendingMessages.Add(MoveTemp(NewMessage))
281 Если (!Socket)
283   Возвращает EConnectionStatus::Terminated
286 Записывает в MaxPacketSize значение MaxPacketSize == 0 ? MaxOSPacketSize : FMath::Min(MaxPacketSize, MaxOSPacketSize)
288 Цикл — for (;;)
290   Если (!Buffer.bCreatedPayload)
292     Если (Buffer.PendingMessages.IsEmpty())
294       Возвращает EConnectionStatus::Okay
296     Если (!TryCreatePayload(Buffer.PendingMessages, MaxPacketSize, Buffer.Payload))
298       Возвращает EConnectionStatus::Failed
300     Записывает в Buffer.bCreatedPayload значение true
301     Записывает в Buffer.BytesWritten значение 0
304   Если (!Buffer.bSentHeader)
306     Объявляет — FPacketHeader MessageHeader;
307     Записывает в MessageHeader.Magic значение MessageHeaderExpectedMagic
308     Записывает в MessageHeader.Size значение Buffer.Payload.GetSize()
309     Объявляет — EConnectionStatus Status = PollSendBytes(Socket, &MessageHeader, sizeof(FPacketHeader), Buffer.BytesWritten);
311     Если (Status != EConnectionStatus::Okay)
313       Возвращает Status
315     Записывает в Buffer.bSentHeader значение true
319   Объявляет — EConnectionStatus Status = PollSendBytes(Socket, Buffer.Payload.GetData(), Buffer.Payload.GetSize(), Buffer.BytesWritten);
321   Если (Status != EConnectionStatus::Okay)
323     Возвращает Status
325   Записывает в Buffer.bCreatedPayload значение false
326   Записывает в Buffer.bSentHeader значение false
327   Вызывает Buffer.Payload.Reset()
```

<a id="sym-1119171"></a>

## UE::CompactBinaryTCP::FCompactBinaryTCPImpl::QueueMessage

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 332 · function

```
void UE::CompactBinaryTCP::FCompactBinaryTCPImpl::QueueMessage(FSendBuffer & Buffer,FMarshalledMessage && Message)
```

AST · строки 332–335

```
334 Вызывает Buffer.PendingMessages.Add(MoveTemp(Message))
```

<a id="sym-1119172"></a>

## UE::CompactBinaryTCP::TryReadPacket

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 337 · function

```
EConnectionStatus UE::CompactBinaryTCP::TryReadPacket(FSocket * Socket,FReceiveBuffer & Buffer,TArray<FMarshalledMessage> & Messages,uint64 MaxPacketSize)
```

Возвращает результат FCompactBinaryTCPImpl::TryReadPacket с аргументами Socket, Buffer, Messages, MaxPacketSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–341

```
340 Возвращает FCompactBinaryTCPImpl::TryReadPacket(Socket, Buffer, Messages, MaxPacketSize)
```

<a id="sym-1119173"></a>

## UE::CompactBinaryTCP::TryWritePacket

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 343 · function

```
EConnectionStatus UE::CompactBinaryTCP::TryWritePacket(FSocket * Socket,FSendBuffer & Buffer,TArray<FMarshalledMessage> && AppendMessages,uint64 MaxPacketSize)
```

AST · строки 343–347

```
346 Возвращает FCompactBinaryTCPImpl::TryWritePacket(Socket, Buffer, MoveTemp(AppendMessages), MaxPacketSize)
```

<a id="sym-1119174"></a>

## UE::CompactBinaryTCP::TryWritePacket

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 349 · function

```
EConnectionStatus UE::CompactBinaryTCP::TryWritePacket(FSocket * Socket,FSendBuffer & Buffer,FMarshalledMessage && AppendMessage,uint64 MaxPacketSize)
```

AST · строки 349–354

```
352 Возвращает FCompactBinaryTCPImpl::TryWritePacket(Socket, Buffer, TArrayView<FMarshalledMessage>(&AppendMessage, 1), MaxPacketSize)
```

<a id="sym-1119175"></a>

## UE::CompactBinaryTCP::QueueMessage

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 356 · function

```
void UE::CompactBinaryTCP::QueueMessage(FSendBuffer & Buffer,FMarshalledMessage && Message)
```

AST · строки 356–359

```
358 Вызывает FCompactBinaryTCPImpl::QueueMessage(Buffer, MoveTemp(Message))
```

<a id="sym-1119176"></a>

## UE::CompactBinaryTCP::TryFlushBuffer

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 361 · function

```
EConnectionStatus UE::CompactBinaryTCP::TryFlushBuffer(FSocket * Socket,FSendBuffer & Buffer,uint64 MaxPacketSize)
```

AST · строки 361–364

```
363 Возвращает FCompactBinaryTCPImpl::TryWritePacket(Socket, Buffer, TArrayView<FMarshalledMessage>(), MaxPacketSize)
```

<a id="sym-1119177"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 368 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FSoftObjectPathSerializationWrapper & Path)
```

Границы Ctags · строки 368–372

```
370 Операция — Writer << Path.Inner.ToString()
371 Возвращает Writer
```

<a id="sym-1119178"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 374 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FSoftObjectPathSerializationWrapper & Path)
```

AST · строки 374–384

```
376 Объявляет — FString PathString;
377 Если (!LoadFromCompactBinary(Field, PathString))
379   Вызывает Path.Inner.Reset()
380   Возвращает false
382 Вызывает Path.Inner.SetPath(PathString)
383 Возвращает true
```

<a id="sym-1119179"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.cpp, строка 386 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::CompactBinaryTCP::FMarshalledMessage & Value)
```

AST · строки 386–406

```
388 Объявляет — bool bOk = !Field.HasError();
389 Обновляет bOk операцией &= с LoadFromCompactBinary(Field["T"], Value.MessageType)
391 Если (bOk)
393   Объявляет — FCbObjectView ValueView = Field["V"].AsObjectView();
394   Обновляет bOk операцией &= с !Field.HasError()
395   Если (bOk)
397     Записывает в Value.Object значение FCbObject::Clone(ValueView)
400 Если (!bOk)
402   Вызывает Value.MessageType.Invalidate()
403   Вызывает Value.Object.Reset()
405 Возвращает bOk
```

<a id="sym-1119180"></a>

## UE::CompactBinaryTCP::DescribeStatus

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 42 · prototype

```
const TCHAR * UE::CompactBinaryTCP::DescribeStatus(EConnectionStatus Status)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119159)

<a id="sym-1119181"></a>

## UE::CompactBinaryTCP::TryReadPacket

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 60 · prototype

```
EConnectionStatus UE::CompactBinaryTCP::TryReadPacket(FSocket * Socket,FReceiveBuffer & Buffer,TArray<FMarshalledMessage> & Messages,uint64 MaxPacketSize=0)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119172)

Комментарий исходника

```
Attempt to read messages from the socket. Returns all messages currently available and returns. Partially
transferred messages are stored in Buffer and can be completed by further calls to TryReadPacket.

@param MaxPacketSize If non-zero, all messages are assumed to be <= and a FormatError is given if they are larger.

@return EConnectionStatus::Okay on success and EConnectionStatus::Terminated or EConnection::FormatError on error.
If EConnectionStatus::Okay is returned, Messages may be empty (no message yet received) or populated.
```

<a id="sym-1119182"></a>

## UE::CompactBinaryTCP::TryWritePacket

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 75 · prototype

```
EConnectionStatus UE::CompactBinaryTCP::TryWritePacket(FSocket * Socket,FSendBuffer & Buffer,TArray<FMarshalledMessage> && AppendMessages,uint64 MaxPacketSize=0)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119173)

Комментарий исходника

```
Attempt to write messages to the socket. If the socket is busy the new messages are stored in Buffer and will be
sent on a future call to TryWritePacket.

@param MaxPacketSize When combining multiple messages into a single packet, messages will stopped being added and
will be pushed into the next packet if the packet size is > this amount. If 0, will use the maximum size allowed
by the socket, which is >= 2^30. If a single message has larger size than MaxPacketSize, EConnectionStatus::Failed
is return and the socket will no longer be usable.

@return EConnectionStatus::Okay on success and all messages have been sent. EConnectionStatus::Incomplete if some
messages could not yet be sent. EConnectionStatus::Failed if connection failed and socket is no longer usable.
```

<a id="sym-1119183"></a>

## UE::CompactBinaryTCP::TryWritePacket

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 77 · prototype

```
EConnectionStatus UE::CompactBinaryTCP::TryWritePacket(FSocket * Socket,FSendBuffer & Buffer,FMarshalledMessage && AppendMessage,uint64 MaxPacketSize=0)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119174)

<a id="sym-1119184"></a>

## UE::CompactBinaryTCP::QueueMessage

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 79 · prototype

```
void UE::CompactBinaryTCP::QueueMessage(FSendBuffer & Buffer,FMarshalledMessage && Message)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119175)

<a id="sym-1119185"></a>

## UE::CompactBinaryTCP::TryFlushBuffer

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 83 · prototype

```
EConnectionStatus UE::CompactBinaryTCP::TryFlushBuffer(FSocket * Socket,FSendBuffer & Buffer,uint64 MaxPacketSize=0)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119176)

Комментарий исходника

```
Attempt to finish sending packets that were previously queued by TryWritePacket
```

<a id="sym-1119186"></a>

## UE::CompactBinaryTCP::FReceiveBuffer::Reset

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 92 · prototype

```
void UE::CompactBinaryTCP::FReceiveBuffer::Reset()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119160)

<a id="sym-1119187"></a>

## UE::CompactBinaryTCP::FSendBuffer::Reset

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 109 · prototype

```
void UE::CompactBinaryTCP::FSendBuffer::Reset()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119161)

<a id="sym-1119188"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 124 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,TSet<KeyType,KeyFuncs,Allocator> & OutValue)
```

AST · строки 124–142

```
126 Вызывает OutValue.Reset()
127 Вызывает OutValue.Reserve(Field.AsArrayView().Num())
128 Объявляет — bool bOk = !Field.HasError();
129 Перебор — for (const FCbFieldView& ElementField : Field)
131   Объявляет — KeyType Key;
132   Если (LoadFromCompactBinary(ElementField, Key))
134     Вызывает OutValue.Add(MoveTemp(Key))
136   Иначе
138     Записывает в bOk значение false
141 Возвращает bOk
```

<a id="sym-1119189"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 146 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const TSet<KeyType,KeyFuncs,Allocator> & Value)
```

Границы Ctags · строки 146–155

```
148 Вызывает Writer.BeginArray()
149 Перебор — for (const KeyType& Key : Value)
151   Операция — Writer << Key
153 Вызывает Writer.EndArray()
154 Возвращает Writer
```

<a id="sym-1119190"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 158 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,TMap<KeyType,ValueType,SetAllocator,KeyFuncs> & OutValue)
```

AST · строки 158–178

```
160 Вызывает OutValue.Reset()
161 Вызывает OutValue.Reserve(Field.AsArrayView().Num())
162 Объявляет — bool bOk = !Field.HasError();
163 Перебор — for (const FCbFieldView& PairField : Field)
165   Обновляет bOk операцией &= с PairField.IsObject()
166   Объявляет — KeyType Key;
167   Если (LoadFromCompactBinary(PairField["K"], Key))
169     Объявляет — ValueType& Value = OutValue.FindOrAdd(MoveTemp(Key));
170     Записывает в bOk значение LoadFromCompactBinary(PairField["V"], Value) & bOk
172   Иначе
174     Записывает в bOk значение false
177 Возвращает bOk
```

<a id="sym-1119191"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 183 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const TMap<KeyType,ValueType,SetAllocator,KeyFuncs> & Value)
```

Границы Ctags · строки 183–195

```
185 Вызывает Writer.BeginArray()
186 Перебор — for (const auto& Pair : Value)
188   Вызывает Writer.BeginObject()
189   Операция — Writer << "K" << Pair.Key
190   Операция — Writer << "V" << Pair.Value
191   Вызывает Writer.EndObject()
193 Вызывает Writer.EndArray()
194 Возвращает Writer
```

<a id="sym-1119192"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 197 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const UE::CompactBinaryTCP::FMarshalledMessage & Value)
```

Границы Ctags · строки 197–204

```
199 Вызывает Writer.BeginObject()
200 Операция — Writer << "T" << Value.MessageType
201 Операция — Writer << "V" << Value.Object
202 Вызывает Writer.EndObject()
203 Возвращает Writer
```

<a id="sym-1119193"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 206 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::CompactBinaryTCP::FMarshalledMessage & Value)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119179)

<a id="sym-1119194"></a>

## FSoftObjectPathSerializationWrapper::operator ==

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 215 · function

```
bool FSoftObjectPathSerializationWrapper::operator ==(const FSoftObjectPathSerializationWrapper & Other) const
```

Результат определяет оператор == для левого операнда Inner и правого операнда Other.Inner.

AST · строки 215–218

```
217 Возвращает Inner == Other.Inner
```

<a id="sym-1119195"></a>

## GetTypeHash

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 219 · function

```
uint32 GetTypeHash(const FSoftObjectPathSerializationWrapper & Wrapper)
```

Возвращает результат GetTypeHash с аргументами Wrapper.Inner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает GetTypeHash(Wrapper.Inner)
```

<a id="sym-1119196"></a>

## operator <<

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 225 · prototype

```
FCbWriter & operator <<(FCbWriter & Writer,const FSoftObjectPathSerializationWrapper & Path)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119177)

<a id="sym-1119197"></a>

## LoadFromCompactBinary

Source/Editor/UnrealEd/Private/Cooker/CompactBinaryTCP.h, строка 226 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,FSoftObjectPathSerializationWrapper & Path)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119178)

<a id="sym-1119198"></a>

## GetCookActivePackageMap

Source/Editor/UnrealEd/Private/Cooker/CookActivePackage.cpp, строка 14 · function

```
TStripedMap<1,uint32,FName> & GetCookActivePackageMap()
```

Границы Ctags · строки 14–37

```
16 Объявляет — static TStripedMap<1, uint32, FName> Map;
18 Ветка препроцессора — #if WITH_ADDITIONAL_CRASH_CONTEXTS
21   Объявляет — static bool bRegistered = []() { FGenericCrashContext::OnAdditionalCrashContextDelegateEx().AddStatic( [](FCrashContextExtendedWriter& Writer, const FAdditionalCrashContextParams& Params) { FName PackageName = Map.FindRef(Params.CrashedThreadId); if (!PackageName.IsNone()) { Writer.AddString(TEXT("ActivePackage"), *WriteToString<256>(PackageName)); } }); return true; }();
36 Возвращает Map
```

<a id="sym-1119199"></a>

## GetCookActivePackageMap::__anonb495343b0102

Source/Editor/UnrealEd/Private/Cooker/CookActivePackage.cpp, строка 22 · function

```
GetCookActivePackageMap::__anonb495343b0102()
```

Лямбда AST · строки 22–33

```
21 Захват лямбды — []
23 Вызывает FGenericCrashContext::OnAdditionalCrashContextDelegateEx().AddStatic( [](FCrashContextExtendedWriter& Writer, const FAdditionalCrashContextParams& Params) { FName PackageName = Map.FindRef(Params.CrashedThreadId); if (!PackageName.IsNone()) { Writer.AddString(TEXT("ActivePackage"), *WriteToString<256>(PackageName)); } })
32 Возвращает true
```

<a id="sym-1119200"></a>

## GetCookActivePackageMap::__anonb495343b0102::__anonb495343b0202

Source/Editor/UnrealEd/Private/Cooker/CookActivePackage.cpp, строка 25 · function

```
GetCookActivePackageMap::__anonb495343b0102::__anonb495343b0202(FCrashContextExtendedWriter& Writer, const FAdditionalCrashContextParams& Params)
```

Лямбда AST · строки 25–31

```
24 Захват лямбды — []
26 Объявляет — FName PackageName = Map.FindRef(Params.CrashedThreadId);
27 Если (!PackageName.IsNone())
29   Вызывает Writer.AddString(TEXT("ActivePackage"), *WriteToString<256>(PackageName))
```

<a id="sym-1119201"></a>

## GetCookActivePackage

Source/Editor/UnrealEd/Private/Cooker/CookActivePackage.cpp, строка 45 · function

```
FName GetCookActivePackage()
```

AST · строки 45–48

```
47 Возвращает GetCookActivePackageMap().FindRef(FPlatformTLS::GetCurrentThreadId())
```

<a id="sym-1119202"></a>

## SetCookActivePackage

Source/Editor/UnrealEd/Private/Cooker/CookActivePackage.cpp, строка 50 · function

```
void SetCookActivePackage(FName PackageName)
```

AST · строки 50–61

```
52 Объявляет — const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
53 Если (PackageName.IsNone())
55   Вызывает GetCookActivePackageMap().Remove(ThreadId)
57 Иначе
59   Вызывает GetCookActivePackageMap().Add(ThreadId, PackageName)
```

<a id="sym-1119203"></a>

## GetCookActivePackageExtension

Source/Editor/UnrealEd/Private/Cooker/CookActivePackage.cpp, строка 63 · function

```
UE::FInheritedContextExtension & GetCookActivePackageExtension()
```

Границы Ctags · строки 63–68

```
65 Объявляет — static UE::FInheritedContextExtension Extension = UE::MakeInheritedContextExtension<&GetCookActivePackage, &SetCookActivePackage>();
67 Возвращает Extension
```

<a id="sym-1119204"></a>

## UE::Cook::FScopedCookActivePackage::FScopedCookActivePackage

Source/Editor/UnrealEd/Private/Cooker/CookActivePackage.cpp, строка 70 · function

```
UE::Cook::FScopedCookActivePackage::FScopedCookActivePackage(FName PackageName,FName PackageTrackingOpsName)
```

Границы Ctags · строки 70–79

```
74 Вызывает SetCookActivePackage(PackageName)
75 Если (!PackageTrackingOpsName.IsNone())
77   Вызывает UE_TRACK_REFERENCING_PACKAGE_ACTIVATE_SCOPE_VARIABLE(TrackingScope, PackageName, PackageTrackingOpsName)
```

<a id="sym-1119205"></a>

## UE::Cook::FScopedCookActivePackage::~FScopedCookActivePackage

Source/Editor/UnrealEd/Private/Cooker/CookActivePackage.cpp, строка 81 · function

```
UE::Cook::FScopedCookActivePackage::~FScopedCookActivePackage()
```

Передаёт управление SetCookActivePackage с аргументами PreviousPackageName. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 81–84

```
83 Вызывает SetCookActivePackage(PreviousPackageName)
```

<a id="sym-1119206"></a>

## UE::Cook::FScopedCookActivePackage::FScopedCookActivePackage

Source/Editor/UnrealEd/Private/Cooker/CookActivePackage.h, строка 23 · prototype

```
UE::Cook::FScopedCookActivePackage::FScopedCookActivePackage(FName PackageName,FName PackageTrackingOpsName)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119204)

<a id="sym-1119207"></a>

## UE::Cook::FScopedCookActivePackage::~FScopedCookActivePackage

Source/Editor/UnrealEd/Private/Cooker/CookActivePackage.h, строка 24 · prototype

```
UE::Cook::FScopedCookActivePackage::~FScopedCookActivePackage()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119205)

<a id="sym-1119208"></a>

## UE::Cook::FScopedCookActivePackage::UE_NONCOPYABLE

Source/Editor/UnrealEd/Private/Cooker/CookActivePackage.h, строка 26 · prototype

```
UE::Cook::FScopedCookActivePackage::UE_NONCOPYABLE(FScopedCookActivePackage)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1119209"></a>

## UE::Cook::FScopedCookActivePackage::UE_TRACK_REFERENCING_PACKAGE_DECLARE_SCOPE_VARIABLE

Source/Editor/UnrealEd/Private/Cooker/CookActivePackage.h, строка 31 · prototype

```
UE::Cook::FScopedCookActivePackage::UE_TRACK_REFERENCING_PACKAGE_DECLARE_SCOPE_VARIABLE(TrackingScope)
```

[Одноимённые определения макроса](macros.md#macro-1996)

<a id="sym-1119210"></a>

## UE::CookAssetRegistryAccessTracker::GetTypeHash

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.cpp, строка 16 · function

```
uint32 UE::CookAssetRegistryAccessTracker::GetTypeHash(const FRecord & Data)
```

AST · строки 16–23

```
18 Объявляет — uint32 Hash = 0;
19 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Data.Platform))
20 Записывает в Hash значение HashCombineFast(Hash, UE::AssetRegistry::GetTypeHash(Data.Filter))
21 Записывает в Hash значение HashCombineFast(Hash, ::GetTypeHash(Data.bAddPackageDependencies))
22 Возвращает Hash
```

<a id="sym-1119211"></a>

## UE::CookAssetRegistryAccessTracker::FRecord::operator ==

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.cpp, строка 25 · function

```
bool UE::CookAssetRegistryAccessTracker::FRecord::operator ==(const FRecord & Other) const
```

AST · строки 25–28

```
27 Возвращает Filter == Other.Filter && Platform == Other.Platform && bAddPackageDependencies == Other.bAddPackageDependencies
```

<a id="sym-1119212"></a>

## UE::CookAssetRegistryAccessTracker::FRecord::operator <

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.cpp, строка 30 · function

```
bool UE::CookAssetRegistryAccessTracker::FRecord::operator <(const FRecord & Other) const
```

AST · строки 30–62

```
32 Если (Filter != Other.Filter)
34   Возвращает Filter < Other.Filter
37 Если (Platform != Other.Platform)
39   Если (Platform == nullptr)
41     Возвращает true
43   Если (Other.Platform == nullptr)
45     Возвращает false
48   Возвращает Platform->PlatformName() < Other.Platform->PlatformName()
51 Если (bAddPackageDependencies != Other.bAddPackageDependencies)
53   Если (!bAddPackageDependencies)
55     Возвращает true
58   Возвращает false
61 Возвращает false
```

<a id="sym-1119213"></a>

## UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::Get

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.cpp, строка 66 · function

```
FCookAssetRegistryAccessTracker & UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::Get()
```

Границы Ctags · строки 66–69

```
68 Возвращает Singleton
```

<a id="sym-1119214"></a>

## UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::Init

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.cpp, строка 71 · function

```
void UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::Init()
```

AST · строки 71–86

```
73 Если (bEnabled)
75   Завершает вызов без значения
78 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
79 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.GetRegistry();
80 Записывает в Handle значение AssetRegistry.OnEnumerateAssetsEvent().AddLambda([this](const FARCompiledFilter& Filter, UE::AssetRegistry::EEnumerateAssetsFlags Flag) { OnEnumerateAssets(Filter, Flag); })
85 Записывает в bEnabled значение true
```

<a id="sym-1119215"></a>

## UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::Init::__anon0124c82a0102

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.cpp, строка 81 · function

```
UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::Init::__anon0124c82a0102(const FARCompiledFilter& Filter, UE::AssetRegistry::EEnumerateAssetsFlags Flag)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [this]
82 Вызывает OnEnumerateAssets(Filter, Flag)
```

<a id="sym-1119216"></a>

## UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::Shutdown

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.cpp, строка 88 · function

```
void UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::Shutdown()
```

AST · строки 88–102

```
90 Если (!bEnabled)
92   Завершает вызов без значения
95 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry")))
97   Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule->GetRegistry();
98   Вызывает AssetRegistry.OnEnumerateAssetsEvent().Remove(Handle)
101 Записывает в bEnabled значение false
```

<a id="sym-1119217"></a>

## UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::GetRecords

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.cpp, строка 104 · function

```
TArray<FRecord> UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::GetRecords(const FName & PackageName,const ITargetPlatform * Platform) const
```

AST · строки 104–133

```
106 Объявляет — TArray<FRecord> PlatformRecords;
109 Объявляет — UE::TUniqueLock RecordsLock(RecordsMutex);
111 Объявляет — const TSet<FRecord>* FoundRecords = AccessRecords.Find(PackageName);
112 Если (!FoundRecords)
114   Возвращает TArray<FRecord>()
117 Записывает в PlatformRecords значение FoundRecords->Array()
120 Цикл — for (TArray<FRecord>::TIterator Iter(PlatformRecords); Iter; ++Iter)
122   Объявляет — FRecord& Record = *Iter;
123   Если (Record.Platform != Platform && Record.Platform != nullptr)
125     Вызывает Iter.RemoveCurrentSwap()
129 Вызывает Algo::Sort(PlatformRecords)
130 Вызывает PlatformRecords.SetNum(Algo::Unique(PlatformRecords))
132 Возвращает PlatformRecords
```

<a id="sym-1119218"></a>

## UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.cpp, строка 135 · function

```
UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker()
```

AST · строки 135–140

```
136 Инициализирует — : AccessRecords() , Handle() , RecordsMutex() , bEnabled(false)
140 Пустое тело функции.
```

<a id="sym-1119219"></a>

## UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::~FCookAssetRegistryAccessTracker

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.cpp, строка 142 · function

```
UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::~FCookAssetRegistryAccessTracker()
```

AST · строки 142–143

```
143 Пустое тело функции.
```

<a id="sym-1119220"></a>

## UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::OnEnumerateAssets

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.cpp, строка 145 · function

```
void UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::OnEnumerateAssets(const FARCompiledFilter & CompiledFilter,UE::AssetRegistry::EEnumerateAssetsFlags Flag)
```

AST · строки 145–187

```
147 Ветка препроцессора — #if UE_WITH_PACKAGE_ACCESS_TRACKING
148   Если (!bEnabled)
150     Завершает вызов без значения
153   Если (FIgnoreScope::ShouldIgnoreAccessTracker())
155     Завершает вызов без значения
158   Объявляет — PackageAccessTracking_Private::FTrackedData* AccumulatedScopeData = PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadAccumulatedData();
159   Если (!AccumulatedScopeData || AccumulatedScopeData->BuildOpName.IsNone())
161     Завершает вызов без значения
164   Объявляет — FName Referencer = AccumulatedScopeData->PackageName;
167   Объявляет — UE::TUniqueLock RecordsLock(RecordsMutex);
169   Объявляет — TSet<FRecord>& Records = AccessRecords.FindOrAdd(Referencer);
170   Объявляет — FRecord NewRecord;
171   Записывает в NewRecord.Platform значение AccumulatedScopeData->TargetPlatform
172   Записывает в NewRecord.bAddPackageDependencies значение FAddPackageDependenciesScope::GetAddPackageDependenciesEnabled()
173   Записывает в NewRecord.Filter значение UE::AssetRegistry::ConvertToNonCompiledFilter(CompiledFilter)
174   Если (!NewRecord.Filter.bIncludeOnlyOnDiskAssets)
176     Вызывает UE_LOGF(LogCook, Warning, "An AssetRegistry query is executing during a package load or save, and it uses an ARFilter with bIncludeOnlyOnDiskAssets=false. " "This will create cookindeterminism since the packages in can vary between cooks. Caller should set bIncludeOnlyOnDiskAssets=true. " "For the recorded dependency we are forcing bIncludeOnlyOnDiskAssets=true. Callstack of the AssetRegistryQuery construction: " )
179     Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Display)
180     Записывает в NewRecord.Filter.bIncludeOnlyOnDiskAssets значение true
182   Вызывает NewRecord.Filter.SortForSaving()
184   Вызывает Records.Add(NewRecord)
```

<a id="sym-1119221"></a>

## UE::CookAssetRegistryAccessTracker::FRecord::operator ==

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.h, строка 28 · prototype

```
bool UE::CookAssetRegistryAccessTracker::FRecord::operator ==(const FRecord & Other) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119211)

<a id="sym-1119222"></a>

## UE::CookAssetRegistryAccessTracker::FRecord::operator <

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.h, строка 29 · prototype

```
bool UE::CookAssetRegistryAccessTracker::FRecord::operator <(const FRecord & Other) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119212)

<a id="sym-1119223"></a>

## UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::Get

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.h, строка 35 · prototype

```
FCookAssetRegistryAccessTracker & UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::Get()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119213)

<a id="sym-1119224"></a>

## UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::Init

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.h, строка 37 · prototype

```
void UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::Init()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119214)

<a id="sym-1119225"></a>

## UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::Shutdown

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.h, строка 38 · prototype

```
void UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::Shutdown()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119216)

<a id="sym-1119226"></a>

## UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::GetRecords

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.h, строка 40 · prototype

```
TArray<FRecord> UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::GetRecords(const FName & PackageName,const ITargetPlatform * Platform) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119217)

<a id="sym-1119227"></a>

## UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.h, строка 43 · prototype

```
UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119218)

<a id="sym-1119228"></a>

## UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::~FCookAssetRegistryAccessTracker

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.h, строка 44 · prototype

```
UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::~FCookAssetRegistryAccessTracker()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119219)

<a id="sym-1119229"></a>

## UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::OnEnumerateAssets

Source/Editor/UnrealEd/Private/Cooker/CookAssetRegistryAccessTracker.h, строка 46 · prototype

```
void UE::CookAssetRegistryAccessTracker::FCookAssetRegistryAccessTracker::OnEnumerateAssets(const FARCompiledFilter & Filter,UE::AssetRegistry::EEnumerateAssetsFlags Flag)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119220)

<a id="sym-1119230"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogConfigBuildDependencyTracker,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1119231"></a>

## UE::ConfigAccessTracking::ToString

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 29 · function

```
TStringBuilder<256> UE::ConfigAccessTracking::ToString(FNameEntryId FileName,FNameEntryId SectionName,FMinimalName ValueName)
```

AST · строки 29–32

```
31 Возвращает TStringBuilder<256>(InPlace, FileName, TEXT(":["), SectionName, TEXT("]:"), FName(ValueName))
```

<a id="sym-1119232"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::Disable

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 34 · function

```
void UE::ConfigAccessTracking::FCookConfigAccessTracker::Disable()
```

AST · строки 34–43

```
36 Если (bEnabled)
38   Вызывает UE::ConfigAccessTracking::RemoveConfigValueReadCallback(OnConfigValueReadCallbackHandle)
39   Записывает в OnConfigValueReadCallbackHandle значение UE::ConfigAccessTracking::FConfigValueReadCallbackId{}
40   Вызывает PackageRecords.Empty()
41   Записывает в bEnabled значение false
```

<a id="sym-1119233"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::IsEnabled

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 45 · function

```
bool UE::ConfigAccessTracking::FCookConfigAccessTracker::IsEnabled() const
```

AST · строки 45–48

```
47 Возвращает bEnabled
```

<a id="sym-1119234"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::DumpStats

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 50 · function

```
void UE::ConfigAccessTracking::FCookConfigAccessTracker::DumpStats() const
```

AST · строки 50–99

```
52 Объявляет — using namespace UE::ConfigAccessTracking;
54 Если (!IsEnabled())
56   Завершает вызов без значения
59 Объявляет — UE::TUniqueLock RecordsScopeLock(RecordsLock);
60 Объявляет — uint64 ReferencingPackageCount = 0;
61 Объявляет — uint64 ReferenceCount = 0;
62 Объявляет — uint64 GlobalReferenceCount = 0;
63 Перебор — for (const TPair<FName, TSet<FConfigAccessData>>& PackageAccessRecord : PackageRecords)
65   Если (PackageAccessRecord.Key == NAME_None)
67     Перебор — for (const FConfigAccessData& AccessedData : PackageAccessRecord.Value)
69       Операция — ++GlobalReferenceCount
72   Иначе
74     Операция — ++ReferencingPackageCount
75     Перебор — for (const FConfigAccessData& AccessedData : PackageAccessRecord.Value)
77       Операция — ++ReferenceCount
81 Вызывает UE_LOGF(LogConfigBuildDependencyTracker, Display, "Config Accesses (%llu referencing packages with a total of %llu unique accesses). %llu unique accesses that were not associated with a package.", ReferencingPackageCount, ReferenceCount, GlobalReferenceCount)
85 Объявляет — constexpr bool bDetailedDump = false;
86 Если (bDetailedDump)
88   Вызывает UE_LOGF(LogConfigBuildDependencyTracker, Display, "=========================================================================")
89   Перебор — for (const TPair<FName, TSet<FConfigAccessData>>& PackageAccessRecord : PackageRecords)
91     Вызывает UE_LOGF(LogConfigBuildDependencyTracker, Display, "%ls:", *PackageAccessRecord.Key.ToString())
92     Перебор — for (const FConfigAccessData& AccessedData : PackageAccessRecord.Value)
94       Вызывает UE_LOGF(LogConfigBuildDependencyTracker, Display, "    %ls", *ToString(AccessedData.FileName, AccessedData.SectionName, AccessedData.ValueName))
```

<a id="sym-1119235"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::GetPackageRecords

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 102 · function

```
TArray<UE::ConfigAccessTracking::FConfigAccessData> UE::ConfigAccessTracking::FCookConfigAccessTracker::GetPackageRecords(FName ReferencerPackage,const ITargetPlatform * TargetPlatform) const
```

AST · строки 102–118

```
104 Объявляет — using namespace UE::ConfigAccessTracking;
106 Объявляет — TArray<FConfigAccessData> Records;
108 Объявляет — UE::TUniqueLock RecordsScopeLock(Singleton.RecordsLock);
109 Объявляет — const TSet<FConfigAccessData>* ReferencerSet = Singleton.PackageRecords.Find(ReferencerPackage);
110 Если (!ReferencerSet)
112   Возвращает TArray<FConfigAccessData>()
114 Записывает в Records значение ReferencerSet->Array()
116 Вызывает SortRecordsAndFilterByPlatform(Records, TargetPlatform)
117 Возвращает Records
```

<a id="sym-1119236"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::GetCookRecords

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 121 · function

```
TArray<UE::ConfigAccessTracking::FConfigAccessData> UE::ConfigAccessTracking::FCookConfigAccessTracker::GetCookRecords() const
```

AST · строки 121–136

```
123 Объявляет — using namespace UE::ConfigAccessTracking;
125 Объявляет — TSet<FConfigAccessData> CookRecords;
127 Объявляет — UE::TUniqueLock RecordsScopeLock(Singleton.RecordsLock);
128 Перебор — for (const TPair<FName, TSet<FConfigAccessData>>& Pair : Singleton.PackageRecords)
130   Вызывает CookRecords.Append(Pair.Value)
133 Объявляет — TArray<FConfigAccessData> ResultRecords = CookRecords.Array();
134 Вызывает Algo::Sort(ResultRecords)
135 Возвращает ResultRecords
```

<a id="sym-1119237"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::GetCookRecords

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 139 · function

```
TArray<UE::ConfigAccessTracking::FConfigAccessData> UE::ConfigAccessTracking::FCookConfigAccessTracker::GetCookRecords(const ITargetPlatform * TargetPlatform) const
```

AST · строки 139–154

```
141 Объявляет — using namespace UE::ConfigAccessTracking;
143 Объявляет — TSet<FConfigAccessData> CookRecords;
145 Объявляет — UE::TUniqueLock RecordsScopeLock(Singleton.RecordsLock);
146 Перебор — for (const TPair<FName, TSet<FConfigAccessData>>& Pair : Singleton.PackageRecords)
148   Вызывает CookRecords.Append(Pair.Value)
151 Объявляет — TArray<FConfigAccessData> Records = CookRecords.Array();
152 Вызывает SortRecordsAndFilterByPlatform(Records, TargetPlatform)
153 Возвращает Records
```

<a id="sym-1119238"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::SortRecordsAndFilterByPlatform

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 156 · function

```
void UE::ConfigAccessTracking::FCookConfigAccessTracker::SortRecordsAndFilterByPlatform(TArray<FConfigAccessData> & Records,const ITargetPlatform * TargetPlatform)
```

AST · строки 156–174

```
160 Цикл — for (TArray<FConfigAccessData>::TIterator Iter(Records); Iter; ++Iter)
162   Объявляет — FConfigAccessData& Record = *Iter;
163   Если (Record.RequestingPlatform != TargetPlatform && Record.RequestingPlatform != nullptr)
165     Вызывает Iter.RemoveCurrentSwap()
167   Иначе
169     Записывает в Record.RequestingPlatform значение nullptr
172 Вызывает Algo::Sort(Records)
173 Вызывает Records.SetNum(Algo::Unique(Records))
```

<a id="sym-1119239"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::AddRecord

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 176 · function

```
void UE::ConfigAccessTracking::FCookConfigAccessTracker::AddRecord(FName PackageName,const UE::ConfigAccessTracking::FConfigAccessData & AccessData)
```

AST · строки 176–181

```
179 Объявляет — UE::TUniqueLock RecordsScopeLock(RecordsLock);
180 Вызывает PackageRecords.FindOrAdd(PackageName).Add(AccessData)
```

<a id="sym-1119240"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::FCookConfigAccessTracker

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 183 · function

```
UE::ConfigAccessTracking::FCookConfigAccessTracker::FCookConfigAccessTracker()
```

AST · строки 183–187

```
185 Записывает в OnConfigValueReadCallbackHandle значение UE::ConfigAccessTracking::AddConfigValueReadCallback(StaticOnConfigValueRead)
186 Записывает в bEnabled значение true
```

<a id="sym-1119241"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::~FCookConfigAccessTracker

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 189 · function

```
UE::ConfigAccessTracking::FCookConfigAccessTracker::~FCookConfigAccessTracker()
```

Передаёт управление Disable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает Disable()
```

<a id="sym-1119242"></a>

## UE::ConfigAccessTracking::FindConfigCacheIniFile

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 194 · function

```
FConfigFile * UE::ConfigAccessTracking::FindConfigCacheIniFile(FName ConfigPlatform,FName FileName)
```

AST · строки 194–216

```
197 Объявляет — FConfigCacheIni* ConfigSystem = FConfigCacheIni::ForPlatform(ConfigPlatform);
201 Объявляет — FConfigFile* ConfigFile = ConfigSystem->FindConfigFile(FileName.ToString());
202 Если (ConfigFile)
204   Возвращает ConfigFile
207 Перебор — for (const FString& ConfigFilename : ConfigSystem->GetFilenames())
209   Записывает в ConfigFile значение ConfigSystem->FindConfigFile(ConfigFilename)
210   Если (ConfigFile->Name == FileName)
212     Возвращает ConfigFile
215 Возвращает nullptr
```

<a id="sym-1119243"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::GetValue

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 218 · function

```
FString UE::ConfigAccessTracking::FCookConfigAccessTracker::GetValue(const FConfigAccessData & AccessData)
```

AST · строки 218–277

```
220 Если (AccessData.SectionName.IsNone() || AccessData.ValueName.IsNone())
222   Возвращает FString()
225 Выбор ветви — switch (AccessData.LoadType)
227   Ветка ELoadType::ConfigSystem
229     Объявляет — FIgnoreScope IgnoreScope;
230     Объявляет — FConfigFile* ConfigFile = FindConfigCacheIniFile(AccessData.GetConfigPlatform(), AccessData.GetFileName());
231     Если (!ConfigFile)
233       Возвращает FString()
235     Объявляет — const FConfigSection* ConfigSection = ConfigFile->FindSection(AccessData.GetSectionName().ToString());
236     Если (!ConfigSection)
238       Возвращает FString()
240     Возвращает MultiValueToString(*ConfigSection, AccessData.GetValueName())
242   Ветка ELoadType::LocalIniFile
243   Ветка ELoadType::LocalSingleIniFile
244   Ветка ELoadType::ExternalIniFile
245   Ветка ELoadType::ExternalSingleIniFile
247     Объявляет — FConfigAccessData PathOnlyData = AccessData.GetPathOnlyData();
248     Объявляет — FConfigAccessData FileOnlyData = PathOnlyData.GetFileOnlyData();
249     Объявляет — uint32 PathOnlyDataHash = GetTypeHash(PathOnlyData);
250     Объявляет — uint32 FileOnlyDataHash = GetTypeHash(FileOnlyData);
252     Объявляет — UE::TUniqueLock ConfigCacheScopeLock(ConfigCacheLock);
253     Если (LoadedConfigFiles.ContainsByHash(FileOnlyDataHash, FileOnlyData))
255       Объявляет — FString* Result = LoadedValues.FindByHash(PathOnlyDataHash, PathOnlyData);
256       Возвращает Result ? *Result : FString()
260     Объявляет — FIgnoreScope IgnoreScope;
261     Объявляет — FConfigFile Buffer;
262     Объявляет — const FConfigFile* LoadedFile = FindOrLoadConfigFile(FileOnlyData, Buffer);
263     Если (!LoadedFile)
265       Возвращает FString()
267     Вызывает RecordValuesFromFile(FileOnlyData, *LoadedFile)
269     Объявляет — UE::TUniqueLock ConfigCacheScopeLock(ConfigCacheLock);
270     Объявляет — FString* Result = LoadedValues.FindByHash(PathOnlyDataHash, PathOnlyData);
271     Возвращает Result ? *Result : FString()
274   Ветка default
275     Возвращает FString()
```

<a id="sym-1119244"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::GetValue

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 279 · function

```
FString UE::ConfigAccessTracking::FCookConfigAccessTracker::GetValue(FStringView AccessDataFullPath)
```

AST · строки 279–282

```
281 Возвращает GetValue(FConfigAccessData::Parse(AccessDataFullPath))
```

<a id="sym-1119245"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::StaticOnConfigValueRead

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 284 · function

```
void UE::ConfigAccessTracking::FCookConfigAccessTracker::StaticOnConfigValueRead(UE::ConfigAccessTracking::FSection * Section,FMinimalName ValueName,const FConfigValue & ConfigValue)
```

AST · строки 284–354

```
287 Если (!Section)
289   Завершает вызов без значения
291 Объявляет — UE::ConfigAccessTracking::FFile* FileAccess = Section->FileAccess.GetReference();
292 Если (!FileAccess)
294   Завершает вызов без значения
296 Объявляет — const FConfigFile* ConfigFile = FileAccess->ConfigFile;
297 Если (!ConfigFile)
299   Завершает вызов без значения
301 Если (!UE::ConfigAccessTracking::IsLoadableLoadType(ConfigFile->LoadType))
303   Завершает вызов без значения
305 Объявляет — FNameEntryId FileName = FileAccess->GetFilenameToLoad().GetComparisonIndex();
306 Если (FileName.IsNone())
308   Завершает вызов без значения
310 Объявляет — FNameEntryId SectionName = Section->SectionName;
311 Если (SectionName.IsNone())
313   Завершает вызов без значения
315 Объявляет — FNameEntryId ConfigPlatform = FileAccess->GetPlatformName().GetComparisonIndex();
317 Объявляет — FName Referencer = NAME_None;
318 Объявляет — const ITargetPlatform* RequestedPlatform = nullptr;
319 Ветка препроцессора — #if UE_WITH_PACKAGE_ACCESS_TRACKING
320   Объявляет — PackageAccessTracking_Private::FTrackedData* AccumulatedScopeData = PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadAccumulatedData();
321   Если (AccumulatedScopeData && !AccumulatedScopeData->BuildOpName.IsNone())
323     Записывает в RequestedPlatform значение AccumulatedScopeData->TargetPlatform
324     Записывает в Referencer значение AccumulatedScopeData->PackageName
326     Если (AccumulatedScopeData->OpName == PackageAccessTrackingOps::NAME_NoAccessExpected)
328       Вызывает UE_LOGF(LogConfigBuildDependencyTracker, Warning, "Object %ls is referencing config value %ls inside of a NAME_NoAccessExpected scope. Programmer should narrow the scope or debug the reference.", *Referencer.ToString(), *ToString(FileName, SectionName, ValueName))
335 Вызывает LLM_SCOPE_BYNAME("ConfigAccessTracking")
336 Объявляет — FConfigAccessData AccessData(ConfigFile->LoadType, ConfigPlatform, FileName, SectionName, ValueName, RequestedPlatform);
337 Объявляет — uint32 ReferencerHash = GetTypeHash(Referencer);
338 Объявляет — uint32 AccessDataHash = GetTypeHash(AccessData);
339 Объявляет — FConfigAccessData FileOnlyData = AccessData.GetFileOnlyData();
340 Объявляет — uint32 FileOnlyHash = GetTypeHash(FileOnlyData);
342 Объявляет — UE::TUniqueLock RecordsScopeLock(Singleton.RecordsLock);
343 Вызывает Singleton.PackageRecords.FindOrAddByHash(ReferencerHash, Referencer).AddByHash(AccessDataHash, MoveTemp(AccessData))
345 Объявляет — bool bNeedRecordValuesFromFile = false;
347 Объявляет — UE::TUniqueLock ConfigCacheScopeLock(Singleton.ConfigCacheLock);
348 Записывает в bNeedRecordValuesFromFile значение !Singleton.LoadedConfigFiles.ContainsByHash(FileOnlyHash, FileOnlyData)
350 Если (bNeedRecordValuesFromFile)
352   Вызывает Singleton.RecordValuesFromFile(FileOnlyData, *ConfigFile)
```

<a id="sym-1119246"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::RecordValuesFromFile

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 356 · function

```
void UE::ConfigAccessTracking::FCookConfigAccessTracker::RecordValuesFromFile(const FConfigAccessData & FileOnlyData,const FConfigFile & ConfigFile)
```

AST · строки 356–384

```
359 Объявляет — FConfigAccessData FullPathData = FileOnlyData.GetFileOnlyData();
361 Объявляет — uint32 FullPathHash = GetTypeHash(FullPathData);
362 Объявляет — bool bAlreadyExists = false;
363 Объявляет — UE::TUniqueLock ConfigCacheScopeLock(ConfigCacheLock);
364 Вызывает LoadedConfigFiles.FindOrAddByHash(FullPathHash, FullPathData, &bAlreadyExists)
365 Если (bAlreadyExists)
367   Завершает вызов без значения
369 Объявляет — FIgnoreScope IgnoreScope;
371 Объявляет — TArray<FName> ValueNames;
372 Перебор — for (const TPair<FString, FConfigSection>& SectionPair : ConfigFile)
374   Записывает в FullPathData.SectionName значение FName(FStringView(SectionPair.Key), NAME_NO_NUMBER_INTERNAL).GetComparisonIndex()
375   Объявляет — const FConfigSection& Section = SectionPair.Value;
376   Вызывает ValueNames.Reset()
377   Вызывает SectionPair.Value.GetKeys(ValueNames)
378   Перебор — for (FName ValueName : ValueNames)
380     Записывает в FullPathData.ValueName значение FMinimalName(ValueName)
381     Записывает в LoadedValues.FindOrAdd(FullPathData) значение MultiValueToString(Section, ValueName)
```

<a id="sym-1119247"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::MultiValueToString

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 386 · function

```
FString UE::ConfigAccessTracking::FCookConfigAccessTracker::MultiValueToString(const FConfigSection & Section,FName ValueName)
```

AST · строки 386–405

```
388 Объявляет — TArray<const FConfigValue*, TInlineAllocator<8>> Values;
389 Вызывает Section.MultiFindPointer(ValueName, Values, true /* bMaintainOrder */)
390 Если (Values.IsEmpty())
392   Возвращает FString()
394 Если (Values.Num() == 1)
396   Возвращает Values[0]->GetValue()
398 Объявляет — TStringBuilder<256> ArrayValueStr;
399 Операция — ArrayValueStr << Values[0]->GetValue()
400 Перебор — for (const FConfigValue* Value : TConstArrayView<const FConfigValue*>(Values).RightChop(1))
402   Операция — ArrayValueStr << TEXT("\n") << Value->GetValue()
404 Возвращает FString(*ArrayValueStr)
```

<a id="sym-1119248"></a>

## UE::ConfigAccessTracking::FindOrLoadConfigFile

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 407 · function

```
const FConfigFile * UE::ConfigAccessTracking::FindOrLoadConfigFile(const FConfigAccessData & AccessData,FConfigFile & Buffer)
```

AST · строки 407–453

```
409 Объявляет — FName ConfigPlatform(AccessData.GetConfigPlatform());
410 Объявляет — FName FileName(AccessData.GetFileName());
412 Выбор ветви — switch (AccessData.LoadType)
414   Ветка ELoadType::ConfigSystem
416     Возвращает FindConfigCacheIniFile(ConfigPlatform, FileName)
418   Ветка ELoadType::LocalIniFile
419     Если (FConfigCacheIni::LoadLocalIniFile(Buffer, *WriteToString<128>(FileName), true /* bIsBaseIniName */, *WriteToString<64>(ConfigPlatform)))
422       Возвращает &Buffer
424     Возвращает nullptr
425   Ветка ELoadType::LocalSingleIniFile
426     Если (FConfigCacheIni::LoadLocalIniFile(Buffer, *WriteToString<128>(FileName), false /* bIsBaseIniName */, *WriteToString<64>(ConfigPlatform)))
429       Возвращает &Buffer
431     Возвращает nullptr
432   Ветка ELoadType::ExternalIniFile
436     Если (FConfigCacheIni::LoadLocalIniFile(Buffer, *WriteToString<128>(FileName), true /* bIsBaseIniName */, *WriteToString<64>(ConfigPlatform)))
439       Возвращает &Buffer
441     Возвращает nullptr
442   Ветка ELoadType::ExternalSingleIniFile
444     Если (FConfigCacheIni::LoadLocalIniFile(Buffer, *WriteToString<128>(FileName), false /* bIsBaseIniName */, *WriteToString<64>(ConfigPlatform)))
447       Возвращает &Buffer
449     Возвращает nullptr
450   Ветка default
451     Возвращает nullptr
```

<a id="sym-1119249"></a>

## UE::ConfigAccessTracking::IsLoadableLoadType

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 456 · function

```
bool UE::ConfigAccessTracking::IsLoadableLoadType(ELoadType LoadType)
```

AST · строки 456–469

```
458 Выбор ветви — switch (LoadType)
460   Ветка ELoadType::ConfigSystem
461   Ветка ELoadType::LocalIniFile
462   Ветка ELoadType::LocalSingleIniFile
463   Ветка ELoadType::ExternalIniFile
464   Ветка ELoadType::ExternalSingleIniFile
465     Возвращает true
466   Ветка default
467     Возвращает false
```

<a id="sym-1119250"></a>

## UE::ConfigAccessTracking::FConfigAccessTrackingCollector::ClientTick

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 479 · function

```
void UE::ConfigAccessTracking::FConfigAccessTrackingCollector::ClientTick(UE::Cook::FMPCollectorClientTickContext & Context)
```

AST · строки 479–509

```
481 Объявляет — using namespace UE::ConfigAccessTracking;
483 Если (!Context.IsFlush())
485   Завершает вызов без значения
488 Объявляет — TArray<FConfigAccessData> Records = FCookConfigAccessTracker::Get().GetCookRecords();
490 Объявляет — FCbWriter Writer;
491 Вызывает Writer.BeginObject()
492 Вызывает Writer.SetName(ConfigDependencyCollectorRecordsName)
493 Вызывает Writer.BeginArray()
494 Перебор — for (FConfigAccessData& Record : Records)
496   Вызывает Writer.BeginArray()
497   Объявляет — uint8 LoadType = static_cast<uint8>(Record.LoadType);
498   Объявляет — FName ConfigPlatform(Record.GetConfigPlatform());
499   Объявляет — FName FileName(Record.GetFileName());
500   Объявляет — FName SectionName(Record.GetSectionName());
501   Объявляет — FName ValueName(Record.GetValueName());
502   Операция — Writer << LoadType << ConfigPlatform << FileName << SectionName << ValueName << Context.PlatformToInt(Record.RequestingPlatform)
504   Вызывает Writer.EndArray()
506 Вызывает Writer.EndArray()
507 Вызывает Writer.EndObject()
508 Вызывает Context.AddMessage(Writer.Save().AsObject())
```

<a id="sym-1119251"></a>

## UE::ConfigAccessTracking::FConfigAccessTrackingCollector::ServerReceiveMessage

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.cpp, строка 511 · function

```
void UE::ConfigAccessTracking::FConfigAccessTrackingCollector::ServerReceiveMessage(UE::Cook::FMPCollectorServerMessageContext & Context,FCbObjectView Message)
```

AST · строки 511–551

```
514 Объявляет — using namespace UE::ConfigAccessTracking;
516 Объявляет — FCookConfigAccessTracker& Tracker = FCookConfigAccessTracker::Get();
518 Объявляет — FCbFieldView RecordsField = Message[ConfigDependencyCollectorRecordsName];
519 Объявляет — FCbArrayView RecordsView = RecordsField.AsArrayView();
520 Если (RecordsField.HasError())
522   Вызывает UE_LOGF(LogCook, Error, "Corrupt message received from CookWorker when replicating ConfigDependencies. FalsePositiveIncrementalSkips may occur in next cook.")
524   Завершает вызов без значения
526 Перебор — for (FCbFieldView RecordField : RecordsView)
528   Объявляет — FCbArrayView RecordArray = RecordField.AsArrayView();
529   Объявляет — FCbFieldViewIterator RecordIt = RecordArray.CreateViewIterator();
530   Объявляет — FConfigAccessData Record;
532   Записывает в Record.LoadType значение static_cast<ELoadType>(RecordIt.AsUInt8())
533   Операция — ++RecordIt
534   Записывает в Record.ConfigPlatform значение FName(RecordIt.AsString()).GetComparisonIndex()
535   Операция — ++RecordIt
536   Записывает в Record.FileName значение FName(RecordIt.AsString()).GetComparisonIndex()
537   Операция — ++RecordIt
538   Записывает в Record.SectionName значение FName(RecordIt.AsString(), NAME_NO_NUMBER_INTERNAL).GetComparisonIndex()
539   Операция — ++RecordIt
540   Записывает в Record.ValueName значение FMinimalName(FName(RecordIt.AsString()))
541   Операция — ++RecordIt
542   Записывает в Record.RequestingPlatform значение Context.IntToPlatform(RecordIt.AsUInt8())
543   Если (RecordIt.HasError())
545     Вызывает UE_LOGF(LogCook, Error, "Corrupt message received from CookWorker when replicating ConfigDependencies. FalsePositiveIncrementalSkips may occur in next cook.")
547     Завершает вызов без значения
549   Вызывает Tracker.AddRecord(NAME_None, Record)
```

<a id="sym-1119252"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::Get

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 38 · function

```
FCookConfigAccessTracker & UE::ConfigAccessTracking::FCookConfigAccessTracker::Get()
```

Границы Ctags · строки 38–38

```
38 Возвращает Singleton
```

<a id="sym-1119253"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::Disable

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 40 · prototype

```
void UE::ConfigAccessTracking::FCookConfigAccessTracker::Disable()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119232)

<a id="sym-1119254"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::IsEnabled

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 41 · prototype

```
bool UE::ConfigAccessTracking::FCookConfigAccessTracker::IsEnabled() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119233)

<a id="sym-1119255"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::DumpStats

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 42 · prototype

```
void UE::ConfigAccessTracking::FCookConfigAccessTracker::DumpStats() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119234)

<a id="sym-1119256"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::GetPackageRecords

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 47 · prototype

```
TArray<FConfigAccessData> UE::ConfigAccessTracking::FCookConfigAccessTracker::GetPackageRecords(FName ReferencerPackage,const ITargetPlatform * TargetPlatform) const
```

Комментарий исходника

```
Get records requested for the given package and given platform, including RequestingPlatform=nullptr.
Returned records are SORTED by FConfigAccessData::operator<.
```

<a id="sym-1119257"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::GetCookRecords

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 52 · prototype

```
TArray<FConfigAccessData> UE::ConfigAccessTracking::FCookConfigAccessTracker::GetCookRecords() const
```

Комментарий исходника

```
Get records for all requesting packages, including records not associated with a package.
Returned records are SORTED by FConfigAccessData::operator<.
```

<a id="sym-1119258"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::GetCookRecords

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 59 · prototype

```
TArray<FConfigAccessData> UE::ConfigAccessTracking::FCookConfigAccessTracker::GetCookRecords(const ITargetPlatform * TargetPlatform) const
```

Комментарий исходника

```
Get records requested for all requesting packages, including records not associated with a package,
but filtered by the given TargetPlatform. Includes records requested with no RequestingPlatform.
TargetPlatform==nullptr returns only records requested with no RequestingPlatform.
Returned records are SORTED by FConfigAccessData::operator<.
```

<a id="sym-1119259"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::AddRecord

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 61 · prototype

```
void UE::ConfigAccessTracking::FCookConfigAccessTracker::AddRecord(FName PackageName,const FConfigAccessData & Data)
```

Комментарий исходника

```
Add a record as if requested by the given package, or not associated with a package if PackageName.IsNone().
```

<a id="sym-1119260"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::GetValue

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 64 · prototype

```
FString UE::ConfigAccessTracking::FCookConfigAccessTracker::GetValue(const FConfigAccessData & AccessData)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119243)

Комментарий исходника

```
Lookup in GConfig, LoadConfigFile, or in already-cached values a value indicated by an FConfigAccessData.
```

<a id="sym-1119261"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::GetValue

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 66 · prototype

```
FString UE::ConfigAccessTracking::FCookConfigAccessTracker::GetValue(FStringView AccessDataFullPath)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119244)

Комментарий исходника

```
Unmarshal a FConfigAccessData.FullPathToString string back to an FConfigAccessData and lookup its value.
```

<a id="sym-1119262"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::FCookConfigAccessTracker

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 69 · prototype

```
UE::ConfigAccessTracking::FCookConfigAccessTracker::FCookConfigAccessTracker()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119240)

<a id="sym-1119263"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::~FCookConfigAccessTracker

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 70 · prototype

```
UE::ConfigAccessTracking::FCookConfigAccessTracker::~FCookConfigAccessTracker()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119241)

<a id="sym-1119264"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::RecordValuesFromFile

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 72 · prototype

```
void UE::ConfigAccessTracking::FCookConfigAccessTracker::RecordValuesFromFile(const FConfigAccessData & FileOnlyData,const FConfigFile & ConfigFile)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119246)

<a id="sym-1119265"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::StaticOnConfigValueRead

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 75 · prototype

```
void UE::ConfigAccessTracking::FCookConfigAccessTracker::StaticOnConfigValueRead(UE::ConfigAccessTracking::FSection * Section,FMinimalName ValueName,const FConfigValue & ConfigValue)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119245)

Комментарий исходника

```
Track object reference reads
```

<a id="sym-1119266"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::SortRecordsAndFilterByPlatform

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 79 · prototype

```
void UE::ConfigAccessTracking::FCookConfigAccessTracker::SortRecordsAndFilterByPlatform(TArray<FConfigAccessData> & Records,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119238)

Комментарий исходника

```
Helper function for GetRecords functions.
```

<a id="sym-1119267"></a>

## UE::ConfigAccessTracking::FCookConfigAccessTracker::MultiValueToString

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 82 · prototype

```
FString UE::ConfigAccessTracking::FCookConfigAccessTracker::MultiValueToString(const FConfigSection & Section,FName ValueName)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119247)

<a id="sym-1119268"></a>

## UE::ConfigAccessTracking::FindOrLoadConfigFile

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 105 · prototype

```
const FConfigFile * UE::ConfigAccessTracking::FindOrLoadConfigFile(const FConfigAccessData & AccessData,FConfigFile & Buffer)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119248)

Комментарий исходника

```
Find a ConfigFile by name and ConfigPlatform, either in GConfig or loaded from disk.
@param AccessData Specifies the LoadType, ConfigPlatform, Filename to load.
@param Buffer FConfigFile Buffer that will hold the result if LoadConfigFile was called
@param The discovered configfile, or nullptr.
```

<a id="sym-1119269"></a>

## UE::ConfigAccessTracking::IsLoadableLoadType

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 108 · prototype

```
bool UE::ConfigAccessTracking::IsLoadableLoadType(ELoadType LoadType)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119249)

Комментарий исходника

```
Return whether LoadType is a type that can be loaded by FindOrLoadConfigFile.
```

<a id="sym-1119270"></a>

## UE::ConfigAccessTracking::FConfigAccessTrackingCollector::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 119 · function

```
FGuid UE::ConfigAccessTracking::FConfigAccessTrackingCollector::GetMessageType() const
```

AST · строки 119–119

```
119 Возвращает MessageType
```

<a id="sym-1119271"></a>

## UE::ConfigAccessTracking::FConfigAccessTrackingCollector::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 120 · function

```
const TCHAR * UE::ConfigAccessTracking::FConfigAccessTrackingCollector::GetDebugName() const
```

Возвращает результат TEXT с аргументами "FConfigAccessTrackingCollector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает TEXT("FConfigAccessTrackingCollector")
```

<a id="sym-1119272"></a>

## UE::ConfigAccessTracking::FConfigAccessTrackingCollector::ClientTick

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 122 · prototype

```
void UE::ConfigAccessTracking::FConfigAccessTrackingCollector::ClientTick(UE::Cook::FMPCollectorClientTickContext & Context)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119250)

<a id="sym-1119273"></a>

## UE::ConfigAccessTracking::FConfigAccessTrackingCollector::ServerReceiveMessage

Source/Editor/UnrealEd/Private/Cooker/CookConfigAccessTracker.h, строка 123 · prototype

```
void UE::ConfigAccessTracking::FConfigAccessTrackingCollector::ServerReceiveMessage(UE::Cook::FMPCollectorServerMessageContext & Context,FCbObjectView Message)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119251)

<a id="sym-1119274"></a>

## UE::Cook::FDeterminismManager::FDeterminismManager

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 18 · function

```
UE::Cook::FDeterminismManager::FDeterminismManager()
```

AST · строки 18–21

```
19 Инициализирует — : PackageData(*this)
20 Пустое тело функции.
```

<a id="sym-1119275"></a>

## UE::Cook::FDeterminismManager::BeginPackage

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 23 · function

```
void UE::Cook::FDeterminismManager::BeginPackage(UPackage * InPackage,const ITargetPlatform * TargetPlatform,ICookedPackageWriter * InOplogProvider)
```

AST · строки 23–37

```
26 Вызывает check(InPackage)
27 Вызывает check(InOplogProvider)
28 Записывает в Package значение InPackage
29 Записывает в OplogProvider значение InOplogProvider
30 Если (!OplogAvailable.IsSet())
32   Записывает в OplogAvailable значение OplogProvider->GetCookCapabilities().bOplogAttachments
35 Вызывает check(PackageData.IsEmpty())
36 Записывает в PackageData.TargetPlatform значение TargetPlatform
```

<a id="sym-1119276"></a>

## UE::Cook::FDeterminismManager::RegisterDeterminismHelper

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 39 · function

```
void UE::Cook::FDeterminismManager::RegisterDeterminismHelper(UObject * SourceObject,const TRefCountPtr<IDeterminismHelper> & DeterminismHelper)
```

AST · строки 39–52

```
42 Если (!DeterminismHelper)
44   Завершает вызов без значения
47 Объявляет — FExportDeterminismData& ExportData = PackageData.FindOrAddExportData(SourceObject);
48 Вызывает ExportData.DeterminismHelpers.Add(DeterminismHelper)
50 Объявляет — FDeterminismConstructDiagnosticsContext Context(ExportData);
51 Вызывает DeterminismHelper->ConstructDiagnostics(Context)
```

<a id="sym-1119277"></a>

## UE::Cook::FDeterminismManager::RecordPackageModified

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 54 · function

```
void UE::Cook::FDeterminismManager::RecordPackageModified(UObject * InPrimaryAsset)
```

AST · строки 54–69

```
56 Записывает в PackageData.bModified значение true
57 Если (InPrimaryAsset && InPrimaryAsset->GetPackage() != Package)
59   Записывает в InPrimaryAsset значение nullptr
61 Записывает в PackageData.PrimaryAsset значение InPrimaryAsset
62 Если (PackageData.PrimaryAsset)
64   Объявляет — FExportDeterminismData& ExportData = PackageData.FindOrAddExportData(PackageData.PrimaryAsset);
65   Записывает в ExportData.bPrimaryAsset значение true
68 Вызывает FetchOldDiagnostics()
```

<a id="sym-1119278"></a>

## UE::Cook::FDeterminismManager::RecordExportModified

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 71 · function

```
void UE::Cook::FDeterminismManager::RecordExportModified(const FString & ExportPathName)
```

AST · строки 71–81

```
73 Объявляет — UObject* Export = StaticFindObject(nullptr, nullptr, *ExportPathName);
74 Если (!Export || Export->GetPackage() != Package)
76   Завершает вызов без значения
79 Объявляет — FExportDeterminismData& ExportData = PackageData.FindOrAddExportData(Export);
80 Записывает в ExportData.bModified значение true
```

<a id="sym-1119279"></a>

## UE::Cook::FDeterminismManager::GetCurrentPackageDiagnosticsAsText

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 83 · function

```
FString UE::Cook::FDeterminismManager::GetCurrentPackageDiagnosticsAsText()
```

AST · строки 83–115

```
85 Если (!OplogAvailable.Get(false /* default value */))
88   Возвращает FString()
91 Вызывает PackageData.Sort()
93 Перебор — for (TPair<UObject*, TUniquePtr<FExportDeterminismData>>& ExportPair : PackageData.Exports)
95   Объявляет — FExportDeterminismData& ExportData = *ExportPair.Value;
96   Вызывает ExportData.Sort()
99 Объявляет — TStringBuilder<256> Logger;
100 Перебор — for (TPair<UObject*, TUniquePtr<FExportDeterminismData>>& ExportPair : PackageData.Exports)
102   Объявляет — FExportDeterminismData& ExportData = *ExportPair.Value;
103   Записывает в ExportData.Logger значение &Logger
104   Перебор — for (TRefCountPtr<IDeterminismHelper>& Helper : ExportData.DeterminismHelpers)
106     Вызывает Helper->OnPackageModified(ExportData)
108   Записывает в ExportData.Logger значение nullptr
110 Если (Logger.ToView().EndsWith('\n'))
112   Вызывает Logger.RemoveSuffix(Logger.ToView().EndsWith(TEXT("\r\n"))? 2 : 1)
114 Возвращает FString(*Logger)
```

<a id="sym-1119280"></a>

## UE::Cook::FDeterminismManager::AppendCommitAttachments

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 117 · function

```
void UE::Cook::FDeterminismManager::AppendCommitAttachments(UE::Cook::Artifact::FAppendPackageMetaDataContext & Context)
```

AST · строки 117–125

```
119 Вызывает PackageData.Sort()
120 Объявляет — FCbWriter Writer;
121 Если (TrySave(Writer))
123   Вызывает Context.SetAttachment(DeterminismManagerName, Writer.Save().AsObject())
```

<a id="sym-1119281"></a>

## UE::Cook::FDeterminismManager::EndPackage

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 127 · function

```
void UE::Cook::FDeterminismManager::EndPackage()
```

AST · строки 127–132

```
129 Записывает в Package значение nullptr
130 Записывает в OplogProvider значение nullptr
131 Записывает в PackageData значение FPackageDeterminismData(*this)
```

<a id="sym-1119282"></a>

## UE::Cook::FDeterminismManager::FetchOldDiagnostics

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 134 · function

```
void UE::Cook::FDeterminismManager::FetchOldDiagnostics()
```

AST · строки 134–142

```
136 Если (!OplogAvailable.Get(false /* default value */))
138   Завершает вызов без значения
140 Объявляет — FCbObject MarshalledData = OplogProvider->GetOplogAttachment(Package->GetFName(), DeterminismManagerName);
141 Вызывает TryLoad(MarshalledData.AsFieldView())
```

<a id="sym-1119283"></a>

## UE::Cook::FDeterminismManager::TrySave

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 144 · function

```
bool UE::Cook::FDeterminismManager::TrySave(FCbWriter & Writer)
```

AST · строки 144–190

```
146 Объявляет — bool bHasValues = false;
148 Вызывает PackageData.Sort()
149 Вызывает Writer.BeginObject()
151 Операция — Writer << "Version" << DeterminismManagerVersion
152 Вызывает Writer.BeginArray("Exports")
153 Объявляет — TStringBuilder<256> ExportPackagePath;
154 Перебор — for (TPair<UObject*, TUniquePtr<FExportDeterminismData>>& ExportPair : PackageData.Exports)
156   Объявляет — UObject* Export = ExportPair.Key;
157   Объявляет — FExportDeterminismData& ExportData = *ExportPair.Value;
158   Если (Export == Package || ExportData.NewDiagnostics.IsEmpty())
160     Переходит к следующей итерации — continue;
162   Вызывает ExportPackagePath.Reset()
163   Вызывает ExportPair.Key->GetPathName(Package, ExportPackagePath)
164   Если (ExportPackagePath.Len() == 0)
166     Переходит к следующей итерации — continue;
169   Записывает в bHasValues значение true
170   Вызывает Writer.BeginArray()
172   Операция — Writer << ExportPackagePath
173   Вызывает Writer.BeginArray()
174   Перебор — for (TPair<FUtf8String, FCbField>& DiagnosticPair : ExportData.NewDiagnostics)
176     Вызывает Writer.BeginArray()
177     Операция — Writer << DiagnosticPair.Key
178     Операция — Writer << DiagnosticPair.Value
179     Вызывает Writer.EndArray()
181   Вызывает Writer.EndArray()
183   Вызывает Writer.EndArray()
185 Вызывает Writer.EndArray()
187 Вызывает Writer.EndObject()
189 Возвращает bHasValues
```

<a id="sym-1119284"></a>

## UE::Cook::FDeterminismManager::TryLoad

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 192 · function

```
bool UE::Cook::FDeterminismManager::TryLoad(FCbFieldView Field)
```

AST · строки 192–245

```
194 Объявляет — int32 Version = Field["Version"].AsInt32();
195 Если (Version != DeterminismManagerVersion)
197   Возвращает false
200 Перебор — for (FCbFieldView ExportPairField : Field["Exports"])
202   Объявляет — FCbFieldViewIterator ExportPairIter = ExportPairField.CreateViewIterator();
203   Объявляет — FString ExportPackagePath;
204   Если (!LoadFromCompactBinary(*ExportPairIter++, ExportPackagePath))
206     Переходит к следующей итерации — continue;
208   Если (ExportPackagePath.IsEmpty())
212     Переходит к следующей итерации — continue;
215   Объявляет — UObject* Export = StaticFindObject(nullptr, Package, *ExportPackagePath);
216   Если (!Export)
218     Переходит к следующей итерации — continue;
220   Объявляет — FExportDeterminismData* AllocatedExportData = nullptr;
221   Объявляет — auto AllocateExportData = [this, Export, &AllocatedExportData]() { if (!AllocatedExportData) { AllocatedExportData = &PackageData.FindOrAddExportData(Export); } return AllocatedExportData; };
230   Объявляет — FCbFieldView DiagnosticArrayField = (*ExportPairIter++);
231   Перебор — for (FCbFieldView DiagnosticPairField : DiagnosticArrayField)
233     Объявляет — FCbFieldViewIterator DiagnosticPairIter = DiagnosticPairField.CreateViewIterator();
234     Объявляет — FUtf8StringView DiagnosticName = (*DiagnosticPairIter).AsString();
235     Если ((*DiagnosticPairIter++).HasError())
237       Переходит к следующей итерации — continue;
239     Объявляет — FCbField DiagnosticValue = FCbField::Clone(*DiagnosticPairIter++);
240     Вызывает AllocateExportData()->AddOldDiagnostic(DiagnosticName, DiagnosticValue)
244 Возвращает true
```

<a id="sym-1119285"></a>

## UE::Cook::FDeterminismManager::TryLoad::__anon4f2dff2f0102

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 222 · function

```
UE::Cook::FDeterminismManager::TryLoad::__anon4f2dff2f0102()
```

Лямбда AST · строки 222–228

```
221 Захват лямбды — [this, Export, &AllocatedExportData]
223 Если (!AllocatedExportData)
225   Записывает в AllocatedExportData значение &PackageData.FindOrAddExportData(Export)
227 Возвращает AllocatedExportData
```

<a id="sym-1119286"></a>

## UE::Cook::FDeterminismConstructDiagnosticsContext::FDeterminismConstructDiagnosticsContext

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 247 · function

```
UE::Cook::FDeterminismConstructDiagnosticsContext::FDeterminismConstructDiagnosticsContext(FExportDeterminismData & InExportData)
```

AST · строки 247–250

```
248 Инициализирует — : ExportData(InExportData)
249 Пустое тело функции.
```

<a id="sym-1119287"></a>

## UE::Cook::FDeterminismConstructDiagnosticsContext::GetTargetPlatform

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 252 · function

```
const ITargetPlatform * UE::Cook::FDeterminismConstructDiagnosticsContext::GetTargetPlatform()
```

AST · строки 252–255

```
254 Возвращает ExportData.PackageData.TargetPlatform
```

<a id="sym-1119288"></a>

## UE::Cook::FDeterminismConstructDiagnosticsContext::AddDiagnostic

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 257 · function

```
void UE::Cook::FDeterminismConstructDiagnosticsContext::AddDiagnostic(FUtf8StringView DiagnosticName,const FCbField & Value)
```

Передаёт управление ExportData.AddNewDiagnostic с аргументами DiagnosticName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает ExportData.AddNewDiagnostic(DiagnosticName, Value)
```

<a id="sym-1119289"></a>

## UE::Cook::FDeterminismConstructDiagnosticsContext::FullDDCKeysRequested

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 262 · function

```
bool UE::Cook::FDeterminismConstructDiagnosticsContext::FullDDCKeysRequested() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 262–265

```
264 Возвращает false
```

<a id="sym-1119290"></a>

## UE::Cook::FExportDeterminismData::FExportDeterminismData

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 267 · function

```
UE::Cook::FExportDeterminismData::FExportDeterminismData(FPackageDeterminismData & InPackageData,UObject * InExport)
```

AST · строки 267–271

```
268 Инициализирует — : PackageData(InPackageData) , Export(InExport)
270 Пустое тело функции.
```

<a id="sym-1119291"></a>

## UE::Cook::FExportDeterminismData::IsModified

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 273 · function

```
bool UE::Cook::FExportDeterminismData::IsModified()
```

AST · строки 273–276

```
275 Возвращает bModified
```

<a id="sym-1119292"></a>

## UE::Cook::FExportDeterminismData::IsPrimaryAsset

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 278 · function

```
bool UE::Cook::FExportDeterminismData::IsPrimaryAsset()
```

AST · строки 278–281

```
280 Возвращает bPrimaryAsset
```

<a id="sym-1119293"></a>

## UE::Cook::FExportDeterminismData::GetTargetPlatform

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 283 · function

```
const ITargetPlatform * UE::Cook::FExportDeterminismData::GetTargetPlatform()
```

AST · строки 283–286

```
285 Возвращает PackageData.TargetPlatform
```

<a id="sym-1119294"></a>

## UE::Cook::FExportDeterminismData::GetOldDiagnostics

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 288 · function

```
const TMap<FUtf8String,FCbField> & UE::Cook::FExportDeterminismData::GetOldDiagnostics()
```

Границы Ctags · строки 288–292

```
290 Вызывает Sort()
291 Возвращает OldDiagnostics
```

<a id="sym-1119295"></a>

## UE::Cook::FExportDeterminismData::GetNewDiagnostics

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 294 · function

```
const TMap<FUtf8String,FCbField> & UE::Cook::FExportDeterminismData::GetNewDiagnostics()
```

Границы Ctags · строки 294–298

```
296 Вызывает Sort()
297 Возвращает NewDiagnostics
```

<a id="sym-1119296"></a>

## UE::Cook::FExportDeterminismData::AppendLog

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 300 · function

```
void UE::Cook::FExportDeterminismData::AppendLog(FStringView LogText)
```

AST · строки 300–306

```
302 Если (Logger)
304   Вызывает Logger->Append(LogText)
```

<a id="sym-1119297"></a>

## UE::Cook::FExportDeterminismData::AppendDiagnostics

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 308 · function

```
void UE::Cook::FExportDeterminismData::AppendDiagnostics()
```

AST · строки 308–315

```
310 Если (!bAppendedDiagnostics)
312   Вызывает AppendLog(GetCompareText())
313   Записывает в bAppendedDiagnostics значение true
```

<a id="sym-1119298"></a>

## UE::Cook::FExportDeterminismData::GetPackageContext

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 317 · function

```
IDeterminismModifiedPackageContext & UE::Cook::FExportDeterminismData::GetPackageContext()
```

Границы Ctags · строки 317–320

```
319 Возвращает PackageData
```

<a id="sym-1119299"></a>

## UE::Cook::FCompareDiagnosticName::operator ()

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 324 · function

```
bool UE::Cook::FCompareDiagnosticName::operator ()(const FUtf8String & A,const FUtf8String & B) const
```

AST · строки 324–332

```
326 Объявляет — int32 Compare = A.Compare(B, ESearchCase::IgnoreCase);
327 Если (Compare != 0)
329   Возвращает Compare < 0
331 Возвращает A.Compare(B, ESearchCase::CaseSensitive) < 0
```

<a id="sym-1119300"></a>

## UE::Cook::FExportDeterminismData::GetCompareText

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 335 · function

```
FString UE::Cook::FExportDeterminismData::GetCompareText()
```

AST · строки 335–374

```
337 Если (OldDiagnostics.IsEmpty() && NewDiagnostics.IsEmpty())
339   Возвращает FString()
342 Вызывает Sort()
343 Объявляет — TStringBuilder<64> ExportRelPath;
344 Вызывает Export->GetPathName(PackageData.Owner->Package, ExportRelPath)
345 Объявляет — TSet<FUtf8String> Keys;
346 Перебор — for (const TPair<FUtf8String, FCbField>& Pair : OldDiagnostics)
348   Вызывает Keys.Add(Pair.Key)
350 Перебор — for (const TPair<FUtf8String, FCbField>& Pair : NewDiagnostics)
352   Вызывает Keys.Add(Pair.Key)
355 Объявляет — TStringBuilder<256> Text;
356 Перебор — for (const FUtf8String& Key : Keys)
358   Операция — Text << TEXT("'") << ExportRelPath << TEXT("':") << Key << TEXT(":Old Value\n")
359   Объявляет — const FCbField* OldValue = OldDiagnostics.Find(Key);
360   Если (OldValue)
362     Вызывает CompactBinaryToJson(*OldValue, Text)
363     Операция — Text << TEXT("\n")
365   Операция — Text << TEXT("'") << ExportRelPath << TEXT("':") << Key << TEXT(":New Value\n")
366   Объявляет — const FCbField* NewValue = NewDiagnostics.Find(Key);
367   Если (NewValue)
369     Вызывает CompactBinaryToJson(*NewValue, Text)
370     Операция — Text << TEXT("\n")
373 Возвращает FString(Text)
```

<a id="sym-1119301"></a>

## UE::Cook::FExportDeterminismData::AddNewDiagnostic

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 376 · function

```
void UE::Cook::FExportDeterminismData::AddNewDiagnostic(FUtf8StringView DiagnosticName,const FCbField & Value)
```

AST · строки 376–382

```
378 Объявляет — FCbField& StoredField = NewDiagnostics.FindOrAdd(FUtf8String(DiagnosticName));
379 Записывает в StoredField значение Value
380 Вызывает StoredField.MakeOwned()
381 Записывает в bSortDirty значение true
```

<a id="sym-1119302"></a>

## UE::Cook::FExportDeterminismData::AddOldDiagnostic

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 384 · function

```
void UE::Cook::FExportDeterminismData::AddOldDiagnostic(FUtf8StringView DiagnosticName,const FCbField & Value)
```

AST · строки 384–390

```
386 Объявляет — FCbField& StoredField = OldDiagnostics.FindOrAdd(FUtf8String(DiagnosticName));
387 Записывает в StoredField значение Value
388 Вызывает StoredField.MakeOwned()
389 Записывает в bSortDirty значение true
```

<a id="sym-1119303"></a>

## UE::Cook::FExportDeterminismData::Sort

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 392 · function

```
void UE::Cook::FExportDeterminismData::Sort()
```

AST · строки 392–401

```
394 Если (!bSortDirty)
396   Завершает вызов без значения
398 Записывает в bSortDirty значение false
399 Вызывает OldDiagnostics.KeySort(FCompareDiagnosticName())
400 Вызывает NewDiagnostics.KeySort(FCompareDiagnosticName())
```

<a id="sym-1119304"></a>

## UE::Cook::FPackageDeterminismData::FPackageDeterminismData

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 403 · function

```
UE::Cook::FPackageDeterminismData::FPackageDeterminismData(FDeterminismManager & InOwner)
```

AST · строки 403–406

```
404 Инициализирует — : Owner(&InOwner)
405 Пустое тело функции.
```

<a id="sym-1119305"></a>

## UE::Cook::FPackageDeterminismData::GetTargetPlatform

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 408 · function

```
const ITargetPlatform * UE::Cook::FPackageDeterminismData::GetTargetPlatform()
```

AST · строки 408–411

```
410 Возвращает TargetPlatform
```

<a id="sym-1119306"></a>

## UE::Cook::FPackageDeterminismData::GetModifiedExports

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 413 · function

```
const TSet<UObject * > & UE::Cook::FPackageDeterminismData::GetModifiedExports()
```

Границы Ctags · строки 413–417

```
415 Вызывает Sort()
416 Возвращает ModifiedExports
```

<a id="sym-1119307"></a>

## UE::Cook::FPackageDeterminismData::GetPrimaryAsset

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 419 · function

```
UObject * UE::Cook::FPackageDeterminismData::GetPrimaryAsset()
```

AST · строки 419–422

```
421 Возвращает PrimaryAsset
```

<a id="sym-1119308"></a>

## UE::Cook::FPackageDeterminismData::GetExportContext

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 424 · function

```
const IDeterminismModifiedExportContext & UE::Cook::FPackageDeterminismData::GetExportContext(UObject * Export)
```

Границы Ctags · строки 424–433

```
426 Если (!Export || Export->GetPackage() != Owner->Package)
428   Вызывает ensureMsgf(false, TEXT("GetExportContext called with object %s which is not in package %s."), Export ? *Export->GetPathName() : TEXT("<nullptr>"), *Owner->Package->GetName())
430   Записывает в Export значение Owner->Package
432 Возвращает FindOrAddExportData(Export)
```

<a id="sym-1119309"></a>

## UE::Cook::FPackageDeterminismData::FindOrAddExportData

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 435 · function

```
FExportDeterminismData & UE::Cook::FPackageDeterminismData::FindOrAddExportData(UObject * Object)
```

Границы Ctags · строки 435–445

```
437 Вызывает check(Object)
438 Объявляет — TUniquePtr<FExportDeterminismData>& Ptr = Exports.FindOrAdd(Object);
439 Если (!Ptr.IsValid())
441   Вызывает Ptr.Reset(new FExportDeterminismData(*this, Object))
442   Записывает в bSortDirty значение true
444 Возвращает *Ptr
```

<a id="sym-1119310"></a>

## UE::Cook::FPackageDeterminismData::IsEmpty

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 447 · function

```
bool UE::Cook::FPackageDeterminismData::IsEmpty()
```

Возвращает результат Exports.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает Exports.IsEmpty()
```

<a id="sym-1119311"></a>

## UE::Cook::FPackageDeterminismData::Sort

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 452 · function

```
void UE::Cook::FPackageDeterminismData::Sort()
```

AST · строки 452–478

```
454 Если (!bSortDirty)
456   Завершает вызов без значения
458 Записывает в bSortDirty значение false
459 Объявляет — UObject* Package = Owner->Package;
461 Вызывает Exports.KeySort([Package](UObject& A, UObject& B) { TStringBuilder<256> ARelPath; TStringBuilder<256> BRelPath; A.GetPathName(Package, ARelPath); B.GetPathName(Package, BRelPath); return ARelPath.ToView().Compare(BRelPath.ToView(), ESearchCase::IgnoreCase) < 0; })
469 Вызывает ModifiedExports.Reset()
470 Вызывает ModifiedExports.Reserve(Exports.Num())
471 Перебор — for (TPair<UObject*, TUniquePtr<FExportDeterminismData>>& Pair : Exports)
473   Если (Pair.Value->bModified)
475     Вызывает ModifiedExports.Add(Pair.Key)
```

<a id="sym-1119312"></a>

## UE::Cook::FPackageDeterminismData::Sort::__anon4f2dff2f0202

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.cpp, строка 462 · function

```
UE::Cook::FPackageDeterminismData::Sort::__anon4f2dff2f0202(UObject& A, UObject& B)
```

Лямбда AST · строки 462–468

```
461 Захват лямбды — [Package]
463 Объявляет — TStringBuilder<256> ARelPath;
464 Объявляет — TStringBuilder<256> BRelPath;
465 Вызывает A.GetPathName(Package, ARelPath)
466 Вызывает B.GetPathName(Package, BRelPath)
467 Возвращает ARelPath.ToView().Compare(BRelPath.ToView(), ESearchCase::IgnoreCase) < 0
```

<a id="sym-1119313"></a>

## UE::Cook::FDeterminismConstructDiagnosticsContext::FDeterminismConstructDiagnosticsContext

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 31 · prototype

```
UE::Cook::FDeterminismConstructDiagnosticsContext::FDeterminismConstructDiagnosticsContext(FExportDeterminismData & InExportData)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119286)

<a id="sym-1119314"></a>

## UE::Cook::FDeterminismConstructDiagnosticsContext::GetTargetPlatform

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 33 · prototype

```
const ITargetPlatform * UE::Cook::FDeterminismConstructDiagnosticsContext::GetTargetPlatform()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119287)

<a id="sym-1119315"></a>

## UE::Cook::FDeterminismConstructDiagnosticsContext::AddDiagnostic

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 34 · prototype

```
void UE::Cook::FDeterminismConstructDiagnosticsContext::AddDiagnostic(FUtf8StringView DiagnosticName,const FCbField & Value)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119288)

<a id="sym-1119316"></a>

## UE::Cook::FDeterminismConstructDiagnosticsContext::FullDDCKeysRequested

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 36 · prototype

```
bool UE::Cook::FDeterminismConstructDiagnosticsContext::FullDDCKeysRequested() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119289)

<a id="sym-1119317"></a>

## UE::Cook::FExportDeterminismData::FExportDeterminismData

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 50 · prototype

```
UE::Cook::FExportDeterminismData::FExportDeterminismData(FPackageDeterminismData & InPackageData,UObject * InExport)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119290)

<a id="sym-1119318"></a>

## UE::Cook::FExportDeterminismData::IsModified

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 52 · prototype

```
bool UE::Cook::FExportDeterminismData::IsModified()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119291)

<a id="sym-1119319"></a>

## UE::Cook::FExportDeterminismData::IsPrimaryAsset

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 53 · prototype

```
bool UE::Cook::FExportDeterminismData::IsPrimaryAsset()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119292)

<a id="sym-1119320"></a>

## UE::Cook::FExportDeterminismData::GetTargetPlatform

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 54 · prototype

```
const ITargetPlatform * UE::Cook::FExportDeterminismData::GetTargetPlatform()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119293)

<a id="sym-1119321"></a>

## UE::Cook::FExportDeterminismData::GetOldDiagnostics

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 55 · prototype

```
const TMap<FUtf8String,FCbField> & UE::Cook::FExportDeterminismData::GetOldDiagnostics()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119294)

<a id="sym-1119322"></a>

## UE::Cook::FExportDeterminismData::GetNewDiagnostics

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 56 · prototype

```
const TMap<FUtf8String,FCbField> & UE::Cook::FExportDeterminismData::GetNewDiagnostics()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119295)

<a id="sym-1119323"></a>

## UE::Cook::FExportDeterminismData::GetPackageContext

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 57 · prototype

```
IDeterminismModifiedPackageContext & UE::Cook::FExportDeterminismData::GetPackageContext()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119298)

<a id="sym-1119324"></a>

## UE::Cook::FExportDeterminismData::GetCompareText

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 58 · prototype

```
FString UE::Cook::FExportDeterminismData::GetCompareText()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119300)

<a id="sym-1119325"></a>

## UE::Cook::FExportDeterminismData::AppendLog

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 60 · prototype

```
void UE::Cook::FExportDeterminismData::AppendLog(FStringView LogText)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119296)

<a id="sym-1119326"></a>

## UE::Cook::FExportDeterminismData::AppendDiagnostics

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 61 · prototype

```
void UE::Cook::FExportDeterminismData::AppendDiagnostics()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119297)

<a id="sym-1119327"></a>

## UE::Cook::FExportDeterminismData::AddOldDiagnostic

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 63 · prototype

```
void UE::Cook::FExportDeterminismData::AddOldDiagnostic(FUtf8StringView DiagnosticName,const FCbField & Value)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119302)

<a id="sym-1119328"></a>

## UE::Cook::FExportDeterminismData::AddNewDiagnostic

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 64 · prototype

```
void UE::Cook::FExportDeterminismData::AddNewDiagnostic(FUtf8StringView DiagnosticName,const FCbField & Value)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119301)

<a id="sym-1119329"></a>

## UE::Cook::FExportDeterminismData::Sort

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 65 · prototype

```
void UE::Cook::FExportDeterminismData::Sort()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119303)

<a id="sym-1119330"></a>

## UE::Cook::FPackageDeterminismData::FPackageDeterminismData

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 87 · prototype

```
UE::Cook::FPackageDeterminismData::FPackageDeterminismData(FDeterminismManager & InOwner)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119304)

<a id="sym-1119331"></a>

## UE::Cook::FPackageDeterminismData::GetTargetPlatform

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 89 · prototype

```
const ITargetPlatform * UE::Cook::FPackageDeterminismData::GetTargetPlatform()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119305)

<a id="sym-1119332"></a>

## UE::Cook::FPackageDeterminismData::GetModifiedExports

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 90 · prototype

```
const TSet<UObject * > & UE::Cook::FPackageDeterminismData::GetModifiedExports()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119306)

<a id="sym-1119333"></a>

## UE::Cook::FPackageDeterminismData::GetPrimaryAsset

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 91 · prototype

```
UObject * UE::Cook::FPackageDeterminismData::GetPrimaryAsset()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119307)

<a id="sym-1119334"></a>

## UE::Cook::FPackageDeterminismData::GetExportContext

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 92 · prototype

```
const IDeterminismModifiedExportContext & UE::Cook::FPackageDeterminismData::GetExportContext(UObject * Export)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119308)

<a id="sym-1119335"></a>

## UE::Cook::FPackageDeterminismData::IsEmpty

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 94 · prototype

```
bool UE::Cook::FPackageDeterminismData::IsEmpty()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119310)

<a id="sym-1119336"></a>

## UE::Cook::FPackageDeterminismData::Sort

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 95 · prototype

```
void UE::Cook::FPackageDeterminismData::Sort()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119311)

<a id="sym-1119337"></a>

## UE::Cook::FPackageDeterminismData::FindOrAddExportData

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 96 · prototype

```
FExportDeterminismData & UE::Cook::FPackageDeterminismData::FindOrAddExportData(UObject * Object)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119309)

<a id="sym-1119338"></a>

## UE::Cook::FDeterminismManager::FDeterminismManager

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 115 · prototype

```
UE::Cook::FDeterminismManager::FDeterminismManager()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119274)

<a id="sym-1119339"></a>

## UE::Cook::FDeterminismManager::BeginPackage

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 117 · prototype

```
void UE::Cook::FDeterminismManager::BeginPackage(UPackage * InPackage,const ITargetPlatform * TargetPlatform,ICookedPackageWriter * InOplogProvider)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119275)

<a id="sym-1119340"></a>

## UE::Cook::FDeterminismManager::RegisterDeterminismHelper

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 119 · prototype

```
void UE::Cook::FDeterminismManager::RegisterDeterminismHelper(UObject * SourceObject,const TRefCountPtr<IDeterminismHelper> & DeterminismHelper)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119276)

<a id="sym-1119341"></a>

## UE::Cook::FDeterminismManager::RecordPackageModified

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 121 · prototype

```
void UE::Cook::FDeterminismManager::RecordPackageModified(UObject * PrimaryAsset)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119277)

<a id="sym-1119342"></a>

## UE::Cook::FDeterminismManager::RecordExportModified

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 122 · prototype

```
void UE::Cook::FDeterminismManager::RecordExportModified(const FString & ExportPathName)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119278)

<a id="sym-1119343"></a>

## UE::Cook::FDeterminismManager::GetCurrentPackageDiagnosticsAsText

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 123 · prototype

```
FString UE::Cook::FDeterminismManager::GetCurrentPackageDiagnosticsAsText()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119279)

<a id="sym-1119344"></a>

## UE::Cook::FDeterminismManager::AppendCommitAttachments

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 124 · prototype

```
void UE::Cook::FDeterminismManager::AppendCommitAttachments(UE::Cook::Artifact::FAppendPackageMetaDataContext & Context)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119280)

<a id="sym-1119345"></a>

## UE::Cook::FDeterminismManager::EndPackage

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 125 · prototype

```
void UE::Cook::FDeterminismManager::EndPackage()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119281)

<a id="sym-1119346"></a>

## UE::Cook::FDeterminismManager::FetchOldDiagnostics

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 128 · prototype

```
void UE::Cook::FDeterminismManager::FetchOldDiagnostics()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119282)

<a id="sym-1119347"></a>

## UE::Cook::FDeterminismManager::TrySave

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 129 · prototype

```
bool UE::Cook::FDeterminismManager::TrySave(FCbWriter & Writer)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119283)

<a id="sym-1119348"></a>

## UE::Cook::FDeterminismManager::TryLoad

Source/Editor/UnrealEd/Private/Cooker/CookDeterminismManager.h, строка 130 · prototype

```
bool UE::Cook::FDeterminismManager::TryLoad(FCbFieldView Field)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119284)

<a id="sym-1119349"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHiddenDependencies,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1119350"></a>

## UE::Cook::FWhyImportedCollector::FWhyImportedCollector

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 50 · function

```
UE::Cook::FWhyImportedCollector::FWhyImportedCollector(UPackage * InRootPackage)
```

AST · строки 50–56

```
51 Инициализирует — : RootPackage(InRootPackage)
53 Записывает в ArIsObjectReferenceCollector значение true
54 Вызывает SetIsSaving(true)
55 Вызывает SetIsPersistent(true)
```

<a id="sym-1119351"></a>

## UE::Cook::FWhyImportedCollector::Reset

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 58 · function

```
void UE::Cook::FWhyImportedCollector::Reset()
```

AST · строки 58–62

```
60 Вызывает Exports.Reset()
61 Вызывает Imports.Reset()
```

<a id="sym-1119352"></a>

## UE::Cook::FWhyImportedCollector::operator <<

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 63 · function

```
FArchive & UE::Cook::FWhyImportedCollector::operator <<(UObject * & Obj)
```

Границы Ctags · строки 63–78

```
65 Если (Obj)
67   Объявляет — UPackage* Package = Obj->GetPackage();
68   Если (Package == RootPackage)
70     Вызывает Exports.Add(Obj)
72   Иначе
74     Вызывает Imports.Add(FPackageReferenceAndPropertyChain{ Package->GetFName(), ConvertSerializedPropertyChain() })
77 Возвращает *this
```

<a id="sym-1119353"></a>

## UE::Cook::FWhyImportedCollector::operator <<

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 79 · function

```
FArchive & UE::Cook::FWhyImportedCollector::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 79–87

```
81 Объявляет — FName Package = Value.GetLongPackageFName();
82 Если (Package != RootPackage->GetFName() && !Package.IsNone())
84   Вызывает Imports.Add(FPackageReferenceAndPropertyChain{ Package, ConvertSerializedPropertyChain() })
86 Возвращает *this
```

<a id="sym-1119354"></a>

## UE::Cook::FWhyImportedCollector::ConvertSerializedPropertyChain

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 89 · function

```
TArray<FProperty *,TInlineAllocator<1>> UE::Cook::FWhyImportedCollector::ConvertSerializedPropertyChain()
```

AST · строки 89–102

```
91 Объявляет — TArray<FProperty*, TInlineAllocator<1>> Result;
92 Объявляет — const FArchiveSerializedPropertyChain* Chain = GetSerializedPropertyChain();
93 Если (Chain && Chain->GetNumProperties())
95   Вызывает Result.Reserve(Chain->GetNumProperties())
96   Цикл — for (int32 Index = 0; Index < Chain->GetNumProperties(); ++Index)
98     Вызывает Result.Add(Chain->GetPropertyFromRoot(Index))
101 Возвращает Result
```

<a id="sym-1119355"></a>

## UE::Cook::FDiagnostics::AnalyzeHiddenDependencies

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 110 · function

```
void UE::Cook::FDiagnostics::AnalyzeHiddenDependencies(UCookOnTheFlyServer & COTFS,FPackageData & PackageData,TMap<FPackageData *,EInstigator> * DiscoveredDependencies,TMap<FPackageData *,EInstigator> & SaveReferences,TConstArrayView<const ITargetPlatform * > ReachablePlatforms,bool bOnlyEditorOnlyDebug,bool bHiddenDependenciesDebug)
```

AST · строки 110–445

```
115 Объявляет — TOptional<TArray<FName>> ExpectedDependencies;
116 Операция — TOptional<TMap<FName, TMap<UObject*, TArray<FProperty*, TInlineAllocator<1>>>>> ExportsUsingPackageName
117 Объявляет — bool bHasResaved = false;
118 Объявляет — FMultiPackageReaderResults Resave;
119 Объявляет — UPackage* Package = PackageData.GetPackage();
120 Вызывает check(Package)
129 Если (!DiscoveredDependencies)
131   Завершает вызов без значения
133 Перебор — for (const TPair<FPackageData*, EInstigator>& UnsolicitedPair : *DiscoveredDependencies)
135   Объявляет — const FPackageData* Unsolicited = UnsolicitedPair.Key;
136   Объявляет — EInstigator Instigator = UnsolicitedPair.Value;
137   Если (!bHiddenDependenciesDebug && SaveReferences.Contains(Unsolicited))
140     Переходит к следующей итерации — continue;
142   Если (!bOnlyEditorOnlyDebug && Instigator != EInstigator::Unsolicited)
146     Переходит к следующей итерации — continue;
148   Объявляет — FName UnsolicitedPackageName = Unsolicited->GetPackageName();
152   Объявляет — UPackage* UnsolicitedUPackage = FindPackage(nullptr, *WriteToString<256>(UnsolicitedPackageName));
153   Объявляет — bool bSuppressedOnAllPlatforms = true;
154   Перебор — for (const ITargetPlatform* ReachablePlatform : ReachablePlatforms)
156     Если (UnsolicitedUPackage && FCoreUObjectDelegates::ShouldCookPackageForPlatform.IsBound())
158       Если (!FCoreUObjectDelegates::ShouldCookPackageForPlatform.Execute(UnsolicitedUPackage, ReachablePlatform))
160         Переходит к следующей итерации — continue;
163     Объявляет — bool bCookable;
164     Объявляет — bool bExplorable;
165     Объявляет — ESuppressCookReason Reason;
166     Вызывает FRequestCluster::IsRequestCookable(ReachablePlatform, *Unsolicited, COTFS, Reason, bCookable, bExplorable)
167     Если (!bCookable)
169       Переходит к следующей итерации — continue;
171     Записывает в bSuppressedOnAllPlatforms значение false
172     Выходит из ближайшего цикла или switch — break;
174   Если (bSuppressedOnAllPlatforms)
176     Переходит к следующей итерации — continue;
179   Если (PackageData.GetGenerationHelper())
183     Переходит к следующей итерации — continue;
190   Если (!ExpectedDependencies)
192     Вызывает ExpectedDependencies.Emplace()
193     Вызывает COTFS.AssetRegistry->GetDependencies(PackageData.GetPackageName(), *ExpectedDependencies, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::NoRequirements)
196   Если (ExpectedDependencies->Contains(Unsolicited->GetPackageName()))
198     Переходит к следующей итерации — continue;
206   Объявляет — FLinkerLoad* LinkerLoad = Package->GetLinker();
207   Объявляет — FName ClassNameOfUPackage = UPackage::StaticClass()->GetFName();
208   Объявляет — FName ClassPackageOfUPackage = UPackage::StaticClass()->GetOuter()->GetFName();
209   Объявляет — bool bIsImportOfOriginalPackageLoad = false;
210   Если (LinkerLoad)
212     Перебор — for (FObjectImport& Import : LinkerLoad->ImportMap)
214       Если (Import.ClassName == ClassNameOfUPackage && Import.ClassPackage == ClassPackageOfUPackage && Import.OuterIndex.IsNull() && Import.ObjectName == UnsolicitedPackageName)
217         Записывает в bIsImportOfOriginalPackageLoad значение true
218         Выходит из ближайшего цикла или switch — break;
221     Перебор — for (FName SoftPackageReference : LinkerLoad->SoftPackageReferenceList)
223       Если (SoftPackageReference == UnsolicitedPackageName)
225         Записывает в bIsImportOfOriginalPackageLoad значение true
226         Выходит из ближайшего цикла или switch — break;
231   Если (!bHasResaved)
233     Записывает в bHasResaved значение true
234     Объявляет — FSavePackageArgs SaveArgs;
235     Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
236     Записывает в SaveArgs.SaveFlags значение SAVE_NoError // Do not crash the SaveServer on an error | SAVE_BulkDataByReference // EditorDomain saves reference bulkdata from the WorkspaceDomain rather than duplicating it | SAVE_Async
240     Записывает в SaveArgs.bSlowTask значение false
241     Записывает в Resave значение GetSaveExportsAndImports(Package, nullptr, SaveArgs)
244   Если (Resave.Realms[0].bValid)
246     Объявляет — FPackageReaderResults& Realm = Resave.Realms[0];
247     Объявляет — FSoftObjectPath PackagePath(FTopLevelAssetPath(UnsolicitedPackageName, NAME_None), FString());
248     Объявляет — FSoftObjectPath PackageClassPath(UPackage::StaticClass());
249     Объявляет — bool bIsImportOfResavedPackage = false;
250     Объявляет — bool bIsEditorOnlyImportOfResavedPackage = false;
251     Перебор — for (TPair<FSoftObjectPath, FPackageReader::FObjectData>& Pair : Realm.Imports)
253       Если (Pair.Value.ClassPath == PackageClassPath && Pair.Key == PackagePath)
255         Записывает в bIsImportOfResavedPackage значение true
256         Записывает в bIsEditorOnlyImportOfResavedPackage значение Pair.Value.bUsedInGame
257         Выходит из ближайшего цикла или switch — break;
260     Перебор — for (TPair<FName, bool>& Pair : Realm.SoftPackageReferences)
262       Если (Pair.Key == UnsolicitedPackageName)
264         Записывает в bIsImportOfResavedPackage значение true
265         Записывает в bIsEditorOnlyImportOfResavedPackage значение !Pair.Value
266         Выходит из ближайшего цикла или switch — break;
270     Если (bIsImportOfOriginalPackageLoad && !bIsImportOfResavedPackage)
273       Переходит к следующей итерации — continue;
276     Если (bIsEditorOnlyImportOfResavedPackage)
279       Переходит к следующей итерации — continue;
287   Если (bOnlyEditorOnlyDebug)
292     Если (!ExportsUsingPackageName)
294       Вызывает ExportsUsingPackageName.Emplace()
295       Объявляет — TSet<UObject*> Exports;
296       Объявляет — TRingBuffer<UObject*> ExportsQueue;
297       Вызывает ForEachObjectWithPackage(Package, [&Exports, &ExportsQueue](UObject* Object) { if (Object->HasAnyFlags(RF_Public)) { bool bAlreadyExists; Exports.Add(Object, &bAlreadyExists); if (!bAlreadyExists) { ExportsQueue.Add(Object); } } return true; })
310       Объявляет — FWhyImportedCollector Collector(Package);
311       Цикл с условием — while (!ExportsQueue.IsEmpty())
313         Объявляет — UObject* Export = ExportsQueue.PopFrontValue();
314         Вызывает Export->Serialize(Collector)
315         Перебор — for (UObject* Dependency : Collector.Exports)
317           Объявляет — bool bAlreadyExists;
318           Вызывает Exports.Add(Dependency, &bAlreadyExists)
319           Если (!bAlreadyExists)
321             Вызывает ExportsQueue.Add(Dependency)
324         Перебор — for (FPackageReferenceAndPropertyChain& ImportChain : Collector.Imports)
326           Объявляет — TArray<FProperty*, TInlineAllocator<1>>& ExistingChain = ExportsUsingPackageName->FindOrAdd(ImportChain.PackageName).FindOrAdd(Export);
327           Если (ExistingChain.IsEmpty())
329             Записывает в ExistingChain значение MoveTemp(ImportChain.Properties)
332         Вызывает Collector.Reset()
335     Объявляет — TMap<UObject*, TArray<FProperty*, TInlineAllocator<1>>>* ExportsUsingUnsolicited = ExportsUsingPackageName->Find(UnsolicitedPackageName);
336     Объявляет — TStringBuilder<256> WhyReferenced;
338     Объявляет — int32 PackageNameLen = Package->GetName().Len();
339     Если (ExportsUsingUnsolicited)
341       Объявляет — int32 Count = 0;
342       Объявляет — constexpr int32 MaxCount = 3;
343       Операция — WhyReferenced << TEXT("\n\tReferencers:")
344       Перебор — for (TPair<UObject*, TArray<FProperty*, TInlineAllocator<1>>>&Pair : *ExportsUsingUnsolicited)
346         Объявляет — UObject* Export = Pair.Key;
347         Операция — WhyReferenced << TEXT("\n\t\t")
348         Если (Count++ == MaxCount)
350           Операция — WhyReferenced << TEXT("...")
351           Выходит из ближайшего цикла или switch — break;
353         Операция — WhyReferenced << Export->GetClass()->GetPathName() << TEXT(" ")
354         Операция — WhyReferenced << Export->GetPathName().RightChop(PackageNameLen + 1)
355         Операция — WhyReferenced << TEXT("#")
356         Если (Pair.Value.IsEmpty())
358           Операция — WhyReferenced << TEXT("<UnknownProperty>")
360         Иначе
362           Объявляет — int32 NumProperties = Pair.Value.Num();
363           Объявляет — bool bAddedSeparator = false;
364           Цикл — for (int32 PropertyIndex = 0; PropertyIndex < NumProperties; ++PropertyIndex)
366             Объявляет — FProperty* Property = Pair.Value[PropertyIndex];
367             Если (PropertyIndex < NumProperties - 1 && Property->GetFName() == Pair.Value[PropertyIndex + 1]->GetFName() && Property->IsA(FArrayProperty::StaticClass()))
371               Переходит к следующей итерации — continue;
373             Операция — WhyReferenced << Property->GetName() << TEXT("#")
374             Записывает в bAddedSeparator значение true
376           Если (bAddedSeparator)
378             Вызывает WhyReferenced.RemoveSuffix(1)
383     Иначе
387       Операция — enum class EClassPriority { PrimaryUAsset, Asset, Public, Private, Count, }
395       Объявляет — TMap<UClass*, EClassPriority> ObjectClasses;
396       Объявляет — FName PackageLeafName = FName(*FPaths::GetBaseFilename(Package->GetName(), true /* bRemovePath */));
397       Вызывает ForEachObjectWithPackage(Package, [&ObjectClasses, PackageLeafName](UObject* Object) { UClass* Class = Object->GetClass(); EClassPriority NewPriority = EClassPriority::Private; if (Object->IsAsset()) { NewPriority = Object->GetFName() == PackageLeafName ? EClassPriority::PrimaryUAsset : EClassPriority::Asset; } else { NewPriority = Object->HasAnyFlags(RF_Public) ? EClassPriority::Public : EClassPriority::Private; } EClassPriority& OldPriority = ObjectClasses.FindOrAdd(Class, NewPriority); OldPriority = static_cast<EClassPriority>(FMath::Min(static_cast<int32>(OldPriority), static_cast<int32>(NewPriority))); return true; })
413       Операция — WhyReferenced << TEXT("\n\tNo exports found referencing the dependency. Classes in the referencer package:")
414       Объявляет — int32 ClassCount = 0;
415       Объявляет — constexpr int32 MaxClassCount = 10;
416       Вызывает ObjectClasses.ValueSort([](EClassPriority A, EClassPriority B) { if (A != B) { return (int32)A < (int32)B; } return false; })
424       Перебор — for (TPair<UClass*, EClassPriority>& ClassPair : ObjectClasses)
426         Если (ClassCount++ >= MaxClassCount)
428           Выходит из ближайшего цикла или switch — break;
430         Операция — WhyReferenced << TEXT("\n\t\t") << ClassPair.Key->GetPathName()
434     Вызывает UE_LOGF(LogHiddenDependencies, Display, "Skipped adding %ls -> (%ls) %ls%ls", *WriteToString<256>(PackageData.GetPackageName()), LexToString(Instigator), *WriteToString<256>(Unsolicited->GetPackageName()), *WhyReferenced)
438   Иначе
440     Вызывает UE_LOGF(LogHiddenDependencies, Display, "HiddenDependency %ls -> (%ls) %ls", *WriteToString<256>(PackageData.GetPackageName()), LexToString(Instigator), *WriteToString<256>(Unsolicited->GetPackageName()))
```

<a id="sym-1119356"></a>

## UE::Cook::FDiagnostics::AnalyzeHiddenDependencies::__anon21ee266b0102

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 298 · function

```
UE::Cook::FDiagnostics::AnalyzeHiddenDependencies::__anon21ee266b0102(UObject* Object)
```

Лямбда AST · строки 298–309

```
297 Захват лямбды — [&Exports, &ExportsQueue]
299 Если (Object->HasAnyFlags(RF_Public))
301   Объявляет — bool bAlreadyExists;
302   Вызывает Exports.Add(Object, &bAlreadyExists)
303   Если (!bAlreadyExists)
305     Вызывает ExportsQueue.Add(Object)
308 Возвращает true
```

<a id="sym-1119357"></a>

## UE::Cook::FDiagnostics::AnalyzeHiddenDependencies::__anon21ee266b0202

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 398 · function

```
UE::Cook::FDiagnostics::AnalyzeHiddenDependencies::__anon21ee266b0202(UObject* Object)
```

Лямбда AST · строки 398–412

```
397 Захват лямбды — [&ObjectClasses, PackageLeafName]
399 Объявляет — UClass* Class = Object->GetClass();
400 Объявляет — EClassPriority NewPriority = EClassPriority::Private;
401 Если (Object->IsAsset())
403   Записывает в NewPriority значение Object->GetFName() == PackageLeafName ? EClassPriority::PrimaryUAsset : EClassPriority::Asset
405 Иначе
407   Записывает в NewPriority значение Object->HasAnyFlags(RF_Public) ? EClassPriority::Public : EClassPriority::Private
409 Объявляет — EClassPriority& OldPriority = ObjectClasses.FindOrAdd(Class, NewPriority);
410 Записывает в OldPriority значение static_cast<EClassPriority>(FMath::Min(static_cast<int32>(OldPriority), static_cast<int32>(NewPriority)))
411 Возвращает true
```

<a id="sym-1119358"></a>

## UE::Cook::FDiagnostics::AnalyzeHiddenDependencies::__anon21ee266b0302

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 417 · function

```
UE::Cook::FDiagnostics::AnalyzeHiddenDependencies::__anon21ee266b0302(EClassPriority A, EClassPriority B)
```

Лямбда AST · строки 417–423

```
416 Захват лямбды — []
418 Если (A != B)
420   Возвращает (int32)A < (int32)B
422 Возвращает false
```

<a id="sym-1119359"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 447 · function

```
const TCHAR * UE::Cook::LexToString(UE::Cook::EIncrementallyModifiedReason Reason)
```

AST · строки 447–461

```
449 Операция — static_assert(static_cast<int>(EIncrementallyModifiedReason::Count) == 7);
450 Выбор ветви — switch (Reason)
452   Ветка EIncrementallyModifiedReason::None
452     Возвращает TEXT("None")
453   Ветка EIncrementallyModifiedReason::NotPreviouslyCooked
453     Возвращает TEXT("NotPreviouslyCooked")
454   Ветка EIncrementallyModifiedReason::TargetDomainKey
454     Возвращает TEXT("TargetDomainKey")
455   Ветка EIncrementallyModifiedReason::TransitiveBuildDependency
455     Возвращает TEXT("TransitiveBuildDependency")
456   Ветка EIncrementallyModifiedReason::IncrementalCookDisabled
456     Возвращает TEXT("IncrementalCookDisabled")
457   Ветка EIncrementallyModifiedReason::NoGenerator
457     Возвращает TEXT("NoGenerator")
458   Ветка EIncrementallyModifiedReason::GeneratorOtherPlatform
458     Возвращает TEXT("GeneratorOtherPlatform")
459   Ветка default
459     Возвращает TEXT("Invalid")
```

<a id="sym-1119360"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::FIncrementallyModifiedDiagnostics

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 463 · function

```
UE::Cook::FIncrementallyModifiedDiagnostics::FIncrementallyModifiedDiagnostics()
```

AST · строки 463–493

```
465 Объявляет — const TCHAR* CommandLine = FCommandLine::Get();
467 Объявляет — bool bCommandLineOptionSet = false;
469 Если (FParse::Param(CommandLine, TEXT("WriteCookIncrementallyModifiedDiagnosticsToLogs")) || FParse::Param(CommandLine, TEXT("Cook.Diagnostic.Modified.FinalLog")))
472   Записывает в bWriteFinalLog значение true
473   Записывает в bCommandLineOptionSet значение true
475 Обновляет bCommandLineOptionSet операцией |= с FParse::Bool(CommandLine, TEXT("-Cook.Diagnostic.Modified.FinalLog="), bWriteFinalLog)
476 Если (FParse::Param(CommandLine, TEXT("Cook.Diagnostic.Modified.FinalFiles")))
478   Записывает в bWriteFinalFiles значение true
479   Записывает в bCommandLineOptionSet значение true
481 Обновляет bCommandLineOptionSet операцией |= с FParse::Bool(CommandLine, TEXT("-Cook.Diagnostic.Modified.FinalFiles="), bWriteFinalFiles)
482 Если (FParse::Param(CommandLine, TEXT("Cook.Diagnostic.Modified.Immediate")))
484   Записывает в bWriteImmediateLog значение true
485   Записывает в bCommandLineOptionSet значение true
487 Обновляет bCommandLineOptionSet операцией |= с FParse::Bool(CommandLine, TEXT("-Cook.Diagnostic.Modified.Immediate="), bWriteImmediateLog)
489 Если (!bCommandLineOptionSet)
491   Записывает в bWriteFinalFiles значение true
```

<a id="sym-1119361"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::IsWriteFinalLog

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 495 · function

```
bool UE::Cook::FIncrementallyModifiedDiagnostics::IsWriteFinalLog() const
```

AST · строки 495–498

```
497 Возвращает bWriteFinalLog
```

<a id="sym-1119362"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::IsWriteFinalFiles

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 500 · function

```
bool UE::Cook::FIncrementallyModifiedDiagnostics::IsWriteFinalFiles() const
```

AST · строки 500–503

```
502 Возвращает bWriteFinalFiles
```

<a id="sym-1119363"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::IsWriteImmediateLog

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 505 · function

```
bool UE::Cook::FIncrementallyModifiedDiagnostics::IsWriteImmediateLog() const
```

AST · строки 505–508

```
507 Возвращает bWriteImmediateLog
```

<a id="sym-1119364"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::AddPackage

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 510 · function

```
void UE::Cook::FIncrementallyModifiedDiagnostics::AddPackage(FIncrementallyModifiedContext & Context)
```

AST · строки 510–580

```
512 Вызывает check(Context.PackageData)
513 Вызывает check(Context.Artifacts)
515 Объявляет — FPackageData& PackageData = PackageDatas.Emplace_GetRef();
516 Записывает в PackageData.AssetClass значение Context.AssetClass
517 Записывает в PackageData.PackageName значение Context.PackageData->GetPackageName()
518 Записывает в PackageData.bSelfModified значение Context.Artifacts->GetIsPackageModified().Get(false /* DefaultValue */)
519 Записывает в PackageData.Reason значение Context.Reason
521 Выбор ветви — switch (Context.Reason)
523   Ветка EIncrementallyModifiedReason::TargetDomainKey
525     Объявляет — TArray<FString>& Lines = PackageData.ReasonLines;
526     Объявляет — TArray<FString> ModifiedDependencies;
527     Вызывает Context.Artifacts->TryGetModifiedDependencies(Context.TargetPlatform, Context.GenerationHelper, ModifiedDependencies)
530     Объявляет — const int32 MaxDependencyCount = 3;
531     Цикл — for (int32 Index = 0; Index < ModifiedDependencies.Num(); ++Index)
533       Если (Index == MaxDependencyCount)
535         Вызывает Lines.Add(TEXT("..."))
536         Выходит из ближайшего цикла или switch — break;
538       Вызывает Lines.Add(ModifiedDependencies[Index])
540     Если (Lines.Num() == 0)
542       Вызывает Lines.Add(TEXT("<UnknownModifiedDependency>"))
544     Выходит из ближайшего цикла или switch — break;
546   Ветка EIncrementallyModifiedReason::TransitiveBuildDependency
547     Вызывает PackageData.ReasonLines.Add(Context.TransitiveBuildDependencyName.ToString())
548     Выходит из ближайшего цикла или switch — break;
549   Ветка default
550     Выходит из ближайшего цикла или switch — break;
553 Если (IsWriteImmediateLog())
555   Если (PackageData.ReasonLines.Num() == 0)
557     Вызывает UE_LOGFMT(LogCook, Display, "Modified: {Package}, {Reason}", PackageData.PackageName, LexToString(PackageData.Reason))
560   Иначе
560     Если (PackageData.ReasonLines.Num() == 1)
562       Вызывает UE_LOGFMT(LogCook, Display, "Modified: {Package}, {Reason}: {ReasonDetail}", PackageData.PackageName, LexToString(PackageData.Reason), *PackageData.ReasonLines[0])
565     Иначе
567       Вызывает UE_LOGFMT(LogCook, Display, "Modified: {Package}, {Reason}:", PackageData.PackageName, LexToString(PackageData.Reason))
569       Перебор — for (const FString& ReasonLine : PackageData.ReasonLines)
571         Вызывает UE_LOGFMT(LogCook, Display, "    {ReasonDetail}", ReasonLine)
575   Если (!IsWriteFinalFiles() && !IsWriteFinalLog())
577     Вызывает PackageData.ReasonLines.Empty()
```

<a id="sym-1119365"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::WriteFinal

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 582 · function

```
void UE::Cook::FIncrementallyModifiedDiagnostics::WriteFinal(FStringView OutputDirectory) const
```

AST · строки 582–592

```
584 Если (IsWriteFinalLog())
586   Вызывает WriteToLog()
588 Если (IsWriteFinalFiles())
590   Вызывает WriteToFiles(OutputDirectory)
```

<a id="sym-1119366"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::WriteToFiles

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 594 · function

```
void UE::Cook::FIncrementallyModifiedDiagnostics::WriteToFiles(FStringView OutputDirectory) const
```

AST · строки 594–614

```
596 Объявляет — TMap<FTopLevelAssetPath, TArray<const FPackageData*>> PackagesPerClass;
597 Вызывает SortPackageData(PackagesPerClass)
600 Объявляет — TArray<FString> Lines;
601 Вызывает CreateModifiedCookedPackageContent(PackagesPerClass, Lines)
603 Объявляет — FString FilePath = FPaths::Combine(OutputDirectory, TEXT("ModifiedCookedPackages.txt"));
604 Вызывает FFileHelper::SaveStringArrayToFile(Lines, *FilePath)
608 Объявляет — TArray<FString> Lines;
609 Вызывает CreateModifiedEditorPackageContent(PackagesPerClass, Lines)
611 Объявляет — FString FilePath = FPaths::Combine(OutputDirectory, TEXT("ModifiedEditorPackages.txt"));
612 Вызывает FFileHelper::SaveStringArrayToFile(Lines, *FilePath)
```

<a id="sym-1119367"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::WriteToLog

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 616 · function

```
void UE::Cook::FIncrementallyModifiedDiagnostics::WriteToLog() const
```

AST · строки 616–644

```
618 Объявляет — TMap<FTopLevelAssetPath, TArray<const FPackageData*>> PackagesPerClass;
619 Вызывает SortPackageData(PackagesPerClass)
622 Объявляет — TArray<FString> Lines;
623 Вызывает CreateModifiedCookedPackageContent(PackagesPerClass, Lines)
625 Вызывает UE_LOGF(LogCook, Display, "Start ModifiedCookedPackages.txt")
626 Перебор — for (const FString& Line : Lines)
628   Вызывает UE_LOGF(LogCook, Display, "%ls", *Line)
630 Вызывает UE_LOGF(LogCook, Display, "End ModifiedCookedPackages.txt")
634 Объявляет — TArray<FString> Lines;
635 Вызывает CreateModifiedEditorPackageContent(PackagesPerClass, Lines)
637 Вызывает UE_LOGF(LogCook, Display, "Start ModifiedEditorPackages.txt")
638 Перебор — for (const FString& Line : Lines)
640   Вызывает UE_LOGF(LogCook, Display, "%ls", *Line)
642 Вызывает UE_LOGF(LogCook, Display, "End ModifiedEditorPackages.txt")
```

<a id="sym-1119368"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::SortPackageData

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 646 · function

```
void UE::Cook::FIncrementallyModifiedDiagnostics::SortPackageData(TMap<FTopLevelAssetPath,TArray<const FPackageData * >> & OutPackagesPerClass) const
```

AST · строки 646–664

```
648 Перебор — for (const FPackageData& PackageData : PackageDatas)
650   Вызывает OutPackagesPerClass.FindOrAdd(PackageData.AssetClass).Add(&PackageData)
653 Вызывает OutPackagesPerClass.KeySort([](const FTopLevelAssetPath& A, const FTopLevelAssetPath& B) { return A.Compare(B) < 0; })
657 Перебор — for (TPair<FTopLevelAssetPath, TArray<const FPackageData*>>& Pair : OutPackagesPerClass)
659   Вызывает Algo::Sort(Pair.Value, [](const FPackageData* A, const FPackageData* B) { return A->PackageName.LexicalLess(B->PackageName); })
```

<a id="sym-1119369"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::SortPackageData::__anon21ee266b0402

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 654 · function

```
UE::Cook::FIncrementallyModifiedDiagnostics::SortPackageData::__anon21ee266b0402(const FTopLevelAssetPath& A, const FTopLevelAssetPath& B)
```

Лямбда AST · строки 654–656

```
653 Захват лямбды — []
655 Возвращает A.Compare(B) < 0
```

<a id="sym-1119370"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::SortPackageData::__anon21ee266b0502

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 660 · function

```
UE::Cook::FIncrementallyModifiedDiagnostics::SortPackageData::__anon21ee266b0502(const FPackageData* A, const FPackageData* B)
```

Лямбда AST · строки 660–662

```
659 Захват лямбды — []
661 Возвращает A->PackageName.LexicalLess(B->PackageName)
```

<a id="sym-1119371"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::CreateModifiedCookedPackageContent

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 666 · function

```
void UE::Cook::FIncrementallyModifiedDiagnostics::CreateModifiedCookedPackageContent(const TMap<FTopLevelAssetPath,TArray<const FPackageData * >> & PackagesPerClass,TArray<FString> & OutLines) const
```

AST · строки 666–704

```
668 Вызывает OutLines.Reserve(PackageDatas.Num() + PackagesPerClass.Num())
669 Объявляет — const TCHAR* Indent = TEXT("    ");
672 Вызывает OutLines.Emplace()
673 Объявляет — int32 NumTotalModified = 0;
675 Перебор — for (const TPair<FTopLevelAssetPath, TArray<const FPackageData*>>& Pair : PackagesPerClass)
677   Вызывает OutLines.Add(FString::Printf(TEXT("%s, %d"), *Pair.Key.ToString(), Pair.Value.Num()))
678   Обновляет NumTotalModified операцией += с Pair.Value.Num()
679   Перебор — for (const FPackageData* PackageData : Pair.Value)
681     Если (PackageData->ReasonLines.Num() == 0)
683       Вызывает OutLines.Add(FString::Printf(TEXT("%s%s, %s"), Indent, *PackageData->PackageName.ToString(), LexToString(PackageData->Reason)))
686     Иначе
686       Если (PackageData->ReasonLines.Num() == 1)
688         Вызывает OutLines.Add(FString::Printf(TEXT("%s%s, %s: %s"), Indent, *PackageData->PackageName.ToString(), LexToString(PackageData->Reason), *PackageData->ReasonLines[0]))
691       Иначе
693         Вызывает OutLines.Add(FString::Printf(TEXT("%s%s, %s:"), Indent, *PackageData->PackageName.ToString(), LexToString(PackageData->Reason)))
695         Перебор — for (const FString& ReasonLine : PackageData->ReasonLines)
697           Вызывает OutLines.Add(FString::Printf(TEXT("%s%s%s"), Indent, Indent, *ReasonLine))
703 Записывает в OutLines[0] значение FString::Printf(TEXT("Total, %d"), NumTotalModified)
```

<a id="sym-1119372"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::CreateModifiedEditorPackageContent

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.cpp, строка 706 · function

```
void UE::Cook::FIncrementallyModifiedDiagnostics::CreateModifiedEditorPackageContent(const TMap<FTopLevelAssetPath,TArray<const FPackageData * >> & PackagesPerClass,TArray<FString> & OutLines) const
```

AST · строки 706–741

```
708 Объявляет — int32 NumTotalModified = 0;
710 Вызывает OutLines.Reserve(PackageDatas.Num() + PackagesPerClass.Num() + 1)
711 Объявляет — const TCHAR* Indent = TEXT("    ");
714 Вызывает OutLines.Emplace()
716 Перебор — for (const TPair<FTopLevelAssetPath, TArray<const FPackageData*>>& Pair : PackagesPerClass)
718   Объявляет — int NumClassModified = 0;
719   Объявляет — int32 ClassModifiedIndex = -1;
720   Перебор — for (const FPackageData* PackageData : Pair.Value)
722     Если (PackageData->bSelfModified)
724       Если (ClassModifiedIndex == -1)
726         Записывает в ClassModifiedIndex значение OutLines.Num()
727         Вызывает OutLines.Emplace()
729       Вызывает OutLines.Add(FString::Printf(TEXT("%s%s"), Indent, *PackageData->PackageName.ToString()))
730       Операция — ++NumClassModified
733   Если (ClassModifiedIndex != -1)
735     Записывает в OutLines[ClassModifiedIndex] значение FString::Printf(TEXT("%s, %d"), *Pair.Key.ToString(), NumClassModified)
736     Обновляет NumTotalModified операцией += с NumClassModified
740 Записывает в OutLines[0] значение FString::Printf(TEXT("Total, %d"), NumTotalModified)
```

<a id="sym-1119373"></a>

## UE::Cook::FDiagnostics::AnalyzeHiddenDependencies

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.h, строка 30 · prototype

```
void UE::Cook::FDiagnostics::AnalyzeHiddenDependencies(UCookOnTheFlyServer & COTFS,FPackageData & PackageData,TMap<FPackageData *,EInstigator> * DiscoveredDependencies,TMap<FPackageData *,EInstigator> & SaveReferences,TConstArrayView<const ITargetPlatform * > ReachablePlatforms,bool bOnlyEditorOnlyDebug,bool bHiddenDependenciesDebug)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119355)

Комментарий исходника

```
Compares packages that would be added to the cook when using legacy WhatGetsCookedRules to the packages that
are added to the cook using OnlyEditorOnly rules. Silently ignores expected differences, but logs a message
with diagnostics for unexpected differences.
```

<a id="sym-1119374"></a>

## UE::Cook::LexToString

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.h, строка 49 · prototype

```
const TCHAR * UE::Cook::LexToString(UE::Cook::EIncrementallyModifiedReason Reason)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119359)

<a id="sym-1119375"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::FIncrementallyModifiedDiagnostics

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.h, строка 70 · prototype

```
UE::Cook::FIncrementallyModifiedDiagnostics::FIncrementallyModifiedDiagnostics()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119360)

<a id="sym-1119376"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::AddPackage

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.h, строка 72 · prototype

```
void UE::Cook::FIncrementallyModifiedDiagnostics::AddPackage(FIncrementallyModifiedContext & Context)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119364)

<a id="sym-1119377"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::WriteFinal

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.h, строка 73 · prototype

```
void UE::Cook::FIncrementallyModifiedDiagnostics::WriteFinal(FStringView OutputDirectory) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119365)

<a id="sym-1119378"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::IsWriteFinalLog

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.h, строка 74 · prototype

```
bool UE::Cook::FIncrementallyModifiedDiagnostics::IsWriteFinalLog() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119361)

<a id="sym-1119379"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::IsWriteFinalFiles

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.h, строка 75 · prototype

```
bool UE::Cook::FIncrementallyModifiedDiagnostics::IsWriteFinalFiles() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119362)

<a id="sym-1119380"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::IsWriteImmediateLog

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.h, строка 76 · prototype

```
bool UE::Cook::FIncrementallyModifiedDiagnostics::IsWriteImmediateLog() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119363)

<a id="sym-1119381"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::WriteToFiles

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.h, строка 89 · prototype

```
void UE::Cook::FIncrementallyModifiedDiagnostics::WriteToFiles(FStringView OutputDirectory) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119366)

<a id="sym-1119382"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::WriteToLog

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.h, строка 90 · prototype

```
void UE::Cook::FIncrementallyModifiedDiagnostics::WriteToLog() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119367)

<a id="sym-1119383"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::SortPackageData

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.h, строка 91 · prototype

```
void UE::Cook::FIncrementallyModifiedDiagnostics::SortPackageData(TMap<FTopLevelAssetPath,TArray<const FPackageData * >> & OutPackagesPerClass) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119368)

<a id="sym-1119384"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::CreateModifiedCookedPackageContent

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.h, строка 92 · prototype

```
void UE::Cook::FIncrementallyModifiedDiagnostics::CreateModifiedCookedPackageContent(const TMap<FTopLevelAssetPath,TArray<const FPackageData * >> & PackagesPerClass,TArray<FString> & OutLines) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119371)

<a id="sym-1119385"></a>

## UE::Cook::FIncrementallyModifiedDiagnostics::CreateModifiedEditorPackageContent

Source/Editor/UnrealEd/Private/Cooker/CookDiagnostics.h, строка 94 · prototype

```
void UE::Cook::FIncrementallyModifiedDiagnostics::CreateModifiedEditorPackageContent(const TMap<FTopLevelAssetPath,TArray<const FPackageData * >> & PackagesPerClass,TArray<FString> & OutLines) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119372)

<a id="sym-1119386"></a>

## LLM_DEFINE_TAG

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 33 · prototype

```
LLM_DEFINE_TAG(Cooker_MPCook)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1119387"></a>

## UE::Cook::FCookWorkerProfileData::UpdateIdle

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 45 · function

```
void UE::Cook::FCookWorkerProfileData::UpdateIdle(bool bInIsIdle,float DeltaTime)
```

AST · строки 45–55

```
47 Если (bInIsIdle)
49   Если (bIsIdle)
51     Обновляет IdleTimeSeconds операцией += с DeltaTime
54 Записывает в bIsIdle значение bInIsIdle
```

<a id="sym-1119388"></a>

## UE::Cook::FCookDirector::FRetractionHandler::FRetractionHandler

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 66 · prototype

```
UE::Cook::FCookDirector::FRetractionHandler::FRetractionHandler(FCookDirector & InDirector)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119468)

<a id="sym-1119389"></a>

## UE::Cook::FCookDirector::FRetractionHandler::Initialize

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 68 · prototype

```
void UE::Cook::FCookDirector::FRetractionHandler::Initialize()
```

Комментарий исходника

```
Initialize to search idle and busy workers to send a RetractionRequestMessage.
```

<a id="sym-1119390"></a>

## UE::Cook::FCookDirector::FRetractionHandler::InitializeForResultsMessage

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 70 · prototype

```
void UE::Cook::FCookDirector::FRetractionHandler::InitializeForResultsMessage(const FWorkerId & FromWorker)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119471)

Комментарий исходника

```
Initialize to handle an unexpected RetractionResultsMessage.
```

<a id="sym-1119391"></a>

## UE::Cook::FCookDirector::FRetractionHandler::TickFromSchedulerThread

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 71 · prototype

```
void UE::Cook::FCookDirector::FRetractionHandler::TickFromSchedulerThread(bool bAllWorkersConnected,bool bAnyIdle,int32 BusiestNumAssignments)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119472)

<a id="sym-1119392"></a>

## UE::Cook::FCookDirector::FRetractionHandler::HandleRetractionMessage

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 73 · prototype

```
void UE::Cook::FCookDirector::FRetractionHandler::HandleRetractionMessage(FMPCollectorServerMessageContext & Context,bool bReadSuccessful,FRetractionResultsMessage && Message)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119476)

Комментарий исходника

```
Hook called by the director when a retraction message comes in.
```

<a id="sym-1119393"></a>

## UE::Cook::FCookDirector::FRetractionHandler::TickWantToRetract

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 91 · prototype

```
ERetractionState UE::Cook::FCookDirector::FRetractionHandler::TickWantToRetract(bool & bOutAnyIdle,int32 & OutBusiestNumAssignments)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119469)

Комментарий исходника

```
Try to select a worker for retraction
```

<a id="sym-1119394"></a>

## UE::Cook::FCookDirector::FRetractionHandler::TickWaitingForResponse

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 93 · prototype

```
ERetractionState UE::Cook::FCookDirector::FRetractionHandler::TickWaitingForResponse()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119475)

Комментарий исходника

```
Tick the asynchronous wait for the message to come in, and synchronously handle it when it does.
```

<a id="sym-1119395"></a>

## UE::Cook::FCookDirector::FRetractionHandler::ReassignPackages

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 99 · prototype

```
ERetractionResult UE::Cook::FCookDirector::FRetractionHandler::ReassignPackages(const FWorkerId & WorkerId,TConstArrayView<FPackageData * > Packages)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119477)

Комментарий исходника

```
Pick workers to give the retracted packages to, and assign those packages to the worker
in the local and remote state.
```

<a id="sym-1119396"></a>

## UE::Cook::FCookDirector::FRetractionHandler::CalculateWorkersToSplitOver

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 101 · prototype

```
TArray<FWorkerId> UE::Cook::FCookDirector::FRetractionHandler::CalculateWorkersToSplitOver(int32 NumPackages,const FWorkerId & FromWorker,TConstArrayView<TRefCountPtr<FCookWorkerServer>> LocalRemoteWorkers)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119479)

Комментарий исходника

```
Pick workers to give the retracted packages to.
```

<a id="sym-1119397"></a>

## UE::Cook::FCookDirector::FRetractionHandler::SetRetractionState

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 104 · prototype

```
void UE::Cook::FCookDirector::FRetractionHandler::SetRetractionState(ERetractionState NewState,bool & bOutHadStateChange)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119473)

<a id="sym-1119398"></a>

## UE::Cook::FCookDirector::FRetractionHandler::IsAvailableForRetraction

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 105 · prototype

```
bool UE::Cook::FCookDirector::FRetractionHandler::IsAvailableForRetraction(const FWorkerId & WorkerId)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119474)

<a id="sym-1119399"></a>

## UE::Cook::FCookDirector::FCookDirector

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 118 · function

```
UE::Cook::FCookDirector::FCookDirector(UCookOnTheFlyServer & InCOTFS,int32 CookProcessCount,bool bInCookProcessCountSetByCommandLine)
```

AST · строки 118–170

```
120 Инициализирует — : RunnableShunt(*this) , COTFS(InCOTFS) , bCookProcessCountSetByCommandLine(bInCookProcessCountSetByCommandLine)
124 Вызывает check(CookProcessCount > 1)
125 Записывает в WorkersStalledStartTimeSeconds значение MAX_flt
126 Записывает в WorkersStalledWarnTimeSeconds значение MAX_flt
127 Вызывает ShutdownEvent->Reset()
128 Записывает в LocalWorkerProfileData значение MakeUnique<FCookWorkerProfileData>()
129 Записывает в RetractionHandler значение MakeUnique<FRetractionHandler>(*this)
131 Объявляет — bool bConfigValid;
132 Вызывает ParseConfig(CookProcessCount, bConfigValid)
133 Если (!bConfigValid)
135   Вызывает UE_LOGF(LogCook, Error, "CookDirector initialization failure: config settings are invalid for multiprocess. CookMultiprocess is disabled and the cooker is running as a single process.")
137   Записывает в bMultiprocessAvailable значение false
138   Завершает вызов без значения
140 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
141 Если (!SocketSubsystem)
143   Вызывает UE_LOGF(LogCook, Error, "CookDirector initialization failure: platform does not support network sockets. CookMultiprocess is disabled and the cooker is running as a single process.")
145   Записывает в bMultiprocessAvailable значение false
146   Завершает вызов без значения
148 Записывает в bMultiprocessAvailable значение true
150 Вызывает Register(new FLogMessagesMessageHandler(*COTFS.LogHandler))
151 Вызывает Register(new TMPCollectorServerMessageCallback<FRetractionResultsMessage>([this] (FMPCollectorServerMessageContext& Context, bool bReadSuccessful, FRetractionResultsMessage&& Message) { // Called from inside CommunicationLock RetractionHandler->HandleRetractionMessage(Context, bReadSuccessful, MoveTemp(Message)); }))
157 Вызывает Register(new TMPCollectorServerMessageCallback<FHeartbeatMessage>([this] (FMPCollectorServerMessageContext& Context, bool bReadSuccessful, FHeartbeatMessage&& Message) { HandleHeartbeatMessage(Context, bReadSuccessful, MoveTemp(Message)); }))
162 Вызывает Register(new FAssetRegistryMPCollector(COTFS))
163 Вызывает Register(new FPackageWriterMPCollector(COTFS))
165 Записывает в LastTickTimeSeconds значение FPlatformTime::Seconds()
167 Ветка препроцессора — #if ENABLE_COOK_STATS
168   Вызывает FCookStatsManager::CookStatsCallbacks.AddRaw(this, &FCookDirector::LogCookStats)
```

<a id="sym-1119400"></a>

## UE::Cook::FCookDirector::FCookDirector::__anon35a3e8af0102

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 153 · function

```
UE::Cook::FCookDirector::FCookDirector::__anon35a3e8af0102(FMPCollectorServerMessageContext& Context, bool bReadSuccessful, FRetractionResultsMessage&& Message)
```

Лямбда AST · строки 153–156

```
151 Захват лямбды — [this]
155 Вызывает RetractionHandler->HandleRetractionMessage(Context, bReadSuccessful, MoveTemp(Message))
```

<a id="sym-1119401"></a>

## UE::Cook::FCookDirector::FCookDirector::__anon35a3e8af0202

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 159 · function

```
UE::Cook::FCookDirector::FCookDirector::__anon35a3e8af0202(FMPCollectorServerMessageContext& Context, bool bReadSuccessful, FHeartbeatMessage&& Message)
```

Лямбда AST · строки 159–161

```
157 Захват лямбды — [this]
160 Вызывает HandleHeartbeatMessage(Context, bReadSuccessful, MoveTemp(Message))
```

<a id="sym-1119402"></a>

## UE::Cook::FCookDirector::IsMultiprocessAvailable

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 172 · function

```
bool UE::Cook::FCookDirector::IsMultiprocessAvailable() const
```

AST · строки 172–175

```
174 Возвращает bMultiprocessAvailable
```

<a id="sym-1119403"></a>

## UE::Cook::FCookDirector::ParseConfig

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 177 · function

```
void UE::Cook::FCookDirector::ParseConfig(int32 CookProcessCount,bool & bOutValid)
```

AST · строки 177–233

```
179 Записывает в bOutValid значение true
180 Объявляет — const TCHAR* CommandLine = FCommandLine::Get();
181 Объявляет — FString Text;
184 Записывает в RequestedCookWorkerCount значение CookProcessCount - 1
185 Вызывает check(RequestedCookWorkerCount > 0)
188 Записывает в WorkerConnectPort значение Sockets::COOKDIRECTOR_DEFAULT_REQUEST_CONNECTION_PORT
189 Вызывает FParse::Value(CommandLine, TEXT("-CookDirectorListenPort="), WorkerConnectPort)
192 Если (!FParse::Value(CommandLine, TEXT("-ShowCookWorker="), Text))
194   Если (FParse::Param(CommandLine, TEXT("ShowCookWorker")))
196     Записывает в Text значение TEXT("SeparateWindows")
199 Если (Text == TEXT("CombinedLogs"))
199   Записывает в ShowWorkerOption значение EShowWorker::CombinedLogs
200 Иначе
200   Если (Text == TEXT("SeparateLogs"))
200     Записывает в ShowWorkerOption значение EShowWorker::SeparateLogs
201   Иначе
201     Если (Text == TEXT("SeparateWindows"))
201       Записывает в ShowWorkerOption значение EShowWorker::SeparateWindows
202     Иначе
204       Если (!Text.IsEmpty())
206         Вызывает UE_LOGF(LogCook, Warning, "Invalid selection \"%ls\" for -ShowCookWorker.", *Text)
208       Записывает в ShowWorkerOption значение EShowWorker::CombinedLogs
212 Записывает в LoadBalanceAlgorithm значение ELoadBalanceAlgorithm::CookBurden
213 Если (FParse::Value(CommandLine, TEXT("-CookLoadBalance="), Text))
215   Если (Text == TEXT("Striped"))
215     Записывает в LoadBalanceAlgorithm значение ELoadBalanceAlgorithm::Striped
216   Иначе
216     Если (Text == TEXT("CookBurden"))
216       Записывает в LoadBalanceAlgorithm значение ELoadBalanceAlgorithm::CookBurden
217     Иначе
219       Вызывает UE_LOGF(LogCook, Warning, "Invalid selection \"%ls\" for -CookLoadBalance.", *Text)
223 Записывает в bAllowLocalCooks значение !FParse::Param(CommandLine, TEXT("CookForceRemote"))
226 Объявляет — int32 MultiprocessId = UE::GetMultiprocessId();
227 Если (MultiprocessId != 0)
229   Записывает в bOutValid значение false
230   Вызывает UE_LOGF(LogCook, Error, "CookMultiprocess is incompatible with -MultiprocessId on the CookDirector's commandline. The CookDirector needs to be able to specify all MultiprocessIds.")
```

<a id="sym-1119404"></a>

## UE::Cook::FCookDirector::~FCookDirector

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 235 · function

```
UE::Cook::FCookDirector::~FCookDirector()
```

AST · строки 235–262

```
237 Вызывает StopCommunicationThread()
238 Ветка препроцессора — #if ENABLE_COOK_STATS
239   Вызывает FCookStatsManager::CookStatsCallbacks.RemoveAll(this)
242 Объявляет — TSet<FPackageData*> AbortedAssignments;
243 Перебор — for (TPair<int32, TRefCountPtr<FCookWorkerServer>>& Pair : RemoteWorkers)
245   Вызывает Pair.Value->AbortWorker(AbortedAssignments, ECookDirectorThread::SchedulerThread, HeartbeatNumber)
247 Перебор — for (FPackageData* PackageData : AbortedAssignments)
251   Вызывает check(PackageData->IsInProgress())
252   Вызывает PackageData->SetWorkerAssignment(FWorkerId::Invalid(), ESendFlags::QueueNone)
253   Объявляет — EPackageState NewState = PackageData->IsInStateProperty(EPackageStateProperty::Saving) ? EPackageState::SaveActive : EPackageState::Request;
256   Вызывает PackageData->SendToState(NewState, ESendFlags::QueueAddAndRemove, EStateChangeReason::CookerShutdown)
258 Вызывает RemoteWorkers.Empty()
259 Вызывает RemoteWorkerProfileDatas.Empty()
260 Вызывает PendingConnections.Empty()
261 Вызывает Sockets::CloseSocket(WorkerConnectSocket)
```

<a id="sym-1119405"></a>

## UE::Cook::FCookDirector::LaunchCommunicationThread

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 264 · function

```
void UE::Cook::FCookDirector::LaunchCommunicationThread()
```

AST · строки 264–270

```
266 Если (!CommunicationThread && FPlatformProcess::SupportsMultithreading())
268   Записывает в CommunicationThread значение FRunnableThread::Create(&RunnableShunt, TEXT("FCookDirector"), 0, TPri_Normal)
```

<a id="sym-1119406"></a>

## UE::Cook::FCookDirector::StopCommunicationThread

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 272 · function

```
void UE::Cook::FCookDirector::StopCommunicationThread()
```

AST · строки 272–282

```
274 Вызывает ShutdownEvent->Trigger()
275 Если (CommunicationThread)
277   Вызывает CommunicationThread->WaitForCompletion()
278   Операция — delete CommunicationThread
279   Записывает в CommunicationThread значение nullptr
281 Вызывает ShutdownEvent->Reset()
```

<a id="sym-1119407"></a>

## UE::Cook::FCookDirector::RunCommunicationThread

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 284 · function

```
uint32 UE::Cook::FCookDirector::RunCommunicationThread()
```

AST · строки 284–305

```
286 Объявляет — constexpr float TickPeriod = 1.f;
287 Объявляет — constexpr float MinSleepTime = 0.001f;
288 Цикл — for (;;)
290   Объявляет — double StartTime = FPlatformTime::Seconds();
291   Вызывает TickCommunication(ECookDirectorThread::CommunicateThread)
293   Объявляет — double CurrentTime = FPlatformTime::Seconds();
294   Объявляет — float RemainingDuration = StartTime + TickPeriod - CurrentTime;
295   Если (RemainingDuration > .001f)
297     Объявляет — uint32 WaitTimeMilliseconds = static_cast<uint32>(RemainingDuration * 1000);
298     Если (ShutdownEvent->Wait(WaitTimeMilliseconds))
300       Выходит из ближайшего цикла или switch — break;
304 Возвращает 0
```

<a id="sym-1119408"></a>

## UE::Cook::FCookDirector::FRunnableShunt::Run

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 307 · function

```
uint32 UE::Cook::FCookDirector::FRunnableShunt::Run()
```

Возвращает результат Director.RunCommunicationThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 307–310

```
309 Возвращает Director.RunCommunicationThread()
```

<a id="sym-1119409"></a>

## UE::Cook::FCookDirector::FRunnableShunt::Stop

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 312 · function

```
void UE::Cook::FCookDirector::FRunnableShunt::Stop()
```

Передаёт управление Director.ShutdownEvent->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 312–315

```
314 Вызывает Director.ShutdownEvent->Trigger()
```

<a id="sym-1119410"></a>

## UE::Cook::FCookDirector::StartCook

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 317 · function

```
void UE::Cook::FCookDirector::StartCook(const FBeginCookContext & InBeginContext)
```

AST · строки 317–325

```
319 Вызывает BeginCookContext.Set(InBeginContext)
323 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
324 Вызывает InitializeWorkers()
```

<a id="sym-1119411"></a>

## UE::Cook::FCookDirector::AssignRequests

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 327 · function

```
void UE::Cook::FCookDirector::AssignRequests(TArrayView<FPackageData * > Requests,TArray<FWorkerId> & OutAssignments,TMap<FPackageData *,TArray<FPackageData * >> && RequestGraph)
```

AST · строки 327–367

```
330 Объявляет — TArray<FWorkerId> WorkerIds;
331 Объявляет — TArray<TRefCountPtr<FCookWorkerServer>> LocalRemoteWorkers;
333 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
334 Вызывает InitializeWorkers()
336 Записывает в LocalRemoteWorkers значение CopyRemoteWorkers()
336 Операция — ;
338 Вызывает WorkerIds.Reserve(LocalRemoteWorkers.Num() + 1)
339 Если (bAllowLocalCooks)
341   Вызывает WorkerIds.Add(FWorkerId::Local())
343 Перебор — for (const TRefCountPtr<FCookWorkerServer>& RemoteWorker : LocalRemoteWorkers)
345   Вызывает WorkerIds.Add(RemoteWorker->GetWorkerId())
348 Вызывает AssignRequests(MoveTemp(WorkerIds), LocalRemoteWorkers, Requests, OutAssignments, MoveTemp(RequestGraph), true /* bInitialAssignment */)
353 Объявляет — TSet<FPackageData*> PackagesToReassignSet;
354 Перебор — for (TRefCountPtr<FCookWorkerServer>& RemoteWorker : LocalRemoteWorkers)
356   Если (RemoteWorker->IsShuttingDown())
358     Вызывает RemoteWorker->AbortAllAssignments(PackagesToReassignSet, ECookDirectorThread::SchedulerThread, HeartbeatNumber)
361 Если (!PackagesToReassignSet.IsEmpty())
364   Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
365   Вызывает DeferredPackagesToReassign.Append(PackagesToReassignSet.Array())
```

<a id="sym-1119412"></a>

## UE::Cook::FCookDirector::GetAssignPackageExtraDatas

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 369 · function

```
TMap<FPackageData *,FAssignPackageExtraData> UE::Cook::FCookDirector::GetAssignPackageExtraDatas(TConstArrayView<FPackageData * > Requests) const
```

AST · строки 369–423

```
372 Объявляет — TConstArrayView<const ITargetPlatform*> SessionPlatforms = COTFS.PlatformManager->GetSessionPlatforms();
373 Объявляет — FMPCollectorServerTickPackageContext Context;
374 Записывает в Context.Platforms значение SessionPlatforms
376 Объявляет — TMap<FPackageData*, FAssignPackageExtraData> Results;
377 Перебор — for (FPackageData* Request : Requests)
379   Объявляет — FAssignPackageExtraData* ExtraData = nullptr;
381   Объявляет — auto GetOrAllocateExtraData = [&Results, &ExtraData](FPackageData* InRequest) { if (!ExtraData) { ExtraData = &Results.FindOrAdd(InRequest); } return ExtraData; };
390   Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper = Request->GetGenerationHelper();
391   Если (GenerationHelper)
393     Записывает в ExtraData значение GetOrAllocateExtraData(Request)
394     Записывает в ExtraData->bSkipSaveExistingGenerator значение GenerationHelper->IsSkipSaveExistingGenerator()
395     Записывает в ExtraData->bQueuedGeneratedPackagesFencePassed значение GenerationHelper->IsQueuedGeneratedPackagesFencePassed()
396     Вызывает ExtraData->GeneratorPerPlatformPreviousGeneratedPackages.Reserve(SessionPlatforms.Num())
397     Перебор — for (const ITargetPlatform* TargetPlatform : SessionPlatforms)
399       Объявляет — TMap<FName, FAssetPackageData>& PreviousGeneratedPackages = ExtraData->GeneratorPerPlatformPreviousGeneratedPackages.FindOrAdd(TargetPlatform);
401       Записывает в PreviousGeneratedPackages значение GenerationHelper->GetPreviousGeneratedPackages(TargetPlatform)
405   Записывает в Context.PackageName значение Request->GetPackageName()
406   Перебор — for (const TPair<FGuid, TRefCountPtr<IMPCollector>>& CollectorPair : Collectors)
408     Объявляет — IMPCollector* Collector = CollectorPair.Value.GetReference();
409     Вызывает Collector->ServerTickPackage(Context)
410     Если (!Context.Messages.IsEmpty())
412       Записывает в ExtraData значение GetOrAllocateExtraData(Request)
413       Объявляет — FGuid MessageType = Collector->GetMessageType();
414       Перебор — for (FCbObject& Object : Context.Messages)
416         Вызывает ExtraData->PerPackageCollectorMessages.Add({ MessageType, MoveTemp(Object) })
418       Вызывает Context.Messages.Reset()
422 Возвращает Results
```

<a id="sym-1119413"></a>

## UE::Cook::FCookDirector::GetAssignPackageExtraDatas::__anon35a3e8af0302

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 382 · function

```
UE::Cook::FCookDirector::GetAssignPackageExtraDatas::__anon35a3e8af0302(FPackageData* InRequest)
```

Лямбда AST · строки 382–388

```
381 Захват лямбды — [&Results, &ExtraData]
383 Если (!ExtraData)
385   Записывает в ExtraData значение &Results.FindOrAdd(InRequest)
387 Возвращает ExtraData
```

<a id="sym-1119414"></a>

## UE::Cook::FCookDirector::GetInfoPackagesForRequests

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 425 · function

```
TArray<FPackageData * > UE::Cook::FCookDirector::GetInfoPackagesForRequests(TConstArrayView<FPackageData * > Requests) const
```

AST · строки 425–440

```
427 Объявляет — TSet<FPackageData*> InfoPackages;
428 Перебор — for (FPackageData* Request : Requests)
430   Если (!Request->GetParentGenerator().IsNone())
432     Объявляет — FPackageData* Generator = COTFS.PackageDatas->FindPackageDataByPackageName(Request->GetParentGenerator());
433     Если (Generator)
435       Вызывает InfoPackages.Add(Generator)
439 Возвращает InfoPackages.Array()
```

<a id="sym-1119415"></a>

## UE::Cook::FCookDirector::AssignRequests

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 442 · function

```
void UE::Cook::FCookDirector::AssignRequests(TArray<FWorkerId> && InWorkers,TArray<TRefCountPtr<FCookWorkerServer>> & InRemoteWorkers,TArrayView<FPackageData * > Requests,TArray<FWorkerId> & OutAssignments,TMap<FPackageData *,TArray<FPackageData * >> && RequestGraph,bool bInitialAssignment)
```

AST · строки 442–622

```
447 Вызывает check(InWorkers.Num() > 0)
448 Если (InWorkers.Num() <= 1)
450   Объявляет — FWorkerId WorkerId = InWorkers[0];
451   Вызывает OutAssignments.SetNum(Requests.Num())
452   Объявляет — TArray<UE::Cook::FPackageData*> RemovedRequests;
453   Цикл — for (int32 RequestIndex = 0; RequestIndex < Requests.Num(); ++RequestIndex)
455     Объявляет — FPackageData* Request = Requests[RequestIndex];
456     Объявляет — FWorkerId& Assignment = OutAssignments[RequestIndex];
457     Объявляет — FWorkerId WorkerIdConstraint = Request->GetWorkerAssignmentConstraint();
458     Если (WorkerIdConstraint.IsValid() && WorkerIdConstraint != WorkerId)
460       Вызывает UE_LOGF(LogCook, Warning, "Package %ls can only be cooked by a now-disconnected CookWorker. The package can not be cooked.", *Request->GetPackageName().ToString())
463       Записывает в Assignment значение FWorkerId::Invalid()
464       Вызывает RemovedRequests.Add(Request)
466     Иначе
468       Записывает в Assignment значение WorkerId
471   Если (!WorkerId.IsLocal())
473     Объявляет — TRefCountPtr<FCookWorkerServer>* RemoteWorker = InRemoteWorkers.FindByPredicate( [&WorkerId](const TRefCountPtr<FCookWorkerServer>& X) { return X->GetWorkerId() == WorkerId; });
475     Вызывает check(RemoteWorker)
476     Объявляет — TArrayView<FPackageData*> RequestsToSend = Requests;
477     Объявляет — TArray<FPackageData*> RequestBuffer;
478     Если (!RemovedRequests.IsEmpty())
480       Объявляет — TSet<FPackageData*> RequestSet;
481       Перебор — for (FPackageData* Request : Requests)
483         Вызывает RequestSet.Add(Request)
485       Перебор — for (FPackageData* Remove : RemovedRequests)
487         Вызывает RequestSet.Remove(Remove)
489       Записывает в RequestBuffer значение RequestSet.Array()
490       Записывает в RequestsToSend значение RequestBuffer
492     Вызывает (*RemoteWorker)->AppendAssignments(RequestsToSend, GetAssignPackageExtraDatas(RequestsToSend), GetInfoPackagesForRequests(RequestsToSend), ECookDirectorThread::SchedulerThread)
494     Записывает в bHasSentActions значение true
496   Завершает вызов без значения
499 Вызывает InWorkers.Sort()
502 Вызывает LoadBalance(InWorkers, Requests, MoveTemp(RequestGraph), OutAssignments)
504 Объявляет — int32 MaxRemoteIndex = InWorkers.Last().IsLocal() ? -1 : InWorkers.Last().GetRemoteIndex();
507 Объявляет — TArray<TArray<FPackageData*>> RemoteBatches;
508 Объявляет — TArray<bool> RemoteIndexIsValid;
509 Вызывает RemoteBatches.SetNum(MaxRemoteIndex+1)
510 Вызывает RemoteIndexIsValid.Init(false, MaxRemoteIndex+1)
511 Перебор — for (FWorkerId WorkerId : InWorkers)
513   Если (!WorkerId.IsLocal())
515     Записывает в RemoteIndexIsValid[WorkerId.GetRemoteIndex()] значение true
521 Объявляет — int32 MPCookGeneratorNextWorker = -1;
522 Объявляет — auto GetNextWorkerForGeneratedPackage = [&MPCookGeneratorNextWorker, &InWorkers](FWorkerId WorkerNotToUse) { MPCookGeneratorNextWorker = (MPCookGeneratorNextWorker + 1) % InWorkers.Num(); if (InWorkers[MPCookGeneratorNextWorker] == WorkerNotToUse) { MPCookGeneratorNextWorker = (MPCookGeneratorNextWorker + 1) % InWorkers.Num(); } return InWorkers[MPCookGeneratorNextWorker]; };
531 Цикл — for (int32 RequestIndex = 0; RequestIndex < Requests.Num(); ++RequestIndex)
533   Объявляет — FWorkerId& WorkerId = OutAssignments[RequestIndex];
537   Объявляет — FPackageData* RequestPackage = Requests[RequestIndex];
538   Объявляет — FWorkerId WorkerIdConstraint = RequestPackage->GetWorkerAssignmentConstraint();
539   Если (WorkerIdConstraint.IsValid())
541     Записывает в WorkerId значение WorkerIdConstraint
544   Иначе
544     Если (RequestPackage->GetUrgency() == EUrgency::Blocking)
546       Записывает в WorkerId значение FWorkerId::Local()
548     Иначе
548       Если (RequestPackage->IsGenerated() && bInitialAssignment)
550         Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper = RequestPackage->GetParentGenerationHelper();
551         Если (GenerationHelper)
553           Объявляет — FWorkerId GeneratorWorker = GenerationHelper->GetWorkerIdThatSavedGenerator();
554           Если (GeneratorWorker.IsValid())
556             Выбор ветви — switch (COTFS.MPCookGeneratorSplit)
558               Ветка default
559               Ветка EMPCookGeneratorSplit::AnyWorker
562                 Записывает в WorkerId значение GeneratorWorker
563                 Выходит из ближайшего цикла или switch — break;
564               Ветка EMPCookGeneratorSplit::AllOnSameWorker
565                 Записывает в WorkerId значение GeneratorWorker
566                 Выходит из ближайшего цикла или switch — break;
567               Ветка EMPCookGeneratorSplit::SomeOnSameWorker
568                 Если ((GenerationHelper->GetMPCookNextAssignmentIndex()++) % 2 == 0)
570                   Записывает в WorkerId значение GeneratorWorker
572                 Иначе
574                   Записывает в WorkerId значение GetNextWorkerForGeneratedPackage(GeneratorWorker)
576                 Выходит из ближайшего цикла или switch — break;
577               Ветка EMPCookGeneratorSplit::NoneOnSameWorker
578                 Записывает в WorkerId значение GetNextWorkerForGeneratedPackage(GeneratorWorker)
579                 Выходит из ближайшего цикла или switch — break;
585   Если (!WorkerId.IsLocal())
587     Объявляет — uint8 RemoteIndex = WorkerId.GetRemoteIndex();
588     Если (RemoteIndex >= RemoteBatches.Num() || !RemoteIndexIsValid[RemoteIndex])
590       Вызывает UE_LOGF(LogCook, Error, "Package %ls can only be cooked by a now-disconnected CookWorker. The package can not be cooked.", *Requests[RequestIndex]->GetPackageName().ToString())
593       Записывает в WorkerId значение FWorkerId::Invalid()
594       Переходит к следующей итерации — continue;
596     Объявляет — TArray<FPackageData*>& RemoteBatch = RemoteBatches[RemoteIndex];
597     Если (RemoteBatch.Num() == 0)
599       Вызывает RemoteBatch.Reserve(2 * Requests.Num() / (InWorkers.Num()))
601     Вызывает RemoteBatch.Add(Requests[RequestIndex])
607 Перебор — for (FWorkerId WorkerId : InWorkers)
609   Если (!WorkerId.IsLocal())
611     Объявляет — TRefCountPtr<FCookWorkerServer>* RemoteWorker = InRemoteWorkers.FindByPredicate( [&WorkerId](const TRefCountPtr<FCookWorkerServer>& X) { return X->GetWorkerId() == WorkerId; });
613     Вызывает check(RemoteWorker)
614     Объявляет — TArray<FPackageData*>& RemoteBatch = RemoteBatches[WorkerId.GetRemoteIndex()];
615     Вызывает (*RemoteWorker)->AppendAssignments(RemoteBatch, GetAssignPackageExtraDatas(RemoteBatch), GetInfoPackagesForRequests(RemoteBatch), ECookDirectorThread::SchedulerThread)
617     Записывает в bHasSentActions значение true
621 Записывает в bIsFirstAssignment значение false
```

<a id="sym-1119416"></a>

## UE::Cook::FCookDirector::AssignRequests::__anon35a3e8af0402

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 474 · function

```
UE::Cook::FCookDirector::AssignRequests::__anon35a3e8af0402(const TRefCountPtr<FCookWorkerServer>& X)
```

Лямбда AST · строки 474–474

```
474 Захват лямбды — [&WorkerId]
474 Возвращает X->GetWorkerId() == WorkerId
```

<a id="sym-1119417"></a>

## UE::Cook::FCookDirector::AssignRequests::__anon35a3e8af0502

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 523 · function

```
UE::Cook::FCookDirector::AssignRequests::__anon35a3e8af0502(FWorkerId WorkerNotToUse)
```

Лямбда AST · строки 523–530

```
522 Захват лямбды — [&MPCookGeneratorNextWorker, &InWorkers]
524 Записывает в MPCookGeneratorNextWorker значение (MPCookGeneratorNextWorker + 1) % InWorkers.Num()
525 Если (InWorkers[MPCookGeneratorNextWorker] == WorkerNotToUse)
527   Записывает в MPCookGeneratorNextWorker значение (MPCookGeneratorNextWorker + 1) % InWorkers.Num()
529 Возвращает InWorkers[MPCookGeneratorNextWorker]
```

<a id="sym-1119418"></a>

## UE::Cook::FCookDirector::AssignRequests::__anon35a3e8af0602

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 612 · function

```
UE::Cook::FCookDirector::AssignRequests::__anon35a3e8af0602(const TRefCountPtr<FCookWorkerServer>& X)
```

Лямбда AST · строки 612–612

```
612 Захват лямбды — [&WorkerId]
612 Возвращает X->GetWorkerId() == WorkerId
```

<a id="sym-1119419"></a>

## UE::Cook::FCookDirector::CopyRemoteWorkers

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 624 · function

```
TArray<TRefCountPtr<FCookWorkerServer>> UE::Cook::FCookDirector::CopyRemoteWorkers() const
```

AST · строки 624–634

```
626 Объявляет — TArray<TRefCountPtr<FCookWorkerServer>> LocalRemoteWorkers;
627 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
628 Вызывает LocalRemoteWorkers.Reset(RemoteWorkers.Num())
629 Перебор — for (const TPair<int32, TRefCountPtr<FCookWorkerServer>>& Pair : RemoteWorkers)
631   Вызывает LocalRemoteWorkers.Add(Pair.Value)
633 Возвращает LocalRemoteWorkers
```

<a id="sym-1119420"></a>

## UE::Cook::FCookDirector::RemoveFromWorker

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 636 · function

```
void UE::Cook::FCookDirector::RemoveFromWorker(FPackageData & PackageData)
```

AST · строки 636–657

```
638 Объявляет — FWorkerId WorkerId = PackageData.GetWorkerAssignment();
639 Если (!WorkerId.IsRemote())
641   Завершает вызов без значения
644 Объявляет — TRefCountPtr<FCookWorkerServer> OwningWorker;
646 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
647 Объявляет — const TRefCountPtr<FCookWorkerServer>* RemoteWorkerPtr = FindRemoteWorkerInLock(WorkerId);
648 Если (!RemoteWorkerPtr)
650   Завершает вызов без значения
652 Записывает в OwningWorker значение *RemoteWorkerPtr
655 Вызывает OwningWorker->AbortAssignment(PackageData, ECookDirectorThread::SchedulerThread, HeartbeatNumber)
656 Записывает в bForceNextHeartbeat значение true
```

<a id="sym-1119421"></a>

## UE::Cook::FCookDirector::BroadcastMessage

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 659 · function

```
void UE::Cook::FCookDirector::BroadcastMessage(const IMPCollectorMessage & Message,ECookBroadcastTiming Timing)
```

AST · строки 659–662

```
661 Вызывает BroadcastMessage(MarshalToCompactBinaryTCP(Message), Timing)
```

<a id="sym-1119422"></a>

## UE::Cook::FCookDirector::BroadcastMessage

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 664 · function

```
void UE::Cook::FCookDirector::BroadcastMessage(UE::CompactBinaryTCP::FMarshalledMessage && Message,ECookBroadcastTiming Timing)
```

AST · строки 664–705

```
666 Если (bReceivingMessages)
668   Вызывает QueuedBroadcasts.Emplace(MoveTemp(Message), Timing)
669   Завершает вызов без значения
673 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
674 Вызывает InitializeWorkers()
676 Объявляет — TArray<TRefCountPtr<FCookWorkerServer>> LocalRemoteWorkers = CopyRemoteWorkers();
677 Перебор — for (TRefCountPtr<FCookWorkerServer>& RemoteWorker : LocalRemoteWorkers)
679   Объявляет — UE::CompactBinaryTCP::FMarshalledMessage CopyMessage(Message);
680   Выбор ветви — switch (Timing)
682     Ветка ECookBroadcastTiming::Immediate
684       Если (RemoteWorker->IsConnected())
686         Вызывает RemoteWorker->SendMessage(MoveTemp(CopyMessage), ECookDirectorThread::SchedulerThread)
688       Иначе
690         Вызывает RemoteWorker->AppendMessage(MoveTemp(CopyMessage), ECookDirectorThread::SchedulerThread)
692       Выходит из ближайшего цикла или switch — break;
694     Ветка ECookBroadcastTiming::AfterAssignPackages
696       Вызывает RemoteWorker->AppendMessage(MoveTemp(CopyMessage), ECookDirectorThread::SchedulerThread)
697       Выходит из ближайшего цикла или switch — break;
699     Ветка default
700       Вызывает checkNoEntry()
701       Выходит из ближайшего цикла или switch — break;
703   Записывает в bHasSentActions значение true
```

<a id="sym-1119423"></a>

## UE::Cook::FCookDirector::InsertBroadcastFence

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 707 · function

```
int32 UE::Cook::FCookDirector::InsertBroadcastFence()
```

AST · строки 707–717

```
709 Объявляет — int32 LocalHeartbeatNumber = HeartbeatNumber;
713 Записывает в bForceNextHeartbeat значение true
714 Вызывает TickFromSchedulerThread()
716 Возвращает LocalHeartbeatNumber
```

<a id="sym-1119424"></a>

## UE::Cook::FCookDirector::IsBroadcastFencePassed

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 719 · function

```
bool UE::Cook::FCookDirector::IsBroadcastFencePassed(int32 Fence,TArray<FWorkerId> * OutPendingWorkers)
```

AST · строки 719–736

```
721 Объявляет — bool bHasPendingWorker = false;
722 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
723 Перебор — for (TPair<int32, TRefCountPtr<FCookWorkerServer>>& Pair : RemoteWorkers)
725   Объявляет — FCookWorkerServer* RemoteWorker = Pair.Value.GetReference();
726   Если (RemoteWorker->GetLastReceivedHeartbeatNumber() < Fence)
728     Записывает в bHasPendingWorker значение true
729     Если (OutPendingWorkers)
731       Вызывает OutPendingWorkers->Add(RemoteWorker->GetWorkerId())
735 Возвращает !bHasPendingWorker
```

<a id="sym-1119425"></a>

## UE::Cook::FCookDirector::TickFromSchedulerThread

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 738 · function

```
void UE::Cook::FCookDirector::TickFromSchedulerThread()
```

AST · строки 738–841

```
740 Объявляет — double CurrentTime = FPlatformTime::Seconds();
741 Если (!CommunicationThread)
743   Вызывает TickCommunication(ECookDirectorThread::SchedulerThread)
746 Объявляет — int32 BusiestNumAssignments = 0;
747 Объявляет — bool bLocalWorkerIdle = true;
748 Объявляет — bool bAnyIdle = false;
749 Объявляет — float DeltaTime = static_cast<float>(CurrentTime - LastTickTimeSeconds);
750 Записывает в LastTickTimeSeconds значение CurrentTime
751 Если (bAllowLocalCooks)
753   Записывает в BusiestNumAssignments значение COTFS.NumMultiprocessLocalWorkerAssignments()
754   Записывает в bLocalWorkerIdle значение BusiestNumAssignments == 0
755   Записывает в bAnyIdle значение bLocalWorkerIdle
756   Вызывает LocalWorkerProfileData->UpdateIdle(bLocalWorkerIdle, DeltaTime)
759 Объявляет — bool bSendHeartbeat;
760 Объявляет — int32 LocalHeartbeatNumber;
761 Вызывает TickHeartbeat(bForceNextHeartbeat, CurrentTime, bSendHeartbeat, LocalHeartbeatNumber)
762 Записывает в bForceNextHeartbeat значение false
764 Объявляет — TArray<TRefCountPtr<FCookWorkerServer>, TInlineAllocator<16>> WorkersWithMessage;
765 Объявляет — bool bAllWorkersConnected = false;
766 Если (bWorkersInitialized)
768   Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
769   Записывает в bAllWorkersConnected значение true
770   Перебор — for (TPair<int32, TRefCountPtr<FCookWorkerServer>>& Pair : RemoteWorkers)
772     Объявляет — FCookWorkerServer* RemoteWorker = Pair.Value.GetReference();
773     Объявляет — FCookWorkerProfileData& ProfileData = RemoteWorkerProfileDatas[RemoteWorker->GetProfileId()];
774     Обновляет bAllWorkersConnected операцией &= с RemoteWorker->IsConnected()
775     Объявляет — int32 NumAssignments = RemoteWorker->NumAssignments();
776     Записывает в BusiestNumAssignments значение FMath::Max(NumAssignments, BusiestNumAssignments)
777     Объявляет — bool bWorkerIdle = NumAssignments == 0;
778     Обновляет bAnyIdle операцией |= с bWorkerIdle
779     Вызывает ProfileData.UpdateIdle(bWorkerIdle, DeltaTime)
780     Если (RemoteWorker->HasMessages())
782       Вызывает WorkersWithMessage.Add(RemoteWorker)
784     Если (bSendHeartbeat)
786       Вызывает RemoteWorker->SignalHeartbeat(ECookDirectorThread::SchedulerThread, LocalHeartbeatNumber)
789   Перебор — for (TPair<FCookWorkerServer*, TRefCountPtr<FCookWorkerServer>>& Pair : ShuttingDownWorkers)
791     Если (Pair.Value && Pair.Value->HasMessages())
793       Вызывает WorkersWithMessage.Add(Pair.Value)
796   Вызывает ReassignAbortedPackages(DeferredPackagesToReassign)
797   Вызывает RetractionHandler->TickFromSchedulerThread(bAllWorkersConnected, bAnyIdle, BusiestNumAssignments)
800 Объявляет — bool bIsStalled = bLocalWorkerIdle && WorkersWithMessage.IsEmpty();
801 Если (bIsStalled)
805   Объявляет — bool bRemoteWorkerHasWork = !COTFS.PackageDatas->GetAssignedToWorkerSet().IsEmpty();
806   Если (!bRemoteWorkerHasWork)
810     Перебор — for (FPackageData* PackageData : COTFS.PackageDatas->GetSaveStalledSet())
812       Если (PackageData->IsInStateProperty(EPackageStateProperty::AssignedToWorkerProperty))
814         Записывает в bRemoteWorkerHasWork значение true
815         Выходит из ближайшего цикла или switch — break;
819   Записывает в bIsStalled значение bIsStalled && bRemoteWorkerHasWork
823 Записывает в bReceivingMessages значение true
824 Перебор — for (TRefCountPtr<FCookWorkerServer>& Worker : WorkersWithMessage)
826   Вызывает Worker->HandleReceiveMessages(ECookDirectorThread::SchedulerThread)
828 Записывает в bReceivingMessages значение false
830 Перебор — for (TPair<UE::CompactBinaryTCP::FMarshalledMessage, ECookBroadcastTiming>& Pair : QueuedBroadcasts)
832   Вызывает BroadcastMessage(MoveTemp(Pair.Key), Pair.Value)
834 Вызывает QueuedBroadcasts.Empty()
837 Вызывает WorkersWithMessage.Empty()
839 Вызывает SetWorkersStalled(bIsStalled)
840 Записывает в LastTickTimeSeconds значение CurrentTime
```

<a id="sym-1119426"></a>

## UE::Cook::FCookDirector::UpdateDisplayDiagnostics

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 843 · function

```
void UE::Cook::FCookDirector::UpdateDisplayDiagnostics() const
```

Передаёт управление DisplayRemainingPackages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 843–846

```
845 Вызывает DisplayRemainingPackages()
```

<a id="sym-1119427"></a>

## UE::Cook::FCookDirector::DisplayRemainingPackages

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 848 · function

```
void UE::Cook::FCookDirector::DisplayRemainingPackages() const
```

AST · строки 848–860

```
850 Объявляет — constexpr int32 DisplayWidth = 16;
851 Вызывает UE_LOGF(LogCook, Display, "\t%ls: %d packages remain.", *GetDisplayName(FWorkerId::Local(), DisplayWidth), COTFS.NumMultiprocessLocalWorkerAssignments())
853 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
854 Перебор — for (const TPair<int32, TRefCountPtr<FCookWorkerServer>>& Pair : RemoteWorkers)
856   Объявляет — FCookWorkerServer* RemoteWorker = Pair.Value;
857   Вызывает UE_LOGF(LogCook, Display, "\t%ls: %d packages remain.", *GetDisplayName(*RemoteWorker, DisplayWidth), RemoteWorker->NumAssignments())
```

<a id="sym-1119428"></a>

## UE::Cook::FCookDirector::GetDisplayName

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 862 · function

```
FString UE::Cook::FCookDirector::GetDisplayName(const FWorkerId & WorkerId,int32 PreferredWidth) const
```

AST · строки 862–903

```
864 Объявляет — FString Result;
865 Если (WorkerId.IsInvalid())
867   Записывает в Result значение TEXTVIEW("None")
869 Иначе
869   Если (WorkerId.IsLocal())
871     Записывает в Result значение TEXTVIEW("Local")
873   Иначе
875     Объявляет — const TRefCountPtr<FCookWorkerServer>* RemoteWorker = nullptr;
877     Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
878     Записывает в RemoteWorker значение FindRemoteWorkerInLock(WorkerId)
879     Если (!RemoteWorker)
881       Перебор — for (const TPair<FCookWorkerServer*, TRefCountPtr<FCookWorkerServer>>& Pair : ShuttingDownWorkers)
883         Если (Pair.Value && Pair.Value->GetWorkerId() == WorkerId)
885           Записывает в RemoteWorker значение &Pair.Value
886           Выходит из ближайшего цикла или switch — break;
891     Если (RemoteWorker)
893       Записывает в Result значение FString::Printf(TEXT("%d"), (*RemoteWorker)->GetProfileId())
895     Иначе
897       Записывает в Result значение FString::Printf(TEXT("Unknown (WorkerId %d)"), WorkerId.GetRemoteIndex())
900 Объявляет — constexpr FStringView Prefix(TEXTVIEW("CookWorker "));
901 Записывает в Result значение FString(Prefix) + Result.LeftPad(PreferredWidth-Prefix.Len())
902 Возвращает Result
```

<a id="sym-1119429"></a>

## UE::Cook::FCookDirector::GetDisplayName

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 905 · function

```
FString UE::Cook::FCookDirector::GetDisplayName(const FCookWorkerServer & RemoteWorker,int32 PreferredWidth) const
```

AST · строки 905–911

```
907 Объявляет — FString Result = FString::Printf(TEXT("%d"), RemoteWorker.GetProfileId());
908 Объявляет — constexpr FStringView Prefix(TEXTVIEW("CookWorker "));
909 Записывает в Result значение FString(Prefix) + Result.LeftPad(PreferredWidth - Prefix.Len())
910 Возвращает Result
```

<a id="sym-1119430"></a>

## UE::Cook::FCookDirector::FindRemoteWorkerInLock

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 913 · function

```
const TRefCountPtr<FCookWorkerServer> * UE::Cook::FCookDirector::FindRemoteWorkerInLock(const FWorkerId & WorkerId) const
```

AST · строки 913–920

```
915 Если (!WorkerId.IsRemote())
917   Возвращает nullptr
919 Возвращает RemoteWorkers.Find(WorkerId.GetRemoteIndex())
```

<a id="sym-1119431"></a>

## UE::Cook::FCookDirector::TickCommunication

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 922 · function

```
void UE::Cook::FCookDirector::TickCommunication(ECookDirectorThread TickThread)
```

AST · строки 922–966

```
924 Объявляет — bool bHasShutdownWorkers = false;
925 Вызывает TickWorkerConnects(TickThread)
926 Объявляет — TArray<TRefCountPtr<FCookWorkerServer>, TInlineAllocator<16>> LocalRemoteWorkers;
928 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
929 Перебор — for (const TPair<int32, TRefCountPtr<FCookWorkerServer>>& Pair: RemoteWorkers)
931   Вызывает LocalRemoteWorkers.Add(Pair.Value)
933 Если (!RemoteWorkers.IsEmpty())
935   Записывает в bWorkersActive значение true
937 Иначе
939   Записывает в bWorkersActive значение false
940   Перебор — for (const TPair <FCookWorkerServer*, TRefCountPtr<FCookWorkerServer>>& Pair : ShuttingDownWorkers)
942     Объявляет — FCookWorkerServer* RemoteWorker = Pair.Key;
943     Вызывает check(RemoteWorker->IsShuttingDown())
944     Записывает в bWorkersActive значение bWorkersActive || RemoteWorker->IsFlushingBeforeShutdown()
947 Записывает в bHasShutdownWorkers значение !ShuttingDownWorkers.IsEmpty()
950 Перебор — for (TRefCountPtr<FCookWorkerServer>& RemoteWorker: LocalRemoteWorkers)
952   Вызывает RemoteWorker->TickCommunication(TickThread)
953   Если (RemoteWorker->IsShuttingDown())
955     Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
956     Объявляет — TRefCountPtr<FCookWorkerServer>& Existing = ShuttingDownWorkers.FindOrAdd(RemoteWorker.GetReference());
957     Вызывает check(!Existing)
958     Записывает в bHasShutdownWorkers значение true
962 Если (bHasShutdownWorkers)
964   Вызывает TickWorkerShutdowns(TickThread)
```

<a id="sym-1119432"></a>

## UE::Cook::FCookDirector::PumpCookComplete

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 968 · function

```
void UE::Cook::FCookDirector::PumpCookComplete(bool & bCompleted)
```

AST · строки 968–1031

```
971 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
972 Если (!bCookCompleteSent)
974   Объявляет — bool bAllIdle = true;
975   Перебор — for (TPair<int32, TRefCountPtr<FCookWorkerServer>>& Pair : RemoteWorkers)
977     Объявляет — FCookWorkerServer& RemoteWorker = *Pair.Value;
978     Если (RemoteWorker.NumAssignments() > 0)
980       Записывает в bAllIdle значение false
981       Выходит из ближайшего цикла или switch — break;
985   Если (bAllIdle && FinalIdleHeartbeatFence == -1)
987     Объявляет — bool bSendHeartbeat;
988     Объявляет — double CurrentTime = FPlatformTime::Seconds();
989     Вызывает TickHeartbeat(true /* bForceHeartbeat */, CurrentTime, bSendHeartbeat, FinalIdleHeartbeatFence)
991     Перебор — for (TPair<int32, TRefCountPtr<FCookWorkerServer>>& Pair : RemoteWorkers)
993       Объявляет — FCookWorkerServer& RemoteWorker = *Pair.Value;
994       Вызывает RemoteWorker.SignalHeartbeat(ECookDirectorThread::SchedulerThread, FinalIdleHeartbeatFence)
996     Записывает в bAllIdle значение false
998   Иначе
1000     Перебор — for (TPair<int32, TRefCountPtr<FCookWorkerServer>>& Pair : RemoteWorkers)
1002       Объявляет — FCookWorkerServer& RemoteWorker = *Pair.Value;
1003       Если (RemoteWorker.GetLastReceivedHeartbeatNumber() < FinalIdleHeartbeatFence)
1005         Записывает в bAllIdle значение false
1006         Вызывает SetWorkersStalled(true)
1007         Выходит из ближайшего цикла или switch — break;
1012   Если (bAllIdle)
1014     Перебор — for (TPair<int32, TRefCountPtr<FCookWorkerServer>>& Pair : RemoteWorkers)
1016       Объявляет — FCookWorkerServer& RemoteWorker = *Pair.Value;
1017       Вызывает RemoteWorker.SignalCookComplete(ECookDirectorThread::SchedulerThread)
1018       Вызывает check(RemoteWorker.IsShuttingDown())
1020     Записывает в bCookCompleteSent значение true
1023 Записывает в bCompleted значение !bWorkersActive
1025 Если (bCompleted)
1027   Вызывает DeactivateMachineResourceReduction()
1030 Вызывает TickFromSchedulerThread()
```

<a id="sym-1119433"></a>

## UE::Cook::FCookDirector::ShutdownCookSession

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1033 · function

```
void UE::Cook::FCookDirector::ShutdownCookSession()
```

AST · строки 1033–1109

```
1035 Вызывает StopCommunicationThread()
1038 Цикл — for (;;)
1040   Объявляет — TRefCountPtr<FCookWorkerServer> RemoteWorker;
1042   Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
1043   Если (RemoteWorkers.IsEmpty())
1045     Выходит из ближайшего цикла или switch — break;
1047   Записывает в RemoteWorker значение TMap<int32, TRefCountPtr<FCookWorkerServer>>::TIterator(RemoteWorkers).Value()
1049   Вызывает AbortWorker(RemoteWorker->GetWorkerId(), ECookDirectorThread::SchedulerThread)
1053 Объявляет — TArray<TRefCountPtr<FCookWorkerServer>, TInlineAllocator<16>> WorkersNeedingAbort;
1055 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
1056 Перебор — for (TPair<FCookWorkerServer*, TRefCountPtr<FCookWorkerServer>>& Pair : ShuttingDownWorkers)
1059   Вызывает check(Pair.Value)
1060   Если (Pair.Key->IsFlushingBeforeShutdown())
1062     Вызывает WorkersNeedingAbort.Add(Pair.Value)
1066 Перебор — for (TRefCountPtr<FCookWorkerServer>& RemoteWorker : WorkersNeedingAbort)
1068   Объявляет — TSet<FPackageData*> UnusedPendingPackages;
1069   Вызывает RemoteWorker->AbortWorker(UnusedPendingPackages, ECookDirectorThread::SchedulerThread, HeartbeatNumber)
1073 Цикл — for (;;)
1075   Вызывает TickWorkerShutdowns(ECookDirectorThread::SchedulerThread)
1077   Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
1078   Если (ShuttingDownWorkers.IsEmpty())
1080     Выходит из ближайшего цикла или switch — break;
1083   Объявляет — constexpr float SleepSeconds = 0.010f;
1084   Вызывает FPlatformProcess::Sleep(SleepSeconds)
1088 Вызывает PendingConnections.Reset()
1092 Объявляет — FScopeLock FileTransferScopeLock(&FileTransferLock);
1093 Перебор — for (const ITargetPlatform* TargetPlatform : COTFS.PlatformManager->GetSessionPlatforms())
1095   Объявляет — FString FileTransferRoot = FPaths::Combine(COTFS.GetCookOutputFolder(TargetPlatform), UE::Cook::MPCookTransferRootRelPath);
1097   Вызывает IFileManager::Get().DeleteDirectory(*FileTransferRoot, false /* bRequireExists */, true /* bTree */)
1102 Записывает в bWorkersInitialized значение false
1103 Записывает в bIsFirstAssignment значение true
1104 Записывает в bCookCompleteSent значение false
1105 Записывает в bWorkersActive значение false
1106 Записывает в HeartbeatNumber значение 0
1107 Записывает в NextHeartbeatTimeSeconds значение 0.
1108 Записывает в FinalIdleHeartbeatFence значение -1
```

<a id="sym-1119434"></a>

## UE::Cook::FCookDirector::Register

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1111 · function

```
void UE::Cook::FCookDirector::Register(IMPCollector * Collector)
```

AST · строки 1111–1122

```
1113 Объявляет — TRefCountPtr<IMPCollector>& Existing = Collectors.FindOrAdd(Collector->GetMessageType());
1114 Если (Existing)
1116   Вызывает UE_LOGF(LogCook, Error, "Duplicate IMPCollectors registered. Guid: %ls, Existing: %ls, Registering: %ls. Keeping the Existing.", *Collector->GetMessageType().ToString(), Existing->GetDebugName(), Collector->GetDebugName())
1119   Завершает вызов без значения
1121 Записывает в Existing значение Collector
```

<a id="sym-1119435"></a>

## UE::Cook::FCookDirector::Unregister

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1124 · function

```
void UE::Cook::FCookDirector::Unregister(IMPCollector * Collector)
```

AST · строки 1124–1135

```
1126 Объявляет — TRefCountPtr<IMPCollector> Existing;
1127 Вызывает Collectors.RemoveAndCopyValue(Collector->GetMessageType(), Existing)
1128 Если (Existing && Existing.GetReference() != Collector)
1130   Вызывает UE_LOGF(LogCook, Error, "Duplicate IMPCollector during Unregister. Guid: %ls, Existing: %ls, Unregistering: %ls. Ignoring the Unregister.", *Collector->GetMessageType().ToString(), Existing->GetDebugName(), Collector->GetDebugName())
1133   Вызывает Collectors.Add(Collector->GetMessageType(), MoveTemp(Existing))
```

<a id="sym-1119436"></a>

## UE::Cook::FCookDirector::SetWorkersStalled

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1137 · function

```
void UE::Cook::FCookDirector::SetWorkersStalled(bool bInWorkersStalled)
```

AST · строки 1137–1165

```
1139 Если (bInWorkersStalled != bWorkersStalled)
1141   Записывает в bWorkersStalled значение bInWorkersStalled
1142   Если (bWorkersStalled)
1144     Объявляет — const double CurrentTime = FPlatformTime::Seconds();
1145     Записывает в WorkersStalledStartTimeSeconds значение CurrentTime
1146     Записывает в WorkersStalledWarnTimeSeconds значение CurrentTime + GCookProgressWarnBusyTime
1148   Иначе
1150     Записывает в WorkersStalledStartTimeSeconds значение MAX_flt
1151     Записывает в WorkersStalledWarnTimeSeconds значение MAX_flt
1154 Иначе
1154   Если (bWorkersStalled)
1156     Объявляет — const double CurrentTime = FPlatformTime::Seconds();
1157     Если (CurrentTime >= WorkersStalledWarnTimeSeconds)
1159       Вызывает UE_LOGF(LogCook, Display, "Cooker has been blocked with no results from remote CookWorkers for %.0f seconds.", (float)(CurrentTime - WorkersStalledStartTimeSeconds))
1162       Записывает в WorkersStalledWarnTimeSeconds значение CurrentTime + GCookProgressWarnBusyTime
```

<a id="sym-1119437"></a>

## UE::Cook::FCookDirector::TickHeartbeat

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1167 · function

```
void UE::Cook::FCookDirector::TickHeartbeat(bool bForceHeartbeat,double CurrentTimeSeconds,bool & bOutSendHeartbeat,int32 & OutHeartbeatNumber)
```

AST · строки 1167–1193

```
1170 Объявляет — constexpr float HeartbeatPeriodSeconds = 30.f;
1172 Записывает в bOutSendHeartbeat значение false
1173 Записывает в OutHeartbeatNumber значение HeartbeatNumber
1174 Если (bForceHeartbeat)
1176   Записывает в bOutSendHeartbeat значение true
1178 Иначе
1178   Если (NextHeartbeatTimeSeconds == 0.)
1180     Записывает в NextHeartbeatTimeSeconds значение CurrentTimeSeconds + HeartbeatPeriodSeconds
1182   Иначе
1182     Если (CurrentTimeSeconds >= NextHeartbeatTimeSeconds)
1184       Записывает в bOutSendHeartbeat значение true
1187 Если (bOutSendHeartbeat)
1189   Вызывает checkf(HeartbeatNumber < MAX_int32, TEXT("Overflow"))
1190   Операция — HeartbeatNumber++
1191   Записывает в NextHeartbeatTimeSeconds значение CurrentTimeSeconds + HeartbeatPeriodSeconds
```

<a id="sym-1119438"></a>

## UE::Cook::FCookDirector::ResetFinalIdleHeartbeatFence

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1195 · function

```
void UE::Cook::FCookDirector::ResetFinalIdleHeartbeatFence()
```

Выполняет присваивание FinalIdleHeartbeatFence из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1195–1198

```
1197 Записывает в FinalIdleHeartbeatFence значение -1
```

<a id="sym-1119439"></a>

## UE::Cook::FCookDirector::HandleHeartbeatMessage

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1200 · function

```
void UE::Cook::FCookDirector::HandleHeartbeatMessage(FMPCollectorServerMessageContext & Context,bool bReadSuccessful,FHeartbeatMessage && Message)
```

AST · строки 1200–1211

```
1203 Если (!bReadSuccessful)
1205   Вызывает UE_LOGF(LogCook, Error, "Corrupt HeartbeatMessage received from CookWorker %d. It will be ignored.", Context.GetProfileId())
1207   Завершает вызов без значения
1210 Вызывает Context.GetCookWorkerServer()->SetLastReceivedHeartbeatNumberInLock(Message.HeartbeatNumber)
```

<a id="sym-1119440"></a>

## UE::Cook::FCookDirector::HandleFileTransferMessage

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1213 · function

```
void UE::Cook::FCookDirector::HandleFileTransferMessage(FCookWorkerServer & FromWorker,FFileTransferMessage && Message)
```

AST · строки 1213–1218

```
1215 Вызывает MoveFileSynchronized(*Message.TempFileName, *Message.TargetFileName, FromWorker.GetWorkerId(), FromWorker.GetProfileId())
```

<a id="sym-1119441"></a>

## UE::Cook::FCookDirector::ReportFileTransferFromLocalWorker

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1220 · function

```
void UE::Cook::FCookDirector::ReportFileTransferFromLocalWorker(FStringView TempFileName,FStringView TargetFileName)
```

AST · строки 1220–1226

```
1222 Объявляет — FScopeLock FileTransferScopeLock(&FileTransferLock);
1223 Объявляет — TStringBuilder<256> TempFileNameStr(InPlace, TempFileName);
1224 Объявляет — TStringBuilder<256> TargetFileNameStr(InPlace, TargetFileName);
1225 Вызывает MoveFileSynchronized(*TempFileNameStr, *TargetFileNameStr, FWorkerId::Local(), (uint32)-1)
```

<a id="sym-1119442"></a>

## UE::Cook::FCookDirector::MoveFileSynchronized

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1228 · function

```
void UE::Cook::FCookDirector::MoveFileSynchronized(const TCHAR * TempFileName,const TCHAR * TargetFileName,FWorkerId WorkerId,uint32 WorkerProfileId)
```

AST · строки 1228–1247

```
1237 Объявляет — FScopeLock FileTransferScopeLock(&FileTransferLock);
1238 Объявляет — bool bMoveSucceeded = IFileManager::Get().Move(TargetFileName, TempFileName, true /* bReplace */, false /* EvenIfReadOnly */);
1240 Если (!bMoveSucceeded)
1242   Вызывает UE_LOGF(LogCook, Error, "Could not move UObject::CookAdditionalFilesOverride file transferred from CookWorker %ls from %ls -> %ls. " "The file will be missing from cook output.", WorkerId.IsLocal() ? TEXT("Local") : *FString::Printf(TEXT("%u"), WorkerProfileId), TempFileName, TargetFileName)
```

<a id="sym-1119443"></a>

## UE::Cook::FCookDirector::HasSentActions

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1249 · function

```
bool UE::Cook::FCookDirector::HasSentActions() const
```

AST · строки 1249–1252

```
1251 Возвращает bHasSentActions
```

<a id="sym-1119444"></a>

## UE::Cook::FCookDirector::ClearHasSentActions

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1254 · function

```
void UE::Cook::FCookDirector::ClearHasSentActions()
```

Выполняет присваивание bHasSentActions из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1254–1257

```
1256 Записывает в bHasSentActions значение false
```

<a id="sym-1119445"></a>

## UE::Cook::FCookDirector::FPendingConnection::FPendingConnection

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1259 · function

```
UE::Cook::FCookDirector::FPendingConnection::FPendingConnection(FPendingConnection && Other)
```

Границы Ctags · строки 1259–1263

```
1261 Вызывает Swap(Socket, Other.Socket)
1262 Записывает в Buffer значение MoveTemp(Other.Buffer)
```

<a id="sym-1119446"></a>

## UE::Cook::FCookDirector::FPendingConnection::~FPendingConnection

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1265 · function

```
UE::Cook::FCookDirector::FPendingConnection::~FPendingConnection()
```

Передаёт управление Sockets::CloseSocket с аргументами Socket. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1265–1268

```
1267 Вызывает Sockets::CloseSocket(Socket)
```

<a id="sym-1119447"></a>

## UE::Cook::FCookDirector::FPendingConnection::DetachSocket

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1270 · function

```
FSocket * UE::Cook::FCookDirector::FPendingConnection::DetachSocket()
```

Границы Ctags · строки 1270–1275

```
1272 Объявляет — FSocket* Result = Socket;
1273 Записывает в Socket значение nullptr
1274 Возвращает Result
```

<a id="sym-1119448"></a>

## UE::Cook::FWorkerConnectMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1277 · function

```
void UE::Cook::FWorkerConnectMessage::Write(FCbWriter & Writer) const
```

AST · строки 1277–1280

```
1279 Операция — Writer << "RemoteIndex" << RemoteIndex
```

<a id="sym-1119449"></a>

## UE::Cook::FWorkerConnectMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1282 · function

```
bool UE::Cook::FWorkerConnectMessage::TryRead(FCbObjectView Object)
```

AST · строки 1282–1286

```
1284 Записывает в RemoteIndex значение Object["RemoteIndex"].AsInt32(-1)
1285 Возвращает RemoteIndex >= 0
```

<a id="sym-1119450"></a>

## UE::Cook::FCookDirector::TryCreateWorkerConnectSocket

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1290 · function

```
bool UE::Cook::FCookDirector::TryCreateWorkerConnectSocket()
```

AST · строки 1290–1315

```
1292 Если (WorkerConnectSocket)
1294   Возвращает true
1296 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
1297 Если (!SocketSubsystem)
1300   Возвращает false
1303 Объявляет — FString ErrorReason;
1304 Объявляет — TSharedPtr<FInternetAddr> ListenAddr;
1305 Записывает в WorkerConnectSocket значение Sockets::CreateListenSocket(WorkerConnectPort, ListenAddr, WorkerConnectAuthority, TEXT("FCookDirector-WorkerConnect"), ErrorReason)
1307 Если (!WorkerConnectSocket)
1309   Вызывает UE_LOGF(LogCook, Error, "CookDirector could not create listen socket, CookWorkers will be disabled. Reason: %ls.", *ErrorReason)
1312   Возвращает false
1314 Возвращает true
```

<a id="sym-1119451"></a>

## UE::Cook::FCookDirector::InitializeWorkers

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1318 · function

```
void UE::Cook::FCookDirector::InitializeWorkers()
```

AST с фрагментами · строки 1318–1380

```
1320 Если (bWorkersInitialized)
1322   Завершает вызов без значения
1324 Объявляет — int32 InitialRequestCount = COTFS.InitialRequestCount;
1325 Записывает в bWorkersInitialized значение true
1327 Вызывает check(!CommunicationThread)
1328 Вызывает check(RemoteWorkers.IsEmpty())
1329 Объявляет — bool bSucceeded = false;
1330 Операция — ON_SCOPE_EXIT { if (!bSucceeded) { bWorkersActive = false; } }
1338 Объявляет — constexpr int32 MinRequestsForMPCookWithCookSinglePackage = 100;
1339 Объявляет — UE::Cook::FCookByTheBookOptions& Options = *COTFS.CookByTheBookOptions;
1340 Если (!bCookProcessCountSetByCommandLine && (Options.bSkipHardReferences || (Options.bSkipSoftReferences && InitialRequestCount < MinRequestsForMPCookWithCookSinglePackage)))
1344   Вызывает UE_LOGF(LogCook, Display, "CookDirector initialization skipped: -CookSinglePackage was requested. CookMultiprocess is disabled and the cooker is running as a single process.")
1346   Завершает вызов без значения
1348 Если (Options.bCookList)
1350   Вызывает UE_LOGF(LogCook, Display, "CookDirector initialization skipped: -CookList was requested. CookMultiprocess is disabled and the cooker is running as a single process.")
1352   Завершает вызов без значения
1355 Вызывает UE_LOGF(LogCook, Display, "CookProcessCount=%d. CookMultiprocess is enabled with 1 CookDirector and %d %ls.", RequestedCookWorkerCount + 1, RequestedCookWorkerCount, RequestedCookWorkerCount > 1 ? TEXT("CookWorkers") : TEXT("CookWorker"))
1359 Вызывает ActivateMachineResourceReduction()
1361 Если (!TryCreateWorkerConnectSocket())
1363   Завершает вызов без значения
1366 Вызывает RemoteWorkers.Reserve(RequestedCookWorkerCount)
1367 Цикл — for (int32 RemoteIndex = 0; RemoteIndex < RequestedCookWorkerCount; ++RemoteIndex)
1369   Объявляет — int32 ProfileId = RemoteWorkerProfileDatas.Num();
1370   Вызывает RemoteWorkerProfileDatas.Emplace()
1371   Вызывает RemoteWorkers.Add(RemoteIndex, new FCookWorkerServer(*this, ProfileId, FWorkerId::FromRemoteIndex(RemoteIndex)))
1374 Записывает в bWorkersActive значение true
1376 Вызывает ConstructReadonlyThreadVariables()
1377 Вызывает ShutdownEvent->Reset()
1378 Вызывает LaunchCommunicationThread()
1379 Записывает в bSucceeded значение true
```

<a id="sym-1119452"></a>

## UE::Cook::FCookDirector::RecreateWorkers

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1382 · function

```
void UE::Cook::FCookDirector::RecreateWorkers()
```

AST · строки 1382–1426

```
1387 Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
1388 Если (RemoteWorkers.Num() >= RequestedCookWorkerCount || !WorkerConnectSocket)
1390   Завершает вызов без значения
1393 Объявляет — TArray<uint8> UnusedRemoteIndexes;
1394 Вызывает RemoteWorkers.KeySort(TLess<>())
1395 Объявляет — uint8 NextPossiblyOpenIndex = 0;
1396 Перебор — for (TPair<int32, TRefCountPtr<FCookWorkerServer>>& Pair : RemoteWorkers)
1398   Вызывает check(NextPossiblyOpenIndex <= Pair.Key)
1399   Цикл с условием — while (NextPossiblyOpenIndex != Pair.Key)
1401     Вызывает UnusedRemoteIndexes.Add(NextPossiblyOpenIndex++)
1407 Цикл с условием — while (RemoteWorkers.Num() < RequestedCookWorkerCount)
1409   Объявляет — uint8 RemoteIndex;
1410   Если (UnusedRemoteIndexes.Num())
1412     Записывает в RemoteIndex значение UnusedRemoteIndexes[0]
1413     Вызывает UnusedRemoteIndexes.RemoveAtSwap(0)
1415   Иначе
1417     Записывает в RemoteIndex значение RemoteWorkers.Num()
1419   Объявляет — int32 ProfileId = RemoteWorkerProfileDatas.Num();
1420   Вызывает RemoteWorkerProfileDatas.Emplace()
1421   Вызывает RemoteWorkers.Add(RemoteIndex, new FCookWorkerServer(*this, ProfileId, FWorkerId::FromRemoteIndex(RemoteIndex)))
1423   Записывает в bWorkersActive значение true
```

<a id="sym-1119453"></a>

## UE::Cook::FCookDirector::ActivateMachineResourceReduction

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1427 · function

```
void UE::Cook::FCookDirector::ActivateMachineResourceReduction()
```

AST с фрагментами · строки 1427–1487

```
1429 Если (bHasReducedMachineResources)
1431   Завершает вызов без значения
1433 Записывает в bHasReducedMachineResources значение true
1437 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SavedResources.MemoryMaxUsedPhysical = COTFS.MemoryMaxUsedPhysical;
1439 Записывает в SavedResources.MemoryMaxUsedVirtual значение COTFS.MemoryMaxUsedVirtual
1440 Записывает в COTFS.MemoryMaxUsedPhysical значение 0
1441 Записывает в COTFS.MemoryMaxUsedVirtual значение 0
1442 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS SavedResources.MemoryMinFreeVirtual = COTFS.MemoryMinFreeVirtual;
1445 Записывает в SavedResources.MemoryMinFreePhysical значение COTFS.MemoryMinFreePhysical
1446 Записывает в COTFS.MemoryMinFreeVirtual значение 0
1447 Записывает в COTFS.MemoryMinFreePhysical значение 0
1448 Записывает в SavedResources.MemoryTriggerGCAtPressureLevel значение COTFS.MemoryTriggerGCAtPressureLevel
1449 Записывает в COTFS.MemoryTriggerGCAtPressureLevel значение FGenericPlatformMemoryStats::EMemoryPressureStatus::Critical
1451 Вызывает UE_LOGF(LogCook, Display, "CookMultiprocess changed CookSettings for Memory:%ls", *COTFS.GetCookSettingsForMemoryLogText())
1455 Объявляет — int32 NumProcesses = RequestedCookWorkerCount + 1;
1456 Объявляет — int32 NumberOfCores = FPlatformMisc::NumberOfCores();
1457 Объявляет — int32 HyperThreadCount = FPlatformMisc::NumberOfCoresIncludingHyperthreads();
1458 Объявляет — int32 NumberOfHyperThreadsPerCore = HyperThreadCount / NumberOfCores;
1459 Записывает в CoreLimit значение FMath::Max(NumberOfCores / NumProcesses, 1)
1460 Записывает в SavedResources.NumberOfCores значение NumberOfCores
1461 Записывает в SavedResources.HyperThreadCount значение HyperThreadCount
1463 Объявляет — const TCHAR* CommandLine = FCommandLine::Get();
1464 Объявляет — float CoreOversubscription = 1.0f;
1465 Если (FParse::Value(CommandLine, TEXT("-MPCookCoreSubscription="), CoreOversubscription))
1467   Записывает в CoreLimit значение FMath::Clamp(static_cast<int32>(CoreLimit*CoreOversubscription), 1, NumberOfCores)
1470 Объявляет — int32 CoreIncludingHyperthreadsLimit = CoreLimit * NumberOfHyperThreadsPerCore;
1471 Объявляет — int32 NumberOfWorkers = FMath::Max(CoreLimit - 1, 1) * NumberOfHyperThreadsPerCore;
1474 Вызывает check(IsInGameThread())
1475 Объявляет — int32 NumForegroundWorkers = FMath::Min<uint32>(GNumForegroundWorkers, NumberOfWorkers);
1476 Объявляет — int32 NumBackgroundWorkers = FMath::Max(1, NumberOfWorkers - NumForegroundWorkers);
1477 Записывает в NumForegroundWorkers значение FMath::Max(1, NumberOfWorkers - NumBackgroundWorkers)
1478 Вызывает LowLevelTasks::FScheduler::Get().RestartWorkers(NumForegroundWorkers, NumBackgroundWorkers)
1481 Вызывает GShaderCompilingManager->OnMachineResourcesChanged(CoreLimit, CoreIncludingHyperthreadsLimit)
1483 Вызывает UE_LOGF(LogCook, Display, "CookMultiprocess changed number of cores from %d to %d.", NumberOfCores, CoreLimit)
1485 Вызывает UE_LOGF(LogCook, Display, "CookMultiprocess changed number of hyperthreads from %d to %d.", HyperThreadCount, CoreIncludingHyperthreadsLimit)
```

<a id="sym-1119454"></a>

## UE::Cook::FCookDirector::DeactivateMachineResourceReduction

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1489 · function

```
void UE::Cook::FCookDirector::DeactivateMachineResourceReduction()
```

AST с фрагментами · строки 1489–1519

```
1491 Если (!bHasReducedMachineResources)
1493   Завершает вызов без значения
1495 Записывает в bHasReducedMachineResources значение false
1497 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS COTFS.MemoryMaxUsedPhysical = SavedResources.MemoryMaxUsedPhysical;
1499 Записывает в COTFS.MemoryMaxUsedVirtual значение SavedResources.MemoryMaxUsedVirtual
1500 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS COTFS.MemoryMinFreeVirtual = SavedResources.MemoryMinFreeVirtual;
1503 Записывает в COTFS.MemoryMinFreePhysical значение SavedResources.MemoryMinFreePhysical
1504 Записывает в COTFS.MemoryTriggerGCAtPressureLevel значение SavedResources.MemoryTriggerGCAtPressureLevel
1506 Вызывает UE_LOGF(LogCook, Display, "CookMultiprocess restored CookSettings for Memory:%ls", *COTFS.GetCookSettingsForMemoryLogText())
1509 Вызывает check(IsInGameThread())
1512 Вызывает LowLevelTasks::FScheduler::Get().RestartWorkers()
1514 Вызывает GShaderCompilingManager->OnMachineResourcesChanged(SavedResources.NumberOfCores, SavedResources.HyperThreadCount)
1516 Вызывает UE_LOGF(LogCook, Display, "CookMultiprocess restored number of cores to %d.", SavedResources.NumberOfCores)
1517 Вызывает UE_LOGF(LogCook, Display, "CookMultiprocess restored number of hyperthreads to %d.", SavedResources.HyperThreadCount)
```

<a id="sym-1119455"></a>

## UE::Cook::FCookDirector::TickWorkerConnects

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1521 · function

```
void UE::Cook::FCookDirector::TickWorkerConnects(ECookDirectorThread TickThread)
```

AST · строки 1521–1613

```
1523 Объявляет — using namespace UE::CompactBinaryTCP;
1525 Если (!WorkerConnectSocket)
1527   Завершает вызов без значения
1530 Объявляет — bool bReadReady;
1531 Цикл с условием — while (WorkerConnectSocket->HasPendingConnection(bReadReady) && bReadReady)
1533   Объявляет — FSocket* WorkerSocket = WorkerConnectSocket->Accept(TEXT("Client Connection"));
1534   Если (!WorkerSocket)
1536     Вызывает UE_LOGF(LogCook, Warning, "Pending connection failed to create a ClientSocket.")
1538   Иначе
1540     Вызывает WorkerSocket->SetNonBlocking(true)
1541     Вызывает PendingConnections.Add(FPendingConnection(WorkerSocket))
1545 Цикл — for (TArray<FPendingConnection>::TIterator Iter(PendingConnections); Iter; ++Iter)
1547   Объявляет — FPendingConnection& Conn = *Iter;
1548   Объявляет — TArray<FMarshalledMessage> Messages;
1549   Объявляет — EConnectionStatus Status;
1550   Записывает в Status значение TryReadPacket(Conn.Socket, Conn.Buffer, Messages)
1551   Если (Status != EConnectionStatus::Okay)
1553     Вызывает UE_LOGF(LogCook, Warning, "Pending connection failed before sending a WorkerPacket: %ls", DescribeStatus(Status))
1555     Вызывает Iter.RemoveCurrent()
1557   Если (Messages.Num() == 0)
1559     Переходит к следующей итерации — continue;
1561   Объявляет — FPendingConnection LocalConn(MoveTemp(Conn));
1562   Вызывает Iter.RemoveCurrent()
1564   Если (Messages[0].MessageType != FWorkerConnectMessage::MessageType)
1566     Вызывает UE_LOGF(LogCook, Warning, "Pending connection sent a different message before sending a connection message. MessageType: %ls. Connection will be ignored.", *Messages[0].MessageType.ToString())
1569     Переходит к следующей итерации — continue;
1571   Объявляет — FWorkerConnectMessage Message;
1572   Если (!Message.TryRead(MoveTemp(Messages[0].Object)))
1574     Вызывает UE_LOGF(LogCook, Warning, "Pending connection sent an invalid Connection Message. Connection will be ignored.")
1576     Переходит к следующей итерации — continue;
1578   Объявляет — TRefCountPtr<FCookWorkerServer> RemoteWorker;
1580   Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
1581   Объявляет — TRefCountPtr<FCookWorkerServer>* RemoteWorkerPtr;
1582   Записывает в RemoteWorkerPtr значение RemoteWorkers.Find(Message.RemoteIndex)
1583   Если (!RemoteWorkerPtr)
1585     Объявляет — TStringBuilder<256> ValidIndexes;
1586     Если (RemoteWorkers.Num())
1588       Вызывает RemoteWorkers.KeySort(TLess<>())
1589       Перебор — for (TPair<int32, TRefCountPtr<FCookWorkerServer>>& Pair : RemoteWorkers)
1591         Вызывает ValidIndexes.Appendf(TEXT("%d,"), Pair.Key)
1593       Вызывает ValidIndexes.RemoveSuffix(1)
1595     Вызывает UE_LOGF(LogCook, Warning, "Pending connection sent a Connection Message with invalid RemoteIndex %d. ValidIndexes = {%ls}. Connection will be ignored.", Message.RemoteIndex, *ValidIndexes)
1598     Переходит к следующей итерации — continue;
1600   Записывает в RemoteWorker значение *RemoteWorkerPtr
1603   Объявляет — FSocket* LocalSocket = LocalConn.DetachSocket();
1604   Вызывает Messages.RemoveAt(0)
1605   Если (!RemoteWorker->TryHandleConnectMessage(Message, LocalSocket, MoveTemp(Messages), TickThread))
1607     Вызывает UE_LOGF(LogCook, Warning, "Pending connection sent a Connection Message with an already in-use RemoteIndex. Connection will be ignored.")
1609     Вызывает Sockets::CloseSocket(LocalSocket)
1610     Переходит к следующей итерации — continue;
```

<a id="sym-1119456"></a>

## UE::Cook::FCookDirector::TickWorkerShutdowns

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1615 · function

```
void UE::Cook::FCookDirector::TickWorkerShutdowns(ECookDirectorThread TickThread)
```

AST · строки 1615–1667

```
1618 Объявляет — TArray<TRefCountPtr<FCookWorkerServer>> NewShutdowns;
1619 Объявляет — TArray<TRefCountPtr<FCookWorkerServer>, TInlineAllocator<16>> LocalRemoteWorkers;
1621 Объявляет — FScopeLock RemoteWorkersScopeLock(&CommunicationLock);
1622 Перебор — for (TPair<FCookWorkerServer*, TRefCountPtr<FCookWorkerServer>>& Pair : ShuttingDownWorkers)
1624   Если (!Pair.Value)
1626     Вызывает NewShutdowns.Emplace(Pair.Key)
1628   Иначе
1630     Вызывает LocalRemoteWorkers.Add(Pair.Value)
1634 Если (!NewShutdowns.IsEmpty())
1636   Перебор — for (FCookWorkerServer* NewShutdown : NewShutdowns)
1638     Вызывает AbortWorker(NewShutdown->GetWorkerId(), TickThread)
1640     Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
1641     Вызывает verify(ShuttingDownWorkers.FindOrAdd(NewShutdown).IsValid())
1643     Вызывает LocalRemoteWorkers.Emplace(NewShutdown)
1647 Объявляет — TArray<TRefCountPtr<FCookWorkerServer>, TInlineAllocator<16>> CompletedWorkers;
1648 Перебор — for (TRefCountPtr<FCookWorkerServer>& RemoteWorker : LocalRemoteWorkers)
1650   Вызывает RemoteWorker->TickCommunication(TickThread)
1651   Если (RemoteWorker->IsShutdownComplete())
1653     Вызывает CompletedWorkers.Add(RemoteWorker)
1656 Вызывает LocalRemoteWorkers.Empty()
1658 Если (!CompletedWorkers.IsEmpty())
1660   Объявляет — FScopeLock CommunicationScopeLock(&CommunicationLock);
1661   Перебор — for (TRefCountPtr<FCookWorkerServer>& CompletedWorker : CompletedWorkers)
1663     Вызывает ShuttingDownWorkers.Remove(CompletedWorker.GetReference())
1666 Вызывает CompletedWorkers.Empty()
```

<a id="sym-1119457"></a>

## UE::Cook::FCookDirector::GetWorkerLogFileName

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1669 · function

```
FString UE::Cook::FCookDirector::GetWorkerLogFileName(int32 ProfileId)
```

AST · строки 1669–1676

```
1671 Объявляет — FString DirectorLogFileName = FGenericPlatformOutputDevices::GetAbsoluteLogFilename();
1672 Объявляет — FStringView BaseFileName = FPathViews::GetBaseFilenameWithPath(DirectorLogFileName);
1673 Объявляет — FStringView Extension = FPathViews::GetExtension(DirectorLogFileName, true /* bIncludeDot */);
1674 Возвращает FString::Printf(TEXT("%.*s_Worker%d%*s"), BaseFileName.Len(), BaseFileName.GetData(), ProfileId, Extension.Len(), Extension.GetData())
```

<a id="sym-1119458"></a>

## UE::Cook::FCookDirector::GetWorkerCommandLine

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1678 · function

```
FString UE::Cook::FCookDirector::GetWorkerCommandLine(FWorkerId WorkerId,int32 ProfileId)
```

AST · строки 1678–1788

```
1680 Объявляет — const TCHAR* CommandLine = FCommandLine::Get();
1682 Объявляет — const TCHAR* ProjectName = FApp::GetProjectName();
1683 Вызывает checkf(ProjectName && ProjectName[0], TEXT("Expected UnrealEditor to be running with a non-empty project name"))
1687 Объявляет — FString Token;
1688 Объявляет — TArray<FString> Tokens;
1689 Объявляет — bool bAssetRegistryCacheWritingDisabled = false;
1690 Цикл с условием — while (FParse::Token(CommandLine, Token, false /* bUseEscape */))
1692   Если (Token.IsEmpty())
1694     Переходит к следующей итерации — continue;
1696   Если (Token.StartsWith(TEXT("-run=")) || Token == TEXT("-CookOnTheFly") || Token == TEXT("-CookWorker") || Token.StartsWith(TEXT("-CookCultures")) || Token.StartsWith(TEXT("-CookDirectorHost=")) || Token.StartsWith(TEXT("-MultiprocessId=")) || Token.StartsWith(TEXT("-CookProfileId=")) || Token.StartsWith(TEXT("-ShowCookWorker")) || Token.StartsWith(TEXT("-CoreLimit")) || Token.StartsWith(TEXT("-PhysicalCoreLimit")) || Token.StartsWith(TEXT("-MPCookCoreSubscription")) || Token.StartsWith(TEXT("-CookProcessCount=")) || Token.StartsWith(TEXT("-abslog=")) || Token.StartsWith(TEXT("-unattended")) )
1712     Переходит к следующей итерации — continue;
1714   Иначе
1714     Если (Token.StartsWith(TEXT("-tracefile=")))
1716       Объявляет — FString TraceFile;
1717       Объявляет — FString TokenString(Token);
1718       Если (FParse::Value(*TokenString, TEXT("-tracefile="), TraceFile) && !TraceFile.IsEmpty())
1720         Объявляет — FStringView BaseFilenameWithPath = FPathViews::GetBaseFilenameWithPath(TraceFile);
1721         Объявляет — FStringView Extension = FPathViews::GetExtension(TraceFile, true /* bIncludeDot */);
1722         Вызывает Tokens.Add(FString::Printf(TEXT("-tracefile=\"%.*s_Worker%d%.*s\""), BaseFilenameWithPath.Len(), BaseFilenameWithPath.GetData(), ProfileId, Extension.Len(), Extension.GetData()))
1726         Переходит к следующей итерации — continue;
1729     Иначе
1729       Если (Token == TEXT("-NoAssetRegistryCacheWrite"))
1733         Вызывает Tokens.Add(TEXT("-NoAssetRegistryDiscoveryCache"))
1734         Записывает в bAssetRegistryCacheWritingDisabled значение true
1736   Вызывает Tokens.Add(MoveTemp(Token))
1739 Если (Tokens[0] != ProjectName && !Tokens[0].EndsWith(TEXT(".uproject"), ESearchCase::IgnoreCase))
1741   Объявляет — FString ProjectFilePath = FPaths::GetProjectFilePath();
1742   Если (!FPaths::IsSamePath(Tokens[0], ProjectFilePath))
1744     Вызывает Tokens.Insert(ProjectFilePath, 0)
1747 Вызывает Tokens.Insert(TEXT("-run=cook"), 1)
1748 Вызывает Tokens.Insert(TEXT("-cookworker"), 2)
1749 Вызывает Tokens.Insert(FString::Printf(TEXT("-CookProfileId=%d"), ProfileId), 3)
1750 Вызывает Tokens.Insert(FString::Printf(TEXT("-MultiprocessId=%d"), WorkerId.GetMultiprocessId()), 4)
1753 Вызывает check(!WorkerConnectAuthority.IsEmpty())
1754 Вызывает Tokens.Add(FString::Printf(TEXT("-CookDirectorHost=%s"), *WorkerConnectAuthority))
1755 Вызывает Tokens.Add(TEXT("-unattended"))
1756 Вызывает Tokens.Add(FString::Printf(TEXT("-abslog=%s"), *GetWorkerLogFileName(ProfileId)))
1758 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
1759 Если (AssetRegistry.HasSerializedDiscoveryCache())
1761   Вызывает UE_CLOGF(bAssetRegistryCacheWritingDisabled, LogCook, Warning, "Invalid configuration: The Cook Director has written an AssetRegistry discovery cache when explicitly told not to via -NoAssetRegistryCacheWrite")
1762   Если (!bAssetRegistryCacheWritingDisabled)
1765     Вызывает Tokens.Add(TEXT("-AssetRegistryCacheSkipInvalidate"))
1769 Если (CoreLimit > 0)
1771   Вызывает Tokens.Add(FString::Printf(TEXT("-PhysicalCoreLimit=%d"), CoreLimit))
1775 Перебор — for (FString& IterToken : Tokens)
1777   Объявляет — int32 IndexOfWhitespace = UE::String::FindFirstOfAnyChar(IterToken, { ' ', '\r', '\n' });
1778   Если (IndexOfWhitespace != INDEX_NONE)
1780     Объявляет — int32 IndexOfQuote;
1781     Если (!IterToken.FindChar('\"', IndexOfQuote))
1783       Записывает в IterToken значение FString::Printf(TEXT("\"%s\""), *IterToken)
1787 Возвращает FString::Join(Tokens, TEXT(" "))
```

<a id="sym-1119459"></a>

## UE::Cook::FDirectorConnectionInfo::TryParseCommandLine

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1790 · function

```
bool UE::Cook::FDirectorConnectionInfo::TryParseCommandLine()
```

AST · строки 1790–1812

```
1792 Если (!FParse::Value(FCommandLine::Get(), TEXT("-CookDirectorHost="), HostURI))
1794   Вызывает UE_LOGF(LogCook, Error, "CookWorker startup failed: no CookDirector specified on commandline.")
1795   Возвращает false
1797 Объявляет — uint32 MultiprocessId = UE::GetMultiprocessId();
1798 Если (MultiprocessId == 0 && !FParse::Value(FCommandLine::Get(), TEXT("-MultiprocessId="), MultiprocessId))
1800   Вызывает UE_LOGF(LogCook, Error, "CookWorker startup failed: no MultiprocessId specified on commandline.")
1801   Возвращает false
1803 Если (MultiprocessId < 1 || 257 <= MultiprocessId)
1805   Вызывает UE_LOGF(LogCook, Error, "CookWorker startup failed: commandline had invalid -MultiprocessId=%d; MultiprocessId must be in the range [1, 256].", MultiprocessId)
1808   Возвращает false
1810 Записывает в RemoteIndex значение static_cast<int32>(MultiprocessId - 1)
1811 Возвращает true
```

<a id="sym-1119460"></a>

## UE::Cook::FCookDirector::LoadBalance

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1814 · function

```
void UE::Cook::FCookDirector::LoadBalance(TConstArrayView<FWorkerId> SortedWorkers,TArrayView<FPackageData * > Requests,TMap<FPackageData *,TArray<FPackageData * >> && RequestGraph,TArray<FWorkerId> & OutAssignments)
```

AST · строки 1814–1829

```
1817 Вызывает OutAssignments.Reset(Requests.Num())
1818 Объявляет — bool bLogResults = bIsFirstAssignment;
1820 Выбор ветви — switch (LoadBalanceAlgorithm)
1822   Ветка ELoadBalanceAlgorithm::Striped
1823     Возвращает LoadBalanceStriped(SortedWorkers, Requests, MoveTemp(RequestGraph), OutAssignments, bLogResults)
1824   Ветка ELoadBalanceAlgorithm::CookBurden
1825     Возвращает LoadBalanceCookBurden(SortedWorkers, Requests, MoveTemp(RequestGraph), OutAssignments, bLogResults)
1827 Вызывает checkNoEntry()
1828 Возвращает LoadBalanceCookBurden(SortedWorkers, Requests, MoveTemp(RequestGraph), OutAssignments, bLogResults)
```

<a id="sym-1119461"></a>

## UE::Cook::FCookDirector::AbortWorker

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1831 · function

```
void UE::Cook::FCookDirector::AbortWorker(FWorkerId WorkerId,ECookDirectorThread TickThread)
```

AST · строки 1831–1868

```
1833 Вызывает check(!WorkerId.IsLocal())
1834 Объявляет — int32 Index = WorkerId.GetRemoteIndex();
1835 Объявляет — TRefCountPtr<FCookWorkerServer> RemoteWorker;
1837 Объявляет — FScopeLock RemoteWorkersScopeLock(&CommunicationLock);
1838 Вызывает RemoteWorkers.RemoveAndCopyValue(Index, RemoteWorker)
1839 Если (!RemoteWorker)
1841   Завершает вызов без значения
1844 Объявляет — TSet<FPackageData*> PackagesToReassignSet;
1845 Вызывает RemoteWorker->AbortAllAssignments(PackagesToReassignSet, TickThread, HeartbeatNumber)
1846 Если (!RemoteWorker->IsShuttingDown())
1848   Вызывает RemoteWorker->AbortWorker(PackagesToReassignSet, TickThread, HeartbeatNumber)
1850 Объявляет — TArray<FPackageData*> PackagesToReassign = PackagesToReassignSet.Array();
1852 Если (TickThread == ECookDirectorThread::SchedulerThread)
1854   Вызывает ReassignAbortedPackages(PackagesToReassign)
1857 Объявляет — FScopeLock RemoteWorkersScopeLock(&CommunicationLock);
1858 Объявляет — TRefCountPtr<FCookWorkerServer>& Existing = ShuttingDownWorkers.FindOrAdd(RemoteWorker.GetReference());
1860 Вызывает check(!Existing)
1861 Записывает в Existing значение MoveTemp(RemoteWorker)
1863 Если (TickThread != ECookDirectorThread::SchedulerThread)
1865   Вызывает DeferredPackagesToReassign.Append(PackagesToReassign)
```

<a id="sym-1119462"></a>

## UE::Cook::FCookDirector::ReassignAbortedPackages

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1870 · function

```
void UE::Cook::FCookDirector::ReassignAbortedPackages(TArray<FPackageData * > & PackagesToReassign)
```

AST · строки 1870–1883

```
1872 Перебор — for (FPackageData* PackageData : PackagesToReassign)
1875   Вызывает check(PackageData->IsInProgress())
1876   Вызывает PackageData->SetWorkerAssignment(FWorkerId::Invalid())
1877   Объявляет — EPackageState NewState = PackageData->IsInStateProperty(EPackageStateProperty::Saving) ? EPackageState::SaveActive : EPackageState::Request;
1880   Вызывает PackageData->SendToState(NewState, ESendFlags::QueueAddAndRemove, EStateChangeReason::ReassignAbortedPackages)
1882 Вызывает PackagesToReassign.Empty()
```

<a id="sym-1119463"></a>

## UE::Cook::FCookDirector::ConstructReadonlyThreadVariables

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1885 · function

```
void UE::Cook::FCookDirector::ConstructReadonlyThreadVariables()
```

AST · строки 1885–1911

```
1887 Вызывает IsCookIgnoreTimeouts()
1888 Записывает в CommandletExecutablePath значение FUnrealEdMisc::Get().GetProjectEditorBinaryPath()
1890 Записывает в InitialConfigMessage значение MakeUnique<FInitialConfigMessage>()
1891 Объявляет — FMPCollectorServerTickContext StartupContext(FMPCollectorServerTickContext::EServerEventType::WorkerStartup);
1892 Записывает в StartupContext.Platforms значение COTFS.PlatformManager->GetSessionPlatforms()
1893 Вызывает InitialConfigMessage->ReadFromLocal(COTFS, StartupContext.Platforms, *COTFS.CookByTheBookOptions, *COTFS.CookOnTheFlyOptions, BeginCookContext)
1897 Перебор — for (const TPair<FGuid, TRefCountPtr<IMPCollector>>& CollectorPair : Collectors)
1899   Объявляет — IMPCollector* Collector = CollectorPair.Value.GetReference();
1900   Вызывает Collector->ServerTick(StartupContext)
1901   Если (!StartupContext.Messages.IsEmpty())
1903     Объявляет — FGuid MessageType = Collector->GetMessageType();
1904     Перебор — for (FCbObject& Object : StartupContext.Messages)
1906       Вызывает InitialConfigMessage->AddMessage({ MessageType, MoveTemp(Object) })
1908     Вызывает StartupContext.Messages.Reset()
```

<a id="sym-1119464"></a>

## UE::Cook::FCookDirector::GetInitialConfigMessage

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1913 · function

```
const FInitialConfigMessage & UE::Cook::FCookDirector::GetInitialConfigMessage()
```

Границы Ctags · строки 1913–1916

```
1915 Возвращает *InitialConfigMessage
```

<a id="sym-1119465"></a>

## UE::Cook::FCookDirector::GetLaunchInfo

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1918 · function

```
FCookDirector::FLaunchInfo UE::Cook::FCookDirector::GetLaunchInfo(FWorkerId WorkerId,int32 ProfileId)
```

AST · строки 1918–1925

```
1920 Объявляет — FLaunchInfo Info;
1921 Записывает в Info.ShowWorkerOption значение GetShowWorkerOption()
1922 Записывает в Info.CommandletExecutable значение CommandletExecutablePath
1923 Записывает в Info.WorkerCommandLine значение GetWorkerCommandLine(WorkerId, ProfileId)
1924 Возвращает Info
```

<a id="sym-1119466"></a>

## UE::Cook::FCookDirector::LogCookStats

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1928 · function

```
void UE::Cook::FCookDirector::LogCookStats(FCookStatsManager::AddStatFuncRef AddStat)
```

AST · строки 1928–1943

```
1930 Объявляет — auto IdleTimeToString = [](float IdleTime) { return FString::Printf(TEXT("%.1fs"), IdleTime); };
1934 Объявляет — TArray<FCookStatsManager::StringKeyValue> Stats;
1935 Вызывает Stats.Emplace(TEXT("LocalWorker IdleTime"), IdleTimeToString(LocalWorkerProfileData->IdleTimeSeconds))
1936 Цикл — for (int32 ProfileId = 0; ProfileId < RemoteWorkerProfileDatas.Num(); ++ProfileId)
1938   Объявляет — FCookWorkerProfileData& ProfileData = RemoteWorkerProfileDatas[ProfileId];
1939   Вызывает Stats.Emplace(FString::Printf(TEXT("CookWorker %d IdleTime"), ProfileId), IdleTimeToString(ProfileData.IdleTimeSeconds))
1942 Вызывает AddStat(TEXT("CookDirector"), Stats)
```

<a id="sym-1119467"></a>

## UE::Cook::FCookDirector::LogCookStats::__anon35a3e8af0702

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1931 · function

```
UE::Cook::FCookDirector::LogCookStats::__anon35a3e8af0702(float IdleTime)
```

Лямбда AST · строки 1931–1933

```
1930 Захват лямбды — []
1932 Возвращает FString::Printf(TEXT("%.1fs"), IdleTime)
```

<a id="sym-1119468"></a>

## UE::Cook::FCookDirector::FRetractionHandler::FRetractionHandler

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1946 · function

```
UE::Cook::FCookDirector::FRetractionHandler::FRetractionHandler(FCookDirector & InDirector)
```

Границы Ctags · строки 1946–1949

```
1948 Пустое тело функции.
```

<a id="sym-1119469"></a>

## UE::Cook::FCookDirector::FRetractionHandler::TickWantToRetract

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 1951 · function

```
FCookDirector::FRetractionHandler::ERetractionState UE::Cook::FCookDirector::FRetractionHandler::TickWantToRetract(bool & bOutAnyIdle,int32 & OutBusiestNumAssignments)
```

Границы Ctags · строки 1951–2040

```
1954 Объявляет — FWorkerId BusiestWorker;
1955 Объявляет — TArray<FWorkerId> IdleWorkers;
1956 Объявляет — int32 BusiestNumAssignments = 0;
1958 Если (Director.bAllowLocalCooks)
1960   Объявляет — int32 NumAssignments = Director.COTFS.NumMultiprocessLocalWorkerAssignments();
1961   Если (NumAssignments > BusiestNumAssignments)
1963     Если (IsAvailableForRetraction(FWorkerId::Local()))
1965       Записывает в BusiestWorker значение FWorkerId::Local()
1966       Записывает в BusiestNumAssignments значение NumAssignments
1969   Если (NumAssignments == 0)
1971     Вызывает IdleWorkers.Add(FWorkerId::Local())
1975 Объявляет — TArray<TRefCountPtr<FCookWorkerServer>> LocalRemoteWorkers = Director.CopyRemoteWorkers();
1976 Перебор — for (const TRefCountPtr<FCookWorkerServer>& RemoteWorker : LocalRemoteWorkers)
1978   Объявляет — int32 NumAssignments = RemoteWorker->NumAssignments();
1979   Если (NumAssignments > BusiestNumAssignments)
1981     Если (IsAvailableForRetraction(RemoteWorker->GetWorkerId()))
1983       Записывает в BusiestWorker значение RemoteWorker->GetWorkerId()
1984       Записывает в BusiestNumAssignments значение NumAssignments
1987   Если (NumAssignments == 0)
1989     Вызывает IdleWorkers.Add(RemoteWorker->GetWorkerId())
1992 Записывает в bOutAnyIdle значение !IdleWorkers.IsEmpty()
1993 Записывает в OutBusiestNumAssignments значение BusiestNumAssignments
1995 Если (IdleWorkers.IsEmpty() || BusiestNumAssignments < RetractionMinimumNumAssignments)
2000   Возвращает ERetractionState::WantToRetract
2002 Вызывает check(!BusiestWorker.IsInvalid())
2006 Объявляет — int32 NumAssignmentsToRetract = (BusiestNumAssignments * IdleWorkers.Num()) / (IdleWorkers.Num() + 1);
2007 Объявляет — TStringBuilder<256> IdleWorkerListText;
2008 Перебор — for (FWorkerId& WorkerId : IdleWorkers)
2010   Операция — IdleWorkerListText << Director.GetDisplayName(WorkerId) << TEXT(", ")
2012 Вызывает IdleWorkerListText.RemoveSuffix(2)
2013 Вызывает UE_LOGF(LogCook, Display, "Idle CookWorkers: { %ls }. Retracting %d packages from %ls to distribute to the idle CookWorkers.", *IdleWorkerListText, NumAssignmentsToRetract, *Director.GetDisplayName(BusiestWorker))
2016 Вызывает Director.DisplayRemainingPackages()
2018 Если (BusiestWorker.IsLocal())
2020   Записывает в ExpectedWorker значение FWorkerId::Local()
2021   Записывает в WorkerWithResults значение ExpectedWorker
2022   Объявляет — TArray<FName> LocalPackagesToRetract;
2023   Вызывает Director.COTFS.GetPackagesToRetract(NumAssignmentsToRetract, LocalPackagesToRetract)
2024   Вызывает PackagesToRetract.FindOrAdd(ExpectedWorker).Append(MoveTemp(LocalPackagesToRetract))
2026 Иначе
2028   Объявляет — TRefCountPtr<FCookWorkerServer>* RemoteWorker = LocalRemoteWorkers.FindByPredicate( [&BusiestWorker](const TRefCountPtr<FCookWorkerServer>& X) { return X->GetWorkerId() == BusiestWorker; });
2030   Вызывает check(RemoteWorker)
2031   Объявляет — FRetractionRequestMessage Message;
2032   Записывает в Message.RequestedCount значение NumAssignmentsToRetract
2033   Вызывает (*RemoteWorker)->SendMessage(Message, ECookDirectorThread::SchedulerThread)
2034   Записывает в ExpectedWorker значение BusiestWorker
2035   Записывает в MessageSentTimeSeconds значение FPlatformTime::Seconds()
2036   Записывает в LastWarnTimeSeconds значение MessageSentTimeSeconds
2039 Возвращает ERetractionState::WaitingForResponse
```

<a id="sym-1119470"></a>

## UE::Cook::FCookDirector::FRetractionHandler::TickWantToRetract::__anon35a3e8af0802

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 2029 · function

```
UE::Cook::FCookDirector::FRetractionHandler::TickWantToRetract::__anon35a3e8af0802(const TRefCountPtr<FCookWorkerServer>& X)
```

Лямбда AST · строки 2029–2029

```
2029 Захват лямбды — [&BusiestWorker]
2029 Возвращает X->GetWorkerId() == BusiestWorker
```

<a id="sym-1119471"></a>

## UE::Cook::FCookDirector::FRetractionHandler::InitializeForResultsMessage

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 2042 · function

```
void UE::Cook::FCookDirector::FRetractionHandler::InitializeForResultsMessage(const FWorkerId & FromWorker)
```

Выполняет присваивание ExpectedWorker из FromWorker. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 2042–2045

```
2044 Записывает в ExpectedWorker значение FromWorker
```

<a id="sym-1119472"></a>

## UE::Cook::FCookDirector::FRetractionHandler::TickFromSchedulerThread

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 2047 · function

```
void UE::Cook::FCookDirector::FRetractionHandler::TickFromSchedulerThread(bool bAllWorkersConnected,bool bAnyIdle,int32 BusiestNumAssignments)
```

Границы Ctags · строки 2047–2108

```
2050 Объявляет — bool bHadStateChange;
2056 Объявляет — int32 NumReturnsToEarlierState = 0;
2057 Объявляет — constexpr int32 MaxNumReturnsToEarlierState = 2;
2058 Цикл — for (;;)
2060   Записывает в bHadStateChange значение false
2061   Объявляет — ERetractionState OldState = RetractionState;
2062   Выбор ветви — switch (RetractionState)
2064     Ветка ERetractionState::Idle
2066       Если (!bAnyIdle || !bAllWorkersConnected || BusiestNumAssignments <= RetractionMinimumNumAssignments)
2068         Выходит из ближайшего цикла или switch — break;
2070       Вызывает SetRetractionState(ERetractionState::WantToRetract, bHadStateChange)
2071       Выходит из ближайшего цикла или switch — break;
2073     Ветка ERetractionState::WantToRetract
2075       Если (!bAnyIdle || !bAllWorkersConnected || BusiestNumAssignments <= RetractionMinimumNumAssignments)
2077         Вызывает SetRetractionState(ERetractionState::Idle, bHadStateChange)
2078         Выходит из ближайшего цикла или switch — break;
2080       Объявляет — ERetractionState NewState = TickWantToRetract(bAnyIdle, BusiestNumAssignments);
2081       Вызывает SetRetractionState(NewState, bHadStateChange)
2082       Выходит из ближайшего цикла или switch — break;
2084     Ветка ERetractionState::WaitingForResponse
2086       Объявляет — ERetractionState NewState = TickWaitingForResponse();
2087       Вызывает SetRetractionState(NewState, bHadStateChange)
2088       Выходит из ближайшего цикла или switch — break;
2090     Ветка default
2091       Вызывает checkNoEntry()
2092       Выходит из ближайшего цикла или switch — break;
2095   Если (!bHadStateChange || RetractionState == ERetractionState::Idle)
2097     Выходит из ближайшего цикла или switch — break;
2099   Если (RetractionState < OldState)
2101     Операция — ++NumReturnsToEarlierState
2102     Если (NumReturnsToEarlierState > MaxNumReturnsToEarlierState)
2104       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1119473"></a>

## UE::Cook::FCookDirector::FRetractionHandler::SetRetractionState

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 2110 · function

```
void UE::Cook::FCookDirector::FRetractionHandler::SetRetractionState(ERetractionState NewState,bool & bOutHadStateChange)
```

Границы Ctags · строки 2110–2124

```
2112 Если (RetractionState == NewState)
2114   Записывает в bOutHadStateChange значение false
2115   Завершает вызов без значения
2118 Записывает в bOutHadStateChange значение true
2119 Записывает в RetractionState значение NewState
2120 Если (NewState == ERetractionState::Idle)
2122   Вызывает WorkersUnavailableForRetract.Empty()
```

<a id="sym-1119474"></a>

## UE::Cook::FCookDirector::FRetractionHandler::IsAvailableForRetraction

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 2126 · function

```
bool UE::Cook::FCookDirector::FRetractionHandler::IsAvailableForRetraction(const FWorkerId & WorkerId)
```

Границы Ctags · строки 2126–2160

```
2129 Объявляет — int32* AssignedPackagesFence = WorkersUnavailableForRetract.Find(WorkerId);
2130 Если (!AssignedPackagesFence)
2132   Возвращает true
2135 Объявляет — int32 CurrentFenceMarker;
2136 Если (WorkerId.IsLocal())
2138   Записывает в CurrentFenceMarker значение Director.COTFS.PackageDatas->GetMonitor().GetMPCookAssignedFenceMarker()
2140 Иначе
2142   Объявляет — const TRefCountPtr<FCookWorkerServer>* RemoteWorker = Director.FindRemoteWorkerInLock(WorkerId);
2143   Если (!RemoteWorker)
2145     Вызывает WorkersUnavailableForRetract.Remove(WorkerId)
2146     Возвращает true
2148   Записывает в CurrentFenceMarker значение (*RemoteWorker)->GetPackagesAssignedFenceMarker()
2151 Если (*AssignedPackagesFence == CurrentFenceMarker)
2155   Возвращает false
2158 Вызывает WorkersUnavailableForRetract.Remove(WorkerId)
2159 Возвращает true
```

<a id="sym-1119475"></a>

## UE::Cook::FCookDirector::FRetractionHandler::TickWaitingForResponse

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 2162 · function

```
FCookDirector::FRetractionHandler::ERetractionState UE::Cook::FCookDirector::FRetractionHandler::TickWaitingForResponse()
```

Границы Ctags · строки 2162–2262

```
2165 Если (ExpectedWorker.IsInvalid())
2168   Вызывает checkf(PackagesToRetract.IsEmpty(), TEXT("We should not have any packages when we cancelled."))
2169   Возвращает ERetractionState::Idle
2171 Если (WorkerWithResults.IsInvalid())
2173   Объявляет — double CurrentTime = FPlatformTime::Seconds();
2174   Объявляет — constexpr float WarnDuration = 60.f;
2176   Если (static_cast<float>(CurrentTime - LastWarnTimeSeconds) < WarnDuration)
2178     Возвращает ERetractionState::WaitingForResponse
2180   Вызывает check(ExpectedWorker.IsRemote())
2182   Объявляет — const TRefCountPtr<FCookWorkerServer>* RemoteWorkerPtr = Director.FindRemoteWorkerInLock(ExpectedWorker);
2183   Если (!RemoteWorkerPtr)
2187     Вызывает check(PackagesToRetract.IsEmpty())
2188     Записывает в ExpectedWorker значение FWorkerId::Invalid()
2189     Возвращает ERetractionState::Idle
2192   Вызывает UE_CLOGF(!IsCookIgnoreTimeouts(), LogCook, Display, "%ls has not responded to a RetractionRequest message for %.1f seconds. Continuing to wait...", *Director.GetDisplayName(ExpectedWorker), static_cast<float>(CurrentTime - MessageSentTimeSeconds))
2195   Записывает в LastWarnTimeSeconds значение CurrentTime
2196   Возвращает ERetractionState::WaitingForResponse
2200 Объявляет — TArray<FPackageData*> PackageDatasToReassign;
2201 Перебор — for (const TPair<FWorkerId, TArray<FName>>& Pair : PackagesToRetract)
2203   Объявляет — TRefCountPtr<FCookWorkerServer> RemoteWorker;
2204   Если (Pair.Key.IsRemote())
2206     Объявляет — const TRefCountPtr<FCookWorkerServer>* FoundRemoteWorker = Director.FindRemoteWorkerInLock(Pair.Key);
2207     Если (FoundRemoteWorker)
2209       Записывает в RemoteWorker значение *FoundRemoteWorker
2212   Объявляет — TArray<FPackageData*> WorkerPackageDatas;
2213   Вызывает WorkerPackageDatas.Reserve(Pair.Value.Num())
2214   Перебор — for (FName PackageName : Pair.Value)
2216     Объявляет — FPackageData* PackageData = Director.COTFS.PackageDatas->FindPackageDataByPackageName(PackageName);
2217     Если (PackageData)
2219       Вызывает WorkerPackageDatas.Add(PackageData)
2222   Если (RemoteWorker)
2226     Вызывает RemoteWorker->AbortAssignments(WorkerPackageDatas, ECookDirectorThread::SchedulerThread, Director.HeartbeatNumber, ENotifyRemote::LocalOnly)
2229   Вызывает PackageDatasToReassign.Append(MoveTemp(WorkerPackageDatas))
2233 Объявляет — ERetractionResult Result = ReassignPackages(WorkerWithResults, PackageDatasToReassign);
2234 Если (Result == ERetractionResult::NoneAvailable)
2236   Объявляет — TOptional<int32> AssignedPackagesFence;
2237   Если (WorkerWithResults.IsLocal())
2239     Вызывает AssignedPackagesFence.Emplace(Director.COTFS.PackageDatas->GetMonitor().GetMPCookAssignedFenceMarker())
2241   Иначе
2243     Объявляет — const TRefCountPtr<FCookWorkerServer>* RemoteWorker = Director.FindRemoteWorkerInLock(WorkerWithResults);
2244     Если (RemoteWorker)
2246       Вызывает AssignedPackagesFence.Emplace((*RemoteWorker)->GetPackagesAssignedFenceMarker())
2249   Если (AssignedPackagesFence.IsSet())
2251     Вызывает WorkersUnavailableForRetract.Add(WorkerWithResults, *AssignedPackagesFence)
2256 Записывает в ExpectedWorker значение FWorkerId::Invalid()
2257 Записывает в WorkerWithResults значение FWorkerId::Invalid()
2258 Вызывает PackagesToRetract.Empty()
2261 Возвращает ERetractionState::WantToRetract
```

<a id="sym-1119476"></a>

## UE::Cook::FCookDirector::FRetractionHandler::HandleRetractionMessage

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 2264 · function

```
void UE::Cook::FCookDirector::FRetractionHandler::HandleRetractionMessage(FMPCollectorServerMessageContext & Context,bool bReadSuccessful,FRetractionResultsMessage && Message)
```

Границы Ctags · строки 2264–2289

```
2268 Если (!bReadSuccessful)
2270   Вызывает UE_LOGF(LogCook, Error, "Corrupt RetractionResultsMessage received from CookWorker %d. It will be ignored and packages may fail to cook.", Context.GetProfileId())
2273   Завершает вызов без значения
2276 Если (RetractionState != ERetractionState::WaitingForResponse)
2278   Вызывает UE_LOGF(LogCook, Warning, "Retractionmessage received from CookWorker %d when we were not expecting one.", Context.GetProfileId())
2280   Вызывает InitializeForResultsMessage(Context.GetWorkerId())
2281   Объявляет — bool bUnusedHadStateChange;
2282   Вызывает SetRetractionState(ERetractionState::WaitingForResponse, bUnusedHadStateChange)
2285 Вызывает UE_CLOGF(WorkerWithResults.IsValid(), LogCook, Error, "Unexpectedly received RetractionResults message from multiple CookWorkers. Merging the results.")
2287 Записывает в WorkerWithResults значение Context.GetWorkerId()
2288 Вызывает PackagesToRetract.FindOrAdd(WorkerWithResults).Append(Message.ReturnedPackages)
```

<a id="sym-1119477"></a>

## UE::Cook::FCookDirector::FRetractionHandler::ReassignPackages

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 2292 · function

```
FCookDirector::FRetractionHandler::ERetractionResult UE::Cook::FCookDirector::FRetractionHandler::ReassignPackages(const FWorkerId & FromWorker,TConstArrayView<FPackageData * > Packages)
```

Границы Ctags · строки 2292–2475

```
2295 Объявляет — TArray<TRefCountPtr<FCookWorkerServer>> LocalRemoteWorkers = Director.CopyRemoteWorkers();
2296 Объявляет — ECookPhase CookPhase = Director.COTFS.GetCookPhase();
2297 Объявляет — TConstArrayView<const ITargetPlatform*> SessionPlatforms = Director.COTFS.PlatformManager->GetSessionPlatforms();
2299 Объявляет — TArray<FWorkerId> WorkersRequiredByConstraint;
2300 Объявляет — TArray<FPackageData*> AssignmentPackages;
2301 Перебор — for (FPackageData* PackageData : Packages)
2303   Объявляет — EPackageState State = PackageData->GetState();
2304   Если (State == EPackageState::Idle)
2306     Переходит к следующей итерации — continue;
2311   Объявляет — int32 NumNeedCommitPlatforms = 0;
2312   Перебор — for (const ITargetPlatform* SessionPlatform : SessionPlatforms)
2314     Объявляет — FPackagePlatformData* PlatformData = PackageData->FindPlatformData(SessionPlatform);
2315     Если (PlatformData && PlatformData->NeedsCommit(SessionPlatform, CookPhase))
2317       Операция — ++NumNeedCommitPlatforms
2320   Если (NumNeedCommitPlatforms == 0)
2322     Объявляет — TStringBuilder<256> PlatformDataText;
2323     Перебор — for (const TPair<const ITargetPlatform*, FPackagePlatformData>& PlatformPair : PackageData->GetPlatformDatas())
2325       Вызывает PlatformDataText.Appendf(TEXT("{ %s: Reachable=%s, Committed=%s }, "), PlatformPair.Key == CookerLoadingPlatformKey ? TEXT("CookerLoadingPlatform") : *PlatformPair.Key->PlatformName(), PlatformPair.Value.IsReachable(CookPhase == ECookPhase::Cook ? EReachability::Runtime : EReachability::Build) ? TEXT("true") : TEXT("false"), PlatformPair.Value.IsCommitted() ? TEXT("true") : TEXT("false"))
2331     Вызывает UE_LOGF(LogCook, Warning, "InternalCookerError: Package %ls was retracted from %ls, but already has no platforms needing commit. Demoting the package to idle instead of reassinging. State = %ls. CookPhase = %ls. WorkerAssignment = %ls. [ %ls ]", *PackageData->GetPackageName().ToString(), *Director.GetDisplayName(FromWorker), LexToString(PackageData->GetState()), LexToString(CookPhase), *Director.GetDisplayName(PackageData->GetWorkerAssignment()), *PlatformDataText)
2335     Вызывает PackageData->SetWorkerAssignment(FWorkerId::Invalid())
2336     Вызывает Director.COTFS.DemoteToIdle(*PackageData, ESendFlags::QueueAddAndRemove, ESuppressCookReason::AlreadyCooked)
2337     Переходит к следующей итерации — continue;
2340   Объявляет — FWorkerId WorkerConstraint = PackageData->GetWorkerAssignmentConstraint();
2341   Если (WorkerConstraint.IsValid())
2343     Если (!WorkerConstraint.IsLocal() && !LocalRemoteWorkers.FindByPredicate( [&WorkerConstraint](const TRefCountPtr<FCookWorkerServer>& X) { return X->GetWorkerId() == WorkerConstraint; }))
2349       Переходит к следующей итерации — continue;
2351     Вызывает WorkersRequiredByConstraint.AddUnique(WorkerConstraint)
2354   Вызывает AssignmentPackages.Add(PackageData)
2358   Вызывает PackageData->SetWorkerAssignment(FWorkerId::Invalid())
2360 Если (AssignmentPackages.IsEmpty())
2362   Вызывает UE_LOGF(LogCook, Display, "Retraction results message received from %ls; no packages were available for retraction.", *Director.GetDisplayName(FromWorker))
2365   Вызывает Director.DisplayRemainingPackages()
2366   Возвращает ERetractionResult::NoneAvailable
2369 Объявляет — TArray<FWorkerId> WorkersToSplitOver = CalculateWorkersToSplitOver(AssignmentPackages.Num(), FromWorker, LocalRemoteWorkers);
2371 Если (WorkersToSplitOver.IsEmpty())
2374   Объявляет — TPackageDataMap<ESuppressCookReason>& RestartedRequests = Director.COTFS.PackageDatas->GetRequestQueue().GetRestartedRequests();
2375   Перебор — for (FPackageData* PackageData : AssignmentPackages)
2379     Вызывает PackageData->UnStall(ESendFlags::QueueAddAndRemove)
2382     Если (PackageData->GetState() != EPackageState::SaveActive)
2384       Вызывает PackageData->SendToState(EPackageState::Request, ESendFlags::QueueRemove, EStateChangeReason::Retraction)
2385       Вызывает RestartedRequests.Add(PackageData, ESuppressCookReason::RetractedByCookDirector)
2389   Вызывает UE_LOGF(LogCook, Display, "%d packages retracted from %ls. No workers are currently idle so the packages were assigned evenly to all CookWorkers.", AssignmentPackages.Num(), *Director.GetDisplayName(FromWorker))
2392   Вызывает Director.DisplayRemainingPackages()
2393   Возвращает ERetractionResult::Retracted
2395 Перебор — for (const FWorkerId& WorkerId : WorkersRequiredByConstraint)
2397   Вызывает WorkersToSplitOver.AddUnique(WorkerId)
2400 Объявляет — TStringBuilder<256> WorkerListText;
2401 Перебор — for (const FWorkerId& WorkerId : WorkersToSplitOver)
2403   Операция — WorkerListText << Director.GetDisplayName(WorkerId) << TEXT(", ")
2405 Вызывает WorkerListText.RemoveSuffix(2)
2406 Вызывает UE_LOGF(LogCook, Display, "%d packages retracted from %ls and distributed to idle workers { %ls }.", AssignmentPackages.Num(), *Director.GetDisplayName(FromWorker), *WorkerListText)
2409 Объявляет — TMap<FPackageData*, TArray<FPackageData*>> RequestGraph;
2410 Объявляет — TArray<FWorkerId> Assignments;
2411 Вызывает Director.AssignRequests(MoveTemp(WorkersToSplitOver), LocalRemoteWorkers, AssignmentPackages, Assignments, MoveTemp(RequestGraph), false /* bInitialAssignment */)
2413 Объявляет — FRequestQueue& RequestQueue = Director.COTFS.PackageDatas->GetRequestQueue();
2414 Объявляет — bool bAssignedToLocal = false;
2415 Цикл — for (int32 Index = 0; Index < AssignmentPackages.Num(); ++Index)
2417   Объявляет — FPackageData* PackageData = AssignmentPackages[Index];
2418   Объявляет — FWorkerId Assignment = Assignments[Index];
2419   Если (Assignment.IsInvalid())
2421     Вызывает Director.COTFS.DemoteToIdle(*PackageData, ESendFlags::QueueAdd, ESuppressCookReason::MultiprocessAssignmentError)
2424   Иначе
2424     Если (Assignment.IsLocal())
2428       Вызывает PackageData->UnStall(ESendFlags::QueueAddAndRemove)
2431       Если (PackageData->GetState() != EPackageState::SaveActive)
2433         Вызывает PackageData->SendToState(EPackageState::Request, ESendFlags::QueueRemove, EStateChangeReason::Retraction)
2434         Вызывает RequestQueue.AddReadyRequest(PackageData)
2436       Записывает в bAssignedToLocal значение true
2438     Иначе
2440       Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper = PackageData->GetGenerationHelper();
2441       Если (!GenerationHelper)
2443         Записывает в GenerationHelper значение PackageData->GetParentGenerationHelper()
2445       Объявляет — bool bShouldStall = false;
2446       Если (GenerationHelper)
2448         Записывает в bShouldStall значение GenerationHelper->ShouldRetractionStallRatherThanDemote(*PackageData)
2450       Если (bShouldStall)
2452         Вызывает PackageData->Stall(EPackageState::SaveStalledAssignedToWorker, ESendFlags::QueueAddAndRemove)
2454         Вызывает check(PackageData->GetState() == EPackageState::SaveStalledAssignedToWorker)
2455         Вызывает UE_LOGF(LogCook, Display, "Retracting generated package %ls; it will remain in memory on the director's worker until the generator finishes saving.", *WriteToString<256>(PackageData->GetPackageName()))
2458       Иначе
2460         Вызывает PackageData->SendToState(EPackageState::AssignedToWorker, ESendFlags::QueueAddAndRemove, EStateChangeReason::Retraction)
2462       Вызывает PackageData->SetWorkerAssignment(Assignment)
2463       Записывает в Director.bHasSentActions значение true
2466 Вызывает Director.DisplayRemainingPackages()
2467 Если (bAssignedToLocal)
2471   Вызывает Director.COTFS.PackageTracker->ClearExpectedNeverLoadPackages()
2474 Возвращает ERetractionResult::Retracted
```

<a id="sym-1119478"></a>

## UE::Cook::FCookDirector::FRetractionHandler::ReassignPackages::__anon35a3e8af0902

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 2345 · function

```
UE::Cook::FCookDirector::FRetractionHandler::ReassignPackages::__anon35a3e8af0902(const TRefCountPtr<FCookWorkerServer>& X)
```

Лямбда AST · строки 2345–2347

```
2344 Захват лямбды — [&WorkerConstraint]
2346 Возвращает X->GetWorkerId() == WorkerConstraint
```

<a id="sym-1119479"></a>

## UE::Cook::FCookDirector::FRetractionHandler::CalculateWorkersToSplitOver

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 2477 · function

```
TArray<FWorkerId> UE::Cook::FCookDirector::FRetractionHandler::CalculateWorkersToSplitOver(int32 NumPackages,const FWorkerId & FromWorker,TConstArrayView<TRefCountPtr<FCookWorkerServer>> LocalRemoteWorkers)
```

Границы Ctags · строки 2477–2525

```
2480 Объявляет — TArray<TPair<FWorkerId, int32>> WorkerNumPackages;
2481 Если (FromWorker != FWorkerId::Local() && Director.bAllowLocalCooks)
2483   Вызывает WorkerNumPackages.Emplace(FWorkerId::Local(), Director.COTFS.NumMultiprocessLocalWorkerAssignments())
2485 Перебор — for (const TRefCountPtr<FCookWorkerServer>& RemoteWorker : LocalRemoteWorkers)
2487   Если (FromWorker != RemoteWorker->GetWorkerId())
2489     Вызывает WorkerNumPackages.Emplace(RemoteWorker->GetWorkerId(), RemoteWorker->NumAssignments())
2492 Если (WorkerNumPackages.Num() == 0)
2494   Возвращает TArray<FWorkerId>()
2496 Вызывает WorkerNumPackages.Sort([](const TPair<FWorkerId, int32>& A, const TPair<FWorkerId, int32>& B) { return A.Value < B.Value; })
2505 Объявляет — int32 BestNumToSplitOver = 0;
2506 Объявляет — int32 BestPostSplitValue = 0;
2507 Цикл — for (int32 NumToSplitOver = 1; NumToSplitOver <= WorkerNumPackages.Num(); ++NumToSplitOver)
2509   Объявляет — int32 PostSplitValue = WorkerNumPackages[NumToSplitOver - 1].Value + NumPackages / NumToSplitOver;
2510   Если (BestNumToSplitOver == 0 || PostSplitValue < BestPostSplitValue)
2512     Записывает в BestNumToSplitOver значение NumToSplitOver
2513     Записывает в BestPostSplitValue значение PostSplitValue
2516 Вызывает check(BestNumToSplitOver > 0)
2517 Объявляет — TArray<FWorkerId> Results;
2518 Вызывает Results.Reserve(BestNumToSplitOver)
2519 Перебор — for (const TPair<FWorkerId, int32>& Pair : TArrayView<TPair<FWorkerId, int32>>(WorkerNumPackages).Left(BestNumToSplitOver))
2522   Вызывает Results.Add(Pair.Key)
2524 Возвращает Results
```

<a id="sym-1119480"></a>

## UE::Cook::FCookDirector::FRetractionHandler::CalculateWorkersToSplitOver::__anon35a3e8af0a02

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 2497 · function

```
UE::Cook::FCookDirector::FRetractionHandler::CalculateWorkersToSplitOver::__anon35a3e8af0a02(const TPair<FWorkerId, int32>& A, const TPair<FWorkerId, int32>& B)
```

Лямбда AST · строки 2497–2499

```
2496 Захват лямбды — []
2498 Возвращает A.Value < B.Value
```

<a id="sym-1119481"></a>

## UE::Cook::FRetractionRequestMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 2527 · function

```
void UE::Cook::FRetractionRequestMessage::Write(FCbWriter & Writer) const
```

AST · строки 2527–2530

```
2529 Операция — Writer << "RequestedCount" << RequestedCount
```

<a id="sym-1119482"></a>

## UE::Cook::FRetractionRequestMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 2531 · function

```
bool UE::Cook::FRetractionRequestMessage::TryRead(FCbObjectView Object)
```

Возвращает результат LoadFromCompactBinary с аргументами Object["RequestedCount"], RequestedCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2531–2534

```
2533 Возвращает LoadFromCompactBinary(Object["RequestedCount"], RequestedCount)
```

<a id="sym-1119483"></a>

## UE::Cook::FRetractionResultsMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 2538 · function

```
void UE::Cook::FRetractionResultsMessage::Write(FCbWriter & Writer) const
```

AST · строки 2538–2541

```
2540 Операция — Writer << "ReturnedPackages" << ReturnedPackages
```

<a id="sym-1119484"></a>

## UE::Cook::FRetractionResultsMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 2542 · function

```
bool UE::Cook::FRetractionResultsMessage::TryRead(FCbObjectView Object)
```

Возвращает результат LoadFromCompactBinary с аргументами Object["ReturnedPackages"], ReturnedPackages. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2542–2545

```
2544 Возвращает LoadFromCompactBinary(Object["ReturnedPackages"], ReturnedPackages)
```

<a id="sym-1119485"></a>

## UE::Cook::FDirectorEventMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 2549 · function

```
void UE::Cook::FDirectorEventMessage::Write(FCbWriter & Writer) const
```

AST · строки 2549–2553

```
2551 Операция — static_assert(sizeof(EDirectorEvent) <= sizeof(uint8), "We are storing it in a uint8");
2552 Операция — Writer << "T" << (uint8)Event
```

<a id="sym-1119486"></a>

## UE::Cook::FDirectorEventMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookDirector.cpp, строка 2554 · function

```
bool UE::Cook::FDirectorEventMessage::TryRead(FCbObjectView Object)
```

AST · строки 2554–2567

```
2556 Объявляет — bool bOk = true;
2557 Объявляет — uint8 EventInt = Object["T"].AsUInt8(static_cast<uint8>(EDirectorEvent::Count));
2558 Если (EventInt < static_cast<uint8>(EDirectorEvent::Count))
2560   Записывает в Event значение static_cast<EDirectorEvent>(EventInt)
2562 Иначе
2564   Записывает в bOk значение false
2566 Возвращает bOk
```

<a id="sym-1119487"></a>

## LLM_DECLARE_TAG

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 43 · prototype

```
LLM_DECLARE_TAG(Cooker_MPCook)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-1119488"></a>

## UE::Cook::FCookDirector::FCookDirector

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 77 · prototype

```
UE::Cook::FCookDirector::FCookDirector(UCookOnTheFlyServer & InCOTFS,int32 CookProcessCount,bool bInCookProcessCountSetByCommandLine)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119399)

<a id="sym-1119489"></a>

## UE::Cook::FCookDirector::~FCookDirector

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 78 · prototype

```
UE::Cook::FCookDirector::~FCookDirector()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119404)

<a id="sym-1119490"></a>

## UE::Cook::FCookDirector::IsMultiprocessAvailable

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 80 · prototype

```
bool UE::Cook::FCookDirector::IsMultiprocessAvailable() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119402)

<a id="sym-1119491"></a>

## UE::Cook::FCookDirector::StartCook

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 81 · prototype

```
void UE::Cook::FCookDirector::StartCook(const FBeginCookContext & Context)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119410)

<a id="sym-1119492"></a>

## UE::Cook::FCookDirector::AssignRequests

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 87 · prototype

```
void UE::Cook::FCookDirector::AssignRequests(TArrayView<FPackageData * > Requests,TArray<FWorkerId> & OutAssignments,TMap<FPackageData *,TArray<FPackageData * >> && RequestGraph)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119411)

Комментарий исходника

```
Assign the given requests out to CookWorkers (or keep on local COTFS), return the list of assignments.
Input requests have been sorted by leaf to root load order.
```

<a id="sym-1119493"></a>

## UE::Cook::FCookDirector::RemoveFromWorker

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 90 · prototype

```
void UE::Cook::FCookDirector::RemoveFromWorker(FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119420)

Комментарий исходника

```
Notify the CookWorker that owns the cook of the package that the Director wants to take it back.
```

<a id="sym-1119494"></a>

## UE::Cook::FCookDirector::BroadcastMessage

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 97 · prototype

```
void UE::Cook::FCookDirector::BroadcastMessage(const IMPCollectorMessage & Message,ECookBroadcastTiming Timing=ECookBroadcastTiming::Immediate)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119421)

Комментарий исходника

```
Send a message to all CookWorkers to match a state change on the Director.
The message will be sent at the time indicated by the Timing argument; either Immediate, before any other messages
from the director that are triggered after the call, or at the specified later time.
```

<a id="sym-1119495"></a>

## UE::Cook::FCookDirector::BroadcastMessage

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 99 · prototype

```
void UE::Cook::FCookDirector::BroadcastMessage(UE::CompactBinaryTCP::FMarshalledMessage && Message,ECookBroadcastTiming Timing=ECookBroadcastTiming::Immediate)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119422)

<a id="sym-1119496"></a>

## UE::Cook::FCookDirector::InsertBroadcastFence

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 107 · prototype

```
int32 UE::Cook::FCookDirector::InsertBroadcastFence()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119423)

Комментарий исходника

```
Increment the current heartbeat number, send a heartbeat message to all CookWorkers, and return the number in
the broadcast. This number can then be queried for whether the CookWorkers have acknowledged it in a round trip
message.
```

<a id="sym-1119497"></a>

## UE::Cook::FCookDirector::IsBroadcastFencePassed

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 109 · prototype

```
bool UE::Cook::FCookDirector::IsBroadcastFencePassed(int32 Fence,TArray<FWorkerId> * OutPendingWorkers)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119424)

Комментарий исходника

```
Report whether all CookWorkers have acknowledged a previously inserted fence..
```

<a id="sym-1119498"></a>

## UE::Cook::FCookDirector::TickFromSchedulerThread

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 112 · prototype

```
void UE::Cook::FCookDirector::TickFromSchedulerThread()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119425)

Комментарий исходника

```
Periodic tick function. Sends/Receives messages to CookWorkers.
```

<a id="sym-1119499"></a>

## UE::Cook::FCookDirector::UpdateDisplayDiagnostics

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 114 · prototype

```
void UE::Cook::FCookDirector::UpdateDisplayDiagnostics() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119426)

Комментарий исходника

```
Periodic display function, called from CookOnTheFlyServer.UpdateDisplay.
```

<a id="sym-1119500"></a>

## UE::Cook::FCookDirector::PumpCookComplete

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 119 · prototype

```
void UE::Cook::FCookDirector::PumpCookComplete(bool & bOutCompleted)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119432)

Комментарий исходника

```
Called when the COTFS Server has detected all packages are complete. Tells the CookWorkers to flush messages
and exit.
```

<a id="sym-1119501"></a>

## UE::Cook::FCookDirector::ShutdownCookSession

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 124 · prototype

```
void UE::Cook::FCookDirector::ShutdownCookSession()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119433)

Комментарий исходника

```
Called when a session ends. The Director blocks on shutdown of all CookWorkers and returns state to before
session started.
```

<a id="sym-1119502"></a>

## UE::Cook::FCookDirector::GetShowWorkerOption

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 133 · function

```
EShowWorker UE::Cook::FCookDirector::GetShowWorkerOption() const
```

AST · строки 133–133

```
133 Возвращает ShowWorkerOption
```

<a id="sym-1119503"></a>

## UE::Cook::FCookDirector::Register

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 136 · prototype

```
void UE::Cook::FCookDirector::Register(IMPCollector * Collector)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119434)

Комментарий исходника

```
Register a Collector to receive messages of its MessageType from CookWorkers.
```

<a id="sym-1119504"></a>

## UE::Cook::FCookDirector::Unregister

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 138 · prototype

```
void UE::Cook::FCookDirector::Unregister(IMPCollector * Collector)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119435)

Комментарий исходника

```
Unegister a Collector that was registered.
```

<a id="sym-1119505"></a>

## UE::Cook::FCookDirector::GetLaunchInfo

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 147 · prototype

```
FLaunchInfo UE::Cook::FCookDirector::GetLaunchInfo(FWorkerId WorkerId,int32 ProfileId)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119465)

<a id="sym-1119506"></a>

## UE::Cook::FCookDirector::GetDisplayName

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 149 · prototype

```
FString UE::Cook::FCookDirector::GetDisplayName(const FWorkerId & WorkerId,int32 PreferredWidth=-1) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119428)

<a id="sym-1119507"></a>

## UE::Cook::FCookDirector::GetInitialConfigMessage

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 152 · prototype

```
const FInitialConfigMessage & UE::Cook::FCookDirector::GetInitialConfigMessage()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119464)

Комментарий исходника

```
The message CookWorkerServer sends to the remote process once it is ready to connect.
```

<a id="sym-1119508"></a>

## UE::Cook::FCookDirector::ReportFileTransferFromLocalWorker

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 159 · prototype

```
void UE::Cook::FCookDirector::ReportFileTransferFromLocalWorker(FStringView TempFileName,FStringView TargetFileName)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119441)

Комментарий исходника

```
This function is called from the Director's local Worker. It is for FileTransfers that have to be synchronized
to avoid file write collisions, across all CookWorkers including the Director's local Worker.
Messages from Remote workers instead go through HandleFileTransferMessage.
```

<a id="sym-1119509"></a>

## UE::Cook::FCookDirector::HasSentActions

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 167 · prototype

```
bool UE::Cook::FCookDirector::HasSentActions() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119443)

Комментарий исходника

```
Report whether functions have been called on the director to send actions to a remote worker,
e.g. AssignPackages. This flag is not true for messages about communication (e.g. InitialConfig), it is only
true for messages that request or unblock work on the CookWorker and might cause a response from the worker.
Used to decide whether we need to WaitOnFence during cook phase transitions.
```

<a id="sym-1119510"></a>

## UE::Cook::FCookDirector::ClearHasSentActions

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 168 · prototype

```
void UE::Cook::FCookDirector::ClearHasSentActions()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119444)

<a id="sym-1119511"></a>

## UE::Cook::FCookDirector::FPendingConnection::FPendingConnection

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 179 · function

```
UE::Cook::FCookDirector::FPendingConnection::FPendingConnection(FSocket * InSocket=nullptr)
```

AST · строки 179–182

```
180 Инициализирует — :Socket(InSocket)
181 Пустое тело функции.
```

<a id="sym-1119512"></a>

## UE::Cook::FCookDirector::FPendingConnection::FPendingConnection

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 183 · prototype

```
UE::Cook::FCookDirector::FPendingConnection::FPendingConnection(FPendingConnection && Other)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119445)

<a id="sym-1119513"></a>

## UE::Cook::FCookDirector::FPendingConnection::FPendingConnection

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 184 · prototype

```
UE::Cook::FCookDirector::FPendingConnection::FPendingConnection(const FPendingConnection & Other)
```

Явное объявление · строки 184–184

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1119514"></a>

## UE::Cook::FCookDirector::FPendingConnection::~FPendingConnection

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 185 · prototype

```
UE::Cook::FCookDirector::FPendingConnection::~FPendingConnection()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119446)

<a id="sym-1119515"></a>

## UE::Cook::FCookDirector::FPendingConnection::DetachSocket

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 187 · prototype

```
FSocket * UE::Cook::FCookDirector::FPendingConnection::DetachSocket()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119447)

<a id="sym-1119516"></a>

## UE::Cook::FCookDirector::FRunnableShunt::FRunnableShunt

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 195 · function

```
UE::Cook::FCookDirector::FRunnableShunt::FRunnableShunt(FCookDirector & InDirector)
```

AST · строки 195–195

```
195 Инициализирует — : Director(InDirector)
195 Пустое тело функции.
```

<a id="sym-1119517"></a>

## UE::Cook::FCookDirector::FRunnableShunt::Run

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 196 · prototype

```
uint32 UE::Cook::FCookDirector::FRunnableShunt::Run()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119408)

<a id="sym-1119518"></a>

## UE::Cook::FCookDirector::FRunnableShunt::Stop

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 197 · prototype

```
void UE::Cook::FCookDirector::FRunnableShunt::Stop()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119409)

<a id="sym-1119519"></a>

## UE::Cook::FCookDirector::ParseConfig

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 216 · prototype

```
void UE::Cook::FCookDirector::ParseConfig(int32 CookProcessCount,bool & bOutValid)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119403)

Комментарий исходника

```
Helper for constructor parsing.
```

<a id="sym-1119520"></a>

## UE::Cook::FCookDirector::TryCreateWorkerConnectSocket

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 218 · prototype

```
bool UE::Cook::FCookDirector::TryCreateWorkerConnectSocket()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119450)

Комментарий исходника

```
Initialization helper: create the listen socket.
```

<a id="sym-1119521"></a>

## UE::Cook::FCookDirector::InitializeWorkers

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 223 · prototype

```
void UE::Cook::FCookDirector::InitializeWorkers()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119451)

Комментарий исходника

```
Construct CookWorkerServers and communication thread if not yet constructed. The CookWorkerServers are
constructed to Uninitialized; the worker process is created asynchronously during TickCommunication.
```

<a id="sym-1119522"></a>

## UE::Cook::FCookDirector::ConstructReadonlyThreadVariables

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 228 · prototype

```
void UE::Cook::FCookDirector::ConstructReadonlyThreadVariables()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119463)

Комментарий исходника

```
Copy to snapshot variables the data required on the communication thread that can only be read from the
scheduler thread.
```

<a id="sym-1119523"></a>

## UE::Cook::FCookDirector::RecreateWorkers

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 230 · prototype

```
void UE::Cook::FCookDirector::RecreateWorkers()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119452)

Комментарий исходника

```
Construct CookWorkerServers if necessary to replace workers that have crashed.
```

<a id="sym-1119524"></a>

## UE::Cook::FCookDirector::ActivateMachineResourceReduction

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 232 · prototype

```
void UE::Cook::FCookDirector::ActivateMachineResourceReduction()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119453)

Комментарий исходника

```
Reduce memory settings, cpusettings, and anything else that needs to be shared with CookWorkers.
```

<a id="sym-1119525"></a>

## UE::Cook::FCookDirector::DeactivateMachineResourceReduction

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 234 · prototype

```
void UE::Cook::FCookDirector::DeactivateMachineResourceReduction()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119454)

Комментарий исходника

```
Restore the settings that were reduced in ActivateMachineResourceReduction.
```

<a id="sym-1119526"></a>

## UE::Cook::FCookDirector::LaunchCommunicationThread

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 236 · prototype

```
void UE::Cook::FCookDirector::LaunchCommunicationThread()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119405)

Комментарий исходника

```
Start the communication thread if not already started.
```

<a id="sym-1119527"></a>

## UE::Cook::FCookDirector::StopCommunicationThread

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 238 · prototype

```
void UE::Cook::FCookDirector::StopCommunicationThread()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119406)

Комментарий исходника

```
Signal the communication thread to stop, wait for it to finish, and deallocate it.
```

<a id="sym-1119528"></a>

## UE::Cook::FCookDirector::RunCommunicationThread

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 240 · prototype

```
uint32 UE::Cook::FCookDirector::RunCommunicationThread()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119407)

Комментарий исходника

```
Entry point for the communication thread.
```

<a id="sym-1119529"></a>

## UE::Cook::FCookDirector::TickCommunication

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 245 · prototype

```
void UE::Cook::FCookDirector::TickCommunication(ECookDirectorThread TickThread)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119431)

Комментарий исходника

```
Execute a single frame of communication with CookWorkers: send/receive to all CookWorkers,
including connecting, ongoing communication, and shutting down.
```

<a id="sym-1119530"></a>

## UE::Cook::FCookDirector::TickWorkerConnects

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 247 · prototype

```
void UE::Cook::FCookDirector::TickWorkerConnects(ECookDirectorThread TickThread)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119455)

Комментарий исходника

```
Tick helper: tick any workers that have not yet finished initialization.
```

<a id="sym-1119531"></a>

## UE::Cook::FCookDirector::TickWorkerShutdowns

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 249 · prototype

```
void UE::Cook::FCookDirector::TickWorkerShutdowns(ECookDirectorThread TickThread)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119456)

Комментарий исходника

```
Tick helper: tick any workers that are shutting down.
```

<a id="sym-1119532"></a>

## UE::Cook::FCookDirector::GetWorkerLogFileName

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 251 · prototype

```
FString UE::Cook::FCookDirector::GetWorkerLogFileName(int32 ProfileId)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119457)

Комментарий исходника

```
The LogPath a worker process writes to.
```

<a id="sym-1119533"></a>

## UE::Cook::FCookDirector::GetWorkerCommandLine

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 253 · prototype

```
FString UE::Cook::FCookDirector::GetWorkerCommandLine(FWorkerId WorkerId,int32 ProfileId)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119458)

Комментарий исходника

```
Get the commandline to launch a worker process with.
```

<a id="sym-1119534"></a>

## UE::Cook::FCookDirector::LoadBalance

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 255 · prototype

```
void UE::Cook::FCookDirector::LoadBalance(TConstArrayView<FWorkerId> SortedWorkers,TArrayView<FPackageData * > Requests,TMap<FPackageData *,TArray<FPackageData * >> && RequestGraph,TArray<FWorkerId> & OutAssignments)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119460)

Комментарий исходника

```
Calls the configured LoadBalanceAlgorithm. Input Requests have been sorted by leaf to root load order.
```

<a id="sym-1119535"></a>

## UE::Cook::FCookDirector::TickHeartbeat

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 258 · prototype

```
void UE::Cook::FCookDirector::TickHeartbeat(bool bForceHeartbeat,double CurrentTimeSeconds,bool & bOutSendHeartbeat,int32 & OutHeartbeatNumber)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119437)

Комментарий исходника

```
Report whether it is time for a heartbeat message and update the timer data.
```

<a id="sym-1119536"></a>

## UE::Cook::FCookDirector::ResetFinalIdleHeartbeatFence

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 261 · prototype

```
void UE::Cook::FCookDirector::ResetFinalIdleHeartbeatFence()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119438)

Комментарий исходника

```
Reset the IdleHeartbeatFence when new idle-breaking data comes in.
```

<a id="sym-1119537"></a>

## UE::Cook::FCookDirector::HandleHeartbeatMessage

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 263 · prototype

```
void UE::Cook::FCookDirector::HandleHeartbeatMessage(FMPCollectorServerMessageContext & Context,bool bReadSuccessful,FHeartbeatMessage && Message)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119439)

Комментарий исходника

```
Log the occurrence of a heartbeat message from a CookWorker.
```

<a id="sym-1119538"></a>

## UE::Cook::FCookDirector::HandleFileTransferMessage

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 265 · prototype

```
void UE::Cook::FCookDirector::HandleFileTransferMessage(FCookWorkerServer & FromWorker,FFileTransferMessage && Message)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119440)

<a id="sym-1119539"></a>

## UE::Cook::FCookDirector::MoveFileSynchronized

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 266 · prototype

```
void UE::Cook::FCookDirector::MoveFileSynchronized(const TCHAR * TempFileName,const TCHAR * TargetFileName,FWorkerId WorkerId,uint32 WorkerProfileId)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119442)

<a id="sym-1119540"></a>

## UE::Cook::FCookDirector::AbortWorker

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 270 · prototype

```
void UE::Cook::FCookDirector::AbortWorker(FWorkerId WorkerId,ECookDirectorThread TickThread)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119461)

Комментарий исходника

```
Move the given worker from active workers to the list of workers shutting down.
```

<a id="sym-1119541"></a>

## UE::Cook::FCookDirector::ReassignAbortedPackages

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 272 · prototype

```
void UE::Cook::FCookDirector::ReassignAbortedPackages(TArray<FPackageData * > & PackagesToReassign)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119462)

Комментарий исходника

```
Send the given packages from an aborted worker back to the CookOnTheFlyServer for reassignment.
```

<a id="sym-1119542"></a>

## UE::Cook::FCookDirector::SetWorkersStalled

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 278 · prototype

```
void UE::Cook::FCookDirector::SetWorkersStalled(bool bInWorkersStalled)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119436)

Комментарий исходника

```
Periodically update whether (1) local server is done and (2) no results from cookworkers have come in.
Send warning when it goes on too long.
```

<a id="sym-1119543"></a>

## UE::Cook::FCookDirector::LogCookStats

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 281 · prototype

```
void UE::Cook::FCookDirector::LogCookStats(FCookStatsManager::AddStatFuncRef AddStat)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119466)

<a id="sym-1119544"></a>

## UE::Cook::FCookDirector::AssignRequests

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 283 · prototype

```
void UE::Cook::FCookDirector::AssignRequests(TArray<FWorkerId> && InWorkers,TArray<TRefCountPtr<FCookWorkerServer>> & InRemoteWorkers,TArrayView<FPackageData * > Requests,TArray<FWorkerId> & OutAssignments,TMap<FPackageData *,TArray<FPackageData * >> && RequestGraph,bool bInitialAssignment)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119415)

<a id="sym-1119545"></a>

## UE::Cook::FCookDirector::CopyRemoteWorkers

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 287 · prototype

```
TArray<TRefCountPtr<FCookWorkerServer>> UE::Cook::FCookDirector::CopyRemoteWorkers() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119419)

<a id="sym-1119546"></a>

## UE::Cook::FCookDirector::DisplayRemainingPackages

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 288 · prototype

```
void UE::Cook::FCookDirector::DisplayRemainingPackages() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119427)

<a id="sym-1119547"></a>

## UE::Cook::FCookDirector::GetDisplayName

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 289 · prototype

```
FString UE::Cook::FCookDirector::GetDisplayName(const FCookWorkerServer & RemoteWorker,int32 PreferredWidth=-1) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119429)

<a id="sym-1119548"></a>

## UE::Cook::FCookDirector::FindRemoteWorkerInLock

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 290 · prototype

```
const TRefCountPtr<FCookWorkerServer> * UE::Cook::FCookDirector::FindRemoteWorkerInLock(const FWorkerId & WorkerId) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119430)

<a id="sym-1119549"></a>

## UE::Cook::FCookDirector::GetAssignPackageExtraDatas

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 292 · prototype

```
TMap<FPackageData *,FAssignPackageExtraData> UE::Cook::FCookDirector::GetAssignPackageExtraDatas(TConstArrayView<FPackageData * > Requests) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119412)

<a id="sym-1119550"></a>

## UE::Cook::FCookDirector::GetInfoPackagesForRequests

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 294 · prototype

```
TArray<FPackageData * > UE::Cook::FCookDirector::GetInfoPackagesForRequests(TConstArrayView<FPackageData * > Requests) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119414)

<a id="sym-1119551"></a>

## UE::Cook::FDirectorConnectionInfo::TryParseCommandLine

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 360 · prototype

```
bool UE::Cook::FDirectorConnectionInfo::TryParseCommandLine()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119459)

<a id="sym-1119552"></a>

## UE::Cook::FWorkerConnectMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 370 · prototype

```
void UE::Cook::FWorkerConnectMessage::Write(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119448)

<a id="sym-1119553"></a>

## UE::Cook::FWorkerConnectMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 371 · prototype

```
bool UE::Cook::FWorkerConnectMessage::TryRead(FCbObjectView Object)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119449)

<a id="sym-1119554"></a>

## UE::Cook::FWorkerConnectMessage::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 372 · function

```
FGuid UE::Cook::FWorkerConnectMessage::GetMessageType() const
```

AST · строки 372–372

```
372 Возвращает MessageType
```

<a id="sym-1119555"></a>

## UE::Cook::FWorkerConnectMessage::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 373 · function

```
const TCHAR * UE::Cook::FWorkerConnectMessage::GetDebugName() const
```

Возвращает результат TEXT с аргументами "WorkerConnectMessage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–373

```
373 Возвращает TEXT("WorkerConnectMessage")
```

<a id="sym-1119556"></a>

## UE::Cook::FRetractionRequestMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 386 · prototype

```
void UE::Cook::FRetractionRequestMessage::Write(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119481)

<a id="sym-1119557"></a>

## UE::Cook::FRetractionRequestMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 387 · prototype

```
bool UE::Cook::FRetractionRequestMessage::TryRead(FCbObjectView Object)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119482)

<a id="sym-1119558"></a>

## UE::Cook::FRetractionRequestMessage::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 388 · function

```
FGuid UE::Cook::FRetractionRequestMessage::GetMessageType() const
```

AST · строки 388–388

```
388 Возвращает MessageType
```

<a id="sym-1119559"></a>

## UE::Cook::FRetractionRequestMessage::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 389 · function

```
const TCHAR * UE::Cook::FRetractionRequestMessage::GetDebugName() const
```

Возвращает результат TEXT с аргументами "RetractionRequestMessage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–389

```
389 Возвращает TEXT("RetractionRequestMessage")
```

<a id="sym-1119560"></a>

## UE::Cook::FRetractionResultsMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 402 · prototype

```
void UE::Cook::FRetractionResultsMessage::Write(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119483)

<a id="sym-1119561"></a>

## UE::Cook::FRetractionResultsMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 403 · prototype

```
bool UE::Cook::FRetractionResultsMessage::TryRead(FCbObjectView Object)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119484)

<a id="sym-1119562"></a>

## UE::Cook::FRetractionResultsMessage::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 404 · function

```
FGuid UE::Cook::FRetractionResultsMessage::GetMessageType() const
```

AST · строки 404–404

```
404 Возвращает MessageType
```

<a id="sym-1119563"></a>

## UE::Cook::FRetractionResultsMessage::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 405 · function

```
const TCHAR * UE::Cook::FRetractionResultsMessage::GetDebugName() const
```

Возвращает результат TEXT с аргументами "RetractionResultsMessage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–405

```
405 Возвращает TEXT("RetractionResultsMessage")
```

<a id="sym-1119564"></a>

## UE::Cook::FDirectorEventMessage::FDirectorEventMessage

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 421 · function

```
UE::Cook::FDirectorEventMessage::FDirectorEventMessage(EDirectorEvent InEvent=EDirectorEvent::Count)
```

AST · строки 421–424

```
422 Инициализирует — : Event(InEvent)
423 Пустое тело функции.
```

<a id="sym-1119565"></a>

## UE::Cook::FDirectorEventMessage::Write

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 426 · prototype

```
void UE::Cook::FDirectorEventMessage::Write(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119485)

<a id="sym-1119566"></a>

## UE::Cook::FDirectorEventMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 427 · prototype

```
bool UE::Cook::FDirectorEventMessage::TryRead(FCbObjectView Object)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119486)

<a id="sym-1119567"></a>

## UE::Cook::FDirectorEventMessage::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 428 · function

```
FGuid UE::Cook::FDirectorEventMessage::GetMessageType() const
```

AST · строки 428–431

```
430 Возвращает MessageType
```

<a id="sym-1119568"></a>

## UE::Cook::FDirectorEventMessage::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/CookDirector.h, строка 432 · function

```
const TCHAR * UE::Cook::FDirectorEventMessage::GetDebugName() const
```

Возвращает результат TEXT с аргументами "DirectorEventMessage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает TEXT("DirectorEventMessage")
```

<a id="sym-1119569"></a>

## UE::Private::SaveDepsToFile

Source/Editor/UnrealEd/Private/Cooker/CookFunctionLibrary.cpp, строка 32 · function

```
void UE::Private::SaveDepsToFile(const UE::Cook::FPackageArtifacts & Artifacts,const FString & Filename)
```

AST · строки 32–40

```
34 Объявляет — FCbWriter Writer;
35 Вызывает Writer.BeginObject()
36 Операция — Writer << "CookTestSnapshot" << Artifacts
37 Вызывает Writer.EndObject()
38 Объявляет — TUniquePtr<FArchive> FileArchive(IFileManager::Get().CreateDebugFileWriter(*Filename));
39 Вызывает Writer.Save(*FileArchive)
```

<a id="sym-1119570"></a>

## UE::Private::LoadDepsFromFile

Source/Editor/UnrealEd/Private/Cooker/CookFunctionLibrary.cpp, строка 42 · function

```
bool UE::Private::LoadDepsFromFile(UE::Cook::FPackageArtifacts & Artifacts,const FString & Filename)
```

AST · строки 42–55

```
44 Объявляет — TArray<uint8> Data;
46 Объявляет — TUniquePtr<FArchive> FileArchive(IFileManager::Get().CreateFileReader(*Filename));
47 Вызывает Data.SetNum(FileArchive->TotalSize())
48 Вызывает FileArchive->Serialize(Data.GetData(), Data.Num())
51 Объявляет — FSharedBuffer SharedBuffer = FSharedBuffer::MakeView(MakeMemoryView(Data));
52 Объявляет — FCbObject CbObject(SharedBuffer);
53 Объявляет — FCbField TestSnapshot = CbObject["CookTestSnapshot"];
54 Возвращает LoadFromCompactBinary(TestSnapshot.AsObject(), Artifacts)
```

<a id="sym-1119571"></a>

## UE::Private::GetDepsFilename

Source/Editor/UnrealEd/Private/Cooker/CookFunctionLibrary.cpp, строка 57 · function

```
FString UE::Private::GetDepsFilename(const UObject * Object,const FString & DestinationSubfolder)
```

AST · строки 57–62

```
59 Возвращает FPaths::ConvertRelativePathToFull( FPaths::ProjectSavedDir() + FString(TEXT("Temp/")) + DestinationSubfolder + Object->GetPackage()->GetName() + TEXT(".cookdeps"))
```

<a id="sym-1119572"></a>

## UCookFunctionLibrary::CookAsset

Source/Editor/UnrealEd/Private/Cooker/CookFunctionLibrary.cpp, строка 65 · function

```
void UCookFunctionLibrary::CookAsset(UObject * Object,const FString & ForPlatform,const FString & DestinationSubfolder,const FString & CookCommandlineArgs)
```

AST · строки 65–291

```
67 Объявляет — using namespace UE::Cook;
68 Если (Object == nullptr)
70   Вызывает UE_LOGF(LogCook, Warning, "CookAsset expected an object to cook, but received nullptr")
71   Завершает вызов без значения
74 Объявляет — ITargetPlatformManagerModule* PMM = GetTargetPlatformManager();
75 Если (PMM == nullptr)
77   Завершает вызов без значения
80 Объявляет — UPackage* Package = Cast<UPackage>(Object);
81 Если (!Package)
83   Записывает в Package значение Object->GetPackage()
86 Если (Package == GetTransientPackage())
88   Вызывает UE_LOGF(LogCook, Warning, "CookAsset cannot cook the transient package: %ls", *Object->GetPathName())
90   Завершает вызов без значения
93 Объявляет — const ITargetPlatform* TargetPlatform = PMM->FindTargetPlatform(*ForPlatform);
94 Если (!TargetPlatform)
96   Записывает в TargetPlatform значение PMM->GetRunningTargetPlatform()
97   Если (!TargetPlatform)
99     Вызывает UE_LOGF(LogCook, Warning, "Could not find any platform to cook for when requested to cook %ls", *ForPlatform)
102     Завершает вызов без значения
104   Иначе
106     Вызывает UE_LOGF(LogCook, Warning, "Could not find requested platform %ls, fell back to %ls!", *ForPlatform, *TargetPlatform->IniPlatformName())
112 Объявляет — bool bUnversioned = false;
113 Если (!CookCommandlineArgs.IsEmpty())
115   Объявляет — TArray<FString> Tokens;
116   Объявляет — TArray<FString> Switches;
117   Вызывает UCommandlet::ParseCommandLine(*CookCommandlineArgs, Tokens, Switches)
118   Если (Tokens.Num() > 0)
120     Вызывает UE_LOGF(LogCook, Warning, "CookAsset does not expect tokens - they have been discarded: %ls", *FString::Join(Tokens, TEXT(" ")))
124   Если (Switches.Num() > 0)
126     Записывает в bUnversioned значение (Switches.RemoveSingle(TEXT("UNVERSIONED")) == 1)
127     Если (Switches.Num() > 0)
129       Вызывает UE_LOGF(LogCook, Warning, "CookAsset found switches it does not yet support - they have been discarded: %ls", *FString::Join(Switches, TEXT(" ")))
136 Объявляет — const FString OutputName = FPaths::ConvertRelativePathToFull( FPaths::ProjectSavedDir() + FString(TEXT("Temp/")) + DestinationSubfolder + Package->GetName() + TEXT(".uasset"));
142 Объявляет — ICookInfo* CookInfo = nullptr;
143 Объявляет — FArchiveCookContext ArchiveCookContext(Package, UE::Cook::ECookType::ByTheBook, UE::Cook::ECookingDLC::No, // used only by UMaterialInterface::Serialize, we could expose via command line arguments TargetPlatform, CookInfo);
147 Объявляет — FArchiveCookData CookData(*TargetPlatform, ArchiveCookContext);
149 Операция — class FCookerInterface : public UE::PackageWriter::Private::ICookerInterface { public: virtual EPackageWriterResult CookerBeginCacheForCookedPlatformData( UE::PackageWriter::Private::FBeginCacheForCookedPlatformDataInfo& Info) override { return EPackageWriterResult::Success; // saving will fail if we don't say good things happened } virtual void RegisterDeterminismHelper(ICookedPackageWriter* PackageWriter, UObject* SourceObject, const TRefCountPtr<UE::Cook::IDeterminismHelper>& DeterminismHelper) override { } virtual bool IsDeterminismDebug() const override { return false; } virtual void WriteFileOnCookDirector(const UE::PackageWriter::Private::FWriteFileData& FileData, FMD5& AccumulatedHash, const TRefCountPtr<FPackageHashes>& PackageHashes, IPackageWriter::EWriteOptions WriteOptions) override { UE::PackageWriter::Private::HashAndWrite(FileData, AccumulatedHash, PackageHashes, WriteOptions); } virtual UE::Cook::ICookSandbox* GetCookSandbox() { return nullptr; } }
176 Объявляет — FCookerInterface CookerInterface;
180 Объявляет — TUniquePtr<FAsyncIODelete> AsyncIODelete = MakeUnique<FAsyncIODelete>();
182 Объявляет — TArray<TSharedRef<IPlugin> > PluginsToRemap;
183 Объявляет — TUniquePtr<UE::Cook::FCookSandbox> SandboxFileObj = MakeUnique<UE::Cook::FCookSandbox>(OutputName, PluginsToRemap);
184 Объявляет — FLooseCookedPackageWriter* LooseWriter = new FLooseCookedPackageWriter( OutputName, OutputName, TargetPlatform, *AsyncIODelete, *SandboxFileObj, MakeShared<FLooseFilesCookArtifactReader>());
191 Вызывает LooseWriter->SetCooker(&CookerInterface)
194 Объявляет — FSavePackageContext SaveContext(TargetPlatform, LooseWriter);
195 Объявляет — FSavePackageArgs SaveArgs;
196 Записывает в SaveArgs.TopLevelFlags значение RF_Public
197 Записывает в SaveArgs.bForceByteSwapping значение (!TargetPlatform->IsLittleEndian()) ^ (!PLATFORM_LITTLE_ENDIAN)
197 Операция — ;
198 Записывает в SaveArgs.bWarnOfLongFilename значение false
199 Записывает в SaveArgs.SaveFlags значение SAVE_AllowTimeout
200 Записывает в SaveArgs.ArchiveCookData значение &CookData
201 Записывает в SaveArgs.bSlowTask значение true
202 Записывает в SaveArgs.SavePackageContext значение &SaveContext
203 Если (bUnversioned)
205   Обновляет SaveArgs.SaveFlags операцией |= с SAVE_Unversioned
208 Объявляет — TArray<TPair<ELogVerbosity::Type, FString>> Messages;
209 Объявляет — FBuildResultDependenciesMap LoadDependencies = FBuildDependencySet::CollectLoadedPackage(Package, &Messages);
221 Объявляет — const bool bWasFilterEditorOnly = Package->HasAllPackagesFlags(PKG_FilterEditorOnly);
222 Если (!TargetPlatform->HasEditorOnlyData())
224   Вызывает Package->SetPackageFlags(PKG_FilterEditorOnly)
227 Объявляет — ICookedPackageWriter::FBeginPackageInfo Info;
228 Записывает в Info.PackageName значение Package->GetFName()
229 Записывает в Info.LooseFilePath значение OutputName
230 Вызывает LooseWriter->BeginPackage(Info)
232 Объявляет — FSavePackageResultStruct Result = GEditor->Save(Package, Package->FindAssetInPackage(), *OutputName, SaveArgs);
233 Если (!Result.IsSuccessful())
235   Вызывает UE_LOGF(LogCook, Warning, "Saving failed - asset not cooked!")
237 Иначе
239   Объявляет — ICookedPackageWriter::FCommitPackageInfo CommitInfo;
240   Записывает в CommitInfo.Status значение IPackageWriter::ECommitStatus::Success
241   Записывает в CommitInfo.PackageName значение Package->GetFName()
242   Записывает в CommitInfo.WriteOptions значение IPackageWriter::EWriteOptions::Write
243   Вызывает LooseWriter->CommitPackage(MoveTemp(CommitInfo))
249   Объявляет — UE::Cook::FGenerationHelper* GenerationHelper = nullptr;
250   Объявляет — bool bGenerated = false;
251   Вызывает Messages.Reset()
256   Объявляет — FBuildResultDependenciesMap& BuildResultDependencies = Result.BuildResultDependencies;
257   Вызывает BuildResultDependencies.Append(LoadDependencies)
260   Объявляет — TArray<FName> RuntimeDependencies;
262   Объявляет — FPackageArtifacts Deps = FPackageArtifacts::Collect(Package, TargetPlatform, MoveTemp(BuildResultDependencies), true /* bHasSaveResult */, Result.UntrackedSoftPackageReferences, GenerationHelper, bGenerated, MoveTemp(RuntimeDependencies), &Messages);
265   Если (!Deps.IsValid())
267     Объявляет — TStringBuilder<256> ErrorMessage;
268     Операция — ErrorMessage << TEXT("Error collecting cook dependencies:")
269     Перебор — for (TPair<ELogVerbosity::Type, FString>& MessagePair : Messages)
271       Операция — ErrorMessage << TEXT("\n\t") << MessagePair.Value
273     Вызывает UE_LOGF(LogCook, Warning, "%ls", *ErrorMessage)
277   Объявляет — const FString DepsFilename = UE::Private::GetDepsFilename(Object, DestinationSubfolder + "_" + ForPlatform);
278   Вызывает UE::Private::SaveDepsToFile(Deps, DepsFilename)
280   Вызывает UPackage::WaitForAsyncFileWrites()
283 Если (bWasFilterEditorOnly)
285   Вызывает Package->SetPackageFlags(PKG_FilterEditorOnly)
287 Иначе
289   Вызывает Package->ClearPackageFlags(PKG_FilterEditorOnly)
```

<a id="sym-1119573"></a>

## UCookFunctionLibrary::CookAsset::FCookerInterface::CookerBeginCacheForCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookFunctionLibrary.cpp, строка 152 · function

```
EPackageWriterResult UCookFunctionLibrary::CookAsset::FCookerInterface::CookerBeginCacheForCookedPlatformData(UE::PackageWriter::Private::FBeginCacheForCookedPlatformDataInfo & Info)
```

AST · строки 152–156

```
155 Возвращает EPackageWriterResult::Success
```

<a id="sym-1119574"></a>

## UCookFunctionLibrary::CookAsset::FCookerInterface::RegisterDeterminismHelper

Source/Editor/UnrealEd/Private/Cooker/CookFunctionLibrary.cpp, строка 157 · function

```
void UCookFunctionLibrary::CookAsset::FCookerInterface::RegisterDeterminismHelper(ICookedPackageWriter * PackageWriter,UObject * SourceObject,const TRefCountPtr<UE::Cook::IDeterminismHelper> & DeterminismHelper)
```

AST · строки 157–160

```
159 Пустое тело функции.
```

<a id="sym-1119575"></a>

## UCookFunctionLibrary::CookAsset::FCookerInterface::IsDeterminismDebug

Source/Editor/UnrealEd/Private/Cooker/CookFunctionLibrary.cpp, строка 161 · function

```
bool UCookFunctionLibrary::CookAsset::FCookerInterface::IsDeterminismDebug() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 161–164

```
163 Возвращает false
```

<a id="sym-1119576"></a>

## UCookFunctionLibrary::CookAsset::FCookerInterface::WriteFileOnCookDirector

Source/Editor/UnrealEd/Private/Cooker/CookFunctionLibrary.cpp, строка 165 · function

```
void UCookFunctionLibrary::CookAsset::FCookerInterface::WriteFileOnCookDirector(const UE::PackageWriter::Private::FWriteFileData & FileData,FMD5 & AccumulatedHash,const TRefCountPtr<FPackageHashes> & PackageHashes,IPackageWriter::EWriteOptions WriteOptions)
```

Передаёт управление UE::PackageWriter::Private::HashAndWrite с аргументами FileData, AccumulatedHash, PackageHashes, WriteOptions. Сам вызов записан как отдельная инструкция.

AST · строки 165–170

```
169 Вызывает UE::PackageWriter::Private::HashAndWrite(FileData, AccumulatedHash, PackageHashes, WriteOptions)
```

<a id="sym-1119577"></a>

## UCookFunctionLibrary::CookAsset::FCookerInterface::GetCookSandbox

Source/Editor/UnrealEd/Private/Cooker/CookFunctionLibrary.cpp, строка 171 · function

```
UE::Cook::ICookSandbox * UCookFunctionLibrary::CookAsset::FCookerInterface::GetCookSandbox()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 171–174

```
173 Возвращает nullptr
```

<a id="sym-1119578"></a>

## UCookFunctionLibrary::CookAsset

Source/Editor/UnrealEd/Private/Cooker/CookFunctionLibrary.h, строка 21 · prototype

```
void UCookFunctionLibrary::CookAsset(UObject * Object,const FString & ForPlatform,const FString & DestinationSubfolder,const FString & CookCommandlineArgs=TEXT (""))
```

[Разбор связанной реализации](symbols-1120.md#sym-1119572)

Комментарий исходника

```
Writes the cooked version of the provided object's package into the Saved folder, in the subfolder
defined by DestinationSubfolder. Extra arguments (such as -unversioned) can be provided by
CookCommandlineArgs. This function is experimental and may not exactly match the behavior of
the cook commandlet.
```

<a id="sym-1119579"></a>

## UE::Cook::FScopeFindCookReferences::FScopeFindCookReferences

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 44 · function

```
UE::Cook::FScopeFindCookReferences::FScopeFindCookReferences(UCookOnTheFlyServer & InCOTFS)
```

AST · строки 44–53

```
45 Инициализирует — : COTFS(InCOTFS) , SoftGCGuard(UPackage::bSupportCookerSoftGC, true) , bNeedsConstructBuffer(COTFS.SoftGCPackageToObjectListBuffer.IsEmpty())
49 Если (bNeedsConstructBuffer)
51   Вызывает ConstructSoftGCPackageToObjectList(COTFS.SoftGCPackageToObjectListBuffer)
```

<a id="sym-1119580"></a>

## UE::Cook::FScopeFindCookReferences::~FScopeFindCookReferences

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 55 · function

```
UE::Cook::FScopeFindCookReferences::~FScopeFindCookReferences()
```

AST · строки 55–62

```
57 Если (bNeedsConstructBuffer)
59   Вызывает UPackage::SoftGCPackageToObjectList.Empty()
60   Вызывает COTFS.SoftGCPackageToObjectListBuffer.Empty()
```

<a id="sym-1119581"></a>

## UE::Cook::FCookGCDiagnosticContext::~FCookGCDiagnosticContext

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 64 · function

```
UE::Cook::FCookGCDiagnosticContext::~FCookGCDiagnosticContext()
```

Передаёт управление SetGCWithHistoryRequested с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает SetGCWithHistoryRequested(false)
```

<a id="sym-1119582"></a>

## UE::Cook::FCookGCDiagnosticContext::NeedsDiagnosticSecondGC

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 69 · function

```
bool UE::Cook::FCookGCDiagnosticContext::NeedsDiagnosticSecondGC() const
```

AST · строки 69–72

```
71 Возвращает bRequestGCWithHistory || bRequestFullGC
```

<a id="sym-1119583"></a>

## UE::Cook::FCookGCDiagnosticContext::CurrentGCHasHistory

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 74 · function

```
bool UE::Cook::FCookGCDiagnosticContext::CurrentGCHasHistory() const
```

AST · строки 74–77

```
76 Возвращает bCurrentGCHasHistory
```

<a id="sym-1119584"></a>

## UE::Cook::FCookGCDiagnosticContext::TryRequestGCWithHistory

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 79 · function

```
bool UE::Cook::FCookGCDiagnosticContext::TryRequestGCWithHistory()
```

AST · строки 79–91

```
81 Ветка препроцессора — #if ENABLE_GC_HISTORY
82   Если (!bRequestsAvailable || !bGCInProgress || bCurrentGCHasHistory)
84     Возвращает false
86   Вызывает SetGCWithHistoryRequested(true)
87   Возвращает true
88   Ветка препроцессора — #else
89     Возвращает false
```

<a id="sym-1119585"></a>

## UE::Cook::FCookGCDiagnosticContext::TryRequestFullGC

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 93 · function

```
bool UE::Cook::FCookGCDiagnosticContext::TryRequestFullGC()
```

AST · строки 93–101

```
95 Если (!bRequestsAvailable || !bGCInProgress || bCurrentGCIsFull)
97   Возвращает false
99 Записывает в bRequestFullGC значение true
100 Возвращает true
```

<a id="sym-1119586"></a>

## UE::Cook::FCookGCDiagnosticContext::OnCookerStartCollectGarbage

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 103 · function

```
void UE::Cook::FCookGCDiagnosticContext::OnCookerStartCollectGarbage(UCookOnTheFlyServer & COTFS,uint32 & ResultFlagsFromTick)
```

AST · строки 103–119

```
105 Записывает в bRequestsAvailable значение true
107 Записывает в bGCInProgress значение true
108 Ветка препроцессора — #if ENABLE_GC_HISTORY
109   Записывает в bCurrentGCHasHistory значение FGCHistory::Get().GetHistorySize() > 0
110   Ветка препроцессора — #else
111     Записывает в bCurrentGCHasHistory значение false
113 Если (bRequestFullGC)
115   Записывает в COTFS.bGarbageCollectTypeSoft значение false
116   Записывает в ResultFlagsFromTick значение ResultFlagsFromTick & ~UCookOnTheFlyServer::COSR_RequiresGC_Soft
118 Записывает в bCurrentGCIsFull значение !COTFS.bGarbageCollectTypeSoft
```

<a id="sym-1119587"></a>

## UE::Cook::FCookGCDiagnosticContext::OnCookerEndCollectGarbage

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 121 · function

```
void UE::Cook::FCookGCDiagnosticContext::OnCookerEndCollectGarbage(UCookOnTheFlyServer & COTFS,uint32 & ResultFlagsFromTick)
```

AST · строки 121–126

```
123 Записывает в bGCInProgress значение false
124 Записывает в bCurrentGCHasHistory значение false
125 Записывает в bCurrentGCIsFull значение false
```

<a id="sym-1119588"></a>

## UE::Cook::FCookGCDiagnosticContext::OnEvaluateResultsComplete

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 128 · function

```
void UE::Cook::FCookGCDiagnosticContext::OnEvaluateResultsComplete()
```

AST · строки 128–132

```
130 Вызывает SetGCWithHistoryRequested(false)
131 Записывает в bRequestFullGC значение false
```

<a id="sym-1119589"></a>

## UE::Cook::FCookGCDiagnosticContext::SetGCWithHistoryRequested

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 134 · function

```
void UE::Cook::FCookGCDiagnosticContext::SetGCWithHistoryRequested(bool bValue)
```

AST · строки 134–160

```
136 Ветка препроцессора — #if ENABLE_GC_HISTORY
137   Если (bValue == bRequestGCWithHistory)
139     Завершает вызов без значения
142   Если (bValue)
144     Записывает в SavedGCHistorySize значение FGCHistory::Get().GetHistorySize()
145     Если (SavedGCHistorySize < 1)
147       Вызывает FGCHistory::Get().SetHistorySize(1)
150   Иначе
152     Если (SavedGCHistorySize != FGCHistory::Get().GetHistorySize())
154       Вызывает FGCHistory::Get().SetHistorySize(SavedGCHistorySize)
156     Записывает в SavedGCHistorySize значение 0
158   Записывает в bRequestGCWithHistory значение bValue
```

<a id="sym-1119590"></a>

## UE::Cook::FSoftGCHistory::AddDurationMeasurement

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 162 · function

```
void UE::Cook::FSoftGCHistory::AddDurationMeasurement(float DurationSeconds)
```

AST · строки 162–194

```
164 Объявляет — int32 HistoryLength = DurationHistory.Num();
165 Цикл с условием — while (HistoryLength >= MaxHistoryLength)
167   Если (HistoryLength <= 1)
169     Если (HistoryLength > 0)
171       Вызывает DurationHistory.PopFront()
173     Записывает в AverageDurationSeconds значение 0.0
174     Записывает в HistoryLength значение 0
176   Иначе
178     Записывает в AverageDurationSeconds значение (AverageDurationSeconds * HistoryLength - DurationHistory.PopFrontValue()) / (HistoryLength - 1)
179     Операция — --HistoryLength
182 Если (HistoryLength < MaxHistoryLength)
184   Если (HistoryLength == 0)
186     Записывает в AverageDurationSeconds значение DurationSeconds
188   Иначе
190     Записывает в AverageDurationSeconds значение (AverageDurationSeconds * HistoryLength + DurationSeconds) / (HistoryLength + 1)
192   Вызывает DurationHistory.Add(DurationSeconds)
```

<a id="sym-1119591"></a>

## UE::Cook::FSoftGCHistory::IsTriggeringWithinBudget

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 196 · function

```
bool UE::Cook::FSoftGCHistory::IsTriggeringWithinBudget(UCookOnTheFlyServer & COTFS,double CurrentTimeSeconds,FString * OutDiagnostics)
```

AST · строки 196–247

```
198 Если (OutDiagnostics)
200   Вызывает OutDiagnostics->Reset()
202 Если (COTFS.CookedPackageCountSinceLastGC == 0)
204   Возвращает false
206 Объявляет — float TimeSinceLastGCSeconds = CurrentTimeSeconds - COTFS.LastSoftGCTime;
207 Если (TimeSinceLastGCSeconds < COTFS.SoftGCMinimumPeriodSeconds)
211   Возвращает false
214 Если (DurationHistory.Num() == 0)
216   Если (OutDiagnostics)
218     Записывает в *OutDiagnostics значение TEXT("No duration data")
220   Возвращает true
224 Если (COTFS.SoftGCTimeFractionBudget > .99f)
226   Если (OutDiagnostics)
228     Записывает в *OutDiagnostics значение FString::Printf( TEXT("SoftGCTimeFractionBudget == %.3f, above threshold to always trigger"), COTFS.SoftGCTimeFractionBudget)
232   Возвращает true
234 Объявляет — float CurrentTimeBudget = TimeSinceLastGCSeconds * COTFS.SoftGCTimeFractionBudget / (1 - COTFS.SoftGCTimeFractionBudget);
236 Если (CurrentTimeBudget >= AverageDurationSeconds)
238   Если (OutDiagnostics)
240     Записывает в *OutDiagnostics значение FString::Printf( TEXT("SoftGCTimeFractionBudget == %.3f. TimeSinceLastGCSeconds == %.3f. CurrentTimeBudget == %.3f. ExpectedDuration == %.3f"), COTFS.SoftGCTimeFractionBudget, TimeSinceLastGCSeconds, CurrentTimeBudget, AverageDurationSeconds)
244   Возвращает true
246 Возвращает false
```

<a id="sym-1119592"></a>

## UE::Cook::ConstructSoftGCPackageToObjectList

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 249 · function

```
void UE::Cook::ConstructSoftGCPackageToObjectList(TArray<UObject * > & PackageToObjectListBuffer)
```

AST · строки 249–369

```
251 Операция — struct FPackageObjectPair { UPackage* Package; UObject* Object; bool operator<(const FPackageObjectPair& Other) const { if (Package != Other.Package) return Package < Other.Package; return Object < Other.Object; } bool operator==(const FPackageObjectPair& Other) const { return Object == Other.Object; } }
267 Вызывает PackageToObjectListBuffer.Empty()
268 Вызывает UPackage::SoftGCPackageToObjectList.Empty()
271 Объявляет — int32 MaxNumberOfObjects = GUObjectArray.GetObjectArrayNum();
272 Объявляет — int32 NumThreads = FMath::Clamp(FTaskGraphInterface::Get().GetNumWorkerThreads(), 1, MaxNumberOfObjects);
273 Объявляет — int32 NumberOfObjectsPerThread = (MaxNumberOfObjects + NumThreads - 1) / NumThreads;
274 Вызывает check(NumberOfObjectsPerThread * (NumThreads - 1) <= MaxNumberOfObjects)
276 Объявляет — TArray<TArray<FPackageObjectPair>> ThreadContexts;
277 Вызывает ThreadContexts.SetNum(NumThreads)
278 Объявляет — std::atomic<int32> PackagesNum{ 0 };
280 Вызывает ParallelFor(TEXT("ConstructSoftGCPackageToObjectList"), NumThreads, 1, [&ThreadContexts, &PackagesNum, NumberOfObjectsPerThread, NumThreads, MaxNumberOfObjects](int32 ThreadIndex) { TArray<FPackageObjectPair>& ThreadContext = ThreadContexts[ThreadIndex]; int32 FirstObjectIndex = ThreadIndex * NumberOfObjectsPerThread; int32 NumObjects = (ThreadIndex < (NumThreads - 1)) ? NumberOfObjectsPerThread : (MaxNumberOfObjects - (NumThreads - 1) * NumberOfObjectsPerThread); check(FirstObjectIndex + NumObjects <= MaxNumberOfObjects); for (int32 ObjectIndex = 0; ObjectIndex < NumObjects && (FirstObjectIndex + ObjectIndex) < MaxNumberOfObjects; ++ObjectIndex) { FUObjectItem& ObjectItem = GUObjectArray.GetObjectItemArrayUnsafe()[FirstObjectIndex + ObjectIndex]; if (!ObjectItem.GetObject()) { continue; } if (ObjectItem.IsGarbage()) { continue; } UObject* Object = static_cast<UObject*>(ObjectItem.GetObject()); if (!Object->HasAnyFlags(RF_Public)) { continue; } UPackage* Package = Object->GetPackage(); if (!Package) { continue; } if (Package->HasAnyFlags(RF_Transient) || Package->HasAnyPackageFlags(PKG_CompiledIn)) { // Skip any Transient packages (e.g. /Engine/Transient) and script packages // We only need to keep public objects alive in packages that could be saved. continue; } if (Object == Package) { PackagesNum.fetch_add(1, std::memory_order_relaxed); } ThreadContext.Add(FPackageObjectPair{ Package, Object }); } })
324 Объявляет — TArray<FPackageObjectPair> PackageObjectPairs = MoveTemp(ThreadContexts[0]);
325 Объявляет — int32 PackageObjectPairsNum = PackageObjectPairs.Num();
326 Объявляет — TArrayView<TArray<FPackageObjectPair>> RemainingThreadContexts = TArrayView<TArray<FPackageObjectPair>>(ThreadContexts).RightChop(1);
327 Перебор — for (TArray<FPackageObjectPair>& ThreadContext : RemainingThreadContexts)
329   Обновляет PackageObjectPairsNum операцией += с ThreadContext.Num()
331 Вызывает PackageObjectPairs.Reserve(PackageObjectPairsNum)
332 Перебор — for (TArray<FPackageObjectPair>& ThreadContext : RemainingThreadContexts)
334   Вызывает PackageObjectPairs.Append(ThreadContext)
336 Вызывает ThreadContexts.Empty()
339 Вызывает PackageObjectPairs.Sort()
343 Вызывает PackageToObjectListBuffer.SetNum(PackageObjectPairsNum)
344 Объявляет — UObject** PackageToObjectListBufferPtr = PackageToObjectListBuffer.GetData();
346 Вызывает UPackage::SoftGCPackageToObjectList.Reserve(PackagesNum)
347 Объявляет — int32 PreviousPackageStartIndex = 0;
348 Объявляет — UPackage* PreviousPackage = nullptr;
349 Цикл — for (int32 Index = 0; Index < PackageObjectPairsNum; ++Index)
351   Объявляет — FPackageObjectPair& Pair = PackageObjectPairs[Index];
352   Если (Pair.Package != PreviousPackage)
354     Если (Index > PreviousPackageStartIndex)
356       Вызывает UPackage::SoftGCPackageToObjectList.Add(PreviousPackage, ObjectPtrWrap(TArrayView<UObject*>(PackageToObjectListBufferPtr + PreviousPackageStartIndex, Index - PreviousPackageStartIndex)))
359     Записывает в PreviousPackage значение Pair.Package
360     Записывает в PreviousPackageStartIndex значение Index
362   Записывает в PackageToObjectListBufferPtr[Index] значение Pair.Object
364 Если (PackageObjectPairsNum > PreviousPackageStartIndex)
366   Вызывает UPackage::SoftGCPackageToObjectList.Add(PreviousPackage, ObjectPtrWrap(TArrayView<UObject*>(PackageToObjectListBufferPtr + PreviousPackageStartIndex, PackageObjectPairsNum - PreviousPackageStartIndex)))
```

<a id="sym-1119593"></a>

## UE::Cook::ConstructSoftGCPackageToObjectList::FPackageObjectPair::operator <

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 255 · function

```
bool UE::Cook::ConstructSoftGCPackageToObjectList::FPackageObjectPair::operator <(const FPackageObjectPair & Other) const
```

AST · строки 255–260

```
257 Если (Package != Other.Package)
258   Возвращает Package < Other.Package
259 Возвращает Object < Other.Object
```

<a id="sym-1119594"></a>

## UE::Cook::ConstructSoftGCPackageToObjectList::FPackageObjectPair::operator ==

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 261 · function

```
bool UE::Cook::ConstructSoftGCPackageToObjectList::FPackageObjectPair::operator ==(const FPackageObjectPair & Other) const
```

Результат определяет оператор == для левого операнда Object и правого операнда Other.Object.

AST · строки 261–264

```
263 Возвращает Object == Other.Object
```

<a id="sym-1119595"></a>

## UE::Cook::ConstructSoftGCPackageToObjectList::__anon7e4742420102

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 282 · function

```
UE::Cook::ConstructSoftGCPackageToObjectList::__anon7e4742420102(int32 ThreadIndex)
```

Лямбда AST · строки 282–321

```
281 Захват лямбды — [&ThreadContexts, &PackagesNum, NumberOfObjectsPerThread, NumThreads, MaxNumberOfObjects]
283 Объявляет — TArray<FPackageObjectPair>& ThreadContext = ThreadContexts[ThreadIndex];
284 Объявляет — int32 FirstObjectIndex = ThreadIndex * NumberOfObjectsPerThread;
285 Объявляет — int32 NumObjects = (ThreadIndex < (NumThreads - 1)) ? NumberOfObjectsPerThread : (MaxNumberOfObjects - (NumThreads - 1) * NumberOfObjectsPerThread);
286 Вызывает check(FirstObjectIndex + NumObjects <= MaxNumberOfObjects)
288 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < NumObjects && (FirstObjectIndex + ObjectIndex) < MaxNumberOfObjects; ++ObjectIndex)
290   Объявляет — FUObjectItem& ObjectItem = GUObjectArray.GetObjectItemArrayUnsafe()[FirstObjectIndex + ObjectIndex];
291   Если (!ObjectItem.GetObject())
293     Переходит к следующей итерации — continue;
295   Если (ObjectItem.IsGarbage())
297     Переходит к следующей итерации — continue;
299   Объявляет — UObject* Object = static_cast<UObject*>(ObjectItem.GetObject());
300   Если (!Object->HasAnyFlags(RF_Public))
302     Переходит к следующей итерации — continue;
304   Объявляет — UPackage* Package = Object->GetPackage();
305   Если (!Package)
307     Переходит к следующей итерации — continue;
309   Если (Package->HasAnyFlags(RF_Transient) || Package->HasAnyPackageFlags(PKG_CompiledIn))
313     Переходит к следующей итерации — continue;
315   Если (Object == Package)
317     Вызывает PackagesNum.fetch_add(1, std::memory_order_relaxed)
319   Вызывает ThreadContext.Add(FPackageObjectPair{ Package, Object })
```

<a id="sym-1119596"></a>

## UCookOnTheFlyServer::PollGarbageCollection

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 374 · function

```
void UCookOnTheFlyServer::PollGarbageCollection(UE::Cook::FTickStackData & StackData)
```

AST · строки 374–405

```
376 Вызывает NumObjectsHistory.AddInstance(GUObjectArray.GetObjectArrayNumMinusAvailable())
377 Вызывает NumPackagesHistory.AddInstance(PackageTracker->NumLoadedPackages())
378 Вызывает VirtualMemoryHistory.AddInstance(FPlatformMemory::GetStats().UsedVirtual)
380 Если (IsCookFlagSet(ECookInitializationFlags::TestCook))
382   Обновляет StackData.ResultFlags операцией |= с COSR_RequiresGC | COSR_YieldTick
383   Завершает вызов без значения
385 Если (PackagesPerGC > 0 && CookedPackageCountSinceLastGC > PackagesPerGC)
388   Если (!bSaveBusy)
390     Обновляет StackData.ResultFlags операцией |= с COSR_RequiresGC | COSR_RequiresGC_PackageCount | COSR_YieldTick
391     Завершает вызов без значения
394 Если (IsCookOnTheFlyMode())
396   Объявляет — double CurrentTime = FPlatformTime::Seconds();
397   Если (IdleStatus == EIdleStatus::Done && CurrentTime - IdleStatusStartTime > GetIdleTimeToGC() && IdleStatusStartTime > GetLastGCTime())
401     Обновляет StackData.ResultFlags операцией |= с COSR_RequiresGC | COSR_RequiresGC_Periodic | COSR_YieldTick
402     Завершает вызов без значения
```

<a id="sym-1119597"></a>

## UCookOnTheFlyServer::PumpHasExceededMaxMemory

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 407 · function

```
bool UCookOnTheFlyServer::PumpHasExceededMaxMemory(uint32 & OutResultFlags)
```

AST с фрагментами · строки 407–607

```
409 Если (GUObjectArray.GetObjectArrayEstimatedAvailable() < MinFreeUObjectIndicesBeforeGC)
411   Вызывает UE_LOGF(LogCook, Display, "Running out of available UObject indices (%d remaining)", GUObjectArray.GetObjectArrayEstimatedAvailable())
412   Объявляет — static bool bPerformedObjListWhenNearMaxObjects = false;
413   Если (GEngine && !bPerformedObjListWhenNearMaxObjects)
415     Вызывает UE_LOGF(LogCook, Display, "Performing 'obj list' to show counts of types of objects due to low availability of UObject indices.")
416     Вызывает GEngine->Exec(nullptr, TEXT("OBJ LIST -COUNTSORT -SKIPMEMORYSIZE"))
417     Записывает в bPerformedObjListWhenNearMaxObjects значение true
419   Обновляет OutResultFlags операцией |= с COSR_RequiresGC | COSR_RequiresGC_OOM | COSR_YieldTick
420   Возвращает true
423 Объявляет — TStringBuilder<256> TriggerMessages;
424 Объявляет — const FPlatformMemoryStats MemStats = FPlatformMemory::GetStats();
426 Объявляет — bool bMinFreeTriggered = false;
427 Если (MemoryMinFreeVirtual > 0 || MemoryMinFreePhysical > 0)
436   Если (MemoryMinFreeVirtual > 0 && MemStats.AvailableVirtual < MemoryMinFreeVirtual)
438     Вызывает TriggerMessages.Appendf(TEXT("\n  CookSettings.MemoryMinFreeVirtual: Available virtual memory %dMiB is less than %dMiB."), static_cast<uint32>(MemStats.AvailableVirtual / 1024 / 1024), static_cast<uint32>(MemoryMinFreeVirtual / 1024 / 1024))
440     Записывает в bMinFreeTriggered значение true
442   Если (MemoryMinFreePhysical > 0 && MemStats.AvailablePhysical < MemoryMinFreePhysical)
444     Вызывает TriggerMessages.Appendf(TEXT("\n  CookSettings.MemoryMinFreePhysical: Available physical memory %dMiB is less than %dMiB."), static_cast<uint32>(MemStats.AvailablePhysical / 1024 / 1024), static_cast<uint32>(MemoryMinFreePhysical / 1024 / 1024))
446     Записывает в bMinFreeTriggered значение true
452 Объявляет — bool bMaxUsedTriggered = false;
453 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (MemoryMaxUsedVirtual > 0 || MemoryMaxUsedPhysical > 0)
458 Объявляет — uint64 MaxMaxUsed = FMath::Max(MemoryMaxUsedVirtual,MemoryMaxUsedPhysical);
459 Если (MaxMaxUsed >= MemStats.TotalPhysical)
461   Вызывает UE_CALL_ONCE([&]() { UE_LOGF(LogCook, Warning, "Warning MemoryMaxUsed condition is larger than total memory (%dMiB >= %dMiB).  System does not have enough memory to cook this project.", static_cast<uint32>(MaxMaxUsed / 1024 / 1024), static_cast<uint32>(MemStats.TotalPhysical / 1024 / 1024)); })
467 Если (MemoryMaxUsedVirtual > 0 && MemStats.UsedVirtual >= MemoryMaxUsedVirtual)
469   Вызывает TriggerMessages.Appendf(TEXT("\n  CookSettings.MemoryMaxUsedVirtual: Used virtual memory %dMiB is greater than %dMiB."), static_cast<uint32>(MemStats.UsedVirtual / 1024 / 1024), static_cast<uint32>(MemoryMaxUsedVirtual / 1024 / 1024))
471   Записывает в bMaxUsedTriggered значение true
473 Если (MemoryMaxUsedPhysical > 0 && MemStats.UsedPhysical >= MemoryMaxUsedPhysical)
475   Вызывает TriggerMessages.Appendf(TEXT("\n  CookSettings.MemoryMaxUsedPhysical: Used physical memory %dMiB is greater than %dMiB."), static_cast<uint32>(MemStats.UsedPhysical / 1024 / 1024), static_cast<uint32>(MemoryMaxUsedPhysical / 1024 / 1024))
477   Записывает в bMaxUsedTriggered значение true
480 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bool bPeriodicTriggered = false;
483 Объявляет — bool bPressureTriggered = false;
484 Если (MemoryTriggerGCAtPressureLevel != FPlatformMemoryStats::EMemoryPressureStatus::Unknown)
486   Объявляет — FPlatformMemoryStats::EMemoryPressureStatus PressureStatus = MemStats.GetMemoryPressureStatus();
487   Если (PressureStatus == FPlatformMemoryStats::EMemoryPressureStatus::Unknown)
489     Вызывает UE_CALL_ONCE([&]() { UE_LOGF(LogCook, Warning, "MemoryPressureStatus is not available from the operating system. We may run out of memory due to lack of knowledge of when to collect garbage."); })
494   Иначе
496     Операция — static_assert(FPlatformMemoryStats::EMemoryPressureStatus::Critical > FPlatformMemoryStats::EMemoryPressureStatus::Nominal, "We expect higher pressure to be higher integer values");
498     Объявляет — int RequiredValue = static_cast<int>(MemoryTriggerGCAtPressureLevel);
499     Объявляет — int CurrentValue = static_cast<int>(PressureStatus);
500     Если (CurrentValue >= RequiredValue)
502       Записывает в bPressureTriggered значение true
503       Вызывает TriggerMessages.Appendf(TEXT("\n  Operating system has signalled that memory pressure is high."))
508 Объявляет — bool bTriggerGC = false;
509 Если (bMinFreeTriggered || bMaxUsedTriggered)
511   Объявляет — const bool bOnlyTriggerIfBothMinFreeAndMaxUsedTrigger = true;
513   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!bOnlyTriggerIfBothMinFreeAndMaxUsedTrigger || ((bMinFreeTriggered || (MemoryMinFreeVirtual <= 0 && MemoryMinFreePhysical <= 0)) && (bMaxUsedTriggered || (MemoryMaxUsedVirtual <= 0 && MemoryMaxUsedPhysical <= 0))))
518   Записывает в bTriggerGC значение true
520   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
522 Если (bPressureTriggered)
524   Записывает в bTriggerGC значение true
528 Объявляет — double CurrentTime = FPlatformTime::Seconds();
529 Объявляет — bool bIsSoftGC = false;
530 Если (bUseSoftGC && IsDirectorCookByTheBook() && !IsCookingInEditor())
532   Если (!bTriggerGC && SoftGCStartNumerator > 0)
534     Если (SoftGCNextAvailablePhysicalTarget == -1)
536       Объявляет — int32 StartNumerator = FMath::Max(SoftGCStartNumerator, 1);
537       Объявляет — int32 Denominator = FMath::Max(SoftGCDenominator, 1);
539       Записывает в SoftGCNextAvailablePhysicalTarget значение (static_cast<int64>(MemStats.TotalPhysical) * StartNumerator) / Denominator
543     Если (SoftGCNextAvailablePhysicalTarget < -1)
547     Иначе
547       Если (static_cast<int64>(MemStats.AvailablePhysical) <= SoftGCNextAvailablePhysicalTarget)
549         Объявляет — constexpr float SoftGCInstigateCooldown = 5 * 60.f;
550         Записывает в CurrentTime значение FPlatformTime::Seconds()
551         Если (LastSoftGCTime + SoftGCInstigateCooldown <= CurrentTime)
553           Вызывает TriggerMessages.Appendf(TEXT("\n  CookSettings.SoftGCMemoryTrigger: Available physical memory %dMiB is less than the current target for SoftGC %dMiB."), static_cast<uint32>(MemStats.AvailablePhysical / 1024 / 1024), static_cast<uint32>(SoftGCNextAvailablePhysicalTarget / 1024 / 1024))
555           Записывает в bTriggerGC значение true
556           Записывает в bIsSoftGC значение true
561   Если (!bTriggerGC && SoftGCTimeFractionBudget > 0.)
563     Объявляет — FString TriggerDiagnostics;
564     Если (SoftGCHistory->IsTriggeringWithinBudget(*this, CurrentTime, &TriggerDiagnostics))
566       Вызывает TriggerMessages.Appendf(TEXT("\n  CookSettings.SoftGCTimeTrigger: Periodic triggering of SoftGC: %s."), *TriggerDiagnostics)
568       Записывает в bTriggerGC значение true
569       Записывает в bIsSoftGC значение true
570       Записывает в bPeriodicTriggered значение true
575 Если (!bTriggerGC)
577   Возвращает false
581 Объявляет — constexpr float GCCooldown = 60.f;
582 Если (!bPeriodicTriggered && LastFullGCTime + GCCooldown > CurrentTime)
584   Если (!bIsSoftGC && !bWarnedExceededMaxMemoryWithinGCCooldown)
586     Записывает в bWarnedExceededMaxMemoryWithinGCCooldown значение true
588     Вызывает UE_LOGF(LogCook, Display, "Garbage collection triggers ignored: Out of memory condition has been detected, but is only %.0fs after the last GC. " "It will be prevented until %.0f seconds have passed and we may run out of memory.\n" "Garbage collection triggered by conditions: %ls", static_cast<float>(CurrentTime - LastFullGCTime), GCCooldown, TriggerMessages.ToString())
593   Возвращает false
596 Объявляет — const TCHAR* TypeMessage = bIsSoftGC ? TEXT("Soft") : (IsCookFlagSet(ECookInitializationFlags::EnablePartialGC) ? TEXT("Partial") : TEXT("Full"));
598 Вызывает UE_LOGF(LogCook, Display, "Garbage collection triggered (%ls). Triggered by conditions:%ls", TypeMessage, TriggerMessages.ToString())
600 Обновляет OutResultFlags операцией |= с COSR_RequiresGC | COSR_YieldTick
601 Обновляет OutResultFlags операцией |= с bPeriodicTriggered ? COSR_RequiresGC_Periodic : COSR_RequiresGC_OOM
602 Если (bIsSoftGC)
604   Обновляет OutResultFlags операцией |= с COSR_RequiresGC_Soft
606 Возвращает true
```

<a id="sym-1119598"></a>

## UCookOnTheFlyServer::PumpHasExceededMaxMemory::__anon7e4742420202

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 461 · function

```
UCookOnTheFlyServer::PumpHasExceededMaxMemory::__anon7e4742420202()
```

Лямбда AST · строки 461–464

```
461 Захват лямбды — [&]
462 Вызывает UE_LOGF(LogCook, Warning, "Warning MemoryMaxUsed condition is larger than total memory (%dMiB >= %dMiB).  System does not have enough memory to cook this project.", static_cast<uint32>(MaxMaxUsed / 1024 / 1024), static_cast<uint32>(MemStats.TotalPhysical / 1024 / 1024))
```

<a id="sym-1119599"></a>

## UCookOnTheFlyServer::PumpHasExceededMaxMemory::__anon7e4742420302

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 489 · function

```
UCookOnTheFlyServer::PumpHasExceededMaxMemory::__anon7e4742420302()
```

Лямбда AST · строки 489–492

```
489 Захват лямбды — [&]
490 Вызывает UE_LOGF(LogCook, Warning, "MemoryPressureStatus is not available from the operating system. We may run out of memory due to lack of knowledge of when to collect garbage.")
```

<a id="sym-1119600"></a>

## UCookOnTheFlyServer::SetGarbageCollectType

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 609 · function

```
void UCookOnTheFlyServer::SetGarbageCollectType(uint32 ResultFlagsFromTick)
```

AST · строки 609–613

```
611 Записывает в bGarbageCollectTypeSoft значение (ResultFlagsFromTick & COSR_RequiresGC_Soft)
612 Записывает в bSaveGCDataForEvaluation значение true
```

<a id="sym-1119601"></a>

## UCookOnTheFlyServer::ClearGarbageCollectType

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 615 · function

```
void UCookOnTheFlyServer::ClearGarbageCollectType()
```

AST · строки 615–621

```
617 Записывает в bGarbageCollectTypeSoft значение false
618 Записывает в bSaveGCDataForEvaluation значение false
620 Вызывает ClearGCData()
```

<a id="sym-1119602"></a>

## UCookOnTheFlyServer::PreGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 623 · function

```
void UCookOnTheFlyServer::PreGarbageCollect()
```

AST · строки 623–818

```
625 Объявляет — using namespace UE::Cook;
627 Если (!IsInSession())
629   Вызывает PackageTracker->SetCollectingGarbage(true)
630   Завершает вызов без значения
633 Вызывает NumObjectsHistory.AddInstance(GUObjectArray.GetObjectArrayNumMinusAvailable())
634 Вызывает NumPackagesHistory.AddInstance(PackageTracker->NumLoadedPackages())
635 Вызывает VirtualMemoryHistory.AddInstance(FPlatformMemory::GetStats().UsedVirtual)
636 Объявляет — TArray<UPackage*> GCKeepPackages;
637 Объявляет — TArray<UE::Cook::FPackageData*> GCKeepPackageDatas;
639 Ветка препроцессора — #if COOK_CHECKSLOW_PACKAGEDATA
641   Вызывает PackageDatas->LockAndEnumeratePackageDatas([](const FPackageData* PackageData) { check(PackageData->IsInStateProperty(EPackageStateProperty::Saving) || !PackageData->HasReferencedObjects()); })
646 Если (SavingPackageData)
648   Вызывает check(SavingPackageData->GetPackage())
649   Вызывает GCKeepObjects.Add(SavingPackageData->GetPackage())
650   Вызывает GCKeepPackageDatas.Add(SavingPackageData)
654 Вызывает PackageDatas->LockAndEnumeratePackageDatas([this, &GCKeepPackages, &GCKeepPackageDatas](FPackageData* PackageData) { TRefCountPtr<FGenerationHelper> GenerationHelper = PackageData->GetGenerationHelper(); if (!GenerationHelper) { GenerationHelper = PackageData->GetParentGenerationHelper(); } if (GenerationHelper) { bool bShouldDemote; GenerationHelper->PreGarbageCollect(GenerationHelper, *PackageData, GCKeepObjects, GCKeepPackages, GCKeepPackageDatas, bShouldDemote); if (bShouldDemote && PackageData->IsInStateProperty(EPackageStateProperty::Saving)) { // Demote any Generated/Generator packages we called PreSave on so they call their PostSave before the GC // or prevent them from being garbage collected if the splitter wants to keep them referenced ReleaseCookedPlatformData(*PackageData, UE::Cook::EStateChangeReason::GeneratorPreGarbageCollected, EPackageState::Request); } } if (PackageData->GetIsCookLast() && PackageData->IsInStateProperty(EPackageStateProperty::Saving)) { GCKeepPackages.Add(PackageData->GetPackage()); GCKeepPackageDatas.Add(PackageData); } })
685 Объявляет — TMap<FPackageData*, UPackage*> UniquePendingPackages;
686 Вызывает PackageDatas->ForEachPendingCookedPlatformData( [&UniquePendingPackages](const FPendingCookedPlatformData& PendingData) { if (UObject* Object = PendingData.Object.Get()) { if (UPackage* Package = Object->GetPackage()) { UniquePendingPackages.Add(&PendingData.PackageData, Package); } } })
698 Вызывает GCKeepPackages.Reserve(GCKeepPackages.Num() + UniquePendingPackages.Num())
699 Перебор — for (const TPair<FPackageData*,UPackage*>& Pair : UniquePendingPackages)
701   Вызывает GCKeepPackages.Add(Pair.Value)
702   Вызывает GCKeepPackageDatas.Add(Pair.Key)
707 Вызывает PackageDatas->ForEachPendingCookedPlatformData( [this](UE::Cook::FPendingCookedPlatformData& Pending) { if (!Pending.PollIsComplete()) { UObject* Object = Pending.Object.Get(); check(Object); // Otherwise PollIsComplete would have returned true GCKeepObjects.Add(Object); } })
718 Объявляет — const bool bPartialGC = IsCookFlagSet(ECookInitializationFlags::EnablePartialGC);
719 Если (bGarbageCollectTypeSoft || bPartialGC)
722   Объявляет — TArray<FName> Queue;
723   Объявляет — TSet<FName> Visited;
724   Объявляет — auto AddPackageName = [&Visited, &Queue](FName PackageName) { bool bAlreadyExists; Visited.Add(PackageName, &bAlreadyExists); if (!bAlreadyExists) { Queue.Add(PackageName); } };
733   Перебор — for (FPackageData* PackageData : PackageDatas->GetRequestQueue().GetReadyRequestsUrgent())
735     Вызывает AddPackageName(PackageData->GetPackageName())
737   Перебор — for (FPackageData* PackageData : PackageDatas->GetRequestQueue().GetReadyRequestsNormal())
739     Вызывает AddPackageName(PackageData->GetPackageName())
741   Перебор — for (FPackageData* PackageData : PackageDatas->GetLoadQueue())
743     Вызывает AddPackageName(PackageData->GetPackageName())
745   Перебор — for (FPackageData* PackageData : PackageDatas->GetSaveQueue())
747     Вызывает AddPackageName(PackageData->GetPackageName())
749   Перебор — for (FPackageData* PackageData : PackageDatas->GetSaveStalledSet())
751     Вызывает AddPackageName(PackageData->GetPackageName())
754   Объявляет — TArray<FName> Dependencies;
755   Цикл с условием — while (!Queue.IsEmpty())
757     Объявляет — FName PackageName = Queue.Pop();
758     Вызывает Dependencies.Reset()
759     Вызывает AssetRegistry->GetDependencies(PackageName, Dependencies, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Hard)
761     Перебор — for (FName DependencyName : Dependencies)
763       Вызывает AddPackageName(DependencyName)
764     Операция — ;
767   Объявляет — TSet<UPackage*> GCKeepPackagesSet;
768   Вызывает GCKeepPackagesSet.Append(GCKeepPackages)
769   Перебор — for (FName PackageName : Visited)
771     Объявляет — UPackage* Package = FindPackage(nullptr, *WriteToString<256>(PackageName));
772     Если (Package)
774       Объявляет — bool bAlreadyInSet;
775       Вызывает GCKeepPackagesSet.Add(Package, &bAlreadyInSet)
776       Если (!bAlreadyInSet)
778         Вызывает GCKeepPackages.Add(Package)
779         Объявляет — FPackageData* PackageData = PackageDatas->FindPackageDataByPackageName(Package->GetFName());
780         Если (PackageData)
782           Вызывает GCKeepPackageDatas.Add(PackageData)
787   Вызывает ExpectedFreedPackageNames.Empty(PackageTracker->NumLoadedPackages())
788   Вызывает PackageTracker->ForEachLoadedPackage( [this, &GCKeepPackagesSet](UPackage* Package) { if (!GCKeepPackagesSet.Contains(Package)) { ExpectedFreedPackageNames.Add(Package->GetFName()); } })
799 Объявляет — TArray<UObject*> ObjectsWithOuter;
800 Перебор — for (UPackage* Package : GCKeepPackages)
802   Вызывает GCKeepObjects.Add(Package)
804 Перебор — for (FPackageData* PackageData : GCKeepPackageDatas)
806   Вызывает PackageData->SetKeepReferencedDuringGC(true)
811 Вызывает ConstructSoftGCPackageToObjectList(this->SoftGCPackageToObjectListBuffer)
817 Вызывает PackageTracker->SetCollectingGarbage(true)
```

<a id="sym-1119603"></a>

## UCookOnTheFlyServer::PreGarbageCollect::__anon7e4742420402

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 642 · function

```
UCookOnTheFlyServer::PreGarbageCollect::__anon7e4742420402(const FPackageData* PackageData)
```

Лямбда AST · строки 642–644

```
641 Захват лямбды — []
643 Вызывает check(PackageData->IsInStateProperty(EPackageStateProperty::Saving) || !PackageData->HasReferencedObjects())
```

<a id="sym-1119604"></a>

## UCookOnTheFlyServer::PreGarbageCollect::__anon7e4742420502

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 655 · function

```
UCookOnTheFlyServer::PreGarbageCollect::__anon7e4742420502(FPackageData* PackageData)
```

Лямбда AST · строки 655–679

```
654 Захват лямбды — [this, &GCKeepPackages, &GCKeepPackageDatas]
656 Объявляет — TRefCountPtr<FGenerationHelper> GenerationHelper = PackageData->GetGenerationHelper();
657 Если (!GenerationHelper)
659   Записывает в GenerationHelper значение PackageData->GetParentGenerationHelper()
661 Если (GenerationHelper)
663   Объявляет — bool bShouldDemote;
664   Вызывает GenerationHelper->PreGarbageCollect(GenerationHelper, *PackageData, GCKeepObjects, GCKeepPackages, GCKeepPackageDatas, bShouldDemote)
666   Если (bShouldDemote && PackageData->IsInStateProperty(EPackageStateProperty::Saving))
670     Вызывает ReleaseCookedPlatformData(*PackageData, UE::Cook::EStateChangeReason::GeneratorPreGarbageCollected, EPackageState::Request)
674 Если (PackageData->GetIsCookLast() && PackageData->IsInStateProperty(EPackageStateProperty::Saving))
676   Вызывает GCKeepPackages.Add(PackageData->GetPackage())
677   Вызывает GCKeepPackageDatas.Add(PackageData)
```

<a id="sym-1119605"></a>

## UCookOnTheFlyServer::PreGarbageCollect::__anon7e4742420602

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 688 · function

```
UCookOnTheFlyServer::PreGarbageCollect::__anon7e4742420602(const FPendingCookedPlatformData& PendingData)
```

Лямбда AST · строки 688–696

```
687 Захват лямбды — [&UniquePendingPackages]
689 Если (UObject* Object = PendingData.Object.Get())
691   Если (UPackage* Package = Object->GetPackage())
693     Вызывает UniquePendingPackages.Add(&PendingData.PackageData, Package)
```

<a id="sym-1119606"></a>

## UCookOnTheFlyServer::PreGarbageCollect::__anon7e4742420702

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 709 · function

```
UCookOnTheFlyServer::PreGarbageCollect::__anon7e4742420702(UE::Cook::FPendingCookedPlatformData& Pending)
```

Лямбда AST · строки 709–716

```
708 Захват лямбды — [this]
710 Если (!Pending.PollIsComplete())
712   Объявляет — UObject* Object = Pending.Object.Get();
713   Вызывает check(Object)
714   Вызывает GCKeepObjects.Add(Object)
```

<a id="sym-1119607"></a>

## UCookOnTheFlyServer::PreGarbageCollect::__anon7e4742420802

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 725 · function

```
UCookOnTheFlyServer::PreGarbageCollect::__anon7e4742420802(FName PackageName)
```

Лямбда AST · строки 725–732

```
724 Захват лямбды — [&Visited, &Queue]
726 Объявляет — bool bAlreadyExists;
727 Вызывает Visited.Add(PackageName, &bAlreadyExists)
728 Если (!bAlreadyExists)
730   Вызывает Queue.Add(PackageName)
```

<a id="sym-1119608"></a>

## UCookOnTheFlyServer::PreGarbageCollect::__anon7e4742420902

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 790 · function

```
UCookOnTheFlyServer::PreGarbageCollect::__anon7e4742420902(UPackage* Package)
```

Лямбда AST · строки 790–795

```
789 Захват лямбды — [this, &GCKeepPackagesSet]
791 Если (!GCKeepPackagesSet.Contains(Package))
793   Вызывает ExpectedFreedPackageNames.Add(Package->GetFName())
```

<a id="sym-1119609"></a>

## UCookOnTheFlyServer::CookerAddReferencedObjects

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 820 · function

```
void UCookOnTheFlyServer::CookerAddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 820–826

```
822 Объявляет — using namespace UE::Cook;
825 Вызывает Collector.AddReferencedObjects(GCKeepObjects)
```

<a id="sym-1119610"></a>

## UCookOnTheFlyServer::PostGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 828 · function

```
void UCookOnTheFlyServer::PostGarbageCollect()
```

AST · строки 828–983

```
830 Объявляет — using namespace UE::Cook;
832 Вызывает PackageTracker->SetCollectingGarbage(false)
834 Вызывает NumObjectsHistory.AddInstance(GUObjectArray.GetObjectArrayNumMinusAvailable())
835 Вызывает NumPackagesHistory.AddInstance(PackageTracker->NumLoadedPackages())
836 Вызывает VirtualMemoryHistory.AddInstance(FPlatformMemory::GetStats().UsedVirtual)
838 Объявляет — TSet<UObject*> SaveQueueObjectsThatStillExist;
841 Вызывает check(!SavingPackageData || SavingPackageData->GetPackage() != nullptr)
858 Объявляет — TArray<FPackageData*> Demotes;
859 Объявляет — auto UpdateSavingPackageAfterGarbageCollect = [&Demotes, &SaveQueueObjectsThatStillExist](FPackageData* PackageData) { bool bOutDemote; PackageData->UpdateSaveAfterGarbageCollect(bOutDemote); if (bOutDemote) { Demotes.Add(PackageData); } else { // Mark that the objects for this package should be kept in CachedCookedPlatformData records for (FCachedObjectInOuter& CachedObjectInOuter : PackageData->GetCachedObjectsInOuter()) { UObject* Object = CachedObjectInOuter.Object.Get(); if (Object) { SaveQueueObjectsThatStillExist.Add(Object); } } } };
881 Перебор — for (FPackageData* PackageData : PackageDatas->GetSaveQueue())
883   Вызывает UpdateSavingPackageAfterGarbageCollect(PackageData)
885 Перебор — for (FPackageData* PackageData : PackageDatas->GetSaveStalledSet())
887   Вызывает UpdateSavingPackageAfterGarbageCollect(PackageData)
889 Перебор — for (FPackageData* PackageData : Demotes)
891   Вызывает FGenerationHelper::ValidateSaveStalledState(*this, *PackageData, TEXT("PostGarbageCollect"))
893   Выбор ветви — switch (PackageData->GetState())
895     Ветка EPackageState::SaveActive
896       Вызывает PackageData->SendToState(EPackageState::Request, ESendFlags::QueueRemove, EStateChangeReason::GarbageCollected)
897       Если (PackageData->GetIsCookLast())
900         Вызывает PackageData->SetUrgency(EUrgency::Blocking, ESendFlags::QueueNone)
902       Вызывает PackageDatas->GetRequestQueue().AddRequest(PackageData, /* bForceUrgent */ true)
903       Выходит из ближайшего цикла или switch — break;
904     Ветка EPackageState::SaveStalledAssignedToWorker
905       Вызывает PackageData->SendToState(EPackageState::AssignedToWorker, ESendFlags::QueueAddAndRemove, EStateChangeReason::GarbageCollected)
906       Выходит из ближайшего цикла или switch — break;
907     Ветка EPackageState::SaveStalledRetracted
908       Вызывает DemoteToIdle(*PackageData, ESendFlags::QueueAddAndRemove, ESuppressCookReason::RetractedByCookDirector)
909       Выходит из ближайшего цикла или switch — break;
910     Ветка default
911       Вызывает checkf(false, TEXT("State %s not handled in a demoted package."), LexToString(PackageData->GetState()))
912       Выходит из ближайшего цикла или switch — break;
917 Вызывает PackageDatas->ForEachPendingCookedPlatformData( [&SaveQueueObjectsThatStillExist](FPendingCookedPlatformData& CookedPlatformData) { UObject* Object = CookedPlatformData.Object.Get(); if (Object) { SaveQueueObjectsThatStillExist.Add(Object); } else { CookedPlatformData.Release(); } })
932 Вызывает PackageDatas->CachedCookedPlatformDataObjectsPostGarbageCollect(SaveQueueObjectsThatStillExist)
934 Вызывает PackageDatas->LockAndEnumeratePackageDatas([this](FPackageData* PackageData) { if (TRefCountPtr<FGenerationHelper> GenerationHelper = PackageData->GetGenerationHelper()) { GenerationHelper->PostGarbageCollect(GenerationHelper, *GCDiagnosticContext); } })
943 Вызывает PackageDatas->LockAndEnumeratePackageDatas([](FPackageData* PackageData) { // Mark that the PackageData no longer needs to be keepreferenced. // This can only be done after all GenerationHelper->PostGarbageCollect have been called. PackageData->SetKeepReferencedDuringGC(false); // Reset the completion flags for FPreloadPackage, since the UPackage might be no longer loaded. TRefCountPtr<FPackagePreloader> Preloader = PackageData->GetPackagePreloader(); if (Preloader) { Preloader->PostGarbageCollect(); } // Free memory used by GetLoadDependencies for packages that have been garbage collected. // To avoid the expense of calling FindPackage on every package, only do this for packages that // are no longer in progress but still have loaddependencies. // We can not free LoadDependencies for PackageDatas that still have their package loaded, because // the package might need to be saved later for an additional platform, and we cannot correctly recreate the // package's LoadDependencies until after the package is garbagecollected and reexecutes Load. if (PackageData->GetLoadDependencies() && !PackageData->IsInProgress()) { if (!FindPackage(nullptr, *WriteToString<256>(PackageData->GetPackageName()))) { PackageData->ClearLoadDependencies(); } } })
973 Если (!bSaveGCDataForEvaluation)
975   Вызывает ClearGCData()
978 Записывает в CookedPackageCountSinceLastGC значение 0
982 Записывает в bShaderCompilerWasActiveOnPreviousBusyReport значение true
```

<a id="sym-1119611"></a>

## UCookOnTheFlyServer::PostGarbageCollect::__anon7e4742420a02

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 861 · function

```
UCookOnTheFlyServer::PostGarbageCollect::__anon7e4742420a02(FPackageData* PackageData)
```

Лямбда AST · строки 861–880

```
860 Захват лямбды — [&Demotes, &SaveQueueObjectsThatStillExist]
862 Объявляет — bool bOutDemote;
863 Вызывает PackageData->UpdateSaveAfterGarbageCollect(bOutDemote)
864 Если (bOutDemote)
866   Вызывает Demotes.Add(PackageData)
868 Иначе
871   Перебор — for (FCachedObjectInOuter& CachedObjectInOuter : PackageData->GetCachedObjectsInOuter())
873     Объявляет — UObject* Object = CachedObjectInOuter.Object.Get();
874     Если (Object)
876       Вызывает SaveQueueObjectsThatStillExist.Add(Object)
```

<a id="sym-1119612"></a>

## UCookOnTheFlyServer::PostGarbageCollect::__anon7e4742420b02

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 919 · function

```
UCookOnTheFlyServer::PostGarbageCollect::__anon7e4742420b02(FPendingCookedPlatformData& CookedPlatformData)
```

Лямбда AST · строки 919–929

```
918 Захват лямбды — [&SaveQueueObjectsThatStillExist]
920 Объявляет — UObject* Object = CookedPlatformData.Object.Get();
921 Если (Object)
923   Вызывает SaveQueueObjectsThatStillExist.Add(Object)
925 Иначе
927   Вызывает CookedPlatformData.Release()
```

<a id="sym-1119613"></a>

## UCookOnTheFlyServer::PostGarbageCollect::__anon7e4742420c02

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 935 · function

```
UCookOnTheFlyServer::PostGarbageCollect::__anon7e4742420c02(FPackageData* PackageData)
```

Лямбда AST · строки 935–940

```
934 Захват лямбды — [this]
936 Если (TRefCountPtr<FGenerationHelper> GenerationHelper = PackageData->GetGenerationHelper())
938   Вызывает GenerationHelper->PostGarbageCollect(GenerationHelper, *GCDiagnosticContext)
```

<a id="sym-1119614"></a>

## UCookOnTheFlyServer::PostGarbageCollect::__anon7e4742420d02

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 944 · function

```
UCookOnTheFlyServer::PostGarbageCollect::__anon7e4742420d02(FPackageData* PackageData)
```

Лямбда AST · строки 944–969

```
943 Захват лямбды — []
947 Вызывает PackageData->SetKeepReferencedDuringGC(false)
950 Объявляет — TRefCountPtr<FPackagePreloader> Preloader = PackageData->GetPackagePreloader();
951 Если (Preloader)
953   Вызывает Preloader->PostGarbageCollect()
962 Если (PackageData->GetLoadDependencies() && !PackageData->IsInProgress())
964   Если (!FindPackage(nullptr, *WriteToString<256>(PackageData->GetPackageName())))
966     Вызывает PackageData->ClearLoadDependencies()
```

<a id="sym-1119615"></a>

## UCookOnTheFlyServer::ClearGCData

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 985 · function

```
void UCookOnTheFlyServer::ClearGCData()
```

AST · строки 985–990

```
987 Вызывает GCKeepObjects.Empty()
988 Вызывает UPackage::SoftGCPackageToObjectList.Empty()
989 Вызывает SoftGCPackageToObjectListBuffer.Empty()
```

<a id="sym-1119616"></a>

## UCookOnTheFlyServer::NeedsDiagnosticSecondGC

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 992 · function

```
bool UCookOnTheFlyServer::NeedsDiagnosticSecondGC() const
```

Возвращает результат GCDiagnosticContext->NeedsDiagnosticSecondGC без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 992–995

```
994 Возвращает GCDiagnosticContext->NeedsDiagnosticSecondGC()
```

<a id="sym-1119617"></a>

## UCookOnTheFlyServer::OnCookerStartCollectGarbage

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 997 · function

```
void UCookOnTheFlyServer::OnCookerStartCollectGarbage(uint32 & ResultFlagsFromTick)
```

Передаёт управление GCDiagnosticContext->OnCookerStartCollectGarbage с аргументами *this, ResultFlagsFromTick. Сам вызов записан как отдельная инструкция.

AST · строки 997–1000

```
999 Вызывает GCDiagnosticContext->OnCookerStartCollectGarbage(*this, ResultFlagsFromTick)
```

<a id="sym-1119618"></a>

## UCookOnTheFlyServer::OnCookerEndCollectGarbage

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 1002 · function

```
void UCookOnTheFlyServer::OnCookerEndCollectGarbage(uint32 & ResultFlagsFromTick)
```

Передаёт управление GCDiagnosticContext->OnCookerEndCollectGarbage с аргументами *this, ResultFlagsFromTick. Сам вызов записан как отдельная инструкция.

AST · строки 1002–1005

```
1004 Вызывает GCDiagnosticContext->OnCookerEndCollectGarbage(*this, ResultFlagsFromTick)
```

<a id="sym-1119619"></a>

## UCookOnTheFlyServer::NumLoadedPackages

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 1007 · function

```
int32 UCookOnTheFlyServer::NumLoadedPackages() const
```

Возвращает результат PackageTracker->NumLoadedPackages без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1007–1010

```
1009 Возвращает PackageTracker->NumLoadedPackages()
```

<a id="sym-1119620"></a>

## UCookOnTheFlyServer::EvaluateGarbageCollectionResults

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 1012 · function

```
void UCookOnTheFlyServer::EvaluateGarbageCollectionResults(bool bWasDueToOOM,bool bWasPartialGC,uint32 ResultFlags,int32 NumObjectsBeforeGC,const FPlatformMemoryStats & MemStatsBeforeGC,int32 NumPackagesBeforeGC,const FGenericMemoryStats & AllocatorStatsBeforeGC,int32 NumObjectsAfterGC,const FPlatformMemoryStats & MemStatsAfterGC,int32 NumPackagesAfterGC,const FGenericMemoryStats & AllocatorStatsAfterGC,float GCDurationSeconds)
```

AST с фрагментами · строки 1012–1326

```
1019 Объявляет — using namespace UE::Cook;
1021 Операция — ON_SCOPE_EXIT { ExpectedFreedPackageNames.Empty()
1024 Вызывает GCDiagnosticContext->OnEvaluateResultsComplete()
```

<a id="sym-1119621"></a>

## UCookOnTheFlyServer::EvaluateGarbageCollectionResults::__anon7e4742420e02

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 1087 · function

```
UCookOnTheFlyServer::EvaluateGarbageCollectionResults::__anon7e4742420e02()
```

Лямбда AST с фрагментами · строки 1087–1143

```
1086 Захват лямбды — []
1088 Объявляет — EDisplayLevel LevelGCFailLocal;
1089 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
1090   Если (FLowLevelMemTracker::Get().IsEnabled())
1092     Записывает в LevelGCOther значение EDisplayLevel::FullWithDiagnostics
1093     Записывает в LevelGCSuccess значение EDisplayLevel::FullWithDiagnostics
1094     Записывает в LevelGCFailLocal значение EDisplayLevel::FullWithDiagnostics
1096   Фрагмент с неоднозначным синтаксисом — else
1099 Записывает в LevelGCOther значение EDisplayLevel::None
1100 Записывает в LevelGCSuccess значение EDisplayLevel::Simple
1101 Записывает в LevelGCFailLocal значение EDisplayLevel::Full
1104 Объявляет — auto TryParseDisplayLevel = [](const TCHAR* FlagPattern, EDisplayLevel& OutLevel) { FString Text; bool bParsedValue = FParse::Value(FCommandLine::Get(), *FString::Printf(TEXT("-%s="), FlagPattern), Text); if (!bParsedValue && FParse::Param(FCommandLine::Get(), FlagPattern)) { Text = TEXT("Full"); } if (Text.IsEmpty()) { return false; } for (const auto& Pair : std::initializer_list<TPair<EDisplayLevel, const ANSICHAR*>> { { EDisplayLevel::None, "None" }, { EDisplayLevel::Simple, "Simple" }, { EDisplayLevel::FullWithDiagnostics, "Full" } }) { if (Text == Pair.Value) { OutLevel = Pair.Key; return true; } } UE_LOGF(LogCook, Error, "Invalid commandline %ls argument for -%ls=%ls. Valid values are { None, Simple, Full }.", *Text, FlagPattern, *Text); return false; };
1132 Объявляет — EDisplayLevel LevelAll;
1133 Если (TryParseDisplayLevel(TEXT("CookMemoryAnalysis"), LevelAll))
1135   Записывает в LevelGCOther значение LevelAll
1136   Записывает в LevelGCSuccess значение LevelAll
1137   Записывает в LevelGCFailLocal значение LevelAll
1139 Вызывает TryParseDisplayLevel(TEXT("CookMemoryAnalysis.GCOther"), LevelGCOther)
1140 Вызывает TryParseDisplayLevel(TEXT("CookMemoryAnalysis.GCSuccess"), LevelGCSuccess)
1141 Вызывает TryParseDisplayLevel(TEXT("CookMemoryAnalysis.GCFail"), LevelGCFailLocal)
1142 Возвращает LevelGCFailLocal
```

<a id="sym-1119622"></a>

## UCookOnTheFlyServer::EvaluateGarbageCollectionResults::__anon7e4742420e02::__anon7e4742420f02

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 1105 · function

```
UCookOnTheFlyServer::EvaluateGarbageCollectionResults::__anon7e4742420e02::__anon7e4742420f02(const TCHAR* FlagPattern, EDisplayLevel& OutLevel)
```

Лямбда AST · строки 1105–1130

```
1104 Захват лямбды — []
1106 Объявляет — FString Text;
1107 Объявляет — bool bParsedValue = FParse::Value(FCommandLine::Get(), *FString::Printf(TEXT("-%s="), FlagPattern), Text);
1108 Если (!bParsedValue && FParse::Param(FCommandLine::Get(), FlagPattern))
1110   Записывает в Text значение TEXT("Full")
1112 Если (Text.IsEmpty())
1114   Возвращает false
1116 Перебор — for (const auto& Pair : std::initializer_list<TPair<EDisplayLevel, const ANSICHAR*>> { { EDisplayLevel::None, "None" }, { EDisplayLevel::Simple, "Simple" }, { EDisplayLevel::FullWithDiagnostics, "Full" } })
1121   Если (Text == Pair.Value)
1123     Записывает в OutLevel значение Pair.Key
1124     Возвращает true
1127 Вызывает UE_LOGF(LogCook, Error, "Invalid commandline %ls argument for -%ls=%ls. Valid values are { None, Simple, Full }.", *Text, FlagPattern, *Text)
1129 Возвращает false
```

<a id="sym-1119623"></a>

## UCookOnTheFlyServer::EvaluateGarbageCollectionResults::__anon7e4742421002

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 1262 · function

```
UCookOnTheFlyServer::EvaluateGarbageCollectionResults::__anon7e4742421002(const FGenericMemoryStats& AllocatorStats)
```

Лямбда AST · строки 1262–1269

```
1261 Захват лямбды — []
1263 Объявляет — TStringBuilder<256> Writer;
1264 Перебор — for (const TPair<FStringView, SIZE_T>& Item : AllocatorStats)
1266   Операция — Writer << TEXT("\n\t\tItem ") << Item.Key << TEXT(" ") << (uint64)Item.Value
1268 Возвращает FString(*Writer)
```

<a id="sym-1119624"></a>

## UCookOnTheFlyServer::EvaluateGarbageCollectionResults::__anon7e4742421102

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.cpp, строка 1313 · function

```
UCookOnTheFlyServer::EvaluateGarbageCollectionResults::__anon7e4742421102(UPackage* Package)
```

Лямбда AST · строки 1313–1318

```
1312 Захват лямбды — [this, &PackagesReferencedOutsideOfCooker]
1314 Если (ExpectedFreedPackageNames.Contains(Package->GetFName()))
1316   Вызывает PackagesReferencedOutsideOfCooker.Add(Package)
```

<a id="sym-1119625"></a>

## UE::Cook::FCookGCDiagnosticContext::~FCookGCDiagnosticContext

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.h, строка 25 · prototype

```
UE::Cook::FCookGCDiagnosticContext::~FCookGCDiagnosticContext()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119581)

<a id="sym-1119626"></a>

## UE::Cook::FCookGCDiagnosticContext::NeedsDiagnosticSecondGC

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.h, строка 27 · prototype

```
bool UE::Cook::FCookGCDiagnosticContext::NeedsDiagnosticSecondGC() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119582)

<a id="sym-1119627"></a>

## UE::Cook::FCookGCDiagnosticContext::CurrentGCHasHistory

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.h, строка 28 · prototype

```
bool UE::Cook::FCookGCDiagnosticContext::CurrentGCHasHistory() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119583)

<a id="sym-1119628"></a>

## UE::Cook::FCookGCDiagnosticContext::TryRequestGCWithHistory

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.h, строка 35 · prototype

```
bool UE::Cook::FCookGCDiagnosticContext::TryRequestGCWithHistory()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119584)

Комментарий исходника

```
Add a request to reexecute the current GC after all of the PostGarbageCollect calls run and
control returns back to the caller of CollectGarbage, and with history turned on.
Returns false if not currently in post-GC, or the garbage collect that just ran already had history.
```

<a id="sym-1119629"></a>

## UE::Cook::FCookGCDiagnosticContext::TryRequestFullGC

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.h, строка 41 · prototype

```
bool UE::Cook::FCookGCDiagnosticContext::TryRequestFullGC()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119585)

Комментарий исходника

```
Add a request to reexecute the current GC after all of the PostGarbageCollect calls run and
control returns back to the caller of CollectGarbage, and with soft GC turned off.
Returns false if not currently in post-GC, or the garbage collect that just ran already was a full GC.
```

<a id="sym-1119630"></a>

## UE::Cook::FCookGCDiagnosticContext::OnCookerStartCollectGarbage

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.h, строка 43 · prototype

```
void UE::Cook::FCookGCDiagnosticContext::OnCookerStartCollectGarbage(UCookOnTheFlyServer & COTFS,uint32 & ResultFlagsFromTick)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119586)

<a id="sym-1119631"></a>

## UE::Cook::FCookGCDiagnosticContext::OnCookerEndCollectGarbage

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.h, строка 44 · prototype

```
void UE::Cook::FCookGCDiagnosticContext::OnCookerEndCollectGarbage(UCookOnTheFlyServer & COTFS,uint32 & ResultFlagsFromTick)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119587)

<a id="sym-1119632"></a>

## UE::Cook::FCookGCDiagnosticContext::OnEvaluateResultsComplete

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.h, строка 45 · prototype

```
void UE::Cook::FCookGCDiagnosticContext::OnEvaluateResultsComplete()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119588)

<a id="sym-1119633"></a>

## UE::Cook::FCookGCDiagnosticContext::SetGCWithHistoryRequested

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.h, строка 48 · prototype

```
void UE::Cook::FCookGCDiagnosticContext::SetGCWithHistoryRequested(bool bValue)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119589)

<a id="sym-1119634"></a>

## UE::Cook::FSoftGCHistory::AddDurationMeasurement

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.h, строка 63 · prototype

```
void UE::Cook::FSoftGCHistory::AddDurationMeasurement(float DurationSeconds)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119590)

<a id="sym-1119635"></a>

## UE::Cook::FSoftGCHistory::IsTriggeringWithinBudget

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.h, строка 64 · prototype

```
bool UE::Cook::FSoftGCHistory::IsTriggeringWithinBudget(UCookOnTheFlyServer & COTFS,double CurrentTimeSeconds,FString * OutDiagnostics)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119591)

<a id="sym-1119636"></a>

## UE::Cook::FScopeFindCookReferences::FScopeFindCookReferences

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.h, строка 75 · prototype

```
UE::Cook::FScopeFindCookReferences::FScopeFindCookReferences(UCookOnTheFlyServer & InCOTFS)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119579)

<a id="sym-1119637"></a>

## UE::Cook::FScopeFindCookReferences::~FScopeFindCookReferences

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.h, строка 76 · prototype

```
UE::Cook::FScopeFindCookReferences::~FScopeFindCookReferences()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119580)

<a id="sym-1119638"></a>

## UE::Cook::ConstructSoftGCPackageToObjectList

Source/Editor/UnrealEd/Private/Cooker/CookGarbageCollect.h, строка 88 · prototype

```
void UE::Cook::ConstructSoftGCPackageToObjectList(TArray<UObject * > & PackageToObjectListBuffer)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119592)

Комментарий исходника

```
For every package in memory, add a list of all of its public UObjects into the map
used in garbage collection: UPackage::SoftGCPackageToObjectList. This will cause all of
its public objects to be referenced if the UPackage is referenced.
```

<a id="sym-1119639"></a>

## ICookPackageSplitter::FPopulateContext::FPopulateContext

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 29 · function

```
ICookPackageSplitter::FPopulateContext::FPopulateContext(UE::Cook::CookPackageSplitter::FPopulateContextData & InData)
```

Границы Ctags · строки 29–32

```
31 Пустое тело функции.
```

<a id="sym-1119640"></a>

## ICookPackageSplitter::FPopulateContext::GetOwnerPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 34 · function

```
UPackage * ICookPackageSplitter::FPopulateContext::GetOwnerPackage() const
```

Границы Ctags · строки 34–37

```
36 Возвращает Data.OwnerPackage
```

<a id="sym-1119641"></a>

## ICookPackageSplitter::FPopulateContext::GetOwnerObject

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 39 · function

```
UObject * ICookPackageSplitter::FPopulateContext::GetOwnerObject() const
```

Границы Ctags · строки 39–42

```
41 Возвращает Data.OwnerObject
```

<a id="sym-1119642"></a>

## ICookPackageSplitter::FPopulateContext::GetGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 44 · function

```
TConstArrayView<ICookPackageSplitter::FGeneratedPackageForPopulate> & ICookPackageSplitter::FPopulateContext::GetGeneratedPackages()
```

Границы Ctags · строки 44–47

```
46 Возвращает Data.GeneratedPackages
```

<a id="sym-1119643"></a>

## ICookPackageSplitter::FPopulateContext::IsCalledOnGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 49 · function

```
bool ICookPackageSplitter::FPopulateContext::IsCalledOnGenerator() const
```

Результат определяет оператор == для левого операнда Data.TargetGeneratedPackage и правого операнда nullptr.

Границы Ctags · строки 49–52

```
51 Возвращает Data.TargetGeneratedPackage == nullptr
```

<a id="sym-1119644"></a>

## ICookPackageSplitter::FPopulateContext::GetTargetPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 54 · function

```
UPackage * ICookPackageSplitter::FPopulateContext::GetTargetPackage() const
```

Выбирает возвращаемое выражение по условию Data.TargetGeneratedPackage. При истинном условии вычисляется Data.TargetGeneratedPackage->Package, при ложном — Data.OwnerPackage.

Границы Ctags · строки 54–57

```
56 Возвращает Data.TargetGeneratedPackage ? Data.TargetGeneratedPackage->Package : Data.OwnerPackage
```

<a id="sym-1119645"></a>

## ICookPackageSplitter::FPopulateContext::GetTargetGeneratedPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 59 · function

```
const ICookPackageSplitter::FGeneratedPackageForPopulate * ICookPackageSplitter::FPopulateContext::GetTargetGeneratedPackage() const
```

Границы Ctags · строки 59–62

```
61 Возвращает Data.TargetGeneratedPackage
```

<a id="sym-1119646"></a>

## ICookPackageSplitter::FPopulateContext::ReportObjectToMove

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 64 · function

```
void ICookPackageSplitter::FPopulateContext::ReportObjectToMove(UObject * Object)
```

Передаёт управление Data.ObjectsToMove.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 64–67

```
66 Вызывает Data.ObjectsToMove.Add(Object)
```

<a id="sym-1119647"></a>

## ICookPackageSplitter::FPopulateContext::ReportObjectsToMove

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 69 · function

```
void ICookPackageSplitter::FPopulateContext::ReportObjectsToMove(TConstArrayView<UObject * > Objects)
```

Передаёт управление Data.ObjectsToMove.Append с аргументами Objects. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 69–72

```
71 Вызывает Data.ObjectsToMove.Append(Objects)
```

<a id="sym-1119648"></a>

## ICookPackageSplitter::FPopulateContext::ReportKeepReferencedPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 74 · function

```
void ICookPackageSplitter::FPopulateContext::ReportKeepReferencedPackage(UPackage * Package)
```

Передаёт управление Data.KeepReferencedPackages.Add с аргументами Package. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 74–77

```
76 Вызывает Data.KeepReferencedPackages.Add(Package)
```

<a id="sym-1119649"></a>

## ICookPackageSplitter::FPopulateContext::ReportKeepReferencedPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 79 · function

```
void ICookPackageSplitter::FPopulateContext::ReportKeepReferencedPackages(TConstArrayView<UPackage * > Packages)
```

Передаёт управление Data.KeepReferencedPackages.Append с аргументами Packages. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 79–82

```
81 Вызывает Data.KeepReferencedPackages.Append(Packages)
```

<a id="sym-1119650"></a>

## ICookPackageSplitter::FPopulateContext::ReportSaveDependency

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 84 · function

```
void ICookPackageSplitter::FPopulateContext::ReportSaveDependency(UE::Cook::FCookDependency CookDependency)
```

Границы Ctags · строки 84–87

```
86 Вызывает Data.BuildResultDependencies.Add(UE::Cook::BuildResult::NAME_Save, MoveTemp(CookDependency))
```

<a id="sym-1119651"></a>

## ICookPackageSplitter::PopulateGeneratorPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 89 · function

```
bool ICookPackageSplitter::PopulateGeneratorPackage(UPackage * OwnerPackage,UObject * OwnerObject,const TArray<ICookPackageSplitter::FGeneratedPackageForPopulate> & GeneratedPackages,TArray<UObject * > & OutObjectsToMove,TArray<UPackage * > & OutKeepReferencedPackages)
```

AST · строки 89–97

```
93 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
94 Записывает в bDeprecatedVirtualCalledAsExpected значение true
95 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
96 Возвращает true
```

<a id="sym-1119652"></a>

## ICookPackageSplitter::PreSaveGeneratorPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 99 · function

```
bool ICookPackageSplitter::PreSaveGeneratorPackage(UPackage * OwnerPackage,UObject * OwnerObject,const TArray<FGeneratedPackageForPopulate> & PlaceholderPackages,TArray<UPackage * > & OutKeepReferencedPackages)
```

AST · строки 99–106

```
102 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
103 Записывает в bDeprecatedVirtualCalledAsExpected значение true
104 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
105 Возвращает true
```

<a id="sym-1119653"></a>

## ICookPackageSplitter::PostSaveGeneratorPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 108 · function

```
void ICookPackageSplitter::PostSaveGeneratorPackage(UPackage * OwnerPackage,UObject * OwnerObject)
```

AST · строки 108–113

```
110 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
111 Записывает в bDeprecatedVirtualCalledAsExpected значение true
112 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1119654"></a>

## ICookPackageSplitter::PopulateGeneratedPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 115 · function

```
bool ICookPackageSplitter::PopulateGeneratedPackage(UPackage * OwnerPackage,UObject * OwnerObject,const FGeneratedPackageForPopulate & GeneratedPackage,TArray<UObject * > & OutObjectsToMove,TArray<UPackage * > & OutKeepReferencedPackages)
```

AST · строки 115–123

```
119 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
120 Записывает в bDeprecatedVirtualCalledAsExpected значение true
121 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
122 Возвращает true
```

<a id="sym-1119655"></a>

## ICookPackageSplitter::PreSaveGeneratedPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 125 · function

```
bool ICookPackageSplitter::PreSaveGeneratedPackage(UPackage * OwnerPackage,UObject * OwnerObject,const FGeneratedPackageForPopulate & GeneratedPackage,TArray<UPackage * > & OutKeepReferencedPackages)
```

AST · строки 125–132

```
128 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
129 Записывает в bDeprecatedVirtualCalledAsExpected значение true
130 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
131 Возвращает true
```

<a id="sym-1119656"></a>

## ICookPackageSplitter::PostSaveGeneratedPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 134 · function

```
void ICookPackageSplitter::PostSaveGeneratedPackage(UPackage * OwnerPackage,UObject * OwnerObject,const FGeneratedPackageForPopulate & GeneratedPackage)
```

AST · строки 134–140

```
137 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
138 Записывает в bDeprecatedVirtualCalledAsExpected значение true
139 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1119657"></a>

## ICookPackageSplitter::WarnIfDeprecatedVirtualNotCalled

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 142 · function

```
void ICookPackageSplitter::WarnIfDeprecatedVirtualNotCalled(const TCHAR * FunctionName)
```

AST · строки 142–153

```
144 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
145 Если (!bDeprecatedVirtualCalledAsExpected)
147   Вызывает UE_LOGF(LogCook, Warning, "ICookPackageSplitter::%ls has been deprecated. Implement version that takes FPopulateContext instead.", FunctionName)
151 Записывает в bDeprecatedVirtualCalledAsExpected значение false
152 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1119658"></a>

## UE::Cook::FGenerationHelper::FGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 161 · function

```
UE::Cook::FGenerationHelper::FGenerationHelper(FPackageData & InOwner)
```

AST · строки 161–173

```
162 Инициализирует — : OwnerInfo(*this, InOwner, true /* bInGenerator */)
164 Объявляет — UCookOnTheFlyServer& COTFS = InOwner.GetPackageDatas().GetCookOnTheFlyServer();
165 Объявляет — TConstArrayView<const ITargetPlatform*> TargetPlatforms = COTFS.PlatformManager->GetSessionPlatforms();
166 Вызывает PlatformDatas.Reserve(TargetPlatforms.Num())
167 Вызывает OwnerInfo.PlatformDatas.Reserve(TargetPlatforms.Num())
168 Перебор — for (const ITargetPlatform* TargetPlatform : TargetPlatforms)
170   Вызывает PlatformDatas.Add(TargetPlatform)
171   Вызывает OwnerInfo.PlatformDatas.Add(TargetPlatform)
```

<a id="sym-1119659"></a>

## UE::Cook::FGenerationHelper::~FGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 175 · function

```
UE::Cook::FGenerationHelper::~FGenerationHelper()
```

AST · строки 175–182

```
177 Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: Destructed.", *WriteToString<256>(GetOwner().GetPackageName()))
180 Вызывает NotifyCompletion(ICookPackageSplitter::ETeardown::Complete)
181 Вызывает GetOwner().OnGenerationHelperDestroyed(*this)
```

<a id="sym-1119660"></a>

## UE::Cook::FGenerationHelper::NotifyCompletion

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 184 · function

```
void UE::Cook::FGenerationHelper::NotifyCompletion(ICookPackageSplitter::ETeardown Status)
```

AST · строки 184–191

```
186 Если (IsInitialized() && IsValid() && CookPackageSplitterInstance)
188   Вызывает CookPackageSplitterInstance->Teardown(Status)
189   Вызывает CookPackageSplitterInstance.Reset()
```

<a id="sym-1119661"></a>

## UE::Cook::FGenerationHelper::Initialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 193 · function

```
void UE::Cook::FGenerationHelper::Initialize()
```

AST · строки 193–233

```
195 Если (InitializeStatus != EInitializeStatus::Uninitialized)
197   Завершает вызов без значения
200 Объявляет — FPackageData& OwnerPackageData = GetOwner();
201 Объявляет — FName OwnerPackageName = OwnerPackageData.GetPackageName();
202 Объявляет — UCookOnTheFlyServer& COTFS = OwnerPackageData.GetPackageDatas().GetCookOnTheFlyServer();
203 Объявляет — UPackage* LocalOwnerPackage = FindOrLoadPackage(COTFS, OwnerPackageData);
204 Если (!LocalOwnerPackage)
206   Записывает в InitializeStatus значение EInitializeStatus::Invalid
207   Завершает вызов без значения
210 Объявляет — UObject* LocalSplitDataObject;
211 Объявляет — UE::Cook::Private::FRegisteredCookPackageSplitter* LocalRegisteredSplitterType = nullptr;
212 Объявляет — TUniquePtr<ICookPackageSplitter> LocalSplitter;
219 Объявляет — constexpr bool bCookedPlatformDataIsLoaded = true;
220 Объявляет — bool bNeedWaitForIsLoaded;
222 Вызывает SearchForRegisteredSplitDataObject(COTFS, OwnerPackageName, LocalOwnerPackage, TOptional<TConstArrayView<FCachedObjectInOuter>>(), LocalSplitDataObject, LocalRegisteredSplitterType, LocalSplitter, bCookedPlatformDataIsLoaded, bNeedWaitForIsLoaded)
225 Если (!LocalSplitDataObject || !LocalSplitter)
227   Вызывает check(!bNeedWaitForIsLoaded)
228   Записывает в InitializeStatus значение EInitializeStatus::Invalid
229   Завершает вызов без значения
232 Вызывает Initialize(LocalSplitDataObject, LocalRegisteredSplitterType, MoveTemp(LocalSplitter))
```

<a id="sym-1119662"></a>

## UE::Cook::FGenerationHelper::Initialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 235 · function

```
void UE::Cook::FGenerationHelper::Initialize(const UObject * InSplitDataObject,UE::Cook::Private::FRegisteredCookPackageSplitter * InRegisteredSplitterType,TUniquePtr<ICookPackageSplitter> && InCookPackageSplitterInstance)
```

AST · строки 235–274

```
239 Вызывает check(InSplitDataObject)
240 Если (InitializeStatus != EInitializeStatus::Uninitialized)
242   Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: Redundant initialize ignored.", *WriteToString<256>(GetOwner().GetPackageName()))
246   Завершает вызов без значения
249 Записывает в RegisteredSplitterType значение InRegisteredSplitterType
250 Записывает в CookPackageSplitterInstance значение MoveTemp(InCookPackageSplitterInstance)
251 Записывает в InitializeStatus значение EInitializeStatus::Valid
253 Записывает в SplitDataObject значение InSplitDataObject
254 Записывает в SplitDataObjectName значение FName(FStringView(InSplitDataObject->GetFullName()))
255 Записывает в bUseInternalReferenceToAvoidGarbageCollect значение CookPackageSplitterInstance->UseInternalReferenceToAvoidGarbageCollect()
257 Записывает в bRequiresGeneratorPackageDestructBeforeResplit значение CookPackageSplitterInstance->RequiresGeneratorPackageDestructBeforeResplit()
259 Записывает в DoesGeneratedRequireGeneratorValue значение CookPackageSplitterInstance->DoesGeneratedRequireGenerator()
267 Если (RegisteredSplitterType->RequiresCachedCookedPlatformDataBeforeSplit() && DoesGeneratedRequireGeneratorValue < ICookPackageSplitter::EGeneratedRequiresGenerator::Save)
270   Записывает в DoesGeneratedRequireGeneratorValue значение ICookPackageSplitter::EGeneratedRequiresGenerator::Save
273 Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: Initialized.", *WriteToString<256>(GetOwner().GetPackageName()))
```

<a id="sym-1119663"></a>

## UE::Cook::FGenerationHelper::InitializeAsInvalid

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 276 · function

```
void UE::Cook::FGenerationHelper::InitializeAsInvalid()
```

AST · строки 276–283

```
278 Если (InitializeStatus != EInitializeStatus::Uninitialized)
280   Завершает вызов без значения
282 Записывает в InitializeStatus значение EInitializeStatus::Invalid
```

<a id="sym-1119664"></a>

## UE::Cook::FGenerationHelper::Uninitialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 285 · function

```
void UE::Cook::FGenerationHelper::Uninitialize()
```

AST · строки 285–343

```
287 Если (InitializeStatus != EInitializeStatus::Valid)
289   Завершает вызов без значения
291 Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: Uninitialized.", *WriteToString<256>(GetOwner().GetPackageName()))
296 Вызывает DemoteStalledPackages(OwnerInfo.PackageData->GetPackageDatas().GetCookOnTheFlyServer(), false /* bFromAllSavesCompleted */)
299 Вызывает NotifyCompletion(ICookPackageSplitter::ETeardown::Complete)
300 Вызывает check(!CookPackageSplitterInstance)
302 Записывает в InitializeStatus значение EInitializeStatus::Uninitialized
304 Вызывает OwnerInfo.Uninitialize()
305 Вызывает SplitDataObject.Reset()
306 Записывает в SplitDataObjectName значение NAME_None
307 Записывает в RegisteredSplitterType значение nullptr
309 Перебор — for (FCookGenerationInfo& Info : PackagesToGenerate)
311   Вызывает Info.Uninitialize()
313 Вызывает OwnerPackage.Reset()
314 Вызывает ExternalActorDependencies.Empty()
322 Вызывает check(OwnerObjectsToMove.IsEmpty())
331 Записывает в bReportedManifest значение false
332 Записывает в bSaveGenerator значение true
334 Записывает в bCurrentGCHasKeptGeneratorPackage значение false
335 Записывает в bCurrentGCHasKeptGeneratorKeepPackages значение false
```

<a id="sym-1119665"></a>

## UE::Cook::FGenerationHelper::ModifyNumSaved

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 345 · function

```
void UE::Cook::FGenerationHelper::ModifyNumSaved(const ITargetPlatform * TargetPlatform,int32 Delta)
```

AST · строки 345–356

```
347 Объявляет — FPlatformData& TargetPlatformData = FindCheckedPlatformData(TargetPlatform);
348 Обновляет TargetPlatformData.NumSaved операцией += с Delta
349 Объявляет — int32 NumAllSaved = PackagesToGenerate.Num() + 1;
350 Вызывает check(0 <= TargetPlatformData.NumSaved && TargetPlatformData.NumSaved <= NumAllSaved)
351 Если (TargetPlatformData.NumSaved != NumAllSaved)
353   Завершает вызов без значения
355 Вызывает OnNumSavedUpdated()
```

<a id="sym-1119666"></a>

## UE::Cook::FGenerationHelper::OnNumSavedUpdated

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 358 · function

```
void UE::Cook::FGenerationHelper::OnNumSavedUpdated()
```

AST · строки 358–406

```
360 Если (bDeferEvents || bSentAllSavesCompleted)
362   Завершает вызов без значения
365 Объявляет — int32 NumAllSaved = PackagesToGenerate.Num() + 1;
366 Объявляет — int32 NumSaved = 0;
369 Перебор — for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas)
371   Объявляет — FPlatformData& PlatformData = PlatformPair.Value;
372   Вызывает check(0 <= PlatformData.NumSaved && PlatformData.NumSaved <= NumAllSaved)
373   Если (PlatformData.NumSaved != NumAllSaved)
375     Завершает вызов без значения
377   Записывает в NumSaved значение PlatformData.NumSaved
380 Объявляет — UCookOnTheFlyServer& COTFS = GetOwner().GetPackageDatas().GetCookOnTheFlyServer();
388 Если (!COTFS.CookWorkerClient && !bHasFinishedQueueGeneratedPackages)
390   Завершает вызов без значения
393 Объявляет — FName PackageName = GetOwner().GetPackageName();
394 Записывает в bSentAllSavesCompleted значение true
395 Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: All saves completed (%d/%d).", *WriteToString<256>(PackageName), NumSaved, NumAllSaved)
397 Если (!COTFS.CookWorkerClient)
399   Если (COTFS.CookDirector)
401     Объявляет — FGeneratorEventMessage Message(EGeneratorEvent::AllSavesCompleted, PackageName);
402     Вызывает COTFS.CookDirector->BroadcastMessage(MoveTemp(Message), ECookBroadcastTiming::AfterAssignPackages)
404   Вызывает OnAllSavesCompleted(COTFS)
```

<a id="sym-1119667"></a>

## UE::Cook::FGenerationHelper::FScopeDeferEvents::FScopeDeferEvents

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 408 · function

```
UE::Cook::FGenerationHelper::FScopeDeferEvents::FScopeDeferEvents(const TRefCountPtr<FGenerationHelper> & InGenerationHelper)
```

Границы Ctags · строки 408–414

```
411 Вызывает check(GenerationHelper)
412 Записывает в bOldDeferEvents значение GenerationHelper->bDeferEvents
413 Записывает в GenerationHelper->bDeferEvents значение true
```

<a id="sym-1119668"></a>

## UE::Cook::FGenerationHelper::FScopeDeferEvents::~FScopeDeferEvents

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 416 · function

```
UE::Cook::FGenerationHelper::FScopeDeferEvents::~FScopeDeferEvents()
```

Границы Ctags · строки 416–423

```
418 Записывает в GenerationHelper->bDeferEvents значение bOldDeferEvents
419 Если (!bOldDeferEvents)
421   Вызывает GenerationHelper->OnNumSavedUpdated()
```

<a id="sym-1119669"></a>

## UE::Cook::FGenerationHelper::OnAllSavesCompleted

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 425 · function

```
void UE::Cook::FGenerationHelper::OnAllSavesCompleted(UCookOnTheFlyServer & COTFS)
```

AST · строки 425–434

```
429 Вызывает ClearKeepForCompletedAllSavesMessage()
430 Вызывает ClearKeepForAllSavedOrGC()
433 Вызывает DemoteStalledPackages(COTFS, true /* bFromAllSavesCompleted */)
```

<a id="sym-1119670"></a>

## UE::Cook::FGenerationHelper::DemoteStalledPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 436 · function

```
void UE::Cook::FGenerationHelper::DemoteStalledPackages(UCookOnTheFlyServer & COTFS,bool bFromAllSavesCompleted)
```

AST · строки 436–492

```
441 Объявляет — auto ConditionalDemote = [&COTFS, &bFromAllSavesCompleted, this](FCookGenerationInfo& Info) { if (Info.PackageData->IsStalled()) { FGenerationHelper::ValidateSaveStalledState(COTFS, *Info.PackageData, TEXT("DemoteStalledPackages")); if (Info.PackageData->GetState() == EPackageState::SaveStalledAssignedToWorker) { // If called from OnAllSavesCompleted on the CookDirector, then we should have no stalled packages; // they all should have been unstalled and demoted when saved. If we do have any, then log an error // and demote them to idle. if (bFromAllSavesCompleted) { int32 MinNumSaved = PackagesToGenerate.Num() + 1; for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas) { MinNumSaved = FMath::Min(MinNumSaved, PlatformPair.Value.NumSaved); } UE_LOGF(LogCook, Error, "Package %ls is still stalled on the CookDirector during FGenerationHelper::OnAllSavesCompleted. " "This is unexpected; all stalled packages on a GenerationHelper should have completed saving and therefore unstalled before OnAllSavesCompleted is called." "\n\tNumAllSaved == %d. NumSaved == %d. Info.HasSaved == %ls.", *Info.PackageData->GetPackageName().ToString(), PackagesToGenerate.Num() + 1, MinNumSaved, Info.HasSavedEveryPlatform() ? TEXT("true") : TEXT("false")); FDebug::DumpStackTraceToLog(ELogVerbosity::Warning); COTFS.DemoteToIdle(*Info.PackageData, ESendFlags::QueueAddAndRemove, ESuppressCookReason::RetractedByCookDirector); } else { // Otherwise, when called on the CookDirector, demote them out of save but keep them in the assigned to worker state. Info.PackageData->SendToState(EPackageState::AssignedToWorker, ESendFlags::QueueAddAndRemove, EStateChangeReason::GarbageCollected); UE_LOGF(LogCookGenerationHelper, Verbose, "%ls generated package %ls: DemoteStalledPackage from SaveStalledAssignedToWorker to AssignedToWorker.", *WriteToString<256>(GetOwner().GetPackageName()), *WriteToString<256>(Info.PackageData->GetPackageName())); } } else { // Demoting stalled packages on a Client just returns them to Idle. UE_LOGF(LogCookGenerationHelper, Verbose, "%ls generated package %ls: DemoteStalledPackage from %ls to Idle.", *WriteToString<256>(GetOwner().GetPackageName()), *WriteToString<256>(Info.PackageData->GetPackageName()), LexToString(Info.PackageData->GetState())); COTFS.DemoteToIdle(*Info.PackageData, ESendFlags::QueueAddAndRemove, ESuppressCookReason::RetractedByCookDirector); } } };
487 Вызывает ConditionalDemote(OwnerInfo)
488 Перебор — for (FCookGenerationInfo& Info : PackagesToGenerate)
490   Вызывает ConditionalDemote(Info)
```

<a id="sym-1119671"></a>

## UE::Cook::FGenerationHelper::DemoteStalledPackages::__anon4254a7bf0102

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 442 · function

```
UE::Cook::FGenerationHelper::DemoteStalledPackages::__anon4254a7bf0102(FCookGenerationInfo& Info)
```

Лямбда AST · строки 442–486

```
441 Захват лямбды — [&COTFS, &bFromAllSavesCompleted, this]
443 Если (Info.PackageData->IsStalled())
445   Вызывает FGenerationHelper::ValidateSaveStalledState(COTFS, *Info.PackageData, TEXT("DemoteStalledPackages"))
446   Если (Info.PackageData->GetState() == EPackageState::SaveStalledAssignedToWorker)
451     Если (bFromAllSavesCompleted)
453       Объявляет — int32 MinNumSaved = PackagesToGenerate.Num() + 1;
454       Перебор — for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas)
456         Записывает в MinNumSaved значение FMath::Min(MinNumSaved, PlatformPair.Value.NumSaved)
458       Вызывает UE_LOGF(LogCook, Error, "Package %ls is still stalled on the CookDirector during FGenerationHelper::OnAllSavesCompleted. " "This is unexpected; all stalled packages on a GenerationHelper should have completed saving and therefore unstalled before OnAllSavesCompleted is called." "\n\tNumAllSaved == %d. NumSaved == %d. Info.HasSaved == %ls.", *Info.PackageData->GetPackageName().ToString(), PackagesToGenerate.Num() + 1, MinNumSaved, Info.HasSavedEveryPlatform() ? TEXT("true") : TEXT("false"))
462       Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
464       Вызывает COTFS.DemoteToIdle(*Info.PackageData, ESendFlags::QueueAddAndRemove, ESuppressCookReason::RetractedByCookDirector)
466     Иначе
469       Вызывает Info.PackageData->SendToState(EPackageState::AssignedToWorker, ESendFlags::QueueAddAndRemove, EStateChangeReason::GarbageCollected)
470       Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls generated package %ls: DemoteStalledPackage from SaveStalledAssignedToWorker to AssignedToWorker.", *WriteToString<256>(GetOwner().GetPackageName()), *WriteToString<256>(Info.PackageData->GetPackageName()))
476   Иначе
479     Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls generated package %ls: DemoteStalledPackage from %ls to Idle.", *WriteToString<256>(GetOwner().GetPackageName()), *WriteToString<256>(Info.PackageData->GetPackageName()), LexToString(Info.PackageData->GetState()))
483     Вызывает COTFS.DemoteToIdle(*Info.PackageData, ESendFlags::QueueAddAndRemove, ESuppressCookReason::RetractedByCookDirector)
```

<a id="sym-1119672"></a>

## UE::Cook::FGenerationHelper::ValidateSaveStalledState

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 494 · function

```
void UE::Cook::FGenerationHelper::ValidateSaveStalledState(UCookOnTheFlyServer & COTFS,FPackageData & PackageData,const TCHAR * Caller)
```

AST · строки 494–511

```
496 Если (!PackageData.IsStalled())
498   Завершает вызов без значения
500 Объявляет — EPackageState ExpectedState = COTFS.CookDirector.IsValid() ? EPackageState::SaveStalledAssignedToWorker : EPackageState::SaveStalledRetracted;
501 Если (PackageData.GetState() != ExpectedState)
503   Объявляет — const TCHAR* Which = COTFS.CookDirector.IsValid() ? TEXT("the CookDirector") : TEXT("a CookWorker");
504   Вызывает UE_LOGF(LogCook, Error, "In %ls, package %ls is stalled on %ls, but is in state %ls. We expect stalled packages on %ls to be in state %ls.", Caller, *PackageData.GetPackageName().ToString(), Which, LexToString(PackageData.GetState()), Which, LexToString(ExpectedState))
509   Вызывает PackageData.SendToState(ExpectedState, ESendFlags::QueueNone, EStateChangeReason::Retraction)
```

<a id="sym-1119673"></a>

## UE::Cook::FGenerationHelper::DiagnoseWhyNotShutdown

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 513 · function

```
void UE::Cook::FGenerationHelper::DiagnoseWhyNotShutdown()
```

AST · строки 513–678

```
515 Объявляет — TStringBuilder<256> Lines;
516 Объявляет — int32 MinNumSaved = PackagesToGenerate.Num() + 1;
517 Перебор — for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas)
519   Записывает в MinNumSaved значение FMath::Min(MinNumSaved, PlatformPair.Value.NumSaved)
522 Объявляет — int32 ExpectedNumSaved = PackagesToGenerate.Num() + 1;
523 Если (MinNumSaved != ExpectedNumSaved)
525   Вызывает Lines.Appendf(TEXT("\tNumSaved == %d, ExpectedNumSaved == %d.\n"), MinNumSaved, ExpectedNumSaved)
527 Объявляет — UCookOnTheFlyServer& COTFS = GetOwner().GetPackageDatas().GetCookOnTheFlyServer();
528 Объявляет — uint32 ExpectedRefCount = 1;
529 Объявляет — auto TestInfo = [this, &Lines, &COTFS, &ExpectedRefCount](FCookGenerationInfo& Info) { if (Info.PackageData->GetState() != EPackageState::Idle) { Lines.Appendf(TEXT("\t%s%s is not idle; it is in state %d.\n"), Info.IsGenerator() ? TEXT("OwnerInfo") : TEXT("GeneratedPackage "), Info.IsGenerator() ? TEXT("") : *Info.GetPackageName(), static_cast<int32>(Info.PackageData->GetState())); } else { TArray< const ITargetPlatform*> MissingPlatforms; for (const ITargetPlatform* TargetPlatform : COTFS.PlatformManager->GetSessionPlatforms()) { const FPackagePlatformData* PlatformData = Info.PackageData->GetPlatformDatas().Find(TargetPlatform); if (!PlatformData || PlatformData->GetCookResults() == ECookResult::NotAttempted) { MissingPlatforms.Add(TargetPlatform); } } if (!MissingPlatforms.IsEmpty()) { TStringBuilder<256> MissingPlatformStr; if (MissingPlatforms.Num() != COTFS.PlatformManager->GetSessionPlatforms().Num()) { MissingPlatformStr << TEXT(" for platforms { "); for (const ITargetPlatform* TargetPlatform : MissingPlatforms) { MissingPlatformStr << TargetPlatform->PlatformName() << TEXT(", "); } MissingPlatformStr.RemoveSuffix(2); MissingPlatformStr << TEXT(" }"); } Lines.Appendf(TEXT("\t%s%s was not cooked%s. SuppressCookReason == %s.\n"), Info.IsGenerator() ? TEXT("OwnerInfo") : TEXT("GeneratedPackage "), Info.IsGenerator() ? TEXT("") : *Info.GetPackageName(), *MissingPlatformStr, LexToString(Info.PackageData->GetSuppressCookReason())); } } if (!Info.HasSavedEveryPlatform()) { Lines.Appendf(TEXT("\t%s%s has not marked saved.\n"), Info.IsGenerator() ? TEXT("OwnerInfo") : TEXT("GeneratedPackage "), Info.IsGenerator() ? TEXT("") : *Info.GetPackageName()); } if (!Info.IsGenerator() && Info.PackageData->GetParentGenerationHelper()) { Lines.Appendf(TEXT("\tGeneratedPackage %s has ParentGenerationHelper set.\n"), *Info.GetPackageName()); ++ExpectedRefCount; } };
582 Вызывает TestInfo(GetOwnerInfo())
584 Перебор — for (FCookGenerationInfo& Info : PackagesToGenerate)
586   Вызывает TestInfo(Info)
589 Перебор — for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas)
591   Объявляет — FPlatformData& PlatformData = PlatformPair.Value;
592   Если (PlatformData.ReferenceFromKeepForIncremental)
594     Вызывает Lines.Appendf(TEXT("\tReferenceFromKeepForIncremental is set for platform %s.\n"), *PlatformPair.Key->PlatformName())
596     Операция — ++ExpectedRefCount
598   Если (PlatformData.ReferenceFromKeepForGeneratorSave)
600     Вызывает Lines.Appendf(TEXT("\tReferenceFromKeepForGeneratorSave is set for platform %s.\n"), *PlatformPair.Key->PlatformName())
602     Операция — ++ExpectedRefCount
605 Если (ReferenceFromKeepForQueueResults)
607   Вызывает Lines.Append(TEXT("\tReferenceFromKeepForQueueResults is set.\n"))
608   Операция — ++ExpectedRefCount
610 Если (bKeepForAllSavedOrGC)
612   Вызывает Lines.Append(TEXT("\tbKeepForAllSavedOrGC is true.\n"))
614 Если (bKeepForCompletedAllSavesMessage)
616   Вызывает Lines.Append(TEXT("\tbKeepForCompletedAllSavesMessage is true.\n"))
618 Если (ReferenceFromKeepForAllSavedOrGC)
620   Если (!bKeepForAllSavedOrGC && !bKeepForCompletedAllSavesMessage)
622     Вызывает Lines.Append(TEXT("\tReferenceFromKeepForAllSavedOrGC is set, despite bKeepForAllSavedOrGC and bKeepForCompletedAllSavesMessage being false.\n"))
624   Операция — ++ExpectedRefCount
626 Если (GetRefCount() > ExpectedRefCount)
628   Вызывает GetOwner().GetPackageDatas().LockAndEnumeratePackageDatas( [this, &ExpectedRefCount, &Lines](FPackageData* PackageData) { if (PackageData->GetParentGenerationHelper().GetReference() == this && FindInfo(*PackageData) == nullptr) { Lines.Appendf(TEXT("\tGenerated package %s has ParentGenerationHelper set, but is not listed as a PackageToGenerate from the GenerationHelper.\n"), *PackageData->GetPackageName().ToString()); ++ExpectedRefCount; } })
640 Если (GetRefCount() > ExpectedRefCount)
642   Вызывает Lines.Appendf(TEXT("\tGetRefCount() has references from unknown sources. GetRefCount() == %u, ExpectedRefCount == %u.\n"), GetRefCount(), ExpectedRefCount)
646 Если (Lines.Len() != 0)
648   Объявляет — FWorkerId WorkerId = GetWorkerIdThatSavedGenerator();
649   Вызывает Lines.Appendf(TEXT("\tGenerator: Saved on %s.\n"), *GetOwnerInfo().SavedOnWorker.ToString())
650   Перебор — for (FCookGenerationInfo& Info : PackagesToGenerate)
652     Вызывает Lines.Appendf(TEXT("\tGeneratedPackage %s: Saved on %s.\n"), *Info.GetPackageName(), *Info.SavedOnWorker.ToString())
656 Иначе
658   Вызывает Lines.Appendf(TEXT("\tDiagnoseWhyNotShutdown was called unexpectedly; GetRefCount() == 1 so this GenerationHelper should be shut down.\n"))
660 Если (Lines.ToView().EndsWith(TEXT("\n")))
662   Вызывает Lines.RemoveSuffix(1)
665 Объявляет — FString Message = FString::Printf( TEXT("GenerationHelper for package %s is still allocated%s at end of cooksession. This is unexpected and could indicate some generated packages are missing."), *GetOwner().GetPackageName().ToString(), IsInitialized() ? TEXT(" and initialized") : TEXT(""));
669 Если (IsInitialized())
671   Вызывает UE_LOGF(LogCook, Error, "%ls", *Message)
673 Иначе
675   Вызывает UE_LOGF(LogCook, Warning, "%ls", *Message)
677 Вызывает UE_LOGF(LogCook, Display, "Diagnostics:\n%ls", *Lines)
```

<a id="sym-1119674"></a>

## UE::Cook::FGenerationHelper::DiagnoseWhyNotShutdown::__anon4254a7bf0202

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 530 · function

```
UE::Cook::FGenerationHelper::DiagnoseWhyNotShutdown::__anon4254a7bf0202(FCookGenerationInfo& Info)
```

Лямбда AST · строки 530–581

```
529 Захват лямбды — [this, &Lines, &COTFS, &ExpectedRefCount]
531 Если (Info.PackageData->GetState() != EPackageState::Idle)
533   Вызывает Lines.Appendf(TEXT("\t%s%s is not idle; it is in state %d.\n"), Info.IsGenerator() ? TEXT("OwnerInfo") : TEXT("GeneratedPackage "), Info.IsGenerator() ? TEXT("") : *Info.GetPackageName(), static_cast<int32>(Info.PackageData->GetState()))
538 Иначе
540   Объявляет — TArray< const ITargetPlatform*> MissingPlatforms;
541   Перебор — for (const ITargetPlatform* TargetPlatform : COTFS.PlatformManager->GetSessionPlatforms())
543     Объявляет — const FPackagePlatformData* PlatformData = Info.PackageData->GetPlatformDatas().Find(TargetPlatform);
544     Если (!PlatformData || PlatformData->GetCookResults() == ECookResult::NotAttempted)
546       Вызывает MissingPlatforms.Add(TargetPlatform)
549   Если (!MissingPlatforms.IsEmpty())
551     Объявляет — TStringBuilder<256> MissingPlatformStr;
552     Если (MissingPlatforms.Num() != COTFS.PlatformManager->GetSessionPlatforms().Num())
554       Операция — MissingPlatformStr << TEXT(" for platforms { ")
555       Перебор — for (const ITargetPlatform* TargetPlatform : MissingPlatforms)
557         Операция — MissingPlatformStr << TargetPlatform->PlatformName() << TEXT(", ")
559       Вызывает MissingPlatformStr.RemoveSuffix(2)
560       Операция — MissingPlatformStr << TEXT(" }")
563     Вызывает Lines.Appendf(TEXT("\t%s%s was not cooked%s. SuppressCookReason == %s.\n"), Info.IsGenerator() ? TEXT("OwnerInfo") : TEXT("GeneratedPackage "), Info.IsGenerator() ? TEXT("") : *Info.GetPackageName(), *MissingPlatformStr, LexToString(Info.PackageData->GetSuppressCookReason()))
570 Если (!Info.HasSavedEveryPlatform())
572   Вызывает Lines.Appendf(TEXT("\t%s%s has not marked saved.\n"), Info.IsGenerator() ? TEXT("OwnerInfo") : TEXT("GeneratedPackage "), Info.IsGenerator() ? TEXT("") : *Info.GetPackageName())
576 Если (!Info.IsGenerator() && Info.PackageData->GetParentGenerationHelper())
578   Вызывает Lines.Appendf(TEXT("\tGeneratedPackage %s has ParentGenerationHelper set.\n"), *Info.GetPackageName())
579   Операция — ++ExpectedRefCount
```

<a id="sym-1119675"></a>

## UE::Cook::FGenerationHelper::DiagnoseWhyNotShutdown::__anon4254a7bf0302

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 630 · function

```
UE::Cook::FGenerationHelper::DiagnoseWhyNotShutdown::__anon4254a7bf0302(FPackageData* PackageData)
```

Лямбда AST · строки 630–638

```
629 Захват лямбды — [this, &ExpectedRefCount, &Lines]
631 Если (PackageData->GetParentGenerationHelper().GetReference() == this && FindInfo(*PackageData) == nullptr)
634   Вызывает Lines.Appendf(TEXT("\tGenerated package %s has ParentGenerationHelper set, but is not listed as a PackageToGenerate from the GenerationHelper.\n"), *PackageData->GetPackageName().ToString())
636   Операция — ++ExpectedRefCount
```

<a id="sym-1119676"></a>

## UE::Cook::FGenerationHelper::ForceUninitialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 680 · function

```
void UE::Cook::FGenerationHelper::ForceUninitialize()
```

AST · строки 680–702

```
682 Объявляет — TArray<FPackageData*> PackagesToDemote;
683 Объявляет — auto TestInfo = [&PackagesToDemote](FCookGenerationInfo& Info) { if (Info.PackageData->GetState() != EPackageState::Idle) { PackagesToDemote.Add(Info.PackageData); } };
690 Вызывает TestInfo(GetOwnerInfo())
691 Перебор — for (FCookGenerationInfo& Info : GetPackagesToGenerate())
693   Вызывает TestInfo(Info)
696 Объявляет — UCookOnTheFlyServer& COTFS = GetOwner().GetPackageDatas().GetCookOnTheFlyServer();
697 Перебор — for (FPackageData* PackageData : PackagesToDemote)
699   Вызывает COTFS.DemoteToIdle(*PackageData, ESendFlags::QueueAddAndRemove, ESuppressCookReason::CookCanceled)
701 Вызывает Uninitialize()
```

<a id="sym-1119677"></a>

## UE::Cook::FGenerationHelper::ForceUninitialize::__anon4254a7bf0402

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 684 · function

```
UE::Cook::FGenerationHelper::ForceUninitialize::__anon4254a7bf0402(FCookGenerationInfo& Info)
```

Лямбда AST · строки 684–689

```
683 Захват лямбды — [&PackagesToDemote]
685 Если (Info.PackageData->GetState() != EPackageState::Idle)
687   Вызывает PackagesToDemote.Add(Info.PackageData)
```

<a id="sym-1119678"></a>

## UE::Cook::FGenerationHelper::FindOrLoadPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 704 · function

```
UPackage * UE::Cook::FGenerationHelper::FindOrLoadPackage(UCookOnTheFlyServer & COTFS,FPackageData & OwnerPackageData)
```

AST · строки 704–720

```
708 Объявляет — FName OwnerPackageName = OwnerPackageData.GetPackageName();
709 Объявляет — UPackage* Result = FindObjectFast<UPackage>(nullptr, OwnerPackageName);
711 Если (!Result || !Result->IsFullyLoaded())
713   Вызывает COTFS.LoadPackageForCooking(OwnerPackageData, Result)
714   Если (!Result || !Result->IsFullyLoaded())
716     Возвращает nullptr
719 Возвращает Result
```

<a id="sym-1119679"></a>

## UE::Cook::FGenerationHelper::SearchForRegisteredSplitDataObject

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 722 · function

```
void UE::Cook::FGenerationHelper::SearchForRegisteredSplitDataObject(UCookOnTheFlyServer & COTFS,FName PackageName,UPackage * Package,TOptional<TConstArrayView<FCachedObjectInOuter>> CachedObjectsInOuter,UObject * & OutSplitDataObject,UE::Cook::Private::FRegisteredCookPackageSplitter * & OutRegisteredSplitter,TUniquePtr<ICookPackageSplitter> & OutSplitterInstance,bool bCookedPlatformDataIsLoaded,bool & bOutNeedWaitForIsLoaded)
```

AST · строки 722–828

```
729 Записывает в bOutNeedWaitForIsLoaded значение false
730 Записывает в OutSplitDataObject значение nullptr
731 Записывает в OutRegisteredSplitter значение nullptr
732 Записывает в OutSplitterInstance значение nullptr
733 Вызывает check(Package != nullptr || CachedObjectsInOuter.IsSet())
735 Объявляет — UObject* LocalSplitDataObject = nullptr;
736 Объявляет — Private::FRegisteredCookPackageSplitter* SplitterType = nullptr;
737 Объявляет — TArray<Private::FRegisteredCookPackageSplitter*> FoundRegisteredSplitters;
738 Объявляет — auto TryLookForSplitterOfObject = [&COTFS, PackageName, &FoundRegisteredSplitters, &SplitterType, &LocalSplitDataObject, bCookedPlatformDataIsLoaded, &bOutNeedWaitForIsLoaded](UObject* Obj) { FoundRegisteredSplitters.Reset(); COTFS.RegisteredSplitDataClasses.MultiFind(Obj->GetClass(), FoundRegisteredSplitters); for (Private::FRegisteredCookPackageSplitter* SplitterForObject : FoundRegisteredSplitters) { if (!SplitterForObject) { continue; } if (SplitterForObject->RequiresCachedCookedPlatformDataBeforeSplit() && !bCookedPlatformDataIsLoaded) { bOutNeedWaitForIsLoaded = true; return false; } if (SplitterForObject && SplitterForObject->ShouldSplitPackage(Obj)) { if (!Obj->HasAnyFlags(RF_Public)) { UE_LOGF(LogCook, Error, "SplitterData object %ls must be publicly referenceable so we can keep them from being garbage collected", *Obj->GetFullName()); return false; } if (SplitterType) { UE_LOGF(LogCook, Error, "Found more than one registered Cook Package Splitter for package %ls.", *PackageName.ToString()); return false; } SplitterType = SplitterForObject; LocalSplitDataObject = Obj; } } return true; };
781 Если (CachedObjectsInOuter.IsSet())
784   Перебор — for (const FCachedObjectInOuter& CachedObjectInOuter : *CachedObjectsInOuter)
786     Объявляет — UObject* Obj = CachedObjectInOuter.Object.Get();
787     Если (!Obj)
789       Переходит к следующей итерации — continue;
791     Если (!TryLookForSplitterOfObject(Obj))
793       Завершает вызов без значения
797 Иначе
799   Объявляет — TArray<UObject*> ObjectsInPackage;
800   Вызывает GetObjectsWithOuter(Package, ObjectsInPackage, EGetObjectsFlags::IncludeNestedObjects, RF_NoFlags, EInternalObjectFlags::Garbage)
802   Перебор — for (UObject* Obj : ObjectsInPackage)
804     Если (!TryLookForSplitterOfObject(Obj))
806       Завершает вызов без значения
811 Если (!SplitterType)
813   Завершает вызов без значения
817 Объявляет — ICookPackageSplitter* SplitterInstance = SplitterType->CreateInstance(Package, LocalSplitDataObject);
818 Если (!SplitterInstance)
820   Вызывает UE_LOGF(LogCook, Error, "Error instantiating Cook Package Splitter %ls for object %ls.", *SplitterType->GetSplitterDebugName(), *LocalSplitDataObject->GetFullName())
822   Завершает вызов без значения
825 Записывает в OutSplitDataObject значение LocalSplitDataObject
826 Записывает в OutRegisteredSplitter значение SplitterType
827 Вызывает OutSplitterInstance.Reset(SplitterInstance)
```

<a id="sym-1119680"></a>

## UE::Cook::FGenerationHelper::SearchForRegisteredSplitDataObject::__anon4254a7bf0502

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 741 · function

```
UE::Cook::FGenerationHelper::SearchForRegisteredSplitDataObject::__anon4254a7bf0502(UObject* Obj)
```

Лямбда AST · строки 741–779

```
739 Захват лямбды — [&COTFS, PackageName, &FoundRegisteredSplitters, &SplitterType, &LocalSplitDataObject, bCookedPlatformDataIsLoaded, &bOutNeedWaitForIsLoaded]
742 Вызывает FoundRegisteredSplitters.Reset()
743 Вызывает COTFS.RegisteredSplitDataClasses.MultiFind(Obj->GetClass(), FoundRegisteredSplitters)
745 Перебор — for (Private::FRegisteredCookPackageSplitter* SplitterForObject : FoundRegisteredSplitters)
747   Если (!SplitterForObject)
749     Переходит к следующей итерации — continue;
751   Если (SplitterForObject->RequiresCachedCookedPlatformDataBeforeSplit() && !bCookedPlatformDataIsLoaded)
753     Записывает в bOutNeedWaitForIsLoaded значение true
754     Возвращает false
756   Если (SplitterForObject && SplitterForObject->ShouldSplitPackage(Obj))
758     Если (!Obj->HasAnyFlags(RF_Public))
760       Вызывает UE_LOGF(LogCook, Error, "SplitterData object %ls must be publicly referenceable so we can keep them from being garbage collected", *Obj->GetFullName())
763       Возвращает false
766     Если (SplitterType)
768       Вызывает UE_LOGF(LogCook, Error, "Found more than one registered Cook Package Splitter for package %ls.", *PackageName.ToString())
771       Возвращает false
774     Записывает в SplitterType значение SplitterForObject
775     Записывает в LocalSplitDataObject значение Obj
778 Возвращает true
```

<a id="sym-1119681"></a>

## UE::Cook::FGenerationHelper::ClearSelfReferences

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 830 · function

```
void UE::Cook::FGenerationHelper::ClearSelfReferences()
```

AST · строки 830–840

```
834 Объявляет — TRefCountPtr<FGenerationHelper> LocalRef(this);
835 Вызывает ClearKeepForIncrementalAllPlatforms()
836 Вызывает ClearKeepForGeneratorSaveAllPlatforms()
837 Вызывает ClearKeepForQueueResults()
838 Вызывает ClearKeepForAllSavedOrGC()
839 Вызывает ClearKeepForCompletedAllSavesMessage()
```

<a id="sym-1119682"></a>

## UE::Cook::FGenerationHelper::FindInfo

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 842 · function

```
FCookGenerationInfo * UE::Cook::FGenerationHelper::FindInfo(const FPackageData & PackageData)
```

AST · строки 842–846

```
844 Вызывает ConditionalInitialize()
845 Возвращает FindInfoNoInitialize(PackageData)
```

<a id="sym-1119683"></a>

## UE::Cook::FGenerationHelper::FindInfoNoInitialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 848 · function

```
FCookGenerationInfo * UE::Cook::FGenerationHelper::FindInfoNoInitialize(const FPackageData & PackageData)
```

AST · строки 848–862

```
850 Если (&PackageData == &GetOwner())
852   Возвращает &OwnerInfo
854 Перебор — for (FCookGenerationInfo& Info : PackagesToGenerate)
856   Если (Info.PackageData == &PackageData)
858     Возвращает &Info
861 Возвращает nullptr
```

<a id="sym-1119684"></a>

## UE::Cook::FGenerationHelper::FindInfoNoInitialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 864 · function

```
FCookGenerationInfo * UE::Cook::FGenerationHelper::FindInfoNoInitialize(FName PackageName)
```

AST · строки 864–878

```
866 Если (PackageName == GetOwner().GetPackageName())
868   Возвращает &OwnerInfo
870 Перебор — for (FCookGenerationInfo& Info : PackagesToGenerate)
872   Если (Info.PackageData->GetPackageName() == PackageName)
874     Возвращает &Info
877 Возвращает nullptr
```

<a id="sym-1119685"></a>

## UE::Cook::FGenerationHelper::FindInfo

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 880 · function

```
const FCookGenerationInfo * UE::Cook::FGenerationHelper::FindInfo(const FPackageData & PackageData) const
```

AST · строки 880–883

```
882 Возвращает const_cast<FGenerationHelper*>(this)->FindInfo(PackageData)
```

<a id="sym-1119686"></a>

## UE::Cook::FGenerationHelper::GetWeakSplitDataObject

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 885 · function

```
UObject * UE::Cook::FGenerationHelper::GetWeakSplitDataObject()
```

AST · строки 885–909

```
887 Вызывает ConditionalInitialize()
888 Объявляет — UObject* Result = SplitDataObject.Get();
889 Если (Result)
891   Возвращает Result
894 Объявляет — FString ObjectPath = GetSplitDataObjectName().ToString();
897 Объявляет — int32 ClassDelimiterIndex = -1;
898 Если (ObjectPath.FindChar(' ', ClassDelimiterIndex))
900   Вызывает ObjectPath.RightChopInline(ClassDelimiterIndex + 1)
903 Записывает в Result значение FindObject<UObject>(nullptr, *ObjectPath)
904 Если (Result)
906   Записывает в SplitDataObject значение Result
908 Возвращает Result
```

<a id="sym-1119687"></a>

## UE::Cook::FGenerationHelper::FindOrLoadSplitDataObject

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 911 · function

```
UObject * UE::Cook::FGenerationHelper::FindOrLoadSplitDataObject()
```

AST · строки 911–930

```
913 Если (!IsValid())
915   Возвращает nullptr
917 Объявляет — UObject* Result = GetWeakSplitDataObject();
918 Если (Result)
920   Возвращает Result
923 Объявляет — FPackageData& OwnerPackageData = GetOwner();
924 Объявляет — FName OwnerPackageName = OwnerPackageData.GetPackageName();
925 Объявляет — UCookOnTheFlyServer& COTFS = OwnerPackageData.GetPackageDatas().GetCookOnTheFlyServer();
926 Объявляет — UPackage* LocalOwnerPackage;
927 Вызывает COTFS.LoadPackageForCooking(OwnerPackageData, LocalOwnerPackage)
929 Возвращает GetWeakSplitDataObject()
```

<a id="sym-1119688"></a>

## UE::Cook::FGenerationHelper::GetOwnerPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 932 · function

```
UPackage * UE::Cook::FGenerationHelper::GetOwnerPackage()
```

AST · строки 932–941

```
934 Объявляет — UPackage* Result = OwnerPackage.Get();
935 Если (!Result && !OwnerPackage.GetEvenIfUnreachable())
937   Записывает в OwnerPackage значение FindObjectFast<UPackage>(nullptr, GetOwner().GetPackageName())
938   Записывает в Result значение OwnerPackage.Get()
940 Возвращает Result
```

<a id="sym-1119689"></a>

## UE::Cook::FGenerationHelper::FindOrLoadOwnerPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 943 · function

```
UPackage * UE::Cook::FGenerationHelper::FindOrLoadOwnerPackage(UCookOnTheFlyServer & COTFS)
```

AST · строки 943–951

```
945 Объявляет — UPackage* Result = GetOwnerPackage();
946 Если (!Result)
948   Записывает в Result значение FindOrLoadPackage(COTFS, GetOwner())
950 Возвращает Result
```

<a id="sym-1119690"></a>

## UE::Cook::FGenerationHelper::TryReportGenerationManifest

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 953 · function

```
bool UE::Cook::FGenerationHelper::TryReportGenerationManifest()
```

AST с фрагментами · строки 953–1159

```
955 Если (bReportedManifest)
957   Возвращает true
959 Объявляет — FPackageData& OwnerPackageData = GetOwner();
960 Объявляет — FName OwnerPackageName = OwnerPackageData.GetPackageName();
961 Если (!IsValid())
964   Вызывает UE_LOGF(LogCook, Error, "TryReportGenerationManifest failed for package %ls: Called on an invalid FGenerationHelper.", *OwnerPackageName.ToString())
967   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
968   Возвращает false
971 Объявляет — FPackageDatas& PackageDatas = OwnerPackageData.GetPackageDatas();
972 Объявляет — UCookOnTheFlyServer& COTFS = PackageDatas.GetCookOnTheFlyServer();
973 Объявляет — UObject* OwnerObject = FindOrLoadSplitDataObject();
974 Если (!OwnerObject)
977   Вызывает UE_LOGF(LogCook, Error, "TryReportGenerationManifest failed for package %ls: Valid GenerationHelper but could not find OwnerObject.", *OwnerPackageName.ToString())
980   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
981   Возвращает false
984 Объявляет — UPackage* LocalOwnerPackage = OwnerObject->GetPackage();
986 Объявляет — ICookPackageSplitter::FGenerationManifest Manifest;
988 Объявляет — UE::Cook::FScopedCookActivePackage ScopedActivePackage(OwnerPackageName, #if UE_WITH_OBJECT_HANDLE_TRACKING PackageAccessTrackingOps::NAME_CookerBuildObject #else FName() #endif );
995 Объявляет — TGuardValue<bool> ScopedIsCookerLoadingPackage(GIsCookerLoadingPackage, true);
997 Записывает в Manifest значение GetCookPackageSplitterInstance()->ReportGenerationManifest(LocalOwnerPackage, OwnerObject)
998 Если (Manifest.GeneratedPackages.IsEmpty())
1000   Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1001   Объявляет — TArray<ICookPackageSplitter::FGeneratedPackage> GeneratorDatas;
1002   Записывает в GeneratorDatas значение GetCookPackageSplitterInstance()->GetGenerateList(LocalOwnerPackage, OwnerObject)
1003   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1004   Если (!GeneratorDatas.IsEmpty())
1007     Вызывает UE_LOGF(LogCook, Warning, "%ls is overriding deprecated ICookPackageSplitter::GetGenerateList. Implement ReportGenerationManifest instead. - Please update your code to the new API before upgrading to the next release, otherwise your project will no longer compile.", *GetRegisteredSplitterType()->GetSplitterDebugName())
1010     Записывает в Manifest.GeneratedPackages значение MoveTemp(GeneratorDatas)
1015 Записывает в bSaveGenerator значение Manifest.bCookSaveGeneratorPackage && !bSkipSaveExistingGenerator
1017 Объявляет — TMap<FPackageData*, int32> AlreadyExistingInfoPackageToIndex;
1018 Объявляет — int32 NumAlreadyExisting = PackagesToGenerate.Num();
1019 Цикл — for (int32 ExistingIndex = 0; ExistingIndex < PackagesToGenerate.Num(); ++ExistingIndex)
1021   Вызывает AlreadyExistingInfoPackageToIndex.Add(PackagesToGenerate[ExistingIndex].PackageData, ExistingIndex)
1023 Вызывает PackagesToGenerate.Reserve(Manifest.GeneratedPackages.Num())
1025 Перебор — for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas)
1027   Записывает в PlatformPair.Value.NumSaved значение 0
1029 Перебор — for (ICookPackageSplitter::FGeneratedPackage& SplitterData : Manifest.GeneratedPackages)
1031   Если (!SplitterData.GetCreateAsMap().IsSet())
1033     Вызывает UE_LOGF(LogCook, Error, "PackageSplitter did not specify whether CreateAsMap is true for generated package. Splitter=%ls, Generated=%ls.", *this->GetSplitDataObjectName().ToString(), *OwnerPackageName.ToString())
1036     Возвращает false
1038   Объявляет — bool bCreateAsMap = *SplitterData.GetCreateAsMap();
1040   Объявляет — FString PackageName = ICookPackageSplitter::ConstructGeneratedPackageName(OwnerPackageName, SplitterData.RelativePath, SplitterData.GeneratedRootPath);
1042   Объявляет — const FName PackageFName(*PackageName);
1043   Объявляет — FPackageData* PackageData = PackageDatas.TryAddPackageDataByPackageName(PackageFName, false /* bRequireExists */, bCreateAsMap);
1045   Если (!PackageData)
1047     Вызывает UE_LOGF(LogCook, Error, "PackageSplitter could not find mounted filename for generated packagepath. Splitter=%ls, Generated=%ls.", *this->GetSplitDataObjectName().ToString(), *PackageName)
1050     Возвращает false
1053   Вызывает check(PackageData->GetParentGenerator().IsNone() || PackageData->GetParentGenerator() == OwnerPackageName)
1055   Вызывает PackageData->SetGenerated(OwnerPackageName)
1056   Вызывает PackageData->SetDoesGeneratedRequireGenerator(DoesGeneratedRequireGeneratorValue)
1057   Если (IFileManager::Get().FileExists(*PackageData->GetFileName().ToString()))
1059     Вызывает UE_LOGF(LogCook, Warning, "PackageSplitter specified a generated package that already exists in the workspace domain. Splitter=%ls, Generated=%ls.", *this->GetSplitDataObjectName().ToString(), *PackageName)
1062     Возвращает false
1065   Объявляет — FCookGenerationInfo* GeneratedInfo = nullptr;
1066   Если (!AlreadyExistingInfoPackageToIndex.IsEmpty())
1068     Объявляет — int32 ExistingIndex;
1069     Если (AlreadyExistingInfoPackageToIndex.RemoveAndCopyValue(PackageData, ExistingIndex))
1071       Записывает в GeneratedInfo значение &PackagesToGenerate[ExistingIndex]
1074   Если (!GeneratedInfo)
1076     Записывает в GeneratedInfo значение &PackagesToGenerate.Emplace_GetRef(*this, *PackageData, false /* bInGenerator */)
1078   Записывает в GeneratedInfo->RelativePath значение MoveTemp(SplitterData.RelativePath)
1079   Записывает в GeneratedInfo->GeneratedRootPath значение MoveTemp(SplitterData.GeneratedRootPath)
1080   Записывает в GeneratedInfo->PackageDependencies значение MoveTemp(SplitterData.PackageDependencies)
1081   Цикл — for (TArray<FAssetDependency>::TIterator Iter(GeneratedInfo->PackageDependencies); Iter; ++Iter)
1083     Если (Iter->Category != UE::AssetRegistry::EDependencyCategory::Package)
1085       Вызывает UE_LOGF(LogCook, Error, "PackageSplitter specified a dependency with category %d rather than category Package. Dependency will be ignored. Splitter=%ls, Generated=%ls.", (int32)Iter->Category, *this->GetSplitDataObjectName().ToString(), *PackageName)
1088       Вызывает Iter.RemoveCurrent()
1090     Объявляет — TStringBuilder<256> DependencyPackageName(InPlace, Iter->AssetId.PackageName);
1091     Если (ICookPackageSplitter::IsUnderGeneratedPackageSubPath(DependencyPackageName))
1093       Вызывает UE_LOGF(LogCook, Error, "PackageSplitter specified a dependency for one generated package on another generated package. Only dependencies on non-generated packages are allowed. Dependency will be ignored. Splitter=%ls, Generated=%ls, Dependency=%ls.", *this->GetSplitDataObjectName().ToString(), *PackageName, *DependencyPackageName)
1096       Вызывает Iter.RemoveCurrent()
1099   Вызывает Algo::Sort(GeneratedInfo->PackageDependencies, [](const FAssetDependency& A, const FAssetDependency& B) { return A.LexicalLess(B); })
1101   Вызывает GeneratedInfo->PackageDependencies.SetNum(Algo::Unique(GeneratedInfo->PackageDependencies))
1102   Вызывает GeneratedInfo->SetIsCreateAsMap(bCreateAsMap)
1103   Если (DoesGeneratedRequireGenerator() >= ICookPackageSplitter::EGeneratedRequiresGenerator::Save || COTFS.MPCookGeneratorSplit == EMPCookGeneratorSplit::AllOnSameWorker)
1106     Вызывает PackageData->SetWorkerAssignmentConstraint(FWorkerId::Local())
1110   Записывает в GeneratedInfo->GenerationHash значение SplitterData.GenerationHash
1112   Вызывает GeneratedInfo->SetCopyChunkAssignmentFromGenerator(SplitterData.bCopyChunkAssignmentFromGenerator)
1115   Вызывает GeneratedInfo->CreatePackageHash()
1117   Перебор — for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas)
1119     Объявляет — FPlatformData& GeneratorPlatformData = PlatformPair.Value;
1120     Объявляет — FCookGenerationInfo::FPlatformData& InfoPlatformData = GeneratedInfo->FindCheckedPlatformData(PlatformPair.Key);
1121     Обновляет GeneratorPlatformData.NumSaved операцией += с InfoPlatformData.HasSaved() ? 1 : 0
1125 Объявляет — int32 MinNumSaved = PackagesToGenerate.Num() + 1;
1126 Перебор — for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas)
1128   Объявляет — FPlatformData& GeneratorPlatformData = PlatformPair.Value;
1129   Объявляет — FCookGenerationInfo::FPlatformData& InfoPlatformData = OwnerInfo.FindCheckedPlatformData(PlatformPair.Key);
1130   Обновляет GeneratorPlatformData.NumSaved операцией += с InfoPlatformData.HasSaved() ? 1 : 0
1131   Записывает в MinNumSaved значение FMath::Min(MinNumSaved, GeneratorPlatformData.NumSaved)
1134 Если (!AlreadyExistingInfoPackageToIndex.IsEmpty())
1136   Объявляет — TArray<int32> UnusedExistingIndexes;
1137   Перебор — for (TPair<FPackageData*, int32>& Pair : AlreadyExistingInfoPackageToIndex)
1139     Вызывает UnusedExistingIndexes.Add(Pair.Value)
1140     Вызывает UE_LOGF(LogCook, Warning, "Unexpected generated package (local TryReportGenerationManifest). A remote cookworker reported generated package %ls for generator %ls," " but when TryReportGenerationManifest was called on the CookDirector, this package was not listed." " This is unexpected and causes minor performance problems in the cook.", *Pair.Key->GetPackageName().ToString(), *OwnerPackageData.GetPackageName().ToString())
1144   Вызывает Algo::Sort(UnusedExistingIndexes)
1145   Перебор — for (int32 UnusedIndex : ReverseIterate(UnusedExistingIndexes))
1147     Вызывает PackagesToGenerate.RemoveAt(UnusedIndex)
1150 Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: TryReportGenerationManifest: %d packages to generate, %d previously recorded, %d/%d already saved.", *WriteToString<256>(GetOwner().GetPackageName()), PackagesToGenerate.Num(), NumAlreadyExisting, MinNumSaved, PackagesToGenerate.Num() + 1)
1155 Вызывает OnNumSavedUpdated()
1157 Записывает в bReportedManifest значение true
1158 Возвращает true
```

<a id="sym-1119691"></a>

## UE::Cook::FGenerationHelper::TryReportGenerationManifest::__anon4254a7bf0602

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1100 · function

```
UE::Cook::FGenerationHelper::TryReportGenerationManifest::__anon4254a7bf0602(const FAssetDependency& A, const FAssetDependency& B)
```

Лямбда AST · строки 1100–1100

```
1100 Захват лямбды — []
1100 Возвращает A.LexicalLess(B)
```

<a id="sym-1119692"></a>

## UE::Cook::GetObjectFromObjectHolder

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1161 · function

```
UObject * UE::Cook::GetObjectFromObjectHolder(UObject * const & ObjectHolder)
```

AST · строки 1161–1164

```
1163 Возвращает ObjectHolder
```

<a id="sym-1119693"></a>

## UE::Cook::GetObjectFromObjectHolder

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1165 · function

```
UObject * UE::Cook::GetObjectFromObjectHolder(const FCachedObjectInOuter & ObjectHolder)
```

Возвращает результат ObjectHolder.Object.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1165–1168

```
1167 Возвращает ObjectHolder.Object.Get()
```

<a id="sym-1119694"></a>

## UE::Cook::GetPackagesForObjects

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1170 · function

```
TMap<UObject *,UPackage * > UE::Cook::GetPackagesForObjects(TConstArrayView<ObjectHolderType> Objects)
```

AST · строки 1170–1225

```
1172 Объявляет — TMap<UObject*, UPackage*> PackageForObject;
1173 Вызывает PackageForObject.Reserve(Objects.Num())
1174 Объявляет — TArray<UObject*, TInlineAllocator<10>> ChildStack;
1175 Перебор — for (const ObjectHolderType& ObjectHolder : Objects)
1177   Вызывает check(ChildStack.IsEmpty())
1178   Объявляет — UObject* Object = GetObjectFromObjectHolder(ObjectHolder);
1179   Если (!Object)
1181     Переходит к следующей итерации — continue;
1183   Объявляет — UPackage* Package = nullptr;
1184   Цикл — for (;;)
1186     Объявляет — UPackage** PackagePtr = PackageForObject.Find(Object);
1187     Записывает в Package значение PackagePtr ? *PackagePtr : nullptr
1188     Если (Package)
1190       Выходит из ближайшего цикла или switch — break;
1193     Записывает в Package значение Cast<UPackage>(Object)
1194     Если (Package)
1196       Вызывает PackageForObject.Add(Object, Package)
1197       Выходит из ближайшего цикла или switch — break;
1200     Записывает в Package значение Object->GetExternalPackage()
1201     Если (Package)
1203       Вызывает PackageForObject.Add(Object, Package)
1204       Выходит из ближайшего цикла или switch — break;
1207     Объявляет — UObject* Outer = Object->GetOuter();
1208     Если (!Outer)
1210       Записывает в Package значение GetTransientPackage()
1211       Вызывает PackageForObject.Add(Object, Package)
1212       Выходит из ближайшего цикла или switch — break;
1214     Вызывает ChildStack.Add(Object)
1215     Записывает в Object значение Outer
1217   Вызывает check(Package)
1218   Перебор — for (UObject* ChildObject : ChildStack)
1220     Вызывает PackageForObject.Add(ChildObject, Package)
1222   Вызывает ChildStack.Reset()
1224 Возвращает PackageForObject
```

<a id="sym-1119695"></a>

## UE::Cook::FGenerationHelper::TryCallPopulateGeneratorPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1227 · function

```
bool UE::Cook::FGenerationHelper::TryCallPopulateGeneratorPackage(TArray<ICookPackageSplitter::FGeneratedPackageForPopulate> & InOutGeneratedPackagesForPopulate,bool bPopulateCallAllowed)
```

AST с фрагментами · строки 1227–1425

```
1231 Если (OwnerInfo.HasCalledPopulate())
1233   Возвращает true
1235 Объявляет — FPackageData& OwnerPackageData = GetOwner();
1236 Объявляет — FName OwnerPackageName = OwnerPackageData.GetPackageName();
1237 Объявляет — UCookOnTheFlyServer& COTFS = OwnerPackageData.GetPackageDatas().GetCookOnTheFlyServer();
1238 Если (!bReportedManifest)
1241   Вызывает UE_LOGF(LogCook, Error, "TryCallPopulateGeneratorPackage called for package %ls without a previous successful call to TryReportGenerationManifest.", *OwnerPackageName.ToString())
1244   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
1245   Возвращает false
1247 Вызывает check(IsValid())
1248 Объявляет — UObject* LocalSplitDataObject = this->FindOrLoadSplitDataObject();
1249 Если (!LocalSplitDataObject)
1251   Вызывает UE_LOGF(LogCook, Error, "Failed to call PopulateGeneratorPackage, CookPackageSplitter missing. Splitter=%ls", *GetSplitDataObjectName().ToString())
1254   Возвращает false
1256 Объявляет — UPackage* LocalOwnerPackage = LocalSplitDataObject->GetPackage();
1257 Если (!COTFS.TryConstructGeneratedPackagesForPopulate(OwnerPackageData, *this, InOutGeneratedPackagesForPopulate))
1259   Вызывает UE_LOGF(LogCook, Error, "PackageSplitter unexpected failure: could not ConstructGeneratedPackagesForPreSave. Splitter=%ls", *GetSplitDataObjectName().ToString())
1262   Возвращает false
1268 Объявляет — UE::Cook::CookPackageSplitter::FPopulateContextData PopulateData;
1269 Если (bPopulateCallAllowed)
1271   Объявляет — UE::Cook::FScopedCookActivePackage ScopedActivePackage(OwnerPackageName, #if UE_WITH_OBJECT_HANDLE_TRACKING PackageAccessTrackingOps::NAME_CookerBuildObject #else FName() #endif );
1278   Объявляет — TGuardValue<bool> ScopedIsCookerLoadingPackage(GIsCookerLoadingPackage, true);
1282   Объявляет — TArray<FCachedObjectInOuter> ObjectsInOuterBuffer;
1283   Объявляет — TConstArrayView<FCachedObjectInOuter> ObjectsInOuter;
1284   Если (OwnerPackageData.GetHasSaveCache())
1286     Записывает в ObjectsInOuter значение OwnerPackageData.GetCachedObjectsInOuter()
1288   Иначе
1290     Вызывает OwnerPackageData.CreateObjectCache(ObjectsInOuterBuffer, LocalOwnerPackage)
1291     Записывает в ObjectsInOuter значение ObjectsInOuterBuffer
1294   Объявляет — ICookPackageSplitter::FPopulateContext PopulateContext(PopulateData);
1295   Записывает в PopulateData.OwnerPackage значение LocalOwnerPackage
1296   Записывает в PopulateData.OwnerObject значение LocalSplitDataObject
1297   Записывает в PopulateData.GeneratedPackages значение InOutGeneratedPackagesForPopulate
1299   Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1300   Объявляет — bool bPopulateSucceeded = CookPackageSplitterInstance->PopulateGeneratorPackage(PopulateData.OwnerPackage, PopulateData.OwnerObject, InOutGeneratedPackagesForPopulate, PopulateData.ObjectsToMove, PopulateData.KeepReferencedPackages);
1303   Вызывает CookPackageSplitterInstance->WarnIfDeprecatedVirtualNotCalled(TEXT("PopulateGeneratorPackage"))
1304   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1305   Записывает в bPopulateSucceeded значение CookPackageSplitterInstance->PopulateGeneratorPackage(PopulateContext) && bPopulateSucceeded
1307   Если (!bPopulateSucceeded)
1309     Вызывает UE_LOGF(LogCook, Error, "CookPackageSplitter returned false from PopulateGeneratorPackage. Splitter=%ls", *GetSplitDataObjectName().ToString())
1311     Возвращает false
1313   Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: PopulateGeneratorPackage.", *WriteToString<256>(GetOwner().GetPackageName()))
1317   Объявляет — bool bMovedObjects = false;
1318   Объявляет — TMap<UObject*, UPackage*> NewPackageForObject = GetPackagesForObjects(ObjectsInOuter);
1319   Перебор — for (const TPair<UObject*, UPackage*>& PackagePair : NewPackageForObject)
1321     Объявляет — UPackage* NewPackage = PackagePair.Value;
1322     Вызывает check(NewPackage)
1323     Если (NewPackage == LocalOwnerPackage)
1325       Переходит к следующей итерации — continue;
1327     Объявляет — FPackageData* NewPackageData = COTFS.PackageDatas->FindPackageDataByPackageName(NewPackage->GetFName());
1328     Если (!NewPackageData)
1332       Переходит к следующей итерации — continue;
1334     Объявляет — FCookGenerationInfo* Info = FindInfo(*NewPackageData);
1335     Если (!Info)
1340       Переходит к следующей итерации — continue;
1342     Записывает в bMovedObjects значение true
1343     Вызывает PopulateData.ObjectsToMove.Add(PackagePair.Key)
1345   Если (bMovedObjects)
1348     Вызывает PopulateData.ObjectsToMove.Sort()
1349     Вызывает PopulateData.ObjectsToMove.SetNum(Algo::Unique(PopulateData.ObjectsToMove))
1357   Записывает в bMovedObjects значение false
1358   Записывает в NewPackageForObject значение GetPackagesForObjects<UObject*>(PopulateData.ObjectsToMove)
1359   Перебор — for (const TPair<UObject*, UPackage*>& PackagePair : NewPackageForObject)
1361     Объявляет — UPackage* NewPackage = PackagePair.Value;
1362     Вызывает check(NewPackage)
1363     Если (NewPackage == LocalOwnerPackage)
1365       Переходит к следующей итерации — continue;
1367     Объявляет — FPackageData* NewPackageData = COTFS.PackageDatas->FindPackageDataByPackageName(NewPackage->GetFName());
1368     Если (!NewPackageData)
1372       Переходит к следующей итерации — continue;
1374     Объявляет — FCookGenerationInfo* Info = FindInfo(*NewPackageData);
1375     Если (!Info)
1380       Переходит к следующей итерации — continue;
1382     Вызывает check(Info != &OwnerInfo)
1383     Если (CookPackageSplitterInstance->RequiresEmptyPackageBeforePopulate(NewPackage))
1385       Вызывает UE_LOGF(LogCook, Error, "CookPackageSplitter moved an object from the generator package into a generated package during PopulateGeneratorPackage. " "This behavior is only allowed if RequiresEmptyPackageBeforePopulate returns false for the generated package. " "Edit the splitter code to either not move the object during Populate, or to return false for RequiresEmptyPackageBeforePopulate." "\n\tSplitter=%ls" "\n\tMoved Object=%ls", *GetSplitDataObjectName().ToString(), *PackagePair.Key->GetPathName())
1389     Иначе
1391       Записывает в bMovedObjects значение true
1392       Вызывает PopulateData.KeepReferencedPackages.Add(NewPackage)
1395   Если (bMovedObjects)
1398     Вызывает PopulateData.KeepReferencedPackages.Sort()
1399     Вызывает PopulateData.KeepReferencedPackages.SetNum(Algo::Unique(PopulateData.KeepReferencedPackages))
1402   Вызывает OwnerObjectsToMove.Reserve(PopulateData.ObjectsToMove.Num())
1403   Перебор — for (UObject* Object : PopulateData.ObjectsToMove)
1405     Если (Object)
1407       Вызывает OwnerObjectsToMove.Emplace(Object)
1410   Вызывает OwnerInfo.AddKeepReferencedPackages(*this, PopulateData.KeepReferencedPackages)
1414   Вызывает OwnerInfo.SetHasCalledPopulate(true)
1415   Вызывает SetKeepForAllSavedOrGC()
1417 Иначе
1419   Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: PopulateGeneratorPackage Skipped because !IsSaveGenerator().", *WriteToString<256>(GetOwner().GetPackageName()))
1424 Возвращает true
```

<a id="sym-1119696"></a>

## UE::Cook::FGenerationHelper::TryCallPopulateGeneratedPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1427 · function

```
bool UE::Cook::FGenerationHelper::TryCallPopulateGeneratedPackage(UE::Cook::FCookGenerationInfo & Info,TArray<UObject * > & OutObjectsToMove)
```

AST с фрагментами · строки 1427–1508

```
1430 Если (Info.HasCalledPopulate())
1432   Возвращает true
1434 Объявляет — FPackageData& OwnerPackageData = GetOwner();
1435 Объявляет — FName OwnerPackageName = OwnerPackageData.GetPackageName();
1437 Если (!bReportedManifest)
1440   Вызывает UE_LOGF(LogCook, Error, "TryCallPopulateGeneratedPackage called for package %ls without a previous successful call to TryReportGenerationManifest.", *Info.GetPackageName())
1443   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
1444   Возвращает false
1446 Вызывает check(IsValid())
1447 Объявляет — UObject* LocalSplitDataObject = this->FindOrLoadSplitDataObject();
1448 Если (!LocalSplitDataObject)
1450   Вызывает UE_LOGF(LogCook, Error, "Failed to call TryCallPopulateGeneratedPackage, CookPackageSplitter missing. Splitter=%ls", *GetSplitDataObjectName().ToString())
1453   Возвращает false
1456 Объявляет — UPackage* Package = Info.PackageData->GetPackage();
1457 Вызывает check(Package)
1458 Объявляет — ICookPackageSplitter::FGeneratedPackageForPopulate SplitterInfo{ Info.RelativePath, Info.GeneratedRootPath, Package, Info.IsCreateAsMap() };
1461 Объявляет — UE::Cook::FScopedCookActivePackage ScopedActivePackage(OwnerPackageName, #if UE_WITH_OBJECT_HANDLE_TRACKING PackageAccessTrackingOps::NAME_CookerBuildObject #else FName() #endif );
1468 Объявляет — TGuardValue<bool> ScopedIsCookerLoadingPackage(GIsCookerLoadingPackage, true);
1470 Объявляет — UE::Cook::CookPackageSplitter::FPopulateContextData PopulateData;
1471 Объявляет — ICookPackageSplitter::FPopulateContext PopulateContext(PopulateData);
1472 Записывает в PopulateData.OwnerPackage значение GetOwnerPackage()
1473 Записывает в PopulateData.OwnerObject значение LocalSplitDataObject
1474 Записывает в PopulateData.TargetGeneratedPackage значение &SplitterInfo
1476 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1477 Объявляет — bool bPopulateSucceeded = CookPackageSplitterInstance->PopulateGeneratedPackage( // Bug in the deprecated API: First argument was supposed to be OwnerPackage, but we were passing in the target generated package // Keep passing in the target generated package in the deprecated version. This is fixed in the new API function. PopulateData.TargetGeneratedPackage->Package, PopulateData.OwnerObject, *PopulateData.TargetGeneratedPackage, PopulateData.ObjectsToMove, PopulateData.KeepReferencedPackages);
1483 Вызывает CookPackageSplitterInstance->WarnIfDeprecatedVirtualNotCalled(TEXT("PopulateGeneratedPackage"))
1484 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1485 Записывает в bPopulateSucceeded значение CookPackageSplitterInstance->PopulateGeneratedPackage(PopulateContext) && bPopulateSucceeded
1487 Если (!bPopulateSucceeded)
1489   Вызывает UE_LOGF(LogCook, Error, "CookPackageSplitter returned false from PopulateGeneratedPackage. Splitter=%ls" "\nGeneratedPackage: %ls", *GetSplitDataObjectName().ToString(), *Info.GetPackageName())
1492   Возвращает false
1495 Вызывает OutObjectsToMove.Append(PopulateData.ObjectsToMove)
1496 Вызывает Info.AddKeepReferencedPackages(*this, PopulateData.KeepReferencedPackages)
1497 Вызывает Info.BuildResultDependencies.Append(MoveTemp(PopulateData.BuildResultDependencies))
1499 Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls generated package %ls: PopulateGeneratedPackage.", *WriteToString<256>(GetOwner().GetPackageName()), *WriteToString<256>(Info.PackageData->GetPackageName()))
1505 Вызывает Info.SetHasCalledPopulate(true)
1506 Вызывает SetKeepForAllSavedOrGC()
1507 Возвращает true
```

<a id="sym-1119697"></a>

## UE::Cook::FGenerationHelper::StartOwnerSave

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1510 · function

```
void UE::Cook::FGenerationHelper::StartOwnerSave()
```

AST · строки 1510–1521

```
1512 Если (!IsValid())
1514   Завершает вызов без значения
1516 Вызывает UE_LOGF(LogCook, Display, "Splitting Package %ls with splitter %ls acting on object %ls.", *WriteToString<256>(GetOwner().GetPackageName()), *GetRegisteredSplitterType()->GetSplitterDebugName(), *WriteToString<256>(GetSplitDataObjectName()))
1520 Вызывает SetKeepForGeneratorSaveAllPlatforms()
```

<a id="sym-1119698"></a>

## UE::Cook::FGenerationHelper::StartQueueGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1523 · function

```
void UE::Cook::FGenerationHelper::StartQueueGeneratedPackages(UCookOnTheFlyServer & COTFS)
```

AST · строки 1523–1615

```
1525 Если (!IsValid())
1527   Завершает вызов без значения
1529 Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: StartQueueGeneratedPackages.", *WriteToString<256>(GetOwner().GetPackageName()))
1532 Вызывает NotifyStartQueueGeneratedPackages(COTFS, FWorkerId::Local())
1534 Объявляет — bool bLegacyBuildDependencies = COTFS.bLegacyBuildDependencies;
1535 Объявляет — bool bHasPreviousResultsForSomePlatform = false;
1536 Перебор — for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas)
1538   Обновляет bHasPreviousResultsForSomePlatform операцией |= с !PlatformPair.Value.PreviousGeneratedPackages.IsEmpty()
1541 Если (bHasPreviousResultsForSomePlatform)
1543   Объявляет — FPackageData& OwnerPackageData = GetOwner();
1544   Объявляет — TArray<const ITargetPlatform*, TInlineAllocator<1>> PlatformsToCook;
1545   Вызывает OwnerPackageData.GetPlatformsNeedingCommit(PlatformsToCook, COTFS.GetCookPhase())
1547   Перебор — for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas)
1549     Объявляет — const ITargetPlatform* TargetPlatform = PlatformPair.Key;
1550     Объявляет — FPlatformData& PlatformData = PlatformPair.Value;
1551     Объявляет — TMap<FName, FAssetPackageData>& PreviousGeneratedPackages = PlatformData.PreviousGeneratedPackages;
1552     Если (PreviousGeneratedPackages.IsEmpty())
1554       Переходит к следующей итерации — continue;
1557     Если (!PlatformsToCook.Contains(TargetPlatform))
1559       Переходит к следующей итерации — continue;
1562     Объявляет — TSet<FName> RemainingPreviousPackages;
1563     Вызывает RemainingPreviousPackages.Reserve(PreviousGeneratedPackages.Num())
1564     Перебор — for (const TPair<FName, FAssetPackageData>& Pair : PreviousGeneratedPackages)
1566       Вызывает RemainingPreviousPackages.Add(Pair.Key)
1569     Объявляет — int32 NumLegacyIterativeUnmodified = 0;
1570     Объявляет — int32 NumLegacyIterativeModified = 0;
1571     Объявляет — int32 NumLegacyIterativeRemoved = 0;
1572     Объявляет — int32 NumLegacyIterativePrevious = RemainingPreviousPackages.Num();
1574     Перебор — for (FCookGenerationInfo& GeneratedInfo : PackagesToGenerate)
1576       Объявляет — FName GeneratedPackageName = GeneratedInfo.PackageData->GetPackageName();
1577       Объявляет — FAssetPackageData* PreviousAssetData = PreviousGeneratedPackages.Find(GeneratedPackageName);
1578       Вызывает RemainingPreviousPackages.Remove(GeneratedPackageName)
1579       Если (PreviousAssetData)
1581         Если (bLegacyBuildDependencies)
1583           Объявляет — bool bLegacyIterativeUnmodified;
1584           Вызывает GeneratedInfo.LegacyIterativeCookValidateOrClear(*this, TargetPlatform, PreviousAssetData->GetPackageSavedHash(), bLegacyIterativeUnmodified)
1586           Операция — ++(bLegacyIterativeUnmodified ? NumLegacyIterativeUnmodified : NumLegacyIterativeModified)
1588         Иначе
1592           Вызывает PreviousAssetData->SetPackageSavedHash(GeneratedInfo.PackageHash)
1596     Если (!RemainingPreviousPackages.IsEmpty())
1598       Записывает в NumLegacyIterativeRemoved значение RemainingPreviousPackages.Num()
1599       Перебор — for (FName PreviousPackageName : RemainingPreviousPackages)
1601         Вызывает COTFS.DeleteOutputForPackage(PreviousPackageName, TargetPlatform)
1605     Если (bLegacyBuildDependencies)
1607       Вызывает UE_LOGF(LogCook, Display, "Found %d cooked package(s) in package store for generator package %ls.", NumLegacyIterativePrevious, *WriteToString<256>(GetOwner().GetPackageName()))
1610       Вызывает UE_LOGF(LogCook, Display, "Keeping %d. Recooking %d. Removing %d.", NumLegacyIterativeUnmodified, NumLegacyIterativeModified, NumLegacyIterativeRemoved)
```

<a id="sym-1119699"></a>

## UE::Cook::FGenerationHelper::NotifyStartQueueGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1617 · function

```
void UE::Cook::FGenerationHelper::NotifyStartQueueGeneratedPackages(UCookOnTheFlyServer & COTFS,FWorkerId SourceWorkerId)
```

AST · строки 1617–1629

```
1623 Если (!COTFS.CookWorkerClient)
1625   Записывает в GetOwnerInfo().SavedOnWorker значение SourceWorkerId
1626   Вызывает SetKeepForCompletedAllSavesMessage()
1628 Вызывает SetKeepForQueueResults()
```

<a id="sym-1119700"></a>

## UE::Cook::FGenerationHelper::FDirectorAPI::HasStartedQueueGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1631 · function

```
bool UE::Cook::FGenerationHelper::FDirectorAPI::HasStartedQueueGeneratedPackages() const
```

Границы Ctags · строки 1631–1634

```
1633 Возвращает GenerationHelper.GetOwnerInfo().SavedOnWorker.IsValid()
```

<a id="sym-1119701"></a>

## UE::Cook::FGenerationHelper::EndQueueGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1636 · function

```
void UE::Cook::FGenerationHelper::EndQueueGeneratedPackages(UCookOnTheFlyServer & COTFS)
```

AST · строки 1636–1644

```
1638 Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: EndQueueGeneratedPackages.", *WriteToString<256>(GetOwner().GetPackageName()))
1641 Записывает в bHasFinishedQueueGeneratedPackages значение true
1642 Вызывает SetKeepForQueueResults()
1643 Вызывает COTFS.WorkerRequests->EndQueueGeneratedPackages(COTFS, *this)
```

<a id="sym-1119702"></a>

## UE::Cook::FGenerationHelper::EndQueueGeneratedPackagesOnDirector

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1646 · function

```
void UE::Cook::FGenerationHelper::EndQueueGeneratedPackagesOnDirector(UCookOnTheFlyServer & COTFS,FWorkerId SourceWorkerId)
```

AST · строки 1646–1683

```
1648 Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: EndQueueGeneratedPackagesOnDirector.", *WriteToString<256>(GetOwner().GetPackageName()))
1653 Записывает в bHasFinishedQueueGeneratedPackages значение true
1661 Вызывает COTFS.PackageDatas->GetRequestQueue().AddRequestFenceListener(GetOwner().GetPackageName())
1662 Вызывает SetKeepForQueueResults()
1667 Вызывает SetKeepForCompletedAllSavesMessage()
1668 Записывает в GetOwnerInfo().SavedOnWorker значение SourceWorkerId
1672 Объявляет — FPackageData& OwnerPackageData = GetOwner();
1673 Объявляет — FCookGenerationInfo& LocalOwnerInfo = GetOwnerInfo();
1674 Перебор — for (TPair<const ITargetPlatform*, FCookGenerationInfo::FPlatformData>& PlatformPair : LocalOwnerInfo.PlatformDatas)
1677   Объявляет — const ITargetPlatform* TargetPlatform = PlatformPair.Key;
1678   Если (OwnerPackageData.HasCookedPlatform(TargetPlatform, true /* bIncludeFailed */))
1680     Вызывает PlatformPair.Value.SetHasSaved(*this, LocalOwnerInfo, TargetPlatform, true /* bValue */, SourceWorkerId)
```

<a id="sym-1119703"></a>

## UE::Cook::FGenerationHelper::OnRequestFencePassed

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1685 · function

```
void UE::Cook::FGenerationHelper::OnRequestFencePassed(UCookOnTheFlyServer & COTFS)
```

AST · строки 1685–1739

```
1688 Вызывает check(!COTFS.CookWorkerClient)
1690 Объявляет — const ITargetPlatform* FirstNotSkippedTargetPlatform = nullptr;
1691 Перебор — for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas)
1693   Объявляет — const ITargetPlatform* TargetPlatform = PlatformPair.Key;
1694   Объявляет — FPlatformData& PlatformData = PlatformPair.Value;
1695   Если (OwnerInfo.FindCheckedPlatformData(TargetPlatform).IsIncrementallySkipped())
1699     Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: RequestFencePassed and found to be entirely incrementally skipped for %ls.", *WriteToString<256>(GetOwner().GetPackageName()), *TargetPlatform->PlatformName())
1702     Вызывает PlatformData.ClearKeepForIncremental(*this, TargetPlatform)
1703     Вызывает PlatformData.PreviousGeneratedPackages.Empty()
1705   Иначе
1707     Записывает в FirstNotSkippedTargetPlatform значение FirstNotSkippedTargetPlatform ? FirstNotSkippedTargetPlatform : TargetPlatform
1712 Если (bHasFinishedQueueGeneratedPackages)
1721   Вызывает OnNumSavedUpdated()
1723   Если (COTFS.CookDirector)
1725     Объявляет — FName PackageName = GetOwner().GetPackageName();
1726     Объявляет — FGeneratorEventMessage Message(EGeneratorEvent::QueuedGeneratedPackagesFencePassed, PackageName);
1727     Вызывает COTFS.CookDirector->BroadcastMessage(MoveTemp(Message), ECookBroadcastTiming::AfterAssignPackages)
1729   Вызывает OnQueuedGeneratedPackagesFencePassed(COTFS)
1731 Иначе
1733   Если (FirstNotSkippedTargetPlatform)
1735     Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: RequestFencePassed, but not yet HasFinishedQueueGeneratedPackages.", *WriteToString<256>(GetOwner().GetPackageName()))
```

<a id="sym-1119704"></a>

## UE::Cook::FGenerationHelper::OnSkipSaveExistingGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1741 · function

```
void UE::Cook::FGenerationHelper::OnSkipSaveExistingGenerator()
```

AST · строки 1741–1747

```
1743 Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: SkipSaveExistingGenerator.", *WriteToString<256>(GetOwner().GetPackageName()))
1745 Записывает в bSkipSaveExistingGenerator значение true
1746 Записывает в bSaveGenerator значение false
```

<a id="sym-1119705"></a>

## UE::Cook::FGenerationHelper::OnQueuedGeneratedPackagesFencePassed

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1749 · function

```
void UE::Cook::FGenerationHelper::OnQueuedGeneratedPackagesFencePassed(UCookOnTheFlyServer & COTFS)
```

AST · строки 1749–1765

```
1751 Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: RequestFencePassed, and HasFinishedQueueGeneratedPackages.", *WriteToString<256>(GetOwner().GetPackageName()))
1754 Записывает в bQueuedGeneratedPackagesFencePassed значение true
1755 Вызывает ClearKeepForQueueResults()
1759 Перебор — for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas)
1761   Объявляет — FPlatformData& PlatformData = PlatformPair.Value;
1762   Вызывает PlatformData.ClearKeepForIncremental(*this, PlatformPair.Key)
1763   Вызывает PlatformData.PreviousGeneratedPackages.Empty()
```

<a id="sym-1119706"></a>

## UE::Cook::FGenerationHelper::TryCreateGeneratedPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1767 · function

```
UPackage * UE::Cook::FGenerationHelper::TryCreateGeneratedPackage(FCookGenerationInfo & GeneratedInfo,bool bResetToEmpty)
```

AST · строки 1767–1826

```
1769 Если (!IsValid())
1771   Возвращает nullptr
1774 Объявляет — FPackageData& GeneratedPackageData = *GeneratedInfo.PackageData;
1775 Объявляет — const FString GeneratedPackageName = GeneratedPackageData.GetPackageName().ToString();
1776 Объявляет — UPackage* LocalOwnerPackage = FindOrLoadOwnerPackage(GetOwner().GetPackageDatas().GetCookOnTheFlyServer());
1777 Если (!LocalOwnerPackage)
1779   Вызывает UE_LOGF(LogCook, Error, "TryCreateGeneratedPackage: could not load ParentGeneratorPackage %ls for GeneratedPackage %ls", *GetOwner().GetPackageName().ToString(), *GeneratedPackageName)
1782   Возвращает nullptr
1785 Объявляет — UPackage* GeneratedPackage = FindObject<UPackage>(nullptr, *GeneratedPackageName);
1786 Если (GeneratedPackage)
1793   Если (bResetToEmpty && GetCookPackageSplitterInstance()->RequiresEmptyPackageBeforePopulate(GeneratedPackage))
1795     Объявляет — TArray<UObject*> ExistingObjects;
1796     Вызывает GetObjectsWithPackage(GeneratedPackage, ExistingObjects, EGetObjectsFlags::None)
1797     Если (!ExistingObjects.IsEmpty())
1799       Объявляет — UObject* TransientPackage = GetTransientPackage();
1800       Перебор — for (UObject* Existing : ExistingObjects)
1802         Вызывает Existing->Rename(nullptr, TransientPackage, REN_DontCreateRedirectors)
1807 Иначе
1809   Ветка препроцессора — #if ENABLE_COOK_STATS
1810     Операция — ++DetailedCookStats::NumRequestedLoads
1815   Вызывает UE_TRACK_REFERENCING_PACKAGE_SCOPED(GetOwner().GetPackageName(), PackageAccessTrackingOps::NAME_PostLoad)
1816   Записывает в GeneratedPackage значение CreatePackage(*GeneratedPackageName)
1817   Вызывает GeneratedPackage->SetLoadedPath(FPackagePath::FromPackageNameChecked(GeneratedPackageName))
1820 Вызывает GeneratedPackage->SetSavedHash(GeneratedInfo.PackageHash)
1821 Вызывает GeneratedPackage->SetPersistentGuid(LocalOwnerPackage->GetPersistentGuid())
1822 Вызывает GeneratedPackage->SetPackageFlags(PKG_CookGenerated)
1823 Вызывает GeneratedInfo.SetHasCreatedPackage(true)
1825 Возвращает GeneratedPackage
```

<a id="sym-1119707"></a>

## UE::Cook::FGenerationHelper::FinishGeneratorPlatformSave

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1828 · function

```
void UE::Cook::FGenerationHelper::FinishGeneratorPlatformSave(FPackageData & PackageData,bool bFirstPlatform,TArray<FAssetDependency> & OutPackageDependencies)
```

AST · строки 1828–1872

```
1831 Вызывает ConditionalInitialize()
1833 Объявляет — FCookGenerationInfo* Info = &GetOwnerInfo();
1834 Объявляет — UCookOnTheFlyServer& COTFS = Info->PackageData->GetPackageDatas().GetCookOnTheFlyServer();
1838 Вызывает COTFS.AssetRegistry->GetDependencies(PackageData.GetPackageName(), OutPackageDependencies, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Game)
1841 Вызывает OutPackageDependencies.Reserve(PackagesToGenerate.Num())
1842 Перебор — for (FCookGenerationInfo& GeneratedInfo : GetPackagesToGenerate())
1844   Объявляет — FAssetDependency& Dependency = OutPackageDependencies.Emplace_GetRef();
1845   Записывает в Dependency.AssetId значение FAssetIdentifier(GeneratedInfo.PackageData->GetPackageName())
1846   Записывает в Dependency.Category значение UE::AssetRegistry::EDependencyCategory::Package
1857   Записывает в Dependency.Properties значение UE::AssetRegistry::EDependencyProperty::None
1858   Если (GeneratedInfo.IsCopyChunkAssignmentFromGenerator())
1860     Обновляет Dependency.Properties операцией |= с UE::AssetRegistry::EDependencyProperty::Game
1864 Если (bFirstPlatform)
1866   Вызывает FetchExternalActorDependencies()
1867   Вызывает COTFS.RecordExternalActorDependencies(GetExternalActorDependencies())
1870 Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: Generator package saved.", *WriteToString<256>(GetOwner().GetPackageName()))
```

<a id="sym-1119708"></a>

## UE::Cook::FGenerationHelper::FinishGeneratedPlatformSave

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1874 · function

```
void UE::Cook::FGenerationHelper::FinishGeneratedPlatformSave(FPackageData & PackageData,const ITargetPlatform * TargetPlatform,FAssetPackageData & OutAssetPackageData,TArray<FAssetDependency> & OutDependencies,FBuildResultDependenciesMap & OutBuildResultDependencies)
```

AST · строки 1874–1989

```
1878 Вызывает check(TargetPlatform)
1879 Вызывает ConditionalInitialize()
1881 Объявляет — FCookGenerationInfo* Info = FindInfo(PackageData);
1882 Если (!Info)
1884   Вызывает UE_LOGF(LogCook, Error, "GeneratedInfo missing for package %ls.", *PackageData.GetPackageName().ToString())
1886   Завершает вызов без значения
1888 Объявляет — UCookOnTheFlyServer& COTFS = Info->PackageData->GetPackageDatas().GetCookOnTheFlyServer();
1890 Объявляет — FCookGenerationInfo::FPlatformData& InfoPlatformData = Info->FindCheckedPlatformData(TargetPlatform);
1893 Объявляет — FThreadSafeSet<FName>& NeverCookPackageList = GetOwner().GetPackageDatas().GetCookOnTheFlyServer().PackageTracker->NeverCookPackageList;
1894 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
1896 Перебор — for (const FAssetDependency& Dependency : Info->PackageDependencies)
1899   Объявляет — bool bIsBuildDependency = EnumHasAnyFlags(Dependency.Properties, UE::AssetRegistry::EDependencyProperty::Build);
1900   Если (bIsBuildDependency)
1902     Объявляет — TArray<FAssetDependency> PackageDependencies;
1903     Вызывает AssetRegistry.GetDependencies(FAssetIdentifier(Dependency.AssetId.PackageName), PackageDependencies, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Game)
1906     Перебор — for (const FAssetDependency& PackageDependency : PackageDependencies)
1908       Объявляет — TStringBuilder<256> PackageDependencyName(InPlace, PackageDependency.AssetId.PackageName);
1916       Если (FPackageName::IsScriptPackage(PackageDependencyName))
1918         Вызывает OutDependencies.Add(PackageDependency)
1919         Переходит к следующей итерации — continue;
1922       Объявляет — FString ExtensionStr;
1923       Если (!AssetRegistry.DoesPackageExistOnDisk(PackageDependency.AssetId.PackageName, nullptr, &ExtensionStr))
1926         Переходит к следующей итерации — continue;
1928       Объявляет — EPackageExtension Extension = FPackagePath::ParseExtension(ExtensionStr);
1929       Если (Extension == EPackageExtension::Map)
1931         Переходит к следующей итерации — continue;
1934       Вызывает OutDependencies.Add(PackageDependency)
1939   Объявляет — bool bNeverCookedPackage = NeverCookPackageList.Contains(Dependency.AssetId.PackageName);
1940   Объявляет — bool bIsGameDependency = EnumHasAnyFlags(Dependency.Properties, UE::AssetRegistry::EDependencyProperty::Game);
1941   Если (bIsGameDependency || bNeverCookedPackage)
1943     Вызывает OutDependencies.Add(Dependency)
1948 Записывает в OutBuildResultDependencies значение Info->BuildResultDependencies
1951 Объявляет — TSet<UClass*> PackageClasses;
1952 Объявляет — UPackage* Package = PackageData.GetPackage();
1953 Вызывает check(Package)
1954 Вызывает ForEachObjectWithPackage(Package, [&PackageClasses, Package](UObject* Object) { UClass* Class = Object->GetClass(); if (!Class->IsInPackage(Package)) // Imported classes list does not include classes in the package { PackageClasses.Add(Object->GetClass()); } return true; })
1963 Объявляет — TArray<FName> ImportedClasses;
1964 Вызывает ImportedClasses.Reserve(PackageClasses.Num())
1965 Перебор — for (UClass* Class : PackageClasses)
1967   Объявляет — TStringBuilder<256> ClassPath;
1968   Вызывает Class->GetPathName(nullptr, ClassPath)
1969   Вызывает ImportedClasses.Add(FName(ClassPath))
1971 Вызывает ImportedClasses.Sort(FNameLexicalLess())
1973 Объявляет — FAssetPackageData& AssetPackageData = InfoPlatformData.AssetPackageData.Emplace();
1974 Записывает в AssetPackageData.FileVersionUE значение GPackageFileUEVersion
1975 Записывает в AssetPackageData.FileVersionLicenseeUE значение GPackageFileLicenseeUEVersion
1976 Вызывает AssetPackageData.SetIsLicenseeVersion(FEngineVersion::Current().IsLicenseeVersion())
1978 Вызывает AssetPackageData.SetPackageLocation(FPackageName::EPackageLocationFilter::IoDispatcher)
1979 Записывает в AssetPackageData.Extension значение FPackagePath::ParseExtension( WriteToString<256>(PackageData.GetFileName()))
1981 Вызывает AssetPackageData.SetPackageSavedHash(Info->PackageHash)
1982 Записывает в AssetPackageData.ImportedClasses значение MoveTemp(ImportedClasses)
1984 Записывает в OutAssetPackageData значение AssetPackageData
1986 Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls generated package %ls: Generated package saved for platform %ls.", *WriteToString<256>(GetOwner().GetPackageName()), *WriteToString<256>(Info->PackageData->GetPackageName()), *TargetPlatform->PlatformName())
```

<a id="sym-1119709"></a>

## UE::Cook::FGenerationHelper::FinishGeneratedPlatformSave::__anon4254a7bf0702

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1955 · function

```
UE::Cook::FGenerationHelper::FinishGeneratedPlatformSave::__anon4254a7bf0702(UObject* Object)
```

Лямбда AST · строки 1955–1962

```
1954 Захват лямбды — [&PackageClasses, Package]
1956 Объявляет — UClass* Class = Object->GetClass();
1957 Если (!Class->IsInPackage(Package))
1959   Вызывает PackageClasses.Add(Object->GetClass())
1961 Возвращает true
```

<a id="sym-1119710"></a>

## UE::Cook::FGenerationHelper::GetAssetPackageData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 1991 · function

```
const FAssetPackageData * UE::Cook::FGenerationHelper::GetAssetPackageData(FName PackageName,const ITargetPlatform * TargetPlatform)
```

AST · строки 1991–2019

```
1993 Объявляет — FPlatformData* PlatformData = PlatformDatas.Find(TargetPlatform);
1994 Если (PlatformData)
1996   Объявляет — const FAssetPackageData* Result = PlatformData->PreviousGeneratedPackages.Find(PackageName);
1997   Если (Result)
1999     Возвращает Result
2003 Объявляет — FCookGenerationInfo* Info = FindInfoNoInitialize(PackageName);
2004 Если (!Info || Info->IsGenerator())
2006   Возвращает nullptr
2009 Объявляет — FCookGenerationInfo::FPlatformData* InfoPlatformData = Info->PlatformDatas.Find(TargetPlatform);
2010 Если (InfoPlatformData)
2012   Объявляет — const FAssetPackageData* Result = InfoPlatformData->AssetPackageData.GetPtrOrNull();
2013   Если (Result)
2015     Возвращает Result
2018 Возвращает nullptr
```

<a id="sym-1119711"></a>

## UE::Cook::FGenerationHelper::GetAssetPackageDataAnyPlatform

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2021 · function

```
const FAssetPackageData * UE::Cook::FGenerationHelper::GetAssetPackageDataAnyPlatform(FName PackageName)
```

AST · строки 2021–2047

```
2023 Перебор — for (const TPair<const ITargetPlatform*, FPlatformData>& Pair : PlatformDatas)
2025   Объявляет — const FAssetPackageData* Result = Pair.Value.PreviousGeneratedPackages.Find(PackageName);
2026   Если (Result)
2028     Возвращает Result
2032 Объявляет — FCookGenerationInfo* Info = FindInfoNoInitialize(PackageName);
2033 Если (!Info || Info->IsGenerator())
2035   Возвращает nullptr
2038 Перебор — for (const TPair<const ITargetPlatform*, FCookGenerationInfo::FPlatformData>& InfoPair : Info->PlatformDatas)
2040   Объявляет — const FAssetPackageData* Result = InfoPair.Value.AssetPackageData.GetPtrOrNull();
2041   Если (Result)
2043     Возвращает Result
2046 Возвращает nullptr
```

<a id="sym-1119712"></a>

## UE::Cook::FGenerationHelper::GetPackageDigest

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2049 · function

```
UE::EditorDomain::FPackageDigest UE::Cook::FGenerationHelper::GetPackageDigest(FName PackageName,const ITargetPlatform * TargetPlatform)
```

AST · строки 2049–2057

```
2051 Объявляет — const FAssetPackageData* AssetPackageData = GetAssetPackageData(PackageName, TargetPlatform);
2052 Если (!AssetPackageData)
2054   Возвращает UE::EditorDomain::FPackageDigest()
2056 Возвращает UE::EditorDomain::CalculatePackageDigest(*AssetPackageData, PackageName)
```

<a id="sym-1119713"></a>

## UE::Cook::FGenerationHelper::ResetSaveState

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2059 · function

```
void UE::Cook::FGenerationHelper::ResetSaveState(FCookGenerationInfo & Info,UPackage * Package,EStateChangeReason ReleaseSaveReason,EPackageState NewState)
```

AST с фрагментами · строки 2059–2239

```
2062 Вызывает ConditionalInitialize()
2065 Объявляет — TRefCountPtr<FGenerationHelper> LocalRefCount = this;
2067 Если (Info.PackageData->GetSaveSubState() > ESaveSubState::Generation_CallPreSave)
2069   Объявляет — UObject* SplitObject = GetWeakSplitDataObject();
2070   Объявляет — UPackage* LocalOwnerPackage = Info.IsGenerator() ? Package : GetOwnerPackage();
2071   Если (!SplitObject || !Package || !LocalOwnerPackage)
2073     Вызывает UE_LOGF(LogCook, Warning, "PackageSplitter: %ls on %ls was GarbageCollected before we finished saving it. This prevents us from calling PostSave and may corrupt other packages that it altered during Populate. Splitter=%ls.", (!Package ? TEXT("UPackage") : (!LocalOwnerPackage ? TEXT("ParentGenerator UPackage") : TEXT("SplitDataObject"))), *Info.GetPackageName(), *GetSplitDataObjectName().ToString())
2080   Иначе
2082     Объявляет — UE::Cook::FScopedCookActivePackage ScopedActivePackage(GetOwner().GetPackageName(), #if UE_WITH_OBJECT_HANDLE_TRACKING PackageAccessTrackingOps::NAME_CookerBuildObject #else FName() #endif );
2089     Объявляет — TGuardValue<bool> ScopedIsCookerLoadingPackage(GIsCookerLoadingPackage, true);
2091     Объявляет — UE::Cook::CookPackageSplitter::FPopulateContextData PopulateData;
2092     Объявляет — ICookPackageSplitter::FPopulateContext PopulateContext(PopulateData);
2093     Записывает в PopulateData.OwnerPackage значение LocalOwnerPackage
2094     Записывает в PopulateData.OwnerObject значение SplitObject
2095     Объявляет — ICookPackageSplitter* LocalSplitterInstance = GetCookPackageSplitterInstance();
2096     Если (Info.IsGenerator())
2099       Если (IsSaveGenerator())
2101         Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2102         Вызывает LocalSplitterInstance->PostSaveGeneratorPackage(PopulateData.OwnerPackage, PopulateData.OwnerObject)
2103         Вызывает LocalSplitterInstance->WarnIfDeprecatedVirtualNotCalled(TEXT("PostSaveGeneratorPackage"))
2104         Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2105         Вызывает LocalSplitterInstance->PostSaveGeneratorPackage(PopulateContext)
2108     Иначе
2110       Объявляет — ICookPackageSplitter::FGeneratedPackageForPopulate PopulateInfo;
2111       Записывает в PopulateInfo.RelativePath значение Info.RelativePath
2112       Записывает в PopulateInfo.GeneratedRootPath значение Info.GeneratedRootPath
2113       Записывает в PopulateInfo.bCreatedAsMap значение Info.IsCreateAsMap()
2114       Записывает в PopulateInfo.Package значение Package
2115       Записывает в PopulateData.TargetGeneratedPackage значение &PopulateInfo
2116       Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2117       Вызывает LocalSplitterInstance->PostSaveGeneratedPackage(PopulateData.OwnerPackage, PopulateData.OwnerObject, *PopulateData.TargetGeneratedPackage)
2119       Вызывает LocalSplitterInstance->WarnIfDeprecatedVirtualNotCalled(TEXT("PostSaveGeneratedPackage"))
2120       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2121       Вызывает LocalSplitterInstance->PostSaveGeneratedPackage(PopulateContext)
2126 Если (IsTerminalStateChange(ReleaseSaveReason))
2131   Если (Info.IsGenerator())
2133     Перебор — for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas)
2135       Объявляет — const ITargetPlatform* TargetPlatform = PlatformPair.Key;
2136       Объявляет — FPlatformData& PlatformData = PlatformPair.Value;
2137       Вызывает Info.FindCheckedPlatformData(TargetPlatform).SetHasSaved(*this, Info, TargetPlatform, true /* bValue */, FWorkerId::Local())
2142       Вызывает PlatformData.ClearKeepForIncremental(*this, TargetPlatform)
2148       Вызывает PlatformData.ClearKeepForGeneratorSave(*this, TargetPlatform)
2151   Иначе
2154     Вызывает Info.PackageData->SetParentGenerationHelper(nullptr, ReleaseSaveReason, &Info)
2158 Если (Info.HasTakenOverCachedCookedPlatformData())
2162   Объявляет — bool bDemotionAllowed = Info.PackageData->GetCachedObjectsInOuter().Num() == 0 || !IsUseInternalReferenceToAvoidGarbageCollect();
2170   Записывает в bDemotionAllowed значение bDemotionAllowed || NewState == EPackageState::Idle || NewState == EPackageState::AssignedToWorker
2173   Записывает в bDemotionAllowed значение bDemotionAllowed || IsTerminalStateChange(ReleaseSaveReason) || ReleaseSaveReason == EStateChangeReason::DoneForNow || ReleaseSaveReason == EStateChangeReason::Retraction
2175   Если (!bDemotionAllowed)
2177     Объявляет — FString DeletedObjectInOuter(TEXT("<None>"));
2178     Объявляет — int32 NumNulls = 0;
2179     Перебор — for (const TPair<UObject*, FCachedObjectInOuterGeneratorInfo>& Pair : Info.CachedObjectsInOuterInfo)
2181       Объявляет — bool bStillPresent = Info.PackageData->GetCachedObjectsInOuter().ContainsByPredicate( [RawPtr = Pair.Key](const FCachedObjectInOuter& CachedObject) { return CachedObject.Object.Get() == RawPtr; });
2186       Если (!bStillPresent)
2188         Если (NumNulls == 0)
2190           Записывает в DeletedObjectInOuter значение Pair.Value.FullName
2192         Операция — ++NumNulls
2195     Объявляет — UPackage* LocalOwnerPackage = Info.IsGenerator() ? Package : GetOwnerPackage();
2197     Вызывает UE_LOGF(LogCook, Error, "CookPackageSplitter failure: We are demoting a %ls package from save and removing our references that keep its objects loaded." "\nThis will allow the objects to be garbage collected and cause failures in the splitter which expects them to remain loaded." "\n\tPackage=%ls, Splitter=%ls, " "\n\tReleaseSaveReason=%ls, CurrentState=%ls, CurrentSubState=%ls, NewState=%ls," "\n\tPackagePtr=%ls, Package->IsFullyLoaded()=%ls," "\n\tOwnerPackagePtr=%ls, OwnerPackage->IsFullyLoaded()=%ls," "\n\tGetCachedObjectsInOuter->Num()==%d, Num nulls in GetCachedObjectsInOuter==%d, First null=='%ls'", Info.IsGenerator() ? TEXT("generator") : TEXT("generated"), *Info.GetPackageName(), *GetSplitDataObjectName().ToString(), LexToString(ReleaseSaveReason), LexToString(Info.PackageData->GetState()), LexToString(Info.PackageData->GetSaveSubState()), LexToString(NewState), Package == nullptr ? TEXT("<null>") : TEXT("<nonnull>"), *(::LexToString(Package == nullptr ? false : Package->IsFullyLoaded())), LocalOwnerPackage == nullptr ? TEXT("<null>") : TEXT("<nonnull>"), * (::LexToString(LocalOwnerPackage == nullptr ? false : LocalOwnerPackage->IsFullyLoaded())), Info.PackageData->GetCachedObjectsInOuter().Num(), NumNulls, *DeletedObjectInOuter)
2210     Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Display)
2212   Вызывает Info.CachedObjectsInOuterInfo.Empty()
2213   Вызывает Info.SetHasTakenOverCachedCookedPlatformData(false)
2215 Иначе
2215   Если (Info.CachedObjectsInOuterInfo.Num() > 0)
2217     Вызывает UE_LOGF(LogCook, Error, "CookPackageSplitter logic error: A %ls package has !Info.HasTakenOverCachedCookedPlatformData(), but Info.CachedObjectsInOuterInfo.Num() == %d > 0. This should be impossible.\n" "Package=%ls, PackageState=%ls, SaveSubState=%ls", Info.IsGenerator() ? TEXT("generator") : TEXT("generated"), Info.CachedObjectsInOuterInfo.Num(), *Info.GetPackageName(), LexToString(Info.PackageData->GetState()), LexToString(Info.PackageData->GetSaveSubState()))
2221     Вызывает Info.CachedObjectsInOuterInfo.Empty()
2224 Вызывает Info.SetHasIssuedUndeclaredMovedObjectsWarning(false)
2230 Если (!Info.IsGenerator() || DoesGeneratedRequireGenerator() < ICookPackageSplitter::EGeneratedRequiresGenerator::Populate)
2233   Вызывает Info.KeepReferencedPackages.Reset()
2235 Если (Info.IsGenerator())
2237   Вызывает OwnerObjectsToMove.Empty()
```

<a id="sym-1119714"></a>

## UE::Cook::FGenerationHelper::ResetSaveState::__anon4254a7bf0802

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2183 · function

```
UE::Cook::FGenerationHelper::ResetSaveState::__anon4254a7bf0802(const FCachedObjectInOuter& CachedObject)
```

Лямбда AST · строки 2183–2185

```
2182 Захват лямбды — [RawPtr = Pair.Key]
2184 Возвращает CachedObject.Object.Get() == RawPtr
```

<a id="sym-1119715"></a>

## UE::Cook::FGenerationHelper::ShouldRetractionStallRatherThanDemote

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2241 · function

```
bool UE::Cook::FGenerationHelper::ShouldRetractionStallRatherThanDemote(FPackageData & PackageData)
```

AST · строки 2241–2255

```
2243 Объявляет — FCookGenerationInfo* Info = FindInfo(PackageData);
2244 Если (Info)
2246   Если (PackageData.IsInStateProperty(EPackageStateProperty::Saving))
2248     Если (PackageData.GetSaveSubState() > ESaveSubState::Generation_PreMoveCookedPlatformData_WaitingForIsLoaded)
2250       Возвращает true
2254 Возвращает false
```

<a id="sym-1119716"></a>

## UE::Cook::FGenerationHelper::FetchExternalActorDependencies

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2258 · function

```
void UE::Cook::FGenerationHelper::FetchExternalActorDependencies()
```

AST · строки 2258–2300

```
2260 Если (!IsValid())
2262   Завершает вызов без значения
2269 Вызывает ExternalActorDependencies.Reset()
2270 Вызывает IAssetRegistry::GetChecked().GetDependencies(GetOwner().GetPackageName(), ExternalActorDependencies, UE::AssetRegistry::EDependencyCategory::Package)
2272 Перебор — for (const FCookGenerationInfo& Info : PackagesToGenerate)
2274   Вызывает ExternalActorDependencies.Reserve(Info.GetDependencies().Num() + ExternalActorDependencies.Num())
2275   Перебор — for (const FAssetDependency& Dependency : Info.GetDependencies())
2277     Вызывает ExternalActorDependencies.Add(Dependency.AssetId.PackageName)
2280 Вызывает Algo::Sort(ExternalActorDependencies, FNameFastLess())
2281 Вызывает ExternalActorDependencies.SetNum(Algo::Unique(ExternalActorDependencies))
2282 Объявляет — FPackageDatas& PackageDatas = this->GetOwner().GetPackageDatas();
2283 Объявляет — FThreadSafeSet<FName>& NeverCookPackageList = GetOwner().GetPackageDatas().GetCookOnTheFlyServer().PackageTracker->NeverCookPackageList;
2289 Вызывает ExternalActorDependencies.RemoveAll([&PackageDatas, &NeverCookPackageList](FName PackageName) { FPackageData* PackageData = PackageDatas.TryAddPackageDataByPackageName(PackageName); if (!PackageData) { return true; } bool bIsNeverCook = NeverCookPackageList.Contains(PackageData->GetPackageName()); return !bIsNeverCook; })
2299 Вызывает ExternalActorDependencies.Shrink()
```

<a id="sym-1119717"></a>

## UE::Cook::FGenerationHelper::FetchExternalActorDependencies::__anon4254a7bf0902

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2290 · function

```
UE::Cook::FGenerationHelper::FetchExternalActorDependencies::__anon4254a7bf0902(FName PackageName)
```

Лямбда AST · строки 2290–2298

```
2289 Захват лямбды — [&PackageDatas, &NeverCookPackageList]
2291 Объявляет — FPackageData* PackageData = PackageDatas.TryAddPackageDataByPackageName(PackageName);
2292 Если (!PackageData)
2294   Возвращает true
2296 Объявляет — bool bIsNeverCook = NeverCookPackageList.Contains(PackageData->GetPackageName());
2297 Возвращает !bIsNeverCook
```

<a id="sym-1119718"></a>

## UE::Cook::FGenerationHelper::SetPreviousGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2302 · function

```
void UE::Cook::FGenerationHelper::SetPreviousGeneratedPackages(const ITargetPlatform * TargetPlatform,TMap<FName,FAssetPackageData> && Packages)
```

AST · строки 2302–2310

```
2304 Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: SetPreviousGeneratedPackages with %d generated packages for platform %ls.", *WriteToString<256>(GetOwner().GetPackageName()), Packages.Num(), *TargetPlatform->PlatformName())
2307 Объявляет — FPlatformData& PlatformData = FindCheckedPlatformData(TargetPlatform);
2308 Вызывает PlatformData.SetKeepForIncremental(*this, TargetPlatform)
2309 Записывает в PlatformData.PreviousGeneratedPackages значение MoveTemp(Packages)
```

<a id="sym-1119719"></a>

## UE::Cook::AppendWeakPtrsToObjectPtrArray

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2313 · function

```
TArrayView<T * > UE::Cook::AppendWeakPtrsToObjectPtrArray(TArray<T * > & Out,const TArray<TWeakObjectPtr<T>> & In)
```

AST · строки 2313–2326

```
2315 Вызывает Out.Reserve(Out.Num() + In.Num())
2316 Объявляет — int32 StartIndex = Out.Num();
2317 Перебор — for (const TWeakObjectPtr<T>& WeakPtr : In)
2319   Объявляет — T* Object = WeakPtr.Get();
2320   Если (Object)
2322     Вызывает Out.Add(Object)
2325 Возвращает TArrayView<T*>(Out).Mid(StartIndex)
```

<a id="sym-1119720"></a>

## UE::Cook::FGenerationHelper::PreGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2328 · function

```
void UE::Cook::FGenerationHelper::PreGarbageCollect(const TRefCountPtr<FGenerationHelper> & RefcountHeldByCaller,FPackageData & PackageData,TArray<TObjectPtr<UObject>> & GCKeepObjects,TArray<UPackage * > & GCKeepPackages,TArray<FPackageData * > & GCKeepPackageDatas,bool & bOutShouldDemote)
```

AST · строки 2328–2447

```
2332 Записывает в bOutShouldDemote значение false
2333 Если (&PackageData == &GetOwner())
2335   Вызывает PreGarbageCollectGCLifetimeData()
2337 Если (!IsInitialized() || !IsValid())
2339   Завершает вызов без значения
2342 Объявляет — FCookGenerationInfo* InfoPtr = FindInfo(PackageData);
2343 Если (!InfoPtr)
2345   Завершает вызов без значения
2347 Объявляет — FCookGenerationInfo& Info = *InfoPtr;
2349 Если (!IsUseInternalReferenceToAvoidGarbageCollect() && !Info.PackageData->GetIsCookLast())
2353   Если (Info.PackageData->GetSaveSubState() > ESaveSubState::Generation_CallPreSave)
2355     Записывает в bOutShouldDemote значение true
2357   Завершает вызов без значения
2363 Объявляет — bool bKeepingAnyObjects = false;
2364 Объявляет — bool bNeedsGeneratorPackage = false;
2365 Объявляет — FPackageDatas& PackageDatas = PackageData.GetPackageDatas();
2366 Если (&Info == &OwnerInfo)
2370 Иначе
2370   Если (!Info.KeepReferencedPackages.IsEmpty())
2372     Записывает в bKeepingAnyObjects значение true
2373     Перебор — for (UPackage* Package : AppendWeakPtrsToObjectPtrArray(GCKeepPackages, Info.KeepReferencedPackages))
2375       Объявляет — FPackageData* PackageDataOfPackage = PackageDatas.FindPackageDataByPackageName(Package->GetFName());
2376       Если (PackageDataOfPackage)
2378         Вызывает GCKeepPackageDatas.Add(PackageDataOfPackage)
2382 Если (!bCurrentGCHasKeptGeneratorKeepPackages)
2384   Записывает в bCurrentGCHasKeptGeneratorKeepPackages значение true
2385   Если (!OwnerInfo.KeepReferencedPackages.IsEmpty())
2387     Записывает в bNeedsGeneratorPackage значение true
2388     Перебор — for (UPackage* Package : AppendWeakPtrsToObjectPtrArray(GCKeepPackages, OwnerInfo.KeepReferencedPackages))
2390       Объявляет — FPackageData* PackageDataOfPackage = PackageDatas.FindPackageDataByPackageName(Package->GetFName());
2391       Если (PackageDataOfPackage)
2393         Вызывает GCKeepPackageDatas.Add(PackageDataOfPackage)
2400 Если (Info.HasTakenOverCachedCookedPlatformData())
2402   Записывает в bKeepingAnyObjects значение true
2403   Перебор — for (FCachedObjectInOuter& CachedObjectInOuter : Info.PackageData->GetCachedObjectsInOuter())
2405     Объявляет — UObject* Object = CachedObjectInOuter.Object.Get();
2406     Если (Object)
2408       Вызывает GCKeepObjects.Add(Object)
2415 Если (bKeepingAnyObjects || Info.PackageData->GetSaveSubState() > ESaveSubState::Generation_CallPreSave)
2417   Записывает в bNeedsGeneratorPackage значение true
2418   Если (&Info != &OwnerInfo)
2420     Объявляет — UPackage* Package = Info.PackageData->GetPackage();
2421     Если (!Package)
2423       Записывает в Package значение FindObject<UPackage>(nullptr, *Info.PackageData->GetPackageName().ToString())
2425     Если (Package)
2427       Вызывает GCKeepPackages.Add(Package)
2428       Вызывает GCKeepPackageDatas.Add(Info.PackageData)
2433 Если (bNeedsGeneratorPackage && !bCurrentGCHasKeptGeneratorPackage)
2435   Записывает в bCurrentGCHasKeptGeneratorPackage значение true
2436   Объявляет — UPackage* Package = OwnerInfo.PackageData->GetPackage();
2437   Если (!Package)
2439     Записывает в Package значение FindObject<UPackage>(nullptr, *OwnerInfo.PackageData->GetPackageName().ToString())
2441   Если (Package)
2443     Вызывает GCKeepPackages.Add(Package)
2444     Вызывает GCKeepPackageDatas.Add(Info.PackageData)
```

<a id="sym-1119721"></a>

## UE::Cook::FGenerationHelper::PreGarbageCollectGCLifetimeData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2449 · function

```
void UE::Cook::FGenerationHelper::PreGarbageCollectGCLifetimeData()
```

AST · строки 2449–2505

```
2452 Объявляет — uint32 HoldForGCRefCounts = 1;
2453 Обновляет HoldForGCRefCounts операцией += с ReferenceFromKeepForAllSavedOrGC.IsValid() ? 1 : 0
2464 Если (OwnerInfo.PackageData->IsStalled() || OwnerInfo.PackageData->IsInProgress())
2468   Завершает вызов без значения
2470 Перебор — for (FCookGenerationInfo& Info : PackagesToGenerate)
2472   Если (Info.PackageData->IsStalled())
2474     Если (Info.PackageData->GetParentGenerationHelper())
2476       Обновляет HoldForGCRefCounts операцией += с 1
2479   Иначе
2479     Если (Info.PackageData->IsInProgress())
2482       Завершает вызов без значения
2486 Вызывает check(GetRefCount() >= HoldForGCRefCounts)
2487 Если (GetRefCount() > HoldForGCRefCounts)
2491   Завершает вызов без значения
2503 Вызывает Uninitialize()
2504 Записывает в bNeedConfirmGeneratorPackageDestroyed значение IsRequiresGeneratorPackageDestructBeforeResplit()
```

<a id="sym-1119722"></a>

## UE::Cook::FGenerationHelper::PostGarbageCollectGCLifetimeData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2507 · function

```
void UE::Cook::FGenerationHelper::PostGarbageCollectGCLifetimeData(FCookGCDiagnosticContext & Context)
```

AST · строки 2507–2522

```
2509 Если (bNeedConfirmGeneratorPackageDestroyed)
2511   Вызывает VerifyGeneratorPackageGarbageCollected(Context)
2512   Записывает в bNeedConfirmGeneratorPackageDestroyed значение false
2515 Если (!IsInitialized())
2520   Вызывает ClearKeepForAllSavedOrGC()
```

<a id="sym-1119723"></a>

## UE::Cook::FGenerationHelper::TrackGeneratedPackageListedRemotely

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2524 · function

```
void UE::Cook::FGenerationHelper::TrackGeneratedPackageListedRemotely(UCookOnTheFlyServer & COTFS,FPackageData & PackageData,const FIoHash & CurrentPackageHash)
```

AST · строки 2524–2556

```
2527 Если (bReportedManifest)
2529   Если (!FindInfo(PackageData))
2531     Вызывает UE_LOGF(LogCook, Warning, "Unexpected generated package (discovery replication). A remote cookworker reported generated package %ls for generator %ls," " but when TryReportGenerationManifest was called on the CookDirector, this package was not listed." " This is unexpected and causes minor performance problems in the cook.", *PackageData.GetPackageName().ToString(), *GetOwner().GetPackageName().ToString())
2536 Иначе
2538   Если (!FindInfoNoInitialize(PackageData))
2540     Объявляет — bool bGenerator = false;
2541     Вызывает PackagesToGenerate.Emplace(*this, PackageData, bGenerator)
2545 Перебор — for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas)
2547   Объявляет — FPlatformData& PlatformData = PlatformPair.Value;
2548   Объявляет — FAssetPackageData* PreviousAssetData = PlatformData.PreviousGeneratedPackages.Find(PackageData.GetPackageName());
2549   Если (PreviousAssetData)
2553     Вызывает PreviousAssetData->SetPackageSavedHash(CurrentPackageHash)
```

<a id="sym-1119724"></a>

## UE::Cook::FGenerationHelper::MarkPackageSavedRemotely

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2558 · function

```
void UE::Cook::FGenerationHelper::MarkPackageSavedRemotely(UCookOnTheFlyServer & COTFS,FPackageData & PackageData,const ITargetPlatform * TargetPlatform,FWorkerId SourceWorkerId)
```

AST · строки 2558–2567

```
2561 Объявляет — FCookGenerationInfo* Info = FindInfoNoInitialize(PackageData);
2562 Если (Info)
2564   Вызывает Info->FindCheckedPlatformData(TargetPlatform).SetHasSaved(*this, *Info, TargetPlatform, true /* bValue */, SourceWorkerId)
```

<a id="sym-1119725"></a>

## UE::Cook::FGenerationHelper::MarkPackageIncrementallySkipped

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2569 · function

```
void UE::Cook::FGenerationHelper::MarkPackageIncrementallySkipped(FPackageData & PackageData,const ITargetPlatform * TargetPlatform,bool bIncrementallySkipped)
```

AST · строки 2569–2610

```
2572 Объявляет — FCookGenerationInfo* Info = FindInfoNoInitialize(PackageData);
2573 Если (!Info)
2575   Вызывает check(&PackageData != &GetOwner())
2576   Завершает вызов без значения
2579 Объявляет — bool bGenerator = &PackageData == &GetOwner();
2580 Если (bGenerator)
2582   Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: %ls", *WriteToString<256>(GetOwner().GetPackageName()), bIncrementallySkipped ? TEXT("generator found to be entirely incrementally skippable.") : TEXT("generator found to be NOT incrementally skippable. Generation will be reexecuted."))
2588 Иначе
2590   Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls generated package %ls: %ls", *WriteToString<256>(GetOwner().GetPackageName()), *WriteToString<256>(PackageData.GetPackageName()), bIncrementallySkipped ? TEXT("generated package found to be incrementally skippable.") : TEXT("generated package found to be NOT incrementally skippable."))
2597 Если (bIncrementallySkipped)
2599   Объявляет — FCookGenerationInfo::FPlatformData& PlatformData = Info->FindCheckedPlatformData(TargetPlatform);
2600   Вызывает PlatformData.SetHasSaved(*this, *Info, TargetPlatform, true /* bValue */, FWorkerId::Local())
2601   Вызывает PlatformData.SetIncrementallySkipped(true)
2602   Если (bGenerator)
2607     Вызывает GetOwner().GetPackageDatas().GetRequestQueue().AddRequestFenceListener(GetOwner().GetPackageName())
```

<a id="sym-1119726"></a>

## UE::Cook::FGenerationHelper::PostGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2612 · function

```
void UE::Cook::FGenerationHelper::PostGarbageCollect(const TRefCountPtr<FGenerationHelper> & RefcountHeldByCaller,FCookGCDiagnosticContext & Context)
```

AST · строки 2612–2702

```
2614 Вызывает PostGarbageCollectGCLifetimeData(Context)
2615 Записывает в bCurrentGCHasKeptGeneratorPackage значение false
2616 Записывает в bCurrentGCHasKeptGeneratorKeepPackages значение false
2617 Если (!IsInitialized() || !IsValid())
2619   Завершает вызов без значения
2622 Объявляет — FPackageData& Owner = GetOwner();
2623 Если (Owner.IsInStateProperty(EPackageStateProperty::Saving))
2630   Если (!Owner.GetPackage())
2632     Объявляет — UPackage* FoundPackage = FindObject<UPackage>(nullptr, *Owner.GetPackageName().ToString());
2633     Если (FoundPackage)
2635       Вызывает Owner.SetPackage(FoundPackage)
2636       Вызывает UE_LOGF(LogCook, Warning, "CookPackageSplitter's package pointer was unexpectedly set to null by garbage collection while the package is still in the %ls state, %ls substate, but the package is still in memory." "\n\tPackage=%ls, Splitter=%ls.", LexToString(Owner.GetState()), LexToString(Owner.GetSaveSubState()), *Owner.GetPackageName().ToString(), *GetSplitDataObjectName().ToString())
2642   Если (!Owner.GetPackage() || !GetWeakSplitDataObject())
2644     Вызывает UE_LOGF(LogCook, Error, "CookPackageSplitter's %ls was deleted by garbage collection while the package is still in the %ls state, %ls substate. This will break the generation." "\n\tPackage=%ls, Splitter=%ls.", (!Owner.GetPackage() ? TEXT("package") : TEXT("splitter object")), LexToString(Owner.GetState()), LexToString(Owner.GetSaveSubState()), *Owner.GetPackageName().ToString(), *GetSplitDataObjectName().ToString())
2651 Иначе
2651   Если (!IsUseInternalReferenceToAvoidGarbageCollect())
2657     Если (!Owner.IsInProgress() && !Owner.IsKeepReferencedDuringGC())
2659       Вызывает VerifyGeneratorPackageGarbageCollected(Context)
2663 Объявляет — bool bHasIssuedWarning = false;
2664 Перебор — for (FCookGenerationInfo& Info : PackagesToGenerate)
2666   Если (FindObject<UPackage>(nullptr, *Info.PackageData->GetPackageName().ToString()))
2668     Если (!Info.PackageData->IsKeepReferencedDuringGC() && !Info.HasSavedEveryPlatform() && !bHasIssuedWarning)
2670       Вызывает UE_LOGF(LogCook, Warning, "PackageSplitter found a package it generated that was not removed from memory during garbage collection. This will cause errors later during population." "\n\tSplitter=%ls, Generated=%ls.", *GetSplitDataObjectName().ToString(), *Info.GetPackageName())
2676       Вызывает FScopeFindCookReferences(Owner.GetPackageDatas().GetCookOnTheFlyServer())
2678       Вызывает StaticExec(nullptr, *FString::Printf(TEXT("OBJ REFS NAME=%s"), *Info.PackageData->GetPackageName().ToString()))
2682       Записывает в bHasIssuedWarning значение true
2685   Иначе
2687     Вызывает Info.SetHasCreatedPackage(false)
2689   Цикл — for (TArray<TWeakObjectPtr<UPackage>>::TIterator Iter(Info.KeepReferencedPackages); Iter; ++Iter)
2691     Объявляет — const TWeakObjectPtr<UPackage>& KeepPtr = *Iter;
2692     Если (!KeepPtr.Get())
2694       Вызывает UE_LOGF(LogCook, Warning, "PackageSplitter returned a package in OutKeepReferencedPackages that the cooker tried to keep referenced, but it was removed by garbage collection anyway." " This might cause errors during save of the generated packages." "\n\tSplitter=%ls, Generated=%ls.", *GetSplitDataObjectName().ToString(), *Info.GetPackageName())
2698       Вызывает Iter.RemoveCurrentSwap()
```

<a id="sym-1119727"></a>

## UE::Cook::FGenerationHelper::VerifyGeneratorPackageGarbageCollected

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2704 · function

```
void UE::Cook::FGenerationHelper::VerifyGeneratorPackageGarbageCollected(FCookGCDiagnosticContext & Context)
```

AST · строки 2704–2733

```
2706 Объявляет — FString GeneratorPackageName = GetOwner().GetPackageName().ToString();
2707 Объявляет — UPackage* LocalOwnerPackage = FindObject<UPackage>(nullptr, *GeneratorPackageName);
2708 Если (LocalOwnerPackage)
2710   Объявляет — bool bWillRetry = false;
2711   Записывает в bWillRetry значение Context.TryRequestGCWithHistory() || bWillRetry
2712   Записывает в bWillRetry значение Context.TryRequestFullGC() || bWillRetry
2713   Если (!bWillRetry)
2716     Объявляет — FString Identifier;
2717     Если (!SplitDataObjectName.IsNone())
2719       Записывает в Identifier значение FString::Printf(TEXT("Splitter=%s"), *SplitDataObjectName.ToString())
2721     Иначе
2723       Записывает в Identifier значение FString::Printf(TEXT("GeneratorPackage=%s"), *GeneratorPackageName)
2725     Вызывает UE_LOGF(LogCook, Error, "PackageSplitter found the Generator package still in memory after it should have been deleted by GC." "\n\tThis is unexpected since garbage has been collected and the package should have been unreferenced so it should have been collected, and will break population of Generated packages." "\n\tSplitter=%ls", *Identifier)
2727     Объявляет — EReferenceChainSearchMode SearchMode = EReferenceChainSearchMode::Shortest | EReferenceChainSearchMode::PrintAllResults | EReferenceChainSearchMode::FullChain;
2730     Объявляет — FReferenceChainSearch RefChainSearch(LocalOwnerPackage, SearchMode, ELogVerbosity::Display);
```

<a id="sym-1119728"></a>

## UE::Cook::FGenerationHelper::UpdateSaveAfterGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2735 · function

```
void UE::Cook::FGenerationHelper::UpdateSaveAfterGarbageCollect(const FPackageData & PackageData,bool & bInOutDemote)
```

AST · строки 2735–2842

```
2737 Если (!IsInitialized() || !IsValid())
2739   Завершает вызов без значения
2741 Объявляет — FCookGenerationInfo* Info = FindInfo(PackageData);
2742 Если (!Info)
2744   Записывает в bInOutDemote значение true
2745   Завершает вызов без значения
2748 Если (!Info->IsGenerator())
2750   Объявляет — UPackage* LocalOwnerPackage = OwnerPackage.Get();
2751   Если (!LocalOwnerPackage || !LocalOwnerPackage->IsFullyLoaded())
2753     Если (IsUseInternalReferenceToAvoidGarbageCollect() && Info->HasTakenOverCachedCookedPlatformData())
2755       Вызывает UE_LOGF(LogCook, Error, "The generator package of a generated package was unloaded during garbage collection after the generated package started generating. " "This will cause errors during save of the generated package." "\n\tSplitter=%ls, Generated=%ls" "\n\tGeneratorPackage=%ls, GeneratorPackage->IsFullyLoaded()=%ls", *GetSplitDataObjectName().ToString(), *Info->PackageData->GetPackageName().ToString(), LocalOwnerPackage == nullptr ? TEXT("<null>") : TEXT("<nonnull>"), *(::LexToString(LocalOwnerPackage == nullptr ? false : LocalOwnerPackage->IsFullyLoaded())))
2762     Записывает в bInOutDemote значение true
2763     Завершает вызов без значения
2767 Если (bInOutDemote && IsUseInternalReferenceToAvoidGarbageCollect() && Info->HasTakenOverCachedCookedPlatformData())
2776   Объявляет — FString DeletedObject;
2777   Если (!PackageData.GetPackage())
2779     Записывает в DeletedObject значение FString::Printf(TEXT("UPackage %s"), *PackageData.GetPackageName().ToString())
2781   Иначе
2783     Объявляет — TSet<UObject*> ExistingObjectsAfterSave;
2784     Перебор — for (const FCachedObjectInOuter& CachedObjectInOuter : PackageData.GetCachedObjectsInOuter())
2786       Объявляет — UObject* Ptr = CachedObjectInOuter.Object.Get();
2787       Если (Ptr)
2789         Вызывает ExistingObjectsAfterSave.Add(Ptr)
2793     Перебор — for (const TPair<UObject*, FCachedObjectInOuterGeneratorInfo>& Pair : Info->CachedObjectsInOuterInfo)
2795       Если (Pair.Value.bPublic && !ExistingObjectsAfterSave.Contains(Pair.Key))
2797         Записывает в DeletedObject значение Pair.Value.FullName
2798         Выходит из ближайшего цикла или switch — break;
2801     Если (DeletedObject.IsEmpty())
2803       Если (!PackageData.GetPackage()->IsFullyLoaded())
2805         Записывает в DeletedObject значение FString::Printf(TEXT("UPackage %s is no longer FullyLoaded"), *PackageData.GetPackageName().ToString())
2808       Иначе
2810         Записывает в DeletedObject значение TEXT("<Unknown>")
2814   Вызывает UE_LOGF(LogCook, Error, "A %ls package had some of its UObjects deleted during garbage collection after it started generating. This will cause errors during save of the package." "\n\tDeleted object: %ls" "\n\tSplitter=%ls%ls", Info->IsGenerator() ? TEXT("Generator") : TEXT("Generated"), *DeletedObject, *GetSplitDataObjectName().ToString(), Info->IsGenerator() ? TEXT(".") : *FString::Printf(TEXT(", Generated=%s."), *Info->PackageData->GetPackageName().ToString()))
2825 Объявляет — TSet<UObject*> CachedObjectsInOuterSet;
2826 Перебор — for (FCachedObjectInOuter& CachedObjectInOuter : Info->PackageData->GetCachedObjectsInOuter())
2828   Объявляет — UObject* Object = CachedObjectInOuter.Object.Get();
2829   Если (Object)
2831     Вызывает CachedObjectsInOuterSet.Add(Object)
2834 Цикл — for (TMap<UObject*, FCachedObjectInOuterGeneratorInfo>::TIterator Iter(Info->CachedObjectsInOuterInfo); Iter; ++Iter)
2837   Если (!CachedObjectsInOuterSet.Contains(Iter->Key))
2839     Вызывает Iter.RemoveCurrent()
```

<a id="sym-1119729"></a>

## UE::Cook::FCookGenerationInfo::FCookGenerationInfo

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2844 · function

```
UE::Cook::FCookGenerationInfo::FCookGenerationInfo(FGenerationHelper & GenerationHelper,FPackageData & InPackageData,bool bInGenerator)
```

AST · строки 2844–2860

```
2845 Инициализирует — : PackageData(&InPackageData) , bCreateAsMap(false), bHasCreatedPackage(false), bTakenOverCachedCookedPlatformData(false) , bIssuedUndeclaredMovedObjectsWarning(false), bGenerator(bInGenerator), bHasCalledPopulate(false) , bCopyChunkAssignmentFromGenerator(true)
2852 Если (!bInGenerator)
2854   Перебор — for (TPair<const ITargetPlatform*, FGenerationHelper::FPlatformData>& PlatformPair : GenerationHelper.PlatformDatas)
2857     Вызывает PlatformDatas.Add(PlatformPair.Key)
```

<a id="sym-1119730"></a>

## UE::Cook::FCookGenerationInfo::Uninitialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2862 · function

```
void UE::Cook::FCookGenerationInfo::Uninitialize()
```

AST с фрагментами · строки 2862–2899

```
2865 Вызывает checkf(PackageData->GetSaveSubState() == ESaveSubState::StartSave, TEXT("Cooker bug: Expected FCookGenerationInfo::Uninitialize to not be called for a package in an active save state, ") TEXT("but %s package %s has SaveSubState %s."), bGenerator ? TEXT("generator") : TEXT("generated"), *GetPackageName(), LexToString(PackageData->GetSaveSubState()))
2871 Вызывает PackageHash.Reset()
2872 Вызывает RelativePath.Empty()
2873 Вызывает GeneratedRootPath.Empty()
2874 Вызывает GenerationHash.Reset()
2875 Вызывает PackageDependencies.Empty()
2876 Вызывает BuildResultDependencies.Empty()
2878 Вызывает KeepReferencedPackages.Empty()
2881 Вызывает checkf(CachedObjectsInOuterInfo.IsEmpty(), TEXT("Cooker bug: Expected FCookGenerationInfo::Uninitialize to not be called for a package in an active save state, ") TEXT("but %s package %s has non-empty CachedObjectsInOuterInfo. Package State == %s, SaveSubState == %s"), bGenerator ? TEXT("generator") : TEXT("generated"), *GetPackageName(), LexToString(PackageData->GetState()), LexToString(PackageData->GetSaveSubState()))
2893 Записывает в bCreateAsMap значение false
2894 Записывает в bHasCreatedPackage значение false
2895 Записывает в bTakenOverCachedCookedPlatformData значение false
2896 Записывает в bIssuedUndeclaredMovedObjectsWarning значение false
2898 Записывает в bHasCalledPopulate значение false
```

<a id="sym-1119731"></a>

## UE::Cook::FCachedObjectInOuterGeneratorInfo::Initialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2901 · function

```
void UE::Cook::FCachedObjectInOuterGeneratorInfo::Initialize(UObject * Object)
```

AST · строки 2901–2915

```
2903 Если (Object)
2905   Записывает в FullName значение Object->GetFullName()
2906   Записывает в bPublic значение Object->HasAnyFlags(RF_Public)
2908 Иначе
2910   Вызывает FullName.Empty()
2911   Записывает в bPublic значение false
2914 Записывает в bInitialized значение true
```

<a id="sym-1119732"></a>

## UE::Cook::FCookGenerationInfo::TakeOverCachedObjectsAndAddMoved

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2917 · function

```
void UE::Cook::FCookGenerationInfo::TakeOverCachedObjectsAndAddMoved(FGenerationHelper & GenerationHelper,TArray<FCachedObjectInOuter> & CachedObjectsInOuter,TArray<UObject * > & MovedObjects)
```

AST · строки 2917–2970

```
2920 Вызывает CachedObjectsInOuterInfo.Reset()
2922 Перебор — for (FCachedObjectInOuter& ObjectInOuter : CachedObjectsInOuter)
2924   Объявляет — UObject* Object = ObjectInOuter.Object.Get();
2925   Если (Object)
2927     Вызывает CachedObjectsInOuterInfo.FindOrAdd(Object).Initialize(Object)
2931 Объявляет — TArray<UObject*> ChildrenOfMovedObjects;
2932 Перебор — for (UObject* Object : MovedObjects)
2934   Если (!IsValid(Object))
2936     Вызывает UE_LOGF(LogCook, Warning, "CookPackageSplitter found non-valid object %ls returned from %ls on Splitter %ls%ls. Ignoring it.", Object ? *Object->GetFullName() : TEXT("<null>"), IsGenerator() ? TEXT("PopulateGeneratorPackage") : TEXT("PopulateGeneratedPackage"), *GenerationHelper.GetSplitDataObjectName().ToString(), IsGenerator() ? TEXT("") : *FString::Printf(TEXT(", Package %s"), *PackageData->GetPackageName().ToString()))
2943     Переходит к следующей итерации — continue;
2945   Объявляет — FCachedObjectInOuterGeneratorInfo& Info = CachedObjectsInOuterInfo.FindOrAdd(Object);
2946   Если (!Info.bInitialized)
2948     Вызывает Info.Initialize(Object)
2949     Записывает в Info.bMoved значение true
2950     Записывает в Info.bMovedRoot значение true
2951     Вызывает CachedObjectsInOuter.Emplace(Object)
2952     Вызывает GetObjectsWithOuter(Object, ChildrenOfMovedObjects, EGetObjectsFlags::IncludeNestedObjects, RF_NoFlags, EInternalObjectFlags::Garbage)
2957 Перебор — for (UObject* Object : ChildrenOfMovedObjects)
2959   Вызывает check(IsValid(Object))
2960   Объявляет — FCachedObjectInOuterGeneratorInfo& Info = CachedObjectsInOuterInfo.FindOrAdd(Object);
2961   Если (!Info.bInitialized)
2963     Вызывает Info.Initialize(Object)
2964     Записывает в Info.bMoved значение true
2965     Вызывает CachedObjectsInOuter.Emplace(Object)
2969 Вызывает SetHasTakenOverCachedCookedPlatformData(true)
```

<a id="sym-1119733"></a>

## UE::Cook::FCookGenerationInfo::RefreshPackageObjects

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 2972 · function

```
EPollStatus UE::Cook::FCookGenerationInfo::RefreshPackageObjects(FGenerationHelper & GenerationHelper,UPackage * Package,bool & bOutFoundNewObjects,ESaveSubState DemotionState)
```

AST · строки 2972–3014

```
2976 Записывает в bOutFoundNewObjects значение false
2977 Объявляет — TArray<UObject*> CurrentObjectsInOuter;
2978 Вызывает GetObjectsWithOuter(Package, CurrentObjectsInOuter, EGetObjectsFlags::IncludeNestedObjects, RF_NoFlags, EInternalObjectFlags::Garbage)
2981 Объявляет — TArray<FCachedObjectInOuter>& CachedObjectsInOuter = PackageData->GetCachedObjectsInOuter();
2982 Объявляет — UObject* FirstNewObject = nullptr;
2983 Перебор — for (UObject* Object : CurrentObjectsInOuter)
2985   Объявляет — FCachedObjectInOuterGeneratorInfo& Info = CachedObjectsInOuterInfo.FindOrAdd(Object);
2986   Если (!Info.bInitialized)
2988     Вызывает Info.Initialize(Object)
2989     Вызывает CachedObjectsInOuter.Emplace(Object)
2990     Если (!FirstNewObject)
2992       Записывает в FirstNewObject значение Object
2996 Вызывает SetHasTakenOverCachedCookedPlatformData(true)
2997 Записывает в bOutFoundNewObjects значение FirstNewObject != nullptr
2999 Если (FirstNewObject != nullptr && DemotionState != ESaveSubState::Last)
3001   Вызывает PackageData->SetSaveSubState(DemotionState)
3002   Если (++PackageData->GetNumRetriesBeginCacheOnObjects() > FPackageData::GetMaxNumRetriesBeginCacheOnObjects())
3004     Вызывает UE_LOGF(LogCook, Error, "Cooker has repeatedly tried to call BeginCacheForCookedPlatformData on all objects in a generated package, but keeps finding new objects.\n" "Aborting the save of the package; programmer needs to debug why objects keep getting added to the package.\n" "Splitter: %ls%ls. Most recent created object: %ls.", *GenerationHelper.GetSplitDataObjectName().ToString(), IsGenerator() ? TEXT("") : *FString::Printf(TEXT(", Package: %s"), *PackageData->GetPackageName().ToString()), *FirstNewObject->GetFullName())
3010     Возвращает EPollStatus::Error
3013 Возвращает EPollStatus::Success
```

<a id="sym-1119734"></a>

## UE::Cook::FGenerationHelper::OnAddPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 3016 · function

```
void UE::Cook::FGenerationHelper::OnAddPendingCookedPlatformData(UCookOnTheFlyServer & COTFS,FPackageData & AssignedPackageData,UObject * Obj)
```

AST · строки 3016–3056

```
3019 Если (&AssignedPackageData != OwnerInfo.PackageData)
3022   Завершает вызов без значения
3024 Объявляет — UPackage* AssignedPackage = AssignedPackageData.GetPackage();
3025 Вызывает check(AssignedPackage)
3026 Вызывает check(Obj)
3027 Объявляет — UPackage* ParentPackage = Obj->GetPackage();
3028 Если (ParentPackage == AssignedPackage)
3031   Завершает вызов без значения
3033 Объявляет — FPackageData* ParentPackageData = COTFS.PackageDatas->FindPackageDataByPackageName(ParentPackage->GetFName());
3034 Если (!ParentPackageData)
3038   Завершает вызов без значения
3040 Объявляет — FCookGenerationInfo* ParentInfo = FindInfo(*ParentPackageData);
3041 Если (!ParentInfo)
3046   Завершает вызов без значения
3049 Вызывает check(ParentInfo != &OwnerInfo)
3055 Вызывает AddBlockingPendingCookedPlatformDataObject(Obj)
```

<a id="sym-1119735"></a>

## UE::Cook::FGenerationHelper::AddBlockingPendingCookedPlatformDataObject

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 3058 · function

```
void UE::Cook::FGenerationHelper::AddBlockingPendingCookedPlatformDataObject(UObject * Object)
```

AST · строки 3058–3061

```
3060 Вызывает BlockingPendingCookedPlatformDatas.Add(FWeakObjectPtr(Object))
```

<a id="sym-1119736"></a>

## UE::Cook::FGenerationHelper::HasBlockingPendingCookedPlatformDataObjects

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 3063 · function

```
bool UE::Cook::FGenerationHelper::HasBlockingPendingCookedPlatformDataObjects()
```

AST · строки 3063–3076

```
3065 Объявляет — FPackageDatas& PackageDatas = OwnerInfo.PackageData->GetPackageDatas();
3066 Цикл — for (auto Iter = BlockingPendingCookedPlatformDatas.CreateIterator(); Iter; ++Iter)
3068   Объявляет — UObject* Object = Iter->Get();
3069   Если (Object && !PackageDatas.GetPendingCookedPlatformDatas(Object).IsEmpty())
3071     Возвращает true
3073   Вызывает Iter.RemoveCurrentSwap()
3075 Возвращает false
```

<a id="sym-1119737"></a>

## UE::Cook::FGenerationHelper::ShouldKeepWaitingOnMovedPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 3078 · function

```
bool UE::Cook::FGenerationHelper::ShouldKeepWaitingOnMovedPendingCookedPlatformData(FPendingCookedPlatformData & Pending,FPackageData & AssignedPackage,UObject * Object)
```

AST · строки 3078–3103

```
3081 Вызывает check(Object)
3083 Если (&AssignedPackage != OwnerInfo.PackageData)
3085   Возвращает false
3087 Объявляет — UPackage* CurrentPackage = Object->GetPackage();
3088 Вызывает check(CurrentPackage)
3089 Объявляет — FPackageData* CurrentPackageData = AssignedPackage.GetPackageDatas().FindPackageDataByPackageName(CurrentPackage->GetFName());
3091 Если (!CurrentPackageData)
3094   Возвращает false
3096 Объявляет — FCookGenerationInfo* CurrentInfo = FindInfo(*CurrentPackageData);
3097 Если (!CurrentInfo)
3100   Возвращает false
3102 Возвращает true
```

<a id="sym-1119738"></a>

## UE::Cook::FCookGenerationInfo::AddKeepReferencedPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 3105 · function

```
void UE::Cook::FCookGenerationInfo::AddKeepReferencedPackages(FGenerationHelper & GenerationHelper,TArray<UPackage * > & InKeepReferencedPackages)
```

AST · строки 3105–3122

```
3108 Вызывает KeepReferencedPackages.Reserve(KeepReferencedPackages.Num() + InKeepReferencedPackages.Num())
3109 Перебор — for (UPackage* Package : InKeepReferencedPackages)
3111   Объявляет — TWeakObjectPtr<UPackage>& WeakPtr = KeepReferencedPackages.Emplace_GetRef(Package);
3112   Если (!WeakPtr.Get())
3114     Вызывает UE_LOGF(LogCook, Warning, "PackageSplitter returned a package in OutKeepReferencedPackages that is already marked as garbage." " This might cause errors during save of the generated packages." "\n\tSplitter=%ls, Generated=%ls.", *GenerationHelper.GetSplitDataObjectName().ToString(), *GetPackageName())
3119     Вызывает KeepReferencedPackages.Pop(EAllowShrinking::No)
```

<a id="sym-1119739"></a>

## UE::Cook::FCookGenerationInfo::CreatePackageHash

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 3124 · function

```
void UE::Cook::FCookGenerationInfo::CreatePackageHash()
```

AST · строки 3124–3140

```
3126 Объявляет — FBlake3 Blake3;
3127 Вызывает Blake3.Update(&GenerationHash, sizeof(GenerationHash))
3128 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
3129 Перебор — for (const FAssetDependency& Dependency : PackageDependencies)
3131   Объявляет — TOptional<FAssetPackageData> DependencyData = AssetRegistry.GetAssetPackageDataCopy(Dependency.AssetId.PackageName);
3133   Если (DependencyData)
3135     Вызывает Blake3.Update(&DependencyData->GetPackageSavedHash().GetBytes(), sizeof(decltype(DependencyData->GetPackageSavedHash().GetBytes())))
3139 Записывает в PackageHash значение FIoHash(Blake3.Finalize())
```

<a id="sym-1119740"></a>

## UE::Cook::FCookGenerationInfo::LegacyIterativeCookValidateOrClear

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 3142 · function

```
void UE::Cook::FCookGenerationInfo::LegacyIterativeCookValidateOrClear(FGenerationHelper & GenerationHelper,const ITargetPlatform * TargetPlatform,const FIoHash & PreviousPackageHash,bool & bOutLegacyIterativeUnmodified)
```

AST · строки 3142–3198

```
3146 Объявляет — UCookOnTheFlyServer& COTFS = GenerationHelper.GetOwner().GetPackageDatas().GetCookOnTheFlyServer();
3147 Записывает в bOutLegacyIterativeUnmodified значение PreviousPackageHash == this->PackageHash
3148 Если (bOutLegacyIterativeUnmodified)
3152   Перебор — for (const FAssetDependency& Dependency : this->PackageDependencies)
3154     Объявляет — FPackageData* DependencyData = COTFS.PackageDatas->FindPackageDataByPackageName(Dependency.AssetId.PackageName);
3156     Если (!DependencyData)
3158       Записывает в bOutLegacyIterativeUnmodified значение false
3159       Выходит из ближайшего цикла или switch — break;
3161     Объявляет — FPackagePlatformData* DependencyPlatformData = DependencyData->FindPlatformData(TargetPlatform);
3162     Если (!DependencyPlatformData || !DependencyPlatformData->IsIncrementallyUnmodified())
3164       Записывает в bOutLegacyIterativeUnmodified значение false
3165       Выходит из ближайшего цикла или switch — break;
3170 Если (bOutLegacyIterativeUnmodified)
3172   Вызывает PackageData->FindOrAddPlatformData(TargetPlatform).SetIncrementallyUnmodified(true)
3174 Объявляет — bool bShouldLegacyIterativelySkip = bOutLegacyIterativeUnmodified;
3175 Объявляет — ICookedPackageWriter& PackageWriter = COTFS.FindOrCreatePackageWriter(TargetPlatform);
3176 Объявляет — ICookedPackageWriter::FUpdatePackageModifiedStatusContext Context;
3177 Записывает в Context.PackageName значение PackageData->GetPackageName()
3178 Записывает в Context.bIncrementallyUnmodified значение bOutLegacyIterativeUnmodified
3179 Записывает в Context.bPreviouslyCooked значение true
3180 Записывает в Context.bInOutShouldIncrementallySkip значение bShouldLegacyIterativelySkip
3181 Вызывает PackageWriter.UpdatePackageModifiedStatus(Context)
3182 Записывает в bShouldLegacyIterativelySkip значение Context.bInOutShouldIncrementallySkip
3183 Если (bShouldLegacyIterativelySkip)
3185   Вызывает PackageData->SetPlatformCooked(TargetPlatform, ECookResult::Succeeded)
3186   Объявляет — TConstArrayView<const ITargetPlatform*> SessionPlatforms = COTFS.PlatformManager->GetSessionPlatforms();
3187   Если (SessionPlatforms.Num() > 0 && TargetPlatform == SessionPlatforms[0])
3189     Вызывает COOK_STAT(++DetailedCookStats::NumPackagesIncrementallySkipped)
3192   Вызывает FEDLCookCheckerThreadState::Get().AddPackageWithUnknownExports(PackageData->GetPackageName())
3194 Иначе
3196   Вызывает COTFS.DeleteOutputForPackage(PackageData->GetPackageName(), TargetPlatform)
```

<a id="sym-1119741"></a>

## UE::Cook::FGenerationHelper::SetBeginCookConfigSettings

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 3214 · function

```
void UE::Cook::FGenerationHelper::SetBeginCookConfigSettings()
```

AST · строки 3214–3239

```
3216 Объявляет — const TCHAR* CommandLine = FCommandLine::Get();
3218 Объявляет — FString SaveOrder;
3219 Вызывает GConfig->GetString(TEXT("CookSettings"), TEXT("MPCookGeneratorSaveOrder"), SaveOrder, GEditorIni)
3220 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-MPCookGeneratorSaveOrder="), SaveOrder)
3221 Если (SaveOrder == TEXT("GeneratorFirst"))
3223   Записывает в GenerationHelperPrivate::RequiredSaveOrder значение GenerationHelperPrivate::ERequiredSaveOrder::GeneratorFirst
3225 Иначе
3225   Если (SaveOrder == TEXT("GeneratedFirst"))
3227     Записывает в GenerationHelperPrivate::RequiredSaveOrder значение GenerationHelperPrivate::ERequiredSaveOrder::GeneratedFirst
3229   Иначе
3231     Если (!SaveOrder.IsEmpty() && SaveOrder != TEXT("None"))
3233       Вызывает UE_LOGF(LogCook, Error, "Invalid setting Editor:[CookSettings]:MPCookGeneratorSaveOrder=%ls. Expected values are 'GeneratorFirst', 'GeneratedFirst', or 'None'. Falling back to default 'None'.", *SaveOrder)
3237     Записывает в GenerationHelperPrivate::RequiredSaveOrder значение GenerationHelperPrivate::ERequiredSaveOrder::None
```

<a id="sym-1119742"></a>

## UE::Cook::FGenerationHelper::IsGeneratorSavedFirst

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 3241 · function

```
bool UE::Cook::FGenerationHelper::IsGeneratorSavedFirst()
```

Результат определяет оператор == для левого операнда GenerationHelperPrivate::RequiredSaveOrder и правого операнда GenerationHelperPrivate::ERequiredSaveOrder::GeneratorFirst.

AST · строки 3241–3244

```
3243 Возвращает GenerationHelperPrivate::RequiredSaveOrder == GenerationHelperPrivate::ERequiredSaveOrder::GeneratorFirst
```

<a id="sym-1119743"></a>

## UE::Cook::FGenerationHelper::IsGeneratedSavedFirst

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.cpp, строка 3246 · function

```
bool UE::Cook::FGenerationHelper::IsGeneratedSavedFirst()
```

Результат определяет оператор == для левого операнда GenerationHelperPrivate::RequiredSaveOrder и правого операнда GenerationHelperPrivate::ERequiredSaveOrder::GeneratedFirst.

AST · строки 3246–3249

```
3248 Возвращает GenerationHelperPrivate::RequiredSaveOrder == GenerationHelperPrivate::ERequiredSaveOrder::GeneratedFirst
```

<a id="sym-1119744"></a>

## UE::Cook::FCachedObjectInOuterGeneratorInfo::Initialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 74 · prototype

```
void UE::Cook::FCachedObjectInOuterGeneratorInfo::Initialize(UObject * Object)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119731)

<a id="sym-1119745"></a>

## UE::Cook::FCookGenerationInfo::FCookGenerationInfo

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 84 · prototype

```
UE::Cook::FCookGenerationInfo::FCookGenerationInfo(FGenerationHelper & GenerationHelper,FPackageData & InPackageData,bool bInGenerator)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119729)

<a id="sym-1119746"></a>

## UE::Cook::FCookGenerationInfo::IsCreateAsMap

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 86 · prototype

```
bool UE::Cook::FCookGenerationInfo::IsCreateAsMap() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119889)

<a id="sym-1119747"></a>

## UE::Cook::FCookGenerationInfo::SetIsCreateAsMap

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 87 · prototype

```
void UE::Cook::FCookGenerationInfo::SetIsCreateAsMap(bool bValue)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119890)

<a id="sym-1119748"></a>

## UE::Cook::FCookGenerationInfo::HasCreatedPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 88 · prototype

```
bool UE::Cook::FCookGenerationInfo::HasCreatedPackage() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119891)

<a id="sym-1119749"></a>

## UE::Cook::FCookGenerationInfo::SetHasCreatedPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 89 · prototype

```
void UE::Cook::FCookGenerationInfo::SetHasCreatedPackage(bool bValue)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119892)

<a id="sym-1119750"></a>

## UE::Cook::FCookGenerationInfo::HasSavedEveryPlatform

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 90 · prototype

```
bool UE::Cook::FCookGenerationInfo::HasSavedEveryPlatform() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119893)

<a id="sym-1119751"></a>

## UE::Cook::FCookGenerationInfo::HasTakenOverCachedCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 91 · prototype

```
bool UE::Cook::FCookGenerationInfo::HasTakenOverCachedCookedPlatformData() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119894)

<a id="sym-1119752"></a>

## UE::Cook::FCookGenerationInfo::SetHasTakenOverCachedCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 92 · prototype

```
void UE::Cook::FCookGenerationInfo::SetHasTakenOverCachedCookedPlatformData(bool bValue)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119895)

<a id="sym-1119753"></a>

## UE::Cook::FCookGenerationInfo::HasIssuedUndeclaredMovedObjectsWarning

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 93 · prototype

```
bool UE::Cook::FCookGenerationInfo::HasIssuedUndeclaredMovedObjectsWarning() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119896)

<a id="sym-1119754"></a>

## UE::Cook::FCookGenerationInfo::SetHasIssuedUndeclaredMovedObjectsWarning

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 94 · prototype

```
void UE::Cook::FCookGenerationInfo::SetHasIssuedUndeclaredMovedObjectsWarning(bool bValue)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119897)

<a id="sym-1119755"></a>

## UE::Cook::FCookGenerationInfo::IsGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 95 · prototype

```
bool UE::Cook::FCookGenerationInfo::IsGenerator() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119898)

<a id="sym-1119756"></a>

## UE::Cook::FCookGenerationInfo::SetIsGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 96 · prototype

```
void UE::Cook::FCookGenerationInfo::SetIsGenerator(bool bValue)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119899)

<a id="sym-1119757"></a>

## UE::Cook::FCookGenerationInfo::HasCalledPopulate

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 97 · prototype

```
bool UE::Cook::FCookGenerationInfo::HasCalledPopulate() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119900)

<a id="sym-1119758"></a>

## UE::Cook::FCookGenerationInfo::SetHasCalledPopulate

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 98 · prototype

```
void UE::Cook::FCookGenerationInfo::SetHasCalledPopulate(bool bValue)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119901)

<a id="sym-1119759"></a>

## UE::Cook::FCookGenerationInfo::IsCopyChunkAssignmentFromGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 99 · prototype

```
bool UE::Cook::FCookGenerationInfo::IsCopyChunkAssignmentFromGenerator() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119902)

<a id="sym-1119760"></a>

## UE::Cook::FCookGenerationInfo::SetCopyChunkAssignmentFromGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 100 · prototype

```
void UE::Cook::FCookGenerationInfo::SetCopyChunkAssignmentFromGenerator(bool bValue)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119903)

<a id="sym-1119761"></a>

## UE::Cook::FCookGenerationInfo::TakeOverCachedObjectsAndAddMoved

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 106 · prototype

```
void UE::Cook::FCookGenerationInfo::TakeOverCachedObjectsAndAddMoved(FGenerationHelper & GenerationHelper,TArray<FCachedObjectInOuter> & CachedObjectsInOuter,TArray<UObject * > & MovedObjects)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119732)

Комментарий исходника

```
Steal the list of cached objects to call BeginCacheForCookedPlatformData on from the PackageData,
and add them to this. Also add NewObjects reported by the splitter that will be moved into the package.
```

<a id="sym-1119762"></a>

## UE::Cook::FCookGenerationInfo::RefreshPackageObjects

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 115 · prototype

```
EPollStatus UE::Cook::FCookGenerationInfo::RefreshPackageObjects(FGenerationHelper & GenerationHelper,UPackage * Package,bool & bOutFoundNewObjects,ESaveSubState DemotionState)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119733)

Комментарий исходника

```
Fetch all the objects currently in the package and add them to the list of objects that need
BeginCacheForCookedPlatformData.
Reports whether new objects were found. If DemotionState is not ESaveSubState::Last,
will SetSaveSubState back to DemotionState
if new objects were found, and will error exit if this demotion has happened too many times.
```

<a id="sym-1119763"></a>

## UE::Cook::FCookGenerationInfo::AddKeepReferencedPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 118 · prototype

```
void UE::Cook::FCookGenerationInfo::AddKeepReferencedPackages(FGenerationHelper & GenerationHelper,TArray<UPackage * > & InKeepReferencedPackages)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119738)

<a id="sym-1119764"></a>

## UE::Cook::FCookGenerationInfo::CreatePackageHash

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 121 · prototype

```
void UE::Cook::FCookGenerationInfo::CreatePackageHash()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119739)

Комментарий исходника

```
Create the hash for this generated package, based on dependencies and GenerationHash.
```

<a id="sym-1119765"></a>

## UE::Cook::FCookGenerationInfo::LegacyIterativeCookValidateOrClear

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 128 · prototype

```
void UE::Cook::FCookGenerationInfo::LegacyIterativeCookValidateOrClear(FGenerationHelper & GeneratorHelper,const ITargetPlatform * TargetPlatform,const FIoHash & PreviousHash,bool & bOutLegacyIterativeUnmodified)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119740)

Комментарий исходника

```
If the package has legacyiterative results from a previous cook that were not invalidated by dependency changes,
test whether they need to be invalidated now and clear the results if so. Only called in legacyiterative;
incremental cooks handle invalidation by querying the TargetDomainDigest during the RequestCluster.
```

<a id="sym-1119766"></a>

## UE::Cook::FCookGenerationInfo::GetDependencies

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 131 · prototype

```
TConstArrayView<FAssetDependency> UE::Cook::FCookGenerationInfo::GetDependencies() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119904)

<a id="sym-1119767"></a>

## UE::Cook::FCookGenerationInfo::GetPackageName

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 134 · prototype

```
FString UE::Cook::FCookGenerationInfo::GetPackageName() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119905)

Комментарий исходника

```
Return the packagename, for use in debug messages. Handles PackageData==nullptr by returning RelativePath.
```

<a id="sym-1119768"></a>

## UE::Cook::FCookGenerationInfo::Uninitialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 140 · prototype

```
void UE::Cook::FCookGenerationInfo::Uninitialize()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119730)

Комментарий исходника

```
Reset this info to a state appropriate for an uninitialized GenerationHelper; all references to UObjects
are dropped, but information necessary even when in the uninitialized GenerationHelper state is kept.
```

<a id="sym-1119769"></a>

## UE::Cook::FCookGenerationInfo::FPlatformData::FPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 163 · prototype

```
UE::Cook::FCookGenerationInfo::FPlatformData::FPlatformData()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119906)

<a id="sym-1119770"></a>

## UE::Cook::FCookGenerationInfo::FPlatformData::IsIncrementallySkipped

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 164 · prototype

```
bool UE::Cook::FCookGenerationInfo::FPlatformData::IsIncrementallySkipped() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119907)

<a id="sym-1119771"></a>

## UE::Cook::FCookGenerationInfo::FPlatformData::SetIncrementallySkipped

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 165 · prototype

```
void UE::Cook::FCookGenerationInfo::FPlatformData::SetIncrementallySkipped(bool bValue)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119908)

<a id="sym-1119772"></a>

## UE::Cook::FCookGenerationInfo::FPlatformData::HasSaved

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 166 · prototype

```
bool UE::Cook::FCookGenerationInfo::FPlatformData::HasSaved() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119909)

<a id="sym-1119773"></a>

## UE::Cook::FCookGenerationInfo::FPlatformData::SetHasSaved

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 167 · prototype

```
void UE::Cook::FCookGenerationInfo::FPlatformData::SetHasSaved(FGenerationHelper & GenerationHelper,FCookGenerationInfo & Info,const ITargetPlatform * TargetPlatform,bool bValue,FWorkerId SourceWorkerId)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119910)

<a id="sym-1119774"></a>

## UE::Cook::FCookGenerationInfo::FindCheckedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 172 · prototype

```
FPlatformData & UE::Cook::FCookGenerationInfo::FindCheckedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119888)

<a id="sym-1119775"></a>

## UE::Cook::FGenerationHelper::FGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 207 · prototype

```
UE::Cook::FGenerationHelper::FGenerationHelper(UE::Cook::FPackageData & InOwner)
```

Комментарий исходника

```
Store the provided CookPackageSplitter and prepare the packages to generate.
```

<a id="sym-1119776"></a>

## UE::Cook::FGenerationHelper::~FGenerationHelper

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 208 · prototype

```
UE::Cook::FGenerationHelper::~FGenerationHelper()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119659)

<a id="sym-1119777"></a>

## UE::Cook::FGenerationHelper::Initialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 217 · prototype

```
void UE::Cook::FGenerationHelper::Initialize()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119661)

Комментарий исходника

```
Early exits if already initialized. Otherwise, loads the package if not loaded and searches it for a
splitter and creates the splitter.
If load/search/creation fails, the GenerationHelper will be set to invalid @see IsValid.

Unless otherwise stated, all public functions call Initialize if not already initialized.
```

<a id="sym-1119778"></a>

## UE::Cook::FGenerationHelper::Initialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 223 · prototype

```
void UE::Cook::FGenerationHelper::Initialize(const UObject * InSplitDataObject,UE::Cook::Private::FRegisteredCookPackageSplitter * InRegisteredSplitterType,TUniquePtr<ICookPackageSplitter> && InSplitter)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119662)

Комментарий исходника

```
Version of Initialize that receives the splitterobject from the caller rather than needing to search
for it, as an optimization for callers that have it already. If already initialized, the input Splitter
will be destroyed and the function will early exit.
```

<a id="sym-1119779"></a>

## UE::Cook::FGenerationHelper::InitializeAsInvalid

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 227 · prototype

```
void UE::Cook::FGenerationHelper::InitializeAsInvalid()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119663)

Комментарий исходника

```
Version of Initialize that sets IsValid=false.
```

<a id="sym-1119780"></a>

## UE::Cook::FGenerationHelper::ClearSelfReferences

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 235 · prototype

```
void UE::Cook::FGenerationHelper::ClearSelfReferences()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119681)

Комментарий исходника

```
Clear all self references which keep this GenerationHelper from destructing. These could have been set by the
SetKeep... functions. The Owner PackageData will keep a pointer to this until all references from self, from
child generated PackageDatas, and other, are released. Note this means that we assert in the owner PackageData's
destructor if any references remain; PackageDatas can not be deleted until all such references are cleared.
Does not call Initialize.
```

<a id="sym-1119781"></a>

## UE::Cook::FGenerationHelper::IsInitialized

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 243 · prototype

```
bool UE::Cook::FGenerationHelper::IsInitialized() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119913)

Комментарий исходника

```
GenerationHelpers can be created uninitialized at the start of cook, for incremental cooks. We initialize
them on demand, which requires loading the package if not already loaded.
IsInitialized reports whether initialization has been attempted. @see IsValid.
Does not call Initialize.
```

<a id="sym-1119782"></a>

## UE::Cook::FGenerationHelper::IsValid

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 250 · prototype

```
bool UE::Cook::FGenerationHelper::IsValid()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119915)

Комментарий исходника

```
Since GenerationHelpers can be created before we load the package (@see IsInitialized) we might incorrectly
create one for a package that does not have a splitter. If so, when we load the package and discover that,
we set status to invalid. When in this state, all public functions are still valid to call, but will be
noops and will return empty data.
```

<a id="sym-1119783"></a>

## UE::Cook::FGenerationHelper::IsSaveGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 256 · prototype

```
bool UE::Cook::FGenerationHelper::IsSaveGenerator() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119916)

Комментарий исходника

```
True if ReportGenerationManifest requested that the generator package should be cooksaved as well. Returns true
if not initialized. Does not call Initialize.
```

<a id="sym-1119784"></a>

## UE::Cook::FGenerationHelper::IsSkipSaveExistingGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 261 · prototype

```
bool UE::Cook::FGenerationHelper::IsSkipSaveExistingGenerator() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119917)

Комментарий исходника

```
True if we detected that we need to skip save of the generator package because it was already cooked in the
basegame and we only need to cook any new generated packages that it has.
```

<a id="sym-1119785"></a>

## UE::Cook::FGenerationHelper::GetPackagesToGenerate

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 263 · prototype

```
TArrayView<FCookGenerationInfo> UE::Cook::FGenerationHelper::GetPackagesToGenerate()
```

Комментарий исходника

```
Accessor for the packages to generate, empty if invalid or TryReportGenerationManifest was not yet called.
```

<a id="sym-1119786"></a>

## UE::Cook::FGenerationHelper::GetOwnerInfo

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 265 · prototype

```
FCookGenerationInfo & UE::Cook::FGenerationHelper::GetOwnerInfo()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119919)

Комментарий исходника

```
Return the GenerationInfo used to save the generator package's UPackage. Does not call Initialize.
```

<a id="sym-1119787"></a>

## UE::Cook::FGenerationHelper::GetOwnerInfo

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 266 · prototype

```
const FCookGenerationInfo & UE::Cook::FGenerationHelper::GetOwnerInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1119788"></a>

## UE::Cook::FGenerationHelper::GetOwner

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 268 · prototype

```
FPackageData & UE::Cook::FGenerationHelper::GetOwner()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119921)

Комментарий исходника

```
Return owner FPackageData. Does not call Initialize.
```

<a id="sym-1119789"></a>

## UE::Cook::FGenerationHelper::FindInfo

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 270 · prototype

```
FCookGenerationInfo * UE::Cook::FGenerationHelper::FindInfo(const FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119682)

Комментарий исходника

```
Return the GenerationInfo for the given PackageData, or null if not found.
```

<a id="sym-1119790"></a>

## UE::Cook::FGenerationHelper::FindInfo

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 271 · prototype

```
const FCookGenerationInfo * UE::Cook::FGenerationHelper::FindInfo(const FPackageData & PackageData) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119685)

<a id="sym-1119791"></a>

## UE::Cook::FGenerationHelper::GetCookPackageSplitterInstance

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 273 · prototype

```
ICookPackageSplitter * UE::Cook::FGenerationHelper::GetCookPackageSplitterInstance() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119922)

Комментарий исходника

```
Return CookPackageSplitter. Will return null if !IsValid.
```

<a id="sym-1119792"></a>

## UE::Cook::FGenerationHelper::GetRegisteredSplitterType

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 275 · prototype

```
UE::Cook::Private::FRegisteredCookPackageSplitter * UE::Cook::FGenerationHelper::GetRegisteredSplitterType() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119923)

Комментарий исходника

```
Return RegisteredSplitterType. Will return null if !IsValid.
```

<a id="sym-1119793"></a>

## UE::Cook::FGenerationHelper::GetSplitDataObjectName

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 277 · prototype

```
const FName UE::Cook::FGenerationHelper::GetSplitDataObjectName() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119924)

Комментарий исходника

```
Return the SplitDataObject's FullObjectPath. Will return NAME_None if !IsValid.
```

<a id="sym-1119794"></a>

## UE::Cook::FGenerationHelper::IsUseInternalReferenceToAvoidGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 279 · prototype

```
bool UE::Cook::FGenerationHelper::IsUseInternalReferenceToAvoidGarbageCollect() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119925)

Комментарий исходника

```
Return the Splitter's value for virtual bool UseInternalReferenceToAvoidGarbageCollect().
```

<a id="sym-1119795"></a>

## UE::Cook::FGenerationHelper::IsRequiresGeneratorPackageDestructBeforeResplit

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 284 · prototype

```
bool UE::Cook::FGenerationHelper::IsRequiresGeneratorPackageDestructBeforeResplit() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119926)

Комментарий исходника

```
Return the Splitter's value for virtual bool RequiresGeneratorPackageDestructBeforeResplit(). Returns false if not
initialized. Does not call Initialize.
```

<a id="sym-1119796"></a>

## UE::Cook::FGenerationHelper::DoesGeneratedRequireGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 286 · prototype

```
ICookPackageSplitter::EGeneratedRequiresGenerator UE::Cook::FGenerationHelper::DoesGeneratedRequireGenerator() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119927)

Комментарий исходника

```
Return the Splitter's value for virtual bool DoesGeneratedRequireGenerator().
```

<a id="sym-1119797"></a>

## UE::Cook::FGenerationHelper::GetWeakSplitDataObject

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 288 · prototype

```
UObject * UE::Cook::FGenerationHelper::GetWeakSplitDataObject()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119686)

Комментарий исходника

```
Return the pointer to the SplitDataObject. Returns null if not in memory or marked as garbage.
```

<a id="sym-1119798"></a>

## UE::Cook::FGenerationHelper::FindOrLoadSplitDataObject

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 293 · prototype

```
UObject * UE::Cook::FGenerationHelper::FindOrLoadSplitDataObject()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119687)

Комментарий исходника

```
Return our cached pointer to the SplitDataObject if set. If not set, load the package and find it. Can still
return null if !IsValid or if not found even after loading the package.
```

<a id="sym-1119799"></a>

## UE::Cook::FGenerationHelper::GetOwnerObjectsToMove

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 295 · prototype

```
TConstArrayView<FWeakObjectPtr> UE::Cook::FGenerationHelper::GetOwnerObjectsToMove() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119928)

Комментарий исходника

```
Return the ObjectsToMove that were returned for the generator package. Does not call initialize.
```

<a id="sym-1119800"></a>

## UE::Cook::FGenerationHelper::GetOwnerPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 298 · prototype

```
UPackage * UE::Cook::FGenerationHelper::GetOwnerPackage()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119688)

Комментарий исходника

```
Find the OwnerPackage in memory, returns null if invalid or not already loaded. Does not call Initialize.
```

<a id="sym-1119801"></a>

## UE::Cook::FGenerationHelper::FindOrLoadOwnerPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 300 · prototype

```
UPackage * UE::Cook::FGenerationHelper::FindOrLoadOwnerPackage(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119689)

Комментарий исходника

```
Load the OwnerPackage if not already loaded. Can still return null if invalid or package fails to load.
```

<a id="sym-1119802"></a>

## UE::Cook::FGenerationHelper::GetExternalActorDependencies

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 305 · prototype

```
TConstArrayView<FName> UE::Cook::FGenerationHelper::GetExternalActorDependencies()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119929)

Комментарий исходника

```
Return a reference to ExternalActors that were discovered during save and stored on this.
Does not call initialize.
```

<a id="sym-1119803"></a>

## UE::Cook::FGenerationHelper::ReleaseExternalActorDependencies

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 310 · prototype

```
TArray<FName> UE::Cook::FGenerationHelper::ReleaseExternalActorDependencies()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119930)

Комментарий исходника

```
Return the ExternalActors that were discovered during save and stored on this, and clear the values.
Does not call initialize.
```

<a id="sym-1119804"></a>

## UE::Cook::FGenerationHelper::IsQueuedGeneratedPackagesFencePassed

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 315 · prototype

```
bool UE::Cook::FGenerationHelper::IsQueuedGeneratedPackagesFencePassed() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119931)

Комментарий исходника

```
Return whether PumpRequests on the director has processed all of the generated package requests, and we have
done any followup configuration based on data about those generated packages in previous cooks.
```

<a id="sym-1119805"></a>

## UE::Cook::FGenerationHelper::TryReportGenerationManifest

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 321 · prototype

```
bool UE::Cook::FGenerationHelper::TryReportGenerationManifest()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119690)

Комментарий исходника

```
Call the Splitter's ReportGenerationManifest and create the PackageDatas. Logs errors and returns false
on failure.
```

<a id="sym-1119806"></a>

## UE::Cook::FGenerationHelper::TryCallPopulateGeneratorPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 330 · prototype

```
bool UE::Cook::FGenerationHelper::TryCallPopulateGeneratorPackage(TArray<ICookPackageSplitter::FGeneratedPackageForPopulate> & InOutGeneratedPackagesForPresave,bool bPopulateCallAllowed=true)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119695)

Комментарий исходника

```
Call the Splitter's PopulateGeneratorPackage if not yet called. Assumes GenerateList has been called.
This function executes support operations, needed for Populate and other calls, even if
PopulateGeneratorPackage is not allowed to be called due to skipping of the Generator's package save.
bPopulateCallAllowed=false executes those support functions without calling Populate.

Logs errors and returns false on failure.
```

<a id="sym-1119807"></a>

## UE::Cook::FGenerationHelper::TryCallPopulateGeneratedPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 337 · prototype

```
bool UE::Cook::FGenerationHelper::TryCallPopulateGeneratedPackage(UE::Cook::FCookGenerationInfo & Info,TArray<UObject * > & OutObjectsToMove)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119696)

Комментарий исходника

```
Call the Splitter's PopulateGeneratedPackage if not yet called. Assumes GenerateList has been called. Logs
errors and returns false on failure.
```

<a id="sym-1119808"></a>

## UE::Cook::FGenerationHelper::StartOwnerSave

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 342 · prototype

```
void UE::Cook::FGenerationHelper::StartOwnerSave()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119697)

Комментарий исходника

```
Mark that the SavePackage of the Owner is starting. Keeps a reference to keep the generator alive until save
is finished.
```

<a id="sym-1119809"></a>

## UE::Cook::FGenerationHelper::StartQueueGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 344 · prototype

```
void UE::Cook::FGenerationHelper::StartQueueGeneratedPackages(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119698)

Комментарий исходника

```
Update state before we queue the generated packages, e.g. mark whether packages are incrementally skippable.
```

<a id="sym-1119810"></a>

## UE::Cook::FGenerationHelper::NotifyStartQueueGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 350 · prototype

```
void UE::Cook::FGenerationHelper::NotifyStartQueueGeneratedPackages(UCookOnTheFlyServer & COTFS,FWorkerId SourceWorkerId)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119699)

Комментарий исходника

```
Mark that we have started queuing packages. Automatically called from StartQueueGeneratedPackages, but also
is called on the director in response to a discovered generated package from a CookWorker. It sets the
WorkerId so that it is available during assignment of the discovered generated packages.
```

<a id="sym-1119811"></a>

## UE::Cook::FGenerationHelper::EndQueueGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 352 · prototype

```
void UE::Cook::FGenerationHelper::EndQueueGeneratedPackages(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119701)

Комментарий исходника

```
Update state after we queue generated packages; e.g. register to stay alive until the packages are assigned.
```

<a id="sym-1119812"></a>

## UE::Cook::FGenerationHelper::EndQueueGeneratedPackagesOnDirector

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 354 · prototype

```
void UE::Cook::FGenerationHelper::EndQueueGeneratedPackagesOnDirector(UCookOnTheFlyServer & COTFS,FWorkerId SourceWorkerId)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119702)

Комментарий исходника

```
Does not call Initialize.
```

<a id="sym-1119813"></a>

## UE::Cook::FGenerationHelper::OnRequestFencePassed

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 359 · prototype

```
void UE::Cook::FGenerationHelper::OnRequestFencePassed(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119703)

Комментарий исходника

```
Called on Director when the RequestFence added from SetKeepForIncremental or EndQueueGeneratedPackages has passed.
Calls the proper followup events locally and on all Workers. Does not call Initialize.
```

<a id="sym-1119814"></a>

## UE::Cook::FGenerationHelper::OnSkipSaveExistingGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 364 · prototype

```
void UE::Cook::FGenerationHelper::OnSkipSaveExistingGenerator()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119704)

Комментарий исходника

```
Called on Directors and CookWorkers when we discover that the generator was saved in the basegame and we should
skip its save in this session but still save any new generatedpackages.
```

<a id="sym-1119815"></a>

## UE::Cook::FGenerationHelper::OnQueuedGeneratedPackagesFencePassed

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 369 · prototype

```
void UE::Cook::FGenerationHelper::OnQueuedGeneratedPackagesFencePassed(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119705)

Комментарий исходника

```
Called on Directors and Workers when the RequestFence added from EndQueueGeneratedPackages has passed.
Does not call Initialize.
```

<a id="sym-1119816"></a>

## UE::Cook::FGenerationHelper::TryCreateGeneratedPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 371 · prototype

```
UPackage * UE::Cook::FGenerationHelper::TryCreateGeneratedPackage(FCookGenerationInfo & GenerationInfo,bool bResetToEmpty)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119706)

Комментарий исходника

```
Call CreatePackage and set package header data; or empty it and normalize it if it already exists.
```

<a id="sym-1119817"></a>

## UE::Cook::FGenerationHelper::FinishGeneratorPlatformSave

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 376 · prototype

```
void UE::Cook::FGenerationHelper::FinishGeneratorPlatformSave(FPackageData & PackageData,bool bFirstPlatform,TArray<FAssetDependency> & OutPackageDependencies)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119707)

Комментарий исходника

```
Called when a generator package is in FSaveCookedPackageContext::FinishPlatformSave.
Calculates AssetRegistryData.
```

<a id="sym-1119818"></a>

## UE::Cook::FGenerationHelper::FinishGeneratedPlatformSave

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 382 · prototype

```
void UE::Cook::FGenerationHelper::FinishGeneratedPlatformSave(FPackageData & PackageData,const ITargetPlatform * TargetPlatform,FAssetPackageData & OutAssetPackageData,TArray<FAssetDependency> & OutARDependencies,FBuildResultDependenciesMap & OutBuildResultDependencies)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119708)

Комментарий исходника

```
Called when a generated package is in FSaveCookedPackageContext::FinishPlatformSave.
Calculates AssetRegistryData.
```

<a id="sym-1119819"></a>

## UE::Cook::FGenerationHelper::GetAssetPackageData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 391 · prototype

```
const FAssetPackageData * UE::Cook::FGenerationHelper::GetAssetPackageData(FName PackageName,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119710)

Комментарий исходника

```
Return the AssetPackageData that was created for the given generated PackageName, or loaded for it from a
previous cook. Will return nullptr if not loaded from a previous incremental cook and it has not yet been saved.
Returns the AssetPackageData for the given platform, or for the shared data between platforms if nullptr.
Does not call initialize.
```

<a id="sym-1119820"></a>

## UE::Cook::FGenerationHelper::GetAssetPackageDataAnyPlatform

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 396 · prototype

```
const FAssetPackageData * UE::Cook::FGenerationHelper::GetAssetPackageDataAnyPlatform(FName PackageName)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119711)

Комментарий исходника

```
Returns GetAssetPackageData for each known platform, returning the first non-null value, or null if no values
found.
```

<a id="sym-1119821"></a>

## UE::Cook::FGenerationHelper::GetPackageDigest

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 405 · prototype

```
UE::EditorDomain::FPackageDigest UE::Cook::FGenerationHelper::GetPackageDigest(FName PackageName,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119712)

Комментарий исходника

```
Calculate the PackageDigest for the given generated packagename and given platform based on its
AssetPackageData (e.g. list of classes in the package) in a previous cook.
TargetPlatform specifies which platform to look for results, or nullptr to look up results recorded for the
shared data between platforms. Returns empty digest if not loaded from a previous incremental cook and it has not
yet been saved.
Does not call initialize.
```

<a id="sym-1119822"></a>

## UE::Cook::FGenerationHelper::ResetSaveState

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 411 · prototype

```
void UE::Cook::FGenerationHelper::ResetSaveState(FCookGenerationInfo & Info,UPackage * Package,EStateChangeReason ReleaseSaveReason,EPackageState NewState)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119713)

Комментарий исходника

```
Clear any data that should only be held when an FPackageData is in the save state, for the given Info. The given
Info might specify the generator package or one of the generated packages.
```

<a id="sym-1119823"></a>

## UE::Cook::FGenerationHelper::ShouldRetractionStallRatherThanDemote

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 420 · prototype

```
bool UE::Cook::FGenerationHelper::ShouldRetractionStallRatherThanDemote(FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119715)

Комментарий исходника

```
Called when a package is retracted from a CookWorker, or from the Director's local worker. Default behavior
for a retracted pacakge is to demote the package to idle, but if the state of the package is too advanced to
recreate without a garbage collect, then the GenerationHelper instead needs to stall the package in case it
is assigned back to this worker later.
```

<a id="sym-1119824"></a>

## UE::Cook::FGenerationHelper::FetchExternalActorDependencies

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 426 · prototype

```
void UE::Cook::FGenerationHelper::FetchExternalActorDependencies()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119716)

Комментарий исходника

```
Record all dependencies from the generator package that are ExternalActor dependencies and
store them on this.
```

<a id="sym-1119825"></a>

## UE::Cook::FGenerationHelper::SetPreviousGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 428 · prototype

```
void UE::Cook::FGenerationHelper::SetPreviousGeneratedPackages(const ITargetPlatform * TargetPlatform,TMap<FName,FAssetPackageData> && Packages)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119718)

Комментарий исходника

```
Incremental cook: store the list of generated packages from the last cook. Does not call Initialize.
```

<a id="sym-1119826"></a>

## UE::Cook::FGenerationHelper::GetPreviousGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 430 · prototype

```
const TMap<FName,FAssetPackageData> & UE::Cook::FGenerationHelper::GetPreviousGeneratedPackages(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119932)

Комментарий исходника

```
Return the information set by SetPreviousGeneratedPackages if not yet cleared. Does not call Initialize.
```

<a id="sym-1119827"></a>

## UE::Cook::FGenerationHelper::PreGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 436 · prototype

```
void UE::Cook::FGenerationHelper::PreGarbageCollect(const TRefCountPtr<FGenerationHelper> & RefcountHeldByCaller,FPackageData & PackageData,TArray<TObjectPtr<UObject>> & GCKeepObjects,TArray<UPackage * > & GCKeepPackages,TArray<FPackageData * > & GCKeepPackageDatas,bool & bOutShouldDemote)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119720)

Комментарий исходника

```
Callback during garbage collection. Does not call initialize. Caller must pass in a refcount to show
a guarantee that clearing internal references will not delete before function return.
```

<a id="sym-1119828"></a>

## UE::Cook::FGenerationHelper::PostGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 443 · prototype

```
void UE::Cook::FGenerationHelper::PostGarbageCollect(const TRefCountPtr<FGenerationHelper> & RefcountHeldByCaller,FCookGCDiagnosticContext & Context)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119726)

Комментарий исходника

```
Callback during garbage collection. Does not call initialize. Caller must pass in a refcount to show
a guarantee that clearing internal references will not delete before function return.
```

<a id="sym-1119829"></a>

## UE::Cook::FGenerationHelper::UpdateSaveAfterGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 449 · prototype

```
void UE::Cook::FGenerationHelper::UpdateSaveAfterGarbageCollect(const FPackageData & PackageData,bool & bInOutDemote)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119728)

Комментарий исходника

```
Called from PackageData function of the same name to decide whether to demote the package out of save.
Does not call Initialize.
```

<a id="sym-1119830"></a>

## UE::Cook::FGenerationHelper::SetKeepForIncremental

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 453 · prototype

```
void UE::Cook::FGenerationHelper::SetKeepForIncremental(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119934)

Комментарий исходника

```
Self-references that keep this GenerationHelper in memory and referenced from the packages that use it until
the self-references are cleared. These Set/Clear functions do not call initialize.
```

<a id="sym-1119831"></a>

## UE::Cook::FGenerationHelper::SetKeepForIncrementalAllPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 454 · prototype

```
void UE::Cook::FGenerationHelper::SetKeepForIncrementalAllPlatforms()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119935)

<a id="sym-1119832"></a>

## UE::Cook::FGenerationHelper::ClearKeepForIncremental

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 455 · prototype

```
void UE::Cook::FGenerationHelper::ClearKeepForIncremental(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119937)

<a id="sym-1119833"></a>

## UE::Cook::FGenerationHelper::ClearKeepForIncrementalAllPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 456 · prototype

```
void UE::Cook::FGenerationHelper::ClearKeepForIncrementalAllPlatforms()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119938)

<a id="sym-1119834"></a>

## UE::Cook::FGenerationHelper::SetKeepForQueueResults

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 457 · prototype

```
void UE::Cook::FGenerationHelper::SetKeepForQueueResults()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119939)

<a id="sym-1119835"></a>

## UE::Cook::FGenerationHelper::ClearKeepForQueueResults

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 458 · prototype

```
void UE::Cook::FGenerationHelper::ClearKeepForQueueResults()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119940)

<a id="sym-1119836"></a>

## UE::Cook::FGenerationHelper::IsWaitingForQueueResults

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 459 · prototype

```
bool UE::Cook::FGenerationHelper::IsWaitingForQueueResults() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119941)

<a id="sym-1119837"></a>

## UE::Cook::FGenerationHelper::SetKeepForGeneratorSave

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 460 · prototype

```
void UE::Cook::FGenerationHelper::SetKeepForGeneratorSave(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119943)

<a id="sym-1119838"></a>

## UE::Cook::FGenerationHelper::SetKeepForGeneratorSaveAllPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 461 · prototype

```
void UE::Cook::FGenerationHelper::SetKeepForGeneratorSaveAllPlatforms()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119944)

<a id="sym-1119839"></a>

## UE::Cook::FGenerationHelper::ClearKeepForGeneratorSave

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 462 · prototype

```
void UE::Cook::FGenerationHelper::ClearKeepForGeneratorSave(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119946)

<a id="sym-1119840"></a>

## UE::Cook::FGenerationHelper::ClearKeepForGeneratorSaveAllPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 463 · prototype

```
void UE::Cook::FGenerationHelper::ClearKeepForGeneratorSaveAllPlatforms()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119947)

<a id="sym-1119841"></a>

## UE::Cook::FGenerationHelper::SetKeepForAllSavedOrGC

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 464 · prototype

```
void UE::Cook::FGenerationHelper::SetKeepForAllSavedOrGC()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119948)

<a id="sym-1119842"></a>

## UE::Cook::FGenerationHelper::ClearKeepForAllSavedOrGC

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 465 · prototype

```
void UE::Cook::FGenerationHelper::ClearKeepForAllSavedOrGC()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119949)

<a id="sym-1119843"></a>

## UE::Cook::FGenerationHelper::SetKeepForCompletedAllSavesMessage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 466 · prototype

```
void UE::Cook::FGenerationHelper::SetKeepForCompletedAllSavesMessage()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119950)

<a id="sym-1119844"></a>

## UE::Cook::FGenerationHelper::ClearKeepForCompletedAllSavesMessage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 467 · prototype

```
void UE::Cook::FGenerationHelper::ClearKeepForCompletedAllSavesMessage()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119951)

<a id="sym-1119845"></a>

## UE::Cook::FGenerationHelper::GetWorkerIdThatSavedGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 473 · prototype

```
FWorkerId UE::Cook::FGenerationHelper::GetWorkerIdThatSavedGenerator() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119952)

Комментарий исходника

```
Helper for assignment of generated packages in MPCook. Return the id of the CookWorker that saved the
generator, to decide where to assign the generated packages.
```

<a id="sym-1119846"></a>

## UE::Cook::FGenerationHelper::GetMPCookNextAssignmentIndex

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 478 · prototype

```
int32 & UE::Cook::FGenerationHelper::GetMPCookNextAssignmentIndex()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119953)

Комментарий исходника

```
Helper for assignment of generated packages in MPCook. A counter for assigned generated packages that is
needed by some assignment schemes.
```

<a id="sym-1119847"></a>

## UE::Cook::FGenerationHelper::TrackGeneratedPackageListedRemotely

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 484 · prototype

```
void UE::Cook::FGenerationHelper::TrackGeneratedPackageListedRemotely(UCookOnTheFlyServer & COTFS,FPackageData & PackageData,const FIoHash & CurrentPackageHash)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119723)

Комментарий исходника

```
Called for each of the generated packages that were discovered when TryReportGenerationManifest was called on a
remote CookWorker. Does not call Initialize.
```

<a id="sym-1119848"></a>

## UE::Cook::FGenerationHelper::MarkPackageSavedRemotely

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 490 · prototype

```
void UE::Cook::FGenerationHelper::MarkPackageSavedRemotely(UCookOnTheFlyServer & COTFS,FPackageData & PackageData,const ITargetPlatform * TargetPlatform,FWorkerId SourceWorkerId)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119724)

Комментарий исходника

```
Called on the director when the generator or one of the generated packages was saved on a remote worker.
Used to manage KeepForGCOrAllSaved lifetime. Does not call Initialize.
```

<a id="sym-1119849"></a>

## UE::Cook::FGenerationHelper::SetAllPlatformsSaved

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 493 · prototype

```
void UE::Cook::FGenerationHelper::SetAllPlatformsSaved(FPackageData & PackageData,FCookGenerationInfo * Info)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119954)

Комментарий исходника

```
Called when a Package is demoted to idle, to update the saved count for it. Does not call Initialize.
```

<a id="sym-1119850"></a>

## UE::Cook::FGenerationHelper::FScopeDeferEvents::FScopeDeferEvents

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 499 · prototype

```
UE::Cook::FGenerationHelper::FScopeDeferEvents::FScopeDeferEvents(const TRefCountPtr<FGenerationHelper> & InGenerationHelper)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119667)

<a id="sym-1119851"></a>

## UE::Cook::FGenerationHelper::FScopeDeferEvents::~FScopeDeferEvents

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 500 · prototype

```
UE::Cook::FGenerationHelper::FScopeDeferEvents::~FScopeDeferEvents()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119668)

<a id="sym-1119852"></a>

## UE::Cook::FGenerationHelper::MarkPackageIncrementallySkipped

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 509 · prototype

```
void UE::Cook::FGenerationHelper::MarkPackageIncrementallySkipped(FPackageData & PackageData,const ITargetPlatform * TargetPlatform,bool bIncrementallySkipped)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119725)

Комментарий исходника

```
Called on the director when the generator or one of the generated packages was found to be incrementally skipped
and marked already cooked in an incremental cook. Does not call Initialize.
```

<a id="sym-1119853"></a>

## UE::Cook::FGenerationHelper::OnAllSavesCompleted

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 515 · prototype

```
void UE::Cook::FGenerationHelper::OnAllSavesCompleted(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119669)

Комментарий исходника

```
Called on the director and every CookWorker when all saves have been completed; this indicates that
some of our contract points are complete and the splitter can be destroyed. Does not call Initialize.
```

<a id="sym-1119854"></a>

## UE::Cook::FGenerationHelper::DiagnoseWhyNotShutdown

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 518 · prototype

```
void UE::Cook::FGenerationHelper::DiagnoseWhyNotShutdown()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119673)

Комментарий исходника

```
Diagnostics for shutdown errors. Report why the GenerationHelper is still referenced.
```

<a id="sym-1119855"></a>

## UE::Cook::FGenerationHelper::ForceUninitialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 523 · prototype

```
void UE::Cook::FGenerationHelper::ForceUninitialize()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119676)

Комментарий исходника

```
Helper for shutdown errors. Force the GenerationHelper to uninitialize so that the CookPackageSplitter
is shutdown correctly before the cooksession ends.
```

<a id="sym-1119856"></a>

## UE::Cook::FGenerationHelper::OnAddPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 531 · prototype

```
void UE::Cook::FGenerationHelper::OnAddPendingCookedPlatformData(UCookOnTheFlyServer & COTFS,FPackageData & AssignedPackageData,UObject * Obj)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119734)

Комментарий исходника

```
Called when BeginCacheForCookedPlatformData called on a UObject, and IsCachedCookedPlatformDataLoaded does
not immediately return true, for the given Object assigned to the given PackageData (but possibly a child of
another package). The GenerationHelper will need to coordinate save fences if the object is a child
of a different generated package owned by the generator than the one it is assigned to.
```

<a id="sym-1119857"></a>

## UE::Cook::FGenerationHelper::AddBlockingPendingCookedPlatformDataObject

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 539 · prototype

```
void UE::Cook::FGenerationHelper::AddBlockingPendingCookedPlatformDataObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119735)

Комментарий исходника

```
Adds the object to a list that is checked before any save-state action of the generator or its generated
packages. If the object still has an FPendingCookedPlatformData, the action is blocked and the package
save is deferred as it would be if there were a FPendingCookedPlatformData assigned to the package. This
is used for objects that move between generator and generated packages in edge-case flows that we
don't support efficiently but need to handle for robustness.
```

<a id="sym-1119858"></a>

## UE::Cook::FGenerationHelper::HasBlockingPendingCookedPlatformDataObjects

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 544 · prototype

```
bool UE::Cook::FGenerationHelper::HasBlockingPendingCookedPlatformDataObjects()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119736)

Комментарий исходника

```
Removes completed objects from the BlockingObjects list and returns whether any remain; it may leave
some completed objects in the list if others are incomplete.
```

<a id="sym-1119859"></a>

## UE::Cook::FGenerationHelper::ShouldKeepWaitingOnMovedPendingCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 550 · prototype

```
bool UE::Cook::FGenerationHelper::ShouldKeepWaitingOnMovedPendingCookedPlatformData(FPendingCookedPlatformData & Pending,FPackageData & AssignedPackage,UObject * Object)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119737)

Комментарий исходника

```
A PendingCookedPlatformData has detected an object moved out of the given package with this generation helper.
Return whether the pendingCookedPlatformData should keep waiting on it. If not we will stop polling it and will
no longer let it block the save of its package.
```

<a id="sym-1119860"></a>

## UE::Cook::FGenerationHelper::SearchForRegisteredSplitDataObject

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 554 · prototype

```
void UE::Cook::FGenerationHelper::SearchForRegisteredSplitDataObject(UCookOnTheFlyServer & COTFS,FName PackageName,UPackage * Package,TOptional<TConstArrayView<FCachedObjectInOuter>> CachedObjectsInOuter,UObject * & OutSplitDataObject,UE::Cook::Private::FRegisteredCookPackageSplitter * & OutRegisteredSplitterType,TUniquePtr<ICookPackageSplitter> & OutSplitterInstance,bool bCookedPlatformDataIsLoaded,bool & bOutNeedWaitForIsLoaded)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119679)

Комментарий исходника

```
Helper function for Initialize and for TryCreateValidGenerationHelper.
```

<a id="sym-1119861"></a>

## UE::Cook::FGenerationHelper::FindOrLoadPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 560 · prototype

```
UPackage * UE::Cook::FGenerationHelper::FindOrLoadPackage(UCookOnTheFlyServer & COTFS,FPackageData & OwnerPackageData)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119678)

Комментарий исходника

```
Helper function for Initialize and for TryCreateValidGenerationHelper.
```

<a id="sym-1119862"></a>

## UE::Cook::FGenerationHelper::ValidateSaveStalledState

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 562 · prototype

```
void UE::Cook::FGenerationHelper::ValidateSaveStalledState(UCookOnTheFlyServer & COTFS,FPackageData & PackageData,const TCHAR * Caller)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119672)

Комментарий исходника

```
If PackageData is in a stalled state, verify that its state is valid for CookDirector or CookWorker.
```

<a id="sym-1119863"></a>

## UE::Cook::FGenerationHelper::SetBeginCookConfigSettings

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 565 · prototype

```
void UE::Cook::FGenerationHelper::SetBeginCookConfigSettings()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119741)

Комментарий исходника

```
Initialize settings from commandline and config files.
```

<a id="sym-1119864"></a>

## UE::Cook::FGenerationHelper::IsGeneratorSavedFirst

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 567 · prototype

```
bool UE::Cook::FGenerationHelper::IsGeneratorSavedFirst()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119742)

Комментарий исходника

```
Debug setting that forces an otherwise unspecified order. Generator packages save before the generated do.
```

<a id="sym-1119865"></a>

## UE::Cook::FGenerationHelper::IsGeneratedSavedFirst

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 569 · prototype

```
bool UE::Cook::FGenerationHelper::IsGeneratedSavedFirst()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119743)

Комментарий исходника

```
Debug setting that forces an otherwise unspecified order. Generated packages save before their generator does.
```

<a id="sym-1119866"></a>

## UE::Cook::FGenerationHelper::FDirectorAPI::HasStartedQueueGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 579 · prototype

```
bool UE::Cook::FGenerationHelper::FDirectorAPI::HasStartedQueueGeneratedPackages() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119700)

Комментарий исходника

```
Report whether NotifyStartQueueGeneratedPackages has been called. Returns false on CookWorkers.
```

<a id="sym-1119867"></a>

## UE::Cook::FGenerationHelper::FDirectorAPI::FDirectorAPI

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 582 · prototype

```
UE::Cook::FGenerationHelper::FDirectorAPI::FDirectorAPI(FGenerationHelper & InGenerationHelper)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119956)

<a id="sym-1119868"></a>

## UE::Cook::FGenerationHelper::FDirectorAPI::FDirectorAPI

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 583 · prototype

```
UE::Cook::FGenerationHelper::FDirectorAPI::FDirectorAPI(const FDirectorAPI &)
```

Явное объявление · строки 583–583

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1119869"></a>

## UE::Cook::FGenerationHelper::FDirectorAPI::FDirectorAPI

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 584 · prototype

```
UE::Cook::FGenerationHelper::FDirectorAPI::FDirectorAPI(FDirectorAPI &&)
```

Явное объявление · строки 584–584

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1119870"></a>

## UE::Cook::FGenerationHelper::GetDirectorAPI

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 590 · prototype

```
FDirectorAPI UE::Cook::FGenerationHelper::GetDirectorAPI() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119955)

<a id="sym-1119871"></a>

## UE::Cook::FGenerationHelper::FPlatformData::SetKeepForIncremental

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 606 · prototype

```
void UE::Cook::FGenerationHelper::FPlatformData::SetKeepForIncremental(FGenerationHelper & GenerationHelper,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119933)

<a id="sym-1119872"></a>

## UE::Cook::FGenerationHelper::FPlatformData::ClearKeepForIncremental

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 607 · prototype

```
void UE::Cook::FGenerationHelper::FPlatformData::ClearKeepForIncremental(FGenerationHelper & GenerationHelper,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119936)

<a id="sym-1119873"></a>

## UE::Cook::FGenerationHelper::FPlatformData::SetKeepForGeneratorSave

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 608 · prototype

```
void UE::Cook::FGenerationHelper::FPlatformData::SetKeepForGeneratorSave(FGenerationHelper & GenerationHelper,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119942)

<a id="sym-1119874"></a>

## UE::Cook::FGenerationHelper::FPlatformData::ClearKeepForGeneratorSave

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 609 · prototype

```
void UE::Cook::FGenerationHelper::FPlatformData::ClearKeepForGeneratorSave(FGenerationHelper & GenerationHelper,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119945)

<a id="sym-1119875"></a>

## UE::Cook::FGenerationHelper::FindCheckedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 613 · prototype

```
FPlatformData & UE::Cook::FGenerationHelper::FindCheckedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119911)

<a id="sym-1119876"></a>

## UE::Cook::FGenerationHelper::FindCheckedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 614 · prototype

```
const FPlatformData & UE::Cook::FGenerationHelper::FindCheckedPlatformData(const ITargetPlatform * TargetPlatform) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 945](symbols-1120.md#sym-1119932) · [строка 961](symbols-1120.md#sym-1119934) · [строка 985](symbols-1120.md#sym-1119937) · [строка 1036](symbols-1120.md#sym-1119943)

<a id="sym-1119877"></a>

## UE::Cook::FGenerationHelper::ConditionalInitialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 615 · prototype

```
void UE::Cook::FGenerationHelper::ConditionalInitialize() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119914)

<a id="sym-1119878"></a>

## UE::Cook::FGenerationHelper::FindInfoNoInitialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 616 · prototype

```
FCookGenerationInfo * UE::Cook::FGenerationHelper::FindInfoNoInitialize(const FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119683)

<a id="sym-1119879"></a>

## UE::Cook::FGenerationHelper::FindInfoNoInitialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 617 · prototype

```
FCookGenerationInfo * UE::Cook::FGenerationHelper::FindInfoNoInitialize(FName PackageName)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119684)

<a id="sym-1119880"></a>

## UE::Cook::FGenerationHelper::NotifyCompletion

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 618 · prototype

```
void UE::Cook::FGenerationHelper::NotifyCompletion(ICookPackageSplitter::ETeardown Status)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119660)

<a id="sym-1119881"></a>

## UE::Cook::FGenerationHelper::PreGarbageCollectGCLifetimeData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 619 · prototype

```
void UE::Cook::FGenerationHelper::PreGarbageCollectGCLifetimeData()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119721)

<a id="sym-1119882"></a>

## UE::Cook::FGenerationHelper::PostGarbageCollectGCLifetimeData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 620 · prototype

```
void UE::Cook::FGenerationHelper::PostGarbageCollectGCLifetimeData(FCookGCDiagnosticContext & Context)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119722)

<a id="sym-1119883"></a>

## UE::Cook::FGenerationHelper::Uninitialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 621 · prototype

```
void UE::Cook::FGenerationHelper::Uninitialize()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119664)

<a id="sym-1119884"></a>

## UE::Cook::FGenerationHelper::ModifyNumSaved

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 622 · prototype

```
void UE::Cook::FGenerationHelper::ModifyNumSaved(const ITargetPlatform * TargetPlatform,int32 Delta)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119665)

<a id="sym-1119885"></a>

## UE::Cook::FGenerationHelper::OnNumSavedUpdated

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 623 · prototype

```
void UE::Cook::FGenerationHelper::OnNumSavedUpdated()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119666)

<a id="sym-1119886"></a>

## UE::Cook::FGenerationHelper::VerifyGeneratorPackageGarbageCollected

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 624 · prototype

```
void UE::Cook::FGenerationHelper::VerifyGeneratorPackageGarbageCollected(FCookGCDiagnosticContext & Context)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119727)

<a id="sym-1119887"></a>

## UE::Cook::FGenerationHelper::DemoteStalledPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 625 · prototype

```
void UE::Cook::FGenerationHelper::DemoteStalledPackages(UCookOnTheFlyServer & COTFS,bool bFromAllSavesCompleted)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119670)

<a id="sym-1119888"></a>

## UE::Cook::FCookGenerationInfo::FindCheckedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 674 · function

```
FCookGenerationInfo::FPlatformData & UE::Cook::FCookGenerationInfo::FindCheckedPlatformData(const ITargetPlatform * TargetPlatform)
```

Границы Ctags · строки 674–687

```
677 Объявляет — FPlatformData* PlatformData = PlatformDatas.Find(TargetPlatform);
678 Если (!PlatformData)
680   Вызывает UE_LOGF(LogCook, Error, "FCookGenerationInfo::FindCheckedPlatformData called for %ls on %ls, but doesn't already have it. This is a cook programming error.", *TargetPlatform->PlatformName(), *GetPackageName())
683   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
684   Записывает в PlatformData значение &PlatformDatas.FindOrAdd(TargetPlatform)
686 Возвращает *PlatformData
```

<a id="sym-1119889"></a>

## UE::Cook::FCookGenerationInfo::IsCreateAsMap

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 689 · function

```
bool UE::Cook::FCookGenerationInfo::IsCreateAsMap() const
```

AST · строки 689–692

```
691 Возвращает bCreateAsMap
```

<a id="sym-1119890"></a>

## UE::Cook::FCookGenerationInfo::SetIsCreateAsMap

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 694 · function

```
void UE::Cook::FCookGenerationInfo::SetIsCreateAsMap(bool bValue)
```

Выполняет присваивание bCreateAsMap из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 694–697

```
696 Записывает в bCreateAsMap значение bValue
```

<a id="sym-1119891"></a>

## UE::Cook::FCookGenerationInfo::HasCreatedPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 699 · function

```
bool UE::Cook::FCookGenerationInfo::HasCreatedPackage() const
```

AST · строки 699–703

```
701 Возвращает bHasCreatedPackage
```

<a id="sym-1119892"></a>

## UE::Cook::FCookGenerationInfo::SetHasCreatedPackage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 704 · function

```
void UE::Cook::FCookGenerationInfo::SetHasCreatedPackage(bool bValue)
```

Выполняет присваивание bHasCreatedPackage из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 704–707

```
706 Записывает в bHasCreatedPackage значение bValue
```

<a id="sym-1119893"></a>

## UE::Cook::FCookGenerationInfo::HasSavedEveryPlatform

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 709 · function

```
bool UE::Cook::FCookGenerationInfo::HasSavedEveryPlatform() const
```

AST · строки 709–717

```
711 Объявляет — bool bHasSaved = true;
712 Перебор — for (const TPair<const ITargetPlatform*, FPlatformData>& InfoPlatformPair : PlatformDatas)
714   Обновляет bHasSaved операцией &= с InfoPlatformPair.Value.bHasSaved
716 Возвращает bHasSaved
```

<a id="sym-1119894"></a>

## UE::Cook::FCookGenerationInfo::HasTakenOverCachedCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 719 · function

```
bool UE::Cook::FCookGenerationInfo::HasTakenOverCachedCookedPlatformData() const
```

AST · строки 719–722

```
721 Возвращает bTakenOverCachedCookedPlatformData
```

<a id="sym-1119895"></a>

## UE::Cook::FCookGenerationInfo::SetHasTakenOverCachedCookedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 724 · function

```
void UE::Cook::FCookGenerationInfo::SetHasTakenOverCachedCookedPlatformData(bool bValue)
```

Выполняет присваивание bTakenOverCachedCookedPlatformData из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 724–727

```
726 Записывает в bTakenOverCachedCookedPlatformData значение bValue
```

<a id="sym-1119896"></a>

## UE::Cook::FCookGenerationInfo::HasIssuedUndeclaredMovedObjectsWarning

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 729 · function

```
bool UE::Cook::FCookGenerationInfo::HasIssuedUndeclaredMovedObjectsWarning() const
```

AST · строки 729–732

```
731 Возвращает bIssuedUndeclaredMovedObjectsWarning
```

<a id="sym-1119897"></a>

## UE::Cook::FCookGenerationInfo::SetHasIssuedUndeclaredMovedObjectsWarning

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 734 · function

```
void UE::Cook::FCookGenerationInfo::SetHasIssuedUndeclaredMovedObjectsWarning(bool bValue)
```

Выполняет присваивание bIssuedUndeclaredMovedObjectsWarning из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 734–737

```
736 Записывает в bIssuedUndeclaredMovedObjectsWarning значение bValue
```

<a id="sym-1119898"></a>

## UE::Cook::FCookGenerationInfo::IsGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 739 · function

```
bool UE::Cook::FCookGenerationInfo::IsGenerator() const
```

AST · строки 739–742

```
741 Возвращает bGenerator
```

<a id="sym-1119899"></a>

## UE::Cook::FCookGenerationInfo::SetIsGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 744 · function

```
void UE::Cook::FCookGenerationInfo::SetIsGenerator(bool bValue)
```

Выполняет присваивание bGenerator из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 744–747

```
746 Записывает в bGenerator значение bValue
```

<a id="sym-1119900"></a>

## UE::Cook::FCookGenerationInfo::HasCalledPopulate

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 749 · function

```
bool UE::Cook::FCookGenerationInfo::HasCalledPopulate() const
```

AST · строки 749–752

```
751 Возвращает bHasCalledPopulate
```

<a id="sym-1119901"></a>

## UE::Cook::FCookGenerationInfo::SetHasCalledPopulate

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 754 · function

```
void UE::Cook::FCookGenerationInfo::SetHasCalledPopulate(bool bValue)
```

Выполняет присваивание bHasCalledPopulate из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 754–757

```
756 Записывает в bHasCalledPopulate значение bValue
```

<a id="sym-1119902"></a>

## UE::Cook::FCookGenerationInfo::IsCopyChunkAssignmentFromGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 759 · function

```
bool UE::Cook::FCookGenerationInfo::IsCopyChunkAssignmentFromGenerator() const
```

AST · строки 759–762

```
761 Возвращает bCopyChunkAssignmentFromGenerator
```

<a id="sym-1119903"></a>

## UE::Cook::FCookGenerationInfo::SetCopyChunkAssignmentFromGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 764 · function

```
void UE::Cook::FCookGenerationInfo::SetCopyChunkAssignmentFromGenerator(bool bValue)
```

Выполняет присваивание bCopyChunkAssignmentFromGenerator из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 764–767

```
766 Записывает в bCopyChunkAssignmentFromGenerator значение bValue
```

<a id="sym-1119904"></a>

## UE::Cook::FCookGenerationInfo::GetDependencies

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 769 · function

```
TConstArrayView<FAssetDependency> UE::Cook::FCookGenerationInfo::GetDependencies() const
```

AST · строки 769–772

```
771 Возвращает PackageDependencies
```

<a id="sym-1119905"></a>

## UE::Cook::FCookGenerationInfo::GetPackageName

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 774 · function

```
FString UE::Cook::FCookGenerationInfo::GetPackageName() const
```

AST · строки 774–777

```
776 Возвращает PackageData->GetPackageName().ToString()
```

<a id="sym-1119906"></a>

## UE::Cook::FCookGenerationInfo::FPlatformData::FPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 779 · function

```
UE::Cook::FCookGenerationInfo::FPlatformData::FPlatformData()
```

Границы Ctags · строки 779–782

```
781 Пустое тело функции.
```

<a id="sym-1119907"></a>

## UE::Cook::FCookGenerationInfo::FPlatformData::IsIncrementallySkipped

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 784 · function

```
bool UE::Cook::FCookGenerationInfo::FPlatformData::IsIncrementallySkipped() const
```

Границы Ctags · строки 784–787

```
786 Возвращает bIncrementallySkipped
```

<a id="sym-1119908"></a>

## UE::Cook::FCookGenerationInfo::FPlatformData::SetIncrementallySkipped

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 789 · function

```
void UE::Cook::FCookGenerationInfo::FPlatformData::SetIncrementallySkipped(bool bValue)
```

Выполняет присваивание bIncrementallySkipped из bValue. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 789–792

```
791 Записывает в bIncrementallySkipped значение bValue
```

<a id="sym-1119909"></a>

## UE::Cook::FCookGenerationInfo::FPlatformData::HasSaved

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 794 · function

```
bool UE::Cook::FCookGenerationInfo::FPlatformData::HasSaved() const
```

Границы Ctags · строки 794–797

```
796 Возвращает bHasSaved
```

<a id="sym-1119910"></a>

## UE::Cook::FCookGenerationInfo::FPlatformData::SetHasSaved

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 799 · function

```
void UE::Cook::FCookGenerationInfo::FPlatformData::SetHasSaved(FGenerationHelper & GenerationHelper,FCookGenerationInfo & Info,const ITargetPlatform * TargetPlatform,bool bValue,FWorkerId SourceWorkerId)
```

Границы Ctags · строки 799–811

```
802 Если (bValue != bHasSaved)
804   Записывает в bHasSaved значение bValue
805   Вызывает GenerationHelper.ModifyNumSaved(TargetPlatform, bValue ? 1 : -1)
806   Если (bHasSaved)
808     Записывает в Info.SavedOnWorker значение SourceWorkerId
```

<a id="sym-1119911"></a>

## UE::Cook::FGenerationHelper::FindCheckedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 813 · function

```
FGenerationHelper::FPlatformData & UE::Cook::FGenerationHelper::FindCheckedPlatformData(const ITargetPlatform * TargetPlatform)
```

Границы Ctags · строки 813–826

```
816 Объявляет — FPlatformData* PlatformData = PlatformDatas.Find(TargetPlatform);
817 Если (!PlatformData)
819   Вызывает UE_LOGF(LogCook, Error, "FGenerationHelper::FindCheckedPlatformData called for %ls on %ls, but doesn't already have it. This is a cook programming error.", *TargetPlatform->PlatformName(), *GetOwner().GetPackageName().ToString())
822   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
823   Записывает в PlatformData значение &PlatformDatas.FindOrAdd(TargetPlatform)
825 Возвращает *PlatformData
```

<a id="sym-1119912"></a>

## UE::Cook::FGenerationHelper::FindCheckedPlatformData

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 828 · function

```
const FGenerationHelper::FPlatformData & UE::Cook::FGenerationHelper::FindCheckedPlatformData(const ITargetPlatform * TargetPlatform) const
```

Границы Ctags · строки 828–832

```
831 Возвращает const_cast<FGenerationHelper&>(*this).FindCheckedPlatformData(TargetPlatform)
```

<a id="sym-1119913"></a>

## UE::Cook::FGenerationHelper::IsInitialized

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 834 · function

```
bool UE::Cook::FGenerationHelper::IsInitialized() const
```

Результат определяет оператор != для левого операнда InitializeStatus и правого операнда EInitializeStatus::Uninitialized.

AST · строки 834–837

```
836 Возвращает InitializeStatus != EInitializeStatus::Uninitialized
```

<a id="sym-1119914"></a>

## UE::Cook::FGenerationHelper::ConditionalInitialize

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 839 · function

```
void UE::Cook::FGenerationHelper::ConditionalInitialize() const
```

AST · строки 839–846

```
841 Если (InitializeStatus == EInitializeStatus::Uninitialized)
844   Вызывает const_cast<FGenerationHelper&>(*this).Initialize()
```

<a id="sym-1119915"></a>

## UE::Cook::FGenerationHelper::IsValid

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 848 · function

```
bool UE::Cook::FGenerationHelper::IsValid()
```

AST · строки 848–852

```
850 Вызывает ConditionalInitialize()
851 Возвращает InitializeStatus == EInitializeStatus::Valid
```

<a id="sym-1119916"></a>

## UE::Cook::FGenerationHelper::IsSaveGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 854 · function

```
bool UE::Cook::FGenerationHelper::IsSaveGenerator() const
```

AST · строки 854–857

```
856 Возвращает bSaveGenerator
```

<a id="sym-1119917"></a>

## UE::Cook::FGenerationHelper::IsSkipSaveExistingGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 859 · function

```
bool UE::Cook::FGenerationHelper::IsSkipSaveExistingGenerator() const
```

AST · строки 859–862

```
861 Возвращает bSkipSaveExistingGenerator
```

<a id="sym-1119918"></a>

## UE::Cook::FGenerationHelper::GetPackagesToGenerate

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 864 · function

```
TArrayView<UE::Cook::FCookGenerationInfo> UE::Cook::FGenerationHelper::GetPackagesToGenerate()
```

AST · строки 864–868

```
866 Вызывает ConditionalInitialize()
867 Возвращает PackagesToGenerate
```

<a id="sym-1119919"></a>

## UE::Cook::FGenerationHelper::GetOwnerInfo

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 870 · function

```
UE::Cook::FCookGenerationInfo & UE::Cook::FGenerationHelper::GetOwnerInfo()
```

Границы Ctags · строки 870–873

```
872 Возвращает OwnerInfo
```

<a id="sym-1119920"></a>

## UE::Cook::FGenerationHelper::GetOwnerInfo

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 875 · function

```
const UE::Cook::FCookGenerationInfo & UE::Cook::FGenerationHelper::GetOwnerInfo() const
```

Границы Ctags · строки 875–878

```
877 Возвращает OwnerInfo
```

<a id="sym-1119921"></a>

## UE::Cook::FGenerationHelper::GetOwner

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 880 · function

```
UE::Cook::FPackageData & UE::Cook::FGenerationHelper::GetOwner()
```

Границы Ctags · строки 880–883

```
882 Возвращает *OwnerInfo.PackageData
```

<a id="sym-1119922"></a>

## UE::Cook::FGenerationHelper::GetCookPackageSplitterInstance

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 885 · function

```
ICookPackageSplitter * UE::Cook::FGenerationHelper::GetCookPackageSplitterInstance() const
```

AST · строки 885–889

```
887 Вызывает ConditionalInitialize()
888 Возвращает CookPackageSplitterInstance.Get()
```

<a id="sym-1119923"></a>

## UE::Cook::FGenerationHelper::GetRegisteredSplitterType

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 891 · function

```
UE::Cook::Private::FRegisteredCookPackageSplitter * UE::Cook::FGenerationHelper::GetRegisteredSplitterType() const
```

AST · строки 891–895

```
893 Вызывает ConditionalInitialize()
894 Возвращает RegisteredSplitterType
```

<a id="sym-1119924"></a>

## UE::Cook::FGenerationHelper::GetSplitDataObjectName

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 897 · function

```
const FName UE::Cook::FGenerationHelper::GetSplitDataObjectName() const
```

AST · строки 897–901

```
899 Вызывает ConditionalInitialize()
900 Возвращает SplitDataObjectName
```

<a id="sym-1119925"></a>

## UE::Cook::FGenerationHelper::IsUseInternalReferenceToAvoidGarbageCollect

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 903 · function

```
bool UE::Cook::FGenerationHelper::IsUseInternalReferenceToAvoidGarbageCollect() const
```

AST · строки 903–907

```
905 Вызывает ConditionalInitialize()
906 Возвращает bUseInternalReferenceToAvoidGarbageCollect
```

<a id="sym-1119926"></a>

## UE::Cook::FGenerationHelper::IsRequiresGeneratorPackageDestructBeforeResplit

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 909 · function

```
bool UE::Cook::FGenerationHelper::IsRequiresGeneratorPackageDestructBeforeResplit() const
```

AST · строки 909–912

```
911 Возвращает bRequiresGeneratorPackageDestructBeforeResplit
```

<a id="sym-1119927"></a>

## UE::Cook::FGenerationHelper::DoesGeneratedRequireGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 914 · function

```
ICookPackageSplitter::EGeneratedRequiresGenerator UE::Cook::FGenerationHelper::DoesGeneratedRequireGenerator() const
```

AST · строки 914–918

```
916 Вызывает ConditionalInitialize()
917 Возвращает DoesGeneratedRequireGeneratorValue
```

<a id="sym-1119928"></a>

## UE::Cook::FGenerationHelper::GetOwnerObjectsToMove

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 920 · function

```
TConstArrayView<FWeakObjectPtr> UE::Cook::FGenerationHelper::GetOwnerObjectsToMove() const
```

AST · строки 920–923

```
922 Возвращает OwnerObjectsToMove
```

<a id="sym-1119929"></a>

## UE::Cook::FGenerationHelper::GetExternalActorDependencies

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 925 · function

```
TConstArrayView<FName> UE::Cook::FGenerationHelper::GetExternalActorDependencies()
```

AST · строки 925–928

```
927 Возвращает ExternalActorDependencies
```

<a id="sym-1119930"></a>

## UE::Cook::FGenerationHelper::ReleaseExternalActorDependencies

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 930 · function

```
TArray<FName> UE::Cook::FGenerationHelper::ReleaseExternalActorDependencies()
```

AST · строки 930–935

```
932 Объявляет — TArray<FName> Result = MoveTemp(ExternalActorDependencies);
933 Вызывает ExternalActorDependencies.Empty()
934 Возвращает Result
```

<a id="sym-1119931"></a>

## UE::Cook::FGenerationHelper::IsQueuedGeneratedPackagesFencePassed

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 937 · function

```
bool UE::Cook::FGenerationHelper::IsQueuedGeneratedPackagesFencePassed() const
```

AST · строки 937–940

```
939 Возвращает bQueuedGeneratedPackagesFencePassed
```

<a id="sym-1119932"></a>

## UE::Cook::FGenerationHelper::GetPreviousGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 942 · function

```
const TMap<FName,FAssetPackageData> & UE::Cook::FGenerationHelper::GetPreviousGeneratedPackages(const ITargetPlatform * TargetPlatform) const
```

Границы Ctags · строки 942–946

```
945 Возвращает FindCheckedPlatformData(TargetPlatform).PreviousGeneratedPackages
```

<a id="sym-1119933"></a>

## UE::Cook::FGenerationHelper::FPlatformData::SetKeepForIncremental

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 948 · function

```
void UE::Cook::FGenerationHelper::FPlatformData::SetKeepForIncremental(FGenerationHelper & GenerationHelper,const ITargetPlatform * TargetPlatform)
```

Границы Ctags · строки 948–957

```
951 Если (!ReferenceFromKeepForIncremental)
953   Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: SetKeepForIncremental for platform %ls.", *WriteToString<256>(GenerationHelper.GetOwner().GetPackageName()), *TargetPlatform->PlatformName())
955   Записывает в ReferenceFromKeepForIncremental значение &GenerationHelper
```

<a id="sym-1119934"></a>

## UE::Cook::FGenerationHelper::SetKeepForIncremental

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 959 · function

```
void UE::Cook::FGenerationHelper::SetKeepForIncremental(const ITargetPlatform * TargetPlatform)
```

AST · строки 959–962

```
961 Вызывает FindCheckedPlatformData(TargetPlatform).SetKeepForIncremental(*this, TargetPlatform)
```

<a id="sym-1119935"></a>

## UE::Cook::FGenerationHelper::SetKeepForIncrementalAllPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 964 · function

```
void UE::Cook::FGenerationHelper::SetKeepForIncrementalAllPlatforms()
```

AST · строки 964–970

```
966 Перебор — for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas)
968   Вызывает PlatformPair.Value.SetKeepForIncremental(*this, PlatformPair.Key)
```

<a id="sym-1119936"></a>

## UE::Cook::FGenerationHelper::FPlatformData::ClearKeepForIncremental

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 972 · function

```
void UE::Cook::FGenerationHelper::FPlatformData::ClearKeepForIncremental(FGenerationHelper & GenerationHelper,const ITargetPlatform * TargetPlatform)
```

Границы Ctags · строки 972–981

```
975 Если (ReferenceFromKeepForIncremental)
977   Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: ClearKeepForIncremental for platform %ls.", *WriteToString<256>(GenerationHelper.GetOwner().GetPackageName()), *TargetPlatform->PlatformName())
979   Вызывает ReferenceFromKeepForIncremental.SafeRelease()
```

<a id="sym-1119937"></a>

## UE::Cook::FGenerationHelper::ClearKeepForIncremental

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 983 · function

```
void UE::Cook::FGenerationHelper::ClearKeepForIncremental(const ITargetPlatform * TargetPlatform)
```

AST · строки 983–986

```
985 Вызывает FindCheckedPlatformData(TargetPlatform).ClearKeepForIncremental(*this, TargetPlatform)
```

<a id="sym-1119938"></a>

## UE::Cook::FGenerationHelper::ClearKeepForIncrementalAllPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 988 · function

```
void UE::Cook::FGenerationHelper::ClearKeepForIncrementalAllPlatforms()
```

AST · строки 988–994

```
990 Перебор — for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas)
992   Вызывает PlatformPair.Value.ClearKeepForIncremental(*this, PlatformPair.Key)
```

<a id="sym-1119939"></a>

## UE::Cook::FGenerationHelper::SetKeepForQueueResults

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 996 · function

```
void UE::Cook::FGenerationHelper::SetKeepForQueueResults()
```

AST · строки 996–1005

```
998 Если (!ReferenceFromKeepForQueueResults)
1000   Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: SetKeepForQueueResults.", *WriteToString<256>(GetOwner().GetPackageName()))
1003   Записывает в ReferenceFromKeepForQueueResults значение this
```

<a id="sym-1119940"></a>

## UE::Cook::FGenerationHelper::ClearKeepForQueueResults

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 1007 · function

```
void UE::Cook::FGenerationHelper::ClearKeepForQueueResults()
```

AST · строки 1007–1016

```
1009 Если (ReferenceFromKeepForQueueResults)
1011   Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: ClearKeepForQueueResults.", *WriteToString<256>(GetOwner().GetPackageName()))
1014   Вызывает ReferenceFromKeepForQueueResults.SafeRelease()
```

<a id="sym-1119941"></a>

## UE::Cook::FGenerationHelper::IsWaitingForQueueResults

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 1018 · function

```
bool UE::Cook::FGenerationHelper::IsWaitingForQueueResults() const
```

Возвращает результат ReferenceFromKeepForQueueResults.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1018–1021

```
1020 Возвращает ReferenceFromKeepForQueueResults.IsValid()
```

<a id="sym-1119942"></a>

## UE::Cook::FGenerationHelper::FPlatformData::SetKeepForGeneratorSave

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 1023 · function

```
void UE::Cook::FGenerationHelper::FPlatformData::SetKeepForGeneratorSave(FGenerationHelper & GenerationHelper,const ITargetPlatform * TargetPlatform)
```

Границы Ctags · строки 1023–1032

```
1026 Если (!ReferenceFromKeepForGeneratorSave)
1028   Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: SetKeepForGeneratorSave for platform %ls.", *WriteToString<256>(GenerationHelper.GetOwner().GetPackageName()), *TargetPlatform->PlatformName())
1030   Записывает в ReferenceFromKeepForGeneratorSave значение &GenerationHelper
```

<a id="sym-1119943"></a>

## UE::Cook::FGenerationHelper::SetKeepForGeneratorSave

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 1034 · function

```
void UE::Cook::FGenerationHelper::SetKeepForGeneratorSave(const ITargetPlatform * TargetPlatform)
```

AST · строки 1034–1037

```
1036 Вызывает FindCheckedPlatformData(TargetPlatform).SetKeepForGeneratorSave(*this, TargetPlatform)
```

<a id="sym-1119944"></a>

## UE::Cook::FGenerationHelper::SetKeepForGeneratorSaveAllPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 1039 · function

```
void UE::Cook::FGenerationHelper::SetKeepForGeneratorSaveAllPlatforms()
```

AST · строки 1039–1045

```
1041 Перебор — for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas)
1043   Вызывает PlatformPair.Value.SetKeepForGeneratorSave(*this, PlatformPair.Key)
```

<a id="sym-1119945"></a>

## UE::Cook::FGenerationHelper::FPlatformData::ClearKeepForGeneratorSave

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 1047 · function

```
void UE::Cook::FGenerationHelper::FPlatformData::ClearKeepForGeneratorSave(FGenerationHelper & GenerationHelper,const ITargetPlatform * TargetPlatform)
```

Границы Ctags · строки 1047–1056

```
1050 Если (ReferenceFromKeepForGeneratorSave)
1052   Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: ClearKeepForGeneratorSave for platform %ls.", *WriteToString<256>(GenerationHelper.GetOwner().GetPackageName()), *TargetPlatform->PlatformName())
1054   Вызывает ReferenceFromKeepForGeneratorSave.SafeRelease()
```

<a id="sym-1119946"></a>

## UE::Cook::FGenerationHelper::ClearKeepForGeneratorSave

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 1058 · function

```
void UE::Cook::FGenerationHelper::ClearKeepForGeneratorSave(const ITargetPlatform * TargetPlatform)
```

AST · строки 1058–1061

```
1060 Вызывает FindCheckedPlatformData(TargetPlatform).ClearKeepForGeneratorSave(*this, TargetPlatform)
```

<a id="sym-1119947"></a>

## UE::Cook::FGenerationHelper::ClearKeepForGeneratorSaveAllPlatforms

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 1063 · function

```
void UE::Cook::FGenerationHelper::ClearKeepForGeneratorSaveAllPlatforms()
```

AST · строки 1063–1069

```
1065 Перебор — for (TPair<const ITargetPlatform*, FPlatformData>& PlatformPair : PlatformDatas)
1067   Вызывает PlatformPair.Value.ClearKeepForGeneratorSave(*this, PlatformPair.Key)
```

<a id="sym-1119948"></a>

## UE::Cook::FGenerationHelper::SetKeepForAllSavedOrGC

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 1071 · function

```
void UE::Cook::FGenerationHelper::SetKeepForAllSavedOrGC()
```

AST · строки 1071–1086

```
1073 Если (!bKeepForAllSavedOrGC)
1075   Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: SetKeepForAllSavedOrGC.", *WriteToString<256>(GetOwner().GetPackageName()))
1078   Записывает в ReferenceFromKeepForAllSavedOrGC значение this
1079   Записывает в bKeepForAllSavedOrGC значение true
1081 Иначе
1084   Вызывает check(ReferenceFromKeepForAllSavedOrGC)
```

<a id="sym-1119949"></a>

## UE::Cook::FGenerationHelper::ClearKeepForAllSavedOrGC

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 1088 · function

```
void UE::Cook::FGenerationHelper::ClearKeepForAllSavedOrGC()
```

AST · строки 1088–1106

```
1090 Если (bKeepForAllSavedOrGC)
1092   Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: ClearKeepForAllSavedOrGC.", *WriteToString<256>(GetOwner().GetPackageName()))
1095   Записывает в bKeepForAllSavedOrGC значение false
1096   Если (!bKeepForAllSavedOrGC && !bKeepForCompletedAllSavesMessage)
1098     Вызывает ReferenceFromKeepForAllSavedOrGC.SafeRelease()
1101 Иначе
1104   Вызывает check(bKeepForAllSavedOrGC || bKeepForCompletedAllSavesMessage || !ReferenceFromKeepForAllSavedOrGC)
```

<a id="sym-1119950"></a>

## UE::Cook::FGenerationHelper::SetKeepForCompletedAllSavesMessage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 1108 · function

```
void UE::Cook::FGenerationHelper::SetKeepForCompletedAllSavesMessage()
```

AST · строки 1108–1123

```
1110 Если (!bKeepForCompletedAllSavesMessage)
1112   Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: SetKeepForCompletedAllSavesMessage.", *WriteToString<256>(GetOwner().GetPackageName()))
1115   Записывает в ReferenceFromKeepForAllSavedOrGC значение this
1116   Записывает в bKeepForCompletedAllSavesMessage значение true
1118 Иначе
1121   Вызывает check(ReferenceFromKeepForAllSavedOrGC)
```

<a id="sym-1119951"></a>

## UE::Cook::FGenerationHelper::ClearKeepForCompletedAllSavesMessage

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 1125 · function

```
void UE::Cook::FGenerationHelper::ClearKeepForCompletedAllSavesMessage()
```

AST · строки 1125–1143

```
1127 Если (bKeepForCompletedAllSavesMessage)
1129   Вызывает UE_LOGF(LogCookGenerationHelper, Verbose, "%ls: ClearKeepForCompletedAllSavesMessage.", *WriteToString<256>(GetOwner().GetPackageName()))
1132   Записывает в bKeepForCompletedAllSavesMessage значение false
1133   Если (!bKeepForAllSavedOrGC && !bKeepForCompletedAllSavesMessage)
1135     Вызывает ReferenceFromKeepForAllSavedOrGC.SafeRelease()
1138 Иначе
1141   Вызывает check(bKeepForAllSavedOrGC || bKeepForCompletedAllSavesMessage || !ReferenceFromKeepForAllSavedOrGC)
```

<a id="sym-1119952"></a>

## UE::Cook::FGenerationHelper::GetWorkerIdThatSavedGenerator

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 1145 · function

```
FWorkerId UE::Cook::FGenerationHelper::GetWorkerIdThatSavedGenerator() const
```

AST · строки 1145–1148

```
1147 Возвращает OwnerInfo.SavedOnWorker
```

<a id="sym-1119953"></a>

## UE::Cook::FGenerationHelper::GetMPCookNextAssignmentIndex

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 1150 · function

```
int32 & UE::Cook::FGenerationHelper::GetMPCookNextAssignmentIndex()
```

Границы Ctags · строки 1150–1153

```
1152 Возвращает MPCookNextAssignmentIndex
```

<a id="sym-1119954"></a>

## UE::Cook::FGenerationHelper::SetAllPlatformsSaved

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 1155 · function

```
void UE::Cook::FGenerationHelper::SetAllPlatformsSaved(FPackageData & PackageData,FCookGenerationInfo * Info)
```

AST · строки 1155–1175

```
1157 Если (!Info)
1163   Записывает в Info значение FindInfoNoInitialize(PackageData)
1165 Если (Info)
1167   Перебор — for (TPair<const ITargetPlatform*, FCookGenerationInfo::FPlatformData>& PlatformPair : Info->PlatformDatas)
1169     Объявляет — const ITargetPlatform* TargetPlatform = PlatformPair.Key;
1170     Объявляет — FCookGenerationInfo::FPlatformData& InfoPlatformData = PlatformPair.Value;
1171     Вызывает InfoPlatformData.SetHasSaved(*this, *Info, TargetPlatform, true /* bValue */, FWorkerId::Local())
```

<a id="sym-1119955"></a>

## UE::Cook::FGenerationHelper::GetDirectorAPI

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 1177 · function

```
FGenerationHelper::FDirectorAPI UE::Cook::FGenerationHelper::GetDirectorAPI() const
```

AST · строки 1177–1180

```
1179 Возвращает FDirectorAPI(const_cast<FGenerationHelper&>(*this))
```

<a id="sym-1119956"></a>

## UE::Cook::FGenerationHelper::FDirectorAPI::FDirectorAPI

Source/Editor/UnrealEd/Private/Cooker/CookGenerationHelper.h, строка 1182 · function

```
UE::Cook::FGenerationHelper::FDirectorAPI::FDirectorAPI(FGenerationHelper & InGenerationHelper)
```

Границы Ctags · строки 1182–1185

```
1184 Пустое тело функции.
```

<a id="sym-1119957"></a>

## UE::Cook::CalculateGlobalDependenciesHash

Source/Editor/UnrealEd/Private/Cooker/CookGlobalDependencies.cpp, строка 21 · function

```
void UE::Cook::CalculateGlobalDependenciesHash(const ITargetPlatform * Platform,const UCookOnTheFlyServer & COTFS)
```

AST · строки 21–89

```
23 Объявляет — UE::ConfigAccessTracking::FIgnoreScope Ignore;
25 Объявляет — FBlake3 Hasher;
27 Вызывает UE_LOGF(LogCook, Display, "CalculateGlobalDependenciesHash(%ls):", *Platform->PlatformName())
30 Вызывает Hasher.Update(&CookIncrementalVersion, sizeof(CookIncrementalVersion))
31 Вызывает UE_LOGF(LogCook, Display, "\tFGuid CookIncrementalVersion = %ls", *WriteToString<64>(CookIncrementalVersion))
35 Вызывает Hasher.Update(&ProjectCookIncrementalVersion, sizeof(ProjectCookIncrementalVersion))
36 Вызывает UE_LOGF(LogCook, Display, "\t[Editor]:CookSettings.ProjectCookIncrementalVersion = %ls", *WriteToString<64>(ProjectCookIncrementalVersion))
40 Объявляет — bool bValue = false;
41 Вызывает GConfig->GetBool(TEXT("Core.System"), TEXT("CanStripEditorOnlyExportsAndImports"), bValue, GEngineIni)
42 Вызывает Hasher.Update(&bValue, sizeof(bValue))
43 Вызывает UE_LOGF(LogCook, Display, "\t[Engine]:Core.System.CanStripEditorOnlyExportsAndImports = %ls", bValue ? TEXT("True") : TEXT("False"))
47 Объявляет — bool bValue = false;
48 Вызывает GConfig->GetBool(TEXT("Core.System"), TEXT("CanSkipEditorReferencedPackagesWhenCooking"), bValue, GEngineIni)
49 Вызывает Hasher.Update(&bValue, sizeof(bValue))
50 Вызывает UE_LOGF(LogCook, Display, "\t[Engine]:Core.System.CanSkipEditorReferencedPackagesWhenCooking = %ls", bValue ? TEXT("True") : TEXT("False"))
54 Объявляет — bool bCanUseUnversionedPropertySerialization = CanUseUnversionedPropertySerialization(Platform);
55 Вызывает Hasher.Update(&bCanUseUnversionedPropertySerialization, sizeof(bCanUseUnversionedPropertySerialization))
56 Вызывает UE_LOGF(LogCook, Display, "\tCanUseUnversionedPropertySerialization = %ls", bCanUseUnversionedPropertySerialization ? TEXT("True") : TEXT("False"))
60 Объявляет — TArray<FString> AssetList;
61 Вызывает GConfig->GetArray(TEXT("CookSettings"), TEXT("AutomaticOptionalInclusionAssetType"), AssetList, GEditorIni)
62 Перебор — for (const FString& AssetType : AssetList)
64   Вызывает Hasher.Update(*AssetType, AssetType.NumBytesWithoutNull())
66 Вызывает UE_LOGF(LogCook, Display, "\t[Editor]:CookSettings.AutomaticOptionalInclusionAssetType = %ls", *FString::Join(AssetList, TEXT(", ")))
70 Объявляет — bool bIsUnversioned = COTFS.IsCookFlagSet(ECookInitializationFlags::Unversioned);
71 Вызывает Hasher.Update(&bIsUnversioned, sizeof(bIsUnversioned))
72 Вызывает UE_LOGF(LogCook, Display, "\tIsCookFlagSet(ECookInitializationFlags::Unversioned) = %ls", bIsUnversioned ? TEXT("True") : TEXT("False"))
76 Объявляет — FBlake3 GlobalRedirectHasher;
77 Вызывает FCoreRedirects::AppendHashOfGlobalRedirects(GlobalRedirectHasher)
79 Объявляет — FBlake3Hash GlobalRedirectHash = GlobalRedirectHasher.Finalize();
80 Вызывает Hasher.Update(&GlobalRedirectHash, sizeof(GlobalRedirectHash))
82 Объявляет — FString GlobalRedirectHashString = LexToString(GlobalRedirectHash);
83 Вызывает UE_LOGF(LogCook, Display, "\tFCoreRedirects::AppendHashOfGlobalRedirects = %ls", *GlobalRedirectHashString)
86 Объявляет — FBlake3Hash Hash = Hasher.Finalize();
87 Вызывает UE_LOGF(LogCook, Display, "\tGlobalDependenciesHash(%ls) = %ls", *Platform->PlatformName(), *LexToString(Hash))
88 Вызывает GlobalHash.Add(Platform, Hash)
```

<a id="sym-1119958"></a>

## UE::Cook::GetGlobalDependenciesHash

Source/Editor/UnrealEd/Private/Cooker/CookGlobalDependencies.cpp, строка 91 · function

```
FBlake3Hash UE::Cook::GetGlobalDependenciesHash(const ITargetPlatform * Platform)
```

AST · строки 91–101

```
93 Объявляет — FBlake3Hash* Hash = GlobalHash.Find(Platform);
94 Если (!Hash)
96   Вызывает UE_LOGF(LogCook, Error, "CalculateGlobalDependenciesHash was not called for platform %ls", *Platform->PlatformName())
97   Возвращает FBlake3Hash()
100 Возвращает *Hash
```

<a id="sym-1119959"></a>

## UE::Cook::CalculateGlobalDependenciesHash

Source/Editor/UnrealEd/Private/Cooker/CookGlobalDependencies.h, строка 13 · prototype

```
void UE::Cook::CalculateGlobalDependenciesHash(const ITargetPlatform * Platform,const UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119957)

Комментарий исходника

```
Calculate a hash representing the dependencies applied to every package.
Some dependencies are per platform so this function needs to be called per platform cooked.
```

<a id="sym-1119960"></a>

## UE::Cook::GetGlobalDependenciesHash

Source/Editor/UnrealEd/Private/Cooker/CookGlobalDependencies.h, строка 15 · prototype

```
FBlake3Hash UE::Cook::GetGlobalDependenciesHash(const ITargetPlatform * Platform)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119958)

<a id="sym-1119961"></a>

## LLM_DEFINE_TAG

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 23 · prototype

```
LLM_DEFINE_TAG(EDLCookChecker)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1119962"></a>

## FEDLCookChecker::FEDLNodeHash::FEDLNodeHash

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 25 · function

```
FEDLCookChecker::FEDLNodeHash::FEDLNodeHash()
```

Границы Ctags · строки 25–30

```
29 Пустое тело функции.
```

<a id="sym-1119963"></a>

## FEDLCookChecker::FEDLNodeHash::FEDLNodeHash

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 32 · function

```
FEDLCookChecker::FEDLNodeHash::FEDLNodeHash(const FEDLNodeHash & Other)
```

Границы Ctags · строки 32–38

```
37 Записывает в *this значение Other
```

<a id="sym-1119964"></a>

## FEDLCookChecker::FEDLNodeHash::FEDLNodeHash

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 40 · function

```
FEDLCookChecker::FEDLNodeHash::FEDLNodeHash(const TArray<FEDLNodeData> * InNodes,FEDLNodeID InNodeID,EObjectEvent InObjectEvent)
```

Границы Ctags · строки 40–46

```
45 Пустое тело функции.
```

<a id="sym-1119965"></a>

## FEDLCookChecker::FEDLNodeHash::FEDLNodeHash

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 48 · function

```
FEDLCookChecker::FEDLNodeHash::FEDLNodeHash(const TArray<FEDLNodeData> * InNodes,FEDLNodeID InParentNodeID,FName InObjectName,EObjectEvent InObjectEvent)
```

Границы Ctags · строки 48–54

```
53 Пустое тело функции.
```

<a id="sym-1119966"></a>

## FEDLCookChecker::FEDLNodeHash::FEDLNodeHash

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 56 · function

```
FEDLCookChecker::FEDLNodeHash::FEDLNodeHash(TObjectPtr<UObject> InObject,EObjectEvent InObjectEvent)
```

Границы Ctags · строки 56–61

```
60 Пустое тело функции.
```

<a id="sym-1119967"></a>

## FEDLCookChecker::FEDLNodeHash::operator ==

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 63 · function

```
bool FEDLCookChecker::FEDLNodeHash::operator ==(const FEDLNodeHash & Other) const
```

Границы Ctags · строки 63–89

```
65 Если (ObjectEvent != Other.ObjectEvent)
67   Возвращает false
70 Если (GetName() != Other.GetName())
72   Возвращает false
74 Объявляет — FEDLCookChecker::FEDLNodeHash CurrentThis;
75 Объявляет — FEDLCookChecker::FEDLNodeHash CurrentOther;
76 Объявляет — bool bCurrentThisValid = TryGetParent(CurrentThis);
77 Объявляет — bool bOtherThisValid = Other.TryGetParent(CurrentOther);
79 Цикл с условием — while (bCurrentThisValid && bOtherThisValid)
81   Если (CurrentThis.GetName() != CurrentOther.GetName())
83     Возвращает false
85   Записывает в bCurrentThisValid значение CurrentThis.TryGetParent(CurrentThis)
86   Записывает в bOtherThisValid значение CurrentOther.TryGetParent(CurrentOther)
88 Возвращает bCurrentThisValid == bOtherThisValid
```

<a id="sym-1119968"></a>

## FEDLCookChecker::FEDLNodeHash::operator =

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 91 · function

```
FEDLCookChecker::FEDLNodeHash & FEDLCookChecker::FEDLNodeHash::operator =(const FEDLNodeHash & Other)
```

Границы Ctags · строки 91–115

```
93 Записывает в NodeHashType значение Other.NodeHashType
94 Выбор ветви — switch (NodeHashType)
96   Ветка ENodeHashType::Node
97     Записывает в NodeTypeData.Nodes значение Other.NodeTypeData.Nodes
98     Записывает в NodeTypeData.NodeID значение Other.NodeTypeData.NodeID
99     Выходит из ближайшего цикла или switch — break;
100   Ветка ENodeHashType::Object
101     Записывает в ObjectTypeData.Object значение Other.ObjectTypeData.Object
102     Выходит из ближайшего цикла или switch — break;
103   Ветка ENodeHashType::NameAndParentNode
104     Записывает в NameTypeData.ObjectName значение Other.NameTypeData.ObjectName
105     Записывает в NameTypeData.Nodes значение Other.NameTypeData.Nodes
106     Записывает в NameTypeData.ParentID значение Other.NameTypeData.ParentID
107     Выходит из ближайшего цикла или switch — break;
108   Ветка default
109     Вызывает checkNoEntry()
110     Выходит из ближайшего цикла или switch — break;
112 Записывает в ObjectEvent значение Other.ObjectEvent
114 Возвращает *this
```

<a id="sym-1119969"></a>

## GetTypeHash

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 117 · function

```
uint32 GetTypeHash(const FEDLCookChecker::FEDLNodeHash & A)
```

Возвращает результат FEDLCookChecker::FEDLNodeHash::GetTypeHashInternal с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает FEDLCookChecker::FEDLNodeHash::GetTypeHashInternal(A)
```

<a id="sym-1119970"></a>

## FEDLCookChecker::FEDLNodeHash::GetTypeHashInternal

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 122 · function

```
uint32 FEDLCookChecker::FEDLNodeHash::GetTypeHashInternal(const FEDLCookChecker::FEDLNodeHash & A)
```

Границы Ctags · строки 122–170

```
124 Объявляет — auto GetTypeHashFromNodeOuterChain = [](uint32 Hash, const TArray<FEDLCookChecker::FEDLNodeData>& Nodes, FEDLCookChecker::FEDLNodeID ParentNodeID, FName ObjectName) { Hash = HashCombine(Hash, GetTypeHash(ObjectName)); while (ParentNodeID != NodeIDInvalid) { const FEDLCookChecker::FEDLNodeData& ParentNode = Nodes[ParentNodeID]; Hash = HashCombine(Hash, GetTypeHash(ParentNode.Name)); ParentNodeID = ParentNode.ParentID; } return Hash; };
138 Объявляет — uint32 Hash = 0;
139 Выбор ветви — switch (A.NodeHashType)
141   Ветка ENodeHashType::Node
143     Объявляет — const TArray<FEDLCookChecker::FEDLNodeData>& Nodes = *A.NodeTypeData.Nodes;
144     Объявляет — const FEDLCookChecker::FEDLNodeData& Node = Nodes[A.NodeTypeData.NodeID];
145     Записывает в Hash значение GetTypeHashFromNodeOuterChain(Hash, Nodes, Node.ParentID, Node.Name)
146     Выходит из ближайшего цикла или switch — break;
148   Ветка ENodeHashType::Object
150     Объявляет — TObjectPtr<const UObject> Object = A.ObjectTypeData.Object;
151     Цикл с условием — while (Object)
153       Записывает в Hash значение HashCombine(Hash, GetTypeHash(Object.GetFName()))
154       Записывает в Object значение Object.GetOuter()
156     Выходит из ближайшего цикла или switch — break;
158   Ветка ENodeHashType::NameAndParentNode
160     Объявляет — const TArray<FEDLCookChecker::FEDLNodeData>& Nodes = *A.NameTypeData.Nodes;
161     Записывает в Hash значение GetTypeHashFromNodeOuterChain(Hash, Nodes, A.NameTypeData.ParentID, A.NameTypeData.ObjectName)
162     Выходит из ближайшего цикла или switch — break;
164   Ветка default
165     Вызывает checkNoEntry()
166     Выходит из ближайшего цикла или switch — break;
169 Возвращает (Hash << 1) | (uint32)A.ObjectEvent
```

<a id="sym-1119971"></a>

## FEDLCookChecker::FEDLNodeHash::GetTypeHashInternal::__anon4ba8d2160102

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 127 · function

```
FEDLCookChecker::FEDLNodeHash::GetTypeHashInternal::__anon4ba8d2160102(uint32 Hash, const TArray<FEDLCookChecker::FEDLNodeData>& Nodes, FEDLCookChecker::FEDLNodeID ParentNodeID, FName ObjectName)
```

Лямбда AST · строки 127–136

```
125 Захват лямбды — []
128 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ObjectName))
129 Цикл с условием — while (ParentNodeID != NodeIDInvalid)
131   Объявляет — const FEDLCookChecker::FEDLNodeData& ParentNode = Nodes[ParentNodeID];
132   Записывает в Hash значение HashCombine(Hash, GetTypeHash(ParentNode.Name))
133   Записывает в ParentNodeID значение ParentNode.ParentID
135 Возвращает Hash
```

<a id="sym-1119972"></a>

## FEDLCookChecker::FEDLNodeHash::GetName

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 172 · function

```
FName FEDLCookChecker::FEDLNodeHash::GetName() const
```

Границы Ctags · строки 172–186

```
174 Выбор ветви — switch (NodeHashType)
176   Ветка ENodeHashType::Node
177     Возвращает (*NodeTypeData.Nodes)[NodeTypeData.NodeID].Name
178   Ветка ENodeHashType::Object
179     Возвращает ObjectTypeData.Object.GetFName()
180   Ветка ENodeHashType::NameAndParentNode
181     Возвращает NameTypeData.ObjectName
182   Ветка default
183     Вызывает checkNoEntry()
184     Возвращает NAME_None
```

<a id="sym-1119973"></a>

## FEDLCookChecker::FEDLNodeHash::TryGetParent

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 188 · function

```
bool FEDLCookChecker::FEDLNodeHash::TryGetParent(FEDLCookChecker::FEDLNodeHash & Parent) const
```

Границы Ctags · строки 188–224

```
190 Объявляет — EObjectEvent ParentObjectEvent = EObjectEvent::Create;
191 Выбор ветви — switch (NodeHashType)
193   Ветка ENodeHashType::Node
195     Объявляет — FEDLNodeID ParentID = (*NodeTypeData.Nodes)[NodeTypeData.NodeID].ParentID;
196     Если (ParentID != NodeIDInvalid)
198       Записывает в Parent значение FEDLNodeHash(NodeTypeData.Nodes, ParentID, ParentObjectEvent)
199       Возвращает true
201     Возвращает false
203   Ветка ENodeHashType::Object
205     Объявляет — TObjectPtr<UObject> ParentObject = ObjectTypeData.Object.GetOuter();
206     Если (ParentObject)
208       Записывает в Parent значение FEDLNodeHash(ParentObject, ParentObjectEvent)
209       Возвращает true
211     Возвращает false
213   Ветка ENodeHashType::NameAndParentNode
214     Если (NameTypeData.ParentID != NodeIDInvalid)
216       Записывает в Parent значение FEDLNodeHash(NameTypeData.Nodes, NameTypeData.ParentID, ParentObjectEvent)
217       Возвращает true
219     Возвращает false
220   Ветка default
221     Вызывает checkNoEntry()
222     Возвращает false
```

<a id="sym-1119974"></a>

## FEDLCookChecker::FEDLNodeHash::GetObjectEvent

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 226 · function

```
FEDLCookChecker::EObjectEvent FEDLCookChecker::FEDLNodeHash::GetObjectEvent() const
```

Границы Ctags · строки 226–229

```
228 Возвращает ObjectEvent
```

<a id="sym-1119975"></a>

## FEDLCookChecker::FEDLNodeHash::SetNodes

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 231 · function

```
void FEDLCookChecker::FEDLNodeHash::SetNodes(const TArray<FEDLNodeData> * InNodes)
```

Границы Ctags · строки 231–247

```
233 Выбор ветви — switch (NodeHashType)
235   Ветка ENodeHashType::Node
236     Записывает в NodeTypeData.Nodes значение InNodes
237     Выходит из ближайшего цикла или switch — break;
238   Ветка ENodeHashType::Object
239     Выходит из ближайшего цикла или switch — break;
240   Ветка ENodeHashType::NameAndParentNode
241     Записывает в NameTypeData.Nodes значение InNodes
242     Выходит из ближайшего цикла или switch — break;
243   Ветка default
244     Вызывает checkNoEntry()
245     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1119976"></a>

## FEDLCookChecker::FEDLNodeData::FEDLNodeData

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 249 · function

```
FEDLCookChecker::FEDLNodeData::FEDLNodeData(FEDLNodeID InID,FEDLNodeID InParentID,FName InName,EObjectEvent InObjectEvent)
```

Границы Ctags · строки 249–256

```
255 Пустое тело функции.
```

<a id="sym-1119977"></a>

## FEDLCookChecker::FEDLNodeData::FEDLNodeData

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 258 · function

```
FEDLCookChecker::FEDLNodeData::FEDLNodeData(FEDLNodeID InID,FEDLNodeID InParentID,FName InName,FEDLNodeData && Other)
```

Передаёт управление Other.ImportingPackagesSorted.Empty без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 258–268

```
267 Вызывает Other.ImportingPackagesSorted.Empty()
```

<a id="sym-1119978"></a>

## FEDLCookChecker::FEDLNodeData::GetNodeHash

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 270 · function

```
FEDLCookChecker::FEDLNodeHash FEDLCookChecker::FEDLNodeData::GetNodeHash(const FEDLCookChecker & Owner) const
```

Возвращает результат FEDLNodeHash с аргументами &Owner.Nodes, ID, ObjectEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 270–273

```
272 Возвращает FEDLNodeHash(&Owner.Nodes, ID, ObjectEvent)
```

<a id="sym-1119979"></a>

## FEDLCookChecker::FEDLNodeData::ToString

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 275 · function

```
FString FEDLCookChecker::FEDLNodeData::ToString(const FEDLCookChecker & Owner) const
```

Границы Ctags · строки 275–292

```
277 Объявляет — TStringBuilder<NAME_SIZE> Result;
278 Выбор ветви — switch (ObjectEvent)
280   Ветка EObjectEvent::Create
281     Операция — Result << TEXT("Create:")
282     Выходит из ближайшего цикла или switch — break;
283   Ветка EObjectEvent::Serialize
284     Операция — Result << TEXT("Serialize:")
285     Выходит из ближайшего цикла или switch — break;
286   Ветка default
287     Вызывает check(false)
288     Выходит из ближайшего цикла или switch — break;
290 Вызывает AppendPathName(Owner, Result)
291 Возвращает FString(Result)
```

<a id="sym-1119980"></a>

## FEDLCookChecker::FEDLNodeData::AppendPathName

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 294 · function

```
void FEDLCookChecker::FEDLNodeData::AppendPathName(const FEDLCookChecker & Owner,FStringBuilderBase & Result) const
```

Границы Ctags · строки 294–304

```
296 Если (ParentID != NodeIDInvalid)
298   Объявляет — const FEDLNodeData& ParentNode = Owner.Nodes[ParentID];
299   Вызывает ParentNode.AppendPathName(Owner, Result)
300   Объявляет — bool bParentIsOutermost = ParentNode.ParentID == NodeIDInvalid;
301   Операция — Result << (bParentIsOutermost ? TEXT(".") : SUBOBJECT_DELIMITER)
303 Вызывает Name.AppendString(Result)
```

<a id="sym-1119981"></a>

## FEDLCookChecker::FEDLNodeData::GetPackageName

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 306 · function

```
FName FEDLCookChecker::FEDLNodeData::GetPackageName(const FEDLCookChecker & Owner) const
```

Границы Ctags · строки 306–314

```
308 Если (ParentID != NodeIDInvalid)
311   Возвращает Owner.Nodes[ParentID].GetPackageName(Owner)
313 Возвращает Name
```

<a id="sym-1119982"></a>

## FEDLCookChecker::FEDLNodeData::Merge

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 316 · function

```
void FEDLCookChecker::FEDLNodeData::Merge(FEDLCookChecker::FEDLNodeData && Other)
```

Границы Ctags · строки 316–324

```
318 Вызывает check(ObjectEvent == Other.ObjectEvent)
319 Записывает в bIsExport значение bIsExport || Other.bIsExport
321 Вызывает ImportingPackagesSorted.Append(Other.ImportingPackagesSorted)
322 Вызывает Algo::Sort(ImportingPackagesSorted, FNameFastLess())
323 Вызывает ImportingPackagesSorted.SetNum(Algo::Unique(ImportingPackagesSorted), EAllowShrinking::Yes)
```

<a id="sym-1119983"></a>

## FEDLCookCheckerThreadState::FEDLCookCheckerThreadState

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 326 · function

```
FEDLCookCheckerThreadState::FEDLCookCheckerThreadState()
```

AST · строки 326–332

```
328 Вызывает Checker.SetActiveIfNeeded()
330 Объявляет — FScopeLock CookCheckerInstanceLock(&FEDLCookChecker::CookCheckerInstanceCritical);
331 Вызывает FEDLCookChecker::CookCheckerInstances.Add(&Checker)
```

<a id="sym-1119984"></a>

## FEDLCookChecker::SetActiveIfNeeded

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 334 · function

```
void FEDLCookChecker::SetActiveIfNeeded()
```

AST · строки 334–337

```
336 Записывает в bIsActive значение !FParse::Param(FCommandLine::Get(), TEXT("DisableEDLCookChecker"))
```

<a id="sym-1119985"></a>

## FEDLCookChecker::Reset

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 339 · function

```
void FEDLCookChecker::Reset()
```

AST · строки 339–347

```
341 Вызывает check(!UE::IsSavingPackage())
343 Вызывает Nodes.Reset()
344 Вызывает NodeHashToNodeID.Reset()
345 Вызывает NodePrereqs.Reset()
346 Записывает в bIsActive значение false
```

<a id="sym-1119986"></a>

## FEDLCookChecker::AddImport

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 349 · function

```
void FEDLCookChecker::AddImport(TObjectPtr<UObject> Import,UPackage * ImportingPackage)
```

AST · строки 349–360

```
351 Если (bIsActive)
353   Если (!Import->GetOutermost()->HasAnyPackageFlags(PKG_CompiledIn))
355     Вызывает LLM_SCOPE_BYTAG(EDLCookChecker)
356     Объявляет — FEDLNodeID NodeId = FindOrAddNode(FEDLNodeHash(Import, EObjectEvent::Serialize));
357     Вызывает RecordImportFromPackage(NodeId, ImportingPackage->GetFName())
```

<a id="sym-1119987"></a>

## FEDLCookChecker::RecordImportFromPackage

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 362 · function

```
void FEDLCookChecker::RecordImportFromPackage(FEDLNodeID NodeId,FName ImportingPackageName)
```

AST · строки 362–371

```
364 Объявляет — FEDLNodeData& NodeData = Nodes[NodeId];
365 Объявляет — TArray<FName>& Sorted = NodeData.ImportingPackagesSorted;
366 Объявляет — int32 InsertionIndex = Algo::LowerBound(Sorted, ImportingPackageName, FNameFastLess());
367 Если (InsertionIndex == Sorted.Num() || Sorted[InsertionIndex] != ImportingPackageName)
369   Вызывает Sorted.Insert(ImportingPackageName, InsertionIndex)
```

<a id="sym-1119988"></a>

## FEDLCookChecker::AddImportExportNodeList

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 374 · function

```
void FEDLCookChecker::AddImportExportNodeList(TConstArrayView<UE::Cook::FImportExportNode> NodeList,AddNodeType && AddNode)
```

AST · строки 374–413

```
378 Объявляет — TArray<int32, TInlineAllocator<10>> Stack;
379 Объявляет — TArray<FEDLNodeID> NodeIDForExternalIndex;
380 Вызывает NodeIDForExternalIndex.SetNumUninitialized(NodeList.Num())
381 Перебор — for (FEDLNodeID& NodeID : NodeIDForExternalIndex)
383   Записывает в NodeID значение NodeIDInvalid
385 Цикл — for (int32 ExternalIndex = 0; ExternalIndex < NodeList.Num(); ++ExternalIndex)
387   Вызывает check(Stack.IsEmpty())
388   Объявляет — FEDLNodeID ParentNodeID = NodeIDInvalid;
389   Объявляет — int32 CurrentExternalIndex = ExternalIndex;
390   Цикл с условием — while (CurrentExternalIndex != -1)
392     Объявляет — FEDLNodeID& CurrentNodeID = NodeIDForExternalIndex[CurrentExternalIndex];
393     Если (CurrentNodeID == NodeIDInvalid)
395       Объявляет — const UE::Cook::FImportExportNode& Node = NodeList[CurrentExternalIndex];
396       Если (Node.ParentId != -1 && ParentNodeID == NodeIDInvalid)
398         Вызывает Stack.Push(CurrentExternalIndex)
399         Записывает в CurrentExternalIndex значение Node.ParentId
400         Переходит к следующей итерации — continue;
403       Записывает в CurrentNodeID значение FindOrAddNode(FEDLNodeHash(&Nodes, ParentNodeID, Node.ObjectName, EObjectEvent::Serialize))
405       Вызывает AddNode(Node, CurrentNodeID, ParentNodeID)
408     Вызывает check(CurrentNodeID != NodeIDInvalid)
409     Записывает в ParentNodeID значение CurrentNodeID
410     Записывает в CurrentExternalIndex значение !Stack.IsEmpty() ? Stack.Pop(EAllowShrinking::No) : -1
```

<a id="sym-1119989"></a>

## FEDLCookChecker::AddImports

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 415 · function

```
void FEDLCookChecker::AddImports(TConstArrayView<UE::Cook::FImportExportNode> Imports,FName ImportingPackageName)
```

AST · строки 415–429

```
417 Если (!bIsActive)
419   Завершает вызов без значения
421 Вызывает LLM_SCOPE_BYTAG(EDLCookChecker)
423 Вызывает AddImportExportNodeList(Imports, [ImportingPackageName, this] (const UE::Cook::FImportExportNode& ImportNode, FEDLNodeID NodeID, FEDLNodeID ParentNodeID) { RecordImportFromPackage(NodeID, ImportingPackageName); })
```

<a id="sym-1119990"></a>

## FEDLCookChecker::AddImports::__anon4ba8d2160202

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 426 · function

```
FEDLCookChecker::AddImports::__anon4ba8d2160202(const UE::Cook::FImportExportNode& ImportNode, FEDLNodeID NodeID, FEDLNodeID ParentNodeID)
```

Лямбда AST · строки 426–428

```
424 Захват лямбды — [ImportingPackageName, this]
427 Вызывает RecordImportFromPackage(NodeID, ImportingPackageName)
```

<a id="sym-1119991"></a>

## FEDLCookChecker::AddExport

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 431 · function

```
void FEDLCookChecker::AddExport(UObject * Export)
```

AST · строки 431–445

```
433 Если (bIsActive)
435   Вызывает LLM_SCOPE_BYTAG(EDLCookChecker)
436   Объявляет — FEDLNodeID SerializeID = FindOrAddNode(FEDLNodeHash(Export, EObjectEvent::Serialize));
437   Записывает в Nodes[SerializeID].bIsExport значение true
438   Объявляет — FEDLNodeID CreateID = FindOrAddNode(FEDLNodeHash(Export, EObjectEvent::Create));
439   Записывает в Nodes[CreateID].bIsExport значение true
443   Вызывает AddDependency(SerializeID, CreateID)
```

<a id="sym-1119992"></a>

## FEDLCookChecker::AddExports

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 447 · function

```
void FEDLCookChecker::AddExports(TConstArrayView<UE::Cook::FImportExportNode> Exports)
```

AST · строки 447–469

```
449 Если (!bIsActive)
451   Завершает вызов без значения
453 Вызывает LLM_SCOPE_BYTAG(EDLCookChecker)
455 Вызывает AddImportExportNodeList(Exports, [this](const UE::Cook::FImportExportNode& ExportNode, FEDLNodeID SerializeID, FEDLNodeID ParentNodeID) { // AddImportExportNodeList added the Serialize node for us, we also need to add the Create node FEDLNodeID CreateID = FindOrAddNode(FEDLNodeHash(&Nodes, ParentNodeID, ExportNode.ObjectName, EObjectEvent::Create)); Nodes[SerializeID].bIsExport = true; Nodes[CreateID].bIsExport = true; // every export must be created before it can be serialized... // these arcs are implicit and not listed in any table. AddDependency(SerializeID, CreateID); })
```

<a id="sym-1119993"></a>

## FEDLCookChecker::AddExports::__anon4ba8d2160302

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 457 · function

```
FEDLCookChecker::AddExports::__anon4ba8d2160302(const UE::Cook::FImportExportNode& ExportNode, FEDLNodeID SerializeID, FEDLNodeID ParentNodeID)
```

Лямбда AST · строки 457–468

```
456 Захват лямбды — [this]
459 Объявляет — FEDLNodeID CreateID = FindOrAddNode(FEDLNodeHash(&Nodes, ParentNodeID, ExportNode.ObjectName, EObjectEvent::Create));
462 Записывает в Nodes[SerializeID].bIsExport значение true
463 Записывает в Nodes[CreateID].bIsExport значение true
467 Вызывает AddDependency(SerializeID, CreateID)
```

<a id="sym-1119994"></a>

## FEDLCookChecker::Add

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 471 · function

```
void FEDLCookChecker::Add(UE::Cook::FImportsCheckerData & ImportsCheckerData,FName PackageName)
```

AST · строки 471–475

```
473 Вызывает AddImports(ImportsCheckerData.Imports, PackageName)
474 Вызывает AddExports(ImportsCheckerData.Exports)
```

<a id="sym-1119995"></a>

## FEDLCookChecker::AddArc

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 477 · function

```
void FEDLCookChecker::AddArc(UObject * DepObject,bool bDepIsSerialize,UObject * Export,bool bExportIsSerialize)
```

AST · строки 477–486

```
479 Если (bIsActive)
481   Вызывает LLM_SCOPE_BYTAG(EDLCookChecker)
482   Объявляет — FEDLNodeID ExportID = FindOrAddNode(FEDLNodeHash(Export, bExportIsSerialize ? EObjectEvent::Serialize : EObjectEvent::Create));
483   Объявляет — FEDLNodeID DepID = FindOrAddNode(FEDLNodeHash(DepObject, bDepIsSerialize ? EObjectEvent::Serialize : EObjectEvent::Create));
484   Вызывает AddDependency(ExportID, DepID)
```

<a id="sym-1119996"></a>

## FEDLCookChecker::AddPackageWithUnknownExports

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 488 · function

```
void FEDLCookChecker::AddPackageWithUnknownExports(FName LongPackageName)
```

AST · строки 488–496

```
490 Вызывает LLM_SCOPE_BYTAG(EDLCookChecker)
491 Если (bIsActive)
493   Вызывает LLM_SCOPE_BYTAG(EDLCookChecker)
494   Вызывает PackagesWithUnknownExports.Add(LongPackageName)
```

<a id="sym-1119997"></a>

## FEDLCookChecker::AddDependency

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 499 · function

```
void FEDLCookChecker::AddDependency(FEDLNodeID SourceID,FEDLNodeID TargetID)
```

AST · строки 499–504

```
503 Вызывает NodePrereqs.FindOrAdd(SourceID).Add(TargetID)
```

<a id="sym-1119998"></a>

## FEDLCookChecker::StartSavingEDLCookInfoForVerification

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 506 · function

```
void FEDLCookChecker::StartSavingEDLCookInfoForVerification()
```

AST · строки 506–515

```
508 Вызывает LLM_SCOPE_BYTAG(EDLCookChecker)
509 Объявляет — FScopeLock CookCheckerInstanceLock(&CookCheckerInstanceCritical);
510 Перебор — for (FEDLCookChecker* Checker : CookCheckerInstances)
512   Вызывает Checker->Reset()
513   Вызывает Checker->SetActiveIfNeeded()
```

<a id="sym-1119999"></a>

## FEDLCookChecker::UniquifyNodePrereqsEdgeList

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 517 · function

```
void FEDLCookChecker::UniquifyNodePrereqsEdgeList(TArray<FEDLNodeID> & EdgeList)
```

AST · строки 517–537

```
519 Объявляет — bool bNeedsShrink = false;
523 Объявляет — int32 NumToCompare = EdgeList.Num() - 1;
524 Цикл — for (int32 Index = 0; Index < NumToCompare; ++Index)
526   Если (EdgeList[Index + 1] <= EdgeList[Index])
528     Записывает в bNeedsShrink значение true
529     Выходит из ближайшего цикла или switch — break;
532 Если (bNeedsShrink)
534   Вызывает Algo::Sort(EdgeList)
535   Вызывает EdgeList.SetNum(Algo::Unique(EdgeList))
```

<a id="sym-1120000"></a>

## FEDLCookChecker::CheckForCyclesInner

Source/Editor/UnrealEd/Private/Cooker/CookImportsChecker.cpp, строка 539 · function

```
bool FEDLCookChecker::CheckForCyclesInner(TSet<FEDLNodeID> & Visited,TSet<FEDLNodeID> & Stack,const FEDLNodeID & Visit,FEDLNodeID & FailNode)
```

AST · строки 539–567

```
541 Объявляет — bool bResult = false;
542 Если (Stack.Contains(Visit))
544   Записывает в FailNode значение Visit
545   Записывает в bResult значение true
547 Иначе
549   Объявляет — bool bWasAlreadyTested = false;
550   Вызывает Visited.Add(Visit, &bWasAlreadyTested)
551   Если (!bWasAlreadyTested)
553     Вызывает Stack.Add(Visit)
554     Объявляет — TArray<FEDLNodeID>* EdgeList = NodePrereqs.Find(Visit);
555     Если (EdgeList)
557       Цикл — for (int32 EdgeListIndex = 0; !bResult && EdgeListIndex < EdgeList->Num(); ++EdgeListIndex)
559         Записывает в bResult значение CheckForCyclesInner(Visited, Stack, (*EdgeList)[EdgeListIndex], FailNode)
562     Вызывает Stack.Remove(Visit)
565 Вызывает UE_CLOGF(bResult && Stack.Contains(FailNode), LogSavePackage, Error, "Cycle Node %ls", *Nodes[Visit].ToString(*this))
566 Возвращает bResult
```


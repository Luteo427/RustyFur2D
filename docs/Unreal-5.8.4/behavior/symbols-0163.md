# Записи 162001–163000

[По модулям](README.md) · [Предыдущий том](symbols-0162.md) · [Следующий том](symbols-0164.md)

<a id="sym-162001"></a>

## FAssetManagerEditorModule::GetAvailableRegistrySources

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2043 · function

```
void FAssetManagerEditorModule::GetAvailableRegistrySources(TArray<const FAssetManagerEditorRegistrySource * > & AvailableSources)
```

AST · строки 2043–2051

```
2045 Вызывает InitializeRegistrySources(false)
2047 Перебор — for (const TPair<FString, FAssetManagerEditorRegistrySource>& Pair : RegistrySourceMap)
2049   Вызывает AvailableSources.Add(&Pair.Value)
```

<a id="sym-162002"></a>

## FAssetManagerEditorModule::GetCurrentRegistrySource

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2053 · function

```
const FAssetManagerEditorRegistrySource * FAssetManagerEditorModule::GetCurrentRegistrySource(bool bNeedManagementData)
```

AST · строки 2053–2058

```
2055 Вызывает InitializeRegistrySources(bNeedManagementData)
2057 Возвращает CurrentRegistrySource
```

<a id="sym-162003"></a>

## FAssetManagerEditorRegistrySource::LoadRegistryTimestamp

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2060 · function

```
void FAssetManagerEditorRegistrySource::LoadRegistryTimestamp()
```

AST · строки 2060–2084

```
2062 Объявляет — FFileStatData TimeData = IFileManager::Get().GetStatData(*SourceFilename);
2063 Объявляет — FDateTime UseTime = FDateTime::MinValue();
2064 Если (TimeData.bIsValid)
2066   Если (TimeData.ModificationTime != FDateTime::MinValue())
2068     Записывает в UseTime значение TimeData.ModificationTime
2070   Иначе
2072     Записывает в UseTime значение TimeData.CreationTime
2076 Если (UseTime != FDateTime::MinValue())
2079   Объявляет — FTimespan UTCOffset = FDateTime::Now() - FDateTime::UtcNow();
2080   Обновляет UseTime операцией += с UTCOffset
2082   Записывает в SourceTimestamp значение UseTime.ToString(TEXT("%Y.%m.%d %h:%M %A"))
```

<a id="sym-162004"></a>

## FAssetManagerEditorModule::PopulateRegistrySource

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2086 · function

```
bool FAssetManagerEditorModule::PopulateRegistrySource(FAssetManagerEditorRegistrySource * InOutRegistrySource,const FString * OptInFilePath)
```

AST · строки 2086–2231

```
2088 Если (InOutRegistrySource->SourceName == FAssetManagerEditorRegistrySource::CustomSourceName)
2090   Объявляет — TArray<FString> OutFilenames;
2091   Если (OptInFilePath != nullptr && IFileManager::Get().FileExists(**OptInFilePath))
2093     Вызывает OutFilenames.Add(*OptInFilePath)
2095   Иначе
2097     Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
2098     Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
2099     Объявляет — const TCHAR* DevelopmentAssetRegistryFilename = GetDevelopmentAssetRegistryFilename();
2100     Объявляет — const FText Title = LOCTEXT("LoadAssetRegistry", "Load DevelopmentAssetRegistry");
2101     Объявляет — const FString FileTypes = FString::Printf(TEXT("%s|*.bin"), DevelopmentAssetRegistryFilename);
2103     Вызывает DesktopPlatform->OpenFileDialog( ParentWindowWindowHandle, Title.ToString(), TEXT(""), DevelopmentAssetRegistryFilename, FileTypes, EFileDialogFlags::None, OutFilenames )
2114   Если (OutFilenames.Num() == 1)
2116     Записывает в InOutRegistrySource->SourceTimestamp значение FString()
2118     Если (InOutRegistrySource->HasRegistry())
2120       Вызывает InOutRegistrySource->ClearRegistry()
2121       Вызывает InOutRegistrySource->ChunkAssignments.Reset()
2122       Записывает в InOutRegistrySource->bManagementDataInitialized значение false
2125     Записывает в InOutRegistrySource->SourceFilename значение OutFilenames[0]
2127   Иначе
2129     Возвращает false
2133 Если (!InOutRegistrySource->HasRegistry() && !InOutRegistrySource->SourceFilename.IsEmpty() && !InOutRegistrySource->bIsEditor)
2135   Записывает в InOutRegistrySource->SourceTimestamp значение FString()
2137   Объявляет — bool bLoaded = false;
2138   Объявляет — FArrayReader SerializedAssetData;
2139   Если (FFileHelper::LoadFileToArray(SerializedAssetData, *InOutRegistrySource->SourceFilename))
2141     Вызывает InOutRegistrySource->LoadRegistryTimestamp()
2143     Объявляет — FAssetRegistryState* NewState = new FAssetRegistryState();
2144     Объявляет — FAssetRegistrySerializationOptions Options(UE::AssetRegistry::ESerializationTarget::ForDevelopment);
2146     Вызывает NewState->Serialize(SerializedAssetData, Options)
2148     Если (NewState->GetNumAssets() > 0)
2150       Записывает в bLoaded значение true
2151       Вызывает InOutRegistrySource->SetRegistryState(NewState)
2154   Если (!bLoaded)
2156     Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("LoadRegistryFailed_FailedToLoad", "Failed to load asset registry from {0}!"), FText::FromString(InOutRegistrySource->SourceFilename)));
2157     Записывает в Info.ExpireDuration значение 10.0f
2158     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
2159     Возвращает false
2163 Если (!InOutRegistrySource->bManagementDataInitialized && InOutRegistrySource->HasRegistry())
2165   Вызывает InOutRegistrySource->ChunkAssignments.Reset()
2166   Если (InOutRegistrySource->bIsEditor)
2169     Записывает в InOutRegistrySource->ChunkAssignments значение UAssetManager::Get().GetChunkManagementMap()
2171   Иначе
2174     Объявляет — const FAssetRegistryState* RegistryState = InOutRegistrySource->GetOwnedRegistryState();
2175     Вызывает checkf(RegistryState, TEXT("Should be non-null because HasRegistry() && !bIsEditor"))
2177     Вызывает RegistryState->EnumerateAllAssets([&RegistryState, &InOutRegistrySource, this](const FAssetData& AssetData) { const FAssetData::FChunkArrayView ChunkIDs = AssetData.GetChunkIDs(); if (!ChunkIDs.IsEmpty()) { TArray<FAssetIdentifier> ManagerAssets; RegistryState->GetReferencers(AssetData.PackageName, ManagerAssets, UE::AssetRegistry::EDependencyCategory::Manage); for (int32 ChunkId : ChunkIDs) { FPrimaryAssetId ChunkAssetId = UAssetManager::CreatePrimaryAssetIdFromChunkId(ChunkId); FAssetManagerChunkInfo* ChunkAssignmentSet = InOutRegistrySource->ChunkAssignments.Find(ChunkId); if (!ChunkAssignmentSet) { // First time found, read the graph ChunkAssignmentSet = &InOutRegistrySource->ChunkAssignments.Add(ChunkId); TArray<FAssetIdentifier> ManagedAssets; RegistryState->GetDependencies(ChunkAssetId, ManagedAssets, UE::AssetRegistry::EDependencyCategory::Manage); for (const FAssetIdentifier& ManagedAsset : ManagedAssets) { ChunkAssignmentSet->ExplicitAssets.Add(ManagedAsset); } } ChunkAssignmentSet->AllAssets.Add(AssetData.PackageName); // Check to see if this was added by a management reference, if not register as an explicit reference bool bAddedFromManager = false; for (const FAssetIdentifier& Manager : ManagerAssets) { if (ChunkAssignmentSet->ExplicitAssets.Find(Manager)) { bAddedFromManager = true; } } if (!bAddedFromManager) { ChunkAssignmentSet->ExplicitAssets.Add(AssetData.PackageName); } } } })
2227   Записывает в InOutRegistrySource->bManagementDataInitialized значение true
2230 Возвращает true
```

<a id="sym-162005"></a>

## FAssetManagerEditorModule::PopulateRegistrySource::__anon96142c911802

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2178 · function

```
FAssetManagerEditorModule::PopulateRegistrySource::__anon96142c911802(const FAssetData& AssetData)
```

Лямбда AST · строки 2178–2224

```
2177 Захват лямбды — [&RegistryState, &InOutRegistrySource, this]
2179 Объявляет — const FAssetData::FChunkArrayView ChunkIDs = AssetData.GetChunkIDs();
2180 Если (!ChunkIDs.IsEmpty())
2182   Объявляет — TArray<FAssetIdentifier> ManagerAssets;
2183   Вызывает RegistryState->GetReferencers(AssetData.PackageName, ManagerAssets, UE::AssetRegistry::EDependencyCategory::Manage)
2185   Перебор — for (int32 ChunkId : ChunkIDs)
2187     Объявляет — FPrimaryAssetId ChunkAssetId = UAssetManager::CreatePrimaryAssetIdFromChunkId(ChunkId);
2189     Объявляет — FAssetManagerChunkInfo* ChunkAssignmentSet = InOutRegistrySource->ChunkAssignments.Find(ChunkId);
2191     Если (!ChunkAssignmentSet)
2194       Записывает в ChunkAssignmentSet значение &InOutRegistrySource->ChunkAssignments.Add(ChunkId)
2196       Объявляет — TArray<FAssetIdentifier> ManagedAssets;
2198       Вызывает RegistryState->GetDependencies(ChunkAssetId, ManagedAssets, UE::AssetRegistry::EDependencyCategory::Manage)
2200       Перебор — for (const FAssetIdentifier& ManagedAsset : ManagedAssets)
2202         Вызывает ChunkAssignmentSet->ExplicitAssets.Add(ManagedAsset)
2206     Вызывает ChunkAssignmentSet->AllAssets.Add(AssetData.PackageName)
2209     Объявляет — bool bAddedFromManager = false;
2210     Перебор — for (const FAssetIdentifier& Manager : ManagerAssets)
2212       Если (ChunkAssignmentSet->ExplicitAssets.Find(Manager))
2214         Записывает в bAddedFromManager значение true
2218     Если (!bAddedFromManager)
2220       Вызывает ChunkAssignmentSet->ExplicitAssets.Add(AssetData.PackageName)
```

<a id="sym-162006"></a>

## FAssetManagerEditorModule::SetCurrentRegistrySource

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2233 · function

```
void FAssetManagerEditorModule::SetCurrentRegistrySource(const FString & SourceName)
```

AST · строки 2233–2271

```
2235 Вызывает InitializeRegistrySources(false)
2237 Объявляет — FAssetManagerEditorRegistrySource* NewSource = RegistrySourceMap.Find(SourceName);
2239 Если (NewSource)
2241   Если (!PopulateRegistrySource(NewSource))
2243     Объявляет — bool Success = PopulateRegistrySource(RegistrySourceMap.Find(FAssetManagerEditorRegistrySource::EditorSourceName));
2244     Вызывает ensure(Success)
2246   Записывает в CurrentRegistrySource значение NewSource
2248 Иначе
2250   Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("LoadRegistryFailed_MissingFile", "Can't find registry source {0}! Reverting to Editor."), FText::FromString(SourceName)));
2251   Записывает в Info.ExpireDuration значение 10.0f
2252   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
2253   Записывает в CurrentRegistrySource значение RegistrySourceMap.Find(FAssetManagerEditorRegistrySource::EditorSourceName)
2256 Вызывает check(CurrentRegistrySource)
2259 Если (AssetAuditUI.IsValid())
2261   Вызывает AssetAuditUI.Pin()->SetCurrentRegistrySource(CurrentRegistrySource)
2263 Если (SizeMapUI.IsValid())
2265   Вызывает SizeMapUI.Pin()->SetCurrentRegistrySource(CurrentRegistrySource)
2267 Если (ReferenceViewerUI.IsValid())
2269   Вызывает ReferenceViewerUI.Pin()->SetCurrentRegistrySource(CurrentRegistrySource)
```

<a id="sym-162007"></a>

## FAssetManagerEditorModule::RefreshRegistryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2273 · function

```
void FAssetManagerEditorModule::RefreshRegistryData()
```

AST · строки 2273–2287

```
2275 Вызывает UAssetManager::Get().UpdateManagementDatabase(EUpdateManagementDatabaseFlags::BuildChunkMap | EUpdateManagementDatabaseFlags::ForceRefresh)
2278 Объявляет — const FString OldSourceName = CurrentRegistrySource ? CurrentRegistrySource->SourceName : FString();
2280 Записывает в CurrentRegistrySource значение nullptr
2281 Вызывает InitializeRegistrySources(false)
2283 Если (!OldSourceName.IsEmpty())
2285   Вызывает SetCurrentRegistrySource(OldSourceName)
```

<a id="sym-162008"></a>

## FAssetManagerEditorModule::IsPackageInCurrentRegistrySource

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2289 · function

```
bool FAssetManagerEditorModule::IsPackageInCurrentRegistrySource(FName PackageName)
```

AST · строки 2289–2305

```
2291 Если (CurrentRegistrySource && CurrentRegistrySource->HasRegistry() && !CurrentRegistrySource->bIsEditor)
2293   Объявляет — const FAssetRegistryState* RegistryState = CurrentRegistrySource->GetOwnedRegistryState();
2294   Вызывает checkf(RegistryState, TEXT("Should be non-null because HasRegistry() && !bIsEditor"))
2295   Объявляет — const FAssetPackageData* FoundData = RegistryState->GetAssetPackageData(PackageName);
2297   Если (!FoundData || FoundData->DiskSize < 0)
2299     Возвращает false
2304 Возвращает true
```

<a id="sym-162009"></a>

## FAssetManagerEditorModule::FilterAssetIdentifiersForCurrentRegistrySource

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2307 · function

```
bool FAssetManagerEditorModule::FilterAssetIdentifiersForCurrentRegistrySource(TArray<FAssetIdentifier> & AssetIdentifiers,const FAssetManagerDependencyQuery & DependencyQuery,bool bForwardDependency)
```

AST · строки 2307–2361

```
2309 Объявляет — bool bMadeChange = false;
2310 Если (!CurrentRegistrySource || !CurrentRegistrySource->HasRegistry() || CurrentRegistrySource->bIsEditor)
2312   Возвращает bMadeChange
2314 Объявляет — const FAssetRegistryState* RegistryState = CurrentRegistrySource->GetOwnedRegistryState();
2315 Вызывает checkf(RegistryState, TEXT("Should be non-null because HasRegistry() && !bIsEditor"))
2317 Цикл — for (int32 Index = 0; Index < AssetIdentifiers.Num(); Index++)
2319   Объявляет — FName PackageName = AssetIdentifiers[Index].PackageName;
2321   Если (PackageName != NAME_None)
2323     Если (!IsPackageInCurrentRegistrySource(PackageName))
2326       Вызывает AssetIdentifiers.RemoveAt(Index)
2328       Если (!DependencyQuery.IsNone())
2331         Объявляет — TArray<FAssetData> Assets;
2332         Вызывает AssetRegistry->GetAssetsByPackageName(PackageName, Assets, true)
2334         Перебор — for (const FAssetData& Asset : Assets)
2336           Если (Asset.IsRedirector())
2338             Объявляет — TArray<FAssetIdentifier> FoundReferences;
2340             Если (bForwardDependency)
2342               Вызывает RegistryState->GetDependencies(PackageName, FoundReferences, DependencyQuery.Categories, DependencyQuery.Flags)
2344             Иначе
2346               Вызывает RegistryState->GetReferencers(PackageName, FoundReferences, DependencyQuery.Categories, DependencyQuery.Flags)
2349             Вызывает AssetIdentifiers.Insert(FoundReferences, Index)
2350             Выходит из ближайшего цикла или switch — break;
2356       Операция — Index--
2360 Возвращает bMadeChange
```

<a id="sym-162010"></a>

## FAssetManagerEditorModule::InitializeRegistrySources

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2363 · function

```
void FAssetManagerEditorModule::InitializeRegistrySources(bool bNeedManagementData)
```

AST · строки 2363–2413

```
2365 Если (CurrentRegistrySource == nullptr)
2368   Вызывает RegistrySourceMap.Reset()
2372   Объявляет — FAssetManagerEditorRegistrySource EditorSource;
2373   Записывает в EditorSource.SourceName значение FAssetManagerEditorRegistrySource::EditorSourceName
2374   Вызывает EditorSource.SetUseEditorAssetRegistry(AssetRegistry)
2376   Вызывает RegistrySourceMap.Add(FAssetManagerEditorRegistrySource::EditorSourceName, MoveTemp(EditorSource))
2379   Объявляет — TArray<ITargetPlatform*> Platforms = GetTargetPlatformManager()->GetTargetPlatforms();
2381   Перебор — for (ITargetPlatform* CheckPlatform : Platforms)
2383     Объявляет — FString RegistryPath = GetSavedAssetRegistryPath(CheckPlatform);
2385     Если (!RegistryPath.IsEmpty())
2387       Объявляет — FAssetManagerEditorRegistrySource PlatformSource;
2388       Записывает в PlatformSource.SourceName значение CheckPlatform->PlatformName()
2389       Записывает в PlatformSource.SourceFilename значение RegistryPath
2390       Записывает в PlatformSource.TargetPlatform значение CheckPlatform
2392       Вызывает RegistrySourceMap.Add(PlatformSource.SourceName, MoveTemp(PlatformSource))
2398   Объявляет — FAssetManagerEditorRegistrySource CustomSource;
2399   Записывает в CustomSource.SourceName значение FAssetManagerEditorRegistrySource::CustomSourceName
2401   Вызывает RegistrySourceMap.Add(CustomSource.SourceName, MoveTemp(CustomSource))
2405   Записывает в CurrentRegistrySource значение RegistrySourceMap.Find(FAssetManagerEditorRegistrySource::EditorSourceName)
2407 Вызывает check(CurrentRegistrySource)
2409 Если (bNeedManagementData && !CurrentRegistrySource->bManagementDataInitialized)
2411   Вызывает SetCurrentRegistrySource(CurrentRegistrySource->SourceName)
```

<a id="sym-162011"></a>

## FAssetManagerEditorModule::PerformAuditConsoleCommand

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2415 · function

```
void FAssetManagerEditorModule::PerformAuditConsoleCommand(const TArray<FString> & Args)
```

AST · строки 2415–2424

```
2418 Объявляет — TGuardValue DisableLogTimes(GPrintLogTimes, ELogTimes::None);
2420 Вызывает UAssetManager::Get().UpdateManagementDatabase()
2423 Вызывает LogAssetsWithMultipleLabels()
```

<a id="sym-162012"></a>

## FAssetManagerEditorModule::GetDependencyTypeArg

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2426 · function

```
bool FAssetManagerEditorModule::GetDependencyTypeArg(const FString & Arg,UE::AssetRegistry::EDependencyQuery & OutRequiredFlags)
```

AST · строки 2426–2439

```
2428 Если (Arg.Compare(TEXT("-hardonly"), ESearchCase::IgnoreCase) == 0)
2430   Записывает в OutRequiredFlags значение UE::AssetRegistry::EDependencyQuery::Hard
2431   Возвращает true
2433 Иначе
2433   Если (Arg.Compare(TEXT("-softonly"), ESearchCase::IgnoreCase) == 0)
2435     Записывает в OutRequiredFlags значение UE::AssetRegistry::EDependencyQuery::Soft
2436     Возвращает true
2438 Возвращает false
```

<a id="sym-162013"></a>

## FAssetManagerEditorModule::PerformDependencyChainConsoleCommand

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2441 · function

```
void FAssetManagerEditorModule::PerformDependencyChainConsoleCommand(const TArray<FString> & Args)
```

AST · строки 2441–2459

```
2443 Если (Args.Num() < 2)
2445   Вызывает UE_LOGF(LogAssetManagerEditor, Display, "FindDepChain given incorrect number of arguments.  Usage: %ls", FindDepChainHelpText)
2446   Завершает вызов без значения
2449 Объявляет — FName TargetPath = FName(*Args[0].ToLower());
2450 Объявляет — FName SearchRoot = FName(*Args[1].ToLower());
2452 Объявляет — UE::AssetRegistry::EDependencyQuery RequiredDependencyFlags = UE::AssetRegistry::EDependencyQuery::NoRequirements;
2453 Если (Args.Num() > 2)
2455   Вызывает GetDependencyTypeArg(Args[2], RequiredDependencyFlags)
2458 Вызывает FindReferenceChains(TargetPath, SearchRoot, RequiredDependencyFlags)
```

<a id="sym-162014"></a>

## FAssetManagerEditorModule::PerformDependencyClassConsoleCommand

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2461 · function

```
void FAssetManagerEditorModule::PerformDependencyClassConsoleCommand(const TArray<FString> & Args)
```

AST · строки 2461–2514

```
2463 Если (Args.Num() < 2)
2465   Вызывает UE_LOGF(LogAssetManagerEditor, Display, "FindDepClasses given incorrect number of arguments.  Usage: %ls", FindClassDepHelpText)
2466   Завершает вызов без значения
2469 Объявляет — UE::AssetRegistry::EDependencyQuery RequiredDependencyFlags = UE::AssetRegistry::EDependencyQuery::NoRequirements;
2471 Объявляет — FName SourcePackagePath = FName(*Args[0].ToLower());
2472 Объявляет — TArray<FTopLevelAssetPath> TargetClasses;
2473 Цикл — for (int32 i = 1; i < Args.Num(); ++i)
2475   Если (!GetDependencyTypeArg(Args[i], RequiredDependencyFlags))
2477     Если (!FPackageName::IsShortPackageName(Args[i]))
2479       Вызывает TargetClasses.AddUnique(FTopLevelAssetPath(Args[i]))
2481     Иначе
2483       Вызывает UE_LOGF(LogClass, Warning, "Short class names are not supported: %ls", *Args[i])
2488 Объявляет — TArray<FName> PackagesToSearch;
2491 Объявляет — TArray<FAssetData> PackageAssets;
2492 Вызывает AssetRegistry->GetAssetsByPackageName(SourcePackagePath, PackageAssets)
2493 Если (PackageAssets.Num() > 0)
2495   Вызывает PackagesToSearch.Add(SourcePackagePath)
2497 Иначе
2499   Объявляет — TArray<FAssetData> AssetsInSearchPath;
2500   Если (AssetRegistry->GetAssetsByPath(SourcePackagePath, /*inout*/ AssetsInSearchPath, /*bRecursive=*/ true))
2502     Перебор — for (const FAssetData& AssetData : AssetsInSearchPath)
2504       Вызывает PackagesToSearch.AddUnique(AssetData.PackageName)
2509 Перебор — for (FName SourcePackage : PackagesToSearch)
2511   Вызывает UE_LOGF(LogAssetManagerEditor, Verbose, "FindDepClasses for: %ls", *SourcePackage.ToString())
2512   Вызывает FindClassDependencies(SourcePackage, TargetClasses, RequiredDependencyFlags)
```

<a id="sym-162015"></a>

## FAssetManagerEditorModule::GetPackageDependencyChain

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2516 · function

```
bool FAssetManagerEditorModule::GetPackageDependencyChain(FName SourcePackage,FName TargetPackage,TArray<FName> & VisitedPackages,TArray<FName> & OutDependencyChain,UE::AssetRegistry::EDependencyQuery RequiredFlags)
```

AST · строки 2516–2550

```
2519 Если (VisitedPackages.Contains(SourcePackage))
2521   Возвращает false
2523 Вызывает VisitedPackages.AddUnique(SourcePackage)
2525 Если (SourcePackage == TargetPackage)
2527   Вызывает OutDependencyChain.Add(SourcePackage)
2528   Возвращает true
2531 Объявляет — TArray<FName> SourceDependencies;
2532 Если (AssetRegistry->GetDependencies(SourcePackage, SourceDependencies, UE::AssetRegistry::EDependencyCategory::Package, RequiredFlags) == false)
2534   Возвращает false
2537 Объявляет — int32 DependencyCounter = 0;
2538 Цикл с условием — while (DependencyCounter < SourceDependencies.Num())
2540   Объявляет — const FName& ChildPackageName = SourceDependencies[DependencyCounter];
2541   Если (GetPackageDependencyChain(ChildPackageName, TargetPackage, VisitedPackages, OutDependencyChain, RequiredFlags))
2543     Вызывает OutDependencyChain.Add(SourcePackage)
2544     Возвращает true
2546   Операция — ++DependencyCounter
2549 Возвращает false
```

<a id="sym-162016"></a>

## FAssetManagerEditorModule::GetPackageDependenciesPerClass

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2552 · function

```
void FAssetManagerEditorModule::GetPackageDependenciesPerClass(FName SourcePackage,const TArray<FTopLevelAssetPath> & TargetClasses,TArray<FName> & VisitedPackages,TArray<FName> & OutDependentPackages,UE::AssetRegistry::EDependencyQuery RequiredDependencyFlags)
```

AST · строки 2552–2588

```
2555 Если (VisitedPackages.Contains(SourcePackage))
2557   Завершает вызов без значения
2559 Вызывает VisitedPackages.AddUnique(SourcePackage)
2561 Объявляет — TArray<FName> SourceDependencies;
2562 Если (AssetRegistry->GetDependencies(SourcePackage, SourceDependencies, UE::AssetRegistry::EDependencyCategory::Package, RequiredDependencyFlags) == false)
2564   Завершает вызов без значения
2567 Объявляет — int32 DependencyCounter = 0;
2568 Цикл с условием — while (DependencyCounter < SourceDependencies.Num())
2570   Объявляет — const FName& ChildPackageName = SourceDependencies[DependencyCounter];
2571   Вызывает GetPackageDependenciesPerClass(ChildPackageName, TargetClasses, VisitedPackages, OutDependentPackages, RequiredDependencyFlags)
2572   Операция — ++DependencyCounter
2575 Объявляет — FARFilter Filter;
2576 Вызывает Filter.PackageNames.Add(SourcePackage)
2577 Записывает в Filter.ClassPaths значение TargetClasses
2578 Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
2580 Объявляет — TArray<FAssetData> PackageAssets;
2581 Если (AssetRegistry->GetAssets(Filter, PackageAssets))
2583   Если (PackageAssets.Num() > 0)
2585     Вызывает OutDependentPackages.AddUnique(SourcePackage)
```

<a id="sym-162017"></a>

## FAssetManagerEditorModule::FindReferenceChains

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2590 · function

```
void FAssetManagerEditorModule::FindReferenceChains(FName TargetPackageName,FName RootSearchPath,UE::AssetRegistry::EDependencyQuery RequiredDependencyFlags)
```

AST · строки 2590–2630

```
2593 Объявляет — TArray<FAssetData> AssetsInSearchPath;
2594 Вызывает AssetRegistry->GetAssetsByPath(RootSearchPath, /*inout*/ AssetsInSearchPath, /*bRecursive=*/ true)
2597 Объявляет — TArray<FName> SearchPackages;
2598 Перебор — for (const FAssetData& AD : AssetsInSearchPath)
2600   Вызывает SearchPackages.AddUnique(AD.PackageName)
2603 Объявляет — int32 CurrentFoundChain = 0;
2604 Объявляет — TArray<TArray<FName>> FoundChains;
2605 Вызывает FoundChains.AddDefaulted(1)
2608 Объявляет — TArray<FName> VisitedPackages;
2609 Перебор — for (const FName& SearchPackage : SearchPackages)
2611   Вызывает VisitedPackages.Reset()
2612   Если (GetPackageDependencyChain(SearchPackage, TargetPackageName, VisitedPackages, FoundChains[CurrentFoundChain], RequiredDependencyFlags))
2614     Операция — ++CurrentFoundChain
2615     Вызывает FoundChains.AddDefaulted(1)
2619 Вызывает UE_LOGF(LogAssetManagerEditor, Log, "Found %i, Dependency Chains to %ls from directory %ls", CurrentFoundChain, *TargetPackageName.ToString(), *RootSearchPath.ToString())
2620 Цикл — for (int32 ChainIndex = 0; ChainIndex < CurrentFoundChain; ++ChainIndex)
2622   Объявляет — TArray<FName>& FoundChain = FoundChains[ChainIndex];
2623   Вызывает UE_LOGF(LogAssetManagerEditor, Log, "Chain %i", ChainIndex)
2625   Перебор — for (FName& Name : FoundChain)
2627     Вызывает UE_LOGF(LogAssetManagerEditor, Log, "\t%ls", *Name.ToString())
```

<a id="sym-162018"></a>

## FAssetManagerEditorModule::FindClassDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2632 · function

```
void FAssetManagerEditorModule::FindClassDependencies(FName SourcePackageName,const TArray<FTopLevelAssetPath> & TargetClasses,UE::AssetRegistry::EDependencyQuery RequiredDependencyFlags)
```

AST · строки 2632–2684

```
2634 Объявляет — TArray<FAssetData> PackageAssets;
2635 Если (!AssetRegistry->GetAssetsByPackageName(SourcePackageName, PackageAssets))
2637   Вызывает UE_LOGF(LogAssetManagerEditor, Log, "Couldn't find source package %ls. Abandoning class dep search.  ", *SourcePackageName.ToString())
2638   Завершает вызов без значения
2641 Объявляет — TArray<FName> VisitedPackages;
2642 Объявляет — TArray<FName> DependencyPackages;
2643 Вызывает GetPackageDependenciesPerClass(SourcePackageName, TargetClasses, VisitedPackages, DependencyPackages, RequiredDependencyFlags)
2645 Если (DependencyPackages.Num() > 0)
2647   Вызывает UE_LOGF(LogAssetManagerEditor, Log, "Found %i: dependencies for %ls of the target classes", DependencyPackages.Num(), *SourcePackageName.ToString())
2648   Перебор — for (FName DependencyPackage : DependencyPackages)
2650     Вызывает UE_LOGF(LogAssetManagerEditor, Log, "\t%ls", *DependencyPackage.ToString())
2653   Перебор — for (FName DependencyPackage : DependencyPackages)
2655     Объявляет — TArray<FName> Chain;
2656     Вызывает VisitedPackages.Reset()
2657     Вызывает GetPackageDependencyChain(SourcePackageName, DependencyPackage, VisitedPackages, Chain, RequiredDependencyFlags)
2659     Вызывает UE_LOGF(LogAssetManagerEditor, Log, "Chain to package: %ls", *DependencyPackage.ToString())
2660     Объявляет — TArray<FAssetData> DepAssets;
2662     Объявляет — FARFilter Filter;
2663     Вызывает Filter.PackageNames.Add(DependencyPackage)
2664     Записывает в Filter.ClassPaths значение TargetClasses
2665     Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
2667     Если (AssetRegistry->GetAssets(Filter, DepAssets))
2669       Перебор — for (const FAssetData& DepAsset : DepAssets)
2671         Если (TargetClasses.Contains(DepAsset.AssetClassPath))
2673           Вызывает UE_LOGF(LogAssetManagerEditor, Log, "Asset: %ls class: %ls", *DepAsset.AssetName.ToString(), *DepAsset.AssetClassPath.ToString())
2678     Перебор — for (FName DepChainEntry : Chain)
2680       Вызывает UE_LOGF(LogAssetManagerEditor, Log, "\t%ls", *DepChainEntry.ToString())
```

<a id="sym-162019"></a>

## FAssetManagerEditorModule::CopyPackageReferences

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2686 · function

```
void FAssetManagerEditorModule::CopyPackageReferences(const TArray<FAssetData> SelectedPackages)
```

AST · строки 2686–2700

```
2688 Объявляет — TArray<FAssetData> SortedItems = SelectedPackages;
2689 Вызывает SortedItems.Sort([](const FAssetData& One, const FAssetData Two) { return One.PackagePath.Compare(Two.PackagePath) < 0; })
2694 Объявляет — FString ClipboardText = FString::JoinBy(SortedItems, LINE_TERMINATOR, [](const FAssetData& Item) { return Item.GetExportTextName(); });
2699 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardText)
```

<a id="sym-162020"></a>

## FAssetManagerEditorModule::CopyPackageReferences::__anon96142c911902

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2690 · function

```
FAssetManagerEditorModule::CopyPackageReferences::__anon96142c911902(const FAssetData& One, const FAssetData Two)
```

Лямбда AST · строки 2690–2692

```
2689 Захват лямбды — []
2691 Возвращает One.PackagePath.Compare(Two.PackagePath) < 0
```

<a id="sym-162021"></a>

## FAssetManagerEditorModule::CopyPackageReferences::__anon96142c911a02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2695 · function

```
FAssetManagerEditorModule::CopyPackageReferences::__anon96142c911a02(const FAssetData& Item)
```

Лямбда AST · строки 2695–2697

```
2694 Захват лямбды — []
2696 Возвращает Item.GetExportTextName()
```

<a id="sym-162022"></a>

## FAssetManagerEditorModule::CopyPackagePaths

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2702 · function

```
void FAssetManagerEditorModule::CopyPackagePaths(const TArray<FAssetData> SelectedPackages)
```

AST · строки 2702–2729

```
2704 Объявляет — TArray<FAssetData> SortedItems = SelectedPackages;
2705 Вызывает SortedItems.Sort([](const FAssetData& One, const FAssetData Two) { return One.PackagePath.Compare(Two.PackagePath) < 0; })
2710 Объявляет — FString ClipboardText = FString::JoinBy(SortedItems, LINE_TERMINATOR, [](const FAssetData& Item) { FString ItemFilename = FPackageName::LongPackageNameToFilename(Item.PackageName.ToString(), FPackageName::GetAssetPackageExtension()); if (FPaths::FileExists(ItemFilename)) { ItemFilename = FPaths::ConvertRelativePathToFull(ItemFilename); FPaths::MakePlatformFilename(ItemFilename); return ItemFilename; } else { // Add a message for when a user tries to copy the path to a file that doesn't exist on disk of the form // <ItemName>: No file on disk return FString::Printf(TEXT("%s: No file on disk"), *Item.AssetName.ToString()); } });
2728 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardText)
```

<a id="sym-162023"></a>

## FAssetManagerEditorModule::CopyPackagePaths::__anon96142c911b02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2706 · function

```
FAssetManagerEditorModule::CopyPackagePaths::__anon96142c911b02(const FAssetData& One, const FAssetData Two)
```

Лямбда AST · строки 2706–2708

```
2705 Захват лямбды — []
2707 Возвращает One.PackagePath.Compare(Two.PackagePath) < 0
```

<a id="sym-162024"></a>

## FAssetManagerEditorModule::CopyPackagePaths::__anon96142c911c02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2711 · function

```
FAssetManagerEditorModule::CopyPackagePaths::__anon96142c911c02(const FAssetData& Item)
```

Лямбда AST · строки 2711–2726

```
2710 Захват лямбды — []
2712 Объявляет — FString ItemFilename = FPackageName::LongPackageNameToFilename(Item.PackageName.ToString(), FPackageName::GetAssetPackageExtension());
2714 Если (FPaths::FileExists(ItemFilename))
2716   Записывает в ItemFilename значение FPaths::ConvertRelativePathToFull(ItemFilename)
2717   Вызывает FPaths::MakePlatformFilename(ItemFilename)
2718   Возвращает ItemFilename
2720 Иначе
2724   Возвращает FString::Printf(TEXT("%s: No file on disk"), *Item.AssetName.ToString())
```

<a id="sym-162025"></a>

## FAssetManagerEditorModule::WriteProfileFile

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2731 · function

```
void FAssetManagerEditorModule::WriteProfileFile(const FString & Extension,const FString & FileContents)
```

AST · строки 2731–2741

```
2733 Объявляет — const FString PathName = *(FPaths::ProfilingDir() + TEXT("AssetAudit/"));
2734 Вызывает IFileManager::Get().MakeDirectory(*PathName)
2736 Объявляет — const FString Filename = CreateProfileFilename(Extension, true);
2737 Объявляет — const FString FilenameFull = PathName + Filename;
2739 Вызывает UE_LOGF(LogAssetManagerEditor, Log, "Saving %ls", *FPaths::ConvertRelativePathToFull(FilenameFull))
2740 Вызывает FFileHelper::SaveStringToFile(FileContents, *FilenameFull)
```

<a id="sym-162026"></a>

## FAssetManagerEditorModule::LogAssetsWithMultipleLabels

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2744 · function

```
void FAssetManagerEditorModule::LogAssetsWithMultipleLabels()
```

AST · строки 2744–2787

```
2746 Объявляет — UAssetManager& Manager = UAssetManager::Get();
2748 Объявляет — TMap<FName, TArray<FPrimaryAssetId>> PackageToLabelMap;
2749 Объявляет — TArray<FPrimaryAssetId> LabelNames;
2751 Вызывает Manager.GetPrimaryAssetIdList(UAssetManager::PrimaryAssetLabelType, LabelNames)
2753 Перебор — for (const FPrimaryAssetId& Label : LabelNames)
2755   Объявляет — TArray<FName> LabeledPackages;
2757   Вызывает Manager.GetManagedPackageList(Label, LabeledPackages)
2759   Перебор — for (FName Package : LabeledPackages)
2761     Вызывает PackageToLabelMap.FindOrAdd(Package).AddUnique(Label)
2765 Вызывает PackageToLabelMap.KeySort(FNameLexicalLess())
2767 Вызывает UE_LOGF(LogAssetManagerEditor, Log, "\nAssets with multiple labels follow")
2770 Перебор — for (TPair<FName, TArray<FPrimaryAssetId>> Pair : PackageToLabelMap)
2772   Если (Pair.Value.Num() > 1)
2774     Объявляет — FString TagString;
2775     Перебор — for (const FPrimaryAssetId& Label : Pair.Value)
2777       Если (!TagString.IsEmpty())
2779         Обновляет TagString операцией += с TEXT(", ")
2781       Обновляет TagString операцией += с Label.ToString()
2784     Вызывает UE_LOGF(LogAssetManagerEditor, Log, "%ls has %ls", *Pair.Key.ToString(), *TagString)
```

<a id="sym-162027"></a>

## FAssetManagerEditorModule::DumpAssetRegistry

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2790 · function

```
void FAssetManagerEditorModule::DumpAssetRegistry(const TArray<FString> & Args)
```

AST · строки 2790–2801

```
2792 Ветка препроцессора — #if ASSET_REGISTRY_STATE_DUMPING_ENABLED
2793   Объявляет — UAssetManager& Manager = UAssetManager::Get();
2794   Объявляет — TArray<FString> ReportLines;
2796   Объявляет — const IAssetRegistry& LocalAssetRegistry = Manager.GetAssetRegistry();
2797   Вызывает LocalAssetRegistry.DumpState(Args, ReportLines)
2799   Вызывает Manager.WriteCustomReport(FString::Printf(TEXT("AssetRegistryState-%s.txt"), *FDateTime::Now().ToString()), ReportLines)
```

<a id="sym-162028"></a>

## FAssetManagerEditorModule::DumpAssetDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2804 · function

```
void FAssetManagerEditorModule::DumpAssetDependencies(const TArray<FString> & Args)
```

AST · строки 2804–2874

```
2806 Вызывает check(UAssetManager::IsInitialized())
2808 Объявляет — UAssetManager& Manager = UAssetManager::Get();
2809 Объявляет — TArray<FPrimaryAssetTypeInfo> TypeInfos;
2811 Вызывает Manager.UpdateManagementDatabase()
2813 Вызывает Manager.GetPrimaryAssetTypeInfoList(TypeInfos)
2815 Вызывает TypeInfos.Sort([](const FPrimaryAssetTypeInfo& LHS, const FPrimaryAssetTypeInfo& RHS) { return LHS.PrimaryAssetType.LexicalLess(RHS.PrimaryAssetType); })
2817 Вызывает UE_LOGF(LogAssetManagerEditor, Log, "=========== Asset Manager Dependencies ===========")
2819 Объявляет — TArray<FString> ReportLines;
2821 Вызывает ReportLines.Add(TEXT("digraph { "))
2823 Перебор — for (const FPrimaryAssetTypeInfo& TypeInfo : TypeInfos)
2825   Операция — struct FDependencyInfo { FName AssetName; FString AssetListString; FDependencyInfo(FName InAssetName, const FString& InAssetListString) : AssetName(InAssetName), AssetListString(InAssetListString) {} }
2833   Объявляет — TArray<FDependencyInfo> DependencyInfos;
2834   Объявляет — TArray<FPrimaryAssetId> PrimaryAssetIds;
2836   Вызывает Manager.GetPrimaryAssetIdList(TypeInfo.PrimaryAssetType, PrimaryAssetIds)
2838   Перебор — for (const FPrimaryAssetId& PrimaryAssetId : PrimaryAssetIds)
2840     Объявляет — TArray<FAssetIdentifier> FoundDependencies;
2841     Объявляет — TArray<FString> DependencyStrings;
2843     Вызывает AssetRegistry->GetDependencies(PrimaryAssetId, FoundDependencies, UE::AssetRegistry::EDependencyCategory::Manage)
2845     Перебор — for (const FAssetIdentifier& Identifier : FoundDependencies)
2847       Объявляет — FString ReferenceString = Identifier.ToString();
2848       Вызывает DependencyStrings.Add(ReferenceString)
2850       Вызывает ReportLines.Add(FString::Printf(TEXT("\t\"%s\" -> \"%s\";"), *PrimaryAssetId.ToString(), *ReferenceString))
2853     Вызывает DependencyStrings.Sort()
2855     Вызывает DependencyInfos.Emplace(PrimaryAssetId.PrimaryAssetName, *FString::Join(DependencyStrings, TEXT(", ")))
2858   Если (DependencyInfos.Num() > 0)
2860     Вызывает UE_LOGF(LogAssetManagerEditor, Log, "  Type %ls:", *TypeInfo.PrimaryAssetType.ToString())
2862     Вызывает DependencyInfos.Sort([](const FDependencyInfo& LHS, const FDependencyInfo& RHS) { return LHS.AssetName.LexicalLess(RHS.AssetName); })
2864     Перебор — for (FDependencyInfo& DependencyInfo : DependencyInfos)
2866       Вызывает UE_LOGF(LogAssetManagerEditor, Log, "    %ls: depends on %ls", *DependencyInfo.AssetName.ToString(), *DependencyInfo.AssetListString)
2871 Вызывает ReportLines.Add(TEXT("}"))
2873 Вызывает Manager.WriteCustomReport(FString::Printf(TEXT("PrimaryAssetReferences%s.gv"), *FDateTime::Now().ToString()), ReportLines)
```

<a id="sym-162029"></a>

## FAssetManagerEditorModule::DumpAssetDependencies::__anon96142c911d02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2815 · function

```
FAssetManagerEditorModule::DumpAssetDependencies::__anon96142c911d02(const FPrimaryAssetTypeInfo& LHS, const FPrimaryAssetTypeInfo& RHS)
```

Лямбда AST · строки 2815–2815

```
2815 Захват лямбды — []
2815 Возвращает LHS.PrimaryAssetType.LexicalLess(RHS.PrimaryAssetType)
```

<a id="sym-162030"></a>

## FAssetManagerEditorModule::DumpAssetDependencies::FDependencyInfo::FDependencyInfo

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2830 · function

```
FAssetManagerEditorModule::DumpAssetDependencies::FDependencyInfo::FDependencyInfo(FName InAssetName,const FString & InAssetListString)
```

AST · строки 2830–2830

```
2830 Инициализирует — : AssetName(InAssetName), AssetListString(InAssetListString)
2830 Пустое тело функции.
```

<a id="sym-162031"></a>

## FAssetManagerEditorModule::DumpAssetDependencies::__anon96142c911e02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2862 · function

```
FAssetManagerEditorModule::DumpAssetDependencies::__anon96142c911e02(const FDependencyInfo& LHS, const FDependencyInfo& RHS)
```

Лямбда AST · строки 2862–2862

```
2862 Захват лямбды — []
2862 Возвращает LHS.AssetName.LexicalLess(RHS.AssetName)
```

<a id="sym-162032"></a>

## FAssetManagerEditorModule::CreateOrEmptyCollection

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2876 · function

```
bool FAssetManagerEditorModule::CreateOrEmptyCollection(ICollectionContainer & CollectionContainer,FName CollectionName,ECollectionShareType::Type ShareType,FText & OutError)
```

AST · строки 2876–2888

```
2878 Если (CollectionContainer.CollectionExists(CollectionName, ShareType))
2880   Возвращает CollectionContainer.EmptyCollection(CollectionName, ShareType, &OutError)
2882 Иначе
2882   Если (CollectionContainer.CreateCollection(CollectionName, ShareType, ECollectionStorageMode::Static, &OutError))
2884     Возвращает true
2887 Возвращает false
```

<a id="sym-162033"></a>

## FAssetManagerEditorModule::WriteCollection

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2890 · function

```
bool FAssetManagerEditorModule::WriteCollection(FName CollectionName,ECollectionShareType::Type ShareType,const TArray<FName> & PackageNames,bool bShowFeedback)
```

AST · строки 2890–2893

```
2892 Возвращает WriteCollection(*FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), CollectionName, ShareType, PackageNames, bShowFeedback)
```

<a id="sym-162034"></a>

## FAssetManagerEditorModule::WriteCollection

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2895 · function

```
bool FAssetManagerEditorModule::WriteCollection(ICollectionContainer & CollectionContainer,FName CollectionName,ECollectionShareType::Type ShareType,const TArray<FName> & PackageNames,bool bShowFeedback)
```

AST · строки 2895–2945

```
2897 Объявляет — FText ResultsMessage;
2898 Объявляет — bool bSuccess = false;
2900 Объявляет — TSet<FSoftObjectPath> ObjectPathsToAddToCollection;
2902 Объявляет — FARFilter Filter;
2903 Записывает в Filter.PackageNames значение PackageNames
2904 Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
2905 Объявляет — TArray<FAssetData> AssetsInPackages;
2906 Вызывает AssetRegistry->GetAssets(Filter, AssetsInPackages)
2907 Перебор — for (const FAssetData& AssetData : AssetsInPackages)
2909   Вызывает ObjectPathsToAddToCollection.Add(AssetData.GetSoftObjectPath())
2912 Объявляет — FText Error;
2913 Если (ObjectPathsToAddToCollection.Num() == 0)
2915   Вызывает UE_LOGF(LogAssetManagerEditor, Log, "Nothing to add to collection %ls", *CollectionName.ToString())
2916   Записывает в ResultsMessage значение FText::Format(LOCTEXT("NothingToAddToCollection", "Nothing to add to collection {0}"), FText::FromName(CollectionName))
2918 Иначе
2918   Если (CreateOrEmptyCollection(CollectionContainer, CollectionName, ShareType, Error))
2920     Если (CollectionContainer.AddToCollection( CollectionName, ShareType, ObjectPathsToAddToCollection.Array(), nullptr, &Error))
2923       Вызывает UE_LOGF(LogAssetManagerEditor, Log, "Updated collection %ls", *CollectionName.ToString())
2924       Записывает в ResultsMessage значение FText::Format(LOCTEXT("CreateCollectionSucceeded", "Updated collection {0}"), FText::FromName(CollectionName))
2925       Записывает в bSuccess значение true
2927     Иначе
2929       Вызывает UE_LOGF(LogAssetManagerEditor, Warning, "Failed to update collection %ls. %ls", *CollectionName.ToString(), *Error.ToString())
2930       Записывает в ResultsMessage значение FText::Format(LOCTEXT("AddToCollectionFailed", "Failed to add to collection {0}. {1}"), FText::FromName(CollectionName), Error)
2933   Иначе
2935     Вызывает UE_LOGF(LogAssetManagerEditor, Warning, "Failed to create collection %ls. %ls", *CollectionName.ToString(), *Error.ToString())
2936     Записывает в ResultsMessage значение FText::Format(LOCTEXT("CreateCollectionFailed", "Failed to create collection {0}. {1}"), FText::FromName(CollectionName), Error)
2939 Если (bShowFeedback)
2941   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ResultsMessage)
2944 Возвращает bSuccess
```

<a id="sym-162035"></a>

## FAssetManagerEditorModule::AppendRegisteredCommandsToCommandList

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2947 · function

```
void FAssetManagerEditorModule::AppendRegisteredCommandsToCommandList(TSharedRef<FUICommandList> ListToAppendTo)
```

Передаёт управление RegisteredCommands.Broadcast с аргументами ListToAppendTo, AdditionalCommandsInfoList. Сам вызов записан как отдельная инструкция.

AST · строки 2947–2951

```
2950 Вызывает RegisteredCommands.Broadcast(ListToAppendTo, AdditionalCommandsInfoList)
```

<a id="sym-162036"></a>

## FAssetManagerEditorModule::CreateAssetSourceControlContextMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 2953 · function

```
TSharedRef<SWidget> FAssetManagerEditorModule::CreateAssetSourceControlContextMenu(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 2953–2985

```
2955 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
2957 Объявляет — UToolMenu* ContextMenu = ToolMenus->ExtendMenu("GenericContextMenu.AssetSourceControl");
2960 Объявляет — FToolMenuSection& Section = ContextMenu->FindOrAddSection("Section");
2963 Объявляет — UContentBrowserAssetContextMenuContext* ContentBrowserAssetContextMenuContext = Section.Context.FindContext<UContentBrowserAssetContextMenuContext>();
2964 Если (!ContentBrowserAssetContextMenuContext)
2968   Записывает в ContentBrowserAssetContextMenuContext значение NewObject<UContentBrowserAssetContextMenuContext>()
2969   Записывает в ContentBrowserAssetContextMenuContext->bCanBeModified значение true
2971   Вызывает Section.Context.AddObject(ContentBrowserAssetContextMenuContext)
2975 Если (ensure(ContentBrowserAssetContextMenuContext))
2977   Записывает в ContentBrowserAssetContextMenuContext->SelectedAssets значение SelectedAssets
2981 Вызывает AssetSourceControlContextMenu.MakeContextMenu(Section)
2984 Возвращает ToolMenus->GenerateWidget(ContextMenu)
```

<a id="sym-162037"></a>

## UE::AssetSourceControlContextMenu::Private::DECLARE_DELEGATE_RetVal

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 50 · prototype

```
UE::AssetSourceControlContextMenu::Private::DECLARE_DELEGATE_RetVal(bool,FIsAsyncProcessingActive)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsAsyncProcessingActive). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-162038"></a>

## UE::AssetSourceControlContextMenu::Private::MakeCustomWidgetDelegate

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 52 · function

```
FNewToolMenuCustomWidget UE::AssetSourceControlContextMenu::Private::MakeCustomWidgetDelegate(const TAttribute<FText> & Label,const TAttribute<FSlateIcon> & Icon,const FIsAsyncProcessingActive & IsAsyncProcessingActive)
```

AST · строки 52–95

```
54 Возвращает FNewToolMenuCustomWidget::CreateLambda([Label, Icon, IsAsyncProcessingActive](const FToolMenuContext& InContext, const FToolMenuCustomWidgetContext& WidgetContext) { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(2, 0, 0, 0)) .AutoWidth() [ SNew(SImage) .ColorAndOpacity( FSlateColor::UseSubduedForeground() ) .Image(TAttribute<const FSlateBrush*>::CreateLambda([Icon]() { return Icon.IsSet() ? Icon.Get().GetIcon() : nullptr; })) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(8, 0, 0, 0)) .AutoWidth() [ SNew(STextBlock) .Text(Label) .TextStyle(WidgetContext.StyleSet, ISlateStyle::Join(WidgetContext.StyleName, ".Label")) ] + SHorizontalBox::Slot() .Padding(FMargin(8, 0, 0, 0)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SThrobber) .PieceImage(WidgetContext.StyleSet->GetBrush("Throbber.CircleChunk")) .Visibility_Lambda([IsAsyncProcessingActive]() { if (IsAsyncProcessingActive.Execute()) { return EVisibility::Visible; } return EVisibility::Hidden; }) ]; })
```

<a id="sym-162039"></a>

## UE::AssetSourceControlContextMenu::Private::MakeCustomWidgetDelegate::__anon308847b50102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 55 · function

```
UE::AssetSourceControlContextMenu::Private::MakeCustomWidgetDelegate::__anon308847b50102(const FToolMenuContext& InContext, const FToolMenuCustomWidgetContext& WidgetContext)
```

Лямбда AST · строки 55–94

```
54 Захват лямбды — [Label, Icon, IsAsyncProcessingActive]
56 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(2, 0, 0, 0)) .AutoWidth() [ SNew(SImage) .ColorAndOpacity( FSlateColor::UseSubduedForeground() ) .Image(TAttribute<const FSlateBrush*>::CreateLambda([Icon]() { return Icon.IsSet() ? Icon.Get().GetIcon() : nullptr; })) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(8, 0, 0, 0)) .AutoWidth() [ SNew(STextBlock) .Text(Label) .TextStyle(WidgetContext.StyleSet, ISlateStyle::Join(WidgetContext.StyleName, ".Label")) ] + SHorizontalBox::Slot() .Padding(FMargin(8, 0, 0, 0)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SThrobber) .PieceImage(WidgetContext.StyleSet->GetBrush("Throbber.CircleChunk")) .Visibility_Lambda([IsAsyncProcessingActive]() { if (IsAsyncProcessingActive.Execute()) { return EVisibility::Visible; } return EVisibility::Hidden; }) ]
```

<a id="sym-162040"></a>

## UE::AssetSourceControlContextMenu::Private::MakeCustomWidgetDelegate::__anon308847b50102::__anon308847b50202

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 65 · function

```
UE::AssetSourceControlContextMenu::Private::MakeCustomWidgetDelegate::__anon308847b50102::__anon308847b50202()
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [Icon]
66 Возвращает Icon.IsSet() ? Icon.Get().GetIcon() : nullptr
```

<a id="sym-162041"></a>

## UE::AssetSourceControlContextMenu::Private::MakeCustomWidgetDelegate::__anon308847b50102::__anon308847b50302

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 86 · function

```
UE::AssetSourceControlContextMenu::Private::MakeCustomWidgetDelegate::__anon308847b50102::__anon308847b50302()
```

Лямбда AST · строки 86–92

```
85 Захват лямбды — [IsAsyncProcessingActive]
87 Если (IsAsyncProcessingActive.Execute())
89   Возвращает EVisibility::Visible
91 Возвращает EVisibility::Hidden
```

<a id="sym-162042"></a>

## UE::AssetSourceControlContextMenu::Private::AddAsyncMenuEntry

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 98 · function

```
FToolMenuEntry & UE::AssetSourceControlContextMenu::Private::AddAsyncMenuEntry(FToolMenuSection & Section,FName Name,const TAttribute<FText> & Label,const TAttribute<FText> & ToolTip,const TAttribute<FSlateIcon> & Icon,const FToolUIActionChoice & Action,const FIsAsyncProcessingActive & IsAsyncProcessingActive)
```

Границы Ctags · строки 98–121

```
108 Объявляет — FToolMenuEntry MenuEntry = FToolMenuEntry::InitMenuEntry( Name, Label, ToolTip, Icon, Action );
116 Если (IsAsyncProcessingActive.IsBound())
118   Записывает в MenuEntry.MakeCustomWidget значение MakeCustomWidgetDelegate(Label, Icon, IsAsyncProcessingActive)
120 Возвращает Section.AddEntry(MenuEntry)
```

<a id="sym-162043"></a>

## FAssetSourceControlContextMenuState::Initialize

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 127 · prototype

```
void FAssetSourceControlContextMenuState::Initialize(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0163.md#sym-162089)

<a id="sym-162044"></a>

## FAssetSourceControlContextMenuState::IsValid

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 129 · prototype

```
bool FAssetSourceControlContextMenuState::IsValid() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162090)

<a id="sym-162045"></a>

## FAssetSourceControlContextMenuState::Close

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 131 · prototype

```
void FAssetSourceControlContextMenuState::Close()
```

[Разбор связанной реализации](symbols-0163.md#sym-162091)

<a id="sym-162046"></a>

## FAssetSourceControlContextMenuState::AddSourceControlMenuOptions

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 134 · prototype

```
bool FAssetSourceControlContextMenuState::AddSourceControlMenuOptions(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0163.md#sym-162092)

<a id="sym-162047"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 135 · prototype

```
void FAssetSourceControlContextMenuState::FillSourceControlSubMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0163.md#sym-162095)

<a id="sym-162048"></a>

## FAssetSourceControlContextMenuState::FillDiffAgainstSubMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 136 · prototype

```
void FAssetSourceControlContextMenuState::FillDiffAgainstSubMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0163.md#sym-162123)

<a id="sym-162049"></a>

## FAssetSourceControlContextMenuState::ExecutionCheck

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 142 · prototype

```
FExecuteAction FAssetSourceControlContextMenuState::ExecutionCheck(FExecuteAction && InAction,int32 TriggerCheckAtNumActions=10) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162125)

Комментарий исходника

```
Warn user if the number of Affected assets is greater than the limit that could affect performance
Use this if the operation works on files only
```

<a id="sym-162050"></a>

## FAssetSourceControlContextMenuState::ExecutionCheckSelectionOnly

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 146 · prototype

```
FExecuteAction FAssetSourceControlContextMenuState::ExecutionCheckSelectionOnly(FExecuteAction && InAction,int32 TriggerCheckAtNumActions=10) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162127)

Комментарий исходника

```
Warn user if the number of Selected assets is greater than the limit that could affect performance
Use this if the operation can work on files or folders so it only needs the user selected items
```

<a id="sym-162051"></a>

## FAssetSourceControlContextMenuState::ExecuteDiffSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 148 · prototype

```
void FAssetSourceControlContextMenuState::ExecuteDiffSelected() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162129)

<a id="sym-162052"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCMerge

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 149 · prototype

```
void FAssetSourceControlContextMenuState::ExecuteSCCMerge() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162130)

<a id="sym-162053"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCCheckOut

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 150 · prototype

```
void FAssetSourceControlContextMenuState::ExecuteSCCCheckOut() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162131)

<a id="sym-162054"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCSyncAndCheckOut

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 151 · prototype

```
void FAssetSourceControlContextMenuState::ExecuteSCCSyncAndCheckOut() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162132)

<a id="sym-162055"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCMakeWritable

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 152 · prototype

```
void FAssetSourceControlContextMenuState::ExecuteSCCMakeWritable() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162133)

<a id="sym-162056"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCOpenForAdd

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 153 · prototype

```
void FAssetSourceControlContextMenuState::ExecuteSCCOpenForAdd() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162134)

<a id="sym-162057"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCCheckIn

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 154 · prototype

```
void FAssetSourceControlContextMenuState::ExecuteSCCCheckIn() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162135)

<a id="sym-162058"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCHistory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 155 · prototype

```
void FAssetSourceControlContextMenuState::ExecuteSCCHistory() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162136)

<a id="sym-162059"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCDiffAgainstDepot

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 156 · prototype

```
void FAssetSourceControlContextMenuState::ExecuteSCCDiffAgainstDepot() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162137)

<a id="sym-162060"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCRevert

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 157 · prototype

```
void FAssetSourceControlContextMenuState::ExecuteSCCRevert() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162138)

<a id="sym-162061"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCRevertWritable

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 158 · prototype

```
void FAssetSourceControlContextMenuState::ExecuteSCCRevertWritable() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162139)

<a id="sym-162062"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCSync

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 159 · prototype

```
void FAssetSourceControlContextMenuState::ExecuteSCCSync() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162141)

<a id="sym-162063"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCRefresh

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 160 · prototype

```
void FAssetSourceControlContextMenuState::ExecuteSCCRefresh() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162143)

<a id="sym-162064"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCCopyPaths

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 161 · prototype

```
void FAssetSourceControlContextMenuState::ExecuteSCCCopyPaths() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162144)

<a id="sym-162065"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCMerge

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 163 · prototype

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCMerge() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162142)

<a id="sym-162066"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCCheckOut

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 164 · prototype

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCCheckOut() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162150)

<a id="sym-162067"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCSyncAndCheckOut

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 165 · prototype

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCSyncAndCheckOut() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162151)

<a id="sym-162068"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCMakeWritable

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 166 · prototype

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCMakeWritable() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162152)

<a id="sym-162069"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCOpenForAdd

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 167 · prototype

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCOpenForAdd() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162153)

<a id="sym-162070"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCCheckIn

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 168 · prototype

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCCheckIn() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162154)

<a id="sym-162071"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCHistory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 169 · prototype

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCHistory() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162155)

<a id="sym-162072"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCRevert

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 170 · prototype

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCRevert() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162157)

<a id="sym-162073"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCRevertWritable

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 171 · prototype

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCRevertWritable() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162158)

<a id="sym-162074"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCSync

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 172 · prototype

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCSync() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162159)

<a id="sym-162075"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCCopyPaths

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 173 · prototype

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCCopyPaths() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162160)

<a id="sym-162076"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCDiffAgainstDepot

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 174 · prototype

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCDiffAgainstDepot() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162156)

<a id="sym-162077"></a>

## FAssetSourceControlContextMenuState::CanExecuteDiffSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 175 · prototype

```
bool FAssetSourceControlContextMenuState::CanExecuteDiffSelected() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162161)

<a id="sym-162078"></a>

## FAssetSourceControlContextMenuState::AllowExecuteSCCRevertUnsaved

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 177 · prototype

```
bool FAssetSourceControlContextMenuState::AllowExecuteSCCRevertUnsaved() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162162)

<a id="sym-162079"></a>

## FAssetSourceControlContextMenuState::GetSelectedPackageNames

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 180 · prototype

```
void FAssetSourceControlContextMenuState::GetSelectedPackageNames(TArray<FString> & OutPackageNames) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162172)

Комментарий исходника

```
Helper function to gather the package names of all selected assets
```

<a id="sym-162080"></a>

## FAssetSourceControlContextMenuState::GetSelectedPackages

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 183 · prototype

```
void FAssetSourceControlContextMenuState::GetSelectedPackages(TArray<UPackage * > & OutPackages) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162173)

Комментарий исходника

```
Helper function to gather the packages containing all selected assets
```

<a id="sym-162081"></a>

## FAssetSourceControlContextMenuState::IsActionEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 197 · prototype

```
bool FAssetSourceControlContextMenuState::IsActionEnabled(bool bEnabled) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162163)

<a id="sym-162082"></a>

## FAssetSourceControlContextMenuState::IsStillScanning

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 199 · prototype

```
bool FAssetSourceControlContextMenuState::IsStillScanning(bool bEnabled) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162164)

<a id="sym-162083"></a>

## FAssetSourceControlContextMenuState::TrySetAsyncState

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 201 · prototype

```
bool FAssetSourceControlContextMenuState::TrySetAsyncState(EAsyncState FromState,EAsyncState ToState)
```

[Разбор связанной реализации](symbols-0163.md#sym-162165)

<a id="sym-162084"></a>

## FAssetSourceControlContextMenuState::NextAsyncState

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 204 · prototype

```
void FAssetSourceControlContextMenuState::NextAsyncState()
```

[Разбор связанной реализации](symbols-0163.md#sym-162166)

Комментарий исходника

```
Initializes some variable used to in "CanExecute" checks that won't change at runtime or are too expensive to check every frame.
```

<a id="sym-162085"></a>

## FAssetSourceControlContextMenuState::CacheCanExecuteVarsSCCHandler

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 207 · prototype

```
void FAssetSourceControlContextMenuState::CacheCanExecuteVarsSCCHandler(const FSourceControlOperationRef & InOperation,ECommandResult::Type Result)
```

[Разбор связанной реализации](symbols-0163.md#sym-162170)

Комментарий исходника

```
Callback from a perforce update call.
```

<a id="sym-162086"></a>

## FAssetSourceControlContextMenuState::TryCacheCanExecuteVars

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 210 · prototype

```
void FAssetSourceControlContextMenuState::TryCacheCanExecuteVars(const TArray<FString> & InSelectedPaths,TArray<FString> * OptionalPathsWithUnknownState)
```

[Разбор связанной реализации](symbols-0163.md#sym-162171)

Комментарий исходника

```
Try using perforce cache to update state
```

<a id="sym-162087"></a>

## FAssetSourceControlContextMenu::~FAssetSourceControlContextMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 242 · function

```
FAssetSourceControlContextMenu::~FAssetSourceControlContextMenu()
```

AST · строки 242–248

```
244 Если (InnerState)
246   Вызывает InnerState->Close()
```

<a id="sym-162088"></a>

## FAssetSourceControlContextMenu::MakeContextMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 250 · function

```
void FAssetSourceControlContextMenu::MakeContextMenu(FToolMenuSection & InSection)
```

AST · строки 250–259

```
252 Если (InnerState)
254   Вызывает InnerState->Close()
257 Записывает в InnerState значение MakeShareable(new FAssetSourceControlContextMenuState())
258 Вызывает InnerState->Initialize(InSection)
```

<a id="sym-162089"></a>

## FAssetSourceControlContextMenuState::Initialize

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 261 · function

```
void FAssetSourceControlContextMenuState::Initialize(FToolMenuSection & InSection)
```

AST · строки 261–330

```
263 Если (const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>())
265   Если (Context->bCanBeModified)
267     Обновляет SelectedAssets операцией += с Context->SelectedAssets
271 Если (const UAssetEditorToolkitMenuContext* MenuContext = InSection.FindContext<UAssetEditorToolkitMenuContext>())
273   Если (MenuContext->Toolkit.IsValid() && MenuContext->Toolkit.Pin()->IsActuallyAnAsset())
275     Перебор — for (const UObject* EditedAsset : *MenuContext->Toolkit.Pin()->GetObjectsCurrentlyBeingEdited())
277       Вызывает SelectedAssets.Add(FAssetData(EditedAsset))
282 Записывает в SelectedFileCount значение SelectedAssets.Num()
284 Если (const UContentBrowserDataMenuContext_FolderMenu* ContextObject = InSection.FindContext<UContentBrowserDataMenuContext_FolderMenu>())
287   Объявляет — FARFilter Filter;
288   Записывает в Filter.bRecursivePaths значение true
290   Перебор — for (const FContentBrowserItem& SelectedItem : ContextObject->SelectedItems)
292     Объявляет — const FContentBrowserItemData* SelectedItemData = SelectedItem.GetPrimaryInternalItem();
293     Если (!SelectedItemData)
295       Переходит к следующей итерации — continue;
298     Объявляет — const UContentBrowserDataSource* DataSource = SelectedItemData->GetOwnerDataSource();
299     Если (!DataSource)
301       Переходит к следующей итерации — continue;
304     Перебор — for (const FContentBrowserItemData& InternalItem : SelectedItem.GetInternalItems())
306       Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = ContentBrowserAssetData::GetAssetFolderItemPayload(DataSource, InternalItem))
308         Объявляет — const FName InternalPath = FolderPayload->GetInternalPath();
309         Вызывает SelectedFolders.Add(InternalPath)
310         Вызывает Filter.PackagePaths.Add(InternalPath)
312       Иначе
312         Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = ContentBrowserAssetData::GetAssetFileItemPayload(DataSource, InternalItem))
314           Вызывает SelectedAssets.Add(AssetPayload->GetAssetData())
320   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
321   Вызывает AssetRegistryModule.Get().GetAssets(Filter, SelectedAssets)
323   Записывает в bContainsFolders значение true
326 Если (IsValid())
328   Вызывает AddSourceControlMenuOptions(InSection)
```

<a id="sym-162090"></a>

## FAssetSourceControlContextMenuState::IsValid

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 332 · function

```
bool FAssetSourceControlContextMenuState::IsValid() const
```

AST · строки 332–335

```
334 Возвращает SelectedAssets.Num() > 0
```

<a id="sym-162091"></a>

## FAssetSourceControlContextMenuState::Close

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 337 · function

```
void FAssetSourceControlContextMenuState::Close()
```

AST · строки 337–345

```
339 Вызывает AsyncState.store(EAsyncState::Cancelled)
341 Если (SCCOperation.IsValid())
343   Вызывает ISourceControlModule::Get().GetProvider().CancelOperation(SCCOperation.ToSharedRef())
```

<a id="sym-162092"></a>

## FAssetSourceControlContextMenuState::AddSourceControlMenuOptions

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 347 · function

```
bool FAssetSourceControlContextMenuState::AddSourceControlMenuOptions(FToolMenuSection & InSection)
```

AST · строки 347–423

```
349 Если (ISourceControlModule::Get().IsEnabled())
351   Если (ISourceControlModule::Get().GetProvider().IsAvailable())
354     Вызывает NextAsyncState()
357     Вызывает InSection.AddSubMenu( "SourceControlSubMenu", LOCTEXT("SourceControlSubMenuLabel", "Revision Control"), LOCTEXT("SourceControlSubMenuToolTip", "Revision Control actions."), FNewToolMenuDelegate::CreateSP(this, &FAssetSourceControlContextMenuState::FillSourceControlSubMenu), false, FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Icon", FRevisionControlStyleManager::GetStyleSetName() , "RevisionControl.Icon.ConnectedBadge") )
366   Иначе
368     Вызывает InSection.AddSubMenu( "SourceControlSubMenu", LOCTEXT("SourceControlSubMenuUnavailableLabel", "Revision Control (Unavailable)"), LOCTEXT("SourceControlSubMenuUnavailableToolTip", "Revision Control servers are currently unavailable, check your network connection."), FNewToolMenuDelegate(), FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda([]() { return false; }) ), EUserInterfaceActionType::Button, false, FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Icon", FRevisionControlStyleManager::GetStyleSetName() , "RevisionControl.Icon.WarningBadge") )
383 Иначе
385   Вызывает InSection.AddMenuEntry( "SCCConnectToSourceControl", LOCTEXT("SCCConnectToSourceControl", "Connect to Revision Control..."), LOCTEXT("SCCConnectToSourceControlTooltip", "Connect to a revision control system for tracking changes to your content and levels."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Icon"), FUIAction( FExecuteAction::CreateLambda([]() { ISourceControlModule::Get().ShowLoginDialog(FSourceControlLoginClosed(), ELoginWindowMode::Modeless); }), FCanExecuteAction() ) )
398 Если (CanExecuteDiffSelected())
400   Вызывает InSection.AddMenuEntry( "DiffSelected", LOCTEXT("DiffSelected", "Diff Selected"), LOCTEXT("DiffSelectedTooltip", "Diff the two assets that you have selected."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Diff"), FUIAction( FExecuteAction::CreateSP(this, &FAssetSourceControlContextMenuState::ExecuteDiffSelected) ) )
410 Иначе
410   Если (SelectedAssets.Num() == 1 && SelectedAssets[0].GetClass() && !bContainsFolders)
412     Вызывает InSection.AddSubMenu( "DiffAgainst", LOCTEXT("DiffAgainst", "Diff Against..."), LOCTEXT("DiffAgainstTooltip", "Pick another asset of the same type to compare."), FNewToolMenuDelegate::CreateSP(this, &FAssetSourceControlContextMenuState::FillDiffAgainstSubMenu), false, FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Diff") )
422 Возвращает true
```

<a id="sym-162093"></a>

## FAssetSourceControlContextMenuState::AddSourceControlMenuOptions::__anon308847b50402

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 375 · function

```
FAssetSourceControlContextMenuState::AddSourceControlMenuOptions::__anon308847b50402()
```

Лямбда AST · строки 375–375

```
375 Захват лямбды — []
375 Возвращает false
```

<a id="sym-162094"></a>

## FAssetSourceControlContextMenuState::AddSourceControlMenuOptions::__anon308847b50502

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 391 · function

```
FAssetSourceControlContextMenuState::AddSourceControlMenuOptions::__anon308847b50502()
```

Лямбда AST · строки 391–391

```
391 Захват лямбды — []
391 Вызывает ISourceControlModule::Get().ShowLoginDialog(FSourceControlLoginClosed(), ELoginWindowMode::Modeless)
```

<a id="sym-162095"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 425 · function

```
void FAssetSourceControlContextMenuState::FillSourceControlSubMenu(UToolMenu * Menu)
```

AST · строки 425–662

```
427 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
429 Объявляет — FToolMenuSection& Section = Menu->AddSection("AssetSourceControlActions", LOCTEXT("AssetSourceControlActionsMenuHeading", "Revision Control"));
431 Объявляет — using namespace UE::AssetSourceControlContextMenu::Private;
433 Объявляет — const bool bUsesCheckout = SourceControlProvider.UsesCheckout();
434 Объявляет — const bool bUsesFileRevisions = SourceControlProvider.UsesFileRevisions();
435 Объявляет — const bool bUsesSnapshots = SourceControlProvider.UsesSnapshots();
436 Объявляет — const bool bUsesReadOnly = SourceControlProvider.UsesLocalReadOnlyState();
437 Объявляет — const bool bUsesDiffAgainstDepot = SourceControlProvider.AllowsDiffAgainstDepot();
438 Объявляет — const bool bUsesRemoteFilenames = SourceControlProvider.CanExecuteOperation(ISourceControlOperation::Create<FWhere>());
440 Если (bUsesFileRevisions)
442   Вызывает AddAsyncMenuEntry(Section, "SCCSync", LOCTEXT("SCCSync", "Sync"), LOCTEXT("SCCSyncTooltip", "Updates the selected assets to the latest version in revision control."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Sync"), FUIAction( ExecutionCheck(FExecuteAction::CreateSP(this, &FAssetSourceControlContextMenuState::ExecuteSCCSync)), FCanExecuteAction::CreateSPLambda(this, [this]() { return IsActionEnabled(CanExecuteSCCSync()); }) ), FIsAsyncProcessingActive::CreateSPLambda(this, [this]() { return IsStillScanning(CanExecuteSCCSync()); }) )
455 Если (bUsesCheckout)
457   Вызывает AddAsyncMenuEntry(Section, "SCCCheckOut", LOCTEXT("SCCCheckOut", "Check Out"), TAttribute<FText>::CreateLambda([pWeakThis = this->AsWeak()]() { TSharedPtr<FAssetSourceControlContextMenuState> pThis = pWeakThis.Pin(); if (!pThis) return FText(); if (pThis->IsStillScanning(pThis->CanExecuteSCCCheckOut()) || pThis->CheckedOutUsers.Num() == 0) { return LOCTEXT("SCCCheckOutTooltip", "Check out the selected assets from revision control."); } return FText::Format(LOCTEXT("SCCPartialCheckOut", "Checks out the selected assets from revision control that are not currently locked.\n\nLocked Assets:\n{0}"), pThis->CheckedOutUsersText); }), TAttribute<FSlateIcon>::CreateLambda([pWeakThis = this->AsWeak()]() { TSharedPtr<FAssetSourceControlContextMenuState> pThis = pWeakThis.Pin(); if (!pThis) return FSlateIcon(); return FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), pThis->CheckedOutUsers.Num() ? "RevisionControl.Actions.CheckOut" : "RevisionControl.Locked"); }), FUIAction( ExecutionCheck(FExecuteAction::CreateSP(this, &FAssetSourceControlContextMenuState::ExecuteSCCCheckOut)), FCanExecuteAction::CreateSPLambda(this, [this]() { return IsActionEnabled(CanExecuteSCCCheckOut()); }) ), FIsAsyncProcessingActive::CreateSPLambda(this, [this]() { return IsStillScanning(CanExecuteSCCCheckOut()); }) )
490   Вызывает AddAsyncMenuEntry(Section, "SCCSyncAndCheckOut", LOCTEXT("SCCSyncAndCheckOut", "Sync And Check Out"), TAttribute<FText>::CreateLambda([pWeakThis = this->AsWeak()]() { TSharedPtr<FAssetSourceControlContextMenuState> pThis = pWeakThis.Pin(); if (!pThis) return FText(); if (pThis->IsStillScanning(pThis->CanExecuteSCCCheckOut()) || pThis->CheckedOutUsers.Num() == 0) { return LOCTEXT("SCCSyncAndCheckOutTooltip", "Sync to latest and Check out the selected assets from revision control."); } return FText::Format(LOCTEXT("SCCPartialSyncAndCheckOut", "Sync to latest and Checks out the selected assets from revision control that are not currently locked.\n\nLocked Assets:\n{0}"), pThis->CheckedOutUsersText); }), TAttribute<FSlateIcon>::CreateLambda([pWeakThis = this->AsWeak()]() { TSharedPtr<FAssetSourceControlContextMenuState> pThis = pWeakThis.Pin(); if (!pThis) return FSlateIcon(); return FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), pThis->CheckedOutUsers.Num() == 0 ? "RevisionControl.Actions.SyncAndCheckOut" : "RevisionControl.Locked"); }), FUIAction( ExecutionCheck(FExecuteAction::CreateSP(this, &FAssetSourceControlContextMenuState::ExecuteSCCSyncAndCheckOut)), FCanExecuteAction::CreateSPLambda(this, [this]() { return IsActionEnabled(CanExecuteSCCSyncAndCheckOut()); }) ), FIsAsyncProcessingActive::CreateSPLambda(this, [this]() { return IsStillScanning(CanExecuteSCCSyncAndCheckOut()); }) )
524 Если (bUsesReadOnly)
526   Вызывает AddAsyncMenuEntry(Section, "SCCMakeWritable", LOCTEXT("SCCMakeWritable", "Make Writable"), LOCTEXT("SCCMakeWritableTooltip", "Remove read-only flag from all selected assets."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.MakeWritable"), FUIAction( ExecutionCheck(FExecuteAction::CreateSP(this, &FAssetSourceControlContextMenuState::ExecuteSCCMakeWritable)), FCanExecuteAction::CreateSPLambda(this, [this]() { return IsActionEnabled(CanExecuteSCCMakeWritable()); }) ), FIsAsyncProcessingActive::CreateSPLambda(this, [this]() { return IsStillScanning(CanExecuteSCCMakeWritable()); }) )
539 Вызывает AddAsyncMenuEntry(Section, "SCCOpenForAdd", LOCTEXT("SCCOpenForAdd", "Mark For Add"), LOCTEXT("SCCOpenForAddTooltip", "Adds the selected assets to revision control."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Add"), FUIAction( ExecutionCheck(FExecuteAction::CreateSP(this, &FAssetSourceControlContextMenuState::ExecuteSCCOpenForAdd)), FCanExecuteAction::CreateSPLambda(this, [this]() { return IsActionEnabled(CanExecuteSCCOpenForAdd()); }) ), FIsAsyncProcessingActive::CreateSPLambda(this, [this]() { return IsStillScanning(CanExecuteSCCOpenForAdd()); }) )
551 Если (!bUsesSnapshots)
553   Вызывает AddAsyncMenuEntry(Section, "SCCCheckIn", LOCTEXT("SCCCheckIn", "Check In"), LOCTEXT("SCCCheckInTooltip", "Checks the selected assets into revision control."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Submit"), FUIAction( ExecutionCheck(FExecuteAction::CreateSP(this, &FAssetSourceControlContextMenuState::ExecuteSCCCheckIn)), FCanExecuteAction::CreateSPLambda(this, [this]() { return IsActionEnabled(CanExecuteSCCCheckIn()); }) ), FIsAsyncProcessingActive::CreateSPLambda(this, [this]() { return IsStillScanning(CanExecuteSCCCheckIn()); }) )
566 Вызывает AddAsyncMenuEntry(Section, "SCCHistory", LOCTEXT("SCCHistory", "History"), LOCTEXT("SCCHistoryTooltip", "Displays the history of the selected asset in revision control."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.History"), FUIAction( FExecuteAction::CreateSP(this, &FAssetSourceControlContextMenuState::ExecuteSCCHistory), FCanExecuteAction::CreateSPLambda(this, [this]() { return IsActionEnabled(CanExecuteSCCHistory()); }) ), FIsAsyncProcessingActive::CreateSPLambda(this, [this]() { return IsStillScanning(CanExecuteSCCHistory()); }) )
578 Если (bUsesDiffAgainstDepot)
580   Вызывает AddAsyncMenuEntry(Section, "SCCDiffAgainstDepot", LOCTEXT("SCCDiffAgainstDepot", "Diff Against Depot"), LOCTEXT("SCCDiffAgainstDepotTooltip", "Look at differences between the local and remote version of the selected assets."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Diff"), FUIAction( FExecuteAction::CreateSP(this, &FAssetSourceControlContextMenuState::ExecuteSCCDiffAgainstDepot), FCanExecuteAction::CreateSPLambda(this, [this]() { return IsActionEnabled(CanExecuteSCCDiffAgainstDepot()); }) ), FIsAsyncProcessingActive::CreateSPLambda(this, [this]() { return IsStillScanning(CanExecuteSCCDiffAgainstDepot()); }) )
593 Вызывает AddAsyncMenuEntry(Section, "SCCRevert", LOCTEXT("SCCRevert", "Revert"), LOCTEXT("SCCRevertTooltip", "Reverts the selected assets to their original state from revision control."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Revert"), FUIAction( FExecuteAction::CreateSP(this, &FAssetSourceControlContextMenuState::ExecuteSCCRevert), FCanExecuteAction::CreateSPLambda(this, [this]() { return IsActionEnabled(CanExecuteSCCRevert()); }) ), FIsAsyncProcessingActive::CreateSPLambda(this, [this]() { return IsStillScanning(CanExecuteSCCRevert()); }) )
605 Если (bUsesReadOnly)
607   Вызывает AddAsyncMenuEntry(Section, "SCCRevertWritable", LOCTEXT("SCCRevertWritable", "Revert Writable Files"), LOCTEXT("SCCRevertWritableTooltip", "Reverts the assets that are Writable to their current state from revision control. They will remain at their current revision."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Revert"), FUIAction( ExecutionCheck(FExecuteAction::CreateSP(this, &FAssetSourceControlContextMenuState::ExecuteSCCRevertWritable)), FCanExecuteAction::CreateSPLambda(this, [this]() { return IsActionEnabled(CanExecuteSCCRevertWritable()); }) ), FIsAsyncProcessingActive::CreateSPLambda(this, [this]() { return IsStillScanning(CanExecuteSCCRevertWritable()); }) )
621 Если (!bContainsFolders)
623   Вызывает AddAsyncMenuEntry(Section, "SCCMerge", LOCTEXT("SCCMerge", "Merge"), LOCTEXT("SCCMergeTooltip", "Opens the blueprint editor with the merge tool open."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Merge"), FUIAction( FExecuteAction::CreateSP(this, &FAssetSourceControlContextMenuState::ExecuteSCCMerge), FCanExecuteAction::CreateSPLambda(this, [this]() { return IsActionEnabled(CanExecuteSCCMerge()); })), FIsAsyncProcessingActive::CreateSPLambda(this, [this]() { return IsStillScanning(CanExecuteSCCMerge()); }) )
635 Вызывает Section.AddMenuEntry( "SCCRefresh", LOCTEXT("SCCRefresh", "Refresh"), LOCTEXT("SCCRefreshTooltip", "Updates the revision control status of the asset."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Refresh"), FUIAction( ExecutionCheck(FExecuteAction::CreateSP(this, &FAssetSourceControlContextMenuState::ExecuteSCCRefresh)), FCanExecuteAction() ) )
646 Если (bUsesRemoteFilenames)
649   Объявляет — const int32 TriggerCheckAtNumActions = 100;
651   Вызывает Section.AddMenuEntry( "SCCCopyPaths", LOCTEXT("SCCCopyPaths", "Copy Remote Path(s)"), LOCTEXT("SCCCopyPathsTooltip", "Copy the revision control paths of the selected objects to the clipboard."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction( ExecutionCheckSelectionOnly(FExecuteAction::CreateSP(this, &FAssetSourceControlContextMenuState::ExecuteSCCCopyPaths), TriggerCheckAtNumActions), FCanExecuteAction::CreateLambda([this]() { return IsActionEnabled(CanExecuteSCCCopyPaths()); }) ) )
```

<a id="sym-162096"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50602

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 449 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50602()
```

Лямбда AST · строки 449–449

```
449 Захват лямбды — [this]
449 Возвращает IsActionEnabled(CanExecuteSCCSync())
```

<a id="sym-162097"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50702

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 451 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50702()
```

Лямбда AST · строки 451–451

```
451 Захват лямбды — [this]
451 Возвращает IsStillScanning(CanExecuteSCCSync())
```

<a id="sym-162098"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50802

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 461 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50802()
```

Лямбда AST · строки 461–473

```
460 Захват лямбды — [pWeakThis = this->AsWeak()]
462 Объявляет — TSharedPtr<FAssetSourceControlContextMenuState> pThis = pWeakThis.Pin();
463 Если (!pThis)
463   Возвращает FText()
465 Если (pThis->IsStillScanning(pThis->CanExecuteSCCCheckOut()) || pThis->CheckedOutUsers.Num() == 0)
467   Возвращает LOCTEXT("SCCCheckOutTooltip", "Check out the selected assets from revision control.")
470 Возвращает FText::Format(LOCTEXT("SCCPartialCheckOut", "Checks out the selected assets from revision control that are not currently locked.\n\nLocked Assets:\n{0}"), pThis->CheckedOutUsersText)
```

<a id="sym-162099"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50902

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 476 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50902()
```

Лямбда AST · строки 476–482

```
475 Захват лямбды — [pWeakThis = this->AsWeak()]
477 Объявляет — TSharedPtr<FAssetSourceControlContextMenuState> pThis = pWeakThis.Pin();
478 Если (!pThis)
478   Возвращает FSlateIcon()
480 Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), pThis->CheckedOutUsers.Num() ? "RevisionControl.Actions.CheckOut" : "RevisionControl.Locked")
```

<a id="sym-162100"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50a02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 485 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50a02()
```

Лямбда AST · строки 485–485

```
485 Захват лямбды — [this]
485 Возвращает IsActionEnabled(CanExecuteSCCCheckOut())
```

<a id="sym-162101"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50b02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 487 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50b02()
```

Лямбда AST · строки 487–487

```
487 Захват лямбды — [this]
487 Возвращает IsStillScanning(CanExecuteSCCCheckOut())
```

<a id="sym-162102"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50c02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 494 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50c02()
```

Лямбда AST · строки 494–506

```
493 Захват лямбды — [pWeakThis = this->AsWeak()]
495 Объявляет — TSharedPtr<FAssetSourceControlContextMenuState> pThis = pWeakThis.Pin();
496 Если (!pThis)
496   Возвращает FText()
498 Если (pThis->IsStillScanning(pThis->CanExecuteSCCCheckOut()) || pThis->CheckedOutUsers.Num() == 0)
500   Возвращает LOCTEXT("SCCSyncAndCheckOutTooltip", "Sync to latest and Check out the selected assets from revision control.")
503 Возвращает FText::Format(LOCTEXT("SCCPartialSyncAndCheckOut", "Sync to latest and Checks out the selected assets from revision control that are not currently locked.\n\nLocked Assets:\n{0}"), pThis->CheckedOutUsersText)
```

<a id="sym-162103"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50d02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 509 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50d02()
```

Лямбда AST · строки 509–515

```
508 Захват лямбды — [pWeakThis = this->AsWeak()]
510 Объявляет — TSharedPtr<FAssetSourceControlContextMenuState> pThis = pWeakThis.Pin();
511 Если (!pThis)
511   Возвращает FSlateIcon()
513 Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), pThis->CheckedOutUsers.Num() == 0 ? "RevisionControl.Actions.SyncAndCheckOut" : "RevisionControl.Locked")
```

<a id="sym-162104"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50e02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 518 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50e02()
```

Лямбда AST · строки 518–518

```
518 Захват лямбды — [this]
518 Возвращает IsActionEnabled(CanExecuteSCCSyncAndCheckOut())
```

<a id="sym-162105"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50f02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 520 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b50f02()
```

Лямбда AST · строки 520–520

```
520 Захват лямбды — [this]
520 Возвращает IsStillScanning(CanExecuteSCCSyncAndCheckOut())
```

<a id="sym-162106"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51002

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 533 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51002()
```

Лямбда AST · строки 533–533

```
533 Захват лямбды — [this]
533 Возвращает IsActionEnabled(CanExecuteSCCMakeWritable())
```

<a id="sym-162107"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 535 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51102()
```

Лямбда AST · строки 535–535

```
535 Захват лямбды — [this]
535 Возвращает IsStillScanning(CanExecuteSCCMakeWritable())
```

<a id="sym-162108"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51202

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 546 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51202()
```

Лямбда AST · строки 546–546

```
546 Захват лямбды — [this]
546 Возвращает IsActionEnabled(CanExecuteSCCOpenForAdd())
```

<a id="sym-162109"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51302

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 548 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51302()
```

Лямбда AST · строки 548–548

```
548 Захват лямбды — [this]
548 Возвращает IsStillScanning(CanExecuteSCCOpenForAdd())
```

<a id="sym-162110"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51402

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 560 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51402()
```

Лямбда AST · строки 560–560

```
560 Захват лямбды — [this]
560 Возвращает IsActionEnabled(CanExecuteSCCCheckIn())
```

<a id="sym-162111"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51502

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 562 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51502()
```

Лямбда AST · строки 562–562

```
562 Захват лямбды — [this]
562 Возвращает IsStillScanning(CanExecuteSCCCheckIn())
```

<a id="sym-162112"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51602

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 573 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51602()
```

Лямбда AST · строки 573–573

```
573 Захват лямбды — [this]
573 Возвращает IsActionEnabled(CanExecuteSCCHistory())
```

<a id="sym-162113"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51702

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 575 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51702()
```

Лямбда AST · строки 575–575

```
575 Захват лямбды — [this]
575 Возвращает IsStillScanning(CanExecuteSCCHistory())
```

<a id="sym-162114"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51802

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 587 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51802()
```

Лямбда AST · строки 587–587

```
587 Захват лямбды — [this]
587 Возвращает IsActionEnabled(CanExecuteSCCDiffAgainstDepot())
```

<a id="sym-162115"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51902

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 589 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51902()
```

Лямбда AST · строки 589–589

```
589 Захват лямбды — [this]
589 Возвращает IsStillScanning(CanExecuteSCCDiffAgainstDepot())
```

<a id="sym-162116"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51a02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 600 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51a02()
```

Лямбда AST · строки 600–600

```
600 Захват лямбды — [this]
600 Возвращает IsActionEnabled(CanExecuteSCCRevert())
```

<a id="sym-162117"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51b02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 602 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51b02()
```

Лямбда AST · строки 602–602

```
602 Захват лямбды — [this]
602 Возвращает IsStillScanning(CanExecuteSCCRevert())
```

<a id="sym-162118"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51c02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 614 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51c02()
```

Лямбда AST · строки 614–614

```
614 Захват лямбды — [this]
614 Возвращает IsActionEnabled(CanExecuteSCCRevertWritable())
```

<a id="sym-162119"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51d02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 616 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51d02()
```

Лямбда AST · строки 616–616

```
616 Захват лямбды — [this]
616 Возвращает IsStillScanning(CanExecuteSCCRevertWritable())
```

<a id="sym-162120"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51e02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 630 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51e02()
```

Лямбда AST · строки 630–630

```
630 Захват лямбды — [this]
630 Возвращает IsActionEnabled(CanExecuteSCCMerge())
```

<a id="sym-162121"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51f02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 631 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b51f02()
```

Лямбда AST · строки 631–631

```
631 Захват лямбды — [this]
631 Возвращает IsStillScanning(CanExecuteSCCMerge())
```

<a id="sym-162122"></a>

## FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b52002

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 658 · function

```
FAssetSourceControlContextMenuState::FillSourceControlSubMenu::__anon308847b52002()
```

Лямбда AST · строки 658–658

```
658 Захват лямбды — [this]
658 Возвращает IsActionEnabled(CanExecuteSCCCopyPaths())
```

<a id="sym-162123"></a>

## FAssetSourceControlContextMenuState::FillDiffAgainstSubMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 664 · function

```
void FAssetSourceControlContextMenuState::FillDiffAgainstSubMenu(UToolMenu * Menu)
```

AST · строки 664–718

```
666 Если (SelectedAssets.Num() != 1 || SelectedAssets[0].GetClass() == nullptr)
668   Завершает вызов без значения
671 Объявляет — FAssetPickerConfig AssetPickerConfig;
672 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
673 Записывает в AssetPickerConfig.InitialThumbnailSize значение EThumbnailSize::Tiny
674 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
675 Записывает в AssetPickerConfig.bAllowDragging значение false
676 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(SelectedAssets[0].GetClass()->GetClassPathName())
677 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda([this](const FAssetData& PickedAsset) { if (SelectedAssets.Num() == 1) { UObject* FirstObjectSelected = SelectedAssets[0].GetAsset(); UObject* SecondObjectSelected = PickedAsset.GetAsset(); if ((FirstObjectSelected != NULL) && (SecondObjectSelected != NULL)) { if (FirstObjectSelected == SecondObjectSelected) { FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("SourceControlDiffSameAssets", "Can't diff an asset against itself.")); } else { // Load the asset registry module FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools"); FRevisionInfo CurrentRevision; CurrentRevision.Revision = TEXT(""); // Need to dismiss context menu first or the diff window will try to attach to it FSlateApplication::Get().DismissAllMenus(); AssetToolsModule.Get().DiffAssets(FirstObjectSelected, SecondObjectSelected, CurrentRevision, CurrentRevision); } } } })
707 Объявляет — TSharedRef<SWidget> AssetPicker = SNew(SBox) .WidthOverride(300.f) .HeightOverride(300.f) [ FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get().CreateAssetPicker(AssetPickerConfig) ];
715 Объявляет — FToolMenuSection& Section = Menu->AddSection("AssetDiffAgainstPicker", LOCTEXT("AssetDiffAgainstPickerHeading", "Diff Against..."));
717 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("DiffAgainst", AssetPicker, {}))
```

<a id="sym-162124"></a>

## FAssetSourceControlContextMenuState::FillDiffAgainstSubMenu::__anon308847b52102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 678 · function

```
FAssetSourceControlContextMenuState::FillDiffAgainstSubMenu::__anon308847b52102(const FAssetData& PickedAsset)
```

Лямбда AST · строки 678–705

```
677 Захват лямбды — [this]
679 Если (SelectedAssets.Num() == 1)
681   Объявляет — UObject* FirstObjectSelected = SelectedAssets[0].GetAsset();
682   Объявляет — UObject* SecondObjectSelected = PickedAsset.GetAsset();
684   Если ((FirstObjectSelected != NULL) && (SecondObjectSelected != NULL))
686     Если (FirstObjectSelected == SecondObjectSelected)
688       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("SourceControlDiffSameAssets", "Can't diff an asset against itself."))
690     Иначе
693       Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
695       Объявляет — FRevisionInfo CurrentRevision;
696       Записывает в CurrentRevision.Revision значение TEXT("")
699       Вызывает FSlateApplication::Get().DismissAllMenus()
701       Вызывает AssetToolsModule.Get().DiffAssets(FirstObjectSelected, SecondObjectSelected, CurrentRevision, CurrentRevision)
```

<a id="sym-162125"></a>

## FAssetSourceControlContextMenuState::ExecutionCheck

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 720 · function

```
FExecuteAction FAssetSourceControlContextMenuState::ExecutionCheck(FExecuteAction && InAction,int32 TriggerCheckAtNumActions) const
```

AST · строки 720–739

```
722 Возвращает FExecuteAction::CreateSPLambda(this, [this, TriggerCheckAtNumActions, Action = MoveTemp(InAction)]() { if (SelectedAssets.Num() > TriggerCheckAtNumActions) { const FText Message = FText::Format(LOCTEXT("SCCLargeOperationWarningMessage", "You are about to perform this operation on a large amount of files ({0}), are you sure you want to continue?\n\nUnreal Editor may become unresponsive."), SelectedAssets.Num()); const EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, Message, UE::AssetSourceControlContextMenu::Private::LargeOperationTitle); if (Result != EAppReturnType::Yes) { return; } } FScopedSlowTask SlowTask(0, LOCTEXT("SCCOperationSlowTaskLabel", "Performing Revision Control Operation")); SlowTask.MakeDialogDelayed(0.25f); Action.Execute(); })
```

<a id="sym-162126"></a>

## FAssetSourceControlContextMenuState::ExecutionCheck::__anon308847b52202

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 723 · function

```
FAssetSourceControlContextMenuState::ExecutionCheck::__anon308847b52202()
```

Лямбда AST · строки 723–738

```
722 Захват лямбды — [this, TriggerCheckAtNumActions, Action = MoveTemp(InAction)]
724 Если (SelectedAssets.Num() > TriggerCheckAtNumActions)
726   Объявляет — const FText Message = FText::Format(LOCTEXT("SCCLargeOperationWarningMessage", "You are about to perform this operation on a large amount of files ({0}), are you sure you want to continue?\n\nUnreal Editor may become unresponsive."), SelectedAssets.Num());
727   Объявляет — const EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, Message, UE::AssetSourceControlContextMenu::Private::LargeOperationTitle);
729   Если (Result != EAppReturnType::Yes)
731     Завершает вызов без значения
735 Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("SCCOperationSlowTaskLabel", "Performing Revision Control Operation"));
736 Вызывает SlowTask.MakeDialogDelayed(0.25f)
737 Вызывает Action.Execute()
```

<a id="sym-162127"></a>

## FAssetSourceControlContextMenuState::ExecutionCheckSelectionOnly

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 741 · function

```
FExecuteAction FAssetSourceControlContextMenuState::ExecutionCheckSelectionOnly(FExecuteAction && InAction,int32 TriggerCheckAtNumActions) const
```

AST · строки 741–761

```
743 Возвращает FExecuteAction::CreateSPLambda(this, [this, TriggerCheckAtNumActions, Action = MoveTemp(InAction)]() { const int32 SelectionCount = SelectedFileCount + SelectedFolders.Num(); if (SelectionCount > TriggerCheckAtNumActions) { const FText Message = FText::Format(LOCTEXT("SCCLargeOperationWarningMessageSelectionOnly", "You are about to perform this operation on a large amount of files/folders ({0}), are you sure you want to continue?\n\nUnreal Editor may become unresponsive."), SelectionCount); const EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, Message, UE::AssetSourceControlContextMenu::Private::LargeOperationTitle); if (Result != EAppReturnType::Yes) { return; } } FScopedSlowTask SlowTask(0, LOCTEXT("SCCOperationSlowTaskLabel", "Performing Revision Control Operation")); SlowTask.MakeDialogDelayed(0.25f); Action.Execute(); })
```

<a id="sym-162128"></a>

## FAssetSourceControlContextMenuState::ExecutionCheckSelectionOnly::__anon308847b52302

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 744 · function

```
FAssetSourceControlContextMenuState::ExecutionCheckSelectionOnly::__anon308847b52302()
```

Лямбда AST · строки 744–760

```
743 Захват лямбды — [this, TriggerCheckAtNumActions, Action = MoveTemp(InAction)]
745 Объявляет — const int32 SelectionCount = SelectedFileCount + SelectedFolders.Num();
746 Если (SelectionCount > TriggerCheckAtNumActions)
748   Объявляет — const FText Message = FText::Format(LOCTEXT("SCCLargeOperationWarningMessageSelectionOnly", "You are about to perform this operation on a large amount of files/folders ({0}), are you sure you want to continue?\n\nUnreal Editor may become unresponsive."), SelectionCount);
749   Объявляет — const EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, Message, UE::AssetSourceControlContextMenu::Private::LargeOperationTitle);
751   Если (Result != EAppReturnType::Yes)
753     Завершает вызов без значения
757 Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("SCCOperationSlowTaskLabel", "Performing Revision Control Operation"));
758 Вызывает SlowTask.MakeDialogDelayed(0.25f)
759 Вызывает Action.Execute()
```

<a id="sym-162129"></a>

## FAssetSourceControlContextMenuState::ExecuteDiffSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 763 · function

```
void FAssetSourceControlContextMenuState::ExecuteDiffSelected() const
```

AST · строки 763–781

```
765 Если (SelectedAssets.Num() == 2)
767   Объявляет — UObject* FirstObjectSelected = SelectedAssets[0].GetAsset();
768   Объявляет — UObject* SecondObjectSelected = SelectedAssets[1].GetAsset();
770   Если ((FirstObjectSelected != NULL) && (SecondObjectSelected != NULL))
773     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
775     Объявляет — FRevisionInfo CurrentRevision;
776     Записывает в CurrentRevision.Revision значение TEXT("")
778     Вызывает AssetToolsModule.Get().DiffAssets(FirstObjectSelected, SecondObjectSelected, CurrentRevision, CurrentRevision)
```

<a id="sym-162130"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCMerge

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 783 · function

```
void FAssetSourceControlContextMenuState::ExecuteSCCMerge() const
```

AST · строки 783–800

```
785 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
787 Перебор — for (const FAssetData& AssetData : SelectedAssets)
789   Если (UObject* CurrentObject = AssetData.GetAsset())
791     Объявляет — const FString PackagePath = AssetData.PackageName.ToString();
792     Объявляет — const FString PackageName = AssetData.AssetName.ToString();
793     Объявляет — auto AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(CurrentObject->GetClass()).Pin();
794     Если (AssetTypeActions.IsValid())
796       Вызывает AssetTypeActions->Merge(CurrentObject)
```

<a id="sym-162131"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCCheckOut

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 802 · function

```
void FAssetSourceControlContextMenuState::ExecuteSCCCheckOut() const
```

AST · строки 802–807

```
804 Объявляет — TArray<FString> PackageNames;
805 Вызывает GetSelectedPackageNames(PackageNames)
806 Вызывает FEditorFileUtils::CheckoutPackages(PackageNames)
```

<a id="sym-162132"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCSyncAndCheckOut

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 809 · function

```
void FAssetSourceControlContextMenuState::ExecuteSCCSyncAndCheckOut() const
```

AST · строки 809–813

```
811 Вызывает ExecuteSCCSync()
812 Вызывает ExecuteSCCCheckOut()
```

<a id="sym-162133"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCMakeWritable

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 815 · function

```
void FAssetSourceControlContextMenuState::ExecuteSCCMakeWritable() const
```

AST · строки 815–828

```
817 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
818 Объявляет — FUncontrolledChangelistsModule& UncontrolledChangelistsModule = FUncontrolledChangelistsModule::Get();
820 Объявляет — TArray<FString> PackageNames;
821 Вызывает GetSelectedPackageNames(PackageNames)
823 Перебор — for (const FString& Package : PackageNames)
825   Вызывает PlatformFile.SetReadOnly(*SourceControlHelpers::PackageFilename(Package), false)
826   Вызывает UncontrolledChangelistsModule.OnMakeWritable(Package)
```

<a id="sym-162134"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCOpenForAdd

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 830 · function

```
void FAssetSourceControlContextMenuState::ExecuteSCCOpenForAdd() const
```

AST · строки 830–879

```
832 Объявляет — TArray<FString> PackageNames;
833 Вызывает GetSelectedPackageNames(PackageNames)
835 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
837 Объявляет — TArray<FString> PackagesToAdd;
838 Объявляет — TArray<UPackage*> PackagesToSave;
839 Перебор — for (const FString& PackageName : PackageNames)
841   Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(SourceControlHelpers::PackageFilename(PackageName), EStateCacheUsage::Use);
842   Если (SourceControlState.IsValid() && !SourceControlState->IsSourceControlled())
844     Вызывает PackagesToAdd.Add(PackageName)
847     Объявляет — FString Filename;
848     Если (!FPackageName::DoesPackageExist(PackageName, &Filename))
850       Если (UPackage* Package = FindPackage(NULL, *PackageName))
852         Вызывает PackagesToSave.Add(Package)
858 Если (PackagesToAdd.Num() > 0)
861   Если (PackagesToSave.Num() > 0)
863     Объявляет — const bool bCheckDirty = false;
864     Объявляет — const bool bPromptToSave = false;
865     Объявляет — TArray<UPackage*> FailedPackages;
866     Объявляет — const FEditorFileUtils::EPromptReturnCode Return = FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirty, bPromptToSave, &FailedPackages);
867     Если (FailedPackages.Num() > 0)
870       Перебор — for (UPackage* FailedPackage : FailedPackages)
872         Вызывает PackagesToAdd.Remove(FailedPackage->GetName())
877   Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), SourceControlHelpers::PackageFilenames(PackagesToAdd))
```

<a id="sym-162135"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCCheckIn

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 881 · function

```
void FAssetSourceControlContextMenuState::ExecuteSCCCheckIn() const
```

AST · строки 881–916

```
883 Объявляет — TArray<UPackage*> Packages;
884 Вызывает GetSelectedPackages(Packages)
887 Объявляет — const FEditorFileUtils::EPromptReturnCode UserResponse = FEditorFileUtils::PromptForCheckoutAndSave(Packages, true, true);
891 Объявляет — const bool bShouldProceed = (UserResponse == FEditorFileUtils::EPromptReturnCode::PR_Success || UserResponse == FEditorFileUtils::EPromptReturnCode::PR_Declined);
892 Если (bShouldProceed)
894   Объявляет — TArray<FString> PackageNames;
895   Вызывает GetSelectedPackageNames(PackageNames)
897   Объявляет — const bool bUseSourceControlStateCache = true;
899   Объявляет — FCheckinResultInfo ResultInfo;
900   Вызывает FSourceControlWindows::PromptForCheckin(ResultInfo, PackageNames, TArray<FString>(), TArray<FString>(), bUseSourceControlStateCache)
902   Если (ResultInfo.Result == ECommandResult::Failed)
904     Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "SCC_Checkin_Failed", "Check-in failed as a result of save failure."))
907 Иначе
911   Если (UserResponse == FEditorFileUtils::EPromptReturnCode::PR_Failure)
913     Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "SCC_Checkin_Aborted", "Check-in aborted as a result of save failure."))
```

<a id="sym-162136"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCHistory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 918 · function

```
void FAssetSourceControlContextMenuState::ExecuteSCCHistory() const
```

AST · строки 918–923

```
920 Объявляет — TArray<FString> PackageNames;
921 Вызывает GetSelectedPackageNames(PackageNames)
922 Вызывает FSourceControlWindows::DisplayRevisionHistory(SourceControlHelpers::PackageFilenames(PackageNames))
```

<a id="sym-162137"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCDiffAgainstDepot

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 925 · function

```
void FAssetSourceControlContextMenuState::ExecuteSCCDiffAgainstDepot() const
```

AST · строки 925–938

```
927 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
929 Перебор — for (const FAssetData& AssetData : SelectedAssets)
931   Если (UObject* CurrentObject = AssetData.GetAsset())
933     Объявляет — const FString PackagePath = AssetData.PackageName.ToString();
934     Объявляет — const FString PackageName = AssetData.AssetName.ToString();
935     Вызывает AssetToolsModule.Get().DiffAgainstDepot(CurrentObject, PackagePath, PackageName)
```

<a id="sym-162138"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCRevert

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 940 · function

```
void FAssetSourceControlContextMenuState::ExecuteSCCRevert() const
```

AST · строки 940–957

```
942 Объявляет — TArray<FString> PackageNames;
943 Вызывает GetSelectedPackageNames(PackageNames)
944 Объявляет — bool bReloadWorld = false;
945 Перебор — for (const FString& PackageName : PackageNames)
947   Если (UPackage* Package = FindPackage(nullptr, *PackageName))
949     Если (Package->ContainsMap())
951       Записывает в bReloadWorld значение true
952       Выходит из ближайшего цикла или switch — break;
956 Вызывает FSourceControlWindows::PromptForRevert(PackageNames, bReloadWorld)
```

<a id="sym-162139"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCRevertWritable

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 959 · function

```
void FAssetSourceControlContextMenuState::ExecuteSCCRevertWritable() const
```

AST · строки 959–1022

```
961 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
962 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
964 Объявляет — TArray<FString> PackageNames;
965 Вызывает GetSelectedPackageNames(PackageNames)
967 Объявляет — TArray<FString> PackageFileNamesToRevert;
970 Перебор — for (const FString& PackageName : PackageNames)
972   Объявляет — FString PackageFileName = SourceControlHelpers::PackageFilename(PackageName);
974   Если (!PlatformFile.IsReadOnly(*PackageFileName))
976     Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(PackageFileName, EStateCacheUsage::Use);
977     Если (SourceControlState.IsValid() && SourceControlState->IsSourceControlled() && !SourceControlState->IsCheckedOut())
979       Вызывает PackageFileNamesToRevert.Add(PackageFileName)
984 Объявляет — auto RevertOperation = [](const TArray<FString>& InFilenames) -> bool { ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider(); IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); // Get history for all files so we know the current revision to revert to { TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> UpdateOperation = ISourceControlOperation::Create<FUpdateStatus>(); UpdateOperation->SetUpdateHistory(true); SourceControlProvider.Execute(UpdateOperation, InFilenames); } // For sync files one at a time since we need to specify specific revisions on them for (const FString& PackageFileName : InFilenames) { FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(PackageFileName, EStateCacheUsage::Use); TSharedPtr<class ISourceControlRevision, ESPMode::ThreadSafe> Revision = SourceControlState->GetCurrentRevision(); if (Revision.IsValid()) { TSharedRef<FSync, ESPMode::ThreadSafe> SyncOperation = ISourceControlOperation::Create<FSync>(); SyncOperation->SetRevision(Revision->GetRevision()); SyncOperation->SetForce(true); if (SourceControlProvider.Execute(SyncOperation, PackageFileName) == ECommandResult::Succeeded) { PlatformFile.SetReadOnly(*PackageFileName, true); } } } return true; };
1017 Вызывает SourceControlHelpers::ApplyOperationAndReloadPackages(PackageFileNamesToRevert, RevertOperation)
1020 Объявляет — FUncontrolledChangelistsModule& UncontrolledChangelistsModule = FUncontrolledChangelistsModule::Get();
1021 Вызывает UncontrolledChangelistsModule.UpdateStatus()
```

<a id="sym-162140"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCRevertWritable::__anon308847b52402

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 985 · function

```
bool FAssetSourceControlContextMenuState::ExecuteSCCRevertWritable::__anon308847b52402(const TArray<FString>& InFilenames)
```

Лямбда AST · строки 985–1015

```
984 Захват лямбды — []
986 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
987 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
991 Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> UpdateOperation = ISourceControlOperation::Create<FUpdateStatus>();
992 Вызывает UpdateOperation->SetUpdateHistory(true)
993 Вызывает SourceControlProvider.Execute(UpdateOperation, InFilenames)
997 Перебор — for (const FString& PackageFileName : InFilenames)
999   Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(PackageFileName, EStateCacheUsage::Use);
1000   Объявляет — TSharedPtr<class ISourceControlRevision, ESPMode::ThreadSafe> Revision = SourceControlState->GetCurrentRevision();
1002   Если (Revision.IsValid())
1004     Объявляет — TSharedRef<FSync, ESPMode::ThreadSafe> SyncOperation = ISourceControlOperation::Create<FSync>();
1005     Вызывает SyncOperation->SetRevision(Revision->GetRevision())
1006     Вызывает SyncOperation->SetForce(true)
1007     Если (SourceControlProvider.Execute(SyncOperation, PackageFileName) == ECommandResult::Succeeded)
1009       Вызывает PlatformFile.SetReadOnly(*PackageFileName, true)
1014 Возвращает true
```

<a id="sym-162141"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCSync

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1024 · function

```
void FAssetSourceControlContextMenuState::ExecuteSCCSync() const
```

AST · строки 1024–1029

```
1026 Объявляет — TArray<FString> PackageNames;
1027 Вызывает GetSelectedPackageNames(PackageNames)
1028 Вызывает AssetViewUtils::SyncPackagesFromSourceControl(PackageNames)
```

<a id="sym-162142"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCMerge

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1031 · function

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCMerge() const
```

AST · строки 1031–1056

```
1033 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
1035 Если (bCanExecuteSCCMerge && SelectedAssets.Num() > 0)
1037   Перебор — for (const FAssetData& AssetData : SelectedAssets)
1039     Если (const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForAsset(AssetData))
1041       Если (!AssetDefinition->CanMerge())
1043         Возвращает false
1046     Иначе
1048       Возвращает false
1052   Возвращает true
1055 Возвращает false
```

<a id="sym-162143"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCRefresh

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1058 · function

```
void FAssetSourceControlContextMenuState::ExecuteSCCRefresh() const
```

AST · строки 1058–1067

```
1060 Объявляет — TArray<FString> PackageNames;
1061 Вызывает GetSelectedPackageNames(PackageNames)
1063 Объявляет — TSharedPtr<FUpdateStatus, ESPMode::ThreadSafe> Operation = ISourceControlOperation::Create<FUpdateStatus>();
1064 Вызывает Operation->SetForceUpdate(true)
1066 Вызывает ISourceControlModule::Get().GetProvider().Execute(Operation.ToSharedRef(), SourceControlHelpers::PackageFilenames(PackageNames), EConcurrency::Asynchronous)
```

<a id="sym-162144"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCCopyPaths

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1069 · function

```
void FAssetSourceControlContextMenuState::ExecuteSCCCopyPaths() const
```

AST · строки 1069–1132

```
1071 Объявляет — TArray<FString> PackageNames;
1072 Вызывает GetSelectedPackageNames(PackageNames)
1074 Объявляет — TArray<FString> PathsToConvert;
1075 Перебор — for (const FName& Folder : SelectedFolders)
1077   Вызывает PathsToConvert.Add(FPaths::ConvertRelativePathToFull(FPackageName::LongPackageNameToFilename(Folder.ToString())))
1080 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
1082 Перебор — for (const FString& PackageName : PackageNames)
1084   Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(SourceControlHelpers::PackageFilename(PackageName), EStateCacheUsage::Use);
1085   Если (SourceControlState.IsValid() && SourceControlState->IsSourceControlled())
1088     Если (!SelectedFolders.ContainsByPredicate([&PackageName](const FName& Folder) { return PackageName.StartsWith(Folder.ToString()); }))
1090       Вызывает PathsToConvert.Add(FPaths::ConvertRelativePathToFull(SourceControlState->GetFilename()))
1095 Объявляет — TSharedRef<FWhere> Operation = ISourceControlOperation::Create<FWhere>();
1097 Вызывает ISourceControlModule::Get().GetProvider().Execute(Operation, PathsToConvert, EConcurrency::Synchronous, FSourceControlOperationComplete::CreateLambda([Operation, NumFolders = SelectedFolders.Num(), &SourceControlProvider](const FSourceControlOperationRef& InOperation, ECommandResult::Type Result) { if (Result == ECommandResult::Succeeded) { TArray<const FString*> RemotePaths; RemotePaths.Reserve(Operation->GetFiles().Num()); Algo::Transform(Operation->GetFiles(), RemotePaths, [](const FWhere::FileInfo& Path) { return &Path.RemotePath; }); TArrayView<const FString*> RemotePathsView = RemotePaths; // Sort folders and files separately to keep folders first Algo::Sort(RemotePathsView.Left(NumFolders), [](const FString* Left, const FString* Right) { return Left->Compare(*Right) < 0; }); Algo::Sort(RemotePathsView.Right(RemotePaths.Num() - NumFolders), [](const FString* Left, const FString* Right) { return Left->Compare(*Right) < 0; }); FString ClipboardText; for (const FString* Path : RemotePaths) { if (ClipboardText.Len() > 0) { ClipboardText += LINE_TERMINATOR; } ClipboardText += *Path; } FPlatformApplicationMisc::ClipboardCopy(*ClipboardText); } else { // Todo: Error? } }) )
```

<a id="sym-162145"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCCopyPaths::__anon308847b52502

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1088 · function

```
FAssetSourceControlContextMenuState::ExecuteSCCCopyPaths::__anon308847b52502(const FName& Folder)
```

Лямбда AST · строки 1088–1088

```
1088 Захват лямбды — [&PackageName]
1088 Возвращает PackageName.StartsWith(Folder.ToString())
```

<a id="sym-162146"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCCopyPaths::__anon308847b52602

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1099 · function

```
FAssetSourceControlContextMenuState::ExecuteSCCCopyPaths::__anon308847b52602(const FSourceControlOperationRef& InOperation, ECommandResult::Type Result)
```

Лямбда AST · строки 1099–1130

```
1098 Захват лямбды — [Operation, NumFolders = SelectedFolders.Num(), &SourceControlProvider]
1100 Если (Result == ECommandResult::Succeeded)
1102   Объявляет — TArray<const FString*> RemotePaths;
1103   Вызывает RemotePaths.Reserve(Operation->GetFiles().Num())
1104   Вызывает Algo::Transform(Operation->GetFiles(), RemotePaths, [](const FWhere::FileInfo& Path) { return &Path.RemotePath; })
1106   Объявляет — TArrayView<const FString*> RemotePathsView = RemotePaths;
1109   Вызывает Algo::Sort(RemotePathsView.Left(NumFolders), [](const FString* Left, const FString* Right) { return Left->Compare(*Right) < 0; })
1110   Вызывает Algo::Sort(RemotePathsView.Right(RemotePaths.Num() - NumFolders), [](const FString* Left, const FString* Right) { return Left->Compare(*Right) < 0; })
1112   Объявляет — FString ClipboardText;
1114   Перебор — for (const FString* Path : RemotePaths)
1116     Если (ClipboardText.Len() > 0)
1118       Обновляет ClipboardText операцией += с LINE_TERMINATOR
1121     Обновляет ClipboardText операцией += с *Path
1124   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardText)
1126 Иначе
```

<a id="sym-162147"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCCopyPaths::__anon308847b52602::__anon308847b52702

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1104 · function

```
FAssetSourceControlContextMenuState::ExecuteSCCCopyPaths::__anon308847b52602::__anon308847b52702(const FWhere::FileInfo& Path)
```

Лямбда AST · строки 1104–1104

```
1104 Захват лямбды — []
1104 Возвращает &Path.RemotePath
```

<a id="sym-162148"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCCopyPaths::__anon308847b52602::__anon308847b52802

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1109 · function

```
FAssetSourceControlContextMenuState::ExecuteSCCCopyPaths::__anon308847b52602::__anon308847b52802(const FString* Left, const FString* Right)
```

Лямбда AST · строки 1109–1109

```
1109 Захват лямбды — []
1109 Возвращает Left->Compare(*Right) < 0
```

<a id="sym-162149"></a>

## FAssetSourceControlContextMenuState::ExecuteSCCCopyPaths::__anon308847b52602::__anon308847b52902

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1110 · function

```
FAssetSourceControlContextMenuState::ExecuteSCCCopyPaths::__anon308847b52602::__anon308847b52902(const FString* Left, const FString* Right)
```

Лямбда AST · строки 1110–1110

```
1110 Захват лямбды — []
1110 Возвращает Left->Compare(*Right) < 0
```

<a id="sym-162150"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCCheckOut

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1134 · function

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCCheckOut() const
```

AST · строки 1134–1137

```
1136 Возвращает bCanExecuteSCCCheckOut
```

<a id="sym-162151"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCSyncAndCheckOut

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1139 · function

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCSyncAndCheckOut() const
```

AST · строки 1139–1142

```
1141 Возвращает bCanExecuteSCCSyncAndCheckOut
```

<a id="sym-162152"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCMakeWritable

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1144 · function

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCMakeWritable() const
```

AST · строки 1144–1147

```
1146 Возвращает bCanExecuteSCCMakeWritable
```

<a id="sym-162153"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCOpenForAdd

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1149 · function

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCOpenForAdd() const
```

AST · строки 1149–1152

```
1151 Возвращает bCanExecuteSCCOpenForAdd
```

<a id="sym-162154"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCCheckIn

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1154 · function

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCCheckIn() const
```

AST · строки 1154–1157

```
1156 Возвращает bCanExecuteSCCCheckIn
```

<a id="sym-162155"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCHistory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1159 · function

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCHistory() const
```

AST · строки 1159–1162

```
1161 Возвращает bCanExecuteSCCHistory
```

<a id="sym-162156"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCDiffAgainstDepot

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1164 · function

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCDiffAgainstDepot() const
```

AST · строки 1164–1167

```
1166 Возвращает bCanExecuteSCCHistory
```

<a id="sym-162157"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCRevert

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1169 · function

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCRevert() const
```

AST · строки 1169–1172

```
1171 Возвращает bCanExecuteSCCRevert
```

<a id="sym-162158"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCRevertWritable

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1174 · function

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCRevertWritable() const
```

AST · строки 1174–1177

```
1176 Возвращает bCanExecuteSCCRevertWritable
```

<a id="sym-162159"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCSync

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1179 · function

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCSync() const
```

AST · строки 1179–1182

```
1181 Возвращает bCanExecuteSCCSync
```

<a id="sym-162160"></a>

## FAssetSourceControlContextMenuState::CanExecuteSCCCopyPaths

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1184 · function

```
bool FAssetSourceControlContextMenuState::CanExecuteSCCCopyPaths() const
```

AST · строки 1184–1187

```
1186 Возвращает bCanExecuteSCCCopyPaths
```

<a id="sym-162161"></a>

## FAssetSourceControlContextMenuState::CanExecuteDiffSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1189 · function

```
bool FAssetSourceControlContextMenuState::CanExecuteDiffSelected() const
```

AST · строки 1189–1201

```
1191 Объявляет — bool bCanDiffSelected = false;
1192 Если (SelectedAssets.Num() == 2 && !bContainsFolders)
1194   Объявляет — const FAssetData& FirstSelection = SelectedAssets[0];
1195   Объявляет — const FAssetData& SecondSelection = SelectedAssets[1];
1197   Записывает в bCanDiffSelected значение FirstSelection.AssetClassPath == SecondSelection.AssetClassPath
1200 Возвращает bCanDiffSelected
```

<a id="sym-162162"></a>

## FAssetSourceControlContextMenuState::AllowExecuteSCCRevertUnsaved

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1203 · function

```
bool FAssetSourceControlContextMenuState::AllowExecuteSCCRevertUnsaved() const
```

AST · строки 1203–1213

```
1205 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("SourceControl.RevertUnsaved.Enable")))
1207   Возвращает CVar->GetBool()
1209 Иначе
1211   Возвращает false
```

<a id="sym-162163"></a>

## FAssetSourceControlContextMenuState::IsActionEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1215 · function

```
bool FAssetSourceControlContextMenuState::IsActionEnabled(bool bEnabled) const
```

AST · строки 1215–1218

```
1217 Возвращает bEnabled && !IsStillScanning(bEnabled)
```

<a id="sym-162164"></a>

## FAssetSourceControlContextMenuState::IsStillScanning

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1220 · function

```
bool FAssetSourceControlContextMenuState::IsStillScanning(bool bEnabled) const
```

AST · строки 1220–1226

```
1225 Возвращает AsyncState != EAsyncState::Idle && (bContainsFolders ? !bEnabled : true)
```

<a id="sym-162165"></a>

## FAssetSourceControlContextMenuState::TrySetAsyncState

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1228 · function

```
bool FAssetSourceControlContextMenuState::TrySetAsyncState(EAsyncState FromState,EAsyncState ToState)
```

Возвращает результат AsyncState.compare_exchange_strong с аргументами FromState, ToState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1228–1231

```
1230 Возвращает AsyncState.compare_exchange_strong(FromState, ToState)
```

<a id="sym-162166"></a>

## FAssetSourceControlContextMenuState::NextAsyncState

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1233 · function

```
void FAssetSourceControlContextMenuState::NextAsyncState()
```

AST · строки 1233–1278

```
1235 Выбор ветви — switch (AsyncState)
1237   Ветка EAsyncState::None
1238     Если (TrySetAsyncState(EAsyncState::None, EAsyncState::TryCacheCanExecute))
1240       Вызывает Async(EAsyncExecution::TaskGraphMainThread, [this, This = AsShared()]() { TArray<FString> SelectedPaths; Algo::TransformIf(SelectedAssets, SelectedPaths, [](const FAssetData& AssetData) { return AssetData.IsValid(); }, [](const FAssetData& AssetData) { return SourceControlHelpers::PackageFilename(AssetData.PackageName.ToString()); }); TryCacheCanExecuteVars(SelectedPaths, &PathsWithUnknownState); NextAsyncState(); })
1252     Выходит из ближайшего цикла или switch — break;
1253   Ветка EAsyncState::TryCacheCanExecute
1254     Если (PathsWithUnknownState.Num() == 0)
1257       Вызывает TrySetAsyncState(EAsyncState::TryCacheCanExecute, EAsyncState::Idle)
1259     Иначе
1259       Если (TrySetAsyncState(EAsyncState::TryCacheCanExecute, EAsyncState::SCCUpdate))
1262         Объявляет — FSourceControlOperationRef Operation = ISourceControlOperation::Create<FUpdateStatus>();
1263         Записывает в SCCOperation значение Operation
1265         Объявляет — ECommandResult::Type Result = ISourceControlModule::Get().GetProvider().Execute(Operation, PathsWithUnknownState, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &FAssetSourceControlContextMenuState::CacheCanExecuteVarsSCCHandler));
1268         Если (Result != ECommandResult::Succeeded)
1270           Записывает в AsyncState значение EAsyncState::Error
1273     Выходит из ближайшего цикла или switch — break;
1274   Ветка EAsyncState::SCCUpdate
1275     Вызывает TrySetAsyncState(EAsyncState::SCCUpdate, EAsyncState::Idle)
1276     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-162167"></a>

## FAssetSourceControlContextMenuState::NextAsyncState::__anon308847b52a02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1241 · function

```
FAssetSourceControlContextMenuState::NextAsyncState::__anon308847b52a02()
```

Лямбда AST · строки 1241–1250

```
1240 Захват лямбды — [this, This = AsShared()]
1242 Объявляет — TArray<FString> SelectedPaths;
1243 Вызывает Algo::TransformIf(SelectedAssets, SelectedPaths, [](const FAssetData& AssetData) { return AssetData.IsValid(); }, [](const FAssetData& AssetData) { return SourceControlHelpers::PackageFilename(AssetData.PackageName.ToString()); })
1247 Вызывает TryCacheCanExecuteVars(SelectedPaths, &PathsWithUnknownState)
1249 Вызывает NextAsyncState()
```

<a id="sym-162168"></a>

## FAssetSourceControlContextMenuState::NextAsyncState::__anon308847b52a02::__anon308847b52b02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1244 · function

```
FAssetSourceControlContextMenuState::NextAsyncState::__anon308847b52a02::__anon308847b52b02(const FAssetData& AssetData)
```

Лямбда AST · строки 1244–1244

```
1244 Захват лямбды — []
1244 Возвращает AssetData.IsValid()
```

<a id="sym-162169"></a>

## FAssetSourceControlContextMenuState::NextAsyncState::__anon308847b52a02::__anon308847b52c02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1245 · function

```
FAssetSourceControlContextMenuState::NextAsyncState::__anon308847b52a02::__anon308847b52c02(const FAssetData& AssetData)
```

Лямбда AST · строки 1245–1245

```
1245 Захват лямбды — []
1245 Возвращает SourceControlHelpers::PackageFilename(AssetData.PackageName.ToString())
```

<a id="sym-162170"></a>

## FAssetSourceControlContextMenuState::CacheCanExecuteVarsSCCHandler

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1280 · function

```
void FAssetSourceControlContextMenuState::CacheCanExecuteVarsSCCHandler(const FSourceControlOperationRef & InOperation,ECommandResult::Type Result)
```

AST · строки 1280–1289

```
1282 Объявляет — EAsyncState ExpectedState = EAsyncState::SCCUpdate;
1283 Если (Result == ECommandResult::Succeeded)
1285   Вызывает TryCacheCanExecuteVars(PathsWithUnknownState, nullptr)
1288 Вызывает NextAsyncState()
```

<a id="sym-162171"></a>

## FAssetSourceControlContextMenuState::TryCacheCanExecuteVars

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1291 · function

```
void FAssetSourceControlContextMenuState::TryCacheCanExecuteVars(const TArray<FString> & InSelectedPaths,TArray<FString> * OptionalPathsWithUnknownState)
```

AST · строки 1291–1409

```
1293 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
1294 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
1296 Объявляет — const bool bUsesCheckout = SourceControlProvider.UsesCheckout();
1297 Объявляет — const bool bUsesFileRevisions = SourceControlProvider.UsesFileRevisions();
1298 Объявляет — const bool bUsesSnapshots = SourceControlProvider.UsesSnapshots();
1301 Если (AllowExecuteSCCRevertUnsaved())
1303   Перебор — for (const FString& SelectedPath : InSelectedPaths)
1305     Объявляет — FString PackageName;
1306     Если (FPackageName::TryConvertFilenameToLongPackageName(SelectedPath, PackageName))
1308       Если (UPackage* Package = FindPackage(NULL, *PackageName))
1310         Если (Package->IsDirty())
1312           Записывает в bCanExecuteSCCRevert значение true
1320 Объявляет — TArray<FSourceControlStateRef> SelectedStates;
1321 Если (SourceControlProvider.GetState(InSelectedPaths, SelectedStates, EStateCacheUsage::Use) == ECommandResult::Succeeded)
1323   Перебор — for (const FSourceControlStateRef& SourceControlState : SelectedStates)
1325     Если (AsyncState == EAsyncState::Cancelled)
1326       Завершает вызов без значения
1328     Если (SourceControlState->IsUnknown())
1330       Если (OptionalPathsWithUnknownState != nullptr)
1332         Вызывает OptionalPathsWithUnknownState->Add(SourceControlState->GetFilename())
1334       Переходит к следующей итерации — continue;
1337     Если (SourceControlState->IsConflicted())
1339       Записывает в bCanExecuteSCCMerge значение true
1342     Объявляет — bool bCanSyncCurrentItem = false;
1343     Объявляет — const bool bIsReadOnly = PlatformFile.IsReadOnly(*SourceControlState->GetFilename());
1345     Если (bUsesFileRevisions)
1347       Если (!SourceControlState->IsCurrent())
1349         Записывает в bCanExecuteSCCSync значение bCanSyncCurrentItem = true
1353     Если (!bUsesSnapshots)
1355       Если (SourceControlState->CanCheckIn())
1357         Записывает в bCanExecuteSCCCheckIn значение true
1361     Если (bUsesCheckout)
1363       Если (SourceControlState->CanCheckout())
1365         Записывает в bCanExecuteSCCCheckOut значение true
1367       Иначе
1369         Объявляет — FString CheckedOutOther;
1370         Если (!bContainsFolders && SourceControlState->IsCheckedOutOther(&CheckedOutOther))
1372           Вызывает CheckedOutUsers.Add(FString::Printf(TEXT("%s checked out by %s"), *SourceControlState->GetFilename(), *CheckedOutOther))
1374         Иначе
1374           Если (bCanSyncCurrentItem)
1376             Записывает в bCanExecuteSCCSyncAndCheckOut значение true
1380       Если (bIsReadOnly)
1382         Записывает в bCanExecuteSCCMakeWritable значение true
1385       Если (SourceControlState->IsSourceControlled() && !SourceControlState->IsCheckedOut() && !bIsReadOnly)
1387         Записывает в bCanExecuteSCCRevertWritable значение true
1391     Если (!SourceControlState->IsSourceControlled())
1393       Записывает в bCanExecuteSCCOpenForAdd значение SourceControlState->CanAdd()
1395     Иначе
1397       Записывает в bCanExecuteSCCHistory значение !SourceControlState->IsAdded()
1398       Записывает в bCanExecuteSCCCopyPaths значение true
1401     Если (SourceControlState->CanRevert())
1403       Записывает в bCanExecuteSCCRevert значение true
1408 Записывает в CheckedOutUsersText значение FText::FromString(FString::Join(CheckedOutUsers, TEXT("\n")))
```

<a id="sym-162172"></a>

## FAssetSourceControlContextMenuState::GetSelectedPackageNames

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1411 · function

```
void FAssetSourceControlContextMenuState::GetSelectedPackageNames(TArray<FString> & OutPackageNames) const
```

AST · строки 1411–1417

```
1413 Перебор — for (const FAssetData& AssetData : SelectedAssets)
1415   Вызывает OutPackageNames.Add(AssetData.PackageName.ToString())
```

<a id="sym-162173"></a>

## FAssetSourceControlContextMenuState::GetSelectedPackages

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.cpp, строка 1419 · function

```
void FAssetSourceControlContextMenuState::GetSelectedPackages(TArray<UPackage * > & OutPackages) const
```

AST · строки 1419–1428

```
1421 Перебор — for (const FAssetData& AssetData : SelectedAssets)
1423   Если (UPackage* Package = FindPackage(NULL, *AssetData.PackageName.ToString()))
1425     Вызывает OutPackages.Add(Package)
```

<a id="sym-162174"></a>

## FAssetSourceControlContextMenu::~FAssetSourceControlContextMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.h, строка 15 · prototype

```
FAssetSourceControlContextMenu::~FAssetSourceControlContextMenu()
```

[Разбор связанной реализации](symbols-0163.md#sym-162087)

<a id="sym-162175"></a>

## FAssetSourceControlContextMenu::MakeContextMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetSourceControlContextMenu.h, строка 18 · prototype

```
void FAssetSourceControlContextMenu::MakeContextMenu(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0163.md#sym-162088)

Комментарий исходника

```
Makes the context menu widget
```

<a id="sym-162176"></a>

## FPrimaryAssetIdCustomization::CustomizeHeader

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 19 · function

```
void FPrimaryAssetIdCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 19–199

```
21 Вызывает check(UAssetManager::IsInitialized())
23 Записывает в StructPropertyHandle значение InStructPropertyHandle
25 Объявляет — const FString& TypeFilterString = StructPropertyHandle->GetMetaData("AllowedTypes");
26 Если ( !TypeFilterString.IsEmpty() )
28   Объявляет — TArray<FString> CustomTypeFilterNames;
29   Вызывает TypeFilterString.ParseIntoArray(CustomTypeFilterNames, TEXT(","), true)
31   Цикл — for(auto It = CustomTypeFilterNames.CreateConstIterator(); It; ++It)
33     Объявляет — const FString& TypeName = *It;
35     Вызывает AllowedTypes.Add(*TypeName)
39 Объявляет — bool bShowThumbnail = true;
40 Если (StructPropertyHandle->HasMetaData("DisplayThumbnail"))
42   Объявляет — const FString& ShowThumbnailString = StructPropertyHandle->GetMetaData("DisplayThumbnail");
43   Записывает в bShowThumbnail значение ShowThumbnailString.Len() == 0 || ShowThumbnailString == TEXT("true")
46 Объявляет — TAttribute<bool> bAllowClear = MakeAttributeLambda([this]() -> bool { return !(StructPropertyHandle->GetMetaDataProperty()->PropertyFlags & CPF_NoClear); });
51 Записывает в AllowedClasses значение PropertyCustomizationHelpers::GetClassesFromMetadataString(StructPropertyHandle->GetMetaData("AllowedClasses"))
52 Записывает в DisallowedClasses значение PropertyCustomizationHelpers::GetClassesFromMetadataString(StructPropertyHandle->GetMetaData("DisallowedClasses"))
54 Объявляет — TSharedRef OptionsBox = SNew(SHorizontalBox) // Use Selected + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeUseSelectedButton(FSimpleDelegate::CreateSP(this, &FPrimaryAssetIdCustomization::OnUseSelected)) ] // Browse To + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeBrowseButton(FSimpleDelegate::CreateSP(this, &FPrimaryAssetIdCustomization::OnBrowseTo)) ] // Clear + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeClearButton(FSimpleDelegate::CreateSP(this, &FPrimaryAssetIdCustomization::OnClear), LOCTEXT("ClearButtonToolTipText", "Clear"), bAllowClear) ];
77 Объявляет — TSharedRef<SHorizontalBox> ValueBox = SNew(SHorizontalBox);
79 Если (bShowThumbnail)
81   Объявляет — const int32 ThumbnailSize = 64;
82   Записывает в AssetThumbnail значение MakeShareable(new FAssetThumbnail(FAssetData(), ThumbnailSize, ThumbnailSize, StructCustomizationUtils.GetThumbnailPool()))
83   Вызывает UpdateThumbnail()
86   Операция — ValueBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 4, 0) [ SNew(SOverlay) + SOverlay::Slot() .Padding(1) [ SAssignNew(ThumbnailBorder, SBorder) .Padding(0) .BorderImage(FStyleDefaults::GetNoBrush()) .OnMouseDoubleClick(this, &FPrimaryAssetIdCustomization::OnAssetThumbnailDoubleClick) [ SNew(SBox) .WidthOverride(ThumbnailSize) .HeightOverride(ThumbnailSize) [ AssetThumbnail->MakeThumbnailWidget() ] ] ] + SOverlay::Slot() [ SNew(SImage) .Image(this, &FPrimaryAssetIdCustomization::GetThumbnailBorder) .Visibility(EVisibility::SelfHitTestInvisible) ] ]
116   Объявляет — TAttribute<FText> AssetNameAttribute = MakeAttributeSP(this, &FPrimaryAssetIdCustomization::GetAssetNameText);
119   Операция — ValueBox->AddSlot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SVerticalBox) // Asset Name + SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() .Padding(FMargin(6.f, 6.f, 0.0f, 4.0f)) [ SNew(STextBlock) .Text(AssetNameAttribute) .ToolTipText(AssetNameAttribute) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) ] // PrimaryAssetIdSelector + SVerticalBox::Slot() .VAlign(VAlign_Center) .FillHeight(1.f) [ IAssetManagerEditorModule::MakePrimaryAssetIdSelector( FOnGetPrimaryAssetDisplayText::CreateSP(this, &FPrimaryAssetIdCustomization::GetDisplayText), FOnSetPrimaryAssetId::CreateSP(this, &FPrimaryAssetIdCustomization::OnIdSelected), bAllowClear.Get(), AllowedTypes, AllowedClasses, DisallowedClasses) ] // Options + SVerticalBox::Slot() .Padding(FMargin(4.f, 4.f)) .AutoHeight() .VAlign(VAlign_Bottom) [ OptionsBox ] ]
156 Иначе
159   Операция — ValueBox->AddSlot() .FillWidth(1.0f) .Padding(2.0f) .VAlign(VAlign_Center) [ IAssetManagerEditorModule::MakePrimaryAssetIdSelector( { .OnGetDisplayText = FOnGetPrimaryAssetDisplayText::CreateSP(this, &FPrimaryAssetIdCustomization::GetFormattedAssetDisplayText), .OnGetTooltipText = FOnGetPrimaryAssetDisplayText::CreateSP(this, &FPrimaryAssetIdCustomization::GetDisplayText), .OnSetId = FOnSetPrimaryAssetId::CreateSP(this, &FPrimaryAssetIdCustomization::OnIdSelected), .bAllowClear = bAllowClear.Get(), .AllowedTypes = AllowedTypes, .AllowedClasses = AllowedClasses, .DisallowedClasses = DisallowedClasses }) ]
177   Операция — ValueBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(FMargin(4.0f, 0.0f)) .AutoWidth() [ OptionsBox ]
188 Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0.0f) [ ValueBox ]
```

<a id="sym-162177"></a>

## FPrimaryAssetIdCustomization::CustomizeHeader::__anonbfaff7730102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 47 · function

```
bool FPrimaryAssetIdCustomization::CustomizeHeader::__anonbfaff7730102()
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [this]
48 Возвращает !(StructPropertyHandle->GetMetaDataProperty()->PropertyFlags & CPF_NoClear)
```

<a id="sym-162178"></a>

## FPrimaryAssetIdCustomization::GetThumbnailBorder

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 201 · function

```
const FSlateBrush * FPrimaryAssetIdCustomization::GetThumbnailBorder() const
```

AST · строки 201–207

```
203 Объявляет — static const FName HoveredBorderName("PropertyEditor.AssetThumbnailBorderHovered");
204 Объявляет — static const FName RegularBorderName("PropertyEditor.AssetThumbnailBorder");
206 Возвращает ThumbnailBorder->IsHovered() ? FAppStyle::Get().GetBrush(HoveredBorderName) : FAppStyle::Get().GetBrush(RegularBorderName)
```

<a id="sym-162179"></a>

## FPrimaryAssetIdCustomization::OnIdSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 209 · function

```
void FPrimaryAssetIdCustomization::OnIdSelected(FPrimaryAssetId AssetId)
```

AST · строки 209–217

```
211 Если (StructPropertyHandle.IsValid() && StructPropertyHandle->IsValidHandle())
213   Вызывает StructPropertyHandle->SetValueFromFormattedString(AssetId.ToString())
216 Вызывает UpdateThumbnail()
```

<a id="sym-162180"></a>

## FPrimaryAssetIdCustomization::GetAssetNameText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 219 · function

```
FText FPrimaryAssetIdCustomization::GetAssetNameText() const
```

AST · строки 219–237

```
221 Объявляет — FString StringReference;
223 Объявляет — FPrimaryAssetId PrimaryAssetId = GetCurrentPrimaryAssetId();
224 Если (PrimaryAssetId.IsValid())
226   Вызывает StructPropertyHandle->GetValueAsFormattedString(StringReference)
228   Объявляет — FAssetData AssetData;
229   Если (UAssetManager::Get().GetPrimaryAssetData(PrimaryAssetId, AssetData))
231     Записывает в StringReference значение AssetData.AssetName.ToString()
235 Возвращает FText::AsCultureInvariant(StringReference)
```

<a id="sym-162181"></a>

## FPrimaryAssetIdCustomization::GetDisplayText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 239 · function

```
FText FPrimaryAssetIdCustomization::GetDisplayText() const
```

AST · строки 239–249

```
241 Объявляет — FString StringReference;
243 Если (StructPropertyHandle.IsValid())
245   Вызывает StructPropertyHandle->GetValueAsFormattedString(StringReference)
248 Возвращает !StringReference.IsEmpty() ? FText::AsCultureInvariant(StringReference) : LOCTEXT("EmptyPlaceholderText", "None")
```

<a id="sym-162182"></a>

## FPrimaryAssetIdCustomization::GetFormattedAssetDisplayText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 251 · function

```
FText FPrimaryAssetIdCustomization::GetFormattedAssetDisplayText() const
```

AST · строки 251–261

```
253 Объявляет — FText DisplayText = GetDisplayText();
255 Возвращает DisplayText.EqualTo(LOCTEXT("EmptyPlaceholderText", "None")) ? DisplayText : FText::Format( FText::AsCultureInvariant(TEXT("{0} ( {1} )")), GetAssetNameText(), DisplayText )
```

<a id="sym-162183"></a>

## FPrimaryAssetIdCustomization::GetCurrentPrimaryAssetId

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 263 · function

```
FPrimaryAssetId FPrimaryAssetIdCustomization::GetCurrentPrimaryAssetId() const
```

AST · строки 263–276

```
265 Объявляет — FString StringReference;
266 Если (StructPropertyHandle.IsValid())
268   Вызывает StructPropertyHandle->GetValueAsFormattedString(StringReference)
270 Иначе
272   Записывает в StringReference значение FPrimaryAssetId().ToString()
275 Возвращает FPrimaryAssetId(StringReference)
```

<a id="sym-162184"></a>

## FPrimaryAssetIdCustomization::UpdateThumbnail

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 278 · function

```
void FPrimaryAssetIdCustomization::UpdateThumbnail()
```

AST · строки 278–291

```
280 Если (AssetThumbnail.IsValid())
282   Объявляет — FAssetData AssetData;
283   Объявляет — FPrimaryAssetId PrimaryAssetId = GetCurrentPrimaryAssetId();
284   Если (PrimaryAssetId.IsValid())
286     Вызывает UAssetManager::Get().GetPrimaryAssetData(PrimaryAssetId, AssetData)
289   Вызывает AssetThumbnail->SetAsset(AssetData)
```

<a id="sym-162185"></a>

## FPrimaryAssetIdCustomization::OnBrowseTo

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 293 · function

```
void FPrimaryAssetIdCustomization::OnBrowseTo()
```

AST · строки 293–307

```
295 Объявляет — FPrimaryAssetId PrimaryAssetId = GetCurrentPrimaryAssetId();
297 Если (PrimaryAssetId.IsValid())
299   Объявляет — FAssetData FoundData;
300   Если (UAssetManager::Get().GetPrimaryAssetData(PrimaryAssetId, FoundData))
302     Объявляет — TArray<FAssetData> SyncAssets;
303     Вызывает SyncAssets.Add(FoundData)
304     Вызывает GEditor->SyncBrowserToObjects(SyncAssets)
```

<a id="sym-162186"></a>

## FPrimaryAssetIdCustomization::OnUseSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 309 · function

```
void FPrimaryAssetIdCustomization::OnUseSelected()
```

AST · строки 309–323

```
311 Объявляет — TArray<FAssetData> SelectedAssets;
312 Вызывает GEditor->GetContentBrowserSelections(SelectedAssets)
314 Перебор — for (const FAssetData& AssetData : SelectedAssets)
316   Объявляет — FPrimaryAssetId PrimaryAssetId = UAssetManager::Get().GetPrimaryAssetIdForData(AssetData);
317   Если (PrimaryAssetId.IsValid())
319     Вызывает OnIdSelected(PrimaryAssetId)
320     Завершает вызов без значения
```

<a id="sym-162187"></a>

## FPrimaryAssetIdCustomization::OnOpenAssetEditor

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 325 · function

```
void FPrimaryAssetIdCustomization::OnOpenAssetEditor()
```

AST · строки 325–336

```
327 Объявляет — FAssetData AssetData;
328 Объявляет — FPrimaryAssetId PrimaryAssetId = GetCurrentPrimaryAssetId();
329 Если (PrimaryAssetId.IsValid())
331   Если (UAssetManager::Get().GetPrimaryAssetData(PrimaryAssetId, AssetData))
333     Вызывает GEditor->EditObject(AssetData.GetAsset())
```

<a id="sym-162188"></a>

## FPrimaryAssetIdCustomization::OnClear

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 338 · function

```
void FPrimaryAssetIdCustomization::OnClear()
```

AST · строки 338–341

```
340 Вызывает OnIdSelected(FPrimaryAssetId())
```

<a id="sym-162189"></a>

## FPrimaryAssetIdCustomization::OnAssetThumbnailDoubleClick

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 343 · function

```
FReply FPrimaryAssetIdCustomization::OnAssetThumbnailDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 343–347

```
345 Вызывает OnOpenAssetEditor()
346 Возвращает FReply::Handled()
```

<a id="sym-162190"></a>

## SPrimaryAssetIdGraphPin::Construct

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 349 · function

```
void SPrimaryAssetIdGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 349–352

```
351 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-162191"></a>

## SPrimaryAssetIdGraphPin::GetDefaultValueWidget

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 354 · function

```
TSharedRef<SWidget> SPrimaryAssetIdGraphPin::GetDefaultValueWidget()
```

AST · строки 354–420

```
356 Объявляет — FString DefaultString = GraphPinObj->GetDefaultAsString();
357 Записывает в CurrentId значение FPrimaryAssetId(DefaultString)
359 Объявляет — TArray<FPrimaryAssetType> AllowedTypes;
360 Если (UEdGraphNode* OwningNode = GraphPinObj->GetOwningNode())
362   Объявляет — const FString TypeFilterString = OwningNode->GetPinMetaData(GraphPinObj->GetFName(), TEXT("AllowedTypes"));
363   Если ( !TypeFilterString.IsEmpty() )
365     Объявляет — TArray<FString> CustomTypeFilterNames;
366     Вызывает TypeFilterString.ParseIntoArray(CustomTypeFilterNames, TEXT(","), true)
368     Цикл — for(auto It = CustomTypeFilterNames.CreateConstIterator(); It; ++It)
370       Объявляет — const FString& TypeName = *It;
371       Вызывает AllowedTypes.Add(*TypeName)
376 Возвращает SNew(SHorizontalBox) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) + SHorizontalBox::Slot() .AutoWidth() [ IAssetManagerEditorModule::MakePrimaryAssetIdSelector( FOnGetPrimaryAssetDisplayText::CreateSP(this, &SPrimaryAssetIdGraphPin::GetDisplayText), FOnSetPrimaryAssetId::CreateSP(this, &SPrimaryAssetIdGraphPin::OnIdSelected), true, AllowedTypes) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1, 0) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ButtonColorAndOpacity(this, &SPrimaryAssetIdGraphPin::OnGetWidgetBackground) .OnClicked(this, &SPrimaryAssetIdGraphPin::OnUseSelected) .ContentPadding(1.f) .ToolTipText(NSLOCTEXT("GraphEditor", "ObjectGraphPin_Use_Tooltip", "Use asset browser selection")) [ SNew(SImage) .ColorAndOpacity(this, &SPrimaryAssetIdGraphPin::OnGetWidgetForeground) .Image(FAppStyle::GetBrush(TEXT("Icons.CircleArrowLeft"))) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1, 0) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ButtonColorAndOpacity(this, &SPrimaryAssetIdGraphPin::OnGetWidgetBackground) .OnClicked(this, &SPrimaryAssetIdGraphPin::OnBrowseTo) .ContentPadding(0) .ToolTipText(NSLOCTEXT("GraphEditor", "ObjectGraphPin_Browse_Tooltip", "Browse")) [ SNew(SImage) .ColorAndOpacity(this, &SPrimaryAssetIdGraphPin::OnGetWidgetForeground) .Image(FAppStyle::GetBrush(TEXT("Icons.Search"))) ] ]
```

<a id="sym-162192"></a>

## SPrimaryAssetIdGraphPin::OnGetWidgetForeground

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 422 · function

```
FSlateColor SPrimaryAssetIdGraphPin::OnGetWidgetForeground() const
```

AST · строки 422–426

```
424 Объявляет — float Alpha = (IsHovered() || bOnlyShowDefaultValue) ? 1.f : 0.15f;
425 Возвращает FSlateColor(FLinearColor(1.f, 1.f, 1.f, Alpha))
```

<a id="sym-162193"></a>

## SPrimaryAssetIdGraphPin::OnGetWidgetBackground

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 428 · function

```
FSlateColor SPrimaryAssetIdGraphPin::OnGetWidgetBackground() const
```

AST · строки 428–432

```
430 Объявляет — float Alpha = (IsHovered() || bOnlyShowDefaultValue) ? 0.8f : 0.4f;
431 Возвращает FSlateColor(FLinearColor(1.f, 1.f, 1.f, Alpha))
```

<a id="sym-162194"></a>

## SPrimaryAssetIdGraphPin::OnIdSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 434 · function

```
void SPrimaryAssetIdGraphPin::OnIdSelected(FPrimaryAssetId AssetId)
```

AST · строки 434–444

```
436 Записывает в CurrentId значение AssetId
438 Если (CurrentId.ToString() != GraphPinObj->GetDefaultAsString())
440   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangePinValue", "Change Pin Value"));
441   Вызывает GraphPinObj->Modify()
442   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, CurrentId.ToString())
```

<a id="sym-162195"></a>

## SPrimaryAssetIdGraphPin::GetDisplayText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 446 · function

```
FText SPrimaryAssetIdGraphPin::GetDisplayText() const
```

AST · строки 446–449

```
448 Возвращает FText::AsCultureInvariant(CurrentId.ToString())
```

<a id="sym-162196"></a>

## SPrimaryAssetIdGraphPin::OnBrowseTo

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 451 · function

```
FReply SPrimaryAssetIdGraphPin::OnBrowseTo()
```

AST · строки 451–465

```
453 Если (CurrentId.IsValid())
455   Объявляет — FAssetData FoundData;
456   Если (UAssetManager::Get().GetPrimaryAssetData(CurrentId, FoundData))
458     Объявляет — TArray<FAssetData> SyncAssets;
459     Вызывает SyncAssets.Add(FoundData)
460     Вызывает GEditor->SyncBrowserToObjects(SyncAssets)
464 Возвращает FReply::Handled()
```

<a id="sym-162197"></a>

## SPrimaryAssetIdGraphPin::OnUseSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.cpp, строка 467 · function

```
FReply SPrimaryAssetIdGraphPin::OnUseSelected()
```

AST · строки 467–482

```
469 Объявляет — TArray<FAssetData> SelectedAssets;
470 Вызывает GEditor->GetContentBrowserSelections(SelectedAssets)
472 Перебор — for (const FAssetData& AssetData : SelectedAssets)
474   Объявляет — FPrimaryAssetId PrimaryAssetId = UAssetManager::Get().GetPrimaryAssetIdForData(AssetData);
475   Если (PrimaryAssetId.IsValid())
477     Вызывает OnIdSelected(PrimaryAssetId)
478     Возвращает FReply::Handled()
481 Возвращает FReply::Handled()
```

<a id="sym-162198"></a>

## FPrimaryAssetIdCustomization::MakeInstance

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 19 · function

```
TSharedRef<IPropertyTypeCustomization> FPrimaryAssetIdCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPrimaryAssetIdCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает MakeShareable(new FPrimaryAssetIdCustomization)
```

<a id="sym-162199"></a>

## FPrimaryAssetIdCustomization::CustomizeHeader

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 25 · prototype

```
void FPrimaryAssetIdCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0163.md#sym-162176)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-162200"></a>

## FPrimaryAssetIdCustomization::CustomizeChildren

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 26 · function

```
void FPrimaryAssetIdCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-162201"></a>

## FPrimaryAssetIdCustomization::OnIdSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 29 · prototype

```
void FPrimaryAssetIdCustomization::OnIdSelected(FPrimaryAssetId AssetId)
```

[Разбор связанной реализации](symbols-0163.md#sym-162179)

<a id="sym-162202"></a>

## FPrimaryAssetIdCustomization::OnBrowseTo

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 30 · prototype

```
void FPrimaryAssetIdCustomization::OnBrowseTo()
```

[Разбор связанной реализации](symbols-0163.md#sym-162185)

<a id="sym-162203"></a>

## FPrimaryAssetIdCustomization::OnClear

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 31 · prototype

```
void FPrimaryAssetIdCustomization::OnClear()
```

[Разбор связанной реализации](symbols-0163.md#sym-162188)

<a id="sym-162204"></a>

## FPrimaryAssetIdCustomization::OnUseSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 32 · prototype

```
void FPrimaryAssetIdCustomization::OnUseSelected()
```

[Разбор связанной реализации](symbols-0163.md#sym-162186)

<a id="sym-162205"></a>

## FPrimaryAssetIdCustomization::GetAssetNameText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 33 · prototype

```
FText FPrimaryAssetIdCustomization::GetAssetNameText() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162180)

<a id="sym-162206"></a>

## FPrimaryAssetIdCustomization::GetDisplayText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 34 · prototype

```
FText FPrimaryAssetIdCustomization::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162181)

<a id="sym-162207"></a>

## FPrimaryAssetIdCustomization::GetFormattedAssetDisplayText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 35 · prototype

```
FText FPrimaryAssetIdCustomization::GetFormattedAssetDisplayText() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162182)

<a id="sym-162208"></a>

## FPrimaryAssetIdCustomization::GetCurrentPrimaryAssetId

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 36 · prototype

```
FPrimaryAssetId FPrimaryAssetIdCustomization::GetCurrentPrimaryAssetId() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162183)

<a id="sym-162209"></a>

## FPrimaryAssetIdCustomization::UpdateThumbnail

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 37 · prototype

```
void FPrimaryAssetIdCustomization::UpdateThumbnail()
```

[Разбор связанной реализации](symbols-0163.md#sym-162184)

<a id="sym-162210"></a>

## FPrimaryAssetIdCustomization::OnOpenAssetEditor

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 38 · prototype

```
void FPrimaryAssetIdCustomization::OnOpenAssetEditor()
```

[Разбор связанной реализации](symbols-0163.md#sym-162187)

<a id="sym-162211"></a>

## FPrimaryAssetIdCustomization::GetThumbnailBorder

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 41 · prototype

```
const FSlateBrush * FPrimaryAssetIdCustomization::GetThumbnailBorder() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162178)

Комментарий исходника

```
Gets the border brush to show around the thumbnail, changes when the user hovers on it.
```

<a id="sym-162212"></a>

## FPrimaryAssetIdCustomization::OnAssetThumbnailDoubleClick

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 46 · prototype

```
FReply FPrimaryAssetIdCustomization::OnAssetThumbnailDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0163.md#sym-162189)

Комментарий исходника

```
Handle double clicking the asset thumbnail. this 'Edits' the displayed asset
```

<a id="sym-162213"></a>

## SPrimaryAssetIdGraphPin::SLATE_BEGIN_ARGS

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 71 · function

```
SPrimaryAssetIdGraphPin::SLATE_BEGIN_ARGS(SPrimaryAssetIdGraphPin)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-162214"></a>

## SPrimaryAssetIdGraphPin::SLATE_END_ARGS

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 72 · prototype

```
SPrimaryAssetIdGraphPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-162215"></a>

## SPrimaryAssetIdGraphPin::GetDefaultValueWidget

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 77 · prototype

```
TSharedRef<SWidget> SPrimaryAssetIdGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0163.md#sym-162191)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-162216"></a>

## SPrimaryAssetIdGraphPin::OnIdSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 82 · prototype

```
void SPrimaryAssetIdGraphPin::OnIdSelected(FPrimaryAssetId AssetId)
```

[Разбор связанной реализации](symbols-0163.md#sym-162194)

<a id="sym-162217"></a>

## SPrimaryAssetIdGraphPin::GetDisplayText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 83 · prototype

```
FText SPrimaryAssetIdGraphPin::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162195)

<a id="sym-162218"></a>

## SPrimaryAssetIdGraphPin::OnGetWidgetForeground

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 84 · prototype

```
FSlateColor SPrimaryAssetIdGraphPin::OnGetWidgetForeground() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162192)

<a id="sym-162219"></a>

## SPrimaryAssetIdGraphPin::OnGetWidgetBackground

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 85 · prototype

```
FSlateColor SPrimaryAssetIdGraphPin::OnGetWidgetBackground() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162193)

<a id="sym-162220"></a>

## SPrimaryAssetIdGraphPin::OnBrowseTo

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 86 · prototype

```
FReply SPrimaryAssetIdGraphPin::OnBrowseTo()
```

[Разбор связанной реализации](symbols-0163.md#sym-162196)

<a id="sym-162221"></a>

## SPrimaryAssetIdGraphPin::OnUseSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetIdCustomization.h, строка 87 · prototype

```
FReply SPrimaryAssetIdGraphPin::OnUseSelected()
```

[Разбор связанной реализации](symbols-0163.md#sym-162197)

<a id="sym-162222"></a>

## FPrimaryAssetTypeCustomization::CustomizeHeader

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetTypeCustomization.cpp, строка 13 · function

```
void FPrimaryAssetTypeCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 13–31

```
15 Вызывает check(UAssetManager::IsInitialized())
17 Записывает в StructPropertyHandle значение InStructPropertyHandle
18 Объявляет — const bool bAllowClear = !StructPropertyHandle->GetMetaDataProperty()->HasAnyPropertyFlags(CPF_NoClear);
20 Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0.0f) [ PropertyCustomizationHelpers::MakePropertyComboBox(InStructPropertyHandle, FOnGetPropertyComboBoxStrings::CreateStatic(&IAssetManagerEditorModule::GeneratePrimaryAssetTypeComboBoxStrings, bAllowClear, false)) ]
```

<a id="sym-162223"></a>

## SPrimaryAssetTypeGraphPin::Construct

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetTypeCustomization.cpp, строка 33 · function

```
void SPrimaryAssetTypeGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 33–36

```
35 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-162224"></a>

## SPrimaryAssetTypeGraphPin::GetDefaultValueWidget

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetTypeCustomization.cpp, строка 38 · function

```
TSharedRef<SWidget> SPrimaryAssetTypeGraphPin::GetDefaultValueWidget()
```

AST · строки 38–53

```
40 Объявляет — FString DefaultString = GraphPinObj->GetDefaultAsString();
41 Записывает в CurrentType значение FPrimaryAssetType(*DefaultString)
43 Возвращает SNew(SVerticalBox) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) + SVerticalBox::Slot() .AutoHeight() [ IAssetManagerEditorModule::MakePrimaryAssetTypeSelector( FOnGetPrimaryAssetDisplayText::CreateSP(this, &SPrimaryAssetTypeGraphPin::GetDisplayText), FOnSetPrimaryAssetType::CreateSP(this, &SPrimaryAssetTypeGraphPin::OnTypeSelected), true) ]
```

<a id="sym-162225"></a>

## SPrimaryAssetTypeGraphPin::OnTypeSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetTypeCustomization.cpp, строка 55 · function

```
void SPrimaryAssetTypeGraphPin::OnTypeSelected(FPrimaryAssetType AssetType)
```

AST · строки 55–65

```
57 Записывает в CurrentType значение AssetType
59 Если (CurrentType.ToString() != GraphPinObj->GetDefaultAsString())
61   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangePinValue", "Change Pin Value"));
62   Вызывает GraphPinObj->Modify()
63   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, CurrentType.ToString())
```

<a id="sym-162226"></a>

## SPrimaryAssetTypeGraphPin::GetDisplayText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetTypeCustomization.cpp, строка 67 · function

```
FText SPrimaryAssetTypeGraphPin::GetDisplayText() const
```

AST · строки 67–70

```
69 Возвращает FText::AsCultureInvariant(CurrentType.ToString())
```

<a id="sym-162227"></a>

## FPrimaryAssetTypeCustomization::MakeInstance

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetTypeCustomization.h, строка 15 · function

```
TSharedRef<IPropertyTypeCustomization> FPrimaryAssetTypeCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPrimaryAssetTypeCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает MakeShareable(new FPrimaryAssetTypeCustomization)
```

<a id="sym-162228"></a>

## FPrimaryAssetTypeCustomization::CustomizeHeader

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetTypeCustomization.h, строка 21 · prototype

```
void FPrimaryAssetTypeCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0163.md#sym-162222)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-162229"></a>

## FPrimaryAssetTypeCustomization::CustomizeChildren

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetTypeCustomization.h, строка 22 · function

```
void FPrimaryAssetTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-162230"></a>

## FPrimaryAssetTypeCustomization::GenerateComboBoxStrings

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetTypeCustomization.h, строка 30 · prototype

```
void FPrimaryAssetTypeCustomization::GenerateComboBoxStrings(TArray<TSharedPtr<FString>> & OutComboBoxStrings,TArray<TSharedPtr<class SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems)
```

Комментарий исходника

```
Creates the string list
```

<a id="sym-162231"></a>

## SPrimaryAssetTypeGraphPin::SLATE_BEGIN_ARGS

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetTypeCustomization.h, строка 38 · function

```
SPrimaryAssetTypeGraphPin::SLATE_BEGIN_ARGS(SPrimaryAssetTypeGraphPin)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-162232"></a>

## SPrimaryAssetTypeGraphPin::SLATE_END_ARGS

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetTypeCustomization.h, строка 39 · prototype

```
SPrimaryAssetTypeGraphPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-162233"></a>

## SPrimaryAssetTypeGraphPin::GetDefaultValueWidget

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetTypeCustomization.h, строка 44 · prototype

```
TSharedRef<SWidget> SPrimaryAssetTypeGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0163.md#sym-162224)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-162234"></a>

## SPrimaryAssetTypeGraphPin::OnTypeSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetTypeCustomization.h, строка 49 · prototype

```
void SPrimaryAssetTypeGraphPin::OnTypeSelected(FPrimaryAssetType AssetType)
```

[Разбор связанной реализации](symbols-0163.md#sym-162225)

<a id="sym-162235"></a>

## SPrimaryAssetTypeGraphPin::GetDisplayText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/PrimaryAssetTypeCustomization.h, строка 50 · prototype

```
FText SPrimaryAssetTypeGraphPin::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162226)

<a id="sym-162236"></a>

## UEdGraphNode_Reference::UEdGraphNode_Reference

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 30 · function

```
UEdGraphNode_Reference::UEdGraphNode_Reference(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–43

```
31 Инициализирует — : Super(ObjectInitializer)
33 Записывает в DependencyPin значение NULL
34 Записывает в ReferencerPin значение NULL
35 Записывает в bIsCollapsed значение false
36 Записывает в bIsPackage значение false
37 Записывает в bIsPrimaryAsset значение false
38 Записывает в bUsesThumbnail значение false
39 Записывает в bAllowThumbnail значение true
40 Записывает в AssetTypeColor значение FLinearColor(0.55f, 0.55f, 0.55f)
41 Записывает в bIsFiltered значение false
42 Записывает в bIsOverflow значение false
```

<a id="sym-162237"></a>

## UEdGraphNode_Reference::SetupReferenceNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 45 · function

```
void UEdGraphNode_Reference::SetupReferenceNode(const FIntPoint & NodeLoc,const TArray<FAssetIdentifier> & NewIdentifiers,const FAssetData & InAssetData,bool bInAllowThumbnail,bool bInIsADuplicate)
```

AST · строки 45–146

```
47 Вызывает check(NewIdentifiers.Num() > 0)
49 Записывает в NodePosX значение NodeLoc.X
50 Записывает в NodePosY значение NodeLoc.Y
52 Записывает в Identifiers значение NewIdentifiers
53 Объявляет — const FAssetIdentifier& First = NewIdentifiers[0];
54 Объявляет — FString MainAssetName = InAssetData.AssetName.ToString();
55 Объявляет — FText AssetTypeDisplayName;
57 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
58 Если (UClass* AssetClass = InAssetData.GetClass())
60   Записывает в AssetTypeDisplayName значение AssetClass->GetDisplayNameText()
62   Если (TSharedPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(AssetClass).Pin())
64     Записывает в AssetTypeColor значение AssetTypeActions->GetTypeColor()
67 Иначе
67   Если (InAssetData.IsValid())
69     Записывает в AssetTypeDisplayName значение FText::AsCultureInvariant(InAssetData.AssetClassPath.GetAssetName().ToString())
71 Если (InAssetData.IsValid())
73   Записывает в AssetBrush значение FSlateIcon("EditorStyle", FName(*("ClassIcon." + InAssetData.AssetClassPath.GetAssetName().ToString())))
76 Записывает в bIsCollapsed значение false
77 Записывает в bIsPackage значение true
78 Записывает в bAllowThumbnail значение bInAllowThumbnail
79 Записывает в bIsADuplicate значение bInIsADuplicate
81 Объявляет — FPrimaryAssetId PrimaryAssetID = NewIdentifiers[0].GetPrimaryAssetId();
82 Если (PrimaryAssetID.IsValid())
84   Объявляет — static const FText ManagerText = LOCTEXT("ReferenceManager", "Manager");
85   Записывает в MainAssetName значение PrimaryAssetID.PrimaryAssetType.ToString() + TEXT(":") + PrimaryAssetID.PrimaryAssetName.ToString()
86   Записывает в AssetTypeDisplayName значение ManagerText
87   Записывает в bIsPackage значение false
88   Записывает в bIsPrimaryAsset значение true
90 Иначе
90   Если (First.IsValue())
92     Записывает в MainAssetName значение First.ValueName.ToString()
93     Если (AssetTypeDisplayName.IsEmpty())
95       Объявляет — static const FName GameplayTagTypeName = "GameplayTag";
96       Если (First.ObjectName == GameplayTagTypeName)
98         Объявляет — static const FText GameplayTagText = LOCTEXT("ReferenceGameplayTag", "Gameplay Tag");
99         Записывает в AssetTypeDisplayName значение GameplayTagText
101       Иначе
103         Записывает в AssetTypeDisplayName значение FText::AsCultureInvariant(First.ObjectName.ToString())
106     Иначе
108       Записывает в AssetTypeDisplayName значение FText::FormatNamed( LOCTEXT("InAssetFmt", "In {AssetType}: {AssetName}"), TEXT("AssetType"), AssetTypeDisplayName, TEXT("AssetName"), FText::AsCultureInvariant(First.ObjectName.ToString()) )
115     Записывает в bIsPackage значение false
117   Иначе
117     Если (First.IsPackage() && !InAssetData.IsValid())
119       Объявляет — const FString PackageNameStr = Identifiers[0].PackageName.ToString();
120       Если ( PackageNameStr.StartsWith(TEXT("/Script")) )
122         Объявляет — static const FText ScriptText = LOCTEXT("ReferenceScript", "Script");
123         Записывает в MainAssetName значение PackageNameStr.RightChop(8)
124         Записывает в AssetTypeDisplayName значение ScriptText
128 Если (NewIdentifiers.Num() == 1 )
130   Объявляет — static const FName NAME_ActorLabel(TEXT("ActorLabel"));
131   Вызывает InAssetData.GetTagValue(NAME_ActorLabel, MainAssetName)
134   Объявляет — static const FTextFormat NodeTitleFmt = INVTEXT("{0}\n{1}");
135   Записывает в NodeTitle значение FText::Format(NodeTitleFmt, FText::FromString(MainAssetName), AssetTypeDisplayName)
137 Иначе
139   Объявляет — static const FTextFormat NodeTitleFmt = LOCTEXT("ReferenceNodeMultiplePackagesComment", "{0} and {1} {1}|plural(one=other,other=others)");
140   Записывает в NodeTitle значение FText::Format(NodeTitleFmt, FText::FromString(MainAssetName), NewIdentifiers.Num() - 1)
143 Вызывает CacheAssetData(InAssetData)
144 Вызывает UpdatePath()
145 Вызывает AllocateDefaultPins()
```

<a id="sym-162238"></a>

## UEdGraphNode_Reference::SetReferenceNodeCollapsed

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 148 · function

```
void UEdGraphNode_Reference::SetReferenceNodeCollapsed(const FIntPoint & NodeLoc,int32 InNumReferencesExceedingMax,const TArray<FAssetIdentifier> & NewIdentifiers)
```

AST · строки 148–164

```
150 Записывает в NodePosX значение NodeLoc.X
151 Записывает в NodePosY значение NodeLoc.Y
153 Записывает в Identifiers значение NewIdentifiers
154 Записывает в bIsCollapsed значение true
155 Записывает в bUsesThumbnail значение false
156 Записывает в bIsOverflow значение true
157 Записывает в AssetBrush значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.WarningWithColor")
159 Записывает в NodeTitle значение FText::Format( LOCTEXT("ReferenceNodeCollapsedTitle", "{0}"), FText::AsNumber(InNumReferencesExceedingMax))
161 Вызывает CacheAssetData(FAssetData())
162 Вызывает UpdatePath()
163 Вызывает AllocateDefaultPins()
```

<a id="sym-162239"></a>

## UEdGraphNode_Reference::AddReferencer

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 166 · function

```
void UEdGraphNode_Reference::AddReferencer(UEdGraphNode_Reference * ReferencerNode)
```

AST · строки 166–176

```
168 Объявляет — UEdGraphPin* ReferencerDependencyPin = ReferencerNode->GetDependencyPin();
170 Если ( ensure(ReferencerDependencyPin) )
172   Записывает в ReferencerDependencyPin->bHidden значение false
173   Записывает в ReferencerPin->bHidden значение false
174   Вызывает ReferencerPin->MakeLinkTo(ReferencerDependencyPin)
```

<a id="sym-162240"></a>

## UEdGraphNode_Reference::GetIdentifier

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 178 · function

```
FAssetIdentifier UEdGraphNode_Reference::GetIdentifier() const
```

AST · строки 178–186

```
180 Если (Identifiers.Num() > 0)
182   Возвращает Identifiers[0]
185 Возвращает FAssetIdentifier()
```

<a id="sym-162241"></a>

## UEdGraphNode_Reference::GetAllIdentifiers

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 188 · function

```
void UEdGraphNode_Reference::GetAllIdentifiers(TArray<FAssetIdentifier> & OutIdentifiers) const
```

Передаёт управление OutIdentifiers.Append с аргументами Identifiers. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает OutIdentifiers.Append(Identifiers)
```

<a id="sym-162242"></a>

## UEdGraphNode_Reference::GetAllPackageNames

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 193 · function

```
void UEdGraphNode_Reference::GetAllPackageNames(TArray<FName> & OutPackageNames) const
```

AST · строки 193–202

```
195 Перебор — for (const FAssetIdentifier& AssetId : Identifiers)
197   Если (AssetId.IsPackage())
199     Вызывает OutPackageNames.AddUnique(AssetId.PackageName)
```

<a id="sym-162243"></a>

## UEdGraphNode_Reference::GetReferenceViewerGraph

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 204 · function

```
UEdGraph_ReferenceViewer * UEdGraphNode_Reference::GetReferenceViewerGraph() const
```

AST · строки 204–207

```
206 Возвращает Cast<UEdGraph_ReferenceViewer>( GetGraph() )
```

<a id="sym-162244"></a>

## UEdGraphNode_Reference::GetNodeTitle

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 209 · function

```
FText UEdGraphNode_Reference::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 209–212

```
211 Возвращает NodeTitle
```

<a id="sym-162245"></a>

## UEdGraphNode_Reference::GetNodeTitleColor

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 214 · function

```
FLinearColor UEdGraphNode_Reference::GetNodeTitleColor() const
```

AST · строки 214–232

```
216 Если (bIsPrimaryAsset)
218   Возвращает FLinearColor(0.2f, 0.8f, 0.2f)
220 Иначе
220   Если (bIsPackage)
222     Возвращает AssetTypeColor
224   Иначе
224     Если (bIsCollapsed)
226       Возвращает FLinearColor(0.55f, 0.55f, 0.55f)
228     Иначе
230       Возвращает FLinearColor(0.0f, 0.55f, 0.62f)
```

<a id="sym-162246"></a>

## UEdGraphNode_Reference::GetTooltipText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 234 · function

```
FText UEdGraphNode_Reference::GetTooltipText() const
```

AST · строки 234–376

```
236 Если (Identifiers.IsEmpty())
238   Возвращает FText::GetEmpty()
242 Объявляет — constexpr int32 MaxReferenceNum = 15;
244 Объявляет — FString TooltipString;
246 Если (IsCollapsed())
248   Вызывает TooltipString.Append(GetNodeTitle(ENodeTitleType::FullTitle).ToString() + " collapsed nodes:\n")
251 Объявляет — const bool bIsShowingContentVersePath = GetReferenceViewerGraph()->IsShowingContentVersePath();
252 Объявляет — const bool bShowCollections = !IsCollapsed() && bIsPackage;
254 Объявляет — auto IsPackage = [](const FAssetIdentifier& AssetId) { return !AssetId.GetPrimaryAssetId().IsValid() && !AssetId.IsValue(); };
260 Объявляет — TArray<FName> PackageNames;
261 Если (bIsShowingContentVersePath)
263   Вызывает PackageNames.Reserve(FMath::Min(Identifiers.Num(), MaxReferenceNum))
265   Объявляет — int32 ReferenceCount = 0;
266   Перебор — for (const FAssetIdentifier& AssetId : Identifiers)
268     Если (IsPackage(AssetId))
270       Вызывает PackageNames.Add(AssetId.PackageName)
273     Если (++ReferenceCount > MaxReferenceNum)
276       Выходит из ближайшего цикла или switch — break;
280   Вызывает PackageNames.Sort(FNameFastLess())
281   Вызывает PackageNames.SetNum(Algo::Unique(PackageNames))
283 Иначе
283   Если (bShowCollections)
285     Вызывает PackageNames.Add(Identifiers[0].PackageName)
288 Объявляет — TMap<FName, FAssetData> Assets;
289 Вызывает UE::AssetRegistry::GetAssetForPackages(PackageNames, Assets)
292 Объявляет — int32 ReferenceCount = 0;
293 Перебор — for (const FAssetIdentifier& AssetId : Identifiers)
295   Если (!TooltipString.IsEmpty())
297     Вызывает TooltipString.Append(TEXT("\n"))
300   Объявляет — UE::Core::FVersePath VersePath;
302   Если (bIsShowingContentVersePath && IsPackage(AssetId))
304     Если (const FAssetData* AssetData = Assets.Find(AssetId.PackageName))
306       Записывает в VersePath значение AssetData->GetVersePath()
310   Если (VersePath.IsValid())
312     Вызывает TooltipString.Append(VersePath.ToString())
314   Иначе
316     Вызывает TooltipString.Append(AssetId.ToString())
320   Если (++ReferenceCount > MaxReferenceNum)
322     Вызывает TooltipString.Append(TEXT("\n..."))
323     Выходит из ближайшего цикла или switch — break;
328 Если (bShowCollections)
330   Объявляет — const FAssetIdentifier& AssetId = Identifiers[0];
333   Если (const FAssetData* AssetData = Assets.Find(AssetId.PackageName))
335     Объявляет — ICollectionManager& CollectionManager = FCollectionManagerModule::GetModule().Get();
337     Объявляет — TArray<TSharedPtr<ICollectionContainer>> CollectionContainers;
338     Вызывает CollectionManager.GetVisibleCollectionContainers(CollectionContainers)
340     Объявляет — TArray<FCollectionNameType> ObjectCollections;
341     Перебор — for (const TSharedPtr<ICollectionContainer>& CollectionContainer : CollectionContainers)
343       Вызывает ObjectCollections.Reset()
344       Вызывает CollectionContainer->GetCollectionsContainingObject(AssetData->ToSoftObjectPath(), ObjectCollections)
346       Если (!ObjectCollections.IsEmpty())
348         Вызывает Algo::Sort(ObjectCollections, [](const FCollectionNameType& A, const FCollectionNameType& B) { return A.Name.LexicalLess(B.Name); })
352         Объявляет — const int32 EndIndex = Algo::Unique(ObjectCollections, [](const FCollectionNameType& A, const FCollectionNameType& B) { return A.Name == B.Name; });
356         Вызывает ObjectCollections.RemoveAt(EndIndex, ObjectCollections.Num() - EndIndex, EAllowShrinking::No)
358         Вызывает TooltipString.Append(TEXT("\n\n"))
359         Вызывает TooltipString.Append(CollectionContainer->GetCollectionSource()->GetTitle().ToString())
360         Вызывает TooltipString.Append(TEXT(":"))
361         Цикл — for (int32 i = 0; i < ObjectCollections.Num(); i++)
363           Если (i > 0)
365             Вызывает TooltipString.Append(TEXT(","))
368           Вызывает TooltipString.Append(TEXT(" ") + ObjectCollections[i].Name.ToString())
375 Возвращает FText::FromString(MoveTemp(TooltipString))
```

<a id="sym-162247"></a>

## UEdGraphNode_Reference::GetTooltipText::__anone6c000e80102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 255 · function

```
UEdGraphNode_Reference::GetTooltipText::__anone6c000e80102(const FAssetIdentifier& AssetId)
```

Лямбда AST · строки 255–257

```
254 Захват лямбды — []
256 Возвращает !AssetId.GetPrimaryAssetId().IsValid() && !AssetId.IsValue()
```

<a id="sym-162248"></a>

## UEdGraphNode_Reference::GetTooltipText::__anone6c000e80202

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 349 · function

```
UEdGraphNode_Reference::GetTooltipText::__anone6c000e80202(const FCollectionNameType& A, const FCollectionNameType& B)
```

Лямбда AST · строки 349–351

```
348 Захват лямбды — []
350 Возвращает A.Name.LexicalLess(B.Name)
```

<a id="sym-162249"></a>

## UEdGraphNode_Reference::GetTooltipText::__anone6c000e80302

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 353 · function

```
UEdGraphNode_Reference::GetTooltipText::__anone6c000e80302(const FCollectionNameType& A, const FCollectionNameType& B)
```

Лямбда AST · строки 353–355

```
352 Захват лямбды — []
354 Возвращает A.Name == B.Name
```

<a id="sym-162250"></a>

## UEdGraphNode_Reference::GetIconAndTint

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 378 · function

```
FSlateIcon UEdGraphNode_Reference::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 378–382

```
380 Записывает в OutColor значение bIsOverflow ? FLinearColor::White : AssetTypeColor
381 Возвращает AssetBrush
```

<a id="sym-162251"></a>

## UEdGraphNode_Reference::AllocateDefaultPins

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 384 · function

```
void UEdGraphNode_Reference::AllocateDefaultPins()
```

AST · строки 384–394

```
386 Записывает в ReferencerPin значение CreatePin( EEdGraphPinDirection::EGPD_Input, NAME_None, NAME_None)
387 Записывает в DependencyPin значение CreatePin( EEdGraphPinDirection::EGPD_Output, NAME_None, NAME_None)
389 Записывает в ReferencerPin->bHidden значение true
390 Объявляет — FName PassiveName = ::GetName(EDependencyPinCategory::LinkEndPassive);
391 Записывает в ReferencerPin->PinType.PinCategory значение PassiveName
392 Записывает в DependencyPin->bHidden значение true
393 Записывает в DependencyPin->PinType.PinCategory значение PassiveName
```

<a id="sym-162252"></a>

## UEdGraphNode_Reference::GetJumpTargetForDoubleClick

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 396 · function

```
UObject * UEdGraphNode_Reference::GetJumpTargetForDoubleClick() const
```

AST · строки 396–404

```
398 Если (Identifiers.Num() > 0 )
400   Вызывает GetReferenceViewerGraph()->SetGraphRoot(Identifiers, FIntPoint(NodePosX, NodePosY))
401   Вызывает GetReferenceViewerGraph()->RebuildGraph()
403 Возвращает NULL
```

<a id="sym-162253"></a>

## UEdGraphNode_Reference::GetDependencyPin

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 406 · function

```
UEdGraphPin * UEdGraphNode_Reference::GetDependencyPin()
```

AST · строки 406–409

```
408 Возвращает DependencyPin
```

<a id="sym-162254"></a>

## UEdGraphNode_Reference::GetReferencerPin

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 411 · function

```
UEdGraphPin * UEdGraphNode_Reference::GetReferencerPin()
```

AST · строки 411–414

```
413 Возвращает ReferencerPin
```

<a id="sym-162255"></a>

## UEdGraphNode_Reference::UpdatePath

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 416 · function

```
void UEdGraphNode_Reference::UpdatePath()
```

AST · строки 416–440

```
418 Если (!IsCollapsed() && Identifiers.Num() == 1)
420   Объявляет — UE::Core::FVersePath VersePath;
422   Если (bIsPackage && CachedAssetData.IsValid() && GetReferenceViewerGraph()->IsShowingContentVersePath())
424     Записывает в VersePath значение CachedAssetData.GetVersePath()
427   Если (VersePath.IsValid())
429     Записывает в NodeComment значение MoveTemp(VersePath).ToString()
431   Иначе
433     Записывает в NodeComment значение Identifiers[0].PackageName.ToString()
436 Иначе
438   Вызывает NodeComment.Reset()
```

<a id="sym-162256"></a>

## UEdGraphNode_Reference::CacheAssetData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 442 · function

```
void UEdGraphNode_Reference::CacheAssetData(const FAssetData & AssetData)
```

AST · строки 442–482

```
444 Если ( AssetData.IsValid() && IsPackage() )
446   Записывает в bUsesThumbnail значение true
447   Записывает в CachedAssetData значение AssetData
449 Иначе
451   Записывает в CachedAssetData значение FAssetData()
452   Записывает в bUsesThumbnail значение false
454   Если (Identifiers.Num() == 1 )
456     Объявляет — const FString PackageNameStr = Identifiers[0].PackageName.ToString();
457     Если ( FPackageName::IsValidLongPackageName(PackageNameStr, true) )
459       Если ( PackageNameStr.StartsWith(TEXT("/Script")) )
462         Записывает в CachedAssetData.AssetClassPath значение FTopLevelAssetPath(TEXT("/EdGraphNode_Reference"), TEXT("Code"))
464       Иначе
466         Объявляет — const FString PotentiallyMapFilename = FPackageName::LongPackageNameToFilename(PackageNameStr, FPackageName::GetMapPackageExtension());
467         Объявляет — const bool bIsMapPackage = FPlatformFileManager::Get().GetPlatformFile().FileExists(*PotentiallyMapFilename);
468         Если ( bIsMapPackage )
471           Записывает в CachedAssetData.AssetClassPath значение TEXT("/Script/Engine.World")
476   Иначе
478     Записывает в CachedAssetData.AssetClassPath значение FTopLevelAssetPath(TEXT("/EdGraphNode_Reference"), TEXT("Multiple Nodes"))
```

<a id="sym-162257"></a>

## UEdGraphNode_Reference::GetAssetData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 484 · function

```
const FAssetData & UEdGraphNode_Reference::GetAssetData() const
```

Границы Ctags · строки 484–487

```
486 Возвращает CachedAssetData
```

<a id="sym-162258"></a>

## UEdGraphNode_Reference::AllowsThumbnail

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 489 · function

```
bool UEdGraphNode_Reference::AllowsThumbnail() const
```

AST · строки 489–492

```
491 Возвращает bAllowThumbnail
```

<a id="sym-162259"></a>

## UEdGraphNode_Reference::UsesThumbnail

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 494 · function

```
bool UEdGraphNode_Reference::UsesThumbnail() const
```

AST · строки 494–497

```
496 Возвращает bUsesThumbnail
```

<a id="sym-162260"></a>

## UEdGraphNode_Reference::IsPackage

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 499 · function

```
bool UEdGraphNode_Reference::IsPackage() const
```

AST · строки 499–502

```
501 Возвращает bIsPackage
```

<a id="sym-162261"></a>

## UEdGraphNode_Reference::IsCollapsed

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 504 · function

```
bool UEdGraphNode_Reference::IsCollapsed() const
```

AST · строки 504–507

```
506 Возвращает bIsCollapsed
```

<a id="sym-162262"></a>

## UEdGraphNode_Reference::SetIsFiltered

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 509 · function

```
void UEdGraphNode_Reference::SetIsFiltered(bool bInFiltered)
```

Выполняет присваивание bIsFiltered из bInFiltered. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 509–512

```
511 Записывает в bIsFiltered значение bInFiltered
```

<a id="sym-162263"></a>

## UEdGraphNode_Reference::GetIsFiltered

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_Reference.cpp, строка 514 · function

```
bool UEdGraphNode_Reference::GetIsFiltered() const
```

AST · строки 514–517

```
516 Возвращает bIsFiltered
```

<a id="sym-162264"></a>

## FReferencingPropertyDescription::MakeSharedPropertyDescription

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_ReferencedProperties.cpp, строка 9 · function

```
TSharedRef<FReferencingPropertyDescription> FReferencingPropertyDescription::MakeSharedPropertyDescription(const FReferencingPropertyDescription & InPropertyDescription)
```

AST · строки 9–14

```
13 Возвращает MakeShared<FReferencingPropertyDescription>(InPropertyDescription)
```

<a id="sym-162265"></a>

## FReferencingPropertyDescription::GetTypeAsString

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_ReferencedProperties.cpp, строка 16 · function

```
FString FReferencingPropertyDescription::GetTypeAsString() const
```

AST · строки 16–38

```
18 Объявляет — FString TypeString = "";
20 Выбор ветви — switch (Type)
22   Ветка EAssetReferenceType::Property
23     Записывает в TypeString значение TEXT("Property Type")
24     Выходит из ближайшего цикла или switch — break;
25   Ветка EAssetReferenceType::Component
26     Записывает в TypeString значение TEXT("Component Type")
27     Выходит из ближайшего цикла или switch — break;
28   Ветка EAssetReferenceType::Value
29     Записывает в TypeString значение TEXT("Property Value")
30     Выходит из ближайшего цикла или switch — break;
31   Ветка EAssetReferenceType::None
32     Записывает в TypeString значение TEXT("")
33     Выходит из ближайшего цикла или switch — break;
34   Ветка default
34     Операция — ;
37 Возвращает TypeString
```

<a id="sym-162266"></a>

## UEdGraphNode_ReferencedProperties::GetReferencingObject

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_ReferencedProperties.cpp, строка 40 · function

```
UObject * UEdGraphNode_ReferencedProperties::GetReferencingObject() const
```

AST · строки 40–48

```
42 Если (ReferencingNode)
44   Возвращает ReferencingNode->GetAssetData().GetAsset()
47 Возвращает nullptr
```

<a id="sym-162267"></a>

## UEdGraphNode_ReferencedProperties::GetReferencedObject

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_ReferencedProperties.cpp, строка 50 · function

```
UObject * UEdGraphNode_ReferencedProperties::GetReferencedObject() const
```

AST · строки 50–58

```
52 Если (ReferencedNode)
54   Возвращает ReferencedNode->GetAssetData().GetAsset()
57 Возвращает nullptr
```

<a id="sym-162268"></a>

## UEdGraphNode_ReferencedProperties::SetupReferencedPropertiesNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_ReferencedProperties.cpp, строка 60 · function

```
void UEdGraphNode_ReferencedProperties::SetupReferencedPropertiesNode(const TArray<FReferencingPropertyDescription> & InPropertiesDescription,const TObjectPtr<UEdGraphNode_Reference> & InReferencingNode,const TObjectPtr<UEdGraphNode_Reference> & InReferencedNode)
```

AST · строки 60–78

```
63 Вызывает ReferencedPropertyDescription.Empty()
64 Перебор — for (const FReferencingPropertyDescription& PropertyDescription : InPropertiesDescription)
66   Вызывает ReferencedPropertyDescription.Add(FReferencingPropertyDescription::MakeSharedPropertyDescription(PropertyDescription))
69 Записывает в ReferencingNode значение InReferencingNode
70 Записывает в ReferencedNode значение InReferencedNode
72 Если (OnPropertiesDescriptionUpdated().IsBound())
74   Вызывает OnPropertiesDescriptionUpdated().Broadcast()
77 Вызывает RefreshLocation()
```

<a id="sym-162269"></a>

## UEdGraphNode_ReferencedProperties::RefreshLocation

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraphNode_ReferencedProperties.cpp, строка 80 · function

```
void UEdGraphNode_ReferencedProperties::RefreshLocation(const FVector2f & InNodeSize)
```

AST · строки 80–104

```
82 Если (!ReferencedNode || !ReferencingNode)
84   Завершает вызов без значения
87 Объявляет — int32 NodeX = (ReferencedNode->NodePosX + ReferencingNode->NodePosX) * 0.5f;
88 Объявляет — int32 NodeY = (ReferencedNode->NodePosY + ReferencingNode->NodePosY) * 0.5f;
90 Если (const UReferenceViewerSettings* Settings = GetDefault<UReferenceViewerSettings>())
92   Объявляет — int32 NodeSizeY = Settings->IsCompactMode() ? 100 : 200;
93   Обновляет NodeSizeY операцией += с Settings->IsShowPath() ? 40 : 0
94   Обновляет NodeY операцией += с NodeSizeY * 0.5f
97 Обновляет NodeX операцией -= с (InNodeSize.X - 128) * 0.5f
98 Обновляет NodeY операцией -= с InNodeSize.Y * 0.5f
100 Записывает в NodePosX значение NodeX
101 Записывает в NodePosY значение NodeY
```

<a id="sym-162270"></a>

## FReferenceNodeInfo::FReferenceNodeInfo

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 27 · function

```
FReferenceNodeInfo::FReferenceNodeInfo(const FAssetIdentifier & InAssetId,bool InbReferencers)
```

AST · строки 27–35

```
28 Инициализирует — : AssetId(InAssetId) , bReferencers(InbReferencers) , bIsRedirector(false) , OverflowCount(0) , bExpandAllChildren(false) , ChildProvisionSize(0) , PassedFilters(true)
35 Пустое тело функции.
```

<a id="sym-162271"></a>

## FReferenceNodeInfo::IsFirstParent

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 37 · function

```
bool FReferenceNodeInfo::IsFirstParent(const FAssetIdentifier & InParentId) const
```

AST · строки 37–40

```
39 Возвращает Parents.IsEmpty() || Parents[0] == InParentId
```

<a id="sym-162272"></a>

## FReferenceNodeInfo::IsRedirector

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 42 · function

```
bool FReferenceNodeInfo::IsRedirector() const
```

AST · строки 42–45

```
44 Возвращает bIsRedirector
```

<a id="sym-162273"></a>

## FReferenceNodeInfo::IsADuplicate

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 47 · function

```
bool FReferenceNodeInfo::IsADuplicate() const
```

AST · строки 47–50

```
49 Возвращает Parents.Num() > 1
```

<a id="sym-162274"></a>

## FReferenceNodeInfo::ProvisionSize

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 52 · function

```
int32 FReferenceNodeInfo::ProvisionSize(const FAssetIdentifier & InParentId) const
```

AST · строки 52–55

```
54 Возвращает IsFirstParent(InParentId) ? ChildProvisionSize : 1
```

<a id="sym-162275"></a>

## UEdGraph_ReferenceViewer::UEdGraph_ReferenceViewer

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 57 · function

```
UEdGraph_ReferenceViewer::UEdGraph_ReferenceViewer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 57–67

```
58 Инициализирует — : Super(ObjectInitializer) , bShowingContentVersePath(false)
61 Если (!IsTemplate())
63   Записывает в AssetThumbnailPool значение MakeShareable( new FAssetThumbnailPool(1024) )
66 Записывает в Settings значение GetMutableDefault<UReferenceViewerSettings>()
```

<a id="sym-162276"></a>

## UEdGraph_ReferenceViewer::BeginDestroy

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 69 · function

```
void UEdGraph_ReferenceViewer::BeginDestroy()
```

AST · строки 69–74

```
71 Вызывает AssetThumbnailPool.Reset()
73 Вызывает Super::BeginDestroy()
```

<a id="sym-162277"></a>

## UEdGraph_ReferenceViewer::SetGraphRoot

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 76 · function

```
void UEdGraph_ReferenceViewer::SetGraphRoot(const TArray<FAssetIdentifier> & GraphRootIdentifiers,const FIntPoint & GraphRootOrigin)
```

AST · строки 76–94

```
78 Записывает в CurrentGraphRootIdentifiers значение GraphRootIdentifiers
79 Записывает в CurrentGraphRootOrigin значение GraphRootOrigin
82 Перебор — for (const FAssetIdentifier& AssetId : GraphRootIdentifiers)
84   Если (AssetId.IsValue())
86     Вызывает Settings->SetShowSearchableNames(true)
88   Иначе
88     Если (AssetId.GetPrimaryAssetId().IsValid())
90       Вызывает UAssetManager::Get().UpdateManagementDatabase()
91       Вызывает Settings->SetShowManagementReferencesEnabled(true)
```

<a id="sym-162278"></a>

## UEdGraph_ReferenceViewer::GetCurrentGraphRootIdentifiers

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 96 · function

```
const TArray<FAssetIdentifier> & UEdGraph_ReferenceViewer::GetCurrentGraphRootIdentifiers() const
```

Границы Ctags · строки 96–99

```
98 Возвращает CurrentGraphRootIdentifiers
```

<a id="sym-162279"></a>

## UEdGraph_ReferenceViewer::GetReferenceViewer

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 101 · function

```
TWeakPtr<SReferenceViewer> UEdGraph_ReferenceViewer::GetReferenceViewer() const
```

AST · строки 101–104

```
103 Возвращает ReferenceViewer
```

<a id="sym-162280"></a>

## UEdGraph_ReferenceViewer::SetReferenceViewer

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 106 · function

```
void UEdGraph_ReferenceViewer::SetReferenceViewer(TSharedPtr<SReferenceViewer> InViewer)
```

Выполняет присваивание ReferenceViewer из InViewer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–109

```
108 Записывает в ReferenceViewer значение InViewer
```

<a id="sym-162281"></a>

## UEdGraph_ReferenceViewer::GetSelectedAssetsForMenuExtender

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 111 · function

```
bool UEdGraph_ReferenceViewer::GetSelectedAssetsForMenuExtender(const class UEdGraphNode * Node,TArray<FAssetIdentifier> & SelectedAssets) const
```

AST · строки 111–136

```
113 Если (!ReferenceViewer.IsValid())
115   Возвращает false
117 Объявляет — TSharedPtr<SGraphEditor> GraphEditor = ReferenceViewer.Pin()->GetGraphEditor();
119 Если (!GraphEditor.IsValid())
121   Возвращает false
124 Объявляет — TSet<UObject*> SelectedNodes = GraphEditor->GetSelectedNodes();
125 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(SelectedNodes); It; ++It)
127   Если (UEdGraphNode_Reference* ReferenceNode = Cast<UEdGraphNode_Reference>(*It))
129     Если (!ReferenceNode->IsCollapsed())
131       Вызывает SelectedAssets.Add(ReferenceNode->GetIdentifier())
135 Возвращает true
```

<a id="sym-162282"></a>

## UEdGraph_ReferenceViewer::RebuildGraph

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 138 · function

```
UEdGraphNode_Reference * UEdGraph_ReferenceViewer::RebuildGraph()
```

AST · строки 138–153

```
140 Вызывает RemoveAllNodes()
141 Объявляет — UEdGraphNode_Reference* NewRootNode = nullptr;
143 Если (Settings->GetFindPathEnabled())
145   Записывает в NewRootNode значение FindPath(CurrentGraphRootIdentifiers[0], TargetIdentifier)
147 Иначе
149   Записывает в NewRootNode значение ConstructNodes(CurrentGraphRootIdentifiers, CurrentGraphRootOrigin)
152 Возвращает NewRootNode
```

<a id="sym-162283"></a>

## UEdGraph_ReferenceViewer::SetShowingContentVersePath

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 155 · function

```
void UEdGraph_ReferenceViewer::SetShowingContentVersePath(bool bInShowingContentVersePath)
```

AST · строки 155–163

```
157 Если (bShowingContentVersePath != bInShowingContentVersePath)
159   Записывает в bShowingContentVersePath значение bInShowingContentVersePath
161   Вызывает UpdatePaths()
```

<a id="sym-162284"></a>

## UEdGraph_ReferenceViewer::UpdatePaths

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 165 · function

```
void UEdGraph_ReferenceViewer::UpdatePaths()
```

AST · строки 165–174

```
167 Перебор — for (const TObjectPtr<UEdGraphNode>& Node : Nodes)
169   Если (UEdGraphNode_Reference* ReferenceNode = Cast<UEdGraphNode_Reference>(Node))
171     Вызывает ReferenceNode->UpdatePath()
```

<a id="sym-162285"></a>

## UEdGraph_ReferenceViewer::SetIsAssetIdentifierPassingSearchFilterCallback

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 176 · function

```
void UEdGraph_ReferenceViewer::SetIsAssetIdentifierPassingSearchFilterCallback(const TOptional<FIsAssetIdentifierPassingSearchFilterCallback> & InIsAssetIdentifierPassingSearchFilterCallback)
```

AST · строки 176–189

```
178 Если (InIsAssetIdentifierPassingSearchFilterCallback.IsSet())
180   Записывает в DoesAssetPassSearchFilterCallback значение [IsAssetIdentifierPassingSearchFilterCallback = InIsAssetIdentifierPassingSearchFilterCallback.GetValue()](const FAssetIdentifier& InAssetIdentifier, const FAssetData& InAssetData) { return IsAssetIdentifierPassingSearchFilterCallback(InAssetIdentifier); }
185 Иначе
187   Вызывает DoesAssetPassSearchFilterCallback.Reset()
```

<a id="sym-162286"></a>

## UEdGraph_ReferenceViewer::SetIsAssetIdentifierPassingSearchFilterCallback::__anone35f60940102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 181 · function

```
UEdGraph_ReferenceViewer::SetIsAssetIdentifierPassingSearchFilterCallback::__anone35f60940102(const FAssetIdentifier& InAssetIdentifier, const FAssetData& InAssetData)
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [IsAssetIdentifierPassingSearchFilterCallback = InIsAssetIdentifierPassingSearchFilterCallback.GetValue()]
182 Возвращает IsAssetIdentifierPassingSearchFilterCallback(InAssetIdentifier)
```

<a id="sym-162287"></a>

## UEdGraph_ReferenceViewer::GetCurrentCollectionFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 191 · function

```
FName UEdGraph_ReferenceViewer::GetCurrentCollectionFilter() const
```

AST · строки 191–194

```
193 Возвращает CurrentCollectionFilterName
```

<a id="sym-162288"></a>

## UEdGraph_ReferenceViewer::GetCurrentCollectionFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 196 · function

```
void UEdGraph_ReferenceViewer::GetCurrentCollectionFilter(ICollectionContainer * & OutCollectionContainer,FName & OutCollectionName) const
```

AST · строки 196–200

```
198 Записывает в OutCollectionContainer значение CurrentCollectionFilterContainer.Get()
199 Записывает в OutCollectionName значение CurrentCollectionFilterName
```

<a id="sym-162289"></a>

## UEdGraph_ReferenceViewer::SetCurrentCollectionFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 202 · function

```
void UEdGraph_ReferenceViewer::SetCurrentCollectionFilter(FName NewFilter)
```

AST · строки 202–205

```
204 Вызывает SetCurrentCollectionFilter(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), NewFilter)
```

<a id="sym-162290"></a>

## UEdGraph_ReferenceViewer::SetCurrentCollectionFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 207 · function

```
void UEdGraph_ReferenceViewer::SetCurrentCollectionFilter(const TSharedPtr<ICollectionContainer> & CollectionContainer,FName CollectionName)
```

AST · строки 207–211

```
209 Записывает в CurrentCollectionFilterContainer значение CollectionContainer
210 Записывает в CurrentCollectionFilterName значение CollectionName
```

<a id="sym-162291"></a>

## UEdGraph_ReferenceViewer::GetCurrentPluginFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 213 · function

```
TArray<FName> UEdGraph_ReferenceViewer::GetCurrentPluginFilter() const
```

AST · строки 213–216

```
215 Возвращает CurrentPluginFilter
```

<a id="sym-162292"></a>

## UEdGraph_ReferenceViewer::SetCurrentPluginFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 218 · function

```
void UEdGraph_ReferenceViewer::SetCurrentPluginFilter(TArray<FName> NewFilter)
```

Выполняет присваивание CurrentPluginFilter из NewFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 218–221

```
220 Записывает в CurrentPluginFilter значение NewFilter
```

<a id="sym-162293"></a>

## UEdGraph_ReferenceViewer::GetEncounteredPluginsAmongNodes

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 223 · function

```
TArray<FName> UEdGraph_ReferenceViewer::GetEncounteredPluginsAmongNodes() const
```

AST · строки 223–226

```
225 Возвращает EncounteredPluginsAmongNodes
```

<a id="sym-162294"></a>

## UEdGraph_ReferenceViewer::SetCurrentFilterCollection

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 229 · function

```
void UEdGraph_ReferenceViewer::SetCurrentFilterCollection(TSharedPtr<TFilterCollection<FReferenceNodeInfo &>> InFilterCollection)
```

Выполняет присваивание FilterCollection из InFilterCollection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–232

```
231 Записывает в FilterCollection значение InFilterCollection
```

<a id="sym-162295"></a>

## UEdGraph_ReferenceViewer::GetReferenceSearchFlags

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 234 · function

```
FAssetManagerDependencyQuery UEdGraph_ReferenceViewer::GetReferenceSearchFlags(bool bHardOnly) const
```

AST · строки 234–266

```
236 Объявляет — using namespace UE::AssetRegistry;
237 Объявляет — FAssetManagerDependencyQuery Query;
238 Записывает в Query.Categories значение EDependencyCategory::None
239 Записывает в Query.Flags значение EDependencyQuery::NoRequirements
241 Объявляет — bool bLocalIsShowSoftReferences = Settings->IsShowSoftReferences() && !bHardOnly;
242 Если (bLocalIsShowSoftReferences || Settings->IsShowHardReferences())
244   Обновляет Query.Categories операцией |= с EDependencyCategory::Package
245   Обновляет Query.Flags операцией |= с bLocalIsShowSoftReferences ? EDependencyQuery::NoRequirements : EDependencyQuery::Hard
246   Обновляет Query.Flags операцией |= с Settings->IsShowHardReferences() ? EDependencyQuery::NoRequirements : EDependencyQuery::Soft
247   Выбор ветви — switch (Settings->GetEditorOnlyReferenceFilterType())
249     Ветка EEditorOnlyReferenceFilterType::Game
249       Обновляет Query.Flags операцией |= с EDependencyQuery::Game
249       Выходит из ближайшего цикла или switch — break;
250     Ветка EEditorOnlyReferenceFilterType::Propagation
250       Обновляет Query.Flags операцией |= с EDependencyQuery::Propagation
250       Выходит из ближайшего цикла или switch — break;
251     Ветка EEditorOnlyReferenceFilterType::EditorOnly
251       Операция — [[fallthrough]];
252     Ветка default
252       Операция — ;
252       Выходит из ближайшего цикла или switch — break;
255 Если (Settings->IsShowSearchableNames() && !bHardOnly)
257   Обновляет Query.Categories операцией |= с EDependencyCategory::SearchableName
259 Если (Settings->IsShowManagementReferences())
261   Обновляет Query.Categories операцией |= с EDependencyCategory::Manage
262   Обновляет Query.Flags операцией |= с bHardOnly ? EDependencyQuery::Direct : EDependencyQuery::NoRequirements
265 Возвращает Query
```

<a id="sym-162296"></a>

## UEdGraph_ReferenceViewer::ConstructNodes

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 268 · function

```
UEdGraphNode_Reference * UEdGraph_ReferenceViewer::ConstructNodes(const TArray<FAssetIdentifier> & GraphRootIdentifiers,const FIntPoint & GraphRootOrigin)
```

AST · строки 268–374

```
270 Если (GraphRootIdentifiers.Num() > 0)
273   Вызывает check(Settings->IsShowReferencers() || Settings->IsShowDependencies())
276   Вызывает CurrentCollectionPackages.Empty()
277   Если (ShouldFilterByCollection())
279     Объявляет — TArray<FSoftObjectPath> AssetPaths;
280     Вызывает CurrentCollectionFilterContainer->GetAssetsInCollection(CurrentCollectionFilterName, ECollectionShareType::CST_All, AssetPaths)
282     Вызывает CurrentCollectionPackages.Reserve(AssetPaths.Num())
283     Перебор — for (const FSoftObjectPath& AssetPath : AssetPaths)
285       Вызывает CurrentCollectionPackages.Add(AssetPath.GetLongPackageFName())
292   Вызывает EncounteredPluginsAmongNodes.Empty()
293   Вызывает GetUnfilteredGraphPluginNames(GraphRootIdentifiers, EncounteredPluginsAmongNodes)
296   Цикл — for (TArray<FName>::TIterator It(CurrentPluginFilter); It; ++It)
298     Если (!EncounteredPluginsAmongNodes.Contains(*It))
300       Вызывает It.RemoveCurrent()
308   Объявляет — TMap<FAssetIdentifier, FReferenceNodeInfo> NewReferenceNodeInfos;
309   Перебор — for (const FAssetIdentifier& RootIdentifier : GraphRootIdentifiers)
311     Объявляет — FReferenceNodeInfo& RootNodeInfo = NewReferenceNodeInfos.FindOrAdd(RootIdentifier, FReferenceNodeInfo(RootIdentifier, true));
312     Вызывает RootNodeInfo.Parents.Emplace(FAssetIdentifier(NAME_None))
314   Если (!Settings->GetFindPathEnabled())
316     Вызывает RecursivelyPopulateNodeInfos(true, GraphRootIdentifiers, NewReferenceNodeInfos, 0, Settings->GetSearchReferencerDepthLimit())
319   Объявляет — TMap<FAssetIdentifier, FReferenceNodeInfo> NewDependencyNodeInfos;
320   Перебор — for (const FAssetIdentifier& RootIdentifier : GraphRootIdentifiers)
322     Объявляет — FReferenceNodeInfo& DRootNodeInfo = NewDependencyNodeInfos.FindOrAdd(RootIdentifier, FReferenceNodeInfo(RootIdentifier, false));
323     Вызывает DRootNodeInfo.Parents.Emplace(FAssetIdentifier(NAME_None))
325   Если (!Settings->GetFindPathEnabled())
327     Вызывает RecursivelyPopulateNodeInfos(false, GraphRootIdentifiers, NewDependencyNodeInfos, 0, Settings->GetSearchDependencyDepthLimit())
331   Объявляет — TSet<FTopLevelAssetPath> AllClasses;
332   Перебор — for (TPair<FAssetIdentifier, FReferenceNodeInfo>& InfoPair : NewReferenceNodeInfos)
335     Если (!InfoPair.Value.AssetData.IsValid())
337       Объявляет — const FName& PackageName = InfoPair.Key.PackageName;
338       Объявляет — TMap<FName, FAssetData> PackageToAssetDataMap;
339       Вызывает UE::AssetRegistry::GetAssetForPackages({PackageName}, PackageToAssetDataMap)
340       Записывает в InfoPair.Value.AssetData значение PackageToAssetDataMap.FindRef(PackageName)
343     Вызывает AllClasses.Add(InfoPair.Value.AssetData.AssetClassPath)
346   Перебор — for (TPair<FAssetIdentifier, FReferenceNodeInfo>& InfoPair : NewDependencyNodeInfos)
349     Если (!InfoPair.Value.AssetData.IsValid())
351       Объявляет — const FName& PackageName = InfoPair.Key.PackageName;
352       Объявляет — TMap<FName, FAssetData> PackageToAssetDataMap;
353       Вызывает UE::AssetRegistry::GetAssetForPackages({PackageName}, PackageToAssetDataMap)
354       Записывает в InfoPair.Value.AssetData значение PackageToAssetDataMap.FindRef(PackageName)
357     Вызывает AllClasses.Add(InfoPair.Value.AssetData.AssetClassPath)
361   Записывает в CurrentClasses значение AllClasses
362   Вызывает OnAssetsChangedDelegate.Broadcast()
364   Записывает в ReferencerNodeInfos значение NewReferenceNodeInfos
365   Записывает в DependencyNodeInfos значение NewDependencyNodeInfos
367 Иначе
369   Вызывает ReferencerNodeInfos.Empty()
370   Вызывает DependencyNodeInfos.Empty()
373 Возвращает RefilterGraph()
```

<a id="sym-162297"></a>

## UEdGraph_ReferenceViewer::RefreshReferencedPropertiesNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 376 · function

```
void UEdGraph_ReferenceViewer::RefreshReferencedPropertiesNode(const UEdGraphNode_ReferencedProperties * InNode)
```

AST · строки 376–401

```
378 Объявляет — const TObjectPtr<UEdGraphNode_Reference>& ReferencingNode = InNode->GetReferencingNode();
379 Если (!ReferencingNode)
381   Завершает вызов без значения
384 Объявляет — const TObjectPtr<UEdGraphNode_Reference>& ReferencedNode = InNode->GetReferencedNode();
385 Если (!ReferencedNode)
387   Завершает вызов без значения
390 Объявляет — UObject* ReferencingObject = InNode->GetReferencingObject();
391 Объявляет — UObject* ReferencedObject = InNode->GetReferencedObject();
392 Если (!ReferencingObject || !ReferencedObject)
394   Завершает вызов без значения
397 Объявляет — TArray<FReferencingPropertyDescription> ReferencingPropertiesArray = RetrieveReferencingProperties(ReferencingObject, ReferencedObject);
400 Вызывает CreateReferencedPropertiesNode(ReferencingPropertiesArray, ReferencingNode, ReferencedNode)
```

<a id="sym-162298"></a>

## UEdGraph_ReferenceViewer::CloseReferencedPropertiesNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 403 · function

```
void UEdGraph_ReferenceViewer::CloseReferencedPropertiesNode(UEdGraphNode_ReferencedProperties * InNode)
```

AST · строки 403–416

```
405 Если (InNode)
407   Объявляет — uint32 NodesPairHash = GetTypeHash(InNode->GetReferencingNode()) ^ GetTypeHash(InNode->GetReferencedNode());
409   Если (ReferencedPropertiesNodes.Find(NodesPairHash))
411     Вызывает ReferencedPropertiesNodes.Remove(NodesPairHash)
414   Вызывает RemoveNode(InNode)
```

<a id="sym-162299"></a>

## UEdGraph_ReferenceViewer::RefreshReferencedPropertiesNodes

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 418 · function

```
void UEdGraph_ReferenceViewer::RefreshReferencedPropertiesNodes()
```

AST · строки 418–427

```
420 Перебор — for (const TPair<uint32, TWeakObjectPtr<UEdGraphNode_ReferencedProperties>>& Pair : ReferencedPropertiesNodes)
422   Если (UEdGraphNode_ReferencedProperties* Node = Pair.Value.Get())
424     Вызывает RefreshReferencedPropertiesNode(Node)
```

<a id="sym-162300"></a>

## UEdGraph_ReferenceViewer::RetrieveReferencingProperties

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 429 · function

```
TArray<FReferencingPropertyDescription> UEdGraph_ReferenceViewer::RetrieveReferencingProperties(UObject * InReferencer,UObject * InReferencedAsset)
```

AST · строки 429–743

```
436 Если (!InReferencer || !InReferencedAsset)
438   Возвращает {}
441 Объявляет — TArray<FReferencingPropertyDescription> ReferencingProperties;
444 Объявляет — auto AddReferencingProperty = [&ReferencingProperties, &InReferencedAsset](const FString& InPropertyName, const FString& InReferencerName, const FString& InReferencedNodeName, FReferencingPropertyDescription::EAssetReferenceType InPropertyType = FReferencingPropertyDescription::EAssetReferenceType::Property, bool bInIndirectReference = false ) { FReferencingPropertyDescription PropertyDescription( InPropertyName, InReferencerName, InReferencedNodeName, InPropertyType, InReferencedAsset->GetClass(), bInIndirectReference ); if (!ReferencingProperties.Contains(PropertyDescription)) { ReferencingProperties.AddUnique(PropertyDescription); } };
461 Если (UUserDefinedStruct* ReferencerStruct = Cast<UUserDefinedStruct>(InReferencer))
463   Объявляет — const FProperty* CurrentStructProperty = ReferencerStruct->PropertyLink;
464   Цикл с условием — while (CurrentStructProperty)
466     Объявляет — bool bMatchFound = false;
468     Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(CurrentStructProperty))
470       Если (const TObjectPtr<UClass>& PropertyClass = ObjectProperty->PropertyClass)
472         Записывает в bMatchFound значение PropertyClass->ClassGeneratedBy == InReferencedAsset
475     Иначе
475       Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(CurrentStructProperty))
477         Записывает в bMatchFound значение ByteProperty->Enum == InReferencedAsset
479       Иначе
479         Если (const FStructProperty* StructProperty = CastField<FStructProperty>(CurrentStructProperty))
481           Записывает в bMatchFound значение StructProperty->Struct == InReferencedAsset
484     Если (bMatchFound)
486       Вызывает AddReferencingProperty(CurrentStructProperty->GetDisplayNameText().ToString(), InReferencer->GetName(), InReferencedAsset->GetName())
489     Записывает в CurrentStructProperty значение CurrentStructProperty->PropertyLinkNext
493   Возвращает ReferencingProperties
497 Если (UBlueprint* ReferencerBlueprint = Cast<UBlueprint>(InReferencer))
499   Если (const TObjectPtr<USimpleConstructionScript>& SimpleConstructionScript = ReferencerBlueprint->SimpleConstructionScript)
501     Объявляет — const TArray<USCS_Node*>& CDONodes = SimpleConstructionScript->GetAllNodes();
502     Перебор — for (const USCS_Node* Node : CDONodes)
504       Если (!Node)
506         Переходит к следующей итерации — continue;
509       Объявляет — UClass* ComponentClass = Node->ComponentClass;
510       Если (!ComponentClass)
512         Переходит к следующей итерации — continue;
515       Объявляет — UObject* GeneratingBlueprintObject = ComponentClass->ClassGeneratedBy;
516       Если (!GeneratingBlueprintObject)
518         Переходит к следующей итерации — continue;
521       Если (GeneratingBlueprintObject == InReferencedAsset)
524         Вызывает AddReferencingProperty(*Node->GetVariableName().ToString(), InReferencer->GetName(), InReferencedAsset->GetName(), FReferencingPropertyDescription::EAssetReferenceType::Component)
531 Объявляет — FString PropertyExportString;
534 Цикл — for (TFieldIterator<FProperty> PropertyIt(InReferencer->GetClass()); PropertyIt; ++PropertyIt)
536   Если (!PropertyIt)
538     Переходит к следующей итерации — continue;
541   Вызывает PropertyExportString.Empty()
544   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(*PropertyIt))
546     Объявляет — FScriptArrayHelper_InContainer ArrayHelper(ArrayProperty, InReferencer);
547     Цикл — for (int32 ItemIndex = 0; ItemIndex < ArrayHelper.Num(); ItemIndex++)
549       Объявляет — uint8* ArrayElementMemory = ArrayHelper.GetRawPtr(ItemIndex);
552       Если (ArrayProperty->GetOwnerClass() == UBlueprint::StaticClass())
555         Если (ArrayProperty->GetName() != TEXT("NewVariables"))
557           Переходит к следующей итерации — continue;
560         Объявляет — const FBPVariableDescription& BPVariableDescription = *reinterpret_cast<const FBPVariableDescription*>(ArrayElementMemory);
562         Объявляет — bool bAddProperty = false;
563         Объявляет — UObject* SubCategoryObject = BPVariableDescription.VarType.PinSubCategoryObject.Get();
564         Если (SubCategoryObject == InReferencedAsset)
566           Записывает в bAddProperty значение true
568         Иначе
568           Если (UClass* BPVariableClass = Cast<UClass>(SubCategoryObject))
570             Объявляет — const TObjectPtr<UObject>& GeneratingBlueprintObject = BPVariableClass->ClassGeneratedBy;
571             Если (GeneratingBlueprintObject == InReferencedAsset)
573               Записывает в bAddProperty значение true
576           Иначе
576             Если (FProperty* InnerProperty = ArrayProperty->Inner)
578               Вызывает InnerProperty->ExportTextItem_Direct(PropertyExportString, ArrayHelper.GetRawPtr(ItemIndex), ArrayHelper.GetRawPtr(ItemIndex), InReferencer, PPF_IncludeTransient)
579               Если (!PropertyExportString.IsEmpty() && PropertyExportString.Contains(InReferencedAsset->GetPathName()))
581                 Записывает в bAddProperty значение true
585         Если (bAddProperty)
587           Вызывает AddReferencingProperty(BPVariableDescription.VarName.ToString(), InReferencer->GetName(), InReferencedAsset->GetName())
591       Иначе
591         Если (const FProperty* InnerProperty = ArrayProperty->Inner)
593           Если (InnerProperty->IsA<FObjectProperty>())
595             Объявляет — UObject* Object;
596             Вызывает InnerProperty->GetValue_InContainer(ArrayElementMemory, &Object)
597             Если (Object == InReferencedAsset)
599               Объявляет — const FString ItemIndexString = "[" + FString::FromInt(ItemIndex) + "]";
600               Вызывает AddReferencingProperty(ArrayProperty->GetFName().ToString() + ItemIndexString, InReferencer->GetName(), InReferencedAsset->GetName())
607   Иначе
607     Если (PropertyIt->ArrayDim > 1)
609       Цикл — for (int32 ItemIndex = 0; ItemIndex < PropertyIt->ArrayDim; ItemIndex++)
611         Вызывает PropertyIt->ExportText_InContainer(ItemIndex, PropertyExportString, InReferencer, InReferencer, InReferencer, PPF_IncludeTransient)
613         Если (!PropertyExportString.IsEmpty() && PropertyExportString.Contains(InReferencedAsset->GetPathName()))
615           Вызывает AddReferencingProperty(PropertyIt->GetFName().ToString(), InReferencer->GetName(), InReferencedAsset->GetName())
619     Иначе
619       Если (PropertyIt->IsA<FObjectProperty>())
621         Объявляет — UObject* Object;
622         Вызывает PropertyIt->GetValue_InContainer(InReferencer, &Object)
623         Если (Object == InReferencedAsset)
625           Вызывает AddReferencingProperty(PropertyIt->GetDisplayNameText().ToString(), InReferencer->GetName(), InReferencedAsset->GetName(), FReferencingPropertyDescription::EAssetReferenceType::Value)
629       Иначе
631         Вызывает PropertyIt->ExportText_InContainer(0, PropertyExportString, InReferencer, InReferencer, InReferencer, PPF_IncludeTransient)
633         Если (!PropertyExportString.IsEmpty() && PropertyExportString.Contains(InReferencedAsset->GetPathName()))
635           Вызывает AddReferencingProperty(PropertyIt->GetDisplayNameText().ToString(), InReferencer->GetName(), InReferencedAsset->GetName())
643 Операция — class FArchiveReferencingProperties : public FArchiveUObject { public: FArchiveReferencingProperties(UObject* InReferencingObject, UObject* InReferencedObject, TArray<TTuple<FString, bool>>* OutReferencingProperties) : ReferencingProperties(OutReferencingProperties) , ReferencingObject(InReferencingObject) , ReferencedObject(InReferencedObject) { ArIsObjectReferenceCollector = true; ArIgnoreOuterRef = false; ArIgnoreArchetypeRef = true; ArIgnoreClassGeneratedByRef = true; ArIgnoreClassRef = true; SetShouldSkipCompilingAssets(false); ReferencingObjectPackage = ReferencingObject->GetPackage(); ReferencingObject->Serialize(*this); } virtual FArchive& operator<<(UObject*& InSerializedObject) override { if (InSerializedObject) { if (InSerializedObject == ReferencedObject) { if (const FProperty* const Property = GetSerializedProperty()) { if (const UObject* const PropertyOwner = Property->GetOwnerUObject()) { // Make sure we are only showing properties which are part of the current package // This skips properties which mostly add no real meaningful information to the properties list. // Some might be nice to show, which will be taken care of in the future if (PropertyOwner->IsInPackage(ReferencingObjectPackage)) { constexpr bool bIsIndirect = false; ReferencingProperties->AddUnique(TTuple<FString, bool>(Property->GetName(), bIsIndirect)); } } } } else if (InSerializedObject->IsInPackage(ReferencingObjectPackage)) { // Things like a Static Mesh referenced by a BP SM Component will generate what looks like a direct reference in the // graph. Let's gather those properties as well for (TFieldIterator<FObjectProperty> ObjectPropertyIt(InSerializedObject->GetClass()); ObjectPropertyIt; ++ObjectPropertyIt) { if (UObject* ObjectReference = ObjectPropertyIt->GetObjectPropertyValue_InContainer(InSerializedObject)) { if (ObjectReference == ReferencedObject) { FString PropertyName = InSerializedObject->GetFName().ToString(); constexpr bool bIsIndirect = true; ReferencingProperties->AddUnique(TTuple<FString, bool>(PropertyName, bIsIndirect)); } } } } if (InSerializedObject->IsInPackage(ReferencingObjectPackage)) { bool bAlreadyExists; SerializedObjects.Add(InSerializedObject, &bAlreadyExists); if (!bAlreadyExists) { InSerializedObject->Serialize(*this); } } } return *this; } private: /** Stored pointer to array of objects we add object references to */ TArray<TTuple<FString, bool>>* ReferencingProperties; /** Tracks the objects which have been serialized by this archive, to prevent recursion */ TSet<UObject*> SerializedObjects; UObject* ReferencingObject; UObject* ReferencedObject; UPackage* ReferencingObjectPackage; }
731 Объявляет — TArray<TTuple<FString, bool>> ReferencingPropertiesArray;
732 Объявляет — FArchiveReferencingProperties Mapper(InReferencer, InReferencedAsset, &ReferencingPropertiesArray);
733 Перебор — for (const TTuple<FString, bool>& Property : ReferencingPropertiesArray)
735   Объявляет — const FString& PropertyName = Property.Get<0>();
736   Объявляет — const bool bIsIndirect = Property.Get<1>();
737   Вызывает AddReferencingProperty( PropertyName, InReferencer->GetName(), InReferencedAsset->GetName(), FReferencingPropertyDescription::EAssetReferenceType::Value, bIsIndirect )
742 Возвращает ReferencingProperties
```

<a id="sym-162301"></a>

## UEdGraph_ReferenceViewer::RetrieveReferencingProperties::__anone35f60940202

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 449 · function

```
UEdGraph_ReferenceViewer::RetrieveReferencingProperties::__anone35f60940202(const FString& InPropertyName, const FString& InReferencerName, const FString& InReferencedNodeName, FReferencingPropertyDescription::EAssetReferenceType InPropertyType = FReferencingPropertyDescription::EAssetReferenceType::Property, bool bInIndirectReference = false )
```

Лямбда AST · строки 449–458

```
444 Захват лямбды — [&ReferencingProperties, &InReferencedAsset]
450 Объявляет — FReferencingPropertyDescription PropertyDescription( InPropertyName, InReferencerName, InReferencedNodeName, InPropertyType, InReferencedAsset->GetClass(), bInIndirectReference );
454 Если (!ReferencingProperties.Contains(PropertyDescription))
456   Вызывает ReferencingProperties.AddUnique(PropertyDescription)
```

<a id="sym-162302"></a>

## UEdGraph_ReferenceViewer::RetrieveReferencingProperties::FArchiveReferencingProperties::FArchiveReferencingProperties

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 646 · function

```
UEdGraph_ReferenceViewer::RetrieveReferencingProperties::FArchiveReferencingProperties::FArchiveReferencingProperties(UObject * InReferencingObject,UObject * InReferencedObject,TArray<TTuple<FString,bool>> * OutReferencingProperties)
```

AST · строки 646–660

```
647 Инициализирует — : ReferencingProperties(OutReferencingProperties) , ReferencingObject(InReferencingObject) , ReferencedObject(InReferencedObject)
651 Записывает в ArIsObjectReferenceCollector значение true
652 Записывает в ArIgnoreOuterRef значение false
653 Записывает в ArIgnoreArchetypeRef значение true
654 Записывает в ArIgnoreClassGeneratedByRef значение true
655 Записывает в ArIgnoreClassRef значение true
657 Вызывает SetShouldSkipCompilingAssets(false)
658 Записывает в ReferencingObjectPackage значение ReferencingObject->GetPackage()
659 Вызывает ReferencingObject->Serialize(*this)
```

<a id="sym-162303"></a>

## UEdGraph_ReferenceViewer::RetrieveReferencingProperties::FArchiveReferencingProperties::operator <<

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 662 · function

```
FArchive & UEdGraph_ReferenceViewer::RetrieveReferencingProperties::FArchiveReferencingProperties::operator <<(UObject * & InSerializedObject)
```

Границы Ctags · строки 662–717

```
664 Если (InSerializedObject)
666   Если (InSerializedObject == ReferencedObject)
668     Если (const FProperty* const Property = GetSerializedProperty())
670       Если (const UObject* const PropertyOwner = Property->GetOwnerUObject())
675         Если (PropertyOwner->IsInPackage(ReferencingObjectPackage))
677           Объявляет — constexpr bool bIsIndirect = false;
678           Вызывает ReferencingProperties->AddUnique(TTuple<FString, bool>(Property->GetName(), bIsIndirect))
683   Иначе
683     Если (InSerializedObject->IsInPackage(ReferencingObjectPackage))
687       Цикл — for (TFieldIterator<FObjectProperty> ObjectPropertyIt(InSerializedObject->GetClass()); ObjectPropertyIt; ++ObjectPropertyIt)
690         Если (UObject* ObjectReference = ObjectPropertyIt->GetObjectPropertyValue_InContainer(InSerializedObject))
693           Если (ObjectReference == ReferencedObject)
695             Объявляет — FString PropertyName = InSerializedObject->GetFName().ToString();
697             Объявляет — constexpr bool bIsIndirect = true;
698             Вызывает ReferencingProperties->AddUnique(TTuple<FString, bool>(PropertyName, bIsIndirect))
704   Если (InSerializedObject->IsInPackage(ReferencingObjectPackage))
706     Объявляет — bool bAlreadyExists;
707     Вызывает SerializedObjects.Add(InSerializedObject, &bAlreadyExists)
709     Если (!bAlreadyExists)
711       Вызывает InSerializedObject->Serialize(*this)
716 Возвращает *this
```

<a id="sym-162304"></a>

## UEdGraph_ReferenceViewer::FindPath

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 745 · function

```
UEdGraphNode_Reference * UEdGraph_ReferenceViewer::FindPath(const FAssetIdentifier & RootId,const FAssetIdentifier & TargetId)
```

AST · строки 745–779

```
748 Записывает в TargetIdentifier значение TargetId
750 Вызывает RemoveAllNodes()
753 Объявляет — TMap<FAssetIdentifier, FReferenceNodeInfo> NewNodeInfos;
754 Объявляет — TSet<FAssetIdentifier> Visited;
755 Объявляет — FReferenceNodeInfo& RootNodeInfo = NewNodeInfos.FindOrAdd( RootId, FReferenceNodeInfo(RootId, false));
756 Если (TargetId.IsValid())
758   Вызывает FindPath_Recursive(false, RootId, TargetId, NewNodeInfos, Visited)
760 Вызывает GatherAssetData(NewNodeInfos)
761 Записывает в DependencyNodeInfos значение NewNodeInfos
764 Вызывает Visited.Empty()
765 Объявляет — TMap<FAssetIdentifier, FReferenceNodeInfo> NewRefNodeInfos;
766 Объявляет — FReferenceNodeInfo& RootRefNodeInfo = NewRefNodeInfos.FindOrAdd( RootId, FReferenceNodeInfo(RootId, true));
767 Если (TargetId.IsValid())
769   Вызывает FindPath_Recursive(true, RootId, TargetId, NewRefNodeInfos, Visited)
771 Вызывает GatherAssetData(NewRefNodeInfos)
772 Записывает в ReferencerNodeInfos значение NewRefNodeInfos
774 Объявляет — UEdGraphNode_Reference* NewRootNode = RefilterGraph();
776 Вызывает NotifyGraphChanged()
778 Возвращает NewRootNode
```

<a id="sym-162305"></a>

## UEdGraph_ReferenceViewer::FindPath_Recursive

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 781 · function

```
bool UEdGraph_ReferenceViewer::FindPath_Recursive(bool bInReferencers,const FAssetIdentifier & InAssetId,const FAssetIdentifier & TargetId,TMap<FAssetIdentifier,FReferenceNodeInfo> & InNodeInfos,TSet<FAssetIdentifier> & Visited)
```

AST · строки 781–813

```
783 Объявляет — bool bFound = false;
785 Если (InAssetId == TargetId)
787   Объявляет — FReferenceNodeInfo& NewNodeInfo = InNodeInfos.FindOrAdd(InAssetId, FReferenceNodeInfo(InAssetId, bInReferencers));
788   Записывает в bFound значение true
792 Иначе
794   Вызывает Visited.Add(InAssetId)
795   Объявляет — TMap<FAssetIdentifier, EDependencyPinCategory> ReferenceLinks;
796   Вызывает GetSortedLinks({InAssetId}, bInReferencers, GetReferenceSearchFlags(false), ReferenceLinks)
798   Перебор — for (const TPair<FAssetIdentifier, EDependencyPinCategory>& Pair : ReferenceLinks)
800     Объявляет — FAssetIdentifier ChildId = Pair.Key;
801     Если (!Visited.Contains(ChildId) && FindPath_Recursive(bInReferencers, ChildId, TargetId, InNodeInfos, Visited))
803       Объявляет — FReferenceNodeInfo& NewNodeInfo = InNodeInfos.FindOrAdd(InAssetId, FReferenceNodeInfo(InAssetId, bInReferencers));
805       Вызывает InNodeInfos[ChildId].Parents.AddUnique(InAssetId)
806       Вызывает InNodeInfos[InAssetId].Children.AddUnique(Pair)
807       Записывает в bFound значение true
812 Возвращает bFound
```

<a id="sym-162306"></a>

## UEdGraph_ReferenceViewer::RefilterGraph

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 815 · function

```
UEdGraphNode_Reference * UEdGraph_ReferenceViewer::RefilterGraph()
```

AST · строки 815–859

```
817 Вызывает RemoveAllNodes()
818 Объявляет — UEdGraphNode_Reference* RootNode = nullptr;
820 Записывает в bBreadthLimitReached значение false
821 Если (CurrentGraphRootIdentifiers.Num() > 0 && (!ReferencerNodeInfos.IsEmpty() || !DependencyNodeInfos.IsEmpty()))
823   Объявляет — FAssetIdentifier FirstGraphRootIdentifier = CurrentGraphRootIdentifiers[0];
826   Объявляет — bool bRootIsDuplicated = false;
828   Перебор — for (const FAssetIdentifier& RootID : CurrentGraphRootIdentifiers)
830     Обновляет bRootIsDuplicated операцией |= с (Settings->IsShowDependencies() && DependencyNodeInfos.Contains(RootID) && DependencyNodeInfos[RootID].IsADuplicate()) || (Settings->IsShowReferencers() && ReferencerNodeInfos.Contains(RootID) && ReferencerNodeInfos[RootID].IsADuplicate())
833   Перебор — for ( const FAssetIdentifier& RootID : CurrentGraphRootIdentifiers )
835     Обновляет bRootIsDuplicated операцией |= с (Settings->IsShowDependencies() && DependencyNodeInfos.Contains(RootID) && DependencyNodeInfos[RootID].IsADuplicate()) || (Settings->IsShowReferencers() && ReferencerNodeInfos.Contains(RootID) && ReferencerNodeInfos[RootID].IsADuplicate())
839   Объявляет — const FReferenceNodeInfo& NodeInfo = Settings->IsShowReferencers() ? ReferencerNodeInfos[FirstGraphRootIdentifier] : DependencyNodeInfos[FirstGraphRootIdentifier];
840   Записывает в RootNode значение CreateReferenceNode()
841   Вызывает RootNode->SetupReferenceNode(CurrentGraphRootOrigin, CurrentGraphRootIdentifiers, NodeInfo.AssetData, /*bInAllowThumbnail = */ !Settings->IsCompactMode(), /*bIsDuplicate*/ bRootIsDuplicated)
842   Вызывает RootNode->SetMakeCommentBubbleVisible(Settings->IsShowPath())
844   Если (Settings->IsShowReferencers())
846     Вызывает RecursivelyFilterNodeInfos(FirstGraphRootIdentifier, ReferencerNodeInfos, 0, Settings->GetSearchReferencerDepthLimit())
847     Вызывает RecursivelyCreateNodes(true, FirstGraphRootIdentifier, CurrentGraphRootOrigin, FirstGraphRootIdentifier, RootNode, ReferencerNodeInfos, 0, Settings->GetSearchReferencerDepthLimit(), /*bIsRoot*/ true)
850   Если (Settings->IsShowDependencies())
852     Вызывает RecursivelyFilterNodeInfos(FirstGraphRootIdentifier, DependencyNodeInfos, 0, Settings->GetSearchDependencyDepthLimit())
853     Вызывает RecursivelyCreateNodes(false, FirstGraphRootIdentifier, CurrentGraphRootOrigin, FirstGraphRootIdentifier, RootNode, DependencyNodeInfos, 0, Settings->GetSearchDependencyDepthLimit(), /*bIsRoot*/ true)
857 Вызывает NotifyGraphChanged()
858 Возвращает RootNode
```

<a id="sym-162307"></a>

## UEdGraph_ReferenceViewer::RecursivelyFilterNodeInfos

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 861 · function

```
void UEdGraph_ReferenceViewer::RecursivelyFilterNodeInfos(const FAssetIdentifier & InAssetId,TMap<FAssetIdentifier,FReferenceNodeInfo> & InNodeInfos,int32 InCurrentDepth,int32 InMaxDepth)
```

AST · строки 861–934

```
864 Объявляет — int32 NewProvisionSize = 0;
866 Объявляет — int32 Breadth = 0;
868 Объявляет — FReferenceNodeInfo& NodeInfo = InNodeInfos[InAssetId];
870 Объявляет — int32 CurrentDepth = InCurrentDepth;
871 Объявляет — int32 CurrentMaxDepth = InMaxDepth;
872 Если (NodeInfo.IsRedirector())
875   Записывает в CurrentDepth значение 0
876   Записывает в CurrentMaxDepth значение InMaxDepth - InCurrentDepth + 1
879 Записывает в NodeInfo.OverflowCount значение 0
880 Если (!ExceedsMaxSearchDepth(CurrentDepth, CurrentMaxDepth))
882   Перебор — for (const TPair<FAssetIdentifier, EDependencyPinCategory>& Pair : NodeInfo.Children)
884     Объявляет — FAssetIdentifier ChildId = Pair.Key;
885     Объявляет — const FReferenceNodeInfo& ChildNodeInfo = InNodeInfos[ChildId];
887     Объявляет — int32 ChildProvSize = 0;
888     Если (ChildNodeInfo.IsFirstParent(InAssetId))
890       Вызывает RecursivelyFilterNodeInfos(ChildId, InNodeInfos, CurrentDepth + 1, CurrentMaxDepth)
891       Записывает в ChildProvSize значение ChildNodeInfo.ProvisionSize(InAssetId)
893     Иначе
893       Если (Settings->GetFindPathEnabled())
895         Записывает в ChildProvSize значение 1
897       Иначе
897         Если (ChildNodeInfo.PassedFilters && Settings->IsShowDuplicates())
899           Записывает в ChildProvSize значение 1
902     Если (ChildProvSize > 0)
904       Если (!ExceedsMaxSearchBreadth(Breadth) || NodeInfo.bExpandAllChildren)
906         Обновляет NewProvisionSize операцией += с ChildProvSize
907         Операция — Breadth++
910       Иначе
912         Операция — NodeInfo.OverflowCount++
913         Операция — Breadth++
920 Если (NodeInfo.OverflowCount > 0)
922   Операция — NewProvisionSize++
923   Записывает в bBreadthLimitReached значение true
926 Объявляет — bool PassedAssetTypeFilter = FilterCollection && Settings->GetFiltersEnabled() ? FilterCollection->PassesAllFilters(NodeInfo) : true;
927 Объявляет — bool PassedSearchTextFilter = DoesAssetPassSearchTextFilter(InAssetId, NodeInfo.AssetData);
930 Объявляет — bool PassedAllFilters = Settings->GetFindPathEnabled() || (PassedAssetTypeFilter && PassedSearchTextFilter && (CurrentDepth == 0 || !CurrentGraphRootIdentifiers.Contains(InAssetId)));
932 Записывает в NodeInfo.ChildProvisionSize значение NewProvisionSize > 0 ? NewProvisionSize : (PassedAllFilters ? 1 : 0)
933 Записывает в NodeInfo.PassedFilters значение PassedAllFilters
```

<a id="sym-162308"></a>

## UEdGraph_ReferenceViewer::GetSortedLinks

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 936 · function

```
void UEdGraph_ReferenceViewer::GetSortedLinks(const TArray<FAssetIdentifier> & Identifiers,bool bReferencers,const FAssetManagerDependencyQuery & Query,TMap<FAssetIdentifier,EDependencyPinCategory> & OutLinks) const
```

AST · строки 936–1094

```
938 Объявляет — using namespace UE::AssetRegistry;
939 Объявляет — auto CategoryOrder = [](EDependencyCategory InCategory) { switch (InCategory) { case EDependencyCategory::Package: { return 0; } case EDependencyCategory::Manage: { return 1; } case EDependencyCategory::SearchableName: { return 2; } default: { check(false); return 3; } } };
962 Объявляет — auto IsHard = [](EDependencyProperty Properties) { return static_cast<bool>(((Properties & EDependencyProperty::Hard) != EDependencyProperty::None) | ((Properties & EDependencyProperty::Direct) != EDependencyProperty::None)); };
967 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
968 Объявляет — TArray<FAssetDependency> LinksToAsset;
969 Перебор — for (const FAssetIdentifier& AssetId : Identifiers)
971   Вызывает LinksToAsset.Reset()
972   Если (bReferencers)
974     Вызывает AssetRegistry.GetReferencers(AssetId, LinksToAsset, Query.Categories, Query.Flags)
976     Если (!Settings->IsShowExternalReferencers())
978       Объявляет — TSet<FName> PackageNames;
979       Перебор — for (const FAssetDependency& LinkToAsset : LinksToAsset)
981         Если (!LinkToAsset.AssetId.IsValue() && !LinkToAsset.AssetId.PackageName.IsNone())
983           Вызывает PackageNames.Add(LinkToAsset.AssetId.PackageName)
987       Объявляет — TMap<FName, FAssetData> PackagesToAssetDataMap;
988       Вызывает UE::AssetRegistry::GetAssetForPackages(PackageNames.Array(), PackagesToAssetDataMap)
990       Объявляет — TSet<FName> OuterPathNames;
991       Цикл — for (int32 LinksToAssetIndex = 0; LinksToAssetIndex < LinksToAsset.Num(); LinksToAssetIndex++)
993         Объявляет — FAssetDependency& AssetDependency = LinksToAsset[LinksToAssetIndex];
994         Если (FAssetData* AssetData = PackagesToAssetDataMap.Find(AssetDependency.AssetId.PackageName))
996           Если (FName OuterPathName = AssetData->GetOptionalOuterPathName(); !OuterPathName.IsNone())
998             Если (!OuterPathNames.Contains(OuterPathName))
1000               Объявляет — FAssetDependency OuterDependency;
1001               Записывает в OuterDependency.AssetId значение FAssetIdentifier(*FSoftObjectPath(OuterPathName.ToString()).GetLongPackageName())
1002               Записывает в OuterDependency.Category значение AssetDependency.Category
1003               Записывает в OuterDependency.Properties значение AssetDependency.Properties
1004               Вызывает LinksToAsset.Add(OuterDependency)
1006               Вызывает OuterPathNames.Add(OuterPathName)
1009             Вызывает LinksToAsset.RemoveAtSwap(LinksToAssetIndex--)
1015   Иначе
1017     Вызывает AssetRegistry.GetDependencies(AssetId, LinksToAsset, Query.Categories, Query.Flags)
1022   Вызывает Algo::Sort(LinksToAsset, [&CategoryOrder, &IsHard](const FAssetDependency& A, const FAssetDependency& B) { if (A.Category != B.Category) { return CategoryOrder(A.Category) < CategoryOrder(B.Category); } if (A.Properties != B.Properties) { bool bAIsHard = IsHard(A.Properties); bool bBIsHard = IsHard(B.Properties); if (bAIsHard != bBIsHard) { return bAIsHard; } } return A.AssetId.PackageName.LexicalLess(B.AssetId.PackageName); })
1039   Перебор — for (FAssetDependency LinkToAsset : LinksToAsset)
1041     Объявляет — EDependencyPinCategory& Category = OutLinks.FindOrAdd(LinkToAsset.AssetId, EDependencyPinCategory::LinkEndActive);
1042     Объявляет — bool bIsHard = IsHard(LinkToAsset.Properties);
1043     Объявляет — bool bIsUsedInGame = (LinkToAsset.Category != EDependencyCategory::Package) || ((LinkToAsset.Properties & EDependencyProperty::Game) != EDependencyProperty::None);
1044     Обновляет Category операцией |= с EDependencyPinCategory::LinkEndActive
1045     Обновляет Category операцией |= с bIsHard ? EDependencyPinCategory::LinkTypeHard : EDependencyPinCategory::LinkTypeNone
1046     Обновляет Category операцией |= с bIsUsedInGame ? EDependencyPinCategory::LinkTypeUsedInGame : EDependencyPinCategory::LinkTypeNone
1051 Объявляет — TArray<FAssetIdentifier> ReferenceIds;
1052 Вызывает OutLinks.GenerateKeyArray(ReferenceIds)
1053 Вызывает IAssetManagerEditorModule::Get().FilterAssetIdentifiersForCurrentRegistrySource(ReferenceIds, GetReferenceSearchFlags(false), !bReferencers)
1057 Объявляет — FScopedSlowTask LinksCleanupTask(OutLinks.Num(), LOCTEXT("LinksCleanupTask", "Processing Reference Viewer graph links"));
1060 Объявляет — const bool bIsSlowTask = OutLinks.Num() > 500;
1061 Если (bIsSlowTask)
1063   Вызывает LinksCleanupTask.MakeDialog()
1066 Цикл — for (TMap<FAssetIdentifier, EDependencyPinCategory>::TIterator It(OutLinks); It; ++It)
1068   Если (bIsSlowTask)
1070     Вызывает LinksCleanupTask.EnterProgressFrame()
1073   Если (!IsPackageIdentifierPassingFilter(It.Key()))
1075     Вызывает It.RemoveCurrent()
1078   Иначе
1078     Если (!ReferenceIds.Contains(It.Key()))
1080       Вызывает It.RemoveCurrent()
1084     Иначе
1084       Если (ShouldFilterByCollection() && It.Key().IsPackage() && !CurrentCollectionPackages.Contains(It.Key().PackageName))
1086         Вызывает It.RemoveCurrent()
1089       Иначе
1089         Если (!IsPackageIdentifierPassingPluginFilter(It.Key()))
1091           Вызывает It.RemoveCurrent()
```

<a id="sym-162309"></a>

## UEdGraph_ReferenceViewer::GetSortedLinks::__anone35f60940302

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 940 · function

```
UEdGraph_ReferenceViewer::GetSortedLinks::__anone35f60940302(EDependencyCategory InCategory)
```

Лямбда AST · строки 940–961

```
939 Захват лямбды — []
941 Выбор ветви — switch (InCategory)
943   Ветка EDependencyCategory::Package
945     Возвращает 0
947   Ветка EDependencyCategory::Manage
949     Возвращает 1
951   Ветка EDependencyCategory::SearchableName
953     Возвращает 2
955   Ветка default
957     Вызывает check(false)
958     Возвращает 3
```

<a id="sym-162310"></a>

## UEdGraph_ReferenceViewer::GetSortedLinks::__anone35f60940402

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 963 · function

```
UEdGraph_ReferenceViewer::GetSortedLinks::__anone35f60940402(EDependencyProperty Properties)
```

Лямбда AST · строки 963–965

```
962 Захват лямбды — []
964 Возвращает static_cast<bool>(((Properties & EDependencyProperty::Hard) != EDependencyProperty::None) | ((Properties & EDependencyProperty::Direct) != EDependencyProperty::None))
```

<a id="sym-162311"></a>

## UEdGraph_ReferenceViewer::GetSortedLinks::__anone35f60940502

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1023 · function

```
UEdGraph_ReferenceViewer::GetSortedLinks::__anone35f60940502(const FAssetDependency& A, const FAssetDependency& B)
```

Лямбда AST · строки 1023–1038

```
1022 Захват лямбды — [&CategoryOrder, &IsHard]
1024 Если (A.Category != B.Category)
1026   Возвращает CategoryOrder(A.Category) < CategoryOrder(B.Category)
1028 Если (A.Properties != B.Properties)
1030   Объявляет — bool bAIsHard = IsHard(A.Properties);
1031   Объявляет — bool bBIsHard = IsHard(B.Properties);
1032   Если (bAIsHard != bBIsHard)
1034     Возвращает bAIsHard
1037 Возвращает A.AssetId.PackageName.LexicalLess(B.AssetId.PackageName)
```

<a id="sym-162312"></a>

## UEdGraph_ReferenceViewer::IsPackageIdentifierPassingFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1096 · function

```
bool UEdGraph_ReferenceViewer::IsPackageIdentifierPassingFilter(const FAssetIdentifier & InAssetIdentifier) const
```

AST · строки 1096–1108

```
1098 Если (!InAssetIdentifier.IsValue())
1100   Если (!Settings->IsShowCodePackages() && InAssetIdentifier.PackageName.ToString().StartsWith(TEXT("/Script")))
1102     Возвращает false
1107 Возвращает true
```

<a id="sym-162313"></a>

## UEdGraph_ReferenceViewer::IsPackageIdentifierPassingPluginFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1110 · function

```
bool UEdGraph_ReferenceViewer::IsPackageIdentifierPassingPluginFilter(const FAssetIdentifier & InAssetIdentifier) const
```

AST · строки 1110–1133

```
1112 Если (!ShouldFilterByPlugin())
1114   Возвращает true
1117 Если (!InAssetIdentifier.IsPackage())
1119   Возвращает true
1122 Объявляет — const FString AssetPath = InAssetIdentifier.PackageName.ToString();
1124 Перебор — for (const FName& PluginName : CurrentPluginFilter)
1126   Если (AssetPath.StartsWith("/" + PluginName.ToString()))
1128     Возвращает true
1132 Возвращает false
```

<a id="sym-162314"></a>

## UEdGraph_ReferenceViewer::DoesAssetPassSearchTextFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1135 · function

```
bool UEdGraph_ReferenceViewer::DoesAssetPassSearchTextFilter(const FAssetIdentifier & InAssetIdentifier,const FAssetData & InAssetData) const
```

AST · строки 1135–1143

```
1137 Если (Settings->IsShowFilteredPackagesOnly() && DoesAssetPassSearchFilterCallback.IsSet() && !DoesAssetPassSearchFilterCallback(InAssetIdentifier, InAssetData))
1139   Возвращает false
1142 Возвращает true
```

<a id="sym-162315"></a>

## UEdGraph_ReferenceViewer::GetUnfilteredGraphPluginNamesRecursive

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1145 · function

```
void UEdGraph_ReferenceViewer::GetUnfilteredGraphPluginNamesRecursive(bool bReferencers,const FAssetIdentifier & InAssetIdentifier,int32 InCurrentDepth,int32 InMaxDepth,const FAssetManagerDependencyQuery & Query,TSet<FAssetIdentifier> & OutAssetIdentifiers)
```

AST · строки 1145–1181

```
1147 Если (ExceedsMaxSearchDepth(InCurrentDepth, InMaxDepth))
1149   Завершает вызов без значения
1152 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
1153 Объявляет — TArray<FAssetDependency> LinksToAsset;
1154 Если (bReferencers)
1156   Вызывает AssetRegistry.GetReferencers(InAssetIdentifier, LinksToAsset)
1158 Иначе
1160   Вызывает AssetRegistry.GetDependencies(InAssetIdentifier, LinksToAsset)
1163 Перебор — for (const FAssetDependency& Link : LinksToAsset)
1166   Если (OutAssetIdentifiers.Contains(Link.AssetId))
1168     Переходит к следующей итерации — continue;
1168     Операция — ;
1172   Если (!IsPackageIdentifierPassingFilter(Link.AssetId))
1174     Переходит к следующей итерации — continue;
1177   Вызывает OutAssetIdentifiers.Add(Link.AssetId)
1179   Вызывает GetUnfilteredGraphPluginNamesRecursive(bReferencers, Link.AssetId, InCurrentDepth + 1, InMaxDepth, Query, OutAssetIdentifiers)
```

<a id="sym-162316"></a>

## UEdGraph_ReferenceViewer::GetUnfilteredGraphPluginNames

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1183 · function

```
void UEdGraph_ReferenceViewer::GetUnfilteredGraphPluginNames(TArray<FAssetIdentifier> RootIdentifiers,TArray<FName> & OutPluginNames)
```

AST · строки 1183–1229

```
1185 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UEdGraph_ReferenceViewer::GetUnfilteredGraphPluginNames)
1187 Объявляет — const FAssetManagerDependencyQuery Query = GetReferenceSearchFlags(false);
1189 Объявляет — TSet<FAssetIdentifier> AssetIdentifiers;
1190 Перебор — for (const FAssetIdentifier& RootIdentifier : RootIdentifiers)
1192   Объявляет — TSet<FAssetIdentifier> AssetReferencerIdentifiers;
1193   Вызывает GetUnfilteredGraphPluginNamesRecursive(true, RootIdentifier, 0, Settings->GetSearchReferencerDepthLimit(), Query, AssetReferencerIdentifiers)
1194   Вызывает AssetIdentifiers.Append(AssetReferencerIdentifiers)
1196   Объявляет — TSet<FAssetIdentifier> AssetDependencyIdentifiers;
1197   Вызывает GetUnfilteredGraphPluginNamesRecursive(false, RootIdentifier, 0, Settings->GetSearchDependencyDepthLimit(), Query, AssetDependencyIdentifiers)
1198   Вызывает AssetIdentifiers.Append(AssetDependencyIdentifiers)
1201 Перебор — for (const FAssetIdentifier& AssetIdentifier : AssetIdentifiers)
1203   Если (!AssetIdentifier.IsPackage())
1205     Переходит к следующей итерации — continue;
1208   Объявляет — FString FirstPathSegment;
1210   Объявляет — FString AssetPath = AssetIdentifier.PackageName.ToString();
1213   Цикл с условием — while (AssetPath.StartsWith("/"))
1215     Записывает в AssetPath значение AssetPath.Mid(1)
1218   Объявляет — const int32 SecondSlash = AssetPath.Find("/");
1219   Если (SecondSlash != INDEX_NONE)
1221     Записывает в AssetPath значение AssetPath.Left(SecondSlash)
1224   Записывает в FirstPathSegment значение AssetPath
1227   Вызывает OutPluginNames.AddUnique(FName(FirstPathSegment))
```

<a id="sym-162317"></a>

## UEdGraph_ReferenceViewer::RecursivelyPopulateNodeInfos

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1232 · function

```
void UEdGraph_ReferenceViewer::RecursivelyPopulateNodeInfos(bool bInReferencers,const TArray<FAssetIdentifier> & Identifiers,TMap<FAssetIdentifier,FReferenceNodeInfo> & InNodeInfos,int32 InCurrentDepth,int32 InMaxDepth)
```

AST · строки 1232–1330

```
1234 Вызывает check(Identifiers.Num() > 0)
1235 Объявляет — int32 ProvisionSize = 0;
1236 Объявляет — const FAssetIdentifier& InAssetId = Identifiers[0];
1238 Объявляет — bool bIsRedirector = false;
1241 Объявляет — TMap<FName, FAssetData> PackageToAssetDataMap;
1242 Вызывает UE::AssetRegistry::GetAssetForPackages({InAssetId.PackageName}, PackageToAssetDataMap)
1244 Объявляет — FAssetData* AssetData = PackageToAssetDataMap.Find(InAssetId.PackageName);
1245 Если (!bInReferencers && AssetData && AssetData->IsRedirector())
1247   Записывает в bIsRedirector значение true
1249   Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
1250   Вызывает check(AssetRegistry)
1253   Объявляет — FAssetData DestinationObjectAssetData = *AssetData;
1254   Объявляет — TSet<FString> AllVisitedObjectPaths;
1255   Цикл с условием — while (DestinationObjectAssetData.IsRedirector())
1257     Объявляет — FString DestinationObject = FPackageName::ExportTextPathToObjectPath(DestinationObjectAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UObjectRedirector, DestinationObject)));
1258     Если (DestinationObject.IsEmpty() || AllVisitedObjectPaths.Contains(DestinationObject))
1261       Записывает в DestinationObjectAssetData значение FAssetData()
1262       Выходит из ближайшего цикла или switch — break;
1265     Вызывает AllVisitedObjectPaths.Add(DestinationObject)
1266     Записывает в DestinationObjectAssetData значение AssetRegistry->GetAssetByObjectPath(DestinationObject, true)
1269   Если (DestinationObjectAssetData.IsValid())
1271     Объявляет — const FName DestinationPackageName = DestinationObjectAssetData.PackageName;
1272     Объявляет — const FAssetIdentifier DestinationAssetId = FAssetIdentifier::FromString(DestinationPackageName.ToString());
1274     Объявляет — FReferenceNodeInfo& DestinationReferenceNodeInfo = InNodeInfos.FindOrAdd(DestinationAssetId, FReferenceNodeInfo(DestinationAssetId, bInReferencers));
1277     Вызывает DestinationReferenceNodeInfo.Parents.Emplace(InAssetId)
1280     Вызывает InNodeInfos[InAssetId].Children.Empty()
1281     Вызывает InNodeInfos[InAssetId].Children.Emplace(DestinationAssetId, EDependencyPinCategory::LinkTypeHard)
1282     Записывает в InNodeInfos[InAssetId].bIsRedirector значение true
1285     Вызывает RecursivelyPopulateNodeInfos(bInReferencers, { DestinationAssetId }, InNodeInfos, 0, InMaxDepth - InCurrentDepth)
1289 Если (!bIsRedirector && !ExceedsMaxSearchDepth(InCurrentDepth, InMaxDepth))
1291   Объявляет — TMap<FAssetIdentifier, EDependencyPinCategory> ReferenceLinks;
1292   Вызывает GetSortedLinks(Identifiers, bInReferencers, GetReferenceSearchFlags(false), ReferenceLinks)
1295   Если (AssetData)
1297     Записывает в InNodeInfos[InAssetId].AssetData значение *AssetData
1300   Вызывает InNodeInfos[InAssetId].Children.Reserve(ReferenceLinks.Num())
1301   Перебор — for (const TPair<FAssetIdentifier, EDependencyPinCategory>& Pair : ReferenceLinks)
1303     Объявляет — FAssetIdentifier ChildId = Pair.Key;
1304     Если (!InNodeInfos.Contains(ChildId))
1306       Объявляет — FReferenceNodeInfo& NewNodeInfo = InNodeInfos.FindOrAdd(ChildId, FReferenceNodeInfo(ChildId, bInReferencers));
1307       Вызывает InNodeInfos[ChildId].Parents.Emplace(InAssetId)
1308       Вызывает InNodeInfos[InAssetId].Children.Emplace(Pair)
1310       Вызывает RecursivelyPopulateNodeInfos(bInReferencers, { ChildId }, InNodeInfos, InCurrentDepth + 1, InMaxDepth)
1311       Обновляет ProvisionSize операцией += с InNodeInfos[ChildId].ProvisionSize(InAssetId)
1314     Иначе
1314       Если (!InNodeInfos[ChildId].Parents.Contains(InAssetId))
1316         Вызывает InNodeInfos[ChildId].Parents.Emplace(InAssetId)
1317         Вызывает InNodeInfos[InAssetId].Children.Emplace(Pair)
1318         Обновляет ProvisionSize операцией += с 1
1324 Если (InNodeInfos[InAssetId].OverflowCount > 0)
1326   Операция — ProvisionSize++
1329 Записывает в InNodeInfos[InAssetId].ChildProvisionSize значение ProvisionSize > 0 ? ProvisionSize : 1
```

<a id="sym-162318"></a>

## UEdGraph_ReferenceViewer::GatherAssetData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1332 · function

```
void UEdGraph_ReferenceViewer::GatherAssetData(TMap<FAssetIdentifier,FReferenceNodeInfo> & InNodeInfos)
```

AST · строки 1332–1355

```
1335 Объявляет — TSet<FName> PackageNames;
1336 Перебор — for (TPair<FAssetIdentifier, FReferenceNodeInfo>& InfoPair : InNodeInfos)
1338   Объявляет — FAssetIdentifier& AssetId = InfoPair.Key;
1339   Если (!AssetId.IsValue() && !AssetId.PackageName.IsNone())
1341     Вызывает PackageNames.Add(AssetId.PackageName)
1346 Объявляет — TMap<FName, FAssetData> PackagesToAssetDataMap;
1347 Вызывает UE::AssetRegistry::GetAssetForPackages(PackageNames.Array(), PackagesToAssetDataMap)
1351 Перебор — for (TPair<FAssetIdentifier, FReferenceNodeInfo>& InfoPair : InNodeInfos)
1353   Записывает в InfoPair.Value.AssetData значение PackagesToAssetDataMap.FindRef(InfoPair.Key.PackageName)
```

<a id="sym-162319"></a>

## UEdGraph_ReferenceViewer::RecursivelyCreateNodes

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1357 · function

```
UEdGraphNode_Reference * UEdGraph_ReferenceViewer::RecursivelyCreateNodes(bool bInReferencers,const FAssetIdentifier & InAssetId,const FIntPoint & InNodeLoc,const FAssetIdentifier & InParentId,UEdGraphNode_Reference * InParentNode,TMap<FAssetIdentifier,FReferenceNodeInfo> & InNodeInfos,int32 InCurrentDepth,int32 InMaxDepth,bool bIsRoot)
```

AST · строки 1357–1520

```
1359 Вызывает check(InNodeInfos.Contains(InAssetId))
1361 Объявляет — const FReferenceNodeInfo& NodeInfo = InNodeInfos[InAssetId];
1362 Объявляет — int32 NodeProvSize = 1;
1364 Объявляет — int32 CurrentDepth = InCurrentDepth;
1365 Объявляет — int32 CurrentMaxDepth = InMaxDepth;
1367 Объявляет — UEdGraphNode_Reference* NewNode = nullptr;
1368 Если (bIsRoot)
1370   Записывает в NewNode значение InParentNode
1371   Записывает в NodeProvSize значение NodeInfo.ProvisionSize(FAssetIdentifier(NAME_None))
1373 Иначе
1375   Записывает в NewNode значение CreateReferenceNode()
1376   Вызывает NewNode->SetupReferenceNode(InNodeLoc, {InAssetId}, NodeInfo.AssetData, /*bInAllowThumbnail*/ !Settings->IsCompactMode() && NodeInfo.PassedFilters, /*bIsADuplicate*/ NodeInfo.Parents.Num() > 1)
1377   Вызывает NewNode->SetMakeCommentBubbleVisible(Settings->IsShowPath())
1378   Вызывает NewNode->SetIsFiltered(!NodeInfo.PassedFilters)
1379   Записывает в NodeProvSize значение NodeInfo.ProvisionSize(InParentId)
1382 Объявляет — FIntPoint ChildLoc = InNodeLoc;
1383 Если (NodeInfo.IsRedirector())
1386   Записывает в CurrentDepth значение 0
1387   Записывает в CurrentMaxDepth значение InMaxDepth - InCurrentDepth + 1
1390 Объявляет — bool bIsFirstOccurance = bIsRoot || NodeInfo.IsFirstParent(InParentId);
1391 Если (!ExceedsMaxSearchDepth(CurrentDepth, InMaxDepth) && bIsFirstOccurance)
1395   Объявляет — const int32 ColumnWidth = Settings->IsCompactMode() ? 500 : 800;
1396   Обновляет ChildLoc.X операцией += с bInReferencers ? -ColumnWidth : ColumnWidth
1398   Объявляет — int32 NodeSizeY = Settings->IsCompactMode() ? 100 : 200;
1399   Обновляет NodeSizeY операцией += с Settings->IsShowPath() ? 40 : 0
1401   Обновляет ChildLoc.Y операцией -= с (NodeProvSize - 1) * NodeSizeY * 0.5
1403   Объявляет — int32 Breadth = 0;
1404   Объявляет — int32 ChildIdx = 0;
1405   Цикл — for (; ChildIdx < InNodeInfos[InAssetId].Children.Num(); ChildIdx++)
1407     Объявляет — const TPair<FAssetIdentifier, EDependencyPinCategory>& Pair = InNodeInfos[InAssetId].Children[ChildIdx];
1408     Если (ExceedsMaxSearchBreadth(Breadth) && !InNodeInfos[InAssetId].bExpandAllChildren)
1410       Выходит из ближайшего цикла или switch — break;
1413     Объявляет — FAssetIdentifier ChildId = Pair.Key;
1414     Объявляет — int32 ChildProvSize = 0;
1415     Если (InNodeInfos[ChildId].IsFirstParent(InAssetId))
1417       Записывает в ChildProvSize значение InNodeInfos[ChildId].ProvisionSize(InAssetId)
1419     Иначе
1419       Если (Settings->GetFindPathEnabled())
1421         Записывает в ChildProvSize значение 1
1423       Иначе
1423         Если (InNodeInfos[ChildId].PassedFilters && Settings->IsShowDuplicates())
1425           Записывает в ChildProvSize значение 1
1429     Если (ChildProvSize > 0)
1431       Обновляет ChildLoc.Y операцией += с (ChildProvSize - 1) * NodeSizeY * 0.5
1433       Объявляет — UEdGraphNode_Reference* ChildNode = RecursivelyCreateNodes(bInReferencers, ChildId, ChildLoc, InAssetId, NewNode, InNodeInfos, CurrentDepth + 1, CurrentMaxDepth);
1435       Если (bInReferencers)
1437         Записывает в ChildNode->GetDependencyPin()->PinType.PinCategory значение ::GetName(Pair.Value)
1438         Вызывает NewNode->AddReferencer( ChildNode )
1440       Иначе
1442         Записывает в ChildNode->GetReferencerPin()->PinType.PinCategory значение ::GetName(Pair.Value)
1443         Вызывает ChildNode->AddReferencer( NewNode )
1446       Обновляет ChildLoc.Y операцией += с NodeSizeY * (ChildProvSize + 1) * 0.5
1447       Операция — Breadth ++
1452   Если (NodeInfo.OverflowCount > 0)
1454     Объявляет — UEdGraphNode_Reference* OverflowNode = nullptr;
1455     Объявляет — FIntPoint RefNodeLoc;
1456     Записывает в RefNodeLoc.X значение ChildLoc.X
1457     Записывает в RefNodeLoc.Y значение ChildLoc.Y
1460     Если (NodeInfo.OverflowCount == 1)
1463       Если (NodeInfo.Children.IsValidIndex(Breadth))
1465         Объявляет — const TPair<FAssetIdentifier, EDependencyPinCategory>& OverflowNodePair = NodeInfo.Children[Breadth];
1467         Объявляет — const FAssetIdentifier& OverflowNodeAssetId = OverflowNodePair.Key;
1468         Записывает в OverflowNode значение RecursivelyCreateNodes(bInReferencers, OverflowNodeAssetId, ChildLoc, NodeInfo.AssetId, NewNode, InNodeInfos, CurrentDepth + 1, CurrentMaxDepth)
1471         Объявляет — const TPair<FAssetIdentifier, EDependencyPinCategory>& Pair = InNodeInfos[InAssetId].Children[Breadth];
1472         Объявляет — FName PinCategory = ::GetName(Pair.Value);
1474         Если (bInReferencers)
1476           Записывает в OverflowNode->GetDependencyPin()->PinType.PinCategory значение PinCategory
1478         Иначе
1480           Записывает в OverflowNode->GetReferencerPin()->PinType.PinCategory значение PinCategory
1487     Если (!OverflowNode)
1489       Если (UEdGraphNode_Reference* CollapsedNode = CreateReferenceNode())
1491         Объявляет — TArray<FAssetIdentifier> CollapsedNodeIdentifiers;
1492         Цикл — for (; ChildIdx < InNodeInfos[InAssetId].Children.Num(); ChildIdx++)
1494           Объявляет — const TPair<FAssetIdentifier, EDependencyPinCategory>& Pair = InNodeInfos[InAssetId].Children[ChildIdx];
1495           Вызывает CollapsedNodeIdentifiers.Add(Pair.Key)
1498         Вызывает CollapsedNode->SetReferenceNodeCollapsed(RefNodeLoc, NodeInfo.OverflowCount, CollapsedNodeIdentifiers)
1499         Записывает в OverflowNode значение CollapsedNode
1503     Если (ensure(OverflowNode))
1505       Вызывает OverflowNode->SetAllowThumbnail(!Settings->IsCompactMode())
1507       Если (bInReferencers)
1509         Вызывает NewNode->AddReferencer(OverflowNode)
1511       Иначе
1513         Вызывает OverflowNode->AddReferencer(NewNode)
1519 Возвращает NewNode
```

<a id="sym-162320"></a>

## UEdGraph_ReferenceViewer::ExpandNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1522 · function

```
void UEdGraph_ReferenceViewer::ExpandNode(bool bReferencers,const FAssetIdentifier & InAssetIdentifier)
```

AST · строки 1522–1535

```
1524 Если (!bReferencers && DependencyNodeInfos.Contains(InAssetIdentifier))
1526   Записывает в DependencyNodeInfos[InAssetIdentifier].bExpandAllChildren значение true
1527   Вызывает RefilterGraph()
1530 Иначе
1530   Если (bReferencers && ReferencerNodeInfos.Contains(InAssetIdentifier))
1532     Записывает в ReferencerNodeInfos[InAssetIdentifier].bExpandAllChildren значение true
1533     Вызывает RefilterGraph()
```

<a id="sym-162321"></a>

## UEdGraph_ReferenceViewer::GetAssetThumbnailPool

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1537 · function

```
const TSharedPtr<FAssetThumbnailPool> & UEdGraph_ReferenceViewer::GetAssetThumbnailPool() const
```

Границы Ctags · строки 1537–1540

```
1539 Возвращает AssetThumbnailPool
```

<a id="sym-162322"></a>

## UEdGraph_ReferenceViewer::ExceedsMaxSearchDepth

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1542 · function

```
bool UEdGraph_ReferenceViewer::ExceedsMaxSearchDepth(int32 Depth,int32 MaxDepth) const
```

AST · строки 1542–1557

```
1545 Объявляет — const bool bIsWithinDepthLimits = (MaxDepth > 0 && Depth < MaxDepth);
1547 Если (Settings->GetFindPathEnabled())
1549   Возвращает false
1551 Иначе
1551   Если (Settings->IsSearchDepthLimited() && !bIsWithinDepthLimits)
1553     Возвращает true
1556 Возвращает false
```

<a id="sym-162323"></a>

## UEdGraph_ReferenceViewer::ExceedsMaxSearchBreadth

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1559 · function

```
bool UEdGraph_ReferenceViewer::ExceedsMaxSearchBreadth(int32 Breadth) const
```

AST · строки 1559–1569

```
1562 Если (Settings->GetFindPathEnabled())
1564   Возвращает false
1568 Возвращает Breadth >= Settings->GetSearchBreadthLimit()
```

<a id="sym-162324"></a>

## UEdGraph_ReferenceViewer::CreateReferenceNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1571 · function

```
UEdGraphNode_Reference * UEdGraph_ReferenceViewer::CreateReferenceNode()
```

AST · строки 1571–1575

```
1573 Объявляет — const bool bSelectNewNode = false;
1574 Возвращает Cast<UEdGraphNode_Reference>(CreateNode(UEdGraphNode_Reference::StaticClass(), bSelectNewNode))
```

<a id="sym-162325"></a>

## UEdGraph_ReferenceViewer::CreateReferencedPropertiesNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1577 · function

```
UEdGraphNode_ReferencedProperties * UEdGraph_ReferenceViewer::CreateReferencedPropertiesNode(const TArray<FReferencingPropertyDescription> & InPropertiesDescriptionArray,const TObjectPtr<UEdGraphNode_Reference> & InReferencingNode,const TObjectPtr<UEdGraphNode_Reference> & InReferencedNode)
```

AST · строки 1577–1614

```
1583 Объявляет — uint32 NodesPairHash = GetTypeHash(InReferencingNode) ^ GetTypeHash(InReferencedNode);
1585 Объявляет — UEdGraphNode_ReferencedProperties* PropertiesNode = nullptr;
1587 Если (ReferencedPropertiesNodes.Contains(NodesPairHash))
1589   Если (TWeakObjectPtr<UEdGraphNode_ReferencedProperties>* PropertiesNodePtr = ReferencedPropertiesNodes.Find(NodesPairHash))
1592     Если (PropertiesNodePtr->IsValid())
1594       Записывает в PropertiesNode значение PropertiesNodePtr->Get()
1598 Иначе
1600   Объявляет — constexpr bool bSelectNewNode = false;
1601   Записывает в PropertiesNode значение Cast<UEdGraphNode_ReferencedProperties>( CreateNode(UEdGraphNode_ReferencedProperties::StaticClass(), bSelectNewNode) )
1605   Вызывает ReferencedPropertiesNodes.Emplace(NodesPairHash, PropertiesNode)
1608 Если (PropertiesNode)
1610   Вызывает PropertiesNode->SetupReferencedPropertiesNode(InPropertiesDescriptionArray, InReferencingNode, InReferencedNode)
1613 Возвращает PropertiesNode
```

<a id="sym-162326"></a>

## UEdGraph_ReferenceViewer::RemoveAllNodes

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1616 · function

```
void UEdGraph_ReferenceViewer::RemoveAllNodes()
```

AST · строки 1616–1623

```
1618 Объявляет — TArray<UEdGraphNode*> NodesToRemove = Nodes;
1619 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodesToRemove.Num(); ++NodeIndex)
1621   Вызывает RemoveNode(NodesToRemove[NodeIndex])
```

<a id="sym-162327"></a>

## UEdGraph_ReferenceViewer::ShouldFilterByCollection

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1625 · function

```
bool UEdGraph_ReferenceViewer::ShouldFilterByCollection() const
```

AST · строки 1625–1628

```
1627 Возвращает Settings->GetEnableCollectionFilter() && CurrentCollectionFilterContainer.IsValid() && CurrentCollectionFilterName != NAME_None
```

<a id="sym-162328"></a>

## UEdGraph_ReferenceViewer::ShouldFilterByPlugin

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/EdGraph_ReferenceViewer.cpp, строка 1630 · function

```
bool UEdGraph_ReferenceViewer::ShouldFilterByPlugin() const
```

AST · строки 1630–1633

```
1632 Возвращает Settings->GetEnablePluginFilter() && CurrentPluginFilter.Num() > 0
```

<a id="sym-162329"></a>

## FReferenceViewerHistoryManager::FReferenceViewerHistoryManager

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.cpp, строка 8 · function

```
FReferenceViewerHistoryManager::FReferenceViewerHistoryManager()
```

AST · строки 8–12

```
10 Записывает в CurrentHistoryIndex значение 0
11 Записывает в MaxHistoryEntries значение 300
```

<a id="sym-162330"></a>

## FReferenceViewerHistoryManager::SetOnApplyHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.cpp, строка 14 · function

```
void FReferenceViewerHistoryManager::SetOnApplyHistoryData(const FOnApplyHistoryData & InOnApplyHistoryData)
```

Выполняет присваивание OnApplyHistoryData из InOnApplyHistoryData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в OnApplyHistoryData значение InOnApplyHistoryData
```

<a id="sym-162331"></a>

## FReferenceViewerHistoryManager::SetOnUpdateHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.cpp, строка 19 · function

```
void FReferenceViewerHistoryManager::SetOnUpdateHistoryData(const FOnUpdateHistoryData & InOnUpdateHistoryData)
```

Выполняет присваивание OnUpdateHistoryData из InOnUpdateHistoryData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в OnUpdateHistoryData значение InOnUpdateHistoryData
```

<a id="sym-162332"></a>

## FReferenceViewerHistoryManager::GoBack

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.cpp, строка 24 · function

```
bool FReferenceViewerHistoryManager::GoBack()
```

AST · строки 24–41

```
26 Если ( CanGoBack() )
29   Вызывает UpdateCurrentHistoryData()
32   Операция — --CurrentHistoryIndex
35   Вызывает ApplyCurrentHistoryData()
37   Возвращает true
40 Возвращает false
```

<a id="sym-162333"></a>

## FReferenceViewerHistoryManager::GoForward

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.cpp, строка 43 · function

```
bool FReferenceViewerHistoryManager::GoForward()
```

AST · строки 43–60

```
45 Если ( CanGoForward() )
48   Вызывает UpdateCurrentHistoryData()
51   Операция — ++CurrentHistoryIndex
54   Вызывает ApplyCurrentHistoryData()
56   Возвращает true
59 Возвращает false
```

<a id="sym-162334"></a>

## FReferenceViewerHistoryManager::AddHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.cpp, строка 62 · function

```
void FReferenceViewerHistoryManager::AddHistoryData()
```

AST · строки 62–95

```
64 Если (HistoryData.Num() == 0)
67   Вызывает HistoryData.Add(FReferenceViewerHistoryData())
68   Записывает в CurrentHistoryIndex значение 0
70 Иначе
70   Если (CurrentHistoryIndex == HistoryData.Num() - 1)
73     Если (HistoryData.Num() == MaxHistoryEntries)
77       Вызывает HistoryData.RemoveAt(0)
79     Вызывает HistoryData.Add(FReferenceViewerHistoryData())
81     Записывает в CurrentHistoryIndex значение HistoryData.Num() - 1
83   Иначе
87     Вызывает HistoryData.RemoveAt(CurrentHistoryIndex + 1, HistoryData.Num() - (CurrentHistoryIndex + 1))
88     Вызывает HistoryData.Add(FReferenceViewerHistoryData())
90     Записывает в CurrentHistoryIndex значение HistoryData.Num() - 1
94 Вызывает UpdateCurrentHistoryData()
```

<a id="sym-162335"></a>

## FReferenceViewerHistoryManager::UpdateHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.cpp, строка 97 · function

```
void FReferenceViewerHistoryManager::UpdateHistoryData()
```

Передаёт управление UpdateCurrentHistoryData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–101

```
100 Вызывает UpdateCurrentHistoryData()
```

<a id="sym-162336"></a>

## FReferenceViewerHistoryManager::CanGoForward

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.cpp, строка 103 · function

```
bool FReferenceViewerHistoryManager::CanGoForward() const
```

AST · строки 103–108

```
107 Возвращает HistoryData.Num() > 0 && CurrentHistoryIndex < HistoryData.Num() - 1
```

<a id="sym-162337"></a>

## FReferenceViewerHistoryManager::CanGoBack

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.cpp, строка 110 · function

```
bool FReferenceViewerHistoryManager::CanGoBack() const
```

AST · строки 110–115

```
114 Возвращает HistoryData.Num() > 0 && CurrentHistoryIndex > 0
```

<a id="sym-162338"></a>

## FReferenceViewerHistoryManager::GetBackHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.cpp, строка 117 · function

```
const FReferenceViewerHistoryData * FReferenceViewerHistoryManager::GetBackHistoryData() const
```

AST · строки 117–124

```
119 Если ( CanGoBack() )
121   Возвращает &HistoryData[CurrentHistoryIndex - 1]
123 Возвращает nullptr
```

<a id="sym-162339"></a>

## FReferenceViewerHistoryManager::GetForwardHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.cpp, строка 126 · function

```
const FReferenceViewerHistoryData * FReferenceViewerHistoryManager::GetForwardHistoryData() const
```

AST · строки 126–133

```
128 Если ( CanGoForward() )
130   Возвращает &HistoryData[CurrentHistoryIndex + 1]
132 Возвращает nullptr
```

<a id="sym-162340"></a>

## FReferenceViewerHistoryManager::ApplyCurrentHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.cpp, строка 135 · function

```
void FReferenceViewerHistoryManager::ApplyCurrentHistoryData()
```

AST · строки 135–141

```
137 Если ( CurrentHistoryIndex >= 0 && CurrentHistoryIndex < HistoryData.Num())
139   Вызывает OnApplyHistoryData.ExecuteIfBound( HistoryData[CurrentHistoryIndex] )
```

<a id="sym-162341"></a>

## FReferenceViewerHistoryManager::UpdateCurrentHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.cpp, строка 143 · function

```
void FReferenceViewerHistoryManager::UpdateCurrentHistoryData()
```

AST · строки 143–149

```
145 Если ( CurrentHistoryIndex >= 0 && CurrentHistoryIndex < HistoryData.Num())
147   Вызывает OnUpdateHistoryData.ExecuteIfBound( HistoryData[CurrentHistoryIndex] )
```

<a id="sym-162342"></a>

## FReferenceViewerHistoryManager::ExecuteJumpToHistory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.cpp, строка 151 · function

```
void FReferenceViewerHistoryManager::ExecuteJumpToHistory(int32 HistoryIndex)
```

AST · строки 151–161

```
153 Если (HistoryIndex >= 0 && HistoryIndex < HistoryData.Num())
156   Записывает в CurrentHistoryIndex значение HistoryIndex
159   Вызывает ApplyCurrentHistoryData()
```

<a id="sym-162343"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.h, строка 19 · prototype

```
DECLARE_DELEGATE_OneParam(FOnApplyHistoryData,const FReferenceViewerHistoryData &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnApplyHistoryData,const FReferenceViewerHistoryData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-162344"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.h, строка 22 · prototype

```
DECLARE_DELEGATE_OneParam(FOnUpdateHistoryData,FReferenceViewerHistoryData &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUpdateHistoryData,FReferenceViewerHistoryData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-162345"></a>

## FReferenceViewerHistoryManager::FReferenceViewerHistoryManager

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.h, строка 29 · prototype

```
FReferenceViewerHistoryManager::FReferenceViewerHistoryManager()
```

[Разбор связанной реализации](symbols-0163.md#sym-162329)

Комментарий исходника

```
Constructor
```

<a id="sym-162346"></a>

## FReferenceViewerHistoryManager::SetOnApplyHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.h, строка 32 · prototype

```
void FReferenceViewerHistoryManager::SetOnApplyHistoryData(const FOnApplyHistoryData & InOnApplyHistoryData)
```

[Разбор связанной реализации](symbols-0163.md#sym-162330)

Комментарий исходника

```
Set the delegate for applying history data
```

<a id="sym-162347"></a>

## FReferenceViewerHistoryManager::SetOnUpdateHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.h, строка 35 · prototype

```
void FReferenceViewerHistoryManager::SetOnUpdateHistoryData(const FOnUpdateHistoryData & InOnUpdateHistoryData)
```

[Разбор связанной реализации](symbols-0163.md#sym-162331)

Комментарий исходника

```
Set the delegate for updating history data
```

<a id="sym-162348"></a>

## FReferenceViewerHistoryManager::GoBack

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.h, строка 38 · prototype

```
bool FReferenceViewerHistoryManager::GoBack()
```

[Разбор связанной реализации](symbols-0163.md#sym-162332)

Комментарий исходника

```
Goes back one history snapshot and returns the history data at that snapshot
```

<a id="sym-162349"></a>

## FReferenceViewerHistoryManager::GoForward

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.h, строка 41 · prototype

```
bool FReferenceViewerHistoryManager::GoForward()
```

[Разбор связанной реализации](symbols-0163.md#sym-162333)

Комментарий исходника

```
Goes forward one history snapshot and returns the history data at that snapshot
```

<a id="sym-162350"></a>

## FReferenceViewerHistoryManager::AddHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.h, строка 44 · prototype

```
void FReferenceViewerHistoryManager::AddHistoryData()
```

[Разбор связанной реализации](symbols-0163.md#sym-162334)

Комментарий исходника

```
Stores new history data.  Called when creating a history snapshot
```

<a id="sym-162351"></a>

## FReferenceViewerHistoryManager::UpdateHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.h, строка 47 · prototype

```
void FReferenceViewerHistoryManager::UpdateHistoryData()
```

[Разбор связанной реализации](symbols-0163.md#sym-162335)

Комментарий исходника

```
Triggers an update for the current history data. This is typically done right before changing the history.
```

<a id="sym-162352"></a>

## FReferenceViewerHistoryManager::CanGoForward

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.h, строка 50 · prototype

```
bool FReferenceViewerHistoryManager::CanGoForward() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162336)

Комментарий исходника

```
Determines if a user can go forward in history
```

<a id="sym-162353"></a>

## FReferenceViewerHistoryManager::CanGoBack

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.h, строка 53 · prototype

```
bool FReferenceViewerHistoryManager::CanGoBack() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162337)

Комментарий исходника

```
Determines if a user can go back in history
```

<a id="sym-162354"></a>

## FReferenceViewerHistoryManager::GetBackHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.h, строка 56 · prototype

```
const FReferenceViewerHistoryData * FReferenceViewerHistoryManager::GetBackHistoryData() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162338)

Комментарий исходника

```
Gets the description of the previous history entry
```

<a id="sym-162355"></a>

## FReferenceViewerHistoryManager::GetForwardHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.h, строка 59 · prototype

```
const FReferenceViewerHistoryData * FReferenceViewerHistoryManager::GetForwardHistoryData() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162339)

Комментарий исходника

```
Gets the description of the next history entry
```

<a id="sym-162356"></a>

## FReferenceViewerHistoryManager::ApplyCurrentHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.h, строка 63 · prototype

```
void FReferenceViewerHistoryManager::ApplyCurrentHistoryData()
```

[Разбор связанной реализации](symbols-0163.md#sym-162340)

Комментарий исходника

```
Notifies the owner to update to the state described by the current history data
```

<a id="sym-162357"></a>

## FReferenceViewerHistoryManager::UpdateCurrentHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.h, строка 66 · prototype

```
void FReferenceViewerHistoryManager::UpdateCurrentHistoryData()
```

[Разбор связанной реализации](symbols-0163.md#sym-162341)

Комментарий исходника

```
Notifies the owner to update the current history data
```

<a id="sym-162358"></a>

## FReferenceViewerHistoryManager::ExecuteJumpToHistory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/HistoryManager.h, строка 69 · prototype

```
void FReferenceViewerHistoryManager::ExecuteJumpToHistory(int32 HistoryIndex)
```

[Разбор связанной реализации](symbols-0163.md#sym-162342)

Комментарий исходника

```
Handler for when a history item is chosen in the GetAvailableHistroyMenuItems list
```

<a id="sym-162359"></a>

## FReferenceViewerFilter::GetColor

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.cpp, строка 12 · function

```
FLinearColor FReferenceViewerFilter::GetColor() const
```

Возвращает результат FLinearColor с аргументами 0.6f, 0.6f, 0.6f, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FLinearColor(0.6f, 0.6f, 0.6f, 1)
```

<a id="sym-162360"></a>

## FReferenceViewerFilter::GetIconName

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.cpp, строка 17 · function

```
FName FReferenceViewerFilter::GetIconName() const
```

AST · строки 17–20

```
19 Возвращает NAME_None
```

<a id="sym-162361"></a>

## FReferenceViewerFilter_ShowCheckedOut::FReferenceViewerFilter_ShowCheckedOut

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.cpp, строка 22 · function

```
FReferenceViewerFilter_ShowCheckedOut::FReferenceViewerFilter_ShowCheckedOut(const TSharedPtr<FFilterCategory> & InCategory)
```

AST · строки 22–25

```
23 Инициализирует — : FReferenceViewerFilter(InCategory)
24 Пустое тело функции.
```

<a id="sym-162362"></a>

## FReferenceViewerFilter_ShowCheckedOut::GetName

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.cpp, строка 27 · function

```
FString FReferenceViewerFilter_ShowCheckedOut::GetName() const
```

Возвращает результат TEXT с аргументами "RefViewer_CheckedOut". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает TEXT("RefViewer_CheckedOut")
```

<a id="sym-162363"></a>

## FReferenceViewerFilter_ShowCheckedOut::GetDisplayName

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.cpp, строка 32 · function

```
FText FReferenceViewerFilter_ShowCheckedOut::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ReferenceViewerFilter_ShowCheckedOutLabel", "Checked Out". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("ReferenceViewerFilter_ShowCheckedOutLabel", "Checked Out")
```

<a id="sym-162364"></a>

## FReferenceViewerFilter_ShowCheckedOut::GetToolTipText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.cpp, строка 37 · function

```
FText FReferenceViewerFilter_ShowCheckedOut::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "ReferenceViewerFilter_ShowCheckedOutTooltip", "Allow display of Checked Out Items.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает LOCTEXT("ReferenceViewerFilter_ShowCheckedOutTooltip", "Allow display of Checked Out Items.")
```

<a id="sym-162365"></a>

## FReferenceViewerFilter_ShowCheckedOut::ActiveStateChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.cpp, строка 42 · function

```
void FReferenceViewerFilter_ShowCheckedOut::ActiveStateChanged(bool bInActive)
```

AST · строки 42–48

```
44 Если (bInActive)
46   Вызывает RequestStatus()
```

<a id="sym-162366"></a>

## FReferenceViewerFilter_ShowCheckedOut::PassesFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.cpp, строка 50 · function

```
bool FReferenceViewerFilter_ShowCheckedOut::PassesFilter(FReferenceNodeInfo & InItem) const
```

AST · строки 50–61

```
52 Если (!ISourceControlModule::Get().IsEnabled())
54   Возвращает false
57 Объявляет — FSourceControlStatePtr SourceControlState = ISourceControlModule::Get().GetProvider().GetState(InItem.AssetData.GetPackage(), EStateCacheUsage::Use);
60 Возвращает SourceControlState.IsValid() && (SourceControlState->IsCheckedOut() || SourceControlState->IsAdded())
```

<a id="sym-162367"></a>

## FReferenceViewerFilter_ShowCheckedOut::RequestStatus

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.cpp, строка 63 · function

```
void FReferenceViewerFilter_ShowCheckedOut::RequestStatus()
```

AST · строки 63–78

```
65 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
66 Если (ISourceControlModule::Get().IsEnabled())
69   Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> UpdateStatusOperation = ISourceControlOperation::Create<FUpdateStatus>();
71   Вызывает UpdateStatusOperation->SetGetOpenedOnly(true)
72   Вызывает SourceControlProvider.Execute( UpdateStatusOperation, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &FReferenceViewerFilter_ShowCheckedOut::SourceControlOperationComplete) )
```

<a id="sym-162368"></a>

## FReferenceViewerFilter_ShowCheckedOut::SourceControlOperationComplete

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.cpp, строка 80 · function

```
void FReferenceViewerFilter_ShowCheckedOut::SourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

Передаёт управление BroadcastChangedEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–85

```
84 Вызывает BroadcastChangedEvent()
```

<a id="sym-162369"></a>

## FReferenceViewerFilter::FReferenceViewerFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.h, строка 14 · function

```
FReferenceViewerFilter::FReferenceViewerFilter(TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 14–16

```
15 Инициализирует — : FFilterBase<FReferenceNodeInfo&>(MoveTemp(InCategory))
16 Пустое тело функции.
```

<a id="sym-162370"></a>

## FReferenceViewerFilter::GetColor

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.h, строка 20 · prototype

```
FLinearColor FReferenceViewerFilter::GetColor() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162359)

Комментарий исходника

```
Returns the color this filter button will be when displayed as a button
```

<a id="sym-162371"></a>

## FReferenceViewerFilter::GetIconName

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.h, строка 23 · prototype

```
FName FReferenceViewerFilter::GetIconName() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162360)

Комментарий исходника

```
Returns the name of the icon to use in menu entries
```

<a id="sym-162372"></a>

## FReferenceViewerFilter::IsInverseFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.h, строка 26 · function

```
bool FReferenceViewerFilter::IsInverseFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–29

```
28 Возвращает false
```

<a id="sym-162373"></a>

## FReferenceViewerFilter::ActiveStateChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.h, строка 32 · function

```
void FReferenceViewerFilter::ActiveStateChanged(bool bActive)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-162374"></a>

## FReferenceViewerFilter::ModifyContextMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.h, строка 35 · function

```
void FReferenceViewerFilter::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-162375"></a>

## FReferenceViewerFilter::SaveSettings

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.h, строка 38 · function

```
void FReferenceViewerFilter::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-162376"></a>

## FReferenceViewerFilter::LoadSettings

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.h, строка 41 · function

```
void FReferenceViewerFilter::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-162377"></a>

## FReferenceViewerFilter_ShowCheckedOut::FReferenceViewerFilter_ShowCheckedOut

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.h, строка 53 · prototype

```
FReferenceViewerFilter_ShowCheckedOut::FReferenceViewerFilter_ShowCheckedOut(const TSharedPtr<FFilterCategory> & InCategory)
```

[Разбор связанной реализации](symbols-0163.md#sym-162361)

<a id="sym-162378"></a>

## FReferenceViewerFilter_ShowCheckedOut::GetName

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.h, строка 56 · prototype

```
FString FReferenceViewerFilter_ShowCheckedOut::GetName() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162362)

Комментарий исходника

```
Returns the system name for this filter
```

<a id="sym-162379"></a>

## FReferenceViewerFilter_ShowCheckedOut::GetDisplayName

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.h, строка 59 · prototype

```
FText FReferenceViewerFilter_ShowCheckedOut::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162363)

Комментарий исходника

```
Returns the human-readable name for this filter
```

<a id="sym-162380"></a>

## FReferenceViewerFilter_ShowCheckedOut::GetToolTipText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.h, строка 62 · prototype

```
FText FReferenceViewerFilter_ShowCheckedOut::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162364)

Комментарий исходника

```
Returns the tooltip for this filter, shown in the filters menu
```

<a id="sym-162381"></a>

## FReferenceViewerFilter_ShowCheckedOut::ActiveStateChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.h, строка 65 · prototype

```
void FReferenceViewerFilter_ShowCheckedOut::ActiveStateChanged(bool bInActive)
```

[Разбор связанной реализации](symbols-0163.md#sym-162365)

Комментарий исходника

```
Notification that the filter became active or inactive
```

<a id="sym-162382"></a>

## FReferenceViewerFilter_ShowCheckedOut::PassesFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.h, строка 67 · prototype

```
bool FReferenceViewerFilter_ShowCheckedOut::PassesFilter(FReferenceNodeInfo & InItem) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162366)

<a id="sym-162383"></a>

## FReferenceViewerFilter_ShowCheckedOut::RequestStatus

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.h, строка 71 · prototype

```
void FReferenceViewerFilter_ShowCheckedOut::RequestStatus()
```

[Разбор связанной реализации](symbols-0163.md#sym-162367)

Комментарий исходника

```
Request the source control status for this filter
```

<a id="sym-162384"></a>

## FReferenceViewerFilter_ShowCheckedOut::SourceControlOperationComplete

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerFilters.h, строка 74 · prototype

```
void FReferenceViewerFilter_ShowCheckedOut::SourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0163.md#sym-162368)

Комментарий исходника

```
Callback when source control operation has completed
```

<a id="sym-162385"></a>

## ParseDependencyPinCategory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 40 · function

```
EDependencyPinCategory ParseDependencyPinCategory(FName PinCategory)
```

AST · строки 40–62

```
42 Если (PinCategory == UE::DependencyPinCategory::NameHardUsedInGame)
44   Возвращает EDependencyPinCategory::LinkEndActive | EDependencyPinCategory::LinkTypeHard | EDependencyPinCategory::LinkTypeUsedInGame
46 Иначе
46   Если (PinCategory == UE::DependencyPinCategory::NameHardEditorOnly)
48     Возвращает EDependencyPinCategory::LinkEndActive | EDependencyPinCategory::LinkTypeHard
50   Иначе
50     Если (PinCategory == UE::DependencyPinCategory::NameSoftUsedInGame)
52       Возвращает EDependencyPinCategory::LinkEndActive | EDependencyPinCategory::LinkTypeUsedInGame
54     Иначе
54       Если (PinCategory == UE::DependencyPinCategory::NameSoftEditorOnly)
56         Возвращает EDependencyPinCategory::LinkEndActive
58       Иначе
60         Возвращает EDependencyPinCategory::LinkEndPassive
```

<a id="sym-162386"></a>

## GetName

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 64 · function

```
FName GetName(EDependencyPinCategory Category)
```

AST · строки 64–84

```
66 Если ((Category & EDependencyPinCategory::LinkEndMask) == EDependencyPinCategory::LinkEndPassive)
68   Возвращает UE::DependencyPinCategory::NamePassive
70 Иначе
72   Выбор ветви — switch (Category & EDependencyPinCategory::LinkTypeMask)
74     Ветка EDependencyPinCategory::LinkTypeHard | EDependencyPinCategory::LinkTypeUsedInGame
75       Возвращает UE::DependencyPinCategory::NameHardUsedInGame
76     Ветка EDependencyPinCategory::LinkTypeHard
77       Возвращает UE::DependencyPinCategory::NameHardEditorOnly
78     Ветка EDependencyPinCategory::LinkTypeUsedInGame
79       Возвращает UE::DependencyPinCategory::NameSoftUsedInGame
80     Ветка default
81       Возвращает UE::DependencyPinCategory::NameSoftEditorOnly
```

<a id="sym-162387"></a>

## GetColor

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 87 · function

```
FLinearColor GetColor(EDependencyPinCategory Category)
```

AST · строки 87–107

```
89 Если ((Category & EDependencyPinCategory::LinkEndMask) == EDependencyPinCategory::LinkEndPassive)
91   Возвращает UE::DependencyPinCategory::ColorPassive
93 Иначе
95   Выбор ветви — switch (Category & EDependencyPinCategory::LinkTypeMask)
97     Ветка EDependencyPinCategory::LinkTypeHard | EDependencyPinCategory::LinkTypeUsedInGame
98       Возвращает UE::DependencyPinCategory::ColorHardUsedInGame
99     Ветка EDependencyPinCategory::LinkTypeHard
100       Возвращает UE::DependencyPinCategory::ColorHardEditorOnly
101     Ветка EDependencyPinCategory::LinkTypeUsedInGame
102       Возвращает UE::DependencyPinCategory::ColorSoftUsedInGame
103     Ветка default
104       Возвращает UE::DependencyPinCategory::ColorSoftEditorOnly
```

<a id="sym-162388"></a>

## FReferenceViewerConnectionDrawingPolicy::FReferenceViewerConnectionDrawingPolicy

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 113 · function

```
FReferenceViewerConnectionDrawingPolicy::FReferenceViewerConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements)
```

AST · строки 113–116

```
114 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements)
115 Пустое тело функции.
```

<a id="sym-162389"></a>

## FReferenceViewerConnectionDrawingPolicy::ComputeSplineTangent

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 118 · function

```
FVector2f FReferenceViewerConnectionDrawingPolicy::ComputeSplineTangent(const FVector2f & Start,const FVector2f & End) const
```

AST · строки 118–122

```
120 Объявляет — const int32 Tension = FMath::Abs<int32>(Start.X - End.X);
121 Возвращает Tension * FVector2f(1.0f, 0)
```

<a id="sym-162390"></a>

## FReferenceViewerConnectionDrawingPolicy::DetermineWiringStyle

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 124 · function

```
void FReferenceViewerConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 124–131

```
126 Объявляет — EDependencyPinCategory OutputCategory = ParseDependencyPinCategory(OutputPin->PinType.PinCategory);
127 Объявляет — EDependencyPinCategory InputCategory = ParseDependencyPinCategory(InputPin->PinType.PinCategory);
129 Объявляет — EDependencyPinCategory Category = !!(OutputCategory & EDependencyPinCategory::LinkEndActive) ? OutputCategory : InputCategory;
130 Записывает в Params.WireColor значение GetColor(Category)
```

<a id="sym-162391"></a>

## UReferenceViewerSchema::UReferenceViewerSchema

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 137 · function

```
UReferenceViewerSchema::UReferenceViewerSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 137–140

```
138 Инициализирует — : Super(ObjectInitializer)
139 Пустое тело функции.
```

<a id="sym-162392"></a>

## UReferenceViewerSchema::GetContextMenuActions

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 142 · function

```
void UReferenceViewerSchema::GetContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 142–209

```
145 Объявляет — FToolMenuSection& Section = Menu->AddSection(TEXT("Asset"), NSLOCTEXT("ReferenceViewerSchema", "AssetSectionLabel", "Asset"));
146 Вызывает Section.AddMenuEntry(FGlobalEditorCommonCommands::Get().FindInContentBrowser)
147 Вызывает Section.AddMenuEntry(FAssetManagerEditorCommands::Get().OpenSelectedInAssetEditor)
151 Объявляет — FToolMenuSection& Section = Menu->AddSection(TEXT("Misc"), NSLOCTEXT("ReferenceViewerSchema", "MiscSectionLabel", "Misc"));
152 Вызывает Section.AddMenuEntry(FAssetManagerEditorCommands::Get().ZoomToFit)
153 Вызывает Section.AddMenuEntry(FAssetManagerEditorCommands::Get().ReCenterGraph)
155 Объявляет — TArray<TSharedPtr<ICollectionContainer>> CollectionContainers;
156 Вызывает FCollectionManagerModule::GetModule().Get().GetVisibleCollectionContainers(CollectionContainers)
158 Если (!CollectionContainers.IsEmpty())
160   Объявляет — TWeakPtr<SReferenceViewer> ReferenceViewer;
161   Объявляет — const UEdGraph_ReferenceViewer* Graph = Cast<const UEdGraph_ReferenceViewer>(ToRawPtr(Context->Graph));
162   Если (Graph != nullptr)
164     Записывает в ReferenceViewer значение Graph->GetReferenceViewer()
167   Вызывает Section.AddSubMenu( "MakeCollectionWith", NSLOCTEXT("ReferenceViewerSchema", "MakeCollectionWithTitle", "Make Collection with"), NSLOCTEXT("ReferenceViewerSchema", "MakeCollectionWithTooltip", "Makes a collection with either the referencers or dependencies of the selected nodes."), FNewToolMenuDelegate::CreateUObject(this, &UReferenceViewerSchema::GetMakeCollectionWithSubMenu, MoveTemp(ReferenceViewer), MoveTemp(CollectionContainers)) )
177 Объявляет — FToolMenuSection& Section = Menu->AddSection(TEXT("References"), NSLOCTEXT("ReferenceViewerSchema", "ReferencesSectionLabel", "References"));
178 Вызывает Section.AddMenuEntry(FAssetManagerEditorCommands::Get().CopyReferencedObjects)
179 Вызывает Section.AddMenuEntry(FAssetManagerEditorCommands::Get().CopyReferencingObjects)
180 Вызывает Section.AddMenuEntry(FAssetManagerEditorCommands::Get().ShowReferencedObjects)
181 Вызывает Section.AddMenuEntry(FAssetManagerEditorCommands::Get().ShowReferencingObjects)
182 Вызывает Section.AddMenuEntry(FAssetManagerEditorCommands::Get().ResolveReferencingProperties)
183 Вызывает Section.AddMenuEntry(FAssetManagerEditorCommands::Get().ShowReferenceTree)
184 Вызывает Section.AddMenuEntry(FAssetManagerEditorCommands::Get().ViewSizeMap)
186 Объявляет — FToolMenuEntry ViewAssetAuditEntry = FToolMenuEntry::InitMenuEntry(FAssetManagerEditorCommands::Get().ViewAssetAudit);
187 Записывает в ViewAssetAuditEntry.Name значение TEXT("ContextMenu")
188 Вызывает Section.AddEntry(ViewAssetAuditEntry)
192 Если (IAssetManagerEditorModule::IsAvailable())
194   Объявляет — const TArray<TSharedPtr<FUICommandInfo>> &CommandInfoList = IAssetManagerEditorModule::Get().GetRegisteredAdditionalReferenceViewerCommands();
196   Если (CommandInfoList.Num() > 0)
198     Объявляет — FToolMenuSection& Section = Menu->AddSection(TEXT("Extensions"), NSLOCTEXT("ReferenceViewerSchema", "ExtensionsSectionLabel", "Extensions"));
200     Перебор — for (TSharedPtr<FUICommandInfo> Entry : CommandInfoList)
202       Если (Entry.IsValid())
204         Вызывает Section.AddMenuEntry(Entry)
```

<a id="sym-162393"></a>

## UReferenceViewerSchema::GetPinTypeColor

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 211 · function

```
FLinearColor UReferenceViewerSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 211–214

```
213 Возвращает GetColor(ParseDependencyPinCategory(PinType.PinCategory))
```

<a id="sym-162394"></a>

## UReferenceViewerSchema::BreakPinLinks

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 216 · function

```
void UReferenceViewerSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

AST · строки 216–219

```
217 Пустое тело функции.
```

<a id="sym-162395"></a>

## UReferenceViewerSchema::BreakSinglePinLink

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 221 · function

```
void UReferenceViewerSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

AST · строки 221–224

```
222 Пустое тело функции.
```

<a id="sym-162396"></a>

## UReferenceViewerSchema::MovePinLinks

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 226 · function

```
FPinConnectionResponse UReferenceViewerSchema::MovePinLinks(UEdGraphPin & MoveFromPin,UEdGraphPin & MoveToPin,bool bIsIntermediateMove,bool bNotifyLinkedNodes) const
```

AST · строки 226–230

```
229 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, FString())
```

<a id="sym-162397"></a>

## UReferenceViewerSchema::CopyPinLinks

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 232 · function

```
FPinConnectionResponse UReferenceViewerSchema::CopyPinLinks(UEdGraphPin & CopyFromPin,UEdGraphPin & CopyToPin,bool bIsIntermediateCopy) const
```

AST · строки 232–236

```
235 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, FString())
```

<a id="sym-162398"></a>

## UReferenceViewerSchema::CreateConnectionDrawingPolicy

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 238 · function

```
FConnectionDrawingPolicy * UReferenceViewerSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

AST · строки 238–241

```
240 Возвращает new FReferenceViewerConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements)
```

<a id="sym-162399"></a>

## UReferenceViewerSchema::DroppedAssetsOnGraph

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 243 · function

```
void UReferenceViewerSchema::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

AST · строки 243–249

```
245 Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
247 Вызывает IAssetManagerEditorModule::ExtractAssetIdentifiersFromAssetDataList(Assets, AssetIdentifiers)
248 Вызывает IAssetManagerEditorModule::Get().OpenReferenceViewerUI(AssetIdentifiers)
```

<a id="sym-162400"></a>

## UReferenceViewerSchema::GetAssetsGraphHoverMessage

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 251 · function

```
void UReferenceViewerSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

Выполняет присваивание OutOkIcon из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–254

```
253 Записывает в OutOkIcon значение true
```

<a id="sym-162401"></a>

## UReferenceViewerSchema::GetMakeCollectionWithSubMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 256 · function

```
void UReferenceViewerSchema::GetMakeCollectionWithSubMenu(UToolMenu * Menu,TWeakPtr<SReferenceViewer> ReferenceViewer,TArray<TSharedPtr<ICollectionContainer>> CollectionContainers) const
```

AST · строки 256–296

```
258 Объявляет — const TSharedRef<ICollectionContainer>& ProjectCollectionContainer = FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer();
260 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
262 Объявляет — auto CreateSubMenu = [this, &ReferenceViewer, &CollectionContainers, &ProjectCollectionContainer](bool bReferencers) { if (!ReferenceViewer.IsValid() || CollectionContainers.Num() == 1) { if (!ReferenceViewer.IsValid() || CollectionContainers[0] == ProjectCollectionContainer) { // Use the command version to show key bindings. return FNewToolMenuDelegate::CreateUObject(this, &UReferenceViewerSchema::GetMakeCollectionWithReferencersOrDependenciesSubMenu, bReferencers); } else { return FNewToolMenuDelegate::CreateUObject(this, &UReferenceViewerSchema::GetMakeCollectionWithReferencersOrDependenciesSubMenu, ReferenceViewer, CollectionContainers[0], bReferencers); } } else { // Create a sub menu to select the collection container. return FNewToolMenuDelegate::CreateUObject(this, &UReferenceViewerSchema::GetMakeCollectionWithCollectionContainersSubMenu, ReferenceViewer, CollectionContainers, bReferencers); } };
283 Вызывает Section.AddSubMenu( "MakeCollectionWithReferencers", NSLOCTEXT("ReferenceViewerSchema", "MakeCollectionWithReferencersTitle", "Referencers <-"), NSLOCTEXT("ReferenceViewerSchema", "MakeCollectionWithReferencersTooltip", "Makes a collection with assets one connection to the left of selected nodes."), CreateSubMenu(true) )
290 Вызывает Section.AddSubMenu( "MakeCollectionWithDependencies", NSLOCTEXT("ReferenceViewerSchema", "MakeCollectionWithDependenciesTitle", "Dependencies ->"), NSLOCTEXT("ReferenceViewerSchema", "MakeCollectionWithDependenciesTooltip", "Makes a collection with assets one connection to the right of selected nodes."), CreateSubMenu(false) )
```

<a id="sym-162402"></a>

## UReferenceViewerSchema::GetMakeCollectionWithSubMenu::__anon7505ba8b0102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 263 · function

```
UReferenceViewerSchema::GetMakeCollectionWithSubMenu::__anon7505ba8b0102(bool bReferencers)
```

Лямбда AST · строки 263–281

```
262 Захват лямбды — [this, &ReferenceViewer, &CollectionContainers, &ProjectCollectionContainer]
264 Если (!ReferenceViewer.IsValid() || CollectionContainers.Num() == 1)
266   Если (!ReferenceViewer.IsValid() || CollectionContainers[0] == ProjectCollectionContainer)
269     Возвращает FNewToolMenuDelegate::CreateUObject(this, &UReferenceViewerSchema::GetMakeCollectionWithReferencersOrDependenciesSubMenu, bReferencers)
271   Иначе
273     Возвращает FNewToolMenuDelegate::CreateUObject(this, &UReferenceViewerSchema::GetMakeCollectionWithReferencersOrDependenciesSubMenu, ReferenceViewer, CollectionContainers[0], bReferencers)
276 Иначе
279   Возвращает FNewToolMenuDelegate::CreateUObject(this, &UReferenceViewerSchema::GetMakeCollectionWithCollectionContainersSubMenu, ReferenceViewer, CollectionContainers, bReferencers)
```

<a id="sym-162403"></a>

## UReferenceViewerSchema::GetMakeCollectionWithCollectionContainersSubMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 298 · function

```
void UReferenceViewerSchema::GetMakeCollectionWithCollectionContainersSubMenu(UToolMenu * Menu,TWeakPtr<SReferenceViewer> ReferenceViewer,TArray<TSharedPtr<ICollectionContainer>> CollectionContainers,bool bReferencers) const
```

AST · строки 298–322

```
300 Объявляет — const TSharedRef<ICollectionContainer>& ProjectCollectionContainer = FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer();
302 Объявляет — FToolMenuSection& Section = Menu->AddSection(NAME_None, NSLOCTEXT("ReferenceViewerSchema", "MakeCollectionWithCollectionContainersMenuHeading", "Collection Containers"));
304 Перебор — for (const TSharedPtr<ICollectionContainer>& CollectionContainer : CollectionContainers)
306   Объявляет — FNewToolMenuDelegate SubMenu;
307   Если (CollectionContainer == ProjectCollectionContainer)
310     Записывает в SubMenu значение FNewToolMenuDelegate::CreateUObject(this, &UReferenceViewerSchema::GetMakeCollectionWithReferencersOrDependenciesSubMenu, bReferencers)
312   Иначе
314     Записывает в SubMenu значение FNewToolMenuDelegate::CreateUObject(this, &UReferenceViewerSchema::GetMakeCollectionWithReferencersOrDependenciesSubMenu, ReferenceViewer, CollectionContainer, bReferencers)
316   Вызывает Section.AddSubMenu( NAME_None, CollectionContainer->GetCollectionSource()->GetTitle(), TAttribute<FText>(), MoveTemp(SubMenu))
```

<a id="sym-162404"></a>

## UReferenceViewerSchema::GetMakeCollectionWithReferencersOrDependenciesSubMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 324 · function

```
void UReferenceViewerSchema::GetMakeCollectionWithReferencersOrDependenciesSubMenu(UToolMenu * Menu,bool bReferencers) const
```

AST · строки 324–364

```
326 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
328 Если (bReferencers)
330   Вызывает Section.AddMenuEntry(FAssetManagerEditorCommands::Get().MakeLocalCollectionWithReferencers, ECollectionShareType::ToText(ECollectionShareType::CST_Local), ECollectionShareType::GetDescription(ECollectionShareType::CST_Local), FSlateIcon(FAppStyle::GetAppStyleSetName(), ECollectionShareType::GetIconStyleName(ECollectionShareType::CST_Local)) )
335   Вызывает Section.AddMenuEntry(FAssetManagerEditorCommands::Get().MakePrivateCollectionWithReferencers, ECollectionShareType::ToText(ECollectionShareType::CST_Private), ECollectionShareType::GetDescription(ECollectionShareType::CST_Private), FSlateIcon(FAppStyle::GetAppStyleSetName(), ECollectionShareType::GetIconStyleName(ECollectionShareType::CST_Private)) )
340   Вызывает Section.AddMenuEntry(FAssetManagerEditorCommands::Get().MakeSharedCollectionWithReferencers, ECollectionShareType::ToText(ECollectionShareType::CST_Shared), ECollectionShareType::GetDescription(ECollectionShareType::CST_Shared), FSlateIcon(FAppStyle::GetAppStyleSetName(), ECollectionShareType::GetIconStyleName(ECollectionShareType::CST_Shared)) )
346 Иначе
348   Вызывает Section.AddMenuEntry(FAssetManagerEditorCommands::Get().MakeLocalCollectionWithDependencies, ECollectionShareType::ToText(ECollectionShareType::CST_Local), ECollectionShareType::GetDescription(ECollectionShareType::CST_Local), FSlateIcon(FAppStyle::GetAppStyleSetName(), ECollectionShareType::GetIconStyleName(ECollectionShareType::CST_Local)) )
353   Вызывает Section.AddMenuEntry(FAssetManagerEditorCommands::Get().MakePrivateCollectionWithDependencies, ECollectionShareType::ToText(ECollectionShareType::CST_Private), ECollectionShareType::GetDescription(ECollectionShareType::CST_Private), FSlateIcon(FAppStyle::GetAppStyleSetName(), ECollectionShareType::GetIconStyleName(ECollectionShareType::CST_Private)) )
358   Вызывает Section.AddMenuEntry(FAssetManagerEditorCommands::Get().MakeSharedCollectionWithDependencies, ECollectionShareType::ToText(ECollectionShareType::CST_Shared), ECollectionShareType::GetDescription(ECollectionShareType::CST_Shared), FSlateIcon(FAppStyle::GetAppStyleSetName(), ECollectionShareType::GetIconStyleName(ECollectionShareType::CST_Shared)) )
```

<a id="sym-162405"></a>

## UReferenceViewerSchema::GetMakeCollectionWithReferencersOrDependenciesSubMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSchema.cpp, строка 366 · function

```
void UReferenceViewerSchema::GetMakeCollectionWithReferencersOrDependenciesSubMenu(UToolMenu * Menu,TWeakPtr<SReferenceViewer> ReferenceViewer,TSharedPtr<ICollectionContainer> CollectionContainer,bool bReferencers) const
```

AST · строки 366–400

```
368 Объявляет — TSharedPtr<SReferenceViewer> PinnedReferenceViewer = ReferenceViewer.Pin();
369 Если (!PinnedReferenceViewer)
371   Завершает вызов без значения
374 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
376 Вызывает Section.AddMenuEntry(NAME_None, ECollectionShareType::ToText(ECollectionShareType::CST_Local), ECollectionShareType::GetDescription(ECollectionShareType::CST_Local), FSlateIcon(FAppStyle::GetAppStyleSetName(), ECollectionShareType::GetIconStyleName(ECollectionShareType::CST_Local)), FToolUIActionChoice(FUIAction( FExecuteAction::CreateSP(PinnedReferenceViewer.ToSharedRef(), &SReferenceViewer::MakeCollectionWithReferencersOrDependencies, CollectionContainer, ECollectionShareType::CST_Local, bReferencers), FCanExecuteAction::CreateSP(PinnedReferenceViewer.ToSharedRef(), &SReferenceViewer::CanMakeCollectionWithReferencersOrDependencies, CollectionContainer, ECollectionShareType::CST_Local))) )
384 Вызывает Section.AddMenuEntry(NAME_None, ECollectionShareType::ToText(ECollectionShareType::CST_Private), ECollectionShareType::GetDescription(ECollectionShareType::CST_Private), FSlateIcon(FAppStyle::GetAppStyleSetName(), ECollectionShareType::GetIconStyleName(ECollectionShareType::CST_Private)), FToolUIActionChoice(FUIAction( FExecuteAction::CreateSP(PinnedReferenceViewer.ToSharedRef(), &SReferenceViewer::MakeCollectionWithReferencersOrDependencies, CollectionContainer, ECollectionShareType::CST_Private, bReferencers), FCanExecuteAction::CreateSP(PinnedReferenceViewer.ToSharedRef(), &SReferenceViewer::CanMakeCollectionWithReferencersOrDependencies, CollectionContainer, ECollectionShareType::CST_Private))) )
392 Вызывает Section.AddMenuEntry(NAME_None, ECollectionShareType::ToText(ECollectionShareType::CST_Shared), ECollectionShareType::GetDescription(ECollectionShareType::CST_Shared), FSlateIcon(FAppStyle::GetAppStyleSetName(), ECollectionShareType::GetIconStyleName(ECollectionShareType::CST_Shared)), FToolUIActionChoice(FUIAction( FExecuteAction::CreateSP(PinnedReferenceViewer.ToSharedRef(), &SReferenceViewer::MakeCollectionWithReferencersOrDependencies, CollectionContainer, ECollectionShareType::CST_Shared, bReferencers), FCanExecuteAction::CreateSP(PinnedReferenceViewer.ToSharedRef(), &SReferenceViewer::CanMakeCollectionWithReferencersOrDependencies, CollectionContainer, ECollectionShareType::CST_Shared))) )
```

<a id="sym-162406"></a>

## UReferenceViewerSettings::IsSearchDepthLimited

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 7 · function

```
bool UReferenceViewerSettings::IsSearchDepthLimited() const
```

AST · строки 7–10

```
9 Возвращает bLimitSearchDepth
```

<a id="sym-162407"></a>

## UReferenceViewerSettings::IsShowSoftReferences

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 12 · function

```
bool UReferenceViewerSettings::IsShowSoftReferences() const
```

AST · строки 12–15

```
14 Возвращает bIsShowSoftReferences
```

<a id="sym-162408"></a>

## UReferenceViewerSettings::IsShowHardReferences

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 17 · function

```
bool UReferenceViewerSettings::IsShowHardReferences() const
```

AST · строки 17–20

```
19 Возвращает bIsShowHardReferences
```

<a id="sym-162409"></a>

## UReferenceViewerSettings::IsShowFilteredPackagesOnly

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 22 · function

```
bool UReferenceViewerSettings::IsShowFilteredPackagesOnly() const
```

AST · строки 22–25

```
24 Возвращает bIsShowFilteredPackagesOnly
```

<a id="sym-162410"></a>

## UReferenceViewerSettings::IsCompactMode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 27 · function

```
bool UReferenceViewerSettings::IsCompactMode() const
```

AST · строки 27–30

```
29 Возвращает bIsCompactMode
```

<a id="sym-162411"></a>

## UReferenceViewerSettings::IsShowExternalReferencers

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 32 · function

```
bool UReferenceViewerSettings::IsShowExternalReferencers() const
```

AST · строки 32–35

```
34 Возвращает bIsShowExternalReferencers
```

<a id="sym-162412"></a>

## UReferenceViewerSettings::IsShowDuplicates

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 37 · function

```
bool UReferenceViewerSettings::IsShowDuplicates() const
```

AST · строки 37–40

```
39 Возвращает bIsShowDuplicates
```

<a id="sym-162413"></a>

## UReferenceViewerSettings::GetEditorOnlyReferenceFilterType

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 42 · function

```
EEditorOnlyReferenceFilterType UReferenceViewerSettings::GetEditorOnlyReferenceFilterType() const
```

AST · строки 42–45

```
44 Возвращает EditorOnlyReferenceFilterType
```

<a id="sym-162414"></a>

## UReferenceViewerSettings::IsShowManagementReferences

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 47 · function

```
bool UReferenceViewerSettings::IsShowManagementReferences() const
```

AST · строки 47–50

```
49 Возвращает bIsShowManagementReferences
```

<a id="sym-162415"></a>

## UReferenceViewerSettings::IsShowSearchableNames

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 52 · function

```
bool UReferenceViewerSettings::IsShowSearchableNames() const
```

AST · строки 52–55

```
54 Возвращает bIsShowSearchableNames
```

<a id="sym-162416"></a>

## UReferenceViewerSettings::IsShowCodePackages

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 57 · function

```
bool UReferenceViewerSettings::IsShowCodePackages() const
```

AST · строки 57–60

```
59 Возвращает bIsShowCodePackages
```

<a id="sym-162417"></a>

## UReferenceViewerSettings::IsShowReferencers

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 62 · function

```
bool UReferenceViewerSettings::IsShowReferencers() const
```

AST · строки 62–65

```
64 Возвращает bIsShowReferencers
```

<a id="sym-162418"></a>

## UReferenceViewerSettings::IsShowDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 67 · function

```
bool UReferenceViewerSettings::IsShowDependencies() const
```

AST · строки 67–70

```
69 Возвращает bIsShowDependencies
```

<a id="sym-162419"></a>

## UReferenceViewerSettings::SetSearchDepthLimitEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 72 · function

```
void UReferenceViewerSettings::SetSearchDepthLimitEnabled(bool bNewEnabled)
```

AST · строки 72–76

```
74 Записывает в bLimitSearchDepth значение bNewEnabled
75 Вызывает SaveConfig()
```

<a id="sym-162420"></a>

## UReferenceViewerSettings::SetShowSoftReferencesEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 78 · function

```
void UReferenceViewerSettings::SetShowSoftReferencesEnabled(bool bNewEnabled)
```

AST · строки 78–82

```
80 Записывает в bIsShowSoftReferences значение bNewEnabled
81 Вызывает SaveConfig()
```

<a id="sym-162421"></a>

## UReferenceViewerSettings::SetShowHardReferencesEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 84 · function

```
void UReferenceViewerSettings::SetShowHardReferencesEnabled(bool bNewEnabled)
```

AST · строки 84–88

```
86 Записывает в bIsShowHardReferences значение bNewEnabled
87 Вызывает SaveConfig()
```

<a id="sym-162422"></a>

## UReferenceViewerSettings::SetShowFilteredPackagesOnlyEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 90 · function

```
void UReferenceViewerSettings::SetShowFilteredPackagesOnlyEnabled(bool bNewEnabled)
```

AST · строки 90–94

```
92 Записывает в bIsShowFilteredPackagesOnly значение bNewEnabled
93 Вызывает SaveConfig()
```

<a id="sym-162423"></a>

## UReferenceViewerSettings::SetCompactModeEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 96 · function

```
void UReferenceViewerSettings::SetCompactModeEnabled(bool bNewEnabled)
```

AST · строки 96–100

```
98 Записывает в bIsCompactMode значение bNewEnabled
99 Вызывает SaveConfig()
```

<a id="sym-162424"></a>

## UReferenceViewerSettings::SetShowExternalReferencersEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 102 · function

```
void UReferenceViewerSettings::SetShowExternalReferencersEnabled(bool bEnabled)
```

AST · строки 102–106

```
104 Записывает в bIsShowExternalReferencers значение bEnabled
105 Вызывает SaveConfig()
```

<a id="sym-162425"></a>

## UReferenceViewerSettings::SetShowDuplicatesEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 108 · function

```
void UReferenceViewerSettings::SetShowDuplicatesEnabled(bool bNewEnabled)
```

AST · строки 108–112

```
110 Записывает в bIsShowDuplicates значение bNewEnabled
111 Вызывает SaveConfig()
```

<a id="sym-162426"></a>

## UReferenceViewerSettings::SetEditorOnlyReferenceFilterType

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 114 · function

```
void UReferenceViewerSettings::SetEditorOnlyReferenceFilterType(EEditorOnlyReferenceFilterType Value)
```

AST · строки 114–118

```
116 Записывает в EditorOnlyReferenceFilterType значение Value
117 Вызывает SaveConfig()
```

<a id="sym-162427"></a>

## UReferenceViewerSettings::SetShowManagementReferencesEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 120 · function

```
void UReferenceViewerSettings::SetShowManagementReferencesEnabled(bool bNewEnabled)
```

AST · строки 120–124

```
122 Записывает в bIsShowManagementReferences значение bNewEnabled
123 Вызывает SaveConfig()
```

<a id="sym-162428"></a>

## UReferenceViewerSettings::SetShowSearchableNames

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 126 · function

```
void UReferenceViewerSettings::SetShowSearchableNames(bool bNewEnabled)
```

AST · строки 126–130

```
128 Записывает в bIsShowSearchableNames значение bNewEnabled
129 Вызывает SaveConfig()
```

<a id="sym-162429"></a>

## UReferenceViewerSettings::SetShowCodePackages

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 132 · function

```
void UReferenceViewerSettings::SetShowCodePackages(bool bNewEnabled)
```

AST · строки 132–136

```
134 Записывает в bIsShowCodePackages значение bNewEnabled
135 Вызывает SaveConfig()
```

<a id="sym-162430"></a>

## UReferenceViewerSettings::SetShowReferencers

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 138 · function

```
void UReferenceViewerSettings::SetShowReferencers(const bool bNewEnabled)
```

AST · строки 138–142

```
140 Записывает в bIsShowReferencers значение bNewEnabled
141 Вызывает SaveConfig()
```

<a id="sym-162431"></a>

## UReferenceViewerSettings::SetShowDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 144 · function

```
void UReferenceViewerSettings::SetShowDependencies(const bool bNewEnabled)
```

AST · строки 144–148

```
146 Записывает в bIsShowDependencies значение bNewEnabled
147 Вызывает SaveConfig()
```

<a id="sym-162432"></a>

## UReferenceViewerSettings::GetSearchDependencyDepthLimit

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 150 · function

```
int32 UReferenceViewerSettings::GetSearchDependencyDepthLimit() const
```

AST · строки 150–153

```
152 Возвращает MaxSearchDependencyDepth
```

<a id="sym-162433"></a>

## UReferenceViewerSettings::SetSearchDependencyDepthLimit

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 155 · function

```
void UReferenceViewerSettings::SetSearchDependencyDepthLimit(int32 NewDepthLimit,bool bSaveConfig)
```

AST · строки 155–162

```
157 Записывает в MaxSearchDependencyDepth значение FMath::Max(NewDepthLimit, 0)
158 Если (bSaveConfig)
160   Вызывает SaveConfig()
```

<a id="sym-162434"></a>

## UReferenceViewerSettings::GetSearchReferencerDepthLimit

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 164 · function

```
int32 UReferenceViewerSettings::GetSearchReferencerDepthLimit() const
```

AST · строки 164–167

```
166 Возвращает MaxSearchReferencerDepth
```

<a id="sym-162435"></a>

## UReferenceViewerSettings::SetSearchReferencerDepthLimit

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 169 · function

```
void UReferenceViewerSettings::SetSearchReferencerDepthLimit(int32 NewDepthLimit,bool bSaveConfig)
```

AST · строки 169–176

```
171 Записывает в MaxSearchReferencerDepth значение FMath::Max(NewDepthLimit, 0)
172 Если (bSaveConfig)
174   Вызывает SaveConfig()
```

<a id="sym-162436"></a>

## UReferenceViewerSettings::GetSearchBreadthLimit

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 178 · function

```
int32 UReferenceViewerSettings::GetSearchBreadthLimit() const
```

AST · строки 178–181

```
180 Возвращает MaxSearchBreadth
```

<a id="sym-162437"></a>

## UReferenceViewerSettings::SetSearchBreadthLimit

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 183 · function

```
void UReferenceViewerSettings::SetSearchBreadthLimit(int32 NewBreadthLimit)
```

AST · строки 183–187

```
185 Записывает в MaxSearchBreadth значение FMath::Max(NewBreadthLimit, 0)
186 Вызывает SaveConfig()
```

<a id="sym-162438"></a>

## UReferenceViewerSettings::GetEnableCollectionFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 189 · function

```
bool UReferenceViewerSettings::GetEnableCollectionFilter() const
```

AST · строки 189–192

```
191 Возвращает bEnableCollectionFilter
```

<a id="sym-162439"></a>

## UReferenceViewerSettings::SetEnableCollectionFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 194 · function

```
void UReferenceViewerSettings::SetEnableCollectionFilter(bool bEnabled)
```

AST · строки 194–198

```
196 Записывает в bEnableCollectionFilter значение bEnabled
197 Вызывает SaveConfig()
```

<a id="sym-162440"></a>

## UReferenceViewerSettings::GetEnablePluginFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 200 · function

```
bool UReferenceViewerSettings::GetEnablePluginFilter() const
```

AST · строки 200–203

```
202 Возвращает bEnablePluginFilter
```

<a id="sym-162441"></a>

## UReferenceViewerSettings::SetEnablePluginFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 205 · function

```
void UReferenceViewerSettings::SetEnablePluginFilter(bool bEnabled)
```

AST · строки 205–209

```
207 Записывает в bEnablePluginFilter значение bEnabled
208 Вызывает SaveConfig()
```

<a id="sym-162442"></a>

## UReferenceViewerSettings::IsShowPath

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 211 · function

```
bool UReferenceViewerSettings::IsShowPath() const
```

AST · строки 211–214

```
213 Возвращает bIsShowPath
```

<a id="sym-162443"></a>

## UReferenceViewerSettings::SetShowPathEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 216 · function

```
void UReferenceViewerSettings::SetShowPathEnabled(bool bEnabled)
```

AST · строки 216–220

```
218 Записывает в bIsShowPath значение bEnabled
219 Вызывает SaveConfig()
```

<a id="sym-162444"></a>

## UReferenceViewerSettings::GetFiltersEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 222 · function

```
bool UReferenceViewerSettings::GetFiltersEnabled() const
```

AST · строки 222–225

```
224 Возвращает bFiltersEnabled
```

<a id="sym-162445"></a>

## UReferenceViewerSettings::SetFiltersEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 227 · function

```
void UReferenceViewerSettings::SetFiltersEnabled(bool bNewEnabled)
```

AST · строки 227–231

```
229 Записывает в bFiltersEnabled значение bNewEnabled
230 Вызывает SaveConfig()
```

<a id="sym-162446"></a>

## UReferenceViewerSettings::GetFindPathEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 233 · function

```
bool UReferenceViewerSettings::GetFindPathEnabled() const
```

AST · строки 233–236

```
235 Возвращает bFindPathEnabled
```

<a id="sym-162447"></a>

## UReferenceViewerSettings::SetFindPathEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 238 · function

```
void UReferenceViewerSettings::SetFindPathEnabled(bool bNewEnabled)
```

AST · строки 238–242

```
240 Записывает в bFindPathEnabled значение bNewEnabled
241 Вызывает SaveConfig()
```

<a id="sym-162448"></a>

## UReferenceViewerSettings::AutoUpdateFilters

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 244 · function

```
bool UReferenceViewerSettings::AutoUpdateFilters() const
```

AST · строки 244–247

```
246 Возвращает bAutoUpdateFilters
```

<a id="sym-162449"></a>

## UReferenceViewerSettings::SetAutoUpdateFilters

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 249 · function

```
void UReferenceViewerSettings::SetAutoUpdateFilters(bool bEnabled)
```

AST · строки 249–253

```
251 Записывает в bAutoUpdateFilters значение bEnabled
252 Вызывает SaveConfig()
```

<a id="sym-162450"></a>

## UReferenceViewerSettings::GetUserFilters

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 255 · function

```
const TArray<FilterState> & UReferenceViewerSettings::GetUserFilters() const
```

Границы Ctags · строки 255–258

```
257 Возвращает UserFilters
```

<a id="sym-162451"></a>

## UReferenceViewerSettings::SetUserFilters

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 260 · function

```
void UReferenceViewerSettings::SetUserFilters(TArray<FilterState> & InFilters)
```

AST · строки 260–264

```
262 Записывает в UserFilters значение InFilters
263 Вызывает SaveConfig()
```

<a id="sym-162452"></a>

## UReferenceViewerSettings::GetCustomFilters

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 266 · function

```
const TMap<FString,bool> & UReferenceViewerSettings::GetCustomFilters() const
```

Границы Ctags · строки 266–269

```
268 Возвращает CustomFilters
```

<a id="sym-162453"></a>

## UReferenceViewerSettings::SetCustomFilters

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerSettings.cpp, строка 271 · function

```
void UReferenceViewerSettings::SetCustomFilters(const TMap<FString,bool> & InCustomFilters)
```

AST · строки 271–275

```
273 Записывает в CustomFilters значение InCustomFilters
274 Вызывает SaveConfig()
```

<a id="sym-162454"></a>

## FReferenceViewerStyle::FReferenceViewerStyle

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerStyle.cpp, строка 17 · function

```
FReferenceViewerStyle::FReferenceViewerStyle()
```

AST · строки 17–138

```
18 Инициализирует — : FSlateStyleSet(StyleName)
20 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
22 Вызывает SetParentStyleName("EditorStyle")
24 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Editor/AssetManagerEditor/Content"))
25 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
27 Объявляет — FScrollBarStyle ScrollBar = GetParentStyle()->GetWidgetStyle<FScrollBarStyle>("ScrollBar");
28 Объявляет — FTextBlockStyle NormalText = GetParentStyle()->GetWidgetStyle<FTextBlockStyle>("NormalText");
29 Объявляет — FEditableTextBoxStyle NormalEditableTextBoxStyle = GetParentStyle()->GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox");
31 Объявляет — FSlateFontInfo TitleFont = DEFAULT_FONT("Bold", 12);
34 Объявляет — FTextBlockStyle GraphNodeTitle = FTextBlockStyle(NormalText) .SetFont(TitleFont) .SetColorAndOpacity( FStyleColors::White) .SetShadowOffset( FVector2D::UnitVector ) .SetShadowColorAndOpacity( FLinearColor::Black );
39 Вызывает Set( "Graph.Node.NodeTitle", GraphNodeTitle )
42 Вызывает Set( "Graph.Node.NodeTitleExtraLines", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Normal", 9 ) ) .SetColorAndOpacity( FStyleColors::White) .SetShadowOffset( FVector2D::ZeroVector) .SetShadowColorAndOpacity( FLinearColor::Transparent) )
50 Объявляет — FEditableTextBoxStyle GraphNodeTitleEditableText = FEditableTextBoxStyle(NormalEditableTextBoxStyle) .SetFont(TitleFont) .SetForegroundColor(FStyleColors::Input) .SetBackgroundImageNormal(FSlateRoundedBoxBrush(FStyleColors::Foreground, FStyleColors::Secondary, 1.0f)) .SetBackgroundImageHovered(FSlateRoundedBoxBrush(FStyleColors::Foreground, FStyleColors::Hover, 1.0f)) .SetBackgroundImageFocused(FSlateRoundedBoxBrush(FStyleColors::Foreground, FStyleColors::Primary, 1.0f)) .SetBackgroundImageReadOnly(FSlateRoundedBoxBrush(FStyleColors::Header, FStyleColors::InputOutline, 1.0f)) .SetForegroundColor(FStyleColors::White) .SetBackgroundColor(FStyleColors::White) .SetReadOnlyForegroundColor(FStyleColors::Foreground) .SetFocusedForegroundColor(FStyleColors::Background) .SetScrollBarStyle( ScrollBar );
62 Вызывает Set( "Graph.Node.NodeTitleEditableText", GraphNodeTitleEditableText )
64 Вызывает Set( "Graph.Node.NodeTitleInlineEditableText", FInlineEditableTextBlockStyle() .SetTextStyle(GraphNodeTitle) .SetEditableTextBoxStyle(GraphNodeTitleEditableText) )
70 Объявляет — FLinearColor SpillColor(.3f, .3f, .3f, 1.0);
71 Объявляет — int BodyRadius = 10.0;
74 Вызывает Set( "Graph.Node.BodyBackground", new FSlateRoundedBoxBrush(FStyleColors::Panel, BodyRadius))
75 Вызывает Set( "Graph.Node.BodyBorder", new FSlateRoundedBoxBrush(SpillColor, BodyRadius))
77 Вызывает Set( "Graph.Node.Body", new FSlateRoundedBoxBrush(FStyleColors::Panel, BodyRadius, FStyleColors::Transparent, 2.0))
78 Вызывает Set( "Graph.Node.ColorSpill", new FSlateRoundedBoxBrush(SpillColor, FVector4(BodyRadius, BodyRadius, 0.0, 0.0)))
80 Вызывает Set( "Graph.Node.Duplicate", new IMAGE_BRUSH_SVG("/GraphNode_Duplicate_8px", FVector2D(8.f, 8.f), FStyleColors::White))
83 Объявляет — const FVector2D IconSize(20.0f, 20.0f);
85 Вызывает Set("Icons.ArrowLeft", new CORE_IMAGE_BRUSH_SVG("Starship/Common/arrow-left", IconSize))
86 Вызывает Set("Icons.ArrowRight", new CORE_IMAGE_BRUSH_SVG("Starship/Common/arrow-right", IconSize))
88 Вызывает Set("Icons.AutoFilters", new CORE_IMAGE_BRUSH_SVG("Starship/Common/FilterAuto", IconSize))
89 Вызывает Set("Icons.Filters", new CORE_IMAGE_BRUSH_SVG("Starship/Common/filter", IconSize))
90 Вызывает Set("Icons.Duplicate", new IMAGE_BRUSH_SVG("/GraphNode_Duplicate_8px", IconSize, FStyleColors::White))
94 Объявляет — constexpr FLinearColor CenteredStatusColor = FLinearColor(1, 1, 1, 0.3f);
95 Объявляет — constexpr float OutlineWidth = 2.0f;
97 Вызывает Set("Graph.CenteredStatusText", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "BoldCondensed", 16 ) ) .SetColorAndOpacity(CenteredStatusColor) )
103 Вызывает Set( "Graph.CenteredStatusBrush", new FSlateRoundedBoxBrush(FLinearColor::Transparent, BodyRadius, CenteredStatusColor, OutlineWidth))
108 Объявляет — const FLinearColor OutlineColor = FColor::FromHex("#717171");
109 Объявляет — const FLinearColor FillColor = FColor::FromHex("#282828");
110 Объявляет — constexpr float OutlineWidth = 1.0f;
113 Вызывает Set( "Graph.ReferencedPropertiesBrush", new FSlateRoundedBoxBrush(FillColor, BodyRadius, OutlineColor, OutlineWidth))
115 Вызывает Set("Graph.ReferencedPropertiesText", FTextBlockStyle(NormalText) .SetColorAndOpacity(OutlineColor) )
122 Объявляет — const FTableRowStyle AlternatingTableRowStyle = FTableRowStyle() .SetEvenRowBackgroundBrush(FSlateNoResource()) .SetOddRowBackgroundBrush(FSlateNoResource());
125 Вызывает Set("Graph.ReferencedPropertiesTableRow", AlternatingTableRowStyle)
130 Объявляет — const FButtonStyle CloseButton = FButtonStyle() .SetNormal(CORE_IMAGE_BRUSH_SVG("Starship/Common/close-small", Icon16x16, FStyleColors::Foreground)) .SetPressed(CORE_IMAGE_BRUSH_SVG("Starship/Common/close-small", Icon16x16, FStyleColors::Foreground)) .SetHovered(CORE_IMAGE_BRUSH_SVG("Starship/Common/close-small", Icon16x16, FStyleColors::ForegroundHover));
134 Вызывает Set("Graph.ReferencedPropertiesCloseButton", CloseButton)
137 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-162455"></a>

## FReferenceViewerStyle::~FReferenceViewerStyle

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerStyle.cpp, строка 140 · function

```
FReferenceViewerStyle::~FReferenceViewerStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-162456"></a>

## FReferenceViewerStyle::Get

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerStyle.cpp, строка 145 · function

```
FReferenceViewerStyle & FReferenceViewerStyle::Get()
```

Границы Ctags · строки 145–149

```
147 Объявляет — static FReferenceViewerStyle Inst;
148 Возвращает Inst
```

<a id="sym-162457"></a>

## FReferenceViewerStyle::Get

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerStyle.h, строка 23 · prototype

```
FReferenceViewerStyle & FReferenceViewerStyle::Get()
```

[Разбор связанной реализации](symbols-0163.md#sym-162456)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-162458"></a>

## FReferenceViewerStyle::FReferenceViewerStyle

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerStyle.h, строка 27 · prototype

```
FReferenceViewerStyle::FReferenceViewerStyle()
```

[Разбор связанной реализации](symbols-0163.md#sym-162454)

<a id="sym-162459"></a>

## FReferenceViewerStyle::~FReferenceViewerStyle

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/ReferenceViewerStyle.h, строка 28 · prototype

```
FReferenceViewerStyle::~FReferenceViewerStyle()
```

[Разбор связанной реализации](symbols-0163.md#sym-162455)

<a id="sym-162460"></a>

## SReferenceNode::Construct

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceNode.cpp, строка 23 · function

```
void SReferenceNode::Construct(const FArguments & InArgs,UEdGraphNode_Reference * InNode)
```

AST · строки 23–49

```
25 Объявляет — using namespace FReferenceNode::Private;
27 Если (InNode->IsCollapsed())
29   Записывает в bIsCollapsed значение true
31 Иначе
31   Если (InNode->AllowsThumbnail())
33     Если (InNode->UsesThumbnail())
36       Объявляет — TSharedPtr<FAssetThumbnailPool> AssetThumbnailPool = InNode->GetReferenceViewerGraph()->GetAssetThumbnailPool();
37       Записывает в AssetThumbnail значение MakeShareable( new FAssetThumbnail( InNode->GetAssetData(), ThumbnailSize, ThumbnailSize, AssetThumbnailPool ) )
39     Иначе
39       Если (InNode->IsPackage())
42         Записывает в AssetThumbnail значение MakeShareable( new FAssetThumbnail( InNode->GetAssetData(), ThumbnailSize, ThumbnailSize, NULL ) )
46 Записывает в GraphNode значение InNode
47 Вызывает SetCursor( EMouseCursor::CardinalCross )
48 Вызывает UpdateGraphNode()
```

<a id="sym-162461"></a>

## SReferenceNode::UpdateGraphNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceNode.cpp, строка 52 · function

```
void SReferenceNode::UpdateGraphNode()
```

AST · строки 52–312

```
54 Вызывает OutputPins.Empty()
57 Вызывает RightNodeBox.Reset()
58 Вызывает LeftNodeBox.Reset()
60 Вызывает UpdateErrorInfo()
73 Объявляет — TSharedPtr<SVerticalBox> MainVerticalBox;
74 Объявляет — TSharedPtr<SErrorText> ErrorText;
75 Объявляет — TSharedPtr<SNodeTitle> NodeTitle = SNew(SNodeTitle, GraphNode).StyleSet(&FReferenceViewerStyle::Get());
78 Записывает в IconColor значение FLinearColor::White
79 Объявляет — const FSlateBrush* IconBrush = nullptr;
80 Если (GraphNode != NULL && GraphNode->ShowPaletteIconOnNode())
82   Записывает в IconBrush значение GraphNode->GetIconAndTint(IconColor).GetOptionalIcon()
85 Объявляет — TSharedRef<SWidget> MainNodeWidget = SNullWidget::NullWidget;
86 Объявляет — UEdGraphNode_Reference* RefGraphNode = CastChecked<UEdGraphNode_Reference>(GraphNode);
87 Объявляет — bool bIsADuplicate = RefGraphNode->IsADuplicate();
89 Объявляет — FLinearColor OpacityColor = RefGraphNode->GetIsFiltered() ? FLinearColor(1.0f, 1.0f, 1.0f, 0.4f) : FLinearColor::White;
91 Если (bIsCollapsed)
93   Объявляет — using namespace FReferenceNode::Private;
95   Записывает в MainNodeWidget значение SNew(SBox) .MinDesiredWidth(CollapsedNodeTextBoxScale.X) .MinDesiredHeight(CollapsedNodeTextBoxScale.Y) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(), 30)) .ColorAndOpacity(FColor::White) .Text_Lambda([WeakGraphNode = TWeakObjectPtr<UEdGraphNode>(GraphNode)]() { if (UEdGraphNode* GraphNode = WeakGraphNode.Get()) { return GraphNode->GetNodeTitle(ENodeTitleType::FullTitle); } return LOCTEXT("InvalidNodeTitle", "Invalid Node"); }) ]
116 Иначе
116   Если (AssetThumbnail.IsValid())
118     Объявляет — FAssetThumbnailConfig ThumbnailConfig;
119     Записывает в ThumbnailConfig.bAllowFadeIn значение RefGraphNode->UsesThumbnail()
120     Записывает в ThumbnailConfig.bForceGenericThumbnail значение !RefGraphNode->UsesThumbnail()
121     Записывает в ThumbnailConfig.AssetTypeColorOverride значение FLinearColor::Transparent
122     Записывает в ThumbnailConfig.AllowAssetStatusThumbnailOverlay значение true
124     Записывает в MainNodeWidget значение SNew(SBox) .WidthOverride(AssetThumbnail->GetSize().X) .HeightOverride(AssetThumbnail->GetSize().Y) [ AssetThumbnail->MakeThumbnailWidget(ThumbnailConfig) ]
133 Операция — GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(MainVerticalBox, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .ColorAndOpacity(OpacityColor) .BorderImage( FReferenceViewerStyle::Get().GetBrush( "Graph.Node.BodyBackground" ) ) .Padding(0) [ SNew(SBorder) .BorderImage( FReferenceViewerStyle::Get().GetBrush( "Graph.Node.BodyBorder" ) ) .BorderBackgroundColor( this, &SReferenceNode::GetNodeTitleColor ) .Padding(0) [ SNew(SBorder) .BorderImage( FReferenceViewerStyle::Get().GetBrush( "Graph.Node.Body" ) ) .Padding(0) [ SNew(SVerticalBox) .ToolTipText( this, &SReferenceNode::GetNodeTooltip ) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(0) [ SNew(SBorder) .Visibility(this, &SReferenceNode::GetCollapsedVisibility) .BorderImage( FReferenceViewerStyle::Get().GetBrush("Graph.Node.ColorSpill") ) .Padding( FMargin(10.0f, 4.0f, 6.0f, 4.0f) ) .BorderBackgroundColor( this, &SReferenceNode::GetNodeTitleColor ) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) .AutoWidth() [ SNew(SImage) .Image(IconBrush) .DesiredSizeOverride(FVector2D(24.0, 24.0)) .ColorAndOpacity(this, &SGraphNode::GetNodeTitleIconColor) ] + SHorizontalBox::Slot() .FillWidth(1.0) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f)) .VAlign(VAlign_Center) [ SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style( FReferenceViewerStyle::Get(), "Graph.Node.NodeTitleInlineEditableText" ) .Text( NodeTitle.Get(), &SNodeTitle::GetHeadTitle ) .OnVerifyTextChanged(this, &SReferenceNode::OnVerifyNameTextChanged) .OnTextCommitted(this, &SReferenceNode::OnNameTextCommited) .IsReadOnly( this, &SReferenceNode::IsNameReadOnly ) .IsSelected(this, &SReferenceNode::IsSelectedExclusively) ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f)) [ NodeTitle.ToSharedRef() ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(FMargin(4.f, 0.f, 0.f, 1.f)) [ SNew(SImage) .Visibility(bIsADuplicate ? EVisibility::Visible : EVisibility::Hidden) .ToolTipText(LOCTEXT("DuplicateAsset", "This asset is referenced multiple times. Only the first occurance shows its decendants.")) .DesiredSizeOverride(FVector2D(12.0, 12.0)) .Image(FReferenceViewerStyle::Get().GetBrush("Graph.Node.Duplicate")) .ColorAndOpacity(FAppStyle::Get().GetColor("Colors.Foreground")) ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(1.0f) [ // POPUP ERROR MESSAGE SAssignNew(ErrorText, SErrorText ) .BackgroundColor( this, &SReferenceNode::GetErrorColor ) .ToolTipText( this, &SReferenceNode::GetErrorMsgToolTip ) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ // NODE CONTENT AREA SNew(SBorder) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding( FMargin(0,3) ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ // LEFT SNew(SBox) .WidthOverride(40) [ SAssignNew(LeftNodeBox, SVerticalBox) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .FillWidth(1.0f) [ // Thumbnail MainNodeWidget ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ // RIGHT SNew(SBox) .WidthOverride(40) [ SAssignNew(RightNodeBox, SVerticalBox) ] ] ] ] ] // Inner Background ] // Outline Border ] // Background ] ]
288 Записывает в GetNodeObj()->bCommentBubbleVisible значение !GetNodeObj()->NodeComment.IsEmpty()
289 Если ( GetNodeObj()->ShouldMakeCommentBubbleVisible() && GetNodeObj()->bCommentBubbleVisible)
291   Объявляет — TSharedPtr<SCommentBubble> CommentBubble;
293   Вызывает SAssignNew(CommentBubble, SCommentBubble) .GraphNode(GraphNode) .Text(this, &SGraphNode::GetNodeComment)
297   Операция — GetOrAddSlot( ENodeZone::TopCenter ) .SlotOffset2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetOffset2f )) .SlotSize2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetSize2f )) .AllowScaling( TAttribute<bool>( CommentBubble.Get(), &SCommentBubble::IsScalingAllowed )) .VAlign( VAlign_Top ) [ CommentBubble.ToSharedRef() ]
307 Записывает в ErrorReporting значение ErrorText
308 Вызывает ErrorReporting->SetError(ErrorMsg)
309 Вызывает CreateBelowWidgetControls(MainVerticalBox)
311 Вызывает CreatePinWidgets()
```

<a id="sym-162462"></a>

## SReferenceNode::UpdateGraphNode::__anon044ecdc10102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceNode.cpp, строка 106 · function

```
SReferenceNode::UpdateGraphNode::__anon044ecdc10102()
```

Лямбда AST · строки 106–113

```
105 Захват лямбды — [WeakGraphNode = TWeakObjectPtr<UEdGraphNode>(GraphNode)]
107 Если (UEdGraphNode* GraphNode = WeakGraphNode.Get())
109   Возвращает GraphNode->GetNodeTitle(ENodeTitleType::FullTitle)
112 Возвращает LOCTEXT("InvalidNodeTitle", "Invalid Node")
```

<a id="sym-162463"></a>

## SReferenceNode::GetCollapsedVisibility

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceNode.cpp, строка 314 · function

```
EVisibility SReferenceNode::GetCollapsedVisibility() const
```

Выбирает возвращаемое выражение по условию bIsCollapsed. При истинном условии вычисляется EVisibility::Collapsed, при ложном — EVisibility::Visible.

AST · строки 314–317

```
316 Возвращает bIsCollapsed ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-162464"></a>

## SReferenceNode::SLATE_BEGIN_ARGS

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceNode.h, строка 16 · function

```
SReferenceNode::SLATE_BEGIN_ARGS(SReferenceNode)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-162465"></a>

## SReferenceNode::SLATE_END_ARGS

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceNode.h, строка 18 · prototype

```
SReferenceNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-162466"></a>

## SReferenceNode::UpdateGraphNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceNode.h, строка 24 · prototype

```
void SReferenceNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0163.md#sym-162461)

Комментарий исходника

```
SGraphNode implementation
```

<a id="sym-162467"></a>

## SReferenceNode::IsNodeEditable

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceNode.h, строка 25 · function

```
bool SReferenceNode::IsNodeEditable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-162468"></a>

## SReferenceNode::GetCollapsedVisibility

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceNode.h, строка 31 · prototype

```
EVisibility SReferenceNode::GetCollapsedVisibility() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162463)

Комментарий исходника

```
Returns visibility setting for elements which should be hidden if node is collapsed
```

<a id="sym-162469"></a>

## DoesAssetPassSearchTextFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 53 · function

```
bool DoesAssetPassSearchTextFilter(const FAssetIdentifier & InNode,const FAssetData & AssetData,bool bShowingContentVersePath,const TArray<FString> & InSearchWords)
```

AST · строки 53–70

```
55 Объявляет — FString NodeString = InNode.ToString();
56 Объявляет — UE::Core::FVersePath VersePath;
57 Если (bShowingContentVersePath)
59   Записывает в VersePath значение AssetData.GetVersePath()
61 Перебор — for (const FString& Word : InSearchWords)
63   Если (!NodeString.Contains(Word) && !VersePath.ToString().Contains(Word))
65     Возвращает false
69 Возвращает true
```

<a id="sym-162470"></a>

## ShowAssetsNeedsToLoadMessage

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 72 · function

```
EAppReturnType::Type ShowAssetsNeedsToLoadMessage(const TSet<FAssetData> & UnloadedAssetsData,bool bShowingContentVersePath)
```

AST · строки 72–127

```
74 Объявляет — FString UnloadedAssetsNames;
76 Объявляет — int32 Count = 0;
77 Объявляет — constexpr int32 MaxAssetsShown = 5;
78 Перебор — for (const FAssetData& Data : UnloadedAssetsData)
81   Если (Count++ > MaxAssetsShown - 1)
83     Выходит из ближайшего цикла или switch — break;
86   Обновляет UnloadedAssetsNames операцией += с TEXT("\n\n")
88   Если (bShowingContentVersePath)
90     Объявляет — const UE::Core::FVersePath VersePath = Data.GetVersePath();
91     Если (VersePath.IsValid())
93       Обновляет UnloadedAssetsNames операцией += с Data.AssetClassPath.ToString()
94       Обновляет UnloadedAssetsNames операцией += с TEXT(' ')
95       Обновляет UnloadedAssetsNames операцией += с VersePath.ToString()
96       Переходит к следующей итерации — continue;
100   Обновляет UnloadedAssetsNames операцией += с Data.GetFullName()
103 Если (UnloadedAssetsData.Num() > MaxAssetsShown)
105   Объявляет — const int32 HiddenAssets = UnloadedAssetsData.Num() - 5;
107   Объявляет — FString HiddenAssetsString = TEXT("and ") + FString::FromInt(HiddenAssets) + TEXT(" more...");
108   Обновляет UnloadedAssetsNames операцией += с TEXT("\n\n") + HiddenAssetsString
111 Объявляет — FFormatNamedArguments Args;
112 Вызывает Args.Add(TEXT("UnloadedAssets"), FText::FromString(UnloadedAssetsNames))
113 Объявляет — static FText MessageTitle( LOCTEXT("ReferencingProperties_AssetsNeedLoadingTitle", "Resolve Referencing Properties: Assets Loading") );
117 Возвращает FMessageDialog::Open( EAppMsgType::OkCancel, FText::Format( LOCTEXT( "ReferencingProperties_AssetsNeedLoading", "The following Assets will be loaded in order to resolve referencing properties for the selected nodes: \n {UnloadedAssets}\n\n Do you wish to continue?" ), Args ), MessageTitle )
```

<a id="sym-162471"></a>

## SReferenceViewer::~SReferenceViewer

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 129 · function

```
SReferenceViewer::~SReferenceViewer()
```

AST · строки 129–140

```
131 Вызывает Settings->SetFindPathEnabled(false)
133 Если (!GExitPurge)
135   Если ( ensure(GraphObj) )
137     Вызывает GraphObj->RemoveFromRoot()
```

<a id="sym-162472"></a>

## SReferenceViewer::Construct

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 142 · function

```
void SReferenceViewer::Construct(const FArguments & InArgs)
```

AST · строки 142–699

```
144 Записывает в bShowingContentVersePath значение FAssetToolsModule::GetModule().Get().ShowingContentVersePath()
145 Записывает в bRebuildingFilters значение false
146 Записывает в bNeedsGraphRebuild значение false
147 Записывает в bNeedsGraphRefilter значение false
148 Записывает в bNeedsReferencedPropertiesUpdate значение false
149 Записывает в Settings значение GetMutableDefault<UReferenceViewerSettings>()
152 Вызывает RegisterActions()
155 Вызывает HistoryManager.SetOnApplyHistoryData(FOnApplyHistoryData::CreateSP(this, &SReferenceViewer::OnApplyHistoryData))
156 Вызывает HistoryManager.SetOnUpdateHistoryData(FOnUpdateHistoryData::CreateSP(this, &SReferenceViewer::OnUpdateHistoryData))
159 Записывает в GraphObj значение NewObject<UEdGraph_ReferenceViewer>()
160 Записывает в GraphObj->Schema значение UReferenceViewerSchema::StaticClass()
161 Вызывает GraphObj->AddToRoot()
162 Вызывает GraphObj->SetReferenceViewer(StaticCastSharedRef<SReferenceViewer>(AsShared()))
163 Вызывает GraphObj->SetShowingContentVersePath(bShowingContentVersePath)
164 Вызывает GraphObj->OnAssetsChanged().AddSP(this, &SReferenceViewer::OnUpdateFilterBar)
166 Объявляет — SGraphEditor::FGraphEditorEvents GraphEvents;
167 Записывает в GraphEvents.OnNodeDoubleClicked значение FSingleNodeEvent::CreateSP(this, &SReferenceViewer::OnNodeDoubleClicked)
168 Записывает в GraphEvents.OnCreateActionMenuAtLocation значение SGraphEditor::FOnCreateActionMenuAtLocation::CreateSP(this, &SReferenceViewer::OnCreateGraphActionMenu)
171 Записывает в GraphEditorPtr значение SNew(SGraphEditor) .AdditionalCommands(ReferenceViewerActions) .GraphToEdit(GraphObj) .GraphEvents(GraphEvents) .ShowGraphStateOverlay(false) .OnNavigateHistoryBack(FSimpleDelegate::CreateSP(this, &SReferenceViewer::GraphNavigateHistoryBack)) .OnNavigateHistoryForward(FSimpleDelegate::CreateSP(this, &SReferenceViewer::GraphNavigateHistoryForward))
179 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
180 Объявляет — TSharedRef<SWidget> AssetDiscoveryIndicator = EditorWidgetsModule.CreateAssetDiscoveryIndicator(EAssetDiscoveryIndicatorScaleMode::Scale_None, FMargin(16, 8), false);
182 Объявляет — const FAssetManagerEditorCommands& UICommands = FAssetManagerEditorCommands::Get();
184 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
187 Записывает в FixAndHideSearchDepthLimit значение 0
188 Записывает в FixAndHideSearchBreadthLimit значение 0
189 Записывает в bShowCollectionFilter значение true
190 Записывает в bShowPluginFilter значение true
191 Записывает в bShowShowReferencesOptions значение true
192 Записывает в bShowShowSearchableNames значение true
193 Записывает в bShowShowCodePackages значение true
194 Записывает в bShowShowFilteredPackagesOnly значение true
195 Записывает в bShowCompactMode значение true
196 Записывает в bDirtyResults значение false
199 Если (const UEditorProjectAppearanceSettings* DefaultProjectAppearanceSettings = GetDefault<UEditorProjectAppearanceSettings>())
201   Записывает в FixAndHideSearchBreadthLimit значение DefaultProjectAppearanceSettings->ReferenceViewerDefaultMaxSearchBreadth
203   Выбор ветви — switch (DefaultProjectAppearanceSettings->ShowSearchableNames)
205     Ветка EReferenceViewerSettingMode::NoPreference
206       Записывает в bShowShowSearchableNames значение true
207       Выходит из ближайшего цикла или switch — break;
209     Ветка EReferenceViewerSettingMode::ShowByDefault
210       Записывает в bShowShowSearchableNames значение true
211       Выходит из ближайшего цикла или switch — break;
213     Ветка EReferenceViewerSettingMode::HideByDefault
214       Записывает в bShowShowSearchableNames значение false
215       Выходит из ближайшего цикла или switch — break;
217     Ветка default
218       Записывает в bShowShowSearchableNames значение true
219       Выходит из ближайшего цикла или switch — break;
222   Если (Settings)
224     Вызывает Settings->SetSearchBreadthLimit(FixAndHideSearchBreadthLimit)
225     Вызывает Settings->SetShowSearchableNames(bShowShowSearchableNames)
230 Объявляет — TSharedRef<SWidget> StatusBarWidget = SNullWidget::NullWidget;
231 Если (InArgs._ParentTab.IsValid())
233   Объявляет — const FName StatusBarName(FString::Printf(TEXT("ReferenceViewer_0x%llx"), reinterpret_cast<uint64>(this)));
234   Если (UStatusBarSubsystem* StatusBarSubsystem = GEditor->GetEditorSubsystem<UStatusBarSubsystem>())
236     Записывает в StatusBarWidget значение StatusBarSubsystem->MakeStatusBarWidget(StatusBarName, InArgs._ParentTab.ToSharedRef())
237     Вызывает StatusBarWidget->SetVisibility(TAttribute<EVisibility>::CreateLambda([ParentTab = TWeakPtr<SDockTab>(InArgs._ParentTab)]() { return (ParentTab.IsValid() && ParentTab.Pin()->GetVisualTabRole() == ETabRole::MajorTab) ? EVisibility::Visible : EVisibility::Collapsed; }))
241 Вызывает SAssignNew(FilterWidget, SReferenceViewerFilterBar) .Visibility_Lambda([this]() { return !Settings->GetFiltersEnabled() ? EVisibility::Collapsed : EVisibility::Visible; }) .OnConvertItemToAssetData_Lambda([this] (FReferenceNodeInfo& InNodeInfo, FAssetData& OutAssetData) -> bool { OutAssetData = InNodeInfo.AssetData; return true; }) .UseDefaultAssetFilters(true) .OnFilterChanged_Lambda([this] { if (!bRebuildingFilters && GraphObj) { GraphObj->SetCurrentFilterCollection(FilterWidget->GetAllActiveFilters()); GraphObj->RefilterGraph(); FilterWidget->SaveSettings(); } })
258 Объявляет — TSharedPtr<SWidget> FilterCombo = FilterWidget->MakeAddFilterButton(FilterWidget.ToSharedRef());
259 Вызывает FilterCombo->SetVisibility(TAttribute<EVisibility>::CreateLambda([this]() { return !Settings->GetFiltersEnabled() ? EVisibility::Collapsed : EVisibility::Visible; }))
261 Операция — ChildSlot [ SNew(SVerticalBox) // Path and history +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(4, 0) [ MakeToolBar() ] // Path +SHorizontalBox::Slot() .Padding(0, 0, 4, 0) .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) [ SNew(SEditableTextBox) .Text(this, &SReferenceViewer::GetAddressBarText) .OnTextCommitted(this, &SReferenceViewer::OnAddressBarTextCommitted) .OnTextChanged(this, &SReferenceViewer::OnAddressBarTextChanged) .SelectAllTextWhenFocused(true) .SelectAllTextOnCommit(true) .Style(FAppStyle::Get(), "ReferenceViewer.PathText") ] ] +SHorizontalBox::Slot() .Padding(0, 7, 4, 8) .FillWidth(1.0) .VAlign(VAlign_Fill) [ SAssignNew(FindPathAssetPicker, SComboButton) .OnGetMenuContent(this, &SReferenceViewer::GenerateFindPathAssetPickerMenu) .Visibility_Lambda([this]() { return !Settings->GetFindPathEnabled() ? EVisibility::Collapsed : EVisibility::Visible; }) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this] { return FindPathAssetId.IsValid() ? GetIdentifierText(FindPathAssetId) : LOCTEXT("ChooseTargetAsset", "Choose a target asset ... "); } ) ] ] ] ] // Graph +SVerticalBox::Slot() .FillHeight(1.f) .HAlign(HAlign_Fill) [ SNew(SOverlay) +SOverlay::Slot() [ GraphEditorPtr.ToSharedRef() ] +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .Image(FAppStyle::GetBrush("Brushes.Recessed")) .ColorAndOpacity_Lambda( [this] () { return bNeedsGraphRebuild ? FLinearColor(1.0, 1.0, 1.0, 0.25) : FLinearColor::Transparent; } ) .Visibility(EVisibility::HitTestInvisible) ] +SOverlay::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .Padding(8) [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { return ( Settings->GetFindPathEnabled() ? EVisibility::Collapsed : EVisibility::SelfHitTestInvisible); }) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) [ SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(2.f) .AutoHeight() [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("Search", "Search...")) .ToolTipText(LOCTEXT("SearchTooltip", "Type here to search (pressing Enter zooms to the results)")) .OnTextChanged(this, &SReferenceViewer::HandleOnSearchTextChanged) .OnTextCommitted(this, &SReferenceViewer::HandleOnSearchTextCommitted) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { return (FixAndHideSearchDepthLimit > 0 ? EVisibility::Collapsed : EVisibility::Visible); }) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(STextBlock) .Text(LOCTEXT("SearchDepthReferencersLabelText", "Search Referencers Depth")) .ToolTipText(FText::Format( LOCTEXT("ReferenceDepthToolTip", "Adjust Referencer Search Depth (+/-):  {0} / {1}\nSet Referencer Search Depth:                        {2}"), UICommands.IncreaseReferencerSearchDepth->GetInputText().ToUpper(), UICommands.DecreaseReferencerSearchDepth->GetInputText().ToUpper(), UICommands.SetReferencerSearchDepth->GetInputText().ToUpper())) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SBox) .WidthOverride(100) [ SAssignNew(ReferencerCountBox, SSpinBox<int32>) .Value(this, &SReferenceViewer::GetSearchReferencerDepthCount) .OnValueChanged_Lambda([this] (int32 NewValue) { if (NewValue != Settings->GetSearchReferencerDepthLimit()) { Settings->SetSearchReferencerDepthLimit(NewValue, false); bNeedsGraphRebuild = true; SliderDelayLastMovedTime = FSlateApplication::Get().GetCurrentTime(); } } ) .OnValueCommitted_Lambda([this] (int32 NewValue, ETextCommit::Type CommitType) { FSlateApplication::Get().SetKeyboardFocus(GraphEditorPtr, EFocusCause::SetDirectly); if (NewValue != Settings->GetSearchReferencerDepthLimit() || bNeedsGraphRebuild) { Settings->SetSearchReferencerDepthLimit(NewValue, false); bNeedsGraphRebuild = false; RebuildGraph(); } // Always save the config since we explicitly did not save during slider movement to preserve interactivity Settings->SaveConfig(); } ) .MinValue(0) .MaxValue(50) .MaxSliderValue(10) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { return (FixAndHideSearchDepthLimit > 0 ? EVisibility::Collapsed : EVisibility::Visible); }) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(STextBlock) .Text(LOCTEXT("SearchDepthDependenciesLabelText", "Search Dependencies Depth")) .ToolTipText(FText::Format( LOCTEXT("DependencyDepthToolTip", "Adjust Dependency Search Depth (+/-):  {0} / {1}\nSet Dependency Search Depth:                        {2}"), UICommands.IncreaseDependencySearchDepth->GetInputText().ToUpper(), UICommands.DecreaseDependencySearchDepth->GetInputText().ToUpper(), UICommands.SetDependencySearchDepth->GetInputText().ToUpper())) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SBox) .WidthOverride(100) [ SAssignNew(DependencyCountBox, SSpinBox<int32>) .Value(this, &SReferenceViewer::GetSearchDependencyDepthCount) .OnValueChanged_Lambda([this] (int32 NewValue) { if (NewValue != Settings->GetSearchDependencyDepthLimit()) { Settings->SetSearchDependencyDepthLimit(NewValue, false); bNeedsGraphRebuild = true; SliderDelayLastMovedTime = FSlateApplication::Get().GetCurrentTime(); } } ) .OnValueCommitted_Lambda([this] (int32 NewValue, ETextCommit::Type CommitType) { FSlateApplication::Get().SetKeyboardFocus(GraphEditorPtr, EFocusCause::SetDirectly); if (NewValue != Settings->GetSearchDependencyDepthLimit() || bNeedsGraphRebuild) { Settings->SetSearchDependencyDepthLimit(NewValue, false); bNeedsGraphRebuild = false; RebuildGraph(); } // Always save the config since we explicitly did not save during slider movement to preserve interactivity Settings->SaveConfig(); } ) .MinValue(0) .MaxValue(50) .MaxSliderValue(10) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { return (FixAndHideSearchBreadthLimit > 0 ? EVisibility::Collapsed : EVisibility::Visible); }) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2.f) [ SNew(STextBlock) .Text(LOCTEXT("SearchBreadthLabelText", "Search Breadth Limit")) .ToolTipText(FText::Format( LOCTEXT("BreadthLimitToolTip", "Adjust Breadth Limit (+/-):  {0} / {1}\nSet Breadth Limit:                        {2}"), UICommands.IncreaseBreadth->GetInputText().ToUpper(), UICommands.DecreaseBreadth->GetInputText().ToUpper(), UICommands.SetBreadth->GetInputText().ToUpper())) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .FillWidth(1.0) .Padding(2.f, 0.f, 8.f, 0.f) [ SNew(SImage) .ToolTipText(LOCTEXT("BreadthLimitReachedToolTip", "The Breadth Limit was reached.")) .Image(FAppStyle::GetBrush("Icons.WarningWithColor")) .Visibility_Lambda([this] { return GraphObj && GraphObj->BreadthLimitExceeded() ? EVisibility::Visible : EVisibility::Hidden; }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SBox) .WidthOverride(100) [ SAssignNew(BreadthLimitBox, SSpinBox<int32>) .Value(this, &SReferenceViewer::GetSearchBreadthCount) .OnValueChanged(this, &SReferenceViewer::OnSearchBreadthChanged) .OnValueCommitted(this, &SReferenceViewer::OnSearchBreadthCommited) .MinValue(1) .MaxValue(1000) .MaxSliderValue(1000) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { return (bShowCollectionFilter ? EVisibility::Visible : EVisibility::Collapsed); }) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0) .Padding(2.f) [ SNew(STextBlock) .Text(LOCTEXT("CollectionFilter", "Collection Filter")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SCheckBox) .OnCheckStateChanged( this, &SReferenceViewer::OnEnableCollectionFilterChanged ) .IsChecked( this, &SReferenceViewer::IsEnableCollectionFilterChecked ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SBox) .WidthOverride(100) [ SNew(SComboButton) .OnGetMenuContent(this, &SReferenceViewer::BuildCollectionFilterMenu) .ButtonContent() [ SNew(STextBlock) .Text(this, &SReferenceViewer::GetCollectionComboButtonText) .ToolTipText(this, &SReferenceViewer::GetCollectionComboButtonText) ] ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { return (bShowPluginFilter ? EVisibility::Visible : EVisibility::Collapsed); }) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0) .Padding(2.f) [ SNew(STextBlock) .Text(LOCTEXT("PluginFilter", "Plugin Filter")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SCheckBox) .OnCheckStateChanged( this, &SReferenceViewer::OnEnablePluginFilterChanged ) .IsChecked( this, &SReferenceViewer::IsEnablePluginFilterChecked ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SBox) .WidthOverride(100) [ SNew(SComboButton) .OnGetMenuContent(this, &SReferenceViewer::BuildPluginFilterMenu) .ButtonContent() [ SNew(STextBlock) .Text(this, &SReferenceViewer::GetPluginComboButtonText) .ToolTipText(this, &SReferenceViewer::GetPluginComboButtonText) ] ] ] ] ] ] // SHorizontalBox::Slot() +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) [ FilterCombo.ToSharedRef() ] +SHorizontalBox::Slot() .FillWidth(1.0) .VAlign(VAlign_Top) [ FilterWidget.ToSharedRef() ] ] +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(24, 0, 24, 0)) [ AssetDiscoveryIndicator ] +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .Padding(FMargin(0, 0, 0, 16)) [ SNew(STextBlock) .Text(this, &SReferenceViewer::GetStatusText) ] +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 0, 16)) [ SNew(SBox) .MinDesiredWidth(325.0f) .MinDesiredHeight(50.0f) [ // Show text within a rounded border SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderImage(FReferenceViewerStyle::Get().GetBrush("Graph.CenteredStatusBrush")) .Visibility(this, &SReferenceViewer::GetCenteredStatusVisibility) [ SNew(STextBlock) .Justification(ETextJustify::Center) .TextStyle(FReferenceViewerStyle::Get(), "Graph.CenteredStatusText") .Text(this, &SReferenceViewer::GetCenteredStatusText) ] ] ] ] // Status bar +SVerticalBox::Slot() .AutoHeight() [ StatusBarWidget ] ]
698 Вызывает SetCanTick(true)
```

<a id="sym-162473"></a>

## SReferenceViewer::Construct::__anon8fb4102d0102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 237 · function

```
SReferenceViewer::Construct::__anon8fb4102d0102()
```

Лямбда AST · строки 237–237

```
237 Захват лямбды — [ParentTab = TWeakPtr<SDockTab>(InArgs._ParentTab)]
237 Возвращает (ParentTab.IsValid() && ParentTab.Pin()->GetVisualTabRole() == ETabRole::MajorTab) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-162474"></a>

## SReferenceViewer::Construct::__anon8fb4102d0202

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 242 · function

```
SReferenceViewer::Construct::__anon8fb4102d0202()
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — [this]
242 Возвращает !Settings->GetFiltersEnabled() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-162475"></a>

## SReferenceViewer::Construct::__anon8fb4102d0302

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 243 · function

```
bool SReferenceViewer::Construct::__anon8fb4102d0302(FReferenceNodeInfo& InNodeInfo, FAssetData& OutAssetData)
```

Лямбда AST · строки 243–246

```
243 Захват лямбды — [this]
244 Записывает в OutAssetData значение InNodeInfo.AssetData
245 Возвращает true
```

<a id="sym-162476"></a>

## SReferenceViewer::Construct::__anon8fb4102d0402

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 248 · function

```
SReferenceViewer::Construct::__anon8fb4102d0402
```

Лямбда AST · строки 248–255

```
248 Захват лямбды — [this]
249 Если (!bRebuildingFilters && GraphObj)
251   Вызывает GraphObj->SetCurrentFilterCollection(FilterWidget->GetAllActiveFilters())
252   Вызывает GraphObj->RefilterGraph()
253   Вызывает FilterWidget->SaveSettings()
```

<a id="sym-162477"></a>

## SReferenceViewer::Construct::__anon8fb4102d0502

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 259 · function

```
SReferenceViewer::Construct::__anon8fb4102d0502()
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — [this]
259 Возвращает !Settings->GetFiltersEnabled() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-162478"></a>

## SReferenceViewer::Construct::__anon8fb4102d0602

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 307 · function

```
SReferenceViewer::Construct::__anon8fb4102d0602()
```

Лямбда AST · строки 307–307

```
307 Захват лямбды — [this]
307 Возвращает !Settings->GetFindPathEnabled() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-162479"></a>

## SReferenceViewer::Construct::__anon8fb4102d0702

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 311 · function

```
SReferenceViewer::Construct::__anon8fb4102d0702
```

Лямбда AST · строки 311–311

```
311 Захват лямбды — [this]
311 Возвращает FindPathAssetId.IsValid() ? GetIdentifierText(FindPathAssetId) : LOCTEXT("ChooseTargetAsset", "Choose a target asset ... ")
```

<a id="sym-162480"></a>

## SReferenceViewer::Construct::__anon8fb4102d0802

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 335 · function

```
SReferenceViewer::Construct::__anon8fb4102d0802()
```

Лямбда AST · строки 335–335

```
335 Захват лямбды — [this]
335 Возвращает bNeedsGraphRebuild ? FLinearColor(1.0, 1.0, 1.0, 0.25) : FLinearColor::Transparent
```

<a id="sym-162481"></a>

## SReferenceViewer::Construct::__anon8fb4102d0902

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 345 · function

```
SReferenceViewer::Construct::__anon8fb4102d0902()
```

Лямбда AST · строки 345–345

```
345 Захват лямбды — [this]
345 Возвращает ( Settings->GetFindPathEnabled() ? EVisibility::Collapsed : EVisibility::SelfHitTestInvisible)
```

<a id="sym-162482"></a>

## SReferenceViewer::Construct::__anon8fb4102d0a02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 372 · function

```
SReferenceViewer::Construct::__anon8fb4102d0a02()
```

Лямбда AST · строки 372–372

```
372 Захват лямбды — [this]
372 Возвращает (FixAndHideSearchDepthLimit > 0 ? EVisibility::Collapsed : EVisibility::Visible)
```

<a id="sym-162483"></a>

## SReferenceViewer::Construct::__anon8fb4102d0b02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 398 · function

```
SReferenceViewer::Construct::__anon8fb4102d0b02(int32 NewValue)
```

Лямбда AST · строки 398–406

```
397 Захват лямбды — [this]
399 Если (NewValue != Settings->GetSearchReferencerDepthLimit())
401   Вызывает Settings->SetSearchReferencerDepthLimit(NewValue, false)
402   Записывает в bNeedsGraphRebuild значение true
404   Записывает в SliderDelayLastMovedTime значение FSlateApplication::Get().GetCurrentTime()
```

<a id="sym-162484"></a>

## SReferenceViewer::Construct::__anon8fb4102d0c02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 409 · function

```
SReferenceViewer::Construct::__anon8fb4102d0c02(int32 NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 409–421

```
408 Захват лямбды — [this]
410 Вызывает FSlateApplication::Get().SetKeyboardFocus(GraphEditorPtr, EFocusCause::SetDirectly)
412 Если (NewValue != Settings->GetSearchReferencerDepthLimit() || bNeedsGraphRebuild)
414   Вызывает Settings->SetSearchReferencerDepthLimit(NewValue, false)
415   Записывает в bNeedsGraphRebuild значение false
416   Вызывает RebuildGraph()
420 Вызывает Settings->SaveConfig()
```

<a id="sym-162485"></a>

## SReferenceViewer::Construct::__anon8fb4102d0d02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 434 · function

```
SReferenceViewer::Construct::__anon8fb4102d0d02()
```

Лямбда AST · строки 434–434

```
434 Захват лямбды — [this]
434 Возвращает (FixAndHideSearchDepthLimit > 0 ? EVisibility::Collapsed : EVisibility::Visible)
```

<a id="sym-162486"></a>

## SReferenceViewer::Construct::__anon8fb4102d0e02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 459 · function

```
SReferenceViewer::Construct::__anon8fb4102d0e02(int32 NewValue)
```

Лямбда AST · строки 459–467

```
458 Захват лямбды — [this]
460 Если (NewValue != Settings->GetSearchDependencyDepthLimit())
462   Вызывает Settings->SetSearchDependencyDepthLimit(NewValue, false)
463   Записывает в bNeedsGraphRebuild значение true
465   Записывает в SliderDelayLastMovedTime значение FSlateApplication::Get().GetCurrentTime()
```

<a id="sym-162487"></a>

## SReferenceViewer::Construct::__anon8fb4102d0f02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 470 · function

```
SReferenceViewer::Construct::__anon8fb4102d0f02(int32 NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 470–482

```
469 Захват лямбды — [this]
471 Вызывает FSlateApplication::Get().SetKeyboardFocus(GraphEditorPtr, EFocusCause::SetDirectly)
473 Если (NewValue != Settings->GetSearchDependencyDepthLimit() || bNeedsGraphRebuild)
475   Вызывает Settings->SetSearchDependencyDepthLimit(NewValue, false)
476   Записывает в bNeedsGraphRebuild значение false
477   Вызывает RebuildGraph()
481 Вызывает Settings->SaveConfig()
```

<a id="sym-162488"></a>

## SReferenceViewer::Construct::__anon8fb4102d1002

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 495 · function

```
SReferenceViewer::Construct::__anon8fb4102d1002()
```

Лямбда AST · строки 495–495

```
495 Захват лямбды — [this]
495 Возвращает (FixAndHideSearchBreadthLimit > 0 ? EVisibility::Collapsed : EVisibility::Visible)
```

<a id="sym-162489"></a>

## SReferenceViewer::Construct::__anon8fb4102d1102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 519 · function

```
SReferenceViewer::Construct::__anon8fb4102d1102
```

Лямбда AST · строки 519–519

```
519 Захват лямбды — [this]
519 Возвращает GraphObj && GraphObj->BreadthLimitExceeded() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-162490"></a>

## SReferenceViewer::Construct::__anon8fb4102d1202

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 545 · function

```
SReferenceViewer::Construct::__anon8fb4102d1202()
```

Лямбда AST · строки 545–545

```
545 Захват лямбды — [this]
545 Возвращает (bShowCollectionFilter ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-162491"></a>

## SReferenceViewer::Construct::__anon8fb4102d1302

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 590 · function

```
SReferenceViewer::Construct::__anon8fb4102d1302()
```

Лямбда AST · строки 590–590

```
590 Захват лямбды — [this]
590 Возвращает (bShowPluginFilter ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-162492"></a>

## SReferenceViewer::Tick

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 701 · function

```
void SReferenceViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 701–738

```
704 Объявляет — bool bNewShowingContentVersePath = FAssetToolsModule::GetModule().Get().ShowingContentVersePath();
705 Если (bShowingContentVersePath != bNewShowingContentVersePath)
707   Записывает в bShowingContentVersePath значение bNewShowingContentVersePath
709   Если (GraphObj)
711     Вызывает GraphObj->SetShowingContentVersePath(bShowingContentVersePath)
714   Вызывает UpdateIsPassingSearchFilterCallback()
718 Если (bNeedsGraphRebuild && (InCurrentTime - SliderDelayLastMovedTime > GraphRebuildSliderDelay))
720   Записывает в bNeedsGraphRebuild значение false
721   Вызывает RebuildGraph()
724 Если (bNeedsGraphRefilter)
726   Записывает в bNeedsGraphRefilter значение false
727   Если (GraphObj)
729     Вызывает GraphObj->RefilterGraph()
733 Если (bNeedsReferencedPropertiesUpdate)
735   Записывает в bNeedsReferencedPropertiesUpdate значение false
736   Вызывает GraphObj->RefreshReferencedPropertiesNodes()
```

<a id="sym-162493"></a>

## SReferenceViewer::OnKeyDown

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 740 · function

```
FReply SReferenceViewer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 740–743

```
742 Возвращает ReferenceViewerActions->ProcessCommandBindings(InKeyEvent) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-162494"></a>

## SReferenceViewer::SetGraphRootIdentifiers

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 745 · function

```
void SReferenceViewer::SetGraphRootIdentifiers(const TArray<FAssetIdentifier> & NewGraphRootIdentifiers,const FReferenceViewerParams & ReferenceViewerParams)
```

AST · строки 745–806

```
747 Вызывает GraphObj->SetGraphRoot(NewGraphRootIdentifiers)
749 Вызывает Settings->SetShowReferencers(ReferenceViewerParams.bShowReferencers)
750 Вызывает Settings->SetShowDependencies(ReferenceViewerParams.bShowDependencies)
752 Записывает в FixAndHideSearchDepthLimit значение ReferenceViewerParams.FixAndHideSearchDepthLimit
753 Если (FixAndHideSearchDepthLimit > 0)
755   Вызывает Settings->SetSearchDependencyDepthLimit(FixAndHideSearchDepthLimit)
756   Вызывает Settings->SetSearchReferencerDepthLimit(FixAndHideSearchDepthLimit)
757   Вызывает Settings->SetSearchDepthLimitEnabled(true)
759 Записывает в FixAndHideSearchBreadthLimit значение ReferenceViewerParams.FixAndHideSearchBreadthLimit
760 Если (FixAndHideSearchBreadthLimit > 0)
762   Вызывает Settings->SetSearchBreadthLimit(FixAndHideSearchBreadthLimit)
764 Записывает в bShowCollectionFilter значение ReferenceViewerParams.bShowCollectionFilter
765 Записывает в bShowPluginFilter значение ReferenceViewerParams.bShowPluginFilter
766 Записывает в bShowShowReferencesOptions значение ReferenceViewerParams.bShowShowReferencesOptions
767 Записывает в bShowShowSearchableNames значение ReferenceViewerParams.bShowShowSearchableNames
768 Записывает в bShowShowCodePackages значение ReferenceViewerParams.bShowShowCodePackages
770 Записывает в bShowShowFilteredPackagesOnly значение ReferenceViewerParams.bShowShowFilteredPackagesOnly
771 Если (ReferenceViewerParams.bShowFilteredPackagesOnly.IsSet())
773   Вызывает Settings->SetShowFilteredPackagesOnlyEnabled(ReferenceViewerParams.bShowFilteredPackagesOnly.GetValue())
777 Записывает в bShowCompactMode значение ReferenceViewerParams.bShowCompactMode
778 Если (ReferenceViewerParams.bCompactMode.IsSet())
780   Вызывает Settings->SetCompactModeEnabled(ReferenceViewerParams.bCompactMode.GetValue())
783 Если (Settings->IsShowManagementReferences())
785   Вызывает UAssetManager::Get().UpdateManagementDatabase()
788 Если (!ReferenceViewerParams.PluginFilter.IsEmpty())
790   Вызывает Settings->SetEnablePluginFilter(true)
791   Вызывает GraphObj->SetCurrentPluginFilter(ReferenceViewerParams.PluginFilter)
794 Вызывает RebuildGraph()
796 Вызывает UpdateIsPassingSearchFilterCallback()
799 Вызывает TriggerZoomToFit(0, 0)
800 Вызывает RegisterActiveTimer(0.1f, FWidgetActiveTimerDelegate::CreateSP(this, &SReferenceViewer::TriggerZoomToFit))
803 Вызывает HistoryManager.AddHistoryData()
805 Записывает в TemporaryPathBeingEdited значение NewGraphRootIdentifiers.Num() > 0 ? FText() : FText(LOCTEXT("NoAssetsFound", "No Assets Found"))
```

<a id="sym-162495"></a>

## SReferenceViewer::TriggerZoomToFit

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 808 · function

```
EActiveTimerReturnType SReferenceViewer::TriggerZoomToFit(double InCurrentTime,float InDeltaTime)
```

AST · строки 808–815

```
810 Если (GraphEditorPtr.IsValid())
812   Вызывает GraphEditorPtr->ZoomToFit(false)
814 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-162496"></a>

## SReferenceViewer::GetSelectedNodeAssetData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 817 · function

```
void SReferenceViewer::GetSelectedNodeAssetData(TArray<FAssetData> & OutAssetData) const
```

AST · строки 817–838

```
819 Объявляет — TSet<UObject*> SelectedNodes = GraphEditorPtr->GetSelectedNodes();
821 Вызывает Algo::TransformIf(SelectedNodes, OutAssetData, [](UObject* AssetToCheck) -> bool { // might need to do more just doing what is done above for now if (AssetToCheck != nullptr && AssetToCheck->IsA<UEdGraphNode_Reference>()) { return Cast<UEdGraphNode_Reference>(AssetToCheck)->GetAssetData().IsValid(); } else { return false; } }, [](UObject* NodeToGetDataFrom) -> FAssetData { return Cast<UEdGraphNode_Reference>(NodeToGetDataFrom)->GetAssetData(); })
```

<a id="sym-162497"></a>

## SReferenceViewer::GetSelectedNodeAssetData::__anon8fb4102d1402

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 823 · function

```
bool SReferenceViewer::GetSelectedNodeAssetData::__anon8fb4102d1402(UObject* AssetToCheck)
```

Лямбда AST · строки 823–833

```
822 Захват лямбды — []
825 Если (AssetToCheck != nullptr && AssetToCheck->IsA<UEdGraphNode_Reference>())
827   Возвращает Cast<UEdGraphNode_Reference>(AssetToCheck)->GetAssetData().IsValid()
829 Иначе
831   Возвращает false
```

<a id="sym-162498"></a>

## SReferenceViewer::GetSelectedNodeAssetData::__anon8fb4102d1502

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 835 · function

```
FAssetData SReferenceViewer::GetSelectedNodeAssetData::__anon8fb4102d1502(UObject* NodeToGetDataFrom)
```

Лямбда AST · строки 835–837

```
834 Захват лямбды — []
836 Возвращает Cast<UEdGraphNode_Reference>(NodeToGetDataFrom)->GetAssetData()
```

<a id="sym-162499"></a>

## SReferenceViewer::SetCurrentRegistrySource

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 840 · function

```
void SReferenceViewer::SetCurrentRegistrySource(const FAssetManagerEditorRegistrySource * RegistrySource)
```

Передаёт управление RebuildGraph без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 840–843

```
842 Вызывает RebuildGraph()
```

<a id="sym-162500"></a>

## SReferenceViewer::OnNodeDoubleClicked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 845 · function

```
void SReferenceViewer::OnNodeDoubleClicked(UEdGraphNode * Node)
```

AST · строки 845–895

```
847 Если (!GraphObj)
849   Завершает вызов без значения
852 Объявляет — const TArray<FAssetIdentifier> CurrentlyVisualizedAssets = GraphObj->GetCurrentGraphRootIdentifiers();
854 Объявляет — bool bDependency = false;
855 Объявляет — UEdGraphNode* ParentNode = nullptr;
856 Если (UEdGraphNode_Reference* ReferenceNode = Cast<UEdGraphNode_Reference>(Node))
859   Если (ReferenceNode->IsOverflow())
861     Если (ReferenceNode->GetReferencerPin()->LinkedTo.Num() > 0)
863       Записывает в ParentNode значение ReferenceNode->GetReferencerPin()->LinkedTo[0]->GetOwningNode()
865     Иначе
865       Если (ReferenceNode->GetDependencyPin()->LinkedTo.Num() > 0)
867         Записывает в bDependency значение true
868         Записывает в ParentNode значение ReferenceNode->GetDependencyPin()->LinkedTo[0]->GetOwningNode()
873 Объявляет — bool bFoundOverflow = false;
874 Если (ParentNode)
876   Если (UEdGraphNode_Reference* ParentReferenceNode = Cast<UEdGraphNode_Reference>(ParentNode))
878     Объявляет — FAssetIdentifier ParentID = ParentReferenceNode->GetIdentifier();
879     Вызывает GraphObj->ExpandNode(bDependency, ParentID)
880     Записывает в bFoundOverflow значение true
884 Если (!bFoundOverflow)
887   Вызывает Settings->SetFindPathEnabled(false)
889   Объявляет — TSet<UObject*> Nodes;
890   Вызывает Nodes.Add(Node)
891   Вызывает ReCenterGraphOnNodes( Nodes )
894 Вызывает OnReferenceViewerSelectionChanged().Broadcast(CurrentlyVisualizedAssets, GraphObj->GetCurrentGraphRootIdentifiers())
```

<a id="sym-162501"></a>

## SReferenceViewer::RebuildGraph

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 897 · function

```
void SReferenceViewer::RebuildGraph()
```

AST · строки 897–931

```
899 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
900 Если (AssetRegistryModule.Get().IsLoadingAssets())
903   Если (!AssetRegistryModule.Get().OnFilesLoaded().IsBoundToObject(this))
905     Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddSP(this, &SReferenceViewer::OnInitialAssetRegistrySearchComplete)
908 Иначе
911   Если (GraphObj)
913     Вызывает GraphObj->RebuildGraph()
916   Записывает в bDirtyResults значение false
917   Если (!AssetRefreshHandle.IsValid())
920     Записывает в AssetRefreshHandle значение AssetRegistryModule.Get().OnAssetUpdated().AddSP(this, &SReferenceViewer::OnAssetRegistryChanged)
921     Вызывает AssetRegistryModule.Get().OnAssetAdded().AddSP(this, &SReferenceViewer::OnAssetRegistryChanged)
922     Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddSP(this, &SReferenceViewer::OnAssetRegistryChanged)
925   Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
926   Если (!PluginManager.OnPluginEdited().IsBoundToObject(this))
928     Вызывает PluginManager.OnPluginEdited().AddSP(this, &SReferenceViewer::OnPluginEdited)
```

<a id="sym-162502"></a>

## SReferenceViewer::OnCreateGraphActionMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 933 · function

```
FActionMenuContent SReferenceViewer::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

Возвращает результат FActionMenuContent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 933–937

```
936 Возвращает FActionMenuContent()
```

<a id="sym-162503"></a>

## SReferenceViewer::IsBackEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 939 · function

```
bool SReferenceViewer::IsBackEnabled() const
```

Возвращает результат HistoryManager.CanGoBack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 939–942

```
941 Возвращает HistoryManager.CanGoBack()
```

<a id="sym-162504"></a>

## SReferenceViewer::IsForwardEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 944 · function

```
bool SReferenceViewer::IsForwardEnabled() const
```

Возвращает результат HistoryManager.CanGoForward без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 944–947

```
946 Возвращает HistoryManager.CanGoForward()
```

<a id="sym-162505"></a>

## SReferenceViewer::BackClicked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 949 · function

```
void SReferenceViewer::BackClicked()
```

AST · строки 949–958

```
952 Объявляет — const TArray<FAssetIdentifier> CurrentlyVisualizedAssets = GraphObj->GetCurrentGraphRootIdentifiers();
954 Вызывает Settings->SetFindPathEnabled(false)
955 Вызывает HistoryManager.GoBack()
957 Вызывает OnReferenceViewerSelectionChanged().Broadcast(CurrentlyVisualizedAssets, GraphObj->GetCurrentGraphRootIdentifiers())
```

<a id="sym-162506"></a>

## SReferenceViewer::ForwardClicked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 960 · function

```
void SReferenceViewer::ForwardClicked()
```

AST · строки 960–969

```
963 Объявляет — const TArray<FAssetIdentifier> CurrentlyVisualizedAssets = GraphObj->GetCurrentGraphRootIdentifiers();
965 Вызывает Settings->SetFindPathEnabled(false)
966 Вызывает HistoryManager.GoForward()
968 Вызывает OnReferenceViewerSelectionChanged().Broadcast(CurrentlyVisualizedAssets, GraphObj->GetCurrentGraphRootIdentifiers())
```

<a id="sym-162507"></a>

## SReferenceViewer::RefreshClicked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 971 · function

```
void SReferenceViewer::RefreshClicked()
```

AST · строки 971–976

```
973 Вызывает RebuildGraph()
974 Вызывает TriggerZoomToFit(0, 0)
975 Вызывает RegisterActiveTimer(0.1f, FWidgetActiveTimerDelegate::CreateSP(this, &SReferenceViewer::TriggerZoomToFit))
```

<a id="sym-162508"></a>

## SReferenceViewer::GraphNavigateHistoryBack

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 978 · function

```
void SReferenceViewer::GraphNavigateHistoryBack()
```

Передаёт управление BackClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 978–981

```
980 Вызывает BackClicked()
```

<a id="sym-162509"></a>

## SReferenceViewer::GraphNavigateHistoryForward

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 983 · function

```
void SReferenceViewer::GraphNavigateHistoryForward()
```

Передаёт управление ForwardClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 983–986

```
985 Вызывает ForwardClicked()
```

<a id="sym-162510"></a>

## SReferenceViewer::GetHistoryBackTooltip

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 988 · function

```
FText SReferenceViewer::GetHistoryBackTooltip() const
```

AST · строки 988–996

```
990 Объявляет — const FReferenceViewerHistoryData* HistoryData = HistoryManager.GetBackHistoryData();
991 Если (HistoryData != nullptr)
993   Возвращает FText::Format( LOCTEXT("HistoryBackTooltip", "Back to {0}"), GetIdentifierSummaryText(HistoryData->Identifiers) )
995 Возвращает FText::GetEmpty()
```

<a id="sym-162511"></a>

## SReferenceViewer::GetHistoryForwardTooltip

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 998 · function

```
FText SReferenceViewer::GetHistoryForwardTooltip() const
```

AST · строки 998–1006

```
1000 Объявляет — const FReferenceViewerHistoryData* HistoryData = HistoryManager.GetForwardHistoryData();
1001 Если (HistoryData != nullptr)
1003   Возвращает FText::Format( LOCTEXT("HistoryForwardTooltip", "Forward to {0}"), GetIdentifierSummaryText(HistoryData->Identifiers) )
1005 Возвращает FText::GetEmpty()
```

<a id="sym-162512"></a>

## SReferenceViewer::GetAddressBarText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1008 · function

```
FText SReferenceViewer::GetAddressBarText() const
```

AST · строки 1008–1023

```
1010 Если ( GraphObj )
1012   Если (TemporaryPathBeingEdited.IsEmpty())
1014     Возвращает GetIdentifierSummaryText(GraphObj->GetCurrentGraphRootIdentifiers())
1016   Иначе
1018     Возвращает TemporaryPathBeingEdited
1022 Возвращает FText()
```

<a id="sym-162513"></a>

## SReferenceViewer::GetIdentifierSummaryText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1025 · function

```
FText SReferenceViewer::GetIdentifierSummaryText(const TArray<FAssetIdentifier> & Identifiers) const
```

AST · строки 1025–1043

```
1027 Если (Identifiers.Num() == 1)
1029   Возвращает GetIdentifierText(Identifiers[0])
1031 Иначе
1031   Если (Identifiers.Num() > 1)
1033     Возвращает FText::Format( LOCTEXT("AddressBarMultiplePackagesText", "{0} and {1} others"), GetIdentifierText(Identifiers[0]), FText::AsNumber(Identifiers.Num() - 1) )
1039   Иначе
1041     Возвращает LOCTEXT("NoAssetFoundText", "No Assets Found")
```

<a id="sym-162514"></a>

## SReferenceViewer::GetIdentifierText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1045 · function

```
FText SReferenceViewer::GetIdentifierText(const FAssetIdentifier & Identifier) const
```

AST · строки 1045–1061

```
1047 Если (bShowingContentVersePath && !Identifier.GetPrimaryAssetId().IsValid() && !Identifier.IsValue())
1049   Объявляет — TMap<FName, FAssetData> Assets;
1050   Вызывает UE::AssetRegistry::GetAssetForPackages({ Identifier.PackageName }, Assets)
1051   Если (const FAssetData* Asset = Assets.Find(Identifier.PackageName))
1053     Объявляет — UE::Core::FVersePath VersePath = Asset->GetVersePath();
1054     Если (VersePath.IsValid())
1056       Возвращает FText::FromString(MoveTemp(VersePath).ToString())
1060 Возвращает FText::FromString(Identifier.ToString())
```

<a id="sym-162515"></a>

## SReferenceViewer::GetStatusText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1063 · function

```
FText SReferenceViewer::GetStatusText() const
```

AST · строки 1063–1098

```
1065 Объявляет — FString DirtyPackages;
1066 Если (GraphObj)
1068   Объявляет — const TArray<FAssetIdentifier>& CurrentGraphRootPackageNames = GraphObj->GetCurrentGraphRootIdentifiers();
1070   Перебор — for (const FAssetIdentifier& CurrentAsset : CurrentGraphRootPackageNames)
1072     Если (CurrentAsset.IsPackage())
1074       Объявляет — FString PackageString = CurrentAsset.PackageName.ToString();
1075       Объявляет — UPackage* InMemoryPackage = FindPackage(nullptr, *PackageString);
1076       Если (InMemoryPackage && InMemoryPackage->IsDirty())
1078         Обновляет DirtyPackages операцией += с FPackageName::GetShortName(*PackageString)
1081         Выходит из ближайшего цикла или switch — break;
1087 Если (DirtyPackages.Len() > 0)
1089   Возвращает FText::Format(LOCTEXT("ModifiedWarning", "Showing old saved references for edited asset {0}"), FText::FromString(DirtyPackages))
1092 Если (bDirtyResults)
1094   Возвращает LOCTEXT("DirtyWarning", "Saved references changed, refresh for update")
1097 Возвращает FText()
```

<a id="sym-162516"></a>

## SReferenceViewer::GetCenteredStatusText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1100 · function

```
FText SReferenceViewer::GetCenteredStatusText() const
```

AST · строки 1100–1108

```
1102 Если (GraphObj && GraphObj->Nodes.IsEmpty())
1104   Возвращает LOCTEXT("NoAssets", "No Assets Found")
1107 Возвращает FText()
```

<a id="sym-162517"></a>

## SReferenceViewer::GetCenteredStatusVisibility

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1110 · function

```
EVisibility SReferenceViewer::GetCenteredStatusVisibility() const
```

AST · строки 1110–1118

```
1112 Если (GraphObj && GraphObj->Nodes.IsEmpty())
1114   Возвращает EVisibility::Visible
1117 Возвращает EVisibility::Collapsed
```

<a id="sym-162518"></a>

## SReferenceViewer::OnAddressBarTextCommitted

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1120 · function

```
void SReferenceViewer::OnAddressBarTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 1120–1173

```
1122 Если (CommitInfo == ETextCommit::OnEnter)
1124   Если (!GraphObj)
1126     Завершает вызов без значения
1129   Объявляет — const TArray<FAssetIdentifier> CurrentlyVisualizedAssets = GraphObj->GetCurrentGraphRootIdentifiers();
1131   Объявляет — TArray<FAssetIdentifier> NewPaths;
1132   Объявляет — FAssetIdentifier NewPath = FAssetIdentifier::FromString(NewText.ToString());
1134   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked< FAssetRegistryModule >(TEXT("AssetRegistry"));
1135   Объявляет — IAssetRegistry* AssetRegistry = &AssetRegistryModule.Get();
1138   Объявляет — TArray<FAssetIdentifier> UnusedDependencies;
1139   Если (NewPath.IsValid() && AssetRegistry->GetDependencies(NewPath, UnusedDependencies))
1141     Вызывает NewPaths.Add(NewPath)
1143   Иначе
1143     Если (bShowingContentVersePath)
1147       Объявляет — UE::Core::FVersePath VersePath;
1148       Если (UE::Core::FVersePath::TryMake(VersePath, NewText.ToString()))
1150         Объявляет — FAssetData AssetData = FAssetToolsModule::GetModule().Get().FindAssetByVersePath(VersePath);
1151         Если (AssetData.IsValid())
1153           Записывает в NewPath значение FAssetIdentifier(AssetData.PackageName)
1154           Если (AssetRegistry->GetDependencies(NewPath, UnusedDependencies))
1156             Вызывает NewPaths.Add(NewPath)
1162   Если (CurrentlyVisualizedAssets != NewPaths)
1164     Вызывает SetGraphRootIdentifiers(NewPaths)
1166     Вызывает OnReferenceViewerSelectionChanged().Broadcast(CurrentlyVisualizedAssets, GraphObj->GetCurrentGraphRootIdentifiers())
1171   Записывает в TemporaryPathBeingEdited значение FText()
```

<a id="sym-162519"></a>

## SReferenceViewer::OnAddressBarTextChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1175 · function

```
void SReferenceViewer::OnAddressBarTextChanged(const FText & NewText)
```

Выполняет присваивание TemporaryPathBeingEdited из NewText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1175–1178

```
1177 Записывает в TemporaryPathBeingEdited значение NewText
```

<a id="sym-162520"></a>

## SReferenceViewer::OnApplyHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1180 · function

```
void SReferenceViewer::OnApplyHistoryData(const FReferenceViewerHistoryData & History)
```

AST · строки 1180–1194

```
1182 Если ( GraphObj )
1184   Вызывает GraphObj->SetGraphRoot(History.Identifiers)
1185   Объявляет — UEdGraphNode_Reference* NewRootNode = GraphObj->RebuildGraph();
1187   Если ( NewRootNode && ensure(GraphEditorPtr.IsValid()) )
1189     Вызывает GraphEditorPtr->SetNodeSelection(NewRootNode, true)
1192   Записывает в TemporaryPathBeingEdited значение FText()
```

<a id="sym-162521"></a>

## SReferenceViewer::OnUpdateHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1196 · function

```
void SReferenceViewer::OnUpdateHistoryData(FReferenceViewerHistoryData & HistoryData) const
```

AST · строки 1196–1207

```
1198 Если ( GraphObj )
1200   Объявляет — const TArray<FAssetIdentifier>& CurrentGraphRootIdentifiers = GraphObj->GetCurrentGraphRootIdentifiers();
1201   Записывает в HistoryData.Identifiers значение CurrentGraphRootIdentifiers
1203 Иначе
1205   Вызывает HistoryData.Identifiers.Empty()
```

<a id="sym-162522"></a>

## SReferenceViewer::OnUpdateFilterBar

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1209 · function

```
void SReferenceViewer::OnUpdateFilterBar()
```

AST · строки 1209–1255

```
1211 Записывает в bRebuildingFilters значение true
1213 Если (GraphObj)
1215   Объявляет — const TSet<FTopLevelAssetPath> AllClasses = GraphObj->GetAssetTypes();
1216   Если (Settings->AutoUpdateFilters())
1218     Вызывает FilterWidget->RemoveAllFilters()
1219     Перебор — for (const FTopLevelAssetPath& AssetClassPath : AllClasses)
1221       Если (FilterWidget->DoesAssetTypeFilterExist(AssetClassPath))
1223         Вызывает FilterWidget->SetAssetTypeFilterCheckState(AssetClassPath, ECheckBoxState::Checked)
1226       Иначе
1228         Объявляет — TArray<FTopLevelAssetPath> AncestorClassNames;
1230         Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked< FAssetRegistryModule >( TEXT("AssetRegistry") );
1231         Вызывает AssetRegistryModule.Get().GetAncestorClassNames(AssetClassPath, AncestorClassNames)
1233         Перебор — for (const FTopLevelAssetPath& AssetClassAncestor : AncestorClassNames)
1235           Если (FilterWidget->DoesAssetTypeFilterExist(AssetClassAncestor))
1237             Вызывает FilterWidget->SetAssetTypeFilterCheckState(AssetClassAncestor, ECheckBoxState::Checked)
1238             Выходит из ближайшего цикла или switch — break;
1244     Вызывает GraphObj->SetCurrentFilterCollection(FilterWidget->GetAllActiveFilters())
1247   Иначе
1249     Вызывает FilterWidget->LoadSettings()
1250     Вызывает GraphObj->SetCurrentFilterCollection(FilterWidget->GetAllActiveFilters())
1254 Записывает в bRebuildingFilters значение false
```

<a id="sym-162523"></a>

## SReferenceViewer::OnSearchDepthEnabledChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1257 · function

```
void SReferenceViewer::OnSearchDepthEnabledChanged(ECheckBoxState NewState)
```

AST · строки 1257–1261

```
1259 Вызывает Settings->SetSearchDepthLimitEnabled(NewState == ECheckBoxState::Checked)
1260 Вызывает RebuildGraph()
```

<a id="sym-162524"></a>

## SReferenceViewer::IsSearchDepthEnabledChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1263 · function

```
ECheckBoxState SReferenceViewer::IsSearchDepthEnabledChecked() const
```

AST · строки 1263–1266

```
1265 Возвращает Settings->IsSearchDepthLimited() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-162525"></a>

## SReferenceViewer::GetSearchDependencyDepthCount

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1268 · function

```
int32 SReferenceViewer::GetSearchDependencyDepthCount() const
```

Возвращает результат Settings->GetSearchDependencyDepthLimit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1268–1271

```
1270 Возвращает Settings->GetSearchDependencyDepthLimit()
```

<a id="sym-162526"></a>

## SReferenceViewer::GetSearchReferencerDepthCount

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1273 · function

```
int32 SReferenceViewer::GetSearchReferencerDepthCount() const
```

Возвращает результат Settings->GetSearchReferencerDepthLimit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1273–1276

```
1275 Возвращает Settings->GetSearchReferencerDepthLimit()
```

<a id="sym-162527"></a>

## SReferenceViewer::OnSearchDependencyDepthCommitted

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1278 · function

```
void SReferenceViewer::OnSearchDependencyDepthCommitted(int32 NewValue)
```

AST · строки 1278–1285

```
1280 Если (NewValue != Settings->GetSearchDependencyDepthLimit())
1282   Вызывает Settings->SetSearchDependencyDepthLimit(NewValue)
1283   Вызывает RebuildGraph()
```

<a id="sym-162528"></a>

## SReferenceViewer::OnSearchReferencerDepthCommitted

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1287 · function

```
void SReferenceViewer::OnSearchReferencerDepthCommitted(int32 NewValue)
```

AST · строки 1287–1294

```
1289 Если (NewValue != Settings->GetSearchReferencerDepthLimit())
1291   Вызывает Settings->SetSearchReferencerDepthLimit(NewValue)
1292   Вызывает RebuildGraph()
```

<a id="sym-162529"></a>

## SReferenceViewer::OnEnableCollectionFilterChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1296 · function

```
void SReferenceViewer::OnEnableCollectionFilterChanged(ECheckBoxState NewState)
```

AST · строки 1296–1305

```
1298 Объявляет — const bool bNewValue = NewState == ECheckBoxState::Checked;
1299 Объявляет — const bool bCurrentValue = Settings->GetEnableCollectionFilter();
1300 Если (bCurrentValue != bNewValue)
1302   Вызывает Settings->SetEnableCollectionFilter(NewState == ECheckBoxState::Checked)
1303   Вызывает RebuildGraph()
```

<a id="sym-162530"></a>

## SReferenceViewer::IsEnableCollectionFilterChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1307 · function

```
ECheckBoxState SReferenceViewer::IsEnableCollectionFilterChecked() const
```

AST · строки 1307–1310

```
1309 Возвращает Settings->GetEnableCollectionFilter() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-162531"></a>

## SReferenceViewer::GetCollectionComboButtonText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1312 · function

```
FText SReferenceViewer::GetCollectionComboButtonText() const
```

AST · строки 1312–1319

```
1314 Объявляет — ICollectionContainer* CurrentCollectionContainer = nullptr;
1315 Объявляет — FName CurrentCollectionName;
1316 Вызывает GraphObj->GetCurrentCollectionFilter(CurrentCollectionContainer, CurrentCollectionName)
1318 Возвращает FText::FromName(CurrentCollectionName)
```

<a id="sym-162532"></a>

## SReferenceViewer::CollectionFilterAddMenuEntry

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1321 · function

```
void SReferenceViewer::CollectionFilterAddMenuEntry(FMenuBuilder & MenuBuilder,const TSharedPtr<ICollectionContainer> & CollectionContainer,const FName & CollectionName)
```

AST · строки 1321–1357

```
1323 Объявляет — FExecuteAction ActionClicked = FExecuteAction::CreateLambda([this, CollectionContainer, CollectionName]() { // Make sure collection filtering is enabled now that the user clicked something in the menu. Settings->SetEnableCollectionFilter(true); ICollectionContainer* CurrentCollectionContainer = nullptr; FName CurrentCollectionName; GraphObj->GetCurrentCollectionFilter(CurrentCollectionContainer, CurrentCollectionName); // Update the filter and rebuild the graph if the filter changed. if (CurrentCollectionContainer != CollectionContainer.Get() || CurrentCollectionName != CollectionName) { GraphObj->SetCurrentCollectionFilter(CollectionContainer, CollectionName); RebuildGraph(); } });
1340 Объявляет — FIsActionChecked ActionChecked = FIsActionChecked::CreateLambda([this, CollectionContainer, CollectionName]() -> bool { ICollectionContainer* CurrentCollectionContainer = nullptr; FName CurrentCollectionName; GraphObj->GetCurrentCollectionFilter(CurrentCollectionContainer, CurrentCollectionName); return CurrentCollectionContainer == CollectionContainer.Get() && CurrentCollectionName == CollectionName; });
1349 Вызывает MenuBuilder.AddMenuEntry( FText::FromName(CollectionName), FText::FromName(CollectionName), FSlateIcon(), FUIAction(ActionClicked, FCanExecuteAction(), ActionChecked), NAME_None, //InExtensionHook EUserInterfaceActionType::RadioButton )
```

<a id="sym-162533"></a>

## SReferenceViewer::CollectionFilterAddMenuEntry::__anon8fb4102d1602

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1324 · function

```
SReferenceViewer::CollectionFilterAddMenuEntry::__anon8fb4102d1602()
```

Лямбда AST · строки 1324–1338

```
1323 Захват лямбды — [this, CollectionContainer, CollectionName]
1326 Вызывает Settings->SetEnableCollectionFilter(true)
1328 Объявляет — ICollectionContainer* CurrentCollectionContainer = nullptr;
1329 Объявляет — FName CurrentCollectionName;
1330 Вызывает GraphObj->GetCurrentCollectionFilter(CurrentCollectionContainer, CurrentCollectionName)
1333 Если (CurrentCollectionContainer != CollectionContainer.Get() || CurrentCollectionName != CollectionName)
1335   Вызывает GraphObj->SetCurrentCollectionFilter(CollectionContainer, CollectionName)
1336   Вызывает RebuildGraph()
```

<a id="sym-162534"></a>

## SReferenceViewer::CollectionFilterAddMenuEntry::__anon8fb4102d1702

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1341 · function

```
bool SReferenceViewer::CollectionFilterAddMenuEntry::__anon8fb4102d1702()
```

Лямбда AST · строки 1341–1347

```
1340 Захват лямбды — [this, CollectionContainer, CollectionName]
1342 Объявляет — ICollectionContainer* CurrentCollectionContainer = nullptr;
1343 Объявляет — FName CurrentCollectionName;
1344 Вызывает GraphObj->GetCurrentCollectionFilter(CurrentCollectionContainer, CurrentCollectionName)
1346 Возвращает CurrentCollectionContainer == CollectionContainer.Get() && CurrentCollectionName == CollectionName
```

<a id="sym-162535"></a>

## SReferenceViewer::BuildCollectionFilterMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1359 · function

```
TSharedRef<SWidget> SReferenceViewer::BuildCollectionFilterMenu()
```

AST · строки 1359–1425

```
1361 Объявляет — FMenuBuilder MenuBuilder(true /* Pass true to close dropdown after selection. */, nullptr);
1363 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CollectionFilterSelectNone", "Select None"), LOCTEXT("CollectionFilterSelectNoCollection", "Select no collection."), FSlateIcon(), FExecuteAction::CreateLambda([this]() { // Make sure collection filtering is enabled. Settings->SetEnableCollectionFilter(true); GraphObj->SetCurrentCollectionFilter(nullptr, NAME_None); RebuildGraph(); }) )
1377 Объявляет — TArray<TSharedPtr<ICollectionContainer>> CollectionContainers;
1378 Вызывает FCollectionManagerModule::GetModule().Get().GetVisibleCollectionContainers(CollectionContainers)
1380 Если (CollectionContainers.Num() == 1)
1382   Вызывает MenuBuilder.AddSeparator()
1385 Объявляет — TArray<FName> CollectionNames;
1386 Объявляет — TArray<FCollectionNameType> AllCollections;
1387 Перебор — for (const TSharedPtr<ICollectionContainer>& CollectionContainer : CollectionContainers)
1389   Вызывает CollectionNames.Reset()
1390   Вызывает AllCollections.Reset()
1392   Вызывает CollectionContainer->GetCollections(AllCollections)
1394   Вызывает CollectionNames.Reserve(AllCollections.Num())
1395   Перебор — for (const FCollectionNameType& Collection : AllCollections)
1397     Объявляет — ECollectionStorageMode::Type StorageMode = ECollectionStorageMode::Static;
1398     Вызывает CollectionContainer->GetCollectionStorageMode(Collection.Name, Collection.Type, StorageMode)
1400     Если (StorageMode == ECollectionStorageMode::Static)
1402       Вызывает CollectionNames.AddUnique(Collection.Name)
1406   Вызывает CollectionNames.Sort([](const FName& A, const FName& B) { return A.Compare(B) < 0; })
1408   Если (CollectionContainers.Num() != 1)
1410     Вызывает MenuBuilder.BeginSection(NAME_None, CollectionContainer->GetCollectionSource()->GetTitle())
1413   Перебор — for (const FName& CollectionName : CollectionNames)
1415     Вызывает CollectionFilterAddMenuEntry(MenuBuilder, CollectionContainer, CollectionName)
1418   Если (CollectionContainers.Num() != 1)
1420     Вызывает MenuBuilder.EndSection()
1424 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-162536"></a>

## SReferenceViewer::BuildCollectionFilterMenu::__anon8fb4102d1802

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1368 · function

```
SReferenceViewer::BuildCollectionFilterMenu::__anon8fb4102d1802()
```

Лямбда AST · строки 1368–1374

```
1367 Захват лямбды — [this]
1370 Вызывает Settings->SetEnableCollectionFilter(true)
1372 Вызывает GraphObj->SetCurrentCollectionFilter(nullptr, NAME_None)
1373 Вызывает RebuildGraph()
```

<a id="sym-162537"></a>

## SReferenceViewer::BuildCollectionFilterMenu::__anon8fb4102d1902

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1406 · function

```
SReferenceViewer::BuildCollectionFilterMenu::__anon8fb4102d1902(const FName& A, const FName& B)
```

Лямбда AST · строки 1406–1406

```
1406 Захват лямбды — []
1406 Возвращает A.Compare(B) < 0
```

<a id="sym-162538"></a>

## SReferenceViewer::OnEnablePluginFilterChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1427 · function

```
void SReferenceViewer::OnEnablePluginFilterChanged(ECheckBoxState NewState)
```

AST · строки 1427–1437

```
1429 Объявляет — const bool bNewValue = NewState == ECheckBoxState::Checked;
1431 Объявляет — const bool bCurrentValue = Settings->GetEnablePluginFilter();
1432 Если (bCurrentValue != bNewValue)
1434   Вызывает Settings->SetEnablePluginFilter(NewState == ECheckBoxState::Checked)
1435   Вызывает RebuildGraph()
```

<a id="sym-162539"></a>

## SReferenceViewer::IsEnablePluginFilterChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1439 · function

```
ECheckBoxState SReferenceViewer::IsEnablePluginFilterChecked() const
```

AST · строки 1439–1442

```
1441 Возвращает Settings->GetEnablePluginFilter() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-162540"></a>

## SReferenceViewer::PluginFilterAddMenuEntry

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1444 · function

```
void SReferenceViewer::PluginFilterAddMenuEntry(FMenuBuilder & MenuBuilder,const FName & PluginName,const FText & Label,const FText & ToolTip)
```

AST · строки 1444–1484

```
1446 Объявляет — FExecuteAction ActionClicked = FExecuteAction::CreateLambda([this, PluginName]() { TArray<FName> CurrentPluginFilter = GraphObj->GetCurrentPluginFilter(); // We just got checked if we don't exist in the current plugin filter. const bool bNewChecked = !CurrentPluginFilter.Contains(PluginName); if (bNewChecked) { // Make sure plugin filtering is enabled now that something was checked. Settings->SetEnablePluginFilter(true); CurrentPluginFilter.AddUnique(PluginName); } else if (CurrentPluginFilter.Contains(PluginName)) { CurrentPluginFilter.RemoveAll([PluginName](const FName& Name) { return Name == PluginName; }); } GraphObj->SetCurrentPluginFilter(CurrentPluginFilter); RebuildGraph(); });
1471 Объявляет — FIsActionChecked ActionChecked = FIsActionChecked::CreateLambda([this, PluginName]() -> bool { return GraphObj->GetCurrentPluginFilter().Contains(PluginName); });
1476 Вызывает MenuBuilder.AddMenuEntry( Label, ToolTip, FSlateIcon(), FUIAction(ActionClicked, FCanExecuteAction(), ActionChecked), NAME_None, //InExtensionHook EUserInterfaceActionType::ToggleButton )
```

<a id="sym-162541"></a>

## SReferenceViewer::PluginFilterAddMenuEntry::__anon8fb4102d1a02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1447 · function

```
SReferenceViewer::PluginFilterAddMenuEntry::__anon8fb4102d1a02()
```

Лямбда AST · строки 1447–1469

```
1446 Захват лямбды — [this, PluginName]
1448 Объявляет — TArray<FName> CurrentPluginFilter = GraphObj->GetCurrentPluginFilter();
1450 Объявляет — const bool bNewChecked = !CurrentPluginFilter.Contains(PluginName);
1452 Если (bNewChecked)
1455   Вызывает Settings->SetEnablePluginFilter(true)
1457   Вызывает CurrentPluginFilter.AddUnique(PluginName)
1459 Иначе
1459   Если (CurrentPluginFilter.Contains(PluginName))
1461     Вызывает CurrentPluginFilter.RemoveAll([PluginName](const FName& Name) { return Name == PluginName; })
1467 Вызывает GraphObj->SetCurrentPluginFilter(CurrentPluginFilter)
1468 Вызывает RebuildGraph()
```

<a id="sym-162542"></a>

## SReferenceViewer::PluginFilterAddMenuEntry::__anon8fb4102d1a02::__anon8fb4102d1b02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1462 · function

```
SReferenceViewer::PluginFilterAddMenuEntry::__anon8fb4102d1a02::__anon8fb4102d1b02(const FName& Name)
```

Лямбда AST · строки 1462–1464

```
1461 Захват лямбды — [PluginName]
1463 Возвращает Name == PluginName
```

<a id="sym-162543"></a>

## SReferenceViewer::PluginFilterAddMenuEntry::__anon8fb4102d1c02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1472 · function

```
bool SReferenceViewer::PluginFilterAddMenuEntry::__anon8fb4102d1c02()
```

Лямбда AST · строки 1472–1474

```
1471 Захват лямбды — [this, PluginName]
1473 Возвращает GraphObj->GetCurrentPluginFilter().Contains(PluginName)
```

<a id="sym-162544"></a>

## SReferenceViewer::BuildPluginFilterMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1486 · function

```
TSharedRef<SWidget> SReferenceViewer::BuildPluginFilterMenu()
```

AST · строки 1486–1593

```
1488 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
1490 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PluginFilterSelectAll", "Select All"), LOCTEXT("PluginFilterSelectAllPlugins", "Select all plugins."), FSlateIcon(), FExecuteAction::CreateLambda([this]() { // Make sure plugin filtering is enabled. Settings->SetEnablePluginFilter(true); GraphObj->SetCurrentPluginFilter(GraphObj->GetEncounteredPluginsAmongNodes()); RebuildGraph(); }) )
1504 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PluginFilterSelectNone", "Select None"), LOCTEXT("PluginFilterSelectNoPlugins", "Select no plugins."), FSlateIcon(), FExecuteAction::CreateLambda([this]() { // Make sure plugin filtering is enabled. Settings->SetEnablePluginFilter(true); GraphObj->SetCurrentPluginFilter(TArray<FName>()); RebuildGraph(); }) )
1518 Объявляет — TArray<FName> PluginNames = GraphObj->GetEncounteredPluginsAmongNodes();
1519 Если (PluginNames.IsEmpty())
1521   Возвращает MenuBuilder.MakeWidget()
1525 Объявляет — TMap<FName, TSharedRef<IPlugin>> EnabledPlugins;
1527 Объявляет — TArray<TSharedRef<IPlugin>> EnabledPluginsWithContent = IPluginManager::Get().GetEnabledPluginsWithContent();
1528 Вызывает EnabledPlugins.Reserve(EnabledPluginsWithContent.Num())
1529 Перебор — for (TSharedRef<IPlugin>& Plugin : EnabledPluginsWithContent)
1531   Объявляет — const FName Name = FName(Plugin->GetName());
1532   Вызывает EnabledPlugins.Add(Name, MoveTemp(Plugin))
1536 Операция — struct FPluginFilter { FPluginFilter(FName InPluginName, const TSharedRef<IPlugin>* InPlugin) : PluginName(InPluginName) , bIsPlugin(InPlugin != nullptr) , ToolTip(FText::FromName(InPluginName)) { if (InPlugin != nullptr) { Label = FText::FromString((*InPlugin)->GetFriendlyName()); } else { Label = ToolTip; } } FName PluginName; bool bIsPlugin; FText Label; FText ToolTip; }
1559 Объявляет — TArray<FPluginFilter> PluginFilters;
1560 Вызывает PluginFilters.Reserve(PluginNames.Num())
1562 Перебор — for (const FName& PluginName : PluginNames)
1564   Вызывает PluginFilters.Emplace(PluginName, EnabledPlugins.Find(PluginName))
1568 Вызывает PluginFilters.Sort([](const FPluginFilter& A, const FPluginFilter& B) { if (A.bIsPlugin != B.bIsPlugin) { return !A.bIsPlugin; } return A.Label.CompareTo(B.Label) < 0; })
1577 Вызывает MenuBuilder.AddSeparator()
1579 Цикл — for (int32 Index = 0; Index < PluginFilters.Num(); ++Index)
1581   Объявляет — const FPluginFilter& PluginFilter = PluginFilters[Index];
1584   Если (Index > 0 && PluginFilters[Index - 1].bIsPlugin != PluginFilter.bIsPlugin)
1586     Вызывает MenuBuilder.AddSeparator()
1589   Вызывает PluginFilterAddMenuEntry(MenuBuilder, PluginFilter.PluginName, PluginFilter.Label, PluginFilter.ToolTip)
1592 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-162545"></a>

## SReferenceViewer::BuildPluginFilterMenu::__anon8fb4102d1d02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1495 · function

```
SReferenceViewer::BuildPluginFilterMenu::__anon8fb4102d1d02()
```

Лямбда AST · строки 1495–1501

```
1494 Захват лямбды — [this]
1497 Вызывает Settings->SetEnablePluginFilter(true)
1499 Вызывает GraphObj->SetCurrentPluginFilter(GraphObj->GetEncounteredPluginsAmongNodes())
1500 Вызывает RebuildGraph()
```

<a id="sym-162546"></a>

## SReferenceViewer::BuildPluginFilterMenu::__anon8fb4102d1e02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1509 · function

```
SReferenceViewer::BuildPluginFilterMenu::__anon8fb4102d1e02()
```

Лямбда AST · строки 1509–1515

```
1508 Захват лямбды — [this]
1511 Вызывает Settings->SetEnablePluginFilter(true)
1513 Вызывает GraphObj->SetCurrentPluginFilter(TArray<FName>())
1514 Вызывает RebuildGraph()
```

<a id="sym-162547"></a>

## SReferenceViewer::BuildPluginFilterMenu::FPluginFilter::FPluginFilter

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1538 · function

```
SReferenceViewer::BuildPluginFilterMenu::FPluginFilter::FPluginFilter(FName InPluginName,const TSharedRef<IPlugin> * InPlugin)
```

AST · строки 1538–1551

```
1539 Инициализирует — : PluginName(InPluginName) , bIsPlugin(InPlugin != nullptr) , ToolTip(FText::FromName(InPluginName))
1543 Если (InPlugin != nullptr)
1545   Записывает в Label значение FText::FromString((*InPlugin)->GetFriendlyName())
1547 Иначе
1549   Записывает в Label значение ToolTip
```

<a id="sym-162548"></a>

## SReferenceViewer::BuildPluginFilterMenu::__anon8fb4102d1f02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1569 · function

```
SReferenceViewer::BuildPluginFilterMenu::__anon8fb4102d1f02(const FPluginFilter& A, const FPluginFilter& B)
```

Лямбда AST · строки 1569–1575

```
1568 Захват лямбды — []
1570 Если (A.bIsPlugin != B.bIsPlugin)
1572   Возвращает !A.bIsPlugin
1574 Возвращает A.Label.CompareTo(B.Label) < 0
```

<a id="sym-162549"></a>

## SReferenceViewer::GetPluginComboButtonText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1595 · function

```
FText SReferenceViewer::GetPluginComboButtonText() const
```

AST · строки 1595–1618

```
1597 Объявляет — const TArray<FName> CurrentPluginFilter = GraphObj->GetCurrentPluginFilter();
1599 Если (CurrentPluginFilter.IsEmpty())
1601   Возвращает LOCTEXT("PluginFilterNothingSelected", "None")
1603 Иначе
1603   Если (CurrentPluginFilter.Num() == 1)
1605     Объявляет — FNameBuilder NameBuilder;
1606     Вызывает CurrentPluginFilter[0].AppendString(NameBuilder)
1607     Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(NameBuilder);
1608     Если (Plugin)
1610       Возвращает FText::FromString(Plugin->GetFriendlyName())
1612     Возвращает FText::FromName(CurrentPluginFilter[0])
1614   Иначе
1616     Возвращает LOCTEXT("PluginFilterMultipleSelected", "Multiple")
```

<a id="sym-162550"></a>

## SReferenceViewer::OnShowSoftReferencesChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1620 · function

```
void SReferenceViewer::OnShowSoftReferencesChanged()
```

AST · строки 1620–1624

```
1622 Вызывает Settings->SetShowSoftReferencesEnabled( !Settings->IsShowSoftReferences() )
1623 Вызывает RebuildGraph()
```

<a id="sym-162551"></a>

## SReferenceViewer::IsShowSoftReferencesChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1626 · function

```
bool SReferenceViewer::IsShowSoftReferencesChecked() const
```

Возвращает результат Settings->IsShowSoftReferences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1626–1629

```
1628 Возвращает Settings->IsShowSoftReferences()
```

<a id="sym-162552"></a>

## SReferenceViewer::OnShowHardReferencesChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1631 · function

```
void SReferenceViewer::OnShowHardReferencesChanged()
```

AST · строки 1631–1635

```
1633 Вызывает Settings->SetShowHardReferencesEnabled(!Settings->IsShowHardReferences())
1634 Вызывает RebuildGraph()
```

<a id="sym-162553"></a>

## SReferenceViewer::IsShowHardReferencesChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1637 · function

```
bool SReferenceViewer::IsShowHardReferencesChecked() const
```

Возвращает результат Settings->IsShowHardReferences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1637–1640

```
1639 Возвращает Settings->IsShowHardReferences()
```

<a id="sym-162554"></a>

## SReferenceViewer::OnShowFilteredPackagesOnlyChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1642 · function

```
void SReferenceViewer::OnShowFilteredPackagesOnlyChanged()
```

AST · строки 1642–1646

```
1644 Вызывает Settings->SetShowFilteredPackagesOnlyEnabled(!Settings->IsShowFilteredPackagesOnly())
1645 Вызывает UpdateIsPassingSearchFilterCallback()
```

<a id="sym-162555"></a>

## SReferenceViewer::IsShowFilteredPackagesOnlyChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1649 · function

```
bool SReferenceViewer::IsShowFilteredPackagesOnlyChecked() const
```

Возвращает результат Settings->IsShowFilteredPackagesOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1649–1652

```
1651 Возвращает Settings->IsShowFilteredPackagesOnly()
```

<a id="sym-162556"></a>

## SReferenceViewer::UpdateIsPassingSearchFilterCallback

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1654 · function

```
void SReferenceViewer::UpdateIsPassingSearchFilterCallback()
```

AST · строки 1654–1675

```
1656 Если (GraphObj)
1658   Объявляет — UEdGraph_ReferenceViewer::FDoesAssetPassSearchFilterCallback DoesAssetPassSearchFilterCallback;
1659   Если (Settings->IsShowFilteredPackagesOnly())
1661     Объявляет — FString SearchString = SearchBox->GetText().ToString();
1662     Объявляет — TArray<FString> SearchWords;
1663     Вызывает SearchString.ParseIntoArrayWS(SearchWords)
1664     Если (SearchWords.Num() > 0)
1666       Записывает в DoesAssetPassSearchFilterCallback значение [bShowingContentVersePath = bShowingContentVersePath, SearchWords](const FAssetIdentifier& InAssetIdentifier, const FAssetData& InAssetData) { return DoesAssetPassSearchTextFilter(InAssetIdentifier, InAssetData, bShowingContentVersePath, SearchWords); }
1672   Вызывает GraphObj->SetDoesAssetPassSearchFilterCallback(DoesAssetPassSearchFilterCallback)
1673   Вызывает GraphObj->RefilterGraph()
```

<a id="sym-162557"></a>

## SReferenceViewer::UpdateIsPassingSearchFilterCallback::__anon8fb4102d2002

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1667 · function

```
SReferenceViewer::UpdateIsPassingSearchFilterCallback::__anon8fb4102d2002(const FAssetIdentifier& InAssetIdentifier, const FAssetData& InAssetData)
```

Лямбда AST · строки 1667–1669

```
1666 Захват лямбды — [bShowingContentVersePath = bShowingContentVersePath, SearchWords]
1668 Возвращает DoesAssetPassSearchTextFilter(InAssetIdentifier, InAssetData, bShowingContentVersePath, SearchWords)
```

<a id="sym-162558"></a>

## SReferenceViewer::OnCompactModeChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1677 · function

```
void SReferenceViewer::OnCompactModeChanged()
```

AST · строки 1677–1681

```
1679 Вызывает Settings->SetCompactModeEnabled(!Settings->IsCompactMode())
1680 Вызывает RebuildGraph()
```

<a id="sym-162559"></a>

## SReferenceViewer::IsCompactModeChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1683 · function

```
bool SReferenceViewer::IsCompactModeChecked() const
```

Возвращает результат Settings->IsCompactMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1683–1686

```
1685 Возвращает Settings->IsCompactMode()
```

<a id="sym-162560"></a>

## SReferenceViewer::OnShowExternalReferencersChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1688 · function

```
void SReferenceViewer::OnShowExternalReferencersChanged()
```

AST · строки 1688–1692

```
1690 Вызывает Settings->SetShowExternalReferencersEnabled(!Settings->IsShowExternalReferencers())
1691 Вызывает RebuildGraph()
```

<a id="sym-162561"></a>

## SReferenceViewer::IsShowExternalReferencersChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1694 · function

```
bool SReferenceViewer::IsShowExternalReferencersChecked() const
```

Возвращает результат Settings->IsShowExternalReferencers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1694–1697

```
1696 Возвращает Settings->IsShowExternalReferencers()
```

<a id="sym-162562"></a>

## SReferenceViewer::OnShowDuplicatesChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1699 · function

```
void SReferenceViewer::OnShowDuplicatesChanged()
```

AST · строки 1699–1706

```
1701 Вызывает Settings->SetShowDuplicatesEnabled(!Settings->IsShowDuplicates())
1702 Если (GraphObj)
1704   Вызывает GraphObj->RefilterGraph()
```

<a id="sym-162563"></a>

## SReferenceViewer::IsShowDuplicatesChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1708 · function

```
bool SReferenceViewer::IsShowDuplicatesChecked() const
```

AST · строки 1708–1711

```
1710 Возвращает Settings->GetFindPathEnabled() || Settings->IsShowDuplicates()
```

<a id="sym-162564"></a>

## SReferenceViewer::OnEditorOnlyReferenceFilterTypeChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1713 · function

```
void SReferenceViewer::OnEditorOnlyReferenceFilterTypeChanged(EEditorOnlyReferenceFilterType Value)
```

AST · строки 1713–1720

```
1715 Вызывает Settings->SetEditorOnlyReferenceFilterType(Value)
1716 Если (GraphObj)
1718   Вызывает GraphObj->RebuildGraph()
```

<a id="sym-162565"></a>

## SReferenceViewer::GetEditorOnlyReferenceFilterType

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1722 · function

```
EEditorOnlyReferenceFilterType SReferenceViewer::GetEditorOnlyReferenceFilterType() const
```

Возвращает результат Settings->GetEditorOnlyReferenceFilterType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1722–1725

```
1724 Возвращает Settings->GetEditorOnlyReferenceFilterType()
```

<a id="sym-162566"></a>

## SReferenceViewer::GetManagementReferencesVisibility

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1727 · function

```
bool SReferenceViewer::GetManagementReferencesVisibility() const
```

AST · строки 1727–1730

```
1729 Возвращает bShowShowReferencesOptions
```

<a id="sym-162567"></a>

## SReferenceViewer::OnShowManagementReferencesChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1732 · function

```
void SReferenceViewer::OnShowManagementReferencesChanged()
```

AST · строки 1732–1739

```
1735 Вызывает UAssetManager::Get().UpdateManagementDatabase()
1737 Вызывает Settings->SetShowManagementReferencesEnabled(!Settings->IsShowManagementReferences())
1738 Вызывает RebuildGraph()
```

<a id="sym-162568"></a>

## SReferenceViewer::IsShowManagementReferencesChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1741 · function

```
bool SReferenceViewer::IsShowManagementReferencesChecked() const
```

Возвращает результат Settings->IsShowManagementReferences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1741–1744

```
1743 Возвращает Settings->IsShowManagementReferences()
```

<a id="sym-162569"></a>

## SReferenceViewer::OnShowSearchableNamesChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1746 · function

```
void SReferenceViewer::OnShowSearchableNamesChanged()
```

AST · строки 1746–1750

```
1748 Вызывает Settings->SetShowSearchableNames(!Settings->IsShowSearchableNames())
1749 Вызывает RebuildGraph()
```

<a id="sym-162570"></a>

## SReferenceViewer::IsShowSearchableNamesChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1752 · function

```
bool SReferenceViewer::IsShowSearchableNamesChecked() const
```

Возвращает результат Settings->IsShowSearchableNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1752–1755

```
1754 Возвращает Settings->IsShowSearchableNames()
```

<a id="sym-162571"></a>

## SReferenceViewer::OnShowCodePackagesChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1757 · function

```
void SReferenceViewer::OnShowCodePackagesChanged()
```

AST · строки 1757–1761

```
1759 Вызывает Settings->SetShowCodePackages(!Settings->IsShowCodePackages())
1760 Вызывает RebuildGraph()
```

<a id="sym-162572"></a>

## SReferenceViewer::IsShowCodePackagesChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1763 · function

```
bool SReferenceViewer::IsShowCodePackagesChecked() const
```

Возвращает результат Settings->IsShowCodePackages без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1763–1766

```
1765 Возвращает Settings->IsShowCodePackages()
```

<a id="sym-162573"></a>

## SReferenceViewer::GetSearchBreadthCount

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1768 · function

```
int32 SReferenceViewer::GetSearchBreadthCount() const
```

Возвращает результат Settings->GetSearchBreadthLimit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1768–1771

```
1770 Возвращает Settings->GetSearchBreadthLimit()
```

<a id="sym-162574"></a>

## SReferenceViewer::SetSearchBreadthCount

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1773 · function

```
void SReferenceViewer::SetSearchBreadthCount(int32 InBreadthValue)
```

AST · строки 1773–1784

```
1775 Если (!Settings)
1777   Завершает вызов без значения
1780 Если (Settings->GetSearchBreadthLimit() != InBreadthValue)
1782   Вызывает Settings->SetSearchBreadthLimit(InBreadthValue)
```

<a id="sym-162575"></a>

## SReferenceViewer::OnSearchBreadthChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1786 · function

```
void SReferenceViewer::OnSearchBreadthChanged(int32 InBreadthValue)
```

AST · строки 1786–1791

```
1788 Вызывает SetSearchBreadthCount(InBreadthValue)
1790 Записывает в bNeedsGraphRefilter значение true
```

<a id="sym-162576"></a>

## SReferenceViewer::OnSearchBreadthCommited

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1793 · function

```
void SReferenceViewer::OnSearchBreadthCommited(int32 InBreadthValue,ETextCommit::Type InCommitType)
```

AST · строки 1793–1805

```
1795 Вызывает SetSearchBreadthCount(InBreadthValue)
1797 Записывает в bNeedsGraphRefilter значение false
1799 Если (GraphObj)
1801   Вызывает GraphObj->RefilterGraph()
1804 Вызывает FSlateApplication::Get().SetKeyboardFocus(GraphEditorPtr, EFocusCause::SetDirectly)
```

<a id="sym-162577"></a>

## SReferenceViewer::RegisterActions

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1807 · function

```
void SReferenceViewer::RegisterActions()
```

AST · строки 1807–2120

```
1809 Записывает в ReferenceViewerActions значение MakeShareable(new FUICommandList)
1810 Вызывает FAssetManagerEditorCommands::Register()
1812 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().ZoomToFit, FExecuteAction::CreateSP(this, &SReferenceViewer::ZoomToFit), FCanExecuteAction::CreateSP(this, &SReferenceViewer::CanZoomToFit))
1817 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().ResolveReferencingProperties, FExecuteAction::CreateSP(this, &SReferenceViewer::ResolveReferencingProperties), FCanExecuteAction::CreateSP(this, &SReferenceViewer::CanResolveReferencingProperties))
1822 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().Find, FExecuteAction::CreateSP(this, &SReferenceViewer::OnFind))
1826 Вызывает ReferenceViewerActions->MapAction( FGlobalEditorCommonCommands::Get().FindInContentBrowser, FExecuteAction::CreateSP(this, &SReferenceViewer::ShowSelectionInContentBrowser), FCanExecuteAction::CreateSP(this, &SReferenceViewer::HasAtLeastOnePackageNodeSelected))
1831 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().OpenSelectedInAssetEditor, FExecuteAction::CreateSP(this, &SReferenceViewer::OpenSelectedInAssetEditor), FCanExecuteAction::CreateSP(this, &SReferenceViewer::HasAtLeastOneRealNodeSelected))
1836 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().ReCenterGraph, FExecuteAction::CreateSP(this, &SReferenceViewer::ReCenterGraph), FCanExecuteAction())
1841 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().IncreaseReferencerSearchDepth, FExecuteAction::CreateLambda( [this] { OnSearchReferencerDepthCommitted( GetSearchReferencerDepthCount() + 1); } ), FCanExecuteAction())
1846 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().DecreaseReferencerSearchDepth, FExecuteAction::CreateLambda( [this] { OnSearchReferencerDepthCommitted( GetSearchReferencerDepthCount() - 1); } ), FCanExecuteAction())
1851 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().SetReferencerSearchDepth, FExecuteAction::CreateLambda( [this] { FSlateApplication::Get().SetKeyboardFocus(ReferencerCountBox, EFocusCause::SetDirectly); } ), FCanExecuteAction())
1856 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().IncreaseDependencySearchDepth, FExecuteAction::CreateLambda( [this] { OnSearchDependencyDepthCommitted( GetSearchDependencyDepthCount() + 1); } ), FCanExecuteAction())
1861 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().DecreaseDependencySearchDepth, FExecuteAction::CreateLambda( [this] { OnSearchDependencyDepthCommitted( GetSearchDependencyDepthCount() - 1); } ), FCanExecuteAction())
1866 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().SetDependencySearchDepth, FExecuteAction::CreateLambda( [this] { FSlateApplication::Get().SetKeyboardFocus(DependencyCountBox, EFocusCause::SetDirectly); } ), FCanExecuteAction())
1871 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().IncreaseBreadth, FExecuteAction::CreateLambda( [this] { SetSearchBreadthCount( GetSearchBreadthCount() + 1); } ), FCanExecuteAction())
1876 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().DecreaseBreadth, FExecuteAction::CreateLambda( [this] { SetSearchBreadthCount( GetSearchBreadthCount() - 1); } ), FCanExecuteAction())
1881 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().SetBreadth, FExecuteAction::CreateLambda( [this] { FSlateApplication::Get().SetKeyboardFocus(BreadthLimitBox, EFocusCause::SetDirectly); } ), FCanExecuteAction())
1886 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().ShowSoftReferences, FExecuteAction::CreateSP(this, &SReferenceViewer::OnShowSoftReferencesChanged), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SReferenceViewer::IsShowSoftReferencesChecked), FIsActionButtonVisible::CreateLambda([this] { return bShowShowReferencesOptions; }))
1893 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().ShowHardReferences, FExecuteAction::CreateSP(this, &SReferenceViewer::OnShowHardReferencesChanged), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SReferenceViewer::IsShowHardReferencesChecked), FIsActionButtonVisible::CreateLambda([this] { return bShowShowReferencesOptions; }))
1900 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().EditorOnlyReferenceFilterTypeGame, FExecuteAction::CreateSPLambda(this, [this]() { OnEditorOnlyReferenceFilterTypeChanged(EEditorOnlyReferenceFilterType::Game); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this]() { return GetEditorOnlyReferenceFilterType() == EEditorOnlyReferenceFilterType::Game; }), FIsActionButtonVisible::CreateLambda([this] { return bShowShowReferencesOptions; }))
1907 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().EditorOnlyReferenceFilterTypePropagation, FExecuteAction::CreateSPLambda(this, [this]() { OnEditorOnlyReferenceFilterTypeChanged(EEditorOnlyReferenceFilterType::Propagation); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this]() { return GetEditorOnlyReferenceFilterType() == EEditorOnlyReferenceFilterType::Propagation; }), FIsActionButtonVisible::CreateLambda([this] { return bShowShowReferencesOptions; }))
1914 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().EditorOnlyReferenceFilterTypeEditorOnly, FExecuteAction::CreateSPLambda(this, [this]() { OnEditorOnlyReferenceFilterTypeChanged(EEditorOnlyReferenceFilterType::EditorOnly); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this]() { return GetEditorOnlyReferenceFilterType() == EEditorOnlyReferenceFilterType::EditorOnly; }), FIsActionButtonVisible::CreateLambda([this] { return bShowShowReferencesOptions; }))
1921 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().ShowManagementReferences, FExecuteAction::CreateSP(this, &SReferenceViewer::OnShowManagementReferencesChanged), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SReferenceViewer::IsShowManagementReferencesChecked), FIsActionButtonVisible::CreateSP(this, &SReferenceViewer::GetManagementReferencesVisibility))
1928 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().ShowNameReferences, FExecuteAction::CreateSP(this, &SReferenceViewer::OnShowSearchableNamesChanged), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SReferenceViewer::IsShowSearchableNamesChecked), FIsActionButtonVisible::CreateLambda([this] { return bShowShowSearchableNames; }))
1935 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().ShowCodePackages, FExecuteAction::CreateSP(this, &SReferenceViewer::OnShowCodePackagesChanged), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SReferenceViewer::IsShowCodePackagesChecked), FIsActionButtonVisible::CreateLambda([this] { return bShowShowCodePackages; }))
1942 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().ShowDuplicates, FExecuteAction::CreateSP(this, &SReferenceViewer::OnShowDuplicatesChanged), FCanExecuteAction::CreateLambda([this] { return !Settings->GetFindPathEnabled(); }), FIsActionChecked::CreateSP(this, &SReferenceViewer::IsShowDuplicatesChecked))
1948 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().CompactMode, FExecuteAction::CreateSP(this, &SReferenceViewer::OnCompactModeChanged), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SReferenceViewer::IsCompactModeChecked), FIsActionButtonVisible::CreateLambda([this] { return bShowCompactMode; }))
1955 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().ShowExternalReferencers, FExecuteAction::CreateSP(this, &SReferenceViewer::OnShowExternalReferencersChanged), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SReferenceViewer::IsShowExternalReferencersChecked))
1961 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().FilterSearch, FExecuteAction::CreateSP(this, &SReferenceViewer::OnShowFilteredPackagesOnlyChanged), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SReferenceViewer::IsShowFilteredPackagesOnlyChecked), FIsActionButtonVisible::CreateLambda([this] { return bShowShowFilteredPackagesOnly; }) )
1968 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().CopyReferencedObjects, FExecuteAction::CreateSP(this, &SReferenceViewer::CopyReferencedObjects), FCanExecuteAction::CreateSP(this, &SReferenceViewer::HasAtLeastOnePackageNodeSelected))
1973 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().CopyReferencingObjects, FExecuteAction::CreateSP(this, &SReferenceViewer::CopyReferencingObjects), FCanExecuteAction::CreateSP(this, &SReferenceViewer::HasAtLeastOnePackageNodeSelected))
1978 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().ShowReferencedObjects, FExecuteAction::CreateSP(this, &SReferenceViewer::ShowReferencedObjects), FCanExecuteAction::CreateSP(this, &SReferenceViewer::HasAtLeastOnePackageNodeSelected))
1983 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().ShowReferencingObjects, FExecuteAction::CreateSP(this, &SReferenceViewer::ShowReferencingObjects), FCanExecuteAction::CreateSP(this, &SReferenceViewer::HasAtLeastOnePackageNodeSelected))
1988 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().MakeLocalCollectionWithReferencers, FExecuteAction::CreateSP(this, &SReferenceViewer::MakeCollectionWithReferencersOrDependencies, ECollectionShareType::CST_Local, true), FCanExecuteAction::CreateSP(this, &SReferenceViewer::CanMakeCollectionWithReferencersOrDependencies, ECollectionShareType::CST_Local))
1993 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().MakePrivateCollectionWithReferencers, FExecuteAction::CreateSP(this, &SReferenceViewer::MakeCollectionWithReferencersOrDependencies, ECollectionShareType::CST_Private, true), FCanExecuteAction::CreateSP(this, &SReferenceViewer::CanMakeCollectionWithReferencersOrDependencies, ECollectionShareType::CST_Private))
1998 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().MakeSharedCollectionWithReferencers, FExecuteAction::CreateSP(this, &SReferenceViewer::MakeCollectionWithReferencersOrDependencies, ECollectionShareType::CST_Shared, true), FCanExecuteAction::CreateSP(this, &SReferenceViewer::CanMakeCollectionWithReferencersOrDependencies, ECollectionShareType::CST_Shared))
2003 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().MakeLocalCollectionWithDependencies, FExecuteAction::CreateSP(this, &SReferenceViewer::MakeCollectionWithReferencersOrDependencies, ECollectionShareType::CST_Local, false), FCanExecuteAction::CreateSP(this, &SReferenceViewer::CanMakeCollectionWithReferencersOrDependencies, ECollectionShareType::CST_Local))
2008 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().MakePrivateCollectionWithDependencies, FExecuteAction::CreateSP(this, &SReferenceViewer::MakeCollectionWithReferencersOrDependencies, ECollectionShareType::CST_Private, false), FCanExecuteAction::CreateSP(this, &SReferenceViewer::CanMakeCollectionWithReferencersOrDependencies, ECollectionShareType::CST_Private))
2013 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().MakeSharedCollectionWithDependencies, FExecuteAction::CreateSP(this, &SReferenceViewer::MakeCollectionWithReferencersOrDependencies, ECollectionShareType::CST_Shared, false), FCanExecuteAction::CreateSP(this, &SReferenceViewer::CanMakeCollectionWithReferencersOrDependencies, ECollectionShareType::CST_Shared))
2018 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().ShowReferenceTree, FExecuteAction::CreateSP(this, &SReferenceViewer::ShowReferenceTree), FCanExecuteAction::CreateSP(this, &SReferenceViewer::HasExactlyOnePackageNodeSelected))
2023 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().ViewSizeMap, FExecuteAction::CreateSP(this, &SReferenceViewer::ViewSizeMap), FCanExecuteAction::CreateSP(this, &SReferenceViewer::HasAtLeastOneRealNodeSelected))
2028 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().ViewAssetAudit, FExecuteAction::CreateSP(this, &SReferenceViewer::ViewAssetAudit), FCanExecuteAction::CreateSP(this, &SReferenceViewer::HasAtLeastOneRealNodeSelected))
2033 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().ShowCommentPath, FExecuteAction::CreateLambda([this] { Settings->SetShowPathEnabled(!Settings->IsShowPath()); if (GraphObj) { GraphObj->RefilterGraph(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] {return Settings->IsShowPath();}))
2045 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().Filters, FExecuteAction::CreateLambda([this] { Settings->SetFiltersEnabled(!Settings->GetFiltersEnabled()); if (GraphObj) { GraphObj->RefilterGraph(); } }), FCanExecuteAction::CreateLambda([this] { return !Settings->GetFindPathEnabled(); }), FIsActionChecked::CreateLambda([this] {return !Settings->GetFindPathEnabled() && Settings->GetFiltersEnabled();}))
2057 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().AutoFilters, FExecuteAction::CreateLambda([this] { Settings->SetAutoUpdateFilters(!Settings->AutoUpdateFilters()); if (GraphObj) { OnUpdateFilterBar(); GraphObj->RefilterGraph(); } }), FCanExecuteAction::CreateLambda([this] {return !Settings->GetFindPathEnabled() && Settings->GetFiltersEnabled();}), FIsActionChecked::CreateLambda([this] { return !Settings->GetFindPathEnabled() && Settings->AutoUpdateFilters();}))
2070 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().FindPath, FExecuteAction::CreateLambda([this] { bool bWasEnabled = Settings->GetFindPathEnabled(); Settings->SetFindPathEnabled(!bWasEnabled); if (!bWasEnabled && !FindPathAssetId.IsValid()) { FindPathAssetPicker->SetIsOpen(true); } GraphObj->RebuildGraph(); RegisterActiveTimer(0.1f, FWidgetActiveTimerDelegate::CreateSP(this, &SReferenceViewer::TriggerZoomToFit)); }), FCanExecuteAction::CreateLambda([this] { return GraphObj ? GraphObj->GetCurrentGraphRootIdentifiers().Num() == 1 : false; }), FIsActionChecked::CreateLambda([this] { return Settings->GetFindPathEnabled();}))
2090 Вызывает ReferenceViewerActions->MapAction( FAssetManagerEditorCommands::Get().CopyPaths, FExecuteAction::CreateLambda([this] { FString Result; // Build up a list of selected assets from the graph selection set TSet<UObject*> SelectedNodes = GraphEditorPtr->GetSelectedNodes(); for (FGraphPanelSelectionSet::TConstIterator It(SelectedNodes); It; ++It) { if (UEdGraphNode_Reference* ReferenceNode = Cast<UEdGraphNode_Reference>(*It)) { if (ReferenceNode->GetAssetData().IsValid()) { if (!Result.IsEmpty()) { Result += LINE_TERMINATOR; } Result += ReferenceNode->GetAssetData().PackageName.ToString(); } } } if (Result.Len()) { FPlatformApplicationMisc::ClipboardCopy(*Result); } }), FCanExecuteAction::CreateSP(this, &SReferenceViewer::HasAtLeastOneRealNodeSelected))
2119 Вызывает IAssetManagerEditorModule::Get().AppendRegisteredCommandsToCommandList(ReferenceViewerActions.ToSharedRef())
```

<a id="sym-162578"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d2102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1843 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d2102
```

Лямбда AST · строки 1843–1843

```
1843 Захват лямбды — [this]
1843 Вызывает OnSearchReferencerDepthCommitted( GetSearchReferencerDepthCount() + 1)
```

<a id="sym-162579"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d2202

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1848 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d2202
```

Лямбда AST · строки 1848–1848

```
1848 Захват лямбды — [this]
1848 Вызывает OnSearchReferencerDepthCommitted( GetSearchReferencerDepthCount() - 1)
```

<a id="sym-162580"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d2302

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1853 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d2302
```

Лямбда AST · строки 1853–1853

```
1853 Захват лямбды — [this]
1853 Вызывает FSlateApplication::Get().SetKeyboardFocus(ReferencerCountBox, EFocusCause::SetDirectly)
```

<a id="sym-162581"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d2402

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1858 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d2402
```

Лямбда AST · строки 1858–1858

```
1858 Захват лямбды — [this]
1858 Вызывает OnSearchDependencyDepthCommitted( GetSearchDependencyDepthCount() + 1)
```

<a id="sym-162582"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d2502

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1863 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d2502
```

Лямбда AST · строки 1863–1863

```
1863 Захват лямбды — [this]
1863 Вызывает OnSearchDependencyDepthCommitted( GetSearchDependencyDepthCount() - 1)
```

<a id="sym-162583"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d2602

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1868 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d2602
```

Лямбда AST · строки 1868–1868

```
1868 Захват лямбды — [this]
1868 Вызывает FSlateApplication::Get().SetKeyboardFocus(DependencyCountBox, EFocusCause::SetDirectly)
```

<a id="sym-162584"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d2702

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1873 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d2702
```

Лямбда AST · строки 1873–1873

```
1873 Захват лямбды — [this]
1873 Вызывает SetSearchBreadthCount( GetSearchBreadthCount() + 1)
```

<a id="sym-162585"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d2802

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1878 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d2802
```

Лямбда AST · строки 1878–1878

```
1878 Захват лямбды — [this]
1878 Вызывает SetSearchBreadthCount( GetSearchBreadthCount() - 1)
```

<a id="sym-162586"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d2902

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1883 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d2902
```

Лямбда AST · строки 1883–1883

```
1883 Захват лямбды — [this]
1883 Вызывает FSlateApplication::Get().SetKeyboardFocus(BreadthLimitBox, EFocusCause::SetDirectly)
```

<a id="sym-162587"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d2a02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1891 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d2a02
```

Лямбда AST · строки 1891–1891

```
1891 Захват лямбды — [this]
1891 Возвращает bShowShowReferencesOptions
```

<a id="sym-162588"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d2b02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1898 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d2b02
```

Лямбда AST · строки 1898–1898

```
1898 Захват лямбды — [this]
1898 Возвращает bShowShowReferencesOptions
```

<a id="sym-162589"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d2c02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1902 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d2c02()
```

Лямбда AST · строки 1902–1902

```
1902 Захват лямбды — [this]
1902 Вызывает OnEditorOnlyReferenceFilterTypeChanged(EEditorOnlyReferenceFilterType::Game)
```

<a id="sym-162590"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d2d02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1904 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d2d02()
```

Лямбда AST · строки 1904–1904

```
1904 Захват лямбды — [this]
1904 Возвращает GetEditorOnlyReferenceFilterType() == EEditorOnlyReferenceFilterType::Game
```

<a id="sym-162591"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d2e02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1905 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d2e02
```

Лямбда AST · строки 1905–1905

```
1905 Захват лямбды — [this]
1905 Возвращает bShowShowReferencesOptions
```

<a id="sym-162592"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d2f02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1909 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d2f02()
```

Лямбда AST · строки 1909–1909

```
1909 Захват лямбды — [this]
1909 Вызывает OnEditorOnlyReferenceFilterTypeChanged(EEditorOnlyReferenceFilterType::Propagation)
```

<a id="sym-162593"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d3002

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1911 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d3002()
```

Лямбда AST · строки 1911–1911

```
1911 Захват лямбды — [this]
1911 Возвращает GetEditorOnlyReferenceFilterType() == EEditorOnlyReferenceFilterType::Propagation
```

<a id="sym-162594"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d3102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1912 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d3102
```

Лямбда AST · строки 1912–1912

```
1912 Захват лямбды — [this]
1912 Возвращает bShowShowReferencesOptions
```

<a id="sym-162595"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d3202

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1916 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d3202()
```

Лямбда AST · строки 1916–1916

```
1916 Захват лямбды — [this]
1916 Вызывает OnEditorOnlyReferenceFilterTypeChanged(EEditorOnlyReferenceFilterType::EditorOnly)
```

<a id="sym-162596"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d3302

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1918 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d3302()
```

Лямбда AST · строки 1918–1918

```
1918 Захват лямбды — [this]
1918 Возвращает GetEditorOnlyReferenceFilterType() == EEditorOnlyReferenceFilterType::EditorOnly
```

<a id="sym-162597"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d3402

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1919 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d3402
```

Лямбда AST · строки 1919–1919

```
1919 Захват лямбды — [this]
1919 Возвращает bShowShowReferencesOptions
```

<a id="sym-162598"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d3502

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1933 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d3502
```

Лямбда AST · строки 1933–1933

```
1933 Захват лямбды — [this]
1933 Возвращает bShowShowSearchableNames
```

<a id="sym-162599"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d3602

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1940 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d3602
```

Лямбда AST · строки 1940–1940

```
1940 Захват лямбды — [this]
1940 Возвращает bShowShowCodePackages
```

<a id="sym-162600"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d3702

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1945 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d3702
```

Лямбда AST · строки 1945–1945

```
1945 Захват лямбды — [this]
1945 Возвращает !Settings->GetFindPathEnabled()
```

<a id="sym-162601"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d3802

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1953 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d3802
```

Лямбда AST · строки 1953–1953

```
1953 Захват лямбды — [this]
1953 Возвращает bShowCompactMode
```

<a id="sym-162602"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d3902

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 1966 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d3902
```

Лямбда AST · строки 1966–1966

```
1966 Захват лямбды — [this]
1966 Возвращает bShowShowFilteredPackagesOnly
```

<a id="sym-162603"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d3a02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2035 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d3a02
```

Лямбда AST · строки 2035–2041

```
2035 Захват лямбды — [this]
2036 Вызывает Settings->SetShowPathEnabled(!Settings->IsShowPath())
2037 Если (GraphObj)
2039   Вызывает GraphObj->RefilterGraph()
```

<a id="sym-162604"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d3b02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2043 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d3b02
```

Лямбда AST · строки 2043–2043

```
2043 Захват лямбды — [this]
2043 Возвращает Settings->IsShowPath()
```

<a id="sym-162605"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d3c02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2047 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d3c02
```

Лямбда AST · строки 2047–2053

```
2047 Захват лямбды — [this]
2048 Вызывает Settings->SetFiltersEnabled(!Settings->GetFiltersEnabled())
2049 Если (GraphObj)
2051   Вызывает GraphObj->RefilterGraph()
```

<a id="sym-162606"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d3d02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2054 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d3d02
```

Лямбда AST · строки 2054–2054

```
2054 Захват лямбды — [this]
2054 Возвращает !Settings->GetFindPathEnabled()
```

<a id="sym-162607"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d3e02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2055 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d3e02
```

Лямбда AST · строки 2055–2055

```
2055 Захват лямбды — [this]
2055 Возвращает !Settings->GetFindPathEnabled() && Settings->GetFiltersEnabled()
```

<a id="sym-162608"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d3f02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2059 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d3f02
```

Лямбда AST · строки 2059–2066

```
2059 Захват лямбды — [this]
2060 Вызывает Settings->SetAutoUpdateFilters(!Settings->AutoUpdateFilters())
2061 Если (GraphObj)
2063   Вызывает OnUpdateFilterBar()
2064   Вызывает GraphObj->RefilterGraph()
```

<a id="sym-162609"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d4002

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2067 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d4002
```

Лямбда AST · строки 2067–2067

```
2067 Захват лямбды — [this]
2067 Возвращает !Settings->GetFindPathEnabled() && Settings->GetFiltersEnabled()
```

<a id="sym-162610"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d4102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2068 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d4102
```

Лямбда AST · строки 2068–2068

```
2068 Захват лямбды — [this]
2068 Возвращает !Settings->GetFindPathEnabled() && Settings->AutoUpdateFilters()
```

<a id="sym-162611"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d4202

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2073 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d4202
```

Лямбда AST · строки 2073–2086

```
2072 Захват лямбды — [this]
2074 Объявляет — bool bWasEnabled = Settings->GetFindPathEnabled();
2075 Вызывает Settings->SetFindPathEnabled(!bWasEnabled)
2077 Если (!bWasEnabled && !FindPathAssetId.IsValid())
2079   Вызывает FindPathAssetPicker->SetIsOpen(true)
2082 Вызывает GraphObj->RebuildGraph()
2084 Вызывает RegisterActiveTimer(0.1f, FWidgetActiveTimerDelegate::CreateSP(this, &SReferenceViewer::TriggerZoomToFit))
```

<a id="sym-162612"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d4302

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2087 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d4302
```

Лямбда AST · строки 2087–2087

```
2087 Захват лямбды — [this]
2087 Возвращает GraphObj ? GraphObj->GetCurrentGraphRootIdentifiers().Num() == 1 : false
```

<a id="sym-162613"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d4402

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2088 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d4402
```

Лямбда AST · строки 2088–2088

```
2088 Захват лямбды — [this]
2088 Возвращает Settings->GetFindPathEnabled()
```

<a id="sym-162614"></a>

## SReferenceViewer::RegisterActions::__anon8fb4102d4502

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2092 · function

```
SReferenceViewer::RegisterActions::__anon8fb4102d4502
```

Лямбда AST · строки 2092–2116

```
2092 Захват лямбды — [this]
2093 Объявляет — FString Result;
2095 Объявляет — TSet<UObject*> SelectedNodes = GraphEditorPtr->GetSelectedNodes();
2096 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(SelectedNodes); It; ++It)
2098   Если (UEdGraphNode_Reference* ReferenceNode = Cast<UEdGraphNode_Reference>(*It))
2100     Если (ReferenceNode->GetAssetData().IsValid())
2102       Если (!Result.IsEmpty())
2104         Обновляет Result операцией += с LINE_TERMINATOR
2107       Обновляет Result операцией += с ReferenceNode->GetAssetData().PackageName.ToString()
2112 Если (Result.Len())
2114   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Result)
```

<a id="sym-162615"></a>

## SReferenceViewer::ShowSelectionInContentBrowser

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2122 · function

```
void SReferenceViewer::ShowSelectionInContentBrowser()
```

AST · строки 2122–2143

```
2124 Объявляет — TArray<FAssetData> AssetList;
2127 Объявляет — TSet<UObject*> SelectedNodes = GraphEditorPtr->GetSelectedNodes();
2128 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(SelectedNodes); It; ++It)
2130   Если (UEdGraphNode_Reference* ReferenceNode = Cast<UEdGraphNode_Reference>(*It))
2132     Если (ReferenceNode->GetAssetData().IsValid())
2134       Вызывает AssetList.Add(ReferenceNode->GetAssetData())
2139 Если (AssetList.Num() > 0)
2141   Вызывает GEditor->SyncBrowserToObjects(AssetList)
```

<a id="sym-162616"></a>

## SReferenceViewer::OpenSelectedInAssetEditor

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2145 · function

```
void SReferenceViewer::OpenSelectedInAssetEditor()
```

AST · строки 2145–2162

```
2147 Объявляет — TArray<FAssetIdentifier> IdentifiersToEdit;
2148 Объявляет — TSet<UObject*> SelectedNodes = GraphEditorPtr->GetSelectedNodes();
2149 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(SelectedNodes); It; ++It)
2151   Если (UEdGraphNode_Reference* ReferenceNode = Cast<UEdGraphNode_Reference>(*It))
2153     Если (!ReferenceNode->IsCollapsed())
2155       Вызывает ReferenceNode->GetAllIdentifiers(IdentifiersToEdit)
2161 Вызывает FEditorDelegates::OnEditAssetIdentifiers.Broadcast(IdentifiersToEdit)
```

<a id="sym-162617"></a>

## SReferenceViewer::ReCenterGraph

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2164 · function

```
void SReferenceViewer::ReCenterGraph()
```

AST · строки 2164–2167

```
2166 Вызывает ReCenterGraphOnNodes( GraphEditorPtr->GetSelectedNodes() )
```

<a id="sym-162618"></a>

## SReferenceViewer::GetObjectsList

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2169 · function

```
FString SReferenceViewer::GetObjectsList(EObjectsListType ObjectsListType) const
```

AST · строки 2169–2291

```
2171 Объявляет — FString ObjectsList;
2173 Объявляет — TSet<FName> AllSelectedPackageNames;
2174 Вызывает GetPackageNamesFromSelectedNodes(AllSelectedPackageNames)
2176 Если (AllSelectedPackageNames.Num() > 0)
2178   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
2180   Объявляет — TArray<FName> HardPackageNames;
2181   Объявляет — TArray<FName> SoftPackageNames;
2182   Объявляет — TArray<FName> AllPackageNames;
2183   Объявляет — TMap<FName, FAssetData> Assets;
2185   Перебор — for (const FName& SelectedPackageName : AllSelectedPackageNames)
2187     Вызывает HardPackageNames.Reset()
2188     Вызывает SoftPackageNames.Reset()
2189     Вызывает AllPackageNames.Reset()
2190     Вызывает Assets.Reset()
2192     Объявляет — const TCHAR* ObjectsListName = nullptr;
2193     Выбор ветви — switch (ObjectsListType)
2195       Ветка SReferenceViewer::EObjectsListType::Referenced
2196         Записывает в ObjectsListName значение TEXT("Dependencies")
2198         Вызывает AssetRegistryModule.Get().GetDependencies(SelectedPackageName, HardPackageNames, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Hard)
2199         Вызывает AssetRegistryModule.Get().GetDependencies(SelectedPackageName, SoftPackageNames, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Soft)
2200         Выходит из ближайшего цикла или switch — break;
2201       Ветка SReferenceViewer::EObjectsListType::Referencing
2202         Записывает в ObjectsListName значение TEXT("Referencers")
2204         Вызывает AssetRegistryModule.Get().GetReferencers(SelectedPackageName, HardPackageNames, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Hard)
2205         Вызывает AssetRegistryModule.Get().GetReferencers(SelectedPackageName, SoftPackageNames, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Soft)
2206         Выходит из ближайшего цикла или switch — break;
2207       Ветка default
2208         Вызывает checkNoEntry()
2209         Возвращает {}
2212     Вызывает AllPackageNames.Add(SelectedPackageName)
2213     Вызывает AllPackageNames.Append(HardPackageNames)
2214     Вызывает AllPackageNames.Append(SoftPackageNames)
2216     Вызывает AllPackageNames.Sort(FNameFastLess())
2217     Вызывает AllPackageNames.SetNum(Algo::Unique(AllPackageNames))
2219     Вызывает UE::AssetRegistry::GetAssetForPackages(AllPackageNames, Assets)
2221     Объявляет — auto AppendPackageNames = [this, &ObjectsList, &Assets](const TCHAR* Title, const TArray<FName>& PackageNames) { if (PackageNames.IsEmpty()) { return; } ObjectsList += LINE_TERMINATOR; ObjectsList += FString::Printf(TEXT("  [%s]"), Title); for (const FName& PackageName : PackageNames) { ObjectsList += LINE_TERMINATOR; ObjectsList += TEXT("    "); if (const FAssetData* Asset = Assets.Find(PackageName)) { if (bShowingContentVersePath) { UE::Core::FVersePath VersePath = Asset->GetVersePath(); if (VersePath.IsValid()) { ObjectsList += VersePath.ToString(); continue; } } ObjectsList += Asset->GetObjectPathString(); } else { const FString PackageString = PackageName.ToString(); ObjectsList += FString::Printf(TEXT("%s.%s"), *PackageString, *FPackageName::GetLongPackageAssetName(PackageString)); } } };
2257     Если (!ObjectsList.IsEmpty())
2259       Обновляет ObjectsList операцией += с LINE_TERMINATOR
2262     Объявляет — FString SelectedPackageString;
2264     Объявляет — UE::Core::FVersePath VersePath;
2266     Если (bShowingContentVersePath)
2268       Если (const FAssetData* Asset = Assets.Find(SelectedPackageName))
2270         Записывает в VersePath значение Asset->GetVersePath()
2274     Если (VersePath.IsValid())
2276       Записывает в SelectedPackageString значение MoveTemp(VersePath).ToString()
2278     Иначе
2280       Записывает в SelectedPackageString значение SelectedPackageName.ToString()
2284     Обновляет ObjectsList операцией += с FString::Printf(TEXT("[%s - %s]"), *SelectedPackageString, ObjectsListName)
2285     Вызывает AppendPackageNames(TEXT("HARD"), HardPackageNames)
2286     Вызывает AppendPackageNames(TEXT("SOFT"), SoftPackageNames)
2290 Возвращает ObjectsList
```

<a id="sym-162619"></a>

## SReferenceViewer::GetObjectsList::__anon8fb4102d4602

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2222 · function

```
SReferenceViewer::GetObjectsList::__anon8fb4102d4602(const TCHAR* Title, const TArray<FName>& PackageNames)
```

Лямбда AST · строки 2222–2255

```
2221 Захват лямбды — [this, &ObjectsList, &Assets]
2223 Если (PackageNames.IsEmpty())
2225   Завершает вызов без значения
2228 Обновляет ObjectsList операцией += с LINE_TERMINATOR
2229 Обновляет ObjectsList операцией += с FString::Printf(TEXT("  [%s]"), Title)
2231 Перебор — for (const FName& PackageName : PackageNames)
2233   Обновляет ObjectsList операцией += с LINE_TERMINATOR
2234   Обновляет ObjectsList операцией += с TEXT("    ")
2235   Если (const FAssetData* Asset = Assets.Find(PackageName))
2237     Если (bShowingContentVersePath)
2239       Объявляет — UE::Core::FVersePath VersePath = Asset->GetVersePath();
2240       Если (VersePath.IsValid())
2242         Обновляет ObjectsList операцией += с VersePath.ToString()
2243         Переходит к следующей итерации — continue;
2247     Обновляет ObjectsList операцией += с Asset->GetObjectPathString()
2249   Иначе
2251     Объявляет — const FString PackageString = PackageName.ToString();
2252     Обновляет ObjectsList операцией += с FString::Printf(TEXT("%s.%s"), *PackageString, *FPackageName::GetLongPackageAssetName(PackageString))
```

<a id="sym-162620"></a>

## SReferenceViewer::CopyReferencedObjects

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2293 · function

```
void SReferenceViewer::CopyReferencedObjects()
```

AST · строки 2293–2297

```
2295 Объявляет — const FString ReferencedObjectsList = GetObjectsList(EObjectsListType::Referenced);
2296 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ReferencedObjectsList)
```

<a id="sym-162621"></a>

## SReferenceViewer::CopyReferencingObjects

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2299 · function

```
void SReferenceViewer::CopyReferencingObjects()
```

AST · строки 2299–2303

```
2301 Объявляет — const FString ReferencingObjectsList = GetObjectsList(EObjectsListType::Referencing);
2302 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ReferencingObjectsList)
```

<a id="sym-162622"></a>

## SReferenceViewer::ShowReferencedObjects

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2305 · function

```
void SReferenceViewer::ShowReferencedObjects()
```

AST · строки 2305–2309

```
2307 Объявляет — const FString ReferencedObjectsList = GetObjectsList(EObjectsListType::Referenced);
2308 Вызывает SGenericDialogWidget::OpenDialog(LOCTEXT("ReferencedObjectsDlgTitle", "Referenced Objects"), SNew(STextBlock).Text(FText::FromString(ReferencedObjectsList)))
```

<a id="sym-162623"></a>

## SReferenceViewer::ShowReferencingObjects

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2311 · function

```
void SReferenceViewer::ShowReferencingObjects()
```

AST · строки 2311–2315

```
2313 Объявляет — const FString ReferencingObjectsList = GetObjectsList(EObjectsListType::Referencing);
2314 Вызывает SGenericDialogWidget::OpenDialog(LOCTEXT("ReferencingObjectsDlgTitle", "Referencing Objects"), SNew(STextBlock).Text(FText::FromString(ReferencingObjectsList)))
```

<a id="sym-162624"></a>

## SReferenceViewer::CanMakeCollectionWithReferencersOrDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2317 · function

```
bool SReferenceViewer::CanMakeCollectionWithReferencersOrDependencies(ECollectionShareType::Type ShareType) const
```

AST · строки 2317–2320

```
2319 Возвращает CanMakeCollectionWithReferencersOrDependencies(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), ShareType)
```

<a id="sym-162625"></a>

## SReferenceViewer::MakeCollectionWithReferencersOrDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2322 · function

```
void SReferenceViewer::MakeCollectionWithReferencersOrDependencies(ECollectionShareType::Type ShareType,bool bReferencers)
```

AST · строки 2322–2325

```
2324 Вызывает MakeCollectionWithReferencersOrDependencies(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), ShareType, bReferencers)
```

<a id="sym-162626"></a>

## SReferenceViewer::CanMakeCollectionWithReferencersOrDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2327 · function

```
bool SReferenceViewer::CanMakeCollectionWithReferencersOrDependencies(TSharedPtr<ICollectionContainer> CollectionContainer,ECollectionShareType::Type ShareType) const
```

AST · строки 2327–2335

```
2329 Если (!ensure(CollectionContainer))
2331   Возвращает false
2334 Возвращает !CollectionContainer->IsReadOnly(ShareType) && HasExactlyOnePackageNodeSelected()
```

<a id="sym-162627"></a>

## SReferenceViewer::MakeCollectionWithReferencersOrDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2337 · function

```
void SReferenceViewer::MakeCollectionWithReferencersOrDependencies(TSharedPtr<ICollectionContainer> CollectionContainer,ECollectionShareType::Type ShareType,bool bReferencers)
```

AST · строки 2337–2410

```
2339 Если (!ensure(CollectionContainer))
2341   Завершает вызов без значения
2344 Объявляет — TSet<FName> AllSelectedPackageNames;
2345 Вызывает GetPackageNamesFromSelectedNodes(AllSelectedPackageNames)
2347 Если (AllSelectedPackageNames.Num() > 0)
2349   Если (ensure(ShareType != ECollectionShareType::CST_All))
2351     Объявляет — FText CollectionNameAsText;
2352     Объявляет — FString FirstAssetName = FPackageName::GetLongPackageAssetName(AllSelectedPackageNames.Array()[0].ToString());
2353     Если (bReferencers)
2355       Если (AllSelectedPackageNames.Num() > 1)
2357         Записывает в CollectionNameAsText значение FText::Format(LOCTEXT("ReferencersForMultipleAssetNames", "{0}AndOthers_Referencers"), FText::FromString(FirstAssetName))
2359       Иначе
2361         Записывает в CollectionNameAsText значение FText::Format(LOCTEXT("ReferencersForSingleAsset", "{0}_Referencers"), FText::FromString(FirstAssetName))
2364     Иначе
2366       Если (AllSelectedPackageNames.Num() > 1)
2368         Записывает в CollectionNameAsText значение FText::Format(LOCTEXT("DependenciesForMultipleAssetNames", "{0}AndOthers_Dependencies"), FText::FromString(FirstAssetName))
2370       Иначе
2372         Записывает в CollectionNameAsText значение FText::Format(LOCTEXT("DependenciesForSingleAsset", "{0}_Dependencies"), FText::FromString(FirstAssetName))
2376     Объявляет — FName CollectionName;
2377     Вызывает CollectionContainer->CreateUniqueCollectionName(*CollectionNameAsText.ToString(), ShareType, CollectionName)
2379     Объявляет — FText ResultsMessage;
2381     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
2382     Объявляет — TArray<FName> PackageNamesToAddToCollection;
2383     Если (bReferencers)
2385       Перебор — for (FName SelectedPackage : AllSelectedPackageNames)
2387         Вызывает AssetRegistryModule.Get().GetReferencers(SelectedPackage, PackageNamesToAddToCollection)
2390     Иначе
2392       Перебор — for (FName SelectedPackage : AllSelectedPackageNames)
2394         Вызывает AssetRegistryModule.Get().GetDependencies(SelectedPackage, PackageNamesToAddToCollection)
2398     Объявляет — TSet<FName> PackageNameSet;
2399     Перебор — for (FName PackageToAdd : PackageNamesToAddToCollection)
2401       Если (!AllSelectedPackageNames.Contains(PackageToAdd))
2403         Вызывает PackageNameSet.Add(PackageToAdd)
2407     Вызывает IAssetManagerEditorModule::Get().WriteCollection(*CollectionContainer, CollectionName, ShareType, PackageNameSet.Array(), true)
```

<a id="sym-162628"></a>

## SReferenceViewer::ShowReferenceTree

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2412 · function

```
void SReferenceViewer::ShowReferenceTree()
```

AST · строки 2412–2435

```
2414 Объявляет — UObject* SelectedObject = GetObjectFromSingleSelectedNode();
2416 Если ( SelectedObject )
2418   Объявляет — bool bObjectWasSelected = false;
2419   Цикл — for (FSelectionIterator It(*GEditor->GetSelectedObjects()) ; It; ++It)
2421     Если ( (*It) == SelectedObject )
2423       Вызывает GEditor->GetSelectedObjects()->Deselect( SelectedObject )
2424       Записывает в bObjectWasSelected значение true
2428   Вызывает ObjectTools::ShowReferenceGraph( SelectedObject )
2430   Если ( bObjectWasSelected )
2432     Вызывает GEditor->GetSelectedObjects()->Select( SelectedObject )
```

<a id="sym-162629"></a>

## SReferenceViewer::ViewSizeMap

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2437 · function

```
void SReferenceViewer::ViewSizeMap()
```

AST · строки 2437–2454

```
2439 Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
2440 Объявляет — TSet<UObject*> SelectedNodes = GraphEditorPtr->GetSelectedNodes();
2441 Перебор — for (UObject* Node : SelectedNodes)
2443   Объявляет — UEdGraphNode_Reference* ReferenceNode = Cast<UEdGraphNode_Reference>(Node);
2444   Если (ReferenceNode)
2446     Вызывает ReferenceNode->GetAllIdentifiers(AssetIdentifiers)
2450 Если (AssetIdentifiers.Num() > 0)
2452   Вызывает IAssetManagerEditorModule::Get().OpenSizeMapUI(AssetIdentifiers)
```

<a id="sym-162630"></a>

## SReferenceViewer::ViewAssetAudit

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2456 · function

```
void SReferenceViewer::ViewAssetAudit()
```

AST · строки 2456–2465

```
2458 Объявляет — TSet<FName> SelectedAssetPackageNames;
2459 Вызывает GetPackageNamesFromSelectedNodes(SelectedAssetPackageNames)
2461 Если (SelectedAssetPackageNames.Num() > 0)
2463   Вызывает IAssetManagerEditorModule::Get().OpenAssetAuditUI(SelectedAssetPackageNames.Array())
```

<a id="sym-162631"></a>

## SReferenceViewer::ReCenterGraphOnNodes

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2467 · function

```
void SReferenceViewer::ReCenterGraphOnNodes(const TSet<UObject * > & Nodes)
```

AST · строки 2467–2501

```
2469 Объявляет — TArray<FAssetIdentifier> NewGraphRootNames;
2470 Объявляет — FIntPoint TotalNodePos(ForceInitToZero);
2471 Цикл — for ( auto NodeIt = Nodes.CreateConstIterator(); NodeIt; ++NodeIt )
2473   Объявляет — UEdGraphNode_Reference* ReferenceNode = Cast<UEdGraphNode_Reference>(*NodeIt);
2474   Если ( ReferenceNode )
2476     Вызывает ReferenceNode->GetAllIdentifiers(NewGraphRootNames)
2477     Обновляет TotalNodePos.X операцией += с ReferenceNode->NodePosX
2478     Обновляет TotalNodePos.Y операцией += с ReferenceNode->NodePosY
2482 Если ( NewGraphRootNames.Num() > 0 )
2484   Объявляет — const FIntPoint AverageNodePos = TotalNodePos / NewGraphRootNames.Num();
2485   Вызывает GraphObj->SetGraphRoot(NewGraphRootNames, AverageNodePos)
2486   Объявляет — UEdGraphNode_Reference* NewRootNode = GraphObj->RebuildGraph();
2488   Если ( NewRootNode && ensure(GraphEditorPtr.IsValid()) )
2490     Вызывает GraphEditorPtr->ClearSelectionSet()
2491     Вызывает GraphEditorPtr->SetNodeSelection(NewRootNode, true)
2496   Записывает в TemporaryPathBeingEdited значение FText()
2499   Вызывает HistoryManager.AddHistoryData()
```

<a id="sym-162632"></a>

## SReferenceViewer::GetObjectFromSingleSelectedNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2503 · function

```
UObject * SReferenceViewer::GetObjectFromSingleSelectedNode() const
```

AST · строки 2503–2528

```
2505 Объявляет — UObject* ReturnObject = nullptr;
2507 Объявляет — TSet<UObject*> SelectedNodes = GraphEditorPtr->GetSelectedNodes();
2508 Если ( ensure(SelectedNodes.Num()) == 1 )
2510   Объявляет — UEdGraphNode_Reference* ReferenceNode = Cast<UEdGraphNode_Reference>(SelectedNodes.Array()[0]);
2511   Если ( ReferenceNode )
2513     Объявляет — const FAssetData& AssetData = ReferenceNode->GetAssetData();
2514     Если (AssetData.IsAssetLoaded())
2516       Записывает в ReturnObject значение AssetData.GetAsset()
2518     Иначе
2520       Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("LoadingSelectedObject", "Loading selection..."));
2521       Вызывает SlowTask.MakeDialog()
2522       Записывает в ReturnObject значение AssetData.GetAsset()
2527 Возвращает ReturnObject
```

<a id="sym-162633"></a>

## SReferenceViewer::GetPackageNamesFromSelectedNodes

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2530 · function

```
void SReferenceViewer::GetPackageNamesFromSelectedNodes(TSet<FName> & OutNames) const
```

AST · строки 2530–2543

```
2532 Объявляет — TSet<UObject*> SelectedNodes = GraphEditorPtr->GetSelectedNodes();
2533 Перебор — for (UObject* Node : SelectedNodes)
2535   Объявляет — UEdGraphNode_Reference* ReferenceNode = Cast<UEdGraphNode_Reference>(Node);
2536   Если (ReferenceNode)
2538     Объявляет — TArray<FName> NodePackageNames;
2539     Вызывает ReferenceNode->GetAllPackageNames(NodePackageNames)
2540     Вызывает OutNames.Append(NodePackageNames)
```

<a id="sym-162634"></a>

## SReferenceViewer::HasExactlyOneNodeSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2545 · function

```
bool SReferenceViewer::HasExactlyOneNodeSelected() const
```

AST · строки 2545–2553

```
2547 Если ( GraphEditorPtr.IsValid() )
2549   Возвращает GraphEditorPtr->GetSelectedNodes().Num() == 1
2552 Возвращает false
```

<a id="sym-162635"></a>

## SReferenceViewer::HasExactlyOnePackageNodeSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2555 · function

```
bool SReferenceViewer::HasExactlyOnePackageNodeSelected() const
```

AST · строки 2555–2578

```
2557 Если (GraphEditorPtr.IsValid())
2559   Объявляет — TSet<UObject*> SelectedNodes = GraphEditorPtr->GetSelectedNodes();
2560   Если (SelectedNodes.Num() != 1)
2562     Возвращает false
2565   Объявляет — UObject* Node = *SelectedNodes.begin();
2566   Объявляет — UEdGraphNode_Reference* ReferenceNode = Cast<UEdGraphNode_Reference>(Node);
2567   Если (ReferenceNode)
2569     Если (ReferenceNode->IsPackage())
2571       Возвращает true
2574   Возвращает false
2577 Возвращает false
```

<a id="sym-162636"></a>

## SReferenceViewer::HasAtLeastOnePackageNodeSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2580 · function

```
bool SReferenceViewer::HasAtLeastOnePackageNodeSelected() const
```

AST · строки 2580–2599

```
2582 Если ( GraphEditorPtr.IsValid() )
2584   Объявляет — TSet<UObject*> SelectedNodes = GraphEditorPtr->GetSelectedNodes();
2585   Перебор — for (UObject* Node : SelectedNodes)
2587     Объявляет — UEdGraphNode_Reference* ReferenceNode = Cast<UEdGraphNode_Reference>(Node);
2588     Если (ReferenceNode)
2590       Если (ReferenceNode->IsPackage())
2592         Возвращает true
2598 Возвращает false
```

<a id="sym-162637"></a>

## SReferenceViewer::HasAtLeastOneRealNodeSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2601 · function

```
bool SReferenceViewer::HasAtLeastOneRealNodeSelected() const
```

AST · строки 2601–2620

```
2603 Если (GraphEditorPtr.IsValid())
2605   Объявляет — TSet<UObject*> SelectedNodes = GraphEditorPtr->GetSelectedNodes();
2606   Перебор — for (UObject* Node : SelectedNodes)
2608     Объявляет — UEdGraphNode_Reference* ReferenceNode = Cast<UEdGraphNode_Reference>(Node);
2609     Если (ReferenceNode)
2611       Если (!ReferenceNode->IsCollapsed())
2613         Возвращает true
2619 Возвращает false
```

<a id="sym-162638"></a>

## SReferenceViewer::OnAssetRegistryChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2622 · function

```
void SReferenceViewer::OnAssetRegistryChanged(const FAssetData & AssetData)
```

AST · строки 2622–2629

```
2625 Записывает в bDirtyResults значение true
2628 Записывает в bNeedsReferencedPropertiesUpdate значение true
```

<a id="sym-162639"></a>

## SReferenceViewer::OnInitialAssetRegistrySearchComplete

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2631 · function

```
void SReferenceViewer::OnInitialAssetRegistrySearchComplete()
```

AST · строки 2631–2637

```
2633 Если ( GraphObj )
2635   Вызывает GraphObj->RebuildGraph()
```

<a id="sym-162640"></a>

## SReferenceViewer::OnPluginEdited

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2639 · function

```
void SReferenceViewer::OnPluginEdited(IPlugin & InPlugin)
```

AST · строки 2639–2646

```
2642 Если (GraphObj)
2644   Вызывает GraphObj->UpdatePaths()
```

<a id="sym-162641"></a>

## SReferenceViewer::ZoomToFit

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2648 · function

```
void SReferenceViewer::ZoomToFit()
```

AST · строки 2648–2654

```
2650 Если (GraphEditorPtr.IsValid())
2652   Вызывает GraphEditorPtr->ZoomToFit(true)
```

<a id="sym-162642"></a>

## SReferenceViewer::CanZoomToFit

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2656 · function

```
bool SReferenceViewer::CanZoomToFit() const
```

AST · строки 2656–2664

```
2658 Если (GraphEditorPtr.IsValid())
2660   Возвращает true
2663 Возвращает false
```

<a id="sym-162643"></a>

## SReferenceViewer::OnFind

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2666 · function

```
void SReferenceViewer::OnFind()
```

AST · строки 2666–2669

```
2668 Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox, EFocusCause::SetDirectly)
```

<a id="sym-162644"></a>

## SReferenceViewer::ResolveReferencingProperties

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2671 · function

```
void SReferenceViewer::ResolveReferencingProperties() const
```

AST · строки 2671–2832

```
2673 Если (!GraphEditorPtr)
2675   Завершает вызов без значения
2679 Объявляет — auto GetObjectFromNode([](const UEdGraphNode_Reference* InNode) { UObject* ReturnObject; if (InNode) { const FAssetData& AssetData = InNode->GetAssetData(); if (AssetData.IsAssetLoaded()) { ReturnObject = AssetData.GetAsset(); } else { FScopedSlowTask SlowTask(0, LOCTEXT("LoadingSelectedObject", "Loading selection...")); SlowTask.MakeDialog(); ReturnObject = AssetData.GetAsset(); } } else { ReturnObject = nullptr; } return ReturnObject; });
2704 Объявляет — TSet<UObject*> SelectedNodesAsObjects = GraphEditorPtr->GetSelectedNodes();
2705 Если (ensure(!SelectedNodesAsObjects.IsEmpty()))
2707   Объявляет — TSet<UEdGraphNode_Reference*> SelectedNodes;
2708   Объявляет — TSet<FAssetData> UnloadedAssetsData;
2711   Перебор — for (UObject* SelectedNode : SelectedNodesAsObjects.Array())
2713     Объявляет — UEdGraphNode_Reference* const ReferencedNode = Cast<UEdGraphNode_Reference>(SelectedNode);
2714     Если (!ReferencedNode)
2716       Переходит к следующей итерации — continue;
2719     Вызывает SelectedNodes.Add(ReferencedNode)
2722     Объявляет — const FAssetData& AssetData = ReferencedNode->GetAssetData();
2723     Если (!AssetData.IsAssetLoaded())
2725       Вызывает UnloadedAssetsData.Add(AssetData)
2729     Если (const UEdGraphPin* const ReferencerPin = ReferencedNode->GetReferencerPin())
2731       Перебор — for (const UEdGraphPin* const ReferencedPin : ReferencerPin->LinkedTo)
2733         Если (ReferencedPin)
2735           Если (const UEdGraphNode_Reference* const ReferencingNode = Cast<UEdGraphNode_Reference>(ReferencedPin->GetOwningNode()))
2738             Объявляет — const FAssetData& ReferencerAssetData = ReferencingNode->GetAssetData();
2739             Если (!ReferencerAssetData.IsAssetLoaded())
2741               Вызывает UnloadedAssetsData.Add(ReferencerAssetData)
2750   Если (!UnloadedAssetsData.IsEmpty())
2752     Объявляет — const EAppReturnType::Type Ret = ShowAssetsNeedsToLoadMessage(UnloadedAssetsData, bShowingContentVersePath);
2753     Если (Ret == EAppReturnType::Cancel)
2755       Завершает вызов без значения
2759   Объявляет — FScopedSlowTask MainResolveTask( SelectedNodes.Num(), LOCTEXT("ReferencingProperties_ResolveTaskDialog", "Resolving Referencing Properties for selected nodes...") );
2763   Вызывает MainResolveTask.MakeDialog(true)
2764   Объявляет — bool bIsCanceled = false;
2766   Перебор — for (UEdGraphNode_Reference* ReferencedNode : SelectedNodes.Array())
2768     Если (MainResolveTask.ShouldCancel())
2770       Записывает в bIsCanceled значение true
2773     Если (bIsCanceled || !ReferencedNode)
2775       Выходит из ближайшего цикла или switch — break;
2778     Вызывает MainResolveTask.EnterProgressFrame( 1.0f, FText::Format( LOCTEXT("ReferencingProperties_ResolveTaskDialogDetail", "Resolving Referencing Properties for {0}"), FText::FromName(ReferencedNode->GetAssetData().AssetName) ) )
2786     Объявляет — UObject* const ReferencedObject = GetObjectFromNode(ReferencedNode);
2787     Объявляет — const UEdGraphPin* const ReferencerPin = ReferencedNode->GetReferencerPin();
2789     Если (!ReferencerPin || !ReferencedObject)
2791       Переходит к следующей итерации — continue;
2794     Объявляет — const TArray<UEdGraphPin*> ReferencingPins = ReferencerPin->LinkedTo;
2795     Если (!ReferencingPins.IsEmpty())
2797       Объявляет — TArray<FReferencingPropertyDescription> ReferencingProperties;
2798       Перебор — for (const UEdGraphPin* const ReferencedPin : ReferencingPins)
2800         Если (!ReferencedPin)
2802           Переходит к следующей итерации — continue;
2805         Объявляет — UEdGraphNode_Reference* const ReferencingNode = Cast<UEdGraphNode_Reference>(ReferencedPin->GetOwningNode());
2807         Если (!ReferencingNode)
2809           Переходит к следующей итерации — continue;
2812         Если (MainResolveTask.ShouldCancel())
2814           Записывает в bIsCanceled значение true
2815           Выходит из ближайшего цикла или switch — break;
2818         Объявляет — UObject* ReferencingObject = GetObjectFromNode(ReferencingNode);
2819         Если (!ReferencingObject)
2821           Переходит к следующей итерации — continue;
2824         Объявляет — TArray<FReferencingPropertyDescription> ReferencingPropertiesArray = GraphObj->RetrieveReferencingProperties(ReferencingObject, ReferencedObject);
2827         Вызывает GraphObj->CreateReferencedPropertiesNode(ReferencingPropertiesArray, ReferencingNode, ReferencedNode)
```

<a id="sym-162645"></a>

## SReferenceViewer::ResolveReferencingProperties::__anon8fb4102d4702

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2680 · function

```
SReferenceViewer::ResolveReferencingProperties::__anon8fb4102d4702(const UEdGraphNode_Reference* InNode)
```

Лямбда AST · строки 2680–2702

```
2679 Захват лямбды — []
2681 Объявляет — UObject* ReturnObject;
2682 Если (InNode)
2684   Объявляет — const FAssetData& AssetData = InNode->GetAssetData();
2685   Если (AssetData.IsAssetLoaded())
2687     Записывает в ReturnObject значение AssetData.GetAsset()
2689   Иначе
2691     Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("LoadingSelectedObject", "Loading selection..."));
2692     Вызывает SlowTask.MakeDialog()
2693     Записывает в ReturnObject значение AssetData.GetAsset()
2696 Иначе
2698   Записывает в ReturnObject значение nullptr
2701 Возвращает ReturnObject
```

<a id="sym-162646"></a>

## SReferenceViewer::CanResolveReferencingProperties

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2834 · function

```
bool SReferenceViewer::CanResolveReferencingProperties() const
```

AST · строки 2834–2842

```
2836 Если (!GraphEditorPtr)
2838   Возвращает false
2841 Возвращает GraphEditorPtr->GetSelectedNodes().Num() >= 1
```

<a id="sym-162647"></a>

## SReferenceViewer::HandleOnSearchTextChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2844 · function

```
void SReferenceViewer::HandleOnSearchTextChanged(const FText & SearchText)
```

AST · строки 2844–2882

```
2846 Если (GraphObj == nullptr || !GraphEditorPtr.IsValid())
2848   Завершает вызов без значения
2851 Вызывает GraphEditorPtr->ClearSelectionSet()
2853 Вызывает UpdateIsPassingSearchFilterCallback()
2855 Если (SearchText.IsEmpty())
2857   Объявляет — constexpr bool bOnlySelection = false;
2859   Вызывает GraphEditorPtr->ZoomToFit(bOnlySelection)
2860   Завершает вызов без значения
2863 Объявляет — FString SearchString = SearchText.ToString();
2864 Объявляет — TArray<FString> SearchWords;
2865 Вызывает SearchString.ParseIntoArrayWS( SearchWords )
2867 Объявляет — TArray<UEdGraphNode_Reference*> AllNodes;
2868 Вызывает GraphObj->GetNodesOfClass<UEdGraphNode_Reference>( AllNodes )
2870 Перебор — for (UEdGraphNode_Reference* Node : AllNodes)
2872   Если (DoesAssetPassSearchTextFilter(Node->GetIdentifier(), Node->GetAssetData(), bShowingContentVersePath, SearchWords))
2874     Объявляет — constexpr bool bSelect = true;
2875     Вызывает GraphEditorPtr->SetNodeSelection(Node, bSelect)
2879 Объявляет — constexpr bool bOnlySelection = true;
2881 Вызывает GraphEditorPtr->ZoomToFit(bOnlySelection)
```

<a id="sym-162648"></a>

## SReferenceViewer::HandleOnSearchTextCommitted

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2884 · function

```
void SReferenceViewer::HandleOnSearchTextCommitted(const FText & SearchText,ETextCommit::Type CommitType)
```

AST · строки 2884–2904

```
2886 Если (!GraphEditorPtr.IsValid())
2888   Завершает вызов без значения
2891 Если (CommitType == ETextCommit::OnCleared)
2893   Вызывает GraphEditorPtr->ClearSelectionSet()
2895   Объявляет — constexpr bool bOnlySelection = true;
2896   Вызывает GraphEditorPtr->ZoomToFit(bOnlySelection)
2898 Иначе
2898   Если (CommitType == ETextCommit::OnEnter)
2900     Вызывает HandleOnSearchTextChanged(SearchBox->GetText())
2903 Вызывает FSlateApplication::Get().SetKeyboardFocus(GraphEditorPtr, EFocusCause::SetDirectly)
```

<a id="sym-162649"></a>

## SReferenceViewer::GetShowMenuContent

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2906 · function

```
TSharedRef<SWidget> SReferenceViewer::GetShowMenuContent()
```

AST · строки 2906–2936

```
2908 Объявляет — FMenuBuilder MenuBuilder(true, ReferenceViewerActions);
2910 Вызывает MenuBuilder.BeginSection("ReferenceTypes", LOCTEXT("ReferenceTypes", "Reference Types"))
2911 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().ShowSoftReferences)
2912 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().ShowHardReferences)
2913 Вызывает MenuBuilder.EndSection()
2915 Вызывает MenuBuilder.BeginSection("EditorOnlyReferenceTypes", LOCTEXT("EditorOnlyReferenceTypes", "Editor Only Reference Types"))
2916 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().EditorOnlyReferenceFilterTypeGame)
2917 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().EditorOnlyReferenceFilterTypePropagation)
2918 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().EditorOnlyReferenceFilterTypeEditorOnly)
2919 Вызывает MenuBuilder.EndSection()
2921 Вызывает MenuBuilder.BeginSection("Assets", LOCTEXT("Assets", "Assets"))
2922 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().ShowManagementReferences)
2923 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().ShowNameReferences)
2924 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().ShowCodePackages)
2925 Вызывает MenuBuilder.EndSection()
2927 Вызывает MenuBuilder.BeginSection("ViewOptions", LOCTEXT("ViewOptions", "View Options"))
2928 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().ShowDuplicates)
2929 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().FilterSearch)
2930 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().CompactMode)
2931 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().ShowExternalReferencers)
2932 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().ShowCommentPath)
2933 Вызывает MenuBuilder.EndSection()
2935 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-162650"></a>

## SReferenceViewer::MakeToolBar

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2938 · function

```
TSharedRef<SWidget> SReferenceViewer::MakeToolBar()
```

AST · строки 2938–3039

```
2941 Объявляет — FToolBarBuilder ToolBarBuilder(ReferenceViewerActions, FMultiBoxCustomization::None, TSharedPtr<FExtender>(), true);
2942 Вызывает ToolBarBuilder.SetStyle(&FReferenceViewerStyle::Get(), "AssetEditorToolbar")
2943 Вызывает ToolBarBuilder.BeginSection("Test")
2945 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SReferenceViewer::RefreshClicked)), NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FReferenceViewerStyle::Get().GetStyleSetName(), "Icons.Refresh"))
2952 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SReferenceViewer::BackClicked), FCanExecuteAction::CreateSP(this, &SReferenceViewer::IsBackEnabled) ), NAME_None, TAttribute<FText>(), TAttribute<FText>::CreateSP(this, &SReferenceViewer::GetHistoryBackTooltip), FSlateIcon(FReferenceViewerStyle::Get().GetStyleSetName(), "Icons.ArrowLeft"))
2962 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SReferenceViewer::ForwardClicked), FCanExecuteAction::CreateSP(this, &SReferenceViewer::IsForwardEnabled) ), NAME_None, TAttribute<FText>(), TAttribute<FText>::CreateSP(this, &SReferenceViewer::GetHistoryForwardTooltip), FSlateIcon(FReferenceViewerStyle::Get().GetStyleSetName(), "Icons.ArrowRight"))
2972 Вызывает ToolBarBuilder.AddToolBarButton(FAssetManagerEditorCommands::Get().FindPath, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FReferenceViewerStyle::Get().GetStyleSetName(), "BlueprintEditor.FindInBlueprint"))
2978 Вызывает ToolBarBuilder.AddSeparator()
2980 Вызывает ToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SReferenceViewer::GetShowMenuContent), TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FReferenceViewerStyle::Get().GetStyleSetName(), "Icons.Visibility"), /*bInSimpleComboBox*/ false)
2988 Вызывает ToolBarBuilder.AddToolBarButton(FAssetManagerEditorCommands::Get().ShowDuplicates, NAME_None, TAttribute<FText>(), TAttribute<FText>::CreateLambda([this]() -> FText { if (Settings->GetFindPathEnabled()) { return LOCTEXT("DuplicatesDisabledTooltip", "Duplicates are always shown when using the Find Path tool."); } return FAssetManagerEditorCommands::Get().ShowDuplicates->GetDescription(); }), FSlateIcon(FReferenceViewerStyle::Get().GetStyleSetName(), "Icons.Duplicate"))
3003 Вызывает ToolBarBuilder.AddSeparator()
3005 Вызывает ToolBarBuilder.AddToolBarButton(FAssetManagerEditorCommands::Get().Filters, NAME_None, TAttribute<FText>(), TAttribute<FText>::CreateLambda([this]() -> FText { if (Settings->GetFindPathEnabled()) { return LOCTEXT("FiltersDisabledTooltip", "Filtering is disabled when using the Find Path tool."); } return FAssetManagerEditorCommands::Get().Filters->GetDescription(); }), FSlateIcon(FReferenceViewerStyle::Get().GetStyleSetName(), "Icons.Filters"))
3020 Вызывает ToolBarBuilder.AddToolBarButton(FAssetManagerEditorCommands::Get().AutoFilters, NAME_None, TAttribute<FText>(), TAttribute<FText>::CreateLambda([this]() -> FText { if (Settings->GetFindPathEnabled()) { return LOCTEXT("AutoFiltersDisabledTooltip", "AutoFiltering is disabled when using the Find Path tool."); } return FAssetManagerEditorCommands::Get().AutoFilters->GetDescription(); }), FSlateIcon(FReferenceViewerStyle::Get().GetStyleSetName(), "Icons.AutoFilters"))
3035 Вызывает ToolBarBuilder.EndSection()
3038 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-162651"></a>

## SReferenceViewer::MakeToolBar::__anon8fb4102d4802

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 2992 · function

```
FText SReferenceViewer::MakeToolBar::__anon8fb4102d4802()
```

Лямбда AST · строки 2992–2999

```
2991 Захват лямбды — [this]
2993 Если (Settings->GetFindPathEnabled())
2995   Возвращает LOCTEXT("DuplicatesDisabledTooltip", "Duplicates are always shown when using the Find Path tool.")
2998 Возвращает FAssetManagerEditorCommands::Get().ShowDuplicates->GetDescription()
```

<a id="sym-162652"></a>

## SReferenceViewer::MakeToolBar::__anon8fb4102d4902

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 3009 · function

```
FText SReferenceViewer::MakeToolBar::__anon8fb4102d4902()
```

Лямбда AST · строки 3009–3016

```
3008 Захват лямбды — [this]
3010 Если (Settings->GetFindPathEnabled())
3012   Возвращает LOCTEXT("FiltersDisabledTooltip", "Filtering is disabled when using the Find Path tool.")
3015 Возвращает FAssetManagerEditorCommands::Get().Filters->GetDescription()
```

<a id="sym-162653"></a>

## SReferenceViewer::MakeToolBar::__anon8fb4102d4a02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 3024 · function

```
FText SReferenceViewer::MakeToolBar::__anon8fb4102d4a02()
```

Лямбда AST · строки 3024–3031

```
3023 Захват лямбды — [this]
3025 Если (Settings->GetFindPathEnabled())
3027   Возвращает LOCTEXT("AutoFiltersDisabledTooltip", "AutoFiltering is disabled when using the Find Path tool.")
3030 Возвращает FAssetManagerEditorCommands::Get().AutoFilters->GetDescription()
```

<a id="sym-162654"></a>

## SReferenceViewer::GenerateFindPathAssetPickerMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 3041 · function

```
TSharedRef<SWidget> SReferenceViewer::GenerateFindPathAssetPickerMenu()
```

AST · строки 3041–3064

```
3043 Объявляет — FAssetPickerConfig AssetPickerConfig;
3044 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
3045 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SReferenceViewer::OnFindPathAssetSelected)
3046 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateSP(this, &SReferenceViewer::OnFindPathAssetEnterPressed)
3047 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
3048 Записывает в AssetPickerConfig.bAllowNullSelection значение true
3049 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
3050 Записывает в AssetPickerConfig.bAllowDragging значение false
3052 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
3055 Возвращает SNew(SBox) .HeightOverride(500) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
```

<a id="sym-162655"></a>

## SReferenceViewer::OnFindPathAssetSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 3066 · function

```
void SReferenceViewer::OnFindPathAssetSelected(const FAssetData & AssetData)
```

AST · строки 3066–3079

```
3068 Вызывает FindPathAssetPicker->SetIsOpen(false)
3070 Записывает в FindPathAssetId значение FAssetIdentifier(AssetData.PackageName)
3072 Объявляет — const TArray<FAssetIdentifier>& CurrentGraphRootIdentifiers = GraphObj->GetCurrentGraphRootIdentifiers();
3073 Если (!CurrentGraphRootIdentifiers.IsEmpty())
3075   Вызывает GraphObj->FindPath(CurrentGraphRootIdentifiers[0], FindPathAssetId)
3078 Вызывает RegisterActiveTimer(0.1f, FWidgetActiveTimerDelegate::CreateSP(this, &SReferenceViewer::TriggerZoomToFit))
```

<a id="sym-162656"></a>

## SReferenceViewer::OnFindPathAssetEnterPressed

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.cpp, строка 3081 · function

```
void SReferenceViewer::OnFindPathAssetEnterPressed(const TArray<FAssetData> & AssetData)
```

AST · строки 3081–3097

```
3083 Вызывает FindPathAssetPicker->SetIsOpen(false)
3085 Если (!AssetData.IsEmpty())
3087   Записывает в FindPathAssetId значение FAssetIdentifier(AssetData[0].PackageName)
3089   Объявляет — const TArray<FAssetIdentifier>& CurrentGraphRootIdentifiers = GraphObj->GetCurrentGraphRootIdentifiers();
3090   Если (!CurrentGraphRootIdentifiers.IsEmpty())
3092     Вызывает GraphObj->FindPath(CurrentGraphRootIdentifiers[0], FindPathAssetId)
3096 Вызывает RegisterActiveTimer(0.1f, FWidgetActiveTimerDelegate::CreateSP(this, &SReferenceViewer::TriggerZoomToFit))
```

<a id="sym-162657"></a>

## SReferenceViewer::SLATE_BEGIN_ARGS

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 34 · function

```
SReferenceViewer::SLATE_BEGIN_ARGS(SReferenceViewer)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-162658"></a>

## SReferenceViewer::SLATE_ARGUMENT

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 35 · prototype

```
SReferenceViewer::SLATE_ARGUMENT(TSharedPtr<SDockTab>,ParentTab)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-162659"></a>

## SReferenceViewer::Construct

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 41 · prototype

```
void SReferenceViewer::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0163.md#sym-162472)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-162660"></a>

## SReferenceViewer::SetGraphRootIdentifiers

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 49 · prototype

```
void SReferenceViewer::SetGraphRootIdentifiers(const TArray<FAssetIdentifier> & NewGraphRootIdentifiers,const FReferenceViewerParams & ReferenceViewerParams=FReferenceViewerParams ())
```

[Разбор связанной реализации](symbols-0163.md#sym-162494)

Комментарий исходника

```
Sets a new root package name

@param NewGraphRootIdentifiers	The root elements of the new graph to be generated
@param ReferenceViewerParams		Different visualization settings, such as whether it should display the referencers or the dependencies of the NewGraphRootIdentifiers
```

<a id="sym-162661"></a>

## SReferenceViewer::GetGraphEditor

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 52 · function

```
TSharedPtr<SGraphEditor> SReferenceViewer::GetGraphEditor() const
```

AST · строки 52–52

```
52 Возвращает GraphEditorPtr
```

<a id="sym-162662"></a>

## SReferenceViewer::SetCurrentRegistrySource

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 55 · prototype

```
void SReferenceViewer::SetCurrentRegistrySource(const FAssetManagerEditorRegistrySource * RegistrySource)
```

[Разбор связанной реализации](symbols-0163.md#sym-162499)

Комментарий исходника

```
Called when the current registry source changes
```

<a id="sym-162663"></a>

## SReferenceViewer::SupportsKeyboardFocus

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 58 · function

```
bool SReferenceViewer::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-162664"></a>

## SReferenceViewer::OnKeyDown

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 59 · prototype

```
FReply SReferenceViewer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0163.md#sym-162493)

<a id="sym-162665"></a>

## SReferenceViewer::Tick

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 60 · prototype

```
void SReferenceViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0163.md#sym-162492)

<a id="sym-162666"></a>

## SReferenceViewer::CanMakeCollectionWithReferencersOrDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 62 · prototype

```
bool SReferenceViewer::CanMakeCollectionWithReferencersOrDependencies(TSharedPtr<ICollectionContainer> CollectionContainer,ECollectionShareType::Type ShareType) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162626)

<a id="sym-162667"></a>

## SReferenceViewer::MakeCollectionWithReferencersOrDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 63 · prototype

```
void SReferenceViewer::MakeCollectionWithReferencersOrDependencies(TSharedPtr<ICollectionContainer> CollectionContainer,ECollectionShareType::Type ShareType,bool bReferencers)
```

[Разбор связанной реализации](symbols-0163.md#sym-162627)

<a id="sym-162668"></a>

## SReferenceViewer::OnReferenceViewerSelectionChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 65 · function

```
FOnReferenceViewerSelectionChanged & SReferenceViewer::OnReferenceViewerSelectionChanged()
```

Границы Ctags · строки 65–65

```
65 Возвращает OnReferenceViewerSelectionChangedDelegate
```

<a id="sym-162669"></a>

## SReferenceViewer::GetSelectedNodeAssetData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 67 · prototype

```
void SReferenceViewer::GetSelectedNodeAssetData(TArray<FAssetData> & OutAssetData) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162496)

<a id="sym-162670"></a>

## SReferenceViewer::RebuildGraph

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 71 · prototype

```
void SReferenceViewer::RebuildGraph()
```

[Разбор связанной реализации](symbols-0163.md#sym-162501)

Комментарий исходника

```
Call after a structural change is made that causes the graph to be recreated
```

<a id="sym-162671"></a>

## SReferenceViewer::OnCreateGraphActionMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 74 · prototype

```
FActionMenuContent SReferenceViewer::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

[Разбор связанной реализации](symbols-0163.md#sym-162502)

Комментарий исходника

```
Called to create context menu when right-clicking on graph
```

<a id="sym-162672"></a>

## SReferenceViewer::OnNodeDoubleClicked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 77 · prototype

```
void SReferenceViewer::OnNodeDoubleClicked(class UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0163.md#sym-162500)

Комментарий исходника

```
Called when a node is double clicked
```

<a id="sym-162673"></a>

## SReferenceViewer::IsBackEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 80 · prototype

```
bool SReferenceViewer::IsBackEnabled() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162503)

Комментарий исходника

```
True if the user may use the history back button
```

<a id="sym-162674"></a>

## SReferenceViewer::IsForwardEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 83 · prototype

```
bool SReferenceViewer::IsForwardEnabled() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162504)

Комментарий исходника

```
True if the user may use the history forward button
```

<a id="sym-162675"></a>

## SReferenceViewer::BackClicked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 86 · prototype

```
void SReferenceViewer::BackClicked()
```

[Разбор связанной реализации](symbols-0163.md#sym-162505)

Комментарий исходника

```
Handler for clicking the history back button
```

<a id="sym-162676"></a>

## SReferenceViewer::ForwardClicked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 89 · prototype

```
void SReferenceViewer::ForwardClicked()
```

[Разбор связанной реализации](symbols-0163.md#sym-162506)

Комментарий исходника

```
Handler for clicking the history forward button
```

<a id="sym-162677"></a>

## SReferenceViewer::RefreshClicked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 92 · prototype

```
void SReferenceViewer::RefreshClicked()
```

[Разбор связанной реализации](symbols-0163.md#sym-162507)

Комментарий исходника

```
Refresh the current view
```

<a id="sym-162678"></a>

## SReferenceViewer::GraphNavigateHistoryBack

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 95 · prototype

```
void SReferenceViewer::GraphNavigateHistoryBack()
```

[Разбор связанной реализации](symbols-0163.md#sym-162508)

Комментарий исходника

```
Handler for when the graph panel tells us to go back in history (like using the mouse thumb button)
```

<a id="sym-162679"></a>

## SReferenceViewer::GraphNavigateHistoryForward

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 98 · prototype

```
void SReferenceViewer::GraphNavigateHistoryForward()
```

[Разбор связанной реализации](symbols-0163.md#sym-162509)

Комментарий исходника

```
Handler for when the graph panel tells us to go forward in history (like using the mouse thumb button)
```

<a id="sym-162680"></a>

## SReferenceViewer::GetHistoryBackTooltip

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 101 · prototype

```
FText SReferenceViewer::GetHistoryBackTooltip() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162510)

Комментарий исходника

```
Gets the tool tip text for the history back button
```

<a id="sym-162681"></a>

## SReferenceViewer::GetHistoryForwardTooltip

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 104 · prototype

```
FText SReferenceViewer::GetHistoryForwardTooltip() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162511)

Комментарий исходника

```
Gets the tool tip text for the history forward button
```

<a id="sym-162682"></a>

## SReferenceViewer::GetAddressBarText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 107 · prototype

```
FText SReferenceViewer::GetAddressBarText() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162512)

Комментарий исходника

```
Gets the text to be displayed in the address bar
```

<a id="sym-162683"></a>

## SReferenceViewer::GetIdentifierSummaryText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 110 · prototype

```
FText SReferenceViewer::GetIdentifierSummaryText(const TArray<FAssetIdentifier> & Identifiers) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162513)

Комментарий исходника

```
Gets the summary text to be displayed for multiple FAssetIdentifiers
```

<a id="sym-162684"></a>

## SReferenceViewer::GetIdentifierText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 113 · prototype

```
FText SReferenceViewer::GetIdentifierText(const FAssetIdentifier & Identifier) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162514)

Комментарий исходника

```
Gets the text to be displayed for a FAssetIdentifier
```

<a id="sym-162685"></a>

## SReferenceViewer::GetStatusText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 116 · prototype

```
FText SReferenceViewer::GetStatusText() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162515)

Комментарий исходника

```
Gets the text to be displayed for warning/status updates
```

<a id="sym-162686"></a>

## SReferenceViewer::GetCenteredStatusText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 119 · prototype

```
FText SReferenceViewer::GetCenteredStatusText() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162516)

Комментарий исходника

```
Gets the text to be displayed at the center of the graph
```

<a id="sym-162687"></a>

## SReferenceViewer::GetCenteredStatusVisibility

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 122 · prototype

```
EVisibility SReferenceViewer::GetCenteredStatusVisibility() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162517)

Комментарий исходника

```
Gets the visibility for the text which can be displayed at the center of the graph
```

<a id="sym-162688"></a>

## SReferenceViewer::OnAddressBarTextChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 125 · prototype

```
void SReferenceViewer::OnAddressBarTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-0163.md#sym-162519)

Комментарий исходника

```
Called when the path is being edited
```

<a id="sym-162689"></a>

## SReferenceViewer::OnAddressBarTextCommitted

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 128 · prototype

```
void SReferenceViewer::OnAddressBarTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0163.md#sym-162518)

Комментарий исходника

```
Sets the new path for the viewer
```

<a id="sym-162690"></a>

## SReferenceViewer::OnApplyHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 130 · prototype

```
void SReferenceViewer::OnApplyHistoryData(const FReferenceViewerHistoryData & History)
```

[Разбор связанной реализации](symbols-0163.md#sym-162520)

<a id="sym-162691"></a>

## SReferenceViewer::OnUpdateHistoryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 132 · prototype

```
void SReferenceViewer::OnUpdateHistoryData(FReferenceViewerHistoryData & HistoryData) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162521)

<a id="sym-162692"></a>

## SReferenceViewer::OnUpdateFilterBar

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 134 · prototype

```
void SReferenceViewer::OnUpdateFilterBar()
```

[Разбор связанной реализации](symbols-0163.md#sym-162522)

<a id="sym-162693"></a>

## SReferenceViewer::OnSearchDepthEnabledChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 136 · prototype

```
void SReferenceViewer::OnSearchDepthEnabledChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0163.md#sym-162523)

<a id="sym-162694"></a>

## SReferenceViewer::IsSearchDepthEnabledChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 137 · prototype

```
ECheckBoxState SReferenceViewer::IsSearchDepthEnabledChecked() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162524)

<a id="sym-162695"></a>

## SReferenceViewer::GetSearchReferencerDepthCount

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 139 · prototype

```
int32 SReferenceViewer::GetSearchReferencerDepthCount() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162526)

<a id="sym-162696"></a>

## SReferenceViewer::GetSearchDependencyDepthCount

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 140 · prototype

```
int32 SReferenceViewer::GetSearchDependencyDepthCount() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162525)

<a id="sym-162697"></a>

## SReferenceViewer::OnSearchReferencerDepthCommitted

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 142 · prototype

```
void SReferenceViewer::OnSearchReferencerDepthCommitted(int32 NewValue)
```

[Разбор связанной реализации](symbols-0163.md#sym-162528)

<a id="sym-162698"></a>

## SReferenceViewer::OnSearchDependencyDepthCommitted

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 143 · prototype

```
void SReferenceViewer::OnSearchDependencyDepthCommitted(int32 NewValue)
```

[Разбор связанной реализации](symbols-0163.md#sym-162527)

<a id="sym-162699"></a>

## SReferenceViewer::OnEnableCollectionFilterChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 145 · prototype

```
void SReferenceViewer::OnEnableCollectionFilterChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0163.md#sym-162529)

<a id="sym-162700"></a>

## SReferenceViewer::IsEnableCollectionFilterChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 146 · prototype

```
ECheckBoxState SReferenceViewer::IsEnableCollectionFilterChecked() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162530)

<a id="sym-162701"></a>

## SReferenceViewer::CollectionFilterAddMenuEntry

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 147 · prototype

```
void SReferenceViewer::CollectionFilterAddMenuEntry(FMenuBuilder & MenuBuilder,const TSharedPtr<ICollectionContainer> & CollectionContainer,const FName & CollectionName)
```

[Разбор связанной реализации](symbols-0163.md#sym-162532)

<a id="sym-162702"></a>

## SReferenceViewer::BuildCollectionFilterMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 148 · prototype

```
TSharedRef<SWidget> SReferenceViewer::BuildCollectionFilterMenu()
```

[Разбор связанной реализации](symbols-0163.md#sym-162535)

<a id="sym-162703"></a>

## SReferenceViewer::GetCollectionComboButtonText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 149 · prototype

```
FText SReferenceViewer::GetCollectionComboButtonText() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162531)

<a id="sym-162704"></a>

## SReferenceViewer::OnEnablePluginFilterChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 151 · prototype

```
void SReferenceViewer::OnEnablePluginFilterChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0163.md#sym-162538)

<a id="sym-162705"></a>

## SReferenceViewer::IsEnablePluginFilterChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 152 · prototype

```
ECheckBoxState SReferenceViewer::IsEnablePluginFilterChecked() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162539)

<a id="sym-162706"></a>

## SReferenceViewer::PluginFilterAddMenuEntry

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 153 · prototype

```
void SReferenceViewer::PluginFilterAddMenuEntry(FMenuBuilder & MenuBuilder,const FName & PluginName,const FText & Label,const FText & ToolTip)
```

[Разбор связанной реализации](symbols-0163.md#sym-162540)

<a id="sym-162707"></a>

## SReferenceViewer::BuildPluginFilterMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 154 · prototype

```
TSharedRef<SWidget> SReferenceViewer::BuildPluginFilterMenu()
```

[Разбор связанной реализации](symbols-0163.md#sym-162544)

<a id="sym-162708"></a>

## SReferenceViewer::GetPluginComboButtonText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 155 · prototype

```
FText SReferenceViewer::GetPluginComboButtonText() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162549)

<a id="sym-162709"></a>

## SReferenceViewer::OnShowSoftReferencesChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 157 · prototype

```
void SReferenceViewer::OnShowSoftReferencesChanged()
```

[Разбор связанной реализации](symbols-0163.md#sym-162550)

<a id="sym-162710"></a>

## SReferenceViewer::IsShowSoftReferencesChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 158 · prototype

```
bool SReferenceViewer::IsShowSoftReferencesChecked() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162551)

<a id="sym-162711"></a>

## SReferenceViewer::OnShowHardReferencesChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 159 · prototype

```
void SReferenceViewer::OnShowHardReferencesChanged()
```

[Разбор связанной реализации](symbols-0163.md#sym-162552)

<a id="sym-162712"></a>

## SReferenceViewer::IsShowHardReferencesChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 160 · prototype

```
bool SReferenceViewer::IsShowHardReferencesChecked() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162553)

<a id="sym-162713"></a>

## SReferenceViewer::OnEditorOnlyReferenceFilterTypeChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 161 · prototype

```
void SReferenceViewer::OnEditorOnlyReferenceFilterTypeChanged(EEditorOnlyReferenceFilterType Value)
```

[Разбор связанной реализации](symbols-0163.md#sym-162564)

<a id="sym-162714"></a>

## SReferenceViewer::GetEditorOnlyReferenceFilterType

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 162 · prototype

```
EEditorOnlyReferenceFilterType SReferenceViewer::GetEditorOnlyReferenceFilterType() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162565)

<a id="sym-162715"></a>

## SReferenceViewer::OnShowFilteredPackagesOnlyChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 164 · prototype

```
void SReferenceViewer::OnShowFilteredPackagesOnlyChanged()
```

[Разбор связанной реализации](symbols-0163.md#sym-162554)

<a id="sym-162716"></a>

## SReferenceViewer::IsShowFilteredPackagesOnlyChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 165 · prototype

```
bool SReferenceViewer::IsShowFilteredPackagesOnlyChecked() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162555)

<a id="sym-162717"></a>

## SReferenceViewer::UpdateIsPassingSearchFilterCallback

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 166 · prototype

```
void SReferenceViewer::UpdateIsPassingSearchFilterCallback()
```

[Разбор связанной реализации](symbols-0163.md#sym-162556)

<a id="sym-162718"></a>

## SReferenceViewer::OnCompactModeChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 168 · prototype

```
void SReferenceViewer::OnCompactModeChanged()
```

[Разбор связанной реализации](symbols-0163.md#sym-162558)

<a id="sym-162719"></a>

## SReferenceViewer::IsCompactModeChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 169 · prototype

```
bool SReferenceViewer::IsCompactModeChecked() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162559)

<a id="sym-162720"></a>

## SReferenceViewer::OnShowExternalReferencersChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 171 · prototype

```
void SReferenceViewer::OnShowExternalReferencersChanged()
```

[Разбор связанной реализации](symbols-0163.md#sym-162560)

<a id="sym-162721"></a>

## SReferenceViewer::IsShowExternalReferencersChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 172 · prototype

```
bool SReferenceViewer::IsShowExternalReferencersChecked() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162561)

<a id="sym-162722"></a>

## SReferenceViewer::OnShowDuplicatesChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 174 · prototype

```
void SReferenceViewer::OnShowDuplicatesChanged()
```

[Разбор связанной реализации](symbols-0163.md#sym-162562)

<a id="sym-162723"></a>

## SReferenceViewer::IsShowDuplicatesChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 175 · prototype

```
bool SReferenceViewer::IsShowDuplicatesChecked() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162563)

<a id="sym-162724"></a>

## SReferenceViewer::GetManagementReferencesVisibility

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 177 · prototype

```
bool SReferenceViewer::GetManagementReferencesVisibility() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162566)

<a id="sym-162725"></a>

## SReferenceViewer::OnShowManagementReferencesChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 178 · prototype

```
void SReferenceViewer::OnShowManagementReferencesChanged()
```

[Разбор связанной реализации](symbols-0163.md#sym-162567)

<a id="sym-162726"></a>

## SReferenceViewer::IsShowManagementReferencesChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 179 · prototype

```
bool SReferenceViewer::IsShowManagementReferencesChecked() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162568)

<a id="sym-162727"></a>

## SReferenceViewer::OnShowSearchableNamesChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 180 · prototype

```
void SReferenceViewer::OnShowSearchableNamesChanged()
```

[Разбор связанной реализации](symbols-0163.md#sym-162569)

<a id="sym-162728"></a>

## SReferenceViewer::IsShowSearchableNamesChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 181 · prototype

```
bool SReferenceViewer::IsShowSearchableNamesChecked() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162570)

<a id="sym-162729"></a>

## SReferenceViewer::OnShowCodePackagesChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 182 · prototype

```
void SReferenceViewer::OnShowCodePackagesChanged()
```

[Разбор связанной реализации](symbols-0163.md#sym-162571)

<a id="sym-162730"></a>

## SReferenceViewer::IsShowCodePackagesChecked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 183 · prototype

```
bool SReferenceViewer::IsShowCodePackagesChecked() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162572)

<a id="sym-162731"></a>

## SReferenceViewer::GetSearchBreadthCount

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 185 · prototype

```
int32 SReferenceViewer::GetSearchBreadthCount() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162573)

<a id="sym-162732"></a>

## SReferenceViewer::SetSearchBreadthCount

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 186 · prototype

```
void SReferenceViewer::SetSearchBreadthCount(int32 InBreadthValue)
```

[Разбор связанной реализации](symbols-0163.md#sym-162574)

<a id="sym-162733"></a>

## SReferenceViewer::OnSearchBreadthChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 187 · prototype

```
void SReferenceViewer::OnSearchBreadthChanged(int32 InBreadthValue)
```

[Разбор связанной реализации](symbols-0163.md#sym-162575)

<a id="sym-162734"></a>

## SReferenceViewer::OnSearchBreadthCommited

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 188 · prototype

```
void SReferenceViewer::OnSearchBreadthCommited(int32 InBreadthValue,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0163.md#sym-162576)

<a id="sym-162735"></a>

## SReferenceViewer::GetShowMenuContent

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 190 · prototype

```
TSharedRef<SWidget> SReferenceViewer::GetShowMenuContent()
```

[Разбор связанной реализации](symbols-0163.md#sym-162649)

<a id="sym-162736"></a>

## SReferenceViewer::RegisterActions

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 192 · prototype

```
void SReferenceViewer::RegisterActions()
```

[Разбор связанной реализации](symbols-0163.md#sym-162577)

<a id="sym-162737"></a>

## SReferenceViewer::ShowSelectionInContentBrowser

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 193 · prototype

```
void SReferenceViewer::ShowSelectionInContentBrowser()
```

[Разбор связанной реализации](symbols-0163.md#sym-162615)

<a id="sym-162738"></a>

## SReferenceViewer::OpenSelectedInAssetEditor

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 194 · prototype

```
void SReferenceViewer::OpenSelectedInAssetEditor()
```

[Разбор связанной реализации](symbols-0163.md#sym-162616)

<a id="sym-162739"></a>

## SReferenceViewer::ReCenterGraph

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 195 · prototype

```
void SReferenceViewer::ReCenterGraph()
```

[Разбор связанной реализации](symbols-0163.md#sym-162617)

<a id="sym-162740"></a>

## SReferenceViewer::CopyReferencedObjects

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 196 · prototype

```
void SReferenceViewer::CopyReferencedObjects()
```

[Разбор связанной реализации](symbols-0163.md#sym-162620)

<a id="sym-162741"></a>

## SReferenceViewer::CopyReferencingObjects

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 197 · prototype

```
void SReferenceViewer::CopyReferencingObjects()
```

[Разбор связанной реализации](symbols-0163.md#sym-162621)

<a id="sym-162742"></a>

## SReferenceViewer::ShowReferencedObjects

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 198 · prototype

```
void SReferenceViewer::ShowReferencedObjects()
```

[Разбор связанной реализации](symbols-0163.md#sym-162622)

<a id="sym-162743"></a>

## SReferenceViewer::ShowReferencingObjects

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 199 · prototype

```
void SReferenceViewer::ShowReferencingObjects()
```

[Разбор связанной реализации](symbols-0163.md#sym-162623)

<a id="sym-162744"></a>

## SReferenceViewer::CanMakeCollectionWithReferencersOrDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 200 · prototype

```
bool SReferenceViewer::CanMakeCollectionWithReferencersOrDependencies(ECollectionShareType::Type ShareType) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162624)

<a id="sym-162745"></a>

## SReferenceViewer::MakeCollectionWithReferencersOrDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 201 · prototype

```
void SReferenceViewer::MakeCollectionWithReferencersOrDependencies(ECollectionShareType::Type ShareType,bool bReferencers)
```

[Разбор связанной реализации](symbols-0163.md#sym-162625)

<a id="sym-162746"></a>

## SReferenceViewer::ShowReferenceTree

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 202 · prototype

```
void SReferenceViewer::ShowReferenceTree()
```

[Разбор связанной реализации](symbols-0163.md#sym-162628)

<a id="sym-162747"></a>

## SReferenceViewer::ViewSizeMap

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 203 · prototype

```
void SReferenceViewer::ViewSizeMap()
```

[Разбор связанной реализации](symbols-0163.md#sym-162629)

<a id="sym-162748"></a>

## SReferenceViewer::ViewAssetAudit

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 204 · prototype

```
void SReferenceViewer::ViewAssetAudit()
```

[Разбор связанной реализации](symbols-0163.md#sym-162630)

<a id="sym-162749"></a>

## SReferenceViewer::ZoomToFit

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 205 · prototype

```
void SReferenceViewer::ZoomToFit()
```

[Разбор связанной реализации](symbols-0163.md#sym-162641)

<a id="sym-162750"></a>

## SReferenceViewer::CanZoomToFit

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 206 · prototype

```
bool SReferenceViewer::CanZoomToFit() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162642)

<a id="sym-162751"></a>

## SReferenceViewer::OnFind

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 207 · prototype

```
void SReferenceViewer::OnFind()
```

[Разбор связанной реализации](symbols-0163.md#sym-162643)

<a id="sym-162752"></a>

## SReferenceViewer::ResolveReferencingProperties

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 208 · prototype

```
void SReferenceViewer::ResolveReferencingProperties() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162644)

<a id="sym-162753"></a>

## SReferenceViewer::CanResolveReferencingProperties

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 209 · prototype

```
bool SReferenceViewer::CanResolveReferencingProperties() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162646)

<a id="sym-162754"></a>

## SReferenceViewer::GenerateFindPathAssetPickerMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 212 · prototype

```
TSharedRef<SWidget> SReferenceViewer::GenerateFindPathAssetPickerMenu()
```

[Разбор связанной реализации](symbols-0163.md#sym-162654)

Комментарий исходника

```
Find Path
```

<a id="sym-162755"></a>

## SReferenceViewer::OnFindPathAssetSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 213 · prototype

```
void SReferenceViewer::OnFindPathAssetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0163.md#sym-162655)

<a id="sym-162756"></a>

## SReferenceViewer::OnFindPathAssetEnterPressed

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 214 · prototype

```
void SReferenceViewer::OnFindPathAssetEnterPressed(const TArray<FAssetData> & AssetData)
```

[Разбор связанной реализации](symbols-0163.md#sym-162656)

<a id="sym-162757"></a>

## SReferenceViewer::HandleOnSearchTextChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 219 · prototype

```
void SReferenceViewer::HandleOnSearchTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0163.md#sym-162647)

Комментарий исходника

```
Handlers for searching
```

<a id="sym-162758"></a>

## SReferenceViewer::HandleOnSearchTextCommitted

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 220 · prototype

```
void SReferenceViewer::HandleOnSearchTextCommitted(const FText & SearchText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0163.md#sym-162648)

<a id="sym-162759"></a>

## SReferenceViewer::ReCenterGraphOnNodes

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 222 · prototype

```
void SReferenceViewer::ReCenterGraphOnNodes(const TSet<UObject * > & Nodes)
```

[Разбор связанной реализации](symbols-0163.md#sym-162631)

<a id="sym-162760"></a>

## SReferenceViewer::GetObjectsList

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 230 · prototype

```
FString SReferenceViewer::GetObjectsList(EObjectsListType ObjectsListType) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162618)

<a id="sym-162761"></a>

## SReferenceViewer::GetObjectFromSingleSelectedNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 232 · prototype

```
UObject * SReferenceViewer::GetObjectFromSingleSelectedNode() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162632)

<a id="sym-162762"></a>

## SReferenceViewer::GetPackageNamesFromSelectedNodes

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 233 · prototype

```
void SReferenceViewer::GetPackageNamesFromSelectedNodes(TSet<FName> & OutNames) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162633)

<a id="sym-162763"></a>

## SReferenceViewer::HasExactlyOneNodeSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 234 · prototype

```
bool SReferenceViewer::HasExactlyOneNodeSelected() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162634)

<a id="sym-162764"></a>

## SReferenceViewer::HasExactlyOnePackageNodeSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 235 · prototype

```
bool SReferenceViewer::HasExactlyOnePackageNodeSelected() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162635)

<a id="sym-162765"></a>

## SReferenceViewer::HasAtLeastOnePackageNodeSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 236 · prototype

```
bool SReferenceViewer::HasAtLeastOnePackageNodeSelected() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162636)

<a id="sym-162766"></a>

## SReferenceViewer::HasAtLeastOneRealNodeSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 237 · prototype

```
bool SReferenceViewer::HasAtLeastOneRealNodeSelected() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162637)

<a id="sym-162767"></a>

## SReferenceViewer::OnAssetRegistryChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 239 · prototype

```
void SReferenceViewer::OnAssetRegistryChanged(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0163.md#sym-162638)

<a id="sym-162768"></a>

## SReferenceViewer::OnInitialAssetRegistrySearchComplete

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 240 · prototype

```
void SReferenceViewer::OnInitialAssetRegistrySearchComplete()
```

[Разбор связанной реализации](symbols-0163.md#sym-162639)

<a id="sym-162769"></a>

## SReferenceViewer::OnPluginEdited

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 241 · prototype

```
void SReferenceViewer::OnPluginEdited(IPlugin & InPlugin)
```

[Разбор связанной реализации](symbols-0163.md#sym-162640)

<a id="sym-162770"></a>

## SReferenceViewer::TriggerZoomToFit

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 243 · prototype

```
EActiveTimerReturnType SReferenceViewer::TriggerZoomToFit(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0163.md#sym-162495)

<a id="sym-162771"></a>

## SReferenceViewer::MakeToolBar

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 246 · prototype

```
TSharedRef<SWidget> SReferenceViewer::MakeToolBar()
```

[Разбор связанной реализации](symbols-0163.md#sym-162650)

<a id="sym-162772"></a>

## ENUM_CLASS_FLAGS

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 335 · prototype

```
ENUM_CLASS_FLAGS(EDependencyPinCategory)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-162773"></a>

## ParseDependencyPinCategory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 337 · prototype

```
EDependencyPinCategory ParseDependencyPinCategory(FName PinCategory)
```

[Разбор связанной реализации](symbols-0163.md#sym-162385)

<a id="sym-162774"></a>

## GetColor

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 338 · prototype

```
FLinearColor GetColor(EDependencyPinCategory Category)
```

[Разбор связанной реализации](symbols-0163.md#sym-162387)

<a id="sym-162775"></a>

## GetName

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewer.h, строка 339 · prototype

```
FName GetName(EDependencyPinCategory Category)
```

[Разбор связанной реализации](symbols-0163.md#sym-162386)

<a id="sym-162776"></a>

## SReferenceViewerFilterBar::Construct

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewerFilterBar.cpp, строка 10 · function

```
void SReferenceViewerFilterBar::Construct(const FArguments & InArgs)
```

AST · строки 10–17

```
12 Вызывает SFilterBar::Construct(InArgs)
14 Объявляет — TSharedPtr<FFilterCategory> DefaultCategory = MakeShareable( new FFilterCategory(LOCTEXT("ReferenceViewerFiltersCategory", "Other Filters"), LOCTEXT("ReferenceViewerFiltersCategoryTooltip", "Filter nodes by all filters in this category.")) );
16 Вызывает AddFilter(MakeShareable(new FReferenceViewerFilter_ShowCheckedOut(DefaultCategory)))
```

<a id="sym-162777"></a>

## SReferenceViewerFilterBar::SaveSettings

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewerFilterBar.cpp, строка 19 · function

```
void SReferenceViewerFilterBar::SaveSettings()
```

AST · строки 19–42

```
21 Если (UReferenceViewerSettings* Settings = GetMutableDefault<UReferenceViewerSettings>())
24   Если (!Settings->AutoUpdateFilters())
26     Объявляет — TArray<FilterState> SaveFilters;
27     Перебор — for (const TSharedRef<SAssetFilter>& CurrentAssetFilter : AssetFilters)
29       Объявляет — FTopLevelAssetPath AssetFilterPath = CurrentAssetFilter->GetCustomClassFilterData()->GetClassPathName();
30       Вызывает SaveFilters.Add(FilterState(AssetFilterPath, CurrentAssetFilter->IsEnabled()))
32     Вызывает Settings->SetUserFilters(SaveFilters)
34     Объявляет — TMap<FString, bool> CustomFilters;
35     Перебор — for (const TSharedRef<SFilter>& ActiveFilter : Filters)
37       Вызывает CustomFilters.Add(ActiveFilter->GetFilterName(), ActiveFilter->IsEnabled())
39     Вызывает Settings->SetCustomFilters(CustomFilters)
```

<a id="sym-162778"></a>

## SReferenceViewerFilterBar::LoadSettings

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewerFilterBar.cpp, строка 44 · function

```
void SReferenceViewerFilterBar::LoadSettings()
```

AST · строки 44–81

```
46 Если (UReferenceViewerSettings* Settings = GetMutableDefault<UReferenceViewerSettings>())
49   Если (!Settings->AutoUpdateFilters())
51     Объявляет — TArray<FilterState> SavedFilters = Settings->GetUserFilters();
52     Вызывает RemoveAllFilters()
53     Перебор — for (FilterState& State : SavedFilters)
55       Если (DoesAssetTypeFilterExist(State.FilterPath))
57         Вызывает SetAssetTypeFilterCheckState(State.FilterPath, ECheckBoxState::Checked)
58         Вызывает ToggleAssetTypeFilterEnabled(State.FilterPath, State.bIsEnabled)
62     Объявляет — const TMap<FString, bool>& CustomFilters = Settings->GetCustomFilters();
63     Перебор — for (const TPair<FString, bool>& FilterElem : CustomFilters)
65       Объявляет — TSharedRef<FFilterBase<FReferenceNodeInfo&>>* FilterRefPtr = AllFrontendFilters.FindByPredicate( [FilterName = FilterElem.Key](const TSharedRef<FFilterBase<FReferenceNodeInfo&>>& InFilter) { return InFilter->GetName().Equals(FilterName); } );
72       Если (FilterRefPtr)
74         Объявляет — TSharedRef<FFilterBase<FReferenceNodeInfo&>> FilterRef = *FilterRefPtr;
75         Вызывает AddFilterToBar(FilterRef)
76         Вызывает FilterRef->SetActive(FilterElem.Value)
```

<a id="sym-162779"></a>

## SReferenceViewerFilterBar::LoadSettings::__anon57d15de80102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewerFilterBar.cpp, строка 67 · function

```
SReferenceViewerFilterBar::LoadSettings::__anon57d15de80102(const TSharedRef<FFilterBase<FReferenceNodeInfo&>>& InFilter)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [FilterName = FilterElem.Key]
68 Возвращает InFilter->GetName().Equals(FilterName)
```

<a id="sym-162780"></a>

## SReferenceViewerFilterBar::Construct

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewerFilterBar.h, строка 15 · prototype

```
void SReferenceViewerFilterBar::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0163.md#sym-162776)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-162781"></a>

## SReferenceViewerFilterBar::SaveSettings

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewerFilterBar.h, строка 18 · prototype

```
void SReferenceViewerFilterBar::SaveSettings()
```

[Разбор связанной реализации](symbols-0163.md#sym-162777)

Комментарий исходника

```
Saves any settings to config that should be persistent between editor sessions
```

<a id="sym-162782"></a>

## SReferenceViewerFilterBar::LoadSettings

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferenceViewerFilterBar.h, строка 21 · prototype

```
void SReferenceViewerFilterBar::LoadSettings()
```

[Разбор связанной реализации](symbols-0163.md#sym-162778)

Комментарий исходника

```
Loads any settings to config that should be persistent between editor sessions
```

<a id="sym-162783"></a>

## UE::ReferenceViewer::Private::GetInvalidReferenceDescription

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 19 · function

```
FText UE::ReferenceViewer::Private::GetInvalidReferenceDescription()
```

Возвращает результат LOCTEXT с аргументами "ReferenceNameInvalidTooltip", "Invalid reference description". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("ReferenceNameInvalidTooltip", "Invalid reference description")
```

<a id="sym-162784"></a>

## SReferencedPropertyNode::SLATE_BEGIN_ARGS

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 31 · function

```
SReferencedPropertyNode::SLATE_BEGIN_ARGS(SReferencedPropertyNode)
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-162785"></a>

## SReferencedPropertyNode::SLATE_END_ARGS

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 35 · prototype

```
SReferencedPropertyNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-162786"></a>

## SReferencedPropertyNode::GetPropertyDisplayName

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 39 · prototype

```
FText SReferencedPropertyNode::GetPropertyDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-162787"></a>

## SReferencedPropertyNode::GetTooltipText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 40 · prototype

```
FText SReferencedPropertyNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162801)

<a id="sym-162788"></a>

## SReferencedPropertyNode::GetIndirectReferenceTooltipText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 41 · prototype

```
FText SReferencedPropertyNode::GetIndirectReferenceTooltipText() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162802)

<a id="sym-162789"></a>

## SReferencedPropertyNode::GetIconBrush

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 42 · prototype

```
const FSlateBrush * SReferencedPropertyNode::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162803)

<a id="sym-162790"></a>

## SReferencedPropertyNode::GetIndirectReferenceIconBrush

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 43 · prototype

```
const FSlateBrush * SReferencedPropertyNode::GetIndirectReferenceIconBrush() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162804)

<a id="sym-162791"></a>

## SReferencedPropertyNode::GetIndirectReferenceVisibility

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 44 · prototype

```
EVisibility SReferencedPropertyNode::GetIndirectReferenceVisibility() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162805)

<a id="sym-162792"></a>

## SReferencedPropertiesNode::Construct

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 49 · function

```
void SReferencedPropertiesNode::Construct(const FArguments & InArgs,UEdGraphNode_ReferencedProperties * InReferencedPropertiesNode)
```

AST · строки 49–59

```
51 Записывает в GraphNode значение InReferencedPropertiesNode
53 Если (InReferencedPropertiesNode)
55   Вызывает InReferencedPropertiesNode->OnPropertiesDescriptionUpdated().AddRaw(this, &SReferencedPropertiesNode::UpdateGraphNode)
58 Вызывает UpdateGraphNode()
```

<a id="sym-162793"></a>

## SReferencedPropertiesNode::~SReferencedPropertiesNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 61 · function

```
SReferencedPropertiesNode::~SReferencedPropertiesNode()
```

AST · строки 61–67

```
63 Если (UEdGraphNode_ReferencedProperties* ReferencedProperties = Cast<UEdGraphNode_ReferencedProperties>(GraphNode))
65   Вызывает ReferencedProperties->OnPropertiesDescriptionUpdated().RemoveAll(this)
```

<a id="sym-162794"></a>

## SReferencedPropertiesNode::UpdateGraphNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 69 · function

```
void SReferencedPropertiesNode::UpdateGraphNode()
```

AST · строки 69–180

```
72 Вызывает InputPins.Empty()
73 Вызывает OutputPins.Empty()
76 Вызывает RightNodeBox.Reset()
77 Вызывает LeftNodeBox.Reset()
79 Объявляет — TSharedPtr<SWidget> MainWidget;
81 Если (const UEdGraphNode_ReferencedProperties* ReferencedProperties = Cast<UEdGraphNode_ReferencedProperties>(GraphNode))
83   Записывает в ReferencingPropertiesSource значение ReferencedProperties->GetReferencedPropertiesDescription()
85   Записывает в PropertiesTreeView значение SNew(SListView<FReferencingPropertyDescriptionPtr>) .ConsumeMouseWheel(EConsumeMouseWheel::Always) .OnGenerateRow(this, &SReferencedPropertiesNode::OnGenerateRow) .SelectionMode(ESelectionMode::None) .ListViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("SimpleListView")) .Orientation(Orient_Vertical) .ListItemsSource(&ReferencingPropertiesSource)
93   Если (!ReferencingPropertiesSource.IsEmpty())
95     Записывает в MainWidget значение PropertiesTreeView
96     Вызывает PropertiesTreeView->RequestListRefresh()
98   Иначе
100     Записывает в MainWidget значение SNew(STextBlock) .TextStyle(FReferenceViewerStyle::Get(), "Graph.ReferencedPropertiesText") .Text(LOCTEXT("ReferencingPropertyDataUnavailable", "Impossible to retrieve at this time."))
106 Иначе
108   Записывает в MainWidget значение SNullWidget::NullWidget
111 Объявляет — const FButtonStyle* CloseButtonStyle = &FReferenceViewerStyle::Get().GetWidgetStyle<FButtonStyle>(TEXT("Graph.ReferencedPropertiesCloseButton"));
115 Операция — GetOrAddSlot(ENodeZone::Center) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .ToolTipText(this, &SReferencedPropertiesNode::GetTooltipText) .ColorAndOpacity(FLinearColor::White) .BorderImage(FReferenceViewerStyle::Get().GetBrush("Graph.Node.BodyBackground")) .Padding(0.0f) [ SNew(SBorder) .BorderImage(FReferenceViewerStyle::Get().GetBrush("Graph.Node.BodyBorder")) .BorderBackgroundColor(FLinearColor(0.5f, 0.5f, 0.5f, 0.4f)) .Padding(0.0f) [ SNew(SBorder) .BorderImage(FReferenceViewerStyle::Get().GetBrush("Graph.Node.Body")) .Padding(0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Padding(4.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .Padding(4.0, 2.0f, 0.0f, 0.0f) [ SNew(STextBlock) .TextStyle(&FReferenceViewerStyle::Get(), TEXT("Graph.Node.NodeTitleExtraLines")) .Text(LOCTEXT("ReferencingPropertiesLabel", "Referencing Properties")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SButton) .ContentPadding(1.0f) .ButtonStyle(CloseButtonStyle) .OnClicked(this, &SReferencedPropertiesNode::CloseNode) [ SNew(SSpacer) .Size(CloseButtonStyle->Normal.ImageSize) ] ] ] ] + SVerticalBox::Slot() [ SNew(SBox) .MaxDesiredHeight(200.0f) .MinDesiredWidth(200.0f) .Padding(2.0f) [ MainWidget.ToSharedRef() ] ] ] ] ] ]
```

<a id="sym-162795"></a>

## SReferencedPropertiesNode::Tick

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 182 · function

```
void SReferencedPropertiesNode::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 182–191

```
184 Вызывает SGraphNode::Tick(InAllottedGeometry, InCurrentTime, InDeltaTime)
186 Если (UEdGraphNode_ReferencedProperties* ReferencedProperties = Cast<UEdGraphNode_ReferencedProperties>(GraphNode))
188   Объявляет — const FVector2f& Size = InAllottedGeometry.GetLocalSize();
189   Вызывает ReferencedProperties->RefreshLocation(Size)
```

<a id="sym-162796"></a>

## SReferencedPropertiesNode::OnGenerateRow

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 193 · function

```
TSharedRef<ITableRow> SReferencedPropertiesNode::OnGenerateRow(FReferencingPropertyDescriptionPtr ReferencingPropertyDescription,const TSharedRef<STableViewBase> & TableViewBase) const
```

Возвращает результат SNew с аргументами SReferencedPropertyNode, ReferencingPropertyDescription, TableViewBase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–198

```
197 Возвращает SNew(SReferencedPropertyNode, ReferencingPropertyDescription, TableViewBase)
```

<a id="sym-162797"></a>

## SReferencedPropertiesNode::CloseNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 200 · function

```
FReply SReferencedPropertiesNode::CloseNode() const
```

AST · строки 200–211

```
202 Если (UEdGraphNode_ReferencedProperties* ReferencedPropertiesNode = Cast<UEdGraphNode_ReferencedProperties>(GraphNode))
204   Если (UEdGraph_ReferenceViewer* Graph = Cast<UEdGraph_ReferenceViewer>(GraphNode->GetGraph()))
206     Вызывает Graph->CloseReferencedPropertiesNode(ReferencedPropertiesNode)
210 Возвращает FReply::Handled()
```

<a id="sym-162798"></a>

## SReferencedPropertiesNode::GetTooltipText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 213 · function

```
FText SReferencedPropertiesNode::GetTooltipText() const
```

AST · строки 213–231

```
215 Если (UEdGraphNode_ReferencedProperties* ReferencedPropertiesNode = Cast<UEdGraphNode_ReferencedProperties>(GraphNode))
217   Объявляет — TObjectPtr<UEdGraphNode_Reference> ReferencedNode = ReferencedPropertiesNode->GetReferencedNode();
218   Объявляет — TObjectPtr<UEdGraphNode_Reference> ReferencingNode = ReferencedPropertiesNode->GetReferencingNode();
220   Если (ReferencedNode && ReferencingNode)
222     Объявляет — FFormatNamedArguments Arguments;
223     Вызывает Arguments.Add(TEXT("0"), FText::FromName(ReferencingNode->GetAssetData().AssetName))
224     Вызывает Arguments.Add(TEXT("1"), FText::FromName(ReferencedNode->GetAssetData().AssetName))
226     Возвращает FText::Format(LOCTEXT("ReferencingPropertiesNodeTooltip", "{0} properties referencing {1}"), Arguments)
230 Возвращает FText()
```

<a id="sym-162799"></a>

## SReferencedPropertyNode::Construct

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 235 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SReferencedPropertyNode::Construct(const FArguments & InArgs,const FReferencingPropertyDescriptionPtr & InReferencingPropertyDescription,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 235–285

```
237 Объявляет — STableRow::FArguments Args = STableRow::FArguments();
238 Вызывает Args.Style(&FReferenceViewerStyle::Get().GetWidgetStyle<FTableRowStyle>(TEXT("Graph.ReferencedPropertiesTableRow")))
240 Вызывает STableRow<FReferencingPropertyDescriptionPtr>::Construct(Args, InOwnerTableView)
241 Записывает в PropertyDescription значение InReferencingPropertyDescription
244 Операция — ChildSlot .Padding(FMargin(6.0f, 4.0f, 6.0f, 4.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) .AutoWidth() [ SNew(SImage) .Image(GetIconBrush()) .DesiredSizeOverride(FVector2D(16.0f, 16.0f)) ] + SHorizontalBox::Slot() .FillWidth(1.0) .VAlign(VAlign_Center) [ SNew(SBox) .ToolTipText_Raw(this, &SReferencedPropertyNode::GetTooltipText) [ SNew(STextBlock) .TextStyle(FReferenceViewerStyle::Get(), "Graph.ReferencedPropertiesText") .Text(this, &SReferencedPropertyNode::GetPropertyDisplayName) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.f, 0.f, 0.f, 0.f)) [ SNew(SBox) .ToolTipText(this, &SReferencedPropertyNode::GetIndirectReferenceTooltipText) .Visibility(this, &SReferencedPropertyNode::GetIndirectReferenceVisibility) [ SNew(SImage) .Image(GetIndirectReferenceIconBrush()) .DesiredSizeOverride(FVector2D(10.0f, 10.0f)) ] ] ]
```

<a id="sym-162800"></a>

## SReferencedPropertyNode::GetPropertyDisplayName

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 289 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SReferencedPropertyNode::GetPropertyDisplayName() const
```

AST · строки 289–297

```
291 Если (TSharedPtr<FReferencingPropertyDescription> PropertyDescriptionPinned = PropertyDescription.Pin())
293   Возвращает FText::FromString(PropertyDescriptionPinned->GetName())
296 Возвращает FText()
```

<a id="sym-162801"></a>

## SReferencedPropertyNode::GetTooltipText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 299 · function

```
FText SReferencedPropertyNode::GetTooltipText() const
```

AST · строки 299–311

```
301 Если (TSharedPtr<FReferencingPropertyDescription> PropertyDescriptionPinned = PropertyDescription.Pin())
303   Объявляет — FFormatNamedArguments Arguments;
304   Вызывает Arguments.Add(TEXT("0"), FText::FromString(PropertyDescriptionPinned->GetReferencedNodeName()))
305   Вызывает Arguments.Add(TEXT("1"), FText::FromString(PropertyDescriptionPinned->GetTypeAsString()))
307   Возвращает FText::Format(LOCTEXT("ReferenceNameTooltip", "Reference to {0} used as {1}"), Arguments)
310 Возвращает UE::ReferenceViewer::Private::GetInvalidReferenceDescription()
```

<a id="sym-162802"></a>

## SReferencedPropertyNode::GetIndirectReferenceTooltipText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 313 · function

```
FText SReferencedPropertyNode::GetIndirectReferenceTooltipText() const
```

AST · строки 313–325

```
315 Если (TSharedPtr<FReferencingPropertyDescription> PropertyDescriptionPinned = PropertyDescription.Pin())
317   Объявляет — FFormatNamedArguments Arguments;
318   Вызывает Arguments.Add(TEXT("0"), FText::FromString(PropertyDescriptionPinned->GetName()))
319   Вызывает Arguments.Add(TEXT("1"), FText::FromString(PropertyDescriptionPinned->GetReferencedNodeName()))
321   Возвращает FText::Format(LOCTEXT("IndirectReferenceTooltip", "Indirect reference: {0} is referencing {1}"), Arguments)
324 Возвращает UE::ReferenceViewer::Private::GetInvalidReferenceDescription()
```

<a id="sym-162803"></a>

## SReferencedPropertyNode::GetIconBrush

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 327 · function

```
const FSlateBrush * SReferencedPropertyNode::GetIconBrush() const
```

AST · строки 327–353

```
329 Объявляет — const FSlateBrush* ComponentIcon = nullptr;
331 Если (TSharedPtr<FReferencingPropertyDescription> PropertyDescriptionPinned = PropertyDescription.Pin())
333   Объявляет — const UClass* Class = PropertyDescriptionPinned->GetPropertyClass();
335   Если (Class)
337     Записывает в ComponentIcon значение FSlateIconFinder::FindIconBrushForClass(Class)
339   Иначе
341     Если (PropertyDescriptionPinned->GetType() == FReferencingPropertyDescription::EAssetReferenceType::Component)
343       Записывает в ComponentIcon значение FSlateIconFinder::FindIconBrushForClass(UActorComponent::StaticClass(), TEXT("SCS.Component"))
347 Иначе
349   Записывает в ComponentIcon значение FSlateIconFinder::FindIconBrushForClass(UObject::StaticClass())
352 Возвращает ComponentIcon
```

<a id="sym-162804"></a>

## SReferencedPropertyNode::GetIndirectReferenceIconBrush

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 355 · function

```
const FSlateBrush * SReferencedPropertyNode::GetIndirectReferenceIconBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "ReferenceViewer.IndirectReference". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает FAppStyle::GetBrush("ReferenceViewer.IndirectReference")
```

<a id="sym-162805"></a>

## SReferencedPropertyNode::GetIndirectReferenceVisibility

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.cpp, строка 360 · function

```
EVisibility SReferencedPropertyNode::GetIndirectReferenceVisibility() const
```

AST · строки 360–367

```
362 Если (TSharedPtr<FReferencingPropertyDescription> PropertyDescriptionPinned = PropertyDescription.Pin())
364   Возвращает PropertyDescriptionPinned->IsIndirect() ? EVisibility::Visible : EVisibility::Collapsed
366 Возвращает EVisibility::Collapsed
```

<a id="sym-162806"></a>

## SReferencedPropertiesNode::SLATE_BEGIN_ARGS

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.h, строка 19 · function

```
SReferencedPropertiesNode::SLATE_BEGIN_ARGS(SReferencedPropertiesNode)
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-162807"></a>

## SReferencedPropertiesNode::SLATE_END_ARGS

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.h, строка 23 · prototype

```
SReferencedPropertiesNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-162808"></a>

## SReferencedPropertiesNode::~SReferencedPropertiesNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.h, строка 27 · prototype

```
SReferencedPropertiesNode::~SReferencedPropertiesNode()
```

[Разбор связанной реализации](symbols-0163.md#sym-162793)

<a id="sym-162809"></a>

## SReferencedPropertiesNode::UpdateGraphNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.h, строка 30 · prototype

```
void SReferencedPropertiesNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0163.md#sym-162794)

Комментарий исходника

```
~Begin SGraphNode
```

<a id="sym-162810"></a>

## SReferencedPropertiesNode::IsNodeEditable

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.h, строка 31 · function

```
bool SReferencedPropertiesNode::IsNodeEditable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-162811"></a>

## SReferencedPropertiesNode::CanBeSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.h, строка 35 · function

```
bool SReferencedPropertiesNode::CanBeSelected(const FVector2f & InMousePositionInNode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-162812"></a>

## SReferencedPropertiesNode::Tick

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.h, строка 39 · prototype

```
void SReferencedPropertiesNode::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0163.md#sym-162795)

Комментарий исходника

```
~Begin SWidget
```

<a id="sym-162813"></a>

## SReferencedPropertiesNode::OnGenerateRow

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.h, строка 43 · prototype

```
TSharedRef<ITableRow> SReferencedPropertiesNode::OnGenerateRow(FReferencingPropertyDescriptionPtr ReferencingPropertyDescription,const TSharedRef<STableViewBase> & TableViewBase) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162796)

<a id="sym-162814"></a>

## SReferencedPropertiesNode::CloseNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.h, строка 44 · prototype

```
FReply SReferencedPropertiesNode::CloseNode() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162797)

<a id="sym-162815"></a>

## SReferencedPropertiesNode::GetTooltipText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/ReferenceViewer/SReferencedPropertiesNode.h, строка 45 · prototype

```
FText SReferencedPropertiesNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162798)

<a id="sym-162816"></a>

## SAssetAuditBrowser::~SAssetAuditBrowser

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 38 · function

```
SAssetAuditBrowser::~SAssetAuditBrowser()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-162817"></a>

## SAssetAuditBrowser::OnGetAssetContextMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 42 · function

```
TSharedPtr<SWidget> SAssetAuditBrowser::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 42–81

```
44 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/ true, Commands);
46 Вызывает MenuBuilder.BeginSection(TEXT("Asset"), NSLOCTEXT("ReferenceViewerSchema", "AssetSectionLabel", "Asset"))
48 Вызывает MenuBuilder.AddMenuEntry(FGlobalEditorCommonCommands::Get().FindInContentBrowser)
49 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().OpenSelectedInAssetEditor)
51 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Load", "Load..."), LOCTEXT("LoadTooltip", "Loads selected assets into memory."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.OpenLevel"), FUIAction( FExecuteAction::CreateSP(this, &SAssetAuditBrowser::LoadSelectedAssets), FCanExecuteAction::CreateSP(this, &SAssetAuditBrowser::IsAnythingSelected) ) )
61 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SaveSelectedAssets", "Save..."), LOCTEXT("SaveSelectedAssets_ToolTip", "Save the selected assets."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Save"), FUIAction( FExecuteAction::CreateSP(this, &SAssetAuditBrowser::SaveSelectedAssets), FCanExecuteAction::CreateSP(this, &SAssetAuditBrowser::IsAnythingSelectedAndLoaded) ) )
71 Вызывает MenuBuilder.EndSection()
73 Вызывает MenuBuilder.BeginSection(TEXT("References"), NSLOCTEXT("ReferenceViewerSchema", "ReferencesSectionLabel", "References"))
75 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().ViewReferences)
76 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().ViewSizeMap)
78 Вызывает MenuBuilder.EndSection()
80 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-162818"></a>

## SAssetAuditBrowser::FindInContentBrowser

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 83 · function

```
void SAssetAuditBrowser::FindInContentBrowser() const
```

AST · строки 83–91

```
85 Объявляет — TArray<FAssetData> CurrentSelection = GetCurrentSelectionDelegate.Execute();
86 Если (CurrentSelection.Num() > 0)
88   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
89   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(CurrentSelection)
```

<a id="sym-162819"></a>

## SAssetAuditBrowser::IsAnythingSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 93 · function

```
bool SAssetAuditBrowser::IsAnythingSelected() const
```

AST · строки 93–97

```
95 Объявляет — TArray<FAssetData> CurrentSelection = GetCurrentSelectionDelegate.Execute();
96 Возвращает CurrentSelection.Num() > 0
```

<a id="sym-162820"></a>

## SAssetAuditBrowser::IsAnythingSelectedAndLoaded

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 99 · function

```
bool SAssetAuditBrowser::IsAnythingSelectedAndLoaded() const
```

AST · строки 99–107

```
101 Объявляет — TArray<FAssetData> Assets = GetCurrentSelectionDelegate.Execute();
102 Объявляет — TArray<UPackage*> Packages;
103 Вызывает GetSelectedPackages(Assets, Packages)
106 Возвращает Packages.Num() > 0
```

<a id="sym-162821"></a>

## SAssetAuditBrowser::GetSelectedPackages

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 109 · function

```
void SAssetAuditBrowser::GetSelectedPackages(const TArray<FAssetData> & Assets,TArray<UPackage * > & OutPackages) const
```

AST · строки 109–120

```
111 Перебор — for (const FAssetData& AssetData : Assets)
113   Объявляет — UPackage* Package = FindPackage(nullptr, *AssetData.PackageName.ToString());
115   Если ( Package )
117     Вызывает OutPackages.Add(Package)
```

<a id="sym-162822"></a>

## SAssetAuditBrowser::EditSelectedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 122 · function

```
void SAssetAuditBrowser::EditSelectedAssets() const
```

AST · строки 122–133

```
124 Объявляет — TArray<FAssetData> Assets = GetCurrentSelectionDelegate.Execute();
125 Объявляет — TArray<FSoftObjectPath> AssetPaths;
127 Перебор — for (FAssetData& AssetData : Assets)
129   Вызывает AssetPaths.Add(AssetData.GetSoftObjectPath())
132 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorsForAssets(AssetPaths)
```

<a id="sym-162823"></a>

## SAssetAuditBrowser::OnRequestOpenAsset

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 135 · function

```
void SAssetAuditBrowser::OnRequestOpenAsset(const FAssetData & AssetData) const
```

AST · строки 135–141

```
137 Объявляет — TArray<FSoftObjectPath> AssetPaths;
138 Вызывает AssetPaths.Add(AssetData.GetSoftObjectPath())
140 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorsForAssets(AssetPaths)
```

<a id="sym-162824"></a>

## SAssetAuditBrowser::SaveSelectedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 143 · function

```
void SAssetAuditBrowser::SaveSelectedAssets() const
```

AST · строки 143–152

```
145 Объявляет — TArray<FAssetData> Assets = GetCurrentSelectionDelegate.Execute();
146 Объявляет — TArray<UPackage*> PackagesToSave;
147 Вызывает GetSelectedPackages(Assets, PackagesToSave)
149 Объявляет — const bool bCheckDirty = false;
150 Объявляет — const bool bPromptToSave = false;
151 Объявляет — const FEditorFileUtils::EPromptReturnCode Return = FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirty, bPromptToSave);
```

<a id="sym-162825"></a>

## SAssetAuditBrowser::FindReferencesForSelectedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 154 · function

```
void SAssetAuditBrowser::FindReferencesForSelectedAssets() const
```

AST · строки 154–164

```
156 Объявляет — TArray<FAssetData> Assets = GetCurrentSelectionDelegate.Execute();
157 Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
158 Вызывает IAssetManagerEditorModule::ExtractAssetIdentifiersFromAssetDataList(Assets, AssetIdentifiers)
160 Если (AssetIdentifiers.Num() > 0)
162   Вызывает IAssetManagerEditorModule::Get().OpenReferenceViewerUI(AssetIdentifiers)
```

<a id="sym-162826"></a>

## SAssetAuditBrowser::ShowSizeMapForSelectedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 166 · function

```
void SAssetAuditBrowser::ShowSizeMapForSelectedAssets() const
```

AST · строки 166–176

```
168 Объявляет — TArray<FAssetData> Assets = GetCurrentSelectionDelegate.Execute();
169 Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
170 Вызывает IAssetManagerEditorModule::ExtractAssetIdentifiersFromAssetDataList(Assets, AssetIdentifiers)
172 Если (AssetIdentifiers.Num() > 0)
174   Вызывает IAssetManagerEditorModule::Get().OpenSizeMapUI(AssetIdentifiers)
```

<a id="sym-162827"></a>

## SAssetAuditBrowser::LoadSelectedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 178 · function

```
void SAssetAuditBrowser::LoadSelectedAssets() const
```

AST · строки 178–185

```
180 Объявляет — TArray<FAssetData> Assets = GetCurrentSelectionDelegate.Execute();
181 Перебор — for (FAssetData& AssetData : Assets)
183   Вызывает AssetData.GetAsset()
```

<a id="sym-162828"></a>

## SAssetAuditBrowser::CanShowColumnForAssetRegistryTag

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 187 · function

```
bool SAssetAuditBrowser::CanShowColumnForAssetRegistryTag(FName AssetType,FName TagName) const
```

AST · строки 187–190

```
189 Возвращает !AssetRegistryTagsToIgnore.Contains(TagName)
```

<a id="sym-162829"></a>

## SAssetAuditBrowser::GetStringValueForCustomColumn

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 192 · function

```
FString SAssetAuditBrowser::GetStringValueForCustomColumn(FAssetData & AssetData,FName ColumnName) const
```

AST · строки 192–197

```
194 Объявляет — FString OutValue;
195 Вызывает EditorModule->GetStringValueForCustomColumn(AssetData, ColumnName, OutValue)
196 Возвращает OutValue
```

<a id="sym-162830"></a>

## SAssetAuditBrowser::GetDisplayTextForCustomColumn

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 199 · function

```
FText SAssetAuditBrowser::GetDisplayTextForCustomColumn(FAssetData & AssetData,FName ColumnName) const
```

AST · строки 199–204

```
201 Объявляет — FText OutValue;
202 Вызывает EditorModule->GetDisplayTextForCustomColumn(AssetData, ColumnName, OutValue)
203 Возвращает OutValue
```

<a id="sym-162831"></a>

## SAssetAuditBrowser::OnGetCustomSourceAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 206 · function

```
void SAssetAuditBrowser::OnGetCustomSourceAssets(const FARFilter & Filter,TArray<FAssetData> & OutAssets) const
```

AST · строки 206–217

```
208 Если (Filter.PackageNames.Contains(IAssetManagerEditorModule::ChunkFakeAssetDataPackageName) && CurrentRegistrySource)
210   Вызывает IAssetManagerEditorModule::Get().GetCurrentRegistrySource(true)
212   Перебор — for (const TPair<int32, FAssetManagerChunkInfo>& Pair : CurrentRegistrySource->ChunkAssignments)
214     Вызывает OutAssets.Add(IAssetManagerEditorModule::CreateFakeAssetDataFromChunkId(Pair.Key))
```

<a id="sym-162832"></a>

## SAssetAuditBrowser::Construct

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 219 · function

```
void SAssetAuditBrowser::Construct(const FArguments & InArgs)
```

AST · строки 219–526

```
221 Вызывает check(UAssetManager::IsInitialized())
223 Объявляет — IAssetManagerEditorModule& ManagerEditorModule = IAssetManagerEditorModule::Get();
224 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
225 Записывает в AssetRegistry значение &AssetRegistryModule.Get()
226 Записывает в AssetManager значение &UAssetManager::Get()
227 Записывает в EditorModule значение &IAssetManagerEditorModule::Get()
229 Объявляет — TArray<const FAssetManagerEditorRegistrySource*> AvailableSources;
230 Вызывает ManagerEditorModule.GetAvailableRegistrySources(AvailableSources)
232 Перебор — for (const FAssetManagerEditorRegistrySource* ValidSource : AvailableSources)
234   Вызывает SourceComboList.Add(MakeShared<FString>(ValidSource->SourceName))
237 Записывает в CurrentRegistrySource значение ManagerEditorModule.GetCurrentRegistrySource(false)
239 Записывает в Commands значение MakeShareable(new FUICommandList())
240 Вызывает Commands->MapAction(FGlobalEditorCommonCommands::Get().FindInContentBrowser, FUIAction( FExecuteAction::CreateSP(this, &SAssetAuditBrowser::FindInContentBrowser), FCanExecuteAction::CreateSP(this, &SAssetAuditBrowser::IsAnythingSelected) ))
245 Вызывает Commands->MapAction(FAssetManagerEditorCommands::Get().OpenSelectedInAssetEditor, FUIAction( FExecuteAction::CreateSP(this, &SAssetAuditBrowser::EditSelectedAssets), FCanExecuteAction::CreateSP(this, &SAssetAuditBrowser::IsAnythingSelected) ))
250 Вызывает Commands->MapAction(FAssetManagerEditorCommands::Get().ViewReferences, FUIAction( FExecuteAction::CreateSP(this, &SAssetAuditBrowser::FindReferencesForSelectedAssets), FCanExecuteAction::CreateSP(this, &SAssetAuditBrowser::IsAnythingSelected) ))
255 Вызывает Commands->MapAction(FAssetManagerEditorCommands::Get().ViewSizeMap, FUIAction( FExecuteAction::CreateSP(this, &SAssetAuditBrowser::ShowSizeMapForSelectedAssets), FCanExecuteAction::CreateSP(this, &SAssetAuditBrowser::IsAnythingSelected) ))
260 Записывает в CurrentAssetHistoryIndex значение 0
261 Вызывает AssetHistory.Add(TSet<FName>())
263 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
266 Объявляет — FAssetPickerConfig Config;
267 Записывает в Config.InitialAssetViewType значение EAssetViewType::Column
268 Записывает в Config.bAddFilterUI значение true
269 Записывает в Config.bShowPathInColumnView значение true
270 Записывает в Config.bSortByPathInColumnView значение true
271 Записывает в Config.bCanShowClasses значение false
274 Записывает в Config.OnAssetDoubleClicked значение FOnAssetDoubleClicked::CreateSP(this, &SAssetAuditBrowser::OnRequestOpenAsset)
275 Записывает в Config.OnGetAssetContextMenu значение FOnGetAssetContextMenu::CreateSP(this, &SAssetAuditBrowser::OnGetAssetContextMenu)
276 Записывает в Config.OnAssetTagWantsToBeDisplayed значение FOnShouldDisplayAssetTag::CreateSP(this, &SAssetAuditBrowser::CanShowColumnForAssetRegistryTag)
277 Записывает в Config.OnGetCustomSourceAssets значение FOnGetCustomSourceAssets::CreateSP(this, &SAssetAuditBrowser::OnGetCustomSourceAssets)
278 Вызывает Config.SyncToAssetsDelegates.Add(&SyncToAssetsDelegate)
279 Записывает в Config.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &SAssetAuditBrowser::HandleFilterAsset)
280 Записывает в Config.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SAssetAuditBrowser::OnAssetSelected)
281 Вызывает Config.GetCurrentSelectionDelegates.Add(&GetCurrentSelectionDelegate)
282 Вызывает Config.SetFilterDelegates.Add(&SetFilterDelegate)
283 Записывает в Config.bFocusSearchBoxWhenOpened значение false
285 Записывает в Config.SaveSettingsName значение SettingsIniSection
288 Вызывает Config.HiddenColumnNames.Add(TEXT("Class"))
289 Вызывает Config.HiddenColumnNames.Add(TEXT("Path"))
291 Вызывает Config.HiddenColumnNames.Add(ContentBrowserItemAttributes::ItemDiskSize.ToString())
294 Вызывает Config.HiddenColumnNames.Add(IAssetManagerEditorModule::ManagedDiskSizeName.ToString())
295 Вызывает Config.HiddenColumnNames.Add(IAssetManagerEditorModule::TotalUsageName.ToString())
298 Вызывает Config.CustomColumns.Emplace(FPrimaryAssetId::PrimaryAssetTypeTag, LOCTEXT("AssetType", "Primary Type"), LOCTEXT("AssetTypeTooltip", "Primary Asset Type of this asset, if set"), UObject::FAssetRegistryTag::TT_Alphabetical, FOnGetCustomAssetColumnData::CreateSP(this, &SAssetAuditBrowser::GetStringValueForCustomColumn), FOnGetCustomAssetColumnDisplayText::CreateSP(this, &SAssetAuditBrowser::GetDisplayTextForCustomColumn))
299 Вызывает Config.CustomColumns.Emplace(FPrimaryAssetId::PrimaryAssetNameTag, LOCTEXT("AssetName", "Primary Name"), LOCTEXT("AssetNameTooltip", "Primary Asset Name of this asset, if set"), UObject::FAssetRegistryTag::TT_Alphabetical, FOnGetCustomAssetColumnData::CreateSP(this, &SAssetAuditBrowser::GetStringValueForCustomColumn), FOnGetCustomAssetColumnDisplayText::CreateSP(this, &SAssetAuditBrowser::GetDisplayTextForCustomColumn))
300 Вызывает Config.CustomColumns.Emplace(IAssetManagerEditorModule::ManagedDiskSizeName, LOCTEXT("ManagedDiskSize", "Disk Size"), LOCTEXT("ManagedDiskSizeTooltip", "Total disk space used by both this and all managed assets"), UObject::FAssetRegistryTag::TT_Numerical, FOnGetCustomAssetColumnData::CreateSP(this, &SAssetAuditBrowser::GetStringValueForCustomColumn), FOnGetCustomAssetColumnDisplayText::CreateSP(this, &SAssetAuditBrowser::GetDisplayTextForCustomColumn))
301 Вызывает Config.CustomColumns.Emplace(IAssetManagerEditorModule::DiskSizeName, LOCTEXT("DiskSize", "Exclusive Disk Size"), LOCTEXT("DiskSizeTooltip", "Size of saved file(s) on disk for this asset's package. If Asset Registry Writeback is enabled and a platform is selected, this will be the uncompressed size of the iostore chunks for the asset's package."), UObject::FAssetRegistryTag::TT_Numerical, FOnGetCustomAssetColumnData::CreateSP(this, &SAssetAuditBrowser::GetStringValueForCustomColumn), FOnGetCustomAssetColumnDisplayText::CreateSP(this, &SAssetAuditBrowser::GetDisplayTextForCustomColumn))
302 Вызывает Config.CustomColumns.Emplace(UE::AssetRegistry::Stage_ChunkCompressedSizeFName, LOCTEXT("StagedCompressedSize", "Staged Compressed Size"), LOCTEXT("StagedCompressedSizeTooltip", "Compressed size of iostore chunks for this asset's package. Only visible after staging."), UObject::FAssetRegistryTag::TT_Numerical, FOnGetCustomAssetColumnData::CreateSP(this, &SAssetAuditBrowser::GetStringValueForCustomColumn), FOnGetCustomAssetColumnDisplayText::CreateSP(this, &SAssetAuditBrowser::GetDisplayTextForCustomColumn))
303 Вызывает Config.CustomColumns.Emplace(IAssetManagerEditorModule::TotalUsageName, LOCTEXT("TotalUsage", "Total Usage"), LOCTEXT("TotalUsageTooltip", "Weighted count of Primary Assets that use this, higher usage means it's more likely to be in memory at runtime"), UObject::FAssetRegistryTag::TT_Numerical, FOnGetCustomAssetColumnData::CreateSP(this, &SAssetAuditBrowser::GetStringValueForCustomColumn), FOnGetCustomAssetColumnDisplayText::CreateSP(this, &SAssetAuditBrowser::GetDisplayTextForCustomColumn))
304 Вызывает Config.CustomColumns.Emplace(IAssetManagerEditorModule::CookRuleName, LOCTEXT("CookRule", "Cook Rule"), LOCTEXT("CookRuleTooltip", "Whether this asset will be cooked or not"), UObject::FAssetRegistryTag::TT_Alphabetical, FOnGetCustomAssetColumnData::CreateSP(this, &SAssetAuditBrowser::GetStringValueForCustomColumn), FOnGetCustomAssetColumnDisplayText::CreateSP(this, &SAssetAuditBrowser::GetDisplayTextForCustomColumn))
305 Вызывает Config.CustomColumns.Emplace(IAssetManagerEditorModule::ChunksName, LOCTEXT("Chunks", "Chunks"), LOCTEXT("ChunksTooltip", "List of chunks this will be added to when cooked"), UObject::FAssetRegistryTag::TT_Alphabetical, FOnGetCustomAssetColumnData::CreateSP(this, &SAssetAuditBrowser::GetStringValueForCustomColumn), FOnGetCustomAssetColumnDisplayText::CreateSP(this, &SAssetAuditBrowser::GetDisplayTextForCustomColumn))
308 Вызывает AssetRegistryTagsToIgnore.Add(FPrimaryAssetId::PrimaryAssetTypeTag)
309 Вызывает AssetRegistryTagsToIgnore.Add(FPrimaryAssetId::PrimaryAssetNameTag)
312 Вызывает AssetRegistryTagsToIgnore.Add(FBlueprintTags::ParentClassPath)
313 Вызывает AssetRegistryTagsToIgnore.Add(FBlueprintTags::BlueprintType)
314 Вызывает AssetRegistryTagsToIgnore.Add(FBlueprintTags::NumReplicatedProperties)
315 Вызывает AssetRegistryTagsToIgnore.Add(FBlueprintTags::NativeParentClassPath)
316 Вызывает AssetRegistryTagsToIgnore.Add(FBlueprintTags::IsDataOnly)
317 Вызывает AssetRegistryTagsToIgnore.Add(FBlueprintTags::NumNativeComponents)
318 Вызывает AssetRegistryTagsToIgnore.Add(FBlueprintTags::NumBlueprintComponents)
320 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
322 Объявляет — TSharedRef< SMenuAnchor > BackMenuAnchorPtr = SNew(SMenuAnchor) .Placement(MenuPlacement_BelowAnchor) .OnGetMenuContent(this, &SAssetAuditBrowser::CreateHistoryMenu, true) [ SNew(SButton) .OnClicked(this, &SAssetAuditBrowser::OnGoBackInHistory) .ForegroundColor(FAppStyle::GetSlateColor(DefaultForegroundName)) .ButtonStyle(FAppStyle::Get(), "FlatButton") .ContentPadding(FMargin(1, 0)) .IsEnabled(this, &SAssetAuditBrowser::CanStepBackwardInHistory) .ToolTipText(LOCTEXT("Backward_Tooltip", "Step backward in the asset history. Right click to see full history.")) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FText::FromString(FString(TEXT("\xf060"))) /*fa-arrow-left*/) ] ];
341 Объявляет — TSharedRef< SMenuAnchor > FwdMenuAnchorPtr = SNew(SMenuAnchor) .Placement(MenuPlacement_BelowAnchor) .OnGetMenuContent(this, &SAssetAuditBrowser::CreateHistoryMenu, false) [ SNew(SButton) .OnClicked(this, &SAssetAuditBrowser::OnGoForwardInHistory) .ForegroundColor(FAppStyle::GetSlateColor(DefaultForegroundName)) .ButtonStyle(FAppStyle::Get(), "FlatButton") .ContentPadding(FMargin(1, 0)) .IsEnabled(this, &SAssetAuditBrowser::CanStepForwardInHistory) .ToolTipText(LOCTEXT("Forward_Tooltip", "Step forward in the asset history. Right click to see full history.")) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FText::FromString(FString(TEXT("\xf061"))) /*fa-arrow-right*/) ] ];
360 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Visibility(this, &SAssetAuditBrowser::GetHistoryVisibility) .Padding(FMargin(3)) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .OnMouseButtonDown(this, &SAssetAuditBrowser::OnMouseDownHistory, TWeakPtr<SMenuAnchor>(BackMenuAnchorPtr)) .BorderImage( FAppStyle::GetBrush("NoBorder") ) [ BackMenuAnchorPtr ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .OnMouseButtonDown(this, &SAssetAuditBrowser::OnMouseDownHistory, TWeakPtr<SMenuAnchor>(FwdMenuAnchorPtr)) .BorderImage( FAppStyle::GetBrush("NoBorder") ) [ FwdMenuAnchorPtr ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("ClearAssets", "Clear Assets")) .OnClicked(this, &SAssetAuditBrowser::ClearAssets) ] +SHorizontalBox::Slot() .AutoWidth() [ IAssetManagerEditorModule::MakePrimaryAssetTypeSelector( FOnGetPrimaryAssetDisplayText::CreateLambda([] { return LOCTEXT("AddAssetsOfType", "Add Primary Asset Type"); }), FOnSetPrimaryAssetType::CreateSP(this, &SAssetAuditBrowser::AddAssetsOfType), false, true) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .MenuContent() [ CreateClassPicker() ] .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("AddAssetClass", "Add Asset Class")) ] ] +SHorizontalBox::Slot() .AutoWidth() [ IAssetManagerEditorModule::MakePrimaryAssetIdSelector( FOnGetPrimaryAssetDisplayText::CreateLambda([] { return LOCTEXT("AddManagedAssets", "Add Managed Assets"); }), FOnSetPrimaryAssetId::CreateSP(this, &SAssetAuditBrowser::AddManagedAssets), false) ] +SHorizontalBox::Slot() .AutoWidth() [ IAssetManagerEditorModule::MakePrimaryAssetTypeSelector( FOnGetPrimaryAssetDisplayText::CreateLambda([] { return LOCTEXT("AddManagedAssetsOfType", "Add Managed Assets of Type"); }), FOnSetPrimaryAssetType::CreateSP(this, &SAssetAuditBrowser::AddManagedAssetsOfType), false, false) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("AddChunks", "Add Chunks")) .OnClicked(this, &SAssetAuditBrowser::AddChunks) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("RefreshAssets", "Refresh")) .OnClicked(this, &SAssetAuditBrowser::RefreshAssets) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .FillWidth(1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(6.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .FillWidth(1.0f) [ SAssignNew(RegistrySourceTimeText, STextBlock) .ToolTipText(LOCTEXT("RegistryTime_TT", "If viewing cooked data, the timestamp for the AssetRegistry.bin file. Changes to assets are not picked up until a new cook. Otherwise, viewing preview data from the editor.")) ] + SHorizontalBox::Slot() .Padding(6.0f) .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .ToolTipText(LOCTEXT("Platform_Tooltip", "Select which platform to display data for. Platforms are only available if a cooked AssetRegistry.bin is available in Saved/Cooked/Platform or Build/Platform.")) .Text(LOCTEXT("PlatformLabel", "Selected Platform: ")) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&SourceComboList) .OnGenerateWidget(this, &SAssetAuditBrowser::GenerateSourceComboItem) .OnSelectionChanged(this, &SAssetAuditBrowser::HandleSourceComboChanged) [ SNew(STextBlock) .Text(this, &SAssetAuditBrowser::GetSourceComboText) ] ] ] ] ] ] +SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ ContentBrowserModule.Get().CreateAssetPicker(Config) ] ] ]
525 Вызывает ManagerEditorModule.RefreshRegistryData()
```

<a id="sym-162833"></a>

## SAssetAuditBrowser::Construct::__anon7672f7570102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 410 · function

```
SAssetAuditBrowser::Construct::__anon7672f7570102
```

Лямбда AST · строки 410–410

```
410 Захват лямбды — []
410 Возвращает LOCTEXT("AddAssetsOfType", "Add Primary Asset Type")
```

<a id="sym-162834"></a>

## SAssetAuditBrowser::Construct::__anon7672f7570202

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 432 · function

```
SAssetAuditBrowser::Construct::__anon7672f7570202
```

Лямбда AST · строки 432–432

```
432 Захват лямбды — []
432 Возвращает LOCTEXT("AddManagedAssets", "Add Managed Assets")
```

<a id="sym-162835"></a>

## SAssetAuditBrowser::Construct::__anon7672f7570302

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 440 · function

```
SAssetAuditBrowser::Construct::__anon7672f7570302
```

Лямбда AST · строки 440–440

```
440 Захват лямбды — []
440 Возвращает LOCTEXT("AddManagedAssetsOfType", "Add Managed Assets of Type")
```

<a id="sym-162836"></a>

## SAssetAuditBrowser::OnKeyDown

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 528 · function

```
FReply SAssetAuditBrowser::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 528–536

```
530 Если (Commands->ProcessCommandBindings(InKeyEvent))
532   Возвращает FReply::Handled()
535 Возвращает FReply::Unhandled()
```

<a id="sym-162837"></a>

## SAssetAuditBrowser::OnDragOver

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 538 · function

```
FReply SAssetAuditBrowser::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 538–549

```
540 Объявляет — bool bIsDragSupported = false;
542 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
543 Если (Operation.IsValid() && Operation->IsOfType<FAssetDragDropOp>())
545   Записывает в bIsDragSupported значение true
548 Возвращает bIsDragSupported ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-162838"></a>

## SAssetAuditBrowser::OnDrop

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 551 · function

```
FReply SAssetAuditBrowser::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 551–568

```
553 Объявляет — bool bWasDropHandled = false;
554 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
556 Если (Operation.IsValid())
558   Если (Operation->IsOfType<FAssetDragDropOp>())
560     Объявляет — const FAssetDragDropOp& DragDropOp = *StaticCastSharedPtr<FAssetDragDropOp>(Operation);
562     Вызывает AddAssetsToList(DragDropOp.GetAssets(), false)
563     Записывает в bWasDropHandled значение true
567 Возвращает bWasDropHandled ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-162839"></a>

## SAssetAuditBrowser::AddAssetsToList

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 570 · function

```
void SAssetAuditBrowser::AddAssetsToList(const TArray<FSoftObjectPath> & AssetsToView,bool bReplaceExisting)
```

AST · строки 570–580

```
572 Объявляет — TArray<FName> AssetNames;
574 Перебор — for (const FSoftObjectPath& AssetToView : AssetsToView)
576   Вызывает AssetNames.Add(FName(*AssetToView.GetLongPackageName()))
579 Вызывает AddAssetsToList(AssetNames, bReplaceExisting)
```

<a id="sym-162840"></a>

## SAssetAuditBrowser::AddAssetsToList

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 582 · function

```
void SAssetAuditBrowser::AddAssetsToList(const TArray<FAssetData> & AssetsToView,bool bReplaceExisting)
```

AST · строки 582–592

```
584 Объявляет — TArray<FName> AssetNames;
586 Перебор — for (const FAssetData& AssetToView : AssetsToView)
588   Вызывает AssetNames.Add(AssetToView.PackageName)
591 Вызывает AddAssetsToList(AssetNames, bReplaceExisting)
```

<a id="sym-162841"></a>

## SAssetAuditBrowser::AddAssetsToList

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 594 · function

```
void SAssetAuditBrowser::AddAssetsToList(const TArray<FAssetIdentifier> & AssetsToView,bool bReplaceExisting)
```

AST · строки 594–608

```
596 Объявляет — TArray<FName> AssetNames;
598 Перебор — for (const FAssetIdentifier& AssetToView : AssetsToView)
600   Объявляет — FName PackageName = AssetToView.PackageName;
601   Если (!PackageName.IsNone())
603     Вызывает AssetNames.AddUnique(PackageName)
607 Вызывает AddAssetsToList(AssetNames, bReplaceExisting)
```

<a id="sym-162842"></a>

## SAssetAuditBrowser::AddAssetsToList

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 610 · function

```
void SAssetAuditBrowser::AddAssetsToList(const TArray<FName> & PackageNamesToView,bool bReplaceExisting)
```

AST · строки 610–624

```
612 Вызывает AssetHistory.Insert(TSet<FName>(), ++CurrentAssetHistoryIndex)
613 Объявляет — TSet<FName>& AssetSet = AssetHistory[CurrentAssetHistoryIndex];
615 Если (!bReplaceExisting && CurrentAssetHistoryIndex > 0)
618   Вызывает AssetSet.Append(AssetHistory[CurrentAssetHistoryIndex - 1])
621 Вызывает AssetSet.Append(PackageNamesToView)
623 Вызывает RefreshAssetView()
```

<a id="sym-162843"></a>

## SAssetAuditBrowser::OnMouseDownHistory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 626 · function

```
FReply SAssetAuditBrowser::OnMouseDownHistory(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TWeakPtr<SMenuAnchor> InMenuAnchor)
```

AST · строки 626–635

```
628 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
630   Вызывает InMenuAnchor.Pin()->SetIsOpen(true)
631   Возвращает FReply::Handled()
634 Возвращает FReply::Unhandled()
```

<a id="sym-162844"></a>

## SAssetAuditBrowser::CreateHistoryMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 637 · function

```
TSharedRef<SWidget> SAssetAuditBrowser::CreateHistoryMenu(bool bInBackHistory) const
```

AST · строки 637–672

```
639 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
640 Если (bInBackHistory)
642   Объявляет — int32 HistoryIdx = CurrentAssetHistoryIndex - 1;
643   Цикл с условием — while( HistoryIdx >= 0 )
645     Объявляет — const FText DisplayName = FText::Format(LOCTEXT("HistoryStringFormat", "{0} assets"), FText::AsNumber(AssetHistory[HistoryIdx].Num()));
647     Вызывает MenuBuilder.AddMenuEntry(DisplayName, DisplayName, FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(const_cast<SAssetAuditBrowser*>(this), &SAssetAuditBrowser::GoToHistoryIndex, HistoryIdx) ), NAME_None, EUserInterfaceActionType::Button)
652     Операция — --HistoryIdx
655 Иначе
657   Объявляет — int32 HistoryIdx = CurrentAssetHistoryIndex + 1;
658   Цикл с условием — while( HistoryIdx < AssetHistory.Num() )
660     Объявляет — const FText DisplayName = FText::Format(LOCTEXT("HistoryStringFormat", "{0} assets"), FText::AsNumber(AssetHistory[HistoryIdx].Num()));
662     Вызывает MenuBuilder.AddMenuEntry(DisplayName, DisplayName, FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(const_cast<SAssetAuditBrowser*>(this), &SAssetAuditBrowser::GoToHistoryIndex, HistoryIdx) ), NAME_None, EUserInterfaceActionType::Button)
667     Операция — ++HistoryIdx
671 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-162845"></a>

## SAssetAuditBrowser::CanStepBackwardInHistory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 674 · function

```
bool SAssetAuditBrowser::CanStepBackwardInHistory() const
```

AST · строки 674–681

```
676 Если (CurrentAssetHistoryIndex > 0)
678   Возвращает true
680 Возвращает false
```

<a id="sym-162846"></a>

## SAssetAuditBrowser::CanStepForwardInHistory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 683 · function

```
bool SAssetAuditBrowser::CanStepForwardInHistory() const
```

AST · строки 683–691

```
685 Если (CurrentAssetHistoryIndex < AssetHistory.Num() - 1)
687   Возвращает true
690 Возвращает false
```

<a id="sym-162847"></a>

## SAssetAuditBrowser::OnGoForwardInHistory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 693 · function

```
FReply SAssetAuditBrowser::OnGoForwardInHistory()
```

AST · строки 693–697

```
695 Вызывает GoToHistoryIndex(CurrentAssetHistoryIndex + 1)
696 Возвращает FReply::Handled()
```

<a id="sym-162848"></a>

## SAssetAuditBrowser::OnGoBackInHistory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 699 · function

```
FReply SAssetAuditBrowser::OnGoBackInHistory()
```

AST · строки 699–703

```
701 Вызывает GoToHistoryIndex(CurrentAssetHistoryIndex - 1)
702 Возвращает FReply::Handled()
```

<a id="sym-162849"></a>

## SAssetAuditBrowser::GoToHistoryIndex

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 705 · function

```
void SAssetAuditBrowser::GoToHistoryIndex(int32 InHistoryIdx)
```

AST · строки 705–712

```
707 Если (AssetHistory.IsValidIndex(InHistoryIdx))
709   Записывает в CurrentAssetHistoryIndex значение InHistoryIdx
710   Вызывает RefreshAssetView()
```

<a id="sym-162850"></a>

## SAssetAuditBrowser::RefreshAssetView

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 714 · function

```
void SAssetAuditBrowser::RefreshAssetView()
```

AST · строки 714–733

```
716 Объявляет — FARFilter Filter;
719 Объявляет — const TSet<FName>& AssetSet = AssetHistory[CurrentAssetHistoryIndex];
721 Перебор — for (FName PackageName : AssetSet)
723   Вызывает Filter.PackageNames.Add(PackageName)
726 Если (Filter.PackageNames.Num() == 0)
729   Вызывает Filter.PackageNames.Add("/Temp/FakePackageNameToMakeNothingShowUp")
732 Вызывает SetFilterDelegate.Execute(Filter)
```

<a id="sym-162851"></a>

## SAssetAuditBrowser::ClearAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 735 · function

```
FReply SAssetAuditBrowser::ClearAssets()
```

AST · строки 735–740

```
737 Вызывает AddAssetsToList(TArray<FName>(), true)
739 Возвращает FReply::Handled()
```

<a id="sym-162852"></a>

## SAssetAuditBrowser::AddChunks

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 742 · function

```
FReply SAssetAuditBrowser::AddChunks()
```

AST · строки 742–750

```
744 Объявляет — TArray<FName> PackageNames;
745 Вызывает PackageNames.Add(IAssetManagerEditorModule::ChunkFakeAssetDataPackageName)
747 Вызывает AddAssetsToList(PackageNames, false)
749 Возвращает FReply::Handled()
```

<a id="sym-162853"></a>

## SAssetAuditBrowser::RefreshAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 752 · function

```
FReply SAssetAuditBrowser::RefreshAssets()
```

AST · строки 752–758

```
755 Вызывает IAssetManagerEditorModule::Get().RefreshRegistryData()
757 Возвращает FReply::Handled()
```

<a id="sym-162854"></a>

## SAssetAuditBrowser::AddAssetsOfType

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 760 · function

```
void SAssetAuditBrowser::AddAssetsOfType(FPrimaryAssetType AssetType)
```

AST · строки 760–783

```
762 Если (AssetType.IsValid())
764   Объявляет — TArray<FSoftObjectPath> AssetArray;
766   Если (AssetType == IAssetManagerEditorModule::AllPrimaryAssetTypes)
768     Объявляет — TArray<FPrimaryAssetTypeInfo> TypeList;
769     Вызывает AssetManager->GetPrimaryAssetTypeInfoList(TypeList)
771     Перебор — for (const FPrimaryAssetTypeInfo& TypeInfo : TypeList)
773       Вызывает AssetManager->GetPrimaryAssetPathList(TypeInfo.PrimaryAssetType, AssetArray)
776   Иначе
778     Вызывает AssetManager->GetPrimaryAssetPathList(AssetType, AssetArray)
781   Вызывает AddAssetsToList(AssetArray, false)
```

<a id="sym-162855"></a>

## SAssetAuditBrowser::AddManagedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 785 · function

```
void SAssetAuditBrowser::AddManagedAssets(FPrimaryAssetId AssetId)
```

AST · строки 785–795

```
787 Если (AssetId.IsValid())
789   Объявляет — TArray<FName> AssetPackageArray;
791   Вызывает AssetManager->GetManagedPackageList(AssetId, AssetPackageArray)
793   Вызывает AddAssetsToList(AssetPackageArray, false)
```

<a id="sym-162856"></a>

## SAssetAuditBrowser::AddManagedAssetsOfType

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 797 · function

```
void SAssetAuditBrowser::AddManagedAssetsOfType(FPrimaryAssetType AssetType)
```

AST · строки 797–815

```
799 Если (AssetType.IsValid())
801   Объявляет — TArray<FSoftObjectPath> AssetArray;
802   Вызывает AssetManager->GetPrimaryAssetPathList(AssetType, AssetArray)
803   Вызывает AddAssetsToList(AssetArray, false)
805   Объявляет — TArray<FName> AssetPackageArray;
806   Объявляет — TArray<FPrimaryAssetId> PrimaryAssetIds;
807   Вызывает AssetManager->GetPrimaryAssetIdList(AssetType, PrimaryAssetIds)
808   Перебор — for (const FPrimaryAssetId& PrimaryAssetId : PrimaryAssetIds)
811     Вызывает AssetManager->GetManagedPackageList(PrimaryAssetId, AssetPackageArray)
813   Вызывает AddAssetsToList(AssetPackageArray, false)
```

<a id="sym-162857"></a>

## SAssetAuditBrowser::AddAssetsOfClass

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 817 · function

```
void SAssetAuditBrowser::AddAssetsOfClass(UClass * AssetClass)
```

AST · строки 817–859

```
819 Вызывает FSlateApplication::Get().DismissAllMenus()
821 Если (AssetClass)
823   Объявляет — TArray<FAssetData> FoundData;
824   Объявляет — FARFilter AssetFilter;
825   Объявляет — TSet<FTopLevelAssetPath> DerivedClassNames;
826   Объявляет — bool bAssetClassIsBlueprint = AssetClass->IsChildOf(UBlueprintCore::StaticClass());
828   Вызывает AssetFilter.ClassPaths.Add(AssetClass->GetClassPathName())
829   Записывает в AssetFilter.bRecursiveClasses значение true
831   Если (!bAssetClassIsBlueprint)
834     Вызывает AssetRegistry->GetDerivedClassNames(AssetFilter.ClassPaths, TSet<FTopLevelAssetPath>(), DerivedClassNames)
835     Вызывает AssetFilter.ClassPaths.Add(UBlueprintCore::StaticClass()->GetClassPathName())
838   Если (AssetRegistry->GetAssets(AssetFilter, FoundData) && FoundData.Num() > 0)
840     Объявляет — TArray<FName> AssetPackageArray;
842     Перебор — for (FAssetData& AssetData : FoundData)
844       Если (!bAssetClassIsBlueprint && AssetData.AssetClassPath.GetAssetName().ToString().EndsWith(TEXT("Blueprint")))
847         Если (!AssetManager->IsAssetDataBlueprintOfClassSet(AssetData, DerivedClassNames))
849           Переходит к следующей итерации — continue;
853       Вызывает AssetPackageArray.Add(AssetData.PackageName)
856     Вызывает AddAssetsToList(AssetPackageArray, false)
```

<a id="sym-162858"></a>

## SAssetAuditBrowser::CreateClassPicker

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 861 · function

```
TSharedRef<SWidget> SAssetAuditBrowser::CreateClassPicker()
```

AST · строки 861–873

```
863 Объявляет — FClassViewerInitializationOptions Options;
864 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
865 Записывает в Options.DisplayMode значение EClassViewerDisplayMode::ListView
866 Записывает в Options.bShowObjectRootClass значение true
867 Записывает в Options.bShowNoneOption значение false
870 Записывает в Options.bShowUnloadedBlueprints значение true
872 Возвращает FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, FOnClassPicked::CreateSP(this, &SAssetAuditBrowser::AddAssetsOfClass))
```

<a id="sym-162859"></a>

## SAssetAuditBrowser::GetHistoryVisibility

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 875 · function

```
EVisibility SAssetAuditBrowser::GetHistoryVisibility() const
```

AST · строки 875–878

```
877 Возвращает EVisibility::Visible
```

<a id="sym-162860"></a>

## SAssetAuditBrowser::HandleFilterAsset

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 880 · function

```
bool SAssetAuditBrowser::HandleFilterAsset(const FAssetData & InAssetData) const
```

AST · строки 880–888

```
882 Если (InAssetData.PackagePath == IAssetManagerEditorModule::PrimaryAssetFakeAssetDataPackagePath)
884   Возвращает false
887 Возвращает !EditorModule->IsPackageInCurrentRegistrySource(InAssetData.PackageName)
```

<a id="sym-162861"></a>

## SAssetAuditBrowser::OnAssetSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 890 · function

```
void SAssetAuditBrowser::OnAssetSelected(const FAssetData & InAssetData)
```

AST · строки 890–892

```
891 Пустое тело функции.
```

<a id="sym-162862"></a>

## SAssetAuditBrowser::GenerateSourceComboItem

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 894 · function

```
TSharedRef<SWidget> SAssetAuditBrowser::GenerateSourceComboItem(TSharedPtr<FString> InItem)
```

AST · строки 894–897

```
896 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem))
```

<a id="sym-162863"></a>

## SAssetAuditBrowser::HandleSourceComboChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 899 · function

```
void SAssetAuditBrowser::HandleSourceComboChanged(TSharedPtr<FString> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 899–906

```
901 Если (Item.IsValid())
904   Вызывает EditorModule->SetCurrentRegistrySource(*Item)
```

<a id="sym-162864"></a>

## SAssetAuditBrowser::GetSourceComboText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 908 · function

```
FText SAssetAuditBrowser::GetSourceComboText() const
```

AST · строки 908–916

```
910 Если (CurrentRegistrySource)
912   Возвращает FText::FromString(CurrentRegistrySource->SourceName)
915 Возвращает FText::GetEmpty()
```

<a id="sym-162865"></a>

## SAssetAuditBrowser::SetCurrentRegistrySource

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 918 · function

```
void SAssetAuditBrowser::SetCurrentRegistrySource(const FAssetManagerEditorRegistrySource * RegistrySource)
```

AST · строки 918–949

```
920 Записывает в CurrentRegistrySource значение RegistrySource
922 Если (CurrentRegistrySource->bIsEditor)
924   Вызывает RegistrySourceTimeText->SetText(LOCTEXT("AssetRegistryTimestampEditor", "Preview data"))
926 Иначе
928   Если (CurrentRegistrySource->SourceTimestamp.Len() == 0)
930     Вызывает RegistrySourceTimeText->SetText(LOCTEXT("AssetRegistryTimestampError", "Unable to get AssetRegistry.bin timestamp (recook?)"))
932   Иначе
934     Вызывает RegistrySourceTimeText->SetText(FText::Format(LOCTEXT("AssetRegistryTimestampFormat", "AssetRegistry.bin from {0}"), FText::FromString(CurrentRegistrySource->SourceTimestamp)))
939 Объявляет — TArray<const FAssetManagerEditorRegistrySource*> AvailableSources;
940 Вызывает IAssetManagerEditorModule::Get().GetAvailableRegistrySources(AvailableSources)
941 Вызывает SourceComboList.Reset()
943 Перебор — for (const FAssetManagerEditorRegistrySource* ValidSource : AvailableSources)
945   Вызывает SourceComboList.Add(MakeShared<FString>(ValidSource->SourceName))
948 Вызывает RefreshAssetView()
```

<a id="sym-162866"></a>

## SAssetAuditBrowser::OnClose

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.cpp, строка 951 · function

```
void SAssetAuditBrowser::OnClose()
```

AST · строки 951–953

```
952 Пустое тело функции.
```

<a id="sym-162867"></a>

## SAssetAuditBrowser::SLATE_BEGIN_ARGS

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 21 · function

```
SAssetAuditBrowser::SLATE_BEGIN_ARGS(SAssetAuditBrowser)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-162868"></a>

## SAssetAuditBrowser::Construct

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 26 · prototype

```
void SAssetAuditBrowser::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0163.md#sym-162832)

<a id="sym-162869"></a>

## SAssetAuditBrowser::~SAssetAuditBrowser

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 28 · prototype

```
SAssetAuditBrowser::~SAssetAuditBrowser()
```

[Разбор связанной реализации](symbols-0163.md#sym-162816)

<a id="sym-162870"></a>

## SAssetAuditBrowser::AddAssetsToList

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 31 · prototype

```
void SAssetAuditBrowser::AddAssetsToList(const TArray<FAssetData> & AssetsToView,bool bReplaceExisting)
```

[Разбор связанной реализации](symbols-0163.md#sym-162840)

Комментарий исходника

```
Adds assets to current management view
```

<a id="sym-162871"></a>

## SAssetAuditBrowser::AddAssetsToList

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 32 · prototype

```
void SAssetAuditBrowser::AddAssetsToList(const TArray<FSoftObjectPath> & AssetsToView,bool bReplaceExisting)
```

[Разбор связанной реализации](symbols-0163.md#sym-162839)

<a id="sym-162872"></a>

## SAssetAuditBrowser::AddAssetsToList

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 33 · prototype

```
void SAssetAuditBrowser::AddAssetsToList(const TArray<FAssetIdentifier> & AssetsToView,bool bReplaceExisting)
```

[Разбор связанной реализации](symbols-0163.md#sym-162841)

<a id="sym-162873"></a>

## SAssetAuditBrowser::AddAssetsToList

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 34 · prototype

```
void SAssetAuditBrowser::AddAssetsToList(const TArray<FName> & PackageNamesToView,bool bReplaceExisting)
```

[Разбор связанной реализации](symbols-0163.md#sym-162842)

<a id="sym-162874"></a>

## SAssetAuditBrowser::SetCurrentRegistrySource

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 37 · prototype

```
void SAssetAuditBrowser::SetCurrentRegistrySource(const FAssetManagerEditorRegistrySource * RegistrySource)
```

[Разбор связанной реализации](symbols-0163.md#sym-162865)

Комментарий исходника

```
Called when the current registry source changes
```

<a id="sym-162875"></a>

## SAssetAuditBrowser::OnClose

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 40 · prototype

```
void SAssetAuditBrowser::OnClose()
```

[Разбор связанной реализации](symbols-0163.md#sym-162866)

Комментарий исходника

```
Called when tab is closed
```

<a id="sym-162876"></a>

## SAssetAuditBrowser::OnKeyDown

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 43 · prototype

```
FReply SAssetAuditBrowser::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0163.md#sym-162836)

<a id="sym-162877"></a>

## SAssetAuditBrowser::OnDragOver

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 44 · prototype

```
FReply SAssetAuditBrowser::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0163.md#sym-162837)

<a id="sym-162878"></a>

## SAssetAuditBrowser::OnDrop

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 45 · prototype

```
FReply SAssetAuditBrowser::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0163.md#sym-162838)

<a id="sym-162879"></a>

## SAssetAuditBrowser::OnGetAssetContextMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 48 · prototype

```
TSharedPtr<SWidget> SAssetAuditBrowser::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-0163.md#sym-162817)

Комментарий исходника

```
Delegate that handles creation of context menu
```

<a id="sym-162880"></a>

## SAssetAuditBrowser::FindInContentBrowser

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 51 · prototype

```
void SAssetAuditBrowser::FindInContentBrowser() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162818)

Комментарий исходника

```
Delegates for context menu
```

<a id="sym-162881"></a>

## SAssetAuditBrowser::IsAnythingSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 52 · prototype

```
bool SAssetAuditBrowser::IsAnythingSelected() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162819)

<a id="sym-162882"></a>

## SAssetAuditBrowser::IsAnythingSelectedAndLoaded

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 53 · prototype

```
bool SAssetAuditBrowser::IsAnythingSelectedAndLoaded() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162820)

<a id="sym-162883"></a>

## SAssetAuditBrowser::OnRequestOpenAsset

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 54 · prototype

```
void SAssetAuditBrowser::OnRequestOpenAsset(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162823)

<a id="sym-162884"></a>

## SAssetAuditBrowser::EditSelectedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 56 · prototype

```
void SAssetAuditBrowser::EditSelectedAssets() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162822)

<a id="sym-162885"></a>

## SAssetAuditBrowser::SaveSelectedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 57 · prototype

```
void SAssetAuditBrowser::SaveSelectedAssets() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162824)

<a id="sym-162886"></a>

## SAssetAuditBrowser::FindReferencesForSelectedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 58 · prototype

```
void SAssetAuditBrowser::FindReferencesForSelectedAssets() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162825)

<a id="sym-162887"></a>

## SAssetAuditBrowser::ShowSizeMapForSelectedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 59 · prototype

```
void SAssetAuditBrowser::ShowSizeMapForSelectedAssets() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162826)

<a id="sym-162888"></a>

## SAssetAuditBrowser::LoadSelectedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 60 · prototype

```
void SAssetAuditBrowser::LoadSelectedAssets() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162827)

<a id="sym-162889"></a>

## SAssetAuditBrowser::CanShowColumnForAssetRegistryTag

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 62 · prototype

```
bool SAssetAuditBrowser::CanShowColumnForAssetRegistryTag(FName AssetType,FName TagName) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162828)

<a id="sym-162890"></a>

## SAssetAuditBrowser::GetStringValueForCustomColumn

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 63 · prototype

```
FString SAssetAuditBrowser::GetStringValueForCustomColumn(FAssetData & AssetData,FName ColumnName) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162829)

<a id="sym-162891"></a>

## SAssetAuditBrowser::GetDisplayTextForCustomColumn

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 64 · prototype

```
FText SAssetAuditBrowser::GetDisplayTextForCustomColumn(FAssetData & AssetData,FName ColumnName) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162830)

<a id="sym-162892"></a>

## SAssetAuditBrowser::OnGetCustomSourceAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 65 · prototype

```
void SAssetAuditBrowser::OnGetCustomSourceAssets(const FARFilter & Filter,TArray<FAssetData> & OutAssets) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162831)

<a id="sym-162893"></a>

## SAssetAuditBrowser::GetSelectedPackages

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 68 · prototype

```
void SAssetAuditBrowser::GetSelectedPackages(const TArray<FAssetData> & Assets,TArray<UPackage * > & OutPackages) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162821)

Комментарий исходника

```
Populate supplied OutPackages with the packages for the supplied Assets array
```

<a id="sym-162894"></a>

## SAssetAuditBrowser::GetSelectedAssetIdentifiers

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 69 · prototype

```
void SAssetAuditBrowser::GetSelectedAssetIdentifiers(const TArray<FAssetData> & Assets,TArray<FAssetIdentifier> & OutAssetIdentifiers) const
```

Реализация для этой записи пока не установлена.

<a id="sym-162895"></a>

## SAssetAuditBrowser::OnGoForwardInHistory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 72 · prototype

```
FReply SAssetAuditBrowser::OnGoForwardInHistory()
```

[Разбор связанной реализации](symbols-0163.md#sym-162847)

Комментарий исходника

```
Single step forward in history
```

<a id="sym-162896"></a>

## SAssetAuditBrowser::OnGoBackInHistory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 75 · prototype

```
FReply SAssetAuditBrowser::OnGoBackInHistory()
```

[Разбор связанной реализации](symbols-0163.md#sym-162848)

Комментарий исходника

```
Single step back in history
```

<a id="sym-162897"></a>

## SAssetAuditBrowser::GoToHistoryIndex

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 78 · prototype

```
void SAssetAuditBrowser::GoToHistoryIndex(int32 InHistoryIdx)
```

[Разбор связанной реализации](symbols-0163.md#sym-162849)

Комментарий исходника

```
Jumps immediately to an index in the history if valid
```

<a id="sym-162898"></a>

## SAssetAuditBrowser::CanStepBackwardInHistory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 81 · prototype

```
bool SAssetAuditBrowser::CanStepBackwardInHistory() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162845)

Комментарий исходника

```
Returns TRUE if stepping backward in history is allowed
```

<a id="sym-162899"></a>

## SAssetAuditBrowser::CanStepForwardInHistory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 84 · prototype

```
bool SAssetAuditBrowser::CanStepForwardInHistory() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162846)

Комментарий исходника

```
Returns TRUE if stepping forward in history is allowed
```

<a id="sym-162900"></a>

## SAssetAuditBrowser::OnMouseDownHistory

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 91 · prototype

```
FReply SAssetAuditBrowser::OnMouseDownHistory(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TWeakPtr<SMenuAnchor> InMenuAnchor)
```

[Разбор связанной реализации](symbols-0163.md#sym-162843)

Комментарий исходника

```
Mouse down callback to display a history menu

@param InMenuAnchor		This is the anchor the menu will use for positioning
```

<a id="sym-162901"></a>

## SAssetAuditBrowser::CreateHistoryMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 100 · prototype

```
TSharedRef<SWidget> SAssetAuditBrowser::CreateHistoryMenu(bool bInBackHistory) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162844)

Комментарий исходника

```
Callback to create the history menu.

@param bInBackHistory		TRUE if the back history is requested, FALSE if the forward history is

@return						The menu widget displaying all available history
```

<a id="sym-162902"></a>

## SAssetAuditBrowser::GetHistoryVisibility

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 103 · prototype

```
EVisibility SAssetAuditBrowser::GetHistoryVisibility() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162859)

Комментарий исходника

```
Returns visible when not in a Blueprint mode
```

<a id="sym-162903"></a>

## SAssetAuditBrowser::HandleFilterAsset

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 106 · prototype

```
bool SAssetAuditBrowser::HandleFilterAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162860)

Комментарий исходника

```
Perform additional filtering
```

<a id="sym-162904"></a>

## SAssetAuditBrowser::OnAssetSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 108 · prototype

```
void SAssetAuditBrowser::OnAssetSelected(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0163.md#sym-162861)

<a id="sym-162905"></a>

## SAssetAuditBrowser::ClearAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 111 · prototype

```
FReply SAssetAuditBrowser::ClearAssets()
```

[Разбор связанной реализации](symbols-0163.md#sym-162851)

Комментарий исходника

```
Button callbacks
```

<a id="sym-162906"></a>

## SAssetAuditBrowser::AddChunks

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 112 · prototype

```
FReply SAssetAuditBrowser::AddChunks()
```

[Разбор связанной реализации](symbols-0163.md#sym-162852)

<a id="sym-162907"></a>

## SAssetAuditBrowser::RefreshAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 113 · prototype

```
FReply SAssetAuditBrowser::RefreshAssets()
```

[Разбор связанной реализации](symbols-0163.md#sym-162853)

<a id="sym-162908"></a>

## SAssetAuditBrowser::AddAssetsOfType

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 116 · prototype

```
void SAssetAuditBrowser::AddAssetsOfType(FPrimaryAssetType AssetType)
```

[Разбор связанной реализации](symbols-0163.md#sym-162854)

Комментарий исходника

```
Adds all assets of type
```

<a id="sym-162909"></a>

## SAssetAuditBrowser::AddManagedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 119 · prototype

```
void SAssetAuditBrowser::AddManagedAssets(FPrimaryAssetId AssetId)
```

[Разбор связанной реализации](symbols-0163.md#sym-162855)

Комментарий исходника

```
Adds all managed assets by an id
```

<a id="sym-162910"></a>

## SAssetAuditBrowser::AddManagedAssetsOfType

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 122 · prototype

```
void SAssetAuditBrowser::AddManagedAssetsOfType(FPrimaryAssetType AssetType)
```

[Разбор связанной реализации](symbols-0163.md#sym-162856)

Комментарий исходника

```
Adds all managed assets by by type. Useful to see how much size a primary asset type is using.
```

<a id="sym-162911"></a>

## SAssetAuditBrowser::AddAssetsOfClass

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 125 · prototype

```
void SAssetAuditBrowser::AddAssetsOfClass(UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0163.md#sym-162857)

Комментарий исходника

```
Adds all assets of a class
```

<a id="sym-162912"></a>

## SAssetAuditBrowser::CreateClassPicker

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 128 · prototype

```
TSharedRef<SWidget> SAssetAuditBrowser::CreateClassPicker()
```

[Разбор связанной реализации](symbols-0163.md#sym-162858)

Комментарий исходника

```
Generates a class picker combo button content
```

<a id="sym-162913"></a>

## SAssetAuditBrowser::GenerateSourceComboItem

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 131 · prototype

```
TSharedRef<SWidget> SAssetAuditBrowser::GenerateSourceComboItem(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0163.md#sym-162862)

Комментарий исходника

```
Platform combo box
```

<a id="sym-162914"></a>

## SAssetAuditBrowser::HandleSourceComboChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 132 · prototype

```
void SAssetAuditBrowser::HandleSourceComboChanged(TSharedPtr<FString> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0163.md#sym-162863)

<a id="sym-162915"></a>

## SAssetAuditBrowser::GetSourceComboText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 133 · prototype

```
FText SAssetAuditBrowser::GetSourceComboText() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162864)

<a id="sym-162916"></a>

## SAssetAuditBrowser::RefreshAssetView

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SAssetAuditBrowser.h, строка 136 · prototype

```
void SAssetAuditBrowser::RefreshAssetView()
```

[Разбор связанной реализации](symbols-0163.md#sym-162850)

Комментарий исходника

```
Refresh the asset view with a new filter
```

<a id="sym-162917"></a>

## SSizeMap::SSizeMap

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 35 · function

```
SSizeMap::SSizeMap()
```

AST · строки 35–42

```
36 Инициализирует — : TreeMapWidget(nullptr), RootTreeMapNode(new FTreeMapNodeData()), // @todo sizemap: Hard-coded thumbnail pool size. Not a big deal, but ideally move the constants elsewhere AssetThumbnailPool(new FAssetThumbnailPool(1024))
41 Пустое тело функции.
```

<a id="sym-162918"></a>

## SSizeMap::~SSizeMap

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 44 · function

```
SSizeMap::~SSizeMap()
```

Передаёт управление AssetThumbnailPool.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает AssetThumbnailPool.Reset()
```

<a id="sym-162919"></a>

## SSizeMap::OnZoomOut

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 49 · function

```
FReply SSizeMap::OnZoomOut()
```

AST · строки 49–56

```
51 Если (TreeMapWidget->ZoomOut())
53   Возвращает FReply::Handled()
55 Возвращает FReply::Unhandled()
```

<a id="sym-162920"></a>

## SSizeMap::CanZoomOut

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 58 · function

```
bool SSizeMap::CanZoomOut() const
```

Возвращает результат TreeMapWidget->CanZoomOut без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает TreeMapWidget->CanZoomOut()
```

<a id="sym-162921"></a>

## SSizeMap::GenerateSizeTypeComboItem

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 63 · function

```
TSharedRef<SWidget> SSizeMap::GenerateSizeTypeComboItem(TSharedPtr<FName> InItem) const
```

AST · строки 63–66

```
65 Возвращает SNew(STextBlock).Text(GetSizeTypeText(*InItem.Get()))
```

<a id="sym-162922"></a>

## SSizeMap::HandleSizeTypeComboChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 68 · function

```
void SSizeMap::HandleSizeTypeComboChanged(TSharedPtr<FName> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 68–79

```
70 Вызывает FSlateApplication::Get().DismissAllMenus()
72 Если (USizeMapSettings* SizeMapSettings = GetMutableDefault<USizeMapSettings>())
74   Записывает в SizeMapSettings->SizeType значение *Item.Get()
75   Вызывает SizeMapSettings->SaveConfig()
78 Вызывает RefreshMap()
```

<a id="sym-162923"></a>

## SSizeMap::GetSizeTypeComboText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 81 · function

```
FText SSizeMap::GetSizeTypeComboText() const
```

AST · строки 81–84

```
83 Возвращает GetSizeTypeText(GetDefault<USizeMapSettings>()->SizeType)
```

<a id="sym-162924"></a>

## SSizeMap::GetSizeTypeText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 86 · function

```
FText SSizeMap::GetSizeTypeText(FName SizeType) const
```

AST · строки 86–97

```
88 Если (SizeType == IAssetManagerEditorModule::ResourceSizeName)
90   Возвращает LOCTEXT("ResourceSize", "Memory Size")
92 Иначе
92   Если (SizeType == IAssetManagerEditorModule::DiskSizeName)
94     Возвращает LOCTEXT("DiskSize", "Disk Size")
96 Возвращает FText::GetEmpty()
```

<a id="sym-162925"></a>

## SSizeMap::IsSizeTypeEnabled

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 99 · function

```
bool SSizeMap::IsSizeTypeEnabled() const
```

AST · строки 99–102

```
101 Возвращает CurrentRegistrySource && CurrentRegistrySource->bIsEditor
```

<a id="sym-162926"></a>

## SSizeMap::GetOverviewText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 104 · function

```
FText SSizeMap::GetOverviewText() const
```

AST · строки 104–107

```
106 Возвращает OverviewText
```

<a id="sym-162927"></a>

## SSizeMap::GenerateDependencyTypeComboItem

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 109 · function

```
TSharedRef<SWidget> SSizeMap::GenerateDependencyTypeComboItem(TSharedPtr<ESizeMapDependencyType> InItem) const
```

AST · строки 109–112

```
111 Возвращает SNew(STextBlock).Text(GetDependencyTypeText(*InItem.Get()))
```

<a id="sym-162928"></a>

## SSizeMap::HandleDependencyTypeComboChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 114 · function

```
void SSizeMap::HandleDependencyTypeComboChanged(TSharedPtr<ESizeMapDependencyType> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 114–123

```
116 Если (USizeMapSettings* SizeMapSettings = GetMutableDefault<USizeMapSettings>())
118   Записывает в SizeMapSettings->DependencyType значение *Item.Get()
119   Вызывает SizeMapSettings->SaveConfig()
122 Вызывает RefreshMap()
```

<a id="sym-162929"></a>

## SSizeMap::GetDependencyTypeComboText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 125 · function

```
FText SSizeMap::GetDependencyTypeComboText() const
```

AST · строки 125–128

```
127 Возвращает GetDependencyTypeText(GetDefault<USizeMapSettings>()->DependencyType)
```

<a id="sym-162930"></a>

## SSizeMap::GetDependencyTypeText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 130 · function

```
FText SSizeMap::GetDependencyTypeText(ESizeMapDependencyType DependencyType) const
```

AST · строки 130–143

```
132 Выбор ветви — switch (DependencyType)
134   Ветка ESizeMapDependencyType::All
135     Возвращает LOCTEXT("DependencyType_All", "All")
136   Ветка ESizeMapDependencyType::Game
137     Возвращает LOCTEXT("DependencyType_Game", "Game")
138   Ветка ESizeMapDependencyType::EditorOnly
139     Возвращает LOCTEXT("DependencyType_Editor", "Editor Only")
140   Ветка default
141     Возвращает FText::GetEmpty()
```

<a id="sym-162931"></a>

## SSizeMap::GenerateSourceComboItem

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 145 · function

```
TSharedRef<SWidget> SSizeMap::GenerateSourceComboItem(TSharedPtr<FString> InItem) const
```

AST · строки 145–148

```
147 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem))
```

<a id="sym-162932"></a>

## SSizeMap::HandleSourceComboChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 150 · function

```
void SSizeMap::HandleSourceComboChanged(TSharedPtr<FString> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 150–156

```
152 Если (Item.IsValid())
154   Вызывает EditorModule->SetCurrentRegistrySource(*Item)
```

<a id="sym-162933"></a>

## SSizeMap::GetSourceComboText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 158 · function

```
FText SSizeMap::GetSourceComboText() const
```

AST · строки 158–165

```
160 Если (CurrentRegistrySource)
162   Возвращает FText::FromString(CurrentRegistrySource->SourceName)
164 Возвращает FText::GetEmpty()
```

<a id="sym-162934"></a>

## SSizeMap::GeneratePluginComboItem

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 167 · function

```
TSharedRef<SWidget> SSizeMap::GeneratePluginComboItem(TSharedPtr<FString> InItem) const
```

AST · строки 167–173

```
169 Объявляет — const FText DisplayText = InItem->IsEmpty() ? LOCTEXT("PluginFilter_None", "None") : FText::FromString(*InItem);
172 Возвращает SNew(STextBlock).Text(DisplayText)
```

<a id="sym-162935"></a>

## SSizeMap::HandlePluginComboChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 175 · function

```
void SSizeMap::HandlePluginComboChanged(TSharedPtr<FString> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 175–185

```
177 Если (Item.IsValid())
179   Записывает в CurrentPluginSelection значение *Item
180   Если (!CurrentPluginSelection.IsEmpty())
182     Вызывает SetRootAssetIdentifiersFromPlugin(CurrentPluginSelection)
```

<a id="sym-162936"></a>

## SSizeMap::GetPluginComboText

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 187 · function

```
FText SSizeMap::GetPluginComboText() const
```

AST · строки 187–192

```
189 Возвращает CurrentPluginSelection.IsEmpty() ? LOCTEXT("PluginFilter_None", "None") : FText::FromString(CurrentPluginSelection)
```

<a id="sym-162937"></a>

## SSizeMap::SetRootAssetIdentifiersFromPlugin

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 194 · function

```
void SSizeMap::SetRootAssetIdentifiersFromPlugin(const FString & PluginName)
```

AST · строки 194–225

```
196 Объявляет — TSet<FString> AllPluginNames;
198 Вызывает AllPluginNames.Add(PluginName)
201 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
202 Объявляет — FARFilter Filter;
203 Записывает в Filter.bRecursivePaths значение true
204 Перебор — for (const FString& Name : AllPluginNames)
206   Объявляет — TSharedPtr<IPlugin> Plugin = PluginManager.FindPlugin(Name);
207   Если (!Plugin.IsValid() || !Plugin->CanContainContent())
209     Переходит к следующей итерации — continue;
211   Вызывает Filter.PackagePaths.Add(FName(FString::Printf(TEXT("/%s/"), *Plugin->GetName())))
214 Объявляет — TArray<FAssetData> FoundAssets;
215 Вызывает CurrentRegistrySource->GetAssets(Filter, FoundAssets)
216 Объявляет — TSet<FAssetIdentifier> AssetIdentifiers;
217 Вызывает AssetIdentifiers.Reserve(FoundAssets.Num())
218 Перебор — for (const FAssetData& Asset : FoundAssets)
220   Вызывает AssetIdentifiers.Add(FAssetIdentifier(Asset.PackageName))
224 Вызывает SetRootAssetIdentifiers(AssetIdentifiers.Array())
```

<a id="sym-162938"></a>

## SSizeMap::Construct

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 227 · function

```
void SSizeMap::Construct(const FArguments & InArgs)
```

AST · строки 227–457

```
229 Объявляет — IAssetManagerEditorModule& ManagerEditorModule = IAssetManagerEditorModule::Get();
230 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
231 Записывает в AssetRegistry значение &AssetRegistryModule.Get()
232 Записывает в AssetManager значение &UAssetManager::Get()
233 Записывает в EditorModule значение &IAssetManagerEditorModule::Get()
235 Вызывает SizeTypeComboList.Add(MakeShared<FName>(IAssetManagerEditorModule::DiskSizeName))
236 Вызывает SizeTypeComboList.Add(MakeShared<FName>(IAssetManagerEditorModule::ResourceSizeName))
238 Вызывает DependencyTypeComboList.Add(MakeShared<ESizeMapDependencyType>(ESizeMapDependencyType::All))
239 Вызывает DependencyTypeComboList.Add(MakeShared<ESizeMapDependencyType>(ESizeMapDependencyType::Game))
240 Вызывает DependencyTypeComboList.Add(MakeShared<ESizeMapDependencyType>(ESizeMapDependencyType::EditorOnly))
243 Вызывает PluginComboList.Add(MakeShared<FString>(TEXT("")))
245 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
246 Объявляет — TArray<TSharedRef<IPlugin>> EnabledPlugins = PluginManager.GetEnabledPluginsWithContent();
247 Вызывает EnabledPlugins.Sort([](const TSharedRef<IPlugin>& A, const TSharedRef<IPlugin>& B) { return A->GetName() < B->GetName(); })
251 Перебор — for (const TSharedRef<IPlugin>& Plugin : EnabledPlugins)
253   Вызывает PluginComboList.Add(MakeShared<FString>(Plugin->GetName()))
257 Записывает в Commands значение MakeShareable(new FUICommandList())
259 Вызывает Commands->MapAction( FGlobalEditorCommonCommands::Get().FindInContentBrowser, FExecuteAction::CreateSP(this, &SSizeMap::FindInContentBrowser), FCanExecuteAction::CreateSP(this, &SSizeMap::IsAnythingSelected))
264 Вызывает Commands->MapAction( FAssetManagerEditorCommands::Get().OpenSelectedInAssetEditor, FExecuteAction::CreateSP(this, &SSizeMap::EditSelectedAssets), FCanExecuteAction::CreateSP(this, &SSizeMap::IsAnythingSelected))
269 Вызывает Commands->MapAction( FAssetManagerEditorCommands::Get().ViewReferences, FExecuteAction::CreateSP(this, &SSizeMap::FindReferencesForSelectedAssets), FCanExecuteAction::CreateSP(this, &SSizeMap::IsAnythingSelected))
274 Вызывает Commands->MapAction( FAssetManagerEditorCommands::Get().ViewAssetAudit, FExecuteAction::CreateSP(this, &SSizeMap::ShowAssetAuditForSelectedAssets), FCanExecuteAction::CreateSP(this, &SSizeMap::IsAnythingSelected))
279 Вызывает Commands->MapAction( FAssetManagerEditorCommands::Get().AuditReferencedObjects, FExecuteAction::CreateSP(this, &SSizeMap::ShowAssetAuditForReferencedAssets))
283 Вызывает Commands->MapAction( FAssetManagerEditorCommands::Get().MakeLocalCollectionWithDependencies, FExecuteAction::CreateSP(this, &SSizeMap::MakeCollectionWithDependencies, ECollectionShareType::CST_Local), FCanExecuteAction::CreateSP(this, &SSizeMap::CanMakeCollectionWithDependencies, ECollectionShareType::CST_Local))
288 Вызывает Commands->MapAction( FAssetManagerEditorCommands::Get().MakePrivateCollectionWithDependencies, FExecuteAction::CreateSP(this, &SSizeMap::MakeCollectionWithDependencies, ECollectionShareType::CST_Private), FCanExecuteAction::CreateSP(this, &SSizeMap::CanMakeCollectionWithDependencies, ECollectionShareType::CST_Private))
293 Вызывает Commands->MapAction( FAssetManagerEditorCommands::Get().MakeSharedCollectionWithDependencies, FExecuteAction::CreateSP(this, &SSizeMap::MakeCollectionWithDependencies, ECollectionShareType::CST_Shared), FCanExecuteAction::CreateSP(this, &SSizeMap::CanMakeCollectionWithDependencies, ECollectionShareType::CST_Shared))
298 Вызывает Commands->MapAction( FAssetManagerEditorCommands::Get().CopyPaths, FExecuteAction::CreateSP(this, &SSizeMap::CopyPackageName), FCanExecuteAction::CreateSP(this, &SSizeMap::IsAnythingSelected))
303 Записывает в CurrentRegistrySource значение EditorModule->GetCurrentRegistrySource(false)
304 Записывает в bMemorySizeCached значение false
306 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .OnClicked(this, &SSizeMap::OnZoomOut) .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .ButtonStyle(FAppStyle::Get(), "FlatButton") .ContentPadding(FMargin(1, 0)) .IsEnabled(this, &SSizeMap::CanZoomOut) .ToolTipText(LOCTEXT("Backward_Tooltip", "Zoom Out, Mouse Wheel also works")) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FText::FromString(FString(TEXT("\xf060"))) /*fa-arrow-left*/) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") .Text(this, &SSizeMap::GetOverviewText) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.f) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("DependencyType_Label", "Dependencies to Display:")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.f) .AutoWidth() [ SAssignNew(DependencyTypeComboBoxWidget, SComboBox<TSharedPtr<ESizeMapDependencyType>>) .OptionsSource(&DependencyTypeComboList) .OnGenerateWidget(this, &SSizeMap::GenerateDependencyTypeComboItem) .OnSelectionChanged(this, &SSizeMap::HandleDependencyTypeComboChanged) .ToolTipText(LOCTEXT("DependencyType_Tooltip", "Changes which dependencies are considered in the size calculation")) [ SNew(STextBlock) .Text(this, &SSizeMap::GetDependencyTypeComboText) ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.f) .AutoWidth() [ SNew(STextBlock) .ToolTipText(LOCTEXT("Platform_Tooltip", "Select which platform to display size data for. Platforms are only available if a cooked DevelopmentAssetRegistry.bin exists in Saved/Cooked/[Platform]/Metadata.")) .Text(LOCTEXT("PlatformLabel", "Selected Platform: ")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.f) .AutoWidth() [ SAssignNew(SourceComboBoxWidget, SComboBox<TSharedPtr<FString>>) .OptionsSource(&SourceComboList) .OnGenerateWidget(this, &SSizeMap::GenerateSourceComboItem) .OnSelectionChanged(this, &SSizeMap::HandleSourceComboChanged) [ SNew(STextBlock) .Text(this, &SSizeMap::GetSourceComboText) ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.f) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("SizeToDisplay", "Size to Display:")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.f) .AutoWidth() [ SAssignNew(SizeTypeComboBoxWidget, SComboBox<TSharedPtr<FName>>) .OptionsSource(&SizeTypeComboList) .OnGenerateWidget(this, &SSizeMap::GenerateSizeTypeComboItem) .OnSelectionChanged(this, &SSizeMap::HandleSizeTypeComboChanged) .IsEnabled(this, &SSizeMap::IsSizeTypeEnabled) .ToolTipText(LOCTEXT("SizeType_Tooltip", "Change to display disk size or memory size, memory size is only available for editor data")) [ SNew(STextBlock) .Text(this, &SSizeMap::GetSizeTypeComboText) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(STextBlock) .Text(LOCTEXT("PluginFilter_Label", "Plugin Filter:")) .ToolTipText(LOCTEXT("PluginFilter_Tooltip", "Select a plugin to use as the size map root. All assets from the selected plugin will be shown.")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SAssignNew(PluginComboBoxWidget, SComboBox<TSharedPtr<FString>>) .OptionsSource(&PluginComboList) .OnGenerateWidget(this, &SSizeMap::GeneratePluginComboItem) .OnSelectionChanged(this, &SSizeMap::HandlePluginComboChanged) .ToolTipText(LOCTEXT("PluginFilter_Combo_Tooltip", "Select a plugin. All assets from this plugin will replace the current size map roots.")) [ SNew(STextBlock) .Text(this, &SSizeMap::GetPluginComboText) ] ] ] +SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(TreeMapWidget, STreeMap, RootTreeMapNode.ToSharedRef(), nullptr) .OnTreeMapNodeRightClicked(this, &SSizeMap::OnTreeMapNodeRightClicked) ] ]
456 Вызывает EditorModule->RefreshRegistryData()
```

<a id="sym-162939"></a>

## SSizeMap::Construct::__anon3a0090b50102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 248 · function

```
SSizeMap::Construct::__anon3a0090b50102(const TSharedRef<IPlugin>& A, const TSharedRef<IPlugin>& B)
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — []
249 Возвращает A->GetName() < B->GetName()
```

<a id="sym-162940"></a>

## SSizeMap::OnKeyDown

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 459 · function

```
FReply SSizeMap::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 459–466

```
461 Если (Commands.IsValid() && Commands->ProcessCommandBindings(InKeyEvent))
463   Возвращает FReply::Handled()
465 Возвращает FReply::Unhandled()
```

<a id="sym-162941"></a>

## SSizeMap::OnDragOver

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 468 · function

```
FReply SSizeMap::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 468–479

```
470 Объявляет — bool bIsDragSupported = false;
472 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
473 Если (Operation.IsValid() && Operation->IsOfType<FAssetDragDropOp>())
475   Записывает в bIsDragSupported значение true
478 Возвращает bIsDragSupported ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-162942"></a>

## SSizeMap::OnDrop

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 481 · function

```
FReply SSizeMap::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 481–500

```
483 Объявляет — bool bWasDropHandled = false;
484 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
486 Если (Operation.IsValid())
488   Если (Operation->IsOfType<FAssetDragDropOp>())
490     Объявляет — const FAssetDragDropOp& DragDropOp = *StaticCastSharedPtr<FAssetDragDropOp>(Operation);
491     Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
493     Вызывает IAssetManagerEditorModule::ExtractAssetIdentifiersFromAssetDataList(DragDropOp.GetAssets(), AssetIdentifiers)
494     Вызывает SetRootAssetIdentifiers(AssetIdentifiers)
495     Записывает в bWasDropHandled значение true
499 Возвращает bWasDropHandled ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-162943"></a>

## SSizeMap::SetRootAssetIdentifiers

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 502 · function

```
void SSizeMap::SetRootAssetIdentifiers(const TArray<FAssetIdentifier> & NewRootAssetIdentifiers)
```

AST · строки 502–509

```
504 Записывает в bMemorySizeCached значение false
505 Вызывает RootAssetIdentifiers.Reset()
506 Вызывает RootAssetIdentifiers.Append(NewRootAssetIdentifiers)
508 Вызывает RefreshMap()
```

<a id="sym-162944"></a>

## SSizeMap::SetCurrentRegistrySource

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 511 · function

```
void SSizeMap::SetCurrentRegistrySource(const FAssetManagerEditorRegistrySource * RegistrySource)
```

AST · строки 511–539

```
513 Если (CurrentRegistrySource != RegistrySource)
515   Записывает в CurrentRegistrySource значение RegistrySource
516   Записывает в bMemorySizeCached значение false
517   Если (!IsSizeTypeEnabled())
520     Записывает в GetMutableDefault<USizeMapSettings>()->SizeType значение IAssetManagerEditorModule::DiskSizeName
521     Вызывает SizeTypeComboBoxWidget->ClearSelection()
526 Объявляет — TArray<const FAssetManagerEditorRegistrySource*> AvailableSources;
527 Вызывает EditorModule->GetAvailableRegistrySources(AvailableSources)
528 Вызывает SourceComboList.Reset()
529 Перебор — for (const FAssetManagerEditorRegistrySource* ValidSource : AvailableSources)
531   Вызывает SourceComboList.Add(MakeShared<FString>(ValidSource->SourceName))
533 Если (SourceComboBoxWidget.IsValid())
535   Вызывает SourceComboBoxWidget->RefreshOptions()
538 Вызывает RefreshMap()
```

<a id="sym-162945"></a>

## SizeMapInternals::FAssetReferenceFinder::FAssetReferenceFinder

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 547 · function

```
SizeMapInternals::FAssetReferenceFinder::FAssetReferenceFinder(UObject * Object)
```

AST · строки 547–555

```
549 Записывает в ArIsObjectReferenceCollector значение true
550 Записывает в ArIgnoreOuterRef значение true
552 Вызывает check(Object != nullptr)
553 Вызывает AllVisitedObjects.Add(Object)
554 Вызывает Object->Serialize(*this)
```

<a id="sym-162946"></a>

## SizeMapInternals::FAssetReferenceFinder::operator <<

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 557 · function

```
FArchive & SizeMapInternals::FAssetReferenceFinder::operator <<(UObject * & Object)
```

Границы Ctags · строки 557–591

```
560 Объявляет — const bool bIsValidObject = IsValid(Object) && // Object should be valid !Object->HasAnyFlags(RF_Transient);
563 Если (bIsValidObject)
566   Если (!AllVisitedObjects.Contains(Object))
568     Вызывает AllVisitedObjects.Add(Object)
570     Объявляет — const bool bIsAsset = Object->GetOuter() != nullptr && // Not a package itself (such as a script package like '/Script/Engine') Object->GetOuter()->IsA(UPackage::StaticClass()) && // Only want outer assets (these should be the only public assets, anyway) Object->HasAllFlags(RF_Public);
575     Если (bIsAsset)
577       Вызывает ReferencedAssets.Add(Object)
579     Иначе
582       Вызывает Object->Serialize(*this)
585       Вызывает AllVisitedObjects.Add(Object->GetClass())
586       Вызывает Object->GetClass()->Serialize(*this)
590 Возвращает *this
```

<a id="sym-162947"></a>

## SizeMapInternals::FAssetReferenceFinder::GetReferencedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 593 · function

```
TSet<UObject * > & SizeMapInternals::FAssetReferenceFinder::GetReferencedAssets()
```

Границы Ctags · строки 593–596

```
595 Возвращает ReferencedAssets
```

<a id="sym-162948"></a>

## SizeMapInternals::MakeBestSizeString

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 608 · function

```
FString SizeMapInternals::MakeBestSizeString(const SIZE_T SizeInBytes,const bool bHasKnownSize)
```

AST · строки 608–641

```
610 Объявляет — FText SizeText;
612 Если (SizeInBytes < 1000)
615   Записывает в SizeText значение FText::AsMemory(SizeInBytes)
617 Иначе
620   Объявляет — FNumberFormattingOptions NumberFormattingOptions;
621   Записывает в NumberFormattingOptions.MaximumFractionalDigits значение 1
622   Записывает в NumberFormattingOptions.MinimumFractionalDigits значение 0
623   Записывает в NumberFormattingOptions.MinimumIntegralDigits значение 1
625   Записывает в SizeText значение FText::AsMemory(SizeInBytes, &NumberFormattingOptions)
628 Если (!bHasKnownSize)
630   Если (SizeInBytes == 0)
632     Записывает в SizeText значение LOCTEXT("UnknownSize", "unknown size")
634   Иначе
636     Записывает в SizeText значение FText::Format(LOCTEXT("UnknownSizeButAtLeastThisBigFmt", "at least {0}"), SizeText)
640 Возвращает SizeText.ToString()
```

<a id="sym-162949"></a>

## SSizeMap::GatherDependenciesRecursively

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 644 · function

```
void SSizeMap::GatherDependenciesRecursively(TSharedPtr<FAssetThumbnailPool> & InAssetThumbnailPool,TMap<FAssetIdentifier,TSharedPtr<FTreeMapNodeData>> & VisitedAssetIdentifiers,const TSet<FAssetIdentifier> & AssetIdentifiers,const FPrimaryAssetId & FilterPrimaryAsset,const TSharedPtr<FTreeMapNodeData> & Node,TSharedPtr<FTreeMapNodeData> & SharedRootNode,int32 & NumAssetsWhichFailedToLoad)
```

AST · строки 644–883

```
646 Если (!CurrentRegistrySource->HasRegistry())
648   Завершает вызов без значения
650 Перебор — for (const FAssetIdentifier& AssetIdentifier : AssetIdentifiers)
652   Объявляет — FName AssetPackageName = AssetIdentifier.IsPackage() ? AssetIdentifier.PackageName : NAME_None;
653   Объявляет — FString AssetPackageNameString = (AssetPackageName != NAME_None) ? AssetPackageName.ToString() : FString();
654   Объявляет — FPrimaryAssetId AssetPrimaryId = AssetIdentifier.GetPrimaryAssetId();
655   Объявляет — int32 ChunkId = UAssetManager::ExtractChunkIdFromPrimaryAssetId(AssetPrimaryId);
656   Объявляет — int32 FilterChunkId = UAssetManager::ExtractChunkIdFromPrimaryAssetId(FilterPrimaryAsset);
657   Объявляет — const FAssetManagerChunkInfo* FilterChunkInfo = FilterChunkId != INDEX_NONE ? CurrentRegistrySource->ChunkAssignments.Find(FilterChunkId) : nullptr;
660   Если (AssetPackageName == NAME_None && !AssetPrimaryId.IsValid())
662     Переходит к следующей итерации — continue;
666   Если (AssetPackageNameString.StartsWith(TEXT("/Script/")))
668     Переходит к следующей итерации — continue;
673   Если (VisitedAssetIdentifiers.Contains(AssetIdentifier))
677     Объявляет — TSharedPtr<FTreeMapNodeData> ExistingNode = VisitedAssetIdentifiers[AssetIdentifier];
682     Если (ExistingNode->Parent != SharedRootNode.Get())
687       Объявляет — FTreeMapNodeData* ExistingNodeParent = ExistingNode->Parent;
688       Вызывает check(ExistingNodeParent != nullptr)
689       Объявляет — const bool bExistingNodeIsAtRootLevel = ExistingNodeParent->Parent == nullptr || RootAssetIdentifiers.Contains(AssetIdentifier);
690       Если (!bExistingNodeIsAtRootLevel)
695         Объявляет — FTreeMapNodeData* MyParentNode = Node.Get();
696         Вызывает check(MyParentNode != nullptr)
697         Объявляет — FTreeMapNodeData* MyRootLevelAssetNode = MyParentNode;
698         Цикл с условием — while (MyRootLevelAssetNode->Parent != nullptr && MyRootLevelAssetNode->Parent->Parent != nullptr)
700           Записывает в MyRootLevelAssetNode значение MyRootLevelAssetNode->Parent
702         Если (MyRootLevelAssetNode->Parent == nullptr)
705           Записывает в MyRootLevelAssetNode значение nullptr
709         Объявляет — FTreeMapNodeData* ExistingNodeRootLevelAssetNode = ExistingNodeParent;
710         Цикл с условием — while (ExistingNodeRootLevelAssetNode->Parent->Parent != nullptr)
712           Записывает в ExistingNodeRootLevelAssetNode значение ExistingNodeRootLevelAssetNode->Parent
716         Если (MyRootLevelAssetNode != ExistingNodeRootLevelAssetNode)
719           Если (!SharedRootNode.IsValid())
722             Объявляет — FTreeMapNodeData* RootNode = MyParentNode;
723             Цикл с условием — while (RootNode->Parent != nullptr)
725               Записывает в RootNode значение RootNode->Parent
728             Записывает в SharedRootNode значение MakeShareable(new FTreeMapNodeData())
729             Вызывает RootNode->Children.Add(SharedRootNode)
730             Записывает в SharedRootNode->Parent значение RootNode
734           Вызывает ExistingNode->Parent->Children.Remove(ExistingNode)
735           Вызывает SharedRootNode->Children.Add(ExistingNode)
736           Записывает в ExistingNode->Parent значение SharedRootNode.Get()
741   Иначе
745     Объявляет — FTreeMapNodeDataRef ChildTreeMapNode = MakeShareable(new FTreeMapNodeData());
746     Вызывает Node->Children.Add(ChildTreeMapNode)
747     Записывает в ChildTreeMapNode->Parent значение Node.Get()
749     Вызывает VisitedAssetIdentifiers.Add(AssetIdentifier, ChildTreeMapNode)
751     Объявляет — FNodeSizeMapData& NodeSizeMapData = NodeSizeMapDataMap.Add(ChildTreeMapNode);
754     Если (AssetPackageName != NAME_None)
756       Записывает в NodeSizeMapData.AssetData.AssetName значение AssetPackageName
757       Записывает в NodeSizeMapData.AssetData.AssetClassPath значение FTopLevelAssetPath(TEXT("/None"), *LOCTEXT("MissingAsset", "MISSING!").ToString())
759       Объявляет — FAssetData FoundData = CurrentRegistrySource->GetAssetByPackageName(AssetPackageName);
760       Если (FoundData.IsValid())
762         Записывает в NodeSizeMapData.AssetData значение MoveTemp(FoundData)
765     Иначе
767       Записывает в NodeSizeMapData.AssetData значение IAssetManagerEditorModule::CreateFakeAssetDataFromPrimaryAssetId(AssetPrimaryId)
770     Записывает в NodeSizeMapData.AssetSize значение 0
771     Записывает в NodeSizeMapData.bHasKnownSize значение false
772     Записывает в NodeSizeMapData.ExternalPackageCount значение 0
774     Если (NodeSizeMapData.AssetData.IsValid())
776       Объявляет — FAssetManagerDependencyQuery DependencyQuery = FAssetManagerDependencyQuery::None();
777       Если (AssetPackageName != NAME_None)
779         Записывает в DependencyQuery.Categories значение UE::AssetRegistry::EDependencyCategory::Package
780         Записывает в DependencyQuery.Flags значение UE::AssetRegistry::EDependencyQuery::Hard
782       Иначе
784         Записывает в DependencyQuery.Categories значение UE::AssetRegistry::EDependencyCategory::Manage
785         Записывает в DependencyQuery.Flags значение UE::AssetRegistry::EDependencyQuery::Direct
788       Если (GetDefault<USizeMapSettings>()->DependencyType == ESizeMapDependencyType::EditorOnly)
790         Обновляет DependencyQuery.Flags операцией |= с UE::AssetRegistry::EDependencyQuery::EditorOnly
792       Иначе
792         Если (GetDefault<USizeMapSettings>()->DependencyType == ESizeMapDependencyType::Game)
794           Обновляет DependencyQuery.Flags операцией |= с UE::AssetRegistry::EDependencyQuery::Game
797       Объявляет — TArray<FAssetIdentifier> References;
799       Если (ChunkId != INDEX_NONE)
802         Объявляет — const FAssetManagerChunkInfo* FoundChunkInfo = CurrentRegistrySource->ChunkAssignments.Find(ChunkId);
803         Если (FoundChunkInfo)
805           Вызывает References.Append(FoundChunkInfo->ExplicitAssets.Array())
808       Иначе
810         Вызывает CurrentRegistrySource->GetDependencies(AssetIdentifier, References, DependencyQuery.Categories, DependencyQuery.Flags)
814       Вызывает IAssetManagerEditorModule::Get().FilterAssetIdentifiersForCurrentRegistrySource(References, DependencyQuery, true)
816       Объявляет — TSet<FAssetIdentifier> ReferencedAssetIdentifiers;
818       Перебор — for (FAssetIdentifier& FoundAssetIdentifier : References)
820         Если (FoundAssetIdentifier.IsPackage())
822           Объявляет — FName FoundPackageName = FoundAssetIdentifier.PackageName;
824           Если (FoundPackageName != NAME_None)
826             Если (FilterChunkId != INDEX_NONE)
828               Если (!FilterChunkInfo || !FilterChunkInfo->AllAssets.Contains(FoundPackageName))
831                 Переходит к следующей итерации — continue;
834             Иначе
834               Если (FilterPrimaryAsset.IsValid())
837                 Объявляет — TArray<FAssetIdentifier> Managers;
838                 Вызывает CurrentRegistrySource->GetReferencers(FoundAssetIdentifier, Managers, UE::AssetRegistry::EDependencyCategory::Manage)
840                 Если (!Managers.Contains(FilterPrimaryAsset))
842                   Переходит к следующей итерации — continue;
846             Вызывает ReferencedAssetIdentifiers.Add(FoundPackageName)
849         Иначе
851           Вызывает ReferencedAssetIdentifiers.Add(FoundAssetIdentifier)
854       Объявляет — int64 FoundSize = 0;
856       Если (AssetPackageName != NAME_None)
858         Если (EditorModule->GetIntegerValueForCustomColumn(NodeSizeMapData.AssetData, GetDefault<USizeMapSettings>()->SizeType, FoundSize, CurrentRegistrySource))
861           Записывает в NodeSizeMapData.AssetSize значение FoundSize
862           Записывает в NodeSizeMapData.bHasKnownSize значение true
865       Иначе
868         Записывает в NodeSizeMapData.bHasKnownSize значение true
872       Вызывает GatherExternalPackages(NodeSizeMapData.AssetData, AssetPackageName, ChildTreeMapNode, VisitedAssetIdentifiers)
875       Вызывает GatherDependenciesRecursively(InAssetThumbnailPool, VisitedAssetIdentifiers, ReferencedAssetIdentifiers, ChunkId != INDEX_NONE ? AssetPrimaryId : FilterPrimaryAsset, ChildTreeMapNode, SharedRootNode, NumAssetsWhichFailedToLoad)
877     Иначе
879       Операция — ++NumAssetsWhichFailedToLoad
```

<a id="sym-162950"></a>

## SSizeMap::GatherExternalPackages

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 885 · function

```
void SSizeMap::GatherExternalPackages(const FAssetData CurrentAssetData,FName AssetPackageName,TSharedRef<FTreeMapNodeData> ChildTreeMapNode,TMap<FAssetIdentifier,TSharedPtr<FTreeMapNodeData>> & VisitedAssetIdentifiers)
```

AST · строки 885–1008

```
887 Объявляет — auto GetExternalPackageSize = [this](const FAssetData& ExternalPackageAsset) -> int64 { int64 Size = 0; if (EditorModule->GetIntegerValueForCustomColumn(ExternalPackageAsset, GetDefault<USizeMapSettings>()->SizeType, Size, CurrentRegistrySource)) { return Size; } return 0; };
897 Объявляет — auto AddExternalPackageNode = [&](const FAssetData& ExternalPackageAsset, const TSharedPtr<FTreeMapNodeData>& ParentNode) { FAssetIdentifier AssetIdentifier(ExternalPackageAsset.PackageName); if (VisitedAssetIdentifiers.Contains(AssetIdentifier)) { return; } FTreeMapNodeDataRef TreeNode = MakeShareable(new FTreeMapNodeData()); ParentNode->Children.Add(TreeNode); TreeNode->Parent = ParentNode.Get(); VisitedAssetIdentifiers.Add(AssetIdentifier, TreeNode); FNodeSizeMapData& ExternalPackageNode = NodeSizeMapDataMap.Add(TreeNode); ExternalPackageNode.AssetData = ExternalPackageAsset; ExternalPackageNode.AssetSize = GetExternalPackageSize(ExternalPackageAsset); ExternalPackageNode.bHasKnownSize = true; };
917 Если (CurrentRegistrySource->bIsEditor)
920   Объявляет — TArray<FAssetData> ExternalPackagesAssets;
922   Объявляет — FARFilter QueryFilter = FExternalObjectAndActorDependencyGatherer::GetQueryFilter(AssetPackageName);
923   Вызывает CurrentRegistrySource->GetAssets(QueryFilter, ExternalPackagesAssets)
927   Если (ExternalPackagesAssets.Num() > 0)
929     Объявляет — TMap<FTopLevelAssetPath, TArray<const FAssetData*>> ClassGroups;
930     Перебор — for (const FAssetData& ExternalPackageAsset : ExternalPackagesAssets)
932       Вызывает ClassGroups.FindOrAdd(ExternalPackageAsset.AssetClassPath).Add(&ExternalPackageAsset)
935     Перебор — for (const TPair<FTopLevelAssetPath, TArray<const FAssetData*>>& ClassGroup : ClassGroups)
937       Объявляет — const FTopLevelAssetPath ClassPath = ClassGroup.Key;
938       Объявляет — const TArray<const FAssetData*> Assets = ClassGroup.Value;
940       Объявляет — int64 GroupTotalSize = 0;
941       Перебор — for (const FAssetData* Asset : Assets)
943         Обновляет GroupTotalSize операцией += с GetExternalPackageSize(*Asset)
946       Объявляет — FTreeMapNodeDataRef GroupNode = MakeShareable(new FTreeMapNodeData());
947       Вызывает ChildTreeMapNode->Children.Add(GroupNode)
948       Записывает в GroupNode->Parent значение &ChildTreeMapNode.Get()
950       Объявляет — const FString ClassName = ClassPath.GetAssetName().ToString();
951       Записывает в GroupNode->Name значение FString::Printf(TEXT("%s  (%d %s, %s)"), *ClassName, Assets.Num(), Assets.Num() == 1 ? TEXT("package") : TEXT("packages"), *SizeMapInternals::MakeBestSizeString(GroupTotalSize, true))
952       Записывает в GroupNode->Size значение 0.0f
954       Перебор — for (const FAssetData* Asset : Assets)
956         Вызывает AddExternalPackageNode(*Asset, GroupNode)
961     Записывает в NodeSizeMapDataMap.FindChecked(ChildTreeMapNode).ExternalPackageCount значение ExternalPackagesAssets.Num()
964 Иначе
967   Объявляет — TArray<FAssetData> GeneratedAssets;
969   Объявляет — const FString GeneratedPath = AssetPackageName.ToString() / FPackageName::GetGeneratedPackageSubPath();
971   Объявляет — FARFilter GeneratedFilter;
972   Записывает в GeneratedFilter.bRecursivePaths значение true
973   Записывает в GeneratedFilter.bIncludeOnlyOnDiskAssets значение true
974   Вызывает GeneratedFilter.PackagePaths.Add(FName(*GeneratedPath))
976   Вызывает CurrentRegistrySource->GetAssets(GeneratedFilter, GeneratedAssets)
979   Если (GeneratedAssets.Num() > 0)
982     Объявляет — SIZE_T ChildrenTotalSize = 0;
983     Перебор — for (const FAssetData& GenAsset : GeneratedAssets)
985       Обновляет ChildrenTotalSize операцией += с GetExternalPackageSize(GenAsset)
989     Объявляет — FTreeMapNodeDataRef GeneratedGroupNode = MakeShareable(new FTreeMapNodeData());
990     Вызывает ChildTreeMapNode->Children.Add(GeneratedGroupNode)
991     Записывает в GeneratedGroupNode->Parent значение &ChildTreeMapNode.Get()
992     Записывает в GeneratedGroupNode->Name значение FString::Printf(TEXT("Generated Packages  (%d %s, %s)"), GeneratedAssets.Num(), GeneratedAssets.Num() == 1 ? TEXT("package") : TEXT("packages"), *SizeMapInternals::MakeBestSizeString(ChildrenTotalSize, true))
993     Записывает в GeneratedGroupNode->Size значение 0.0f
995     Перебор — for (const FAssetData& GenAsset : GeneratedAssets)
997       Вызывает AddExternalPackageNode(GenAsset, GeneratedGroupNode)
1002     Объявляет — FNodeSizeMapData& GeneratorPackageEntry = NodeSizeMapDataMap.FindChecked(ChildTreeMapNode);
1003     Записывает в GeneratorPackageEntry.ExternalPackageCount значение GeneratedAssets.Num()
1004     Обновляет GeneratorPackageEntry.AssetSize операцией -= с FMath::Min(GeneratorPackageEntry.AssetSize, ChildrenTotalSize)
```

<a id="sym-162951"></a>

## SSizeMap::GatherExternalPackages::__anon3a0090b50202

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 888 · function

```
int64 SSizeMap::GatherExternalPackages::__anon3a0090b50202(const FAssetData& ExternalPackageAsset)
```

Лямбда AST · строки 888–895

```
887 Захват лямбды — [this]
889 Объявляет — int64 Size = 0;
890 Если (EditorModule->GetIntegerValueForCustomColumn(ExternalPackageAsset, GetDefault<USizeMapSettings>()->SizeType, Size, CurrentRegistrySource))
892   Возвращает Size
894 Возвращает 0
```

<a id="sym-162952"></a>

## SSizeMap::GatherExternalPackages::__anon3a0090b50302

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 898 · function

```
SSizeMap::GatherExternalPackages::__anon3a0090b50302(const FAssetData& ExternalPackageAsset, const TSharedPtr<FTreeMapNodeData>& ParentNode)
```

Лямбда AST · строки 898–915

```
897 Захват лямбды — [&]
899 Объявляет — FAssetIdentifier AssetIdentifier(ExternalPackageAsset.PackageName);
900 Если (VisitedAssetIdentifiers.Contains(AssetIdentifier))
902   Завершает вызов без значения
905 Объявляет — FTreeMapNodeDataRef TreeNode = MakeShareable(new FTreeMapNodeData());
906 Вызывает ParentNode->Children.Add(TreeNode)
907 Записывает в TreeNode->Parent значение ParentNode.Get()
909 Вызывает VisitedAssetIdentifiers.Add(AssetIdentifier, TreeNode)
911 Объявляет — FNodeSizeMapData& ExternalPackageNode = NodeSizeMapDataMap.Add(TreeNode);
912 Записывает в ExternalPackageNode.AssetData значение ExternalPackageAsset
913 Записывает в ExternalPackageNode.AssetSize значение GetExternalPackageSize(ExternalPackageAsset)
914 Записывает в ExternalPackageNode.bHasKnownSize значение true
```

<a id="sym-162953"></a>

## SSizeMap::FinalizeNodesRecursively

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1010 · function

```
void SSizeMap::FinalizeNodesRecursively(TSharedPtr<FTreeMapNodeData> & Node,const TSharedPtr<FTreeMapNodeData> & SharedRootNode,int32 & TotalAssetCount,SIZE_T & TotalSize,bool & bAnyUnknownSizes)
```

AST · строки 1010–1198

```
1013 Объявляет — int32 SubtreeAssetCount = 0;
1014 Объявляет — SIZE_T SubtreeSize = 0;
1015 Объявляет — bool bAnyUnknownSizesInSubtree = false;
1017 Перебор — for (TSharedPtr<FTreeMapNodeData> ChildNode : Node->Children)
1019   Вызывает FinalizeNodesRecursively(ChildNode, SharedRootNode, SubtreeAssetCount, SubtreeSize, bAnyUnknownSizesInSubtree)
1022 Обновляет TotalAssetCount операцией += с SubtreeAssetCount
1023 Обновляет TotalSize операцией += с SubtreeSize
1024 Если (bAnyUnknownSizesInSubtree)
1026   Записывает в bAnyUnknownSizes значение true
1030 Если (Node == SharedRootNode)
1032   Записывает в Node->Name значение FString::Printf(TEXT("%s  (%s)"), *LOCTEXT("SharedGroupName", "*SHARED*").ToString(), *SizeMapInternals::MakeBestSizeString(SubtreeSize, !bAnyUnknownSizes))
1037   Записывает в Node->Size значение 0.0f
1039 Иначе
1039   Если (Node->Parent == nullptr)
1042     Записывает в Node->Size значение 0.0f
1044   Иначе
1044     Если (!NodeSizeMapDataMap.Contains(Node.ToSharedRef()))
1047       Записывает в Node->Size значение 0.0f
1049     Иначе
1052       Объявляет — FNodeSizeMapData NodeSizeMapData = NodeSizeMapDataMap.FindChecked(Node.ToSharedRef());
1053       Объявляет — FPrimaryAssetId PrimaryAssetId = IAssetManagerEditorModule::ExtractPrimaryAssetIdFromFakeAssetData(NodeSizeMapData.AssetData);
1055       Операция — ++TotalAssetCount
1056       Обновляет TotalSize операцией += с NodeSizeMapData.AssetSize
1058       Если (!NodeSizeMapData.bHasKnownSize)
1060         Записывает в bAnyUnknownSizes значение true
1064       Объявляет — const FSlateBrush* DefaultThumbnailSlateBrush;
1068       Объявляет — bool bIsClassType = false;
1069       Объявляет — const UClass* ThumbnailClass = FClassIconFinder::GetIconClassForAssetData(NodeSizeMapData.AssetData, &bIsClassType);
1070       Объявляет — const FName DefaultThumbnail = (bIsClassType) ? NAME_None : FName(*FString::Printf(TEXT("ClassThumbnail.%s"), *NodeSizeMapData.AssetData.AssetClassPath.GetAssetName().ToString()));
1071       Записывает в DefaultThumbnailSlateBrush значение FClassIconFinder::FindThumbnailForClass(ThumbnailClass, DefaultThumbnail)
1080       Если (PrimaryAssetId.IsValid())
1082         Записывает в Node->LogicalName значение PrimaryAssetId.ToString()
1084       Иначе
1086         Записывает в Node->LogicalName значение NodeSizeMapData.AssetData.PackageName.ToString()
1090       Объявляет — FString DisplayName;
1092       Объявляет — const FString PackageNameStr = NodeSizeMapData.AssetData.PackageName.ToString();
1093       Если (FPackageName::IsUnderGeneratedPackageSubPath(PackageNameStr))
1095         Записывает в DisplayName значение FPackageName::GetShortName(PackageNameStr)
1097       Иначе
1099         Записывает в DisplayName значение NodeSizeMapData.AssetData.AssetName.ToString()
1103       Если (Node->IsLeafNode())
1105         Записывает в Node->CenterText значение SizeMapInternals::MakeBestSizeString(NodeSizeMapData.AssetSize, NodeSizeMapData.bHasKnownSize)
1107         Записывает в Node->Size значение NodeSizeMapData.AssetSize
1110         Если (Node->Size == 0)
1112           Записывает в Node->Size значение 1
1116         Записывает в Node->BackgroundBrush значение DefaultThumbnailSlateBrush
1118         Если (PrimaryAssetId.IsValid())
1122           Записывает в Node->Name значение PrimaryAssetId.ToString()
1124         Иначе
1128           Записывает в Node->Name значение DisplayName
1129           Записывает в Node->Name2 значение NodeSizeMapData.AssetData.AssetClassPath.ToString()
1132       Иначе
1135         Записывает в Node->Size значение 0.0f
1137         Объявляет — const FString SizeString = SizeMapInternals::MakeBestSizeString(SubtreeSize + NodeSizeMapData.AssetSize, !bAnyUnknownSizesInSubtree && NodeSizeMapData.bHasKnownSize);
1140         Объявляет — FString ExternalPackageSuffix;
1141         Если (NodeSizeMapData.ExternalPackageCount > 0)
1143           Объявляет — const bool bIsCooked = CurrentRegistrySource && !CurrentRegistrySource->bIsEditor;
1144           Записывает в ExternalPackageSuffix значение FString::Printf(TEXT(", %d %s %s"), NodeSizeMapData.ExternalPackageCount, bIsCooked ? TEXT("generated") : TEXT("external"), NodeSizeMapData.ExternalPackageCount == 1 ? TEXT("package") : TEXT("packages"))
1147         Если (PrimaryAssetId.IsValid())
1149           Записывает в Node->Name значение FString::Printf(TEXT("%s  (%s%s)"), *PrimaryAssetId.ToString(), *SizeString, *ExternalPackageSuffix)
1154         Иначе
1157           Записывает в Node->Name значение FString::Printf(TEXT("%s  (%s, %s%s)"), *DisplayName, *NodeSizeMapData.AssetData.AssetClassPath.ToString(), *SizeString, *ExternalPackageSuffix)
1164         Объявляет — const bool bNeedsSelfNode = NodeSizeMapData.AssetSize > 0;
1165         Если (bNeedsSelfNode)
1168           Объявляет — FTreeMapNodeDataRef ChildSelfTreeMapNode = MakeShareable(new FTreeMapNodeData());
1169           Вызывает Node->Children.Add(ChildSelfTreeMapNode)
1170           Записывает в ChildSelfTreeMapNode->Parent значение Node.Get()
1173           Вызывает NodeSizeMapDataMap.Add(ChildSelfTreeMapNode, NodeSizeMapData)
1177           Записывает в ChildSelfTreeMapNode->Name значение LOCTEXT("SelfNodeLabel", "*SELF*").ToString()
1178           Записывает в ChildSelfTreeMapNode->Name2 значение NodeSizeMapData.AssetData.AssetClassPath.ToString()
1180           Записывает в ChildSelfTreeMapNode->CenterText значение SizeMapInternals::MakeBestSizeString(NodeSizeMapData.AssetSize, NodeSizeMapData.bHasKnownSize)
1181           Записывает в ChildSelfTreeMapNode->Size значение NodeSizeMapData.AssetSize
1184           Записывает в ChildSelfTreeMapNode->BackgroundBrush значение DefaultThumbnailSlateBrush
1192 Вызывает Node->Children.StableSort( [](const FTreeMapNodeDataPtr& A, const FTreeMapNodeDataPtr& B) { return A->Name < B->Name; } )
```

<a id="sym-162954"></a>

## SSizeMap::FinalizeNodesRecursively::__anon3a0090b50402

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1194 · function

```
SSizeMap::FinalizeNodesRecursively::__anon3a0090b50402(const FTreeMapNodeDataPtr& A, const FTreeMapNodeDataPtr& B)
```

Лямбда AST · строки 1194–1196

```
1193 Захват лямбды — []
1195 Возвращает A->Name < B->Name
```

<a id="sym-162955"></a>

## SSizeMap::RefreshMap

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1201 · function

```
void SSizeMap::RefreshMap()
```

AST · строки 1201–1315

```
1203 Если (AssetRegistry->IsLoadingAssets())
1206   Если (!AssetRegistry->OnFilesLoaded().IsBoundToObject(this))
1208     Вызывает AssetRegistry->OnFilesLoaded().AddSP(this, &SSizeMap::OnInitialAssetRegistrySearchComplete)
1210   Завершает вызов без значения
1213 Объявляет — bool bShowSlowTask = false;
1214 Если (GetDefault<USizeMapSettings>()->SizeType == IAssetManagerEditorModule::ResourceSizeName)
1216   Если (!bMemorySizeCached)
1218     Записывает в bMemorySizeCached значение true
1219     Записывает в bShowSlowTask значение true
1224 Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("ComputeMemorySizeSlowTask", "Finding Memory Size..."), bShowSlowTask);
1225 Вызывает SlowTask.MakeDialog()
1228 Вызывает RootTreeMapNode->Children.Empty()
1229 Вызывает NodeSizeMapDataMap.Empty()
1232 Объявляет — TMap<FAssetIdentifier, TSharedPtr<FTreeMapNodeData>> VisitedAssetIdentifiers;
1233 Объявляет — TSharedPtr<FTreeMapNodeData> SharedRootNode;
1234 Объявляет — int32 NumAssetsWhichFailedToLoad = 0;
1235 Вызывает GatherDependenciesRecursively(AssetThumbnailPool, VisitedAssetIdentifiers, RootAssetIdentifiers, FPrimaryAssetId(), RootTreeMapNode, SharedRootNode, NumAssetsWhichFailedToLoad)
1239 Объявляет — int32 TotalAssetCount = 0;
1240 Объявляет — SIZE_T TotalSize = 0;
1241 Объявляет — bool bAnyUnknownSizes = false;
1242 Вызывает FinalizeNodesRecursively(RootTreeMapNode, SharedRootNode, TotalAssetCount, TotalSize, bAnyUnknownSizes)
1245 Если (RootAssetIdentifiers.Num() == 1 && !SharedRootNode.IsValid())
1247   Объявляет — FString OnlyAssetName = RootAssetIdentifiers.FindArbitraryElement()->ToString();
1248   Если (OnlyAssetName.StartsWith(TEXT("/")))
1250     Записывает в OnlyAssetName значение FPackageName::GetShortName(*OnlyAssetName)
1253   Если (RootTreeMapNode->Children.Num() > 0)
1256     Объявляет — FTreeMapNodeDataPtr OnlyChild = RootTreeMapNode->Children[0];
1257     Вызывает OnlyChild->CopyNodeInto(*RootTreeMapNode)
1258     Записывает в RootTreeMapNode->Children значение OnlyChild->Children
1259     Записывает в RootTreeMapNode->Parent значение nullptr
1260     Перебор — for (const auto& ChildNode : RootTreeMapNode->Children)
1262       Записывает в ChildNode->Parent значение RootTreeMapNode.Get()
1265     Вызывает NodeSizeMapDataMap.Add(RootTreeMapNode.ToSharedRef(), NodeSizeMapDataMap.FindRef(OnlyChild.ToSharedRef()))
1269   Записывает в OverviewText значение FText::Format(LOCTEXT("RootNode_Format", "Size map for {0}  ({1} total {1}|plural(one=asset,other=assets)))"), FText::AsCultureInvariant(OnlyAssetName), TotalAssetCount)
1273 Иначе
1275   Объявляет — FString AssetNames;
1276   Объявляет — FString LogicalName;
1278   Перебор — for (const FAssetIdentifier& Identifier : RootAssetIdentifiers)
1280     Объявляет — FString IdentifierString = Identifier.ToString();
1282     Если (Identifier.IsPackage())
1284       Записывает в IdentifierString значение FPackageName::GetShortName(*IdentifierString)
1287     Если (AssetNames.Len() != 0)
1289       Обновляет AssetNames операцией += с TEXT(", ")
1291     Иначе
1293       Записывает в LogicalName значение IdentifierString + LOCTEXT("AndOthers", "AndOthers").ToString()
1295     Обновляет AssetNames операцией += с IdentifierString
1299   Записывает в RootTreeMapNode->BackgroundBrush значение nullptr
1300   Записывает в RootTreeMapNode->Size значение 0.0f
1301   Записывает в RootTreeMapNode->Parent значение nullptr
1302   Записывает в RootTreeMapNode->Name значение FString::Printf(TEXT("%s  (%s)"), *AssetNames.Left(96), *SizeMapInternals::MakeBestSizeString(TotalSize, !bAnyUnknownSizes))
1305   Записывает в RootTreeMapNode->LogicalName значение LogicalName
1307   Записывает в OverviewText значение FText::Format(LOCTEXT("RootNode_FormatForAssets", "Size map for {0} {0}|plural(one=asset,other=assets)  ({1} total {1}|plural(one=asset,other=assets)))"), RootAssetIdentifiers.Num(), TotalAssetCount)
1313 Объявляет — const bool bShouldPlayTransition = false;
1314 Вызывает TreeMapWidget->RebuildTreeMap(bShouldPlayTransition)
```

<a id="sym-162956"></a>

## SSizeMap::OnInitialAssetRegistrySearchComplete

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1317 · function

```
void SSizeMap::OnInitialAssetRegistrySearchComplete()
```

AST · строки 1317–1321

```
1319 Записывает в bMemorySizeCached значение false
1320 Вызывает RefreshMap()
```

<a id="sym-162957"></a>

## SSizeMap::GetCurrentTreeNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1323 · function

```
TSharedPtr<FTreeMapNodeData> SSizeMap::GetCurrentTreeNode(bool bConsumeSelection) const
```

AST · строки 1323–1339

```
1325 Объявляет — TSharedPtr<FTreeMapNodeData> ReturnTreeNode = nullptr;
1326 Если (CurrentSelectedNode.IsValid())
1328   Записывает в ReturnTreeNode значение CurrentSelectedNode.Pin()
1329   Если (bConsumeSelection)
1331     Вызывает CurrentSelectedNode.Reset()
1334 Если (!ReturnTreeNode.IsValid())
1336   Записывает в ReturnTreeNode значение TreeMapWidget->GetTreeRoot()
1338 Возвращает ReturnTreeNode
```

<a id="sym-162958"></a>

## SSizeMap::GetCurrentSizeMapData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1341 · function

```
const SSizeMap::FNodeSizeMapData * SSizeMap::GetCurrentSizeMapData(bool bConsumeSelection) const
```

AST · строки 1341–1351

```
1343 Объявляет — TSharedPtr<FTreeMapNodeData> ReturnTreeNode = GetCurrentTreeNode(bConsumeSelection);
1344 Объявляет — const FNodeSizeMapData* NodeSizeMapData = nullptr;
1346 Если (ReturnTreeNode.IsValid())
1348   Записывает в NodeSizeMapData значение NodeSizeMapDataMap.Find(ReturnTreeNode.ToSharedRef())
1350 Возвращает NodeSizeMapData
```

<a id="sym-162959"></a>

## SSizeMap::IsAnythingSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1353 · function

```
bool SSizeMap::IsAnythingSelected() const
```

AST · строки 1353–1362

```
1355 Объявляет — const FNodeSizeMapData* NodeSizeMapData = GetCurrentSizeMapData(false);
1357 Если (NodeSizeMapData && NodeSizeMapData->AssetData.IsValid())
1359   Возвращает true
1361 Возвращает false
```

<a id="sym-162960"></a>

## SSizeMap::FindInContentBrowser

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1364 · function

```
void SSizeMap::FindInContentBrowser() const
```

AST · строки 1364–1374

```
1366 Объявляет — const FNodeSizeMapData* NodeSizeMapData = GetCurrentSizeMapData(true);
1367 Если (NodeSizeMapData)
1369   Объявляет — TArray<FAssetData> Assets;
1370   Вызывает Assets.Add(NodeSizeMapData->AssetData)
1372   Вызывает GEditor->SyncBrowserToObjects(Assets)
```

<a id="sym-162961"></a>

## SSizeMap::EditSelectedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1376 · function

```
void SSizeMap::EditSelectedAssets() const
```

AST · строки 1376–1386

```
1378 Объявляет — const FNodeSizeMapData* NodeSizeMapData = GetCurrentSizeMapData(true);
1379 Если (NodeSizeMapData)
1381   Объявляет — TArray<FSoftObjectPath> AssetPaths;
1382   Вызывает AssetPaths.Add(NodeSizeMapData->AssetData.GetSoftObjectPath())
1384   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorsForAssets(AssetPaths)
```

<a id="sym-162962"></a>

## SSizeMap::FindReferencesForSelectedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1388 · function

```
void SSizeMap::FindReferencesForSelectedAssets() const
```

AST · строки 1388–1401

```
1390 Объявляет — const FNodeSizeMapData* NodeSizeMapData = GetCurrentSizeMapData(true);
1391 Если (NodeSizeMapData)
1393   Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
1394   Объявляет — TArray<FAssetData> AssetDataList;
1396   Вызывает AssetDataList.Add(NodeSizeMapData->AssetData)
1398   Вызывает IAssetManagerEditorModule::ExtractAssetIdentifiersFromAssetDataList(AssetDataList, AssetIdentifiers)
1399   Вызывает IAssetManagerEditorModule::Get().OpenReferenceViewerUI(AssetIdentifiers)
```

<a id="sym-162963"></a>

## SSizeMap::ShowAssetAuditForSelectedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1403 · function

```
void SSizeMap::ShowAssetAuditForSelectedAssets() const
```

AST · строки 1403–1413

```
1405 Объявляет — const FNodeSizeMapData* NodeSizeMapData = GetCurrentSizeMapData(true);
1406 Если (NodeSizeMapData)
1408   Объявляет — TArray<FName> PackageNames;
1409   Вызывает PackageNames.Add(NodeSizeMapData->AssetData.PackageName)
1411   Вызывает IAssetManagerEditorModule::Get().OpenAssetAuditUI(PackageNames)
```

<a id="sym-162964"></a>

## SSizeMap::ShowAssetAuditForReferencedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1415 · function

```
void SSizeMap::ShowAssetAuditForReferencedAssets() const
```

AST · строки 1415–1426

```
1417 Объявляет — TSharedPtr<FTreeMapNodeData> ReturnTreeNode = GetCurrentTreeNode(true);
1419 Если (ReturnTreeNode.IsValid())
1421   Объявляет — TSet<FName> PackageNameSet;
1422   Вызывает GetReferencedPackages(PackageNameSet, ReturnTreeNode, true)
1424   Вызывает IAssetManagerEditorModule::Get().OpenAssetAuditUI(PackageNameSet.Array())
```

<a id="sym-162965"></a>

## SSizeMap::CopyPackageName

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1428 · function

```
void SSizeMap::CopyPackageName() const
```

AST · строки 1428–1435

```
1430 Объявляет — const FNodeSizeMapData* NodeSizeMapData = GetCurrentSizeMapData(true);
1431 Если (NodeSizeMapData)
1433   Вызывает FPlatformApplicationMisc::ClipboardCopy(*NodeSizeMapData->AssetData.PackageName.ToString())
```

<a id="sym-162966"></a>

## SSizeMap::GetReferencedPackages

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1437 · function

```
void SSizeMap::GetReferencedPackages(TSet<FName> & OutPackageNames,TSharedPtr<FTreeMapNodeData> RootNode,bool bRecurse) const
```

AST · строки 1437–1468

```
1439 Если (!RootNode.IsValid())
1441   Завершает вызов без значения
1445 Объявляет — TArray<TSharedPtr<FTreeMapNodeData>> NodesToIterate = RootNode->Children;
1447 Цикл с условием — while (NodesToIterate.Num() > 0)
1450   Объявляет — TSharedPtr<FTreeMapNodeData> CurrentNode = NodesToIterate.Pop(EAllowShrinking::No);
1452   Если (CurrentNode.IsValid())
1454     Объявляет — const FNodeSizeMapData* NodeSizeMapData = NodeSizeMapDataMap.Find(CurrentNode.ToSharedRef());
1456     Если (NodeSizeMapData && !IAssetManagerEditorModule::ExtractPrimaryAssetIdFromFakeAssetData(NodeSizeMapData->AssetData).IsValid())
1459       Вызывает OutPackageNames.Add(NodeSizeMapData->AssetData.PackageName)
1462     Если (bRecurse)
1464       Вызывает NodesToIterate.Append(CurrentNode->Children)
```

<a id="sym-162967"></a>

## SSizeMap::CanMakeCollectionWithDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1470 · function

```
bool SSizeMap::CanMakeCollectionWithDependencies(ECollectionShareType::Type ShareType) const
```

AST · строки 1470–1473

```
1472 Возвращает CanMakeCollectionWithDependencies(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), ShareType)
```

<a id="sym-162968"></a>

## SSizeMap::MakeCollectionWithDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1475 · function

```
void SSizeMap::MakeCollectionWithDependencies(ECollectionShareType::Type ShareType)
```

AST · строки 1475–1478

```
1477 Вызывает MakeCollectionWithDependencies(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), ShareType)
```

<a id="sym-162969"></a>

## SSizeMap::CanMakeCollectionWithDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1480 · function

```
bool SSizeMap::CanMakeCollectionWithDependencies(TSharedPtr<ICollectionContainer> CollectionContainer,ECollectionShareType::Type ShareType) const
```

AST · строки 1480–1488

```
1482 Если (!ensure(CollectionContainer))
1484   Возвращает false
1487 Возвращает !CollectionContainer->IsReadOnly(ShareType) && GetCurrentTreeNode(false).IsValid()
```

<a id="sym-162970"></a>

## SSizeMap::MakeCollectionWithDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1490 · function

```
void SSizeMap::MakeCollectionWithDependencies(TSharedPtr<ICollectionContainer> CollectionContainer,ECollectionShareType::Type ShareType)
```

AST · строки 1490–1517

```
1492 Если (!ensure(CollectionContainer))
1494   Завершает вызов без значения
1497 Объявляет — TSharedPtr<FTreeMapNodeData> ReturnTreeNode = GetCurrentTreeNode(true);
1499 Если (ReturnTreeNode.IsValid())
1501   Объявляет — TSet<FName> PackageNameSet;
1502   Вызывает GetReferencedPackages(PackageNameSet, ReturnTreeNode, true)
1504   Объявляет — FString ShortName = ReturnTreeNode->LogicalName.Replace(TEXT(":"), TEXT("_"));
1505   Если (ShortName.StartsWith(TEXT("/")))
1507     Записывает в ShortName значение FPackageName::GetShortName(*ShortName)
1510   Объявляет — FText CollectionNameAsText = FText::Format(LOCTEXT("DependenciesForAssetNames", "{0}_SizeMapDependencies"), FText::AsCultureInvariant(ShortName));
1512   Объявляет — FName CollectionName;
1513   Вызывает CollectionContainer->CreateUniqueCollectionName(*CollectionNameAsText.ToString(), ShareType, CollectionName)
1515   Вызывает IAssetManagerEditorModule::Get().WriteCollection(*CollectionContainer, CollectionName, ShareType, PackageNameSet.Array(), true)
```

<a id="sym-162971"></a>

## SSizeMap::OnTreeMapNodeRightClicked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1519 · function

```
void SSizeMap::OnTreeMapNodeRightClicked(FTreeMapNodeData & TreeMapNodeData,const FPointerEvent & MouseEvent)
```

AST · строки 1519–1609

```
1521 Записывает в CurrentSelectedNode значение TreeMapNodeData.AsShared()
1524 Объявляет — const FNodeSizeMapData* NodeData = NodeSizeMapDataMap.Find(TreeMapNodeData.AsShared());
1525 Объявляет — const bool bIsContainerNode = (NodeData == nullptr);
1526 Объявляет — bool bIsExternalPackage = false;
1527 Объявляет — bool bIsGeneratedPackage = false;
1528 Если (NodeData)
1530   Объявляет — const FString PackageNameStr = NodeData->AssetData.PackageName.ToString();
1531   Записывает в bIsGeneratedPackage значение FPackageName::IsUnderGeneratedPackageSubPath(PackageNameStr)
1532   Записывает в bIsExternalPackage значение !bIsGeneratedPackage && (PackageNameStr.Contains(FPackagePath::GetExternalActorsFolderName()) || PackageNameStr.Contains(FPackagePath::GetExternalObjectsFolderName()))
1536 Объявляет — const bool bIsRegularAsset = NodeData && !bIsExternalPackage && !bIsGeneratedPackage;
1539 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/ true, Commands);
1541 Вызывает MenuBuilder.BeginSection(TEXT("Asset"), LOCTEXT("AssetSectionLabel", "Asset"))
1543 Если (bIsRegularAsset)
1545   Вызывает MenuBuilder.AddMenuEntry(FGlobalEditorCommonCommands::Get().FindInContentBrowser)
1546   Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().OpenSelectedInAssetEditor)
1549 Если (!bIsContainerNode)
1551   Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().CopyPaths)
1554 Вызывает MenuBuilder.EndSection()
1556 Вызывает MenuBuilder.BeginSection(TEXT("References"), LOCTEXT("ReferencesSectionLabel", "References"))
1558 Если (bIsRegularAsset || bIsExternalPackage)
1560   Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().ViewReferences)
1561   Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().ViewAssetAudit)
1564 Если (!bIsGeneratedPackage)
1566   Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().AuditReferencedObjects)
1569 Если (bIsRegularAsset)
1571   Объявляет — ICollectionManager& CollectionManager = FCollectionManagerModule::GetModule().Get();
1573   Объявляет — TArray<TSharedPtr<ICollectionContainer>> CollectionContainers;
1574   Вызывает CollectionManager.GetVisibleCollectionContainers(CollectionContainers)
1576   Если (!CollectionContainers.IsEmpty())
1578     Объявляет — FNewMenuDelegate SubMenu;
1579     Если (CollectionContainers.Num() == 1)
1581       Если (CollectionContainers[0] == CollectionManager.GetProjectCollectionContainer())
1584         Записывает в SubMenu значение FNewMenuDelegate::CreateSP(this, &SSizeMap::GetMakeCollectionWithDependenciesShareTypeSubMenu)
1586       Иначе
1588         Записывает в SubMenu значение FNewMenuDelegate::CreateSP(this, &SSizeMap::GetMakeCollectionWithDependenciesShareTypeSubMenu, CollectionContainers[0])
1591     Иначе
1594       Записывает в SubMenu значение FNewMenuDelegate::CreateSP(this, &SSizeMap::GetMakeCollectionWithDependenciesCollectionContainersSubMenu, MoveTemp(CollectionContainers))
1596     Вызывает MenuBuilder.AddSubMenu( LOCTEXT("MakeCollectionWithTitle", "Make Collection With References"), LOCTEXT("MakeCollectionWithTooltip", "Makes a collection with all assets referenced by this node."), MoveTemp(SubMenu) )
1604 Вызывает MenuBuilder.EndSection()
1607 Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
1608 Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
```

<a id="sym-162972"></a>

## SSizeMap::GetMakeCollectionWithDependenciesCollectionContainersSubMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1611 · function

```
void SSizeMap::GetMakeCollectionWithDependenciesCollectionContainersSubMenu(FMenuBuilder & MenuBuilder,TArray<TSharedPtr<ICollectionContainer>> CollectionContainers)
```

AST · строки 1611–1636

```
1613 Объявляет — const TSharedRef<ICollectionContainer>& ProjectCollectionContainer = FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer();
1615 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("MakeCollectionWithCollectionContainersMenuHeading", "Collection Containers"))
1617 Перебор — for (const TSharedPtr<ICollectionContainer>& CollectionContainer : CollectionContainers)
1619   Объявляет — FNewMenuDelegate SubMenu;
1620   Если (CollectionContainer == ProjectCollectionContainer)
1623     Записывает в SubMenu значение FNewMenuDelegate::CreateSP(this, &SSizeMap::GetMakeCollectionWithDependenciesShareTypeSubMenu)
1625   Иначе
1627     Записывает в SubMenu значение FNewMenuDelegate::CreateSP(this, &SSizeMap::GetMakeCollectionWithDependenciesShareTypeSubMenu, CollectionContainer)
1629   Вызывает MenuBuilder.AddSubMenu( CollectionContainer->GetCollectionSource()->GetTitle(), TAttribute<FText>(), MoveTemp(SubMenu))
1635 Вызывает MenuBuilder.EndSection()
```

<a id="sym-162973"></a>

## SSizeMap::GetMakeCollectionWithDependenciesShareTypeSubMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1638 · function

```
void SSizeMap::GetMakeCollectionWithDependenciesShareTypeSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1638–1658

```
1640 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().MakeLocalCollectionWithDependencies, NAME_None, ECollectionShareType::ToText(ECollectionShareType::CST_Local), ECollectionShareType::GetDescription(ECollectionShareType::CST_Local), FSlateIcon(FAppStyle::GetAppStyleSetName(), ECollectionShareType::GetIconStyleName(ECollectionShareType::CST_Local)) )
1646 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().MakePrivateCollectionWithDependencies, NAME_None, ECollectionShareType::ToText(ECollectionShareType::CST_Private), ECollectionShareType::GetDescription(ECollectionShareType::CST_Private), FSlateIcon(FAppStyle::GetAppStyleSetName(), ECollectionShareType::GetIconStyleName(ECollectionShareType::CST_Private)) )
1652 Вызывает MenuBuilder.AddMenuEntry(FAssetManagerEditorCommands::Get().MakeSharedCollectionWithDependencies, NAME_None, ECollectionShareType::ToText(ECollectionShareType::CST_Shared), ECollectionShareType::GetDescription(ECollectionShareType::CST_Shared), FSlateIcon(FAppStyle::GetAppStyleSetName(), ECollectionShareType::GetIconStyleName(ECollectionShareType::CST_Shared)) )
```

<a id="sym-162974"></a>

## SSizeMap::GetMakeCollectionWithDependenciesShareTypeSubMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.cpp, строка 1660 · function

```
void SSizeMap::GetMakeCollectionWithDependenciesShareTypeSubMenu(class FMenuBuilder & MenuBuilder,TSharedPtr<ICollectionContainer> CollectionContainer)
```

AST · строки 1660–1688

```
1662 Вызывает MenuBuilder.AddMenuEntry( ECollectionShareType::ToText(ECollectionShareType::CST_Local), ECollectionShareType::GetDescription(ECollectionShareType::CST_Local), FSlateIcon(FAppStyle::GetAppStyleSetName(), ECollectionShareType::GetIconStyleName(ECollectionShareType::CST_Local)), FUIAction( FExecuteAction::CreateSP(this, &SSizeMap::MakeCollectionWithDependencies, CollectionContainer, ECollectionShareType::CST_Local), FCanExecuteAction::CreateSP(this, &SSizeMap::CanMakeCollectionWithDependencies, CollectionContainer, ECollectionShareType::CST_Local)) )
1671 Вызывает MenuBuilder.AddMenuEntry( ECollectionShareType::ToText(ECollectionShareType::CST_Private), ECollectionShareType::GetDescription(ECollectionShareType::CST_Private), FSlateIcon(FAppStyle::GetAppStyleSetName(), ECollectionShareType::GetIconStyleName(ECollectionShareType::CST_Private)), FUIAction( FExecuteAction::CreateSP(this, &SSizeMap::MakeCollectionWithDependencies, CollectionContainer, ECollectionShareType::CST_Private), FCanExecuteAction::CreateSP(this, &SSizeMap::CanMakeCollectionWithDependencies, CollectionContainer, ECollectionShareType::CST_Private)) )
1680 Вызывает MenuBuilder.AddMenuEntry( ECollectionShareType::ToText(ECollectionShareType::CST_Shared), ECollectionShareType::GetDescription(ECollectionShareType::CST_Shared), FSlateIcon(FAppStyle::GetAppStyleSetName(), ECollectionShareType::GetIconStyleName(ECollectionShareType::CST_Shared)), FUIAction( FExecuteAction::CreateSP(this, &SSizeMap::MakeCollectionWithDependencies, CollectionContainer, ECollectionShareType::CST_Shared), FCanExecuteAction::CreateSP(this, &SSizeMap::CanMakeCollectionWithDependencies, CollectionContainer, ECollectionShareType::CST_Shared)) )
```

<a id="sym-162975"></a>

## SSizeMap::SLATE_BEGIN_ARGS

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 52 · function

```
SSizeMap::SLATE_BEGIN_ARGS(SSizeMap)
```

AST · строки 52–53

```
53 Пустое тело функции.
```

<a id="sym-162976"></a>

## SSizeMap::SSizeMap

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 57 · prototype

```
SLATE_END_ARGS () SSizeMap::SSizeMap()
```

Комментарий исходника

```
Default constructor for SSizeMap
```

<a id="sym-162977"></a>

## SSizeMap::~SSizeMap

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 60 · prototype

```
SSizeMap::~SSizeMap()
```

[Разбор связанной реализации](symbols-0163.md#sym-162918)

Комментарий исходника

```
Destructor for SSizeMap
```

<a id="sym-162978"></a>

## SSizeMap::Construct

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 67 · prototype

```
void SSizeMap::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0163.md#sym-162938)

Комментарий исходника

```
Construct the widget

@param	InArgs				A declaration from which to construct the widget
```

<a id="sym-162979"></a>

## SSizeMap::SetRootAssetIdentifiers

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 70 · prototype

```
void SSizeMap::SetRootAssetIdentifiers(const TArray<FAssetIdentifier> & NewRootAssetIdentifiers)
```

[Разбор связанной реализации](symbols-0163.md#sym-162943)

Комментарий исходника

```
Sets the assets to view at the root of the size map.  This will rebuild the map.
```

<a id="sym-162980"></a>

## SSizeMap::SetCurrentRegistrySource

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 73 · prototype

```
void SSizeMap::SetCurrentRegistrySource(const FAssetManagerEditorRegistrySource * RegistrySource)
```

[Разбор связанной реализации](symbols-0163.md#sym-162944)

Комментарий исходника

```
Called when the current registry source changes
```

<a id="sym-162981"></a>

## SSizeMap::OnKeyDown

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 93 · prototype

```
FReply SSizeMap::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0163.md#sym-162940)

Комментарий исходника

```
Overrides
```

<a id="sym-162982"></a>

## SSizeMap::OnDragOver

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 94 · prototype

```
FReply SSizeMap::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0163.md#sym-162941)

<a id="sym-162983"></a>

## SSizeMap::OnDrop

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 95 · prototype

```
FReply SSizeMap::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0163.md#sym-162942)

<a id="sym-162984"></a>

## SSizeMap::OnInitialAssetRegistrySearchComplete

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 98 · prototype

```
void SSizeMap::OnInitialAssetRegistrySearchComplete()
```

[Разбор связанной реализации](symbols-0163.md#sym-162956)

Комментарий исходника

```
Called after the initial asset registry scan finishes
```

<a id="sym-162985"></a>

## SSizeMap::GatherDependenciesRecursively

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 101 · prototype

```
void SSizeMap::GatherDependenciesRecursively(TSharedPtr<class FAssetThumbnailPool> & AssetThumbnailPool,TMap<FAssetIdentifier,TSharedPtr<class FTreeMapNodeData>> & VisitedAssetIdentifiers,const TSet<FAssetIdentifier> & AssetIdentifiers,const FPrimaryAssetId & FilterPrimaryAsset,const TSharedPtr<FTreeMapNodeData> & ParentTreeMapNode,TSharedPtr<FTreeMapNodeData> & SharedRootNode,int32 & NumAssetsWhichFailedToLoad)
```

[Разбор связанной реализации](symbols-0163.md#sym-162949)

Комментарий исходника

```
Recursively discovers and loads dependent assets, building up a tree map node hierarchy
```

<a id="sym-162986"></a>

## SSizeMap::GatherExternalPackages

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 104 · prototype

```
void SSizeMap::GatherExternalPackages(const FAssetData CurrentAssetData,FName AssetPackageName,TSharedRef<FTreeMapNodeData> ChildTreeMapNode,TMap<FAssetIdentifier,TSharedPtr<FTreeMapNodeData>> & VisitedAssetIdentifiers)
```

[Разбор связанной реализации](symbols-0163.md#sym-162950)

Комментарий исходника

```
Gather all external/generated packages tied to the provided asset
```

<a id="sym-162987"></a>

## SSizeMap::FinalizeNodesRecursively

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 107 · prototype

```
void SSizeMap::FinalizeNodesRecursively(TSharedPtr<FTreeMapNodeData> & Node,const TSharedPtr<FTreeMapNodeData> & SharedRootNode,int32 & TotalAssetCount,SIZE_T & TotalSize,bool & bAnyUnknownSizes)
```

[Разбор связанной реализации](symbols-0163.md#sym-162953)

Комментарий исходника

```
After the node tree is built up, this function is called to generate nice labels for the nodes and to do a final clean-up pass on the tree
```

<a id="sym-162988"></a>

## SSizeMap::RefreshMap

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 110 · prototype

```
void SSizeMap::RefreshMap()
```

[Разбор связанной реализации](symbols-0163.md#sym-162955)

Комментарий исходника

```
Refreshes the display
```

<a id="sym-162989"></a>

## SSizeMap::GetCurrentTreeNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 113 · prototype

```
TSharedPtr<FTreeMapNodeData> SSizeMap::GetCurrentTreeNode(bool bConsumeSelection=false) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162957)

Комментарий исходника

```
Returns the size map data associated with current tree map node. If Consume is true it unsets the current selected node
```

<a id="sym-162990"></a>

## SSizeMap::GetCurrentSizeMapData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 114 · prototype

```
const FNodeSizeMapData * SSizeMap::GetCurrentSizeMapData(bool bConsumeSelection=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-162991"></a>

## SSizeMap::GetReferencedPackages

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 117 · prototype

```
void SSizeMap::GetReferencedPackages(TSet<FName> & OutPackageNames,TSharedPtr<FTreeMapNodeData> RootNode,bool bRecurse=true) const
```

[Разбор связанной реализации](symbols-0163.md#sym-162966)

Комментарий исходника

```
Returns package names that are referenced by this node, not including root node
```

<a id="sym-162992"></a>

## SSizeMap::OnTreeMapNodeRightClicked

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 120 · prototype

```
void SSizeMap::OnTreeMapNodeRightClicked(class FTreeMapNodeData & TreeMapNodeData,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0163.md#sym-162971)

Комментарий исходника

```
Called when the user right-clicks on an asset in the tree
```

<a id="sym-162993"></a>

## SSizeMap::GetMakeCollectionWithDependenciesCollectionContainersSubMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 121 · prototype

```
void SSizeMap::GetMakeCollectionWithDependenciesCollectionContainersSubMenu(class FMenuBuilder & MenuBuilder,TArray<TSharedPtr<ICollectionContainer>> CollectionContainers)
```

[Разбор связанной реализации](symbols-0163.md#sym-162972)

<a id="sym-162994"></a>

## SSizeMap::GetMakeCollectionWithDependenciesShareTypeSubMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 122 · prototype

```
void SSizeMap::GetMakeCollectionWithDependenciesShareTypeSubMenu(class FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0163.md#sym-162973)

<a id="sym-162995"></a>

## SSizeMap::GetMakeCollectionWithDependenciesShareTypeSubMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 123 · prototype

```
void SSizeMap::GetMakeCollectionWithDependenciesShareTypeSubMenu(class FMenuBuilder & MenuBuilder,TSharedPtr<ICollectionContainer> CollectionContainer)
```

[Разбор связанной реализации](symbols-0163.md#sym-162974)

<a id="sym-162996"></a>

## SSizeMap::FindInContentBrowser

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 126 · prototype

```
void SSizeMap::FindInContentBrowser() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162960)

Комментарий исходника

```
Delegates for context menu
```

<a id="sym-162997"></a>

## SSizeMap::IsAnythingSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 127 · prototype

```
bool SSizeMap::IsAnythingSelected() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162959)

<a id="sym-162998"></a>

## SSizeMap::EditSelectedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 128 · prototype

```
void SSizeMap::EditSelectedAssets() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162961)

<a id="sym-162999"></a>

## SSizeMap::FindReferencesForSelectedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 129 · prototype

```
void SSizeMap::FindReferencesForSelectedAssets() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162962)

<a id="sym-163000"></a>

## SSizeMap::ShowAssetAuditForSelectedAssets

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/SSizeMap.h, строка 130 · prototype

```
void SSizeMap::ShowAssetAuditForSelectedAssets() const
```

[Разбор связанной реализации](symbols-0163.md#sym-162963)


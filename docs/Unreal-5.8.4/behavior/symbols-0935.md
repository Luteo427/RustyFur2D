# Записи 934001–935000

[По модулям](README.md) · [Предыдущий том](symbols-0934.md) · [Следующий том](symbols-0936.md)

<a id="sym-934001"></a>

## UAssetToolsImpl::GenerateAdvancedCopyDestinationPackageName

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2340 · function

```
FString UAssetToolsImpl::GenerateAdvancedCopyDestinationPackageName(const FString & SourcePackage,const FString & SourcePath,const FString & DestinationFolder)
```

AST · строки 2340–2387

```
2342 Объявляет — FString DestinationPackageName;
2344 Объявляет — const bool bIsRelativeOperation = SourcePath.Len() && DestinationFolder.Len() && SourcePackage.StartsWith(SourcePath);
2345 Если (bIsRelativeOperation)
2353   Объявляет — const int32 ShortPackageNameLen = FPackageName::GetShortName(SourcePackage).Len();
2354   Объявляет — const int32 RelativePathLen = SourcePackage.Len() - ShortPackageNameLen - SourcePath.Len();
2355   Объявляет — const FString RelativeDestPath = SourcePackage.Mid(SourcePath.Len(), RelativePathLen);
2357   Записывает в DestinationPackageName значение DestinationFolder + RelativeDestPath + FPackageName::GetShortName(SourcePackage)
2359 Иначе
2359   Если (DestinationFolder.Len())
2368     Если (SourcePackage.StartsWith(TEXT("/Game/")))
2370       Объявляет — FString ThrowawayRoot, SubPath, PkgName;
2371       Вызывает FPackageName::SplitLongPackageName(SourcePackage, ThrowawayRoot, SubPath, PkgName)
2373       Записывает в DestinationPackageName значение DestinationFolder / FApp::GetProjectName() / SubPath / PkgName
2375     Иначе
2377       Записывает в DestinationPackageName значение DestinationFolder / SourcePackage
2380   Иначе
2383     Записывает в DestinationPackageName значение SourcePackage
2386 Возвращает DestinationPackageName
```

<a id="sym-934002"></a>

## UAssetToolsImpl::FlattenAdvancedCopyDestinations

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2389 · function

```
bool UAssetToolsImpl::FlattenAdvancedCopyDestinations(const TArray<TMap<FString,FString>> & PackagesAndDestinations,TMap<FString,FString> & FlattenedPackagesAndDestinations) const
```

AST · строки 2389–2419

```
2391 Объявляет — FString CopyErrors;
2392 Перебор — for (const TMap<FString, FString>& PackageAndDestinationMap : PackagesAndDestinations)
2394   Цикл — for (auto It = PackageAndDestinationMap.CreateConstIterator(); It; ++It)
2396     Объявляет — const FString& PackageName = It.Key();
2397     Объявляет — const FString& DestFilename = It.Value();
2399     Если (FlattenedPackagesAndDestinations.Contains(PackageName))
2401       Объявляет — const FString* ExistingDestinationPtr = FlattenedPackagesAndDestinations.Find(PackageName);
2402       Объявляет — const FString ExistingDestination = *ExistingDestinationPtr;
2403       Если (ExistingDestination != DestFilename)
2405         Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("AdvancedCopy_DuplicateDestinations", "Advanced Copy failed because {0} was being duplicated in two locations, {1} and {2}."), FText::FromString(PackageName), FText::FromString(FPaths::GetPath(ExistingDestination)), FText::FromString(FPaths::GetPath(DestFilename))))
2409         Возвращает false
2414     Вызывает FlattenedPackagesAndDestinations.Add(PackageName, DestFilename)
2418 Возвращает true
```

<a id="sym-934003"></a>

## UAssetToolsImpl::ValidateFlattenedAdvancedCopyDestinations

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2421 · function

```
bool UAssetToolsImpl::ValidateFlattenedAdvancedCopyDestinations(const TMap<FString,FString> & FlattenedPackagesAndDestinations) const
```

AST · строки 2421–2462

```
2423 Объявляет — FString CopyErrors;
2425 Цикл — for (auto It = FlattenedPackagesAndDestinations.CreateConstIterator(); It; ++It)
2427   Объявляет — const FString& PackageName = It.Key();
2428   Объявляет — const FString& DestFilename = It.Value();
2431   Если (PackageName == FPaths::GetPath(DestFilename))
2433     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("AdvancedCopy_DuplicatedSource", "Advanced Copy failed because {0} was being copied over itself."), FText::FromString(PackageName)))
2434     Возвращает false
2436   Иначе
2436     Если (FlattenedPackagesAndDestinations.Contains(FPaths::GetPath(DestFilename)))
2438       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("AdvancedCopy_DestinationEqualsSource", "Advanced Copy failed because {0} was being copied over the source file {1}."), FText::FromString(PackageName), FText::FromString(FPaths::GetPath(DestFilename))))
2441       Возвращает false
2445   Объявляет — FString SrcFilename;
2446   Если (!FPackageName::DoesPackageExist(PackageName, &SrcFilename))
2448     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("AdvancedCopyPackages_PackageMissing", "{0} does not exist on disk."), FText::FromString(PackageName)))
2449     Возвращает false
2451   Иначе
2451     Если (SrcFilename.Contains(FPaths::EngineContentDir()))
2453       Объявляет — const FString LeafName = SrcFilename.Replace(*FPaths::EngineContentDir(), TEXT("Engine/"));
2454       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("AdvancedCopyPackages_EngineContent", "Unable to copy Engine asset {0}. Engine assets cannot be copied using Advanced Copy."), FText::FromString(LeafName)))
2456       Возвращает false
2461 Возвращает true
```

<a id="sym-934004"></a>

## UAssetToolsImpl::GetAllAdvancedCopySources

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2464 · function

```
void UAssetToolsImpl::GetAllAdvancedCopySources(FName SelectedPackage,FAdvancedCopyParams & CopyParams,TArray<FName> & OutPackageNamesToCopy,TMap<FName,FName> & DependencyMap,const UAdvancedCopyCustomization * CopyCustomization) const
```

AST · строки 2464–2494

```
2466 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
2467 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
2469 Объявляет — FString CurrentRoot = FString();
2470 Объявляет — TArray<FName> CurrentDependencies;
2471 Если (!OutPackageNamesToCopy.Contains(SelectedPackage))
2473   Объявляет — TArray<FAssetData> SourceAssetData;
2474   Вызывает AssetRegistry.GetAssetsByPackageName(SelectedPackage, SourceAssetData)
2476   Объявляет — bool bIsFolder = SourceAssetData.Num() == 0;
2477   Объявляет — FARCompiledFilter CompiledExclusionFilter;
2478   Вызывает AssetRegistry.CompileFilter(CopyCustomization->GetARFilter(), CompiledExclusionFilter)
2479   Вызывает AssetRegistry.UseFilterToExcludeAssets(SourceAssetData, CompiledExclusionFilter)
2481   Если (SourceAssetData.Num() > 0 || bIsFolder)
2483     Вызывает CurrentDependencies.Add(SelectedPackage)
2488   Если ((CopyParams.bShouldCheckForDependencies && SourceAssetData.Num() > 0) || bIsFolder)
2490     Вызывает RecursiveGetDependenciesAdvanced(SelectedPackage, CopyParams, CurrentDependencies, DependencyMap, CompiledExclusionFilter, SourceAssetData)
2492   Вызывает OutPackageNamesToCopy.Append(CurrentDependencies)
```

<a id="sym-934005"></a>

## UAssetToolsImpl::AdvancedCopyPackages

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2496 · function

```
bool UAssetToolsImpl::AdvancedCopyPackages(const TMap<FString,FString> & SourceAndDestPackages,const bool bForceAutosave,const bool bCopyOverAllDestinationOverlaps,FDuplicatedObjects * OutDuplicatedObjects,EMessageSeverity::Type NotificationSeverityFilter) const
```

AST · строки 2496–2856

```
2503 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AdvancedCopyPackages)
2505 Если (ValidateFlattenedAdvancedCopyDestinations(SourceAndDestPackages))
2507   Объявляет — TArray<FString> SuccessfullyCopiedDestinationFiles;
2508   Объявляет — TArray<FName> SuccessfullyCopiedSourcePackages;
2509   Объявляет — TArray<UPackage*> SuccessfullyCopiedDestinationPackages;
2511   Объявляет — FDuplicatedObjects DuplicatedObjectsLocal;
2512   Объявляет — FDuplicatedObjects& DuplicatedObjectsForEachPackage = OutDuplicatedObjects ? *OutDuplicatedObjects : DuplicatedObjectsLocal;
2514   Объявляет — TSet<UObject*> ExistingObjectSet;
2515   Объявляет — TSet<UObject*> NewObjectSet;
2516   Объявляет — TSet<FName> CopiedWorldPartitionMaps;
2517   Объявляет — FString CopyErrors;
2519   Вызывает SuccessfullyCopiedDestinationFiles.Reserve(SourceAndDestPackages.Num())
2520   Вызывает SuccessfullyCopiedSourcePackages.Reserve(SourceAndDestPackages.Num())
2521   Вызывает SuccessfullyCopiedDestinationPackages.Reserve(SourceAndDestPackages.Num())
2522   Вызывает DuplicatedObjectsForEachPackage.Reserve(SourceAndDestPackages.Num())
2523   Вызывает ExistingObjectSet.Reserve(SourceAndDestPackages.Num())
2524   Вызывает NewObjectSet.Reserve(SourceAndDestPackages.Num())
2526   Объявляет — TUniquePtr<FScopedSlowTask> LoopProgress;
2528   Если (UE::AssetTools::Private::bEnableHeaderPatching)
2530     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AdvancedCopyPackages.HeaderPatching)
2532     Объявляет — FAssetHeaderPatcher::FContext PatcherContext(SourceAndDestPackages);
2533     Объявляет — FAssetHeaderPatcher Patcher(MoveTemp(PatcherContext));
2535     Объявляет — int32 NumFilesToPatch = 0;
2536     Объявляет — int32 PatchAssetsCompletedCount = 0;
2537     Объявляет — FAssetHeaderPatcher::FPatchAsyncParams PatchParams;
2538     Записывает в PatchParams.OutNumFilesToPatch значение &NumFilesToPatch
2539     Записывает в PatchParams.OutNumFilesPatched значение &PatchAssetsCompletedCount
2540     Записывает в PatchParams.TaskPriority значение UE::Tasks::ETaskPriority::BackgroundHigh
2542     Объявляет — UE::Tasks::FTask PatchAssetsCompletionTask = Patcher.PatchAsync(PatchParams);
2544     Записывает в LoopProgress значение MakeUnique<FScopedSlowTask>(static_cast<float>(NumFilesToPatch), LOCTEXT("AdvancedCopyPackages.ReplacingAssetReferences", "Replacing Asset References..."))
2545     Вызывает LoopProgress->MakeDialog()
2547     Цикл с условием — while (!PatchAssetsCompletionTask.Wait(FTimespan::FromSeconds(0.5)))
2550       Записывает в LoopProgress->CompletedWork значение (float)FPlatformAtomics::AtomicRead_Relaxed((volatile int32*)&PatchAssetsCompletedCount)
2551       Вызывает LoopProgress->TickProgress()
2556     Объявляет — FMessageLog AdvancedCopyLog("AssetTools");
2558     Объявляет — bool bHasErrors = Patcher.HasErrors();
2559     Объявляет — TMap<FString, FAssetHeaderPatcher::EResult> ErroredFiles;
2560     Если (bHasErrors)
2562       Записывает в ErroredFiles значение Patcher.GetErrorFiles()
2563       Вызывает AdvancedCopyLog.NewPage(LOCTEXT("AdvancedCopyPackages_SourceControlErrorsListPage", "Revision Control Errors"))
2567     Перебор — for (const auto& FilenameAndResult : ErroredFiles)
2569       Вызывает AdvancedCopyLog.Error(FText::Format(LOCTEXT("AdvancedCopyPackages_CouldNotProcessError", "{0} could not be processed: {1}"), FText::FromString(FilenameAndResult.Key), FText::FromString(*LexToString(FilenameAndResult.Value))))
2572     Если (SuccessfullyCopiedDestinationFiles.Num() > 0 && GetDefault<UEditorLoadingSavingSettings>()->bSCCAutoAddNewFiles && ISourceControlModule::Get().IsEnabled())
2577       Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
2578       Если (SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), SourceControlHelpers::AbsoluteFilenames(SuccessfullyCopiedDestinationFiles)) == ECommandResult::Failed)
2580         Перебор — for (const FString& Filename : SuccessfullyCopiedDestinationFiles)
2582           Если (!SourceControlProvider.GetState(*Filename, EStateCacheUsage::Use)->IsAdded())
2584             Если (!bHasErrors)
2586               Записывает в bHasErrors значение true
2587               Вызывает AdvancedCopyLog.NewPage(LOCTEXT("AdvancedCopyPackages_SourceControlErrorsListPage", "Revision Control Errors"))
2590             Вызывает AdvancedCopyLog.Error(FText::Format(LOCTEXT("AdvancedCopyPackages_SourceControlError", "{0} could not be added to revision control"), FText::FromString(*Filename)))
2597     Объявляет — FText LogMessage = FText::FromString(TEXT("Advanced content copy completed successfully!"));
2598     Объявляет — EMessageSeverity::Type Severity = EMessageSeverity::Info;
2599     Объявляет — FString ErrorsString;
2600     Если (bHasErrors)
2602       Записывает в Severity значение EMessageSeverity::Error
2604       Объявляет — FString ErrorMessage = LOCTEXT("AdvancedCopyPackages_SourceControlErrorsList", "Some files reported revision control errors.").ToString();
2606       Если (SuccessfullyCopiedSourcePackages.Num() > 0)
2608         Вызывает AdvancedCopyLog.NewPage(LOCTEXT("AdvancedCopyPackages_CopyErrorsSuccesslistPage", "Copied Successfully"))
2609         Перебор — for (const FString& Filename : SuccessfullyCopiedDestinationFiles)
2611           Вызывает AdvancedCopyLog.Info(FText::FromString(Filename))
2614         Обновляет ErrorMessage операцией += с LINE_TERMINATOR
2615         Обновляет ErrorMessage операцией += с LOCTEXT("AdvancedCopyPackages_CopyErrorsSuccesslist", "Some files were copied successfully.").ToString()
2617       Записывает в LogMessage значение FText::FromString(ErrorMessage)
2619     Иначе
2621       Вызывает AdvancedCopyLog.NewPage(LOCTEXT("AdvancedCopyPackages_CompletePage", "Advanced content copy completed successfully!"))
2622       Перебор — for (const FString& Filename : SuccessfullyCopiedDestinationFiles)
2624         Вызывает AdvancedCopyLog.Info(FText::FromString(Filename))
2628     Вызывает AdvancedCopyLog.Notify(LogMessage, /*InSeverityFilter=*/EMessageSeverity::Error, /*bForce=*/(Severity <= NotificationSeverityFilter))
2629     Возвращает true
2631   Иначе
2633     Записывает в LoopProgress значение MakeUnique<FScopedSlowTask>(static_cast<float>(SourceAndDestPackages.Num()), LOCTEXT("AdvancedCopyPackages.CopyingFilesAndDependencies", "Copying Files and Dependencies..."))
2634     Вызывает LoopProgress->MakeDialog()
2636     Перебор — for (const auto& Package : SourceAndDestPackages)
2638       Объявляет — const FString& PackageName = Package.Key;
2639       Объявляет — const FString& DestPackage = Package.Value;
2640       Объявляет — FString SrcFilename;
2642       Если (FPackageName::DoesPackageExist(PackageName, &SrcFilename))
2644         Вызывает LoopProgress->EnterProgressFrame()
2646         Объявляет — UPackage* Pkg = LoadPackage(nullptr, *PackageName, LOAD_None);
2647         Если (Pkg)
2649           Объявляет — FString Name = ObjectTools::SanitizeObjectName(FPaths::GetBaseFilename(SrcFilename));
2650           Объявляет — UObject* ExistingObject = StaticFindObject(UObject::StaticClass(), Pkg, *Name);
2651           Если (ExistingObject)
2653             Объявляет — TSet<UPackage*> ObjectsUserRefusedToFullyLoad;
2654             Объявляет — ObjectTools::FPackageGroupName PGN;
2655             Записывает в PGN.GroupName значение TEXT("")
2656             Записывает в PGN.ObjectName значение FPaths::GetBaseFilename(DestPackage)
2657             Записывает в PGN.PackageName значение DestPackage
2658             Объявляет — const bool bShouldPromptForDestinationConflict = !bCopyOverAllDestinationOverlaps;
2659             Объявляет — TMap<TSoftObjectPtr<UObject>, TSoftObjectPtr<UObject>> DuplicatedObjects;
2660             Объявляет — FName PackageFName(*PackageName);
2665             Если (UWorld* World = Cast<UWorld>(ExistingObject))
2667               Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
2669                 Если (!WorldPartition->IsInitialized())
2671                   Вызывает WorldPartition->Initialize(World, FTransform::Identity)
2673                 Вызывает CopiedWorldPartitionMaps.Add(PackageFName)
2677             Если (UObject* NewObject = ObjectTools::DuplicateSingleObject(ExistingObject, PGN, ObjectsUserRefusedToFullyLoad, bShouldPromptForDestinationConflict, &DuplicatedObjects))
2679               Вызывает ExistingObjectSet.Add(ExistingObject)
2680               Вызывает NewObjectSet.Add(NewObject)
2681               Вызывает DuplicatedObjectsForEachPackage.Add(MoveTemp(DuplicatedObjects))
2682               Вызывает SuccessfullyCopiedSourcePackages.Add(PackageFName)
2683               Вызывает SuccessfullyCopiedDestinationFiles.Add(DestPackage)
2684               Вызывает SuccessfullyCopiedDestinationPackages.Add(NewObject->GetPackage())
2692   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
2694   Объявляет — TSet<UObject*> ObjectsAndSubObjectsToReplaceWithin;
2695   Вызывает ObjectTools::GatherSubObjectsForReferenceReplacement(NewObjectSet, ExistingObjectSet, ObjectsAndSubObjectsToReplaceWithin)
2697   Вызывает LoopProgress.Reset()
2698   Записывает в LoopProgress значение MakeUnique<FScopedSlowTask>(static_cast<float>(SuccessfullyCopiedSourcePackages.Num()), LOCTEXT("AdvancedCopyPackages.ReplacingAssetReferences", "Replacing Asset References..."))
2699   Вызывает LoopProgress->MakeDialog()
2701   Объявляет — TMap<UObject*, TArray<UObject*, TInlineAllocator<1>>> Consolidations;
2702   Объявляет — TArray<ObjectTools::FReplaceRequest> Requests;
2703   Объявляет — auto ConsolidatePendingObjects = [&Consolidations, &Requests, &ObjectsAndSubObjectsToReplaceWithin, &ExistingObjectSet]() { check(Requests.Num() == 0); if (Consolidations.Num() > 0) { Requests.Reserve(Consolidations.Num()); for (TPair<UObject*, TArray<UObject*, TInlineAllocator<1>>>&Consolidation : Consolidations) { Requests.Add(ObjectTools::FReplaceRequest{ Consolidation.Key, Consolidation.Value }); } ObjectTools::ConsolidateObjects(Requests, ObjectsAndSubObjectsToReplaceWithin, ExistingObjectSet, false); Consolidations.Reset(); Requests.Reset(); } };
2721   Объявляет — TArray<FName> Dependencies;
2722   Перебор — for (FName SuccessfullyCopiedPackage : SuccessfullyCopiedSourcePackages)
2724     Вызывает LoopProgress->EnterProgressFrame()
2726     Вызывает Dependencies.Reset()
2727     Вызывает AssetRegistryModule.Get().GetDependencies(SuccessfullyCopiedPackage, Dependencies)
2731     Если (CopiedWorldPartitionMaps.Contains(SuccessfullyCopiedPackage))
2733       Объявляет — TArray<FName> ExternalObjectsPaths;
2734       Вызывает Algo::Transform(ULevel::GetExternalObjectsPaths(SuccessfullyCopiedPackage.ToString()), ExternalObjectsPaths, [](const FString& Path) { return FName(*Path); })
2735       Объявляет — TArray<FAssetData> ExternalActors;
2736       Вызывает AssetRegistryModule.Get().GetAssetsByPaths(ExternalObjectsPaths, ExternalActors, true, true)
2737       Перебор — for (const FAssetData& AssetData : ExternalActors)
2739         Вызывает AssetRegistryModule.Get().GetDependencies(AssetData.PackageName, Dependencies)
2743     Перебор — for (FName Dependency : Dependencies)
2745       Объявляет — const int32 DependencyIndex = SuccessfullyCopiedSourcePackages.IndexOfByKey(Dependency);
2746       Если (DependencyIndex != INDEX_NONE)
2748         Вызывает Consolidations.Reserve(Consolidations.Num() + DuplicatedObjectsForEachPackage[DependencyIndex].Num())
2749         Перебор — for (const TPair<TSoftObjectPtr<UObject>, TSoftObjectPtr<UObject>>& Duplication : DuplicatedObjectsForEachPackage[DependencyIndex])
2751           Объявляет — UObject* SourceObject = Duplication.Key.Get();
2752           Объявляет — UObject* NewObject = Duplication.Value.Get();
2753           Если (SourceObject && NewObject)
2755             Вызывает Consolidations.FindOrAdd(NewObject).AddUnique(SourceObject)
2762   Вызывает LoopProgress.Reset()
2764   Вызывает ConsolidatePendingObjects()
2765   Вызывает check(Consolidations.Num() == 0)
2767   Вызывает ObjectTools::CompileBlueprintsAfterRefUpdate(NewObjectSet.Array())
2771   Объявляет — bool bSavePackages = ISourceControlModule::Get().IsEnabled() || bForceAutosave;
2772   Если (bSavePackages)
2774     Объявляет — const bool bCheckDirty = false;
2775     Объявляет — const bool bPromptToSave = false;
2776     Вызывает FEditorFileUtils::PromptForCheckoutAndSave(SuccessfullyCopiedDestinationPackages, bCheckDirty, bPromptToSave)
2779   Объявляет — FString SourceControlErrors;
2781   Если (SuccessfullyCopiedDestinationFiles.Num() > 0)
2784     Если (GetDefault<UEditorLoadingSavingSettings>()->bSCCAutoAddNewFiles)
2786       Если (ISourceControlModule::Get().IsEnabled())
2788         Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
2789         Если (SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), SourceControlHelpers::PackageFilenames(SuccessfullyCopiedDestinationFiles)) == ECommandResult::Failed)
2791           Цикл — for (auto FileIt(SuccessfullyCopiedDestinationFiles.CreateConstIterator()); FileIt; FileIt++)
2793             Если (!SourceControlProvider.GetState(*FileIt, EStateCacheUsage::Use)->IsAdded())
2795               Обновляет SourceControlErrors операцией += с FText::Format(LOCTEXT("AdvancedCopyPackages_SourceControlError", "{0} could not be added to revision control"), FText::FromString(*FileIt)).ToString()
2796               Обновляет SourceControlErrors операцией += с LINE_TERMINATOR
2804   Перебор — for (FName CopiedWorldPartitionMap : CopiedWorldPartitionMaps)
2806     Объявляет — UPackage* CopiedWorldPartitionPackage = FindPackage(nullptr, *CopiedWorldPartitionMap.ToString());
2807     Объявляет — UWorld* World = UWorld::FindWorldInPackage(CopiedWorldPartitionPackage);
2808     Объявляет — UWorldPartition* WorldPartition = World->GetWorldPartition();
2809     Вызывает WorldPartition->Uninitialize()
2812   Объявляет — FMessageLog AdvancedCopyLog("AssetTools");
2813   Объявляет — FText LogMessage = FText::FromString(TEXT("Advanced content copy completed successfully!"));
2814   Объявляет — EMessageSeverity::Type Severity = EMessageSeverity::Info;
2815   Если (SourceControlErrors.Len() > 0)
2817     Записывает в Severity значение EMessageSeverity::Error
2819     Вызывает AdvancedCopyLog.NewPage(LOCTEXT("AdvancedCopyPackages_SourceControlErrorsListPage", "Revision Control Errors"))
2820     Вызывает AdvancedCopyLog.Error(FText::FromString(*SourceControlErrors))
2822     Объявляет — FString ErrorMessage = LOCTEXT("AdvancedCopyPackages_SourceControlErrorsList", "Some files reported revision control errors.").ToString();
2824     Если (SuccessfullyCopiedSourcePackages.Num() > 0)
2826       Вызывает AdvancedCopyLog.NewPage(LOCTEXT("AdvancedCopyPackages_CopyErrorsSuccesslistPage", "Copied Successfully"))
2827       Цикл — for (auto FileIt = SuccessfullyCopiedSourcePackages.CreateConstIterator(); FileIt; ++FileIt)
2829         Если (!FileIt->IsNone())
2831           Вызывает AdvancedCopyLog.Info(FText::FromName(*FileIt))
2835       Обновляет ErrorMessage операцией += с LINE_TERMINATOR
2836       Обновляет ErrorMessage операцией += с LOCTEXT("AdvancedCopyPackages_CopyErrorsSuccesslist", "Some files were copied successfully.").ToString()
2838     Записывает в LogMessage значение FText::FromString(ErrorMessage)
2840   Иначе
2842     Вызывает AdvancedCopyLog.NewPage(LOCTEXT("AdvancedCopyPackages_CompletePage", "Advanced content copy completed successfully!"))
2843     Цикл — for (auto FileIt = SuccessfullyCopiedSourcePackages.CreateConstIterator(); FileIt; ++FileIt)
2845       Если (!FileIt->IsNone())
2847         Вызывает AdvancedCopyLog.Info(FText::FromName(*FileIt))
2852   Вызывает AdvancedCopyLog.Notify(LogMessage, /*InSeverityFilter=*/EMessageSeverity::Error, /*bForce=*/(Severity <= NotificationSeverityFilter))
2853   Возвращает true
2855 Возвращает false
```

<a id="sym-934006"></a>

## UAssetToolsImpl::AdvancedCopyPackages::__anon9606a7660b02

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2704 · function

```
UAssetToolsImpl::AdvancedCopyPackages::__anon9606a7660b02()
```

Лямбда AST · строки 2704–2719

```
2703 Захват лямбды — [&Consolidations, &Requests, &ObjectsAndSubObjectsToReplaceWithin, &ExistingObjectSet]
2705 Вызывает check(Requests.Num() == 0)
2707 Если (Consolidations.Num() > 0)
2709   Вызывает Requests.Reserve(Consolidations.Num())
2710   Перебор — for (TPair<UObject*, TArray<UObject*, TInlineAllocator<1>>>&Consolidation : Consolidations)
2712     Вызывает Requests.Add(ObjectTools::FReplaceRequest{ Consolidation.Key, Consolidation.Value })
2714   Вызывает ObjectTools::ConsolidateObjects(Requests, ObjectsAndSubObjectsToReplaceWithin, ExistingObjectSet, false)
2716   Вызывает Consolidations.Reset()
2717   Вызывает Requests.Reset()
```

<a id="sym-934007"></a>

## UAssetToolsImpl::AdvancedCopyPackages::__anon9606a7660c02

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2734 · function

```
UAssetToolsImpl::AdvancedCopyPackages::__anon9606a7660c02(const FString& Path)
```

Лямбда AST · строки 2734–2734

```
2734 Захват лямбды — []
2734 Возвращает FName(*Path)
```

<a id="sym-934008"></a>

## UAssetToolsImpl::AdvancedCopyPackages

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2858 · function

```
bool UAssetToolsImpl::AdvancedCopyPackages(const FAdvancedCopyParams & CopyParams,const TArray<TMap<FString,FString>> & PackagesAndDestinations) const
```

AST · строки 2858–2886

```
2860 Объявляет — bool bResult = false;
2861 Объявляет — FDuplicatedObjects DuplicatedObjects;
2863 Объявляет — TMap<FString, FString> FlattenedDestinationMap;
2864 Если (FlattenAdvancedCopyDestinations(PackagesAndDestinations, FlattenedDestinationMap))
2866   Записывает в bResult значение AdvancedCopyPackages(FlattenedDestinationMap, CopyParams.bShouldForceSave, CopyParams.bCopyOverAllDestinationOverlaps, &DuplicatedObjects, EMessageSeverity::Info)
2869 Если (CopyParams.OnCopyComplete.IsBound())
2871   Объявляет — TArray<FAssetRenameData> AllCopiedAssets;
2872   Перебор — for (const TMap<TSoftObjectPtr<UObject>, TSoftObjectPtr<UObject>>& PerPackageCopies : DuplicatedObjects)
2874     Перебор — for (const TPair<TSoftObjectPtr<UObject>, TSoftObjectPtr<UObject>>& AssetSourceAndCopy : PerPackageCopies)
2876       Объявляет — const TSoftObjectPtr<UObject>& CopiedAsset = AssetSourceAndCopy.Value;
2877       Объявляет — FAssetRenameData& AssetRenameData = AllCopiedAssets.Emplace_GetRef(TWeakObjectPtr(CopiedAsset.Get()), CopiedAsset.GetLongPackageName(), CopiedAsset.GetAssetName());
2878       Записывает в AssetRenameData.OldObjectPath значение AssetSourceAndCopy.Key.ToSoftObjectPath()
2879       Записывает в AssetRenameData.NewObjectPath значение CopiedAsset.ToSoftObjectPath()
2882   Вызывает CopyParams.OnCopyComplete.Execute(bResult, AllCopiedAssets)
2885 Возвращает bResult
```

<a id="sym-934009"></a>

## UAssetToolsImpl::IsDiscoveringAssetsInProgress

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2888 · function

```
bool UAssetToolsImpl::IsDiscoveringAssetsInProgress() const
```

AST · строки 2888–2892

```
2890 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
2891 Возвращает AssetRegistryModule.Get().IsLoadingAssets()
```

<a id="sym-934010"></a>

## UAssetToolsImpl::OpenDiscoveringAssetsDialog

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2894 · function

```
void UAssetToolsImpl::OpenDiscoveringAssetsDialog(const FOnAssetsDiscovered & InOnAssetsDiscovered)
```

AST · строки 2894–2901

```
2896 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
2897 Если (AssetRegistryModule.Get().IsLoadingAssets())
2899   Вызывает SDiscoveringAssetsDialog::OpenDiscoveringAssetsDialog(InOnAssetsDiscovered)
```

<a id="sym-934011"></a>

## UAssetToolsImpl::RenameAssets

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2903 · function

```
bool UAssetToolsImpl::RenameAssets(const TArray<FAssetRenameData> & AssetsAndNames)
```

Возвращает результат AssetRenameManager->RenameAssets с аргументами AssetsAndNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2903–2906

```
2905 Возвращает AssetRenameManager->RenameAssets(AssetsAndNames)
```

<a id="sym-934012"></a>

## UAssetToolsImpl::RenameAssetsWithDialog

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2908 · function

```
EAssetRenameResult UAssetToolsImpl::RenameAssetsWithDialog(const TArray<FAssetRenameData> & AssetsAndNames,bool bAutoCheckout)
```

Возвращает результат AssetRenameManager->RenameAssetsWithDialog с аргументами AssetsAndNames, bAutoCheckout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2908–2911

```
2910 Возвращает AssetRenameManager->RenameAssetsWithDialog(AssetsAndNames, bAutoCheckout)
```

<a id="sym-934013"></a>

## UAssetToolsImpl::FindSoftReferencesToObject

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2913 · function

```
void UAssetToolsImpl::FindSoftReferencesToObject(FSoftObjectPath TargetObject,TArray<UObject * > & ReferencingObjects)
```

Передаёт управление AssetRenameManager->FindSoftReferencesToObject с аргументами TargetObject, ReferencingObjects. Сам вызов записан как отдельная инструкция.

AST · строки 2913–2916

```
2915 Вызывает AssetRenameManager->FindSoftReferencesToObject(TargetObject, ReferencingObjects)
```

<a id="sym-934014"></a>

## UAssetToolsImpl::FindSoftReferencesToObjects

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2918 · function

```
void UAssetToolsImpl::FindSoftReferencesToObjects(const TArray<FSoftObjectPath> & TargetObjects,TMap<FSoftObjectPath,TArray<UObject * >> & ReferencingObjects)
```

Передаёт управление AssetRenameManager->FindSoftReferencesToObjects с аргументами TargetObjects, ReferencingObjects. Сам вызов записан как отдельная инструкция.

AST · строки 2918–2921

```
2920 Вызывает AssetRenameManager->FindSoftReferencesToObjects(TargetObjects, ReferencingObjects)
```

<a id="sym-934015"></a>

## UAssetToolsImpl::RenameReferencingSoftObjectPaths

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2923 · function

```
void UAssetToolsImpl::RenameReferencingSoftObjectPaths(const TArray<UPackage * > PackagesToCheck,const TMap<FSoftObjectPath,FSoftObjectPath> & AssetRedirectorMap)
```

Передаёт управление AssetRenameManager->RenameReferencingSoftObjectPaths с аргументами PackagesToCheck, AssetRedirectorMap. Сам вызов записан как отдельная инструкция.

AST · строки 2923–2926

```
2925 Вызывает AssetRenameManager->RenameReferencingSoftObjectPaths(PackagesToCheck, AssetRedirectorMap)
```

<a id="sym-934016"></a>

## UAssetToolsImpl::ImportAssetsWithDialog

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2928 · function

```
TArray<UObject * > UAssetToolsImpl::ImportAssetsWithDialog(const FString & DestinationPath)
```

AST · строки 2928–2932

```
2930 Объявляет — const bool bAllowAsyncImport = false;
2931 Возвращает ImportAssetsWithDialogImplementation(DestinationPath, bAllowAsyncImport)
```

<a id="sym-934017"></a>

## UAssetToolsImpl::ImportAssetsWithDialogAsync

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2934 · function

```
void UAssetToolsImpl::ImportAssetsWithDialogAsync(const FString & DestinationPath)
```

AST · строки 2934–2938

```
2936 Объявляет — const bool bAllowAsyncImport = true;
2937 Вызывает ImportAssetsWithDialogImplementation(DestinationPath, bAllowAsyncImport)
```

<a id="sym-934018"></a>

## UAssetToolsImpl::ImportAssetsAutomated

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2940 · function

```
TArray<UObject * > UAssetToolsImpl::ImportAssetsAutomated(const UAutomatedAssetImportData * ImportData)
```

AST · строки 2940–2953

```
2942 Вызывает check(ImportData)
2944 Объявляет — FAssetImportParams Params;
2946 Записывает в Params.bAutomated значение true
2947 Записывает в Params.bForceOverrideExisting значение ImportData->bReplaceExisting
2948 Записывает в Params.bSyncToBrowser значение false
2949 Записывает в Params.SpecifiedFactory значение TStrongObjectPtr<UFactory>(ImportData->Factory)
2950 Записывает в Params.ImportData значение ImportData
2952 Возвращает ImportAssetsInternal(ImportData->Filenames, ImportData->DestinationPath, nullptr, Params)
```

<a id="sym-934019"></a>

## UAssetToolsImpl::ImportAssetTasks

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 2955 · function

```
void UAssetToolsImpl::ImportAssetTasks(const TArray<UAssetImportTask * > & ImportTasks)
```

AST с фрагментами · строки 2955–3004

```
2957 Объявляет — FScopedSlowTask SlowTask(static_cast<float>(ImportTasks.Num()), LOCTEXT("ImportSlowTask", "Importing"));
2958 Вызывает SlowTask.MakeDialog()
2960 Объявляет — FAssetImportParams Params;
2961 Записывает в Params.bSyncToBrowser значение false
2963 Объявляет — TArray<FString> Filenames;
2964 Вызывает Filenames.Add(TEXT(""))
2965 Объявляет — TArray<UPackage*> PackagesToSave;
2966 Перебор — for (UAssetImportTask* ImportTask : ImportTasks)
2968   Если (!ImportTask)
2970     Вызывает UE_LOGF(LogAssetTools, Warning, "ImportAssetTasks() supplied an empty task")
2971     Переходит к следующей итерации — continue;
2974   Вызывает SlowTask.EnterProgressFrame(1, FText::Format(LOCTEXT("Import_ImportingFile", "Importing \"{0}\"..."), FText::FromString(FPaths::GetBaseFilename(ImportTask->Filename))))
2976   Записывает в Params.AssetImportTask значение ImportTask
2977   Записывает в Params.bAllowAsyncImport значение ImportTask->bAsync
2978   Записывает в Params.bForceOverrideExisting значение ImportTask->bReplaceExisting
2979   Записывает в Params.bAutomated значение ImportTask->bAutomated
2980   Записывает в Params.SpecifiedFactory значение TStrongObjectPtr<UFactory>(ImportTask->Factory)
2981   Записывает в Filenames[0] значение ImportTask->Filename
2983   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ImportTask->Result = ImportAssetsInternal(Filenames, ImportTask->DestinationPath, nullptr, Params);
2986   Вызывает PackagesToSave.Reset(ImportTask->Result.Num())
2987   Перебор — for (UObject* Object : ImportTask->Result)
2989     Вызывает ImportTask->ImportedObjectPaths.Add(Object->GetPathName())
2990     Если (ImportTask->bSave)
2992       Вызывает PackagesToSave.AddUnique(Object->GetOutermost())
2995   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // If this wasn't an async import through Interchange (and hence does not have valid AsyncResults), // save imported packages here if required. if (!ImportTask->AsyncResults.IsValid() && ImportTask->bSave)
3001   Вызывает UEditorLoadingAndSavingUtils::SavePackages(PackagesToSave, true)
```

<a id="sym-934020"></a>

## UAssetToolsImpl::ExportAssets

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3006 · function

```
void UAssetToolsImpl::ExportAssets(const TArray<FString> & AssetsToExport,const FString & ExportPath)
```

AST · строки 3006–3027

```
3008 Объявляет — TArray<UObject*> AssetObjectsToExport;
3009 Вызывает AssetObjectsToExport.Reserve(AssetsToExport.Num())
3011 Перебор — for (const FString& AssetStr : AssetsToExport)
3013   Объявляет — UObject* Asset = LoadObject<UObject>(nullptr, *AssetStr);
3014   Если (Asset)
3016     Вызывает AssetObjectsToExport.Add(Asset)
3018   Иначе
3020     Вызывает UE_LOGF(LogAssetTools, Error, "Could not load asset '%ls' to export it", *AssetStr)
3024 Объявляет — const bool bPromptIndividualFilenames = false;
3025 Объявляет — const bool bExportAsCleanFileName = false;
3026 Вызывает ExportAssetsInternal(AssetObjectsToExport, bPromptIndividualFilenames, bExportAsCleanFileName, ExportPath)
```

<a id="sym-934021"></a>

## UAssetToolsImpl::ExportAssets

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3029 · function

```
void UAssetToolsImpl::ExportAssets(const TArray<UObject * > & AssetsToExport,const FString & ExportPath) const
```

AST · строки 3029–3034

```
3031 Объявляет — const bool bPromptIndividualFilenames = false;
3032 Объявляет — const bool bSaveAsCleanFilename = false;
3033 Вызывает ExportAssetsInternal(AssetsToExport, bPromptIndividualFilenames, bSaveAsCleanFilename, ExportPath)
```

<a id="sym-934022"></a>

## UAssetToolsImpl::ExportAssetsWithCleanFilename

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3036 · function

```
void UAssetToolsImpl::ExportAssetsWithCleanFilename(const TArray<UObject * > & AssetsToExport,const FString & ExportPath) const
```

AST · строки 3036–3041

```
3038 Объявляет — const bool bPromptIndividualFilenames = false;
3039 Объявляет — const bool bSaveAsCleanFilename = true;
3040 Вызывает ExportAssetsInternal(AssetsToExport, bPromptIndividualFilenames, bSaveAsCleanFilename, ExportPath)
```

<a id="sym-934023"></a>

## UAssetToolsImpl::ExportAssetsWithDialog

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3043 · function

```
void UAssetToolsImpl::ExportAssetsWithDialog(const TArray<UObject * > & AssetsToExport,bool bPromptForIndividualFilenames)
```

AST · строки 3043–3047

```
3045 Объявляет — const bool bSaveAsCleanFilename = false;
3046 Вызывает ExportAssetsInternal(AssetsToExport, bPromptForIndividualFilenames, bSaveAsCleanFilename, TEXT(""))
```

<a id="sym-934024"></a>

## UAssetToolsImpl::ExportAssetsWithDialog

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3049 · function

```
void UAssetToolsImpl::ExportAssetsWithDialog(const TArray<FString> & AssetsToExport,bool bPromptForIndividualFilenames)
```

AST · строки 3049–3069

```
3051 Объявляет — TArray<UObject*> AssetObjectsToExport;
3052 Вызывает AssetObjectsToExport.Reserve(AssetsToExport.Num())
3054 Перебор — for (const FString& AssetStr : AssetsToExport)
3056   Объявляет — UObject* Asset = LoadObject<UObject>(nullptr, *AssetStr);
3057   Если (Asset)
3059     Вызывает AssetObjectsToExport.Add(Asset)
3061   Иначе
3063     Вызывает UE_LOGF(LogAssetTools, Error, "Could not load asset '%ls' to export it", *AssetStr)
3067 Объявляет — const bool bSaveAsCleanFilename = false;
3068 Вызывает ExportAssetsInternal(AssetObjectsToExport, bPromptForIndividualFilenames, bSaveAsCleanFilename, TEXT(""))
```

<a id="sym-934025"></a>

## UAssetToolsImpl::ExpandDirectories

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3071 · function

```
void UAssetToolsImpl::ExpandDirectories(const TArray<FString> & Files,const FString & DestinationPath,TArray<TPair<FString,FString>> & FilesAndDestinations) const
```

AST · строки 3071–3105

```
3074 Цикл — for ( int32 FileIdx = 0; FileIdx < Files.Num(); ++FileIdx )
3076   Объявляет — const FString& Filename = Files[FileIdx];
3079   Если ( IFileManager::Get().DirectoryExists(*Filename) )
3081     Объявляет — FString FolderName = FPaths::GetCleanFilename(Filename);
3084     Объявляет — FString SearchPath = Filename / FString(TEXT("*"));
3085     Объявляет — TArray<FString> SubFiles;
3086     Вызывает IFileManager::Get().FindFiles(SubFiles, *SearchPath, true, true)
3089     Объявляет — TArray<FString> FullPathItems;
3090     Перебор — for ( FString& SubFile : SubFiles )
3092       Вызывает FullPathItems.Add(Filename / SubFile)
3096     Объявляет — FString NewSubDestination = DestinationPath / FolderName;
3097     Вызывает ExpandDirectories(FullPathItems, NewSubDestination, FilesAndDestinations)
3099   Иначе
3102     Вызывает FilesAndDestinations.Emplace(Filename, DestinationPath)
```

<a id="sym-934026"></a>

## UAssetToolsImpl::ImportAssets

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3106 · function

```
TArray<UObject * > UAssetToolsImpl::ImportAssets(const TArray<FString> & Files,const FString & DestinationPath,UFactory * ChosenFactory,bool bSyncToBrowser,TArray<TPair<FString,FString>> * FilesAndDestinations,bool bAllowAsyncImport,bool bSceneImport) const
```

AST · строки 3106–3120

```
3108 Объявляет — const bool bForceOverrideExisting = false;
3110 Объявляет — FAssetImportParams Params;
3112 Записывает в Params.bAutomated значение false
3113 Записывает в Params.bForceOverrideExisting значение false
3114 Записывает в Params.bSyncToBrowser значение bSyncToBrowser
3115 Записывает в Params.SpecifiedFactory значение TStrongObjectPtr<UFactory>(ChosenFactory)
3116 Записывает в Params.bAllowAsyncImport значение bAllowAsyncImport
3117 Записывает в Params.bSceneImport значение bSceneImport
3119 Возвращает ImportAssetsInternal(Files, DestinationPath, FilesAndDestinations, Params)
```

<a id="sym-934027"></a>

## UAssetToolsImpl::CreateUniqueAssetName

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3122 · function

```
void UAssetToolsImpl::CreateUniqueAssetName(const FString & InBasePackageName,const FString & InSuffix,FString & OutPackageName,FString & OutAssetName)
```

AST · строки 3122–3191

```
3124 Объявляет — const FString SanitizedBasePackageName = UPackageTools::SanitizePackageName(InBasePackageName);
3126 Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(SanitizedBasePackageName);
3127 Объявляет — const FString BaseAssetNameWithSuffix = FPackageName::GetLongPackageAssetName(SanitizedBasePackageName) + InSuffix;
3128 Объявляет — const FString SanitizedBaseAssetName = ObjectTools::SanitizeObjectName(BaseAssetNameWithSuffix);
3130 Объявляет — int32 IntSuffix = 0;
3131 Объявляет — bool bObjectExists = false;
3133 Объявляет — int32 CharIndex = SanitizedBaseAssetName.Len() - 1;
3134 Цикл с условием — while (CharIndex >= 0 && SanitizedBaseAssetName[CharIndex] >= TEXT('0') && SanitizedBaseAssetName[CharIndex] <= TEXT('9'))
3136   Операция — --CharIndex
3138 Объявляет — FString TrailingInteger;
3139 Объявляет — FString TrimmedBaseAssetName = SanitizedBaseAssetName;
3140 Если (SanitizedBaseAssetName.Len() > 0 && CharIndex == -1)
3143   Обновляет TrimmedBaseAssetName операцией += с TEXT("_")
3144   Записывает в IntSuffix значение 2
3146 Если (CharIndex >= 0 && CharIndex < SanitizedBaseAssetName.Len() - 1)
3148   Записывает в TrailingInteger значение SanitizedBaseAssetName.RightChop(CharIndex + 1)
3149   Записывает в TrimmedBaseAssetName значение SanitizedBaseAssetName.Left(CharIndex + 1)
3150   Записывает в IntSuffix значение FCString::Atoi(*TrailingInteger)
3153 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
3155 Тело цикла — do
3157   Записывает в bObjectExists значение false
3158   Если ( IntSuffix < 1 )
3160     Записывает в OutAssetName значение SanitizedBaseAssetName
3162   Иначе
3164     Объявляет — FString Suffix = FString::Printf(TEXT("%d"), IntSuffix);
3165     Цикл с условием — while (Suffix.Len() < TrailingInteger.Len())
3167       Записывает в Suffix значение TEXT("0") + Suffix
3169     Записывает в OutAssetName значение FString::Printf(TEXT("%s%s"), *TrimmedBaseAssetName, *Suffix)
3172   Записывает в OutPackageName значение PackagePath + TEXT("/") + OutAssetName
3173   Объявляет — FString ObjectPath = OutPackageName + TEXT(".") + OutAssetName;
3176   Если ( !AssetRegistryModule.Get().IsLoadingAssets() )
3178     Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(ObjectPath));
3179     Если (AssetData.IsValid())
3181       Записывает в bObjectExists значение true
3184   Иначе
3186     Записывает в bObjectExists значение LoadObject<UObject>(nullptr, *ObjectPath, nullptr, LOAD_NoWarn | LOAD_NoRedirects) != nullptr
3188   Операция — IntSuffix++
3155 Условие продолжения — (bObjectExists != false)
```

<a id="sym-934028"></a>

## UAssetToolsImpl::AssetUsesGenericThumbnail

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3193 · function

```
bool UAssetToolsImpl::AssetUsesGenericThumbnail(const FAssetData & AssetData) const
```

AST · строки 3193–3256

```
3195 Если ( !AssetData.IsValid() )
3198   Возвращает false
3201 Если ( AssetData.IsAssetLoaded() )
3204   Объявляет — UObject* Asset = AssetData.GetAsset();
3205   Объявляет — FThumbnailRenderingInfo* RenderInfo = GUnrealEd->GetThumbnailManager()->GetRenderingInfo( Asset );
3206   Возвращает !RenderInfo || !RenderInfo->Renderer
3209 Если ( AssetData.AssetClassPath == UBlueprint::StaticClass()->GetClassPathName() )
3214   Объявляет — FString PackageFilename;
3215   Если ( FPackageName::DoesPackageExist(AssetData.PackageName.ToString(), &PackageFilename) )
3217     Объявляет — TSet<FName> ObjectFullNames;
3218     Объявляет — FThumbnailMap ThumbnailMap;
3220     Объявляет — FName ObjectFullName = FName(*AssetData.GetFullName());
3221     Вызывает ObjectFullNames.Add(ObjectFullName)
3223     Вызывает ThumbnailTools::LoadThumbnailsFromPackage(PackageFilename, ObjectFullNames, ThumbnailMap)
3225     Объявляет — FObjectThumbnail* ThumbnailPtr = ThumbnailMap.Find(ObjectFullName);
3226     Если (ThumbnailPtr)
3228       Возвращает (*ThumbnailPtr).IsEmpty()
3231     Возвращает true
3234 Иначе
3237   Объявляет — UClass* Class = FindObject<UClass>(AssetData.AssetClassPath);
3239   Объявляет — UObject* ClassCDO = nullptr;
3240   Если (Class != nullptr)
3242     Записывает в ClassCDO значение Class->GetDefaultObject()
3246   Объявляет — FThumbnailRenderingInfo* RenderInfo = nullptr;
3247   Если (ClassCDO != nullptr)
3249     Записывает в RenderInfo значение GUnrealEd->GetThumbnailManager()->GetRenderingInfo( ClassCDO )
3252   Возвращает !RenderInfo || !RenderInfo->Renderer
3255 Возвращает false
```

<a id="sym-934029"></a>

## UAssetToolsImpl::DiffAgainstDepot

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3258 · function

```
void UAssetToolsImpl::DiffAgainstDepot(UObject * InObject,const FString & InPackagePath,const FString & InPackageName) const
```

AST · строки 3258–3313

```
3260 Вызывает check( InObject )
3263 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
3264 Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> UpdateStatusOperation = ISourceControlOperation::Create<FUpdateStatus>();
3265 Вызывает UpdateStatusOperation->SetUpdateHistory(true)
3266 Вызывает SourceControlProvider.Execute(UpdateStatusOperation, SourceControlHelpers::PackageFilename(InPackagePath))
3269 Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(SourceControlHelpers::PackageFilename(InPackagePath), EStateCacheUsage::Use);
3272 Если ( SourceControlState.IsValid() && InObject != nullptr && SourceControlState->IsSourceControlled() )
3275   Объявляет — FString RelativeFileName;
3276   Если (FPackageName::DoesPackageExist(InPackagePath, &RelativeFileName))
3278     Если (SourceControlState->GetHistorySize() > 0)
3280       Объявляет — TSharedPtr<ISourceControlRevision, ESPMode::ThreadSafe> Revision = SourceControlState->GetHistoryItem(0);
3281       Вызывает check(Revision.IsValid())
3284       Объявляет — FString AbsoluteFileName = FPaths::ConvertRelativePathToFull(RelativeFileName);
3285       Объявляет — FString TempFileName;
3286       Если (UPackage* TempPackage = DiffUtils::LoadPackageForDiff(Revision))
3289         Объявляет — UObject* OldObject = FindObject<UObject>(TempPackage, *InPackageName);
3292         Если (OldObject == nullptr)
3294           Записывает в OldObject значение TempPackage->FindAssetInPackage()
3297         Если (OldObject != nullptr)
3300           Объявляет — FRevisionInfo OldRevision;
3301           Записывает в OldRevision.Changelist значение Revision->GetCheckInIdentifier()
3302           Записывает в OldRevision.Date значение Revision->GetDate()
3303           Записывает в OldRevision.Revision значение Revision->GetRevision()
3305           Объявляет — FRevisionInfo NewRevision;
3306           Записывает в NewRevision.Revision значение TEXT("")
3307           Вызывает DiffAssets(OldObject, InObject, OldRevision, NewRevision)
```

<a id="sym-934030"></a>

## UAssetToolsImpl::DiffAssets

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3315 · function

```
void UAssetToolsImpl::DiffAssets(UObject * OldAsset,UObject * NewAsset,const struct FRevisionInfo & OldRevision,const struct FRevisionInfo & NewRevision) const
```

AST · строки 3315–3356

```
3317 Если (OldAsset == nullptr && NewAsset == nullptr)
3319   Вызывает UE_LOGF(LogAssetTools, Warning, "DiffAssets: Both of the supplied assets were nullptr.")
3320   Завершает вызов без значения
3324 Объявляет — const auto AssetClassFallback = [NewAsset, OldAsset]()->UClass* { if (OldAsset) { return OldAsset->GetClass(); } if (NewAsset) { return NewAsset->GetClass(); } check(false); // this should never happen return nullptr; };
3338 Объявляет — const UClass* OldClass = OldAsset ? OldAsset->GetClass() : AssetClassFallback();
3339 Объявляет — const UClass* NewClass = NewAsset ? NewAsset->GetClass() : AssetClassFallback();
3342 Если (OldClass == NewClass)
3345   Объявляет — TWeakPtr<IAssetTypeActions> Actions = GetAssetTypeActionsForClass( NewClass );
3346   Если (Actions.IsValid())
3349     Вызывает Actions.Pin()->PerformAssetDiff(OldAsset, NewAsset, OldRevision, NewRevision)
3352 Иначе
3354   Вызывает UE_LOGF(LogAssetTools, Warning, "DiffAssets: Classes were not the same.")
```

<a id="sym-934031"></a>

## UAssetToolsImpl::DiffAssets::__anon9606a7660d02

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3325 · function

```
UClass * UAssetToolsImpl::DiffAssets::__anon9606a7660d02()
```

Лямбда AST · строки 3325–3336

```
3324 Захват лямбды — [NewAsset, OldAsset]
3326 Если (OldAsset)
3328   Возвращает OldAsset->GetClass()
3330 Если (NewAsset)
3332   Возвращает NewAsset->GetClass()
3334 Вызывает check(false)
3335 Возвращает nullptr
```

<a id="sym-934032"></a>

## UAssetToolsImpl::DumpAssetToTempFile

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3358 · function

```
FString UAssetToolsImpl::DumpAssetToTempFile(UObject * Asset) const
```

AST · строки 3358–3392

```
3361 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
3363 Объявляет — FStringOutputDevice Archive;
3364 Объявляет — const FExportObjectInnerContext Context;
3367 Если (Asset)
3369   Вызывает UExporter::ExportToOutputDevice(&Context, Asset, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified|PPF_Copy|PPF_Delimited|PPF_ForDiff, false, Asset->GetOuter())
3375 Объявляет — static int TempFileNum = 0;
3378 Объявляет — FString AssetName = Asset? Asset->GetName() : TEXT("empty");
3379 Объявляет — FString RelTempFileName = FString::Printf(TEXT("%sText%s-%d.txt"), *FPaths::DiffDir(), *AssetName, TempFileNum++);
3380 Объявляет — FString AbsoluteTempFileName = FPaths::ConvertRelativePathToFull(RelTempFileName);
3383 Если ( !FFileHelper::SaveStringToFile( Archive, *AbsoluteTempFileName ) )
3386   Возвращает TEXT("")
3388 Иначе
3390   Возвращает AbsoluteTempFileName
```

<a id="sym-934033"></a>

## WrapArgument

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3394 · function

```
FString WrapArgument(const FString & Argument)
```

AST · строки 3394–3400

```
3397 Возвращает FString::Printf(TEXT("%s%s%s"), (Argument.StartsWith("\"")) ? TEXT(""): TEXT("\""), *Argument, (Argument.EndsWith("\"")) ? TEXT(""): TEXT("\""))
```

<a id="sym-934034"></a>

## UAssetToolsImpl::CreateDiffProcess

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3402 · function

```
bool UAssetToolsImpl::CreateDiffProcess(const FString & DiffCommand,const FString & OldTextFilename,const FString & NewTextFilename,const FString & DiffArgs) const
```

AST · строки 3402–3459

```
3405 Объявляет — FString Arguments = FString::Printf( TEXT("%s %s %s"),*WrapArgument(OldTextFilename), *WrapArgument(NewTextFilename), *DiffArgs );
3407 Объявляет — bool bTryRunDiff = true;
3408 Объявляет — FString NewDiffCommand = DiffCommand;
3410 Цикл с условием — while (bTryRunDiff)
3413   Если (FPlatformProcess::CreateProc(*NewDiffCommand, *Arguments, true, false, false, nullptr, 0, nullptr, nullptr).IsValid())
3415     Возвращает true
3417   Иначе
3419     Объявляет — const FText Message = FText::Format(NSLOCTEXT("AssetTools", "DiffFail", "The currently set diff tool '{0}' could not be run. Would you like to set a new diff tool?"), FText::FromString(DiffCommand));
3420     Объявляет — EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNo, Message);
3421     Если (Response == EAppReturnType::No)
3423       Записывает в bTryRunDiff значение false
3425     Иначе
3427       Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
3428       Вызывает check(DesktopPlatform)
3430       Объявляет — const FText FileFilterType = NSLOCTEXT("AssetTools", "Executables", "Executables");
3431       Ветка препроцессора — #if PLATFORM_WINDOWS
3432         Объявляет — const FString FileFilterText = FString::Printf(TEXT("%s (*.exe)|*.exe"), *FileFilterType.ToString());
3433         Ветка препроцессора — #elif PLATFORM_MAC
3434           Объявляет — const FString FileFilterText = FString::Printf(TEXT("%s (*.app)|*.app"), *FileFilterType.ToString());
3435           Ветка препроцессора — #else
3436             Объявляет — const FString FileFilterText = FString::Printf(TEXT("%s"), *FileFilterType.ToString());
3439       Объявляет — TArray<FString> OutFiles;
3440       Если (DesktopPlatform->OpenFileDialog( nullptr, NSLOCTEXT("AssetTools", "ChooseDiffTool", "Choose Diff Tool").ToString(), TEXT(""), TEXT(""), FileFilterText, EFileDialogFlags::None, OutFiles))
3449         Объявляет — UEditorLoadingSavingSettings& Settings = *GetMutableDefault<UEditorLoadingSavingSettings>();
3450         Записывает в Settings.TextDiffToolPath.FilePath значение OutFiles[0]
3451         Вызывает Settings.SaveConfig()
3452         Записывает в NewDiffCommand значение OutFiles[0]
3458 Возвращает false
```

<a id="sym-934035"></a>

## UAssetToolsImpl::MigratePackages

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3461 · function

```
void UAssetToolsImpl::MigratePackages(const TArray<FName> & PackageNamesToMigrate) const
```

AST · строки 3461–3466

```
3463 Объявляет — FMigrationOptions Options = FMigrationOptions();
3464 Записывает в Options.bPrompt значение true
3465 Вызывает MigratePackages(PackageNamesToMigrate, FString(), Options)
```

<a id="sym-934036"></a>

## UAssetToolsImpl::MigratePackages

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3468 · function

```
void UAssetToolsImpl::MigratePackages(const TArray<FName> & PackageNamesToMigrate,const FString & DestinationPath,const struct FMigrationOptions & Options) const
```

AST · строки 3468–3471

```
3470 Вызывает MigratePackages(PackageNamesToMigrate, DestinationPath, TSet<FName>(), TSet<FName>(), Options)
```

<a id="sym-934037"></a>

## UAssetToolsImpl::MigratePackages

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3473 · function

```
void UAssetToolsImpl::MigratePackages(const TArray<FName> & PackageNamesToMigrate,const FString & DestinationPath,TSet<FName> AllDependenciesToMigrate,TSet<FName> ExcludedDependencies,const struct FMigrationOptions & Options) const
```

AST · строки 3473–3506

```
3476 Объявляет — const bool bPromptUserToSave = CanShowDialogs() && Options.bPrompt;
3477 Объявляет — const bool bSaveMapPackages = true;
3478 Объявляет — const bool bSaveContentPackages = true;
3479 Если (FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages))
3481   Объявляет — auto RunMigratePackages = [this, PackageNamesToMigrate, DestinationPath, Options, AllDependenciesToMigrate = MoveTemp(AllDependenciesToMigrate), ExcludedDependencies = MoveTemp(ExcludedDependencies)]() mutable { bool bSanitizeInputs = true; if (AllDependenciesToMigrate.IsEmpty() && ExcludedDependencies.IsEmpty()) { BuildMigrateDependencies(PackageNamesToMigrate, AllDependenciesToMigrate, ExcludedDependencies); bSanitizeInputs = false; } PerformMigratePackages(PackageNamesToMigrate, DestinationPath, Options, AllDependenciesToMigrate, ExcludedDependencies, bSanitizeInputs); };
3492   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
3493   Если (AssetRegistryModule.Get().IsLoadingAssets())
3496     Вызывает SDiscoveringAssetsDialog::OpenDiscoveringAssetsDialog( SDiscoveringAssetsDialog::FOnAssetsDiscovered::CreateLambda(RunMigratePackages) )
3500   Иначе
3503     Вызывает RunMigratePackages()
```

<a id="sym-934038"></a>

## UAssetToolsImpl::MigratePackages::__anon9606a7660e02

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3482 · function

```
UAssetToolsImpl::MigratePackages::__anon9606a7660e02()
```

Лямбда AST · строки 3482–3490

```
3481 Захват лямбды — [this, PackageNamesToMigrate, DestinationPath, Options, AllDependenciesToMigrate = MoveTemp(AllDependenciesToMigrate), ExcludedDependencies = MoveTemp(ExcludedDependencies)]
3483 Объявляет — bool bSanitizeInputs = true;
3484 Если (AllDependenciesToMigrate.IsEmpty() && ExcludedDependencies.IsEmpty())
3486   Вызывает BuildMigrateDependencies(PackageNamesToMigrate, AllDependenciesToMigrate, ExcludedDependencies)
3487   Записывает в bSanitizeInputs значение false
3489 Вызывает PerformMigratePackages(PackageNamesToMigrate, DestinationPath, Options, AllDependenciesToMigrate, ExcludedDependencies, bSanitizeInputs)
```

<a id="sym-934039"></a>

## UAssetToolsImpl::GetOnPackageMigration

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3508 · function

```
UE::AssetTools::FOnPackageMigration & UAssetToolsImpl::GetOnPackageMigration()
```

Границы Ctags · строки 3508–3511

```
3510 Возвращает OnPackageMigration
```

<a id="sym-934040"></a>

## UAssetToolsImpl::OnNewImportRecord

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3513 · function

```
void UAssetToolsImpl::OnNewImportRecord(UClass * AssetType,const FString & FileExtension,bool bSucceeded,bool bWasCancelled,const FDateTime & StartTime)
```

AST · строки 3513–3527

```
3516 Если (AssetType != nullptr && FEngineAnalytics::IsAvailable())
3518   Объявляет — TArray<FAnalyticsEventAttribute> Attribs;
3519   Вызывает Attribs.Add(FAnalyticsEventAttribute(TEXT("AssetType"), AssetType->GetName()))
3520   Вызывает Attribs.Add(FAnalyticsEventAttribute(TEXT("FileExtension"), FileExtension))
3521   Вызывает Attribs.Add(FAnalyticsEventAttribute(TEXT("Outcome"), bSucceeded ? TEXT("Success") : (bWasCancelled ? TEXT("Cancelled") : TEXT("Failed"))))
3522   Объявляет — FTimespan TimeTaken = FDateTime::UtcNow() - StartTime;
3523   Вызывает Attribs.Add(FAnalyticsEventAttribute(TEXT("TimeTaken.Seconds"), (float)TimeTaken.GetTotalSeconds()))
3525   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.ImportAsset"), Attribs)
```

<a id="sym-934041"></a>

## UAssetToolsImpl::OnNewCreateRecord

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3529 · function

```
void UAssetToolsImpl::OnNewCreateRecord(UClass * AssetType,bool bDuplicated)
```

AST · строки 3529–3540

```
3532 Если (AssetType != nullptr && FEngineAnalytics::IsAvailable())
3534   Объявляет — TArray<FAnalyticsEventAttribute> Attribs;
3535   Вызывает Attribs.Add(FAnalyticsEventAttribute(TEXT("AssetType"), AssetType->GetName()))
3536   Вызывает Attribs.Add(FAnalyticsEventAttribute(TEXT("Duplicated"), bDuplicated? TEXT("Yes") : TEXT("No")))
3538   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.CreateAsset"), Attribs)
```

<a id="sym-934042"></a>

## UAssetToolsImpl::ImportAssetsInternal

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3542 · function

```
TArray<UObject * > UAssetToolsImpl::ImportAssetsInternal(const TArray<FString> & Files,const FString & RootDestinationPath,TArray<TPair<FString,FString>> * FilesAndDestinationsPtr,const FAssetImportParams & Params) const
```

AST · строки 3542–4356

```
3544 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, GIsRunningUnattendedScript || Params.bAutomated);
3546 Объявляет — UFactory* SpecifiedFactory = Params.SpecifiedFactory.Get();
3547 Объявляет — const bool bForceOverrideExisting = Params.bForceOverrideExisting;
3548 Объявляет — const bool bSyncToBrowser = Params.bSyncToBrowser;
3549 Объявляет — const bool bAutomatedImport = Params.bAutomated || GIsAutomationTesting;
3551 Объявляет — TArray<UObject*> ReturnObjects;
3552 Объявляет — TArray<FString> ValidFiles;
3553 Вызывает ValidFiles.Reserve(Files.Num())
3554 Цикл — for (int32 FileIndex = 0; FileIndex < Files.Num(); ++FileIndex)
3556   Если (!Files[FileIndex].IsEmpty())
3558     Объявляет — FString InputFile = Files[FileIndex];
3559     Вызывает FPaths::NormalizeDirectoryName(InputFile)
3560     Вызывает ValidFiles.Add(InputFile)
3563 Объявляет — TMap< FString, TArray<UFactory*> > ExtensionToFactoriesMap;
3564 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
3567 Объявляет — const bool bUseInterchangeFramework = [SpecifiedFactory, &InterchangeManager]() { return UInterchangeManager::IsInterchangeImportEnabled() && (SpecifiedFactory == nullptr); }();
3572 Объявляет — TArray<TPair<FString, FString>> FilesAndDestinations;
3573 Если (FilesAndDestinationsPtr == nullptr)
3575   Вызывает ExpandDirectories(ValidFiles, RootDestinationPath, FilesAndDestinations)
3577 Иначе
3579   Записывает в FilesAndDestinations значение (*FilesAndDestinationsPtr)
3583 Объявляет — FString UnallowedFilesString;
3585 Вызывает FilesAndDestinations.RemoveAll([&UnallowedFilesString, this](const TPair<FString, FString>& InValue) { FStringView Extension = FPathViews::GetExtension(InValue.Key); if (!IsImportExtensionAllowed(Extension)) { if (!UnallowedFilesString.IsEmpty()) { UnallowedFilesString += TEXT("\n"); } UnallowedFilesString += InValue.Key; return true; } return false; })
3602 Объявляет — FText ErrorMsg;
3603 Если (!UnallowedFilesString.IsEmpty())
3605   Записывает в ErrorMsg значение FText::Format(LOCTEXT("UnsupportedFileImport", "Unsupported file format to import:\n{0}"), FText::FromString(UnallowedFilesString))
3608 Если (!ErrorMsg.IsEmpty())
3610   Вызывает AssetViewUtils::ShowErrorNotifcation(ErrorMsg)
3614 Если (SpecifiedFactory == nullptr)
3618   Цикл — for(TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
3620     Если (!(*ClassIt)->IsChildOf(UFactory::StaticClass()) || ((*ClassIt)->HasAnyClassFlags(CLASS_Abstract)) || (*ClassIt)->IsChildOf(USceneImportFactory::StaticClass()))
3622       Переходит к следующей итерации — continue;
3625     Объявляет — UFactory* Factory = Cast<UFactory>((*ClassIt)->GetDefaultObject());
3627     Если (!Factory->bEditorImport)
3629       Переходит к следующей итерации — continue;
3632     Объявляет — TArray<FString> FactoryExtensions;
3633     Вызывает Factory->GetSupportedFileExtensions(FactoryExtensions)
3635     Перебор — for(const TPair<FString, FString>& FileDest : FilesAndDestinations)
3637       Объявляет — const FString FileExtension = FPaths::GetExtension(FileDest.Key);
3640       Если (FactoryExtensions.Contains(FileExtension))
3642         Объявляет — TArray<UFactory*>& ExistingFactories = ExtensionToFactoriesMap.FindOrAdd(FileExtension);
3646         Объявляет — bool bFactoryAlreadyInMap = false;
3647         Цикл — for(auto FoundFactoryIt = ExistingFactories.CreateConstIterator(); FoundFactoryIt; ++FoundFactoryIt)
3649           Если ((*FoundFactoryIt)->GetClass() == Factory->GetClass())
3651             Записывает в bFactoryAlreadyInMap значение true
3652             Выходит из ближайшего цикла или switch — break;
3656         Если (!bFactoryAlreadyInMap)
3661           Объявляет — UFactory* NewFactory = NewObject<UFactory>(GetTransientPackage(), Factory->GetClass());
3662           Если (NewFactory->ConfigureProperties())
3664             Вызывает NewFactory->AddToRoot()
3665             Вызывает ExistingFactories.Add(NewFactory)
3672 Иначе
3672   Если (SpecifiedFactory->bEditorImport && !bAutomatedImport)
3675     Объявляет — TArray<FString> FactoryExtensions;
3676     Вызывает SpecifiedFactory->GetSupportedFileExtensions(FactoryExtensions)
3678     Цикл — for(auto FileIt = ValidFiles.CreateConstIterator(); FileIt; ++FileIt)
3680       Объявляет — const FString FileExtension = FPaths::GetExtension(*FileIt);
3683       Если (!FactoryExtensions.Contains(FileExtension))
3685         Переходит к следующей итерации — continue;
3688       Объявляет — TArray<UFactory*>& ExistingFactories = ExtensionToFactoriesMap.FindOrAdd(FileExtension);
3692       Объявляет — bool bFactoryAlreadyInMap = false;
3693       Цикл — for(auto FoundFactoryIt = ExistingFactories.CreateConstIterator(); FoundFactoryIt; ++FoundFactoryIt)
3695         Если ((*FoundFactoryIt)->GetClass() == SpecifiedFactory->GetClass())
3697           Записывает в bFactoryAlreadyInMap значение true
3698           Выходит из ближайшего цикла или switch — break;
3702       Если (!bFactoryAlreadyInMap)
3707         Объявляет — UFactory* NewFactory = NewObject<UFactory>(GetTransientPackage(), SpecifiedFactory->GetClass());
3708         Если (NewFactory->ConfigureProperties())
3710           Вызывает NewFactory->AddToRoot()
3711           Вызывает ExistingFactories.Add(NewFactory)
3718 Перебор — for(TPair<FString, TArray<UFactory*>>& ExtensionToFactories : ExtensionToFactoriesMap)
3720   Вызывает ExtensionToFactories.Value.Sort(&UFactory::SortFactoriesByPriority)
3724 Объявляет — bool bOverwriteAll = false;
3725 Объявляет — bool bReplaceAll = false;
3726 Объявляет — bool bDontOverwriteAny = false;
3727 Объявляет — bool bDontReplaceAny = false;
3728 Если (bAutomatedImport)
3730   Записывает в bOverwriteAll значение bReplaceAll = bForceOverrideExisting
3731   Записывает в bDontOverwriteAny значение bDontReplaceAny = !bForceOverrideExisting
3734 Объявляет — TArray<UFactory*> UsedFactories;
3735 Объявляет — bool bImportWasCancelled = false;
3736 Объявляет — bool bShowSlowTask = !bUseInterchangeFramework;
3737 Объявляет — bool bOnlyInterchangeImport = bUseInterchangeFramework;
3738 Если (bUseInterchangeFramework)
3740   Цикл — for (int32 FileIdx = 0; FileIdx < FilesAndDestinations.Num(); ++FileIdx)
3745     Объявляет — const FString& Filename = FilesAndDestinations[FileIdx].Key;
3747     Объявляет — UE::Interchange::FScopedSourceData ScopedSourceData(Filename);
3749     Если (!InterchangeManager.CanTranslateSourceData(ScopedSourceData.GetSourceData(), Params.bSceneImport))
3751       Записывает в bOnlyInterchangeImport значение false
3752       Выходит из ближайшего цикла или switch — break;
3757   Если (!bOnlyInterchangeImport)
3759     Если (Files.Num() > 1)
3763       Записывает в bShowSlowTask значение true
3766   Иначе
3769     Записывает в bShowSlowTask значение false
3774 Объявляет — FScopedSlowTask SlowTask(static_cast<float>(ValidFiles.Num()), LOCTEXT("ImportSlowTask", "Importing"), bShowSlowTask);
3776 Если (bShowSlowTask && ValidFiles.Num() > 1)
3780   Вызывает SlowTask.MakeDialog(true)
3783 Операция — struct FInterchangeImportStatus { explicit FInterchangeImportStatus(int32 NumFiles) : InterchangeResultsContainer(NewObject<UInterchangeResultsContainer>(GetTransientPackage())), ImportCount(NumFiles) {} TStrongObjectPtr<UInterchangeResultsContainer> InterchangeResultsContainer; TArray<TWeakObjectPtr<UObject>> ImportedObjects; std::atomic<int32> ImportCount; }
3795 Объявляет — TSharedPtr<FInterchangeImportStatus, ESPMode::ThreadSafe> ImportStatus = MakeShared<FInterchangeImportStatus>(FilesAndDestinations.Num());
3798 Цикл — for(int32 FileIdx = 0; FileIdx < FilesAndDestinations.Num() && !bImportWasCancelled; ++FileIdx)
3803   Объявляет — const FString& Filename = FilesAndDestinations[FileIdx].Key;
3805   Объявляет — FString DestinationPath;
3806   Объявляет — FString ErrorMsg;
3807   Если (!FPackageName::TryConvertFilenameToLongPackageName(ObjectTools::SanitizeObjectPath(FilesAndDestinations[FileIdx].Value), DestinationPath, &ErrorMsg))
3809     Объявляет — const FText Message = FText::Format(LOCTEXT("CannotConvertDestinationPath", "Can't import the file '{0}' because the destination path '{1}' cannot be converted to a package path."), FText::FromString(Filename), FText::FromString(DestinationPath));
3810     Если (!bAutomatedImport)
3812       Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
3815     Вызывает UE_LOGF(LogAssetTools, Warning, "%ls", *ErrorMsg)
3816     Вызывает UE_LOGF(LogAssetTools, Warning, "%ls", *Message.ToString())
3818     Переходит к следующей итерации — continue;
3822   Если (!FPackageName::IsValidPath(DestinationPath))
3824     Объявляет — const FText Message = FText::Format(LOCTEXT("InvalidDestinationPath", "Can't import the file '{0}' because the destination path '{1}' is not a valid package path for the current project."), FText::FromString(Filename), FText::FromString(DestinationPath));
3825     Если (!bAutomatedImport)
3827       Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
3830     Вызывает UE_LOGF(LogAssetTools, Warning, "%ls", *ErrorMsg)
3831     Вызывает UE_LOGF(LogAssetTools, Warning, "%ls", *Message.ToString())
3833     Переходит к следующей итерации — continue;
3836   Если (bUseInterchangeFramework)
3838     Объявляет — UE::Interchange::FScopedSourceData ScopedSourceData(Filename);
3840     Если (InterchangeManager.CanTranslateSourceData(ScopedSourceData.GetSourceData(), Params.bSceneImport))
3842       Объявляет — FImportAssetParameters ImportAssetParameters;
3843       Записывает в ImportAssetParameters.bIsAutomated значение bAutomatedImport
3844       Записывает в ImportAssetParameters.bFollowRedirectors значение UE::AssetTools::Private::bFollowRedirectorsWhenImporting
3845       Записывает в ImportAssetParameters.ReimportAsset значение nullptr
3846       Записывает в ImportAssetParameters.bReplaceExisting значение bForceOverrideExisting
3847       Если (Params.AssetImportTask && !Params.AssetImportTask->DestinationName.IsEmpty())
3849         Записывает в ImportAssetParameters.DestinationName значение Params.AssetImportTask->DestinationName
3852       Объявляет — TFunction<void(UE::Interchange::FImportResult&)> AppendImportResult = // Note: ImportStatus captured by value so that the lambda keeps the shared ptr alive [ImportStatus, ImportTask = Params.AssetImportTask](UE::Interchange::FImportResult& Result) { ImportStatus->InterchangeResultsContainer->Append(Result.GetResults()); ImportStatus->ImportedObjects.Append(Result.GetImportedObjects()); // If imported through an AssetImportTask object, and it's set to save after import, do this here. if (ImportTask && ImportTask->bSave) { TArray<UPackage*> PackagesToSave; for (UObject* Object : Result.GetImportedObjects()) { PackagesToSave.Add(Object->GetOutermost()); } constexpr bool bDirtyOnly = true; UEditorLoadingAndSavingUtils::SavePackages(PackagesToSave, bDirtyOnly); } };
3873       Объявляет — TFunction<void(UE::Interchange::FImportResult&)> AppendAndBroadcastImportResultIfNeeded = // Note: ImportStatus captured by value so that the lambda keeps the shared ptr alive [bSceneImport = Params.bSceneImport, ImportStatus, AppendImportResult, bSyncToBrowser](UE::Interchange::FImportResult& Result) { AppendImportResult(Result); if (--ImportStatus->ImportCount == 0) { UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager(); InterchangeManager.OnBatchImportComplete.Broadcast(ImportStatus->InterchangeResultsContainer); TArray<UObject*> MainAssets; if (bSceneImport) { for (const TWeakObjectPtr<UObject>& WeakObject : ImportStatus->ImportedObjects) { if (WeakObject.IsValid() && WeakObject->IsA<UInterchangeSceneImportAsset>()) { MainAssets.Add(WeakObject.Get()); // There should be only one anyway break; } } } else { for (const TWeakObjectPtr<UObject>& WeakObject : ImportStatus->ImportedObjects) { if (WeakObject.IsValid() && WeakObject->IsAsset()) { MainAssets.Add(WeakObject.Get()); } } } for (UObject* Object : MainAssets) { if (Object->IsAsset()) { FAssetRegistryModule::AssetCreated(Object); GEditor->BroadcastObjectReimported(Object); } } const IConsoleVariable* Var = IConsoleManager::Get().FindConsoleVariable(TEXT("Interchange.FeatureFlags.Import.SyncToBrowser")); // Declared in InterchangeEditorModule.cpp // Content Browser sync is editor-only behavior and must stay disabled in commandlets. // In non-commandlet contexts, the CVar overrides the passed value when available. const bool bResolvedSyncToBrowser = IsRunningCommandlet() ? false : (Var ? Var->GetBool() : bSyncToBrowser); if (bResolvedSyncToBrowser) { UAssetToolsImpl::Get().SyncBrowserToAssets(MainAssets); } } };
3929       Если (Params.bSceneImport || (Params.SpecifiedFactory && Params.SpecifiedFactory->GetClass()->IsChildOf(USceneImportFactory::StaticClass())))
3931         Объявляет — TPair<UE::Interchange::FAssetImportResultRef, UE::Interchange::FSceneImportResultRef> InterchangeResults = InterchangeManager.ImportSceneAsync(DestinationPath, ScopedSourceData.GetSourceData(), ImportAssetParameters);
3935         Если ( Params.AssetImportTask)
3937           Записывает в Params.AssetImportTask->AsyncResults значение InterchangeResults.Get<0>()
3940         Вызывает InterchangeResults.Get<0>()->OnDone(AppendImportResult)
3940         Операция — ;
3941         Вызывает InterchangeResults.Get<1>()->OnDone(AppendAndBroadcastImportResultIfNeeded)
3943         Если (!Params.bAllowAsyncImport)
3945           Вызывает InterchangeResults.Get<0>()->WaitUntilDone()
3946           Вызывает InterchangeResults.Get<1>()->WaitUntilDone()
3949       Иначе
3951         Если (Params.AssetImportTask)
3954           Если (UInterchangePipelineStackOverride* PipelineStackOverride = Cast<UInterchangePipelineStackOverride>(Params.AssetImportTask->Options))
3956             Перебор — for (const FSoftObjectPath& OverridePipelinePath : PipelineStackOverride->OverridePipelines)
3958               Вызывает ImportAssetParameters.OverridePipelines.Add(OverridePipelinePath)
3961           Иначе
3963             Вызывает InterchangeManager.ConvertImportData(Params.AssetImportTask->Options, ImportAssetParameters)
3966         Объявляет — UE::Interchange::FAssetImportResultRef InterchangeResult = Params.bAllowAsyncImport ? (InterchangeManager.ImportAssetAsync(DestinationPath, ScopedSourceData.GetSourceData(), ImportAssetParameters)) : (InterchangeManager.ImportAssetWithResult(DestinationPath, ScopedSourceData.GetSourceData(), ImportAssetParameters));
3970         Вызывает InterchangeResult->OnDone(AppendAndBroadcastImportResultIfNeeded)
3973         Если ( Params.AssetImportTask)
3975           Записывает в Params.AssetImportTask->AsyncResults значение InterchangeResult
3979       Если (!Params.bAllowAsyncImport)
3981         Вызывает ReturnObjects.Reserve(ImportStatus->ImportedObjects.Num())
3983         Перебор — for (const TWeakObjectPtr<UObject>& ImportedObject : ImportStatus->ImportedObjects)
3985           Вызывает ReturnObjects.Add(ImportedObject.Get())
3992       Если (!bOnlyInterchangeImport)
3994         Вызывает SlowTask.EnterProgressFrame(1, FText::Format(LOCTEXT("Import_ImportingFile", "Importing \"{0}\"..."), FText::FromString(FPaths::GetBaseFilename(Filename))))
3996       Переходит к следующей итерации — continue;
3999   Объявляет — FString FileExtension = FPaths::GetExtension(Filename);
4000   Объявляет — const TArray<UFactory*>* FactoriesPtr = ExtensionToFactoriesMap.Find(FileExtension);
4001   Объявляет — UFactory* Factory = nullptr;
4002   Вызывает SlowTask.EnterProgressFrame(1, FText::Format(LOCTEXT("Import_ImportingFile", "Importing \"{0}\"..."), FText::FromString(FPaths::GetBaseFilename(Filename))))
4005   Если (bAutomatedImport && SpecifiedFactory && SpecifiedFactory->FactoryCanImport(Filename))
4007     Записывает в Factory значение SpecifiedFactory
4009   Иначе
4009     Если (FactoriesPtr)
4011       Объявляет — const TArray<UFactory*>& Factories = *FactoriesPtr;
4013       Если (Factories.Num() > 0)
4020         Цикл — for(auto FactoryIt = Factories.CreateConstIterator(); FactoryIt; ++FactoryIt)
4022           Объявляет — UFactory* TestFactory = *FactoryIt;
4023           Если (TestFactory->FactoryCanImport(Filename))
4025             Если ( Factory != nullptr )
4028               Если ( Factory->ImportPriority == TestFactory->ImportPriority )
4030                 Вызывает UE_LOGF(LogAssetTools, Warning, "Two factories registered with same priority : %ls and %ls", *Factory->GetName(), *TestFactory->GetName() )
4032               Выходит из ближайшего цикла или switch — break;
4035             Записывает в Factory значение TestFactory
4041         Если ( Factory == nullptr )
4047           Записывает в Factory значение Factories[0]
4049           Вызывает UE_LOGF(LogAssetTools, Warning, "Factory did not pass FactoryCanImport, trying anyway : %ls", *Factory->GetName())
4053     Иначе
4055       Если (FEngineAnalytics::IsAvailable())
4057         Объявляет — TArray<FAnalyticsEventAttribute> Attribs;
4058         Вызывает Attribs.Add(FAnalyticsEventAttribute(TEXT("FileExtension"), FileExtension))
4060         Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.ImportFailed"), Attribs)
4063       Объявляет — const FText Message = FText::Format(LOCTEXT("ImportFailed_UnknownExtension", "Failed to import '{0}'. Unknown extension '{1}'."), FText::FromString(Filename), FText::FromString(FileExtension));
4064       Объявляет — FNotificationInfo Info(Message);
4065       Записывает в Info.ExpireDuration значение 3.0f
4066       Записывает в Info.bUseLargeFont значение false
4067       Записывает в Info.bFireAndForget значение true
4068       Записывает в Info.bUseSuccessFailIcons значение true
4069       Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
4071       Вызывает UE_LOGF(LogAssetTools, Warning, "%ls", *Message.ToString())
4074   Если (Factory != nullptr)
4076     Если (FilesAndDestinations.Num() == 1)
4078       Вызывает SlowTask.MakeDialog(Factory->CanImportBeCanceled())
4083     Если (!UsedFactories.Contains(Factory))
4085       Вызывает Factory->ResetState()
4086       Вызывает UsedFactories.AddUnique(Factory)
4089     Объявляет — UClass* ImportAssetType = Factory->SupportedClass;
4090     Объявляет — bool bImportSucceeded = false;
4091     Объявляет — FDateTime ImportStartTime = FDateTime::UtcNow();
4093     Объявляет — FString Name;
4094     Если (Params.AssetImportTask && !Params.AssetImportTask->DestinationName.IsEmpty())
4096       Записывает в Name значение Params.AssetImportTask->DestinationName
4098     Иначе
4100       Записывает в Name значение FPaths::GetBaseFilename(Filename)
4102     Записывает в Name значение ObjectTools::SanitizeObjectName(Name)
4104     Объявляет — FString PackageName = ObjectTools::SanitizeInvalidChars(FPaths::Combine(*DestinationPath, *Name), INVALID_LONGPACKAGE_CHARACTERS);
4107     Если (FEditorFileUtils::IsMapPackageAsset(PackageName))
4109       Объявляет — const FText Message = FText::Format(LOCTEXT("AssetNameInUseByMap", "You can not create an asset named '{0}' because there is already a map file with this name in this folder."), FText::FromString(Name));
4110       Если (!bAutomatedImport)
4112         Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
4114       Вызывает UE_LOGF(LogAssetTools, Warning, "%ls", *Message.ToString())
4115       Вызывает OnNewImportRecord(ImportAssetType, FileExtension, bImportSucceeded, bImportWasCancelled, ImportStartTime)
4116       Переходит к следующей итерации — continue;
4119     Объявляет — UPackage* Pkg = CreatePackage( *PackageName);
4120     Если (!ensure(Pkg))
4123       Вызывает OnNewImportRecord(ImportAssetType, FileExtension, bImportSucceeded, bImportWasCancelled, ImportStartTime)
4124       Переходит к следующей итерации — continue;
4128     Вызывает Pkg->FullyLoad()
4131     Объявляет — UObject* ExistingObject = StaticFindObject(UObject::StaticClass(), Pkg, *Name);
4133     Если (UE::AssetTools::Private::bFollowRedirectorsWhenImporting)
4135       Если (UObjectRedirector* Redirector = Cast<UObjectRedirector>(ExistingObject))
4137         Если (Redirector->DestinationObject)
4139           Записывает в ExistingObject значение Redirector->DestinationObject
4140           Записывает в Pkg значение Redirector->DestinationObject->GetPackage()
4141           Если (FPackageName::GetLongPackageAssetName(PackageName) == Name)
4143             Записывает в Name значение FPackageName::GetLongPackageAssetName(Pkg->GetName())
4145           Записывает в PackageName значение Pkg->GetName()
4150     Если (ExistingObject != nullptr)
4153       Если (ReturnObjects.Contains(ExistingObject))
4155         Если (ImportAssetType == nullptr)
4159           Записывает в ImportAssetType значение UObject::StaticClass()
4162         Записывает в Name значение MakeUniqueObjectName(Pkg, ImportAssetType, *Name).ToString()
4164       Иначе
4168         Если (Factory->DoesSupportClass(ExistingObject->GetClass()))
4171           Объявляет — EAppReturnType::Type UserResponse;
4173           Если (bForceOverrideExisting || bOverwriteAll || GIsAutomationTesting)
4175             Записывает в UserResponse значение EAppReturnType::YesAll
4177           Иначе
4177             Если (bDontOverwriteAny)
4179               Записывает в UserResponse значение EAppReturnType::NoAll
4181             Иначе
4183               Записывает в UserResponse значение FMessageDialog::Open( EAppMsgType::YesNoYesAllNoAll, FText::Format(LOCTEXT("ImportObjectAlreadyExists_SameClass", "Do you want to overwrite the existing asset?\n\nAn asset already exists at the import location: {0}"), FText::FromString(PackageName)))
4187               Записывает в bOverwriteAll значение UserResponse == EAppReturnType::YesAll
4188               Записывает в bDontOverwriteAny значение UserResponse == EAppReturnType::NoAll
4191           Объявляет — const bool bWantOverwrite = UserResponse == EAppReturnType::Yes || UserResponse == EAppReturnType::YesAll;
4193           Если (!bWantOverwrite)
4196             Записывает в bImportWasCancelled значение true
4197             Вызывает OnNewImportRecord(ImportAssetType, FileExtension, bImportSucceeded, bImportWasCancelled, ImportStartTime)
4198             Переходит к следующей итерации — continue;
4201         Иначе
4201           Если (!bAutomatedImport)
4204             Объявляет — EAppReturnType::Type UserResponse;
4206             Если (bReplaceAll)
4208               Записывает в UserResponse значение EAppReturnType::YesAll
4210             Иначе
4210               Если (bDontReplaceAny)
4212                 Записывает в UserResponse значение EAppReturnType::NoAll
4214               Иначе
4216                 Записывает в UserResponse значение FMessageDialog::Open( EAppMsgType::YesNoYesAllNoAll, FText::Format(LOCTEXT("ImportObjectAlreadyExists_DifferentClass", "Do you want to replace the existing asset?\n\nAn asset already exists at the import location: {0}"), FText::FromString(PackageName)))
4220                 Записывает в bReplaceAll значение UserResponse == EAppReturnType::YesAll
4221                 Записывает в bDontReplaceAny значение UserResponse == EAppReturnType::NoAll
4224             Объявляет — const bool bWantReplace = UserResponse == EAppReturnType::Yes || UserResponse == EAppReturnType::YesAll;
4226             Если (bWantReplace)
4229               Объявляет — int32 NumObjectsDeleted = 0;
4230               Объявляет — TArray< UObject* > ObjectsToDelete;
4231               Вызывает ObjectsToDelete.Add(ExistingObject)
4235               Объявляет — TWeakObjectPtr<UPackage> WeakPkg(Pkg);
4238               Вызывает Pkg->AddToRoot()
4239               Записывает в NumObjectsDeleted значение ObjectTools::DeleteObjects(ObjectsToDelete, /*bShowConfirmation=*/false)
4242               Если (WeakPkg.IsValid())
4244                 Вызывает Pkg->RemoveFromRoot()
4247               Объявляет — const FString QualifiedName = PackageName + TEXT(".") + Name;
4248               Объявляет — FText Reason;
4249               Если (NumObjectsDeleted == 0 || !IsGloballyUniqueObjectName(*QualifiedName, &Reason))
4252                 Объявляет — const FText Message = FText::Format(LOCTEXT("ImportDeleteFailed", "Failed to delete '{0}'. The asset is referenced by other content."), FText::FromString(PackageName));
4253                 Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
4254                 Вызывает UE_LOGF(LogAssetTools, Warning, "%ls", *Message.ToString())
4255                 Вызывает OnNewImportRecord(ImportAssetType, FileExtension, bImportSucceeded, bImportWasCancelled, ImportStartTime)
4256                 Переходит к следующей итерации — continue;
4258               Иначе
4261                 Записывает в Pkg значение CreatePackage( *PackageName)
4262                 Вызывает Pkg->MarkAsFullyLoaded()
4265             Иначе
4268               Записывает в bImportWasCancelled значение true
4269               Вызывает OnNewImportRecord(ImportAssetType, FileExtension, bImportSucceeded, bImportWasCancelled, ImportStartTime)
4270               Переходит к следующей итерации — continue;
4277     Если (!CheckForDeletedPackage(Pkg))
4279       Вызывает OnNewImportRecord(ImportAssetType, FileExtension, bImportSucceeded, bImportWasCancelled, ImportStartTime)
4280       Переходит к следующей итерации — continue;
4283     Вызывает Pkg->SetAssetAccessSpecifier(ShouldCreateAssetsAsExternallyReferenceableForPath(PackageName) ? EAssetAccessSpecifier::Public : EAssetAccessSpecifier::Private)
4285     Вызывает Factory->SetAutomatedAssetImportData(Params.ImportData)
4286     Вызывает Factory->SetAssetImportTask(Params.AssetImportTask)
4288     Записывает в ImportAssetType значение Factory->ResolveSupportedClass()
4289     Объявляет — UObject* Result = Factory->ImportObject(ImportAssetType, Pkg, FName(*Name), RF_Public | RF_Standalone | RF_Transactional, Filename, nullptr, bImportWasCancelled);
4291     Вызывает Factory->SetAutomatedAssetImportData(nullptr)
4292     Вызывает Factory->SetAssetImportTask(nullptr)
4295     Если (!bImportWasCancelled)
4297       Если (Result)
4299         Вызывает ReturnObjects.Add(Result)
4302         Вызывает FAssetRegistryModule::AssetCreated(Result)
4303         Вызывает GEditor->BroadcastObjectReimported(Result)
4305         Перебор — for (UObject* AdditionalResult : Factory->GetAdditionalImportedObjects())
4307           Вызывает ReturnObjects.Add(AdditionalResult)
4310         Записывает в bImportSucceeded значение true
4312       Иначе
4314         Объявляет — const FText Message = FText::Format(LOCTEXT("ImportFailed_Generic", "Failed to import '{0}'. Failed to create asset '{1}'.\nPlease see Output Log for details."), FText::FromString(Filename), FText::FromString(PackageName));
4315         Если (!bAutomatedImport)
4317           Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
4319         Вызывает UE_LOGF(LogAssetTools, Warning, "%ls", *Message.ToString())
4324     Записывает в ImportAssetType значение Factory->ResolveSupportedClass()
4325     Вызывает OnNewImportRecord(ImportAssetType, FileExtension, bImportSucceeded, bImportWasCancelled, ImportStartTime)
4327   Иначе
4332   Обновляет bImportWasCancelled операцией |= с SlowTask.ShouldCancel()
4333   Если (bImportWasCancelled)
4335     Вызывает UE_LOGF(LogAssetTools, Log, "The import task was canceled.")
4340 Цикл — for(TMap<FString, TArray<UFactory*>>::TConstIterator ExtensionIt = ExtensionToFactoriesMap.CreateConstIterator(); ExtensionIt; ++ExtensionIt)
4342   Цикл — for(TArray<UFactory*>::TConstIterator FactoryIt = ExtensionIt.Value().CreateConstIterator(); FactoryIt; ++FactoryIt)
4344     Вызывает (*FactoryIt)->CleanUp()
4345     Вызывает (*FactoryIt)->RemoveFromRoot()
4350 Если (ReturnObjects.Num() && bSyncToBrowser)
4352   Вызывает UAssetToolsImpl::Get().SyncBrowserToAssets(ReturnObjects)
4355 Возвращает ReturnObjects
```

<a id="sym-934043"></a>

## UAssetToolsImpl::ImportAssetsInternal::__anon9606a7660f02

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3568 · function

```
UAssetToolsImpl::ImportAssetsInternal::__anon9606a7660f02()
```

Лямбда AST · строки 3568–3570

```
3567 Захват лямбды — [SpecifiedFactory, &InterchangeManager]
3569 Возвращает UInterchangeManager::IsInterchangeImportEnabled() && (SpecifiedFactory == nullptr)
```

<a id="sym-934044"></a>

## UAssetToolsImpl::ImportAssetsInternal::__anon9606a7661002

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3586 · function

```
UAssetToolsImpl::ImportAssetsInternal::__anon9606a7661002(const TPair<FString, FString>& InValue)
```

Лямбда AST · строки 3586–3600

```
3585 Захват лямбды — [&UnallowedFilesString, this]
3587 Объявляет — FStringView Extension = FPathViews::GetExtension(InValue.Key);
3588 Если (!IsImportExtensionAllowed(Extension))
3590   Если (!UnallowedFilesString.IsEmpty())
3592     Обновляет UnallowedFilesString операцией += с TEXT("\n")
3594   Обновляет UnallowedFilesString операцией += с InValue.Key
3596   Возвращает true
3599 Возвращает false
```

<a id="sym-934045"></a>

## UAssetToolsImpl::ImportAssetsInternal::FInterchangeImportStatus::FInterchangeImportStatus

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3785 · function

```
UAssetToolsImpl::ImportAssetsInternal::FInterchangeImportStatus::FInterchangeImportStatus(int32 NumFiles)
```

AST · строки 3785–3788

```
3786 Инициализирует — : InterchangeResultsContainer(NewObject<UInterchangeResultsContainer>(GetTransientPackage())), ImportCount(NumFiles)
3788 Пустое тело функции.
```

<a id="sym-934046"></a>

## UAssetToolsImpl::ImportAssetsInternal::__anon9606a7661102

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3855 · function

```
UAssetToolsImpl::ImportAssetsInternal::__anon9606a7661102(UE::Interchange::FImportResult& Result)
```

Лямбда AST · строки 3855–3871

```
3854 Захват лямбды — [ImportStatus, ImportTask = Params.AssetImportTask]
3856 Вызывает ImportStatus->InterchangeResultsContainer->Append(Result.GetResults())
3857 Вызывает ImportStatus->ImportedObjects.Append(Result.GetImportedObjects())
3860 Если (ImportTask && ImportTask->bSave)
3862   Объявляет — TArray<UPackage*> PackagesToSave;
3863   Перебор — for (UObject* Object : Result.GetImportedObjects())
3865     Вызывает PackagesToSave.Add(Object->GetOutermost())
3868   Объявляет — constexpr bool bDirtyOnly = true;
3869   Вызывает UEditorLoadingAndSavingUtils::SavePackages(PackagesToSave, bDirtyOnly)
```

<a id="sym-934047"></a>

## UAssetToolsImpl::ImportAssetsInternal::__anon9606a7661202

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 3876 · function

```
UAssetToolsImpl::ImportAssetsInternal::__anon9606a7661202(UE::Interchange::FImportResult& Result)
```

Лямбда AST · строки 3876–3927

```
3875 Захват лямбды — [bSceneImport = Params.bSceneImport, ImportStatus, AppendImportResult, bSyncToBrowser]
3877 Вызывает AppendImportResult(Result)
3879 Если (--ImportStatus->ImportCount == 0)
3881   Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
3882   Вызывает InterchangeManager.OnBatchImportComplete.Broadcast(ImportStatus->InterchangeResultsContainer)
3884   Объявляет — TArray<UObject*> MainAssets;
3885   Если (bSceneImport)
3887     Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : ImportStatus->ImportedObjects)
3889       Если (WeakObject.IsValid() && WeakObject->IsA<UInterchangeSceneImportAsset>())
3891         Вызывает MainAssets.Add(WeakObject.Get())
3893         Выходит из ближайшего цикла или switch — break;
3897   Иначе
3899     Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : ImportStatus->ImportedObjects)
3901       Если (WeakObject.IsValid() && WeakObject->IsAsset())
3903         Вызывает MainAssets.Add(WeakObject.Get())
3907   Перебор — for (UObject* Object : MainAssets)
3909     Если (Object->IsAsset())
3911       Вызывает FAssetRegistryModule::AssetCreated(Object)
3912       Вызывает GEditor->BroadcastObjectReimported(Object)
3916   Объявляет — const IConsoleVariable* Var = IConsoleManager::Get().FindConsoleVariable(TEXT("Interchange.FeatureFlags.Import.SyncToBrowser"));
3920   Объявляет — const bool bResolvedSyncToBrowser = IsRunningCommandlet() ? false : (Var ? Var->GetBool() : bSyncToBrowser);
3922   Если (bResolvedSyncToBrowser)
3924     Вызывает UAssetToolsImpl::Get().SyncBrowserToAssets(MainAssets)
```

<a id="sym-934048"></a>

## UAssetToolsImpl::ExportAssetsInternal

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 4358 · function

```
void UAssetToolsImpl::ExportAssetsInternal(const TArray<UObject * > & ObjectsToExport,bool bPromptIndividualFilenames,bool bSaveAsCleanFilename,const FString & ExportPath) const
```

AST с фрагментами · строки 4358–4740

```
4360 Объявляет — FString LastExportPath = !ExportPath.IsEmpty() ? ExportPath : FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_EXPORT);
4362 Если (ObjectsToExport.Num() == 0)
4364   Завершает вызов без значения
4367 Объявляет — FString SelectedExportPath;
4368 Если (!bPromptIndividualFilenames)
4370   Если (ExportPath.IsEmpty())
4373     Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
4374     Если (DesktopPlatform)
4376       Объявляет — FString FolderName;
4377       Объявляет — const FString Title = NSLOCTEXT("UnrealEd", "ChooseADirectory", "Choose A Directory").ToString();
4378       Объявляет — const bool bFolderSelected = DesktopPlatform->OpenDirectoryDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), Title, LastExportPath, FolderName );
4385       Если (bFolderSelected)
4387         Записывает в SelectedExportPath значение FolderName
4391   Иначе
4393     Записывает в SelectedExportPath значение ExportPath
4397   Записывает в LastExportPath значение SelectedExportPath
4400 Вызывает GWarn->BeginSlowTask(NSLOCTEXT("UnrealEd", "Exporting", "Exporting"), true)
4403 Объявляет — TArray<UExporter*> Exporters;
4404 Вызывает ObjectTools::AssembleListOfExporters(Exporters)
4407 Объявляет — TArray<UExporter*> UsedExporters;
4410 Объявляет — bool bAnyObjectMissingSourceData = false;
4413 Объявляет — TSharedPtr<FPathPermissionList> ExportClassPermissionList = GetAssetClassPathPermissionList(EAssetClassAction::ExportAsset);
4414 Объявляет — const bool bExportClassPermissionListHasFiltering = ExportClassPermissionList && ExportClassPermissionList->HasFiltering();
4416 Объявляет — TMap<UClass*, bool> ClassPassesFilterResults;
4418 Цикл — for (int32 Index = 0; Index < ObjectsToExport.Num(); Index++)
4420   Вызывает GWarn->StatusUpdate(Index, ObjectsToExport.Num(), FText::Format(NSLOCTEXT("UnrealEd", "Exportingf", "Exporting ({0} of {1})"), FText::AsNumber(Index), FText::AsNumber(ObjectsToExport.Num())))
4422   Объявляет — UObject* ObjectToExport = ObjectsToExport[Index];
4423   Если (!ObjectToExport)
4425     Переходит к следующей итерации — continue;
4428   Если (ObjectToExport->GetOutermost()->HasAnyPackageFlags(PKG_DisallowExport))
4430     Переходит к следующей итерации — continue;
4434   Если (bExportClassPermissionListHasFiltering)
4437     Объявляет — const bool* FoundPassesFilterResult = ClassPassesFilterResults.Find(ObjectToExport->GetClass());
4438     Если (FoundPassesFilterResult)
4440       Если (*FoundPassesFilterResult == false)
4442         Переходит к следующей итерации — continue;
4445     Иначе
4447       Объявляет — FNameBuilder AssetClassPath;
4448       Вызывает ObjectToExport->GetClass()->GetPathName(nullptr, AssetClassPath)
4449       Объявляет — const bool bPassesFilterResult = ExportClassPermissionList->PassesFilter(AssetClassPath.ToView());
4452       Вызывает ClassPassesFilterResults.Add(ObjectToExport->GetClass(), bPassesFilterResult)
4454       Если (bPassesFilterResult == false)
4456         Переходит к следующей итерации — continue;
4462   Объявляет — TArray<FString> AllFileTypes;
4463   Объявляет — TArray<FString> AllExtensions;
4464   Объявляет — TArray<FString> PreferredExtensions;
4467   Цикл — for (int32 ExporterIndex = Exporters.Num() - 1; ExporterIndex >= 0; --ExporterIndex)
4469     Объявляет — UExporter* Exporter = Exporters[ExporterIndex];
4470     Если (Exporter->SupportedClass)
4472       Объявляет — const bool bObjectIsSupported = Exporter->SupportsObject(ObjectToExport);
4473       Если (bObjectIsSupported)
4476         Вызывает check(Exporter->FormatExtension.Num() == Exporter->FormatDescription.Num())
4477         Вызывает check(Exporter->FormatExtension.IsValidIndex(Exporter->PreferredFormatIndex))
4478         Цикл — for (int32 FormatIndex = Exporter->FormatExtension.Num() - 1; FormatIndex >= 0; --FormatIndex)
4480           Объявляет — const FString& FormatExtension = Exporter->FormatExtension[FormatIndex];
4481           Объявляет — const FString& FormatDescription = Exporter->FormatDescription[FormatIndex];
4483           Если (FormatIndex == Exporter->PreferredFormatIndex)
4485             Вызывает PreferredExtensions.Add(FormatExtension)
4487           Вызывает AllFileTypes.Add(FString::Printf(TEXT("%s (*.%s)|*.%s"), *FormatDescription, *FormatExtension, *FormatExtension))
4488           Вызывает AllExtensions.Add(FString::Printf(TEXT("*.%s"), *FormatExtension))
4495   Если (PreferredExtensions.Num() == 0)
4497     Переходит к следующей итерации — continue;
4503   Объявляет — const TCHAR * TopPriorityExtensions[] = { TEXT("FBX"), TEXT("PNG"), TEXT("EXR") };
4509   Объявляет — const int TopPriorityExtensionsCount = 3;
4511   Цикл — for(int TopPriorityExtensionsIndex=0;TopPriorityExtensionsIndex<TopPriorityExtensionsCount;TopPriorityExtensionsIndex++)
4513     Объявляет — FString ThisExtension = TopPriorityExtensions[TopPriorityExtensionsIndex];
4515     Объявляет — int32 ExtIndex = PreferredExtensions.Find(ThisExtension);
4516     Если (ExtIndex != INDEX_NONE)
4518       Вызывает PreferredExtensions.RemoveAt(ExtIndex)
4519       Вызывает PreferredExtensions.Insert(ThisExtension, 0)
4521       Выходит из ближайшего цикла или switch — break;
4527   Объявляет — FString FirstExtension = PreferredExtensions[0];
4530   Вызывает check(AllFileTypes.Num() == AllExtensions.Num())
4532   Цикл — for (int ExtIndex = 1; ExtIndex < AllFileTypes.Num(); ++ExtIndex)
4534     Объявляет — const FString FileType = AllFileTypes[ExtIndex];
4535     Если (FileType.Contains(FirstExtension))
4537       Вызывает AllFileTypes.RemoveAt(ExtIndex)
4538       Вызывает AllFileTypes.Insert(FileType, 0)
4540       Объявляет — const FString Extension = AllExtensions[ExtIndex];
4541       Вызывает AllExtensions.RemoveAt(ExtIndex)
4542       Вызывает AllExtensions.Insert(Extension, 0)
4546   Объявляет — FString FileTypes;
4547   Объявляет — FString Extensions;
4548   Цикл — for (int ExtIndex = 0; ExtIndex < AllFileTypes.Num(); ++ExtIndex)
4550     Если (FileTypes.Len())
4552       Обновляет FileTypes операцией += с TEXT("|")
4554     Обновляет FileTypes операцией += с AllFileTypes[ExtIndex]
4556     Если (Extensions.Len())
4558       Обновляет Extensions операцией += с TEXT(";")
4560     Обновляет Extensions операцией += с AllExtensions[ExtIndex]
4563   Объявляет — FString SaveFileName;
4564   Если (bPromptIndividualFilenames)
4566     Объявляет — TArray<FString> SaveFilenames;
4567     Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
4568     Объявляет — bool bSave = false;
4569     Если (DesktopPlatform)
4571       Записывает в bSave значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), FText::Format(NSLOCTEXT("UnrealEd", "Save_F", "Save: {0}"), FText::FromString(ObjectToExport->GetName())).ToString(), *LastExportPath, *ObjectToExport->GetName(), *FileTypes, EFileDialogFlags::None, SaveFilenames )
4582     Если (!bSave)
4584       Объявляет — int32 NumObjectsLeftToExport = ObjectsToExport.Num() - Index - 1;
4585       Если (NumObjectsLeftToExport > 0)
4587         Объявляет — const FText ConfirmText = FText::Format(NSLOCTEXT("UnrealEd", "AssetTools_ExportObjects_CancelRemaining", "Would you like to cancel exporting the next {0} files as well?"), FText::AsNumber(NumObjectsLeftToExport));
4588         Если (EAppReturnType::Yes == FMessageDialog::Open(EAppMsgType::YesNo, ConfirmText))
4590           Выходит из ближайшего цикла или switch — break;
4593       Переходит к следующей итерации — continue;
4595     Записывает в SaveFileName значение FString(SaveFilenames[0])
4598     Записывает в LastExportPath значение SaveFileName
4600   Иначе
4603     Записывает в SaveFileName значение SelectedExportPath
4605     Если (!FPackageName::IsShortPackageName(ObjectToExport->GetOutermost()->GetFName()))
4608       Объявляет — FString PackageName = ObjectToExport->GetOutermost()->GetName();
4609       Если (PackageName.Left(1) == TEXT("/"))
4612         Вызывает PackageName.MidInline(1, MAX_int32, EAllowShrinking::No)
4615       Вызывает FPaths::NormalizeFilename(PackageName)
4617       Обновляет SaveFileName операцией /= с bSaveAsCleanFilename ? FPaths::GetCleanFilename(PackageName) : PackageName
4619     Иначе
4622       Обновляет SaveFileName операцией /= с ObjectToExport->GetOutermost()->GetName()
4623       Обновляет SaveFileName операцией /= с ObjectToExport->GetName()
4625     Обновляет SaveFileName операцией += с FString::Printf(TEXT(".%s"), *FirstExtension)
4626     Вызывает UE_LOGF(LogAssetTools, Log, "Exporting \"%ls\" to \"%ls\"", *ObjectToExport->GetPathName(), *SaveFileName)
4630   Объявляет — const FString ObjectExportPath(FPaths::GetPath(SaveFileName));
4631   Объявляет — const bool bFileInSubdirectory = ObjectExportPath.Contains(TEXT("/"));
4632   Если (bFileInSubdirectory && (!IFileManager::Get().MakeDirectory(*ObjectExportPath, true)))
4634     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(NSLOCTEXT("UnrealEd", "Error_FailedToMakeDirectory", "Failed to make directory {0}"), FText::FromString(ObjectExportPath)))
4636   Иначе
4636     Если (IFileManager::Get().IsReadOnly(*SaveFileName))
4638       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(NSLOCTEXT("UnrealEd", "Error_CouldntWriteToFile_F", "Couldn't write to file '{0}'. Maybe file is read-only?"), FText::FromString(SaveFileName)))
4640     Иначе
4643       Объявляет — TArray<UExporter*> ValidExporters;
4645       Цикл — for (int32 ExporterIndex = 0; ExporterIndex < Exporters.Num(); ++ExporterIndex)
4647         Объявляет — UExporter* Exporter = Exporters[ExporterIndex];
4648         Если (Exporter->SupportsObject(ObjectToExport))
4650           Вызывает check(Exporter->FormatExtension.Num() == Exporter->FormatDescription.Num())
4651           Цикл — for (int32 FormatIndex = 0; FormatIndex < Exporter->FormatExtension.Num(); ++FormatIndex)
4653             Объявляет — const FString& FormatExtension = Exporter->FormatExtension[FormatIndex];
4654             Если (FCString::Stricmp(*FormatExtension, *FPaths::GetExtension(SaveFileName)) == 0 || FCString::Stricmp(*FormatExtension, TEXT("*")) == 0)
4657               Вызывает ValidExporters.Add(Exporter)
4658               Выходит из ближайшего цикла или switch — break;
4665       Объявляет — UExporter* ExporterToUse = NULL;
4666       Если (ValidExporters.Num() == 1)
4668         Записывает в ExporterToUse значение ValidExporters[0]
4670       Иначе
4670         Если (ValidExporters.Num() > 1)
4673           Записывает в ExporterToUse значение ValidExporters[0]
4676           Цикл — for (int32 ExporterIdx = 0; ExporterIdx < ValidExporters.Num(); ExporterIdx++)
4678             Если (ValidExporters[ExporterIdx]->GetClass()->GetFName() == ObjectToExport->GetExporterName())
4680               Записывает в ExporterToUse значение ValidExporters[ExporterIdx]
4681               Выходит из ближайшего цикла или switch — break;
4687       Если (ExporterToUse)
4689         Объявляет — const FScopedBusyCursor BusyCursor;
4691         Если (!UsedExporters.Contains(ExporterToUse))
4693           Вызывает ExporterToUse->SetBatchMode(ObjectsToExport.Num() > 1 && !bPromptIndividualFilenames)
4694           Вызывает ExporterToUse->SetCancelBatch(false)
4695           Вызывает ExporterToUse->SetShowExportOption(true)
4696           Вызывает ExporterToUse->AddToRoot()
4697           Вызывает UsedExporters.Add(ExporterToUse)
4700         Объявляет — UAssetExportTask* ExportTask = NewObject<UAssetExportTask>();
4701         Объявляет — FGCObjectScopeGuard ExportTaskGuard(ExportTask);
4702         Записывает в ExportTask->Object значение ObjectToExport
4703         Записывает в ExportTask->Exporter значение ExporterToUse
4704         Записывает в ExportTask->Filename значение SaveFileName
4705         Записывает в ExportTask->bSelected значение false
4706         Записывает в ExportTask->bReplaceIdentical значение true
4707         Записывает в ExportTask->bPrompt значение false
4708         Записывает в ExportTask->bUseFileArchive значение ObjectToExport->IsA(UPackage::StaticClass())
4709         Записывает в ExportTask->bWriteEmptyFiles значение false
4711         Вызывает UExporter::RunAssetExportTask(ExportTask)
4713         Если (ExporterToUse->GetBatchMode() && ExporterToUse->GetCancelBatch())
4716           Выходит из ближайшего цикла или switch — break;
4723 Перебор — for (UExporter* UsedExporter : UsedExporters)
4725   Вызывает UsedExporter->SetBatchMode(false)
4726   Вызывает UsedExporter->SetCancelBatch(false)
4727   Вызывает UsedExporter->SetShowExportOption(true)
4728   Вызывает UsedExporter->RemoveFromRoot()
4730 Вызывает UsedExporters.Empty()
4732 Если (bAnyObjectMissingSourceData)
4734   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Exporter_Error_SourceDataUnavailable", "No source data available for some objects.  See the log for details."))
4737 Вызывает GWarn->EndSlowTask()
4739 Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_EXPORT, LastExportPath)
```

<a id="sym-934049"></a>

## UAssetToolsImpl::CanExportAssets

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 4742 · function

```
bool UAssetToolsImpl::CanExportAssets(const TArray<FAssetData> & AssetsToExport) const
```

AST · строки 4742–4781

```
4744 Объявляет — const TSharedPtr<FPathPermissionList> PermissionList = GetAssetClassPathPermissionList(EAssetClassAction::ExportAsset);
4745 Если (PermissionList && PermissionList->HasFiltering())
4748   Объявляет — TSet<FTopLevelAssetPath> AlreadyPassed;
4749   Перебор — for (const FAssetData& AssetData : AssetsToExport)
4751     Если (AssetData.HasAnyPackageFlags(EPackageFlags::PKG_DisallowExport))
4753       Возвращает false
4756     Если (!AlreadyPassed.Contains(AssetData.AssetClassPath))
4758       Объявляет — FNameBuilder ClassPath;
4759       Вызывает AssetData.AssetClassPath.AppendString(ClassPath)
4760       Если (!PermissionList->PassesFilter(ClassPath.ToView()))
4762         Возвращает false
4765       Вызывает AlreadyPassed.Add(AssetData.AssetClassPath)
4769 Иначе
4771   Перебор — for (const FAssetData& AssetData : AssetsToExport)
4773     Если (AssetData.HasAnyPackageFlags(EPackageFlags::PKG_DisallowExport))
4775       Возвращает false
4780 Возвращает true
```

<a id="sym-934050"></a>

## UAssetToolsImpl::Get

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 4783 · function

```
UAssetToolsImpl & UAssetToolsImpl::Get()
```

Границы Ctags · строки 4783–4787

```
4785 Объявляет — FAssetToolsModule& Module = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
4786 Возвращает static_cast<UAssetToolsImpl&>(Module.Get())
```

<a id="sym-934051"></a>

## UAssetToolsImpl::SyncBrowserToAssets

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 4789 · function

```
void UAssetToolsImpl::SyncBrowserToAssets(const TArray<UObject * > & AssetsToSync)
```

AST · строки 4789–4793

```
4791 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
4792 Вызывает ContentBrowserModule.Get().SyncBrowserToAssets( AssetsToSync, /*bAllowLockedBrowsers=*/true )
```

<a id="sym-934052"></a>

## UAssetToolsImpl::SyncBrowserToAssets

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 4795 · function

```
void UAssetToolsImpl::SyncBrowserToAssets(const TArray<FAssetData> & AssetsToSync)
```

AST · строки 4795–4799

```
4797 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
4798 Вызывает ContentBrowserModule.Get().SyncBrowserToAssets( AssetsToSync, /*bAllowLockedBrowsers=*/true )
```

<a id="sym-934053"></a>

## UAssetToolsImpl::CheckForDeletedPackage

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 4801 · function

```
bool UAssetToolsImpl::CheckForDeletedPackage(const UPackage * Package) const
```

AST · строки 4801–4836

```
4803 Если ( ISourceControlModule::Get().IsEnabled() )
4805   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
4806   Если ( SourceControlProvider.IsAvailable() )
4808     Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(Package, EStateCacheUsage::ForceUpdate);
4809     Если ( SourceControlState.IsValid() && SourceControlState->IsDeleted() )
4812       Если (!SourceControlProvider.Execute(ISourceControlOperation::Create<FRevert>(), Package))
4815         Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("RevertDeletedFileFailed", "Failed to revert package which was marked for delete."))
4816         Возвращает false
4819       Если (!SourceControlProvider.Execute(ISourceControlOperation::Create<FCheckOut>(), Package))
4822         Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("CheckOutFileFailed", "Failed to check out package"))
4823         Возвращает false
4827   Иначе
4829     Объявляет — FMessageLog EditorErrors("EditorErrors");
4830     Вызывает EditorErrors.Warning(LOCTEXT( "DeletingNoSCCConnection", "Could not check for deleted file. No connection to revision control available!"))
4831     Вызывает EditorErrors.Notify()
4835 Возвращает true
```

<a id="sym-934054"></a>

## UAssetToolsImpl::CanCreateAsset

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 4838 · function

```
bool UAssetToolsImpl::CanCreateAsset(const FString & AssetName,const FString & PackageName,const FText & OperationText,bool bOverwriteExisting) const
```

AST · строки 4838–4957

```
4841 Объявляет — FText Reason;
4842 Если (!FName(*AssetName).IsValidObjectName( Reason ) || !FPackageName::IsValidLongPackageName( PackageName, /*bIncludeReadOnlyRoots=*/false, &Reason ) )
4845   Вызывает FMessageDialog::Open( EAppMsgType::Ok, Reason )
4846   Возвращает false
4850 Если ( FEditorFileUtils::IsMapPackageAsset(PackageName) )
4852   Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format( LOCTEXT("AssetNameInUseByMap", "You can not create an asset named '{0}' because there is already a map file with this name in this folder."), FText::FromString( AssetName ) ) )
4853   Возвращает false
4857 Если (!IsObjectPathAllowed(PackageName, &Reason))
4859   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Reason)
4860   Возвращает false
4864 Объявляет — UPackage* Pkg = CreatePackage(*PackageName);
4867 Объявляет — TArray<UPackage*> TopLevelPackages;
4868 Вызывает TopLevelPackages.Add( Pkg )
4869 Если ( !UPackageTools::HandleFullyLoadingPackages( TopLevelPackages, OperationText ) )
4872   Возвращает false
4876 Если (!FName(*AssetName).IsValidObjectName( Reason ) || !FPackageName::IsValidLongPackageName( PackageName, /*bIncludeReadOnlyRoots=*/false, &Reason ) )
4879   Вызывает FMessageDialog::Open( EAppMsgType::Ok, Reason )
4880   Возвращает false
4884 Объявляет — UObject* ExistingObject = StaticFindObject( UObject::StaticClass(), Pkg, *AssetName );
4885 Если ( ExistingObject != nullptr )
4889   Если (!CanShowDialogs() && !bOverwriteExisting)
4891     Вызывает UE_LOGF(LogAssetTools, Error, "The asset '%ls' already exists in package '%ls'. CanCreateAsset cannot ask the user as the application is running unattended and will return false", *AssetName, *PackageName)
4892     Возвращает false
4895   Объявляет — bool bWantReplace = bOverwriteExisting;
4896   Если (!bWantReplace)
4899     Объявляет — TSharedRef<SMessageDialog> ConfirmDialog = SNew(SMessageDialog) .Icon(FAppStyle::Get().GetBrush("Icons.WarningWithColor.Large")) .Title(FText(NSLOCTEXT("UnrealEd", "ReplaceExistingObjectInPackageConfirmation_Title", "Overwrite Existing Object"))) .Message(FText::Format(NSLOCTEXT("UnrealEd", "ReplaceExistingObjectInPackageConfirmation_Message", "An object already exists with this name.\n\n\tName: {0}\n\tClass: {1}\n\tAsset path: {2}\n\nOverwrite the existing object?"), FText::FromString(AssetName), FText::FromString(ExistingObject->GetClass()->GetName()), FText::FromString(PackageName))) .Buttons({ SCustomDialog::FButton(NSLOCTEXT("UnrealEd", "ReplaceExistingObjectInPackageConfirmation_ButtonOverwrite", "Overwrite")).SetPrimary(true), SCustomDialog::FButton(NSLOCTEXT("UnrealEd", "ReplaceExistingObjectInPackageConfirmation_ButtonCancel", "Cancel")), }) .ContentMinWidth(300.0f);
4911     Объявляет — uint32 ConfirmationResult = ConfirmDialog->ShowModal();
4913     Записывает в bWantReplace значение ConfirmationResult == 0
4916   Если ( bWantReplace )
4920     Объявляет — bool bDeleteSucceeded = ObjectTools::DeleteSingleObject( ExistingObject );
4922     Если (bDeleteSucceeded)
4925       Вызывает CollectGarbage( GARBAGE_COLLECTION_KEEPFLAGS )
4928       Записывает в Pkg значение CreatePackage(*PackageName)
4929       Вызывает Pkg->MarkAsFullyLoaded()
4931     Иначе
4934       Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format( NSLOCTEXT("DlgNewGeneric", "ContentBrowser_CannotDeleteReferenced", "{0} wasn't created.\n\nThe asset is referenced by other content."), FText::FromString( AssetName ) ) )
4937     Если ( !bDeleteSucceeded || !IsUniqueObjectName( *AssetName, Pkg, Reason ) )
4940       Возвращает false
4943   Иначе
4946     Возвращает false
4951 Если ( !CheckForDeletedPackage(Pkg) )
4953   Возвращает false
4956 Возвращает true
```

<a id="sym-934055"></a>

## UAssetToolsImpl::BuildMigrateDependencies

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 4959 · function

```
void UAssetToolsImpl::BuildMigrateDependencies(const TArray<FName> & PackageNamesToMigrate,TSet<FName> & OutAllDependenciesToMigrate,TSet<FName> & OutExcludedDependencies) const
```

AST · строки 4959–4982

```
4962 Вызывает OutAllDependenciesToMigrate.Reset()
4963 Объявляет — TSet<FString> ExternalObjectsPaths;
4964 Вызывает OutExcludedDependencies.Reset()
4966 Объявляет — FScopedSlowTask SlowTask(static_cast<float>(PackageNamesToMigrate.Num()), LOCTEXT( "MigratePackages_GatheringDependencies", "Gathering Dependencies..." ) );
4967 Вызывает SlowTask.MakeDialog()
4969 Объявляет — TFunction<bool (FName)> ShouldExcludePackage = [this](FName PackageName) { return !CanMigratePackage(PackageName); };
4971 Цикл — for ( auto PackageIt = PackageNamesToMigrate.CreateConstIterator(); PackageIt; ++PackageIt )
4973   Вызывает SlowTask.EnterProgressFrame()
4975   Если (!OutAllDependenciesToMigrate.Contains(*PackageIt) )
4977     Вызывает OutAllDependenciesToMigrate.Add(*PackageIt)
4978     Вызывает RecursiveGetDependencies(*PackageIt, OutAllDependenciesToMigrate, ExternalObjectsPaths, OutExcludedDependencies, ShouldExcludePackage)
```

<a id="sym-934056"></a>

## UAssetToolsImpl::BuildMigrateDependencies::__anon9606a7661302

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 4969 · function

```
UAssetToolsImpl::BuildMigrateDependencies::__anon9606a7661302(FName PackageName)
```

Лямбда AST · строки 4969–4969

```
4969 Захват лямбды — [this]
4969 Возвращает !CanMigratePackage(PackageName)
```

<a id="sym-934057"></a>

## UAssetToolsImpl::PerformMigratePackages

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 4984 · function

```
void UAssetToolsImpl::PerformMigratePackages(const TArray<FName> & PackageNamesToMigrate,const FString & DestinationPath,const FMigrationOptions & Options,TSet<FName> AllDependenciesToMigrate,TSet<FName> ExcludedDependencies,bool bSanitizeInputs) const
```

AST · строки 4984–5184

```
4986 Если (bSanitizeInputs)
4988   Объявляет — TSet<FName> VerifiedAllPackageNamesToMove;
4989   Объявляет — TSet<FName> VerifiedExcludedDependencies;
4990   Вызывает BuildMigrateDependencies(PackageNamesToMigrate, VerifiedAllPackageNamesToMove, VerifiedExcludedDependencies)
4993   Цикл — for (auto It = AllDependenciesToMigrate.CreateIterator(); It; ++It)
4995     Если (!VerifiedAllPackageNamesToMove.Contains(*It))
4997       Вызывает It.RemoveCurrent()
5002   Перебор — for (const FName& Ex : VerifiedExcludedDependencies)
5004     Если (!ExcludedDependencies.Contains(Ex))
5006       Вызывает ExcludedDependencies.Add(Ex)
5012 Объявляет — TMap<FName, EPluginLoadedFrom> EnabledPluginToLoadedFrom;
5013 Объявляет — TArray<TSharedRef<IPlugin>> EnabledPlugins = IPluginManager::Get().GetEnabledPluginsWithContent();
5014 Перебор — for (const TSharedRef<IPlugin>& EnabledPlugin : EnabledPlugins)
5016   Вызывает EnabledPluginToLoadedFrom.Add(FName(EnabledPlugin->GetMountedAssetPath()), EnabledPlugin->GetLoadedFrom())
5020 Объявляет — TSet<FName> ShouldMigratePackage;
5021 Объявляет — bool bShouldShowEngineContent = GetDefault<UContentBrowserSettings>()->GetDisplayEngineFolder();
5022 Объявляет — TMap<FName, TSet<FName>> PackageToExternalObjectPackages;
5023 Объявляет — TMap<FName, FName> ExternalObjectPackageToParentPackage;
5025 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
5026 Объявляет — const bool bOnlyIncludeOnDiskAssets = true;
5029 Объявляет — TSet<FName> FilteredPackageNamesToMove;
5031 Перебор — for (const FName& PackageName : AllDependenciesToMigrate)
5034   Объявляет — FString PackageNameStr = PackageName.ToString();
5035   Если (PackageNameStr.Contains(FPackagePath::GetExternalActorsFolderName()) || PackageNameStr.Contains(FPackagePath::GetExternalObjectsFolderName()))
5037     Объявляет — TArray<FAssetData> Assets;
5038     Если (AssetRegistryModule.Get().GetAssetsByPackageName(PackageName, Assets, bOnlyIncludeOnDiskAssets))
5040       Перебор — for (const FAssetData& AssetData : Assets)
5042         Если (!AssetData.GetOptionalOuterPathName().IsNone())
5044           Объявляет — const FName OuterPackageName = FSoftObjectPath(AssetData.GetOptionalOuterPathName().ToString()).GetLongPackageFName();
5045           Вызывает PackageToExternalObjectPackages.FindOrAdd(OuterPackageName).Add(PackageName)
5047           Если (bSanitizeInputs)
5049             Вызывает ExternalObjectPackageToParentPackage.Add(PackageName, OuterPackageName)
5055     Переходит к следующей итерации — continue;
5058   Объявляет — FName PackageMountPoint = FPackageName::GetPackageMountPoint(PackageName.ToString(), false);
5059   Объявляет — EPluginLoadedFrom* Found = EnabledPluginToLoadedFrom.Find(PackageMountPoint);
5061   Объявляет — bool bShouldMigratePackage = true;
5062   Если (Found)
5065     Выбор ветви — switch (*Found)
5067       Ветка EPluginLoadedFrom::Engine
5068         Если (!bShouldShowEngineContent)
5070           Переходит к следующей итерации — continue;
5072         Записывает в bShouldMigratePackage значение false
5073         Выходит из ближайшего цикла или switch — break;
5075       Ветка EPluginLoadedFrom::Project
5076         Записывает в bShouldMigratePackage значение true
5077         Выходит из ближайшего цикла или switch — break;
5079       Ветка default
5080         Записывает в bShouldMigratePackage значение false
5081         Выходит из ближайшего цикла или switch — break;
5084   Иначе
5087     Если (PackageName.ToString().StartsWith(TEXT("/Engine")))
5090       Если (!bShouldShowEngineContent)
5092         Переходит к следующей итерации — continue;
5094       Записывает в bShouldMigratePackage значение false
5096     Иначе
5099       Записывает в bShouldMigratePackage значение true
5105   Если (Options.bIgnoreDependencies)
5107     Если (PackageNamesToMigrate.Contains(PackageName))
5109       Записывает в bShouldMigratePackage значение true
5111     Иначе
5113       Записывает в bShouldMigratePackage значение false
5118   Вызывает FilteredPackageNamesToMove.Add(PackageName)
5120   Если (bShouldMigratePackage)
5122     Вызывает ShouldMigratePackage.Add(PackageName)
5126 Записывает в AllDependenciesToMigrate значение FilteredPackageNamesToMove
5130 Если (AllDependenciesToMigrate.Num() == 0)
5132   Если (CanShowDialogs())
5134     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("MigratePackages_NoFilesToMove", "No files were found to move"))
5136   Завершает вызов без значения
5139 Объявляет — TSet<FName> SelectedParents;
5140 Объявляет — TSharedPtr<TArray<ReportPackageData>> ReportPackages = MakeShareable(new TArray<ReportPackageData>);
5141 Цикл — for (auto PackageIt = AllDependenciesToMigrate.CreateConstIterator(); PackageIt; ++PackageIt)
5143   Объявляет — const FName PackageName = *PackageIt;
5144   Объявляет — bool bShouldMigratePackage = ShouldMigratePackage.Find(PackageName) != nullptr;
5146   Если (bSanitizeInputs && bShouldMigratePackage)
5149     Если (const FName* ParentPackageName = ExternalObjectPackageToParentPackage.Find(PackageName))
5151       Если (!ShouldMigratePackage.Contains(*ParentPackageName))
5153         Записывает в bShouldMigratePackage значение false
5158   Вызывает ReportPackages.Get()->Add({ PackageName.ToString(), bShouldMigratePackage })
5161 Если (bSanitizeInputs)
5164   Цикл — for (auto It = PackageToExternalObjectPackages.CreateIterator(); It; ++It)
5166     Если (!ShouldMigratePackage.Contains(It.Key()))
5168       Вызывает It.RemoveCurrent()
5174 Если (CanShowDialogs() && Options.bPrompt)
5176   Объявляет — const FText ReportMessage = LOCTEXT("MigratePackagesReportTitle", "The following assets will be migrated to another content folder.");
5177   Объявляет — SPackageReportDialog::FOnReportConfirmed OnReportConfirmed = SPackageReportDialog::FOnReportConfirmed::CreateUObject(this, &UAssetToolsImpl::MigratePackages_ReportConfirmed, ReportPackages, DestinationPath, MoveTemp(ExcludedDependencies), MoveTemp(PackageToExternalObjectPackages), Options);
5178   Вызывает SPackageReportDialog::OpenPackageReportDialog(ReportMessage, *ReportPackages.Get(), OnReportConfirmed)
5180 Иначе
5182   Вызывает UAssetToolsImpl::MigratePackages_ReportConfirmed(ReportPackages, DestinationPath, MoveTemp(ExcludedDependencies), MoveTemp(PackageToExternalObjectPackages), Options)
```

<a id="sym-934058"></a>

## UAssetToolsImpl::MigratePackages_ReportConfirmed

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 5186 · function

```
void UAssetToolsImpl::MigratePackages_ReportConfirmed(TSharedPtr<TArray<ReportPackageData>> PackageDataToMigrate,const FString DestinationPath,TSet<FName> ExcludedDependencies,TMap<FName,TSet<FName>> PackageToExternalObjectPackages,const FMigrationOptions Options) const
```

AST · строки 5186–6009

```
5188 Объявляет — FString DestinationFolder;
5189 Если (!CanShowDialogs() || !DestinationPath.IsEmpty())
5191   Если (DestinationPath.IsEmpty())
5193     Вызывает UE_LOGF(LogAssetTools, Error, "Migration Destination path cannot be empty.")
5194     Завершает вызов без значения
5197   Записывает в DestinationFolder значение DestinationPath
5198   Вызывает FPaths::NormalizeDirectoryName(DestinationFolder)
5199   Обновляет DestinationFolder операцией += с TEXT("/")
5201 Иначе
5204   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
5205   Если (ensure(DesktopPlatform))
5207     Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
5209     Объявляет — const FString Title = LOCTEXT("MigrateToFolderTitle", "Choose a destination Content folder").ToString();
5210     Объявляет — bool bFolderAccepted = false;
5211     Цикл с условием — while (!bFolderAccepted)
5213       Объявляет — const bool bFolderSelected = DesktopPlatform->OpenDirectoryDialog( ParentWindowWindowHandle, Title, FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_EXPORT), DestinationFolder );
5220       Если (!bFolderSelected)
5223         Завершает вызов без значения
5226       Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_EXPORT, DestinationFolder)
5227       Вызывает FPaths::NormalizeFilename(DestinationFolder)
5228       Если (!DestinationFolder.EndsWith(TEXT("/")))
5230         Обновляет DestinationFolder операцией += с TEXT("/")
5234       Если (!DestinationFolder.EndsWith(TEXT("/Content/")))
5237         Объявляет — const FText Message = FText::Format(LOCTEXT("MigratePackages_NonContentFolder", "{0} does not appear to be a Content folder. Migrated content only work if placed in a Content folder. Select a Content folder."), FText::FromString(DestinationFolder));
5238         Объявляет — EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::OkCancel, Message);
5239         Если (Response == EAppReturnType::Cancel)
5241           Завершает вызов без значения
5244         Переходит к следующей итерации — continue;
5248       Объявляет — FString RootPath = UE::AssetTools::Private::FPackageMigrationImpl::GetMountPointRootPath(DestinationFolder);
5250       Если (RootPath.IsEmpty())
5252         Объявляет — const FText Message = FText::Format(LOCTEXT("MigratePackages_CannotIdentifyMountPoint", "{0} does not appear to be a game Content folder or a Plugin folder. The tool didn't found the associated uproject or uplugin file used to determine the unreal path of destination folder. Migrated content only work if placed in a Project or a Plugin Content folder. Select a Content folder."), FText::FromString(DestinationFolder));
5253         Объявляет — EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::OkCancel, Message);
5254         Если (Response == EAppReturnType::Cancel)
5256           Завершает вызов без значения
5258         Переходит к следующей итерации — continue;
5261       Если (WritableFolderPermissionList->HasFiltering() && FPathViews::IsParentPathOf(FPaths::ProjectDir(), DestinationFolder))
5264         Если (!WritableFolderPermissionList->PassesFilter(RootPath))
5266           Объявляет — const FText Message = FText::Format(LOCTEXT("MigratePackages_CannotMoveContentHere", "{0} is not in a writable folder. Chose another Content folder."), FText::FromString(DestinationFolder));
5267           Объявляет — EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::OkCancel, Message);
5268           Если (Response == EAppReturnType::Cancel)
5270             Завершает вызов без значения
5272           Переходит к следующей итерации — continue;
5278       Записывает в bFolderAccepted значение true
5281   Иначе
5284     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("NoDesktopPlatform", "Error: This platform does not support a file dialog."))
5285     Завершает вызов без значения
5290 Объявляет — TSet<FName> AllPackageNamesToMove;
5291 Объявляет — TArray<ReportPackageData> ExternalPackagesToMigrate;
5292 Цикл — for (auto PackageDataIt = PackageDataToMigrate->CreateConstIterator(); PackageDataIt; ++PackageDataIt)
5294   Если (PackageDataIt->bShouldMigratePackage)
5296     Объявляет — FName PackageName(PackageDataIt->Name);
5297     Вызывает AllPackageNamesToMove.Add(PackageName)
5299     Если (TSet<FName>* ExternalObjectPackages = PackageToExternalObjectPackages.Find(PackageName))
5301       Перебор — for (const FName& ExternalObjectPackage : *ExternalObjectPackages)
5303         Вызывает AllPackageNamesToMove.Add(ExternalObjectPackage)
5304         Вызывает ExternalPackagesToMigrate.Add({ ExternalObjectPackage.ToString(), true })
5309 Вызывает PackageDataToMigrate->Append(MoveTemp(ExternalPackagesToMigrate))
5311 Объявляет — FMessageLog MigrateLog("AssetTools");
5313 Если (UE::AssetTools::Private::bUseNewPackageMigration)
5315   Объявляет — using namespace UE::AssetTools::Private;
5317   Объявляет — FString MountPointRootPath = FPackageMigrationImpl::GetMountPointRootPath(DestinationFolder);
5319   Если (!MountPointRootPath.IsEmpty())
5321     Объявляет — FPackageMigrationImpl::FTemporaryWritableFolderPermission ScopedFolderPermission(WritableFolderPermissionList);
5324     Если (WritableFolderPermissionList->HasFiltering())
5326       Если (FPathViews::IsParentPathOf(FPaths::ProjectDir(), DestinationFolder))
5328         Если (!WritableFolderPermissionList->PassesFilter(MountPointRootPath))
5330           Вызывает UE_LOGF(LogAssetTools, Error, "Migration Destination path is not a writable folder.")
5331           Завершает вызов без значения
5334       Иначе
5336         Вызывает ScopedFolderPermission.AddTemporaryWriteFolderPermission(MountPointRootPath)
5340     Объявляет — FPackageMigrationImpl::FPackageMigrationImplContext MigrationImplContext;
5341     Записывает в MigrationImplContext.Options значение Options
5344     Объявляет — UE::AssetTools::FPackageMigrationContext PackageMigrationContext(UE::AssetTools::FPackageMigrationContext::FScopedMountPoint(MoveTemp(MountPointRootPath), MoveTemp(DestinationFolder)));
5346     Записывает в PackageMigrationContext.CurrentStep значение UE::AssetTools::FPackageMigrationContext::EPackageMigrationStep::BeginMigration
5347     Вызывает OnPackageMigration.Broadcast(PackageMigrationContext)
5351     Вызывает PackageMigrationContext.MigrationPackagesData.Reserve(PackageDataToMigrate->Num())
5353     Объявляет — TArray<TPair<const ReportPackageData*, const FAssetData>> ExternalPackageDatas;
5354     Объявляет — TMap<const FStringView, int32> ExistingPackageNameToMigrationDataIndex;
5356     Вызывает FPackageMigrationImpl::SetupPublicAssetPackagesMigrationData(PackageDataToMigrate , ExternalPackageDatas , ExistingPackageNameToMigrationDataIndex , PackageMigrationContext , MigrationImplContext , MigrateLog)
5363     Записывает в PackageMigrationContext.CurrentStep значение UE::AssetTools::FPackageMigrationContext::EPackageMigrationStep::PostAssetMigrationPackageDataCreated
5364     Вызывает OnPackageMigration.Broadcast(PackageMigrationContext)
5367     Вызывает FPackageMigrationImpl::SetupExternalAssetPackagesMigrationData(ExternalPackageDatas , ExistingPackageNameToMigrationDataIndex , PackageMigrationContext , MigrationImplContext)
5372     Записывает в PackageMigrationContext.CurrentStep значение UE::AssetTools::FPackageMigrationContext::EPackageMigrationStep::PostExternalMigrationPackageDataCreated
5373     Вызывает OnPackageMigration.Broadcast(PackageMigrationContext)
5376     Вызывает FPackageMigrationImpl::ProcessExcludedDependencies(ExcludedDependencies, PackageMigrationContext)
5378     Записывает в PackageMigrationContext.CurrentStep значение UE::AssetTools::FPackageMigrationContext::EPackageMigrationStep::PostExcludedDependenciesCreated
5379     Вызывает OnPackageMigration.Broadcast(PackageMigrationContext)
5382     Записывает в PackageMigrationContext.CurrentStep значение UE::AssetTools::FPackageMigrationContext::EPackageMigrationStep::InTheWayPackagesMoved
5383     Вызывает OnPackageMigration.Broadcast(PackageMigrationContext)
5387     Объявляет — TArray<FName> PackagesToClean;
5388     Вызывает PackagesToClean.Reserve(PackageMigrationContext.MigrationPackagesData.Num())
5389     Вызывает FPackageMigrationImpl::CreatePackagesAndSetupLinkers(PackageMigrationContext, MigrationImplContext, PackagesToClean)
5391     Записывает в PackageMigrationContext.CurrentStep значение UE::AssetTools::FPackageMigrationContext::EPackageMigrationStep::InstancedPackagesCreated
5392     Вызывает OnPackageMigration.Broadcast(PackageMigrationContext)
5394     Вызывает FPackageMigrationImpl::LoadInstancedPackages(PackageMigrationContext, MigrationImplContext)
5397     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
5399     Записывает в PackageMigrationContext.CurrentStep значение UE::AssetTools::FPackageMigrationContext::EPackageMigrationStep::InstancedPackagesLoaded
5400     Вызывает OnPackageMigration.Broadcast(PackageMigrationContext)
5404     Вызывает FPackageMigrationImpl::SaveInstancedPackagesIntoDestination(PackageMigrationContext, MigrationImplContext)
5406     Записывает в PackageMigrationContext.CurrentStep значение UE::AssetTools::FPackageMigrationContext::EPackageMigrationStep::InstancedPackagesSaved
5407     Вызывает OnPackageMigration.Broadcast(PackageMigrationContext)
5411     Вызывает FPackageMigrationImpl::CleanInstancedPackages(PackagesToClean, PackageMigrationContext)
5413     Записывает в PackageMigrationContext.CurrentStep значение UE::AssetTools::FPackageMigrationContext::EPackageMigrationStep::PostCleaningInstancedPackages
5414     Вызывает OnPackageMigration.Broadcast(PackageMigrationContext)
5417     Вызывает FPackageMigrationImpl::RestoreInTheWayPackages(PackageMigrationContext)
5419     Записывает в PackageMigrationContext.CurrentStep значение UE::AssetTools::FPackageMigrationContext::EPackageMigrationStep::InTheWayPackagesRestored
5420     Вызывает OnPackageMigration.Broadcast(PackageMigrationContext)
5422     Вызывает FPackageMigrationImpl::BuildAndNotifyLogWindow(PackageMigrationContext, MigrateLog, MigrationImplContext)
5424     Записывает в PackageMigrationContext.CurrentStep значение UE::AssetTools::FPackageMigrationContext::EPackageMigrationStep::EndMigration
5425     Вызывает OnPackageMigration.Broadcast(PackageMigrationContext)
5428 Иначе
5430   Объявляет — bool bAbort = false;
5433   Объявляет — TMap<FName, FString> DestContentRootsToFolders;
5436   Вызывает DestContentRootsToFolders.Add(FName(TEXT("/Game")), DestinationFolder)
5439   Объявляет — TArray<FString> ProjectFiles;
5440   Вызывает IFileManager::Get().FindFiles(ProjectFiles, *(DestinationFolder + TEXT("../")), TEXT("uproject"))
5441   Объявляет — bool bIsDestinationAProject = !ProjectFiles.IsEmpty();
5444   Если (bIsDestinationAProject)
5447     Объявляет — TArray<FString> ContentFolders;
5448     Вызывает IFileManager::Get().FindFilesRecursive(ContentFolders, *(DestinationFolder + TEXT("../Plugins/")), TEXT("Content"), false, true)
5450     Перебор — for (const FString& Folder : ContentFolders)
5453       Объявляет — FString Path, Content, Root;
5454       Объявляет — bool bSplitContent = Folder.Split(TEXT("/"), &Path, &Content, ESearchCase::CaseSensitive, ESearchDir::FromEnd);
5455       Объявляет — bool bSplitParentPath = Path.Split(TEXT("/"), nullptr, &Root, ESearchCase::CaseSensitive, ESearchDir::FromEnd);
5456       Если (!bSplitContent || !bSplitParentPath)
5458         Вызывает MigrateLog.Error(FText::Format(LOCTEXT("MigratePackages_NoMountPointFolder", "Unable to determine mount point for folder {0}"), FText::FromString(Folder)))
5459         Записывает в bAbort значение true
5460         Переходит к следующей итерации — continue;
5464       Объявляет — FString DestContentRoot = FString(TEXT("/")) + Root;
5465       Объявляет — FString DestContentFolder = FPaths::ConvertRelativePathToFull(Folder + TEXT("/"));
5466       Вызывает DestContentRootsToFolders.Add(FName(DestContentRoot), DestContentFolder)
5470   Если (bAbort)
5472     Вызывает MigrateLog.Notify()
5473     Завершает вызов без значения
5477   Объявляет — TArray<FName> LostPackages;
5478   Объявляет — TSet<FName> LostPackageRoots;
5479   Перебор — for (const FName& PackageName : AllPackageNamesToMove)
5482     Объявляет — FString Folder = TEXT("/") + FPackageName::GetPackageMountPoint(PackageName.ToString()).ToString();
5485     Если (Folder == TEXT("/Game"))
5487       Переходит к следующей итерации — continue;
5494     Если (!FPackageName::TryConvertLongPackageNameToFilename(Folder, Folder))
5496       Вызывает MigrateLog.Error(FText::Format(LOCTEXT("MigratePackages_NoContentFolder", "Unable to determine content folder for asset {0}"), FText::FromString(PackageName.ToString())))
5497       Записывает в bAbort значение true
5498       Переходит к следующей итерации — continue;
5500     Вызывает Folder.RemoveFromEnd(TEXT("/"))
5503     Объявляет — FString Path, Content, Root;
5504     Объявляет — bool bSplitContent = Folder.Split(TEXT("/"), &Path, &Content, ESearchCase::CaseSensitive, ESearchDir::FromEnd);
5505     Объявляет — bool bSplitParentPath = Path.Split(TEXT("/"), nullptr, &Root, ESearchCase::CaseSensitive, ESearchDir::FromEnd);
5506     Если (!bSplitContent || !bSplitParentPath)
5508       Вызывает MigrateLog.Error(FText::Format(LOCTEXT("MigratePackages_NoMountPointPackage", "Unable to determine mount point for package {0}"), FText::FromString(PackageName.ToString())))
5509       Записывает в bAbort значение true
5510       Переходит к следующей итерации — continue;
5514     Объявляет — FString SrcContentRoot = FString(TEXT("/")) + Root;
5515     Объявляет — FName SrcContentRootName(SrcContentRoot);
5516     Если (!DestContentRootsToFolders.Find(SrcContentRootName))
5518       Вызывает LostPackages.Add(PackageName)
5519       Вызывает LostPackageRoots.Add(SrcContentRootName)
5523   Если (bAbort)
5525     Вызывает MigrateLog.Notify()
5526     Завершает вызов без значения
5530   Если (!LostPackages.IsEmpty())
5532     Если (CanShowDialogs() && Options.bPrompt && Options.OrphanFolder.IsEmpty())
5534       Объявляет — FString LostPackageRootsString;
5535       Перебор — for (const FName& PackageRoot : LostPackageRoots)
5537         Обновляет LostPackageRootsString операцией += с FString(TEXT("\n\t")) + PackageRoot.ToString()
5541       Объявляет — FText Prompt = FText::Format(LOCTEXT("MigratePackages_ConsolidateToTemp", "Some selected assets don't have a corresponding content root in the destination.{0}\n\nWould you like to save a copy of all selected assets into a folder with consolidated references? If you select No then assets in the above roots will not be migrated."), FText::FromString(LostPackageRootsString));
5542       Выбор ветви — switch (FMessageDialog::Open(EAppMsgType::YesNoCancel, Prompt))
5544         Ветка EAppReturnType::Yes
5546           Выходит из ближайшего цикла или switch — break;
5547         Ветка EAppReturnType::No
5548           Вызывает LostPackages.Reset()
5549           Выходит из ближайшего цикла или switch — break;
5550         Ветка EAppReturnType::Cancel
5551           Завершает вызов без значения
5554     Иначе
5554       Если (Options.OrphanFolder.IsEmpty())
5556         Вызывает LostPackages.Reset()
5561   Объявляет — FString SrcDiskFolderFilename;
5564   Если (!LostPackages.IsEmpty())
5567     Объявляет — FString FolderName = Options.OrphanFolder.IsEmpty() ? TEXT("Migrated") : Options.OrphanFolder;
5568     Если (CanShowDialogs() && Options.bPrompt)
5570       Объявляет — bool bIsOkButtonEnabled = true;
5571       Объявляет — TSharedRef<SEditableTextBox> EditableTextBox = SNew(SEditableTextBox) .Text(FText::FromString(FolderName)) .OnVerifyTextChanged_Lambda([&bIsOkButtonEnabled](const FText& InNewText, FText& OutErrorMessage) -> bool { if (InNewText.ToString().Contains(TEXT("/"))) { OutErrorMessage = LOCTEXT("Migrated_CannotContainSlashes", "Cannot use a slash in a folder name."); // Disable Ok if the string is invalid bIsOkButtonEnabled = false; return false; } // Enable Ok if the string is valid bIsOkButtonEnabled = true; return true; }) .OnTextCommitted_Lambda([&FolderName](const FText& NewValue, ETextCommit::Type) { // Set the result if they modified the text FolderName = NewValue.ToString(); });
5595       Объявляет — SGenericDialogWidget::FArguments FolderDialogArguments;
5596       Вызывает FolderDialogArguments.OnOkPressed_Lambda([&EditableTextBox, &FolderName]() { FolderName = EditableTextBox->GetText().ToString(); })
5602       Вызывает SGenericDialogWidget::OpenDialog(LOCTEXT("MigratePackages_FolderName", "Folder for Migrated Assets"), SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) [ SNew(STextBlock) .Text(LOCTEXT("MigratePackages_SpecifyConsolidateFolder", "Please specify a new folder name to consolidate the assets into.")) ] + SVerticalBox::Slot() .Padding(5.0f) [ SNew(SSpacer) ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) [ EditableTextBox ], FolderDialogArguments, true)
5625       Если (FolderName.IsEmpty())
5627         Завершает вызов без значения
5631     Записывает в FolderName значение FolderName.Replace(TEXT("/"), TEXT(""))
5637     Объявляет — FString SrcUfsFolderName = FolderName;
5638     Вызывает SrcUfsFolderName.InsertAt(0, TEXT("/Game/"))
5639     Записывает в SrcDiskFolderFilename значение FPackageName::LongPackageNameToFilename(SrcUfsFolderName, TEXT(""))
5640     Если (IFileManager::Get().DirectoryExists(*SrcDiskFolderFilename))
5642       Объявляет — const FText Message = FText::Format(LOCTEXT("MigratePackages_InvalidMigrateFolder", "{0} exists on disk in the source project, and cannot be used to consolidate assets."), FText::FromString(SrcDiskFolderFilename));
5643       Если (CanShowDialogs() && Options.bPrompt)
5645         Объявляет — EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::Ok, Message);
5647       Иначе
5649         Вызывает UE_LOGF(LogAssetTools, Error, "%ls", *Message.ToString())
5651       Завершает вызов без значения
5655     Объявляет — TArray<UObject*> SrcObjects;
5657     Объявляет — FScopedSlowTask SlowTask(static_cast<float>(AllPackageNamesToMove.Num()), LOCTEXT("MigratePackages_Loading", "Loading Packages..."));
5658     Вызывает SlowTask.MakeDialog()
5659     Перебор — for (const FName& SrcPackage : AllPackageNamesToMove)
5661       Вызывает SlowTask.EnterProgressFrame()
5662       Объявляет — UPackage* LoadedPackage = UPackageTools::LoadPackage(SrcPackage.ToString());
5663       Если (!LoadedPackage)
5665         Вызывает MigrateLog.Error(FText::Format(LOCTEXT("MigratePackages_FailedToLoadPackage", "Failed to load package {0}"), FText::FromString(SrcPackage.ToString())))
5666         Записывает в bAbort значение true
5667         Переходит к следующей итерации — continue;
5670       Объявляет — UObject* Object = LoadedPackage->FindAssetInPackage();
5671       Если (Object)
5673         Вызывает SrcObjects.Add(Object)
5675       Иначе
5677         Вызывает MigrateLog.Warning(FText::Format(LOCTEXT("MigratePackages_PackageHasNoAsset", "Package {0} has no asset in it"), FText::FromString(SrcPackage.ToString())))
5680       Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(Object);
5681       Если (Blueprint && (!Blueprint->SkeletonGeneratedClass || !Blueprint->GeneratedClass))
5683         Вызывает MigrateLog.Error(FText::Format(LOCTEXT("MigratePackages_InvalidBluepriint", "Blueprint is invalid in package {0}"), FText::FromString(SrcPackage.ToString())))
5684         Записывает в bAbort значение true
5685         Переходит к следующей итерации — continue;
5690     Если (bAbort)
5692       Вызывает MigrateLog.Notify()
5693       Завершает вызов без значения
5697     Объявляет — TArray<UObject*> TempObjects;
5698     Объявляет — TMap<UObject*, UObject*> ReplacementMap;
5700     Объявляет — FScopedSlowTask SlowTask(static_cast<float>(SrcObjects.Num()), LOCTEXT("MigratePackages_Duplicate", "Duplicating Assets..."));
5701     Вызывает SlowTask.MakeDialog()
5703     Объявляет — TSet<UPackage*> PackagesUserRefusedToFullyLoad;
5704     Цикл — for (int i=0; i<SrcObjects.Num(); ++i)
5706       Вызывает SlowTask.EnterProgressFrame()
5708       Объявляет — UObject* Object = SrcObjects[i];
5709       Объявляет — FString PackageName = Object->GetPackage()->GetName();
5711       Объявляет — FString Path, Root;
5712       Вызывает PackageName.RemoveFromStart(TEXT("/"))
5713       Объявляет — bool bSplitRoot = PackageName.Split(TEXT("/"), &Root, &Path);
5714       Если (!bSplitRoot)
5716         Вызывает MigrateLog.Error(FText::Format(LOCTEXT("MigratePackages_NoMountPointPackage", "Unable to determine mount point for package {0}"), FText::FromString(PackageName)))
5717         Переходит к следующей итерации — continue;
5720       Объявляет — ObjectTools::FPackageGroupName PackageGroupName;
5721       Записывает в PackageGroupName.ObjectName значение Object->GetName()
5722       Записывает в PackageGroupName.PackageName значение SrcUfsFolderName + TEXT("/") + Path
5723       Объявляет — FString GroupName = Object->GetFullGroupName(/*bStartWithOuter =*/true);
5724       Если (GroupName != TEXT("None"))
5726         Записывает в PackageGroupName.GroupName значение GroupName
5729       Объявляет — UObject* NewObject = ObjectTools::DuplicateSingleObject(Object, PackageGroupName, PackagesUserRefusedToFullyLoad);
5730       Если (NewObject)
5732         Вызывает TempObjects.Add(NewObject)
5733         Вызывает ReplacementMap.Add(SrcObjects[i], TempObjects[i])
5740     Объявляет — FScopedSlowTask SlowTask(static_cast<float>(TempObjects.Num()), LOCTEXT("MigratePackages_ReplaceReferences", "Replacing References..."));
5741     Вызывает SlowTask.MakeDialog()
5743     Цикл — for (int i=0; i<TempObjects.Num(); ++i)
5745       Вызывает SlowTask.EnterProgressFrame()
5746       Объявляет — UObject* TempObject = TempObjects[i];
5748       Объявляет — FArchiveReplaceObjectRef<UObject> ReplaceAr(TempObject, ReplacementMap, EArchiveReplaceObjectFlags::IgnoreOuterRef | EArchiveReplaceObjectFlags::IgnoreArchetypeRef);
5754     Объявляет — FScopedSlowTask SlowTask(static_cast<float>(TempObjects.Num()), LOCTEXT("MigratePackages_ReplaceReferences", "Replacing References..."));
5755     Вызывает SlowTask.MakeDialog()
5757     Объявляет — TSet<FName> NewPackageNamesToMove;
5758     Цикл — for (int i=0; i<TempObjects.Num(); ++i)
5760       Вызывает SlowTask.EnterProgressFrame()
5761       Объявляет — UObject* TempObject = TempObjects[i];
5764       Объявляет — FString const TempPackageName = TempObject->GetPackage()->GetName();
5765       Объявляет — FString const TempPackageFilename = FPackageName::LongPackageNameToFilename(TempPackageName, FPackageName::GetAssetPackageExtension());
5768       Объявляет — FSavePackageArgs SaveArgs;
5769       Вызывает GEditor->Save(TempObject->GetPackage(), /*InAsset=*/nullptr, *TempPackageFilename, SaveArgs)
5771       Вызывает NewPackageNamesToMove.Add(FName(TempPackageName))
5774     Записывает в AllPackageNamesToMove значение NewPackageNamesToMove
5778   Объявляет — bool bUserCanceled = false;
5780   Объявляет — EAppReturnType::Type LastResponse = EAppReturnType::Yes;
5781   Если (!Options.bPrompt)
5783     Выбор ветви — switch (Options.AssetConflict)
5785       Ветка EAssetMigrationConflict::Overwrite
5786         Записывает в LastResponse значение EAppReturnType::YesAll
5787         Выходит из ближайшего цикла или switch — break;
5788       Ветка EAssetMigrationConflict::Skip
5789         Записывает в LastResponse значение EAppReturnType::NoAll
5790         Выходит из ближайшего цикла или switch — break;
5791       Ветка EAssetMigrationConflict::Cancel
5792         Записывает в LastResponse значение EAppReturnType::Cancel
5793         Выходит из ближайшего цикла или switch — break;
5796   Объявляет — TArray<FString> SuccessfullyCopiedFiles;
5797   Объявляет — TArray<FString> SuccessfullyCopiedPackages;
5798   Объявляет — FString CopyErrors;
5801   Объявляет — FScopedSlowTask SlowTask(static_cast<float>(AllPackageNamesToMove.Num()), LOCTEXT("MigratePackages_CopyingFiles", "Copying Files..."));
5802   Вызывает SlowTask.MakeDialog()
5804   Перебор — for ( const FName& PackageNameToMove : AllPackageNamesToMove )
5806     Вызывает SlowTask.EnterProgressFrame()
5808     Объявляет — const FString& PackageName = PackageNameToMove.ToString();
5809     Объявляет — FString SrcFilename;
5811     Если (!FPackageName::DoesPackageExist(PackageName, &SrcFilename))
5813       Объявляет — const FText ErrorMessage = FText::Format(LOCTEXT("MigratePackages_PackageMissing", "{0} does not exist on disk."), FText::FromString(PackageName));
5814       Вызывает UE_LOGF(LogAssetTools, Warning, "%ls", *ErrorMessage.ToString())
5815       Обновляет CopyErrors операцией += с ErrorMessage.ToString() + LINE_TERMINATOR
5817     Иначе
5817       Если (SrcFilename.Contains(FPaths::EngineContentDir()))
5819         Объявляет — const FString LeafName = SrcFilename.Replace(*FPaths::EngineContentDir(), TEXT("Engine/"));
5820         Обновляет CopyErrors операцией += с FText::Format(LOCTEXT("MigratePackages_EngineContent", "Unable to migrate Engine asset {0}. Engine assets cannot be migrated."), FText::FromString(LeafName)).ToString() + LINE_TERMINATOR
5822       Иначе
5824         Объявляет — bool bFileOKToCopy = true;
5826         Объявляет — FString Path = PackageNameToMove.ToString();
5827         Объявляет — FString PackageRoot;
5828         Вызывает Path.RemoveFromStart(TEXT("/"))
5829         Вызывает Path.Split("/", &PackageRoot, &Path, ESearchCase::IgnoreCase, ESearchDir::FromStart)
5830         Записывает в PackageRoot значение TEXT("/") + PackageRoot
5832         Объявляет — FString DestFilename;
5833         Объявляет — TMap<FName, FString>::ValueType* DestRootFolder = DestContentRootsToFolders.Find(FName(PackageRoot));
5834         Если (ensure(DestRootFolder))
5836           Записывает в DestFilename значение *DestRootFolder
5838         Иначе
5840           Переходит к следующей итерации — continue;
5843         Объявляет — FString SubFolder;
5844         Если ( SrcFilename.Split( TEXT("/Content/"), nullptr, &SubFolder ) )
5846           Обновляет DestFilename операцией += с *SubFolder
5848           Если ( IFileManager::Get().FileSize(*DestFilename) > 0 )
5851             Объявляет — EAppReturnType::Type Response;
5852             Если (!CanShowDialogs() || !Options.bPrompt || LastResponse == EAppReturnType::YesAll || LastResponse == EAppReturnType::NoAll)
5854               Записывает в Response значение LastResponse
5856             Иначе
5858               Объявляет — const FText Message = FText::Format( LOCTEXT("MigratePackages_AlreadyExists", "An asset already exists at location {0} would you like to overwrite it?"), FText::FromString(DestFilename) );
5859               Записывает в Response значение FMessageDialog::Open( EAppMsgType::YesNoYesAllNoAllCancel, Message )
5860               Записывает в LastResponse значение Response
5863             Если (Response == EAppReturnType::Cancel)
5866               Записывает в bUserCanceled значение true
5867               Выходит из ближайшего цикла или switch — break;
5870             Объявляет — const bool bWantOverwrite = Response == EAppReturnType::Yes || Response == EAppReturnType::YesAll;
5871             Если ( !bWantOverwrite )
5874               Записывает в bFileOKToCopy значение false
5878         Иначе
5881           Записывает в bFileOKToCopy значение false
5884         Если ( bFileOKToCopy )
5886           Если ( IFileManager::Get().Copy(*DestFilename, *SrcFilename) == COPY_OK )
5888             Вызывает SuccessfullyCopiedPackages.Add(PackageName)
5889             Вызывает SuccessfullyCopiedFiles.Add(DestFilename)
5891           Иначе
5893             Вызывает UE_LOGF(LogAssetTools, Warning, "Failed to copy %ls to %ls while migrating assets", *SrcFilename, *DestFilename)
5894             Обновляет CopyErrors операцией += с SrcFilename + LINE_TERMINATOR
5902   Если (!LostPackages.IsEmpty())
5904     Объявляет — FScopedSlowTask SlowTask(static_cast<float>(AllPackageNamesToMove.Num()), LOCTEXT("MigratePackages_CleaningUp", "Cleaning Up..."));
5905     Вызывает SlowTask.MakeDialog()
5907     Объявляет — TArray<UObject*> ObjectsToDelete;
5908     Перебор — for (const FName& PackageNameToMove : AllPackageNamesToMove)
5910       Вызывает SlowTask.EnterProgressFrame()
5912       Объявляет — UPackage* Package = UPackageTools::LoadPackage(PackageNameToMove.ToString());
5913       Если (Package)
5915         Вызывает ObjectsToDelete.Add(Package)
5919     Вызывает ObjectTools::ForceDeleteObjects(ObjectsToDelete, /*bShowConfirmation=*/false)
5921     Если (!IFileManager::Get().DeleteDirectory(*SrcDiskFolderFilename, /*RequireExists =*/ false, /*Tree =*/ true))
5923       Вызывает UE_LOGF(LogAssetTools, Warning, "Failed to delete temporary directory %ls while migrating assets", *SrcDiskFolderFilename)
5924       Обновляет CopyErrors операцией += с SrcDiskFolderFilename + LINE_TERMINATOR
5928   Объявляет — FString SourceControlErrors;
5930   Если ( !bUserCanceled && SuccessfullyCopiedFiles.Num() > 0 )
5933     Если (GetDefault<UEditorLoadingSavingSettings>()->bSCCAutoAddNewFiles)
5935       Если (ISourceControlModule::Get().IsEnabled())
5937         Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
5938         Если (SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), SuccessfullyCopiedFiles) == ECommandResult::Failed)
5940           Объявляет — FScopedSlowTask SlowTask(static_cast<float>(SuccessfullyCopiedFiles.Num()), LOCTEXT("MigratePackages_AddToSourceControl", "Adding To Revision Control..."));
5941           Вызывает SlowTask.MakeDialog()
5943           Цикл — for(auto FileIt(SuccessfullyCopiedFiles.CreateConstIterator()); FileIt; FileIt++)
5945             Вызывает SlowTask.EnterProgressFrame()
5946             Если (!SourceControlProvider.GetState(*FileIt, EStateCacheUsage::Use)->IsAdded())
5948               Обновляет SourceControlErrors операцией += с FText::Format(LOCTEXT("MigratePackages_SourceControlError", "{0} could not be added to revision control"), FText::FromString(*FileIt)).ToString()
5949               Обновляет SourceControlErrors операцией += с LINE_TERMINATOR
5957   Объявляет — FText LogMessage = FText::FromString(TEXT("Content migration completed successfully!"));
5958   Объявляет — EMessageSeverity::Type Severity = EMessageSeverity::Info;
5959   Если ( CopyErrors.Len() > 0 || SourceControlErrors.Len() > 0 )
5961     Объявляет — FString ErrorMessage;
5962     Записывает в Severity значение EMessageSeverity::Error
5963     Если ( CopyErrors.Len() > 0 )
5965       Вызывает MigrateLog.NewPage( LOCTEXT("MigratePackages_CopyErrorsPage", "Copy Errors") )
5966       Вызывает MigrateLog.Error(FText::FromString(*CopyErrors))
5967       Обновляет ErrorMessage операцией += с FText::Format(LOCTEXT( "MigratePackages_CopyErrors", "Copied {0} files. Some content could not be copied."), FText::AsNumber(SuccessfullyCopiedPackages.Num())).ToString()
5969     Если ( SourceControlErrors.Len() > 0 )
5971       Вызывает MigrateLog.NewPage( LOCTEXT("MigratePackages_SourceControlErrorsListPage", "Revision Control Errors") )
5972       Вызывает MigrateLog.Error(FText::FromString(*SourceControlErrors))
5973       Обновляет ErrorMessage операцией += с LINE_TERMINATOR
5974       Обновляет ErrorMessage операцией += с LOCTEXT( "MigratePackages_SourceControlErrorsList", "Some files reported revision control errors.").ToString()
5976     Если ( SuccessfullyCopiedPackages.Num() > 0 )
5978       Вызывает MigrateLog.NewPage( LOCTEXT("MigratePackages_CopyErrorsSuccesslistPage", "Copied Successfully") )
5979       Вызывает MigrateLog.Info(FText::FromString(*SourceControlErrors))
5980       Обновляет ErrorMessage операцией += с LINE_TERMINATOR
5981       Обновляет ErrorMessage операцией += с LOCTEXT( "MigratePackages_CopyErrorsSuccesslist", "Some files were copied successfully.").ToString()
5982       Цикл — for ( auto FileIt = SuccessfullyCopiedPackages.CreateConstIterator(); FileIt; ++FileIt )
5984         Если (FileIt->Len()>0)
5986           Вызывает MigrateLog.Info(FText::FromString(*FileIt))
5990     Записывает в LogMessage значение FText::FromString(ErrorMessage)
5992   Иначе
5992     Если (bUserCanceled)
5994       Записывает в LogMessage значение LOCTEXT("MigratePackages_CanceledPage", "Content migration was canceled.")
5996     Иначе
5996       Если ( !bUserCanceled )
5998         Вызывает MigrateLog.NewPage( LOCTEXT("MigratePackages_CompletePage", "Content migration completed successfully!") )
5999         Цикл — for ( auto FileIt = SuccessfullyCopiedPackages.CreateConstIterator(); FileIt; ++FileIt )
6001           Если (FileIt->Len()>0)
6003             Вызывает MigrateLog.Info(FText::FromString(*FileIt))
6007   Вызывает MigrateLog.Notify(LogMessage, Severity, true)
```

<a id="sym-934059"></a>

## UAssetToolsImpl::MigratePackages_ReportConfirmed::__anon9606a7661402

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 5574 · function

```
bool UAssetToolsImpl::MigratePackages_ReportConfirmed::__anon9606a7661402(const FText& InNewText, FText& OutErrorMessage)
```

Лямбда AST · строки 5574–5587

```
5573 Захват лямбды — [&bIsOkButtonEnabled]
5575 Если (InNewText.ToString().Contains(TEXT("/")))
5577   Записывает в OutErrorMessage значение LOCTEXT("Migrated_CannotContainSlashes", "Cannot use a slash in a folder name.")
5580   Записывает в bIsOkButtonEnabled значение false
5581   Возвращает false
5585 Записывает в bIsOkButtonEnabled значение true
5586 Возвращает true
```

<a id="sym-934060"></a>

## UAssetToolsImpl::MigratePackages_ReportConfirmed::__anon9606a7661502

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 5589 · function

```
UAssetToolsImpl::MigratePackages_ReportConfirmed::__anon9606a7661502(const FText& NewValue, ETextCommit::Type)
```

Лямбда AST · строки 5589–5592

```
5588 Захват лямбды — [&FolderName]
5591 Записывает в FolderName значение NewValue.ToString()
```

<a id="sym-934061"></a>

## UAssetToolsImpl::MigratePackages_ReportConfirmed::__anon9606a7661602

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 5597 · function

```
UAssetToolsImpl::MigratePackages_ReportConfirmed::__anon9606a7661602()
```

Лямбда AST · строки 5597–5599

```
5596 Захват лямбды — [&EditableTextBox, &FolderName]
5598 Записывает в FolderName значение EditableTextBox->GetText().ToString()
```

<a id="sym-934062"></a>

## UAssetToolsImpl::CanMigratePackage

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6011 · function

```
bool UAssetToolsImpl::CanMigratePackage(FName PackageName) const
```

AST · строки 6011–6025

```
6013 Перебор — for (const TPair<FName, UE::AssetTools::FCanMigrateAsset>& Pair : CanMigrateAssetDelegates)
6015   Если (Pair.Value.IsBound())
6017     Если (!Pair.Value.Execute(PackageName))
6019       Возвращает false
6024 Возвращает true
```

<a id="sym-934063"></a>

## UAssetToolsImpl::RecursiveGetDependencies

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6027 · function

```
void UAssetToolsImpl::RecursiveGetDependencies(const FName & PackageName,TSet<FName> & AllDependencies,TSet<FString> & OutExternalObjectsPaths,TSet<FName> & ExcludedDependencies,const TFunction<bool (FName)> & ShouldExcludeFromDependenciesSearch) const
```

AST · строки 6027–6096

```
6029 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
6030 Объявляет — TArray<FName> Dependencies;
6031 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
6032 Вызывает AssetRegistry.GetDependencies(PackageName, Dependencies)
6034 Цикл — for (TArray<FName>::TConstIterator DependsIt = Dependencies.CreateConstIterator(); DependsIt; ++DependsIt)
6036   Объявляет — FString DependencyName = (*DependsIt).ToString();
6038   Объявляет — const bool bIsScriptPackage = DependencyName.StartsWith(TEXT("/Script"));
6041   Объявляет — const bool bAssetExist = AssetRegistry.GetAssetPackageDataCopy(*DependsIt).IsSet();
6043   Если (!bIsScriptPackage && bAssetExist)
6045     Объявляет — uint32 DependsHash = GetTypeHash(*DependsIt);
6046     Если (!AllDependencies.ContainsByHash(DependsHash, *DependsIt) && !ExcludedDependencies.ContainsByHash(DependsHash, *DependsIt))
6049       Если (ShouldExcludeFromDependenciesSearch(*DependsIt))
6051         Вызывает ExcludedDependencies.AddByHash(DependsHash, *DependsIt)
6052         Переходит к следующей итерации — continue;
6055       Вызывает AllDependencies.AddByHash(DependsHash, *DependsIt)
6057       Вызывает RecursiveGetDependencies(*DependsIt, AllDependencies, OutExternalObjectsPaths, ExcludedDependencies, ShouldExcludeFromDependenciesSearch)
6064 Объявляет — TArray<FAssetData> Assets;
6067 Объявляет — const bool bOnlyIncludeOnDiskAssets = true;
6068 Если (AssetRegistryModule.Get().GetAssetsByPackageName(PackageName, Assets, bOnlyIncludeOnDiskAssets))
6070   Перебор — for (const FAssetData& AssetData : Assets)
6072     Если (AssetData.GetClass() && AssetData.GetClass()->IsChildOf<UWorld>())
6074       Объявляет — TArray<FString> ExternalObjectsPaths = ULevel::GetExternalObjectsPaths(PackageName.ToString());
6075       Перебор — for (const FString& ExternalObjectsPath : ExternalObjectsPaths)
6077         Если (!ExternalObjectsPath.IsEmpty() && !OutExternalObjectsPaths.Contains(ExternalObjectsPath))
6079           Вызывает OutExternalObjectsPaths.Add(ExternalObjectsPath)
6080           Вызывает AssetRegistryModule.Get().ScanPathsSynchronous({ ExternalObjectsPath }, /*bForceRescan*/true, /*bIgnoreDenyListScanFilters*/true)
6082           Объявляет — TArray<FAssetData> ExternalObjectAssets;
6083           Вызывает AssetRegistryModule.Get().GetAssetsByPath(FName(*ExternalObjectsPath), ExternalObjectAssets, /*bRecursive*/true, bOnlyIncludeOnDiskAssets)
6085           Перебор — for (const FAssetData& ExternalObjectAsset : ExternalObjectAssets)
6088             Вызывает AllDependencies.Add(ExternalObjectAsset.PackageName)
6089             Вызывает RecursiveGetDependencies(ExternalObjectAsset.PackageName, AllDependencies, OutExternalObjectsPaths, ExcludedDependencies, ShouldExcludeFromDependenciesSearch)
```

<a id="sym-934064"></a>

## UAssetToolsImpl::RecursiveGetDependenciesAdvanced

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6098 · function

```
void UAssetToolsImpl::RecursiveGetDependenciesAdvanced(const FName & PackageName,FAdvancedCopyParams & CopyParams,TArray<FName> & AllDependencies,TMap<FName,FName> & DependencyMap,const FARCompiledFilter & CompiledExclusionFilter,TArray<FAssetData> & OptionalAssetData) const
```

AST · строки 6098–6154

```
6100 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
6101 Объявляет — TArray<FName> Dependencies;
6102 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
6104 Если (OptionalAssetData.Num() > 0)
6106   Вызывает AssetRegistryModule.Get().GetDependencies(PackageName, Dependencies)
6107   Перебор — for (const FName& Dep : Dependencies)
6109     Если (!AllDependencies.Contains(Dep) && FPackageName::IsValidLongPackageName(Dep.ToString(), false))
6111       Объявляет — TArray<FAssetData> DependencyAssetData;
6112       Вызывает AssetRegistry.GetAssetsByPackageName(Dep, DependencyAssetData, true)
6113       Вызывает AssetRegistry.UseFilterToExcludeAssets(DependencyAssetData, CompiledExclusionFilter)
6114       Если (DependencyAssetData.Num() > 0)
6116         Вызывает AllDependencies.Add(Dep)
6117         Вызывает DependencyMap.Add(Dep, PackageName)
6118         Вызывает RecursiveGetDependenciesAdvanced(Dep, CopyParams, AllDependencies, DependencyMap, CompiledExclusionFilter, DependencyAssetData)
6123 Иначе
6125   Объявляет — TArray<FAssetData> PathAssetData;
6127   Если (AssetRegistry.HasAssets(PackageName) && AssetRegistry.GetAssetsByPath(PackageName, PathAssetData))
6130     Вызывает AssetRegistry.UseFilterToExcludeAssets(PathAssetData, CompiledExclusionFilter)
6131     Перебор — for(const FAssetData& Asset : PathAssetData)
6133       Вызывает AllDependencies.Add(*Asset.GetPackage()->GetName())
6135       Если (CopyParams.bShouldCheckForDependencies)
6137         Вызывает RecursiveGetDependenciesAdvanced(FName(*Asset.GetPackage()->GetName()), CopyParams, AllDependencies, DependencyMap, CompiledExclusionFilter, PathAssetData)
6144   Объявляет — TArray<FString> SubPaths;
6145   Вызывает AssetRegistry.GetSubPaths(PackageName.ToString(), SubPaths, false)
6146   Перебор — for (const FString& SubPath : SubPaths)
6148     Объявляет — TArray<FAssetData> EmptyArray;
6149     Вызывает RecursiveGetDependenciesAdvanced(FName(*SubPath), CopyParams, AllDependencies, DependencyMap, CompiledExclusionFilter, EmptyArray)
```

<a id="sym-934065"></a>

## UAssetToolsImpl::FixupReferencers

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6156 · function

```
void UAssetToolsImpl::FixupReferencers(const TArray<UObjectRedirector * > & Objects,bool bCheckoutDialogPrompt,ERedirectFixupMode FixupMode) const
```

Передаёт управление AssetFixUpRedirectors->FixupReferencers с аргументами Objects, bCheckoutDialogPrompt, FixupMode. Сам вызов записан как отдельная инструкция.

AST · строки 6156–6159

```
6158 Вызывает AssetFixUpRedirectors->FixupReferencers(Objects, bCheckoutDialogPrompt, FixupMode)
```

<a id="sym-934066"></a>

## UAssetToolsImpl::IsFixupReferencersInProgress

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6161 · function

```
bool UAssetToolsImpl::IsFixupReferencersInProgress() const
```

Возвращает результат AssetFixUpRedirectors->IsFixupReferencersInProgress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6161–6164

```
6163 Возвращает AssetFixUpRedirectors->IsFixupReferencersInProgress()
```

<a id="sym-934067"></a>

## UAssetToolsImpl::OpenEditorForAssets

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6166 · function

```
void UAssetToolsImpl::OpenEditorForAssets(const TArray<UObject * > & Assets)
```

AST · строки 6166–6171

```
6168 Ветка препроцессора — #if WITH_EDITOR
6169   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(Assets)
```

<a id="sym-934068"></a>

## UAssetToolsImpl::ConvertVirtualTextures

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6173 · function

```
void UAssetToolsImpl::ConvertVirtualTextures(const TArray<UTexture2D * > & Textures,bool bConvertBackToNonVirtual,const TArray<UMaterial * > * RelatedMaterials) const
```

AST · строки 6173–6177

```
6175 Объявляет — IVirtualTexturingEditorModule* Module = FModuleManager::Get().GetModulePtr<IVirtualTexturingEditorModule>("VirtualTexturingEditor");
6176 Вызывает Module->ConvertVirtualTextures(Textures, bConvertBackToNonVirtual, RelatedMaterials)
```

<a id="sym-934069"></a>

## UAssetToolsImpl::BeginAdvancedCopyPackages

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6179 · function

```
void UAssetToolsImpl::BeginAdvancedCopyPackages(const TArray<FName> & InputNamesToCopy,const FString & TargetPath) const
```

AST · строки 6179–6182

```
6181 Вызывает BeginAdvancedCopyPackages(InputNamesToCopy, TargetPath, FAdvancedCopyCompletedEvent())
```

<a id="sym-934070"></a>

## UAssetToolsImpl::BeginAdvancedCopyPackages

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6184 · function

```
void UAssetToolsImpl::BeginAdvancedCopyPackages(const TArray<FName> & InputNamesToCopy,const FString & TargetPath,const FAdvancedCopyCompletedEvent & OnCopyComplete) const
```

AST · строки 6184–6206

```
6187 Объявляет — const bool bPromptUserToSave = true;
6188 Объявляет — const bool bSaveMapPackages = true;
6189 Объявляет — const bool bSaveContentPackages = true;
6190 Если (FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages))
6192   Объявляет — IAssetRegistry& AssetRegistry = FAssetRegistryModule::GetRegistry();
6193   Если (AssetRegistry.IsLoadingAssets())
6196     Вызывает SDiscoveringAssetsDialog::OpenDiscoveringAssetsDialog( SDiscoveringAssetsDialog::FOnAssetsDiscovered::CreateUObject(this, &UAssetToolsImpl::PerformAdvancedCopyPackages, InputNamesToCopy, TargetPath, OnCopyComplete) )
6200   Иначе
6203     Вызывает PerformAdvancedCopyPackages(InputNamesToCopy, TargetPath, OnCopyComplete)
```

<a id="sym-934071"></a>

## UAssetToolsImpl::ExpandAssetsAndFoldersToJustAssets

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6208 · function

```
TArray<FName> UAssetToolsImpl::ExpandAssetsAndFoldersToJustAssets(TArray<FName> SelectedAssetAndFolderNames) const
```

AST · строки 6208–6241

```
6210 Объявляет — IAssetRegistry& AssetRegistry = FAssetRegistryModule::GetRegistry();
6212 Объявляет — TSet<FName> ExpandedAssets;
6213 Цикл — for (auto NameIt = SelectedAssetAndFolderNames.CreateIterator(); NameIt; ++NameIt)
6215   Объявляет — FName OriginalName = *NameIt;
6216   Объявляет — const FString& OriginalNameString = OriginalName.ToString();
6217   Если (!FPackageName::DoesPackageExist(OriginalNameString))
6219     Объявляет — TArray<FAssetData> AssetsInFolder;
6220     Вызывает AssetRegistry.GetAssetsByPath(OriginalName, AssetsInFolder, true, false)
6221     Перебор — for (const FAssetData& Asset : AssetsInFolder)
6223       Вызывает ExpandedAssets.Add(Asset.PackageName)
6226     Вызывает NameIt.RemoveCurrent()
6228   Иначе
6230     Вызывает ExpandedAssets.Add(OriginalName)
6234 Объявляет — TArray<FName> ExpandedAssetArray;
6235 Перебор — for (FName ExpandedAsset : ExpandedAssets)
6237   Вызывает ExpandedAssetArray.Add(ExpandedAsset)
6240 Возвращает ExpandedAssetArray
```

<a id="sym-934072"></a>

## UAssetToolsImpl::PerformAdvancedCopyPackages

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6243 · function

```
void UAssetToolsImpl::PerformAdvancedCopyPackages(TArray<FName> SelectedAssetAndFolderNames,FString TargetPath,FAdvancedCopyCompletedEvent OnCopyComplete) const
```

AST · строки 6243–6305

```
6245 Вызывает TargetPath.RemoveFromEnd(TEXT("/"))
6248 Объявляет — FAdvancedCopyParams CopyParams = FAdvancedCopyParams(SelectedAssetAndFolderNames, TargetPath);
6249 Записывает в CopyParams.bShouldCheckForDependencies значение true
6250 Записывает в CopyParams.OnCopyComplete значение OnCopyComplete
6253 Если (!CanShowDialogs())
6255   Записывает в CopyParams.bShouldSuppressUI значение true
6258 Цикл — for (auto NameIt = SelectedAssetAndFolderNames.CreateConstIterator(); NameIt; ++NameIt)
6260   Объявляет — UAdvancedCopyCustomization* CopyCustomization = nullptr;
6262   Объявляет — const UAssetToolsSettings* Settings = GetDefault<UAssetToolsSettings>();
6263   Объявляет — FName OriginalName = *NameIt;
6264   Объявляет — const FString& OriginalNameString = OriginalName.ToString();
6265   Объявляет — FString SrcFilename;
6266   Объявляет — UObject* ExistingObject = nullptr;
6268   Если (FPackageName::DoesPackageExist(OriginalNameString, &SrcFilename))
6270     Объявляет — UPackage* Pkg = LoadPackage(nullptr, *OriginalNameString, LOAD_None);
6271     Если (Pkg)
6273       Объявляет — FString Name = ObjectTools::SanitizeObjectName(FPaths::GetBaseFilename(SrcFilename));
6274       Записывает в ExistingObject значение StaticFindObject(UObject::StaticClass(), Pkg, *Name)
6278   Если (ExistingObject)
6281     Перебор — for (const FAdvancedCopyMap& Customization : Settings->AdvancedCopyCustomizations)
6283       Если (Customization.ClassToCopy.GetAssetPathString() == ExistingObject->GetClass()->GetPathName())
6285         Объявляет — UClass* CustomizationClass = Customization.AdvancedCopyCustomization.TryLoadClass<UAdvancedCopyCustomization>();
6286         Если (CustomizationClass)
6288           Записывает в CopyCustomization значение CustomizationClass->GetDefaultObject<UAdvancedCopyCustomization>()
6296   Если (CopyCustomization == nullptr)
6298     Записывает в CopyCustomization значение UAdvancedCopyCustomization::StaticClass()->GetDefaultObject<UAdvancedCopyCustomization>()
6301   Вызывает CopyParams.AddCustomization(CopyCustomization)
6304 Вызывает InitAdvancedCopyFromCopyParams(CopyParams)
```

<a id="sym-934073"></a>

## UAssetToolsImpl::InitAdvancedCopyFromCopyParams

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6308 · function

```
void UAssetToolsImpl::InitAdvancedCopyFromCopyParams(FAdvancedCopyParams CopyParams) const
```

AST · строки 6308–6362

```
6310 Объявляет — TArray<TMap<FName, FName>> CompleteDependencyMap;
6311 Объявляет — TArray<TMap<FString, FString>> CompleteDestinationMap;
6313 Объявляет — TArray<FName> SelectedPackageNames = CopyParams.GetSelectedPackageOrFolderNames();
6315 Объявляет — FScopedSlowTask SlowTask(static_cast<float>(SelectedPackageNames.Num()), LOCTEXT("AdvancedCopyPrepareSlowTask", "Preparing Files for Advanced Copy"));
6316 Вызывает SlowTask.MakeDialog()
6318 Объявляет — TArray<UAdvancedCopyCustomization*> CustomizationsToUse = CopyParams.GetCustomizationsToUse();
6320 Цикл — for (int32 CustomizationIndex = 0; CustomizationIndex < CustomizationsToUse.Num(); CustomizationIndex++)
6322   Объявляет — FName Package = SelectedPackageNames[CustomizationIndex];
6323   Вызывает SlowTask.EnterProgressFrame(1, FText::Format(LOCTEXT("AdvancedCopy_PreparingDependencies", "Preparing dependencies for {0}"), FText::FromString(Package.ToString())))
6325   Объявляет — UAdvancedCopyCustomization* CopyCustomization = CustomizationsToUse[CustomizationIndex];
6326   Вызывает CopyCustomization->SetPackageThatInitiatedCopy(Package.ToString())
6328   Вызывает CopyCustomization->EditCopyParams(CopyParams)
6329   Объявляет — TMap<FName, FName> DependencyMap = TMap<FName, FName>();
6330   Объявляет — TArray<FName> PackageNamesToCopy;
6333   Вызывает GetAllAdvancedCopySources(Package, CopyParams, PackageNamesToCopy, DependencyMap, CopyCustomization)
6336   Вызывает CopyCustomization->ApplyAdditionalFiltering(PackageNamesToCopy)
6338   Объявляет — TMap<FString, FString> DestinationMap = TMap<FString, FString>();
6339   Вызывает GenerateAdvancedCopyDestinations(CopyParams, PackageNamesToCopy, CopyCustomization, DestinationMap)
6340   Вызывает CopyCustomization->TransformDestinationPaths(DestinationMap)
6341   Вызывает CompleteDestinationMap.Add(DestinationMap)
6342   Вызывает CompleteDependencyMap.Add(DependencyMap)
6346 Если (CompleteDestinationMap.Num() == 0)
6348   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("AdvancedCopyPackages_NoFilesToMove", "No files were found to move"))
6349   Завершает вызов без значения
6353 Если (CopyParams.bShouldSuppressUI)
6355   Вызывает AdvancedCopyPackages_ReportConfirmed(CopyParams, CompleteDestinationMap)
6357 Иначе
6359   Объявляет — SAdvancedCopyReportDialog::FOnReportConfirmed OnReportConfirmed = SAdvancedCopyReportDialog::FOnReportConfirmed::CreateUObject(this, &UAssetToolsImpl::AdvancedCopyPackages_ReportConfirmed);
6360   Вызывает SAdvancedCopyReportDialog::OpenPackageReportDialog(CopyParams, CopyParams.GetDropLocationForAdvancedCopy(), CompleteDestinationMap, CompleteDependencyMap, OnReportConfirmed)
```

<a id="sym-934074"></a>

## UAssetToolsImpl::AdvancedCopyPackages_ReportConfirmed

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6364 · function

```
void UAssetToolsImpl::AdvancedCopyPackages_ReportConfirmed(const FAdvancedCopyParams & CopyParams,const TArray<TMap<FString,FString>> & DestinationMap) const
```

AST · строки 6364–6378

```
6366 Объявляет — TArray<UAdvancedCopyCustomization*> CustomizationsToUse = CopyParams.GetCustomizationsToUse();
6367 Цикл — for (int32 CustomizationIndex = 0; CustomizationIndex < CustomizationsToUse.Num(); CustomizationIndex++)
6369   Если (!CustomizationsToUse[CustomizationIndex]->CustomCopyValidate(DestinationMap[CustomizationIndex]))
6371     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("AdvancedCopy_FailedCustomValidate", "Advanced Copy failed because the validation rules set in {0} failed."), FText::FromString(CustomizationsToUse[CustomizationIndex]->GetName())))
6374     Завершает вызов без значения
6377 Вызывает AdvancedCopyPackages(CopyParams, DestinationMap)
```

<a id="sym-934075"></a>

## UAssetToolsImpl::IsAssetClassSupported

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6380 · function

```
bool UAssetToolsImpl::IsAssetClassSupported(const UClass * AssetClass) const
```

AST · строки 6380–6399

```
6382 Объявляет — TWeakPtr<IAssetTypeActions> AssetTypeActions = GetAssetTypeActionsForClass(AssetClass);
6383 Если (AssetTypeActions.IsValid())
6385   Объявляет — const TSharedRef<FPathPermissionList>& CreateAssetPermissionList = GetAssetClassPathPermissionList(EAssetClassAction::CreateAsset);
6386   Если (CreateAssetPermissionList->HasFiltering())
6390     Объявляет — FNameBuilder AssetClassPath;
6391     Вызывает AssetClass->GetClassPathName().AppendString(AssetClassPath)
6392     Возвращает CreateAssetPermissionList->PassesFilter(AssetClassPath.ToView())
6395   Возвращает true
6398 Возвращает false
```

<a id="sym-934076"></a>

## UAssetToolsImpl::GetNewAssetFactories

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6401 · function

```
TArray<UFactory * > UAssetToolsImpl::GetNewAssetFactories() const
```

AST · строки 6401–6449

```
6403 Объявляет — TArray<UFactory*> Factories;
6405 Цикл — for (TObjectIterator<UClass> It; It; ++It)
6407   Объявляет — UClass* Class = *It;
6408   Если (!Class->IsChildOf(UFactory::StaticClass()) || Class->HasAnyClassFlags(CLASS_Abstract) || Class->HasAnyClassFlags(CLASS_Deprecated))
6410     Переходит к следующей итерации — continue;
6413   Объявляет — UFactory* Factory = Class->GetDefaultObject<UFactory>();
6414   Если (!Factory->ShouldShowInNewMenu() || !ensure(!Factory->GetDisplayName().IsEmpty()) || !IsAssetClassSupported(Factory->GetSupportedClass()))
6416     Переходит к следующей итерации — continue;
6421   Если (UBlueprintFactory* BPFactory = Cast<UBlueprintFactory>(Factory))
6424     Если (AllowedBlueprintTypes.Num() > 0 && !AllowedBlueprintTypes.Contains(BPFactory->BlueprintType))
6426       Переходит к следующей итерации — continue;
6430     Если (UClass* BPParentClass = Cast<UClass>(BPFactory->ParentClass))
6432       Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
6433       Если (const TSharedPtr<IClassViewerFilter>& GlobalClassFilter = ClassViewerModule.GetGlobalClassViewerFilter())
6435         Объявляет — TSharedRef<FClassViewerFilterFuncs> ClassFilterFuncs = ClassViewerModule.CreateFilterFuncs();
6436         Объявляет — FClassViewerInitializationOptions ClassViewerOptions = {};
6437         Если (!GlobalClassFilter->IsClassAllowed(ClassViewerOptions, BPParentClass, ClassFilterFuncs))
6439           Переходит к следующей итерации — continue;
6445   Вызывает Factories.Add(Factory)
6448 Возвращает MoveTemp(Factories)
```

<a id="sym-934077"></a>

## UAssetToolsImpl::GetAssetClassPathPermissionList

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6451 · function

```
const TSharedRef<FPathPermissionList> & UAssetToolsImpl::GetAssetClassPathPermissionList(EAssetClassAction AssetClassAction) const
```

Границы Ctags · строки 6451–6460

```
6453 Если (AssetClassAction < EAssetClassAction::AllAssetActions)
6455   Возвращает AssetClassPermissionList[(int32)AssetClassAction]
6458 Объявляет — static TSharedRef<FPathPermissionList> Empty = MakeShared<FPathPermissionList>();
6459 Возвращает Empty
```

<a id="sym-934078"></a>

## UAssetToolsImpl::GetImportExtensionPermissionList

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6462 · function

```
const TSharedRef<FNamePermissionList> & UAssetToolsImpl::GetImportExtensionPermissionList() const
```

Границы Ctags · строки 6462–6465

```
6464 Возвращает ImportExtensionPermissionList
```

<a id="sym-934079"></a>

## UAssetToolsImpl::IsImportExtensionAllowed

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6467 · function

```
bool UAssetToolsImpl::IsImportExtensionAllowed(const FStringView & Extension) const
```

AST · строки 6467–6472

```
6470 Объявляет — FName NameExtension(Extension);
6471 Возвращает ImportExtensionPermissionList->PassesFilter(NameExtension)
```

<a id="sym-934080"></a>

## UAssetToolsImpl::GetAllowedBlueprintTypes

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6474 · function

```
TSet<EBlueprintType> & UAssetToolsImpl::GetAllowedBlueprintTypes()
```

Границы Ctags · строки 6474–6477

```
6476 Возвращает AllowedBlueprintTypes
```

<a id="sym-934081"></a>

## UAssetToolsImpl::AddSubContentDenyList

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6479 · function

```
void UAssetToolsImpl::AddSubContentDenyList(const FString & InMount)
```

AST · строки 6479–6485

```
6481 Перебор — for (const FString& SubContentPath : SubContentDenyListPaths)
6483   Вызывает FolderPermissionList->AddDenyListItem("AssetToolsConfigFile", InMount / SubContentPath)
```

<a id="sym-934082"></a>

## UAssetToolsImpl::OnContentPathMounted

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6487 · function

```
void UAssetToolsImpl::OnContentPathMounted(const FString & InAssetPath,const FString & FileSystemPath)
```

Передаёт управление AddSubContentDenyList с аргументами InAssetPath. Сам вызов записан как отдельная инструкция.

AST · строки 6487–6490

```
6489 Вызывает AddSubContentDenyList(InAssetPath)
```

<a id="sym-934083"></a>

## UAssetToolsImpl::ImportAssetsWithDialogImplementation

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6492 · function

```
TArray<UObject * > UAssetToolsImpl::ImportAssetsWithDialogImplementation(const FString & DestinationPath,bool bAllowAsyncImport)
```

AST · строки 6492–6573

```
6494 Если (!GetWritableFolderPermissionList()->PassesStartsWithFilter(DestinationPath))
6496   Вызывает NotifyBlockedByWritableFolderFilter()
6497   Возвращает TArray<UObject*>()
6500 Объявляет — TArray<UObject*> ReturnObjects;
6501 Объявляет — FString FileTypes, AllExtensions;
6502 Объявляет — TArray<UFactory*> Factories;
6505 Цикл — for (TObjectIterator<UClass> It; It; ++It)
6507   Объявляет — UClass* CurrentClass = (*It);
6509   Если (CurrentClass->IsChildOf(UFactory::StaticClass()) && !(CurrentClass->HasAnyClassFlags(CLASS_Abstract)))
6511     Объявляет — UFactory* Factory = Cast<UFactory>(CurrentClass->GetDefaultObject());
6512     Если (Factory->bEditorImport)
6514       Вызывает Factories.Add(Factory)
6519 Объявляет — TMultiMap<uint32, UFactory*> FilterIndexToFactory;
6521 Вызывает ObjectTools::GenerateFactoryFileExtensions(Factories, FileTypes, AllExtensions, FilterIndexToFactory)
6523 Если (UInterchangeManager::IsInterchangeImportEnabled())
6525   Объявляет — TArray<FString> InterchangeFileExtensions = UInterchangeManager::GetInterchangeManager().GetSupportedFormats(EInterchangeTranslatorType::Assets);
6526   Вызывает ObjectTools::AppendFormatsFileExtensions(InterchangeFileExtensions, FileTypes, AllExtensions, FilterIndexToFactory)
6529 Записывает в FileTypes значение FString::Printf(TEXT("All Files (%s)|%s|%s"), *AllExtensions, *AllExtensions, *FileTypes)
6532 Объявляет — TArray<FString> OpenFilenames;
6533 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
6534 Объявляет — bool bOpened = false;
6535 Объявляет — int32 FilterIndex = -1;
6537 Если (DesktopPlatform)
6539   Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
6541   Записывает в bOpened значение DesktopPlatform->OpenFileDialog( ParentWindowWindowHandle, LOCTEXT("ImportDialogTitle", "Import").ToString(), FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_IMPORT), TEXT(""), FileTypes, EFileDialogFlags::Multiple, OpenFilenames, FilterIndex )
6553 Если (bOpened)
6555   Если (OpenFilenames.Num() > 0)
6557     Объявляет — UFactory* ChosenFactory = nullptr;
6559     Если (!UInterchangeManager::IsInterchangeImportEnabled() && FilterIndex > 0)
6561       Записывает в ChosenFactory значение *FilterIndexToFactory.Find(FilterIndex)
6565     Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_IMPORT, OpenFilenames[0])
6566     Объявляет — const bool bSyncToBrowser = false;
6567     Объявляет — TArray<TPair<FString, FString>>* FilesAndDestination = nullptr;
6568     Записывает в ReturnObjects значение ImportAssets(OpenFilenames, DestinationPath, ChosenFactory, bSyncToBrowser, FilesAndDestination, bAllowAsyncImport)
6572 Возвращает ReturnObjects
```

<a id="sym-934084"></a>

## UAssetToolsImpl::GetFolderPermissionList

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6575 · function

```
TSharedRef<FPathPermissionList> & UAssetToolsImpl::GetFolderPermissionList()
```

Границы Ctags · строки 6575–6578

```
6577 Возвращает FolderPermissionList
```

<a id="sym-934085"></a>

## UAssetToolsImpl::GetWritableFolderPermissionList

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6580 · function

```
TSharedRef<FPathPermissionList> & UAssetToolsImpl::GetWritableFolderPermissionList()
```

Границы Ctags · строки 6580–6583

```
6582 Возвращает WritableFolderPermissionList
```

<a id="sym-934086"></a>

## UAssetToolsImpl::IsAssetVisible

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6585 · function

```
bool UAssetToolsImpl::IsAssetVisible(const FAssetData & AssetData,bool bCheckAliases) const
```

AST · строки 6585–6620

```
6588 Если (!GetAssetClassPathPermissionList(EAssetClassAction::ViewAsset)->PassesFilter(AssetData.AssetClassPath.ToString()))
6590   Возвращает false
6594 Если (FolderPermissionList->PassesStartsWithFilter(AssetData.PackagePath))
6596   Возвращает true
6600 Если (bCheckAliases)
6602   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
6603   Объявляет — const TArray<FString> Aliases = ContentBrowserModule.Get().GetAliasesForPath(AssetData.ToSoftObjectPath());
6604   Перебор — for (const FString& Alias : Aliases)
6606     Объявляет — FStringView AliasPackagePath(Alias);
6607     Объявляет — int32 LastSlashIndex = INDEX_NONE;
6608     Если (AliasPackagePath.FindLastChar(TEXT('/'), LastSlashIndex))
6610       Вызывает AliasPackagePath.LeftInline(LastSlashIndex)
6611       Если (FolderPermissionList->PassesStartsWithFilter(AliasPackagePath))
6613         Возвращает true
6619 Возвращает false
```

<a id="sym-934087"></a>

## UAssetToolsImpl::IsAssetReadOnly

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6622 · function

```
bool UAssetToolsImpl::IsAssetReadOnly(const FAssetData & AssetData) const
```

AST · строки 6622–6637

```
6625 Если (AssetData.HasAnyPackageFlags(PKG_Cooked | PKG_FilterEditorOnly))
6627   Возвращает true
6631 Если (!WritableFolderPermissionList->PassesStartsWithFilter(AssetData.PackagePath))
6633   Возвращает true
6636 Возвращает false
```

<a id="sym-934088"></a>

## UAssetToolsImpl::FindAssetByVersePath

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6639 · function

```
FAssetData UAssetToolsImpl::FindAssetByVersePath(const UE::Core::FVersePath & VersePath,bool bIncludeOnlyOnDiskAssets,bool bSkipARFilteredAssets) const
```

AST · строки 6639–6799

```
6641 Если (!VersePath.IsValid())
6643   Возвращает {}
6646 Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
6648 Объявляет — UE::AssetRegistry::EEnumerateAssetsFlags EnumerateAssetsFlags = (bIncludeOnlyOnDiskAssets ? UE::AssetRegistry::EEnumerateAssetsFlags::None : UE::AssetRegistry::EEnumerateAssetsFlags::OnlyOnDiskAssets) | (bSkipARFilteredAssets ? UE::AssetRegistry::EEnumerateAssetsFlags::None : UE::AssetRegistry::EEnumerateAssetsFlags::AllowUnfilteredArAssets);
6652 Объявляет — FAssetData AssetData;
6654 Вызывает IPluginManager::Get().EnumerateVersePathMountPoints(VersePath, [&VersePath, bIncludeOnlyOnDiskAssets, bSkipARFilteredAssets, &AssetRegistry, EnumerateAssetsFlags, &AssetData](FStringView MountedAssetPath, FStringView LeafPath) { auto GetAssetByObjectPath = [bIncludeOnlyOnDiskAssets, bSkipARFilteredAssets, &AssetRegistry](const FStringView& PackageName, const FStringView& AssetName) -> FAssetData { if (PackageName.Len() >= NAME_SIZE || AssetName.Len() >= NAME_SIZE) { return {}; } // If we can't find the package name, it must not exist, no need to pollute with random clipboard strings.
			FName PackageFName(PackageName, FNAME_Find);
			if (PackageFName.IsNone())
			{
				return {};
			}

			// If we can't find the asset name, it must not exist, no need to pollute with random clipboard strings. FName AssetFName(AssetName, FNAME_Find); if (AssetFName.IsNone()) { return {}; } return AssetRegistry.GetAssetByObjectPath( FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath(PackageFName, AssetFName)), bIncludeOnlyOnDiskAssets, bSkipARFilteredAssets); }; // The last part of the leaf path should be the top level object name. FStringView RelativePath; FStringView AssetName; int32 LastSlashIndex = INDEX_NONE; if (LeafPath.FindLastChar(TEXT('/'), LastSlashIndex)) { RelativePath = FStringView(LeafPath).Left(LastSlashIndex + 1); AssetName = FStringView(LeafPath).Mid(LastSlashIndex + 1); } else { AssetName = LeafPath; } if (AssetName.IsEmpty()) { // Can't resolve an empty name, keep checking each plug-in.
			return true;
		}

		{
			// Typically, the short package name and top level object name match, so check that first.
			FNameBuilder PackageNameBuilder;
			PackageNameBuilder.Append(MountedAssetPath);
			PackageNameBuilder.Append(RelativePath);
			PackageNameBuilder.Append(AssetName);

			FNameBuilder AssetNameBuilder;
			AssetNameBuilder.Append(AssetName);

			AssetData = GetAssetByObjectPath(PackageNameBuilder, AssetNameBuilder);
			if (AssetData.IsValid())
			{
				// Found a match, stop checking subsequent plug-ins.
				return false;
			}

			// It could be that we have a cooked package that only contains compiled blueprints, so check that next.
			AssetNameBuilder.Append(TEXT("_C"));

			AssetData = GetAssetByObjectPath(PackageNameBuilder, AssetNameBuilder);
			if (AssetData.IsValid())
			{
				// If it is a compiled blueprint, GetVersePath will return a Verse path without the _C.
				if (VersePath == AssetData.GetVersePath())
				{
					// Found a match, stop checking subsequent plug-ins.
					return false;
				}

				AssetData = {};
			}
		}

		// Since we don't know the short package name, and the Verse path could point to a top level object whose name doesn't
		// match the short package name, we need to scan the package path for other possible assets.
		{
			FNameBuilder PackagePathBuilder;
			PackagePathBuilder.Append(MountedAssetPath);
			PackagePathBuilder.Append(RelativePath);

			// Remove trailing '/'.
			PackagePathBuilder.RemoveSuffix(1);

			if (PackagePathBuilder.Len() < NAME_SIZE)
			{
				// If we can't find the package path, it must not exist in the path tree, no need to pollute with random clipboard strings. FName PackagePath(PackagePathBuilder.ToView(), FNAME_Find); if (!PackagePath.IsNone()) { FARFilter ARFilter; ARFilter.bIncludeOnlyOnDiskAssets = bIncludeOnlyOnDiskAssets; ARFilter.PackagePaths.Add(PackagePath); AssetRegistry.EnumerateAssets(ARFilter, [VerseClassPath = UVerseClass::StaticClass()->GetClassPathName(), &VersePath, &AssetData](const FAssetData& PossibleAssetData) { // We will check Verse classes later on. if (VerseClassPath != PossibleAssetData.AssetClassPath && VersePath == PossibleAssetData.GetVersePath()) { AssetData = PossibleAssetData; } return !AssetData.IsValid(); }, EnumerateAssetsFlags); // Check if EnumerateAssets found a match. if (AssetData.IsValid()) { // Found a match, stop checking subsequent plug-ins. return false; } } } } // Keep checking each plug-in. return true; })
6780 Если (!AssetData.IsValid())
6784   Объявляет — FARFilter ARFilter;
6785   Записывает в ARFilter.bIncludeOnlyOnDiskAssets значение bIncludeOnlyOnDiskAssets
6786   Вызывает ARFilter.ClassPaths.Add(UVerseClass::StaticClass()->GetClassPathName())
6788   Вызывает AssetRegistry.EnumerateAssets(ARFilter, [&VersePath, &AssetData](const FAssetData& PossibleAssetData) { if (VersePath == PossibleAssetData.GetVersePath()) { AssetData = PossibleAssetData; } return !AssetData.IsValid(); }, EnumerateAssetsFlags)
6798 Возвращает AssetData
```

<a id="sym-934089"></a>

## UAssetToolsImpl::FindAssetByVersePath::__anon9606a7661702

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6655 · function

```
UAssetToolsImpl::FindAssetByVersePath::__anon9606a7661702(FStringView MountedAssetPath, FStringView LeafPath)
```

Лямбда AST · строки 6655–6777

```
6654 Захват лямбды — [&VersePath, bIncludeOnlyOnDiskAssets, bSkipARFilteredAssets, &AssetRegistry, EnumerateAssetsFlags, &AssetData]
6656 Объявляет — auto GetAssetByObjectPath = [bIncludeOnlyOnDiskAssets, bSkipARFilteredAssets, &AssetRegistry](const FStringView& PackageName, const FStringView& AssetName) -> FAssetData { if (PackageName.Len() >= NAME_SIZE || AssetName.Len() >= NAME_SIZE) { return {}; } // If we can't find the package name, it must not exist, no need to pollute with random clipboard strings.
			FName PackageFName(PackageName, FNAME_Find);
			if (PackageFName.IsNone())
			{
				return {};
			}

			// If we can't find the asset name, it must not exist, no need to pollute with random clipboard strings. FName AssetFName(AssetName, FNAME_Find); if (AssetFName.IsNone()) { return {}; } return AssetRegistry.GetAssetByObjectPath( FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath(PackageFName, AssetFName)), bIncludeOnlyOnDiskAssets, bSkipARFilteredAssets); };
6682 Объявляет — FStringView RelativePath;
6683 Объявляет — FStringView AssetName;
6684 Объявляет — int32 LastSlashIndex = INDEX_NONE;
6685 Если (LeafPath.FindLastChar(TEXT('/'), LastSlashIndex))
6687   Записывает в RelativePath значение FStringView(LeafPath).Left(LastSlashIndex + 1)
6688   Записывает в AssetName значение FStringView(LeafPath).Mid(LastSlashIndex + 1)
6690 Иначе
6692   Записывает в AssetName значение LeafPath
6695 Если (AssetName.IsEmpty())
6698   Возвращает true
6703 Объявляет — FNameBuilder PackageNameBuilder;
6704 Вызывает PackageNameBuilder.Append(MountedAssetPath)
6705 Вызывает PackageNameBuilder.Append(RelativePath)
6706 Вызывает PackageNameBuilder.Append(AssetName)
6708 Объявляет — FNameBuilder AssetNameBuilder;
6709 Вызывает AssetNameBuilder.Append(AssetName)
6711 Записывает в AssetData значение GetAssetByObjectPath(PackageNameBuilder, AssetNameBuilder)
6712 Если (AssetData.IsValid())
6715   Возвращает false
6719 Вызывает AssetNameBuilder.Append(TEXT("_C"))
6721 Записывает в AssetData значение GetAssetByObjectPath(PackageNameBuilder, AssetNameBuilder)
6722 Если (AssetData.IsValid())
6725   Если (VersePath == AssetData.GetVersePath())
6728     Возвращает false
6731   Записывает в AssetData значение {}
6738 Объявляет — FNameBuilder PackagePathBuilder;
6739 Вызывает PackagePathBuilder.Append(MountedAssetPath)
6740 Вызывает PackagePathBuilder.Append(RelativePath)
6743 Вызывает PackagePathBuilder.RemoveSuffix(1)
6745 Если (PackagePathBuilder.Len() < NAME_SIZE)
6748   Объявляет — FName PackagePath(PackagePathBuilder.ToView(), FNAME_Find);
6749   Если (!PackagePath.IsNone())
6751     Объявляет — FARFilter ARFilter;
6752     Записывает в ARFilter.bIncludeOnlyOnDiskAssets значение bIncludeOnlyOnDiskAssets
6753     Вызывает ARFilter.PackagePaths.Add(PackagePath)
6755     Вызывает AssetRegistry.EnumerateAssets(ARFilter, [VerseClassPath = UVerseClass::StaticClass()->GetClassPathName(), &VersePath, &AssetData](const FAssetData& PossibleAssetData) { // We will check Verse classes later on. if (VerseClassPath != PossibleAssetData.AssetClassPath && VersePath == PossibleAssetData.GetVersePath()) { AssetData = PossibleAssetData; } return !AssetData.IsValid(); }, EnumerateAssetsFlags)
6766     Если (AssetData.IsValid())
6769       Возвращает false
6776 Возвращает true
```

<a id="sym-934090"></a>

## UAssetToolsImpl::FindAssetByVersePath::__anon9606a7661702::__anon9606a7661802

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6657 · function

```
FAssetData UAssetToolsImpl::FindAssetByVersePath::__anon9606a7661702::__anon9606a7661802(const FStringView& PackageName, const FStringView& AssetName)
```

Лямбда AST · строки 6657–6679

```
6656 Захват лямбды — [bIncludeOnlyOnDiskAssets, bSkipARFilteredAssets, &AssetRegistry]
6658 Если (PackageName.Len() >= NAME_SIZE || AssetName.Len() >= NAME_SIZE)
6660   Возвращает {}
6664 Объявляет — FName PackageFName(PackageName, FNAME_Find);
6665 Если (PackageFName.IsNone())
6667   Возвращает {}
6671 Объявляет — FName AssetFName(AssetName, FNAME_Find);
6672 Если (AssetFName.IsNone())
6674   Возвращает {}
6677 Возвращает AssetRegistry.GetAssetByObjectPath( FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath(PackageFName, AssetFName)), bIncludeOnlyOnDiskAssets, bSkipARFilteredAssets)
```

<a id="sym-934091"></a>

## UAssetToolsImpl::FindAssetByVersePath::__anon9606a7661702::__anon9606a7661902

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6756 · function

```
UAssetToolsImpl::FindAssetByVersePath::__anon9606a7661702::__anon9606a7661902(const FAssetData& PossibleAssetData)
```

Лямбда AST · строки 6756–6763

```
6755 Захват лямбды — [VerseClassPath = UVerseClass::StaticClass()->GetClassPathName(), &VersePath, &AssetData]
6758 Если (VerseClassPath != PossibleAssetData.AssetClassPath && VersePath == PossibleAssetData.GetVersePath())
6760   Записывает в AssetData значение PossibleAssetData
6762 Возвращает !AssetData.IsValid()
```

<a id="sym-934092"></a>

## UAssetToolsImpl::FindAssetByVersePath::__anon9606a7661a02

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6789 · function

```
UAssetToolsImpl::FindAssetByVersePath::__anon9606a7661a02(const FAssetData& PossibleAssetData)
```

Лямбда AST · строки 6789–6795

```
6788 Захват лямбды — [&VersePath, &AssetData]
6790 Если (VersePath == PossibleAssetData.GetVersePath())
6792   Записывает в AssetData значение PossibleAssetData
6794 Возвращает !AssetData.IsValid()
```

<a id="sym-934093"></a>

## UAssetToolsImpl::ShowingContentVersePath

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6801 · function

```
bool UAssetToolsImpl::ShowingContentVersePath() const
```

AST · строки 6801–6808

```
6803 Если (ShowingContentVersePathDelegate.IsBound())
6805   Возвращает ShowingContentVersePathDelegate.Execute()
6807 Возвращает false
```

<a id="sym-934094"></a>

## UAssetToolsImpl::GetOnShowingContentVersePath

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6810 · function

```
UE::AssetTools::FShowingContentVersePath & UAssetToolsImpl::GetOnShowingContentVersePath()
```

Границы Ctags · строки 6810–6813

```
6812 Возвращает ShowingContentVersePathDelegate
```

<a id="sym-934095"></a>

## UAssetToolsImpl::GetUserFacingPluginName

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6815 · function

```
const FString & UAssetToolsImpl::GetUserFacingPluginName(const IPlugin & Plugin) const
```

Границы Ctags · строки 6815–6823

```
6817 Если (!Plugin.GetVersePath().IsEmpty() && ShowingContentVersePath())
6819   Возвращает Plugin.GetVersePath()
6822 Возвращает Plugin.GetFriendlyName()
```

<a id="sym-934096"></a>

## UAssetToolsImpl::GetUserFacingPluginName

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6825 · function

```
FString UAssetToolsImpl::GetUserFacingPluginName(FStringView PluginName) const
```

AST · строки 6825–6833

```
6827 Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName))
6829   Возвращает GetUserFacingPluginName(*Plugin)
6832 Возвращает FString(PluginName)
```

<a id="sym-934097"></a>

## UAssetToolsImpl::GetUserFacingLongPackagePath

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6835 · function

```
FString UAssetToolsImpl::GetUserFacingLongPackagePath(FStringView LongPackagePath) const
```

AST · строки 6835–6847

```
6837 Если (!LongPackagePath.IsEmpty() && ShowingContentVersePath())
6839   Объявляет — UE::Core::FVersePath VersePath = FPackageName::LongPackagePathToVersePath(LongPackagePath);
6840   Если (VersePath.IsValid())
6842     Возвращает MoveTemp(VersePath).ToString()
6846 Возвращает FString(LongPackagePath)
```

<a id="sym-934098"></a>

## UAssetToolsImpl::GetUserFacingLongPackageName

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6849 · function

```
FString UAssetToolsImpl::GetUserFacingLongPackageName(FName PackageName) const
```

AST · строки 6849–6867

```
6851 Если (!PackageName.IsNone() && ShowingContentVersePath())
6853   Объявляет — TMap<FName, FAssetData> Assets;
6854   Вызывает UE::AssetRegistry::GetAssetForPackages(TConstArrayView<FName>(&PackageName, 1), Assets)
6856   Если (const FAssetData* AssetData = Assets.Find(PackageName))
6858     Объявляет — UE::Core::FVersePath VersePath = AssetData->GetVersePath();
6859     Если (VersePath.IsValid())
6861       Возвращает MoveTemp(VersePath).ToString()
6866 Возвращает PackageName.ToString()
```

<a id="sym-934099"></a>

## UAssetToolsImpl::GetUserFacingLongPackageNames

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6869 · function

```
TArray<FString> UAssetToolsImpl::GetUserFacingLongPackageNames(TConstArrayView<FName> PackageNames) const
```

AST · строки 6869–6911

```
6871 Если (PackageNames.IsEmpty())
6873   Возвращает {}
6876 Объявляет — TArray<FString> UserFacingPaths;
6877 Вызывает UserFacingPaths.Reserve(PackageNames.Num())
6879 Если (ShowingContentVersePath())
6881   Объявляет — TMap<FName, FAssetData> Assets;
6882   Вызывает UE::AssetRegistry::GetAssetForPackages(PackageNames, Assets)
6884   Перебор — for (const FName& PackageName : PackageNames)
6886     Если (!PackageName.IsNone())
6888       Если (const FAssetData* AssetData = Assets.Find(PackageName))
6890         Объявляет — UE::Core::FVersePath VersePath = AssetData->GetVersePath();
6891         Если (VersePath.IsValid())
6893           Вызывает UserFacingPaths.Add(MoveTemp(VersePath).ToString())
6894           Переходит к следующей итерации — continue;
6899     Вызывает UserFacingPaths.Add(PackageName.ToString())
6902 Иначе
6904   Перебор — for (const FName& PackageName : PackageNames)
6906     Вызывает UserFacingPaths.Add(PackageName.ToString())
6910 Возвращает UserFacingPaths
```

<a id="sym-934100"></a>

## UAssetToolsImpl::GetUserFacingObjectPath

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6913 · function

```
FString UAssetToolsImpl::GetUserFacingObjectPath(const FSoftObjectPath & ObjectPath) const
```

AST · строки 6913–6936

```
6916 Если (ObjectPath.IsAsset() && ObjectPath.GetAssetFName().IsNone())
6918   Возвращает GetUserFacingLongPackageName(ObjectPath.GetLongPackageFName())
6921 Если (ShowingContentVersePath())
6923   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
6924   Объявляет — FAssetData AssetData;
6925   Если (AssetRegistryModule.Get().TryGetAssetByObjectPath(ObjectPath, AssetData) == UE::AssetRegistry::EExists::Exists)
6927     Объявляет — UE::Core::FVersePath VersePath = AssetData.GetVersePath();
6928     Если (VersePath.IsValid())
6930       Возвращает MoveTemp(VersePath).ToString()
6935 Возвращает ObjectPath.ToString()
```

<a id="sym-934101"></a>

## UAssetToolsImpl::GetUserFacingObjectPaths

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 6938 · function

```
TArray<FString> UAssetToolsImpl::GetUserFacingObjectPaths(TConstArrayView<FSoftObjectPath> ObjectPaths) const
```

AST · строки 6938–7011

```
6940 Если (ObjectPaths.IsEmpty())
6942   Возвращает {}
6945 Объявляет — TArray<FString> UserFacingPaths;
6946 Вызывает UserFacingPaths.Reserve(ObjectPaths.Num())
6948 Если (ShowingContentVersePath())
6950   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
6953   Объявляет — TMap<FName, FAssetData> Assets;
6955   Объявляет — TArray<FName> PackageNames;
6957   Перебор — for (const FSoftObjectPath& ObjectPath : ObjectPaths)
6959     Если (ObjectPath.IsAsset() && ObjectPath.GetAssetFName().IsNone())
6961       Вызывает PackageNames.Add(ObjectPath.GetLongPackageFName())
6965   Если (!PackageNames.IsEmpty())
6967     Вызывает UE::AssetRegistry::GetAssetForPackages(PackageNames, Assets)
6971   Перебор — for (const FSoftObjectPath& ObjectPath : ObjectPaths)
6973     Объявляет — UE::Core::FVersePath VersePath;
6976     Если (ObjectPath.IsAsset() && ObjectPath.GetAssetFName().IsNone())
6978       Если (const FAssetData* AssetData = Assets.Find(ObjectPath.GetLongPackageFName()))
6980         Записывает в VersePath значение AssetData->GetVersePath()
6983     Иначе
6985       Объявляет — FAssetData AssetData;
6986       Если (AssetRegistryModule.Get().TryGetAssetByObjectPath(ObjectPath, AssetData) == UE::AssetRegistry::EExists::Exists)
6988         Записывает в VersePath значение AssetData.GetVersePath()
6992     Если (VersePath.IsValid())
6994       Вызывает UserFacingPaths.Add(MoveTemp(VersePath).ToString())
6996     Иначе
6998       Вызывает UserFacingPaths.Add(ObjectPath.ToString())
7002 Иначе
7004   Перебор — for (const FSoftObjectPath& ObjectPath : ObjectPaths)
7006     Вызывает UserFacingPaths.Add(ObjectPath.ToString())
7010 Возвращает UserFacingPaths
```

<a id="sym-934102"></a>

## UAssetToolsImpl::GetUserFacingLongPackageName

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7013 · function

```
FString UAssetToolsImpl::GetUserFacingLongPackageName(const UPackage & Package) const
```

AST · строки 7013–7016

```
7015 Возвращает GetUserFacingLongPackageName(Package.GetFName())
```

<a id="sym-934103"></a>

## UAssetToolsImpl::GetUserFacingLongPackageNames

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7018 · function

```
TArray<FString> UAssetToolsImpl::GetUserFacingLongPackageNames(TConstArrayView<const UPackage * > Packages) const
```

AST · строки 7018–7041

```
7020 Если (Packages.IsEmpty())
7022   Возвращает {}
7025 Объявляет — TArray<FName, TInlineAllocator<8>> PackageNames;
7026 Вызывает PackageNames.Reserve(Packages.Num())
7028 Перебор — for (const UPackage* Package : Packages)
7030   Если (ensure(Package))
7032     Вызывает PackageNames.Add(Package->GetFName())
7034   Иначе
7036     Вызывает PackageNames.Emplace()
7040 Возвращает GetUserFacingLongPackageNames(PackageNames)
```

<a id="sym-934104"></a>

## UAssetToolsImpl::GetUserFacingFullName

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7043 · function

```
FString UAssetToolsImpl::GetUserFacingFullName(const UObject & Object) const
```

AST · строки 7043–7061

```
7045 Объявляет — TStringBuilder<256> StringBuilder;
7047 Если (ShowingContentVersePath())
7049   Объявляет — const UE::Core::FVersePath VersePath = Object.GetVersePath();
7050   Если (VersePath.IsValid())
7052     Вызывает Object.GetClass()->GetFName().AppendString(StringBuilder)
7053     Вызывает StringBuilder.AppendChar(TEXT(' '))
7054     Вызывает StringBuilder.Append(VersePath.ToString())
7055     Возвращает StringBuilder.ToString()
7059 Вызывает Object.GetFullName(StringBuilder)
7060 Возвращает StringBuilder.ToString()
```

<a id="sym-934105"></a>

## UAssetToolsImpl::GetUserFacingPathName

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7063 · function

```
FString UAssetToolsImpl::GetUserFacingPathName(const UObject & Object) const
```

AST · строки 7063–7075

```
7065 Если (ShowingContentVersePath())
7067   Объявляет — UE::Core::FVersePath VersePath = Object.GetVersePath();
7068   Если (VersePath.IsValid())
7070     Возвращает MoveTemp(VersePath).ToString()
7074 Возвращает Object.GetPathName()
```

<a id="sym-934106"></a>

## UAssetToolsImpl::GetUserFacingFullName

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7077 · function

```
FString UAssetToolsImpl::GetUserFacingFullName(const FAssetData & AssetData) const
```

AST · строки 7077–7095

```
7079 Объявляет — TStringBuilder<256> StringBuilder;
7081 Если (ShowingContentVersePath())
7083   Объявляет — const UE::Core::FVersePath VersePath = AssetData.GetVersePath();
7084   Если (VersePath.IsValid())
7086     Вызывает AssetData.AssetClassPath.AppendString(StringBuilder)
7087     Вызывает StringBuilder.AppendChar(TEXT(' '))
7088     Вызывает StringBuilder.Append(VersePath.ToString())
7089     Возвращает StringBuilder.ToString()
7093 Вызывает AssetData.GetFullName(StringBuilder)
7094 Возвращает StringBuilder.ToString()
```

<a id="sym-934107"></a>

## UAssetToolsImpl::GetUserFacingPathName

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7097 · function

```
FString UAssetToolsImpl::GetUserFacingPathName(const FAssetData & AssetData) const
```

AST · строки 7097–7109

```
7099 Если (ShowingContentVersePath())
7101   Объявляет — UE::Core::FVersePath VersePath = AssetData.GetVersePath();
7102   Если (VersePath.IsValid())
7104     Возвращает MoveTemp(VersePath).ToString()
7108 Возвращает AssetData.GetObjectPathString()
```

<a id="sym-934108"></a>

## UAssetToolsImpl::AllPassWritableFolderFilter

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7111 · function

```
bool UAssetToolsImpl::AllPassWritableFolderFilter(const TArray<FString> & InPaths) const
```

AST · строки 7111–7125

```
7113 Если (WritableFolderPermissionList->HasFiltering())
7115   Перебор — for (const FString& Path : InPaths)
7117     Если (!WritableFolderPermissionList->PassesStartsWithFilter(Path))
7119       Возвращает false
7124 Возвращает true
```

<a id="sym-934109"></a>

## UAssetToolsImpl::NotifyBlockedByWritableFolderFilter

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7127 · function

```
void UAssetToolsImpl::NotifyBlockedByWritableFolderFilter() const
```

AST · строки 7127–7130

```
7129 Вызывает FSlateNotificationManager::Get().AddNotification(FNotificationInfo(LOCTEXT("NotifyBlockedByWritableFolderFilter", "Folder is locked")))
```

<a id="sym-934110"></a>

## UAssetToolsImpl::IsNameAllowed

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7132 · function

```
bool UAssetToolsImpl::IsNameAllowed(const FString & Name,FText * OutErrorMessage) const
```

AST · строки 7132–7142

```
7134 Перебор — for (const TPair<FName, FIsNameAllowed>& DelegatePair : IsNameAllowedDelegates)
7136   Если (!DelegatePair.Value.Execute(Name, OutErrorMessage))
7138     Возвращает false
7141 Возвращает true
```

<a id="sym-934111"></a>

## UAssetToolsImpl::RegisterIsNameAllowedDelegate

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7144 · function

```
void UAssetToolsImpl::RegisterIsNameAllowedDelegate(const FName OwnerName,FIsNameAllowed Delegate)
```

Передаёт управление IsNameAllowedDelegates.Add с аргументами OwnerName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 7144–7147

```
7146 Вызывает IsNameAllowedDelegates.Add(OwnerName, Delegate)
```

<a id="sym-934112"></a>

## UAssetToolsImpl::UnregisterIsNameAllowedDelegate

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7149 · function

```
void UAssetToolsImpl::UnregisterIsNameAllowedDelegate(const FName OwnerName)
```

Передаёт управление IsNameAllowedDelegates.Remove с аргументами OwnerName. Сам вызов записан как отдельная инструкция.

AST · строки 7149–7152

```
7151 Вызывает IsNameAllowedDelegates.Remove(OwnerName)
```

<a id="sym-934113"></a>

## UAssetToolsImpl::IsObjectPathAllowed

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7154 · function

```
bool UAssetToolsImpl::IsObjectPathAllowed(const FString & FullPathWithName,FText * OutErrorMessage) const
```

AST · строки 7154–7164

```
7156 Перебор — for (const TPair<FName, FIsObjectPathAllowed>& DelegatePair : IsObjectPathAllowedDelegates)
7158   Если (!DelegatePair.Value.Execute(FullPathWithName, OutErrorMessage))
7160     Возвращает false
7163 Возвращает true
```

<a id="sym-934114"></a>

## UAssetToolsImpl::RegisterIsObjectPathAllowedDelegate

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7166 · function

```
void UAssetToolsImpl::RegisterIsObjectPathAllowedDelegate(const FName OwnerName,FIsObjectPathAllowed Delegate)
```

Передаёт управление IsObjectPathAllowedDelegates.Add с аргументами OwnerName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 7166–7169

```
7168 Вызывает IsObjectPathAllowedDelegates.Add(OwnerName, Delegate)
```

<a id="sym-934115"></a>

## UAssetToolsImpl::UnregisterIsObjectPathAllowedDelegate

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7171 · function

```
void UAssetToolsImpl::UnregisterIsObjectPathAllowedDelegate(const FName OwnerName)
```

Передаёт управление IsObjectPathAllowedDelegates.Remove с аргументами OwnerName. Сам вызов записан как отдельная инструкция.

AST · строки 7171–7174

```
7173 Вызывает IsObjectPathAllowedDelegates.Remove(OwnerName)
```

<a id="sym-934116"></a>

## UAssetToolsImpl::SanitizeName

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7176 · function

```
bool UAssetToolsImpl::SanitizeName(FString & NameToSanitize)
```

AST · строки 7176–7185

```
7179 Перебор — for (const TPair<FName, FSanitizeName>& DelegatePair : SanitizeNameDelegates)
7181   Вызывает DelegatePair.Value.Execute(NameToSanitize)
7184 Возвращает ensure(IsNameAllowed(NameToSanitize, nullptr))
```

<a id="sym-934117"></a>

## UAssetToolsImpl::RegisterSanitizeNameDelegate

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7187 · function

```
void UAssetToolsImpl::RegisterSanitizeNameDelegate(const FName OwnerName,FSanitizeName Delegate)
```

Передаёт управление SanitizeNameDelegates.Add с аргументами OwnerName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 7187–7190

```
7189 Вызывает SanitizeNameDelegates.Add(OwnerName, Delegate)
```

<a id="sym-934118"></a>

## UAssetToolsImpl::UnregisterSanitizeNameDelegate

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7192 · function

```
void UAssetToolsImpl::UnregisterSanitizeNameDelegate(const FName OwnerName)
```

Передаёт управление SanitizeNameDelegates.Remove с аргументами OwnerName. Сам вызов записан как отдельная инструкция.

AST · строки 7192–7195

```
7194 Вызывает SanitizeNameDelegates.Remove(OwnerName)
```

<a id="sym-934119"></a>

## UAssetToolsImpl::GetDefaultAssetNameForClass

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7197 · function

```
TOptional<FString> UAssetToolsImpl::GetDefaultAssetNameForClass(const UClass * Class,const UFactory * Factory,const UObject * SourceObject)
```

AST с фрагментами · строки 7197–7234

```
7199 Объявляет — FString DefaultAssetName;
7200 Если (FString* AssetName = DefaultNewAssetNames.Find(Class))
7202   Записывает в DefaultAssetName значение *AssetName
7205 Если (const FAssetNamingConventionEntry* NamingConvention = GetDefault<UAssetToolsEditorSettings>()->AssetNamingConventionOverrides.Find(Class))
7207   Записывает в DefaultAssetName значение FString::Format(TEXT("{0}{1}{2}"), { NamingConvention->Prefix.Get(TEXT("")), DefaultAssetName.IsEmpty() ? NamingConvention->AssetName.Get(Factory ? Factory->GetDefaultNewAssetName() : TEXT("")) : DefaultAssetName, NamingConvention->Suffix.Get(TEXT("")) })
7215 Если (DefaultAssetName.IsEmpty())
7217   Возвращает TOptional<FString>()
7220 Записывает в DefaultAssetName значение DefaultAssetName.Replace(TEXT("{source}"), SourceObject ? *SourceObject->GetName() : TEXT(""), ESearchCase::IgnoreCase)
7222 Вызывает SanitizeName(DefaultAssetName)
7224 Объявляет — FString SanitizedDefaultName = ObjectTools::SanitizeInvalidChars(DefaultAssetName, INVALID_LONGPACKAGE_CHARACTERS INVALID_OBJECTNAME_CHARACTERS);
7226 Объявляет — FText ErrorText;
7227 Если (!FFileHelper::IsFilenameValidForSaving(SanitizedDefaultName, ErrorText))
7229   Вызывает UE_LOGF(LogAssetTools, Warning, "The default name '%ls' for class '%ls' is invalid: %ls", *SanitizedDefaultName, *Class->GetName(), *ErrorText.ToString())
7230   Возвращает TOptional<FString>()
7233 Возвращает SanitizedDefaultName
```

<a id="sym-934120"></a>

## UAssetToolsImpl::RegisterDefaultAssetNameForClass

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7236 · function

```
void UAssetToolsImpl::RegisterDefaultAssetNameForClass(const UClass * Class,const FString & DefaultName)
```

Передаёт управление DefaultNewAssetNames.Add с аргументами Class, DefaultName. Сам вызов записан как отдельная инструкция.

AST · строки 7236–7239

```
7238 Вызывает DefaultNewAssetNames.Add(Class, DefaultName)
```

<a id="sym-934121"></a>

## UAssetToolsImpl::UnregisterDefaultAssetNameForClass

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7241 · function

```
void UAssetToolsImpl::UnregisterDefaultAssetNameForClass(const UClass * Class)
```

Передаёт управление DefaultNewAssetNames.Remove с аргументами Class. Сам вызов записан как отдельная инструкция.

AST · строки 7241–7244

```
7243 Вызывает DefaultNewAssetNames.Remove(Class)
```

<a id="sym-934122"></a>

## UAssetToolsImpl::RegisterCanMigrateAsset

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7246 · function

```
void UAssetToolsImpl::RegisterCanMigrateAsset(const FName OwnerName,UE::AssetTools::FCanMigrateAsset Delegate)
```

AST · строки 7246–7249

```
7248 Вызывает CanMigrateAssetDelegates.Add(OwnerName, MoveTemp(Delegate))
```

<a id="sym-934123"></a>

## UAssetToolsImpl::UnregisterCanMigrateAsset

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7251 · function

```
void UAssetToolsImpl::UnregisterCanMigrateAsset(const FName OwnerName)
```

Передаёт управление CanMigrateAssetDelegates.Remove с аргументами OwnerName. Сам вызов записан как отдельная инструкция.

AST · строки 7251–7254

```
7253 Вызывает CanMigrateAssetDelegates.Remove(OwnerName)
```

<a id="sym-934124"></a>

## UAssetToolsImpl::CanAssetBePublic

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7256 · function

```
bool UAssetToolsImpl::CanAssetBePublic(FStringView AssetPath,FText * DisallowReason) const
```

AST · строки 7256–7269

```
7258 Перебор — for (const TPair<FName, UE::AssetTools::FCanAssetBePublic>& Pair : CanAssetBePublicDelegates)
7260   Если (Pair.Value.IsBound())
7262     Если (!Pair.Value.Execute(AssetPath, DisallowReason))
7264       Возвращает false
7268 Возвращает true
```

<a id="sym-934125"></a>

## UAssetToolsImpl::RegisterCanAssetBePublic

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7271 · function

```
void UAssetToolsImpl::RegisterCanAssetBePublic(const FName OwnerName,UE::AssetTools::FCanAssetBePublic Delegate)
```

AST · строки 7271–7274

```
7273 Вызывает CanAssetBePublicDelegates.Add(OwnerName, MoveTemp(Delegate))
```

<a id="sym-934126"></a>

## UAssetToolsImpl::UnregisterCanAssetBePublic

Source/Developer/AssetTools/Private/AssetTools.cpp, строка 7276 · function

```
void UAssetToolsImpl::UnregisterCanAssetBePublic(const FName OwnerName)
```

Передаёт управление CanAssetBePublicDelegates.Remove с аргументами OwnerName. Сам вызов записан как отдельная инструкция.

AST · строки 7276–7279

```
7278 Вызывает CanAssetBePublicDelegates.Remove(OwnerName)
```

<a id="sym-934127"></a>

## FAssetImportParams::FAssetImportParams

Source/Developer/AssetTools/Private/AssetTools.h, строка 25 · function

```
FAssetImportParams::FAssetImportParams()
```

AST · строки 25–34

```
26 Инициализирует — : SpecifiedFactory(nullptr) , ImportData(nullptr) , AssetImportTask(nullptr) , bSyncToBrowser(true) , bForceOverrideExisting(false) , bAutomated(false) , bAllowAsyncImport(false) , bSceneImport(false)
34 Пустое тело функции.
```

<a id="sym-934128"></a>

## UAssetToolsImpl::UAssetToolsImpl

Source/Developer/AssetTools/Private/AssetTools.h, строка 66 · prototype

```
UAssetToolsImpl::UAssetToolsImpl(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0934.md#sym-933963)

<a id="sym-934129"></a>

## UAssetToolsImpl::RegisterAssetTypeActions

Source/Developer/AssetTools/Private/AssetTools.h, строка 69 · prototype

```
void UAssetToolsImpl::RegisterAssetTypeActions(const TSharedRef<IAssetTypeActions> & NewActions)
```

[Разбор связанной реализации](symbols-0934.md#sym-933965)

Комментарий исходника

```
IAssetTools implementation
```

<a id="sym-934130"></a>

## UAssetToolsImpl::UnregisterAssetTypeActions

Source/Developer/AssetTools/Private/AssetTools.h, строка 70 · prototype

```
void UAssetToolsImpl::UnregisterAssetTypeActions(const TSharedRef<IAssetTypeActions> & ActionsToRemove)
```

[Разбор связанной реализации](symbols-0934.md#sym-933968)

<a id="sym-934131"></a>

## UAssetToolsImpl::GetAssetTypeActionsList

Source/Developer/AssetTools/Private/AssetTools.h, строка 71 · prototype

```
void UAssetToolsImpl::GetAssetTypeActionsList(TArray<TWeakPtr<IAssetTypeActions>> & OutAssetTypeActionsList) const
```

[Разбор связанной реализации](symbols-0934.md#sym-933969)

<a id="sym-934132"></a>

## UAssetToolsImpl::GetAssetTypeActionsForClass

Source/Developer/AssetTools/Private/AssetTools.h, строка 72 · prototype

```
TWeakPtr<IAssetTypeActions> UAssetToolsImpl::GetAssetTypeActionsForClass(const UClass * Class) const
```

[Разбор связанной реализации](symbols-0934.md#sym-933970)

<a id="sym-934133"></a>

## UAssetToolsImpl::GetLocalizedAssetTools

Source/Developer/AssetTools/Private/AssetTools.h, строка 74 · prototype

```
TSharedPtr<ILocalizedAssetTools> UAssetToolsImpl::GetLocalizedAssetTools() const
```

[Разбор связанной реализации](symbols-0934.md#sym-933971)

<a id="sym-934134"></a>

## UAssetToolsImpl::CanLocalize

Source/Developer/AssetTools/Private/AssetTools.h, строка 75 · prototype

```
bool UAssetToolsImpl::CanLocalize(const UClass * Class) const
```

[Разбор связанной реализации](symbols-0934.md#sym-933972)

<a id="sym-934135"></a>

## UAssetToolsImpl::GetTypeColor

Source/Developer/AssetTools/Private/AssetTools.h, строка 77 · prototype

```
TOptional<FLinearColor> UAssetToolsImpl::GetTypeColor(const UClass * Class) const
```

[Разбор связанной реализации](symbols-0934.md#sym-933973)

<a id="sym-934136"></a>

## UAssetToolsImpl::GetAssetTypeActionsListForClass

Source/Developer/AssetTools/Private/AssetTools.h, строка 79 · prototype

```
TArray<TWeakPtr<IAssetTypeActions>> UAssetToolsImpl::GetAssetTypeActionsListForClass(const UClass * Class) const
```

[Разбор связанной реализации](symbols-0934.md#sym-933974)

<a id="sym-934137"></a>

## UAssetToolsImpl::RegisterAdvancedAssetCategory

Source/Developer/AssetTools/Private/AssetTools.h, строка 80 · prototype

```
EAssetTypeCategories::Type UAssetToolsImpl::RegisterAdvancedAssetCategory(FName CategoryKey,FText CategoryDisplayName)
```

[Разбор связанной реализации](symbols-0934.md#sym-933975)

<a id="sym-934138"></a>

## UAssetToolsImpl::FindAdvancedAssetCategory

Source/Developer/AssetTools/Private/AssetTools.h, строка 81 · prototype

```
EAssetTypeCategories::Type UAssetToolsImpl::FindAdvancedAssetCategory(FName CategoryKey) const
```

[Разбор связанной реализации](symbols-0934.md#sym-933976)

<a id="sym-934139"></a>

## UAssetToolsImpl::GetAllAdvancedAssetCategories

Source/Developer/AssetTools/Private/AssetTools.h, строка 82 · prototype

```
void UAssetToolsImpl::GetAllAdvancedAssetCategories(TArray<FAdvancedAssetCategory> & OutCategoryList) const
```

[Разбор связанной реализации](symbols-0934.md#sym-933977)

<a id="sym-934140"></a>

## UAssetToolsImpl::RegisterClassTypeActions

Source/Developer/AssetTools/Private/AssetTools.h, строка 83 · prototype

```
void UAssetToolsImpl::RegisterClassTypeActions(const TSharedRef<IClassTypeActions> & NewActions)
```

[Разбор связанной реализации](symbols-0934.md#sym-933978)

<a id="sym-934141"></a>

## UAssetToolsImpl::UnregisterClassTypeActions

Source/Developer/AssetTools/Private/AssetTools.h, строка 84 · prototype

```
void UAssetToolsImpl::UnregisterClassTypeActions(const TSharedRef<IClassTypeActions> & ActionsToRemove)
```

[Разбор связанной реализации](symbols-0934.md#sym-933979)

<a id="sym-934142"></a>

## UAssetToolsImpl::GetClassTypeActionsList

Source/Developer/AssetTools/Private/AssetTools.h, строка 85 · prototype

```
void UAssetToolsImpl::GetClassTypeActionsList(TArray<TWeakPtr<IClassTypeActions>> & OutClassTypeActionsList) const
```

[Разбор связанной реализации](symbols-0934.md#sym-933980)

<a id="sym-934143"></a>

## UAssetToolsImpl::GetClassTypeActionsForClass

Source/Developer/AssetTools/Private/AssetTools.h, строка 86 · prototype

```
TWeakPtr<IClassTypeActions> UAssetToolsImpl::GetClassTypeActionsForClass(UClass * Class) const
```

[Разбор связанной реализации](symbols-0934.md#sym-933981)

<a id="sym-934144"></a>

## UAssetToolsImpl::CreateAsset

Source/Developer/AssetTools/Private/AssetTools.h, строка 87 · prototype

```
UObject * UAssetToolsImpl::CreateAsset(const FString & AssetName,const FString & PackagePath,UClass * AssetClass,UFactory * Factory,FName CallingContext=NAME_None,bool bOverwriteExisting=false)
```

[Разбор связанной реализации](symbols-0934.md#sym-933982)

<a id="sym-934145"></a>

## UAssetToolsImpl::CreateAssetAsync

Source/Developer/AssetTools/Private/AssetTools.h, строка 88 · prototype

```
bool UAssetToolsImpl::CreateAssetAsync(const FString & AssetName,const FString & PackagePath,UClass * AssetClass,UFactory * Factory,FAssetCreateComplete OnComplete=FAssetCreateComplete (),FAssetCreateCancelled OnCancelled=FAssetCreateCancelled (),FName CallingContext=NAME_None,bool bOverwriteExisting=false)
```

[Разбор связанной реализации](symbols-0934.md#sym-933983)

<a id="sym-934146"></a>

## UAssetToolsImpl::CreateAssetsFrom

Source/Developer/AssetTools/Private/AssetTools.h, строка 89 · prototype

```
void UAssetToolsImpl::CreateAssetsFrom(TConstArrayView<UObject * > SourceObjects,UClass * CreateAssetType,const FString & DefaultSuffix,TFunctionRef<UFactory * (UObject *)> FactoryConstructor,FName CallingContext)
```

[Разбор связанной реализации](symbols-0934.md#sym-933984)

<a id="sym-934147"></a>

## UAssetToolsImpl::CreateAssetWithDialog

Source/Developer/AssetTools/Private/AssetTools.h, строка 90 · prototype

```
UObject * UAssetToolsImpl::CreateAssetWithDialog(UClass * AssetClass,UFactory * Factory,FName CallingContext=NAME_None)
```

[Разбор связанной реализации](symbols-0934.md#sym-933986)

<a id="sym-934148"></a>

## UAssetToolsImpl::CreateAssetWithDialog

Source/Developer/AssetTools/Private/AssetTools.h, строка 91 · prototype

```
UObject * UAssetToolsImpl::CreateAssetWithDialog(const FString & AssetName,const FString & PackagePath,UClass * AssetClass,UFactory * Factory,FName CallingContext,const bool bCallConfigureProperties=true)
```

[Разбор связанной реализации](symbols-0934.md#sym-933987)

<a id="sym-934149"></a>

## UAssetToolsImpl::CreateAssetWithDialogAsync

Source/Developer/AssetTools/Private/AssetTools.h, строка 92 · prototype

```
bool UAssetToolsImpl::CreateAssetWithDialogAsync(const FString & AssetName,const FString & PackagePath,UClass * AssetClass,UFactory * Factory,FAssetCreateComplete OnComplete,FAssetCreateCancelled OnCancelled,FName CallingContext)
```

[Разбор связанной реализации](symbols-0934.md#sym-933989)

<a id="sym-934150"></a>

## UAssetToolsImpl::CreateAssetWithDialogAsync

Source/Developer/AssetTools/Private/AssetTools.h, строка 93 · prototype

```
bool UAssetToolsImpl::CreateAssetWithDialogAsync(UClass * AssetClass,UFactory * Factory,FAssetCreateComplete OnComplete=FAssetCreateComplete (),FAssetCreateCancelled OnCancelled=FAssetCreateCancelled (),FName CallingContext=NAME_None)
```

[Разбор связанной реализации](symbols-0934.md#sym-933988)

<a id="sym-934151"></a>

## UAssetToolsImpl::DuplicateAsset

Source/Developer/AssetTools/Private/AssetTools.h, строка 94 · prototype

```
UObject * UAssetToolsImpl::DuplicateAsset(const FString & AssetName,const FString & PackagePath,UObject * OriginalObject)
```

[Разбор связанной реализации](symbols-0934.md#sym-933993)

<a id="sym-934152"></a>

## UAssetToolsImpl::DuplicateAssetWithDialog

Source/Developer/AssetTools/Private/AssetTools.h, строка 95 · prototype

```
UObject * UAssetToolsImpl::DuplicateAssetWithDialog(const FString & AssetName,const FString & PackagePath,UObject * OriginalObject)
```

[Разбор связанной реализации](symbols-0934.md#sym-933991)

<a id="sym-934153"></a>

## UAssetToolsImpl::DuplicateAssetWithDialogAndTitle

Source/Developer/AssetTools/Private/AssetTools.h, строка 96 · prototype

```
UObject * UAssetToolsImpl::DuplicateAssetWithDialogAndTitle(const FString & AssetName,const FString & PackagePath,UObject * OriginalObject,FText DialogTitle)
```

[Разбор связанной реализации](symbols-0934.md#sym-933992)

<a id="sym-934154"></a>

## UAssetToolsImpl::SetCreateAssetsAsExternallyReferenceable

Source/Developer/AssetTools/Private/AssetTools.h, строка 97 · prototype

```
void UAssetToolsImpl::SetCreateAssetsAsExternallyReferenceable(bool bValue)
```

[Разбор связанной реализации](symbols-0934.md#sym-933995)

<a id="sym-934155"></a>

## UAssetToolsImpl::GetCreateAssetsAsExternallyReferenceable

Source/Developer/AssetTools/Private/AssetTools.h, строка 98 · prototype

```
bool UAssetToolsImpl::GetCreateAssetsAsExternallyReferenceable()
```

[Разбор связанной реализации](symbols-0934.md#sym-933996)

<a id="sym-934156"></a>

## UAssetToolsImpl::ShouldCreateAssetsAsExternallyReferenceableForPath

Source/Developer/AssetTools/Private/AssetTools.h, строка 99 · prototype

```
bool UAssetToolsImpl::ShouldCreateAssetsAsExternallyReferenceableForPath(const FStringView AssetPath) const
```

[Разбор связанной реализации](symbols-0934.md#sym-933997)

<a id="sym-934157"></a>

## UAssetToolsImpl::GetOnShouldCreateAssetsAsExternallyReferenceableForPath

Source/Developer/AssetTools/Private/AssetTools.h, строка 100 · prototype

```
UE::AssetTools::FShouldCreateAssetsAsExternallyReferenceableForPath & UAssetToolsImpl::GetOnShouldCreateAssetsAsExternallyReferenceableForPath()
```

[Разбор связанной реализации](symbols-0934.md#sym-933998)

<a id="sym-934158"></a>

## UAssetToolsImpl::IsDiscoveringAssetsInProgress

Source/Developer/AssetTools/Private/AssetTools.h, строка 101 · prototype

```
bool UAssetToolsImpl::IsDiscoveringAssetsInProgress() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934009)

<a id="sym-934159"></a>

## UAssetToolsImpl::OpenDiscoveringAssetsDialog

Source/Developer/AssetTools/Private/AssetTools.h, строка 102 · prototype

```
void UAssetToolsImpl::OpenDiscoveringAssetsDialog(const FOnAssetsDiscovered & InOnAssetsDiscovered)
```

[Разбор связанной реализации](symbols-0935.md#sym-934010)

<a id="sym-934160"></a>

## UAssetToolsImpl::RenameAssets

Source/Developer/AssetTools/Private/AssetTools.h, строка 103 · prototype

```
bool UAssetToolsImpl::RenameAssets(const TArray<FAssetRenameData> & AssetsAndNames)
```

[Разбор связанной реализации](symbols-0935.md#sym-934011)

<a id="sym-934161"></a>

## UAssetToolsImpl::RenameAssetsWithDialog

Source/Developer/AssetTools/Private/AssetTools.h, строка 104 · prototype

```
EAssetRenameResult UAssetToolsImpl::RenameAssetsWithDialog(const TArray<FAssetRenameData> & AssetsAndNames,bool bAutoCheckout=false)
```

[Разбор связанной реализации](symbols-0935.md#sym-934012)

<a id="sym-934162"></a>

## UAssetToolsImpl::FindSoftReferencesToObject

Source/Developer/AssetTools/Private/AssetTools.h, строка 105 · prototype

```
void UAssetToolsImpl::FindSoftReferencesToObject(FSoftObjectPath TargetObject,TArray<UObject * > & ReferencingObjects)
```

[Разбор связанной реализации](symbols-0935.md#sym-934013)

<a id="sym-934163"></a>

## UAssetToolsImpl::FindSoftReferencesToObjects

Source/Developer/AssetTools/Private/AssetTools.h, строка 106 · prototype

```
void UAssetToolsImpl::FindSoftReferencesToObjects(const TArray<FSoftObjectPath> & TargetObjects,TMap<FSoftObjectPath,TArray<UObject * >> & ReferencingObjects)
```

[Разбор связанной реализации](symbols-0935.md#sym-934014)

<a id="sym-934164"></a>

## UAssetToolsImpl::RenameReferencingSoftObjectPaths

Source/Developer/AssetTools/Private/AssetTools.h, строка 107 · prototype

```
void UAssetToolsImpl::RenameReferencingSoftObjectPaths(const TArray<UPackage * > PackagesToCheck,const TMap<FSoftObjectPath,FSoftObjectPath> & AssetRedirectorMap)
```

[Разбор связанной реализации](symbols-0935.md#sym-934015)

<a id="sym-934165"></a>

## UAssetToolsImpl::ImportAssetsWithDialog

Source/Developer/AssetTools/Private/AssetTools.h, строка 108 · prototype

```
TArray<UObject * > UAssetToolsImpl::ImportAssetsWithDialog(const FString & DestinationPath)
```

[Разбор связанной реализации](symbols-0935.md#sym-934016)

<a id="sym-934166"></a>

## UAssetToolsImpl::ImportAssetsWithDialogAsync

Source/Developer/AssetTools/Private/AssetTools.h, строка 109 · prototype

```
void UAssetToolsImpl::ImportAssetsWithDialogAsync(const FString & DestinationPath)
```

[Разбор связанной реализации](symbols-0935.md#sym-934017)

<a id="sym-934167"></a>

## UAssetToolsImpl::ImportAssets

Source/Developer/AssetTools/Private/AssetTools.h, строка 110 · prototype

```
TArray<UObject * > UAssetToolsImpl::ImportAssets(const TArray<FString> & Files,const FString & DestinationPath,UFactory * ChosenFactory,bool bSyncToBrowser=true,TArray<TPair<FString,FString>> * FilesAndDestinations=nullptr,bool bAllowAsyncImport=false,bool bSceneImport=false) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934026)

<a id="sym-934168"></a>

## UAssetToolsImpl::ImportAssetsAutomated

Source/Developer/AssetTools/Private/AssetTools.h, строка 111 · prototype

```
TArray<UObject * > UAssetToolsImpl::ImportAssetsAutomated(const UAutomatedAssetImportData * ImportData)
```

[Разбор связанной реализации](symbols-0935.md#sym-934018)

<a id="sym-934169"></a>

## UAssetToolsImpl::ImportAssetTasks

Source/Developer/AssetTools/Private/AssetTools.h, строка 112 · prototype

```
void UAssetToolsImpl::ImportAssetTasks(const TArray<UAssetImportTask * > & ImportTasks)
```

[Разбор связанной реализации](symbols-0935.md#sym-934019)

<a id="sym-934170"></a>

## UAssetToolsImpl::ExportAssets

Source/Developer/AssetTools/Private/AssetTools.h, строка 113 · prototype

```
void UAssetToolsImpl::ExportAssets(const TArray<FString> & AssetsToExport,const FString & ExportPath)
```

[Разбор связанной реализации](symbols-0935.md#sym-934020)

<a id="sym-934171"></a>

## UAssetToolsImpl::ExportAssets

Source/Developer/AssetTools/Private/AssetTools.h, строка 114 · prototype

```
void UAssetToolsImpl::ExportAssets(const TArray<UObject * > & AssetsToExport,const FString & ExportPath) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934021)

<a id="sym-934172"></a>

## UAssetToolsImpl::ExportAssetsWithCleanFilename

Source/Developer/AssetTools/Private/AssetTools.h, строка 115 · prototype

```
void UAssetToolsImpl::ExportAssetsWithCleanFilename(const TArray<UObject * > & AssetsToExport,const FString & ExportPath) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934022)

<a id="sym-934173"></a>

## UAssetToolsImpl::ExportAssetsWithDialog

Source/Developer/AssetTools/Private/AssetTools.h, строка 116 · prototype

```
void UAssetToolsImpl::ExportAssetsWithDialog(const TArray<UObject * > & AssetsToExport,bool bPromptForIndividualFilenames)
```

[Разбор связанной реализации](symbols-0935.md#sym-934023)

<a id="sym-934174"></a>

## UAssetToolsImpl::ExportAssetsWithDialog

Source/Developer/AssetTools/Private/AssetTools.h, строка 117 · prototype

```
void UAssetToolsImpl::ExportAssetsWithDialog(const TArray<FString> & AssetsToExport,bool bPromptForIndividualFilenames)
```

[Разбор связанной реализации](symbols-0935.md#sym-934024)

<a id="sym-934175"></a>

## UAssetToolsImpl::CanExportAssets

Source/Developer/AssetTools/Private/AssetTools.h, строка 118 · prototype

```
bool UAssetToolsImpl::CanExportAssets(const TArray<FAssetData> & AssetsToExport) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934049)

<a id="sym-934176"></a>

## UAssetToolsImpl::CreateUniqueAssetName

Source/Developer/AssetTools/Private/AssetTools.h, строка 119 · prototype

```
void UAssetToolsImpl::CreateUniqueAssetName(const FString & InBasePackageName,const FString & InSuffix,FString & OutPackageName,FString & OutAssetName)
```

[Разбор связанной реализации](symbols-0935.md#sym-934027)

<a id="sym-934177"></a>

## UAssetToolsImpl::AssetUsesGenericThumbnail

Source/Developer/AssetTools/Private/AssetTools.h, строка 120 · prototype

```
bool UAssetToolsImpl::AssetUsesGenericThumbnail(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934028)

<a id="sym-934178"></a>

## UAssetToolsImpl::DiffAgainstDepot

Source/Developer/AssetTools/Private/AssetTools.h, строка 121 · prototype

```
void UAssetToolsImpl::DiffAgainstDepot(UObject * InObject,const FString & InPackagePath,const FString & InPackageName) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934029)

<a id="sym-934179"></a>

## UAssetToolsImpl::DiffAssets

Source/Developer/AssetTools/Private/AssetTools.h, строка 122 · prototype

```
void UAssetToolsImpl::DiffAssets(UObject * OldAsset1,UObject * NewAsset,const struct FRevisionInfo & OldRevision,const struct FRevisionInfo & NewRevision) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934030)

<a id="sym-934180"></a>

## UAssetToolsImpl::DumpAssetToTempFile

Source/Developer/AssetTools/Private/AssetTools.h, строка 123 · prototype

```
FString UAssetToolsImpl::DumpAssetToTempFile(UObject * Asset) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934032)

<a id="sym-934181"></a>

## UAssetToolsImpl::CreateDiffProcess

Source/Developer/AssetTools/Private/AssetTools.h, строка 124 · prototype

```
bool UAssetToolsImpl::CreateDiffProcess(const FString & DiffCommand,const FString & OldTextFilename,const FString & NewTextFilename,const FString & DiffArgs=FString ("")) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934034)

<a id="sym-934182"></a>

## UAssetToolsImpl::MigratePackages

Source/Developer/AssetTools/Private/AssetTools.h, строка 125 · prototype

```
void UAssetToolsImpl::MigratePackages(const TArray<FName> & PackageNamesToMigrate) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934035)

<a id="sym-934183"></a>

## UAssetToolsImpl::MigratePackages

Source/Developer/AssetTools/Private/AssetTools.h, строка 126 · prototype

```
void UAssetToolsImpl::MigratePackages(const TArray<FName> & PackageNamesToMigrate,const FString & TargetPath,const struct FMigrationOptions & Options=FMigrationOptions ()) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934036)

<a id="sym-934184"></a>

## UAssetToolsImpl::MigratePackages

Source/Developer/AssetTools/Private/AssetTools.h, строка 127 · prototype

```
void UAssetToolsImpl::MigratePackages(const TArray<FName> & PackageNamesToMigrate,const FString & TargetPath,TSet<FName> AllDependenciesToMigrate,TSet<FName> ExcludedDependencies,const struct FMigrationOptions & Options=FMigrationOptions ()) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934037)

<a id="sym-934185"></a>

## UAssetToolsImpl::BuildMigrateDependencies

Source/Developer/AssetTools/Private/AssetTools.h, строка 128 · prototype

```
void UAssetToolsImpl::BuildMigrateDependencies(const TArray<FName> & PackageNamesToMigrate,TSet<FName> & OutAllDependenciesToMigrate,TSet<FName> & OutExcludedDependencies) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934055)

<a id="sym-934186"></a>

## UAssetToolsImpl::GetOnPackageMigration

Source/Developer/AssetTools/Private/AssetTools.h, строка 129 · prototype

```
UE::AssetTools::FOnPackageMigration & UAssetToolsImpl::GetOnPackageMigration()
```

[Разбор связанной реализации](symbols-0935.md#sym-934039)

<a id="sym-934187"></a>

## UAssetToolsImpl::BeginAdvancedCopyPackages

Source/Developer/AssetTools/Private/AssetTools.h, строка 130 · prototype

```
void UAssetToolsImpl::BeginAdvancedCopyPackages(const TArray<FName> & InputNamesToCopy,const FString & TargetPath) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934069)

<a id="sym-934188"></a>

## UAssetToolsImpl::BeginAdvancedCopyPackages

Source/Developer/AssetTools/Private/AssetTools.h, строка 131 · prototype

```
void UAssetToolsImpl::BeginAdvancedCopyPackages(const TArray<FName> & InputNamesToCopy,const FString & TargetPath,const FAdvancedCopyCompletedEvent & OnCopyComplete) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934070)

<a id="sym-934189"></a>

## UAssetToolsImpl::FixupReferencers

Source/Developer/AssetTools/Private/AssetTools.h, строка 132 · prototype

```
void UAssetToolsImpl::FixupReferencers(const TArray<UObjectRedirector * > & Objects,bool bCheckoutDialogPrompt=true,ERedirectFixupMode FixupMode=ERedirectFixupMode::DeleteFixedUpRedirectors) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934065)

<a id="sym-934190"></a>

## UAssetToolsImpl::IsFixupReferencersInProgress

Source/Developer/AssetTools/Private/AssetTools.h, строка 133 · prototype

```
bool UAssetToolsImpl::IsFixupReferencersInProgress() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934066)

<a id="sym-934191"></a>

## UAssetToolsImpl::OnAssetPostRename

Source/Developer/AssetTools/Private/AssetTools.h, строка 134 · function

```
FAssetPostRenameEvent & UAssetToolsImpl::OnAssetPostRename()
```

Возвращает результат AssetRenameManager->OnAssetPostRenameEvent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 134–134

```
134 Возвращает AssetRenameManager->OnAssetPostRenameEvent()
```

<a id="sym-934192"></a>

## UAssetToolsImpl::ExpandDirectories

Source/Developer/AssetTools/Private/AssetTools.h, строка 135 · prototype

```
void UAssetToolsImpl::ExpandDirectories(const TArray<FString> & Files,const FString & DestinationPath,TArray<TPair<FString,FString>> & FilesAndDestinations) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934025)

<a id="sym-934193"></a>

## UAssetToolsImpl::AdvancedCopyPackages

Source/Developer/AssetTools/Private/AssetTools.h, строка 136 · prototype

```
bool UAssetToolsImpl::AdvancedCopyPackages(const FAdvancedCopyParams & CopyParams,const TArray<TMap<FString,FString>> & PackagesAndDestinations) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934008)

<a id="sym-934194"></a>

## UAssetToolsImpl::AdvancedCopyPackages

Source/Developer/AssetTools/Private/AssetTools.h, строка 137 · prototype

```
bool UAssetToolsImpl::AdvancedCopyPackages(const TMap<FString,FString> & SourceAndDestPackages,const bool bForceAutosave,const bool bCopyOverAllDestinationOverlaps,FDuplicatedObjects * OutDuplicatedObjects,EMessageSeverity::Type NotificationSeverityFilter) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934005)

<a id="sym-934195"></a>

## UAssetToolsImpl::GenerateAdvancedCopyDestinations

Source/Developer/AssetTools/Private/AssetTools.h, строка 138 · prototype

```
void UAssetToolsImpl::GenerateAdvancedCopyDestinations(FAdvancedCopyParams & InParams,const TArray<FName> & InPackageNamesToCopy,const class UAdvancedCopyCustomization * CopyCustomization,TMap<FString,FString> & OutPackagesAndDestinations) const
```

[Разбор связанной реализации](symbols-0934.md#sym-933999)

<a id="sym-934196"></a>

## UAssetToolsImpl::FlattenAdvancedCopyDestinations

Source/Developer/AssetTools/Private/AssetTools.h, строка 139 · prototype

```
bool UAssetToolsImpl::FlattenAdvancedCopyDestinations(const TArray<TMap<FString,FString>> & PackagesAndDestinations,TMap<FString,FString> & FlattenedPackagesAndDestinations) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934002)

<a id="sym-934197"></a>

## UAssetToolsImpl::ValidateFlattenedAdvancedCopyDestinations

Source/Developer/AssetTools/Private/AssetTools.h, строка 140 · prototype

```
bool UAssetToolsImpl::ValidateFlattenedAdvancedCopyDestinations(const TMap<FString,FString> & FlattenedPackagesAndDestinations) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934003)

<a id="sym-934198"></a>

## UAssetToolsImpl::GetAllAdvancedCopySources

Source/Developer/AssetTools/Private/AssetTools.h, строка 141 · prototype

```
void UAssetToolsImpl::GetAllAdvancedCopySources(FName SelectedPackage,FAdvancedCopyParams & CopyParams,TArray<FName> & OutPackageNamesToCopy,TMap<FName,FName> & DependencyMap,const class UAdvancedCopyCustomization * CopyCustomization) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934004)

<a id="sym-934199"></a>

## UAssetToolsImpl::InitAdvancedCopyFromCopyParams

Source/Developer/AssetTools/Private/AssetTools.h, строка 142 · prototype

```
void UAssetToolsImpl::InitAdvancedCopyFromCopyParams(FAdvancedCopyParams CopyParams) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934073)

<a id="sym-934200"></a>

## UAssetToolsImpl::OpenEditorForAssets

Source/Developer/AssetTools/Private/AssetTools.h, строка 143 · prototype

```
void UAssetToolsImpl::OpenEditorForAssets(const TArray<UObject * > & Assets)
```

[Разбор связанной реализации](symbols-0935.md#sym-934067)

<a id="sym-934201"></a>

## UAssetToolsImpl::ConvertVirtualTextures

Source/Developer/AssetTools/Private/AssetTools.h, строка 144 · prototype

```
void UAssetToolsImpl::ConvertVirtualTextures(const TArray<UTexture2D * > & Textures,bool bConvertBackToNonVirtual,const TArray<UMaterial * > * RelatedMaterials=nullptr) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934068)

<a id="sym-934202"></a>

## UAssetToolsImpl::IsAssetClassSupported

Source/Developer/AssetTools/Private/AssetTools.h, строка 145 · prototype

```
bool UAssetToolsImpl::IsAssetClassSupported(const UClass * AssetClass) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934075)

<a id="sym-934203"></a>

## UAssetToolsImpl::GetNewAssetFactories

Source/Developer/AssetTools/Private/AssetTools.h, строка 146 · prototype

```
TArray<UFactory * > UAssetToolsImpl::GetNewAssetFactories() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934076)

<a id="sym-934204"></a>

## UAssetToolsImpl::GetAssetClassPathPermissionList

Source/Developer/AssetTools/Private/AssetTools.h, строка 147 · prototype

```
const TSharedRef<FPathPermissionList> & UAssetToolsImpl::GetAssetClassPathPermissionList(EAssetClassAction AssetClassAction) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934077)

<a id="sym-934205"></a>

## UAssetToolsImpl::GetImportExtensionPermissionList

Source/Developer/AssetTools/Private/AssetTools.h, строка 148 · prototype

```
const TSharedRef<FNamePermissionList> & UAssetToolsImpl::GetImportExtensionPermissionList() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934078)

<a id="sym-934206"></a>

## UAssetToolsImpl::IsImportExtensionAllowed

Source/Developer/AssetTools/Private/AssetTools.h, строка 149 · prototype

```
bool UAssetToolsImpl::IsImportExtensionAllowed(const FStringView & Extension) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934079)

<a id="sym-934207"></a>

## UAssetToolsImpl::GetAllowedBlueprintTypes

Source/Developer/AssetTools/Private/AssetTools.h, строка 150 · prototype

```
TSet<EBlueprintType> & UAssetToolsImpl::GetAllowedBlueprintTypes()
```

[Разбор связанной реализации](symbols-0935.md#sym-934080)

<a id="sym-934208"></a>

## UAssetToolsImpl::GetFolderPermissionList

Source/Developer/AssetTools/Private/AssetTools.h, строка 151 · prototype

```
TSharedRef<FPathPermissionList> & UAssetToolsImpl::GetFolderPermissionList()
```

[Разбор связанной реализации](symbols-0935.md#sym-934084)

<a id="sym-934209"></a>

## UAssetToolsImpl::GetWritableFolderPermissionList

Source/Developer/AssetTools/Private/AssetTools.h, строка 152 · prototype

```
TSharedRef<FPathPermissionList> & UAssetToolsImpl::GetWritableFolderPermissionList()
```

[Разбор связанной реализации](symbols-0935.md#sym-934085)

<a id="sym-934210"></a>

## UAssetToolsImpl::IsAssetVisible

Source/Developer/AssetTools/Private/AssetTools.h, строка 153 · prototype

```
bool UAssetToolsImpl::IsAssetVisible(const FAssetData & AssetData,bool bCheckAliases=true) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934086)

<a id="sym-934211"></a>

## UAssetToolsImpl::IsAssetReadOnly

Source/Developer/AssetTools/Private/AssetTools.h, строка 154 · prototype

```
bool UAssetToolsImpl::IsAssetReadOnly(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934087)

<a id="sym-934212"></a>

## UAssetToolsImpl::FindAssetByVersePath

Source/Developer/AssetTools/Private/AssetTools.h, строка 155 · prototype

```
FAssetData UAssetToolsImpl::FindAssetByVersePath(const UE::Core::FVersePath & VersePath,bool bIncludeOnlyOnDiskAssets=false,bool bSkipARFilteredAssets=true) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934088)

<a id="sym-934213"></a>

## UAssetToolsImpl::ShowingContentVersePath

Source/Developer/AssetTools/Private/AssetTools.h, строка 156 · prototype

```
bool UAssetToolsImpl::ShowingContentVersePath() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934093)

<a id="sym-934214"></a>

## UAssetToolsImpl::GetOnShowingContentVersePath

Source/Developer/AssetTools/Private/AssetTools.h, строка 157 · prototype

```
UE::AssetTools::FShowingContentVersePath & UAssetToolsImpl::GetOnShowingContentVersePath()
```

[Разбор связанной реализации](symbols-0935.md#sym-934094)

<a id="sym-934215"></a>

## UAssetToolsImpl::GetUserFacingPluginName

Source/Developer/AssetTools/Private/AssetTools.h, строка 158 · prototype

```
const FString & UAssetToolsImpl::GetUserFacingPluginName(const IPlugin & Plugin) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934095)

<a id="sym-934216"></a>

## UAssetToolsImpl::GetUserFacingPluginName

Source/Developer/AssetTools/Private/AssetTools.h, строка 159 · prototype

```
FString UAssetToolsImpl::GetUserFacingPluginName(FStringView PluginName) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934096)

<a id="sym-934217"></a>

## UAssetToolsImpl::GetUserFacingLongPackagePath

Source/Developer/AssetTools/Private/AssetTools.h, строка 160 · prototype

```
FString UAssetToolsImpl::GetUserFacingLongPackagePath(FStringView LongPackagePath) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934097)

<a id="sym-934218"></a>

## UAssetToolsImpl::GetUserFacingLongPackageName

Source/Developer/AssetTools/Private/AssetTools.h, строка 161 · prototype

```
FString UAssetToolsImpl::GetUserFacingLongPackageName(FName PackageName) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934098)

<a id="sym-934219"></a>

## UAssetToolsImpl::GetUserFacingLongPackageNames

Source/Developer/AssetTools/Private/AssetTools.h, строка 162 · prototype

```
TArray<FString> UAssetToolsImpl::GetUserFacingLongPackageNames(TConstArrayView<FName> PackageNames) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934099)

<a id="sym-934220"></a>

## UAssetToolsImpl::GetUserFacingObjectPath

Source/Developer/AssetTools/Private/AssetTools.h, строка 163 · prototype

```
FString UAssetToolsImpl::GetUserFacingObjectPath(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934100)

<a id="sym-934221"></a>

## UAssetToolsImpl::GetUserFacingObjectPaths

Source/Developer/AssetTools/Private/AssetTools.h, строка 164 · prototype

```
TArray<FString> UAssetToolsImpl::GetUserFacingObjectPaths(TConstArrayView<FSoftObjectPath> ObjectPaths) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934101)

<a id="sym-934222"></a>

## UAssetToolsImpl::GetUserFacingLongPackageName

Source/Developer/AssetTools/Private/AssetTools.h, строка 165 · prototype

```
FString UAssetToolsImpl::GetUserFacingLongPackageName(const UPackage & Package) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934102)

<a id="sym-934223"></a>

## UAssetToolsImpl::GetUserFacingLongPackageNames

Source/Developer/AssetTools/Private/AssetTools.h, строка 166 · prototype

```
TArray<FString> UAssetToolsImpl::GetUserFacingLongPackageNames(TConstArrayView<const UPackage * > Packages) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934103)

<a id="sym-934224"></a>

## UAssetToolsImpl::GetUserFacingFullName

Source/Developer/AssetTools/Private/AssetTools.h, строка 167 · prototype

```
FString UAssetToolsImpl::GetUserFacingFullName(const UObject & Object) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934104)

<a id="sym-934225"></a>

## UAssetToolsImpl::GetUserFacingPathName

Source/Developer/AssetTools/Private/AssetTools.h, строка 168 · prototype

```
FString UAssetToolsImpl::GetUserFacingPathName(const UObject & Object) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934105)

<a id="sym-934226"></a>

## UAssetToolsImpl::GetUserFacingFullName

Source/Developer/AssetTools/Private/AssetTools.h, строка 169 · prototype

```
FString UAssetToolsImpl::GetUserFacingFullName(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934106)

<a id="sym-934227"></a>

## UAssetToolsImpl::GetUserFacingPathName

Source/Developer/AssetTools/Private/AssetTools.h, строка 170 · prototype

```
FString UAssetToolsImpl::GetUserFacingPathName(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934107)

<a id="sym-934228"></a>

## UAssetToolsImpl::AllPassWritableFolderFilter

Source/Developer/AssetTools/Private/AssetTools.h, строка 171 · prototype

```
bool UAssetToolsImpl::AllPassWritableFolderFilter(const TArray<FString> & InPaths) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934108)

<a id="sym-934229"></a>

## UAssetToolsImpl::NotifyBlockedByWritableFolderFilter

Source/Developer/AssetTools/Private/AssetTools.h, строка 172 · prototype

```
void UAssetToolsImpl::NotifyBlockedByWritableFolderFilter() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934109)

<a id="sym-934230"></a>

## UAssetToolsImpl::IsNameAllowed

Source/Developer/AssetTools/Private/AssetTools.h, строка 173 · prototype

```
bool UAssetToolsImpl::IsNameAllowed(const FString & Name,FText * OutErrorMessage=nullptr) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934110)

<a id="sym-934231"></a>

## UAssetToolsImpl::RegisterIsNameAllowedDelegate

Source/Developer/AssetTools/Private/AssetTools.h, строка 174 · prototype

```
void UAssetToolsImpl::RegisterIsNameAllowedDelegate(const FName OwnerName,FIsNameAllowed Delegate)
```

[Разбор связанной реализации](symbols-0935.md#sym-934111)

<a id="sym-934232"></a>

## UAssetToolsImpl::UnregisterIsNameAllowedDelegate

Source/Developer/AssetTools/Private/AssetTools.h, строка 175 · prototype

```
void UAssetToolsImpl::UnregisterIsNameAllowedDelegate(const FName OwnerName)
```

[Разбор связанной реализации](symbols-0935.md#sym-934112)

<a id="sym-934233"></a>

## UAssetToolsImpl::IsObjectPathAllowed

Source/Developer/AssetTools/Private/AssetTools.h, строка 176 · prototype

```
bool UAssetToolsImpl::IsObjectPathAllowed(const FString & FullPathWithName,FText * OutErrorMessage=nullptr) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934113)

<a id="sym-934234"></a>

## UAssetToolsImpl::RegisterIsObjectPathAllowedDelegate

Source/Developer/AssetTools/Private/AssetTools.h, строка 177 · prototype

```
void UAssetToolsImpl::RegisterIsObjectPathAllowedDelegate(const FName OwnerName,FIsObjectPathAllowed Delegate)
```

[Разбор связанной реализации](symbols-0935.md#sym-934114)

<a id="sym-934235"></a>

## UAssetToolsImpl::UnregisterIsObjectPathAllowedDelegate

Source/Developer/AssetTools/Private/AssetTools.h, строка 178 · prototype

```
void UAssetToolsImpl::UnregisterIsObjectPathAllowedDelegate(const FName OwnerName)
```

[Разбор связанной реализации](symbols-0935.md#sym-934115)

<a id="sym-934236"></a>

## UAssetToolsImpl::SanitizeName

Source/Developer/AssetTools/Private/AssetTools.h, строка 179 · prototype

```
bool UAssetToolsImpl::SanitizeName(FString & NameToSanitize)
```

[Разбор связанной реализации](symbols-0935.md#sym-934116)

<a id="sym-934237"></a>

## UAssetToolsImpl::RegisterSanitizeNameDelegate

Source/Developer/AssetTools/Private/AssetTools.h, строка 180 · prototype

```
void UAssetToolsImpl::RegisterSanitizeNameDelegate(const FName OwnerName,FSanitizeName Delegate)
```

[Разбор связанной реализации](symbols-0935.md#sym-934117)

<a id="sym-934238"></a>

## UAssetToolsImpl::UnregisterSanitizeNameDelegate

Source/Developer/AssetTools/Private/AssetTools.h, строка 181 · prototype

```
void UAssetToolsImpl::UnregisterSanitizeNameDelegate(const FName OwnerName)
```

[Разбор связанной реализации](symbols-0935.md#sym-934118)

<a id="sym-934239"></a>

## UAssetToolsImpl::GetDefaultAssetNameForClass

Source/Developer/AssetTools/Private/AssetTools.h, строка 182 · prototype

```
TOptional<FString> UAssetToolsImpl::GetDefaultAssetNameForClass(const UClass * Class,const UFactory * Factory,const UObject * SourceObject)
```

[Разбор связанной реализации](symbols-0935.md#sym-934119)

<a id="sym-934240"></a>

## UAssetToolsImpl::RegisterDefaultAssetNameForClass

Source/Developer/AssetTools/Private/AssetTools.h, строка 183 · prototype

```
void UAssetToolsImpl::RegisterDefaultAssetNameForClass(const UClass * Class,const FString & DefaultName)
```

[Разбор связанной реализации](symbols-0935.md#sym-934120)

<a id="sym-934241"></a>

## UAssetToolsImpl::UnregisterDefaultAssetNameForClass

Source/Developer/AssetTools/Private/AssetTools.h, строка 184 · prototype

```
void UAssetToolsImpl::UnregisterDefaultAssetNameForClass(const UClass * Class)
```

[Разбор связанной реализации](symbols-0935.md#sym-934121)

<a id="sym-934242"></a>

## UAssetToolsImpl::RegisterCanMigrateAsset

Source/Developer/AssetTools/Private/AssetTools.h, строка 185 · prototype

```
void UAssetToolsImpl::RegisterCanMigrateAsset(const FName OwnerName,UE::AssetTools::FCanMigrateAsset Delegate)
```

[Разбор связанной реализации](symbols-0935.md#sym-934122)

<a id="sym-934243"></a>

## UAssetToolsImpl::UnregisterCanMigrateAsset

Source/Developer/AssetTools/Private/AssetTools.h, строка 186 · prototype

```
void UAssetToolsImpl::UnregisterCanMigrateAsset(const FName OwnerName)
```

[Разбор связанной реализации](symbols-0935.md#sym-934123)

<a id="sym-934244"></a>

## UAssetToolsImpl::CanAssetBePublic

Source/Developer/AssetTools/Private/AssetTools.h, строка 187 · prototype

```
bool UAssetToolsImpl::CanAssetBePublic(FStringView AssetPath,FText * DisallowReason=nullptr) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934124)

<a id="sym-934245"></a>

## UAssetToolsImpl::RegisterCanAssetBePublic

Source/Developer/AssetTools/Private/AssetTools.h, строка 188 · prototype

```
void UAssetToolsImpl::RegisterCanAssetBePublic(const FName OwnerName,UE::AssetTools::FCanAssetBePublic Delegate)
```

[Разбор связанной реализации](symbols-0935.md#sym-934125)

<a id="sym-934246"></a>

## UAssetToolsImpl::UnregisterCanAssetBePublic

Source/Developer/AssetTools/Private/AssetTools.h, строка 189 · prototype

```
void UAssetToolsImpl::UnregisterCanAssetBePublic(const FName OwnerName)
```

[Разбор связанной реализации](symbols-0935.md#sym-934126)

<a id="sym-934247"></a>

## UAssetToolsImpl::SyncBrowserToAssets

Source/Developer/AssetTools/Private/AssetTools.h, строка 191 · prototype

```
void UAssetToolsImpl::SyncBrowserToAssets(const TArray<UObject * > & AssetsToSync)
```

[Разбор связанной реализации](symbols-0935.md#sym-934051)

<a id="sym-934248"></a>

## UAssetToolsImpl::SyncBrowserToAssets

Source/Developer/AssetTools/Private/AssetTools.h, строка 192 · prototype

```
void UAssetToolsImpl::SyncBrowserToAssets(const TArray<FAssetData> & AssetsToSync)
```

[Разбор связанной реализации](symbols-0935.md#sym-934052)

<a id="sym-934249"></a>

## UAssetToolsImpl::Get

Source/Developer/AssetTools/Private/AssetTools.h, строка 196 · prototype

```
UAssetToolsImpl & UAssetToolsImpl::Get()
```

[Разбор связанной реализации](symbols-0935.md#sym-934050)

Комментарий исходника

```
Gets the asset tools singleton as a FAssetTools for asset tools module use
```

<a id="sym-934250"></a>

## UAssetToolsImpl::CanShowDialogs

Source/Developer/AssetTools/Private/AssetTools.h, строка 208 · prototype

```
bool UAssetToolsImpl::CanShowDialogs()
```

[Разбор связанной реализации](symbols-0934.md#sym-934000)

Комментарий исходника

```
Check if the Application can currently show dialogs, meaning the App is attended, Slate is initialized and we are not running an unattended or automation scripts
```

<a id="sym-934251"></a>

## UAssetToolsImpl::GenerateAdvancedCopyDestinationPackageName

Source/Developer/AssetTools/Private/AssetTools.h, строка 210 · prototype

```
FString UAssetToolsImpl::GenerateAdvancedCopyDestinationPackageName(const FString & SourcePackage,const FString & SourcePath,const FString & DestinationFolder)
```

[Разбор связанной реализации](symbols-0935.md#sym-934001)

<a id="sym-934252"></a>

## UAssetToolsImpl::CheckForDeletedPackage

Source/Developer/AssetTools/Private/AssetTools.h, строка 213 · prototype

```
bool UAssetToolsImpl::CheckForDeletedPackage(const UPackage * Package) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934053)

Комментарий исходника

```
Checks to see if a package is marked for delete, then asks the user if they would like to check in the deleted file before they can continue. Returns true when it is safe to proceed.
```

<a id="sym-934253"></a>

## UAssetToolsImpl::CanCreateAsset

Source/Developer/AssetTools/Private/AssetTools.h, строка 216 · prototype

```
bool UAssetToolsImpl::CanCreateAsset(const FString & AssetName,const FString & PackageName,const FText & OperationText,bool bOverwriteExisting) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934054)

Комментарий исходника

```
Returns true if the supplied Asset name and package are currently valid for creation.
```

<a id="sym-934254"></a>

## UAssetToolsImpl::PerformMigratePackages

Source/Developer/AssetTools/Private/AssetTools.h, строка 219 · prototype

```
void UAssetToolsImpl::PerformMigratePackages(const TArray<FName> & PackageNamesToMigrate,const FString & DestinationPath,const FMigrationOptions & Options,TSet<FName> AllDependenciesToMigrate,TSet<FName> ExcludedDependencies,bool bSanitizeInputs) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934057)

Комментарий исходника

```
Begins the package migration, after assets have been discovered
```

<a id="sym-934255"></a>

## UAssetToolsImpl::CanMigratePackage

Source/Developer/AssetTools/Private/AssetTools.h, строка 222 · prototype

```
bool UAssetToolsImpl::CanMigratePackage(FName PackageName) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934062)

Комментарий исходника

```
Check if an asset can migrated
```

<a id="sym-934256"></a>

## UAssetToolsImpl::ExpandAssetsAndFoldersToJustAssets

Source/Developer/AssetTools/Private/AssetTools.h, строка 224 · prototype

```
TArray<FName> UAssetToolsImpl::ExpandAssetsAndFoldersToJustAssets(TArray<FName> SelectedAssetAndFolderNames) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934071)

<a id="sym-934257"></a>

## UAssetToolsImpl::PerformAdvancedCopyPackages

Source/Developer/AssetTools/Private/AssetTools.h, строка 227 · prototype

```
void UAssetToolsImpl::PerformAdvancedCopyPackages(TArray<FName> SelectedPackageNames,FString TargetPath,FAdvancedCopyCompletedEvent OnCopyComplete) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934072)

Комментарий исходника

```
Begins the package advanced copy, after assets have been discovered
```

<a id="sym-934258"></a>

## UAssetToolsImpl::MigratePackages_ReportConfirmed

Source/Developer/AssetTools/Private/AssetTools.h, строка 230 · prototype

```
void UAssetToolsImpl::MigratePackages_ReportConfirmed(TSharedPtr<TArray<ReportPackageData>> PackageDataToMigrate,const FString DestinationPath,TSet<FName> ExcludedDependencies,TMap<FName,TSet<FName>> PackageToExternalObjectPackages,const FMigrationOptions Options) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934058)

Комментарий исходника

```
Copies files after the final list was confirmed
```

<a id="sym-934259"></a>

## UAssetToolsImpl::AdvancedCopyPackages_ReportConfirmed

Source/Developer/AssetTools/Private/AssetTools.h, строка 233 · prototype

```
void UAssetToolsImpl::AdvancedCopyPackages_ReportConfirmed(const FAdvancedCopyParams & CopyParam,const TArray<TMap<FString,FString>> & DestinationMap) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934074)

Комментарий исходника

```
Copies files after the final list was confirmed
```

<a id="sym-934260"></a>

## UAssetToolsImpl::RecursiveGetDependencies

Source/Developer/AssetTools/Private/AssetTools.h, строка 236 · prototype

```
void UAssetToolsImpl::RecursiveGetDependencies(const FName & PackageName,TSet<FName> & AllDependencies,TSet<FString> & ExternalObjectsPaths,TSet<FName> & ExcludedDependencies,const TFunction<bool (FName)> & ShouldExcludeFromDependenciesSearch) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934063)

Комментарий исходника

```
Gets the dependencies of the specified package recursively
```

<a id="sym-934261"></a>

## UAssetToolsImpl::RecursiveGetDependenciesAdvanced

Source/Developer/AssetTools/Private/AssetTools.h, строка 239 · prototype

```
void UAssetToolsImpl::RecursiveGetDependenciesAdvanced(const FName & PackageName,FAdvancedCopyParams & CopyParams,TArray<FName> & AllDependencies,TMap<FName,FName> & DependencyMap,const FARCompiledFilter & CompiledExclusionFilter,TArray<FAssetData> & OptionalAssetData) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934064)

Комментарий исходника

```
Gets the dependencies of the specified package recursively while omitting things that don't pass the FARFilter passed in from FAdvancedCopyParams
```

<a id="sym-934262"></a>

## UAssetToolsImpl::OnNewImportRecord

Source/Developer/AssetTools/Private/AssetTools.h, строка 242 · prototype

```
void UAssetToolsImpl::OnNewImportRecord(UClass * AssetType,const FString & FileExtension,bool bSucceeded,bool bWasCancelled,const FDateTime & StartTime)
```

[Разбор связанной реализации](symbols-0935.md#sym-934040)

Комментарий исходника

```
Records the time taken for an import and reports it to engine analytics, if available
```

<a id="sym-934263"></a>

## UAssetToolsImpl::OnNewCreateRecord

Source/Developer/AssetTools/Private/AssetTools.h, строка 245 · prototype

```
void UAssetToolsImpl::OnNewCreateRecord(UClass * AssetType,bool bDuplicated)
```

[Разбор связанной реализации](symbols-0935.md#sym-934041)

Комментарий исходника

```
Records what assets users are creating
```

<a id="sym-934264"></a>

## UAssetToolsImpl::ImportAssetsInternal

Source/Developer/AssetTools/Private/AssetTools.h, строка 248 · prototype

```
TArray<UObject * > UAssetToolsImpl::ImportAssetsInternal(const TArray<FString> & Files,const FString & RootDestinationPath,TArray<TPair<FString,FString>> * FilesAndDestinationsPtr,const FAssetImportParams & ImportParams) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934042)

Комментарий исходника

```
Internal method that performs the actual asset importing
```

<a id="sym-934265"></a>

## UAssetToolsImpl::ExportAssetsInternal

Source/Developer/AssetTools/Private/AssetTools.h, строка 251 · prototype

```
void UAssetToolsImpl::ExportAssetsInternal(const TArray<UObject * > & ObjectsToExport,bool bPromptIndividualFilenames,bool bSaveAsCleanFilename,const FString & ExportPath) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934048)

Комментарий исходника

```
Internal method to export assets.  If no export path is created a user will be prompted for one.  if bPromptIndividualFilenames is true a user will be asked per file. if bSaveAsCleanFilename is true the file will be saved as the clean filename
```

<a id="sym-934266"></a>

## UAssetToolsImpl::PerformDuplicateAsset

Source/Developer/AssetTools/Private/AssetTools.h, строка 253 · prototype

```
UObject * UAssetToolsImpl::PerformDuplicateAsset(const FString & AssetName,const FString & PackagePath,UObject * OriginalObject,bool bWithDialog)
```

[Разбор связанной реализации](symbols-0934.md#sym-933994)

<a id="sym-934267"></a>

## UAssetToolsImpl::AddSubContentDenyList

Source/Developer/AssetTools/Private/AssetTools.h, строка 259 · prototype

```
void UAssetToolsImpl::AddSubContentDenyList(const FString & InMount)
```

[Разбор связанной реализации](symbols-0935.md#sym-934081)

Комментарий исходника

```
Add sub content deny list filter for a new mount point
@param InMount The mount point
```

<a id="sym-934268"></a>

## UAssetToolsImpl::OnContentPathMounted

Source/Developer/AssetTools/Private/AssetTools.h, строка 262 · prototype

```
void UAssetToolsImpl::OnContentPathMounted(const FString & InAssetPath,const FString & FileSystemPath)
```

[Разбор связанной реализации](symbols-0935.md#sym-934082)

Комментарий исходника

```
Called when a new mount is added to add the proper sub content deny list to it.
```

<a id="sym-934269"></a>

## UAssetToolsImpl::ImportAssetsWithDialogImplementation

Source/Developer/AssetTools/Private/AssetTools.h, строка 265 · prototype

```
TArray<UObject * > UAssetToolsImpl::ImportAssetsWithDialogImplementation(const FString & DestinationPath,bool bAllowAsyncImport)
```

[Разбор связанной реализации](symbols-0935.md#sym-934083)

Комментарий исходника

```
Implementation for the import with dialog functions
```

<a id="sym-934270"></a>

## UAssetToolsImpl::SyncAssetTypesToAssetDefinitions

Source/Developer/AssetTools/Private/AssetTools.h, строка 268 · prototype

```
void UAssetToolsImpl::SyncAssetTypesToAssetDefinitions()
```

[Разбор связанной реализации](symbols-0934.md#sym-933966)

Комментарий исходника

```
Make sure we're not syncing
```

<a id="sym-934271"></a>

## UAssetToolsImpl::RemoveAssetTypeActionBySupportedClass

Source/Developer/AssetTools/Private/AssetTools.h, строка 271 · prototype

```
void UAssetToolsImpl::RemoveAssetTypeActionBySupportedClass(const UClass * SupportedClass)
```

[Разбор связанной реализации](symbols-0934.md#sym-933964)

Комментарий исходника

```
Helper to remove an entry AssetTypeActionsList given a class returned by GetSupportedClass
```

<a id="sym-934272"></a>

## UAssetToolsImpl::CreateAssetAsync_OnComplete

Source/Developer/AssetTools/Private/AssetTools.h, строка 274 · prototype

```
void UAssetToolsImpl::CreateAssetAsync_OnComplete(UFactory * Factory,TStrongObjectPtr<UPackage> Package,UClass * AssetClass,FString AssetName,EObjectFlags Flags,FName CallingContext,FString PackageName,FAssetCreateComplete OnComplete,FAssetCreateCancelled OnCancelled)
```

[Разбор связанной реализации](symbols-0934.md#sym-933985)

Комментарий исходника

```
Called when async asset creation is completed successfully.
```

<a id="sym-934273"></a>

## UAssetToolsImpl::CreateAssetWithDialogAsync_OnComplete

Source/Developer/AssetTools/Private/AssetTools.h, строка 278 · prototype

```
void UAssetToolsImpl::CreateAssetWithDialogAsync_OnComplete(UFactory * Factory,UClass * AssetClass,FName CallingContext,FString SaveObjectPath,FAssetCreateComplete OnComplete,FAssetCreateCancelled OnCancelled)
```

[Разбор связанной реализации](symbols-0934.md#sym-933990)

Комментарий исходника

```
Called when async asset creation with a file location picker dialog is completed successfully.
```

<a id="sym-934274"></a>

## FAssetToolsConsoleCommands::FAssetToolsConsoleCommands

Source/Developer/AssetTools/Private/AssetToolsConsoleCommands.h, строка 18 · function

```
FAssetToolsConsoleCommands::FAssetToolsConsoleCommands(const FAssetToolsModule & InModule)
```

AST · строки 18–24

```
19 Инициализирует — : Module(InModule)
24 Пустое тело функции.
```

<a id="sym-934275"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/AssetTools/Private/AssetToolsLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAssetTools,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-934276"></a>

## IMPLEMENT_MODULE

Source/Developer/AssetTools/Private/AssetToolsModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FAssetToolsModule,AssetTools)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-934277"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/AssetTools/Private/AssetToolsModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogAssetTools)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-934278"></a>

## FAssetToolsModule::StartupModule

Source/Developer/AssetTools/Private/AssetToolsModule.cpp, строка 13 · function

```
void FAssetToolsModule::StartupModule()
```

AST · строки 13–24

```
15 Записывает в ConsoleCommands значение new FAssetToolsConsoleCommands(*this)
17 Записывает в AssetToolsPtr значение MakeWeakObjectPtr(const_cast<UAssetToolsImpl*>(GetDefault<UAssetToolsImpl>()))
20 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
21 Объявляет — FMessageLogInitializationOptions InitOptions;
22 Записывает в InitOptions.bShowPages значение true
23 Вызывает MessageLogModule.RegisterLogListing("AssetTools", NSLOCTEXT("AssetTools", "AssetToolsLogLabel", "Asset Tools"), InitOptions)
```

<a id="sym-934279"></a>

## FAssetToolsModule::ShutdownModule

Source/Developer/AssetTools/Private/AssetToolsModule.cpp, строка 26 · function

```
void FAssetToolsModule::ShutdownModule()
```

AST · строки 26–42

```
28 Записывает в AssetToolsPtr значение nullptr
30 Если (ConsoleCommands != NULL)
32   Операция — delete ConsoleCommands
33   Записывает в ConsoleCommands значение NULL
36 Если (FModuleManager::Get().IsModuleLoaded("MessageLog"))
39   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::GetModuleChecked<FMessageLogModule>("MessageLog");
40   Вызывает MessageLogModule.UnregisterLogListing("AssetTools")
```

<a id="sym-934280"></a>

## FAssetToolsModule::Get

Source/Developer/AssetTools/Private/AssetToolsModule.cpp, строка 44 · function

```
IAssetTools & FAssetToolsModule::Get() const
```

Границы Ctags · строки 44–47

```
46 Возвращает *AssetToolsPtr
```

<a id="sym-934281"></a>

## FAssetTypeActions_AnimBoneCompressionSettings::OpenAssetEditor

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimBoneCompressionSettings.cpp, строка 15 · function

```
void FAssetTypeActions_AnimBoneCompressionSettings::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor)
```

AST · строки 15–29

```
17 Объявляет — TSharedRef<FSimpleAssetEditor> AssetEditor = FSimpleAssetEditor::CreateEditor(EToolkitMode::Standalone, EditWithinLevelEditor, InObjects);
19 Объявляет — auto SettingAssets = GetTypedWeakObjectPtrs<UAnimBoneCompressionSettings>(InObjects);
20 Если (SettingAssets.Num() == 1)
22   Объявляет — TSharedPtr<class FUICommandList> PluginCommands = MakeShareable(new FUICommandList);
23   Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
24   Вызывает ToolbarExtender->AddToolBarExtension("Asset", EExtensionHook::After, PluginCommands, FToolBarExtensionDelegate::CreateRaw(this, &FAssetTypeActions_AnimBoneCompressionSettings::AddToolbarExtension, SettingAssets[0]))
25   Вызывает AssetEditor->AddToolbarExtender(ToolbarExtender)
27   Вызывает AssetEditor->RegenerateMenusAndToolbars()
```

<a id="sym-934282"></a>

## FAssetTypeActions_AnimBoneCompressionSettings::AddToolbarExtension

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimBoneCompressionSettings.cpp, строка 31 · function

```
void FAssetTypeActions_AnimBoneCompressionSettings::AddToolbarExtension(FToolBarBuilder & Builder,TWeakObjectPtr<UAnimBoneCompressionSettings> BoneSettings)
```

AST · строки 31–44

```
33 Вызывает Builder.BeginSection("Compress")
34 Вызывает Builder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &FAssetTypeActions_AnimBoneCompressionSettings::ExecuteCompression, BoneSettings) ), NAME_None, LOCTEXT("AnimBoneCompressionSettings_Compress", "Compress"), LOCTEXT("AnimBoneCompressionSettings_CompressTooltip", "All animation sequences that use these settings will be compressed."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.ApplyCompression") )
43 Вызывает Builder.EndSection()
```

<a id="sym-934283"></a>

## FAssetTypeActions_AnimBoneCompressionSettings::GetActions

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimBoneCompressionSettings.cpp, строка 46 · function

```
void FAssetTypeActions_AnimBoneCompressionSettings::GetActions(const TArray<UObject * > & InObjects,FMenuBuilder & MenuBuilder)
```

AST · строки 46–63

```
48 Объявляет — auto SettingAssets = GetTypedWeakObjectPtrs<UAnimBoneCompressionSettings>(InObjects);
50 Если (SettingAssets.Num() != 1)
52   Завершает вызов без значения
55 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AnimBoneCompressionSettings_Compress", "Compress"), LOCTEXT("AnimBoneCompressionSettings_CompressTooltip", "All animation sequences that use these settings will be compressed."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.ApplyCompression.Small"), FUIAction( FExecuteAction::CreateSP(this, &FAssetTypeActions_AnimBoneCompressionSettings::ExecuteCompression, SettingAssets[0]) ) )
```

<a id="sym-934284"></a>

## FAssetTypeActions_AnimBoneCompressionSettings::ExecuteCompression

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimBoneCompressionSettings.cpp, строка 65 · function

```
void FAssetTypeActions_AnimBoneCompressionSettings::ExecuteCompression(TWeakObjectPtr<UAnimBoneCompressionSettings> BoneSettings)
```

AST · строки 65–113

```
67 Если (!BoneSettings.IsValid())
69   Завершает вызов без значения
72 Объявляет — UAnimBoneCompressionSettings* Settings = BoneSettings.Get();
74 Объявляет — TArray<UAnimSequence*> AnimSeqsToRecompress;
75 Цикл — for (TObjectIterator<UAnimSequence> It; It; ++It)
77   Объявляет — UAnimSequence* AnimSeq = *It;
78   Если (AnimSeq->GetOutermost() == GetTransientPackage())
80     Переходит к следующей итерации — continue;
83   Если (AnimSeq->BoneCompressionSettings == Settings)
85     Вызывает AnimSeqsToRecompress.Add(AnimSeq)
89 Если (AnimSeqsToRecompress.Num() == 0)
91   Завершает вызов без значения
94 Объявляет — FFormatNamedArguments Arguments;
95 Вызывает Arguments.Add(TEXT("NumAnimSequences"), FText::AsNumber(AnimSeqsToRecompress.Num()))
96 Объявляет — FText DialogText = FText::Format(LOCTEXT("AnimBoneCompressionSettings_CompressWarningText", "{NumAnimSequences} animation sequences are about to compress."), Arguments);
97 Объявляет — FText DialogTitle = LOCTEXT("AnimBoneCompressionSettings_CompressWarning", "Warning");
98 Объявляет — const EAppReturnType::Type DlgResult = FMessageDialog::Open(EAppMsgType::OkCancel, DialogText, DialogTitle);
99 Если (DlgResult != EAppReturnType::Ok)
101   Завершает вызов без значения
104 Объявляет — const FText StatusText = FText::Format(LOCTEXT("AnimBoneCompressionSettings_Compressing", "Compressing '{0}' animations"), FText::AsNumber(AnimSeqsToRecompress.Num()));
105 Объявляет — FScopedSlowTask LoadingAnimSlowTask(static_cast<float>(AnimSeqsToRecompress.Num()), StatusText);
106 Вызывает LoadingAnimSlowTask.MakeDialog()
108 Перебор — for (UAnimSequence* AnimSeq : AnimSeqsToRecompress)
110   Вызывает LoadingAnimSlowTask.EnterProgressFrame()
111   Вызывает AnimSeq->CacheDerivedDataForCurrentPlatform()
```

<a id="sym-934285"></a>

## FAssetTypeActions_AnimBoneCompressionSettings::GetSubMenus

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimBoneCompressionSettings.cpp, строка 115 · function

```
const TArray<FText> & FAssetTypeActions_AnimBoneCompressionSettings::GetSubMenus() const
```

Границы Ctags · строки 115–122

```
117 Объявляет — static const TArray<FText> SubMenus { LOCTEXT("AnimAdvancedSubMenu", "Advanced") };
121 Возвращает SubMenus
```

<a id="sym-934286"></a>

## FAssetTypeActions_AnimBoneCompressionSettings::GetName

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimBoneCompressionSettings.h, строка 13 · function

```
FText FAssetTypeActions_AnimBoneCompressionSettings::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AnimBoneCompressionSettings", "Bone Compression Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AnimBoneCompressionSettings", "Bone Compression Settings")
```

<a id="sym-934287"></a>

## FAssetTypeActions_AnimBoneCompressionSettings::GetTypeColor

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimBoneCompressionSettings.h, строка 14 · function

```
FColor FAssetTypeActions_AnimBoneCompressionSettings::GetTypeColor() const
```

Возвращает результат FColor с аргументами 255, 255, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает FColor(255, 255, 0)
```

<a id="sym-934288"></a>

## FAssetTypeActions_AnimBoneCompressionSettings::GetSupportedClass

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimBoneCompressionSettings.h, строка 15 · function

```
UClass * FAssetTypeActions_AnimBoneCompressionSettings::GetSupportedClass() const
```

Возвращает результат UAnimBoneCompressionSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UAnimBoneCompressionSettings::StaticClass()
```

<a id="sym-934289"></a>

## FAssetTypeActions_AnimBoneCompressionSettings::CanFilter

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimBoneCompressionSettings.h, строка 16 · function

```
bool FAssetTypeActions_AnimBoneCompressionSettings::CanFilter()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-934290"></a>

## FAssetTypeActions_AnimBoneCompressionSettings::GetCategories

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimBoneCompressionSettings.h, строка 17 · function

```
uint32 FAssetTypeActions_AnimBoneCompressionSettings::GetCategories()
```

AST · строки 17–17

```
17 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-934291"></a>

## FAssetTypeActions_AnimBoneCompressionSettings::GetSubMenus

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimBoneCompressionSettings.h, строка 18 · prototype

```
const TArray<FText> & FAssetTypeActions_AnimBoneCompressionSettings::GetSubMenus() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934285)

<a id="sym-934292"></a>

## FAssetTypeActions_AnimBoneCompressionSettings::OpenAssetEditor

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimBoneCompressionSettings.h, строка 20 · prototype

```
void FAssetTypeActions_AnimBoneCompressionSettings::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0935.md#sym-934281)

<a id="sym-934293"></a>

## FAssetTypeActions_AnimBoneCompressionSettings::GetActions

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimBoneCompressionSettings.h, строка 22 · prototype

```
void FAssetTypeActions_AnimBoneCompressionSettings::GetActions(const TArray<UObject * > & InObjects,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0935.md#sym-934283)

<a id="sym-934294"></a>

## FAssetTypeActions_AnimBoneCompressionSettings::AddToolbarExtension

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimBoneCompressionSettings.h, строка 25 · prototype

```
void FAssetTypeActions_AnimBoneCompressionSettings::AddToolbarExtension(FToolBarBuilder & Builder,TWeakObjectPtr<UAnimBoneCompressionSettings> BoneSettings)
```

[Разбор связанной реализации](symbols-0935.md#sym-934282)

<a id="sym-934295"></a>

## FAssetTypeActions_AnimBoneCompressionSettings::ExecuteCompression

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimBoneCompressionSettings.h, строка 26 · prototype

```
void FAssetTypeActions_AnimBoneCompressionSettings::ExecuteCompression(TWeakObjectPtr<UAnimBoneCompressionSettings> BoneSettings)
```

[Разбор связанной реализации](symbols-0935.md#sym-934284)

<a id="sym-934296"></a>

## FAssetTypeActions_AnimCurveCompressionSettings::OpenAssetEditor

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimCurveCompressionSettings.cpp, строка 13 · function

```
void FAssetTypeActions_AnimCurveCompressionSettings::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor)
```

AST · строки 13–27

```
15 Объявляет — TSharedRef<FSimpleAssetEditor> AssetEditor = FSimpleAssetEditor::CreateEditor(EToolkitMode::Standalone, EditWithinLevelEditor, InObjects);
17 Объявляет — auto SettingAssets = GetTypedWeakObjectPtrs<UAnimCurveCompressionSettings>(InObjects);
18 Если (SettingAssets.Num() == 1)
20   Объявляет — TSharedPtr<class FUICommandList> PluginCommands = MakeShareable(new FUICommandList);
21   Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
22   Вызывает ToolbarExtender->AddToolBarExtension("Asset", EExtensionHook::After, PluginCommands, FToolBarExtensionDelegate::CreateRaw(this, &FAssetTypeActions_AnimCurveCompressionSettings::AddToolbarExtension, SettingAssets[0]))
23   Вызывает AssetEditor->AddToolbarExtender(ToolbarExtender)
25   Вызывает AssetEditor->RegenerateMenusAndToolbars()
```

<a id="sym-934297"></a>

## FAssetTypeActions_AnimCurveCompressionSettings::AddToolbarExtension

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimCurveCompressionSettings.cpp, строка 29 · function

```
void FAssetTypeActions_AnimCurveCompressionSettings::AddToolbarExtension(FToolBarBuilder & Builder,TWeakObjectPtr<UAnimCurveCompressionSettings> CurveSettings)
```

AST · строки 29–42

```
31 Вызывает Builder.BeginSection("Compress")
32 Вызывает Builder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &FAssetTypeActions_AnimCurveCompressionSettings::ExecuteCompression, CurveSettings) ), NAME_None, LOCTEXT("AnimCurveCompressionSettings_Compress", "Compress"), LOCTEXT("AnimCurveCompressionSettings_CompressTooltip", "All animation sequences that use these settings will be compressed."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.ApplyCompression") )
41 Вызывает Builder.EndSection()
```

<a id="sym-934298"></a>

## FAssetTypeActions_AnimCurveCompressionSettings::GetActions

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimCurveCompressionSettings.cpp, строка 44 · function

```
void FAssetTypeActions_AnimCurveCompressionSettings::GetActions(const TArray<UObject * > & InObjects,FToolMenuSection & Section)
```

AST · строки 44–62

```
46 Объявляет — auto SettingAssets = GetTypedWeakObjectPtrs<UAnimCurveCompressionSettings>(InObjects);
48 Если (SettingAssets.Num() != 1)
50   Завершает вызов без значения
53 Вызывает Section.AddMenuEntry( "AnimCurveCompressionSettings_Compress", LOCTEXT("AnimCurveCompressionSettings_Compress", "Compress"), LOCTEXT("AnimCurveCompressionSettings_CompressTooltip", "All animation sequences that use these settings will be compressed."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.ApplyCompression.Small"), FUIAction( FExecuteAction::CreateSP(this, &FAssetTypeActions_AnimCurveCompressionSettings::ExecuteCompression, SettingAssets[0]) ) )
```

<a id="sym-934299"></a>

## FAssetTypeActions_AnimCurveCompressionSettings::ExecuteCompression

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimCurveCompressionSettings.cpp, строка 64 · function

```
void FAssetTypeActions_AnimCurveCompressionSettings::ExecuteCompression(TWeakObjectPtr<UAnimCurveCompressionSettings> CurveSettings)
```

AST · строки 64–112

```
66 Если (!CurveSettings.IsValid())
68   Завершает вызов без значения
71 Объявляет — UAnimCurveCompressionSettings* Settings = CurveSettings.Get();
73 Объявляет — TArray<UAnimSequence*> AnimSeqsToRecompress;
74 Цикл — for (TObjectIterator<UAnimSequence> It; It; ++It)
76   Объявляет — UAnimSequence* AnimSeq = *It;
77   Если (AnimSeq->GetOutermost() == GetTransientPackage())
79     Переходит к следующей итерации — continue;
82   Если (AnimSeq->CurveCompressionSettings == Settings)
84     Вызывает AnimSeqsToRecompress.Add(AnimSeq)
88 Если (AnimSeqsToRecompress.Num() == 0)
90   Завершает вызов без значения
93 Объявляет — FFormatNamedArguments Arguments;
94 Вызывает Arguments.Add(TEXT("NumAnimSequences"), FText::AsNumber(AnimSeqsToRecompress.Num()))
95 Объявляет — FText DialogText = FText::Format(LOCTEXT("AnimCurveCompressionSettings_CompressWarningText", "{NumAnimSequences} animation sequences are about to compress."), Arguments);
96 Объявляет — FText DialogTitle = LOCTEXT("AnimCurveCompressionSettings_CompressWarning", "Warning");
97 Объявляет — const EAppReturnType::Type DlgResult = FMessageDialog::Open(EAppMsgType::OkCancel, DialogText, DialogTitle);
98 Если (DlgResult != EAppReturnType::Ok)
100   Завершает вызов без значения
103 Объявляет — const FText StatusText = FText::Format(LOCTEXT("AnimCurveCompressionSettings_Compressing", "Compressing '{0}' animations"), FText::AsNumber(AnimSeqsToRecompress.Num()));
104 Объявляет — FScopedSlowTask LoadingAnimSlowTask(static_cast<float>(AnimSeqsToRecompress.Num()), StatusText);
105 Вызывает LoadingAnimSlowTask.MakeDialog()
107 Перебор — for (UAnimSequence* AnimSeq : AnimSeqsToRecompress)
109   Вызывает LoadingAnimSlowTask.EnterProgressFrame()
110   Вызывает AnimSeq->CacheDerivedDataForCurrentPlatform()
```

<a id="sym-934300"></a>

## FAssetTypeActions_AnimCurveCompressionSettings::GetSubMenus

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimCurveCompressionSettings.cpp, строка 114 · function

```
const TArray<FText> & FAssetTypeActions_AnimCurveCompressionSettings::GetSubMenus() const
```

Границы Ctags · строки 114–121

```
116 Объявляет — static const TArray<FText> SubMenus { LOCTEXT("AnimAdvancedSubMenu", "Advanced") };
120 Возвращает SubMenus
```

<a id="sym-934301"></a>

## FAssetTypeActions_AnimCurveCompressionSettings::GetName

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimCurveCompressionSettings.h, строка 13 · function

```
FText FAssetTypeActions_AnimCurveCompressionSettings::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AnimCurveCompressionSettings", "Curve Compression Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AnimCurveCompressionSettings", "Curve Compression Settings")
```

<a id="sym-934302"></a>

## FAssetTypeActions_AnimCurveCompressionSettings::GetTypeColor

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimCurveCompressionSettings.h, строка 14 · function

```
FColor FAssetTypeActions_AnimCurveCompressionSettings::GetTypeColor() const
```

Возвращает результат FColor с аргументами 255, 255, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает FColor(255, 255, 0)
```

<a id="sym-934303"></a>

## FAssetTypeActions_AnimCurveCompressionSettings::GetSupportedClass

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimCurveCompressionSettings.h, строка 15 · function

```
UClass * FAssetTypeActions_AnimCurveCompressionSettings::GetSupportedClass() const
```

Возвращает результат UAnimCurveCompressionSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UAnimCurveCompressionSettings::StaticClass()
```

<a id="sym-934304"></a>

## FAssetTypeActions_AnimCurveCompressionSettings::CanFilter

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimCurveCompressionSettings.h, строка 16 · function

```
bool FAssetTypeActions_AnimCurveCompressionSettings::CanFilter()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-934305"></a>

## FAssetTypeActions_AnimCurveCompressionSettings::GetCategories

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimCurveCompressionSettings.h, строка 17 · function

```
uint32 FAssetTypeActions_AnimCurveCompressionSettings::GetCategories()
```

AST · строки 17–17

```
17 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-934306"></a>

## FAssetTypeActions_AnimCurveCompressionSettings::GetSubMenus

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimCurveCompressionSettings.h, строка 18 · prototype

```
const TArray<FText> & FAssetTypeActions_AnimCurveCompressionSettings::GetSubMenus() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934300)

<a id="sym-934307"></a>

## FAssetTypeActions_AnimCurveCompressionSettings::OpenAssetEditor

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimCurveCompressionSettings.h, строка 20 · prototype

```
void FAssetTypeActions_AnimCurveCompressionSettings::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0935.md#sym-934296)

<a id="sym-934308"></a>

## FAssetTypeActions_AnimCurveCompressionSettings::GetActions

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimCurveCompressionSettings.h, строка 22 · prototype

```
void FAssetTypeActions_AnimCurveCompressionSettings::GetActions(const TArray<UObject * > & InObjects,struct FToolMenuSection & Section)
```

[Разбор связанной реализации](symbols-0935.md#sym-934298)

<a id="sym-934309"></a>

## FAssetTypeActions_AnimCurveCompressionSettings::AddToolbarExtension

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimCurveCompressionSettings.h, строка 25 · prototype

```
void FAssetTypeActions_AnimCurveCompressionSettings::AddToolbarExtension(FToolBarBuilder & Builder,TWeakObjectPtr<UAnimCurveCompressionSettings> CurveSettings)
```

[Разбор связанной реализации](symbols-0935.md#sym-934297)

<a id="sym-934310"></a>

## FAssetTypeActions_AnimCurveCompressionSettings::ExecuteCompression

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimCurveCompressionSettings.h, строка 26 · prototype

```
void FAssetTypeActions_AnimCurveCompressionSettings::ExecuteCompression(TWeakObjectPtr<UAnimCurveCompressionSettings> CurveSettings)
```

[Разбор связанной реализации](symbols-0935.md#sym-934299)

<a id="sym-934311"></a>

## FAssetTypeActions_AnimationAsset::GetThumbnailInfo

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimationAsset.cpp, строка 28 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UThumbnailInfo * FAssetTypeActions_AnimationAsset::GetThumbnailInfo(UObject * Asset) const
```

AST · строки 28–39

```
30 Объявляет — UAnimationAsset* Anim = CastChecked<UAnimationAsset>(Asset);
31 Объявляет — UThumbnailInfo* ThumbnailInfo = Anim->ThumbnailInfo;
32 Если (ThumbnailInfo == NULL)
34   Записывает в ThumbnailInfo значение NewObject<USceneThumbnailInfo>(Anim, NAME_None, RF_Transactional)
35   Записывает в Anim->ThumbnailInfo значение ThumbnailInfo
38 Возвращает ThumbnailInfo
```

<a id="sym-934312"></a>

## FAssetTypeActions_AnimationAsset::OpenAnimAssetEditor

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimationAsset.cpp, строка 41 · function

```
void FAssetTypeActions_AnimationAsset::OpenAnimAssetEditor(const TArray<UObject * > & InObjects,bool bForceNewEditor,TSharedPtr<IToolkitHost> EditWithinLevelEditor)
```

AST с фрагментами · строки 41–157

```
43 Объявляет — EToolkitMode::Type Mode = EditWithinLevelEditor.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
45 Ветка препроцессора — #if WITH_EDITOR
47   Объявляет — const UPersonaOptions* PersonaOptions = GetDefault<UPersonaOptions>();
48   Вызывает check(PersonaOptions)
49   Обновляет bForceNewEditor операцией |= с PersonaOptions->bAlwaysOpenAnimationAssetsInNewTab
53 Обновляет bForceNewEditor операцией |= с FSlateApplication::Get().GetModifierKeys().IsShiftDown()
56 Объявляет — TArray<UAnimationAsset*> AnimAssets;
57 Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
59   Если (UAnimationAsset* AnimAsset = Cast<UAnimationAsset>(*ObjIt))
61     Вызывает AnimAssets.Add(AnimAsset)
66 Перебор — for (UAnimationAsset* AnimAsset : AnimAssets)
68   Объявляет — USkeleton* AnimSkeleton = AnimAsset->GetSkeleton();
69   Если (!AnimSkeleton)
71     Объявляет — FText ShouldRetargetMessage = LOCTEXT("ShouldRetargetAnimAsset_Message", "Could not find the skeleton for Anim '{AnimName}' Would you like to choose a new one?");
73     Объявляет — FFormatNamedArguments Arguments;
74     Вызывает Arguments.Add(TEXT("AnimName"), FText::FromString(AnimAsset->GetName()))
76     Если (FMessageDialog::Open(EAppMsgType::YesNo, FText::Format(ShouldRetargetMessage, Arguments)) == EAppReturnType::Yes)
78       Объявляет — TArray<TObjectPtr<UObject>> AssetsToRetarget;
79       Вызывает AssetsToRetarget.Add(AnimAsset)
80       Объявляет — const bool bSkeletonReplaced = ReplaceMissingSkeleton(AssetsToRetarget);
81       Если (!bSkeletonReplaced)
83         Завершает вызов без значения
86     Иначе
88       Завершает вызов без значения
93   Объявляет — const bool bBringToFrontIfOpen = true;
94   Ветка препроцессора — #if WITH_EDITOR
95     Если (IAssetEditorInstance* EditorInstance = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimAsset, bBringToFrontIfOpen))
97       Вызывает EditorInstance->FocusWindow()
99     Фрагмент с неоднозначным синтаксисом — else
103   Объявляет — bool bSingleAsset = AnimAssets.Num() == 1;
104   Объявляет — bool bFoundEditor = false;
105   Если (bSingleAsset && !bForceNewEditor)
108     Объявляет — TArray<UObject*> AllEditedAssets;
109     Ветка препроцессора — #if WITH_EDITOR
110       Записывает в AllEditedAssets значение GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->GetAllEditedAssets()
112     Объявляет — UAnimationAsset* CompatibleEditedAsset = nullptr;
113     Перебор — for (UObject* EditedAsset : AllEditedAssets)
115       Объявляет — UAnimationAsset* EditedAnimAsset = Cast<UAnimationAsset>(EditedAsset);
116       Если (EditedAnimAsset && EditedAnimAsset->GetSkeleton() == AnimAsset->GetSkeleton())
118         Записывает в CompatibleEditedAsset значение EditedAnimAsset
119         Выходит из ближайшего цикла или switch — break;
124     Если (CompatibleEditedAsset)
127       Объявляет — TArray<IAssetEditorInstance*> AssetEditors;
128       Ветка препроцессора — #if WITH_EDITOR
129         Записывает в AssetEditors значение GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorsForAsset(CompatibleEditedAsset)
131       Перебор — for (IAssetEditorInstance* ExistingEditor : AssetEditors)
133         Если (ExistingEditor->GetEditorName() == FName("AnimationEditor"))
136           Объявляет — IAnimationEditor* AnimEditor = static_cast<IAnimationEditor*>(ExistingEditor);
137           Если (AnimEditor->GetPersonaToolkit()->GetSkeleton() == AnimAsset->GetSkeleton())
139             Вызывает AnimEditor->SetAnimationAsset(AnimAsset)
140             Вызывает AnimEditor->FocusWindow()
141             Записывает в bFoundEditor значение true
142             Выходит из ближайшего цикла или switch — break;
150   Если (!bFoundEditor)
152     Объявляет — IAnimationEditorModule& AnimationEditorModule = FModuleManager::LoadModuleChecked<IAnimationEditorModule>("AnimationEditor");
153     Вызывает AnimationEditorModule.CreateAnimationEditor(Mode, EditWithinLevelEditor, AnimAsset)
```

<a id="sym-934313"></a>

## FAssetTypeActions_AnimationAsset::ExecuteOpenInNewWindow

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimationAsset.cpp, строка 159 · function

```
void FAssetTypeActions_AnimationAsset::ExecuteOpenInNewWindow(TArray<TWeakObjectPtr<UAnimationAsset>> Objects)
```

AST · строки 159–165

```
161 Объявляет — TArray<UObject*> ObjectsToSync;
162 Вызывает Algo::Transform(Objects, ObjectsToSync, [](TWeakObjectPtr<UAnimationAsset> Obj) { return Obj.Get(); })
164 Вызывает OpenAnimAssetEditor(ObjectsToSync, true, nullptr)
```

<a id="sym-934314"></a>

## FAssetTypeActions_AnimationAsset::ExecuteOpenInNewWindow::__anon127dfe490102

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimationAsset.cpp, строка 162 · function

```
FAssetTypeActions_AnimationAsset::ExecuteOpenInNewWindow::__anon127dfe490102(TWeakObjectPtr<UAnimationAsset> Obj)
```

Лямбда AST · строки 162–162

```
162 Захват лямбды — []
162 Возвращает Obj.Get()
```

<a id="sym-934315"></a>

## FAssetTypeActions_AnimationAsset::OpenAssetEditor

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimationAsset.cpp, строка 168 · function

```
void FAssetTypeActions_AnimationAsset::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> EditWithinLevelEditor)
```

Передаёт управление OpenAnimAssetEditor с аргументами InObjects, false, EditWithinLevelEditor. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает OpenAnimAssetEditor(InObjects, false, EditWithinLevelEditor)
```

<a id="sym-934316"></a>

## FAssetTypeActions_AnimationAsset::ExecuteFindSkeleton

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimationAsset.cpp, строка 173 · function

```
void FAssetTypeActions_AnimationAsset::ExecuteFindSkeleton(TArray<TWeakObjectPtr<UAnimationAsset>> Objects)
```

AST · строки 173–193

```
175 Объявляет — TArray<UObject*> ObjectsToSync;
176 Цикл — for (auto ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
178   Объявляет — auto Object = (*ObjIt).Get();
179   Если ( Object )
181     Объявляет — USkeleton* Skeleton = Object->GetSkeleton();
182     Если (Skeleton)
184       Вызывает ObjectsToSync.AddUnique(Skeleton)
189 Если ( ObjectsToSync.Num() > 0 )
191   Вызывает FAssetTools::Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-934317"></a>

## FAssetTypeActions_AnimationAsset::ExecuteReplaceSkeleton

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimationAsset.cpp, строка 195 · function

```
void FAssetTypeActions_AnimationAsset::ExecuteReplaceSkeleton(TArray<TWeakObjectPtr<UAnimationAsset>> Objects)
```

AST · строки 195–204

```
197 Объявляет — TArray<TObjectPtr<UObject>> LoadedAnimAssets;
198 Перебор — for (const TWeakObjectPtr<UAnimationAsset>& AnimAsset : Objects)
200   Вызывает LoadedAnimAssets.Add(AnimAsset.Get())
203 Вызывает ReplaceMissingSkeleton(LoadedAnimAssets)
```

<a id="sym-934318"></a>

## FAssetTypeActions_AnimationAsset::ReplaceMissingSkeleton

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_AnimationAsset.cpp, строка 206 · function

```
bool FAssetTypeActions_AnimationAsset::ReplaceMissingSkeleton(TArray<TObjectPtr<UObject>> InAnimationAssets) const
```

AST · строки 206–214

```
209 Объявляет — const TArray<TWeakObjectPtr<UObject>> AnimsToFix = GetTypedWeakObjectPtrs<UObject>(InAnimationAssets);
211 Объявляет — const TSharedPtr<SReplaceMissingSkeletonDialog> PickSkeletonWindow = SNew(SReplaceMissingSkeletonDialog).AnimAssets(AnimsToFix);
212 Объявляет — const bool bWasSkeletonReplaced = PickSkeletonWindow.Get()->ShowModal();
213 Возвращает bWasSkeletonReplaced
```

<a id="sym-934319"></a>

## FAssetTypeActions_Blueprint::GetActions

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_Blueprint.cpp, строка 26 · function

```
void FAssetTypeActions_Blueprint::GetActions(const TArray<UObject * > & InObjects,FToolMenuSection & Section)
```

AST · строки 26–75

```
28 Объявляет — TArray<TWeakObjectPtr<UBlueprint>> Blueprints = GetTypedWeakObjectPtrs<UBlueprint>(InObjects);
30 Если (Blueprints.Num() > 1)
33   Объявляет — bool bCanEditSharedDefaults = true;
34   Перебор — for (const TWeakObjectPtr<UBlueprint>& Blueprint : Blueprints)
36     Если (!Blueprint.Get()->ParentClass->IsChildOf(AActor::StaticClass()))
38       Записывает в bCanEditSharedDefaults значение false
39       Выходит из ближайшего цикла или switch — break;
43   Если (bCanEditSharedDefaults)
45     Вызывает Section.AddMenuEntry( "Blueprint_EditDefaults", LOCTEXT("Blueprint_EditDefaults", "Edit Shared Defaults"), LOCTEXT("Blueprint_EditDefaultsTooltip", "Edit the shared default properties of the selected blueprints."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.BlueprintDefaults"), FUIAction( FExecuteAction::CreateSP( this, &FAssetTypeActions_Blueprint::ExecuteEditDefaults, Blueprints ), FCanExecuteAction() ) )
58 Если ( Blueprints.Num() == 1 && CanCreateNewDerivedBlueprint() )
60   Объявляет — TAttribute<FText>::FGetter DynamicTooltipGetter;
61   Вызывает DynamicTooltipGetter.BindSP(this, &FAssetTypeActions_Blueprint::GetNewDerivedBlueprintTooltip, Blueprints[0])
62   Объявляет — TAttribute<FText> DynamicTooltipAttribute = TAttribute<FText>::Create(DynamicTooltipGetter);
64   Вызывает Section.AddMenuEntry( "Blueprint_NewDerivedBlueprint", LOCTEXT("Blueprint_NewDerivedBlueprint", "Create Child Blueprint Class"), DynamicTooltipAttribute, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Blueprint"), FUIAction( FExecuteAction::CreateSP( this, &FAssetTypeActions_Blueprint::ExecuteNewDerivedBlueprint, Blueprints[0] ), FCanExecuteAction::CreateSP( this, &FAssetTypeActions_Blueprint::CanExecuteNewDerivedBlueprint, Blueprints[0] ) ) )
```

<a id="sym-934320"></a>

## FAssetTypeActions_Blueprint::OpenAssetEditor

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_Blueprint.cpp, строка 77 · function

```
void FAssetTypeActions_Blueprint::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> EditWithinLevelEditor)
```

AST · строки 77–101

```
79 Объявляет — EToolkitMode::Type Mode = EditWithinLevelEditor.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
81 Перебор — for (UObject* Object : InObjects)
83   Если (UBlueprint* Blueprint = Cast<UBlueprint>(Object))
85     Объявляет — bool bLetOpen = true;
86     Если (!Blueprint->SkeletonGeneratedClass || !Blueprint->GeneratedClass)
88       Записывает в bLetOpen значение EAppReturnType::Yes == FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("FailedToLoadBlueprintWithContinue", "Blueprint could not be loaded because it derives from an invalid class.  Check to make sure the parent class for this blueprint hasn't been removed! Do you want to continue (it can crash the editor)?"))
90     Если (bLetOpen)
92       Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
93       Объявляет — TSharedRef< IBlueprintEditor > NewKismetEditor = BlueprintEditorModule.CreateBlueprintEditor(Mode, EditWithinLevelEditor, Blueprint, ShouldUseDataOnlyEditor(Blueprint));
96   Иначе
98     Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("FailedToLoadBlueprint", "Blueprint could not be loaded because it derives from an invalid class.  Check to make sure the parent class for this blueprint hasn't been removed!"))
```

<a id="sym-934321"></a>

## FAssetTypeActions_Blueprint::CanMerge

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_Blueprint.cpp, строка 103 · function

```
bool FAssetTypeActions_Blueprint::CanMerge() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–106

```
105 Возвращает true
```

<a id="sym-934322"></a>

## FAssetTypeActions_Blueprint::Merge

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_Blueprint.cpp, строка 108 · function

```
void FAssetTypeActions_Blueprint::Merge(UObject * InObject)
```

AST · строки 108–122

```
110 Объявляет — UBlueprint* AsBlueprint = CastChecked<UBlueprint>(InObject);
112 Ветка препроцессора — #if WITH_EDITOR
113   Объявляет — bool Success = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(InObject);
114   Если ( Success )
116     Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>( "Kismet" );
118     Объявляет — FBlueprintEditor* BlueprintEditor = static_cast<FBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AsBlueprint, false));
119     Вызывает BlueprintEditor->CreateMergeToolTab()
```

<a id="sym-934323"></a>

## FAssetTypeActions_Blueprint::Merge

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_Blueprint.cpp, строка 124 · function

```
void FAssetTypeActions_Blueprint::Merge(UObject * BaseAsset,UObject * RemoteAsset,UObject * LocalAsset,const FOnMergeResolved & ResolutionCallback)
```

AST · строки 124–138

```
126 Объявляет — UBlueprint* AsBlueprint = CastChecked<UBlueprint>(LocalAsset);
127 Вызывает check(LocalAsset->GetClass() == BaseAsset->GetClass())
128 Вызывает check(LocalAsset->GetClass() == RemoteAsset->GetClass())
129 Ветка препроцессора — #if WITH_EDITOR
130   Если (GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AsBlueprint))
132     Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
134     Объявляет — FBlueprintEditor* BlueprintEditor = static_cast<FBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AsBlueprint, /*bFocusIfOpen =*/false));
135     Вызывает BlueprintEditor->CreateMergeToolTab(Cast<UBlueprint>(BaseAsset), Cast<UBlueprint>(RemoteAsset), ResolutionCallback)
```

<a id="sym-934324"></a>

## FAssetTypeActions_Blueprint::CanCreateNewDerivedBlueprint

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_Blueprint.cpp, строка 140 · function

```
bool FAssetTypeActions_Blueprint::CanCreateNewDerivedBlueprint() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 140–143

```
142 Возвращает true
```

<a id="sym-934325"></a>

## FAssetTypeActions_Blueprint::GetFactoryForBlueprintType

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_Blueprint.cpp, строка 145 · function

```
UFactory * FAssetTypeActions_Blueprint::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

AST · строки 145–150

```
147 Объявляет — UBlueprintFactory* BlueprintFactory = NewObject<UBlueprintFactory>();
148 Записывает в BlueprintFactory->ParentClass значение InBlueprint->GeneratedClass
149 Возвращает BlueprintFactory
```

<a id="sym-934326"></a>

## FAssetTypeActions_Blueprint::ExecuteEditDefaults

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_Blueprint.cpp, строка 152 · function

```
void FAssetTypeActions_Blueprint::ExecuteEditDefaults(TArray<TWeakObjectPtr<UBlueprint>> Objects)
```

AST · строки 152–185

```
154 Объявляет — TArray< UBlueprint* > Blueprints;
156 Объявляет — FMessageLog EditorErrors("EditorErrors");
157 Вызывает EditorErrors.NewPage(LOCTEXT("ExecuteEditDefaultsNewLogPage", "Loading Blueprints"))
159 Перебор — for (const TWeakObjectPtr<UBlueprint>& WeakBP : Objects)
161   Если (UBlueprint* Object = WeakBP.Get())
164     Если ( Object->SkeletonGeneratedClass && Object->GeneratedClass )
166       Вызывает Blueprints.Add(Object)
168     Иначе
170       Объявляет — FFormatNamedArguments Arguments;
171       Вызывает Arguments.Add(TEXT("ObjectName"), FText::FromString(Object->GetName()))
172       Вызывает EditorErrors.Error(FText::Format(LOCTEXT("LoadBlueprint_FailedLog", "{ObjectName} could not be loaded because it derives from an invalid class.  Check to make sure the parent class for this blueprint hasn't been removed!"), Arguments ) )
177 Если ( Blueprints.Num() > 0 )
179   Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>( "Kismet" );
180   Объявляет — TSharedRef< IBlueprintEditor > NewBlueprintEditor = BlueprintEditorModule.CreateBlueprintEditor( EToolkitMode::Standalone, TSharedPtr<IToolkitHost>(), Blueprints );
184 Вызывает EditorErrors.Notify(LOCTEXT("OpenDefaults_Failed", "Opening Class Defaults Failed!"))
```

<a id="sym-934327"></a>

## FAssetTypeActions_Blueprint::ExecuteNewDerivedBlueprint

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_Blueprint.cpp, строка 187 · function

```
void FAssetTypeActions_Blueprint::ExecuteNewDerivedBlueprint(TWeakObjectPtr<UBlueprint> InObject)
```

AST · строки 187–211

```
189 Если (UBlueprint* Object = InObject.Get())
192   Объявляет — UBlueprint* TargetParentBP = Object;
193   Объявляет — UClass* TargetParentClass = TargetParentBP->GeneratedClass;
195   Если (!FKismetEditorUtilities::CanCreateBlueprintOfClass(TargetParentClass))
197     Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("InvalidClassToMakeBlueprintFrom", "Invalid class with which to make a Blueprint."))
198     Завершает вызов без значения
201   Объявляет — FString Name;
202   Объявляет — FString PackageName;
203   Вызывает CreateUniqueAssetName(Object->GetOutermost()->GetName(), TEXT("_Child"), PackageName, Name)
204   Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
206   Объявляет — UFactory* Factory = GetFactoryForBlueprintType(TargetParentBP);
208   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
209   Вызывает ContentBrowserModule.Get().CreateNewAsset(Name, PackagePath, TargetParentBP->GetClass(), Factory)
```

<a id="sym-934328"></a>

## FAssetTypeActions_Blueprint::GetNewDerivedBlueprintTooltip

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_Blueprint.cpp, строка 213 · function

```
FText FAssetTypeActions_Blueprint::GetNewDerivedBlueprintTooltip(TWeakObjectPtr<UBlueprint> InObject)
```

AST · строки 213–223

```
215 Если (!CanExecuteNewDerivedBlueprint(InObject))
217   Возвращает LOCTEXT("Blueprint_NewDerivedBlueprintIsDeprecatedTooltip", "Blueprint class is deprecated, cannot derive a child Blueprint!")
219 Иначе
221   Возвращает LOCTEXT("Blueprint_NewDerivedBlueprintTooltip", "Creates a Child Blueprint Class based on the current Blueprint, allowing you to create variants easily.")
```

<a id="sym-934329"></a>

## FAssetTypeActions_Blueprint::CanExecuteNewDerivedBlueprint

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_Blueprint.cpp, строка 225 · function

```
bool FAssetTypeActions_Blueprint::CanExecuteNewDerivedBlueprint(TWeakObjectPtr<UBlueprint> InObject)
```

AST · строки 225–228

```
227 Возвращает FBlueprintEditorUtils::CanCreateChildBlueprint(InObject.Get())
```

<a id="sym-934330"></a>

## FAssetTypeActions_Blueprint::ShouldUseDataOnlyEditor

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_Blueprint.cpp, строка 230 · function

```
bool FAssetTypeActions_Blueprint::ShouldUseDataOnlyEditor(const UBlueprint * Blueprint) const
```

AST · строки 230–237

```
232 Возвращает FBlueprintEditorUtils::IsDataOnlyBlueprint(Blueprint) && !FBlueprintEditorUtils::IsLevelScriptBlueprint(Blueprint) && !FBlueprintEditorUtils::IsInterfaceBlueprint(Blueprint) && !Blueprint->bForceFullEditor && !Blueprint->bIsNewlyCreated
```

<a id="sym-934331"></a>

## FAssetTypeActions_Blueprint::PerformAssetDiff

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_Blueprint.cpp, строка 239 · function

```
void FAssetTypeActions_Blueprint::PerformAssetDiff(UObject * OldAsset,UObject * NewAsset,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision) const
```

AST · строки 239–245

```
241 Объявляет — UBlueprint* OldBlueprint = Cast<UBlueprint>(OldAsset);
242 Объявляет — UBlueprint* NewBlueprint = Cast<UBlueprint>(NewAsset);
244 Вызывает SBlueprintDiff::CreateDiffWindow(OldBlueprint, NewBlueprint, OldRevision, NewRevision, GetSupportedClass())
```

<a id="sym-934332"></a>

## FAssetTypeActions_Blueprint::GetThumbnailInfo

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_Blueprint.cpp, строка 247 · function

```
UThumbnailInfo * FAssetTypeActions_Blueprint::GetThumbnailInfo(UObject * Asset) const
```

AST · строки 247–259

```
250 Объявляет — UBlueprint* Blueprint = CastChecked<UBlueprint>(Asset);
251 Объявляет — UThumbnailInfo* ThumbnailInfo = Blueprint->ThumbnailInfo;
252 Если ( ThumbnailInfo == NULL )
254   Записывает в ThumbnailInfo значение NewObject<USceneThumbnailInfo>(Blueprint, NAME_None, RF_Transactional)
255   Записывает в Blueprint->ThumbnailInfo значение ThumbnailInfo
258 Возвращает ThumbnailInfo
```

<a id="sym-934333"></a>

## FAssetTypeActions_Blueprint::GetAssetDescription

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_Blueprint.cpp, строка 261 · function

```
FText FAssetTypeActions_Blueprint::GetAssetDescription(const FAssetData & AssetData) const
```

AST · строки 261–271

```
263 Объявляет — FString Description = AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UBlueprint, BlueprintDescription));
264 Если (!Description.IsEmpty())
266   Вызывает Description.ReplaceInline(TEXT("\\n"), TEXT("\n"))
267   Возвращает FText::FromString(MoveTemp(Description))
270 Возвращает FText::GetEmpty()
```

<a id="sym-934334"></a>

## FAssetTypeActions_Blueprint::GetClassTypeActions

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_Blueprint.cpp, строка 273 · function

```
TWeakPtr<IClassTypeActions> FAssetTypeActions_Blueprint::GetClassTypeActions(const FAssetData & AssetData) const
```

AST · строки 273–296

```
276 Объявляет — UClass* ParentClass = nullptr;
277 Объявляет — FString ParentClassName;
278 Если (!AssetData.GetTagValue(FBlueprintTags::NativeParentClassPath, ParentClassName))
280   Вызывает AssetData.GetTagValue(FBlueprintTags::ParentClassPath, ParentClassName)
282 Если (!ParentClassName.IsEmpty())
284   Объявляет — UObject* Outer = nullptr;
285   Вызывает ResolveName(Outer, ParentClassName, false, false)
286   Записывает в ParentClass значение FindObject<UClass>(Outer, *ParentClassName)
289 Если (ParentClass)
291   Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
292   Возвращает AssetToolsModule.Get().GetClassTypeActionsForClass(ParentClass)
295 Возвращает nullptr
```

<a id="sym-934335"></a>

## FAssetTypeActions_BlueprintGeneratedClass::GetSupportedClass

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_BlueprintGeneratedClass.cpp, строка 16 · function

```
UClass * FAssetTypeActions_BlueprintGeneratedClass::GetSupportedClass() const
```

Возвращает результат UBlueprintGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает UBlueprintGeneratedClass::StaticClass()
```

<a id="sym-934336"></a>

## FAssetTypeActions_BlueprintGeneratedClass::GetClassTypeActions

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_BlueprintGeneratedClass.cpp, строка 21 · function

```
TWeakPtr<IClassTypeActions> FAssetTypeActions_BlueprintGeneratedClass::GetClassTypeActions(const FAssetData & AssetData) const
```

AST · строки 21–43

```
25 Объявляет — UClass* ParentClass = nullptr;
26 Объявляет — FString ParentClassName;
27 Если (!AssetData.GetTagValue(FBlueprintTags::NativeParentClassPath, ParentClassName))
29   Вызывает AssetData.GetTagValue(FBlueprintTags::ParentClassPath, ParentClassName)
31 Если (!ParentClassName.IsEmpty())
33   Записывает в ParentClass значение UClass::TryFindTypeSlow<UClass>(FPackageName::ExportTextPathToObjectPath(ParentClassName))
36 Если (ParentClass)
38   Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
39   Возвращает AssetToolsModule.Get().GetClassTypeActionsForClass(ParentClass)
42 Возвращает nullptr
```

<a id="sym-934337"></a>

## FAssetTypeActions_CSVAssetBase::ExecuteFindSourceFileInExplorer

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_CSVAssetBase.cpp, строка 9 · function

```
void FAssetTypeActions_CSVAssetBase::ExecuteFindSourceFileInExplorer(TArray<FString> Filenames,TArray<FString> OverrideExtensions)
```

AST · строки 9–27

```
11 Цикл — for (TArray<FString>::TConstIterator FilenameIter(Filenames); FilenameIter; ++FilenameIter)
13   Объявляет — const FString CSVFilename = FPaths::ConvertRelativePathToFull(*FilenameIter);
14   Объявляет — const FString RootPath = FPaths::GetPath(CSVFilename);
15   Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(CSVFilename, true);
17   Цикл — for (TArray<FString>::TConstIterator ExtensionItr(OverrideExtensions); ExtensionItr; ++ExtensionItr)
19     Объявляет — const FString FilenameWithExtension(FString::Printf(TEXT("%s/%s%s"), *RootPath, *BaseFilename, **ExtensionItr));
20     Если (VerifyFileExists(FilenameWithExtension))
22       Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*FilenameWithExtension, NULL, ELaunchVerb::Edit)
23       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-934338"></a>

## FAssetTypeActions_CSVAssetBase::CanExecuteFindSourceFileInExplorer

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_CSVAssetBase.cpp, строка 29 · function

```
bool FAssetTypeActions_CSVAssetBase::CanExecuteFindSourceFileInExplorer(TArray<FString> Filenames,TArray<FString> OverrideExtensions) const
```

AST · строки 29–55

```
32 Если (OverrideExtensions.Num() == 0)
34   Возвращает false
38 Цикл — for (TArray<FString>::TConstIterator FilenameIter(Filenames); FilenameIter; ++FilenameIter)
40   Объявляет — const FString CSVFilename = FPaths::ConvertRelativePathToFull(*FilenameIter);
41   Объявляет — const FString RootPath = FPaths::GetPath(CSVFilename);
42   Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(CSVFilename, true);
44   Цикл — for (TArray<FString>::TConstIterator ExtensionItr(OverrideExtensions); ExtensionItr; ++ExtensionItr)
46     Объявляет — const FString FilenameWithExtension(FString::Printf(TEXT("%s/%s%s"), *RootPath, *BaseFilename, **ExtensionItr));
47     Если (VerifyFileExists(FilenameWithExtension))
49       Возвращает true
54 Возвращает false
```

<a id="sym-934339"></a>

## FAssetTypeActions_CSVAssetBase::VerifyFileExists

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_CSVAssetBase.cpp, строка 57 · function

```
bool FAssetTypeActions_CSVAssetBase::VerifyFileExists(const FString & InFileName) const
```

AST · строки 57–60

```
59 Возвращает (!InFileName.IsEmpty() && IFileManager::Get().FileSize(*InFileName) != INDEX_NONE)
```

<a id="sym-934340"></a>

## FAssetTypeActions_DataAsset::GetDisplayNameFromAssetData

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_DataAsset.cpp, строка 14 · function

```
FText FAssetTypeActions_DataAsset::GetDisplayNameFromAssetData(const FAssetData & AssetData) const
```

AST · строки 14–29

```
16 Если (AssetData.IsValid())
18   Объявляет — const FAssetDataTagMapSharedView::FFindTagResult NativeClassTag = AssetData.TagsAndValues.FindTag(UDataAsset::NativeClassTag);
19   Если (NativeClassTag.IsSet())
21     Если (UClass* FoundClass = FindObjectSafe<UClass>(nullptr, *NativeClassTag.GetValue()))
23       Возвращает FText::Format(LOCTEXT("DataAssetWithType", "Data Asset ({0})"), FoundClass->GetDisplayNameText())
28 Возвращает FText::GetEmpty()
```

<a id="sym-934341"></a>

## FAssetTypeActions_DataAsset::PerformAssetDiff

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_DataAsset.cpp, строка 31 · function

```
void FAssetTypeActions_DataAsset::PerformAssetDiff(UObject * OldAsset,UObject * NewAsset,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision) const
```

AST · строки 31–39

```
33 Объявляет — const TSharedRef<SDetailsDiff> DetailsDiff = SDetailsDiff::CreateDiffWindow(OldAsset, NewAsset, OldRevision, NewRevision, GetSupportedClass());
35 Если (NewAsset && !FPackageName::IsTempPackage(NewAsset->GetPackage()->GetName()))
37   Вызывает DetailsDiff->SetOutputObject(NewAsset)
```

<a id="sym-934342"></a>

## FAssetTypeActions_DeletedObjectPlaceholder::GetObjectDisplayName

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_DeletedObjectPlaceholder.cpp, строка 7 · function

```
FString FAssetTypeActions_DeletedObjectPlaceholder::GetObjectDisplayName(UObject * InObject) const
```

AST · строки 7–14

```
9 Если (UDeletedObjectPlaceholder* Object = Cast<UDeletedObjectPlaceholder>(InObject))
11   Возвращает Object->GetDisplayName()
13 Возвращает FAssetTypeActions_Base::GetObjectDisplayName(InObject)
```

<a id="sym-934343"></a>

## FAssetTypeActions_DeletedObjectPlaceholder::GetName

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_DeletedObjectPlaceholder.h, строка 14 · function

```
FText FAssetTypeActions_DeletedObjectPlaceholder::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_DeletedObjectPlaceholder", "Deleted Object Placeholder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_DeletedObjectPlaceholder", "Deleted Object Placeholder")
```

<a id="sym-934344"></a>

## FAssetTypeActions_DeletedObjectPlaceholder::GetTypeColor

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_DeletedObjectPlaceholder.h, строка 15 · function

```
FColor FAssetTypeActions_DeletedObjectPlaceholder::GetTypeColor() const
```

AST · строки 15–15

```
15 Возвращает FColor::Red
```

<a id="sym-934345"></a>

## FAssetTypeActions_DeletedObjectPlaceholder::GetSupportedClass

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_DeletedObjectPlaceholder.h, строка 16 · function

```
UClass * FAssetTypeActions_DeletedObjectPlaceholder::GetSupportedClass() const
```

Возвращает результат UDeletedObjectPlaceholder::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает UDeletedObjectPlaceholder::StaticClass()
```

<a id="sym-934346"></a>

## FAssetTypeActions_DeletedObjectPlaceholder::GetCategories

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_DeletedObjectPlaceholder.h, строка 17 · function

```
uint32 FAssetTypeActions_DeletedObjectPlaceholder::GetCategories()
```

AST · строки 17–17

```
17 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-934347"></a>

## FAssetTypeActions_DeletedObjectPlaceholder::CanLocalize

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_DeletedObjectPlaceholder.h, строка 18 · function

```
bool FAssetTypeActions_DeletedObjectPlaceholder::CanLocalize() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–18

```
18 Возвращает false
```

<a id="sym-934348"></a>

## FAssetTypeActions_DeletedObjectPlaceholder::GetObjectDisplayName

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_DeletedObjectPlaceholder.h, строка 19 · prototype

```
FString FAssetTypeActions_DeletedObjectPlaceholder::GetObjectDisplayName(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934342)

<a id="sym-934349"></a>

## FAssetTypeActions_VariableFrameStrippingSettings::OpenAssetEditor

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_VariableFrameStrippingSettings.cpp, строка 15 · function

```
void FAssetTypeActions_VariableFrameStrippingSettings::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor)
```

Передаёт управление FAssetTypeActions_Base::OpenAssetEditor с аргументами InObjects, EditWithinLevelEditor. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает FAssetTypeActions_Base::OpenAssetEditor(InObjects, EditWithinLevelEditor)
```

<a id="sym-934350"></a>

## FAssetTypeActions_VariableFrameStrippingSettings::GetName

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_VariableFrameStrippingSettings.h, строка 13 · function

```
FText FAssetTypeActions_VariableFrameStrippingSettings::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_VariableFrameStrippingSettings", "Variable Frame Stripping Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_VariableFrameStrippingSettings", "Variable Frame Stripping Settings")
```

<a id="sym-934351"></a>

## FAssetTypeActions_VariableFrameStrippingSettings::GetTypeColor

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_VariableFrameStrippingSettings.h, строка 14 · function

```
FColor FAssetTypeActions_VariableFrameStrippingSettings::GetTypeColor() const
```

Возвращает результат FColor с аргументами 255, 255, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает FColor(255, 255, 0)
```

<a id="sym-934352"></a>

## FAssetTypeActions_VariableFrameStrippingSettings::GetSupportedClass

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_VariableFrameStrippingSettings.h, строка 15 · function

```
UClass * FAssetTypeActions_VariableFrameStrippingSettings::GetSupportedClass() const
```

Возвращает результат UVariableFrameStrippingSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UVariableFrameStrippingSettings::StaticClass()
```

<a id="sym-934353"></a>

## FAssetTypeActions_VariableFrameStrippingSettings::CanFilter

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_VariableFrameStrippingSettings.h, строка 16 · function

```
bool FAssetTypeActions_VariableFrameStrippingSettings::CanFilter()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-934354"></a>

## FAssetTypeActions_VariableFrameStrippingSettings::GetCategories

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_VariableFrameStrippingSettings.h, строка 17 · function

```
uint32 FAssetTypeActions_VariableFrameStrippingSettings::GetCategories()
```

AST · строки 17–17

```
17 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-934355"></a>

## FAssetTypeActions_VariableFrameStrippingSettings::OpenAssetEditor

Source/Developer/AssetTools/Private/AssetTypeActions/AssetTypeActions_VariableFrameStrippingSettings.h, строка 19 · prototype

```
void FAssetTypeActions_VariableFrameStrippingSettings::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0935.md#sym-934349)

<a id="sym-934356"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 52 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAssetViewTools,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-934357"></a>

## AssetViewUtils::DeleteEmptyFolderFromDisk

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 75 · prototype

```
bool AssetViewUtils::DeleteEmptyFolderFromDisk(const FString & InPathToDelete)
```

[Разбор связанной реализации](symbols-0935.md#sym-934374)

Комментарий исходника

```
Internal function to delete a folder from disk, but only if it is empty. InPathToDelete is in FPackageName format.
```

<a id="sym-934358"></a>

## AssetViewUtils::GetObjectsInAssetData

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 78 · prototype

```
void AssetViewUtils::GetObjectsInAssetData(const TArray<FAssetData> & AssetList,TArray<UObject * > & OutDroppedObjects,bool bLoadAllExternalObjects)
```

[Разбор связанной реализации](symbols-0935.md#sym-934393)

Комментарий исходника

```
Get all the objects in a list of asset data with optional load of all external packages
```

<a id="sym-934359"></a>

## AssetViewUtils::OpenEditorForAsset

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 81 · function

```
bool AssetViewUtils::OpenEditorForAsset(const FString & ObjectPath)
```

AST · строки 81–100

```
84 Объявляет — TArray<UObject*> LoadedObjects;
85 Объявляет — TArray<FSoftObjectPath> ObjectPaths;
86 Вызывает ObjectPaths.Emplace(ObjectPath)
89 Объявляет — FLoadAssetsSettings Settings{ .bFollowRedirectors = false, .bLoadWorldPartitionMaps = true, .bLoadAllExternalObjects = false, };
94 Вызывает LoadAssetsIfNeeded(ObjectPaths, LoadedObjects, Settings)
97 Объявляет — UObject* FoundObject = FindObject<UObject>(nullptr, *ObjectPath);
99 Возвращает OpenEditorForAsset(FoundObject)
```

<a id="sym-934360"></a>

## AssetViewUtils::OpenEditorForAsset

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 102 · function

```
bool AssetViewUtils::OpenEditorForAsset(UObject * Asset)
```

AST · строки 102–111

```
104 Если ( Asset != NULL )
107   Возвращает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Asset)
110 Возвращает false
```

<a id="sym-934361"></a>

## AssetViewUtils::OpenEditorForAsset

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 113 · function

```
bool AssetViewUtils::OpenEditorForAsset(const TArray<UObject * > & Assets)
```

AST · строки 113–125

```
115 Если ( Assets.Num() == 1 )
117   Возвращает OpenEditorForAsset(Assets[0])
119 Иначе
119   Если ( Assets.Num() > 1 )
121     Возвращает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(Assets)
124 Возвращает false
```

<a id="sym-934362"></a>

## AssetViewUtils::LoadAssetsIfNeeded

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 127 · function

```
bool AssetViewUtils::LoadAssetsIfNeeded(const TArray<FString> & ObjectPaths,TArray<UObject * > & LoadedObjects,bool bAllowedToPromptToLoadAssets,bool bLoadRedirects)
```

AST · строки 127–146

```
129 Объявляет — FLoadAssetsSettings Settings{ .bFollowRedirectors = bLoadRedirects, .bLoadWorldPartitionMaps = false, .bLoadAllExternalObjects = false, };
135 Выбор ветви — switch (LoadAssetsIfNeeded(ObjectPaths, LoadedObjects, Settings))
137   Ветка ELoadAssetsResult::Success
138     Возвращает true
139   Ветка ELoadAssetsResult::Cancelled
140   Ветка ELoadAssetsResult::SomeFailed
141     Возвращает false
142   Ветка default
143     Вызывает check("Unhandled return value from LoadAssetsIfNeeded")
144     Возвращает false
```

<a id="sym-934363"></a>

## AssetViewUtils::LoadAssetsIfNeeded

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 148 · function

```
AssetViewUtils::ELoadAssetsResult AssetViewUtils::LoadAssetsIfNeeded(TConstArrayView<FString> ObjectPathStrings,TArray<UObject * > & OutLoadedObjects,const FLoadAssetsSettings & Settings)
```

AST · строки 148–154

```
150 Объявляет — TArray<FSoftObjectPath> Paths;
151 Вызывает Paths.Reserve(ObjectPathStrings.Num())
152 Вызывает Algo::Transform(ObjectPathStrings, Paths, UE_PROJECTION(FSoftObjectPath))
153 Возвращает LoadAssetsIfNeeded(Paths, OutLoadedObjects, Settings)
```

<a id="sym-934364"></a>

## AssetViewUtils::LoadAssetsIfNeeded

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 156 · function

```
AssetViewUtils::ELoadAssetsResult AssetViewUtils::LoadAssetsIfNeeded(TConstArrayView<FSoftObjectPath> ObjectPaths,TArray<UObject * > & OutLoadedObjects,const FLoadAssetsSettings & Settings)
```

AST · строки 156–189

```
158 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
159 Объявляет — TArray<FAssetData> Assets;
160 Вызывает Assets.Reserve(ObjectPaths.Num())
161 Объявляет — TArray<FSoftObjectPath> ToScan;
162 Перебор — for (const FSoftObjectPath& Path : ObjectPaths)
164   Объявляет — FAssetData Asset = AssetRegistry.GetAssetByObjectPath(Path, true);
165   Если (Asset.IsValid())
167     Вызывает Assets.Emplace(MoveTemp(Asset))
169   Иначе
171     Вызывает ToScan.Emplace(Path)
174 Если (ToScan.Num() > 0)
176   Объявляет — TArray<FString> ScanPaths;
177   Вызывает Algo::Transform(ToScan, ScanPaths, UE_PROJECTION_MEMBER(FSoftObjectPath, GetLongPackageName))
178   Вызывает AssetRegistry.ScanFilesSynchronous(ScanPaths)
179   Перебор — for (const FSoftObjectPath& Path : ToScan)
181     Объявляет — FAssetData Asset = AssetRegistry.GetAssetByObjectPath(Path, true);
182     Если (Asset.IsValid())
184       Вызывает Assets.Emplace(MoveTemp(Asset))
188 Возвращает LoadAssetsIfNeeded(Assets, OutLoadedObjects, Settings)
```

<a id="sym-934365"></a>

## AssetViewUtils::LoadAssetsIfNeeded

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 191 · function

```
AssetViewUtils::ELoadAssetsResult AssetViewUtils::LoadAssetsIfNeeded(TConstArrayView<FAssetData> Assets,TArray<UObject * > & OutLoadedObjects,const FLoadAssetsSettings & Settings)
```

AST · строки 191–298

```
193 Объявляет — bool bAnySucceeded = false;
196 Объявляет — TSet<FName> UnloadedObjectPaths;
197 Перебор — for (const FAssetData& Asset : Assets)
199   Если (UObject* FoundObject = Asset.FastGetAsset(false))
201     Вызывает OutLoadedObjects.Add(FoundObject)
202     Записывает в bAnySucceeded значение true
203     Переходит к следующей итерации — continue;
206   Если (Settings.bLoadWorldPartitionMaps || !ULevel::GetIsLevelPartitionedFromAsset(Asset))
208     Вызывает UnloadedObjectPaths.Add(Asset.GetOptionalOuterPathName())
209     Вызывает UnloadedObjectPaths.Add(Asset.PackageName)
213 Вызывает UnloadedObjectPaths.Remove(NAME_None)
215 Если (UnloadedObjectPaths.Num() == 0)
217   Возвращает ELoadAssetsResult::Success
220 Если (Settings.bAlwaysPromptBeforeLoading || UnloadedObjectPaths.Num() > GetDefault<UContentBrowserSettings>()->NumObjectsToLoadBeforeWarning)
222   Объявляет — EAppReturnType::Type Decision = FMessageDialog::Open(EAppMsgType::YesNo, FText::Format(LOCTEXT("LoadingManyAssets", "About to load {0} assets. Are you sure you want to continue?"), UnloadedObjectPaths.Num()), LOCTEXT("LoadingManyAssetsTitle", "Loading Many Assets"));
226   Выбор ветви — switch (Decision)
228     Ветка EAppReturnType::Cancel
229     Ветка EAppReturnType::No
230     Ветка EAppReturnType::NoAll
231       Возвращает ELoadAssetsResult::Cancelled
232     Ветка EAppReturnType::Yes
233     Ветка EAppReturnType::YesAll
234     Ветка EAppReturnType::Ok
235     Ветка EAppReturnType::Retry
236     Ветка EAppReturnType::Continue
237       Выходит из ближайшего цикла или switch — break;
241 Объявляет — FScopedSlowTask SlowTask(static_cast<float>(UnloadedObjectPaths.Num()), LOCTEXT("LoadingAssets", "Loading Assets..."));
243 Вызывает SlowTask.MakeDialog(Settings.bAllowCancel)
245 Объявляет — bool bSomeObjectsFailedToLoad = false;
246 Объявляет — bool bCancelled = false;
248 Объявляет — TGuardValueAccessors<bool> IsEditorLoadingPackageGuard(UE::GetIsEditorLoadingPackage, UE::SetIsEditorLoadingPackage, true);
249 Объявляет — const ELoadFlags LoadFlags = Settings.bFollowRedirectors ? LOAD_None : LOAD_NoRedirects;
251 Перебор — for (const FName& ObjectPath : UnloadedObjectPaths)
253   Вызывает SlowTask.EnterProgressFrame(1, FText::Format(LOCTEXT("LoadingAsset", "Loading {0}..."), FText::FromName(ObjectPath)))
256   Объявляет — FLinkerInstancingContext InstancingContext(Settings.bLoadAllExternalObjects ? TSet<FName>{ ULevel::LoadAllExternalObjectsTag } : TSet<FName>());
257   Объявляет — UObject* LoadedObject = LoadObject<UObject>(nullptr, *ObjectPath.ToString(), nullptr, LoadFlags, nullptr, &InstancingContext);
258   Если (LoadedObject)
260     Вызывает OutLoadedObjects.Add(LoadedObject)
261     Записывает в bAnySucceeded значение true
263   Иначе
265     Записывает в bSomeObjectsFailedToLoad значение true
268   Если (SlowTask.ShouldCancel())
270     Записывает в bCancelled значение true
271     Выходит из ближайшего цикла или switch — break;
276 Если (bSomeObjectsFailedToLoad)
278   Объявляет — FNotificationInfo Info(LOCTEXT("SomeLoadsFailed", "Failed to load some assets"));
279   Записывает в Info.ExpireDuration значение 5.0f
280   Записывает в Info.Hyperlink значение FSimpleDelegate::CreateStatic([]() { FMessageLog("LoadErrors").Open(EMessageSeverity::Info, true); })
281   Записывает в Info.HyperlinkText значение LOCTEXT("LoadObjectHyperlink", "Show Message Log")
283   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
286 Если (bCancelled)
288   Возвращает ELoadAssetsResult::Cancelled
290 Иначе
290   Если (bSomeObjectsFailedToLoad)
292     Возвращает ELoadAssetsResult::SomeFailed
294   Иначе
296     Возвращает ELoadAssetsResult::Success
```

<a id="sym-934366"></a>

## AssetViewUtils::LoadAssetsIfNeeded::__anon265bed610102

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 280 · function

```
AssetViewUtils::LoadAssetsIfNeeded::__anon265bed610102()
```

Лямбда AST · строки 280–280

```
280 Захват лямбды — []
280 Вызывает FMessageLog("LoadErrors").Open(EMessageSeverity::Info, true)
```

<a id="sym-934367"></a>

## AssetViewUtils::GetUnloadedAssets

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 300 · function

```
void AssetViewUtils::GetUnloadedAssets(const TArray<FString> & ObjectPaths,TArray<FString> & OutUnloadedObjects)
```

AST · строки 300–316

```
302 Вызывает OutUnloadedObjects.Empty()
305 Цикл — for (int32 PathIdx = 0; PathIdx < ObjectPaths.Num(); ++PathIdx)
307   Объявляет — const FString& ObjectPath = ObjectPaths[PathIdx];
309   Объявляет — UObject* FoundObject = FindObject<UObject>(NULL, *ObjectPath);
310   Если ( !FoundObject )
313     Вызывает OutUnloadedObjects.Add(ObjectPath)
```

<a id="sym-934368"></a>

## AssetViewUtils::PromptToLoadAssets

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 318 · function

```
bool AssetViewUtils::PromptToLoadAssets(const TArray<FString> & UnloadedObjects)
```

AST · строки 318–330

```
320 Объявляет — bool bShouldLoadAssets = false;
323 Объявляет — const FText Question = FText::Format( LOCTEXT("ConfirmLoadAssets", "You are about to load {0} assets. Would you like to proceed?"), FText::AsNumber( UnloadedObjects.Num() ) );
324 Если ( EAppReturnType::Yes == FMessageDialog::Open(EAppMsgType::YesNo, Question) )
326   Записывает в bShouldLoadAssets значение true
329 Возвращает bShouldLoadAssets
```

<a id="sym-934369"></a>

## AssetViewUtils::CopyAssets

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 332 · function

```
void AssetViewUtils::CopyAssets(const TArray<UObject * > & Assets,const FString & DestPath)
```

AST · строки 332–361

```
334 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
335 Если (!AssetToolsModule.Get().GetWritableFolderPermissionList()->PassesStartsWithFilter(DestPath))
337   Вызывает AssetToolsModule.Get().NotifyBlockedByWritableFolderFilter()
338   Завершает вызов без значения
341 Объявляет — TArray<UObject*> NewObjects;
342 Вызывает ObjectTools::DuplicateObjects(Assets, TEXT(""), DestPath, /*bOpenDialog=*/false, &NewObjects)
345 Если ( NewObjects.Num() )
347   Объявляет — FFormatNamedArguments Args;
348   Вызывает Args.Add( TEXT("Number"), NewObjects.Num() )
349   Объявляет — const FText Message = FText::Format( LOCTEXT("AssetsDroppedCopy", "{Number} asset(s) copied"), Args );
350   Вызывает FSlateNotificationManager::Get().AddNotification(FNotificationInfo(Message))
353   Вызывает check(Assets.Num() == NewObjects.Num())
354   Цикл — for(int32 ObjectIndex = 0; ObjectIndex < Assets.Num(); ObjectIndex++)
356     Объявляет — UObject* SourceAsset = Assets[ObjectIndex];
357     Объявляет — UObject* DestAsset = NewObjects[ObjectIndex];
358     Вызывает SourceControlHelpers::CopyPackage(DestAsset->GetOutermost(), SourceAsset->GetOutermost())
```

<a id="sym-934370"></a>

## AssetViewUtils::MoveAssets

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 363 · function

```
void AssetViewUtils::MoveAssets(const TArray<UObject * > & Assets,const FString & DestPath,const FString & SourcePath)
```

AST · строки 363–423

```
365 Вызывает check(DestPath.Len() > 0)
367 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
368 Если (!AssetToolsModule.Get().GetWritableFolderPermissionList()->PassesStartsWithFilter(DestPath))
370   Вызывает AssetToolsModule.Get().NotifyBlockedByWritableFolderFilter()
371   Завершает вызов без значения
374 Объявляет — TArray<FAssetRenameData> AssetsAndNames;
375 Цикл — for ( auto AssetIt = Assets.CreateConstIterator(); AssetIt; ++AssetIt )
377   Объявляет — UObject* Asset = *AssetIt;
379   Если ( !ensure(Asset) )
381     Переходит к следующей итерации — continue;
384   Объявляет — FString PackagePath;
385   Объявляет — FString ObjectName = Asset->GetName();
387   Если ( SourcePath.Len() )
389     Объявляет — const FString CurrentPackageName = Asset->GetOutermost()->GetName();
392     Если ( !ensure(CurrentPackageName.StartsWith(SourcePath)) )
394       Переходит к следующей итерации — continue;
401     Объявляет — const int32 ShortPackageNameLen = FPackageName::GetLongPackageAssetName(CurrentPackageName).Len();
402     Объявляет — const int32 RelativePathLen = CurrentPackageName.Len() - ShortPackageNameLen - SourcePath.Len() - 1;
403     Объявляет — const FString RelativeDestPath = CurrentPackageName.Mid(SourcePath.Len(), RelativePathLen);
405     Записывает в PackagePath значение DestPath + RelativeDestPath
407   Иначе
410     Записывает в PackagePath значение DestPath
413   Объявляет — const bool bSoftReferenceOnly = false;
414   Объявляет — const bool bAlsoRenameLocalizedVariants = true;
415   Операция — new(AssetsAndNames) FAssetRenameData(Asset, PackagePath, ObjectName, bSoftReferenceOnly, bAlsoRenameLocalizedVariants)
418 Если ( AssetsAndNames.Num() > 0 )
420   Объявляет — const UEditorLoadingSavingSettings* Settings = GetDefault<UEditorLoadingSavingSettings>();
421   Вызывает AssetToolsModule.Get().RenameAssetsWithDialog(AssetsAndNames, Settings->GetAutomaticallyCheckoutOnAssetModification())
```

<a id="sym-934371"></a>

## AssetViewUtils::DeleteAssets

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 425 · function

```
int32 AssetViewUtils::DeleteAssets(const TArray<UObject * > & AssetsToDelete)
```

Возвращает результат ObjectTools::DeleteObjects с аргументами AssetsToDelete. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает ObjectTools::DeleteObjects(AssetsToDelete)
```

<a id="sym-934372"></a>

## AssetViewUtils::DeleteFolders

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 430 · function

```
bool AssetViewUtils::DeleteFolders(const TArray<FString> & PathsToDelete)
```

AST · строки 430–436

```
432 Объявляет — FDeleteFolderParameters Options;
433 Записывает в Options.bShowConfirmationBeforeLoadingAssets значение true
434 Записывает в Options.PathsToDelete значение PathsToDelete
435 Возвращает DeleteFolders(Options)
```

<a id="sym-934373"></a>

## AssetViewUtils::DeleteFolders

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 438 · function

```
bool AssetViewUtils::DeleteFolders(const FDeleteFolderParameters & InOptions)
```

AST · строки 438–534

```
441 Объявляет — TArray<FAssetData> AssetDataList;
442 Вызывает GetAssetsInPaths(InOptions.PathsToDelete, AssetDataList)
445 Если (!ObjectTools::AddExtraLocalizedVariantsToDelete(AssetDataList, AssetDataList))
448   Возвращает false
451 Объявляет — const int32 NumAssetsInPaths = AssetDataList.Num();
452 Объявляет — bool bSuccess = false;
453 Если ( NumAssetsInPaths == 0 )
456   Объявляет — ObjectTools::FDeleteItemsParameters Options;
457   Записывает в Options.FoldersToDelete значение InOptions.PathsToDelete
458   Записывает в Options.bShowConfirmation значение false
459   Записывает в bSuccess значение ObjectTools::DeleteItems(Options).FoldersDeleted == InOptions.PathsToDelete.Num()
461 Иначе
463   Если (InOptions.bShowConfirmationBeforeLoadingAssets)
465     Объявляет — FText Prompt;
466     Если (InOptions.PathsToDelete.Num() == 1)
468       Записывает в Prompt значение FText::Format(LOCTEXT("FolderDeleteConfirm_Single", "Delete folder '{0}'?"), FText::FromString(InOptions.PathsToDelete[0]))
470     Иначе
472       Записывает в Prompt значение FText::Format(LOCTEXT("FolderDeleteConfirm_Multiple", "Delete {0} folders?"), FText::AsNumber(InOptions.PathsToDelete.Num()))
477     Если (FMessageDialog::Open(EAppMsgType::YesNo, Prompt, LOCTEXT("FolderDeleteConfirmTitle", "Delete")) != EAppReturnType::Type::Yes)
479       Возвращает false
484   Объявляет — TArray<UObject*> LoadedAssets;
485   Объявляет — FLoadAssetsSettings Settings{ .bFollowRedirectors = false, .bLoadWorldPartitionMaps = true, .bLoadAllExternalObjects = true, };
490   Если (LoadAssetsIfNeeded(AssetDataList, LoadedAssets, Settings) == ELoadAssetsResult::Success)
493     Объявляет — bool bProcessDelete = LoadedAssets.Num() == NumAssetsInPaths;
495     Если (!bProcessDelete)
498       Объявляет — TSet<UObject*> LoadedAssetsSet(LoadedAssets);
499       Перебор — for (const FAssetData& Asset : AssetDataList)
501         Если (UObject* Object = Asset.FastGetAsset(/** Load */false))
503           Вызывает LoadedAssetsSet.Add(Object)
507       Записывает в LoadedAssets значение LoadedAssetsSet.Array()
508       Записывает в bProcessDelete значение LoadedAssets.Num() == NumAssetsInPaths
511     Если (bProcessDelete)
513       Объявляет — ObjectTools::FDeleteItemsParameters Options;
514       Записывает в Options.ObjectsToDelete значение LoadedAssets
515       Записывает в Options.FoldersToDelete значение InOptions.PathsToDelete
516       Вызывает ObjectTools::AddExtraObjectsToDelete(Options.ObjectsToDelete)
517       Объявляет — ObjectTools::FDeleteItemsResult Result = ObjectTools::DeleteItems(Options);
518       Записывает в bSuccess значение Result.FoldersDeleted == Options.FoldersToDelete.Num() && Result.ObjectsDeleted == Options.ObjectsToDelete.Num()
521     Иначе
524       Вызывает UE_LOGF(LogAssetViewTools, Warning, "Cannot load some assets for deletion operation (%i vs %i) cannot proceed...", LoadedAssets.Num(), NumAssetsInPaths)
527   Иначе
533 Возвращает bSuccess
```

<a id="sym-934374"></a>

## AssetViewUtils::DeleteEmptyFolderFromDisk

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 536 · function

```
bool AssetViewUtils::DeleteEmptyFolderFromDisk(const FString & InPathToDelete)
```

AST · строки 536–573

```
538 Операция — struct FEmptyFolderVisitor : public IPlatformFile::FDirectoryVisitor { bool bIsEmpty; FEmptyFolderVisitor() : bIsEmpty(true) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { if (!bIsDirectory) { bIsEmpty = false; return false; // abort searching } return true; // continue searching } }
559 Объявляет — FString PathToDeleteOnDisk;
560 Если (FPackageName::TryConvertLongPackageNameToFilename(InPathToDelete, PathToDeleteOnDisk))
563   Объявляет — FEmptyFolderVisitor EmptyFolderVisitor;
564   Вызывает IFileManager::Get().IterateDirectoryRecursively(*PathToDeleteOnDisk, EmptyFolderVisitor)
566   Если (EmptyFolderVisitor.bIsEmpty)
568     Возвращает IFileManager::Get().DeleteDirectory(*PathToDeleteOnDisk, false, true)
572 Возвращает false
```

<a id="sym-934375"></a>

## AssetViewUtils::DeleteEmptyFolderFromDisk::FEmptyFolderVisitor::FEmptyFolderVisitor

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 542 · function

```
AssetViewUtils::DeleteEmptyFolderFromDisk::FEmptyFolderVisitor::FEmptyFolderVisitor()
```

AST · строки 542–545

```
543 Инициализирует — : bIsEmpty(true)
544 Пустое тело функции.
```

<a id="sym-934376"></a>

## AssetViewUtils::DeleteEmptyFolderFromDisk::FEmptyFolderVisitor::Visit

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 547 · function

```
bool AssetViewUtils::DeleteEmptyFolderFromDisk::FEmptyFolderVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 547–556

```
549 Если (!bIsDirectory)
551   Записывает в bIsEmpty значение false
552   Возвращает false
555 Возвращает true
```

<a id="sym-934377"></a>

## AssetViewUtils::GetAssetsInPaths

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 575 · function

```
void AssetViewUtils::GetAssetsInPaths(const TArray<FString> & InPaths,TArray<FAssetData> & OutAssetDataList)
```

AST · строки 575–590

```
578 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
581 Объявляет — FARFilter Filter;
582 Записывает в Filter.bRecursivePaths значение true
583 Цикл — for (int32 PathIdx = 0; PathIdx < InPaths.Num(); ++PathIdx)
585   Операция — new (Filter.PackagePaths) FName(*InPaths[PathIdx])
589 Вызывает AssetRegistryModule.Get().GetAssets(Filter, OutAssetDataList)
```

<a id="sym-934378"></a>

## AssetViewUtils::SavePackages

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 592 · function

```
bool AssetViewUtils::SavePackages(const TArray<UPackage * > & Packages)
```

AST · строки 592–599

```
594 Объявляет — const bool bCheckDirty = false;
595 Объявляет — const bool bPromptToSave = false;
596 Объявляет — const FEditorFileUtils::EPromptReturnCode Return = FEditorFileUtils::PromptForCheckoutAndSave(Packages, bCheckDirty, bPromptToSave);
598 Возвращает Return == FEditorFileUtils::EPromptReturnCode::PR_Success
```

<a id="sym-934379"></a>

## AssetViewUtils::SaveDirtyPackages

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 601 · function

```
bool AssetViewUtils::SaveDirtyPackages()
```

AST · строки 601–610

```
603 Объявляет — const bool bPromptUserToSave = true;
604 Объявляет — const bool bSaveMapPackages = true;
605 Объявляет — const bool bSaveContentPackages = true;
606 Объявляет — const bool bFastSave = false;
607 Объявляет — const bool bNotifyNoPackagesSaved = false;
608 Объявляет — const bool bCanBeDeclined = false;
609 Возвращает FEditorFileUtils::SaveDirtyPackages( bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined )
```

<a id="sym-934380"></a>

## AssetViewUtils::LoadPackages

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 612 · function

```
TArray<UPackage * > AssetViewUtils::LoadPackages(const TArray<FString> & PackageNames)
```

AST · строки 612–651

```
614 Объявляет — TArray<UPackage*> LoadedPackages;
616 Вызывает GWarn->BeginSlowTask( LOCTEXT("LoadingPackages", "Loading Packages..."), true )
618 Цикл — for (int32 PackageIdx = 0; PackageIdx < PackageNames.Num(); ++PackageIdx)
620   Объявляет — const FString& PackageName = PackageNames[PackageIdx];
622   Если ( !ensure(PackageName.Len() > 0) )
625     Переходит к следующей итерации — continue;
628   Объявляет — UPackage* Package = FindPackage(NULL, *PackageName);
630   Если ( Package != NULL )
633     Вызывает Package->FullyLoad()
635   Иначе
638     Записывает в Package значение UPackageTools::LoadPackage(PackageName)
642   Если ( Package != NULL )
644     Вызывает LoadedPackages.Add(Package)
648 Вызывает GWarn->EndSlowTask()
650 Возвращает LoadedPackages
```

<a id="sym-934381"></a>

## AssetViewUtils::RenameFolder

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 653 · function

```
bool AssetViewUtils::RenameFolder(const FString & DestPath,const FString & SourcePath)
```

AST · строки 653–702

```
655 Если (DestPath == SourcePath)
657   Возвращает false
660 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
662 Объявляет — TArray<FAssetData> AssetsInFolder;
663 Вызывает AssetRegistryModule.Get().GetAssetsByPath(*SourcePath, AssetsInFolder, true)
664 Объявляет — TArray<UObject*> ObjectsInFolder;
665 Объявляет — const bool bLoadAllExternalObjects = true;
666 Вызывает GetObjectsInAssetData(AssetsInFolder, ObjectsInFolder, bLoadAllExternalObjects)
668 Объявляет — FOnPreDestructiveAssetActionArgs PreDestructiveArgs(ObjectsInFolder, EDestructiveAssetActions::AssetRename);
669 Вызывает FEditorDelegates::OnPreDestructiveAssetActionWithArgs.Broadcast(PreDestructiveArgs)
670 Если (!PreDestructiveArgs.Result.bSuccess)
672   Вызывает UE_LOGF(LogAssetViewTools, Warning, "%ls", *PreDestructiveArgs.Result.ErrorMessage)
673   Возвращает false
676 Вызывает MoveAssets(ObjectsInFolder, DestPath, SourcePath)
679 Объявляет — TArray<FAssetData> AssetsInOriginalFolder;
680 Вызывает AssetRegistryModule.Get().GetAssetsByPath(*SourcePath, AssetsInOriginalFolder, true)
681 Если (AssetsInOriginalFolder.Num() == 0)
683   Объявляет — TArray<FString> FoldersToDelete;
684   Вызывает FoldersToDelete.Add(SourcePath)
685   Вызывает DeleteFolders(FoldersToDelete)
689 Объявляет — const TOptional<FLinearColor> FolderColor = GetPathColor(SourcePath);
690 Если (FolderColor.IsSet())
692   Вызывает SetPathColor(SourcePath, TOptional<FLinearColor>())
693   Вызывает SetPathColor(DestPath, FolderColor)
697 Объявляет — const FMovedContentFolder ChangedPath = MakeTuple(SourcePath, DestPath);
698 Вызывает OnFolderPathChangedDelegate.Broadcast(MakeArrayView(&ChangedPath, 1))
701 Возвращает true
```

<a id="sym-934382"></a>

## AssetViewUtils::CopyFolders

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 704 · function

```
bool AssetViewUtils::CopyFolders(const TArray<FString> & InSourcePathNames,const FString & DestPath)
```

AST · строки 704–748

```
706 Объявляет — TMap<FString, TArray<UObject*> > SourcePathToLoadedAssets;
709 Объявляет — TArray<FString> SourcePathNames = InSourcePathNames;
710 Вызывает SourcePathNames.Remove(DestPath)
713 Если (!PrepareFoldersForDragDrop(SourcePathNames, SourcePathToLoadedAssets))
715   Возвращает false
719 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
722 Цикл — for ( auto PathIt = SourcePathToLoadedAssets.CreateConstIterator(); PathIt; ++PathIt )
725   Объявляет — const FString SourcePath = PathIt.Key();
726   Объявляет — FString SubFolderName = FPackageName::GetLongPackageAssetName(SourcePath);
727   Объявляет — FString Destination = DestPath + TEXT("/") + SubFolderName;
730   Вызывает AssetRegistryModule.Get().AddPath(Destination)
731   Вызывает OnAlwaysShowPathDelegate.Broadcast(Destination)
734   Если ( PathIt.Value().Num() > 0 )
737     Вызывает ObjectTools::DuplicateObjects( PathIt.Value(), SourcePath, Destination, /*bOpenDialog=*/false )
740   Объявляет — const TOptional<FLinearColor> FolderColor = GetPathColor(SourcePath);
741   Если (FolderColor.IsSet())
743     Вызывает SetPathColor(Destination, FolderColor)
747 Возвращает true
```

<a id="sym-934383"></a>

## AssetViewUtils::MoveFolders

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 750 · function

```
bool AssetViewUtils::MoveFolders(const TArray<FString> & InSourcePathNames,const FString & DestPath)
```

AST · строки 750–861

```
752 Объявляет — TMap<FString, TArray<UObject*> > SourcePathToLoadedAssets;
753 Объявляет — FString DestPathWithTrailingSlash = DestPath / "";
756 Объявляет — TArray<FString> SourcePathNames = InSourcePathNames;
757 Объявляет — TArray<FString> SourcePathNamesToRemove;
758 Цикл — for (auto SourcePathIt = SourcePathNames.CreateConstIterator(); SourcePathIt; ++SourcePathIt)
760   Если (DestPathWithTrailingSlash.StartsWith(*SourcePathIt / ""))
762     Вызывает SourcePathNamesToRemove.Add(*SourcePathIt)
765 Цикл — for (auto SourcePathToRemoveIt = SourcePathNamesToRemove.CreateConstIterator(); SourcePathToRemoveIt; ++SourcePathToRemoveIt)
767   Вызывает SourcePathNames.Remove(*SourcePathToRemoveIt)
771 Если (!PrepareFoldersForDragDrop(SourcePathNames, SourcePathToLoadedAssets))
773   Возвращает false
776 Объявляет — TArray<UObject*> AssetsToMove;
777 Объявляет — TArray<FTopLevelAssetPath> Destinations;
778 Цикл — for (auto PathIt = SourcePathToLoadedAssets.CreateConstIterator(); PathIt; ++PathIt)
780   Вызывает AssetsToMove.Append(PathIt.Value())
782   Объявляет — const FString& SourcePath = PathIt.Key();
783   Объявляет — const FStringView SourcePathPrefix = FPathViews::GetPath(SourcePath);
785   Перебор — for (UObject* Obj : PathIt.Value())
787     Объявляет — FSoftObjectPath SourceObjectPath(Obj);
788     Объявляет — FNameBuilder SourcePackagePath(SourceObjectPath.GetLongPackageFName());
789     Объявляет — FStringView RelativePath = SourcePackagePath.ToView().RightChop(SourcePathPrefix.Len() + 1);
791     Объявляет — FNameBuilder DestPackagePath;
792     Вызывает DestPackagePath.Append(DestPath)
793     Вызывает FPathViews::AppendPath(DestPackagePath, RelativePath)
795     Объявляет — FTopLevelAssetPath Dest(FName(DestPackagePath.ToView()), SourceObjectPath.GetAssetFName());
796     Вызывает Destinations.Add(Dest)
800 Объявляет — FOnPreDestructiveAssetActionArgs PreDestructiveArgs(AssetsToMove, EDestructiveAssetActions::AssetMove, Destinations);
801 Вызывает FEditorDelegates::OnPreDestructiveAssetActionWithArgs.Broadcast(PreDestructiveArgs)
802 Если (!PreDestructiveArgs.Result.bSuccess)
804   Вызывает UE_LOGF(LogAssetViewTools, Warning, "%ls", *PreDestructiveArgs.Result.ErrorMessage)
805   Возвращает false
809 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
811 Объявляет — TArray<TTuple<FString, FString>> ChangedPaths;
814 Цикл — for ( auto PathIt = SourcePathToLoadedAssets.CreateConstIterator(); PathIt; ++PathIt )
817   Объявляет — const FString SourcePath = PathIt.Key();
818   Объявляет — const FString SubFolderName = FPackageName::GetLongPackageAssetName(SourcePath);
819   Объявляет — const FString Destination = DestPathWithTrailingSlash + SubFolderName;
822   Вызывает AssetRegistryModule.Get().AddPath(Destination)
823   Вызывает OnAlwaysShowPathDelegate.Broadcast(Destination)
826   Если ( PathIt.Value().Num() > 0 )
829     Вызывает MoveAssets( PathIt.Value(), Destination, PathIt.Key() )
832   Объявляет — TArray<FString> PathsToRescan;
833   Вызывает PathsToRescan.Add(Destination)
836   Если (DeleteEmptyFolderFromDisk(SourcePath))
838     Вызывает AssetRegistryModule.Get().RemovePath(SourcePath)
840   Иначе
840     Если (PathIt.Value().Num() > 0)
842       Вызывает PathsToRescan.Add(SourcePath)
845   Объявляет — const bool bForceRescan = true;
846   Вызывает AssetRegistryModule.Get().ScanPathsSynchronous(PathsToRescan, bForceRescan)
848   Объявляет — const TOptional<FLinearColor> FolderColor = GetPathColor(SourcePath);
849   Если (FolderColor.IsSet())
851     Вызывает SetPathColor(SourcePath, TOptional<FLinearColor>())
852     Вызывает SetPathColor(Destination, FolderColor)
855   Вызывает ChangedPaths.Add(MakeTuple(SourcePath, Destination))
858 Вызывает OnFolderPathChangedDelegate.Broadcast(ChangedPaths)
860 Возвращает true
```

<a id="sym-934384"></a>

## AssetViewUtils::PrepareFoldersForDragDrop

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 863 · function

```
bool AssetViewUtils::PrepareFoldersForDragDrop(const TArray<FString> & SourcePathNames,TMap<FString,TArray<UObject * >> & OutSourcePathToLoadedAssets)
```

AST · строки 863–939

```
865 Объявляет — TSet<UObject*> AllFoundObjects;
868 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
871 Объявляет — TArray<FString> ObjectPathsToWarnAbout;
872 Цикл — for ( auto PathIt = SourcePathNames.CreateConstIterator(); PathIt; ++PathIt )
875   Объявляет — TArray<FAssetData> AssetDataList;
876   Вызывает AssetRegistryModule.Get().GetAssetsByPath(FName(**PathIt), AssetDataList, true)
878   Цикл — for ( auto AssetIt = AssetDataList.CreateConstIterator(); AssetIt; ++AssetIt )
880     Вызывает ObjectPathsToWarnAbout.Add((*AssetIt).GetObjectPathString())
884 Вызывает GWarn->BeginSlowTask(LOCTEXT("FolderDragDrop_Loading", "Loading folders"), true)
887 Цикл — for ( auto PathIt = SourcePathNames.CreateConstIterator(); PathIt; ++PathIt )
890   Объявляет — TArray<FAssetData> AssetDataList;
891   Вызывает AssetRegistryModule.Get().GetAssetsByPath(FName(**PathIt), AssetDataList, true)
894   Объявляет — TArray<FString> ObjectPaths;
895   Цикл — for ( auto AssetIt = AssetDataList.CreateConstIterator(); AssetIt; ++AssetIt )
897     Вызывает ObjectPaths.Add((*AssetIt).GetObjectPathString())
901   Объявляет — TArray<UObject*> AllLoadedAssets;
902   Объявляет — FLoadAssetsSettings Settings{ .bFollowRedirectors = false, .bLoadWorldPartitionMaps = true, .bLoadAllExternalObjects = true };
907   Вызывает LoadAssetsIfNeeded(ObjectPaths, AllLoadedAssets, Settings)
910   Объявляет — const FString SourcePathWithSlash = *PathIt + TEXT("/");
913   Объявляет — TArray<FString> Filenames;
914   Объявляет — FString RootFolder = FPackageName::LongPackageNameToFilename(SourcePathWithSlash);
915   Вызывает FPackageName::FindPackagesInDirectory(Filenames, RootFolder)
918   Объявляет — TArray<UObject*> ValidLoadedAssets;
919   Цикл — for ( auto AssetIt = AllLoadedAssets.CreateConstIterator(); AssetIt; ++AssetIt )
921     Объявляет — UObject* Asset = *AssetIt;
922     Если ( (Asset->GetClass() != UObjectRedirector::StaticClass() && // Skip object redirectors !AllFoundObjects.Contains(Asset) // Skip assets we have already found to avoid processing them twice ) )
926       Вызывает ValidLoadedAssets.Add(Asset)
927       Вызывает AllFoundObjects.Add(Asset)
932   Вызывает OutSourcePathToLoadedAssets.Add(*PathIt, ValidLoadedAssets)
935 Вызывает GWarn->EndSlowTask()
937 Вызывает ensure(SourcePathNames.Num() == OutSourcePathToLoadedAssets.Num())
938 Возвращает true
```

<a id="sym-934385"></a>

## AssetViewUtils::CaptureThumbnailFromViewport

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 941 · function

```
void AssetViewUtils::CaptureThumbnailFromViewport(FViewport * InViewport,const TArray<FAssetData> & InAssetsToAssign)
```

AST · строки 941–1029

```
944 Объявляет — uint32 SrcWidth = InViewport->GetSizeXY().X;
945 Объявляет — uint32 SrcHeight = InViewport->GetSizeXY().Y;
947 Объявляет — TArray<FColor> OrigBitmap;
948 Если (InViewport->ReadPixels(OrigBitmap))
950   Вызывает check(OrigBitmap.Num() == SrcWidth * SrcHeight)
953   Объявляет — int32 CropSize = FMath::Min<uint32>(SrcWidth, SrcHeight);
955   Объявляет — int32 ScaledSize = FMath::Min<uint32>(ThumbnailTools::DefaultThumbnailSize, CropSize);
958   Объявляет — TArray<FColor> CroppedBitmap;
959   Вызывает CroppedBitmap.AddUninitialized(CropSize*CropSize)
961   Объявляет — int32 CroppedSrcTop = (SrcHeight - CropSize)/2;
962   Объявляет — int32 CroppedSrcLeft = (SrcWidth - CropSize)/2;
963   Цикл — for (int32 Row = 0; Row < CropSize; ++Row)
966     Объявляет — int32 SrcPixelIndex = (CroppedSrcTop+Row)*SrcWidth + CroppedSrcLeft;
967     Объявляет — const void* SrcPtr = &(OrigBitmap[SrcPixelIndex]);
968     Объявляет — void* DstPtr = &(CroppedBitmap[Row*CropSize]);
969     Вызывает FMemory::Memcpy(DstPtr, SrcPtr, CropSize*4)
973   Объявляет — TArray<FColor> ScaledBitmap;
974   Если (ScaledSize < CropSize)
976     Вызывает FImageUtils::ImageResize( CropSize, CropSize, CroppedBitmap, ScaledSize, ScaledSize, ScaledBitmap, true )
978   Иначе
981     Записывает в ScaledBitmap значение CroppedBitmap
985   Объявляет — FObjectThumbnail TempThumbnail;
986   Вызывает TempThumbnail.SetImageSize( ScaledSize, ScaledSize )
987   Объявляет — TArray<uint8>& ThumbnailByteArray = TempThumbnail.AccessImageData();
990   Объявляет — int32 MemorySize = ScaledSize*ScaledSize*sizeof(FColor);
991   Вызывает ThumbnailByteArray.AddUninitialized(MemorySize)
992   Вызывает FMemory::Memcpy(&(ThumbnailByteArray[0]), &(ScaledBitmap[0]), MemorySize)
994   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
997   Цикл — for ( auto AssetIt = InAssetsToAssign.CreateConstIterator(); AssetIt; ++AssetIt )
999     Объявляет — const FAssetData& CurrentAsset = *AssetIt;
1002     Объявляет — const FString ObjectFullName = CurrentAsset.GetFullName();
1003     Объявляет — const FString PackageName = CurrentAsset.PackageName.ToString();
1005     Объявляет — UPackage* AssetPackage = CurrentAsset.GetPackage();
1006     Если ( ensure(AssetPackage) )
1008       Объявляет — FObjectThumbnail* NewThumbnail = ThumbnailTools::CacheThumbnail(ObjectFullName, &TempThumbnail, AssetPackage);
1009       Если ( ensure(NewThumbnail) )
1012         Вызывает AssetPackage->MarkPackageDirty()
1015         Вызывает NewThumbnail->MarkAsDirty()
1018         Если ( CurrentAsset.IsAssetLoaded() )
1020           Вызывает CurrentAsset.GetAsset()->PostEditChange()
1024         Вызывает NewThumbnail->SetCreatedAfterCustomThumbsEnabled()
```

<a id="sym-934386"></a>

## AssetViewUtils::ClearCustomThumbnails

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1031 · function

```
void AssetViewUtils::ClearCustomThumbnails(const TArray<FAssetData> & InAssetsToAssign)
```

AST · строки 1031–1063

```
1033 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
1036 Цикл — for ( auto AssetIt = InAssetsToAssign.CreateConstIterator(); AssetIt; ++AssetIt )
1038   Объявляет — const FAssetData& CurrentAsset = *AssetIt;
1041   Если ( AssetToolsModule.Get().AssetUsesGenericThumbnail( CurrentAsset ) )
1044     Объявляет — const FString ObjectFullName = CurrentAsset.GetFullName();
1047     Объявляет — UPackage* AssetPackage = CurrentAsset.GetPackage();
1048     Если ( ensure(AssetPackage) )
1050       Вызывает ThumbnailTools::CacheEmptyThumbnail( ObjectFullName, AssetPackage)
1053       Вызывает AssetPackage->MarkPackageDirty()
1056       Если ( CurrentAsset.IsAssetLoaded() )
1058         Вызывает CurrentAsset.GetAsset()->PostEditChange()
```

<a id="sym-934387"></a>

## AssetViewUtils::AssetHasCustomThumbnail

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1065 · function

```
bool AssetViewUtils::AssetHasCustomThumbnail(const FAssetData & AssetData)
```

AST · строки 1065–1074

```
1067 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
1068 Если ( AssetToolsModule.Get().AssetUsesGenericThumbnail(AssetData) )
1070   Возвращает ThumbnailTools::AssetHasCustomThumbnail(AssetData.GetFullName())
1073 Возвращает false
```

<a id="sym-934388"></a>

## AssetViewUtils::IsProjectFolder

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1076 · function

```
bool AssetViewUtils::IsProjectFolder(const FStringView InPath,const bool bIncludePlugins)
```

AST · строки 1076–1096

```
1078 Объявляет — static const FString ProjectPathWithSlash = TEXT("/Game");
1079 Объявляет — static const FString ProjectPathWithoutSlash = TEXT("Game");
1081 Если (InPath.StartsWith(ProjectPathWithSlash) || InPath == ProjectPathWithoutSlash)
1083   Возвращает true
1086 Если (bIncludePlugins)
1088   Объявляет — EPluginLoadedFrom PluginSource = EPluginLoadedFrom::Engine;
1089   Если (IsPluginFolder(InPath, &PluginSource))
1091     Возвращает PluginSource == EPluginLoadedFrom::Project
1095 Возвращает false
```

<a id="sym-934389"></a>

## AssetViewUtils::IsEngineFolder

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1098 · function

```
bool AssetViewUtils::IsEngineFolder(const FStringView InPath,const bool bIncludePlugins)
```

AST · строки 1098–1118

```
1100 Объявляет — static const FString EnginePathWithSlash = TEXT("/Engine");
1101 Объявляет — static const FString EnginePathWithoutSlash = TEXT("Engine");
1103 Если (InPath.StartsWith(EnginePathWithSlash) || InPath == EnginePathWithoutSlash)
1105   Возвращает true
1108 Если (bIncludePlugins)
1110   Объявляет — EPluginLoadedFrom PluginSource = EPluginLoadedFrom::Engine;
1111   Если (IsPluginFolder(InPath, &PluginSource))
1113     Возвращает PluginSource == EPluginLoadedFrom::Engine
1117 Возвращает false
```

<a id="sym-934390"></a>

## AssetViewUtils::IsDevelopersFolder

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1120 · function

```
bool AssetViewUtils::IsDevelopersFolder(const FStringView InPath)
```

AST · строки 1120–1124

```
1122 Объявляет — static const FString DeveloperPathWithoutSlash = FPackageName::FilenameToLongPackageName(FPaths::GameDevelopersDir()).LeftChop(1);
1123 Возвращает InPath.StartsWith(DeveloperPathWithoutSlash) && (InPath.Len() == DeveloperPathWithoutSlash.Len() || InPath[DeveloperPathWithoutSlash.Len()] == TEXT('/'))
```

<a id="sym-934391"></a>

## AssetViewUtils::IsPluginFolder

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1126 · function

```
bool AssetViewUtils::IsPluginFolder(const FStringView InPath,EPluginLoadedFrom * OutPluginSource)
```

AST · строки 1126–1139

```
1128 Если (TSharedPtr<IPlugin> Plugin = GetPluginForFolder(InPath))
1130   Если (OutPluginSource)
1132     Записывает в *OutPluginSource значение Plugin->GetLoadedFrom()
1135   Возвращает true
1138 Возвращает false
```

<a id="sym-934392"></a>

## AssetViewUtils::GetPluginForFolder

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1141 · function

```
TSharedPtr<IPlugin> AssetViewUtils::GetPluginForFolder(const FStringView InPath)
```

AST · строки 1141–1164

```
1143 Объявляет — FStringView PluginName(InPath);
1144 Если (PluginName.StartsWith(TEXT('/')))
1146   Вызывает PluginName.RightChopInline(1)
1149 Объявляет — int32 FoundIndex = INDEX_NONE;
1150 Если (PluginName.FindChar(TEXT('/'), FoundIndex))
1152   Вызывает PluginName.LeftInline(FoundIndex)
1155 Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName))
1157   Если (Plugin->IsEnabled() && Plugin->CanContainContent())
1159     Возвращает Plugin
1163 Возвращает nullptr
```

<a id="sym-934393"></a>

## AssetViewUtils::GetObjectsInAssetData

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1166 · function

```
void AssetViewUtils::GetObjectsInAssetData(const TArray<FAssetData> & AssetList,TArray<UObject * > & OutDroppedObjects,bool bLoadAllExternalObjects)
```

AST · строки 1166–1177

```
1168 Цикл — for (int32 AssetIdx = 0; AssetIdx < AssetList.Num(); ++AssetIdx)
1170   Объявляет — const FAssetData& AssetData = AssetList[AssetIdx];
1171   Объявляет — UObject* Obj = AssetData.GetAsset(bLoadAllExternalObjects ? TSet<FName> { ULevel::LoadAllExternalObjectsTag } : TSet<FName>());
1172   Если (Obj)
1174     Вызывает OutDroppedObjects.Add(Obj)
```

<a id="sym-934394"></a>

## AssetViewUtils::GetObjectsInAssetData

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1179 · function

```
void AssetViewUtils::GetObjectsInAssetData(const TArray<FAssetData> & AssetList,TArray<UObject * > & OutDroppedObjects)
```

AST · строки 1179–1183

```
1181 Объявляет — const bool bLoadAllExternalObjects = false;
1182 Вызывает GetObjectsInAssetData(AssetList, OutDroppedObjects, bLoadAllExternalObjects)
```

<a id="sym-934395"></a>

## AssetViewUtils::IsValidFolderName

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1185 · function

```
bool AssetViewUtils::IsValidFolderName(const FString & FolderName,FText & Reason)
```

AST с фрагментами · строки 1185–1229

```
1188 Если ( FolderName.Len() == 0 )
1190   Записывает в Reason значение LOCTEXT( "InvalidFolderName_IsTooShort", "Please provide a name for this folder." )
1191   Возвращает false
1194 Если ( FolderName.Len() > GetMaxCookPathLen())
1196   Записывает в Reason значение FText::Format( LOCTEXT("InvalidFolderName_TooLongForCooking", "Filename '{0}' is too long; this may interfere with cooking for consoles. Unreal filenames should be no longer than {1} characters." ), FText::FromString(FolderName), FText::AsNumber(GetMaxCookPathLen()) )
1198   Возвращает false
1201 Объявляет — const FString InvalidChars = INVALID_LONGPACKAGE_CHARACTERS TEXT("/[]");
1204 Объявляет — FString Char;
1205 Цикл — for( int32 CharIdx = 0; CharIdx < FolderName.Len(); ++CharIdx )
1207   Записывает в Char значение FolderName.Mid(CharIdx, 1)
1209   Если ( InvalidChars.Contains(*Char) )
1211     Объявляет — FString ReadableInvalidChars = InvalidChars;
1212     Вызывает ReadableInvalidChars.ReplaceInline(TEXT("\r"), TEXT(""))
1213     Вызывает ReadableInvalidChars.ReplaceInline(TEXT("\n"), TEXT(""))
1214     Вызывает ReadableInvalidChars.ReplaceInline(TEXT("\t"), TEXT(""))
1216     Записывает в Reason значение FText::Format(LOCTEXT("InvalidFolderName_InvalidCharacters", "A folder name may not contain any of the following characters: {0}"), FText::FromString(ReadableInvalidChars))
1217     Возвращает false
1222 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
1223 Если (!AssetToolsModule.Get().IsNameAllowed(FolderName, &Reason))
1225   Возвращает false
1228 Возвращает FFileHelper::IsFilenameValidForSaving( FolderName, Reason )
```

<a id="sym-934396"></a>

## AssetViewUtils::DoesFolderExist

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1231 · function

```
bool AssetViewUtils::DoesFolderExist(const FString & FolderPath)
```

AST · строки 1231–1246

```
1233 Объявляет — TArray<FString> SubPaths;
1234 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1235 Вызывает AssetRegistryModule.Get().GetSubPaths(FPaths::GetPath(FolderPath), SubPaths, false)
1237 Цикл — for(auto SubPathIt(SubPaths.CreateConstIterator()); SubPathIt; SubPathIt++)
1239   Если ( *SubPathIt == FolderPath )
1241     Возвращает true
1245 Возвращает false
```

<a id="sym-934397"></a>

## AssetViewUtils::LoadColor

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1248 · function

```
const TSharedPtr<FLinearColor> AssetViewUtils::LoadColor(const FString & FolderPath)
```

AST · строки 1248–1256

```
1250 Объявляет — TOptional<FLinearColor> FoundColor = GetPathColor(FolderPath);
1251 Если (FoundColor.IsSet())
1253   Возвращает MakeShared<FLinearColor>(FoundColor.GetValue())
1255 Возвращает TSharedPtr<FLinearColor>()
```

<a id="sym-934398"></a>

## AssetViewUtils::GetPathColor

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1258 · function

```
TOptional<FLinearColor> AssetViewUtils::GetPathColor(const FString & FolderPath)
```

AST · строки 1258–1308

```
1260 Объявляет — auto GetPathColorInternal = [](const FString& InPath) -> TOptional<FLinearColor> { // See if we have a value cached first FLinearColor* CachedColor = PathColors.Find(InPath); if(CachedColor) { return *CachedColor; } // Loads the color of folder at the given path from the config if(FPaths::FileExists(GEditorPerProjectIni)) { // Create a new entry from the config, skip if it's default FString ColorStr; if(GConfig->GetString(TEXT("PathColor"), *InPath, ColorStr, GEditorPerProjectIni)) { FLinearColor Color; if(Color.InitFromString(ColorStr) && !Color.Equals(GetDefaultColor())) { return PathColors.Add(InPath, FLinearColor(Color)); } } else { return PathColors.Add(InPath, FLinearColor(GetDefaultColor())); } } return TOptional<FLinearColor>(); };
1292 Объявляет — TOptional<FLinearColor> FoundColor = GetPathColorInternal(FolderPath);
1293 Если (FoundColor.IsSet())
1295   Возвращает FoundColor
1300 Объявляет — FString RelativePath;
1301 Если (FPackageName::TryConvertLongPackageNameToFilename(FolderPath / FString(), RelativePath))
1303   Возвращает GetPathColorInternal(RelativePath)
1307 Возвращает TOptional<FLinearColor>()
```

<a id="sym-934399"></a>

## AssetViewUtils::GetPathColor::__anon265bed610202

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1261 · function

```
TOptional<FLinearColor> AssetViewUtils::GetPathColor::__anon265bed610202(const FString& InPath)
```

Лямбда AST · строки 1261–1289

```
1260 Захват лямбды — []
1263 Объявляет — FLinearColor* CachedColor = PathColors.Find(InPath);
1264 Если (CachedColor)
1266   Возвращает *CachedColor
1270 Если (FPaths::FileExists(GEditorPerProjectIni))
1273   Объявляет — FString ColorStr;
1274   Если (GConfig->GetString(TEXT("PathColor"), *InPath, ColorStr, GEditorPerProjectIni))
1276     Объявляет — FLinearColor Color;
1277     Если (Color.InitFromString(ColorStr) && !Color.Equals(GetDefaultColor()))
1279       Возвращает PathColors.Add(InPath, FLinearColor(Color))
1282   Иначе
1284     Возвращает PathColors.Add(InPath, FLinearColor(GetDefaultColor()))
1288 Возвращает TOptional<FLinearColor>()
```

<a id="sym-934400"></a>

## AssetViewUtils::SaveColor

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1310 · function

```
void AssetViewUtils::SaveColor(const FString & FolderPath,const TSharedPtr<FLinearColor> & FolderColor,bool bForceAdd)
```

AST · строки 1310–1322

```
1312 Объявляет — TOptional<FLinearColor> OptionalFolderColor;
1313 Если (FolderColor)
1315   Записывает в OptionalFolderColor значение *FolderColor.Get()
1317 Иначе
1317   Если (bForceAdd)
1319     Записывает в OptionalFolderColor значение GetDefaultColor()
1321 Вызывает SetPathColor(FolderPath, OptionalFolderColor)
```

<a id="sym-934401"></a>

## AssetViewUtils::SetPathColor

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1324 · function

```
void AssetViewUtils::SetPathColor(const FString & FolderPath,TOptional<FLinearColor> FolderColor)
```

AST · строки 1324–1372

```
1326 Объявляет — auto SetPathColorInternal = [](const FString& InPath, FLinearColor InFolderColor) { // Saves the color of the folder to the config if(FPaths::FileExists(GEditorPerProjectIni)) { GConfig->SetString(TEXT("PathColor"), *InPath, *InFolderColor.ToString(), GEditorPerProjectIni); } // Update the map too PathColors.Add(InPath, InFolderColor); FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().GetModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); ContentBrowserModule.GetOnSetFolderColor().Broadcast(InPath); };
1341 Объявляет — auto RemoveColorInternal = [](const FString& InPath) { // Remove the color of the folder from the config if(FPaths::FileExists(GEditorPerProjectIni)) { GConfig->RemoveKey(TEXT("PathColor"), *InPath, GEditorPerProjectIni); } // Update the map too PathColors.Remove(InPath); };
1354 Объявляет — const bool bRemove = !FolderColor.IsSet() || FolderColor->Equals(GetDefaultColor());
1355 Если (bRemove)
1357   Вызывает RemoveColorInternal(FolderPath)
1359 Иначе
1361   Вызывает SetPathColorInternal(FolderPath, FolderColor.GetValue())
1366 Объявляет — FString RelativePath;
1367 Если (FPackageName::TryConvertLongPackageNameToFilename(FolderPath / FString(), RelativePath))
1369   Возвращает RemoveColorInternal(RelativePath)
```

<a id="sym-934402"></a>

## AssetViewUtils::SetPathColor::__anon265bed610302

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1327 · function

```
AssetViewUtils::SetPathColor::__anon265bed610302(const FString& InPath, FLinearColor InFolderColor)
```

Лямбда AST · строки 1327–1339

```
1326 Захват лямбды — []
1329 Если (FPaths::FileExists(GEditorPerProjectIni))
1331   Вызывает GConfig->SetString(TEXT("PathColor"), *InPath, *InFolderColor.ToString(), GEditorPerProjectIni)
1335 Вызывает PathColors.Add(InPath, InFolderColor)
1337 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().GetModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
1338 Вызывает ContentBrowserModule.GetOnSetFolderColor().Broadcast(InPath)
```

<a id="sym-934403"></a>

## AssetViewUtils::SetPathColor::__anon265bed610402

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1342 · function

```
AssetViewUtils::SetPathColor::__anon265bed610402(const FString& InPath)
```

Лямбда AST · строки 1342–1351

```
1341 Захват лямбды — []
1344 Если (FPaths::FileExists(GEditorPerProjectIni))
1346   Вызывает GConfig->RemoveKey(TEXT("PathColor"), *InPath, GEditorPerProjectIni)
1350 Вызывает PathColors.Remove(InPath)
```

<a id="sym-934404"></a>

## AssetViewUtils::HasCustomColors

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1374 · function

```
bool AssetViewUtils::HasCustomColors(TArray<FLinearColor> * OutColors)
```

AST · строки 1374–1426

```
1378 Объявляет — bool bHasCustom = false;
1379 Если (FPaths::FileExists(GEditorPerProjectIni))
1382   Объявляет — TArray< FString > Section;
1383   Вызывает GConfig->GetSection( TEXT("PathColor"), Section, GEditorPerProjectIni )
1385   Цикл — for( int32 SectionIndex = 0; SectionIndex < Section.Num(); SectionIndex++ )
1387     Объявляет — FString EntryStr = Section[ SectionIndex ];
1388     Вызывает EntryStr.TrimStartInline()
1390     Объявляет — FString PathStr;
1391     Объявляет — FString ColorStr;
1392     Если ( EntryStr.Split( TEXT( "=" ), &PathStr, &ColorStr ) )
1395       Объявляет — FLinearColor CurrentColor;
1396       Если ( CurrentColor.InitFromString( ColorStr ) && !CurrentColor.Equals( GetDefaultColor() ) )
1398         Записывает в bHasCustom значение true
1399         Если ( OutColors )
1402           Объявляет — bool bAdded = false;
1403           Цикл — for( int32 ColorIndex = 0; ColorIndex < OutColors->Num(); ColorIndex++ )
1405             Объявляет — const FLinearColor& Color = (*OutColors)[ ColorIndex ];
1406             Если ( CurrentColor.Equals( Color ) )
1408               Записывает в bAdded значение true
1409               Выходит из ближайшего цикла или switch — break;
1412           Если ( !bAdded )
1414             Вызывает OutColors->Add( CurrentColor )
1417         Иначе
1419           Выходит из ближайшего цикла или switch — break;
1425 Возвращает bHasCustom
```

<a id="sym-934405"></a>

## AssetViewUtils::GetDefaultColor

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1428 · function

```
FLinearColor AssetViewUtils::GetDefaultColor()
```

AST · строки 1428–1433

```
1431 Объявляет — static const FName FolderColorName("ContentBrowser.DefaultFolderColor");
1432 Возвращает FAppStyle::Get().GetSlateColor(FolderColorName).GetSpecifiedColor()
```

<a id="sym-934406"></a>

## AssetViewUtils::GetMaxFullPathLength

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1440 · function

```
int32 AssetViewUtils::GetMaxFullPathLength()
```

AST · строки 1440–1448

```
1442 Объявляет — int32 MaxFullPathLength = CVarMaxFullPathLength->GetValueOnGameThread();
1443 Если (MaxFullPathLength <= 0)
1445   Записывает в MaxFullPathLength значение GetMaxCookPathLen()
1447 Возвращает MaxFullPathLength
```

<a id="sym-934407"></a>

## AssetViewUtils::IsValidObjectPathForCreate

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1452 · function

```
bool AssetViewUtils::IsValidObjectPathForCreate(const FString & ObjectPath,FText & OutErrorMessage,bool bAllowExistingAsset)
```

Возвращает результат IsValidObjectPathForCreate с аргументами ObjectPath, nullptr, OutErrorMessage, bAllowExistingAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1452–1455

```
1454 Возвращает IsValidObjectPathForCreate(ObjectPath, nullptr, OutErrorMessage, bAllowExistingAsset)
```

<a id="sym-934408"></a>

## AssetViewUtils::IsValidObjectPathForCreate

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1457 · function

```
bool AssetViewUtils::IsValidObjectPathForCreate(const FString & ObjectPath,const UClass * ObjectClass,FText & OutErrorMessage,bool bAllowExistingAsset)
```

AST с фрагментами · строки 1457–1547

```
1459 Объявляет — const FString ObjectName = FPackageName::ObjectPathToPathWithinPackage(ObjectPath);
1462 Если (!FName::IsValidXName( ObjectName, INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS, &OutErrorMessage))
1465   Возвращает false
1468 Объявляет — const FString PackageName = FPackageName::ObjectPathToPackageName(ObjectPath);
1470 Если (!IsValidPackageForCooking(PackageName, OutErrorMessage))
1472   Возвращает false
1476 Если ( ObjectPath.Len() >= NAME_SIZE )
1478   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("AssetNameTooLong", "The name for the asset is too long, the maximum is '{0}'. \nPlease choose a shorter name for the asset or create it in a shallower folder structure."), FText::AsNumber(NAME_SIZE - 1))
1481   Возвращает false
1485 Объявляет — FString RelativePathFilename;
1486 Если (!FPackageName::TryConvertLongPackageNameToFilename(PackageName, RelativePathFilename, FPackageName::GetAssetPackageExtension()))
1488   Записывает в OutErrorMessage значение LOCTEXT("ConvertToFilename", "Package name could not be converted to file name.")
1489   Возвращает false
1492 Объявляет — const FString FullPath = FPaths::ConvertRelativePathToFull(RelativePathFilename);
1493 Если (int32 MaxFullPathLength = GetMaxFullPathLength(); FullPath.Len() > MaxFullPathLength)
1497   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("AssetPathTooLong", "The absolute file path for the asset is too long, the maximum is '{0}'. \nPlease choose a shorter name for the asset or create it in a shallower folder structure."), FText::AsNumber(MaxFullPathLength))
1500   Возвращает false
1504 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1505 Объявляет — FAssetData ExistingAsset = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(ObjectPath));
1506 Если (ExistingAsset.IsValid())
1509   Если (ObjectClass && !ExistingAsset.IsInstanceOf(ObjectClass))
1511     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("RenameAssetOtherTypeAlreadyExists", "An asset of type '{0}' already exists at this location with the name '{1}'."), FText::FromString(ExistingAsset.AssetClassPath.ToString()), FText::FromString(ObjectName))
1514     Возвращает false
1517   Иначе
1517     Если (!bAllowExistingAsset)
1519       Записывает в OutErrorMessage значение FText::Format( LOCTEXT("RenameAssetAlreadyExists", "An asset already exists at this location with the name '{0}'."), FText::FromString( ObjectName ) )
1522       Возвращает false
1527 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
1528 Если (!AssetToolsModule.Get().IsNameAllowed(ObjectName, &OutErrorMessage))
1530   Возвращает false
1539 Если ( !FFileHelper::IsFilenameValidForSaving(ObjectName, OutErrorMessage) )
1542   Возвращает false
1546 Возвращает true
```

<a id="sym-934409"></a>

## AssetViewUtils::IsValidFolderPathForCreate

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1549 · function

```
bool AssetViewUtils::IsValidFolderPathForCreate(const FString & InFolderPath,const FString & NewFolderName,FText & OutErrorMessage,bool bAllowExistingFolder)
```

AST · строки 1549–1591

```
1551 Если (!IsValidFolderName(NewFolderName, OutErrorMessage))
1553   Возвращает false
1556 Объявляет — const FString NewFolderPath = InFolderPath / NewFolderName;
1558 Если (!bAllowExistingFolder && DoesFolderExist(NewFolderPath))
1560   Записывает в OutErrorMessage значение LOCTEXT("RenameFolderAlreadyExists", "A folder already exists at this location with this name.")
1561   Возвращает false
1565 Если (NewFolderPath.Len() >= NAME_SIZE)
1567   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("PackagePathTooLong", "The path for the folder is too deep, the maximum is '{0}'. \nPlease choose a shorter name for the folder or create it in a shallower folder structure."), FText::AsNumber(NAME_SIZE - 1))
1570   Возвращает false
1574 Если (NewFolderPath.Len() > GetMaxCookPathLen() - MAX_CLASS_NAME_LENGTH)
1577   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("RenameFolderPathTooLong", "The full path for the folder is too deep, the maximum is '{0}'. Please choose a shorter name for the folder or create it in a shallower folder structure."), FText::AsNumber(GetMaxCookPathLen()))
1580   Возвращает false
1583 Объявляет — const bool bDisplayL10N = GetDefault<UContentBrowserSettings>()->GetDisplayL10NFolder();
1584 Если (!bDisplayL10N && FPackageName::IsLocalizedPackage(NewFolderPath))
1586   Записывает в OutErrorMessage значение LOCTEXT("LocalizationFolderReserved", "The L10N folder is reserved for localized content and is currently hidden.")
1587   Возвращает false
1590 Возвращает true
```

<a id="sym-934410"></a>

## AssetViewUtils::GetPackagePathWithinRoot

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1593 · function

```
FString AssetViewUtils::GetPackagePathWithinRoot(const FString & PackageName)
```

AST · строки 1593–1608

```
1595 Объявляет — const FString AbsoluteRootPath = FPaths::ConvertRelativePathToFull(FPaths::RootDir());
1597 Объявляет — FString RelativePathToAsset;
1598 Если (FPackageName::TryConvertLongPackageNameToFilename(PackageName, RelativePathToAsset))
1600   Объявляет — const FString AbsolutePathToAsset = FPaths::ConvertRelativePathToFull(RelativePathToAsset);
1602   Записывает в RelativePathToAsset значение AbsolutePathToAsset
1603   Вызывает FPaths::RemoveDuplicateSlashes(RelativePathToAsset)
1604   Вызывает RelativePathToAsset.RemoveFromStart(AbsoluteRootPath, ESearchCase::CaseSensitive)
1607 Возвращает RelativePathToAsset
```

<a id="sym-934411"></a>

## AssetViewUtils::GetPackageLengthForCooking

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1610 · function

```
int32 AssetViewUtils::GetPackageLengthForCooking(const FString & PackageName,bool bIsInternalBuild,FString CookSubPath)
```

AST · строки 1610–1688

```
1612 Объявляет — FString RelativePathToAsset;
1613 Если (!FPackageName::TryConvertLongPackageNameToFilename(PackageName, RelativePathToAsset, FPackageName::GetAssetPackageExtension()))
1615   Возвращает 0
1618 Объявляет — const TCHAR* GameName = FApp::GetProjectName();
1620 Объявляет — const TSharedPtr<IPlugin> PluginContainingAsset = GetPluginForFolder(PackageName);
1621 Объявляет — const bool bIsEngineAsset = IsEngineFolder(PackageName) || (PluginContainingAsset && PluginContainingAsset->GetLoadedFrom() == EPluginLoadedFrom::Engine);
1622 Объявляет — const bool bIsProjectAsset = !bIsEngineAsset;
1625 Если (CookSubPath.IsEmpty())
1627   Записывает в CookSubPath значение FPaths::Combine(TEXT("Saved"), TEXT("Cooked"), TEXT("Android_ASTCClient"), bIsEngineAsset ? TEXT("Engine") : GameName, TEXT(""))
1629 Иначе
1631   Записывает в CookSubPath значение FPaths::Combine(CookSubPath, bIsEngineAsset ? TEXT("Engine") : GameName, TEXT(""))
1634 Объявляет — const FString AbsolutePathToAsset = FPaths::ConvertRelativePathToFull(RelativePathToAsset);
1636 Объявляет — FString AbsoluteTargetPath = FPaths::ConvertRelativePathToFull(bIsEngineAsset ? FPaths::EngineDir() : FPaths::ProjectDir());
1638 Объявляет — int32 AssetPathRelativeToCookRootLen = AbsolutePathToAsset.Len();
1639 Если (AbsolutePathToAsset.StartsWith(AbsoluteTargetPath, ESearchCase::IgnoreCase))
1641   Обновляет AssetPathRelativeToCookRootLen операцией -= с AbsoluteTargetPath.Len()
1643 Иначе
1643   Если (ensureMsgf(PluginContainingAsset, TEXT("Only plugins can exist outside of the expected target path of '%s'. '%s' will not calculate an accurate result!"), *AbsoluteTargetPath, *AbsolutePathToAsset))
1645     Объявляет — const FString AbsolutePluginRootPath = FPaths::ConvertRelativePathToFull(PluginContainingAsset->GetBaseDir());
1646     Если (ensureMsgf(AbsolutePathToAsset.StartsWith(AbsolutePluginRootPath, ESearchCase::IgnoreCase), TEXT("%s should start with %s"), *AbsolutePathToAsset, *AbsolutePluginRootPath))
1648       Обновляет AssetPathRelativeToCookRootLen операцией -= с AbsolutePluginRootPath.Len()
1649       Обновляет AssetPathRelativeToCookRootLen операцией += с FCString::Strlen(TEXT("Plugins/GameFeatures/XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX"))
1652     Если (FString ExternalPluginCookedRootPath = CVarExternalPluginCookedRootPath->GetValueOnGameThread(); ExternalPluginCookedRootPath.Len() > 0)
1654       Записывает в bIsInternalBuild значение false
1655       Записывает в AbsoluteTargetPath значение MoveTemp(ExternalPluginCookedRootPath)
1656       Обновляет AbsoluteTargetPath операцией /= с FString()
1660 Если (bIsInternalBuild)
1663   Объявляет — const FString AbsoluteUERootPath = FPaths::ConvertRelativePathToFull(FPaths::RootDir());
1664   Если (AbsoluteTargetPath.StartsWith(AbsoluteUERootPath, ESearchCase::IgnoreCase))
1667     Объявляет — int32 CookPathRelativeToTargetRootLen = CookSubPath.Len();
1668     Обновляет CookPathRelativeToTargetRootLen операцией += с (AbsoluteTargetPath.Len() - AbsoluteUERootPath.Len())
1670     Объявляет — int32 InternalCookPathLen = FCString::Strlen(TEXT("d:/build/XXX+RXX.XX+Inc/Sync")) + CookPathRelativeToTargetRootLen + AssetPathRelativeToCookRootLen;
1674     Объявляет — const bool bIsGameFeaturePlugin = AbsolutePathToAsset.Contains(TEXT("/Plugins/GameFeatures/"));
1675     Если (PluginContainingAsset && bIsProjectAsset && !bIsGameFeaturePlugin)
1678       Объявляет — constexpr int32 MaxGameNameLen = 20;
1679       Обновляет InternalCookPathLen операцией += с FMath::Max(0, MaxGameNameLen - FCString::Strlen(GameName))
1682     Возвращает InternalCookPathLen
1687 Возвращает AbsoluteTargetPath.Len() + CookSubPath.Len() + AssetPathRelativeToCookRootLen
```

<a id="sym-934412"></a>

## AssetViewUtils::IsValidPackageForCooking

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1690 · function

```
bool AssetViewUtils::IsValidPackageForCooking(const FString & PackageName,FText & OutErrorMessage)
```

AST · строки 1690–1720

```
1692 Объявляет — int32 AbsoluteCookPathToAssetLength = GetPackageLengthForCooking(PackageName, FEngineBuildSettings::IsInternalBuild());
1694 Объявляет — int32 MaxCookPathLen = GetMaxCookPathLen();
1695 Если (AbsoluteCookPathToAssetLength > MaxCookPathLen)
1704   Если (FEngineBuildSettings::IsInternalBuild())
1707     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("AssetCookingPathTooLongForBuildMachine", "The path to the asset is too long '{0}' for cooking by the build machines, the maximum is '{1}'\nPlease choose a shorter name for the asset or create it in a shallower folder structure with shorter folder names."), FText::AsNumber(AbsoluteCookPathToAssetLength), FText::AsNumber(MaxCookPathLen))
1709   Иначе
1712     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("AssetCookingPathTooLong", "The path to the asset is too long '{0}', the maximum for cooking is '{1}'\nPlease choose a shorter name for the asset or create it in a shallower folder structure with shorter folder names."), FText::AsNumber(AbsoluteCookPathToAssetLength), FText::AsNumber(MaxCookPathLen))
1716   Возвращает false
1719 Возвращает true
```

<a id="sym-934413"></a>

## AssetViewUtils::GetMaxAssetPathLen

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1722 · function

```
int32 AssetViewUtils::GetMaxAssetPathLen()
```

AST · строки 1722–1736

```
1724 Объявляет — const int32 PathRootAffordance = 50;
1726 Если ( GetDefault<UEditorExperimentalSettings>()->bEnableLongPathsSupport )
1729   Возвращает FPlatformMisc::GetMaxPathLength() - PathRootAffordance
1731 Иначе
1734   Возвращает 260 - PathRootAffordance
```

<a id="sym-934414"></a>

## AssetViewUtils::GetMaxCookPathLen

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1738 · function

```
int32 AssetViewUtils::GetMaxCookPathLen()
```

AST · строки 1738–1750

```
1740 Если (GetDefault<UEditorExperimentalSettings>()->bEnableLongPathsSupport)
1743   Возвращает FPlatformMisc::GetMaxPathLength()
1745 Иначе
1748   Возвращает 260
```

<a id="sym-934415"></a>

## GetOutOfDatePackageDependencies

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1753 · function

```
void GetOutOfDatePackageDependencies(const TArray<FString> & InPackagesThatWillBeSynced,TArray<FString> & OutDependenciesThatAreOutOfDate)
```

AST · строки 1753–1830

```
1755 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1759 Объявляет — TSet<FName> AllPackages;
1760 Объявляет — TArray<FName> AllPackagesArray;
1762 Вызывает AllPackages.Reserve(InPackagesThatWillBeSynced.Num())
1763 Вызывает AllPackagesArray.Reserve(InPackagesThatWillBeSynced.Num())
1765 Перебор — for (const FString& PackageName : InPackagesThatWillBeSynced)
1767   Объявляет — const FName PackageFName = *PackageName;
1768   Вызывает AllPackages.Emplace(PackageFName)
1769   Вызывает AllPackagesArray.Emplace(PackageFName)
1774 Объявляет — TArray<FString> AllDependencies;
1776 Цикл — for (int32 PackageIndex = 0; PackageIndex < AllPackagesArray.Num(); ++PackageIndex)
1778   Объявляет — const FName PackageName = AllPackagesArray[PackageIndex];
1780   Объявляет — TArray<FName> PackageDependencies;
1781   Вызывает AssetRegistryModule.GetDependencies(PackageName, PackageDependencies, UE::AssetRegistry::EDependencyCategory::Package)
1783   Перебор — for (const FName& PackageDependency : PackageDependencies)
1785     Если (!AllPackages.Contains(PackageDependency))
1787       Вызывает AllPackages.Emplace(PackageDependency)
1788       Вызывает AllPackagesArray.Emplace(PackageDependency)
1790       Объявляет — FString PackageDependencyStr = PackageDependency.ToString();
1791       Если (!FPackageName::IsScriptPackage(PackageDependencyStr) && FPackageName::IsValidLongPackageName(PackageDependencyStr))
1793         Вызывает AllDependencies.Emplace(MoveTemp(PackageDependencyStr))
1801 Если (AllDependencies.Num() > 0)
1803   Объявляет — ISourceControlProvider& SCCProvider = ISourceControlModule::Get().GetProvider();
1805   Объявляет — TArray<FString> DependencyFilenames = SourceControlHelpers::PackageFilenames(AllDependencies);
1806   Цикл — for (int32 DependencyIndex = 0; DependencyIndex < AllDependencies.Num(); ++DependencyIndex)
1809     Если (!FPaths::FileExists(DependencyFilenames[DependencyIndex]))
1811       Вызывает AllDependencies.RemoveAt(DependencyIndex, EAllowShrinking::No)
1812       Вызывает DependencyFilenames.RemoveAt(DependencyIndex, EAllowShrinking::No)
1813       Операция — --DependencyIndex
1817   Вызывает SCCProvider.Execute(ISourceControlOperation::Create<FUpdateStatus>(), DependencyFilenames)
1818   Цикл — for (int32 DependencyIndex = 0; DependencyIndex < AllDependencies.Num(); ++DependencyIndex)
1820     Объявляет — const FString& DependencyName = AllDependencies[DependencyIndex];
1821     Объявляет — const FString& DependencyFilename = DependencyFilenames[DependencyIndex];
1823     Объявляет — FSourceControlStatePtr SCCState = SCCProvider.GetState(DependencyFilename, EStateCacheUsage::Use);
1824     Если (SCCState.IsValid() && !SCCState->IsCurrent())
1826       Вызывает OutDependenciesThatAreOutOfDate.Emplace(DependencyName)
```

<a id="sym-934416"></a>

## ShowSyncDependenciesDialog

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1832 · function

```
void ShowSyncDependenciesDialog(const TArray<FString> & InDependencies,TArray<FString> & OutExtraPackagesToSync)
```

AST · строки 1832–1873

```
1834 Если (InDependencies.Num() > 0)
1836   Объявляет — FPackagesDialogModule& PackagesDialogModule = FModuleManager::LoadModuleChecked<FPackagesDialogModule>(TEXT("PackagesDialog"));
1838   Вызывает PackagesDialogModule.CreatePackagesDialog( LOCTEXT("SyncAssetDependenciesTitle", "Sync Asset Dependencies"), LOCTEXT("SyncAssetDependenciesMessage", "The following assets have newer versions available, but aren't selected to be synced.\nSelect any additional dependencies you would like to sync in order to avoid potential issues loading the updated packages.") )
1843   Вызывает PackagesDialogModule.AddButton( DRT_CheckOut, LOCTEXT("SyncDependenciesButton", "Sync"), LOCTEXT("SyncDependenciesButtonTip", "Sync with the selected dependencies included") )
1849   Перебор — for (const FString& DependencyName : InDependencies)
1851     Если (UPackage* Package = FindPackage(nullptr, *DependencyName))
1853       Вызывает PackagesDialogModule.AddPackageItem(Package, ECheckBoxState::Checked)
1857   Объявляет — const EDialogReturnType UserResponse = PackagesDialogModule.ShowPackagesDialog();
1859   Если (UserResponse == DRT_CheckOut)
1861     Объявляет — TArray<UPackage*> SelectedPackages;
1862     Вызывает PackagesDialogModule.GetResults(SelectedPackages, ECheckBoxState::Checked)
1864     Перебор — for (UPackage* SelectedPackage : SelectedPackages)
1866       Если (SelectedPackage)
1868         Вызывает OutExtraPackagesToSync.Emplace(SelectedPackage->GetName())
```

<a id="sym-934417"></a>

## AssetViewUtils::SyncPackagesFromSourceControl

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1875 · function

```
void AssetViewUtils::SyncPackagesFromSourceControl(const TArray<FString> & PackageNames,bool bIsSyncLatestOperation)
```

AST · строки 1875–1885

```
1877 Если (bIsSyncLatestOperation)
1879   Вызывает SyncLatestFromSourceControl()
1881 Иначе
1883   Вызывает SyncPackagesFromSourceControl(PackageNames)
```

<a id="sym-934418"></a>

## FullyLoadAndResetLoaderForPackages

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1887 · function

```
void FullyLoadAndResetLoaderForPackages(TArray<FString> & InPackageNamesToLoad,TArray<UPackage * > & OutLoadedPackages)
```

AST · строки 1887–1913

```
1889 Объявляет — TArray<UObject*, TInlineAllocator<32>> LoadedObjects;
1890 Объявляет — TArray<int32, TInlineAllocator<32>> PendingPackageRequestIds;
1892 Вызывает LoadedObjects.Reserve(InPackageNamesToLoad.Num())
1893 Вызывает OutLoadedPackages.Reserve(InPackageNamesToLoad.Num())
1894 Вызывает PendingPackageRequestIds.Reserve(InPackageNamesToLoad.Num())
1895 Перебор — for (const FString& PackageName : InPackageNamesToLoad)
1897   Объявляет — UPackage* Package = FindPackage(nullptr, *PackageName);
1898   Если (Package)
1900     Вызывает LoadedObjects.Emplace(Package)
1901     Вызывает OutLoadedPackages.Emplace(Package)
1903     Если (!Package->IsFullyLoaded())
1905       Вызывает PendingPackageRequestIds.Emplace(LoadPackageAsync(PackageName))
1911 Вызывает FlushAsyncLoading(PendingPackageRequestIds)
1912 Вызывает ResetLoaders(LoadedObjects)
```

<a id="sym-934419"></a>

## AssetViewUtils::SyncPackagesFromSourceControl

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1915 · function

```
bool AssetViewUtils::SyncPackagesFromSourceControl(const TArray<FString> & PackageNames)
```

AST · строки 1915–1997

```
1917 Если (PackageNames.Num() > 0)
1920   Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1921   Вызывает AssetViewUtils::OnSyncStart().Broadcast()
1922   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1924   Объявляет — TArray<FString> PackageNamesToSync = PackageNames;
1927   Объявляет — TArray<FString> OutOfDateDependencies;
1928   Вызывает GetOutOfDatePackageDependencies(PackageNamesToSync, OutOfDateDependencies)
1930   Объявляет — TArray<FString> ExtraPackagesToSync;
1931   Вызывает ShowSyncDependenciesDialog(OutOfDateDependencies, ExtraPackagesToSync)
1933   Вызывает PackageNamesToSync.Append(ExtraPackagesToSync)
1935   Объявляет — ISourceControlProvider& SCCProvider = ISourceControlModule::Get().GetProvider();
1936   Объявляет — const TArray<FString> PackageFilenames = SourceControlHelpers::PackageFilenames(PackageNamesToSync);
1939   Объявляет — TArray<UPackage*> LoadedPackages;
1940   Вызывает FullyLoadAndResetLoaderForPackages(PackageNamesToSync, LoadedPackages)
1943   Объявляет — TSharedRef<FSync> Operation = ISourceControlOperation::Create<FSync>();
1944   Объявляет — ECommandResult::Type SyncResult = SCCProvider.Execute(Operation, PackageFilenames);
1948   Объявляет — TArray<TWeakObjectPtr<UPackage>> PackagesToUnload;
1949   Вызывает LoadedPackages.RemoveAll([&](UPackage* InPackage) -> bool { const FString PackageExtension = InPackage->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension(); const FString PackageFilename = FPackageName::LongPackageNameToFilename(InPackage->GetName(), PackageExtension); if (!FPaths::FileExists(PackageFilename)) { PackagesToUnload.Emplace(MakeWeakObjectPtr(InPackage)); return true; // remove package } return false; // keep package })
1962   Если (LoadedPackages.Num() > 0)
1964     Объявляет — FBookmarkScoped BookmarkScoped;
1965     Объявляет — FScopedSlowTask SlowTaskScoped(1.f, NSLOCTEXT("SourceControl", "Reload", "Reloading..."));
1966     Вызывает SlowTaskScoped.MakeDialog()
1967     Вызывает SlowTaskScoped.EnterProgressFrame(1.f)
1969     Вызывает UPackageTools::ReloadPackages(LoadedPackages)
1973   Объявляет — TArray<UPackage*> PackageRawPtrsToUnload;
1974   Перебор — for (TWeakObjectPtr<UPackage>& PackageToUnload : PackagesToUnload)
1976     Если (PackageToUnload.IsValid())
1978       Вызывает PackageRawPtrsToUnload.Emplace(PackageToUnload.Get())
1982   Вызывает UPackageTools::UnloadPackages(PackageRawPtrsToUnload)
1985   Вызывает SCCProvider.Execute(ISourceControlOperation::Create<FUpdateStatus>(), PackageFilenames)
1988   Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1989   Вызывает AssetViewUtils::OnSyncFinish().Broadcast(SyncResult == ECommandResult::Succeeded, &PackageFilenames)
1990   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1993   Возвращает (SyncResult == ECommandResult::Succeeded)
1996 Возвращает true
```

<a id="sym-934420"></a>

## AssetViewUtils::SyncPackagesFromSourceControl::__anon265bed610502

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1950 · function

```
bool AssetViewUtils::SyncPackagesFromSourceControl::__anon265bed610502(UPackage* InPackage)
```

Лямбда AST · строки 1950–1959

```
1949 Захват лямбды — [&]
1951 Объявляет — const FString PackageExtension = InPackage->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension();
1952 Объявляет — const FString PackageFilename = FPackageName::LongPackageNameToFilename(InPackage->GetName(), PackageExtension);
1953 Если (!FPaths::FileExists(PackageFilename))
1955   Вызывает PackagesToUnload.Emplace(MakeWeakObjectPtr(InPackage))
1956   Возвращает true
1958 Возвращает false
```

<a id="sym-934421"></a>

## SyncPathsFromSourceControl

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 1999 · function

```
bool SyncPathsFromSourceControl(const FString & Revision,const TArray<FString> & Paths,bool bCheckDependencies)
```

AST · строки 1999–2189

```
2001 Объявляет — TArray<FString> PathsOnDisk;
2002 Вызывает PathsOnDisk.Reserve(Paths.Num())
2003 Перебор — for (const FString& Path : Paths)
2005   Объявляет — FString PathOnDisk;
2006   Если (FPackageName::TryConvertLongPackageNameToFilename(Path / TEXT(""), PathOnDisk))
2010   Иначе
2013     Записывает в PathOnDisk значение FPaths::ConvertRelativePathToFull(Path)
2016   Если (FPaths::DirectoryExists(PathOnDisk))
2018     Вызывает PathsOnDisk.Emplace(MoveTemp(PathOnDisk))
2022 Если (PathsOnDisk.Num() > 0)
2025   Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2026   Вызывает AssetViewUtils::OnSyncStart().Broadcast()
2027   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2029   Объявляет — ISourceControlProvider& SCCProvider = ISourceControlModule::Get().GetProvider();
2032   Объявляет — TArray<FString> AffectedFiles;
2033   Объявляет — TArray<FString> PackageNames;
2036   Объявляет — TSharedRef<FSyncPreview> PreviewOperation = ISourceControlOperation::Create<FSyncPreview>();
2037   Вызывает PreviewOperation->SetRevision(Revision)
2038   Если (SCCProvider.CanExecuteOperation(PreviewOperation) && SCCProvider.Execute(PreviewOperation, PathsOnDisk) == ECommandResult::Succeeded)
2043     Записывает в AffectedFiles значение PreviewOperation->GetAffectedFiles()
2046     Перебор — for (const FString& FileName : AffectedFiles)
2048       Объявляет — FString PackageName;
2049       Если (FPackageName::TryConvertFilenameToLongPackageName(FileName, PackageName))
2051         Вызывает PackageNames.Add(PackageName)
2055   Иначе
2059     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
2061     Объявляет — FARFilter Filter;
2062     Записывает в Filter.bRecursivePaths значение true
2063     Перебор — for (const FString& PathOnDisk : PathsOnDisk)
2065       Объявляет — FString PackagePath;
2066       Если (FPackageName::TryConvertFilenameToLongPackageName(PathOnDisk, PackagePath))
2068         Если (PackagePath.Len() > 1 && PackagePath[PackagePath.Len() - 1] == TEXT('/'))
2071           Вызывает PackagePath.LeftChopInline(1, EAllowShrinking::No)
2073         Вызывает Filter.PackagePaths.Emplace(*PackagePath)
2077     Объявляет — TArray<FAssetData> AssetList;
2078     Вызывает AssetRegistryModule.Get().GetAssets(Filter, AssetList)
2080     Объявляет — TSet<FName> UniquePackageNames;
2081     Перебор — for (const FAssetData& Asset : AssetList)
2083       Объявляет — bool bWasInSet = false;
2084       Вызывает UniquePackageNames.Add(Asset.PackageName, &bWasInSet)
2085       Если (!bWasInSet)
2087         Вызывает PackageNames.Add(Asset.PackageName.ToString())
2093   Объявляет — TArray<FString> PackageNamesToSync = PackageNames;
2094   Объявляет — TArray<FString> ExtraPackagesToSync;
2095   Если (bCheckDependencies)
2097     Объявляет — TArray<FString> OutOfDateDependencies;
2098     Вызывает GetOutOfDatePackageDependencies(PackageNamesToSync, OutOfDateDependencies)
2100     Вызывает ShowSyncDependenciesDialog(OutOfDateDependencies, ExtraPackagesToSync)
2102     Вызывает PackageNamesToSync.Append(ExtraPackagesToSync)
2106   Объявляет — TArray<UPackage*> LoadedPackages;
2107   Вызывает FullyLoadAndResetLoaderForPackages(PackageNamesToSync, LoadedPackages)
2110   Объявляет — TArray<FString> PathsToSync;
2111   Вызывает PathsToSync.Reserve(PathsOnDisk.Num() + ExtraPackagesToSync.Num())
2112   Вызывает PathsToSync.Append(PathsOnDisk)
2113   Вызывает PathsToSync.Append(SourceControlHelpers::PackageFilenames(ExtraPackagesToSync))
2116   Объявляет — TSharedRef<FSync> Operation = ISourceControlOperation::Create<FSync>();
2117   Вызывает Operation->SetRevision(Revision)
2118   Объявляет — ECommandResult::Type SyncResult = SCCProvider.Execute(Operation, PathsToSync);
2122   Объявляет — TArray<TWeakObjectPtr<UPackage>> PackagesToUnload;
2123   Вызывает LoadedPackages.RemoveAll([&](UPackage* InPackage) -> bool { const FString PackageExtension = InPackage->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension(); const FString PackageFilename = FPackageName::LongPackageNameToFilename(InPackage->GetName(), PackageExtension); if (!FPaths::FileExists(PackageFilename)) { PackagesToUnload.Emplace(MakeWeakObjectPtr(InPackage)); return true; // remove package } return false; // keep package })
2136   Если (UWorld* EditorWorld = GEditor->GetEditorWorldContext().World())
2138     Объявляет — UPackage* EditorWorldPackage = EditorWorld->GetPackage();
2139     Если (!LoadedPackages.Contains(EditorWorldPackage))
2141       Перебор — for (const FString& PackageName : PackageNamesToSync)
2143         Если (PackageName.Contains(FPackagePath::GetExternalActorsFolderName()) || PackageName.Contains(FPackagePath::GetExternalObjectsFolderName()))
2146           Вызывает LoadedPackages.Add(EditorWorldPackage)
2147           Выходит из ближайшего цикла или switch — break;
2154   Если (LoadedPackages.Num() > 0)
2156     Объявляет — FBookmarkScoped BookmarkScoped;
2157     Объявляет — FScopedSlowTask SlowTaskScoped(1.f, NSLOCTEXT("SourceControl", "Reload", "Reloading..."));
2158     Вызывает SlowTaskScoped.MakeDialog()
2159     Вызывает SlowTaskScoped.EnterProgressFrame(1.f)
2161     Вызывает UPackageTools::ReloadPackages(LoadedPackages)
2165   Объявляет — TArray<UPackage*> PackageRawPtrsToUnload;
2166   Перебор — for (TWeakObjectPtr<UPackage>& PackageToUnload : PackagesToUnload)
2168     Если (PackageToUnload.IsValid())
2170       Вызывает PackageRawPtrsToUnload.Emplace(PackageToUnload.Get())
2174   Вызывает UPackageTools::UnloadPackages(PackageRawPtrsToUnload)
2177   Вызывает SCCProvider.Execute(ISourceControlOperation::Create<FUpdateStatus>(), AffectedFiles.Num() > 0 ? AffectedFiles : PathsOnDisk)
2180   Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2181   Вызывает AssetViewUtils::OnSyncFinish().Broadcast(SyncResult == ECommandResult::Succeeded, AffectedFiles.Num() > 0 ? &AffectedFiles : nullptr)
2182   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2185   Возвращает (SyncResult == ECommandResult::Succeeded)
2188 Возвращает true
```

<a id="sym-934422"></a>

## SyncPathsFromSourceControl::__anon265bed610602

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 2124 · function

```
bool SyncPathsFromSourceControl::__anon265bed610602(UPackage* InPackage)
```

Лямбда AST · строки 2124–2133

```
2123 Захват лямбды — [&]
2125 Объявляет — const FString PackageExtension = InPackage->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension();
2126 Объявляет — const FString PackageFilename = FPackageName::LongPackageNameToFilename(InPackage->GetName(), PackageExtension);
2127 Если (!FPaths::FileExists(PackageFilename))
2129   Вызывает PackagesToUnload.Emplace(MakeWeakObjectPtr(InPackage))
2130   Возвращает true
2132 Возвращает false
```

<a id="sym-934423"></a>

## SyncPathsFromSourceControl

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 2191 · function

```
bool SyncPathsFromSourceControl(const TArray<FString> & Paths,bool bCheckDependencies)
```

AST · строки 2191–2194

```
2193 Возвращает SyncPathsFromSourceControl(TEXT(""), Paths, bCheckDependencies)
```

<a id="sym-934424"></a>

## AssetViewUtils::SyncPathsFromSourceControl

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 2196 · function

```
bool AssetViewUtils::SyncPathsFromSourceControl(const TArray<FString> & Paths)
```

Возвращает результат SyncPathsFromSourceControl с аргументами Paths, /*bCheckDependencies=*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2196–2199

```
2198 Возвращает SyncPathsFromSourceControl(Paths, /*bCheckDependencies=*/true)
```

<a id="sym-934425"></a>

## AssetViewUtils::SyncRevisionFromSourceControl

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 2201 · function

```
bool AssetViewUtils::SyncRevisionFromSourceControl(const FString & Revision)
```

AST · строки 2201–2204

```
2203 Возвращает SyncPathsFromSourceControl(Revision, SourceControlHelpers::GetSourceControlLocations(), /*bCheckDependencies=*/false)
```

<a id="sym-934426"></a>

## AssetViewUtils::SyncLatestFromSourceControl

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 2206 · function

```
bool AssetViewUtils::SyncLatestFromSourceControl()
```

AST · строки 2206–2209

```
2208 Возвращает SyncRevisionFromSourceControl(TEXT(""))
```

<a id="sym-934427"></a>

## AssetViewUtils::ShowErrorNotifcation

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 2211 · function

```
void AssetViewUtils::ShowErrorNotifcation(const FText & InErrorMsg)
```

AST · строки 2211–2223

```
2213 Если (!InErrorMsg.IsEmpty())
2215   Объявляет — FNotificationInfo Info(InErrorMsg);
2216   Записывает в Info.ExpireDuration значение 5.0f
2218   Если (TSharedPtr<SNotificationItem> InfoItem = FSlateNotificationManager::Get().AddNotification(Info))
2220     Вызывает InfoItem->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-934428"></a>

## AssetViewUtils::OnAlwaysShowPath

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 2225 · function

```
AssetViewUtils::FOnAlwaysShowPath & AssetViewUtils::OnAlwaysShowPath()
```

Границы Ctags · строки 2225–2228

```
2227 Возвращает OnAlwaysShowPathDelegate
```

<a id="sym-934429"></a>

## AssetViewUtils::OnFolderPathChanged

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 2230 · function

```
AssetViewUtils::FOnFolderPathChanged & AssetViewUtils::OnFolderPathChanged()
```

Границы Ctags · строки 2230–2233

```
2232 Возвращает OnFolderPathChangedDelegate
```

<a id="sym-934430"></a>

## AssetViewUtils::OnSyncStart

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 2235 · function

```
AssetViewUtils::FOnSyncStart & AssetViewUtils::OnSyncStart()
```

Границы Ctags · строки 2235–2238

```
2237 Возвращает FOnSyncStartDelegate
```

<a id="sym-934431"></a>

## AssetViewUtils::OnSyncFinish

Source/Developer/AssetTools/Private/AssetViewUtils.cpp, строка 2240 · function

```
AssetViewUtils::FOnSyncFinish & AssetViewUtils::OnSyncFinish()
```

Границы Ctags · строки 2240–2243

```
2242 Возвращает FOnSyncFinishDelegate
```

<a id="sym-934432"></a>

## FCollectionAssetManagement::FCollectionAssetManagement

Source/Developer/AssetTools/Private/CollectionAssetManagement.cpp, строка 14 · function

```
FCollectionAssetManagement::FCollectionAssetManagement()
```

AST · строки 14–17

```
15 Инициализирует — : FCollectionAssetManagement(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer())
16 Пустое тело функции.
```

<a id="sym-934433"></a>

## FCollectionAssetManagement::FCollectionAssetManagement

Source/Developer/AssetTools/Private/CollectionAssetManagement.cpp, строка 19 · function

```
FCollectionAssetManagement::FCollectionAssetManagement(const TSharedRef<ICollectionContainer> & InCollectionContainer)
```

AST · строки 19–28

```
20 Инициализирует — : CollectionContainer(InCollectionContainer)
23 Записывает в OnCollectionRenamedHandle значение CollectionContainer->OnCollectionRenamed().AddRaw(this, &FCollectionAssetManagement::HandleCollectionRenamed)
24 Записывает в OnCollectionDestroyedHandle значение CollectionContainer->OnCollectionDestroyed().AddRaw(this, &FCollectionAssetManagement::HandleCollectionDestroyed)
25 Записывает в OnCollectionUpdatedHandle значение CollectionContainer->OnCollectionUpdated().AddRaw(this, &FCollectionAssetManagement::HandleCollectionUpdated)
26 Записывает в OnAssetsAddedHandle значение CollectionContainer->OnAssetsAddedToCollection().AddRaw(this, &FCollectionAssetManagement::HandleAssetsAddedToCollection)
27 Записывает в OnAssetsRemovedHandle значение CollectionContainer->OnAssetsRemovedFromCollection().AddRaw(this, &FCollectionAssetManagement::HandleAssetsRemovedFromCollection)
```

<a id="sym-934434"></a>

## FCollectionAssetManagement::~FCollectionAssetManagement

Source/Developer/AssetTools/Private/CollectionAssetManagement.cpp, строка 30 · function

```
FCollectionAssetManagement::~FCollectionAssetManagement()
```

AST · строки 30–37

```
32 Вызывает CollectionContainer->OnCollectionRenamed().Remove(OnCollectionRenamedHandle)
33 Вызывает CollectionContainer->OnCollectionDestroyed().Remove(OnCollectionDestroyedHandle)
34 Вызывает CollectionContainer->OnCollectionUpdated().Remove(OnCollectionUpdatedHandle)
35 Вызывает CollectionContainer->OnAssetsAddedToCollection().Remove(OnAssetsAddedHandle)
36 Вызывает CollectionContainer->OnAssetsRemovedFromCollection().Remove(OnAssetsRemovedHandle)
```

<a id="sym-934435"></a>

## FCollectionAssetManagement::SetCurrentAssets

Source/Developer/AssetTools/Private/CollectionAssetManagement.cpp, строка 39 · function

```
void FCollectionAssetManagement::SetCurrentAssets(const TArray<FAssetData> & CurrentAssets)
```

AST · строки 39–48

```
41 Вызывает CurrentAssetPaths.Empty()
42 Перебор — for (const FAssetData& AssetData : CurrentAssets)
44   Вызывает CurrentAssetPaths.Add(AssetData.GetSoftObjectPath())
47 Вызывает UpdateAssetManagementState()
```

<a id="sym-934436"></a>

## FCollectionAssetManagement::SetCurrentAssetPaths

Source/Developer/AssetTools/Private/CollectionAssetManagement.cpp, строка 50 · function

```
void FCollectionAssetManagement::SetCurrentAssetPaths(const TArray<FSoftObjectPath> & CurrentAssets)
```

AST · строки 50–56

```
52 Вызывает CurrentAssetPaths.Empty()
53 Вызывает CurrentAssetPaths.Append(CurrentAssets)
55 Вызывает UpdateAssetManagementState()
```

<a id="sym-934437"></a>

## FCollectionAssetManagement::AddCurrentAssetsToCollection

Source/Developer/AssetTools/Private/CollectionAssetManagement.cpp, строка 58 · function

```
void FCollectionAssetManagement::AddCurrentAssetsToCollection(FCollectionNameType InCollectionKey)
```

AST · строки 58–89

```
60 Объявляет — const TArray<FSoftObjectPath> ObjectPaths = CurrentAssetPaths.Array();
62 Объявляет — FText ResultText;
63 Объявляет — bool bSuccess = false;
65 Объявляет — int32 NumAdded = 0;
66 Если (CollectionContainer->AddToCollection(InCollectionKey.Name, InCollectionKey.Type, ObjectPaths, &NumAdded, &ResultText))
68   Записывает в bSuccess значение true
70   Объявляет — FFormatNamedArguments Args;
71   Вызывает Args.Add(TEXT("Number"), NumAdded)
72   Вызывает Args.Add(TEXT("CollectionName"), FText::FromName(InCollectionKey.Name))
73   Записывает в ResultText значение FText::Format(LOCTEXT("CollectionAssetsAdded", "Added {Number} asset(s) to {CollectionName}"), Args)
77 Если (!ResultText.IsEmpty())
79   Объявляет — FNotificationInfo Info(ResultText);
80   Записывает в Info.bFireAndForget значение true
81   Записывает в Info.bUseLargeFont значение false
83   Объявляет — TSharedPtr<SNotificationItem> Item = FSlateNotificationManager::Get().AddNotification(Info);
84   Если (Item.IsValid())
86     Вызывает Item->SetCompletionState((bSuccess) ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail)
```

<a id="sym-934438"></a>

## FCollectionAssetManagement::RemoveCurrentAssetsFromCollection

Source/Developer/AssetTools/Private/CollectionAssetManagement.cpp, строка 91 · function

```
void FCollectionAssetManagement::RemoveCurrentAssetsFromCollection(FCollectionNameType InCollectionKey)
```

AST · строки 91–122

```
93 Объявляет — const TArray<FSoftObjectPath> ObjectPaths = CurrentAssetPaths.Array();
95 Объявляет — FText ResultText;
96 Объявляет — bool bSuccess = false;
98 Объявляет — int32 NumRemoved = 0;
99 Если (CollectionContainer->RemoveFromCollection(InCollectionKey.Name, InCollectionKey.Type, ObjectPaths, &NumRemoved, &ResultText))
101   Записывает в bSuccess значение true
103   Объявляет — FFormatNamedArguments Args;
104   Вызывает Args.Add(TEXT("Number"), NumRemoved)
105   Вызывает Args.Add(TEXT("CollectionName"), FText::FromName(InCollectionKey.Name))
106   Записывает в ResultText значение FText::Format(LOCTEXT("CollectionAssetsRemoved", "Removed {Number} asset(s) from {CollectionName}"), Args)
110 Если (!ResultText.IsEmpty())
112   Объявляет — FNotificationInfo Info(ResultText);
113   Записывает в Info.bFireAndForget значение true
114   Записывает в Info.bUseLargeFont значение false
116   Объявляет — TSharedPtr<SNotificationItem> Item = FSlateNotificationManager::Get().AddNotification(Info);
117   Если (Item.IsValid())
119     Вызывает Item->SetCompletionState((bSuccess) ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail)
```

<a id="sym-934439"></a>

## FCollectionAssetManagement::IsCollectionEnabled

Source/Developer/AssetTools/Private/CollectionAssetManagement.cpp, строка 124 · function

```
bool FCollectionAssetManagement::IsCollectionEnabled(FCollectionNameType InCollectionKey) const
```

AST · строки 124–134

```
126 Если (CollectionContainer->IsReadOnly(InCollectionKey.Type))
128   Возвращает false
132 Объявляет — const bool bCollectionWritable = (InCollectionKey.Type == ECollectionShareType::CST_Local) || (ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable());
133 Возвращает bCollectionWritable && CurrentAssetPaths.Num() > 0
```

<a id="sym-934440"></a>

## FCollectionAssetManagement::GetCollectionCheckState

Source/Developer/AssetTools/Private/CollectionAssetManagement.cpp, строка 136 · function

```
ECheckBoxState FCollectionAssetManagement::GetCollectionCheckState(FCollectionNameType InCollectionKey) const
```

AST · строки 136–147

```
139 Объявляет — const ECheckBoxState* FoundCheckState = AssetManagementState.Find(InCollectionKey);
140 Если (FoundCheckState)
142   Возвращает *FoundCheckState
146 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-934441"></a>

## FCollectionAssetManagement::GetCurrentAssetCount

Source/Developer/AssetTools/Private/CollectionAssetManagement.cpp, строка 149 · function

```
int32 FCollectionAssetManagement::GetCurrentAssetCount() const
```

Возвращает результат CurrentAssetPaths.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает CurrentAssetPaths.Num()
```

<a id="sym-934442"></a>

## FCollectionAssetManagement::UpdateAssetManagementState

Source/Developer/AssetTools/Private/CollectionAssetManagement.cpp, строка 154 · function

```
void FCollectionAssetManagement::UpdateAssetManagementState()
```

AST · строки 154–203

```
156 Вызывает AssetManagementState.Empty()
158 Если (CurrentAssetPaths.Num() == 0)
160   Завершает вызов без значения
164 Если (CurrentAssetPaths.Num() == 1)
166   Объявляет — TArray<FCollectionNameType> MatchedCollections;
167   Вызывает CollectionContainer->GetCollectionsContainingObject(*CurrentAssetPaths.CreateConstIterator(), MatchedCollections, ECollectionRecursionFlags::Self)
169   Перебор — for (const FCollectionNameType& CollectionKey : MatchedCollections)
171     Вызывает AssetManagementState.Add(CollectionKey, ECheckBoxState::Checked)
174   Вызывает MatchedCollections.Reset()
175   Вызывает CollectionContainer->GetCollectionsContainingObject(*CurrentAssetPaths.CreateConstIterator(), MatchedCollections, ECollectionRecursionFlags::Children)
177   Перебор — for (const FCollectionNameType& CollectionKey : MatchedCollections)
179     Если (!AssetManagementState.Contains(CollectionKey))
181       Вызывает AssetManagementState.Add(CollectionKey, ECheckBoxState::Undetermined)
185 Иначе
187   Объявляет — const TArray<FSoftObjectPath> ObjectPaths = CurrentAssetPaths.Array();
188   Объявляет — TMap<FCollectionNameType, TArray<FSoftObjectPath>> CollectionsAndMatchedObjects;
189   Вызывает CollectionContainer->GetCollectionsContainingObjects(ObjectPaths, CollectionsAndMatchedObjects)
191   Перебор — for (const TPair<FCollectionNameType, TArray<FSoftObjectPath>>& MatchedCollection : CollectionsAndMatchedObjects)
193     Объявляет — const FCollectionNameType& CollectionKey = MatchedCollection.Key;
194     Объявляет — const TArray<FSoftObjectPath>& MatchedObjects = MatchedCollection.Value;
197     Вызывает AssetManagementState.Add( CollectionKey, (MatchedObjects.Num() == CurrentAssetPaths.Num()) ? ECheckBoxState::Checked : ECheckBoxState::Undetermined )
```

<a id="sym-934443"></a>

## FCollectionAssetManagement::HandleCollectionRenamed

Source/Developer/AssetTools/Private/CollectionAssetManagement.cpp, строка 205 · function

```
void FCollectionAssetManagement::HandleCollectionRenamed(ICollectionContainer &,const FCollectionNameType & OriginalCollection,const FCollectionNameType & NewCollection)
```

AST · строки 205–212

```
207 Если (AssetManagementState.Contains(OriginalCollection))
209   Вызывает AssetManagementState.Add(NewCollection, AssetManagementState[OriginalCollection])
210   Вызывает AssetManagementState.Remove(OriginalCollection)
```

<a id="sym-934444"></a>

## FCollectionAssetManagement::HandleCollectionUpdated

Source/Developer/AssetTools/Private/CollectionAssetManagement.cpp, строка 214 · function

```
void FCollectionAssetManagement::HandleCollectionUpdated(ICollectionContainer &,const FCollectionNameType & Collection)
```

Передаёт управление UpdateAssetManagementState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 214–218

```
217 Вызывает UpdateAssetManagementState()
```

<a id="sym-934445"></a>

## FCollectionAssetManagement::HandleCollectionDestroyed

Source/Developer/AssetTools/Private/CollectionAssetManagement.cpp, строка 220 · function

```
void FCollectionAssetManagement::HandleCollectionDestroyed(ICollectionContainer &,const FCollectionNameType & Collection)
```

Передаёт управление AssetManagementState.Remove с аргументами Collection. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает AssetManagementState.Remove(Collection)
```

<a id="sym-934446"></a>

## FCollectionAssetManagement::HandleAssetsAddedToCollection

Source/Developer/AssetTools/Private/CollectionAssetManagement.cpp, строка 225 · function

```
void FCollectionAssetManagement::HandleAssetsAddedToCollection(ICollectionContainer &,const FCollectionNameType & Collection,TConstArrayView<FSoftObjectPath> AssetsAdded)
```

AST · строки 225–242

```
228 Объявляет — bool bNeedsUpdate = false;
229 Перебор — for (const FSoftObjectPath& AssetPath : AssetsAdded)
231   Если (CurrentAssetPaths.Contains(AssetPath))
233     Записывает в bNeedsUpdate значение true
234     Выходит из ближайшего цикла или switch — break;
238 Если (bNeedsUpdate)
240   Вызывает UpdateAssetManagementState()
```

<a id="sym-934447"></a>

## FCollectionAssetManagement::HandleAssetsRemovedFromCollection

Source/Developer/AssetTools/Private/CollectionAssetManagement.cpp, строка 244 · function

```
void FCollectionAssetManagement::HandleAssetsRemovedFromCollection(ICollectionContainer &,const FCollectionNameType & Collection,TConstArrayView<FSoftObjectPath> AssetsRemoved)
```

AST · строки 244–261

```
247 Объявляет — bool bNeedsUpdate = false;
248 Перебор — for (const FSoftObjectPath& AssetPath : AssetsRemoved)
250   Если (CurrentAssetPaths.Contains(AssetPath))
252     Записывает в bNeedsUpdate значение true
253     Выходит из ближайшего цикла или switch — break;
257 Если (bNeedsUpdate)
259   Вызывает UpdateAssetManagementState()
```

<a id="sym-934448"></a>

## UE::AssetTools::ExecuteFindSourceFileInExplorer

Source/Developer/AssetTools/Private/FindSourceFileInExplorer.cpp, строка 9 · function

```
void UE::AssetTools::ExecuteFindSourceFileInExplorer(TArray<FString> Filenames,TArray<FString> OverrideExtensions)
```

AST · строки 9–28

```
11 Цикл — for (TArray<FString>::TConstIterator FilenameIter(Filenames); FilenameIter; ++FilenameIter)
13   Объявляет — const FString CSVFilename = FPaths::ConvertRelativePathToFull(*FilenameIter);
14   Объявляет — const FString RootPath = FPaths::GetPath(CSVFilename);
15   Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(CSVFilename, true);
17   Цикл — for (TArray<FString>::TConstIterator ExtensionItr(OverrideExtensions); ExtensionItr; ++ExtensionItr)
19     Объявляет — const FString FilenameWithExtension(FString::Printf(TEXT("%s/%s%s"), *RootPath, *BaseFilename, **ExtensionItr));
21     Если (!FilenameWithExtension.IsEmpty() && FPaths::FileExists(*FilenameWithExtension))
23       Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*FilenameWithExtension, nullptr, ELaunchVerb::Edit)
24       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-934449"></a>

## UE::AssetTools::CanExecuteFindSourceFileInExplorer

Source/Developer/AssetTools/Private/FindSourceFileInExplorer.cpp, строка 30 · function

```
bool UE::AssetTools::CanExecuteFindSourceFileInExplorer(TArray<FString> Filenames,TArray<FString> OverrideExtensions)
```

AST · строки 30–57

```
33 Если (OverrideExtensions.Num() == 0)
35   Возвращает false
39 Цикл — for (TArray<FString>::TConstIterator FilenameIter(Filenames); FilenameIter; ++FilenameIter)
41   Объявляет — const FString CSVFilename = FPaths::ConvertRelativePathToFull(*FilenameIter);
42   Объявляет — const FString RootPath = FPaths::GetPath(CSVFilename);
43   Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(CSVFilename, true);
45   Цикл — for (TArray<FString>::TConstIterator ExtensionItr(OverrideExtensions); ExtensionItr; ++ExtensionItr)
47     Объявляет — const FString FilenameWithExtension(FString::Printf(TEXT("%s/%s%s"), *RootPath, *BaseFilename, **ExtensionItr));
49     Если (!FilenameWithExtension.IsEmpty() && FPaths::FileExists(*FilenameWithExtension))
51       Возвращает true
56 Возвращает false
```

<a id="sym-934450"></a>

## SIncludeLocalizedVariantsDialog::OpenIncludeListDialog

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 32 · function

```
ELocalizedVariantsInclusion SIncludeLocalizedVariantsDialog::OpenIncludeListDialog(const FText & InTitle,const FText & InHeader,const TArray<FText> & InFiles,ELocalizedVariantsInclusion RecommendedBehavior=ELocalizedVariantsInclusion::Include,bool bAllowOperationCanceling=true,ELocalizedVariantsInclusion UnattendedDefaultBehavior=ELocalizedVariantsInclusion::Exclude)
```

AST · строки 32–56

```
35 Вызывает ensureAlways(bAllowOperationCanceling || (!bAllowOperationCanceling && RecommendedBehavior != ELocalizedVariantsInclusion::Cancel))
37 Если (FApp::IsUnattended() || GIsRunningUnattendedScript)
39   Возвращает UnattendedDefaultBehavior
42 Объявляет — TSharedRef<SIncludeLocalizedVariantsDialog> FileListReportDialogRef = SNew(SIncludeLocalizedVariantsDialog).Header(InHeader).Files(InFiles);
44 Записывает в FileListReportDialogRef->bAllowOperationCanceling значение bAllowOperationCanceling
45 Записывает в FileListReportDialogRef->RecommendedBehavior значение RecommendedBehavior
46 Записывает в FileListReportDialogRef->Result значение RecommendedBehavior
48 Записывает в FileListReportDialogRef->bOpenAsModal значение true
49 Записывает в FileListReportDialogRef->bAllowTitleBarX значение bAllowOperationCanceling
50 Записывает в FileListReportDialogRef->Title значение InTitle
51 Вызывает CreateWindow(FileListReportDialogRef)
55 Возвращает FileListReportDialogRef->Result
```

<a id="sym-934451"></a>

## SIncludeLocalizedVariantsDialog::OnIncludeSelected

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 59 · function

```
FReply SIncludeLocalizedVariantsDialog::OnIncludeSelected()
```

AST · строки 59–63

```
61 Записывает в Result значение ELocalizedVariantsInclusion::Include
62 Возвращает CloseWindow()
```

<a id="sym-934452"></a>

## SIncludeLocalizedVariantsDialog::OnExcludeSelected

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 65 · function

```
FReply SIncludeLocalizedVariantsDialog::OnExcludeSelected()
```

AST · строки 65–69

```
67 Записывает в Result значение ELocalizedVariantsInclusion::Exclude
68 Возвращает CloseWindow()
```

<a id="sym-934453"></a>

## SIncludeLocalizedVariantsDialog::OnCancelSelected

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 71 · function

```
FReply SIncludeLocalizedVariantsDialog::OnCancelSelected()
```

AST · строки 71–75

```
73 Записывает в Result значение ELocalizedVariantsInclusion::Cancel
74 Возвращает CloseWindow()
```

<a id="sym-934454"></a>

## SIncludeLocalizedVariantsDialog::OnClosedWithTitleBarX

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 77 · function

```
void SIncludeLocalizedVariantsDialog::OnClosedWithTitleBarX(const TSharedRef<SWindow> & Window)
```

AST · строки 77–85

```
79 Если (bAllowOperationCanceling)
81   Записывает в Result значение ELocalizedVariantsInclusion::Cancel
```

<a id="sym-934455"></a>

## SIncludeLocalizedVariantsDialog::ConstructButtons

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 87 · function

```
TSharedRef<SHorizontalBox> SIncludeLocalizedVariantsDialog::ConstructButtons(const FArguments & InArgs)
```

AST · строки 87–126

```
89 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4, 0) .HAlign(HAlign_Right) [ SNew(SButton) .OnClicked(this, &SIncludeLocalizedVariantsDialog::OnIncludeSelected) .Text(LOCTEXT("IncludeLocalizedVariantsDialogIncludeButtonText", "Include")) .ButtonStyle(FAppStyle::Get(), RecommendedBehavior == ELocalizedVariantsInclusion::Include ? "FlatButton.Primary" : "FlatButton.Default") ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4, 0) .HAlign(HAlign_Right) [ SNew(SButton) .OnClicked(this, &SIncludeLocalizedVariantsDialog::OnExcludeSelected) .Text(LOCTEXT("IncludeLocalizedVariantsDialogExcludeButtonText", "Exclude")) .ButtonStyle(FAppStyle::Get(), RecommendedBehavior == ELocalizedVariantsInclusion::Exclude ? "FlatButton.Primary" : "FlatButton.Default") ];
111 Если (bAllowOperationCanceling)
113   Операция — HorizontalBox->AddSlot() .AutoWidth() .Padding(4, 0) .HAlign(HAlign_Right) [ SNew(SButton) .OnClicked(this, &SIncludeLocalizedVariantsDialog::OnCancelSelected) .Text(LOCTEXT("IncludeLocalizedVariantsDialogCancelButtonText", "Cancel")) .ButtonStyle(FAppStyle::Get(), RecommendedBehavior == ELocalizedVariantsInclusion::Cancel ? "FlatButton.Primary" : "FlatButton.Default") ]
125 Возвращает HorizontalBox
```

<a id="sym-934456"></a>

## SIncludeLocalizedVariantsDialog::OnKeyDown

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 128 · function

```
FReply SIncludeLocalizedVariantsDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 128–149

```
130 Если (InKeyEvent.GetKey() == EKeys::Enter)
132   Выбор ветви — switch (RecommendedBehavior)
134     Ветка ELocalizedVariantsInclusion::Include
135       Возвращает OnIncludeSelected()
136     Ветка ELocalizedVariantsInclusion::Exclude
137       Возвращает OnExcludeSelected()
138     Ветка ELocalizedVariantsInclusion::Cancel
139     Ветка default
140       Возвращает OnCancelSelected()
143 Иначе
143   Если (InKeyEvent.GetKey() == EKeys::Escape)
145     Возвращает OnCancelSelected()
148 Возвращает SFileListReportDialog::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-934457"></a>

## FLocalizedAssetTools::FLocalizedAssetTools

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 152 · function

```
FLocalizedAssetTools::FLocalizedAssetTools()
```

AST · строки 152–158

```
152 Инициализирует — : RevisionControlIsNotAvailableWarningText(LOCTEXT("RevisionControlIsRequiredToChangeLocalizableAssets", "Revision Control is required to move/rename/delete localizable assets for this project and it is currently not accessible.")) , FilesNeedToBeOnDiskWarningText(LOCTEXT("FilesToSyncDialogTitle", "Files in Revision Control need to be on disk"))
156 Пустое тело функции.
```

<a id="sym-934458"></a>

## FLocalizedAssetTools::CanLocalize

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 160 · function

```
bool FLocalizedAssetTools::CanLocalize(const UClass * Class) const
```

AST · строки 160–176

```
162 Если (const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(Class))
164   Возвращает AssetDefinition->CanLocalize(FAssetData()).IsSupported()
166 Иначе
168   Объявляет — FAssetToolsModule& Module = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
169   Если (TSharedPtr<IAssetTypeActions> AssetActions = Module.Get().GetAssetTypeActionsForClass(Class).Pin())
171     Возвращает AssetActions->CanLocalize()
175 Возвращает false
```

<a id="sym-934459"></a>

## FLocalizedAssetTools::GetLocalizedVariantsOnDisk

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 178 · function

```
ELocalizedAssetsOnDiskResult FLocalizedAssetTools::GetLocalizedVariantsOnDisk(const TArray<FName> & InPackages,TMap<FName,TArray<FName>> & OutLocalizedVariantsBySource,TArray<FName> * OutPackagesNotFound) const
```

AST · строки 178–255

```
180 Объявляет — FScopedSlowTask GettingLocalizedVariantsOnDiskSlowTask(1.0f, LOCTEXT("GettingLocalizedVariantsOnDiskSlowTask", "Getting localized variants on disk..."));
182 Вызывает OutLocalizedVariantsBySource.Reserve(InPackages.Num())
183 Если (OutPackagesNotFound != nullptr)
185   Вызывает OutPackagesNotFound->Reserve(InPackages.Num())
188 Объявляет — TMap<FName, FAssetData> PackagesToAssetDataMap;
189 Вызывает UE::AssetRegistry::GetAssetForPackages(InPackages, PackagesToAssetDataMap)
190 Если (PackagesToAssetDataMap.Num() != InPackages.Num())
192   Перебор — for (const FName& OriginalAssetName : InPackages)
194     Вызывает OutLocalizedVariantsBySource.Add({ OriginalAssetName, TArray<FName>() })
196   Возвращает ELocalizedAssetsOnDiskResult::PackageNamesError
199 Объявляет — UAssetDefinitionRegistry* AssetDefinitionRegistry = UAssetDefinitionRegistry::Get();
200 Объявляет — float ProgressStep = 1.0f / static_cast<float>(InPackages.Num());
201 Перебор — for (const FName& OriginalAssetName : InPackages)
203   Вызывает GettingLocalizedVariantsOnDiskSlowTask.EnterProgressFrame(ProgressStep)
204   Объявляет — FString SourceAssetPathStr = OriginalAssetName.ToString();
205   Вызывает FPackageLocalizationUtil::ConvertLocalizedToSource(SourceAssetPathStr, SourceAssetPathStr)
206   Объявляет — const FName SourceAssetName(*SourceAssetPathStr);
208   Если (OutLocalizedVariantsBySource.Contains(SourceAssetName))
210     Переходит к следующей итерации — continue;
214   Объявляет — FAssetData SourceAssetData = PackagesToAssetDataMap[OriginalAssetName];
215   Объявляет — UClass* SourceAssetClass = SourceAssetData.GetClass();
216   Объявляет — const UAssetDefinition* SourceAssetDefinition = AssetDefinitionRegistry->GetAssetDefinitionForClass(SourceAssetClass);
217   Объявляет — bool bShouldCheckForVariant = SourceAssetDefinition != nullptr && SourceAssetDefinition->CanLocalize(SourceAssetData).IsSupported();
218   Если (!bShouldCheckForVariant)
220     Вызывает OutLocalizedVariantsBySource.Add({ SourceAssetName, TArray<FName>() })
221     Переходит к следующей итерации — continue;
226   Объявляет — TArray<FString> LocalizedVariantsPaths;
227   Вызывает FPackageLocalizationUtil::GetLocalizedVariantsAbsolutePaths(SourceAssetPathStr, LocalizedVariantsPaths)
228   Если (LocalizedVariantsPaths.IsEmpty())
230     Если (OutPackagesNotFound != nullptr)
232       Вызывает OutPackagesNotFound->Add(OriginalAssetName)
234     Переходит к следующей итерации — continue;
238   Объявляет — TArray<FName> LocalizedAssets;
239   Вызывает LocalizedAssets.Reserve(LocalizedVariantsPaths.Num())
240   Перебор — for (const FString& LocalizedVariantPath : LocalizedVariantsPaths)
242     Объявляет — FString Culture;
243     Вызывает FPackageLocalizationUtil::ExtractCultureFromLocalized(LocalizedVariantPath, Culture)
245     Объявляет — FString LocalizedAsset;
246     Вызывает FPackageLocalizationUtil::ConvertSourceToLocalized(SourceAssetPathStr, Culture, LocalizedAsset)
248     Вызывает LocalizedAssets.Add(FName(LocalizedAsset))
251   Вызывает OutLocalizedVariantsBySource.Add({ SourceAssetName, LocalizedAssets })
254 Возвращает ELocalizedAssetsOnDiskResult::Success
```

<a id="sym-934460"></a>

## FLocalizedAssetTools::GetLocalizedVariantsInRevisionControl

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 257 · function

```
ELocalizedAssetsInSCCResult FLocalizedAssetTools::GetLocalizedVariantsInRevisionControl(const TArray<FName> & InPackages,TMap<FName,TArray<FName>> & OutLocalizedVariantsBySource,TArray<FName> * OutPackagesNotFound) const
```

AST · строки 257–308

```
259 Объявляет — FScopedSlowTask GetLocalizedVariantsInRevisionControlSlowTask(1.0f, LOCTEXT("GetLocalizedVariantsInRevisionControlSlowTask", "Querying Revision Control for localized variants... This could take a long time."));
260 Вызывает GetLocalizedVariantsInRevisionControlSlowTask.EnterProgressFrame(0.05f)
262 Вызывает OutLocalizedVariantsBySource.Reserve(InPackages.Num())
265 Объявляет — TArray<FString> PackagesAsString;
266 Вызывает PackagesAsString.Reserve(InPackages.Num())
267 Перебор — for (const FName& InPackageName : InPackages)
269   Вызывает PackagesAsString.Add(InPackageName.ToString())
273 Объявляет — TArray<FString> LocalizedVariantsInRevisionControl;
274 Вызывает GetLocalizedVariantsInRevisionControlSlowTask.EnterProgressFrame(0.9f)
275 Объявляет — bool bOutRevisionControlWasNeeded = !GetLocalizedVariantsDepotPaths(PackagesAsString, LocalizedVariantsInRevisionControl);
278 Объявляет — float ProgressStep = 0.03f / static_cast<float>(LocalizedVariantsInRevisionControl.Num());
279 Перебор — for (const FString& LocalizedVariantInRevisionControl : LocalizedVariantsInRevisionControl)
281   Вызывает GetLocalizedVariantsInRevisionControlSlowTask.EnterProgressFrame(ProgressStep)
282   Объявляет — FString SourceAsset;
283   Вызывает FPackageLocalizationUtil::ConvertToSource(LocalizedVariantInRevisionControl, SourceAsset)
284   Объявляет — FName SourceAssetName(SourceAsset);
285   Объявляет — TArray<FName>* VariantsBySourceFound = OutLocalizedVariantsBySource.Find(SourceAssetName);
286   Объявляет — TArray<FName>& VariantsBySource = (VariantsBySourceFound != nullptr ? *VariantsBySourceFound : OutLocalizedVariantsBySource.Add({ SourceAssetName, TArray<FName>() }));
287   Вызывает VariantsBySource.Add(FName(LocalizedVariantInRevisionControl))
291 Если (OutPackagesNotFound != nullptr)
293   Записывает в ProgressStep значение 0.02f / static_cast<float>(InPackages.Num())
294   Перебор — for (const FName& PackageName : InPackages)
296     Вызывает GetLocalizedVariantsInRevisionControlSlowTask.EnterProgressFrame(ProgressStep)
297     Объявляет — FString SourcePackage;
298     Вызывает FPackageLocalizationUtil::ConvertToSource(PackageName.ToString(), SourcePackage)
299     Если (OutLocalizedVariantsBySource.Find(FName(SourcePackage)) == nullptr)
302       Вызывает OutPackagesNotFound->Add(PackageName)
307 Возвращает bOutRevisionControlWasNeeded ? ELocalizedAssetsInSCCResult::RevisionControlNotAvailable : ELocalizedAssetsInSCCResult::Success
```

<a id="sym-934461"></a>

## FLocalizedAssetTools::GetLocalizedVariants

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 310 · function

```
ELocalizedAssetsResult FLocalizedAssetTools::GetLocalizedVariants(const TArray<FName> & InPackages,TMap<FName,TArray<FName>> & OutLocalizedVariantsBySourceOnDisk,bool bAlsoCheckInRevisionControl,TMap<FName,TArray<FName>> & OutLocalizedVariantsBySourceInRevisionControl,TArray<FName> * OutPackagesNotFound) const
```

AST · строки 310–338

```
312 Объявляет — ELocalizedAssetsResult Result = ELocalizedAssetsResult::Success;
316 Объявляет — TMap<FName, TArray<FName>> VariantsBySources;
317 Объявляет — TArray<FName> VariantsMaybeInRevisionControl;
318 Объявляет — ELocalizedAssetsOnDiskResult DiskResult = GetLocalizedVariantsOnDisk(InPackages, OutLocalizedVariantsBySourceOnDisk, bAlsoCheckInRevisionControl ? &VariantsMaybeInRevisionControl : OutPackagesNotFound);
319 Записывает в Result значение (DiskResult == ELocalizedAssetsOnDiskResult::PackageNamesError ? ELocalizedAssetsResult::PackageNamesError : Result)
323 Объявляет — bool bRevisionControlWasNeeded = false;
324 Если (!VariantsMaybeInRevisionControl.IsEmpty())
326   Если (Result == ELocalizedAssetsResult::Success)
328     Объявляет — ELocalizedAssetsInSCCResult SCCResult = GetLocalizedVariantsInRevisionControl(VariantsMaybeInRevisionControl, OutLocalizedVariantsBySourceInRevisionControl, OutPackagesNotFound);
329     Записывает в Result значение (SCCResult == ELocalizedAssetsInSCCResult::RevisionControlNotAvailable ? ELocalizedAssetsResult::RevisionControlNotAvailable : Result)
331   Иначе
333     Вызывает OutPackagesNotFound->Append(VariantsMaybeInRevisionControl)
337 Возвращает Result
```

<a id="sym-934462"></a>

## FLocalizedAssetTools::OpenRevisionControlRequiredDialog

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 340 · function

```
void FLocalizedAssetTools::OpenRevisionControlRequiredDialog() const
```

AST · строки 340–345

```
342 Объявляет — FText WarningText = RevisionControlIsNotAvailableWarningText;
343 Объявляет — const FText AvoidWarningText = LOCTEXT("HowToFixRevisionControlIsRequiredToManageLocalizableAssets", "If you want to disable this project option, it is located under:\n\tProject Settings/\n\tEditor/\n\tRevision Control/\n\tRequires Revision Control To Manage Localizable Assets\n\nThis option is there to prevent breaking paths between a source asset and its localized variants if they are not on disk.");
344 Вызывает FMessageDialog::Open(EAppMsgType::Ok, WarningText.Format(LOCTEXT("RevisionControlIsRequiredToManageLocalizableAssetsDialog", "{0}\n\n{1}"), WarningText, AvoidWarningText))
```

<a id="sym-934463"></a>

## FLocalizedAssetTools::OpenFilesInRevisionControlRequiredDialog

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 347 · function

```
void FLocalizedAssetTools::OpenFilesInRevisionControlRequiredDialog(const TArray<FText> & FileList) const
```

AST · строки 347–352

```
349 Вызывает OpenLocalizedVariantsListMessageDialog(FilesNeedToBeOnDiskWarningText, LOCTEXT("FilesToSyncDialogHeader", "The following assets were found only in Revision Control. They need to be on your disk to be renamed."), FileList)
```

<a id="sym-934464"></a>

## FLocalizedAssetTools::OpenLocalizedVariantsListMessageDialog

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 354 · function

```
void FLocalizedAssetTools::OpenLocalizedVariantsListMessageDialog(const FText & Header,const FText & Message,const TArray<FText> & FileList) const
```

Передаёт управление SFileListReportDialog::OpenListDialog с аргументами Header, Message, FileList, true. Сам вызов записан как отдельная инструкция.

AST · строки 354–357

```
356 Вызывает SFileListReportDialog::OpenListDialog(Header, Message, FileList, true)
```

<a id="sym-934465"></a>

## FLocalizedAssetTools::OpenIncludeLocalizedVariantsListDialog

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 359 · function

```
ELocalizedVariantsInclusion FLocalizedAssetTools::OpenIncludeLocalizedVariantsListDialog(const TArray<FText> & FileList,ELocalizedVariantsInclusion RecommendedBehavior,bool bAllowOperationCanceling,ELocalizedVariantsInclusion UnattendedDefaultBehavior) const
```

AST · строки 359–367

```
361 Возвращает SIncludeLocalizedVariantsDialog::OpenIncludeListDialog(LOCTEXT("IncludeLocalizedVariantsDialogTitle", "Include Localized Variants"), LOCTEXT("IncludeLocalizedVariantsDialogHeader", "The current operation could also apply to the following localized variants (or source asset). Do you want to include them in the current operation ?"), FileList, RecommendedBehavior, bAllowOperationCanceling, UnattendedDefaultBehavior)
```

<a id="sym-934466"></a>

## FLocalizedAssetTools::GetRevisionControlIsNotAvailableWarningText

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 369 · function

```
const FText & FLocalizedAssetTools::GetRevisionControlIsNotAvailableWarningText() const
```

Границы Ctags · строки 369–372

```
371 Возвращает RevisionControlIsNotAvailableWarningText
```

<a id="sym-934467"></a>

## FLocalizedAssetTools::GetFilesNeedToBeOnDiskWarningText

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 374 · function

```
const FText & FLocalizedAssetTools::GetFilesNeedToBeOnDiskWarningText() const
```

Границы Ctags · строки 374–377

```
376 Возвращает FilesNeedToBeOnDiskWarningText
```

<a id="sym-934468"></a>

## FLocalizedAssetTools::GetLocalizedVariantsDepotPaths

Source/Developer/AssetTools/Private/LocalizedAssetTools.cpp, строка 379 · function

```
bool FLocalizedAssetTools::GetLocalizedVariantsDepotPaths(const TArray<FString> & InPackagesNames,TArray<FString> & OutLocalizedVariantsPaths) const
```

AST · строки 379–414

```
382 Объявляет — ISourceControlModule& SCModule = ISourceControlModule::Get();
383 Если (!SCModule.IsEnabled())
385   Возвращает false
387 Объявляет — ISourceControlProvider& Provider = SCModule.GetProvider();
388 Если (!Provider.IsAvailable())
390   Возвращает false
394 Если (Provider.GetName() == "Perforce")
396   Объявляет — TArray<FString> LocalizedVariantsRegexPaths;
397   Вызывает LocalizedVariantsRegexPaths.Reserve(InPackagesNames.Num())
398   Перебор — for (const FString& InPackageName : InPackagesNames)
400     Объявляет — FString SourcePackageName;
401     Вызывает FPackageLocalizationUtil::ConvertToSource(InPackageName, SourcePackageName)
402     Объявляет — FString LocalizedVariantsRegexPath;
403     Вызывает FPackageLocalizationUtil::ConvertSourceToRegexLocalized(SourcePackageName, LocalizedVariantsRegexPath)
404     Обновляет LocalizedVariantsRegexPath операцией += с FPackageName::GetAssetPackageExtension()
405     Вызывает LocalizedVariantsRegexPaths.Add(LocalizedVariantsRegexPath)
408   Объявляет — bool bSilent = true;
409   Объявляет — bool bIncludeDeleted = true;
410   Вызывает USourceControlHelpers::GetFilesInDepotAtPaths(LocalizedVariantsRegexPaths, OutLocalizedVariantsPaths, bIncludeDeleted, bSilent, true)
413 Возвращает true
```

<a id="sym-934469"></a>

## FLocalizedAssetTools::FLocalizedAssetTools

Source/Developer/AssetTools/Private/LocalizedAssetTools.h, строка 13 · prototype

```
FLocalizedAssetTools::FLocalizedAssetTools()
```

[Разбор связанной реализации](symbols-0935.md#sym-934457)

<a id="sym-934470"></a>

## FLocalizedAssetTools::~FLocalizedAssetTools

Source/Developer/AssetTools/Private/LocalizedAssetTools.h, строка 14 · prototype

```
FLocalizedAssetTools::~FLocalizedAssetTools()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-934471"></a>

## FLocalizedAssetTools::CanLocalize

Source/Developer/AssetTools/Private/LocalizedAssetTools.h, строка 18 · prototype

```
bool FLocalizedAssetTools::CanLocalize(const UClass * Class) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934458)

<a id="sym-934472"></a>

## FLocalizedAssetTools::GetLocalizedVariantsOnDisk

Source/Developer/AssetTools/Private/LocalizedAssetTools.h, строка 20 · prototype

```
ELocalizedAssetsOnDiskResult FLocalizedAssetTools::GetLocalizedVariantsOnDisk(const TArray<FName> & InPackages,TMap<FName,TArray<FName>> & OutLocalizedVariantsBySource,TArray<FName> * OutPackagesNotFound=nullptr) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934459)

<a id="sym-934473"></a>

## FLocalizedAssetTools::GetLocalizedVariantsInRevisionControl

Source/Developer/AssetTools/Private/LocalizedAssetTools.h, строка 22 · prototype

```
ELocalizedAssetsInSCCResult FLocalizedAssetTools::GetLocalizedVariantsInRevisionControl(const TArray<FName> & InPackages,TMap<FName,TArray<FName>> & OutLocalizedVariantsBySource,TArray<FName> * OutPackagesNotFound=nullptr) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934460)

<a id="sym-934474"></a>

## FLocalizedAssetTools::GetLocalizedVariants

Source/Developer/AssetTools/Private/LocalizedAssetTools.h, строка 24 · prototype

```
ELocalizedAssetsResult FLocalizedAssetTools::GetLocalizedVariants(const TArray<FName> & InPackages,TMap<FName,TArray<FName>> & OutLocalizedVariantsBySourceOnDisk,bool bAlsoCheckInRevisionControl,TMap<FName,TArray<FName>> & OutLocalizedVariantsBySourceInRevisionControl,TArray<FName> * OutPackagesNotFound=nullptr) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934461)

<a id="sym-934475"></a>

## FLocalizedAssetTools::OpenRevisionControlRequiredDialog

Source/Developer/AssetTools/Private/LocalizedAssetTools.h, строка 26 · prototype

```
void FLocalizedAssetTools::OpenRevisionControlRequiredDialog() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934462)

<a id="sym-934476"></a>

## FLocalizedAssetTools::OpenFilesInRevisionControlRequiredDialog

Source/Developer/AssetTools/Private/LocalizedAssetTools.h, строка 28 · prototype

```
void FLocalizedAssetTools::OpenFilesInRevisionControlRequiredDialog(const TArray<FText> & FileList) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934463)

<a id="sym-934477"></a>

## FLocalizedAssetTools::OpenLocalizedVariantsListMessageDialog

Source/Developer/AssetTools/Private/LocalizedAssetTools.h, строка 30 · prototype

```
void FLocalizedAssetTools::OpenLocalizedVariantsListMessageDialog(const FText & Header,const FText & Message,const TArray<FText> & FileList) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934464)

<a id="sym-934478"></a>

## FLocalizedAssetTools::OpenIncludeLocalizedVariantsListDialog

Source/Developer/AssetTools/Private/LocalizedAssetTools.h, строка 32 · prototype

```
ELocalizedVariantsInclusion FLocalizedAssetTools::OpenIncludeLocalizedVariantsListDialog(const TArray<FText> & FileList,ELocalizedVariantsInclusion RecommendedBehavior=ELocalizedVariantsInclusion::Include,bool bAllowOperationCanceling=true,ELocalizedVariantsInclusion UnattendedDefaultBehavior=ELocalizedVariantsInclusion::Exclude) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934465)

<a id="sym-934479"></a>

## FLocalizedAssetTools::GetRevisionControlIsNotAvailableWarningText

Source/Developer/AssetTools/Private/LocalizedAssetTools.h, строка 34 · prototype

```
const FText & FLocalizedAssetTools::GetRevisionControlIsNotAvailableWarningText() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934466)

<a id="sym-934480"></a>

## FLocalizedAssetTools::GetFilesNeedToBeOnDiskWarningText

Source/Developer/AssetTools/Private/LocalizedAssetTools.h, строка 36 · prototype

```
const FText & FLocalizedAssetTools::GetFilesNeedToBeOnDiskWarningText() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934467)

<a id="sym-934481"></a>

## FLocalizedAssetTools::GetLocalizedVariantsDepotPaths

Source/Developer/AssetTools/Private/LocalizedAssetTools.h, строка 39 · prototype

```
bool FLocalizedAssetTools::GetLocalizedVariantsDepotPaths(const TArray<FString> & InPackagesNames,TArray<FString> & OutLocalizedVariantsPaths) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934468)

<a id="sym-934482"></a>

## UE::AssetTools::FPackageMigrationContext::GetCurrentStep

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 18 · function

```
FPackageMigrationContext::EPackageMigrationStep UE::AssetTools::FPackageMigrationContext::GetCurrentStep() const
```

AST · строки 18–21

```
20 Возвращает CurrentStep
```

<a id="sym-934483"></a>

## UE::AssetTools::FPackageMigrationContext::AddSucessfullMigrationMessage

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 23 · function

```
void UE::AssetTools::FPackageMigrationContext::AddSucessfullMigrationMessage(const FText & InMessage)
```

Передаёт управление MigratedPackageMessages.Add с аргументами InMessage. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает MigratedPackageMessages.Add(InMessage)
```

<a id="sym-934484"></a>

## UE::AssetTools::FPackageMigrationContext::AddWarningMigrationMessage

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 28 · function

```
void UE::AssetTools::FPackageMigrationContext::AddWarningMigrationMessage(const FText & InMessage)
```

Передаёт управление WarningMessage.Add с аргументами InMessage. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает WarningMessage.Add(InMessage)
```

<a id="sym-934485"></a>

## UE::AssetTools::FPackageMigrationContext::AddErrorMigrationMessage

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 33 · function

```
void UE::AssetTools::FPackageMigrationContext::AddErrorMigrationMessage(const FText & InMessage)
```

Передаёт управление ErrorMessages.Add с аргументами InMessage. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает ErrorMessages.Add(InMessage)
```

<a id="sym-934486"></a>

## UE::AssetTools::FPackageMigrationContext::GetDestinationMountPoint

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 38 · function

```
const FPackageMigrationContext::FScopedMountPoint & UE::AssetTools::FPackageMigrationContext::GetDestinationMountPoint() const
```

Границы Ctags · строки 38–41

```
40 Возвращает DestinationMountPoint
```

<a id="sym-934487"></a>

## UE::AssetTools::FPackageMigrationContext::GetMigrationPackagesData

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 43 · function

```
const TArray<FPackageMigrationContext::FMigrationPackageData> & UE::AssetTools::FPackageMigrationContext::GetMigrationPackagesData() const
```

Границы Ctags · строки 43–46

```
45 Возвращает MigrationPackagesData
```

<a id="sym-934488"></a>

## UE::AssetTools::FPackageMigrationContext::GetMovedOutOfTheWayPackages

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 48 · function

```
const TArray<UPackage * > & UE::AssetTools::FPackageMigrationContext::GetMovedOutOfTheWayPackages() const
```

Возвращает результат ObjectPtrDecay с аргументами PackagesThatWhereMoved. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 48–51

```
50 Возвращает ObjectPtrDecay(PackagesThatWhereMoved)
```

<a id="sym-934489"></a>

## UE::AssetTools::FPackageMigrationContext::GetExcludedDependencies

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 53 · function

```
const TArray<FString> & UE::AssetTools::FPackageMigrationContext::GetExcludedDependencies() const
```

Границы Ctags · строки 53–58

```
55 Вызывает checkf(CurrentStep < EPackageMigrationStep::PostExcludedDependenciesCreated, TEXT("The migration can't give the excluded packages before the where processed"))
57 Возвращает ExcludedDependencies
```

<a id="sym-934490"></a>

## UE::AssetTools::FPackageMigrationContext::MoveInTheWayPackage

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 60 · function

```
void UE::AssetTools::FPackageMigrationContext::MoveInTheWayPackage(UPackage * Package)
```

AST · строки 60–68

```
62 Вызывает check(Package)
64 Вызывает checkf(CurrentStep < EPackageMigrationStep::InTheWayPackagesMoved, TEXT("The migration should not move existing pacakges after the broadcast of the in the way pacakge moved"))
66 Вызывает TemporalyMovedPackages.Emplace(Package)
67 Вызывает PackagesThatWhereMoved.Add(Package)
```

<a id="sym-934491"></a>

## UE::AssetTools::FPackageMigrationContext::FPackageMigrationContext

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 70 · function

```
UE::AssetTools::FPackageMigrationContext::FPackageMigrationContext(FScopedMountPoint && InMountPoint)
```

AST · строки 70–73

```
71 Инициализирует — : DestinationMountPoint(MoveTemp(InMountPoint))
72 Пустое тело функции.
```

<a id="sym-934492"></a>

## UE::AssetTools::FPackageMigrationContext::AddReferencedObjects

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 75 · function

```
void UE::AssetTools::FPackageMigrationContext::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 75–88

```
77 Вызывает Collector.AddReferencedObjects(PackagesThatWhereMoved)
79 Перебор — for (FScopedTemporalyMovedPackage& MovedPackage : TemporalyMovedPackages)
81   Вызывает Collector.AddReferencedObject(MovedPackage.PackageToMove)
84 Перебор — for (FMigrationPackageData& PacakgeData : MigrationPackagesData)
86   Вызывает Collector.AddReferencedObject(PacakgeData.InstancedPackage)
```

<a id="sym-934493"></a>

## UE::AssetTools::FPackageMigrationContext::GetReferencerName

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 90 · function

```
FString UE::AssetTools::FPackageMigrationContext::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPackageMigrationContext". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает TEXT("FPackageMigrationContext")
```

<a id="sym-934494"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::GetRootPath

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 95 · function

```
const FString & UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::GetRootPath() const
```

Границы Ctags · строки 95–98

```
97 Возвращает RootPath
```

<a id="sym-934495"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::GetMigratedPackageFilename

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 100 · function

```
FString UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::GetMigratedPackageFilename(const FString & LongPackageName,const FStringView & InExtension) const
```

Границы Ctags · строки 100–116

```
102 Объявляет — FString PackageRoot;
103 Объявляет — FString PackagePath;
104 Объявляет — FString PackageName;
106 Вызывает FPackageName::SplitLongPackageName(LongPackageName, PackageRoot, PackagePath, PackageName)
108 Объявляет — FString PackageFilename;
109 Вызывает PackageFilename.Reserve(ContentPath.Len() + PackagePath.Len() + PackageName.Len() + InExtension.Len())
110 Вызывает PackageFilename.Append(ContentPath)
111 Вызывает PackageFilename.Append(PackagePath)
112 Вызывает PackageFilename.Append(PackageName)
113 Вызывает PackageFilename.Append(InExtension)
115 Возвращает PackageFilename
```

<a id="sym-934496"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::GetNewPackageNameForMigration

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 118 · function

```
FString UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::GetNewPackageNameForMigration(const FString & LongPackageName) const
```

Границы Ctags · строки 118–133

```
120 Объявляет — const bool InWithoutSlashes = false;
121 Объявляет — FName CurrentPackageMountPoint = FPackageName::GetPackageMountPoint(LongPackageName, InWithoutSlashes);
123 Объявляет — FStringView CurrentPackageWithoutMountPoint = LongPackageName;
124 Вызывает CurrentPackageWithoutMountPoint.RightChopInline(CurrentPackageMountPoint.GetStringLength())
127 Объявляет — FString NewPackageName;
128 Вызывает NewPackageName.Reserve(GetRootPath().Len() + CurrentPackageWithoutMountPoint.Len())
129 Вызывает NewPackageName.Append(GetRootPath())
130 Вызывает NewPackageName.Append(CurrentPackageWithoutMountPoint)
132 Возвращает NewPackageName
```

<a id="sym-934497"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::FScopedMountPoint

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 135 · function

```
UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::FScopedMountPoint(FString && InRootPath,FString && InContentPath)
```

Границы Ctags · строки 135–145

```
139 Если (!FPackageName::MountPointExists(RootPath))
141   Записывает в bHasMountedANewMountPoint значение true
143   Вызывает FPackageName::RegisterMountPoint(RootPath, FPaths::Combine(FPaths::ProjectIntermediateDir(), UE::AssetTools::Private::Migration::MigrationDir))
```

<a id="sym-934498"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::~FScopedMountPoint

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 147 · function

```
UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::~FScopedMountPoint()
```

Границы Ctags · строки 147–154

```
150 Если (bHasMountedANewMountPoint && !RootPath.IsEmpty() && !ContentPath.IsEmpty())
152   Вызывает FPackageName::UnRegisterMountPoint(RootPath, FPaths::Combine(FPaths::ProjectIntermediateDir(), UE::AssetTools::Private::Migration::MigrationDir))
```

<a id="sym-934499"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedTemporalyMovedPackage::FScopedTemporalyMovedPackage

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 156 · function

```
UE::AssetTools::FPackageMigrationContext::FScopedTemporalyMovedPackage::FScopedTemporalyMovedPackage(UPackage * InPackageToMove)
```

Границы Ctags · строки 156–162

```
160 Объявляет — const ERenameFlags PkgRenameFlags = REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_SkipGeneratedClasses | REN_AllowPackageLinkerMismatch;
161 Вызывает verify(PackageToMove->Rename(*MakeUniqueObjectName(nullptr, UPackage::StaticClass(), *FString::Printf(TEXT("%s_MOVEDFORMIGRATION"), *PackageToMove->GetName())).ToString(), nullptr, PkgRenameFlags))
```

<a id="sym-934500"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedTemporalyMovedPackage::~FScopedTemporalyMovedPackage

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 164 · function

```
UE::AssetTools::FPackageMigrationContext::FScopedTemporalyMovedPackage::~FScopedTemporalyMovedPackage()
```

Границы Ctags · строки 164–168

```
166 Объявляет — const ERenameFlags PkgRenameFlags = REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_SkipGeneratedClasses | REN_AllowPackageLinkerMismatch;
167 Вызывает verify(PackageToMove->Rename(*OriginalName, nullptr, PkgRenameFlags))
```

<a id="sym-934501"></a>

## UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::GetInstancedPackageName

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 170 · function

```
const FString & UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::GetInstancedPackageName() const
```

Границы Ctags · строки 170–173

```
172 Возвращает InstancedPackageName
```

<a id="sym-934502"></a>

## UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::GetOriginalPackageName

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 175 · function

```
const FString & UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::GetOriginalPackageName() const
```

Границы Ctags · строки 175–178

```
177 Возвращает OriginalPackageName
```

<a id="sym-934503"></a>

## UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::GetDestinationFilename

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 180 · function

```
const FString & UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::GetDestinationFilename() const
```

Границы Ctags · строки 180–183

```
182 Возвращает DestinationFilename
```

<a id="sym-934504"></a>

## UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::GetInstancedPackage

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 185 · function

```
UPackage * UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::GetInstancedPackage() const
```

Границы Ctags · строки 185–188

```
187 Возвращает InstancedPackage
```

<a id="sym-934505"></a>

## UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::FMigrationPackageData

Source/Developer/AssetTools/Private/PackageMigrationContext.cpp, строка 190 · function

```
UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::FMigrationPackageData(const FString & InInstancedPackageName,const FString & InOriginalPackageName,const FString & InDestinationFilename)
```

Границы Ctags · строки 190–195

```
194 Пустое тело функции.
```

<a id="sym-934506"></a>

## FCompareFAdvancedCopyReportNodeByName::operator ()

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 32 · function

```
bool FCompareFAdvancedCopyReportNodeByName::operator ()(TSharedPtr<FAdvancedCopyReportNode> A,TSharedPtr<FAdvancedCopyReportNode> B) const
```

Результат определяет оператор < для левого операнда A->Source и правого операнда B->Source.

AST · строки 32–35

```
34 Возвращает A->Source < B->Source
```

<a id="sym-934507"></a>

## FAdvancedCopyReportNode::FAdvancedCopyReportNode

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 38 · function

```
FAdvancedCopyReportNode::FAdvancedCopyReportNode()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-934508"></a>

## FAdvancedCopyReportNode::FAdvancedCopyReportNode

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 42 · function

```
FAdvancedCopyReportNode::FAdvancedCopyReportNode(const FString & InSource,const FString & InDestination,TSharedPtr<TSet<FString>> InIncludedSet)
```

AST · строки 42–47

```
43 Инициализирует — : Source(InSource) , Destination(InDestination) , IncludedSet(InIncludedSet)
46 Пустое тело функции.
```

<a id="sym-934509"></a>

## FAdvancedCopyReportNode::AddPackage

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 49 · function

```
void FAdvancedCopyReportNode::AddPackage(const FString & InSource,const FString & InDestination,const FString & DependencyOf)
```

Передаёт управление AddPackage_Recursive с аргументами InSource, InDestination, DependencyOf. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает AddPackage_Recursive(InSource, InDestination, DependencyOf)
```

<a id="sym-934510"></a>

## FAdvancedCopyReportNode::ExpandChildrenRecursively

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 54 · function

```
void FAdvancedCopyReportNode::ExpandChildrenRecursively(const TSharedRef<SAdvancedCopyReportTree> & TreeView)
```

AST · строки 54–59

```
56 Вызывает ForAllDescendants([TreeView](const TSharedPtr<FAdvancedCopyReportNode>& Node) { TreeView->SetItemExpansion(Node, false); })
```

<a id="sym-934511"></a>

## FAdvancedCopyReportNode::ExpandChildrenRecursively::__anonf45242650102

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 56 · function

```
FAdvancedCopyReportNode::ExpandChildrenRecursively::__anonf45242650102(const TSharedPtr<FAdvancedCopyReportNode>& Node)
```

Лямбда AST · строки 56–58

```
56 Захват лямбды — [TreeView]
57 Вызывает TreeView->SetItemExpansion(Node, false)
```

<a id="sym-934512"></a>

## FAdvancedCopyReportNode::ForAllDescendants

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 61 · function

```
void FAdvancedCopyReportNode::ForAllDescendants(TFunctionRef<void (const TSharedPtr<FAdvancedCopyReportNode> &)> RecursiveAction)
```

AST · строки 61–68

```
63 Цикл — for (auto ChildIt = Children.CreateIterator(); ChildIt; ++ChildIt)
65   Вызывает RecursiveAction(*ChildIt)
66   Вызывает (*ChildIt)->ForAllDescendants(RecursiveAction)
```

<a id="sym-934513"></a>

## FAdvancedCopyReportNode::GetWillCopy

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 70 · function

```
bool FAdvancedCopyReportNode::GetWillCopy() const
```

AST · строки 70–78

```
72 Если (IncludedSet.IsValid())
74   Возвращает IncludedSet->Contains(Source)
77 Возвращает false
```

<a id="sym-934514"></a>

## FAdvancedCopyReportNode::SetWillCopy

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 80 · function

```
void FAdvancedCopyReportNode::SetWillCopy(bool bCopy)
```

AST · строки 80–90

```
82 Если (bCopy)
84   Вызывает IncludedSet->Add(Source)
86 Иначе
88   Вызывает IncludedSet->Remove(Source)
```

<a id="sym-934515"></a>

## FAdvancedCopyReportNode::AddPackage_Recursive

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 92 · function

```
bool FAdvancedCopyReportNode::AddPackage_Recursive(const FString & InSource,const FString & InDestination,const FString & DependencyOf)
```

AST · строки 92–137

```
94 Объявляет — TSharedPtr<FAdvancedCopyReportNode> Child;
96 Если (DependencyOf.IsEmpty())
98   Объявляет — int32 ChildIdx = Children.Add(MakeShareable(new FAdvancedCopyReportNode(InSource, InDestination, IncludedSet)));
99   Записывает в Child значение Children[ChildIdx]
100   Вызывает Children.Sort(FCompareFAdvancedCopyReportNodeByName())
101   Возвращает true
103 Иначе
103   Если (Source == DependencyOf)
105     Цикл — for (auto ChildIt = Children.CreateConstIterator(); ChildIt; ++ChildIt)
107       Если ((*ChildIt)->Source == InSource)
109         Записывает в Child значение (*ChildIt)
110         Выходит из ближайшего цикла или switch — break;
115     Если (!Child.IsValid())
117       Объявляет — int32 ChildIdx = Children.Add(MakeShareable(new FAdvancedCopyReportNode(InSource, InDestination, IncludedSet)));
118       Записывает в Child значение Children[ChildIdx]
119       Вызывает Children.Sort(FCompareFAdvancedCopyReportNodeByName())
120       Возвращает true
123   Иначе
125     Объявляет — bool bFoundDependencyInChild = false;
126     Цикл — for (auto ChildIt = Children.CreateConstIterator(); ChildIt; ++ChildIt)
128       Записывает в bFoundDependencyInChild значение ChildIt->Get()->AddPackage_Recursive(InSource, InDestination, DependencyOf)
129       Если (bFoundDependencyInChild)
131         Возвращает true
134     Возвращает false
136 Возвращает false
```

<a id="sym-934516"></a>

## SAdvancedCopyReportDialog::Construct

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 140 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SAdvancedCopyReportDialog::Construct(const FArguments & InArgs,const FAdvancedCopyParams & InParams,const FString & InDestination,const TArray<TMap<FString,FString>> & InDestinationMap,const TArray<TMap<FName,FName>> & DependencyMap,const SAdvancedCopyReportDialog::FOnReportConfirmed & InOnReportConfirmed)
```

AST · строки 140–296

```
142 Записывает в OnReportConfirmed значение InOnReportConfirmed
143 Записывает в InitialDestinationMap значение InDestinationMap
144 Записывает в CloneSet значение MakeShared<TSet<FString>>()
145 Записывает в PackageReportRootNode.IncludedSet значение CloneSet
146 Записывает в CurrentCopyParams значение InParams
147 Записывает в Destination значение InDestination
148 Вызывает ConstructNodeTree(InDestinationMap, DependencyMap)
150 Объявляет — TSharedRef< SHeaderRow > HeaderRowWidget = SNew(SHeaderRow);
152 Объявляет — TSharedPtr<SAdvancedCopyColumn> PackageColumn = MakeShareable(new SAdvancedCopyColumn(AssetColumnLabel));
153 Вызывает Columns.Add(PackageColumn->GetColumnID(), PackageColumn)
154 Вызывает HeaderRowWidget->AddColumn(PackageColumn->ConstructHeaderRowColumn())
156 Объявляет — TSharedPtr<SAdvancedCopyColumn> SourceColumn = MakeShareable(new SAdvancedCopyColumn(SourceColumnLabel));
157 Вызывает Columns.Add(SourceColumn->GetColumnID(), SourceColumn)
158 Вызывает HeaderRowWidget->AddColumn(SourceColumn->ConstructHeaderRowColumn())
160 Объявляет — TSharedPtr<SAdvancedCopyColumn> DestinationColumn = MakeShareable(new SAdvancedCopyColumn(RelativeDestinationColumnLabel));
161 Вызывает Columns.Add(DestinationColumn->GetColumnID(), DestinationColumn)
162 Вызывает HeaderRowWidget->AddColumn(DestinationColumn->ConstructHeaderRowColumn())
165 Операция — ChildSlot [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Docking.Tab.ContentAreaBrush") ) .Padding(FMargin(4, 8, 4, 4)) [ SNew(SVerticalBox) // Report Message +SVerticalBox::Slot() .AutoHeight() .Padding(0, 4) [ SNew(STextBlock) .Text(this, &SAdvancedCopyReportDialog::GetHeaderText, FText::FromString(IAssetTools::Get().GetUserFacingLongPackagePath(Destination))) .TextStyle( FAppStyle::Get(), "PackageMigration.DialogTitle" ) .AutoWrapText(true) ] // Tree of packages in the report +SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) [ SAssignNew( ReportTreeView, SAdvancedCopyReportTree ) .HeaderRow(HeaderRowWidget) .TreeItemsSource(&PackageReportRootNode.Children) .SelectionMode(ESelectionMode::Single) .OnGenerateRow( this, &SAdvancedCopyReportDialog::GenerateTreeRow ) .OnGetChildren( this, &SAdvancedCopyReportDialog::GetChildrenForTree ) .OnSetExpansionRecursive(this, &SAdvancedCopyReportDialog::SetItemExpansionRecursive) ] ] // Options + SVerticalBox::Slot() .AutoHeight() .Padding(0, 4) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("GenerateDependenciesToCopyTooltip", "Toggle whether or not to search for dependencies. Toggling this will rebuild the destination list.")) .Type(ESlateCheckBoxType::CheckBox) .IsChecked(this, &SAdvancedCopyReportDialog::IsGeneratingDependencies) .OnCheckStateChanged(this, &SAdvancedCopyReportDialog::ToggleGeneratingDependencies) .Padding(4.f) [ SNew(STextBlock) .Text(LOCTEXT("GenerateDependenciesToCopy", "Generate Dependencies to Copy")) ] ] // Find... + SVerticalBox::Slot() .AutoHeight() .Padding(0, 4) [ SNew(SEditableTextBox) .HintText(LOCTEXT("FindHintText", "Find...")) .Text_Lambda([this]() { return FText::FromString(FindString); }) .OnTextCommitted_Lambda([this](const FText& NewText, ETextCommit::Type CommitType) { FindString = NewText.ToString(); }) ] // Replace... + SVerticalBox::Slot() .AutoHeight() .Padding(0, 4) [ SNew(SEditableTextBox) .HintText(LOCTEXT("ReplaceHintText", "Replace...")) .Text_Lambda([this]() { return FText::FromString(ReplaceString); }) .OnTextCommitted_Lambda([this](const FText& NewText, ETextCommit::Type CommitType) { ReplaceString = NewText.ToString(); }) ] // Ok/Cancel buttons +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(0,4,0,0) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding( FAppStyle::GetMargin("StandardDialog.ContentPadding") ) .OnClicked(this, &SAdvancedCopyReportDialog::OkClicked) .Text(LOCTEXT("OkButton", "OK")) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding( FAppStyle::GetMargin("StandardDialog.ContentPadding") ) .OnClicked(this, &SAdvancedCopyReportDialog::CancelClicked) .Text(LOCTEXT("CancelButton", "Cancel")) ] ] ] ]
277 Объявляет — IAssetRegistry& AssetRegistry = FAssetRegistryModule::GetRegistry();
279 Перебор — for (FName OriginalName : InParams.GetSelectedPackageOrFolderNames())
281   Объявляет — const FString& OriginalNameString = OriginalName.ToString();
282   Если (!FPackageName::DoesPackageExist(OriginalNameString))
284     Объявляет — TArray<FAssetData> AssetsInFolder;
285     Вызывает AssetRegistry.GetAssetsByPath(OriginalName, AssetsInFolder, true, false)
286     Перебор — for (const FAssetData& Asset : AssetsInFolder)
288       Вызывает CloneSet->Add(Asset.PackageName.ToString())
291   Иначе
293     Вызывает CloneSet->Add(OriginalName.ToString())
```

<a id="sym-934517"></a>

## SAdvancedCopyReportDialog::Construct::__anonf45242650202

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 225 · function

```
SAdvancedCopyReportDialog::Construct::__anonf45242650202()
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — [this]
225 Возвращает FText::FromString(FindString)
```

<a id="sym-934518"></a>

## SAdvancedCopyReportDialog::Construct::__anonf45242650302

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 227 · function

```
SAdvancedCopyReportDialog::Construct::__anonf45242650302(const FText& NewText, ETextCommit::Type CommitType)
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — [this]
228 Записывает в FindString значение NewText.ToString()
```

<a id="sym-934519"></a>

## SAdvancedCopyReportDialog::Construct::__anonf45242650402

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 239 · function

```
SAdvancedCopyReportDialog::Construct::__anonf45242650402()
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — [this]
239 Возвращает FText::FromString(ReplaceString)
```

<a id="sym-934520"></a>

## SAdvancedCopyReportDialog::Construct::__anonf45242650502

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 241 · function

```
SAdvancedCopyReportDialog::Construct::__anonf45242650502(const FText& NewText, ETextCommit::Type CommitType)
```

Лямбда AST · строки 241–243

```
240 Захват лямбды — [this]
242 Записывает в ReplaceString значение NewText.ToString()
```

<a id="sym-934521"></a>

## SAdvancedCopyReportDialog::GetHeaderText

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 299 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SAdvancedCopyReportDialog::GetHeaderText(const FText InReportMessage) const
```

AST · строки 299–306

```
301 Если (PackageReportRootNode.Children.Num() == 0)
303   Возвращает LOCTEXT("NoValidSources", "You have not selected any valid sources for advanced copying.")
305 Возвращает FText::Format(LOCTEXT("AdvancedCopyDesc", "The following files will be copied to {0} and references to copied files will be fixed up."), InReportMessage)
```

<a id="sym-934522"></a>

## SAdvancedCopyReportDialog::IsGeneratingDependencies

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 308 · function

```
ECheckBoxState SAdvancedCopyReportDialog::IsGeneratingDependencies() const
```

Выбирает возвращаемое выражение по условию CurrentCopyParams.bShouldCheckForDependencies. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 308–311

```
310 Возвращает CurrentCopyParams.bShouldCheckForDependencies ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-934523"></a>

## SAdvancedCopyReportDialog::ToggleGeneratingDependencies

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 313 · function

```
void SAdvancedCopyReportDialog::ToggleGeneratingDependencies(ECheckBoxState NewState)
```

AST · строки 313–319

```
315 Записывает в CurrentCopyParams.bShouldCheckForDependencies значение NewState == ECheckBoxState::Checked
316 Вызывает CloseDialog()
317 Объявляет — IAssetTools& AssetTools = IAssetTools::Get();
318 Вызывает AssetTools.InitAdvancedCopyFromCopyParams(CurrentCopyParams)
```

<a id="sym-934524"></a>

## SAdvancedCopyReportDialog::OpenPackageReportDialog

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 321 · function

```
void SAdvancedCopyReportDialog::OpenPackageReportDialog(const FAdvancedCopyParams & InParams,const FString & Destination,const TArray<TMap<FString,FString>> & InDestinationMap,const TArray<TMap<FName,FName>> & DependencyMap,const SAdvancedCopyReportDialog::FOnReportConfirmed & InOnReportConfirmed)
```

AST · строки 321–341

```
323 Объявляет — TSharedRef<SWindow> ReportWindow = SNew(SWindow) .Title(LOCTEXT("AdvancedCopyReportWindowTitle", "Advanced Copy Asset Report")) .ClientSize( FVector2D(800, 600) ) .SupportsMaximize(true) .SupportsMinimize(true) [ SNew(SAdvancedCopyReportDialog, InParams, Destination, InDestinationMap, DependencyMap, InOnReportConfirmed) ];
332 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
333 Если ( MainFrameModule.GetParentWindow().IsValid() )
335   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(ReportWindow, MainFrameModule.GetParentWindow().ToSharedRef())
337 Иначе
339   Вызывает FSlateApplication::Get().AddWindow(ReportWindow)
```

<a id="sym-934525"></a>

## SAdvancedCopyReportDialog::CloseDialog

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 343 · function

```
void SAdvancedCopyReportDialog::CloseDialog()
```

AST · строки 343–351

```
345 Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(AsShared());
347 Если ( Window.IsValid() )
349   Вызывает Window->RequestDestroyWindow()
```

<a id="sym-934526"></a>

## SAdvancedCopyReportDialog::GenerateTreeRow

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 353 · function

```
TSharedRef<ITableRow> SAdvancedCopyReportDialog::GenerateTreeRow(TSharedPtr<FAdvancedCopyReportNode> TreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 353–356

```
355 Возвращает SNew(SAdvancedCopyTreeRow, ReportTreeView.ToSharedRef(), SharedThis(this)).Item(TreeItem)
```

<a id="sym-934527"></a>

## SAdvancedCopyReportDialog::GetChildrenForTree

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 358 · function

```
void SAdvancedCopyReportDialog::GetChildrenForTree(TSharedPtr<FAdvancedCopyReportNode> TreeItem,TArray<TSharedPtr<FAdvancedCopyReportNode>> & OutChildren)
```

Выполняет присваивание OutChildren из TreeItem->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 358–361

```
360 Записывает в OutChildren значение TreeItem->Children
```

<a id="sym-934528"></a>

## SAdvancedCopyReportDialog::ConstructNodeTree

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 363 · function

```
void SAdvancedCopyReportDialog::ConstructNodeTree(const TArray<TMap<FString,FString>> & DestinationMap,const TArray<TMap<FName,FName>> & DependencyMap)
```

AST · строки 363–381

```
365 Цикл — for (int32 MapIndex = 0; MapIndex < DestinationMap.Num(); MapIndex++)
367   Объявляет — TMap<FString, FString> SingleDestinationMap = DestinationMap[MapIndex];
368   Объявляет — TMap<FName, FName> SingleDependencyMap = DependencyMap[MapIndex];
369   Цикл — for (auto PackageIt = SingleDestinationMap.CreateConstIterator(); PackageIt; ++PackageIt)
371     Объявляет — FString SourceString = *PackageIt.Key();
372     Объявляет — const FName* DependencyOfPtr = SingleDependencyMap.Find(FName(*SourceString));
373     Объявляет — FString DependencyOf = FString();
374     Если (DependencyOfPtr)
376       Записывает в DependencyOf значение DependencyOfPtr->ToString()
378     Вызывает PackageReportRootNode.AddPackage(SourceString, *PackageIt.Value(), DependencyOf)
```

<a id="sym-934529"></a>

## SAdvancedCopyReportDialog::SetItemExpansionRecursive

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 383 · function

```
void SAdvancedCopyReportDialog::SetItemExpansionRecursive(TSharedPtr<FAdvancedCopyReportNode> TreeItem,bool bInExpansionState)
```

AST · строки 383–394

```
385 Если (TreeItem.IsValid())
387   Вызывает ReportTreeView->SetItemExpansion(TreeItem, bInExpansionState)
389   Перебор — for (TSharedPtr<FAdvancedCopyReportNode>& ChildModel : TreeItem->Children)
391     Вызывает SetItemExpansionRecursive(ChildModel, bInExpansionState)
```

<a id="sym-934530"></a>

## SAdvancedCopyReportDialog::OkClicked

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 396 · function

```
FReply SAdvancedCopyReportDialog::OkClicked()
```

AST · строки 396–432

```
398 Вызывает CloseDialog()
400 Объявляет — TArray<TMap<FString, FString>> FilteredDestinationMap = InitialDestinationMap;
401 Перебор — for (auto& DestinationsMap : FilteredDestinationMap)
403   Цикл — for ( TMap< FString, FString >::TIterator It = DestinationsMap.CreateIterator(); It; ++It )
405     Если (!CloneSet->Contains(It.Key()))
407       Вызывает It.RemoveCurrent()
409     Иначе
411       Если (!FindString.IsEmpty())
413         Объявляет — FString OutPackageRoot, OutPackagePath, OutPackageName;
414         Вызывает FPackageName::SplitLongPackageName(It.Value(), OutPackageRoot, OutPackagePath, OutPackageName)
416         Объявляет — FString CroppedDestination = It.Value();
417         Объявляет — const bool bDidRemovePrefix = CroppedDestination.RemoveFromStart(Destination);
418         Если (bDidRemovePrefix)
420           Записывает в It.Value() значение Destination / CroppedDestination.Replace(*FindString, *ReplaceString)
427 Вызывает FilteredDestinationMap.Shrink()
429 Вызывает OnReportConfirmed.ExecuteIfBound(CurrentCopyParams, FilteredDestinationMap)
431 Возвращает FReply::Handled()
```

<a id="sym-934531"></a>

## SAdvancedCopyReportDialog::CancelClicked

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 434 · function

```
FReply SAdvancedCopyReportDialog::CancelClicked()
```

AST · строки 434–439

```
436 Вызывает CloseDialog()
438 Возвращает FReply::Handled()
```

<a id="sym-934532"></a>

## SAdvancedCopyTreeRow::Construct

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 441 · function

```
void SAdvancedCopyTreeRow::Construct(const FArguments & InArgs,const TSharedRef<SAdvancedCopyReportTree> & OutlinerTreeView,TSharedRef<SAdvancedCopyReportDialog> AdvancedCopyReport)
```

AST · строки 441–449

```
443 Записывает в Item значение InArgs._Item
444 Записывает в ReportDialogWeak значение AdvancedCopyReport
445 Объявляет — auto Args = FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow"));
448 Вызывает SMultiColumnTableRow<TSharedPtr<FAdvancedCopyReportNode>>::Construct(Args, OutlinerTreeView)
```

<a id="sym-934533"></a>

## SAdvancedCopyTreeRow::GenerateWidgetForColumn

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 451 · function

```
TSharedRef<SWidget> SAdvancedCopyTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 451–501

```
453 Объявляет — auto ItemPtr = Item.Pin();
454 Если (!ItemPtr.IsValid())
456   Возвращает SNullWidget::NullWidget
460 Объявляет — TSharedRef<SWidget> NewItemWidget = SNullWidget::NullWidget;
462 Объявляет — auto Column = ReportDialogWeak.Pin()->GetColumns().FindRef(ColumnName);
463 Если (Column.IsValid())
465   Записывает в NewItemWidget значение Column->ConstructRowWidget(ItemPtr.ToSharedRef(), *this)
468 Если (ColumnName == AssetColumnLabel)
471   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(6, 0, 0, 0) [ SNew(SExpanderArrow, SharedThis(this)).IndentAmount(12) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(SCheckBox) .IsChecked(this, &SAdvancedCopyTreeRow::GetWillCopyCheckedState) .OnCheckStateChanged(this, &SAdvancedCopyTreeRow::ApplyWillCopyCheckedState) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ NewItemWidget ]
496 Иначе
499   Возвращает NewItemWidget
```

<a id="sym-934534"></a>

## SAdvancedCopyTreeRow::GetWillCopyCheckedState

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 503 · function

```
ECheckBoxState SAdvancedCopyTreeRow::GetWillCopyCheckedState() const
```

AST · строки 503–512

```
505 Объявляет — auto ItemPtr = Item.Pin();
506 Если (ItemPtr.IsValid())
508   Возвращает ItemPtr->GetWillCopy() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
511 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-934535"></a>

## SAdvancedCopyTreeRow::ApplyWillCopyCheckedState

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 514 · function

```
void SAdvancedCopyTreeRow::ApplyWillCopyCheckedState(const ECheckBoxState NewCheckState)
```

AST · строки 514–530

```
516 Объявляет — TSharedPtr<FAdvancedCopyReportNode> ItemPtr = Item.Pin();
517 Если (ItemPtr.IsValid())
519   Объявляет — const bool bWillCopy = NewCheckState == ECheckBoxState::Checked ? true : false;
520   Вызывает ItemPtr->SetWillCopy(bWillCopy)
522   Объявляет — const bool bRecursive = FSlateApplication::Get().GetModifierKeys().IsShiftDown() ? true : false;
523   Если (bRecursive)
525     Вызывает ItemPtr->ForAllDescendants([bWillCopy](const TSharedPtr<FAdvancedCopyReportNode>& Node) { Node->SetWillCopy(bWillCopy); })
```

<a id="sym-934536"></a>

## SAdvancedCopyTreeRow::ApplyWillCopyCheckedState::__anonf45242650602

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 525 · function

```
SAdvancedCopyTreeRow::ApplyWillCopyCheckedState::__anonf45242650602(const TSharedPtr<FAdvancedCopyReportNode>& Node)
```

Лямбда AST · строки 525–527

```
525 Захват лямбды — [bWillCopy]
526 Вызывает Node->SetWillCopy(bWillCopy)
```

<a id="sym-934537"></a>

## SAdvancedCopyColumn::ConstructHeaderRowColumn

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 532 · function

```
SHeaderRow::FColumn::FArguments SAdvancedCopyColumn::ConstructHeaderRowColumn()
```

AST · строки 532–540

```
534 Возвращает SHeaderRow::Column(GetColumnID()) .FillWidth(2.f) [ SNew(STextBlock) .Text(FText::FromString(FName::NameToDisplayString(ColumnName.ToString(), false))) ]
```

<a id="sym-934538"></a>

## SAdvancedCopyColumn::ConstructRowWidget

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.cpp, строка 542 · function

```
const TSharedRef<SWidget> SAdvancedCopyColumn::ConstructRowWidget(TSharedPtr<struct FAdvancedCopyReportNode> TreeItem,const SAdvancedCopyTreeRow & Row)
```

AST · строки 542–576

```
544 Если (ColumnName == AssetColumnLabel)
546   Возвращает SNew(STextBlock) .Text(FText::FromString(FPaths::GetBaseFilename(TreeItem.Get()->Source)))
549 Иначе
549   Если (ColumnName == SourceColumnLabel)
551     Объявляет — FString Source;
552     Если (FPackageName::DoesPackageExist(TreeItem.Get()->Source))
554       Записывает в Source значение IAssetTools::Get().GetUserFacingLongPackageName(FName(TreeItem.Get()->Source))
556     Иначе
558       Записывает в Source значение IAssetTools::Get().GetUserFacingLongPackagePath(TreeItem.Get()->Source)
560     Возвращает SNew(STextBlock) .Text(FText::FromString(MoveTemp(Source)))
563   Иначе
563     Если (ColumnName == RelativeDestinationColumnLabel)
565       Объявляет — FString CroppedDestination = TreeItem.Get()->Destination;
566       Объявляет — const bool bDidRemovePrefix = CroppedDestination.RemoveFromStart(Row.GetReportDialog()->GetDestination());
567       Если (bDidRemovePrefix)
569         Записывает в CroppedDestination значение TEXT(".") + CroppedDestination
572       Возвращает SNew(STextBlock) .Text(FText::FromString(FPaths::GetPath(CroppedDestination)))
575 Возвращает SNullWidget::NullWidget
```

<a id="sym-934539"></a>

## SAdvancedCopyColumn::SAdvancedCopyColumn

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 25 · function

```
SAdvancedCopyColumn::SAdvancedCopyColumn(FName InColumnName)
```

Выполняет присваивание ColumnName из InColumnName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в ColumnName значение InColumnName
```

<a id="sym-934540"></a>

## SAdvancedCopyColumn::~SAdvancedCopyColumn

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 29 · prototype

```
SAdvancedCopyColumn::~SAdvancedCopyColumn()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-934541"></a>

## SAdvancedCopyColumn::GetColumnID

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 31 · function

```
FName SAdvancedCopyColumn::GetColumnID()
```

AST · строки 31–31

```
31 Возвращает ColumnName
```

<a id="sym-934542"></a>

## SAdvancedCopyColumn::ConstructHeaderRowColumn

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 33 · prototype

```
SHeaderRow::FColumn::FArguments SAdvancedCopyColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0935.md#sym-934537)

<a id="sym-934543"></a>

## SAdvancedCopyColumn::ConstructRowWidget

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 35 · prototype

```
const TSharedRef<SWidget> SAdvancedCopyColumn::ConstructRowWidget(TSharedPtr<struct FAdvancedCopyReportNode> TreeItem,const SAdvancedCopyTreeRow & Row)
```

[Разбор связанной реализации](symbols-0935.md#sym-934538)

<a id="sym-934544"></a>

## FAdvancedCopyReportNode::FAdvancedCopyReportNode

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 52 · prototype

```
FAdvancedCopyReportNode::FAdvancedCopyReportNode()
```

[Разбор связанной реализации](symbols-0935.md#sym-934507)

Комментарий исходника

```
Constructor
```

<a id="sym-934545"></a>

## FAdvancedCopyReportNode::FAdvancedCopyReportNode

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 53 · prototype

```
FAdvancedCopyReportNode::FAdvancedCopyReportNode(const FString & InSource,const FString & InDestination,TSharedPtr<TSet<FString>> InIncludedSet)
```

[Разбор связанной реализации](symbols-0935.md#sym-934508)

<a id="sym-934546"></a>

## FAdvancedCopyReportNode::AddPackage

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 56 · prototype

```
void FAdvancedCopyReportNode::AddPackage(const FString & Source,const FString & Destination,const FString & DependencyOf)
```

[Разбор связанной реализации](symbols-0935.md#sym-934509)

Комментарий исходника

```
Adds the path to the tree relative to this node, creating nodes as needed.
```

<a id="sym-934547"></a>

## FAdvancedCopyReportNode::ExpandChildrenRecursively

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 59 · prototype

```
void FAdvancedCopyReportNode::ExpandChildrenRecursively(const TSharedRef<SAdvancedCopyReportTree> & TreeView)
```

[Разбор связанной реализации](symbols-0935.md#sym-934510)

Комментарий исходника

```
Expands this node and all its children
```

<a id="sym-934548"></a>

## FAdvancedCopyReportNode::ForAllDescendants

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 62 · prototype

```
void FAdvancedCopyReportNode::ForAllDescendants(TFunctionRef<void (const TSharedPtr<FAdvancedCopyReportNode> &)> RecursiveAction)
```

[Разбор связанной реализации](symbols-0935.md#sym-934512)

Комментарий исходника

```
Perform recursive action on all descendants.
```

<a id="sym-934549"></a>

## FAdvancedCopyReportNode::GetWillCopy

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 64 · prototype

```
bool FAdvancedCopyReportNode::GetWillCopy() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934513)

<a id="sym-934550"></a>

## FAdvancedCopyReportNode::SetWillCopy

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 65 · prototype

```
void FAdvancedCopyReportNode::SetWillCopy(bool bCopy)
```

[Разбор связанной реализации](symbols-0935.md#sym-934514)

<a id="sym-934551"></a>

## FAdvancedCopyReportNode::AddPackage_Recursive

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 68 · prototype

```
bool FAdvancedCopyReportNode::AddPackage_Recursive(const FString & Source,const FString & Destination,const FString & DependencyOf)
```

[Разбор связанной реализации](symbols-0935.md#sym-934515)

<a id="sym-934552"></a>

## SAdvancedCopyReportDialog::DECLARE_DELEGATE_TwoParams

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 75 · function

```
SAdvancedCopyReportDialog::DECLARE_DELEGATE_TwoParams(FOnReportConfirmed,const FAdvancedCopyParams &,const FCopyDestinationMap &)
```

Границы Ctags · строки 75–77

```
77 Пустое тело функции.
```

<a id="sym-934553"></a>

## SAdvancedCopyReportDialog::SLATE_END_ARGS

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 79 · prototype

```
SAdvancedCopyReportDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-934554"></a>

## SAdvancedCopyReportDialog::IsGeneratingDependencies

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 84 · prototype

```
ECheckBoxState SAdvancedCopyReportDialog::IsGeneratingDependencies() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934522)

<a id="sym-934555"></a>

## SAdvancedCopyReportDialog::ToggleGeneratingDependencies

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 86 · prototype

```
void SAdvancedCopyReportDialog::ToggleGeneratingDependencies(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0935.md#sym-934523)

<a id="sym-934556"></a>

## SAdvancedCopyReportDialog::OpenPackageReportDialog

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 89 · prototype

```
void SAdvancedCopyReportDialog::OpenPackageReportDialog(const FAdvancedCopyParams & InParams,const FString & Destination,const TArray<TMap<FString,FString>> & DestinationMap,const TArray<TMap<FName,FName>> & DependencyMap,const FOnReportConfirmed & InOnReportConfirmed)
```

Комментарий исходника

```
Opens the dialog in a new window
```

<a id="sym-934557"></a>

## SAdvancedCopyReportDialog::CloseDialog

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 92 · prototype

```
void SAdvancedCopyReportDialog::CloseDialog()
```

[Разбор связанной реализации](symbols-0935.md#sym-934525)

Комментарий исходника

```
Closes the dialog.
```

<a id="sym-934558"></a>

## SAdvancedCopyReportDialog::GetColumns

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 94 · function

```
TMap<FName,TSharedPtr<SAdvancedCopyColumn>> SAdvancedCopyReportDialog::GetColumns() const
```

AST · строки 94–94

```
94 Возвращает Columns
```

<a id="sym-934559"></a>

## SAdvancedCopyReportDialog::GetDestination

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 96 · function

```
const FString & SAdvancedCopyReportDialog::GetDestination() const
```

Границы Ctags · строки 96–96

```
96 Возвращает Destination
```

<a id="sym-934560"></a>

## SAdvancedCopyReportDialog::ConstructNodeTree

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 100 · prototype

```
void SAdvancedCopyReportDialog::ConstructNodeTree(const TArray<TMap<FString,FString>> & DestinationMap,const TArray<TMap<FName,FName>> & DependencyMap)
```

[Разбор связанной реализации](symbols-0935.md#sym-934528)

Комментарий исходника

```
Constructs the node tree given the list of package names
```

<a id="sym-934561"></a>

## SAdvancedCopyReportDialog::GenerateTreeRow

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 103 · prototype

```
TSharedRef<ITableRow> SAdvancedCopyReportDialog::GenerateTreeRow(TSharedPtr<FAdvancedCopyReportNode> TreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0935.md#sym-934526)

Комментарий исходника

```
Handler to generate a row in the report tree
```

<a id="sym-934562"></a>

## SAdvancedCopyReportDialog::GetChildrenForTree

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 106 · prototype

```
void SAdvancedCopyReportDialog::GetChildrenForTree(TSharedPtr<FAdvancedCopyReportNode> TreeItem,TArray<TSharedPtr<FAdvancedCopyReportNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-0935.md#sym-934527)

Комментарий исходника

```
Gets the children for the specified tree item
```

<a id="sym-934563"></a>

## SAdvancedCopyReportDialog::SetItemExpansionRecursive

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 108 · prototype

```
void SAdvancedCopyReportDialog::SetItemExpansionRecursive(TSharedPtr<FAdvancedCopyReportNode> TreeItem,bool bInExpansionState)
```

[Разбор связанной реализации](symbols-0935.md#sym-934529)

<a id="sym-934564"></a>

## SAdvancedCopyReportDialog::OkClicked

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 111 · prototype

```
FReply SAdvancedCopyReportDialog::OkClicked()
```

[Разбор связанной реализации](symbols-0935.md#sym-934530)

Комментарий исходника

```
Handler for when "Ok" is clicked
```

<a id="sym-934565"></a>

## SAdvancedCopyReportDialog::CancelClicked

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 114 · prototype

```
FReply SAdvancedCopyReportDialog::CancelClicked()
```

[Разбор связанной реализации](symbols-0935.md#sym-934531)

Комментарий исходника

```
Handler for when "Cancel" is clicked
```

<a id="sym-934566"></a>

## SAdvancedCopyReportDialog::GetHeaderText

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 116 · prototype

```
FText SAdvancedCopyReportDialog::GetHeaderText(const FText InReportMessage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-934567"></a>

## SAdvancedCopyTreeRow::SLATE_BEGIN_ARGS

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 141 · function

```
SAdvancedCopyTreeRow::SLATE_BEGIN_ARGS(SAdvancedCopyTreeRow)
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-934568"></a>

## SAdvancedCopyTreeRow::SLATE_ARGUMENT

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 144 · prototype

```
SAdvancedCopyTreeRow::SLATE_ARGUMENT(TSharedPtr<struct FAdvancedCopyReportNode>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The list item for this row
```

<a id="sym-934569"></a>

## SAdvancedCopyTreeRow::GenerateWidgetForColumn

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 153 · prototype

```
TSharedRef<SWidget> SAdvancedCopyTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0935.md#sym-934533)

Комментарий исходника

```
Overridden from SMultiColumnTableRow.  Generates a widget for this column of the tree row.
```

<a id="sym-934570"></a>

## SAdvancedCopyTreeRow::GetReportDialog

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 155 · function

```
TSharedPtr<SAdvancedCopyReportDialog> SAdvancedCopyTreeRow::GetReportDialog() const
```

AST · строки 155–158

```
157 Возвращает ReportDialogWeak.IsValid() ? ReportDialogWeak.Pin() : nullptr
```

<a id="sym-934571"></a>

## SAdvancedCopyTreeRow::GetWillCopyCheckedState

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 161 · prototype

```
ECheckBoxState SAdvancedCopyTreeRow::GetWillCopyCheckedState() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934534)

<a id="sym-934572"></a>

## SAdvancedCopyTreeRow::ApplyWillCopyCheckedState

Source/Developer/AssetTools/Private/SAdvancedCopyReportDialog.h, строка 162 · prototype

```
void SAdvancedCopyTreeRow::ApplyWillCopyCheckedState(const ECheckBoxState NewCheckState)
```

[Разбор связанной реализации](symbols-0935.md#sym-934535)

<a id="sym-934573"></a>

## SDiscoveringAssetsDialog::~SDiscoveringAssetsDialog

Source/Developer/AssetTools/Private/SDiscoveringAssetsDialog.cpp, строка 21 · function

```
SDiscoveringAssetsDialog::~SDiscoveringAssetsDialog()
```

AST · строки 21–31

```
23 Если ( FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry")) )
25   Объявляет — IAssetRegistry* AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry").TryGet();
26   Если (AssetRegistry)
28     Вызывает AssetRegistry->OnFilesLoaded().RemoveAll(this)
```

<a id="sym-934574"></a>

## SDiscoveringAssetsDialog::Construct

Source/Developer/AssetTools/Private/SDiscoveringAssetsDialog.cpp, строка 34 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDiscoveringAssetsDialog::Construct(const FArguments & InArgs)
```

AST · строки 34–95

```
36 Записывает в OnAssetsDiscovered значение InArgs._OnAssetsDiscovered
38 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
40 Операция — ChildSlot [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) .Padding(FMargin(4, 8, 4, 4)) [ SNew(SVerticalBox) // "Discovering Assets" UI +SVerticalBox::Slot() .Padding(16, 0) .FillHeight(1.f) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 8) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("DiscoveringAssets", "Please wait while assets are being discovered.")) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ EditorWidgetsModule.CreateAssetDiscoveryIndicator(EAssetDiscoveryIndicatorScaleMode::Scale_None, FMargin(0), false) ] ] // Cancel button +SVerticalBox::Slot() .AutoHeight() .Padding(0, 4) .HAlign(HAlign_Right) [ SNew(SButton) .OnClicked(this, &SDiscoveringAssetsDialog::CancelClicked) .Text(LOCTEXT("CancelButton", "Cancel")) ] ] ]
86 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
87 Если ( AssetRegistryModule.Get().IsLoadingAssets() )
89   Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddSP(this, &SDiscoveringAssetsDialog::AssetRegistryLoadComplete)
91 Иначе
93   Вызывает OnAssetsDiscovered.ExecuteIfBound()
```

<a id="sym-934575"></a>

## SDiscoveringAssetsDialog::OpenDiscoveringAssetsDialog

Source/Developer/AssetTools/Private/SDiscoveringAssetsDialog.cpp, строка 98 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDiscoveringAssetsDialog::OpenDiscoveringAssetsDialog(const FOnAssetsDiscovered & InOnAssetsDiscovered)
```

AST · строки 98–120

```
100 Объявляет — TSharedRef<SWindow> RenameWindow = SNew(SWindow) .Title(LOCTEXT("DiscoveringAssetsDialog", "Discovering Assets...")) .SizingRule( ESizingRule::Autosized ) .SupportsMaximize(false) .SupportsMinimize(false) [ SNew(SDiscoveringAssetsDialog) .OnAssetsDiscovered(InOnAssetsDiscovered) ];
110 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
112 Если ( MainFrameModule.GetParentWindow().IsValid() )
114   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(RenameWindow, MainFrameModule.GetParentWindow().ToSharedRef())
116 Иначе
118   Вызывает FSlateApplication::Get().AddWindow(RenameWindow)
```

<a id="sym-934576"></a>

## SDiscoveringAssetsDialog::CancelClicked

Source/Developer/AssetTools/Private/SDiscoveringAssetsDialog.cpp, строка 122 · function

```
FReply SDiscoveringAssetsDialog::CancelClicked()
```

AST · строки 122–127

```
124 Вызывает CloseDialog()
126 Возвращает FReply::Handled()
```

<a id="sym-934577"></a>

## SDiscoveringAssetsDialog::AssetRegistryLoadComplete

Source/Developer/AssetTools/Private/SDiscoveringAssetsDialog.cpp, строка 129 · function

```
void SDiscoveringAssetsDialog::AssetRegistryLoadComplete()
```

AST · строки 129–134

```
131 Вызывает OnAssetsDiscovered.ExecuteIfBound()
133 Вызывает CloseDialog()
```

<a id="sym-934578"></a>

## SDiscoveringAssetsDialog::CloseDialog

Source/Developer/AssetTools/Private/SDiscoveringAssetsDialog.cpp, строка 136 · function

```
void SDiscoveringAssetsDialog::CloseDialog()
```

AST · строки 136–144

```
138 Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(AsShared());
140 Если ( Window.IsValid() )
142   Вызывает Window->RequestDestroyWindow()
```

<a id="sym-934579"></a>

## SDiscoveringAssetsDialog::SLATE_BEGIN_ARGS

Source/Developer/AssetTools/Private/SDiscoveringAssetsDialog.h, строка 15 · function

```
FOnAssetsDiscovered SDiscoveringAssetsDialog::SLATE_BEGIN_ARGS(SDiscoveringAssetsDialog)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-934580"></a>

## SDiscoveringAssetsDialog::SLATE_EVENT

Source/Developer/AssetTools/Private/SDiscoveringAssetsDialog.h, строка 17 · prototype

```
SDiscoveringAssetsDialog::SLATE_EVENT(FOnAssetsDiscovered,OnAssetsDiscovered)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-934581"></a>

## SDiscoveringAssetsDialog::Construct

Source/Developer/AssetTools/Private/SDiscoveringAssetsDialog.h, строка 25 · prototype

```
void SDiscoveringAssetsDialog::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-934582"></a>

## SDiscoveringAssetsDialog::OpenDiscoveringAssetsDialog

Source/Developer/AssetTools/Private/SDiscoveringAssetsDialog.h, строка 28 · prototype

```
void SDiscoveringAssetsDialog::OpenDiscoveringAssetsDialog(const FOnAssetsDiscovered & InOnAssetsDiscovered)
```

Комментарий исходника

```
Opens the dialog in a new window
```

<a id="sym-934583"></a>

## SDiscoveringAssetsDialog::CancelClicked

Source/Developer/AssetTools/Private/SDiscoveringAssetsDialog.h, строка 32 · prototype

```
FReply SDiscoveringAssetsDialog::CancelClicked()
```

[Разбор связанной реализации](symbols-0935.md#sym-934576)

Комментарий исходника

```
Handler for when "Cancel" is clicked
```

<a id="sym-934584"></a>

## SDiscoveringAssetsDialog::AssetRegistryLoadComplete

Source/Developer/AssetTools/Private/SDiscoveringAssetsDialog.h, строка 35 · prototype

```
void SDiscoveringAssetsDialog::AssetRegistryLoadComplete()
```

[Разбор связанной реализации](symbols-0935.md#sym-934577)

Комментарий исходника

```
Called when the asset registry initial load has completed
```

<a id="sym-934585"></a>

## SDiscoveringAssetsDialog::CloseDialog

Source/Developer/AssetTools/Private/SDiscoveringAssetsDialog.h, строка 38 · prototype

```
void SDiscoveringAssetsDialog::CloseDialog()
```

[Разбор связанной реализации](symbols-0935.md#sym-934578)

Комментарий исходника

```
Closes the dialog.
```

<a id="sym-934586"></a>

## SFileListReportDialog::Construct

Source/Developer/AssetTools/Private/SFileListReportDialog.cpp, строка 18 · function

```
void SFileListReportDialog::Construct(const FArguments & InArgs)
```

AST · строки 18–66

```
20 Перебор — for (const FText& File : InArgs._Files)
22   Вызывает Files.Add(MakeShareable(new FText(File)))
25 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Docking.Tab.ContentAreaBrush")) .Padding(FMargin(4, 8, 4, 4)) [ SNew(SVerticalBox) // Title text + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock).Text(InArgs._Header) .AutoWrapText(true) ] // Files To Sync list + SVerticalBox::Slot() .Padding(0, 8) .FillHeight(1.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SListView<TSharedRef<FText>>) .ListItemsSource(&Files) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SFileListReportDialog::MakeListViewWidget) ] ] // Buttons + SVerticalBox::Slot() .AutoHeight() .Padding(0, 4) .HAlign(HAlign_Right) [ ConstructButtons(InArgs) ] ] ]
```

<a id="sym-934587"></a>

## SFileListReportDialog::OpenListDialog

Source/Developer/AssetTools/Private/SFileListReportDialog.cpp, строка 68 · function

```
void SFileListReportDialog::OpenListDialog(const FText & InTitle,const FText & InHeader,const TArray<FText> & InFiles,bool bOpenAsModal)
```

AST · строки 68–80

```
70 Если (FApp::IsUnattended() || GIsRunningUnattendedScript)
72   Завершает вызов без значения
75 Объявляет — TSharedRef<SFileListReportDialog> FileListReportDialogRef = SNew(SFileListReportDialog).Header(InHeader).Files(InFiles);
76 Записывает в FileListReportDialogRef->bOpenAsModal значение bOpenAsModal
77 Записывает в FileListReportDialogRef->bAllowTitleBarX значение true
78 Записывает в FileListReportDialogRef->Title значение InTitle
79 Вызывает CreateWindow(FileListReportDialogRef)
```

<a id="sym-934588"></a>

## SFileListReportDialog::MakeListViewWidget

Source/Developer/AssetTools/Private/SFileListReportDialog.cpp, строка 82 · function

```
TSharedRef<ITableRow> SFileListReportDialog::MakeListViewWidget(TSharedRef<FText> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 82–89

```
84 Возвращает SNew(STableRow< TSharedRef<FText> >, OwnerTable) [ SNew(STextBlock).Text(Item.Get()) ]
```

<a id="sym-934589"></a>

## SFileListReportDialog::ConstructButtons

Source/Developer/AssetTools/Private/SFileListReportDialog.cpp, строка 91 · function

```
TSharedRef<SHorizontalBox> SFileListReportDialog::ConstructButtons(const FArguments & InArgs)
```

AST · строки 91–102

```
93 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SButton) .OnClicked(this, &SFileListReportDialog::CloseWindow) .Text(LOCTEXT("WindowCloseButton", "Close")) ]
```

<a id="sym-934590"></a>

## SFileListReportDialog::OnKeyDown

Source/Developer/AssetTools/Private/SFileListReportDialog.cpp, строка 104 · function

```
FReply SFileListReportDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 104–113

```
106 Если (InKeyEvent.GetKey() == EKeys::Enter || InKeyEvent.GetKey() == EKeys::Escape)
108   Вызывает CloseWindow()
109   Возвращает FReply::Handled()
112 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-934591"></a>

## SFileListReportDialog::SupportsKeyboardFocus

Source/Developer/AssetTools/Private/SFileListReportDialog.cpp, строка 115 · function

```
bool SFileListReportDialog::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–118

```
117 Возвращает true
```

<a id="sym-934592"></a>

## SFileListReportDialog::CreateWindow

Source/Developer/AssetTools/Private/SFileListReportDialog.cpp, строка 120 · function

```
void SFileListReportDialog::CreateWindow(TSharedRef<SFileListReportDialog> InFileListReportDialogRef)
```

AST · строки 120–163

```
122 Объявляет — TSharedRef<SWindow> FileListReportWindow = SNew(SWindow) .Title(InFileListReportDialogRef->Title) .ClientSize(FVector2D(800, 400)) .SupportsMaximize(false) .SupportsMinimize(false) .HasCloseButton(InFileListReportDialogRef->bAllowTitleBarX) [ InFileListReportDialogRef ];
132 Вызывает FileListReportWindow->GetOnWindowActivatedEvent().AddLambda([InFileListReportDialogRef]() { FSlateApplication::Get().SetKeyboardFocus(InFileListReportDialogRef); })
137 Вызывает FileListReportWindow->SetOnWindowClosed(FOnWindowClosed::CreateRaw(&InFileListReportDialogRef.Get(), &SFileListReportDialog::OnWindowClosed))
139 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
141 Если (MainFrameModule.GetParentWindow().IsValid())
143   Если (InFileListReportDialogRef->bOpenAsModal)
145     Вызывает FSlateApplication::Get().AddModalWindow(FileListReportWindow, MainFrameModule.GetParentWindow().ToSharedRef())
147   Иначе
149     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(FileListReportWindow, MainFrameModule.GetParentWindow().ToSharedRef())
152 Иначе
154   Если (InFileListReportDialogRef->bOpenAsModal)
156     Вызывает FSlateApplication::Get().AddModalWindow(FileListReportWindow, nullptr)
158   Иначе
160     Вызывает FSlateApplication::Get().AddWindow(FileListReportWindow)
161   Операция — ;
```

<a id="sym-934593"></a>

## SFileListReportDialog::CreateWindow::__anon44755fd00102

Source/Developer/AssetTools/Private/SFileListReportDialog.cpp, строка 133 · function

```
SFileListReportDialog::CreateWindow::__anon44755fd00102()
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [InFileListReportDialogRef]
134 Вызывает FSlateApplication::Get().SetKeyboardFocus(InFileListReportDialogRef)
```

<a id="sym-934594"></a>

## SFileListReportDialog::CloseWindow

Source/Developer/AssetTools/Private/SFileListReportDialog.cpp, строка 165 · function

```
FReply SFileListReportDialog::CloseWindow()
```

AST · строки 165–177

```
167 Записывает в bClosingWithoutTitleBarX значение true
169 Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(AsShared());
171 Если (Window.IsValid())
173   Вызывает Window->RequestDestroyWindow()
176 Возвращает FReply::Handled()
```

<a id="sym-934595"></a>

## SFileListReportDialog::OnWindowClosed

Source/Developer/AssetTools/Private/SFileListReportDialog.cpp, строка 179 · function

```
void SFileListReportDialog::OnWindowClosed(const TSharedRef<SWindow> & Window)
```

AST · строки 179–185

```
181 Если (!bClosingWithoutTitleBarX)
183   Вызывает OnClosedWithTitleBarX(Window)
```

<a id="sym-934596"></a>

## SFileListReportDialog::SetModal

Source/Developer/AssetTools/Private/SFileListReportDialog.cpp, строка 187 · function

```
void SFileListReportDialog::SetModal(bool bInIsModal)
```

Выполняет присваивание bOpenAsModal из bInIsModal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 187–190

```
189 Записывает в bOpenAsModal значение bInIsModal
```

<a id="sym-934597"></a>

## SFileListReportDialog::SetAllowTitleBarX

Source/Developer/AssetTools/Private/SFileListReportDialog.cpp, строка 192 · function

```
void SFileListReportDialog::SetAllowTitleBarX(bool bInAllowTitleBarX)
```

Выполняет присваивание bAllowTitleBarX из bInAllowTitleBarX. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–195

```
194 Записывает в bAllowTitleBarX значение bInAllowTitleBarX
```

<a id="sym-934598"></a>

## SFileListReportDialog::SLATE_BEGIN_ARGS

Source/Developer/AssetTools/Private/SFileListReportDialog.h, строка 15 · function

```
SFileListReportDialog::SLATE_BEGIN_ARGS(SFileListReportDialog)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-934599"></a>

## SFileListReportDialog::SLATE_ARGUMENT

Source/Developer/AssetTools/Private/SFileListReportDialog.h, строка 17 · prototype

```
SFileListReportDialog::SLATE_ARGUMENT(FText,Header)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-934600"></a>

## SFileListReportDialog::OpenListDialog

Source/Developer/AssetTools/Private/SFileListReportDialog.h, строка 24 · prototype

```
void SFileListReportDialog::OpenListDialog(const FText & InTitle,const FText & InHeader,const TArray<FText> & InFiles,bool bOpenAsModal=false)
```

[Разбор связанной реализации](symbols-0935.md#sym-934587)

<a id="sym-934601"></a>

## SFileListReportDialog::MakeListViewWidget

Source/Developer/AssetTools/Private/SFileListReportDialog.h, строка 27 · prototype

```
TSharedRef<ITableRow> SFileListReportDialog::MakeListViewWidget(TSharedRef<FText> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0935.md#sym-934588)

<a id="sym-934602"></a>

## SFileListReportDialog::ConstructButtons

Source/Developer/AssetTools/Private/SFileListReportDialog.h, строка 28 · prototype

```
TSharedRef<SHorizontalBox> SFileListReportDialog::ConstructButtons(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0935.md#sym-934589)

<a id="sym-934603"></a>

## SFileListReportDialog::OnKeyDown

Source/Developer/AssetTools/Private/SFileListReportDialog.h, строка 30 · prototype

```
FReply SFileListReportDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0935.md#sym-934590)

<a id="sym-934604"></a>

## SFileListReportDialog::SupportsKeyboardFocus

Source/Developer/AssetTools/Private/SFileListReportDialog.h, строка 31 · prototype

```
bool SFileListReportDialog::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934591)

<a id="sym-934605"></a>

## SFileListReportDialog::CreateWindow

Source/Developer/AssetTools/Private/SFileListReportDialog.h, строка 33 · prototype

```
void SFileListReportDialog::CreateWindow(TSharedRef<SFileListReportDialog> InFileListReportDialogRef)
```

[Разбор связанной реализации](symbols-0935.md#sym-934592)

<a id="sym-934606"></a>

## SFileListReportDialog::CloseWindow

Source/Developer/AssetTools/Private/SFileListReportDialog.h, строка 35 · prototype

```
FReply SFileListReportDialog::CloseWindow()
```

[Разбор связанной реализации](symbols-0935.md#sym-934594)

<a id="sym-934607"></a>

## SFileListReportDialog::OnWindowClosed

Source/Developer/AssetTools/Private/SFileListReportDialog.h, строка 36 · prototype

```
void SFileListReportDialog::OnWindowClosed(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-0935.md#sym-934595)

<a id="sym-934608"></a>

## SFileListReportDialog::OnClosedWithTitleBarX

Source/Developer/AssetTools/Private/SFileListReportDialog.h, строка 37 · function

```
void SFileListReportDialog::OnClosedWithTitleBarX(const TSharedRef<SWindow> & Window)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-934609"></a>

## SFileListReportDialog::SetModal

Source/Developer/AssetTools/Private/SFileListReportDialog.h, строка 39 · prototype

```
void SFileListReportDialog::SetModal(bool bIsModal)
```

[Разбор связанной реализации](symbols-0935.md#sym-934596)

<a id="sym-934610"></a>

## SFileListReportDialog::SetAllowTitleBarX

Source/Developer/AssetTools/Private/SFileListReportDialog.h, строка 40 · prototype

```
void SFileListReportDialog::SetAllowTitleBarX(bool bInAllowTitleBarX)
```

[Разбор связанной реализации](symbols-0935.md#sym-934597)

<a id="sym-934611"></a>

## FPackageReportNode::FPackageReportNode

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 21 · function

```
FPackageReportNode::FPackageReportNode()
```

AST · строки 21–25

```
22 Инициализирует — : CheckedState(ECheckBoxState::Undetermined) , bShouldMigratePackage(nullptr) , Parent(nullptr)
25 Пустое тело функции.
```

<a id="sym-934612"></a>

## FPackageReportNode::FPackageReportNode

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 27 · function

```
FPackageReportNode::FPackageReportNode(FString && InNodeName,FText && InNodeText,FText && InToolTipText,bool * bInShouldMigratePackage,FPackageReportNode & Parent)
```

AST · строки 27–35

```
28 Инициализирует — : NodeName(MoveTemp(InNodeName)) , NodeText(MoveTemp(InNodeText)) , ToolTipText(MoveTemp(InToolTipText)) , CheckedState(bInShouldMigratePackage != nullptr ? (*bInShouldMigratePackage ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) : ECheckBoxState::Undetermined) , bShouldMigratePackage(bInShouldMigratePackage) , Parent(&Parent)
34 Пустое тело функции.
```

<a id="sym-934613"></a>

## FPackageReportNode::AddPackage

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 37 · function

```
void FPackageReportNode::AddPackage(const FString & PackageName,bool * bInShouldMigratePackage)
```

AST · строки 37–100

```
39 Объявляет — TArray<FString> PathElements;
40 Вызывает PackageName.ParseIntoArray(PathElements, TEXT("/"), /*InCullEmpty=*/true)
42 Если (PathElements.Num() < 2)
44   Завершает вызов без значения
47 Объявляет — const IAssetTools& AssetTools = IAssetTools::Get();
49 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PathElements[0]);
50 Объявляет — bool bFirstElementIsMountPoint = true;
51 Если (Plugin.IsValid() && !Plugin->GetVersePath().IsEmpty() && AssetTools.ShowingContentVersePath())
53   Объявляет — TArray<FString> VersePathElements;
54   Вызывает Plugin->GetVersePath().ParseIntoArray(VersePathElements, TEXT("/"), /*InCullEmpty=*/true)
56   Если (ensure(!VersePathElements.IsEmpty()))
58     Записывает в bFirstElementIsMountPoint значение false
61     Вызывает PathElements.RemoveAt(0)
62     Вызывает PathElements.Insert(VersePathElements, 0)
66 Объявляет — FPackageReportNode* ChildParent = this;
67 Цикл — for (int32 Index = 0; Index < PathElements.Num(); ++Index)
69   Объявляет — TSharedPtr<FPackageReportNode>* Child = ChildParent->Children.FindByPredicate([&PathElements, Index](const TSharedPtr<FPackageReportNode>& Child) { return Child->NodeName == PathElements[Index]; });
73   Если (Child == nullptr)
75     Объявляет — FString ChildNodeName = MoveTemp(PathElements[Index]);
77     Объявляет — FText ChildNodeText;
78     Объявляет — FText ChildToolTipText;
79     Объявляет — bool* bChildShouldMigratePackage = nullptr;
80     Если (bFirstElementIsMountPoint && Index == 0 && Plugin.IsValid())
82       Записывает в ChildNodeText значение FText::FromString(Plugin->GetFriendlyName())
83       Записывает в ChildToolTipText значение FText::FromString(ChildNodeName)
85     Иначе
87       Записывает в ChildNodeText значение FText::FromString(ChildNodeName)
89       Если (Index + 1 == PathElements.Num())
91         Записывает в ChildToolTipText значение FText::FromString(AssetTools.GetUserFacingLongPackageName(FName(PackageName)))
92         Записывает в bChildShouldMigratePackage значение bInShouldMigratePackage
96     Записывает в Child значение &ChildParent->Children.Add_GetRef(MakeShared<FPackageReportNode>(MoveTemp(ChildNodeName), MoveTemp(ChildNodeText), MoveTemp(ChildToolTipText), bChildShouldMigratePackage, *ChildParent))
98   Записывает в ChildParent значение Child->Get()
```

<a id="sym-934614"></a>

## FPackageReportNode::AddPackage::__anon3bcf58c00102

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 70 · function

```
FPackageReportNode::AddPackage::__anon3bcf58c00102(const TSharedPtr<FPackageReportNode>& Child)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [&PathElements, Index]
71 Возвращает Child->NodeName == PathElements[Index]
```

<a id="sym-934615"></a>

## FPackageReportNode::ExpandChildrenRecursively

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 102 · function

```
void FPackageReportNode::ExpandChildrenRecursively(const TSharedRef<PackageReportTree> & Treeview)
```

AST · строки 102–109

```
104 Цикл — for ( auto ChildIt = Children.CreateConstIterator(); ChildIt; ++ChildIt )
106   Вызывает Treeview->SetItemExpansion(*ChildIt, (*ChildIt)->CheckedState != ECheckBoxState::Unchecked)
107   Вызывает (*ChildIt)->ExpandChildrenRecursively(Treeview)
```

<a id="sym-934616"></a>

## FPackageReportNode::Finalize

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 111 · function

```
void FPackageReportNode::Finalize()
```

AST · строки 111–124

```
113 Перебор — for (const TSharedPtr<FPackageReportNode>& Child : Children)
115   Вызывает Child->Finalize()
118 Вызывает Children.Sort([](const TSharedPtr<FPackageReportNode>& A, const TSharedPtr<FPackageReportNode>& B) { return A->NodeText.CompareTo(B->NodeText) < 0; })
123 Вызывает UpdateCheckedStateFromChildren()
```

<a id="sym-934617"></a>

## FPackageReportNode::Finalize::__anon3bcf58c00202

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 119 · function

```
FPackageReportNode::Finalize::__anon3bcf58c00202(const TSharedPtr<FPackageReportNode>& A, const TSharedPtr<FPackageReportNode>& B)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — []
120 Возвращает A->NodeText.CompareTo(B->NodeText) < 0
```

<a id="sym-934618"></a>

## FPackageReportNode::UpdateCheckedStateFromChildren

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 126 · function

```
void FPackageReportNode::UpdateCheckedStateFromChildren()
```

AST · строки 126–157

```
128 Если (bShouldMigratePackage == nullptr)
130   Объявляет — int32 NumChecked = 0;
131   Перебор — for (const TSharedPtr<FPackageReportNode>& Child : Children)
133     Выбор ветви — switch (Child->CheckedState)
135       Ветка ECheckBoxState::Checked
136         Операция — ++NumChecked
137         Выходит из ближайшего цикла или switch — break;
138       Ветка ECheckBoxState::Undetermined
139         Записывает в CheckedState значение ECheckBoxState::Undetermined
140         Завершает вызов без значения
144   Если (NumChecked == Children.Num())
146     Записывает в CheckedState значение ECheckBoxState::Checked
148   Иначе
148     Если (NumChecked == 0)
150       Записывает в CheckedState значение ECheckBoxState::Unchecked
152     Иначе
154       Записывает в CheckedState значение ECheckBoxState::Undetermined
```

<a id="sym-934619"></a>

## SPackageReportDialog::Construct

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 160 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SPackageReportDialog::Construct(const FArguments & InArgs,const FText & InReportMessage,TArray<ReportPackageData> & InPackageNames,const FOnReportConfirmed & InOnReportConfirmed)
```

AST · строки 160–236

```
162 Записывает в OnReportConfirmed значение InOnReportConfirmed
163 Записывает в FolderOpenBrush значение FAppStyle::GetBrush("ContentBrowser.AssetTreeFolderOpen")
164 Записывает в FolderClosedBrush значение FAppStyle::GetBrush("ContentBrowser.AssetTreeFolderClosed")
165 Записывает в PackageBrush значение FAppStyle::GetBrush("ContentBrowser.ColumnViewAssetIcon")
167 Вызывает ConstructNodeTree(InPackageNames)
169 Операция — ChildSlot [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Docking.Tab.ContentAreaBrush") ) .Padding(FMargin(4, 8, 4, 4)) [ SNew(SVerticalBox) // Report Message +SVerticalBox::Slot() .AutoHeight() .Padding(0, 4) [ SNew(STextBlock) .Text(InReportMessage) .TextStyle( FAppStyle::Get(), "PackageMigration.DialogTitle" ) ] // Tree of packages in the report +SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) [ SAssignNew( ReportTreeView, PackageReportTree ) .TreeItemsSource(&PackageReportRootNode.Children) .SelectionMode(ESelectionMode::Single) .OnGenerateRow( this, &SPackageReportDialog::GenerateTreeRow ) .OnGetChildren( this, &SPackageReportDialog::GetChildrenForTree ) ] ] // Ok/Cancel buttons +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(0,4,0,0) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding( FAppStyle::GetMargin("StandardDialog.ContentPadding") ) .OnClicked(this, &SPackageReportDialog::OkClicked) .Text(LOCTEXT("OkButton", "OK")) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding( FAppStyle::GetMargin("StandardDialog.ContentPadding") ) .OnClicked(this, &SPackageReportDialog::CancelClicked) .Text(LOCTEXT("CancelButton", "Cancel")) ] ] ] ]
232 Если ( ensure(ReportTreeView.IsValid()) )
234   Вызывает PackageReportRootNode.ExpandChildrenRecursively(ReportTreeView.ToSharedRef())
```

<a id="sym-934620"></a>

## SPackageReportDialog::OpenPackageReportDialog

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 239 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SPackageReportDialog::OpenPackageReportDialog(const FText & ReportMessage,TArray<ReportPackageData> & PackageNames,const FOnReportConfirmed & InOnReportConfirmed)
```

AST · строки 239–259

```
241 Объявляет — TSharedRef<SWindow> ReportWindow = SNew(SWindow) .Title(LOCTEXT("ReportWindowTitle", "Asset Report")) .ClientSize( FVector2D(600, 500) ) .SupportsMaximize(false) .SupportsMinimize(false) [ SNew(SPackageReportDialog, ReportMessage, PackageNames, InOnReportConfirmed) ];
250 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
251 Если ( MainFrameModule.GetParentWindow().IsValid() )
253   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(ReportWindow, MainFrameModule.GetParentWindow().ToSharedRef())
255 Иначе
257   Вызывает FSlateApplication::Get().AddWindow(ReportWindow)
```

<a id="sym-934621"></a>

## SPackageReportDialog::CloseDialog

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 261 · function

```
void SPackageReportDialog::CloseDialog()
```

AST · строки 261–269

```
263 Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(AsShared());
265 Если ( Window.IsValid() )
267   Вызывает Window->RequestDestroyWindow()
```

<a id="sym-934622"></a>

## SPackageReportDialog::GenerateTreeRow

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 271 · function

```
TSharedRef<ITableRow> SPackageReportDialog::GenerateTreeRow(TSharedPtr<FPackageReportNode> TreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 271–301

```
273 Вызывает check(TreeItem.IsValid())
275 Возвращает SNew( STableRow< TSharedPtr<FPackageReportNode> >, OwnerTable ) [ // Icon SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .OnCheckStateChanged(this, &SPackageReportDialog::CheckBoxStateChanged, TreeItem, OwnerTable) .IsChecked(this, &SPackageReportDialog::GetEnabledCheckState, TreeItem) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage).Image(this, &SPackageReportDialog::GetNodeIcon, TreeItem) ] // Name +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(STextBlock) .Text(TreeItem->NodeText) .ToolTipText(TreeItem->ToolTipText) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-934623"></a>

## SPackageReportDialog::GetEnabledCheckState

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 303 · function

```
ECheckBoxState SPackageReportDialog::GetEnabledCheckState(TSharedPtr<FPackageReportNode> TreeItem) const
```

AST · строки 303–306

```
305 Возвращает TreeItem.Get()->CheckedState
```

<a id="sym-934624"></a>

## SPackageReportDialog::SetStateRecursive

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 308 · function

```
void SPackageReportDialog::SetStateRecursive(TSharedPtr<FPackageReportNode> TreeItem,bool bIsChecked)
```

AST · строки 308–333

```
310 Если (TreeItem.Get() == nullptr)
312   Завершает вызов без значения
315 Записывает в TreeItem.Get()->CheckedState значение bIsChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
317 Если (TreeItem.Get()->bShouldMigratePackage)
319   Записывает в *(TreeItem.Get()->bShouldMigratePackage) значение bIsChecked
322 Объявляет — TArray< TSharedPtr<FPackageReportNode> > Children;
323 Вызывает GetChildrenForTree(TreeItem, Children)
324 Цикл — for (int i = 0; i < Children.Num(); i++)
326   Если (Children[i].Get() == nullptr)
328     Переходит к следующей итерации — continue;
331   Вызывает SetStateRecursive(Children[i], bIsChecked)
```

<a id="sym-934625"></a>

## SPackageReportDialog::CheckBoxStateChanged

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 335 · function

```
void SPackageReportDialog::CheckBoxStateChanged(ECheckBoxState InCheckBoxState,TSharedPtr<FPackageReportNode> TreeItem,TSharedRef<STableViewBase> OwnerTable)
```

AST · строки 335–347

```
337 Вызывает SetStateRecursive(TreeItem, InCheckBoxState == ECheckBoxState::Checked)
339 Объявляет — FPackageReportNode* CurrentParent = TreeItem->Parent;
340 Цикл с условием — while (CurrentParent != nullptr)
342   Вызывает CurrentParent->UpdateCheckedStateFromChildren()
343   Записывает в CurrentParent значение CurrentParent->Parent
346 Вызывает OwnerTable.Get().RebuildList()
```

<a id="sym-934626"></a>

## SPackageReportDialog::GetChildrenForTree

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 349 · function

```
void SPackageReportDialog::GetChildrenForTree(TSharedPtr<FPackageReportNode> TreeItem,TArray<TSharedPtr<FPackageReportNode>> & OutChildren)
```

Выполняет присваивание OutChildren из TreeItem->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 349–352

```
351 Записывает в OutChildren значение TreeItem->Children
```

<a id="sym-934627"></a>

## SPackageReportDialog::ConstructNodeTree

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 354 · function

```
void SPackageReportDialog::ConstructNodeTree(TArray<ReportPackageData> & PackageNames)
```

AST · строки 354–361

```
356 Перебор — for (ReportPackageData& Package : PackageNames)
358   Вызывает PackageReportRootNode.AddPackage(Package.Name, &Package.bShouldMigratePackage)
360 Вызывает PackageReportRootNode.Finalize()
```

<a id="sym-934628"></a>

## SPackageReportDialog::GetNodeIcon

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 363 · function

```
const FSlateBrush * SPackageReportDialog::GetNodeIcon(TSharedPtr<FPackageReportNode> ReportNode) const
```

AST · строки 363–377

```
365 Если ( ReportNode->bShouldMigratePackage != nullptr )
367   Возвращает PackageBrush
369 Иначе
369   Если ( ReportTreeView->IsItemExpanded(ReportNode) )
371     Возвращает FolderOpenBrush
373   Иначе
375     Возвращает FolderClosedBrush
```

<a id="sym-934629"></a>

## SPackageReportDialog::OkClicked

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 379 · function

```
FReply SPackageReportDialog::OkClicked()
```

AST · строки 379–385

```
381 Вызывает CloseDialog()
382 Вызывает OnReportConfirmed.ExecuteIfBound()
384 Возвращает FReply::Handled()
```

<a id="sym-934630"></a>

## SPackageReportDialog::CancelClicked

Source/Developer/AssetTools/Private/SPackageReportDialog.cpp, строка 387 · function

```
FReply SPackageReportDialog::CancelClicked()
```

AST · строки 387–392

```
389 Вызывает CloseDialog()
391 Возвращает FReply::Handled()
```

<a id="sym-934631"></a>

## FPackageReportNode::FPackageReportNode

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 43 · prototype

```
FPackageReportNode::FPackageReportNode()
```

[Разбор связанной реализации](symbols-0935.md#sym-934611)

Комментарий исходника

```
Constructor
```

<a id="sym-934632"></a>

## FPackageReportNode::FPackageReportNode

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 44 · prototype

```
FPackageReportNode::FPackageReportNode(FString && InNodeName,FText && InNodeText,FText && InToolTipText,bool * bInShouldMigratePackage,FPackageReportNode & Parent)
```

[Разбор связанной реализации](symbols-0935.md#sym-934612)

<a id="sym-934633"></a>

## FPackageReportNode::AddPackage

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 47 · prototype

```
void FPackageReportNode::AddPackage(const FString & PackageName,bool * bInIsPackageIncluded)
```

[Разбор связанной реализации](symbols-0935.md#sym-934613)

Комментарий исходника

```
Adds the path to the tree relative to this node, creating nodes as needed.
```

<a id="sym-934634"></a>

## FPackageReportNode::ExpandChildrenRecursively

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 50 · prototype

```
void FPackageReportNode::ExpandChildrenRecursively(const TSharedRef<PackageReportTree> & Treeview)
```

[Разбор связанной реализации](symbols-0935.md#sym-934615)

Комментарий исходника

```
Expands this node and all its children
```

<a id="sym-934635"></a>

## FPackageReportNode::Finalize

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 53 · prototype

```
void FPackageReportNode::Finalize()
```

[Разбор связанной реализации](symbols-0935.md#sym-934616)

Комментарий исходника

```
Call after all nodes have been created to order the child nodes for display and calculate their initial CheckedState.
```

<a id="sym-934636"></a>

## FPackageReportNode::UpdateCheckedStateFromChildren

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 56 · prototype

```
void FPackageReportNode::UpdateCheckedStateFromChildren()
```

[Разбор связанной реализации](symbols-0935.md#sym-934618)

Комментарий исходника

```
Updates CheckedState from this node's child CheckedStates if bShouldMigratePackage is null
```

<a id="sym-934637"></a>

## SPackageReportDialog::SLATE_BEGIN_ARGS

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 64 · function

```
FOnReportConfirmed SPackageReportDialog::SLATE_BEGIN_ARGS(SPackageReportDialog)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-934638"></a>

## SPackageReportDialog::SLATE_END_ARGS

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 66 · prototype

```
SPackageReportDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-934639"></a>

## SPackageReportDialog::OpenPackageReportDialog

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 72 · prototype

```
void SPackageReportDialog::OpenPackageReportDialog(const FText & ReportMessage,TArray<ReportPackageData> & PackageNames,const FOnReportConfirmed & InOnReportConfirmed)
```

Комментарий исходника

```
Opens the dialog in a new window
```

<a id="sym-934640"></a>

## SPackageReportDialog::CloseDialog

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 75 · prototype

```
void SPackageReportDialog::CloseDialog()
```

[Разбор связанной реализации](symbols-0935.md#sym-934621)

Комментарий исходника

```
Closes the dialog.
```

<a id="sym-934641"></a>

## SPackageReportDialog::SetStateRecursive

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 79 · prototype

```
void SPackageReportDialog::SetStateRecursive(TSharedPtr<FPackageReportNode> TreeItem,bool bIsChecked)
```

[Разбор связанной реализации](symbols-0935.md#sym-934624)

Комментарий исходника

```
Recursively sets the checked/active state of every child of this node in the tree when a checkbox is toggled.
```

<a id="sym-934642"></a>

## SPackageReportDialog::GetEnabledCheckState

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 82 · prototype

```
ECheckBoxState SPackageReportDialog::GetEnabledCheckState(TSharedPtr<FPackageReportNode> TreeItem) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934623)

Комментарий исходника

```
Callback to check whether a checkbox is checked or not.
```

<a id="sym-934643"></a>

## SPackageReportDialog::CheckBoxStateChanged

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 85 · prototype

```
void SPackageReportDialog::CheckBoxStateChanged(ECheckBoxState InCheckBoxState,TSharedPtr<FPackageReportNode> TreeItem,TSharedRef<STableViewBase> OwnerTable)
```

[Разбор связанной реализации](symbols-0935.md#sym-934625)

Комментарий исходника

```
Callback called whenever a checkbox is toggled.
```

<a id="sym-934644"></a>

## SPackageReportDialog::ConstructNodeTree

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 88 · prototype

```
void SPackageReportDialog::ConstructNodeTree(TArray<ReportPackageData> & PackageNames)
```

[Разбор связанной реализации](symbols-0935.md#sym-934627)

Комментарий исходника

```
Constructs the node tree given the list of package names
```

<a id="sym-934645"></a>

## SPackageReportDialog::GenerateTreeRow

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 91 · prototype

```
TSharedRef<ITableRow> SPackageReportDialog::GenerateTreeRow(TSharedPtr<FPackageReportNode> TreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0935.md#sym-934622)

Комментарий исходника

```
Handler to generate a row in the report tree
```

<a id="sym-934646"></a>

## SPackageReportDialog::GetChildrenForTree

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 94 · prototype

```
void SPackageReportDialog::GetChildrenForTree(TSharedPtr<FPackageReportNode> TreeItem,TArray<TSharedPtr<FPackageReportNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-0935.md#sym-934626)

Комментарий исходника

```
Gets the children for the specified tree item
```

<a id="sym-934647"></a>

## SPackageReportDialog::GetNodeIcon

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 97 · prototype

```
const FSlateBrush * SPackageReportDialog::GetNodeIcon(TSharedPtr<FPackageReportNode> ReportNode) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934628)

Комментарий исходника

```
Determines which image to display next to a node
```

<a id="sym-934648"></a>

## SPackageReportDialog::OkClicked

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 100 · prototype

```
FReply SPackageReportDialog::OkClicked()
```

[Разбор связанной реализации](symbols-0935.md#sym-934629)

Комментарий исходника

```
Handler for when "Ok" is clicked
```

<a id="sym-934649"></a>

## SPackageReportDialog::CancelClicked

Source/Developer/AssetTools/Private/SPackageReportDialog.h, строка 103 · prototype

```
FReply SPackageReportDialog::CancelClicked()
```

[Разбор связанной реализации](symbols-0935.md#sym-934630)

Комментарий исходника

```
Handler for when "Cancel" is clicked
```

<a id="sym-934650"></a>

## UAdvancedCopyCustomization::UAdvancedCopyCustomization

Source/Developer/AssetTools/Public/AdvancedCopyCustomization.h, строка 21 · prototype

```
UE_API UAdvancedCopyCustomization::UAdvancedCopyCustomization(const class FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0934.md#sym-933592)

<a id="sym-934651"></a>

## UAdvancedCopyCustomization::GetShouldGenerateRelativePaths

Source/Developer/AssetTools/Public/AdvancedCopyCustomization.h, строка 24 · function

```
bool UAdvancedCopyCustomization::GetShouldGenerateRelativePaths() const
```

AST · строки 24–27

```
26 Возвращает bShouldGenerateRelativePaths
```

<a id="sym-934652"></a>

## UAdvancedCopyCustomization::GetARFilter

Source/Developer/AssetTools/Public/AdvancedCopyCustomization.h, строка 30 · function

```
FARFilter UAdvancedCopyCustomization::GetARFilter() const
```

AST · строки 30–33

```
32 Возвращает FilterForExcludingDependencies
```

<a id="sym-934653"></a>

## UAdvancedCopyCustomization::EditCopyParams

Source/Developer/AssetTools/Public/AdvancedCopyCustomization.h, строка 36 · function

```
void UAdvancedCopyCustomization::EditCopyParams(FAdvancedCopyParams & CopyParams) const
```

Границы Ctags · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-934654"></a>

## UAdvancedCopyCustomization::ApplyAdditionalFiltering

Source/Developer/AssetTools/Public/AdvancedCopyCustomization.h, строка 39 · function

```
void UAdvancedCopyCustomization::ApplyAdditionalFiltering(TArray<FName> & PackagesToCopy) const
```

Границы Ctags · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-934655"></a>

## UAdvancedCopyCustomization::TransformDestinationPaths

Source/Developer/AssetTools/Public/AdvancedCopyCustomization.h, строка 42 · function

```
void UAdvancedCopyCustomization::TransformDestinationPaths(TMap<FString,FString> & OutPackagesAndDestinations) const
```

Границы Ctags · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-934656"></a>

## UAdvancedCopyCustomization::CustomCopyValidate

Source/Developer/AssetTools/Public/AdvancedCopyCustomization.h, строка 45 · function

```
bool UAdvancedCopyCustomization::CustomCopyValidate(const TMap<FString,FString> & OutPackagesAndDestinations) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-934657"></a>

## UAdvancedCopyCustomization::SetPackageThatInitiatedCopy

Source/Developer/AssetTools/Public/AdvancedCopyCustomization.h, строка 48 · prototype

```
UE_API void UAdvancedCopyCustomization::SetPackageThatInitiatedCopy(const FString & InBasePackage)
```

[Разбор связанной реализации](symbols-0934.md#sym-933593)

Комментарий исходника

```
Store the path of the package that caused this customization to be used
```

<a id="sym-934658"></a>

## UAdvancedCopyCustomization::GetPackageThatInitiatedCopy

Source/Developer/AssetTools/Public/AdvancedCopyCustomization.h, строка 50 · function

```
const FString UAdvancedCopyCustomization::GetPackageThatInitiatedCopy() const
```

AST · строки 50–50

```
50 Возвращает PackageThatInitiatedCopy
```

<a id="sym-934659"></a>

## FAssetToolsModule::StartupModule

Source/Developer/AssetTools/Public/AssetToolsModule.h, строка 15 · prototype

```
void FAssetToolsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0935.md#sym-934278)

<a id="sym-934660"></a>

## FAssetToolsModule::ShutdownModule

Source/Developer/AssetTools/Public/AssetToolsModule.h, строка 16 · prototype

```
void FAssetToolsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0935.md#sym-934279)

<a id="sym-934661"></a>

## FAssetToolsModule::Get

Source/Developer/AssetTools/Public/AssetToolsModule.h, строка 18 · prototype

```
IAssetTools & FAssetToolsModule::Get() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934280)

<a id="sym-934662"></a>

## FAssetToolsModule::GetModule

Source/Developer/AssetTools/Public/AssetToolsModule.h, строка 26 · function

```
FAssetToolsModule & FAssetToolsModule::GetModule()
```

Границы Ctags · строки 26–30

```
28 Объявляет — static const FName ModuleName = "AssetTools";
29 Возвращает FModuleManager::LoadModuleChecked< FAssetToolsModule >(ModuleName)
```

<a id="sym-934663"></a>

## FAssetToolsModule::IsModuleLoaded

Source/Developer/AssetTools/Public/AssetToolsModule.h, строка 32 · function

```
bool FAssetToolsModule::IsModuleLoaded()
```

AST · строки 32–36

```
34 Объявляет — static const FName ModuleName = "AssetTools";
35 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-934664"></a>

## UAssetToolsSettings::UAssetToolsSettings

Source/Developer/AssetTools/Public/AssetToolsSettings.h, строка 33 · function

```
UAssetToolsSettings::UAssetToolsSettings()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-934665"></a>

## UAssetToolsEditorSettings::UAssetToolsEditorSettings

Source/Developer/AssetTools/Public/AssetToolsSettings.h, строка 73 · function

```
UAssetToolsEditorSettings::UAssetToolsEditorSettings()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-934666"></a>

## FAssetTypeActions_AnimationAsset::GetName

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_AnimationAsset.h, строка 20 · function

```
FText FAssetTypeActions_AnimationAsset::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AnimationAsset", "AnimationAsset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AnimationAsset", "AnimationAsset")
```

<a id="sym-934667"></a>

## FAssetTypeActions_AnimationAsset::GetTypeColor

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_AnimationAsset.h, строка 21 · function

```
FColor FAssetTypeActions_AnimationAsset::GetTypeColor() const
```

Возвращает результат FColor с аргументами 80,123,72. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FColor(80,123,72)
```

<a id="sym-934668"></a>

## FAssetTypeActions_AnimationAsset::GetSupportedClass

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_AnimationAsset.h, строка 22 · function

```
UClass * FAssetTypeActions_AnimationAsset::GetSupportedClass() const
```

Возвращает результат UAnimationAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает UAnimationAsset::StaticClass()
```

<a id="sym-934669"></a>

## FAssetTypeActions_AnimationAsset::OpenAssetEditor

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_AnimationAsset.h, строка 23 · prototype

```
UE_API void FAssetTypeActions_AnimationAsset::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0935.md#sym-934315)

<a id="sym-934670"></a>

## FAssetTypeActions_AnimationAsset::CanFilter

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_AnimationAsset.h, строка 24 · function

```
bool FAssetTypeActions_AnimationAsset::CanFilter()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-934671"></a>

## FAssetTypeActions_AnimationAsset::GetCategories

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_AnimationAsset.h, строка 25 · function

```
uint32 FAssetTypeActions_AnimationAsset::GetCategories()
```

AST · строки 25–25

```
25 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-934672"></a>

## FAssetTypeActions_AnimationAsset::GetThumbnailInfo

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_AnimationAsset.h, строка 26 · prototype

```
UE_API class UThumbnailInfo * FAssetTypeActions_AnimationAsset::GetThumbnailInfo(UObject * Asset) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934311)

<a id="sym-934673"></a>

## FAssetTypeActions_AnimationAsset::ExecuteFindSkeleton

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_AnimationAsset.h, строка 31 · prototype

```
UE_API void FAssetTypeActions_AnimationAsset::ExecuteFindSkeleton(TArray<TWeakObjectPtr<UAnimationAsset>> Objects)
```

[Разбор связанной реализации](symbols-0935.md#sym-934316)

Комментарий исходника

```
Handler for when FindSkeleton is selected
```

<a id="sym-934674"></a>

## FAssetTypeActions_AnimationAsset::ExecuteReplaceSkeleton

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_AnimationAsset.h, строка 34 · prototype

```
UE_API void FAssetTypeActions_AnimationAsset::ExecuteReplaceSkeleton(TArray<TWeakObjectPtr<UAnimationAsset>> Objects)
```

[Разбор связанной реализации](symbols-0935.md#sym-934317)

Комментарий исходника

```
Handler for when ReplaceSkeleton is selected
```

<a id="sym-934675"></a>

## FAssetTypeActions_AnimationAsset::ExecuteOpenInNewWindow

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_AnimationAsset.h, строка 37 · prototype

```
UE_API void FAssetTypeActions_AnimationAsset::ExecuteOpenInNewWindow(TArray<TWeakObjectPtr<UAnimationAsset>> Objects)
```

[Разбор связанной реализации](symbols-0935.md#sym-934313)

Комментарий исходника

```
Handle menu item for wanting to open asset in a new editor
```

<a id="sym-934676"></a>

## FAssetTypeActions_AnimationAsset::OpenAnimAssetEditor

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_AnimationAsset.h, строка 40 · prototype

```
UE_API void FAssetTypeActions_AnimationAsset::OpenAnimAssetEditor(const TArray<UObject * > & InObjects,bool bForceNewEditor,TSharedPtr<IToolkitHost> EditWithinLevelEditor)
```

[Разбор связанной реализации](symbols-0935.md#sym-934312)

Комментарий исходника

```
Open animation asset, will find existing editor if desired.
```

<a id="sym-934677"></a>

## FAssetTypeActions_AnimationAsset::ReplaceMissingSkeleton

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_AnimationAsset.h, строка 43 · prototype

```
UE_API bool FAssetTypeActions_AnimationAsset::ReplaceMissingSkeleton(TArray<TObjectPtr<UObject>> InAnimationAssets) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934318)

Комментарий исходника

```
Replace skeleton when USkeleton is missing. Returns true only if Skeleton was replaced.
```

<a id="sym-934678"></a>

## FAssetTypeActions_Blueprint::GetName

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 22 · function

```
FText FAssetTypeActions_Blueprint::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_Blueprint", "Blueprint Class". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_Blueprint", "Blueprint Class")
```

<a id="sym-934679"></a>

## FAssetTypeActions_Blueprint::GetTypeColor

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 23 · function

```
FColor FAssetTypeActions_Blueprint::GetTypeColor() const
```

Возвращает результат FColor с аргументами  63, 126, 255 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает FColor( 63, 126, 255 )
```

<a id="sym-934680"></a>

## FAssetTypeActions_Blueprint::GetSupportedClass

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 24 · function

```
UClass * FAssetTypeActions_Blueprint::GetSupportedClass() const
```

Возвращает результат UBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает UBlueprint::StaticClass()
```

<a id="sym-934681"></a>

## FAssetTypeActions_Blueprint::ShouldCallGetActions

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 29 · function

```
bool FAssetTypeActions_Blueprint::ShouldCallGetActions() const
```

AST · строки 29–29

```
29 Возвращает GetSupportedClass() != UBlueprint::StaticClass()
```

<a id="sym-934682"></a>

## FAssetTypeActions_Blueprint::GetActions

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 31 · prototype

```
UE_API void FAssetTypeActions_Blueprint::GetActions(const TArray<UObject * > & InObjects,FToolMenuSection & Section)
```

[Разбор связанной реализации](symbols-0935.md#sym-934319)

<a id="sym-934683"></a>

## FAssetTypeActions_Blueprint::OpenAssetEditor

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 32 · prototype

```
UE_API void FAssetTypeActions_Blueprint::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0935.md#sym-934320)

<a id="sym-934684"></a>

## FAssetTypeActions_Blueprint::CanMerge

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 33 · prototype

```
UE_API bool FAssetTypeActions_Blueprint::CanMerge() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934321)

<a id="sym-934685"></a>

## FAssetTypeActions_Blueprint::Merge

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 34 · prototype

```
UE_API void FAssetTypeActions_Blueprint::Merge(UObject * InObject)
```

[Разбор связанной реализации](symbols-0935.md#sym-934322)

<a id="sym-934686"></a>

## FAssetTypeActions_Blueprint::Merge

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 35 · prototype

```
UE_API void FAssetTypeActions_Blueprint::Merge(UObject * BaseAsset,UObject * RemoteAsset,UObject * LocalAsset,const FOnMergeResolved & ResolutionCallback)
```

[Разбор связанной реализации](symbols-0935.md#sym-934323)

<a id="sym-934687"></a>

## FAssetTypeActions_Blueprint::GetCategories

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 36 · function

```
uint32 FAssetTypeActions_Blueprint::GetCategories()
```

AST · строки 36–36

```
36 Возвращает EAssetTypeCategories::Blueprint | EAssetTypeCategories::Basic
```

<a id="sym-934688"></a>

## FAssetTypeActions_Blueprint::PerformAssetDiff

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 37 · prototype

```
UE_API void FAssetTypeActions_Blueprint::PerformAssetDiff(UObject * Asset1,UObject * Asset2,const struct FRevisionInfo & OldRevision,const struct FRevisionInfo & NewRevision) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934331)

<a id="sym-934689"></a>

## FAssetTypeActions_Blueprint::GetThumbnailInfo

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 38 · prototype

```
UE_API class UThumbnailInfo * FAssetTypeActions_Blueprint::GetThumbnailInfo(UObject * Asset) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934332)

<a id="sym-934690"></a>

## FAssetTypeActions_Blueprint::GetAssetDescription

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 39 · prototype

```
UE_API FText FAssetTypeActions_Blueprint::GetAssetDescription(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934333)

<a id="sym-934691"></a>

## FAssetTypeActions_Blueprint::GetClassTypeActions

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 42 · prototype

```
UE_API TWeakPtr<IClassTypeActions> FAssetTypeActions_Blueprint::GetClassTypeActions(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934334)

Комментарий исходника

```
FAssetTypeActions_ClassTypeBase Implementation
```

<a id="sym-934692"></a>

## FAssetTypeActions_Blueprint::CanCreateNewDerivedBlueprint

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 46 · prototype

```
UE_API bool FAssetTypeActions_Blueprint::CanCreateNewDerivedBlueprint() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934324)

Комментарий исходника

```
Whether or not this asset can create derived blueprints
```

<a id="sym-934693"></a>

## FAssetTypeActions_Blueprint::GetFactoryForBlueprintType

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 49 · prototype

```
UE_API UFactory * FAssetTypeActions_Blueprint::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934325)

Комментарий исходника

```
Return the factory responsible for creating this type of Blueprint
```

<a id="sym-934694"></a>

## FAssetTypeActions_Blueprint::GetNewDerivedBlueprintTooltip

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 52 · prototype

```
UE_API FText FAssetTypeActions_Blueprint::GetNewDerivedBlueprintTooltip(TWeakObjectPtr<UBlueprint> InObject)
```

[Разбор связанной реализации](symbols-0935.md#sym-934328)

Комментарий исходника

```
Returns the tooltip to display when attempting to derive a Blueprint
```

<a id="sym-934695"></a>

## FAssetTypeActions_Blueprint::CanExecuteNewDerivedBlueprint

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 55 · prototype

```
UE_API bool FAssetTypeActions_Blueprint::CanExecuteNewDerivedBlueprint(TWeakObjectPtr<UBlueprint> InObject)
```

[Разбор связанной реализации](symbols-0935.md#sym-934329)

Комментарий исходника

```
Returns TRUE if you can derive a Blueprint
```

<a id="sym-934696"></a>

## FAssetTypeActions_Blueprint::ExecuteEditDefaults

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 59 · prototype

```
UE_API void FAssetTypeActions_Blueprint::ExecuteEditDefaults(TArray<TWeakObjectPtr<UBlueprint>> Objects)
```

[Разбор связанной реализации](symbols-0935.md#sym-934326)

Комментарий исходника

```
Handler for when EditDefaults is selected
```

<a id="sym-934697"></a>

## FAssetTypeActions_Blueprint::ExecuteNewDerivedBlueprint

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 62 · prototype

```
UE_API void FAssetTypeActions_Blueprint::ExecuteNewDerivedBlueprint(TWeakObjectPtr<UBlueprint> InObject)
```

[Разбор связанной реализации](symbols-0935.md#sym-934327)

Комментарий исходника

```
Handler for when NewDerivedBlueprint is selected
```

<a id="sym-934698"></a>

## FAssetTypeActions_Blueprint::ShouldUseDataOnlyEditor

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_Blueprint.h, строка 65 · prototype

```
UE_API bool FAssetTypeActions_Blueprint::ShouldUseDataOnlyEditor(const UBlueprint * Blueprint) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934330)

Комментарий исходника

```
Returns true if the blueprint is data only
```

<a id="sym-934699"></a>

## FAssetTypeActions_BlueprintGeneratedClass::GetName

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_BlueprintGeneratedClass.h, строка 22 · function

```
FText FAssetTypeActions_BlueprintGeneratedClass::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_BlueprintGeneratedClass", "Compiled Blueprint Class". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_BlueprintGeneratedClass", "Compiled Blueprint Class")
```

<a id="sym-934700"></a>

## FAssetTypeActions_BlueprintGeneratedClass::GetTypeColor

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_BlueprintGeneratedClass.h, строка 23 · function

```
FColor FAssetTypeActions_BlueprintGeneratedClass::GetTypeColor() const
```

Возвращает результат FColor с аргументами 133, 173, 255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает FColor(133, 173, 255)
```

<a id="sym-934701"></a>

## FAssetTypeActions_BlueprintGeneratedClass::GetSupportedClass

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_BlueprintGeneratedClass.h, строка 24 · prototype

```
UE_API UClass * FAssetTypeActions_BlueprintGeneratedClass::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934335)

<a id="sym-934702"></a>

## FAssetTypeActions_BlueprintGeneratedClass::GetCategories

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_BlueprintGeneratedClass.h, строка 27 · function

```
uint32 FAssetTypeActions_BlueprintGeneratedClass::GetCategories()
```

AST · строки 27–27

```
27 Возвращает EAssetTypeCategories::None
```

<a id="sym-934703"></a>

## FAssetTypeActions_BlueprintGeneratedClass::GetClassTypeActions

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_BlueprintGeneratedClass.h, строка 33 · prototype

```
UE_API TWeakPtr<IClassTypeActions> FAssetTypeActions_BlueprintGeneratedClass::GetClassTypeActions(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934336)

Комментарий исходника

```
FAssetTypeActions_ClassTypeBase Implementation
```

<a id="sym-934704"></a>

## FAssetTypeActions_ClassTypeBase::CanLocalize

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_ClassTypeBase.h, строка 18 · function

```
bool FAssetTypeActions_ClassTypeBase::CanLocalize() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–18

```
18 Возвращает false
```

<a id="sym-934705"></a>

## FAssetTypeActions_ClassTypeBase::GetClassTypeActions

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_ClassTypeBase.h, строка 21 · prototype

```
TWeakPtr<IClassTypeActions> FAssetTypeActions_ClassTypeBase::GetClassTypeActions(const FAssetData & AssetData) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934706"></a>

## FAssetTypeActions_DataAsset::GetName

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_DataAsset.h, строка 18 · function

```
FText FAssetTypeActions_DataAsset::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_DataAsset", "Data Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_DataAsset", "Data Asset")
```

<a id="sym-934707"></a>

## FAssetTypeActions_DataAsset::GetTypeColor

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_DataAsset.h, строка 19 · function

```
FColor FAssetTypeActions_DataAsset::GetTypeColor() const
```

Возвращает результат FColor с аргументами 201, 29, 85. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает FColor(201, 29, 85)
```

<a id="sym-934708"></a>

## FAssetTypeActions_DataAsset::GetSupportedClass

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_DataAsset.h, строка 20 · function

```
UClass * FAssetTypeActions_DataAsset::GetSupportedClass() const
```

Возвращает результат UDataAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UDataAsset::StaticClass()
```

<a id="sym-934709"></a>

## FAssetTypeActions_DataAsset::GetCategories

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_DataAsset.h, строка 21 · function

```
uint32 FAssetTypeActions_DataAsset::GetCategories()
```

AST · строки 21–21

```
21 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-934710"></a>

## FAssetTypeActions_DataAsset::GetDisplayNameFromAssetData

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_DataAsset.h, строка 22 · prototype

```
UE_API FText FAssetTypeActions_DataAsset::GetDisplayNameFromAssetData(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934340)

<a id="sym-934711"></a>

## FAssetTypeActions_DataAsset::PerformAssetDiff

Source/Developer/AssetTools/Public/AssetTypeActions/AssetTypeActions_DataAsset.h, строка 23 · prototype

```
UE_API void FAssetTypeActions_DataAsset::PerformAssetDiff(UObject * OldAsset,UObject * NewAsset,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934341)

<a id="sym-934712"></a>

## FAssetTypeActions_Base::GetObjectDisplayName

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 29 · function

```
FString FAssetTypeActions_Base::GetObjectDisplayName(UObject * Object) const
```

Возвращает результат Object->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает Object->GetName()
```

<a id="sym-934713"></a>

## FAssetTypeActions_Base::ShouldFindEditorForAsset

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 34 · function

```
bool FAssetTypeActions_Base::ShouldFindEditorForAsset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–37

```
36 Возвращает true
```

<a id="sym-934714"></a>

## FAssetTypeActions_Base::OpenAssetEditor

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 39 · function

```
void FAssetTypeActions_Base::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

Передаёт управление FSimpleAssetEditor::CreateEditor с аргументами EToolkitMode::Standalone, EditWithinLevelEditor, InObjects. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает FSimpleAssetEditor::CreateEditor(EToolkitMode::Standalone, EditWithinLevelEditor, InObjects)
```

<a id="sym-934715"></a>

## FAssetTypeActions_Base::OpenAssetEditor

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 44 · function

```
void FAssetTypeActions_Base::OpenAssetEditor(const TArray<UObject * > & InObjects,const EAssetTypeActivationOpenedMethod OpenedMethod,TSharedPtr<IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

AST · строки 44–50

```
46 Если (OpenedMethod == EAssetTypeActivationOpenedMethod::Edit)
48   Вызывает OpenAssetEditor(InObjects, EditWithinLevelEditor)
```

<a id="sym-934716"></a>

## FAssetTypeActions_Base::AssetsActivatedOverride

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 52 · function

```
bool FAssetTypeActions_Base::AssetsActivatedOverride(const TArray<UObject * > & InObjects,EAssetTypeActivationMethod::Type ActivationType)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–55

```
54 Возвращает false
```

<a id="sym-934717"></a>

## FAssetTypeActions_Base::GetValidAssetsForPreviewOrEdit

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 57 · function

```
TArray<FAssetData> FAssetTypeActions_Base::GetValidAssetsForPreviewOrEdit(TArrayView<const FAssetData> InAssetDatas,bool bIsPreview)
```

AST · строки 57–60

```
59 Возвращает TArray<FAssetData>(InAssetDatas)
```

<a id="sym-934718"></a>

## FAssetTypeActions_Base::CanRename

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 62 · function

```
bool FAssetTypeActions_Base::CanRename(const FAssetData & InAsset,FText * OutErrorMsg) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–65

```
64 Возвращает true
```

<a id="sym-934719"></a>

## FAssetTypeActions_Base::CanDuplicate

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 67 · function

```
bool FAssetTypeActions_Base::CanDuplicate(const FAssetData & InAsset,FText * OutErrorMsg) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–70

```
69 Возвращает true
```

<a id="sym-934720"></a>

## FAssetTypeActions_Base::CanFilter

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 72 · function

```
bool FAssetTypeActions_Base::CanFilter()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–75

```
74 Возвращает true
```

<a id="sym-934721"></a>

## FAssetTypeActions_Base::CanLocalize

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 77 · function

```
bool FAssetTypeActions_Base::CanLocalize() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–80

```
79 Возвращает true
```

<a id="sym-934722"></a>

## FAssetTypeActions_Base::CanMerge

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 82 · function

```
bool FAssetTypeActions_Base::CanMerge() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–85

```
84 Возвращает false
```

<a id="sym-934723"></a>

## FAssetTypeActions_Base::Merge

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 87 · function

```
void FAssetTypeActions_Base::Merge(UObject * InObject)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает check(false)
```

<a id="sym-934724"></a>

## FAssetTypeActions_Base::Merge

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 92 · function

```
void FAssetTypeActions_Base::Merge(UObject * BaseAsset,UObject * RemoteAsset,UObject * LocalAsset,const FOnMergeResolved & ResolutionCallback)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает check(false)
```

<a id="sym-934725"></a>

## FAssetTypeActions_Base::ShouldForceWorldCentric

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 97 · function

```
bool FAssetTypeActions_Base::ShouldForceWorldCentric()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–100

```
99 Возвращает false
```

<a id="sym-934726"></a>

## FAssetTypeActions_Base::PerformAssetDiff

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 102 · function

```
void FAssetTypeActions_Base::PerformAssetDiff(UObject * OldAsset,UObject * NewAsset,const struct FRevisionInfo & OldRevision,const struct FRevisionInfo & NewRevision) const
```

AST · строки 102–113

```
104 Вызывает check(OldAsset != nullptr || NewAsset != nullptr)
107 Объявляет — FString OldTextFilename = DumpAssetToTempFile(OldAsset);
108 Объявляет — FString NewTextFilename = DumpAssetToTempFile(NewAsset);
109 Объявляет — FString DiffCommand = GetDefault<UEditorLoadingSavingSettings>()->TextDiffToolPath.FilePath;
111 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
112 Вызывает AssetToolsModule.Get().CreateDiffProcess(DiffCommand, OldTextFilename, NewTextFilename)
```

<a id="sym-934727"></a>

## FAssetTypeActions_Base::GetThumbnailInfo

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 115 · function

```
class:UThumbnailInfo * FAssetTypeActions_Base::GetThumbnailInfo(UObject * Asset) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 115–118

```
117 Возвращает nullptr
```

<a id="sym-934728"></a>

## FAssetTypeActions_Base::GetDefaultThumbnailPrimitiveType

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 120 · function

```
EThumbnailPrimType FAssetTypeActions_Base::GetDefaultThumbnailPrimitiveType(UObject * Asset) const
```

AST · строки 120–123

```
122 Возвращает TPT_None
```

<a id="sym-934729"></a>

## FAssetTypeActions_Base::GetSubMenus

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 125 · function

```
const TArray<FText> & FAssetTypeActions_Base::GetSubMenus() const
```

Границы Ctags · строки 125–129

```
127 Объявляет — static const TArray<FText> SubMenus;
128 Возвращает SubMenus
```

<a id="sym-934730"></a>

## FAssetTypeActions_Base::GetThumbnailOverlay

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 131 · function

```
TSharedPtr<class SWidget> FAssetTypeActions_Base::GetThumbnailOverlay(const FAssetData & AssetData) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 131–134

```
133 Возвращает nullptr
```

<a id="sym-934731"></a>

## FAssetTypeActions_Base::IsImportedAsset

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 136 · function

```
bool FAssetTypeActions_Base::IsImportedAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 136–139

```
138 Возвращает false
```

<a id="sym-934732"></a>

## FAssetTypeActions_Base::GetResolvedSourceFilePaths

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 141 · function

```
void FAssetTypeActions_Base::GetResolvedSourceFilePaths(const TArray<UObject * > & TypeAssets,TArray<FString> & OutSourceFilePaths) const
```

AST · строки 141–143

```
142 Пустое тело функции.
```

<a id="sym-934733"></a>

## FAssetTypeActions_Base::GetSourceFileLabels

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 145 · function

```
void FAssetTypeActions_Base::GetSourceFileLabels(const TArray<UObject * > & TypeAssets,TArray<FString> & OutSourceFileLabels) const
```

AST · строки 145–154

```
147 Объявляет — TArray<FString> SourceFilePaths;
148 Вызывает OutSourceFileLabels.Reset()
149 Вызывает GetResolvedSourceFilePaths(TypeAssets, SourceFilePaths)
150 Если (SourceFilePaths.Num() > 0)
152   Вызывает OutSourceFileLabels.AddDefaulted(SourceFilePaths.Num())
```

<a id="sym-934734"></a>

## FAssetTypeActions_Base::BuildBackendFilter

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 156 · function

```
void FAssetTypeActions_Base::BuildBackendFilter(FARFilter & InFilter)
```

AST · строки 156–161

```
159 Вызывает InFilter.ClassPaths.Add(GetClassPathName())
160 Записывает в InFilter.bRecursiveClasses значение true
```

<a id="sym-934735"></a>

## FAssetTypeActions_Base::GetDisplayNameFromAssetData

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 163 · function

```
FText FAssetTypeActions_Base::GetDisplayNameFromAssetData(const FAssetData & AssetData) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает FText::GetEmpty()
```

<a id="sym-934736"></a>

## FAssetTypeActions_Base::SupportsOpenedMethod

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 168 · function

```
bool FAssetTypeActions_Base::SupportsOpenedMethod(const EAssetTypeActivationOpenedMethod OpenedMethod) const
```

Результат определяет оператор == для левого операнда OpenedMethod и правого операнда EAssetTypeActivationOpenedMethod::Edit.

AST · строки 168–171

```
170 Возвращает OpenedMethod == EAssetTypeActivationOpenedMethod::Edit
```

<a id="sym-934737"></a>

## FAssetTypeActions_Base::GetFilterName

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 173 · function

```
FName FAssetTypeActions_Base::GetFilterName() const
```

AST · строки 173–176

```
175 Возвращает FName(*GetSupportedClass()->GetPathName())
```

<a id="sym-934738"></a>

## FAssetTypeActions_Base::GetClassPathName

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 178 · function

```
FTopLevelAssetPath FAssetTypeActions_Base::GetClassPathName() const
```

AST · строки 178–181

```
180 Возвращает GetSupportedClass()->GetClassPathName()
```

<a id="sym-934739"></a>

## FAssetTypeActions_Base::GetThumbnailBrush

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 183 · function

```
const FSlateBrush * FAssetTypeActions_Base::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 183–183

```
183 Возвращает nullptr
```

<a id="sym-934740"></a>

## FAssetTypeActions_Base::GetIconBrush

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 185 · function

```
const FSlateBrush * FAssetTypeActions_Base::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 185–185

```
185 Возвращает nullptr
```

<a id="sym-934741"></a>

## FAssetTypeActions_Base::CreateUniqueAssetName

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 192 · function

```
void FAssetTypeActions_Base::CreateUniqueAssetName(const FString & InBasePackageName,const FString & InSuffix,FString & OutPackageName,FString & OutAssetName) const
```

AST · строки 192–196

```
194 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
195 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(InBasePackageName, InSuffix, OutPackageName, OutAssetName)
```

<a id="sym-934742"></a>

## FAssetTypeActions_Base::DumpAssetToTempFile

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 199 · function

```
FString FAssetTypeActions_Base::DumpAssetToTempFile(UObject * Asset) const
```

AST · строки 199–203

```
201 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
202 Возвращает AssetToolsModule.Get().DumpAssetToTempFile(Asset)
```

<a id="sym-934743"></a>

## FAssetTypeActions_Base::GetAssetDescription

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 206 · function

```
FText FAssetTypeActions_Base::GetAssetDescription(const FAssetData & AssetData) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает FText::GetEmpty()
```

<a id="sym-934744"></a>

## FAssetTypeActions_Base::GetTypedWeakObjectPtrs

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 213 · function

```
TArray<TWeakObjectPtr<T>> FAssetTypeActions_Base::GetTypedWeakObjectPtrs(const TArray<UObject * > & InObjects)
```

AST · строки 213–224

```
215 Вызывает check(InObjects.Num() > 0)
217 Объявляет — TArray<TWeakObjectPtr<T>> TypedObjects;
218 Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
220   Вызывает TypedObjects.Add( CastChecked<T>(*ObjIt) )
223 Возвращает TypedObjects
```

<a id="sym-934745"></a>

## FAssetTypeActions_Base::GetTypedSoftObjectPtrs

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 227 · function

```
TArray<TSoftObjectPtr<T>> FAssetTypeActions_Base::GetTypedSoftObjectPtrs(const TArray<UObject * > & InObjects)
```

AST · строки 227–238

```
229 Вызывает check(InObjects.Num() > 0)
231 Объявляет — TArray<TSoftObjectPtr<T>> TypedObjects;
232 Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
234   Вызывает TypedObjects.Add( CastChecked<T>(*ObjIt) )
237 Возвращает TypedObjects
```

<a id="sym-934746"></a>

## FAssetTypeActions_Base::GetTypedObjectPtrs

Source/Developer/AssetTools/Public/AssetTypeActions_Base.h, строка 241 · function

```
TArray<T * > FAssetTypeActions_Base::GetTypedObjectPtrs(const TArray<UObject * > & InObjects)
```

AST · строки 241–252

```
243 Вызывает check(InObjects.Num() > 0)
245 Объявляет — TArray<T*> TypedObjects;
246 Перебор — for (UObject* ObjIt : InObjects)
248   Вызывает TypedObjects.Add(CastChecked<T>(ObjIt))
251 Возвращает TypedObjects
```

<a id="sym-934747"></a>

## FAssetTypeActions_CSVAssetBase::GetTypeColor

Source/Developer/AssetTools/Public/AssetTypeActions_CSVAssetBase.h, строка 15 · function

```
FColor FAssetTypeActions_CSVAssetBase::GetTypeColor() const
```

Возвращает результат FColor с аргументами 62, 140, 35. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(62, 140, 35)
```

<a id="sym-934748"></a>

## FAssetTypeActions_CSVAssetBase::GetCategories

Source/Developer/AssetTools/Public/AssetTypeActions_CSVAssetBase.h, строка 16 · function

```
uint32 FAssetTypeActions_CSVAssetBase::GetCategories()
```

AST · строки 16–16

```
16 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-934749"></a>

## FAssetTypeActions_CSVAssetBase::IsImportedAsset

Source/Developer/AssetTools/Public/AssetTypeActions_CSVAssetBase.h, строка 17 · function

```
bool FAssetTypeActions_CSVAssetBase::IsImportedAsset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-934750"></a>

## FAssetTypeActions_CSVAssetBase::ExecuteFindSourceFileInExplorer

Source/Developer/AssetTools/Public/AssetTypeActions_CSVAssetBase.h, строка 21 · prototype

```
UE_API void FAssetTypeActions_CSVAssetBase::ExecuteFindSourceFileInExplorer(TArray<FString> Filenames,TArray<FString> OverrideExtensions)
```

[Разбор связанной реализации](symbols-0935.md#sym-934337)

Комментарий исходника

```
Handler for opening the source file for this asset
```

<a id="sym-934751"></a>

## FAssetTypeActions_CSVAssetBase::CanExecuteFindSourceFileInExplorer

Source/Developer/AssetTools/Public/AssetTypeActions_CSVAssetBase.h, строка 24 · prototype

```
UE_API bool FAssetTypeActions_CSVAssetBase::CanExecuteFindSourceFileInExplorer(TArray<FString> Filenames,TArray<FString> OverrideExtensions) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934338)

Комментарий исходника

```
Determine whether the find source file in explorer editor command can execute or not
```

<a id="sym-934752"></a>

## FAssetTypeActions_CSVAssetBase::VerifyFileExists

Source/Developer/AssetTools/Public/AssetTypeActions_CSVAssetBase.h, строка 27 · prototype

```
UE_API bool FAssetTypeActions_CSVAssetBase::VerifyFileExists(const FString & InFileName) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934339)

Комментарий исходника

```
Verify the specified filename exists
```

<a id="sym-934753"></a>

## AssetViewUtils::OpenEditorForAsset

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 14 · prototype

```
bool AssetViewUtils::OpenEditorForAsset(const FString & ObjectPath)
```

[Разбор связанной реализации](symbols-0935.md#sym-934359)

Комментарий исходника

```
Loads the specified object if needed and opens the asset editor for it
```

<a id="sym-934754"></a>

## AssetViewUtils::OpenEditorForAsset

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 17 · prototype

```
bool AssetViewUtils::OpenEditorForAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0935.md#sym-934360)

Комментарий исходника

```
Opens the asset editor for the specified asset
```

<a id="sym-934755"></a>

## AssetViewUtils::OpenEditorForAsset

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 20 · prototype

```
bool AssetViewUtils::OpenEditorForAsset(const TArray<UObject * > & Assets)
```

[Разбор связанной реализации](symbols-0935.md#sym-934361)

Комментарий исходника

```
Opens the asset editor for the specified assets
```

<a id="sym-934756"></a>

## AssetViewUtils::LoadAssetsIfNeeded

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 55 · prototype

```
ELoadAssetsResult AssetViewUtils::LoadAssetsIfNeeded(TConstArrayView<FAssetData> Assets,TArray<UObject * > & LoadedObjects,const FLoadAssetsSettings & InSettings)
```

[Разбор связанной реализации](symbols-0935.md#sym-934365)

Комментарий исходника

```
Makes sure the specified assets are loaded into memory, with displayed progress and optional cancellation for the user.
Prefer the overload taking FAssetData if possible.

@param Assets The assets to load
@param LoadedObjects The returned list of objects that were already loaded or loaded by this method.
@return enum specifying whether the load was successful, cancelled or if some or all assets failed to load
```

<a id="sym-934757"></a>

## AssetViewUtils::LoadAssetsIfNeeded

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 56 · prototype

```
ELoadAssetsResult AssetViewUtils::LoadAssetsIfNeeded(TConstArrayView<FString> ObjectPaths,TArray<UObject * > & LoadedObjects,const FLoadAssetsSettings & InSettings)
```

[Разбор связанной реализации](symbols-0935.md#sym-934363)

<a id="sym-934758"></a>

## AssetViewUtils::LoadAssetsIfNeeded

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 57 · prototype

```
ELoadAssetsResult AssetViewUtils::LoadAssetsIfNeeded(TConstArrayView<FSoftObjectPath> ObjectPaths,TArray<UObject * > & LoadedObjects,const FLoadAssetsSettings & InSettings)
```

[Разбор связанной реализации](symbols-0935.md#sym-934364)

<a id="sym-934759"></a>

## AssetViewUtils::LoadAssetsIfNeeded

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 67 · prototype

```
bool AssetViewUtils::LoadAssetsIfNeeded(const TArray<FString> & ObjectPaths,TArray<UObject * > & LoadedObjects,bool bAllowedToPromptToLoadAssets=true,bool bLoadRedirects=false)
```

[Разбор связанной реализации](symbols-0935.md#sym-934362)

Комментарий исходника

```
Makes sure the specified assets are loaded into memory.

@param ObjectPaths The paths to the objects to load.
@param LoadedObjects The returned list of objects that were already loaded or loaded by this method.
@return false if user canceled after being warned about loading very many packages.
```

<a id="sym-934760"></a>

## AssetViewUtils::GetUnloadedAssets

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 76 · prototype

```
void AssetViewUtils::GetUnloadedAssets(const TArray<FString> & ObjectPaths,TArray<FString> & OutUnloadedObjects)
```

[Разбор связанной реализации](symbols-0935.md#sym-934367)

Комментарий исходника

```
Determines the unloaded assets that need loading

@param ObjectPaths		Paths to assets that may need to be loaded
@param OutUnloadedObjects	List of the unloaded object paths
@return true if the user should be prompted to load assets
```

<a id="sym-934761"></a>

## AssetViewUtils::PromptToLoadAssets

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 84 · prototype

```
bool AssetViewUtils::PromptToLoadAssets(const TArray<FString> & UnloadedObjects)
```

[Разбор связанной реализации](symbols-0935.md#sym-934368)

Комментарий исходника

```
Prompts the user to load the list of unloaded objects

@param UnloadedObjects	The list of unloaded objects that we should prompt for loading
@param true if the user allows the objects to be loaded
```

<a id="sym-934762"></a>

## AssetViewUtils::CopyAssets

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 91 · prototype

```
void AssetViewUtils::CopyAssets(const TArray<UObject * > & Assets,const FString & DestPath)
```

[Разбор связанной реализации](symbols-0935.md#sym-934369)

Комментарий исходника

```
Copies assets to a new path 
@param Assets The assets to copy
@param DestPath The destination folder in which to copy the assets
```

<a id="sym-934763"></a>

## AssetViewUtils::MoveAssets

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 100 · prototype

```
void AssetViewUtils::MoveAssets(const TArray<UObject * > & Assets,const FString & DestPath,const FString & SourcePath=FString ())
```

[Разбор связанной реализации](symbols-0935.md#sym-934370)

Комментарий исходника

```
Moves assets to a new path

@param Assets The assets to move
@param DestPath The destination folder in which to move the assets
@param SourcePath If non-empty, this will specify the base folder which will cause the move to maintain folder structure
```

<a id="sym-934764"></a>

## AssetViewUtils::DeleteAssets

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 103 · prototype

```
int32 AssetViewUtils::DeleteAssets(const TArray<UObject * > & AssetsToDelete)
```

[Разбор связанной реализации](symbols-0935.md#sym-934371)

Комментарий исходника

```
Attempts to deletes the specified assets. Returns the number of assets deleted
```

<a id="sym-934765"></a>

## AssetViewUtils::DeleteFolders

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 106 · prototype

```
bool AssetViewUtils::DeleteFolders(const TArray<FString> & PathsToDelete)
```

[Разбор связанной реализации](symbols-0935.md#sym-934372)

Комментарий исходника

```
Attempts to delete the specified folders and all assets inside them. Returns true if the operation succeeded.
```

<a id="sym-934766"></a>

## AssetViewUtils::DeleteFolders

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 114 · prototype

```
bool AssetViewUtils::DeleteFolders(const FDeleteFolderParameters & InOptions)
```

[Разбор связанной реализации](symbols-0935.md#sym-934373)

<a id="sym-934767"></a>

## AssetViewUtils::GetAssetsInPaths

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 117 · prototype

```
void AssetViewUtils::GetAssetsInPaths(const TArray<FString> & InPaths,TArray<FAssetData> & OutAssetDataList)
```

[Разбор связанной реализации](symbols-0935.md#sym-934377)

Комментарий исходника

```
Gets an array of assets inside the specified folders
```

<a id="sym-934768"></a>

## AssetViewUtils::SavePackages

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 120 · prototype

```
bool AssetViewUtils::SavePackages(const TArray<UPackage * > & Packages)
```

[Разбор связанной реализации](symbols-0935.md#sym-934378)

Комментарий исходника

```
Saves all the specified packages
```

<a id="sym-934769"></a>

## AssetViewUtils::SaveDirtyPackages

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 123 · prototype

```
bool AssetViewUtils::SaveDirtyPackages()
```

[Разбор связанной реализации](symbols-0935.md#sym-934379)

Комментарий исходника

```
Prompts to save all modified packages
```

<a id="sym-934770"></a>

## AssetViewUtils::LoadPackages

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 126 · prototype

```
TArray<UPackage * > AssetViewUtils::LoadPackages(const TArray<FString> & PackageNames)
```

[Разбор связанной реализации](symbols-0935.md#sym-934380)

Комментарий исходника

```
Loads all the specified packages
```

<a id="sym-934771"></a>

## AssetViewUtils::RenameFolder

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 129 · prototype

```
bool AssetViewUtils::RenameFolder(const FString & DestPath,const FString & SourcePath)
```

[Разбор связанной реализации](symbols-0935.md#sym-934381)

Комментарий исходника

```
Moves all assets from the source path to the destination path, preserving path structure, deletes source path afterwards if possible
```

<a id="sym-934772"></a>

## AssetViewUtils::CopyFolders

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 132 · prototype

```
bool AssetViewUtils::CopyFolders(const TArray<FString> & InSourcePathNames,const FString & DestPath)
```

[Разбор связанной реализации](symbols-0935.md#sym-934382)

Комментарий исходника

```
Copies all assets in all source paths to the destination path, preserving path structure
```

<a id="sym-934773"></a>

## AssetViewUtils::MoveFolders

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 135 · prototype

```
bool AssetViewUtils::MoveFolders(const TArray<FString> & InSourcePathNames,const FString & DestPath)
```

[Разбор связанной реализации](symbols-0935.md#sym-934383)

Комментарий исходника

```
Moves all assets in all source paths to the destination path, preserving path structure
```

<a id="sym-934774"></a>

## AssetViewUtils::PrepareFoldersForDragDrop

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 143 · prototype

```
bool AssetViewUtils::PrepareFoldersForDragDrop(const TArray<FString> & SourcePathNames,TMap<FString,TArray<UObject * >> & OutSourcePathToLoadedAssets)
```

[Разбор связанной реализации](symbols-0935.md#sym-934384)

Комментарий исходника

```
A helper function for folder drag/drop which loads all assets in a path (including sub-paths) and returns the assets found

@param SourcePathNames				The paths to the folders to drag/drop
@param OutSourcePathToLoadedAssets	The map of source folder paths to assets found
```

<a id="sym-934775"></a>

## AssetViewUtils::CaptureThumbnailFromViewport

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 151 · prototype

```
void AssetViewUtils::CaptureThumbnailFromViewport(FViewport * InViewport,const TArray<FAssetData> & InAssetsToAssign)
```

[Разбор связанной реализации](symbols-0935.md#sym-934385)

Комментарий исходника

```
Capture active viewport to thumbnail and assigns that thumbnail to incoming assets

@param InViewport - viewport to sample from
@param InAssetsToAssign - assets that should receive the new thumbnail ONLY if they are assets that use GenericThumbnails
```

<a id="sym-934776"></a>

## AssetViewUtils::ClearCustomThumbnails

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 158 · prototype

```
void AssetViewUtils::ClearCustomThumbnails(const TArray<FAssetData> & InAssetsToAssign)
```

[Разбор связанной реализации](symbols-0935.md#sym-934386)

Комментарий исходника

```
Clears custom thumbnails for the selected assets

@param InAssetsToAssign - assets that should have their thumbnail cleared
```

<a id="sym-934777"></a>

## AssetViewUtils::AssetHasCustomThumbnail

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 161 · prototype

```
bool AssetViewUtils::AssetHasCustomThumbnail(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0935.md#sym-934387)

Комментарий исходника

```
Returns true if the specified asset that uses shared thumbnails has a thumbnail assigned to it
```

<a id="sym-934778"></a>

## AssetViewUtils::IsProjectFolder

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 164 · prototype

```
bool AssetViewUtils::IsProjectFolder(const FStringView InPath,const bool bIncludePlugins=false)
```

[Разбор связанной реализации](symbols-0935.md#sym-934388)

Комментарий исходника

```
Returns true if the passed-in path is a project folder
```

<a id="sym-934779"></a>

## AssetViewUtils::IsEngineFolder

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 167 · prototype

```
bool AssetViewUtils::IsEngineFolder(const FStringView InPath,const bool bIncludePlugins=false)
```

[Разбор связанной реализации](symbols-0935.md#sym-934389)

Комментарий исходника

```
Returns true if the passed-in path is a engine folder
```

<a id="sym-934780"></a>

## AssetViewUtils::IsDevelopersFolder

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 170 · prototype

```
bool AssetViewUtils::IsDevelopersFolder(const FStringView InPath)
```

[Разбор связанной реализации](symbols-0935.md#sym-934390)

Комментарий исходника

```
Returns true if the passed-in path is a developers folder
```

<a id="sym-934781"></a>

## AssetViewUtils::IsPluginFolder

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 173 · prototype

```
bool AssetViewUtils::IsPluginFolder(const FStringView InPath,EPluginLoadedFrom * OutPluginSource=nullptr)
```

[Разбор связанной реализации](symbols-0935.md#sym-934391)

Комментарий исходника

```
Returns true if the passed-in path is a plugin folder, optionally reporting where the plugin was loaded from
```

<a id="sym-934782"></a>

## AssetViewUtils::GetPluginForFolder

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 176 · prototype

```
TSharedPtr<IPlugin> AssetViewUtils::GetPluginForFolder(const FStringView InPath)
```

[Разбор связанной реализации](symbols-0935.md#sym-934392)

Комментарий исходника

```
If the passed-in path is a plugin folder, then return its associated plugin
```

<a id="sym-934783"></a>

## AssetViewUtils::GetObjectsInAssetData

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 179 · prototype

```
void AssetViewUtils::GetObjectsInAssetData(const TArray<FAssetData> & AssetList,TArray<UObject * > & OutDroppedObjects)
```

[Разбор связанной реализации](symbols-0935.md#sym-934394)

Комментарий исходника

```
Get all the objects in a list of asset data
```

<a id="sym-934784"></a>

## AssetViewUtils::IsValidFolderName

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 182 · prototype

```
bool AssetViewUtils::IsValidFolderName(const FString & FolderName,FText & Reason)
```

[Разбор связанной реализации](symbols-0935.md#sym-934395)

Комментарий исходника

```
Returns true if the supplied folder name can be used as part of a package name
```

<a id="sym-934785"></a>

## AssetViewUtils::DoesFolderExist

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 185 · prototype

```
bool AssetViewUtils::DoesFolderExist(const FString & FolderPath)
```

[Разбор связанной реализации](symbols-0935.md#sym-934396)

Комментарий исходника

```
Returns true if the path specified exists as a folder in the asset registry
```

<a id="sym-934786"></a>

## AssetViewUtils::LoadColor

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 194 · prototype

```
const TSharedPtr<FLinearColor> AssetViewUtils::LoadColor(const FString & FolderPath)
```

[Разбор связанной реализации](symbols-0935.md#sym-934397)

Комментарий исходника

```
Loads the color of this path from the config

@param FolderPath - The path to the folder
@return The color the folder should appear as, will be NULL if not customized
```

<a id="sym-934787"></a>

## AssetViewUtils::GetPathColor

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 202 · prototype

```
TOptional<FLinearColor> AssetViewUtils::GetPathColor(const FString & FolderPath)
```

[Разбор связанной реализации](symbols-0935.md#sym-934398)

Комментарий исходника

```
Returns the color of this path from the config

@param FolderPath - The path to the folder
@return The color the folder should appear as, will be invalid if not customized
```

<a id="sym-934788"></a>

## AssetViewUtils::SaveColor

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 212 · prototype

```
void AssetViewUtils::SaveColor(const FString & FolderPath,const TSharedPtr<FLinearColor> & FolderColor,bool bForceAdd=false)
```

[Разбор связанной реализации](symbols-0935.md#sym-934400)

Комментарий исходника

```
Saves the color of the path to the config

@param FolderPath - The path to the folder
@param FolderColor - The color the folder should appear as
@param bForceAdd - If true, force the color to be added for the path
```

<a id="sym-934789"></a>

## AssetViewUtils::SetPathColor

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 220 · prototype

```
void AssetViewUtils::SetPathColor(const FString & FolderPath,TOptional<FLinearColor> FolderColor)
```

[Разбор связанной реализации](symbols-0935.md#sym-934401)

Комментарий исходника

```
Saves the color of the path to the config

@param FolderPath - The path to the folder
@param FolderColor - The color the folder should appear as
```

<a id="sym-934790"></a>

## AssetViewUtils::HasCustomColors

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 228 · prototype

```
bool AssetViewUtils::HasCustomColors(TArray<FLinearColor> * OutColors=NULL)
```

[Разбор связанной реализации](symbols-0935.md#sym-934404)

Комментарий исходника

```
Checks to see if any folder has a custom color, optionally outputs them to a list

@param OutColors - If specified, returns all the custom colors being used
@return true, if custom colors are present
```

<a id="sym-934791"></a>

## AssetViewUtils::GetDefaultColor

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 231 · prototype

```
FLinearColor AssetViewUtils::GetDefaultColor()
```

[Разбор связанной реализации](symbols-0935.md#sym-934405)

Комментарий исходника

```
Gets the default color the folder should appear as
```

<a id="sym-934792"></a>

## AssetViewUtils::IsValidObjectPathForCreate

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 234 · prototype

```
bool AssetViewUtils::IsValidObjectPathForCreate(const FString & ObjectPath,FText & OutErrorMessage,bool bAllowExistingAsset=false)
```

[Разбор связанной реализации](symbols-0935.md#sym-934407)

Комментарий исходника

```
Returns true if the specified path is available for object creation
```

<a id="sym-934793"></a>

## AssetViewUtils::IsValidObjectPathForCreate

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 237 · prototype

```
bool AssetViewUtils::IsValidObjectPathForCreate(const FString & ObjectPath,const UClass * ObjectClass,FText & OutErrorMessage,bool bAllowExistingAsset=false)
```

[Разбор связанной реализации](symbols-0935.md#sym-934408)

Комментарий исходника

```
Returns true if the specified path is available for object creation
```

<a id="sym-934794"></a>

## AssetViewUtils::IsValidFolderPathForCreate

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 240 · prototype

```
bool AssetViewUtils::IsValidFolderPathForCreate(const FString & FolderPath,const FString & NewFolderName,FText & OutErrorMessage,bool bAllowExistingFolder=false)
```

[Разбор связанной реализации](symbols-0935.md#sym-934409)

Комментарий исходника

```
Returns true if the specified folder name in the specified path is available for folder creation
```

<a id="sym-934795"></a>

## AssetViewUtils::GetPackagePathWithinRoot

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 243 · prototype

```
FString AssetViewUtils::GetPackagePathWithinRoot(const FString & PackageName)
```

[Разбор связанной реализации](symbols-0935.md#sym-934410)

Комментарий исходника

```
Returns the relative path, from the workspace root, of the package
```

<a id="sym-934796"></a>

## AssetViewUtils::GetPackageLengthForCooking

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 252 · prototype

```
int32 AssetViewUtils::GetPackageLengthForCooking(const FString & PackageName,bool bIsInternalBuild,FString CookSubPath={})
```

[Разбор связанной реализации](symbols-0935.md#sym-934411)

Комментарий исходника

```
Returns the length of the computed cooked package name and path whether it's run on a build machine or locally.

@param bIsInternalBuild Whether to behave like this being used within Epic and make certain assumptions about paths
	 					   instead of using the local machine's workspace root path.
@param CookSubPath Path relative to project root e.g. Saved/Cooked/SomePlatform
```

<a id="sym-934797"></a>

## AssetViewUtils::IsValidPackageForCooking

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 255 · prototype

```
bool AssetViewUtils::IsValidPackageForCooking(const FString & PackageName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0935.md#sym-934412)

Комментарий исходника

```
Checks to see whether the path is within the size restrictions for cooking
```

<a id="sym-934798"></a>

## AssetViewUtils::GetMaxAssetPathLen

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 258 · prototype

```
int32 AssetViewUtils::GetMaxAssetPathLen()
```

[Разбор связанной реализации](symbols-0935.md#sym-934413)

Комментарий исходника

```
Gets the maximum path length for an asset package file. Changes behavior based on whether the editor experimental setting for long paths is enabled.
```

<a id="sym-934799"></a>

## AssetViewUtils::GetMaxCookPathLen

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 261 · prototype

```
int32 AssetViewUtils::GetMaxCookPathLen()
```

[Разбор связанной реализации](symbols-0935.md#sym-934414)

Комментарий исходника

```
Gets the maximum path length for a cooked file. Changes behavior based on whether the editor experimental setting for long paths is enabled.
```

<a id="sym-934800"></a>

## AssetViewUtils::SyncPackagesFromSourceControl

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 265 · prototype

```
void AssetViewUtils::SyncPackagesFromSourceControl(const TArray<FString> & PackageNames,bool bIsSyncLatestOperation)
```

[Разбор связанной реализации](symbols-0935.md#sym-934417)

Комментарий исходника

```
Syncs the specified packages from source control.
```

<a id="sym-934801"></a>

## AssetViewUtils::SyncPackagesFromSourceControl

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 268 · prototype

```
bool AssetViewUtils::SyncPackagesFromSourceControl(const TArray<FString> & PackageNames)
```

[Разбор связанной реализации](symbols-0935.md#sym-934419)

Комментарий исходника

```
Syncs the specified packages from source control.
```

<a id="sym-934802"></a>

## AssetViewUtils::SyncPathsFromSourceControl

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 271 · prototype

```
bool AssetViewUtils::SyncPathsFromSourceControl(const TArray<FString> & Paths)
```

[Разбор связанной реализации](symbols-0935.md#sym-934424)

Комментарий исходника

```
Syncs the specified paths from source control.
```

<a id="sym-934803"></a>

## AssetViewUtils::SyncRevisionFromSourceControl

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 274 · prototype

```
bool AssetViewUtils::SyncRevisionFromSourceControl(const FString & Revision)
```

[Разбор связанной реализации](symbols-0935.md#sym-934425)

Комментарий исходника

```
Syncs a specific revision from source control.
```

<a id="sym-934804"></a>

## AssetViewUtils::SyncLatestFromSourceControl

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 277 · prototype

```
bool AssetViewUtils::SyncLatestFromSourceControl()
```

[Разбор связанной реализации](symbols-0935.md#sym-934426)

Комментарий исходника

```
Syncs latest from source control.
```

<a id="sym-934805"></a>

## AssetViewUtils::ShowErrorNotifcation

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 280 · prototype

```
void AssetViewUtils::ShowErrorNotifcation(const FText & InErrorMsg)
```

[Разбор связанной реализации](symbols-0935.md#sym-934427)

Комментарий исходника

```
Show an error notification toast if the given error message is not empty
```

<a id="sym-934806"></a>

## AssetViewUtils::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 283 · prototype

```
AssetViewUtils::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAlwaysShowPath,const FString &)
```

Явное объявление · строки 283–283

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAlwaysShowPath,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-934807"></a>

## AssetViewUtils::OnAlwaysShowPath

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 284 · prototype

```
FOnAlwaysShowPath & AssetViewUtils::OnAlwaysShowPath()
```

[Разбор связанной реализации](symbols-0935.md#sym-934428)

<a id="sym-934808"></a>

## AssetViewUtils::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 288 · prototype

```
AssetViewUtils::DECLARE_MULTICAST_DELEGATE_OneParam(FOnFolderPathChanged,TArrayView<const FMovedContentFolder>)
```

Явное объявление · строки 288–288

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFolderPathChanged,TArrayView<const FMovedContentFolder>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-934809"></a>

## AssetViewUtils::OnFolderPathChanged

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 289 · prototype

```
FOnFolderPathChanged & AssetViewUtils::OnFolderPathChanged()
```

[Разбор связанной реализации](symbols-0935.md#sym-934429)

<a id="sym-934810"></a>

## AssetViewUtils::DECLARE_MULTICAST_DELEGATE

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 292 · prototype

```
AssetViewUtils::DECLARE_MULTICAST_DELEGATE(FOnSyncStart)
```

Явное объявление · строки 292–292

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSyncStart). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-934811"></a>

## AssetViewUtils::OnSyncStart

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 294 · prototype

```
FOnSyncStart & AssetViewUtils::OnSyncStart()
```

[Разбор связанной реализации](symbols-0935.md#sym-934430)

<a id="sym-934812"></a>

## AssetViewUtils::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 301 · prototype

```
AssetViewUtils::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSyncFinish,bool,const TArray<FString> *)
```

Явное объявление · строки 301–301

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSyncFinish,bool,const TArray<FString> *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-934813"></a>

## AssetViewUtils::OnSyncFinish

Source/Developer/AssetTools/Public/AssetViewUtils.h, строка 303 · prototype

```
FOnSyncFinish & AssetViewUtils::OnSyncFinish()
```

[Разбор связанной реализации](symbols-0935.md#sym-934431)

<a id="sym-934814"></a>

## FClassTypeActions_Base::GetThumbnailOverlay

Source/Developer/AssetTools/Public/ClassTypeActions_Base.h, строка 16 · function

```
TSharedPtr<class SWidget> FClassTypeActions_Base::GetThumbnailOverlay(const FAssetData & AssetData) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 16–19

```
18 Возвращает nullptr
```

<a id="sym-934815"></a>

## FCollectionAssetManagement::FCollectionAssetManagement

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 20 · prototype

```
UE_API FCollectionAssetManagement::FCollectionAssetManagement()
```

[Разбор связанной реализации](symbols-0935.md#sym-934432)

Комментарий исходника

```
Constructor
```

<a id="sym-934816"></a>

## FCollectionAssetManagement::FCollectionAssetManagement

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 21 · prototype

```
UE_API FCollectionAssetManagement::FCollectionAssetManagement(const TSharedRef<ICollectionContainer> & InCollectionContainer)
```

[Разбор связанной реализации](symbols-0935.md#sym-934433)

<a id="sym-934817"></a>

## FCollectionAssetManagement::FCollectionAssetManagement

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 22 · prototype

```
FCollectionAssetManagement::FCollectionAssetManagement(const FCollectionAssetManagement &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-934818"></a>

## FCollectionAssetManagement::~FCollectionAssetManagement

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 25 · prototype

```
UE_API FCollectionAssetManagement::~FCollectionAssetManagement()
```

[Разбор связанной реализации](symbols-0935.md#sym-934434)

Комментарий исходника

```
Destructor
```

<a id="sym-934819"></a>

## FCollectionAssetManagement::operator =

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 27 · prototype

```
FCollectionAssetManagement & FCollectionAssetManagement::operator =(const FCollectionAssetManagement &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-934820"></a>

## FCollectionAssetManagement::SetCurrentAssets

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 30 · prototype

```
UE_API void FCollectionAssetManagement::SetCurrentAssets(const TArray<FAssetData> & CurrentAssets)
```

[Разбор связанной реализации](symbols-0935.md#sym-934435)

Комментарий исходника

```
Set the assets that we are currently observing and managing the collection state of
```

<a id="sym-934821"></a>

## FCollectionAssetManagement::SetCurrentAssetPaths

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 33 · prototype

```
UE_API void FCollectionAssetManagement::SetCurrentAssetPaths(const TArray<FSoftObjectPath> & CurrentAssets)
```

[Разбор связанной реализации](symbols-0935.md#sym-934436)

Комментарий исходника

```
Set the asset paths that we are currently observing and managing the collection state of
```

<a id="sym-934822"></a>

## FCollectionAssetManagement::GetCurrentAssetCount

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 36 · prototype

```
UE_API int32 FCollectionAssetManagement::GetCurrentAssetCount() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934441)

Комментарий исходника

```
Get the number of assets in the current set
```

<a id="sym-934823"></a>

## FCollectionAssetManagement::AddCurrentAssetsToCollection

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 39 · prototype

```
UE_API void FCollectionAssetManagement::AddCurrentAssetsToCollection(FCollectionNameType InCollectionKey)
```

[Разбор связанной реализации](symbols-0935.md#sym-934437)

Комментарий исходника

```
Add the current assets to the given collection
```

<a id="sym-934824"></a>

## FCollectionAssetManagement::RemoveCurrentAssetsFromCollection

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 42 · prototype

```
UE_API void FCollectionAssetManagement::RemoveCurrentAssetsFromCollection(FCollectionNameType InCollectionKey)
```

[Разбор связанной реализации](symbols-0935.md#sym-934438)

Комментарий исходника

```
Remove the current assets from the given collection
```

<a id="sym-934825"></a>

## FCollectionAssetManagement::IsCollectionEnabled

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 45 · prototype

```
UE_API bool FCollectionAssetManagement::IsCollectionEnabled(FCollectionNameType InCollectionKey) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934439)

Комментарий исходника

```
Return whether or not the given collection should be enabled in any management UIs
```

<a id="sym-934826"></a>

## FCollectionAssetManagement::GetCollectionCheckState

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 48 · prototype

```
UE_API ECheckBoxState FCollectionAssetManagement::GetCollectionCheckState(FCollectionNameType InCollectionKey) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934440)

Комментарий исходника

```
Get the check box state the given collection should use in any management UIs
```

<a id="sym-934827"></a>

## FCollectionAssetManagement::UpdateAssetManagementState

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 52 · prototype

```
UE_API void FCollectionAssetManagement::UpdateAssetManagementState()
```

[Разбор связанной реализации](symbols-0935.md#sym-934442)

Комментарий исходника

```
Update the internal state used to track the check box status for each collection
```

<a id="sym-934828"></a>

## FCollectionAssetManagement::HandleCollectionRenamed

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 55 · prototype

```
UE_API void FCollectionAssetManagement::HandleCollectionRenamed(ICollectionContainer &,const FCollectionNameType & OriginalCollection,const FCollectionNameType & NewCollection)
```

[Разбор связанной реализации](symbols-0935.md#sym-934443)

Комментарий исходника

```
Handles an on collection renamed event
```

<a id="sym-934829"></a>

## FCollectionAssetManagement::HandleCollectionUpdated

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 58 · prototype

```
UE_API void FCollectionAssetManagement::HandleCollectionUpdated(ICollectionContainer &,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-0935.md#sym-934444)

Комментарий исходника

```
Handles an on collection updated event
```

<a id="sym-934830"></a>

## FCollectionAssetManagement::HandleCollectionDestroyed

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 61 · prototype

```
UE_API void FCollectionAssetManagement::HandleCollectionDestroyed(ICollectionContainer &,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-0935.md#sym-934445)

Комментарий исходника

```
Handles an on collection destroyed event
```

<a id="sym-934831"></a>

## FCollectionAssetManagement::HandleAssetsAddedToCollection

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 64 · prototype

```
UE_API void FCollectionAssetManagement::HandleAssetsAddedToCollection(ICollectionContainer &,const FCollectionNameType & Collection,TConstArrayView<FSoftObjectPath> AssetsAdded)
```

[Разбор связанной реализации](symbols-0935.md#sym-934446)

Комментарий исходника

```
Handles assets being added to a collection
```

<a id="sym-934832"></a>

## FCollectionAssetManagement::HandleAssetsRemovedFromCollection

Source/Developer/AssetTools/Public/CollectionAssetManagement.h, строка 67 · prototype

```
UE_API void FCollectionAssetManagement::HandleAssetsRemovedFromCollection(ICollectionContainer &,const FCollectionNameType & Collection,TConstArrayView<FSoftObjectPath> AssetsRemoved)
```

[Разбор связанной реализации](symbols-0935.md#sym-934447)

Комментарий исходника

```
Handles assets being removed from a collection
```

<a id="sym-934833"></a>

## UE::AssetTools::ExecuteFindSourceFileInExplorer

Source/Developer/AssetTools/Public/FindSourceFileInExplorer.h, строка 13 · prototype

```
void UE::AssetTools::ExecuteFindSourceFileInExplorer(TArray<FString> Filenames,TArray<FString> OverrideExtensions)
```

[Разбор связанной реализации](symbols-0935.md#sym-934448)

<a id="sym-934834"></a>

## UE::AssetTools::CanExecuteFindSourceFileInExplorer

Source/Developer/AssetTools/Public/FindSourceFileInExplorer.h, строка 14 · prototype

```
bool UE::AssetTools::CanExecuteFindSourceFileInExplorer(TArray<FString> Filenames,TArray<FString> OverrideExtensions)
```

[Разбор связанной реализации](symbols-0935.md#sym-934449)

<a id="sym-934835"></a>

## UE::AssetTools::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/AssetTools/Public/IAssetTools.h, строка 38 · prototype

```
UE::AssetTools::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPackageMigration,FPackageMigrationContext &)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPackageMigration,FPackageMigrationContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-934836"></a>

## UE::AssetTools::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/AssetTools/Public/IAssetTools.h, строка 40 · prototype

```
UE::AssetTools::DECLARE_DELEGATE_RetVal_OneParam(bool,FCanMigrateAsset,FName)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanMigrateAsset,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-934837"></a>

## UE::AssetTools::DECLARE_DELEGATE_RetVal_TwoParams

Source/Developer/AssetTools/Public/IAssetTools.h, строка 42 · prototype

```
UE::AssetTools::DECLARE_DELEGATE_RetVal_TwoParams(bool,FCanAssetBePublic,FStringView,FText *)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanAssetBePublic,FStringView,FText *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-934838"></a>

## UE::AssetTools::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/AssetTools/Public/IAssetTools.h, строка 44 · prototype

```
UE::AssetTools::DECLARE_MULTICAST_DELEGATE_TwoParams(FShouldCreateAssetsAsExternallyReferenceableForPath,FStringView,TOptional<bool> &)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FShouldCreateAssetsAsExternallyReferenceableForPath,FStringView,TOptional<bool> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-934839"></a>

## UE::AssetTools::DECLARE_DELEGATE_RetVal

Source/Developer/AssetTools/Public/IAssetTools.h, строка 46 · prototype

```
UE::AssetTools::DECLARE_DELEGATE_RetVal(bool,FShowingContentVersePath)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShowingContentVersePath). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-934840"></a>

## FAssetRenameData::FAssetRenameData

Source/Developer/AssetTools/Public/IAssetTools.h, строка 121 · function

```
FAssetRenameData::FAssetRenameData()
```

AST · строки 121–124

```
122 Инициализирует — : bOnlyFixSoftReferences(false) , bAlsoRenameLocalizedVariants(false)
124 Пустое тело функции.
```

<a id="sym-934841"></a>

## FAssetRenameData::FAssetRenameData

Source/Developer/AssetTools/Public/IAssetTools.h, строка 127 · function

```
FAssetRenameData::FAssetRenameData(const TWeakObjectPtr<UObject> & InAsset,const FString & InNewPackagePath,const FString & InNewName)
```

AST · строки 127–134

```
128 Инициализирует — : Asset(InAsset) , NewPackagePath(InNewPackagePath) , NewName(InNewName) , bOnlyFixSoftReferences(false) , bAlsoRenameLocalizedVariants(false)
133 Пустое тело функции.
```

<a id="sym-934842"></a>

## FAssetRenameData::FAssetRenameData

Source/Developer/AssetTools/Public/IAssetTools.h, строка 136 · function

```
FAssetRenameData::FAssetRenameData(const TWeakObjectPtr<UObject> & InAsset,const FString & InNewPackagePath,const FString & InNewName,bool bInOnlyFixSoftReferences,bool bInAlsoRenameLocalizedVariants)
```

AST · строки 136–143

```
137 Инициализирует — : Asset(InAsset) , NewPackagePath(InNewPackagePath) , NewName(InNewName) , bOnlyFixSoftReferences(bInOnlyFixSoftReferences) , bAlsoRenameLocalizedVariants(bInAlsoRenameLocalizedVariants)
142 Пустое тело функции.
```

<a id="sym-934843"></a>

## FAssetRenameData::FAssetRenameData

Source/Developer/AssetTools/Public/IAssetTools.h, строка 145 · function

```
FAssetRenameData::FAssetRenameData(const FSoftObjectPath & InOldObjectPath,const FSoftObjectPath & InNewObjectPath,bool bInOnlyFixSoftReferences=false,bool bInAlsoRenameLocalizedVariants=false)
```

AST · строки 145–151

```
146 Инициализирует — : OldObjectPath(InOldObjectPath) , NewObjectPath(InNewObjectPath) , bOnlyFixSoftReferences(bInOnlyFixSoftReferences) , bAlsoRenameLocalizedVariants(bInAlsoRenameLocalizedVariants)
150 Пустое тело функции.
```

<a id="sym-934844"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Source/Developer/AssetTools/Public/IAssetTools.h, строка 154 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FAdvancedCopyCompletedEvent,bool,bSuccess,const TArray<FAssetRenameData> &,AllCopiedAssets)
```

Явное объявление · строки 154–154

```
Объявляет одноадресный делегат. Аргументы объявления — (FAdvancedCopyCompletedEvent,bool,bSuccess,const TArray<FAssetRenameData> &,AllCopiedAssets). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-934845"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/AssetTools/Public/IAssetTools.h, строка 156 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FAssetPostRenameEvent,const TArray<FAssetRenameData> &)
```

Явное объявление · строки 156–156

```
Объявляет многоадресный делегат. Аргументы объявления — (FAssetPostRenameEvent,const TArray<FAssetRenameData> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-934846"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Developer/AssetTools/Public/IAssetTools.h, строка 157 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FIsNameAllowed,const FString &,FText *)
```

Явное объявление · строки 157–157

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsNameAllowed,const FString &,FText *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-934847"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Developer/AssetTools/Public/IAssetTools.h, строка 158 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FIsObjectPathAllowed,const FString &,FText *)
```

Явное объявление · строки 158–158

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsObjectPathAllowed,const FString &,FText *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-934848"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/AssetTools/Public/IAssetTools.h, строка 159 · prototype

```
DECLARE_DELEGATE_OneParam(FSanitizeName,FString &)
```

Явное объявление · строки 159–159

```
Объявляет одноадресный делегат. Аргументы объявления — (FSanitizeName,FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-934849"></a>

## FAdvancedAssetCategory::FAdvancedAssetCategory

Source/Developer/AssetTools/Public/IAssetTools.h, строка 166 · function

```
FAdvancedAssetCategory::FAdvancedAssetCategory(EAssetTypeCategories::Type InCategoryType,FText InCategoryName)
```

AST · строки 166–170

```
167 Инициализирует — : CategoryType(InCategoryType) , CategoryName(InCategoryName)
169 Пустое тело функции.
```

<a id="sym-934850"></a>

## FAdvancedCopyParams::GENERATED_USTRUCT_BODY

Source/Developer/AssetTools/Public/IAssetTools.h, строка 176 · prototype

```
FAdvancedCopyParams::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-934851"></a>

## FAdvancedCopyParams::GetSelectedPackageNames

Source/Developer/AssetTools/Public/IAssetTools.h, строка 185 · function

```
const TArray<FName> & FAdvancedCopyParams::GetSelectedPackageNames() const
```

Границы Ctags · строки 185–188

```
187 Возвращает SelectedPackageOrFolderNames
```

<a id="sym-934852"></a>

## FAdvancedCopyParams::GetSelectedPackageOrFolderNames

Source/Developer/AssetTools/Public/IAssetTools.h, строка 190 · function

```
const TArray<FName> & FAdvancedCopyParams::GetSelectedPackageOrFolderNames() const
```

Границы Ctags · строки 190–193

```
192 Возвращает SelectedPackageOrFolderNames
```

<a id="sym-934853"></a>

## FAdvancedCopyParams::GetDropLocationForAdvancedCopy

Source/Developer/AssetTools/Public/IAssetTools.h, строка 195 · function

```
const FString & FAdvancedCopyParams::GetDropLocationForAdvancedCopy() const
```

Границы Ctags · строки 195–198

```
197 Возвращает DropLocationForAdvancedCopy
```

<a id="sym-934854"></a>

## FAdvancedCopyParams::GetCustomizationsToUse

Source/Developer/AssetTools/Public/IAssetTools.h, строка 200 · function

```
const TArray<UAdvancedCopyCustomization * > & FAdvancedCopyParams::GetCustomizationsToUse() const
```

Границы Ctags · строки 200–203

```
202 Возвращает CustomizationsToUse
```

<a id="sym-934855"></a>

## FAdvancedCopyParams::AddCustomization

Source/Developer/AssetTools/Public/IAssetTools.h, строка 205 · function

```
void FAdvancedCopyParams::AddCustomization(UAdvancedCopyCustomization * InCustomization)
```

Передаёт управление CustomizationsToUse.Add с аргументами InCustomization. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает CustomizationsToUse.Add(InCustomization)
```

<a id="sym-934856"></a>

## FAdvancedCopyParams::FAdvancedCopyParams

Source/Developer/AssetTools/Public/IAssetTools.h, строка 210 · function

```
FAdvancedCopyParams::FAdvancedCopyParams(TArray<FName> InSelectedPackageOrFolderNames,FString InDropLocationForAdvancedCopy)
```

AST · строки 210–218

```
211 Инициализирует — : bShouldForceSave(false) , bCopyOverAllDestinationOverlaps(true) , bShouldSuppressUI(false) , bShouldCheckForDependencies(true) , SelectedPackageOrFolderNames(InSelectedPackageOrFolderNames) , DropLocationForAdvancedCopy(InDropLocationForAdvancedCopy)
217 Пустое тело функции.
```

<a id="sym-934857"></a>

## FAdvancedCopyParams::FAdvancedCopyParams

Source/Developer/AssetTools/Public/IAssetTools.h, строка 220 · function

```
FAdvancedCopyParams::FAdvancedCopyParams()
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-934858"></a>

## FMigrationOptions::FMigrationOptions

Source/Developer/AssetTools/Public/IAssetTools.h, строка 261 · function

```
FMigrationOptions::FMigrationOptions()
```

AST · строки 261–265

```
262 Инициализирует — : bPrompt(false) , bIgnoreDependencies(false) , AssetConflict(EAssetMigrationConflict::Skip)
265 Пустое тело функции.
```

<a id="sym-934859"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Source/Developer/AssetTools/Public/IAssetTools.h, строка 278 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FAssetCreateCompleteDynamic,UFactory *,Factory,UObject *,NewObject)
```

Явное объявление · строки 278–278

```
Объявляет одноадресный делегат. Аргументы объявления — (FAssetCreateCompleteDynamic,UFactory *,Factory,UObject *,NewObject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-934860"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Developer/AssetTools/Public/IAssetTools.h, строка 279 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FAssetCreateCancelledDynamic,UFactory *,Factory)
```

Явное объявление · строки 279–279

```
Объявляет одноадресный делегат. Аргументы объявления — (FAssetCreateCancelledDynamic,UFactory *,Factory). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-934861"></a>

## DECLARE_DELEGATE_TwoParams

Source/Developer/AssetTools/Public/IAssetTools.h, строка 280 · prototype

```
DECLARE_DELEGATE_TwoParams(FAssetCreateComplete,UFactory *,UObject *)
```

Явное объявление · строки 280–280

```
Объявляет одноадресный делегат. Аргументы объявления — (FAssetCreateComplete,UFactory *,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-934862"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/AssetTools/Public/IAssetTools.h, строка 281 · prototype

```
DECLARE_DELEGATE_OneParam(FAssetCreateCancelled,UFactory *)
```

Явное объявление · строки 281–281

```
Объявляет одноадресный делегат. Аргументы объявления — (FAssetCreateCancelled,UFactory *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-934863"></a>

## IAssetTools::Get

Source/Developer/AssetTools/Public/IAssetTools.h, строка 288 · prototype

```
IAssetTools & IAssetTools::Get()
```

[Разбор связанной реализации](symbols-0934.md#sym-933960)

<a id="sym-934864"></a>

## IAssetTools::DECLARE_DELEGATE

Source/Developer/AssetTools/Public/IAssetTools.h, строка 290 · prototype

```
IAssetTools::DECLARE_DELEGATE(FOnAssetsDiscovered)
```

Явное объявление · строки 290–290

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetsDiscovered). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-934865"></a>

## IAssetTools::RegisterAssetTypeActions

Source/Developer/AssetTools/Public/IAssetTools.h, строка 293 · prototype

```
void IAssetTools::RegisterAssetTypeActions(const TSharedRef<IAssetTypeActions> & NewActions)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934866"></a>

## IAssetTools::UnregisterAssetTypeActions

Source/Developer/AssetTools/Public/IAssetTools.h, строка 296 · prototype

```
void IAssetTools::UnregisterAssetTypeActions(const TSharedRef<IAssetTypeActions> & ActionsToRemove)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934867"></a>

## IAssetTools::GetAssetTypeActionsList

Source/Developer/AssetTools/Public/IAssetTools.h, строка 299 · prototype

```
void IAssetTools::GetAssetTypeActionsList(TArray<TWeakPtr<IAssetTypeActions>> & OutAssetTypeActionsList) const
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934868"></a>

## IAssetTools::GetAssetTypeActionsForClass

Source/Developer/AssetTools/Public/IAssetTools.h, строка 302 · prototype

```
TWeakPtr<IAssetTypeActions> IAssetTools::GetAssetTypeActionsForClass(const UClass * Class) const
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934869"></a>

## IAssetTools::GetLocalizedAssetTools

Source/Developer/AssetTools/Public/IAssetTools.h, строка 304 · prototype

```
TSharedPtr<ILocalizedAssetTools> IAssetTools::GetLocalizedAssetTools() const
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934870"></a>

## IAssetTools::CanLocalize

Source/Developer/AssetTools/Public/IAssetTools.h, строка 306 · prototype

```
bool IAssetTools::CanLocalize(const UClass * Class) const
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934871"></a>

## IAssetTools::GetTypeColor

Source/Developer/AssetTools/Public/IAssetTools.h, строка 308 · prototype

```
TOptional<FLinearColor> IAssetTools::GetTypeColor(const UClass * Class) const
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934872"></a>

## IAssetTools::GetAssetTypeActionsListForClass

Source/Developer/AssetTools/Public/IAssetTools.h, строка 311 · prototype

```
TArray<TWeakPtr<IAssetTypeActions>> IAssetTools::GetAssetTypeActionsListForClass(const UClass * Class) const
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934873"></a>

## IAssetTools::RegisterAdvancedAssetCategory

Source/Developer/AssetTools/Public/IAssetTools.h, строка 317 · prototype

```
EAssetTypeCategories::Type IAssetTools::RegisterAdvancedAssetCategory(FName CategoryKey,FText CategoryDisplayName)
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934874"></a>

## IAssetTools::FindAdvancedAssetCategory

Source/Developer/AssetTools/Public/IAssetTools.h, строка 320 · prototype

```
EAssetTypeCategories::Type IAssetTools::FindAdvancedAssetCategory(FName CategoryKey) const
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934875"></a>

## IAssetTools::GetAllAdvancedAssetCategories

Source/Developer/AssetTools/Public/IAssetTools.h, строка 323 · prototype

```
void IAssetTools::GetAllAdvancedAssetCategories(TArray<FAdvancedAssetCategory> & OutCategoryList) const
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934876"></a>

## IAssetTools::RegisterClassTypeActions

Source/Developer/AssetTools/Public/IAssetTools.h, строка 326 · prototype

```
void IAssetTools::RegisterClassTypeActions(const TSharedRef<IClassTypeActions> & NewActions)
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934877"></a>

## IAssetTools::UnregisterClassTypeActions

Source/Developer/AssetTools/Public/IAssetTools.h, строка 329 · prototype

```
void IAssetTools::UnregisterClassTypeActions(const TSharedRef<IClassTypeActions> & ActionsToRemove)
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934878"></a>

## IAssetTools::GetClassTypeActionsList

Source/Developer/AssetTools/Public/IAssetTools.h, строка 332 · prototype

```
void IAssetTools::GetClassTypeActionsList(TArray<TWeakPtr<IClassTypeActions>> & OutClassTypeActionsList) const
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934879"></a>

## IAssetTools::GetClassTypeActionsForClass

Source/Developer/AssetTools/Public/IAssetTools.h, строка 335 · prototype

```
TWeakPtr<IClassTypeActions> IAssetTools::GetClassTypeActionsForClass(UClass * Class) const
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934880"></a>

## IAssetTools::CreateAsset

Source/Developer/AssetTools/Public/IAssetTools.h, строка 349 · prototype

```
UObject * IAssetTools::CreateAsset(const FString & AssetName,const FString & PackagePath,UClass * AssetClass,UFactory * Factory,FName CallingContext=NAME_None,bool bOverwriteExisting=false)
```

Явное объявление · строки 349–349

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934881"></a>

## IAssetTools::CreateAssetAsync

Source/Developer/AssetTools/Public/IAssetTools.h, строка 365 · function

```
bool IAssetTools::CreateAssetAsync(const FString & AssetName,const FString & PackagePath,UClass * AssetClass,UFactory * Factory,FAssetCreateCompleteDynamic OnComplete,FAssetCreateCancelledDynamic OnCancelled,FName CallingContext=NAME_None,bool bOverwriteExisting=false)
```

AST · строки 365–377

```
367 Возвращает CreateAssetAsync( AssetName, PackagePath, AssetClass, Factory, FAssetCreateComplete::CreateLambda([OnComplete](UFactory* Factory, UObject* NewObject) { OnComplete.ExecuteIfBound(Factory, NewObject); }), FAssetCreateCancelled::CreateLambda([OnCancelled](UFactory* Factory) { OnCancelled.ExecuteIfBound(Factory); }), CallingContext, bOverwriteExisting )
```

<a id="sym-934882"></a>

## IAssetTools::CreateAssetAsync::__anon01d1e3380102

Source/Developer/AssetTools/Public/IAssetTools.h, строка 372 · function

```
IAssetTools::CreateAssetAsync::__anon01d1e3380102(UFactory* Factory, UObject* NewObject)
```

Лямбда AST · строки 372–372

```
372 Захват лямбды — [OnComplete]
372 Вызывает OnComplete.ExecuteIfBound(Factory, NewObject)
```

<a id="sym-934883"></a>

## IAssetTools::CreateAssetAsync::__anon01d1e3380202

Source/Developer/AssetTools/Public/IAssetTools.h, строка 373 · function

```
IAssetTools::CreateAssetAsync::__anon01d1e3380202(UFactory* Factory)
```

Лямбда AST · строки 373–373

```
373 Захват лямбды — [OnCancelled]
373 Вызывает OnCancelled.ExecuteIfBound(Factory)
```

<a id="sym-934884"></a>

## IAssetTools::CreateAssetAsync

Source/Developer/AssetTools/Public/IAssetTools.h, строка 379 · prototype

```
bool IAssetTools::CreateAssetAsync(const FString & AssetName,const FString & PackagePath,UClass * AssetClass,UFactory * Factory,FAssetCreateComplete OnComplete=FAssetCreateComplete (),FAssetCreateCancelled OnCancelled=FAssetCreateCancelled (),FName CallingContext=NAME_None,bool bOverwriteExisting=false)
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934885"></a>

## IAssetTools::CreateAssetsFrom

Source/Developer/AssetTools/Public/IAssetTools.h, строка 389 · prototype

```
void IAssetTools::CreateAssetsFrom(TConstArrayView<UObject * > SourceObjects,UClass * CreateAssetType,const FString & DefaultSuffix,TFunctionRef<UFactory * (UObject *)> FactoryConstructor,FName CallingContext=NAME_None)
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934886"></a>

## IAssetTools::CreateAssetsFrom

Source/Developer/AssetTools/Public/IAssetTools.h, строка 400 · function

```
void IAssetTools::CreateAssetsFrom(TConstArrayView<SourceObjectType * > SourceObjects,UClass * CreateAssetType,const FString & DefaultSuffix,TFunctionRef<UFactory * (SourceObjectType *)> FactoryConstructor,FName CallingContext=NAME_None)
```

AST · строки 400–403

```
402 Вызывает CreateAssetsFrom(TConstArrayView<UObject*>(reinterpret_cast<UObject* const*>(SourceObjects.GetData()), SourceObjects.Num()), CreateAssetType, DefaultSuffix, [FactoryConstructor](UObject* SourceObject){ return FactoryConstructor(Cast<SourceObjectType>(SourceObject)); }, CallingContext)
```

<a id="sym-934887"></a>

## IAssetTools::CreateAssetsFrom::__anon01d1e3380302

Source/Developer/AssetTools/Public/IAssetTools.h, строка 402 · function

```
IAssetTools::CreateAssetsFrom::__anon01d1e3380302(UObject* SourceObject)
```

Лямбда AST · строки 402–402

```
402 Захват лямбды — [FactoryConstructor]
402 Возвращает FactoryConstructor(Cast<SourceObjectType>(SourceObject))
```

<a id="sym-934888"></a>

## IAssetTools::CreateAssetWithDialog

Source/Developer/AssetTools/Public/IAssetTools.h, строка 407 · prototype

```
UObject * IAssetTools::CreateAssetWithDialog(const FString & AssetName,const FString & PackagePath,UClass * AssetClass,UFactory * Factory,FName CallingContext=NAME_None,const bool bCallConfigureProperties=true)
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934889"></a>

## IAssetTools::CreateAssetWithDialog

Source/Developer/AssetTools/Public/IAssetTools.h, строка 410 · prototype

```
UObject * IAssetTools::CreateAssetWithDialog(UClass * AssetClass,UFactory * Factory,FName CallingContext=NAME_None)
```

Явное объявление · строки 410–410

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934890"></a>

## IAssetTools::CreateAssetWithDialogAsync

Source/Developer/AssetTools/Public/IAssetTools.h, строка 417 · function

```
bool IAssetTools::CreateAssetWithDialogAsync(const FString & AssetName,const FString & PackagePath,UClass * AssetClass,UFactory * Factory,FAssetCreateCompleteDynamic OnComplete,FAssetCreateCancelledDynamic OnCancelled,FName CallingContext=NAME_None)
```

AST · строки 417–428

```
419 Возвращает CreateAssetWithDialogAsync( AssetName, PackagePath, AssetClass, Factory, FAssetCreateComplete::CreateLambda([OnComplete](UFactory* Factory, UObject* NewObject) { OnComplete.ExecuteIfBound(Factory, NewObject); }), FAssetCreateCancelled::CreateLambda([OnCancelled](UFactory* Factory) { OnCancelled.ExecuteIfBound(Factory); }), CallingContext )
```

<a id="sym-934891"></a>

## IAssetTools::CreateAssetWithDialogAsync::__anon01d1e3380402

Source/Developer/AssetTools/Public/IAssetTools.h, строка 424 · function

```
IAssetTools::CreateAssetWithDialogAsync::__anon01d1e3380402(UFactory* Factory, UObject* NewObject)
```

Лямбда AST · строки 424–424

```
424 Захват лямбды — [OnComplete]
424 Вызывает OnComplete.ExecuteIfBound(Factory, NewObject)
```

<a id="sym-934892"></a>

## IAssetTools::CreateAssetWithDialogAsync::__anon01d1e3380502

Source/Developer/AssetTools/Public/IAssetTools.h, строка 425 · function

```
IAssetTools::CreateAssetWithDialogAsync::__anon01d1e3380502(UFactory* Factory)
```

Лямбда AST · строки 425–425

```
425 Захват лямбды — [OnCancelled]
425 Вызывает OnCancelled.ExecuteIfBound(Factory)
```

<a id="sym-934893"></a>

## IAssetTools::CreateAssetWithDialogAsync

Source/Developer/AssetTools/Public/IAssetTools.h, строка 430 · prototype

```
bool IAssetTools::CreateAssetWithDialogAsync(const FString & AssetName,const FString & PackagePath,UClass * AssetClass,UFactory * Factory,FAssetCreateComplete OnComplete=FAssetCreateComplete (),FAssetCreateCancelled OnCancelled=FAssetCreateCancelled (),FName CallingContext=NAME_None)
```

Явное объявление · строки 430–430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934894"></a>

## IAssetTools::CreateAssetWithDialogAsync

Source/Developer/AssetTools/Public/IAssetTools.h, строка 436 · prototype

```
bool IAssetTools::CreateAssetWithDialogAsync(UClass * AssetClass,UFactory * Factory,FAssetCreateComplete OnComplete=FAssetCreateComplete (),FAssetCreateCancelled OnCancelled=FAssetCreateCancelled (),FName CallingContext=NAME_None)
```

Явное объявление · строки 436–436

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934895"></a>

## IAssetTools::DuplicateAssetWithDialog

Source/Developer/AssetTools/Public/IAssetTools.h, строка 440 · prototype

```
UObject * IAssetTools::DuplicateAssetWithDialog(const FString & AssetName,const FString & PackagePath,UObject * OriginalObject)
```

Явное объявление · строки 440–440

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934896"></a>

## IAssetTools::DuplicateAssetWithDialogAndTitle

Source/Developer/AssetTools/Public/IAssetTools.h, строка 447 · prototype

```
UObject * IAssetTools::DuplicateAssetWithDialogAndTitle(const FString & AssetName,const FString & PackagePath,UObject * OriginalObject,FText DialogTitle)
```

Явное объявление · строки 447–447

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934897"></a>

## IAssetTools::DuplicateAsset

Source/Developer/AssetTools/Public/IAssetTools.h, строка 451 · prototype

```
UObject * IAssetTools::DuplicateAsset(const FString & AssetName,const FString & PackagePath,UObject * OriginalObject)
```

Явное объявление · строки 451–451

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934898"></a>

## IAssetTools::SetCreateAssetsAsExternallyReferenceable

Source/Developer/AssetTools/Public/IAssetTools.h, строка 454 · prototype

```
void IAssetTools::SetCreateAssetsAsExternallyReferenceable(bool bValue)
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934899"></a>

## IAssetTools::GetCreateAssetsAsExternallyReferenceable

Source/Developer/AssetTools/Public/IAssetTools.h, строка 457 · prototype

```
bool IAssetTools::GetCreateAssetsAsExternallyReferenceable()
```

Явное объявление · строки 457–457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934900"></a>

## IAssetTools::ShouldCreateAssetsAsExternallyReferenceableForPath

Source/Developer/AssetTools/Public/IAssetTools.h, строка 460 · prototype

```
bool IAssetTools::ShouldCreateAssetsAsExternallyReferenceableForPath(const FStringView AssetPath) const
```

Явное объявление · строки 460–460

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934901"></a>

## IAssetTools::GetOnShouldCreateAssetsAsExternallyReferenceableForPath

Source/Developer/AssetTools/Public/IAssetTools.h, строка 463 · prototype

```
UE::AssetTools::FShouldCreateAssetsAsExternallyReferenceableForPath & IAssetTools::GetOnShouldCreateAssetsAsExternallyReferenceableForPath()
```

Явное объявление · строки 463–463

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934902"></a>

## IAssetTools::IsDiscoveringAssetsInProgress

Source/Developer/AssetTools/Public/IAssetTools.h, строка 466 · prototype

```
bool IAssetTools::IsDiscoveringAssetsInProgress() const
```

Явное объявление · строки 466–466

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934903"></a>

## IAssetTools::OpenDiscoveringAssetsDialog

Source/Developer/AssetTools/Public/IAssetTools.h, строка 469 · prototype

```
void IAssetTools::OpenDiscoveringAssetsDialog(const FOnAssetsDiscovered & InOnAssetsDiscovered)
```

Явное объявление · строки 469–469

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934904"></a>

## IAssetTools::RenameAssets

Source/Developer/AssetTools/Public/IAssetTools.h, строка 473 · prototype

```
bool IAssetTools::RenameAssets(const TArray<FAssetRenameData> & AssetsAndNames)
```

Явное объявление · строки 473–473

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934905"></a>

## IAssetTools::RenameAssetsWithDialog

Source/Developer/AssetTools/Public/IAssetTools.h, строка 477 · prototype

```
EAssetRenameResult IAssetTools::RenameAssetsWithDialog(const TArray<FAssetRenameData> & AssetsAndNames,bool bAutoCheckout=false)
```

Явное объявление · строки 477–477

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934906"></a>

## IAssetTools::FindSoftReferencesToObject

Source/Developer/AssetTools/Public/IAssetTools.h, строка 481 · prototype

```
void IAssetTools::FindSoftReferencesToObject(FSoftObjectPath TargetObject,TArray<UObject * > & ReferencingObjects)
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934907"></a>

## IAssetTools::FindSoftReferencesToObjects

Source/Developer/AssetTools/Public/IAssetTools.h, строка 484 · prototype

```
void IAssetTools::FindSoftReferencesToObjects(const TArray<FSoftObjectPath> & TargetObjects,TMap<FSoftObjectPath,TArray<UObject * >> & ReferencingObjects)
```

Явное объявление · строки 484–484

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934908"></a>

## IAssetTools::RenameReferencingSoftObjectPaths

Source/Developer/AssetTools/Public/IAssetTools.h, строка 493 · prototype

```
void IAssetTools::RenameReferencingSoftObjectPaths(const TArray<UPackage * > PackagesToCheck,const TMap<FSoftObjectPath,FSoftObjectPath> & AssetRedirectorMap)
```

Явное объявление · строки 493–493

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934909"></a>

## IAssetTools::OnAssetPostRename

Source/Developer/AssetTools/Public/IAssetTools.h, строка 496 · prototype

```
FAssetPostRenameEvent & IAssetTools::OnAssetPostRename()
```

Явное объявление · строки 496–496

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934910"></a>

## IAssetTools::ImportAssetsWithDialog

Source/Developer/AssetTools/Public/IAssetTools.h, строка 505 · prototype

```
TArray<UObject * > IAssetTools::ImportAssetsWithDialog(const FString & DestinationPath)
```

Явное объявление · строки 505–505

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934911"></a>

## IAssetTools::ImportAssetsWithDialogAsync

Source/Developer/AssetTools/Public/IAssetTools.h, строка 513 · prototype

```
void IAssetTools::ImportAssetsWithDialogAsync(const FString & DestinationPath)
```

Явное объявление · строки 513–513

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934912"></a>

## IAssetTools::ImportAssets

Source/Developer/AssetTools/Public/IAssetTools.h, строка 525 · prototype

```
TArray<UObject * > IAssetTools::ImportAssets(const TArray<FString> & Files,const FString & DestinationPath,UFactory * ChosenFactory=NULL,bool bSyncToBrowser=true,TArray<TPair<FString,FString>> * FilesAndDestinations=nullptr,bool bAllowAsyncImport=false,bool bSceneImport=false) const
```

Явное объявление · строки 525–525

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934913"></a>

## IAssetTools::ImportAssetsAutomated

Source/Developer/AssetTools/Public/IAssetTools.h, строка 534 · prototype

```
TArray<UObject * > IAssetTools::ImportAssetsAutomated(const UAutomatedAssetImportData * ImportData)
```

Явное объявление · строки 534–534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934914"></a>

## IAssetTools::ImportAssetTasks

Source/Developer/AssetTools/Public/IAssetTools.h, строка 542 · prototype

```
void IAssetTools::ImportAssetTasks(const TArray<UAssetImportTask * > & ImportTasks)
```

Явное объявление · строки 542–542

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934915"></a>

## IAssetTools::ExportAssets

Source/Developer/AssetTools/Public/IAssetTools.h, строка 551 · prototype

```
void IAssetTools::ExportAssets(const TArray<FString> & AssetsToExport,const FString & ExportPath)
```

Явное объявление · строки 551–551

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934916"></a>

## IAssetTools::ExportAssets

Source/Developer/AssetTools/Public/IAssetTools.h, строка 559 · prototype

```
void IAssetTools::ExportAssets(const TArray<UObject * > & AssetsToExport,const FString & ExportPath) const
```

Явное объявление · строки 559–559

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934917"></a>

## IAssetTools::ExportAssetsWithCleanFilename

Source/Developer/AssetTools/Public/IAssetTools.h, строка 567 · prototype

```
void IAssetTools::ExportAssetsWithCleanFilename(const TArray<UObject * > & AssetsToExport,const FString & ExportPath) const
```

Явное объявление · строки 567–567

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934918"></a>

## IAssetTools::ExportAssetsWithDialog

Source/Developer/AssetTools/Public/IAssetTools.h, строка 576 · prototype

```
void IAssetTools::ExportAssetsWithDialog(const TArray<FString> & AssetsToExport,bool bPromptForIndividualFilenames)
```

Явное объявление · строки 576–576

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934919"></a>

## IAssetTools::ExportAssetsWithDialog

Source/Developer/AssetTools/Public/IAssetTools.h, строка 584 · prototype

```
void IAssetTools::ExportAssetsWithDialog(const TArray<UObject * > & AssetsToExport,bool bPromptForIndividualFilenames)
```

Явное объявление · строки 584–584

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934920"></a>

## IAssetTools::CanExportAssets

Source/Developer/AssetTools/Public/IAssetTools.h, строка 592 · prototype

```
bool IAssetTools::CanExportAssets(const TArray<FAssetData> & AssetsToExport) const
```

Явное объявление · строки 592–592

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934921"></a>

## IAssetTools::CreateUniqueAssetName

Source/Developer/AssetTools/Public/IAssetTools.h, строка 596 · prototype

```
void IAssetTools::CreateUniqueAssetName(const FString & InBasePackageName,const FString & InSuffix,FString & OutPackageName,FString & OutAssetName)
```

Явное объявление · строки 596–596

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934922"></a>

## IAssetTools::AssetUsesGenericThumbnail

Source/Developer/AssetTools/Public/IAssetTools.h, строка 599 · prototype

```
bool IAssetTools::AssetUsesGenericThumbnail(const FAssetData & AssetData) const
```

Явное объявление · строки 599–599

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934923"></a>

## IAssetTools::DiffAgainstDepot

Source/Developer/AssetTools/Public/IAssetTools.h, строка 609 · prototype

```
void IAssetTools::DiffAgainstDepot(UObject * InObject,const FString & InPackagePath,const FString & InPackageName) const
```

Явное объявление · строки 609–609

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934924"></a>

## IAssetTools::DiffAssets

Source/Developer/AssetTools/Public/IAssetTools.h, строка 613 · prototype

```
void IAssetTools::DiffAssets(UObject * OldAsset,UObject * NewAsset,const struct FRevisionInfo & OldRevision,const struct FRevisionInfo & NewRevision) const
```

Явное объявление · строки 613–613

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934925"></a>

## IAssetTools::DumpAssetToTempFile

Source/Developer/AssetTools/Public/IAssetTools.h, строка 616 · prototype

```
FString IAssetTools::DumpAssetToTempFile(UObject * Asset) const
```

Явное объявление · строки 616–616

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934926"></a>

## IAssetTools::CreateDiffProcess

Source/Developer/AssetTools/Public/IAssetTools.h, строка 627 · prototype

```
bool IAssetTools::CreateDiffProcess(const FString & DiffCommand,const FString & OldTextFilename,const FString & NewTextFilename,const FString & DiffArgs=FString ("")) const
```

Явное объявление · строки 627–627

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934927"></a>

## IAssetTools::MigratePackages

Source/Developer/AssetTools/Public/IAssetTools.h, строка 630 · prototype

```
void IAssetTools::MigratePackages(const TArray<FName> & PackageNamesToMigrate) const
```

Явное объявление · строки 630–630

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934928"></a>

## IAssetTools::MigratePackages

Source/Developer/AssetTools/Public/IAssetTools.h, строка 634 · prototype

```
void IAssetTools::MigratePackages(const TArray<FName> & PackageNamesToMigrate,const FString & DestinationPath,const struct FMigrationOptions & Options=FMigrationOptions ()) const
```

Явное объявление · строки 634–634

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934929"></a>

## IAssetTools::MigratePackages

Source/Developer/AssetTools/Public/IAssetTools.h, строка 637 · prototype

```
void IAssetTools::MigratePackages(const TArray<FName> & PackageNamesToMigrate,const FString & DestinationPath,TSet<FName> AllDependenciesToMigrate,TSet<FName> ExcludedDependencies,const struct FMigrationOptions & Options=FMigrationOptions ()) const
```

Явное объявление · строки 637–637

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934930"></a>

## IAssetTools::BuildMigrateDependencies

Source/Developer/AssetTools/Public/IAssetTools.h, строка 640 · prototype

```
void IAssetTools::BuildMigrateDependencies(const TArray<FName> & PackageNamesToMigrate,TSet<FName> & OutAllDependenciesToMigrate,TSet<FName> & OutExcludedDependencies) const
```

Явное объявление · строки 640–640

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934931"></a>

## IAssetTools::GetOnPackageMigration

Source/Developer/AssetTools/Public/IAssetTools.h, строка 646 · prototype

```
UE::AssetTools::FOnPackageMigration & IAssetTools::GetOnPackageMigration()
```

Явное объявление · строки 646–646

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934932"></a>

## IAssetTools::BeginAdvancedCopyPackages

Source/Developer/AssetTools/Public/IAssetTools.h, строка 649 · prototype

```
void IAssetTools::BeginAdvancedCopyPackages(const TArray<FName> & InputNamesToCopy,const FString & TargetPath) const
```

Явное объявление · строки 649–649

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934933"></a>

## IAssetTools::BeginAdvancedCopyPackages

Source/Developer/AssetTools/Public/IAssetTools.h, строка 652 · prototype

```
void IAssetTools::BeginAdvancedCopyPackages(const TArray<FName> & InputNamesToCopy,const FString & TargetPath,const FAdvancedCopyCompletedEvent & OnCopyComplete) const
```

Явное объявление · строки 652–652

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934934"></a>

## IAssetTools::FixupReferencers

Source/Developer/AssetTools/Public/IAssetTools.h, строка 658 · prototype

```
void IAssetTools::FixupReferencers(const TArray<UObjectRedirector * > & Objects,bool bCheckoutDialogPrompt=true,ERedirectFixupMode FixupMode=ERedirectFixupMode::DeleteFixedUpRedirectors) const
```

Явное объявление · строки 658–658

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934935"></a>

## IAssetTools::IsFixupReferencersInProgress

Source/Developer/AssetTools/Public/IAssetTools.h, строка 661 · prototype

```
bool IAssetTools::IsFixupReferencersInProgress() const
```

Явное объявление · строки 661–661

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934936"></a>

## IAssetTools::ExpandDirectories

Source/Developer/AssetTools/Public/IAssetTools.h, строка 664 · prototype

```
void IAssetTools::ExpandDirectories(const TArray<FString> & Files,const FString & DestinationPath,TArray<TPair<FString,FString>> & FilesAndDestinations) const
```

Явное объявление · строки 664–664

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934937"></a>

## IAssetTools::AdvancedCopyPackages

Source/Developer/AssetTools/Public/IAssetTools.h, строка 667 · prototype

```
bool IAssetTools::AdvancedCopyPackages(const FAdvancedCopyParams & CopyParams,const TArray<TMap<FString,FString>> & PackagesAndDestinations) const
```

Явное объявление · строки 667–667

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934938"></a>

## IAssetTools::AdvancedCopyPackages

Source/Developer/AssetTools/Public/IAssetTools.h, строка 670 · prototype

```
bool IAssetTools::AdvancedCopyPackages(const TMap<FString,FString> & SourceAndDestPackages,const bool bForceAutosave=false,const bool bCopyOverAllDestinationOverlaps=true,FDuplicatedObjects * OutDuplicatedObjects=nullptr,EMessageSeverity::Type NotificationSeverityFilter=EMessageSeverity::Info) const
```

Явное объявление · строки 670–670

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934939"></a>

## IAssetTools::GenerateAdvancedCopyDestinations

Source/Developer/AssetTools/Public/IAssetTools.h, строка 673 · prototype

```
void IAssetTools::GenerateAdvancedCopyDestinations(FAdvancedCopyParams & InParams,const TArray<FName> & InPackageNamesToCopy,const UAdvancedCopyCustomization * CopyCustomization,TMap<FString,FString> & OutPackagesAndDestinations) const
```

Явное объявление · строки 673–673

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934940"></a>

## IAssetTools::FlattenAdvancedCopyDestinations

Source/Developer/AssetTools/Public/IAssetTools.h, строка 676 · prototype

```
bool IAssetTools::FlattenAdvancedCopyDestinations(const TArray<TMap<FString,FString>> & PackagesAndDestinations,TMap<FString,FString> & FlattenedPackagesAndDestinations) const
```

Явное объявление · строки 676–676

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934941"></a>

## IAssetTools::ValidateFlattenedAdvancedCopyDestinations

Source/Developer/AssetTools/Public/IAssetTools.h, строка 679 · prototype

```
bool IAssetTools::ValidateFlattenedAdvancedCopyDestinations(const TMap<FString,FString> & FlattenedPackagesAndDestinations) const
```

Явное объявление · строки 679–679

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934942"></a>

## IAssetTools::GetAllAdvancedCopySources

Source/Developer/AssetTools/Public/IAssetTools.h, строка 682 · prototype

```
void IAssetTools::GetAllAdvancedCopySources(FName SelectedPackage,FAdvancedCopyParams & CopyParams,TArray<FName> & OutPackageNamesToCopy,TMap<FName,FName> & DependencyMap,const class UAdvancedCopyCustomization * CopyCustomization) const
```

Явное объявление · строки 682–682

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934943"></a>

## IAssetTools::InitAdvancedCopyFromCopyParams

Source/Developer/AssetTools/Public/IAssetTools.h, строка 685 · prototype

```
void IAssetTools::InitAdvancedCopyFromCopyParams(FAdvancedCopyParams CopyParams) const
```

Явное объявление · строки 685–685

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934944"></a>

## IAssetTools::OpenEditorForAssets

Source/Developer/AssetTools/Public/IAssetTools.h, строка 689 · prototype

```
void IAssetTools::OpenEditorForAssets(const TArray<UObject * > & Assets)
```

Явное объявление · строки 689–689

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934945"></a>

## IAssetTools::ConvertVirtualTextures

Source/Developer/AssetTools/Public/IAssetTools.h, строка 696 · prototype

```
void IAssetTools::ConvertVirtualTextures(const TArray<UTexture2D * > & Textures,bool bConvertBackToNonVirtual,const TArray<UMaterial * > * RelatedMaterials=nullptr) const
```

Явное объявление · строки 696–696

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934946"></a>

## IAssetTools::IsAssetClassSupported

Source/Developer/AssetTools/Public/IAssetTools.h, строка 699 · prototype

```
bool IAssetTools::IsAssetClassSupported(const UClass * AssetClass) const
```

Явное объявление · строки 699–699

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934947"></a>

## IAssetTools::GetNewAssetFactories

Source/Developer/AssetTools/Public/IAssetTools.h, строка 702 · prototype

```
TArray<UFactory * > IAssetTools::GetNewAssetFactories() const
```

Явное объявление · строки 702–702

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934948"></a>

## IAssetTools::GetAssetClassPathPermissionList

Source/Developer/AssetTools/Public/IAssetTools.h, строка 705 · prototype

```
const TSharedRef<FPathPermissionList> & IAssetTools::GetAssetClassPathPermissionList(EAssetClassAction AssetClassAction) const
```

Явное объявление · строки 705–705

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934949"></a>

## IAssetTools::GetImportExtensionPermissionList

Source/Developer/AssetTools/Public/IAssetTools.h, строка 708 · prototype

```
const TSharedRef<FNamePermissionList> & IAssetTools::GetImportExtensionPermissionList() const
```

Явное объявление · строки 708–708

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934950"></a>

## IAssetTools::IsImportExtensionAllowed

Source/Developer/AssetTools/Public/IAssetTools.h, строка 710 · prototype

```
bool IAssetTools::IsImportExtensionAllowed(const FStringView & Extension) const
```

Явное объявление · строки 710–710

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934951"></a>

## IAssetTools::GetAllowedBlueprintTypes

Source/Developer/AssetTools/Public/IAssetTools.h, строка 713 · prototype

```
TSet<EBlueprintType> & IAssetTools::GetAllowedBlueprintTypes()
```

Явное объявление · строки 713–713

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934952"></a>

## IAssetTools::GetFolderPermissionList

Source/Developer/AssetTools/Public/IAssetTools.h, строка 716 · prototype

```
TSharedRef<FPathPermissionList> & IAssetTools::GetFolderPermissionList()
```

Явное объявление · строки 716–716

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934953"></a>

## IAssetTools::GetWritableFolderPermissionList

Source/Developer/AssetTools/Public/IAssetTools.h, строка 719 · prototype

```
TSharedRef<FPathPermissionList> & IAssetTools::GetWritableFolderPermissionList()
```

Явное объявление · строки 719–719

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934954"></a>

## IAssetTools::IsAssetVisible

Source/Developer/AssetTools/Public/IAssetTools.h, строка 722 · prototype

```
bool IAssetTools::IsAssetVisible(const FAssetData & AssetData,bool bCheckAliases=true) const
```

Явное объявление · строки 722–722

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934955"></a>

## IAssetTools::IsAssetReadOnly

Source/Developer/AssetTools/Public/IAssetTools.h, строка 729 · prototype

```
bool IAssetTools::IsAssetReadOnly(const FAssetData & AssetData) const
```

Явное объявление · строки 729–729

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934956"></a>

## IAssetTools::FindAssetByVersePath

Source/Developer/AssetTools/Public/IAssetTools.h, строка 741 · prototype

```
UE_INTERNAL FAssetData IAssetTools::FindAssetByVersePath(const UE::Core::FVersePath & VersePath,bool bIncludeOnlyOnDiskAssets=false,bool bSkipARFilteredAssets=true) const
```

Явное объявление · строки 741–741

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934957"></a>

## IAssetTools::ShowingContentVersePath

Source/Developer/AssetTools/Public/IAssetTools.h, строка 744 · prototype

```
UE_INTERNAL bool IAssetTools::ShowingContentVersePath() const
```

Явное объявление · строки 744–744

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934958"></a>

## IAssetTools::GetOnShowingContentVersePath

Source/Developer/AssetTools/Public/IAssetTools.h, строка 747 · prototype

```
UE_INTERNAL UE::AssetTools::FShowingContentVersePath & IAssetTools::GetOnShowingContentVersePath()
```

Явное объявление · строки 747–747

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934959"></a>

## IAssetTools::GetUserFacingPluginName

Source/Developer/AssetTools/Public/IAssetTools.h, строка 753 · prototype

```
UE_INTERNAL const FString & IAssetTools::GetUserFacingPluginName(const IPlugin & Plugin) const
```

Явное объявление · строки 753–753

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934960"></a>

## IAssetTools::GetUserFacingPluginName

Source/Developer/AssetTools/Public/IAssetTools.h, строка 759 · prototype

```
UE_INTERNAL FString IAssetTools::GetUserFacingPluginName(FStringView PluginName) const
```

Явное объявление · строки 759–759

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934961"></a>

## IAssetTools::GetUserFacingLongPackagePath

Source/Developer/AssetTools/Public/IAssetTools.h, строка 765 · prototype

```
UE_INTERNAL FString IAssetTools::GetUserFacingLongPackagePath(FStringView LongPackagePath) const
```

Явное объявление · строки 765–765

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934962"></a>

## IAssetTools::GetUserFacingLongPackageName

Source/Developer/AssetTools/Public/IAssetTools.h, строка 771 · prototype

```
UE_INTERNAL FString IAssetTools::GetUserFacingLongPackageName(FName PackageName) const
```

Явное объявление · строки 771–771

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934963"></a>

## IAssetTools::GetUserFacingLongPackageNames

Source/Developer/AssetTools/Public/IAssetTools.h, строка 778 · prototype

```
UE_INTERNAL TArray<FString> IAssetTools::GetUserFacingLongPackageNames(TConstArrayView<FName> PackageNames) const
```

Явное объявление · строки 778–778

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934964"></a>

## IAssetTools::GetUserFacingObjectPath

Source/Developer/AssetTools/Public/IAssetTools.h, строка 784 · prototype

```
UE_INTERNAL FString IAssetTools::GetUserFacingObjectPath(const FSoftObjectPath & ObjectPath) const
```

Явное объявление · строки 784–784

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934965"></a>

## IAssetTools::GetUserFacingObjectPaths

Source/Developer/AssetTools/Public/IAssetTools.h, строка 791 · prototype

```
UE_INTERNAL TArray<FString> IAssetTools::GetUserFacingObjectPaths(TConstArrayView<FSoftObjectPath> ObjectPaths) const
```

Явное объявление · строки 791–791

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934966"></a>

## IAssetTools::GetUserFacingLongPackageName

Source/Developer/AssetTools/Public/IAssetTools.h, строка 797 · prototype

```
UE_INTERNAL FString IAssetTools::GetUserFacingLongPackageName(const UPackage & Package) const
```

Явное объявление · строки 797–797

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934967"></a>

## IAssetTools::GetUserFacingLongPackageNames

Source/Developer/AssetTools/Public/IAssetTools.h, строка 804 · prototype

```
UE_INTERNAL TArray<FString> IAssetTools::GetUserFacingLongPackageNames(TConstArrayView<const UPackage * > Packages) const
```

Явное объявление · строки 804–804

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934968"></a>

## IAssetTools::GetUserFacingFullName

Source/Developer/AssetTools/Public/IAssetTools.h, строка 810 · prototype

```
UE_INTERNAL FString IAssetTools::GetUserFacingFullName(const UObject & Object) const
```

Явное объявление · строки 810–810

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934969"></a>

## IAssetTools::GetUserFacingPathName

Source/Developer/AssetTools/Public/IAssetTools.h, строка 816 · prototype

```
UE_INTERNAL FString IAssetTools::GetUserFacingPathName(const UObject & Object) const
```

Явное объявление · строки 816–816

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934970"></a>

## IAssetTools::GetUserFacingFullName

Source/Developer/AssetTools/Public/IAssetTools.h, строка 822 · prototype

```
UE_INTERNAL FString IAssetTools::GetUserFacingFullName(const FAssetData & AssetData) const
```

Явное объявление · строки 822–822

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934971"></a>

## IAssetTools::GetUserFacingPathName

Source/Developer/AssetTools/Public/IAssetTools.h, строка 828 · prototype

```
UE_INTERNAL FString IAssetTools::GetUserFacingPathName(const FAssetData & AssetData) const
```

Явное объявление · строки 828–828

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934972"></a>

## IAssetTools::AllPassWritableFolderFilter

Source/Developer/AssetTools/Public/IAssetTools.h, строка 831 · prototype

```
bool IAssetTools::AllPassWritableFolderFilter(const TArray<FString> & InPaths) const
```

Явное объявление · строки 831–831

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934973"></a>

## IAssetTools::IsNameAllowed

Source/Developer/AssetTools/Public/IAssetTools.h, строка 834 · prototype

```
bool IAssetTools::IsNameAllowed(const FString & Name,FText * OutErrorMessage=nullptr) const
```

Явное объявление · строки 834–834

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934974"></a>

## IAssetTools::RegisterIsNameAllowedDelegate

Source/Developer/AssetTools/Public/IAssetTools.h, строка 836 · prototype

```
void IAssetTools::RegisterIsNameAllowedDelegate(const FName OwnerName,FIsNameAllowed Delegate)
```

Явное объявление · строки 836–836

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934975"></a>

## IAssetTools::UnregisterIsNameAllowedDelegate

Source/Developer/AssetTools/Public/IAssetTools.h, строка 838 · prototype

```
void IAssetTools::UnregisterIsNameAllowedDelegate(const FName OwnerName)
```

Явное объявление · строки 838–838

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934976"></a>

## IAssetTools::IsObjectPathAllowed

Source/Developer/AssetTools/Public/IAssetTools.h, строка 841 · prototype

```
bool IAssetTools::IsObjectPathAllowed(const FString & FullObjectPathWithName,FText * OutErrorMessage=nullptr) const
```

Явное объявление · строки 841–841

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934977"></a>

## IAssetTools::RegisterIsObjectPathAllowedDelegate

Source/Developer/AssetTools/Public/IAssetTools.h, строка 843 · prototype

```
void IAssetTools::RegisterIsObjectPathAllowedDelegate(const FName OwnerName,FIsObjectPathAllowed Delegate)
```

Явное объявление · строки 843–843

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934978"></a>

## IAssetTools::UnregisterIsObjectPathAllowedDelegate

Source/Developer/AssetTools/Public/IAssetTools.h, строка 845 · prototype

```
void IAssetTools::UnregisterIsObjectPathAllowedDelegate(const FName OwnerName)
```

Явное объявление · строки 845–845

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934979"></a>

## IAssetTools::SanitizeName

Source/Developer/AssetTools/Public/IAssetTools.h, строка 848 · prototype

```
bool IAssetTools::SanitizeName(FString & NameToSanitize)
```

Явное объявление · строки 848–848

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934980"></a>

## IAssetTools::RegisterSanitizeNameDelegate

Source/Developer/AssetTools/Public/IAssetTools.h, строка 850 · prototype

```
void IAssetTools::RegisterSanitizeNameDelegate(const FName OwnerName,FSanitizeName Delegate)
```

Явное объявление · строки 850–850

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934981"></a>

## IAssetTools::UnregisterSanitizeNameDelegate

Source/Developer/AssetTools/Public/IAssetTools.h, строка 852 · prototype

```
void IAssetTools::UnregisterSanitizeNameDelegate(const FName OwnerName)
```

Явное объявление · строки 852–852

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934982"></a>

## IAssetTools::GetDefaultAssetNameForClass

Source/Developer/AssetTools/Public/IAssetTools.h, строка 855 · prototype

```
TOptional<FString> IAssetTools::GetDefaultAssetNameForClass(const UClass * Class,const UFactory * Factory=nullptr,const UObject * SourceObject=nullptr)
```

Явное объявление · строки 855–855

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934983"></a>

## IAssetTools::GetDefaultAssetNameForClassFromSource

Source/Developer/AssetTools/Public/IAssetTools.h, строка 859 · function

```
TOptional<FString> IAssetTools::GetDefaultAssetNameForClassFromSource(const UClass * Class,const UObject * SourceObject,const UFactory * Factory=nullptr)
```

Возвращает результат GetDefaultAssetNameForClass с аргументами Class, Factory, SourceObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–862

```
861 Возвращает GetDefaultAssetNameForClass(Class, Factory, SourceObject)
```

<a id="sym-934984"></a>

## IAssetTools::RegisterDefaultAssetNameForClass

Source/Developer/AssetTools/Public/IAssetTools.h, строка 864 · prototype

```
void IAssetTools::RegisterDefaultAssetNameForClass(const UClass * Class,const FString & DefaultName)
```

Явное объявление · строки 864–864

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934985"></a>

## IAssetTools::UnregisterDefaultAssetNameForClass

Source/Developer/AssetTools/Public/IAssetTools.h, строка 866 · prototype

```
void IAssetTools::UnregisterDefaultAssetNameForClass(const UClass * Class)
```

Явное объявление · строки 866–866

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934986"></a>

## IAssetTools::NotifyBlockedByWritableFolderFilter

Source/Developer/AssetTools/Public/IAssetTools.h, строка 869 · prototype

```
void IAssetTools::NotifyBlockedByWritableFolderFilter() const
```

Явное объявление · строки 869–869

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934987"></a>

## IAssetTools::RegisterCanMigrateAsset

Source/Developer/AssetTools/Public/IAssetTools.h, строка 872 · prototype

```
void IAssetTools::RegisterCanMigrateAsset(const FName OwnerName,UE::AssetTools::FCanMigrateAsset Delegate)
```

Явное объявление · строки 872–872

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934988"></a>

## IAssetTools::UnregisterCanMigrateAsset

Source/Developer/AssetTools/Public/IAssetTools.h, строка 873 · prototype

```
void IAssetTools::UnregisterCanMigrateAsset(const FName OwnerName)
```

Явное объявление · строки 873–873

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934989"></a>

## IAssetTools::CanAssetBePublic

Source/Developer/AssetTools/Public/IAssetTools.h, строка 876 · prototype

```
bool IAssetTools::CanAssetBePublic(FStringView AssetPath,FText * DisallowReason=nullptr) const
```

Явное объявление · строки 876–876

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934990"></a>

## IAssetTools::RegisterCanAssetBePublic

Source/Developer/AssetTools/Public/IAssetTools.h, строка 882 · prototype

```
void IAssetTools::RegisterCanAssetBePublic(const FName OwnerName,UE::AssetTools::FCanAssetBePublic Delegate)
```

Явное объявление · строки 882–882

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934991"></a>

## IAssetTools::UnregisterCanAssetBePublic

Source/Developer/AssetTools/Public/IAssetTools.h, строка 883 · prototype

```
void IAssetTools::UnregisterCanAssetBePublic(const FName OwnerName)
```

Явное объявление · строки 883–883

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934992"></a>

## IAssetTools::SyncBrowserToAssets

Source/Developer/AssetTools/Public/IAssetTools.h, строка 886 · prototype

```
void IAssetTools::SyncBrowserToAssets(const TArray<UObject * > & AssetsToSync)
```

Явное объявление · строки 886–886

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934993"></a>

## IAssetTools::SyncBrowserToAssets

Source/Developer/AssetTools/Public/IAssetTools.h, строка 887 · prototype

```
void IAssetTools::SyncBrowserToAssets(const TArray<FAssetData> & AssetsToSync)
```

Явное объявление · строки 887–887

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934994"></a>

## UAssetToolsHelpers::GetAssetTools

Source/Developer/AssetTools/Public/IAssetTools.h, строка 898 · prototype

```
TScriptInterface<IAssetTools> UAssetToolsHelpers::GetAssetTools()
```

[Разбор связанной реализации](symbols-0934.md#sym-933961)

<a id="sym-934995"></a>

## IAssetTypeActions::~IAssetTypeActions

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 31 · prototype

```
IAssetTypeActions::~IAssetTypeActions()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-934996"></a>

## IAssetTypeActions::IsAssetDefinitionInDisguise

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 37 · function

```
bool IAssetTypeActions::IsAssetDefinitionInDisguise() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-934997"></a>

## IAssetTypeActions::GetName

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 40 · prototype

```
FText IAssetTypeActions::GetName() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934998"></a>

## IAssetTypeActions::GetSupportedClass

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 43 · prototype

```
UClass * IAssetTypeActions::GetSupportedClass() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-934999"></a>

## IAssetTypeActions::GetTypeColor

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 46 · prototype

```
FColor IAssetTypeActions::GetTypeColor() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935000"></a>

## IAssetTypeActions::ShouldCallGetActions

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 49 · function

```
bool IAssetTypeActions::ShouldCallGetActions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```


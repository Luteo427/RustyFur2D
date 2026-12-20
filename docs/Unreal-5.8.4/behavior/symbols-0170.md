# Записи 169001–170000

[По модулям](README.md) · [Предыдущий том](symbols-0169.md) · [Следующий том](symbols-0171.md)

<a id="sym-169001"></a>

## FDisplayClusterLaunchEditorModule::FindAppropriateServer::__anon802ac5d20202

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 311 · function

```
FDisplayClusterLaunchEditorModule::FindAppropriateServer::__anon802ac5d20202(const FConcertServerInfo& Server)
```

Лямбда AST · строки 311–313

```
310 Захват лямбды — [&SessionInfo]
312 Возвращает Server.InstanceInfo.InstanceId == SessionInfo.ServerInstanceId
```

<a id="sym-169002"></a>

## FDisplayClusterLaunchEditorModule::FindAppropriateServer::__anon802ac5d20302

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 326 · function

```
FDisplayClusterLaunchEditorModule::FindAppropriateServer::__anon802ac5d20302(const FConcertServerInfo& Server)
```

Лямбда AST · строки 326–328

```
325 Захват лямбды — [Name = GetConcertServerName()]
327 Возвращает Server.ServerName == Name
```

<a id="sym-169003"></a>

## FDisplayClusterLaunchEditorModule::ConnectToSession

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 348 · function

```
void FDisplayClusterLaunchEditorModule::ConnectToSession()
```

AST · строки 348–389

```
352 Если (const TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
354   Объявляет — const IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
355   Если (const TSharedPtr<IConcertClientSession> ConcertClientSession = ConcertClient->GetCurrentSession())
358     Вызывает LaunchDisplayClusterProcess()
359     Завершает вызов без значения
362   Объявляет — const UConcertClientConfig* CurrentConfig = ConcertClient->GetConfiguration();
363   Объявляет — UConcertClientConfig* AutoConnectConfig = DuplicateObject(CurrentConfig, GetTransientPackage());
365   Записывает в AutoConnectConfig->bAutoConnect значение true
366   Записывает в AutoConnectConfig->bRetryAutoConnectOnError значение true
367   Записывает в AutoConnectConfig->DefaultServerURL значение GetConcertServerName()
368   Записывает в AutoConnectConfig->DefaultSessionName значение GetConcertSessionName()
370   Вызывает ConcertClient->Configure(AutoConnectConfig)
371   Если (!ConcertClient->IsConfigured())
373     Вызывает UE_LOGF(LogDisplayClusterLaunchEditor, Error, "%s: The ConcertSyncClient is not configured. Please check the output log for errors and try again.", __FUNCTION__)
374     Завершает вызов без значения
378   Если (ConcertClient->CanAutoConnect())
380     Вызывает ConcertClient->StartAutoConnect()
381     Вызывает LaunchDisplayClusterProcess()
383   Иначе
385     Вызывает ConcertClient->Configure(CurrentConfig)
386     Вызывает UE_LOGF(LogDisplayClusterLaunchEditor, Error, "Unable to start Multi-user auto connect routines.")
```

<a id="sym-169004"></a>

## FDisplayClusterLaunchEditorModule::TryLaunchDisplayClusterProcess

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 391 · function

```
void FDisplayClusterLaunchEditorModule::TryLaunchDisplayClusterProcess()
```

AST · строки 391–419

```
393 Если (!ensureAlwaysMsgf(GetDefault<UDisplayClusterLaunchEditorProjectSettings>(), TEXT("%hs: Unable to launch nDisplay because there is no UDisplayClusterLaunchEditorProjectSettings object."), __FUNCTION__))
395   Завершает вызов без значения
398 Вызывает RefreshSelectedDisplayActor()
400 Объявляет — TArray<TWeakObjectPtr<ADisplayClusterRootActor>> ConfigsInWorld = GetAllDisplayClusterConfigsInWorld();
402 Если (!DoesCurrentWorldHaveDisplayClusterConfig())
404   Вызывает UE_LOGF(LogDisplayClusterLaunchEditor, Error, "%s: Unable to launch nDisplay because there are no valid nDisplay configurations in the world.", __FUNCTION__)
405   Завершает вызов без значения
409 Если (GetConnectToMultiUser())
411   Вызывает EnsureMultiUserDiscovery()
412   Вызывает CachedConcertSessionName.Empty()
413   Вызывает FindOrLaunchConcertServer()
415 Иначе
417   Вызывает LaunchDisplayClusterProcess()
```

<a id="sym-169005"></a>

## FDisplayClusterLaunchEditorModule::LaunchDisplayClusterProcess

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 421 · function

```
void FDisplayClusterLaunchEditorModule::LaunchDisplayClusterProcess()
```

AST · строки 421–596

```
423 Вызывает UE_LOGF(LogDisplayClusterLaunchEditor, Log, "%s: Launching nDisplay processes...", __FUNCTION__)
427 Объявляет — UPackage* PackageToSave = nullptr;
429 Если (UWorld* World = GetCurrentWorld())
431   Если (ULevel* Level = World->GetCurrentLevel())
433     Записывает в PackageToSave значение Level->GetPackage()
437 Если (PackageToSave)
439   Объявляет — const FEditorFileUtils::EPromptReturnCode DialogueResponse = FEditorFileUtils::PromptForCheckoutAndSave( {PackageToSave}, true, true, LOCTEXT("SavePackagesTitle", "Save Packages"), LOCTEXT("ConfirmOpenLevelFormat", "Do you want to save the current level?\n\nCancel to abort launch.\n") );
448   Если (DialogueResponse != FEditorFileUtils::EPromptReturnCode::PR_Success)
450     Завершает вызов без значения
455 Вызывает RefreshSelectedDisplayActor()
457 Объявляет — FString ConcertArguments;
459 Если (GetConnectToMultiUser())
461   Записывает в ConcertArguments значение GetConcertArguments(GetConcertServerName(), GetConcertSessionName())
464 Объявляет — const UDisplayClusterLaunchEditorProjectSettings* ProjectSettings = GetDefault<UDisplayClusterLaunchEditorProjectSettings>();
465 Объявляет — UDisplayClusterConfigurationData* ConfigDataToUse = nullptr;
466 Объявляет — FString ConfigActorPath;
469 Если (const ADisplayClusterRootActor* ConfigActor = Cast<ADisplayClusterRootActor>(SelectedDisplayClusterConfigActor.ResolveObject()))
472   Объявляет — UDisplayClusterBlueprint* ConfigBlueprint = CastChecked<UDisplayClusterBlueprint>(ConfigActor->GetClass()->ClassGeneratedBy);
473   Записывает в ConfigDataToUse значение DuplicateObject(ConfigBlueprint->GetOrLoadConfig(), GetTransientPackage())
475   Вызывает ApplyDisplayClusterConfigOverrides(ConfigDataToUse)
477   Объявляет — const FString FilePath = FPaths::CreateTempFilename(FPlatformProcess::UserTempDir(), TEXT(""), TEXT(".ndisplay"));
478   Если (!ensureAlways(IDisplayClusterConfiguration::Get().SaveConfig(ConfigDataToUse, FilePath)))
480     Вызывает UE_LOGF(LogDisplayClusterLaunchEditor, Error, "%s: Unable to launch nDisplay because the selected nDisplay Configuration could not be saved to a .ndisplay file. See the log for more information.", __FUNCTION__)
481     Завершает вызов без значения
484   Записывает в ConfigActorPath значение FString::Printf(TEXT("-dc_cfg=\"%s\""), *FilePath)
486 Иначе
488   Вызывает UE_LOGF(LogDisplayClusterLaunchEditor, Error, "%s: Unable to launch nDisplay because the selected nDisplay Config Actor could not be resolved or does not exist in the current level.", __FUNCTION__)
489   Завершает вызов без значения
492 Объявляет — const FString EditorBinary = FPlatformProcess::ExecutablePath();
494 Объявляет — const FString Project = FPaths::SetExtension(FPaths::Combine(FPaths::ProjectDir(), FApp::GetProjectName()),".uproject");
495 Объявляет — const FString Map = GetCurrentWorld()->GetCurrentLevel()->GetPackage()->GetFName().ToString();
497 Перебор — for (const FString& Node : SelectedDisplayClusterConfigActorNodes)
499   Объявляет — FString ConcatenatedCommandLineArguments;
500   Объявляет — FString ConcatenatedConsoleCommands;
501   Объявляет — FString ConcatenatedLogCommands;
503   Объявляет — TSet<FString> DPCvars;
506   Если (TObjectPtr<UDisplayClusterConfigurationClusterNode>* NodePtrPtr = ConfigDataToUse->Cluster->Nodes.Find(Node))
508     Если (const UDisplayClusterConfigurationClusterNode* NodePtr = *NodePtrPtr)
510       Если (NodePtr->bIsFullscreen)
512         Обновляет ConcatenatedCommandLineArguments операцией += с "-fullscreen "
514       Иначе
516         Обновляет ConcatenatedCommandLineArguments операцией += с FString::Printf( TEXT("-windowed -forceres -WinX=%i -WinY=%i, -ResX=%i, -ResY=%i "), NodePtr->WindowRect.X, NodePtr->WindowRect.Y, NodePtr->WindowRect.W, NodePtr->WindowRect.H )
525       Если (NodePtr->bRenderHeadless)
527         Обновляет ConcatenatedCommandLineArguments операцией += с "-RenderOffscreen "
531       Если (NodePtr->GraphicsAdapter >= 0)
533         Вызывает DPCvars.Add(FString::Printf(TEXT("r.GraphicsAdapter=%d"), NodePtr->GraphicsAdapter))
538   Если (ProjectSettings->bEnableUnrealInsights)
541     Обновляет ConcatenatedCommandLineArguments операцией += с " -trace"
542     Если (ProjectSettings->bEnableStatNamedEvents)
544       Обновляет ConcatenatedCommandLineArguments операцией += с " -statnamedevents"
547     Если (!ProjectSettings->ExplicitTraceFileSaveDirectory.Path.IsEmpty())
549       Объявляет — FString TraceFilePath = ProjectSettings->ExplicitTraceFileSaveDirectory.Path / FDateTime::Now().ToString(TEXT("%Y%m%d_%H%M%S"));
551       Обновляет ConcatenatedCommandLineArguments операцией += с FString::Printf(TEXT(" -tracefile=%s "), *TraceFilePath)
556   Вызывает GetProjectSettingsArguments(ProjectSettings, ConcatenatedCommandLineArguments, ConcatenatedConsoleCommands, DPCvars, ConcatenatedLogCommands)
559   Вызывает AddUdpMessagingArguments(ConcatenatedCommandLineArguments)
561   Обновляет ConcatenatedCommandLineArguments операцией += с " " + ConfigActorPath
562   Обновляет ConcatenatedCommandLineArguments операцией += с FString::Printf(TEXT(" -dc_node=\"%s\""), *Node)
564   Если (!ConcertArguments.IsEmpty())
566     Обновляет ConcatenatedCommandLineArguments операцией += с " " + ConcertArguments
570   Обновляет ConcatenatedCommandLineArguments операцией += с " " + GetInputArguments()
573   Объявляет — const FString LogFileName = (ProjectSettings->LogFileName.IsEmpty() ? Node : ProjectSettings->LogFileName) + ".log";
576   Вызывает DPCvars.Add(TEXT("LevelInstance.ForceEditorWorldMode=1"))
577   Вызывает DPCvars.Add(TEXT("p.Chaos.Solver.Deterministic=1"))
579   Объявляет — const FString Params = FString::Printf( TEXT("\"%s\" -game \"%s\" Log=%s %s -ExecCmds=\"%s\" -DPCVars=\"%s\" -LogCmds=\"%s\""), *Project, *Map, *LogFileName, *ConcatenatedCommandLineArguments, *ConcatenatedConsoleCommands, *FString::Join(DPCvars, TEXT(",")), *ConcatenatedLogCommands );
585   Вызывает UE_LOGF(LogDisplayClusterLaunchEditor, Log, "Full Command: %ls %ls", *EditorBinary, *Params)
586   Объявляет — void* WritePipe = nullptr;
587   Вызывает ActiveDisplayClusterProcesses.Add( FPlatformProcess::CreateProc( *EditorBinary, *Params, ProjectSettings->bCloseEditorOnLaunch, false, false, NULL, 0, NULL, WritePipe ) )
```

<a id="sym-169006"></a>

## FDisplayClusterLaunchEditorModule::TerminateActiveDisplayClusterProcesses

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 598 · function

```
void FDisplayClusterLaunchEditorModule::TerminateActiveDisplayClusterProcesses()
```

AST · строки 598–606

```
600 Перебор — for (FProcHandle& Process : ActiveDisplayClusterProcesses)
602   Вызывает FPlatformProcess::TerminateProc(Process)
603   Вызывает FPlatformProcess::CloseProc(Process)
605 Вызывает RemoveTerminatedNodeProcesses()
```

<a id="sym-169007"></a>

## FDisplayClusterLaunchEditorModule::OnFEngineLoopInitComplete

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 608 · function

```
void FDisplayClusterLaunchEditorModule::OnFEngineLoopInitComplete()
```

AST · строки 608–613

```
610 Вызывает RegisterProjectSettings()
611 Вызывает RegisterToolbarItem()
612 Вызывает RegisterPlacementModeItemsIfTheyExist()
```

<a id="sym-169008"></a>

## FDisplayClusterLaunchEditorModule::RegisterToolbarItem

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 615 · function

```
void FDisplayClusterLaunchEditorModule::RegisterToolbarItem()
```

AST · строки 615–645

```
617 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.User");
619 Вызывает RemoveToolbarItem()
620 Объявляет — FToolMenuSection& Section = Menu->AddSection("DisplayClusterLaunch");
621 Объявляет — const FToolMenuEntry DisplayClusterLaunchButton = FToolMenuEntry::InitToolBarButton("DisplayClusterLaunchToolbarButton", FUIAction( FExecuteAction::CreateRaw(this, &FDisplayClusterLaunchEditorModule::OnClickToolbarButton) ), TAttribute<FText>(), TAttribute<FText>::Create( TAttribute<FText>::FGetter::CreateRaw(this, &FDisplayClusterLaunchEditorModule::GetToolbarButtonTooltipText) ), TAttribute<FSlateIcon>::Create( TAttribute<FSlateIcon>::FGetter::CreateRaw(this, &FDisplayClusterLaunchEditorModule::GetToolbarButtonIcon) ) );
634 Объявляет — const FToolMenuEntry DisplayClusterLaunchComboButton = FToolMenuEntry::InitComboButton( "DisplayClusterLaunchMenu", FUIAction(), FOnGetContent::CreateRaw(this, &FDisplayClusterLaunchEditorModule::CreateToolbarMenuEntries), LOCTEXT("DisplayClusterLaunchActions", "Launch nDisplay Actions"), LOCTEXT("DisplayClusterLaunchActionsTooltip", "Actions related to nDisplay Launch"), FSlateIcon(), true //bInSimpleComboBox );
643 Вызывает Section.AddEntry(DisplayClusterLaunchButton)
644 Вызывает Section.AddEntry(DisplayClusterLaunchComboButton)
```

<a id="sym-169009"></a>

## FDisplayClusterLaunchEditorModule::GetToolbarButtonTooltipText

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 647 · function

```
FText FDisplayClusterLaunchEditorModule::GetToolbarButtonTooltipText()
```

AST · строки 647–679

```
649 Если (ActiveDisplayClusterProcesses.Num() == 1)
651   Возвращает LOCTEXT("TerminateActiveProcess","Terminate active nDisplay process")
653 Иначе
653   Если (ActiveDisplayClusterProcesses.Num() > 1)
655     Возвращает FText::Format(LOCTEXT("TerminateActiveProcessesFormat","Terminate {0} active nDisplay processes"), ActiveDisplayClusterProcesses.Num())
657 Если (!SelectedDisplayClusterConfigActor.ResolveObject())
659   Возвращает LOCTEXT("GenericLaunchDisplayClusterProcessText_NoConfig", "Launch an nDisplay instance using the first Config Actor found in the current level and the first node found in that configuration.\n\nSet specific configurations and nodes using the overflow menu.")
661 Если (SelectedDisplayClusterConfigActorNodes.Num() == 0)
663   Возвращает FText::Format( LOCTEXT("GenericLaunchDisplayClusterProcessText_NoNodesFormat", "Launch an nDisplay instance using the Config Actor named '{0}' and the first node found in this configuration.\n\nSet specific configurations and nodes using the overflow menu."), FText::FromString(SelectedDisplayClusterConfigActor.GetAssetName()) )
668 Объявляет — FString ConfigActorName = SelectedDisplayClusterConfigActor.ResolveObject()->GetName();
669 Объявляет — const FString SplitTerm = "_C";
670 Если (ConfigActorName.Contains(SplitTerm))
672   Записывает в ConfigActorName значение ConfigActorName.Left(ConfigActorName.Find(SplitTerm))
675 Возвращает FText::Format( LOCTEXT("LaunchDisplayClusterProcessesFormat", "Launch the following nodes:\n\n{0}\n\nFrom this configuration:\n\n{1}"), GetSelectedNodesListText(), FText::FromString(ConfigActorName) )
```

<a id="sym-169010"></a>

## FDisplayClusterLaunchEditorModule::GetToolbarButtonIcon

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 681 · function

```
FSlateIcon FDisplayClusterLaunchEditorModule::GetToolbarButtonIcon()
```

AST · строки 681–686

```
683 Вызывает RemoveTerminatedNodeProcesses()
684 Возвращает FSlateIcon(FDisplayClusterLaunchEditorStyle::Get().GetStyleSetName(), ActiveDisplayClusterProcesses.Num() > 0 ? "Icons.DisplayClusterLaunchStop" : "Icons.DisplayClusterLaunchPlay")
```

<a id="sym-169011"></a>

## FDisplayClusterLaunchEditorModule::OnClickToolbarButton

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 688 · function

```
void FDisplayClusterLaunchEditorModule::OnClickToolbarButton()
```

AST · строки 688–698

```
690 Если (ActiveDisplayClusterProcesses.Num() == 0)
692   Вызывает TryLaunchDisplayClusterProcess()
694 Иначе
696   Вызывает TerminateActiveDisplayClusterProcesses()
```

<a id="sym-169012"></a>

## FDisplayClusterLaunchEditorModule::RemoveToolbarItem

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 700 · function

```
void FDisplayClusterLaunchEditorModule::RemoveToolbarItem()
```

AST · строки 700–707

```
702 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.User");
703 Если (Menu->FindSection("DisplayClusterLaunch"))
705   Вызывает Menu->RemoveSection("DisplayClusterLaunch")
```

<a id="sym-169013"></a>

## FDisplayClusterLaunchEditorModule::RegisterProjectSettings

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 709 · function

```
void FDisplayClusterLaunchEditorModule::RegisterProjectSettings() const
```

AST · строки 709–720

```
711 Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
714 Объявляет — const TSharedPtr<ISettingsSection> ProjectSettingsSectionPtr = SettingsModule.RegisterSettings( "Project", "Plugins", "nDisplay Launch", LOCTEXT("DisplayClusterLaunchSettingsCategoryDisplayName", "nDisplay Launch"), LOCTEXT("DisplayClusterLaunchSettingsDescription", "Configure the nDisplay Launch user settings"), GetMutableDefault<UDisplayClusterLaunchEditorProjectSettings>());
```

<a id="sym-169014"></a>

## FDisplayClusterLaunchEditorModule::RegisterPlacementModeItemsIfTheyExist

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 722 · function

```
void FDisplayClusterLaunchEditorModule::RegisterPlacementModeItemsIfTheyExist()
```

AST · строки 722–763

```
724 Если (GEditor)
726   Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("DisplayClusterLaunch"));
727   Вызывает check(Plugin.IsValid())
729   Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
731   Объявляет — TArray<FAssetData> OutAssets;
732   Объявляет — const FString PlaceablePath = Plugin->GetContentDir();
734   Объявляет — FString PackagePath;
735   Объявляет — FString* OutFailureReason = nullptr;
736   Вызывает FPackageName::TryConvertFilenameToLongPackageName(PlaceablePath, PackagePath, OutFailureReason)
738   Вызывает AssetRegistry->ScanPathsSynchronous({PlaceablePath})
739   Вызывает AssetRegistry->GetAssetsByPath(*PackagePath, OutAssets)
741   Если (OutAssets.Num() > 0)
743     Если (const FPlacementCategoryInfo* Info = GetDisplayClusterPlacementCategoryInfo())
745       Перебор — for (const FAssetData& Asset : OutAssets)
747         Объявляет — TSharedRef<FPlaceableItem> Item = MakeShared<FPlaceableItem>( *UActorFactoryBlueprint::StaticClass(), Asset );
753         Записывает в Item->DisplayName значение FText::FromString( Item->DisplayName.ToString().Replace(TEXT("_"), TEXT(" ")) )
758         Вызывает IPlacementModeModule::Get().RegisterPlaceableItem(Info->UniqueHandle, Item)
```

<a id="sym-169015"></a>

## FDisplayClusterLaunchEditorModule::GetDisplayClusterPlacementCategoryInfo

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 765 · function

```
const FPlacementCategoryInfo * FDisplayClusterLaunchEditorModule::GetDisplayClusterPlacementCategoryInfo()
```

AST · строки 765–795

```
767 Если (GEditor)
769   Объявляет — const IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
770   Объявляет — const FName PlacementModeCategoryHandle = TEXT("nDisplay");
772   Если (const FPlacementCategoryInfo* RegisteredInfo = PlacementModeModule.GetRegisteredPlacementCategory(PlacementModeCategoryHandle))
774     Возвращает RegisteredInfo
776   Иначе
778     Объявляет — FPlacementCategoryInfo Info( LOCTEXT("DisplayClusterCategoryName", "nDisplay"), FSlateIcon(FDisplayClusterLaunchEditorStyle::Get().GetStyleSetName(), "Icons.DisplayCluster"), PlacementModeCategoryHandle, TEXT("nDisplay"), 25 );
786     Вызывает IPlacementModeModule::Get().RegisterPlacementCategory(Info)
790     Возвращает PlacementModeModule.GetRegisteredPlacementCategory(PlacementModeCategoryHandle)
794 Возвращает nullptr
```

<a id="sym-169016"></a>

## FDisplayClusterLaunchEditorModule::GetSelectedNodesListText

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 797 · function

```
FText FDisplayClusterLaunchEditorModule::GetSelectedNodesListText() const
```

AST · строки 797–809

```
799 Если (SelectedDisplayClusterConfigActorNodes.Num() > 0)
801   Объявляет — FString JoinedNodes = FString::Join(SelectedDisplayClusterConfigActorNodes, TEXT("\n"));
802   Объявляет — int32 IndexOfBreakOrLengthIfNoBreakFound = JoinedNodes.Find(TEXT("\n"));
803   Если (IndexOfBreakOrLengthIfNoBreakFound == INDEX_NONE)
803     Записывает в IndexOfBreakOrLengthIfNoBreakFound значение JoinedNodes.Len()
804   Вызывает JoinedNodes.InsertAt(IndexOfBreakOrLengthIfNoBreakFound, " ({0})")
806   Возвращает FText::Format(FText::FromString(JoinedNodes), LOCTEXT("PrimaryNode", "Primary"))
808 Возвращает FText::GetEmpty()
```

<a id="sym-169017"></a>

## FDisplayClusterLaunchEditorModule::GetProjectSettingsArguments

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 811 · function

```
void FDisplayClusterLaunchEditorModule::GetProjectSettingsArguments(const UDisplayClusterLaunchEditorProjectSettings * ProjectSettings,FString & ConcatenatedCommandLineArguments,FString & ConcatenatedConsoleCommands,TSet<FString> & DPCvars,FString & ConcatenatedLogCommands)
```

AST · строки 811–874

```
816 Перебор — for (const FString& CommandLineArgument : ProjectSettings->CommandLineArguments)
818   Если (!CommandLineArgument.IsEmpty())
820     Обновляет ConcatenatedCommandLineArguments операцией += с FString::Printf(TEXT(" -%s "), *CommandLineArgument)
824 Вызывает ConcatenatedCommandLineArguments.TrimStartAndEndInline()
828 Объявляет — TArray<FString> CollectedCommands;
830 Объявляет — auto ConsoleVariablesAssetLambda = [](FSoftObjectPath InAssetSoftPath, TArray<FString> OutCollectedCommands) { if (InAssetSoftPath.IsValid()) { if (TObjectPtr<UConsoleVariablesAsset> CvarAsset = Cast<UConsoleVariablesAsset>(InAssetSoftPath.TryLoad())) { OutCollectedCommands.Append(CvarAsset->GetSavedCommandsAsStringArray()); } else { UE_LOGF(LogDisplayClusterLaunchEditor, Warning, "%s: The specified Console Variables Asset was not valid: %ls.", __FUNCTION__, *InAssetSoftPath.GetAssetName()); } } };
845 Вызывает ConsoleVariablesAssetLambda(ProjectSettings->ConsoleVariablesPreset, CollectedCommands)
846 Вызывает ConsoleVariablesAssetLambda(SelectedAdditionalConsoleVariablesAsset, CollectedCommands)
849 Вызывает CollectedCommands.Append(ProjectSettings->AdditionalConsoleCommands.Array())
851 Обновляет ConcatenatedConsoleCommands операцией += с FString::Join(CollectedCommands, TEXT(","))
854 Вызывает DPCvars.Append(ProjectSettings->AdditionalConsoleVariables)
858 Перебор — for (const FDisplayClusterLaunchLoggingConstruct& LoggingConstruct : ProjectSettings->Logging)
860   Если (!LoggingConstruct.Category.IsNone())
862     Обновляет ConcatenatedLogCommands операцией += с FString::Printf(TEXT("%s %s, "), *LoggingConstruct.Category.ToString(), *EnumToString("EDisplayClusterLaunchLogVerbosity", (int32)LoggingConstruct.VerbosityLevel.GetValue()))
870 Вызывает ConcatenatedLogCommands.TrimStartAndEndInline()
872 Записывает в ConcatenatedLogCommands значение ConcatenatedLogCommands.LeftChop(1)
```

<a id="sym-169018"></a>

## FDisplayClusterLaunchEditorModule::GetProjectSettingsArguments::__anon802ac5d20402

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 831 · function

```
FDisplayClusterLaunchEditorModule::GetProjectSettingsArguments::__anon802ac5d20402(FSoftObjectPath InAssetSoftPath, TArray<FString> OutCollectedCommands)
```

Лямбда AST · строки 831–843

```
830 Захват лямбды — []
832 Если (InAssetSoftPath.IsValid())
834   Если (TObjectPtr<UConsoleVariablesAsset> CvarAsset = Cast<UConsoleVariablesAsset>(InAssetSoftPath.TryLoad()))
836     Вызывает OutCollectedCommands.Append(CvarAsset->GetSavedCommandsAsStringArray())
838   Иначе
840     Вызывает UE_LOGF(LogDisplayClusterLaunchEditor, Warning, "%s: The specified Console Variables Asset was not valid: %ls.", __FUNCTION__, *InAssetSoftPath.GetAssetName())
```

<a id="sym-169019"></a>

## FDisplayClusterLaunchEditorModule::GetAllDisplayClusterConfigsInWorld

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 877 · function

```
TArray<TWeakObjectPtr<ADisplayClusterRootActor>> FDisplayClusterLaunchEditorModule::GetAllDisplayClusterConfigsInWorld()
```

AST · строки 877–893

```
879 Объявляет — TArray<TWeakObjectPtr<ADisplayClusterRootActor>> CachedDisplayClusterActors;
880 Цикл — for (TActorIterator<ADisplayClusterRootActor> Itr(GetCurrentWorld()); Itr; ++Itr)
882   Если (ADisplayClusterRootActor* RootActor = *Itr)
884     Вызывает CachedDisplayClusterActors.Add(RootActor)
887 Записывает в bAreConfigsFoundInWorld значение CachedDisplayClusterActors.Num() > 0
888 Вызывает CachedDisplayClusterActors.Sort([](const TWeakObjectPtr<ADisplayClusterRootActor>& A, const TWeakObjectPtr<ADisplayClusterRootActor>& B) { return A->GetActorLabel() < B->GetActorLabel(); })
892 Возвращает CachedDisplayClusterActors
```

<a id="sym-169020"></a>

## FDisplayClusterLaunchEditorModule::GetAllDisplayClusterConfigsInWorld::__anon802ac5d20502

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 889 · function

```
FDisplayClusterLaunchEditorModule::GetAllDisplayClusterConfigsInWorld::__anon802ac5d20502(const TWeakObjectPtr<ADisplayClusterRootActor>& A, const TWeakObjectPtr<ADisplayClusterRootActor>& B)
```

Лямбда AST · строки 889–891

```
888 Захват лямбды — []
890 Возвращает A->GetActorLabel() < B->GetActorLabel()
```

<a id="sym-169021"></a>

## FDisplayClusterLaunchEditorModule::DoesCurrentWorldHaveDisplayClusterConfig

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 895 · function

```
bool FDisplayClusterLaunchEditorModule::DoesCurrentWorldHaveDisplayClusterConfig()
```

AST · строки 895–898

```
897 Возвращает bAreConfigsFoundInWorld
```

<a id="sym-169022"></a>

## FDisplayClusterLaunchEditorModule::ApplyDisplayClusterConfigOverrides

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 900 · function

```
void FDisplayClusterLaunchEditorModule::ApplyDisplayClusterConfigOverrides(UDisplayClusterConfigurationData * ConfigDataCopy)
```

AST · строки 900–941

```
902 Если (!ConfigDataCopy->Scene)
904   Записывает в ConfigDataCopy->Scene значение NewObject<UDisplayClusterConfigurationScene>(ConfigDataCopy, NAME_None, RF_ArchetypeObject | RF_Public )
911 Объявляет — bool bIsConfigPrimaryNodeInActiveNodes = false;
912 Объявляет — const bool bIsPrimaryNodeUnset = SelectedDisplayClusterConfigActorPrimaryNode.IsEmpty();
913 Если (bIsPrimaryNodeUnset)
915   Записывает в bIsConfigPrimaryNodeInActiveNodes значение SelectedDisplayClusterConfigActorNodes.Contains(ConfigDataCopy->Cluster->PrimaryNode.Id)
918 Иначе
920   Записывает в ConfigDataCopy->Cluster->PrimaryNode.Id значение SelectedDisplayClusterConfigActorPrimaryNode
923 Операция — using NodeMapType = decltype(UDisplayClusterConfigurationCluster::Nodes);
924 Объявляет — NodeMapType ActiveNodes;
925 Объявляет — NodeMapType NodesInConfig = ConfigDataCopy->Cluster->Nodes;
926 Цикл — for (int32 NodeIndex = 0; NodeIndex < SelectedDisplayClusterConfigActorNodes.Num(); NodeIndex++)
928   Объявляет — FString NodeId = SelectedDisplayClusterConfigActorNodes[NodeIndex];
929   Если (TObjectPtr<UDisplayClusterConfigurationClusterNode>* Node = NodesInConfig.Find(NodeId))
931     Вызывает ActiveNodes.Add(NodeId, *Node)
932     Записывает в (*Node)->Host значение "127.0.0.1"
934     Если (bIsPrimaryNodeUnset && !bIsConfigPrimaryNodeInActiveNodes && ActiveNodes.Num() == 1)
936       Записывает в ConfigDataCopy->Cluster->PrimaryNode.Id значение NodeId
940 Записывает в ConfigDataCopy->Cluster->Nodes значение ActiveNodes
```

<a id="sym-169023"></a>

## FDisplayClusterLaunchEditorModule::RefreshSelectedDisplayActor

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 943 · function

```
void FDisplayClusterLaunchEditorModule::RefreshSelectedDisplayActor()
```

AST · строки 943–961

```
945 Если (!SelectedDisplayClusterConfigActor.IsValid() || !Cast<ADisplayClusterRootActor>(SelectedDisplayClusterConfigActor.ResolveObject()))
947   Перебор — for (const TWeakObjectPtr<ADisplayClusterRootActor>& Config : GetAllDisplayClusterConfigsInWorld())
949     Если (ADisplayClusterRootActor* ConfigPtr = Config.Get())
951       Объявляет — TArray<FString> NodeNames;
952       Вызывает ConfigPtr->GetConfigData()->Cluster->Nodes.GenerateKeyArray(NodeNames)
953       Если (NodeNames.Num() > 0)
955         Вызывает SetSelectedDisplayClusterConfigActor(ConfigPtr)
956         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-169024"></a>

## FDisplayClusterLaunchEditorModule::SetSelectedDisplayClusterConfigActor

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 963 · function

```
void FDisplayClusterLaunchEditorModule::SetSelectedDisplayClusterConfigActor(ADisplayClusterRootActor * SelectedActor)
```

AST · строки 963–975

```
965 Если (SelectedActor)
967   Объявляет — const FSoftObjectPath AsSoftObjectPath(SelectedActor);
968   Если (AsSoftObjectPath != SelectedDisplayClusterConfigActor)
970     Записывает в SelectedDisplayClusterConfigActor значение AsSoftObjectPath
971     Вызывает SelectedDisplayClusterConfigActorNodes.Empty()
972     Вызывает SelectFirstNode(SelectedActor)
```

<a id="sym-169025"></a>

## FDisplayClusterLaunchEditorModule::ToggleDisplayClusterConfigActorNodeSelected

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 977 · function

```
void FDisplayClusterLaunchEditorModule::ToggleDisplayClusterConfigActorNodeSelected(FString InNodeName)
```

AST · строки 977–999

```
979 Если (IsDisplayClusterConfigActorNodeSelected(InNodeName))
981   Вызывает SelectedDisplayClusterConfigActorNodes.Remove(InNodeName)
983 Иначе
985   Вызывает SelectedDisplayClusterConfigActorNodes.Add(InNodeName)
989 Если (SelectedDisplayClusterConfigActorNodes.Num() == 0)
991   Записывает в SelectedDisplayClusterConfigActorPrimaryNode значение ""
995 Если (SelectedDisplayClusterConfigActorNodes.Num() == 1)
997   Записывает в SelectedDisplayClusterConfigActorPrimaryNode значение SelectedDisplayClusterConfigActorNodes[0]
```

<a id="sym-169026"></a>

## FDisplayClusterLaunchEditorModule::IsDisplayClusterConfigActorNodeSelected

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1001 · function

```
bool FDisplayClusterLaunchEditorModule::IsDisplayClusterConfigActorNodeSelected(FString InNodeName)
```

Возвращает результат SelectedDisplayClusterConfigActorNodes.Contains с аргументами InNodeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1001–1004

```
1003 Возвращает SelectedDisplayClusterConfigActorNodes.Contains(InNodeName)
```

<a id="sym-169027"></a>

## FDisplayClusterLaunchEditorModule::SetSelectedConsoleVariablesAsset

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1006 · function

```
void FDisplayClusterLaunchEditorModule::SetSelectedConsoleVariablesAsset(const FAssetData InConsoleVariablesAsset)
```

AST · строки 1006–1016

```
1008 Если (SelectedAdditionalConsoleVariablesAsset.GetAssetName().Equals(InConsoleVariablesAsset.AssetName.ToString()))
1010   Вызывает SelectedAdditionalConsoleVariablesAsset.Reset()
1012 Иначе
1014   Записывает в SelectedAdditionalConsoleVariablesAsset значение InConsoleVariablesAsset.ToSoftObjectPath()
```

<a id="sym-169028"></a>

## FDisplayClusterLaunchEditorModule::SelectFirstNode

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1018 · function

```
void FDisplayClusterLaunchEditorModule::SelectFirstNode(ADisplayClusterRootActor * InConfig)
```

AST · строки 1018–1048

```
1020 Объявляет — TArray<FString> NodeNames;
1021 Вызывает InConfig->GetConfigData()->Cluster->Nodes.GenerateKeyArray(NodeNames)
1022 Если (NodeNames.Num() == 0)
1024   Вызывает UE_LOGF(LogDisplayClusterLaunchEditor, Error, "%s: Unable to launch nDisplay because there are no nDisplay nodes in the selected nDisplay Config named '%ls'.", __FUNCTION__, *InConfig->GetActorNameOrLabel())
1025   Завершает вызов без значения
1028 Вызывает SelectedDisplayClusterConfigActorNodes.SetNum( Algo::StableRemoveIf( SelectedDisplayClusterConfigActorNodes, [NodeNames](const FString& SelectedNode) { return !NodeNames.Contains(SelectedNode); } ) )
1038 Если (SelectedDisplayClusterConfigActorNodes.Num() == 0)
1040   Объявляет — const FString& NodeName = NodeNames[0];
1041   Вызывает UE_LOGF(LogDisplayClusterLaunchEditor, Verbose, "%s: Selected nDisplay nodes were not found on the selected DisplayClusterRootActor. We will select the first valid node.", __FUNCTION__)
1042   Вызывает SelectedDisplayClusterConfigActorNodes.Add(NodeName)
1043   Вызывает UE_LOGF(LogDisplayClusterLaunchEditor, Verbose, "%s: Adding first valid node named '%ls' to selected nodes.", __FUNCTION__, *NodeName)
1047 Записывает в SelectedDisplayClusterConfigActorPrimaryNode значение SelectedDisplayClusterConfigActorNodes[0]
```

<a id="sym-169029"></a>

## FDisplayClusterLaunchEditorModule::SelectFirstNode::__anon802ac5d20602

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1032 · function

```
FDisplayClusterLaunchEditorModule::SelectFirstNode::__anon802ac5d20602(const FString& SelectedNode)
```

Лямбда AST · строки 1032–1034

```
1031 Захват лямбды — [NodeNames]
1033 Возвращает !NodeNames.Contains(SelectedNode)
```

<a id="sym-169030"></a>

## FDisplayClusterLaunchEditorModule::CreateToolbarMenuEntries

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1050 · function

```
TSharedRef<SWidget> FDisplayClusterLaunchEditorModule::CreateToolbarMenuEntries()
```

AST · строки 1050–1075

```
1052 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
1054 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
1055 Объявляет — TArray<TWeakObjectPtr<ADisplayClusterRootActor>> DisplayClusterConfigs = GetAllDisplayClusterConfigsInWorld();
1056 Вызывает MenuBuilder.BeginSection("DisplayClusterLaunch", LOCTEXT("DisplayClusterLauncher", "Launch nDisplay"))
1058 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DisplayClusterLaunchLastNode", "Launch Last Node Configuration"), LOCTEXT("DisplayClusterLaunchLastNodeTooltip", "Launch the last node configuration."), FSlateIcon(FDisplayClusterLaunchEditorStyle::Get().GetStyleSetName(), "Icons.DisplayClusterLaunchPlay"), FUIAction( FExecuteAction::CreateRaw(this, &FDisplayClusterLaunchEditorModule::TryLaunchDisplayClusterProcess), FCanExecuteAction::CreateRaw(this, &FDisplayClusterLaunchEditorModule::DoesCurrentWorldHaveDisplayClusterConfig) ), NAME_None )
1069 Вызывает MenuBuilder.EndSection()
1070 Вызывает AddDisplayClusterLaunchConfigurations(AssetRegistry, MenuBuilder, DisplayClusterConfigs)
1071 Вызывает AddDisplayClusterLaunchNodes(AssetRegistry, MenuBuilder)
1072 Вызывает AddConsoleVariablesEditorAssetsToToolbarMenu(AssetRegistry, MenuBuilder)
1073 Вызывает AddOptionsToToolbarMenu(MenuBuilder)
1074 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-169031"></a>

## FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchConfigurations

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1077 · function

```
void FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchConfigurations(IAssetRegistry * AssetRegistry,FMenuBuilder & MenuBuilder,TArray<TWeakObjectPtr<ADisplayClusterRootActor>> & DisplayClusterConfigs)
```

AST · строки 1077–1132

```
1080 Вызывает MenuBuilder.BeginSection("DisplayClusterLaunchConfigurations", LOCTEXT("DisplayClusterLaunchConfigurations", "Configuration"))
1082 Если (DisplayClusterConfigs.Num())
1085   Объявляет — bool bIsConfigActorValid = false;
1086   Если (ADisplayClusterRootActor* SelectedActor = Cast<ADisplayClusterRootActor>(SelectedDisplayClusterConfigActor.ResolveObject()))
1088     Записывает в bIsConfigActorValid значение DisplayClusterConfigs.ContainsByPredicate([SelectedActor](TWeakObjectPtr<ADisplayClusterRootActor>& Comparator) { return Comparator.IsValid() && SelectedActor == Comparator.Get(); })
1093   Если (!bIsConfigActorValid)
1095     Вызывает SetSelectedDisplayClusterConfigActor(DisplayClusterConfigs[0].Get())
1098   Перебор — for (const TWeakObjectPtr<ADisplayClusterRootActor>& Node : DisplayClusterConfigs)
1100     Если (!Node.IsValid())
1102       Переходит к следующей итерации — continue;
1105     Объявляет — const FText NodeName = FText::FromString(Node->GetActorLabel());
1106     Объявляет — const FText DisplayClusterConfigTooltip = FText::Format(LOCTEXT("SelectDisplayClusterConfigFormat","Select configuration '{0}'"), NodeName);
1109     Вызывает MenuBuilder.AddMenuEntry( NodeName, DisplayClusterConfigTooltip, FSlateIcon(FDisplayClusterLaunchEditorStyle::Get().GetStyleSetName(),"Icons.DisplayCluster"), FUIAction( FExecuteAction::CreateRaw(this, &FDisplayClusterLaunchEditorModule::SetSelectedDisplayClusterConfigActor, Node.Get()), FCanExecuteAction::CreateRaw(this, &FDisplayClusterLaunchEditorModule::DoesCurrentWorldHaveDisplayClusterConfig), FIsActionChecked::CreateLambda([this, Node]() { return SelectedDisplayClusterConfigActor == FSoftObjectPath(Node.Get()); }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1123 Иначе
1125   Вызывает SelectedDisplayClusterConfigActor.Reset()
1127   Вызывает MenuBuilder.AddWidget(SNullWidget::NullWidget, LOCTEXT("NoDisplayClusterConfigAssetInLevelText", "Add an nDisplay configuration asset to\nthe current level to launch nDisplay."))
1131 Вызывает MenuBuilder.EndSection()
```

<a id="sym-169032"></a>

## FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchConfigurations::__anon802ac5d20702

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1089 · function

```
FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchConfigurations::__anon802ac5d20702(TWeakObjectPtr<ADisplayClusterRootActor>& Comparator)
```

Лямбда AST · строки 1089–1091

```
1088 Захват лямбды — [SelectedActor]
1090 Возвращает Comparator.IsValid() && SelectedActor == Comparator.Get()
```

<a id="sym-169033"></a>

## FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchConfigurations::__anon802ac5d20802

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1116 · function

```
FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchConfigurations::__anon802ac5d20802()
```

Лямбда AST · строки 1116–1116

```
1116 Захват лямбды — [this, Node]
1116 Возвращает SelectedDisplayClusterConfigActor == FSoftObjectPath(Node.Get())
```

<a id="sym-169034"></a>

## FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1134 · function

```
void FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes(IAssetRegistry * AssetRegistry,FMenuBuilder & MenuBuilder)
```

AST · строки 1134–1266

```
1136 Вызывает MenuBuilder.BeginSection("DisplayClusterLaunchNodes", LOCTEXT("DisplayClusterLaunchNodes", "Nodes"))
1140 Вызывает MenuBuilder.AddMenuEntry( TAttribute<FText>::CreateLambda( [this] () { const int32 NodeCount = SelectedDisplayClusterConfigActorNodes.Num(); if (NodeCount > 0) { if (NodeCount == 1) { return FText::Format( LOCTEXT("SelectedSingleNodeFormat", "'{0}' Selected"), FText::FromString(SelectedDisplayClusterConfigActorNodes[0])); } else { return FText::Format( LOCTEXT("SelectedMultipleNodesFormat", "Selected {0} Nodes"), FText::AsNumber(NodeCount)); } } else { return LOCTEXT("NoDisplayClusterLaunchNodesSelected", "Please select nDisplay nodes to launch."); } } ), TAttribute<FText>::CreateRaw( this, &FDisplayClusterLaunchEditorModule::GetSelectedNodesListText ), FSlateIcon(FDisplayClusterLaunchEditorStyle::Get().GetStyleSetName(),"Icons.DisplayClusterNode"), FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda([]() { return false; }) ), NAME_None, EUserInterfaceActionType::None )
1178 Вызывает MenuBuilder.AddWrapperSubMenu( LOCTEXT("SelectDisplayClusterNodes","Select nDisplay Nodes"), LOCTEXT("SelectDisplayClusterNodesTooltip","Select nDisplay Nodes.\nThe first node selected will be designated as the primary node when launched unless otherwise specified."), FOnGetContent::CreateLambda([this]() { FMenuBuilder NewMenuBuilder(false, nullptr); NewMenuBuilder.AddSubMenu( TAttribute<FText>::CreateLambda([this]() { return FText::Format( LOCTEXT("SelectPrimaryNodeFormat","Select Primary Node ({0})"), SelectedDisplayClusterConfigActorPrimaryNode.IsEmpty() ? LOCTEXT("None", "None") : FText::FromString(SelectedDisplayClusterConfigActorPrimaryNode)); }), LOCTEXT("SelectPrimaryNode", "Select the Primary Node"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& InMenuBuilder) { const FText NodeTooltip = LOCTEXT("MakePrimaryNodeTooltip", "Make this node the new Primary Node. Does not affect the original configuration."); for (const FString& SelectedNode : SelectedDisplayClusterConfigActorNodes) { InMenuBuilder.AddMenuEntry( FText::FromString(SelectedNode), NodeTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SelectedNode]() { SelectedDisplayClusterConfigActorPrimaryNode = SelectedNode; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, SelectedNode]() { return SelectedDisplayClusterConfigActorPrimaryNode == SelectedNode; }) ), NAME_None, EUserInterfaceActionType::RadioButton ); } }), FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda([this]() { return SelectedDisplayClusterConfigActorNodes.Num() > 0; }) ), NAME_None, EUserInterfaceActionType::None ); NewMenuBuilder.AddSeparator(); if (ADisplayClusterRootActor* SelectedActor = Cast<ADisplayClusterRootActor>(SelectedDisplayClusterConfigActor.ResolveObject())) { TArray<FString> NodeNames; SelectedActor->GetConfigData()->Cluster->Nodes.GenerateKeyArray(NodeNames); for (const FString& NodeName : NodeNames) { const FText DisplayClusterNodeName = FText::FromString(NodeName); const FText DisplayClusterNodeTooltip = FText::Format(LOCTEXT("SelectDisplayClusterNodeFormat","Select node '{0}'"), DisplayClusterNodeName); NewMenuBuilder.AddMenuEntry( DisplayClusterNodeName, DisplayClusterNodeTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateRaw( this, &FDisplayClusterLaunchEditorModule::ToggleDisplayClusterConfigActorNodeSelected, NodeName), FCanExecuteAction(), FIsActionChecked::CreateRaw( this, &FDisplayClusterLaunchEditorModule::IsDisplayClusterConfigActorNodeSelected, NodeName) ), NAME_None, EUserInterfaceActionType::Check ); } } return NewMenuBuilder.MakeWidget(); }), FSlateIcon(FDisplayClusterLaunchEditorStyle::Get().GetStyleSetName(),"Icons.DisplayClusterNode") )
1264 Вызывает MenuBuilder.EndSection()
```

<a id="sym-169035"></a>

## FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes::__anon802ac5d20902

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1143 · function

```
FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes::__anon802ac5d20902()
```

Лямбда AST · строки 1143–1164

```
1142 Захват лямбды — [this]
1144 Объявляет — const int32 NodeCount = SelectedDisplayClusterConfigActorNodes.Num();
1146 Если (NodeCount > 0)
1148   Если (NodeCount == 1)
1150     Возвращает FText::Format( LOCTEXT("SelectedSingleNodeFormat", "'{0}' Selected"), FText::FromString(SelectedDisplayClusterConfigActorNodes[0]))
1154   Иначе
1156     Возвращает FText::Format( LOCTEXT("SelectedMultipleNodesFormat", "Selected {0} Nodes"), FText::AsNumber(NodeCount))
1160 Иначе
1162   Возвращает LOCTEXT("NoDisplayClusterLaunchNodesSelected", "Please select nDisplay nodes to launch.")
```

<a id="sym-169036"></a>

## FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes::__anon802ac5d20a02

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1172 · function

```
FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes::__anon802ac5d20a02()
```

Лямбда AST · строки 1172–1172

```
1172 Захват лямбды — []
1172 Возвращает false
```

<a id="sym-169037"></a>

## FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes::__anon802ac5d20b02

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1182 · function

```
FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes::__anon802ac5d20b02()
```

Лямбда AST · строки 1182–1261

```
1181 Захват лямбды — [this]
1183 Объявляет — FMenuBuilder NewMenuBuilder(false, nullptr);
1184 Вызывает NewMenuBuilder.AddSubMenu( TAttribute<FText>::CreateLambda([this]() { return FText::Format( LOCTEXT("SelectPrimaryNodeFormat","Select Primary Node ({0})"), SelectedDisplayClusterConfigActorPrimaryNode.IsEmpty() ? LOCTEXT("None", "None") : FText::FromString(SelectedDisplayClusterConfigActorPrimaryNode)); }), LOCTEXT("SelectPrimaryNode", "Select the Primary Node"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& InMenuBuilder) { const FText NodeTooltip = LOCTEXT("MakePrimaryNodeTooltip", "Make this node the new Primary Node. Does not affect the original configuration."); for (const FString& SelectedNode : SelectedDisplayClusterConfigActorNodes) { InMenuBuilder.AddMenuEntry( FText::FromString(SelectedNode), NodeTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SelectedNode]() { SelectedDisplayClusterConfigActorPrimaryNode = SelectedNode; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, SelectedNode]() { return SelectedDisplayClusterConfigActorPrimaryNode == SelectedNode; }) ), NAME_None, EUserInterfaceActionType::RadioButton ); } }), FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda([this]() { return SelectedDisplayClusterConfigActorNodes.Num() > 0; }) ), NAME_None, EUserInterfaceActionType::None )
1231 Вызывает NewMenuBuilder.AddSeparator()
1232 Если (ADisplayClusterRootActor* SelectedActor = Cast<ADisplayClusterRootActor>(SelectedDisplayClusterConfigActor.ResolveObject()))
1234   Объявляет — TArray<FString> NodeNames;
1235   Вызывает SelectedActor->GetConfigData()->Cluster->Nodes.GenerateKeyArray(NodeNames)
1237   Перебор — for (const FString& NodeName : NodeNames)
1239     Объявляет — const FText DisplayClusterNodeName = FText::FromString(NodeName);
1241     Объявляет — const FText DisplayClusterNodeTooltip = FText::Format(LOCTEXT("SelectDisplayClusterNodeFormat","Select node '{0}'"), DisplayClusterNodeName);
1244     Вызывает NewMenuBuilder.AddMenuEntry( DisplayClusterNodeName, DisplayClusterNodeTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateRaw( this, &FDisplayClusterLaunchEditorModule::ToggleDisplayClusterConfigActorNodeSelected, NodeName), FCanExecuteAction(), FIsActionChecked::CreateRaw( this, &FDisplayClusterLaunchEditorModule::IsDisplayClusterConfigActorNodeSelected, NodeName) ), NAME_None, EUserInterfaceActionType::Check )
1260 Возвращает NewMenuBuilder.MakeWidget()
```

<a id="sym-169038"></a>

## FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes::__anon802ac5d20b02::__anon802ac5d20c02

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1186 · function

```
FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes::__anon802ac5d20b02::__anon802ac5d20c02()
```

Лямбда AST · строки 1186–1192

```
1185 Захват лямбды — [this]
1187 Возвращает FText::Format( LOCTEXT("SelectPrimaryNodeFormat","Select Primary Node ({0})"), SelectedDisplayClusterConfigActorPrimaryNode.IsEmpty() ? LOCTEXT("None", "None") : FText::FromString(SelectedDisplayClusterConfigActorPrimaryNode))
```

<a id="sym-169039"></a>

## FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes::__anon802ac5d20b02::__anon802ac5d20d02

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1195 · function

```
FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes::__anon802ac5d20b02::__anon802ac5d20d02(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 1195–1220

```
1194 Захват лямбды — [this]
1196 Объявляет — const FText NodeTooltip = LOCTEXT("MakePrimaryNodeTooltip", "Make this node the new Primary Node. Does not affect the original configuration.");
1199 Перебор — for (const FString& SelectedNode : SelectedDisplayClusterConfigActorNodes)
1201   Вызывает InMenuBuilder.AddMenuEntry( FText::FromString(SelectedNode), NodeTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SelectedNode]() { SelectedDisplayClusterConfigActorPrimaryNode = SelectedNode; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, SelectedNode]() { return SelectedDisplayClusterConfigActorPrimaryNode == SelectedNode; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-169040"></a>

## FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes::__anon802ac5d20b02::__anon802ac5d20d02::__anon802ac5d20e02

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1207 · function

```
FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes::__anon802ac5d20b02::__anon802ac5d20d02::__anon802ac5d20e02()
```

Лямбда AST · строки 1207–1209

```
1206 Захват лямбды — [this, SelectedNode]
1208 Записывает в SelectedDisplayClusterConfigActorPrimaryNode значение SelectedNode
```

<a id="sym-169041"></a>

## FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes::__anon802ac5d20b02::__anon802ac5d20d02::__anon802ac5d20f02

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1212 · function

```
FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes::__anon802ac5d20b02::__anon802ac5d20d02::__anon802ac5d20f02()
```

Лямбда AST · строки 1212–1214

```
1211 Захват лямбды — [this, SelectedNode]
1213 Возвращает SelectedDisplayClusterConfigActorPrimaryNode == SelectedNode
```

<a id="sym-169042"></a>

## FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes::__anon802ac5d20b02::__anon802ac5d21002

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1224 · function

```
FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes::__anon802ac5d20b02::__anon802ac5d21002()
```

Лямбда AST · строки 1224–1226

```
1223 Захват лямбды — [this]
1225 Возвращает SelectedDisplayClusterConfigActorNodes.Num() > 0
```

<a id="sym-169043"></a>

## FDisplayClusterLaunchEditorModule::AddConsoleVariablesEditorAssetsToToolbarMenu

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1268 · function

```
void FDisplayClusterLaunchEditorModule::AddConsoleVariablesEditorAssetsToToolbarMenu(IAssetRegistry * AssetRegistry,FMenuBuilder & MenuBuilder)
```

AST · строки 1268–1321

```
1271 Объявляет — TArray<FAssetData> FoundConsoleVariablesAssets;
1272 Вызывает AssetRegistry->GetAssetsByClass(FTopLevelAssetPath(TEXT("/Script/ConsoleVariablesEditorRuntime"), TEXT("ConsoleVariablesAsset")), FoundConsoleVariablesAssets, true)
1274 Если (FoundConsoleVariablesAssets.Num())
1276   Вызывает MenuBuilder.BeginSection("DisplayClusterLaunchCvars", LOCTEXT("DisplayClusterLaunch_AdditionalConsoleVariablesAsset", "Additional Console Variables Asset"))
1278   Объявляет — const FText ConsoleVariablesAssetTooltip = LOCTEXT("SelectConsoleVariablesAssetTooltip","Select Additional Console Variables Asset. This asset will be in addition to and its commands will be executed after the one defined in project settings.");
1280   Вызывает MenuBuilder.AddSubMenu( TAttribute<FText>::Create( [this]() { FText OutText = SelectedAdditionalConsoleVariablesAsset.IsValid() ? FText::FromString(SelectedAdditionalConsoleVariablesAsset.GetAssetName()) : LOCTEXT("NoneSelected", "None Selected"); return OutText; }), ConsoleVariablesAssetTooltip, FNewMenuDelegate::CreateLambda([this, FoundConsoleVariablesAssets](FMenuBuilder& NewMenuBuilder) { for (const FAssetData& Asset : FoundConsoleVariablesAssets) { const FText ConsoleVariablesAssetName = FText::FromName(Asset.AssetName); const FText ConsoleVariablesAssetTooltip = FText::Format(LOCTEXT("SelectConsoleVariablesAssetFormatLong","Select Console Variables Asset '{0}'"), ConsoleVariablesAssetName); NewMenuBuilder.AddMenuEntry( ConsoleVariablesAssetName, ConsoleVariablesAssetTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FDisplayClusterLaunchEditorModule::SetSelectedConsoleVariablesAsset, Asset), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this, Asset](){ return SelectedAdditionalConsoleVariablesAsset.GetAssetName().Equals(Asset.AssetName.ToString()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::RadioButton ); } }), FUIAction(FExecuteAction(), FCanExecuteAction::CreateRaw(this, &FDisplayClusterLaunchEditorModule::DoesCurrentWorldHaveDisplayClusterConfig)), NAME_None, EUserInterfaceActionType::None, false, FSlateIcon(FDisplayClusterLaunchEditorStyle::Get().GetStyleSetName(),"Icons.ConsoleVariablesEditor") )
1319   Вызывает MenuBuilder.EndSection()
```

<a id="sym-169044"></a>

## FDisplayClusterLaunchEditorModule::AddConsoleVariablesEditorAssetsToToolbarMenu::__anon802ac5d21102

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1283 · function

```
FDisplayClusterLaunchEditorModule::AddConsoleVariablesEditorAssetsToToolbarMenu::__anon802ac5d21102()
```

Лямбда AST · строки 1283–1289

```
1282 Захват лямбды — [this]
1284 Объявляет — FText OutText = SelectedAdditionalConsoleVariablesAsset.IsValid() ? FText::FromString(SelectedAdditionalConsoleVariablesAsset.GetAssetName()) : LOCTEXT("NoneSelected", "None Selected");
1288 Возвращает OutText
```

<a id="sym-169045"></a>

## FDisplayClusterLaunchEditorModule::AddConsoleVariablesEditorAssetsToToolbarMenu::__anon802ac5d21202

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1292 · function

```
FDisplayClusterLaunchEditorModule::AddConsoleVariablesEditorAssetsToToolbarMenu::__anon802ac5d21202(FMenuBuilder& NewMenuBuilder)
```

Лямбда AST · строки 1292–1311

```
1291 Захват лямбды — [this, FoundConsoleVariablesAssets]
1293 Перебор — for (const FAssetData& Asset : FoundConsoleVariablesAssets)
1295   Объявляет — const FText ConsoleVariablesAssetName = FText::FromName(Asset.AssetName);
1296   Объявляет — const FText ConsoleVariablesAssetTooltip = FText::Format(LOCTEXT("SelectConsoleVariablesAssetFormatLong","Select Console Variables Asset '{0}'"), ConsoleVariablesAssetName);
1298   Вызывает NewMenuBuilder.AddMenuEntry( ConsoleVariablesAssetName, ConsoleVariablesAssetTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FDisplayClusterLaunchEditorModule::SetSelectedConsoleVariablesAsset, Asset), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this, Asset](){ return SelectedAdditionalConsoleVariablesAsset.GetAssetName().Equals(Asset.AssetName.ToString()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-169046"></a>

## FDisplayClusterLaunchEditorModule::AddConsoleVariablesEditorAssetsToToolbarMenu::__anon802ac5d21202::__anon802ac5d21302

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1305 · function

```
FDisplayClusterLaunchEditorModule::AddConsoleVariablesEditorAssetsToToolbarMenu::__anon802ac5d21202::__anon802ac5d21302()
```

Лямбда AST · строки 1305–1305

```
1305 Захват лямбды — [this, Asset]
1305 Возвращает SelectedAdditionalConsoleVariablesAsset.GetAssetName().Equals(Asset.AssetName.ToString()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-169047"></a>

## FDisplayClusterLaunchEditorModule::AddOptionsToToolbarMenu

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1323 · function

```
void FDisplayClusterLaunchEditorModule::AddOptionsToToolbarMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1323–1389

```
1325 Вызывает MenuBuilder.BeginSection("DisplayClusterLaunchOptions", LOCTEXT("DisplayClusterLaunchOptions", "Options"))
1327 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ConnectToMultiUserLabel", "Connect to Multi-User"), LOCTEXT("ConnectToMultiUserTooltip", "Connect to Multi-User"), FSlateIcon(FDisplayClusterLaunchEditorStyle::Get().GetStyleSetName(),"Icons.MultiUser"), FUIAction( FExecuteAction::CreateLambda([this]() { UDisplayClusterLaunchEditorProjectSettings* Settings = GetMutableDefault<UDisplayClusterLaunchEditorProjectSettings>(); Settings->bConnectToMultiUser = !GetConnectToMultiUser(); Settings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FDisplayClusterLaunchEditorModule::GetConnectToMultiUser) ), NAME_None, EUserInterfaceActionType::Check )
1344 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EnableUnrealInsightsLabel", "Enable Unreal Insights"), LOCTEXT("EnableUnrealInsightsTooltip", "Enable Unreal Insights"), FSlateIcon(FAppStyle::Get().GetStyleSetName(),"UnrealInsights.MenuIcon"), FUIAction( FExecuteAction::CreateLambda([this]() { UDisplayClusterLaunchEditorProjectSettings* Settings = GetMutableDefault<UDisplayClusterLaunchEditorProjectSettings>(); Settings->bEnableUnrealInsights = !Settings->bEnableUnrealInsights; Settings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this](){ return GetDefault<UDisplayClusterLaunchEditorProjectSettings>()->bEnableUnrealInsights; }) ), NAME_None, EUserInterfaceActionType::Check )
1361 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CloseEditorOnLaunchLabel", "Close Editor on Launch"), LOCTEXT("CloseEditorOnLaunchTooltip", "Close Editor on Launch"), FSlateIcon(FAppStyle::Get().GetStyleSetName(),"Icons.X"), FUIAction( FExecuteAction::CreateLambda([this]() { UDisplayClusterLaunchEditorProjectSettings* Settings = GetMutableDefault<UDisplayClusterLaunchEditorProjectSettings>(); Settings->bCloseEditorOnLaunch = !Settings->bCloseEditorOnLaunch; Settings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this](){ return GetDefault<UDisplayClusterLaunchEditorProjectSettings>()->bCloseEditorOnLaunch; }) ), NAME_None, EUserInterfaceActionType::Check )
1378 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AdvancedSettingsLabel", "Advanced Settings..."), LOCTEXT("AdvancedSettingsTooltip", "Open the nDisplay Launch Project Settings"), FSlateIcon(FAppStyle::Get().GetStyleSetName(),"Icons.Settings"), FUIAction( FExecuteAction::CreateStatic(&FDisplayClusterLaunchEditorModule::OpenProjectSettings) ), NAME_None )
1388 Вызывает MenuBuilder.EndSection()
```

<a id="sym-169048"></a>

## FDisplayClusterLaunchEditorModule::AddOptionsToToolbarMenu::__anon802ac5d21402

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1333 · function

```
FDisplayClusterLaunchEditorModule::AddOptionsToToolbarMenu::__anon802ac5d21402()
```

Лямбда AST · строки 1333–1337

```
1332 Захват лямбды — [this]
1334 Объявляет — UDisplayClusterLaunchEditorProjectSettings* Settings = GetMutableDefault<UDisplayClusterLaunchEditorProjectSettings>();
1335 Записывает в Settings->bConnectToMultiUser значение !GetConnectToMultiUser()
1336 Вызывает Settings->SaveConfig()
```

<a id="sym-169049"></a>

## FDisplayClusterLaunchEditorModule::AddOptionsToToolbarMenu::__anon802ac5d21502

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1350 · function

```
FDisplayClusterLaunchEditorModule::AddOptionsToToolbarMenu::__anon802ac5d21502()
```

Лямбда AST · строки 1350–1354

```
1349 Захват лямбды — [this]
1351 Объявляет — UDisplayClusterLaunchEditorProjectSettings* Settings = GetMutableDefault<UDisplayClusterLaunchEditorProjectSettings>();
1352 Записывает в Settings->bEnableUnrealInsights значение !Settings->bEnableUnrealInsights
1353 Вызывает Settings->SaveConfig()
```

<a id="sym-169050"></a>

## FDisplayClusterLaunchEditorModule::AddOptionsToToolbarMenu::__anon802ac5d21602

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1356 · function

```
FDisplayClusterLaunchEditorModule::AddOptionsToToolbarMenu::__anon802ac5d21602()
```

Лямбда AST · строки 1356–1356

```
1356 Захват лямбды — [this]
1356 Возвращает GetDefault<UDisplayClusterLaunchEditorProjectSettings>()->bEnableUnrealInsights
```

<a id="sym-169051"></a>

## FDisplayClusterLaunchEditorModule::AddOptionsToToolbarMenu::__anon802ac5d21702

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1367 · function

```
FDisplayClusterLaunchEditorModule::AddOptionsToToolbarMenu::__anon802ac5d21702()
```

Лямбда AST · строки 1367–1371

```
1366 Захват лямбды — [this]
1368 Объявляет — UDisplayClusterLaunchEditorProjectSettings* Settings = GetMutableDefault<UDisplayClusterLaunchEditorProjectSettings>();
1369 Записывает в Settings->bCloseEditorOnLaunch значение !Settings->bCloseEditorOnLaunch
1370 Вызывает Settings->SaveConfig()
```

<a id="sym-169052"></a>

## FDisplayClusterLaunchEditorModule::AddOptionsToToolbarMenu::__anon802ac5d21802

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1373 · function

```
FDisplayClusterLaunchEditorModule::AddOptionsToToolbarMenu::__anon802ac5d21802()
```

Лямбда AST · строки 1373–1373

```
1373 Захват лямбды — [this]
1373 Возвращает GetDefault<UDisplayClusterLaunchEditorProjectSettings>()->bCloseEditorOnLaunch
```

<a id="sym-169053"></a>

## FDisplayClusterLaunchEditorModule::GetConnectToMultiUser

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1391 · function

```
bool FDisplayClusterLaunchEditorModule::GetConnectToMultiUser() const
```

AST · строки 1391–1394

```
1393 Возвращает GetDefault<UDisplayClusterLaunchEditorProjectSettings>()->bConnectToMultiUser
```

<a id="sym-169054"></a>

## FDisplayClusterLaunchEditorModule::GetConcertServerName

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1396 · function

```
const FString & FDisplayClusterLaunchEditorModule::GetConcertServerName()
```

Границы Ctags · строки 1396–1404

```
1399 Если (ServerTrackingData.GeneratedMultiUserServerName.IsEmpty())
1401   Записывает в ServerTrackingData.GeneratedMultiUserServerName значение AppendRandomNumbersToString("nDisplayLaunchServer")
1403 Возвращает ServerTrackingData.GeneratedMultiUserServerName
```

<a id="sym-169055"></a>

## FDisplayClusterLaunchEditorModule::GetConcertSessionName

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1406 · function

```
const FString & FDisplayClusterLaunchEditorModule::GetConcertSessionName()
```

Границы Ctags · строки 1406–1422

```
1409 Если (CachedConcertSessionName.IsEmpty())
1411   Объявляет — const UDisplayClusterLaunchEditorProjectSettings* Settings = GetDefault<UDisplayClusterLaunchEditorProjectSettings>();
1412   Если (!Settings->ExplicitSessionName.IsEmpty())
1414     Записывает в CachedConcertSessionName значение Settings->ExplicitSessionName
1416   Иначе
1418     Записывает в CachedConcertSessionName значение AppendRandomNumbersToString("nDisplayLaunchSession")
1421 Возвращает CachedConcertSessionName
```

<a id="sym-169056"></a>

## FDisplayClusterLaunchEditorModule::RemoveTerminatedNodeProcesses

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1424 · function

```
void FDisplayClusterLaunchEditorModule::RemoveTerminatedNodeProcesses()
```

AST · строки 1424–1435

```
1426 Вызывает ActiveDisplayClusterProcesses.SetNum( Algo::StableRemoveIf( ActiveDisplayClusterProcesses, [](FProcHandle& Handle) { return !FPlatformProcess::IsProcRunning(Handle); } ) )
```

<a id="sym-169057"></a>

## FDisplayClusterLaunchEditorModule::RemoveTerminatedNodeProcesses::__anon802ac5d21902

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 1430 · function

```
FDisplayClusterLaunchEditorModule::RemoveTerminatedNodeProcesses::__anon802ac5d21902(FProcHandle& Handle)
```

Лямбда AST · строки 1430–1432

```
1429 Захват лямбды — []
1431 Возвращает !FPlatformProcess::IsProcRunning(Handle)
```

<a id="sym-169058"></a>

## FDisplayClusterLaunchEditorStyle::Initialize

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorStyle.cpp, строка 14 · function

```
void FDisplayClusterLaunchEditorStyle::Initialize()
```

AST · строки 14–21

```
16 Если (!StyleInstance.IsValid())
18   Записывает в StyleInstance значение Create()
19   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-169059"></a>

## FDisplayClusterLaunchEditorStyle::Shutdown

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorStyle.cpp, строка 23 · function

```
void FDisplayClusterLaunchEditorStyle::Shutdown()
```

AST · строки 23–28

```
25 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
26 Вызывает ensure(StyleInstance.IsUnique())
27 Вызывает StyleInstance.Reset()
```

<a id="sym-169060"></a>

## FDisplayClusterLaunchEditorStyle::ReloadTextures

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorStyle.cpp, строка 30 · function

```
void FDisplayClusterLaunchEditorStyle::ReloadTextures()
```

AST · строки 30–33

```
32 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-169061"></a>

## FDisplayClusterLaunchEditorStyle::Get

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorStyle.cpp, строка 35 · function

```
const ISlateStyle & FDisplayClusterLaunchEditorStyle::Get()
```

Границы Ctags · строки 35–38

```
37 Возвращает *StyleInstance
```

<a id="sym-169062"></a>

## FDisplayClusterLaunchEditorStyle::GetStyleSetName

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorStyle.cpp, строка 40 · function

```
const FName & FDisplayClusterLaunchEditorStyle::GetStyleSetName() const
```

Границы Ctags · строки 40–44

```
42 Объявляет — static FName DisplayClusterLaunchStyleSetName(TEXT("DisplayClusterLaunchEditor"));
43 Возвращает DisplayClusterLaunchStyleSetName
```

<a id="sym-169063"></a>

## FDisplayClusterLaunchEditorStyle::GetBrush

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorStyle.cpp, строка 46 · function

```
const FSlateBrush * FDisplayClusterLaunchEditorStyle::GetBrush(const FName PropertyName,const ANSICHAR * Specifier,const ISlateStyle * RequestingStyle) const
```

Возвращает результат StyleInstance->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает StyleInstance->GetBrush(PropertyName, Specifier)
```

<a id="sym-169064"></a>

## FDisplayClusterLaunchEditorStyle::GetExternalPluginContent

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorStyle.cpp, строка 64 · function

```
FString FDisplayClusterLaunchEditorStyle::GetExternalPluginContent(const FString & PluginName,const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 64–68

```
66 Объявляет — FString ContentDir = IPluginManager::Get().FindPlugin(PluginName)->GetBaseDir() / RelativePath + Extension;
67 Возвращает ContentDir
```

<a id="sym-169065"></a>

## FDisplayClusterLaunchEditorStyle::Create

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorStyle.cpp, строка 70 · function

```
TSharedRef<FSlateStyleSet> FDisplayClusterLaunchEditorStyle::Create()
```

AST · строки 70–93

```
72 Объявляет — TSharedRef<FSlateStyleSet> Style = MakeShared<FSlateStyleSet>("DisplayClusterLaunchEditor");
74 Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("DisplayClusterLaunch")))
76   Вызывает Style->SetContentRoot(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources")))
79 Вызывает Style->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
82 Вызывает Style->Set("Icons.DisplayClusterLaunchPlay", new IMAGE_BRUSH_SVG("Icons/nDisplayQuickLaunchPlay_20", Icon16x16))
83 Вызывает Style->Set("Icons.DisplayClusterLaunchStop", new IMAGE_BRUSH_SVG("Icons/nDisplayQuickLaunchX_20", Icon16x16))
87 Вызывает Style->Set("Icons.MultiUser", new IMAGE_PLUGIN_BRUSH_SVG("ConcertSharedSlate","Content/Icons/icon_MultiUser", Icon16x16))
88 Вызывает Style->Set("Icons.DisplayCluster", new IMAGE_PLUGIN_BRUSH_SVG("nDisplay","Content/Icons/RootActor/nDisplay", Icon16x16))
89 Вызывает Style->Set("Icons.DisplayClusterNode", new IMAGE_PLUGIN_BRUSH_SVG("nDisplay","Content/Icons/Cluster/ClusterNode", Icon16x16))
92 Возвращает Style
```

<a id="sym-169066"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogDisplayClusterLaunchEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-169067"></a>

## FDisplayClusterLaunchEditorModule::Get

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 50 · prototype

```
FDisplayClusterLaunchEditorModule & FDisplayClusterLaunchEditorModule::Get()
```

[Разбор связанной реализации](symbols-0169.md#sym-168986)

<a id="sym-169068"></a>

## FDisplayClusterLaunchEditorModule::StartupModule

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 53 · prototype

```
void FDisplayClusterLaunchEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0169.md#sym-168987)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-169069"></a>

## FDisplayClusterLaunchEditorModule::ShutdownModule

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 54 · prototype

```
void FDisplayClusterLaunchEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0169.md#sym-168988)

<a id="sym-169070"></a>

## FDisplayClusterLaunchEditorModule::OpenProjectSettings

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 57 · prototype

```
void FDisplayClusterLaunchEditorModule::OpenProjectSettings()
```

[Разбор связанной реализации](symbols-0169.md#sym-168991)

<a id="sym-169071"></a>

## FDisplayClusterLaunchEditorModule::TryLaunchDisplayClusterProcess

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 64 · prototype

```
void FDisplayClusterLaunchEditorModule::TryLaunchDisplayClusterProcess()
```

[Разбор связанной реализации](symbols-0170.md#sym-169004)

Комментарий исходника

```
Performs a sanity check to determine if nDisplay can be launched
and if so, gets Concert parameters async if Concert is enabled for the launch.
Ultimately, LaunchDisplayClusterProcess will be called when Concert parameters are skipped or returned.
```

<a id="sym-169072"></a>

## FDisplayClusterLaunchEditorModule::TerminateActiveDisplayClusterProcesses

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 65 · prototype

```
void FDisplayClusterLaunchEditorModule::TerminateActiveDisplayClusterProcesses()
```

[Разбор связанной реализации](symbols-0170.md#sym-169006)

<a id="sym-169073"></a>

## FDisplayClusterLaunchEditorModule::EnsureMultiUserDiscovery

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 68 · prototype

```
void FDisplayClusterLaunchEditorModule::EnsureMultiUserDiscovery()
```

[Разбор связанной реализации](symbols-0169.md#sym-168989)

<a id="sym-169074"></a>

## FDisplayClusterLaunchEditorModule::StopMultiUserDiscovery

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 69 · prototype

```
void FDisplayClusterLaunchEditorModule::StopMultiUserDiscovery()
```

[Разбор связанной реализации](symbols-0169.md#sym-168990)

<a id="sym-169075"></a>

## FDisplayClusterLaunchEditorModule::OnFEngineLoopInitComplete

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 71 · prototype

```
void FDisplayClusterLaunchEditorModule::OnFEngineLoopInitComplete()
```

[Разбор связанной реализации](symbols-0170.md#sym-169007)

<a id="sym-169076"></a>

## FDisplayClusterLaunchEditorModule::LaunchConcertServer

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 73 · prototype

```
void FDisplayClusterLaunchEditorModule::LaunchConcertServer()
```

[Разбор связанной реализации](symbols-0169.md#sym-168996)

<a id="sym-169077"></a>

## FDisplayClusterLaunchEditorModule::FindOrLaunchConcertServer

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 75 · prototype

```
void FDisplayClusterLaunchEditorModule::FindOrLaunchConcertServer()
```

[Разбор связанной реализации](symbols-0169.md#sym-168997)

<a id="sym-169078"></a>

## FDisplayClusterLaunchEditorModule::OnServersAssumedReady

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 76 · prototype

```
void FDisplayClusterLaunchEditorModule::OnServersAssumedReady()
```

[Разбор связанной реализации](symbols-0169.md#sym-168999)

<a id="sym-169079"></a>

## FDisplayClusterLaunchEditorModule::FindAppropriateServer

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 77 · prototype

```
void FDisplayClusterLaunchEditorModule::FindAppropriateServer()
```

[Разбор связанной реализации](symbols-0169.md#sym-169000)

<a id="sym-169080"></a>

## FDisplayClusterLaunchEditorModule::ConnectToSession

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 78 · prototype

```
void FDisplayClusterLaunchEditorModule::ConnectToSession()
```

[Разбор связанной реализации](symbols-0170.md#sym-169003)

<a id="sym-169081"></a>

## FDisplayClusterLaunchEditorModule::LaunchDisplayClusterProcess

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 80 · prototype

```
void FDisplayClusterLaunchEditorModule::LaunchDisplayClusterProcess()
```

[Разбор связанной реализации](symbols-0170.md#sym-169005)

<a id="sym-169082"></a>

## FDisplayClusterLaunchEditorModule::RegisterToolbarItem

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 82 · prototype

```
void FDisplayClusterLaunchEditorModule::RegisterToolbarItem()
```

[Разбор связанной реализации](symbols-0170.md#sym-169008)

<a id="sym-169083"></a>

## FDisplayClusterLaunchEditorModule::GetToolbarButtonTooltipText

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 83 · prototype

```
FText FDisplayClusterLaunchEditorModule::GetToolbarButtonTooltipText()
```

[Разбор связанной реализации](symbols-0170.md#sym-169009)

<a id="sym-169084"></a>

## FDisplayClusterLaunchEditorModule::GetToolbarButtonIcon

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 84 · prototype

```
FSlateIcon FDisplayClusterLaunchEditorModule::GetToolbarButtonIcon()
```

[Разбор связанной реализации](symbols-0170.md#sym-169010)

<a id="sym-169085"></a>

## FDisplayClusterLaunchEditorModule::OnClickToolbarButton

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 85 · prototype

```
void FDisplayClusterLaunchEditorModule::OnClickToolbarButton()
```

[Разбор связанной реализации](symbols-0170.md#sym-169011)

<a id="sym-169086"></a>

## FDisplayClusterLaunchEditorModule::RemoveToolbarItem

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 86 · prototype

```
void FDisplayClusterLaunchEditorModule::RemoveToolbarItem()
```

[Разбор связанной реализации](symbols-0170.md#sym-169012)

<a id="sym-169087"></a>

## FDisplayClusterLaunchEditorModule::RegisterProjectSettings

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 88 · prototype

```
void FDisplayClusterLaunchEditorModule::RegisterProjectSettings() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169013)

<a id="sym-169088"></a>

## FDisplayClusterLaunchEditorModule::RegisterPlacementModeItemsIfTheyExist

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 90 · prototype

```
void FDisplayClusterLaunchEditorModule::RegisterPlacementModeItemsIfTheyExist()
```

[Разбор связанной реализации](symbols-0170.md#sym-169014)

<a id="sym-169089"></a>

## FDisplayClusterLaunchEditorModule::GetDisplayClusterPlacementCategoryInfo

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 91 · prototype

```
const FPlacementCategoryInfo * FDisplayClusterLaunchEditorModule::GetDisplayClusterPlacementCategoryInfo()
```

[Разбор связанной реализации](symbols-0170.md#sym-169015)

<a id="sym-169090"></a>

## FDisplayClusterLaunchEditorModule::GetSelectedNodesListText

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 94 · prototype

```
FText FDisplayClusterLaunchEditorModule::GetSelectedNodesListText() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169016)

Комментарий исходника

```
Returns a list of selected nodes as FText separated by new lines with the Primary Node marked.
```

<a id="sym-169091"></a>

## FDisplayClusterLaunchEditorModule::GetProjectSettingsArguments

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 96 · prototype

```
void FDisplayClusterLaunchEditorModule::GetProjectSettingsArguments(const UDisplayClusterLaunchEditorProjectSettings * ProjectSettings,FString & ConcatenatedCommandLineArguments,FString & ConcatenatedConsoleCommands,TSet<FString> & DPCvars,FString & ConcatenatedLogCommands)
```

[Разбор связанной реализации](symbols-0170.md#sym-169017)

<a id="sym-169092"></a>

## FDisplayClusterLaunchEditorModule::GetAllDisplayClusterConfigsInWorld

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 100 · prototype

```
TArray<TWeakObjectPtr<ADisplayClusterRootActor>> FDisplayClusterLaunchEditorModule::GetAllDisplayClusterConfigsInWorld()
```

[Разбор связанной реализации](symbols-0170.md#sym-169019)

<a id="sym-169093"></a>

## FDisplayClusterLaunchEditorModule::DoesCurrentWorldHaveDisplayClusterConfig

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 101 · prototype

```
bool FDisplayClusterLaunchEditorModule::DoesCurrentWorldHaveDisplayClusterConfig()
```

[Разбор связанной реализации](symbols-0170.md#sym-169021)

<a id="sym-169094"></a>

## FDisplayClusterLaunchEditorModule::ApplyDisplayClusterConfigOverrides

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 102 · prototype

```
void FDisplayClusterLaunchEditorModule::ApplyDisplayClusterConfigOverrides(class UDisplayClusterConfigurationData * ConfigDataCopy)
```

[Разбор связанной реализации](symbols-0170.md#sym-169022)

<a id="sym-169095"></a>

## FDisplayClusterLaunchEditorModule::RefreshSelectedDisplayActor

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 105 · prototype

```
void FDisplayClusterLaunchEditorModule::RefreshSelectedDisplayActor()
```

[Разбор связанной реализации](symbols-0170.md#sym-169023)

Комментарий исходника

```
Updates the selected nDisplay actor if invalid or unresolvable
```

<a id="sym-169096"></a>

## FDisplayClusterLaunchEditorModule::SetSelectedDisplayClusterConfigActor

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 107 · prototype

```
void FDisplayClusterLaunchEditorModule::SetSelectedDisplayClusterConfigActor(ADisplayClusterRootActor * SelectedActor)
```

[Разбор связанной реализации](symbols-0170.md#sym-169024)

<a id="sym-169097"></a>

## FDisplayClusterLaunchEditorModule::ToggleDisplayClusterConfigActorNodeSelected

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 108 · prototype

```
void FDisplayClusterLaunchEditorModule::ToggleDisplayClusterConfigActorNodeSelected(FString InNodeName)
```

[Разбор связанной реализации](symbols-0170.md#sym-169025)

<a id="sym-169098"></a>

## FDisplayClusterLaunchEditorModule::IsDisplayClusterConfigActorNodeSelected

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 109 · prototype

```
bool FDisplayClusterLaunchEditorModule::IsDisplayClusterConfigActorNodeSelected(FString InNodeName)
```

[Разбор связанной реализации](symbols-0170.md#sym-169026)

<a id="sym-169099"></a>

## FDisplayClusterLaunchEditorModule::SetSelectedConsoleVariablesAsset

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 110 · prototype

```
void FDisplayClusterLaunchEditorModule::SetSelectedConsoleVariablesAsset(const FAssetData InConsoleVariablesAsset)
```

[Разбор связанной реализации](symbols-0170.md#sym-169027)

<a id="sym-169100"></a>

## FDisplayClusterLaunchEditorModule::SelectFirstNode

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 112 · prototype

```
void FDisplayClusterLaunchEditorModule::SelectFirstNode(ADisplayClusterRootActor * InConfig)
```

[Разбор связанной реализации](symbols-0170.md#sym-169028)

<a id="sym-169101"></a>

## FDisplayClusterLaunchEditorModule::CreateToolbarMenuEntries

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 114 · prototype

```
TSharedRef<SWidget> FDisplayClusterLaunchEditorModule::CreateToolbarMenuEntries()
```

[Разбор связанной реализации](symbols-0170.md#sym-169030)

<a id="sym-169102"></a>

## FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchConfigurations

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 115 · prototype

```
void FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchConfigurations(IAssetRegistry * AssetRegistry,FMenuBuilder & MenuBuilder,TArray<TWeakObjectPtr<ADisplayClusterRootActor>> & DisplayClusterConfigs)
```

[Разбор связанной реализации](symbols-0170.md#sym-169031)

<a id="sym-169103"></a>

## FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 117 · prototype

```
void FDisplayClusterLaunchEditorModule::AddDisplayClusterLaunchNodes(class IAssetRegistry * AssetRegistry,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0170.md#sym-169034)

<a id="sym-169104"></a>

## FDisplayClusterLaunchEditorModule::AddConsoleVariablesEditorAssetsToToolbarMenu

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 118 · prototype

```
void FDisplayClusterLaunchEditorModule::AddConsoleVariablesEditorAssetsToToolbarMenu(IAssetRegistry * AssetRegistry,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0170.md#sym-169043)

<a id="sym-169105"></a>

## FDisplayClusterLaunchEditorModule::AddOptionsToToolbarMenu

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 119 · prototype

```
void FDisplayClusterLaunchEditorModule::AddOptionsToToolbarMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0170.md#sym-169047)

<a id="sym-169106"></a>

## FDisplayClusterLaunchEditorModule::GetConnectToMultiUser

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 121 · prototype

```
bool FDisplayClusterLaunchEditorModule::GetConnectToMultiUser() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169053)

<a id="sym-169107"></a>

## FDisplayClusterLaunchEditorModule::GetConcertServerName

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 122 · prototype

```
const FString & FDisplayClusterLaunchEditorModule::GetConcertServerName()
```

[Разбор связанной реализации](symbols-0170.md#sym-169054)

<a id="sym-169108"></a>

## FDisplayClusterLaunchEditorModule::GetConcertSessionName

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 123 · prototype

```
const FString & FDisplayClusterLaunchEditorModule::GetConcertSessionName()
```

[Разбор связанной реализации](symbols-0170.md#sym-169055)

<a id="sym-169109"></a>

## FDisplayClusterLaunchEditorModule::RemoveTerminatedNodeProcesses

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorModule.h, строка 125 · prototype

```
void FDisplayClusterLaunchEditorModule::RemoveTerminatedNodeProcesses()
```

[Разбор связанной реализации](symbols-0170.md#sym-169056)

<a id="sym-169110"></a>

## FDisplayClusterLaunchEditorStyle::Initialize

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorStyle.h, строка 11 · prototype

```
void FDisplayClusterLaunchEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0170.md#sym-169058)

<a id="sym-169111"></a>

## FDisplayClusterLaunchEditorStyle::Shutdown

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorStyle.h, строка 13 · prototype

```
void FDisplayClusterLaunchEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0170.md#sym-169059)

<a id="sym-169112"></a>

## FDisplayClusterLaunchEditorStyle::ReloadTextures

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorStyle.h, строка 15 · prototype

```
void FDisplayClusterLaunchEditorStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0170.md#sym-169060)

<a id="sym-169113"></a>

## FDisplayClusterLaunchEditorStyle::Get

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorStyle.h, строка 17 · prototype

```
const ISlateStyle & FDisplayClusterLaunchEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0170.md#sym-169061)

<a id="sym-169114"></a>

## FDisplayClusterLaunchEditorStyle::GetStyleSetName

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorStyle.h, строка 19 · prototype

```
const FName & FDisplayClusterLaunchEditorStyle::GetStyleSetName() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169062)

<a id="sym-169115"></a>

## FDisplayClusterLaunchEditorStyle::GetBrush

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorStyle.h, строка 21 · prototype

```
const FSlateBrush * FDisplayClusterLaunchEditorStyle::GetBrush(const FName PropertyName,const ANSICHAR * Specifier=nullptr,const ISlateStyle * RequestingStyle=nullptr) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169063)

<a id="sym-169116"></a>

## FDisplayClusterLaunchEditorStyle::GetWidgetStyle

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorStyle.h, строка 24 · function

```
const WidgetStyleType & FDisplayClusterLaunchEditorStyle::GetWidgetStyle(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

Границы Ctags · строки 24–27

```
26 Возвращает StyleInstance->GetWidgetStyle<WidgetStyleType>(PropertyName, Specifier)
```

<a id="sym-169117"></a>

## FDisplayClusterLaunchEditorStyle::GetExternalPluginContent

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorStyle.h, строка 31 · prototype

```
FString FDisplayClusterLaunchEditorStyle::GetExternalPluginContent(const FString & PluginName,const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0170.md#sym-169064)

<a id="sym-169118"></a>

## FDisplayClusterLaunchEditorStyle::Create

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Public/DisplayClusterLaunchEditorStyle.h, строка 33 · prototype

```
TSharedRef<FSlateStyleSet> FDisplayClusterLaunchEditorStyle::Create()
```

[Разбор связанной реализации](symbols-0170.md#sym-169065)

<a id="sym-169119"></a>

## CreateDebugToolsTab

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/EditorDebugTools.cpp, строка 17 · function

```
TSharedRef<SDockTab> CreateDebugToolsTab(const FSpawnTabArgs & Args)
```

AST · строки 17–35

```
19 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SDebugPanel) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SGammaUIPanel) ] ]
```

<a id="sym-169120"></a>

## CreateModulesTab

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/EditorDebugTools.cpp, строка 37 · function

```
TSharedRef<SDockTab> CreateModulesTab(const FSpawnTabArgs & Args)
```

AST · строки 37–50

```
39 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SBorder) .Padding(2) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SModuleUI) ] ]
```

<a id="sym-169121"></a>

## FEditorDebugToolsModule::StartupModule

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/EditorDebugTools.cpp, строка 52 · function

```
void FEditorDebugToolsModule::StartupModule()
```

AST · строки 52–67

```
54 Вызывает FEditorDebugToolsStyle::Initialize()
56 Объявляет — FTabSpawnerEntry& Spawner = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(EditorDebugToolsTabName, FOnSpawnTab::CreateStatic(&CreateDebugToolsTab)) .SetDisplayName(NSLOCTEXT("Toolbox", "DebugTools", "Debug Tools")) .SetTooltipText(NSLOCTEXT("Toolbox", "DebugToolsTooltipText", "Open the Debug Tools tab.")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Debug")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory());
62 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(ModulesTabName, FOnSpawnTab::CreateStatic(&CreateModulesTab)) .SetDisplayName(NSLOCTEXT("Toolbox", "Modules", "Modules")) .SetTooltipText(NSLOCTEXT("Toolbox", "ModulesTooltipText", "Open the Modules tab.")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Modules")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory())
```

<a id="sym-169122"></a>

## FEditorDebugToolsModule::ShutdownModule

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/EditorDebugTools.cpp, строка 69 · function

```
void FEditorDebugToolsModule::ShutdownModule()
```

AST · строки 69–76

```
71 Вызывает FEditorDebugToolsStyle::Shutdown()
73 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(EditorDebugToolsTabName)
75 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(ModulesTabName)
```

<a id="sym-169123"></a>

## FEditorDebugToolsStyle::Initialize

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/EditorDebugToolsStyle.cpp, строка 14 · function

```
void FEditorDebugToolsStyle::Initialize()
```

AST · строки 14–21

```
16 Если (!StyleInstance.IsValid())
18   Записывает в StyleInstance значение Create()
19   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-169124"></a>

## FEditorDebugToolsStyle::Shutdown

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/EditorDebugToolsStyle.cpp, строка 23 · function

```
void FEditorDebugToolsStyle::Shutdown()
```

AST · строки 23–28

```
25 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
26 Вызывает ensure(StyleInstance.IsUnique())
27 Вызывает StyleInstance.Reset()
```

<a id="sym-169125"></a>

## FEditorDebugToolsStyle::GetStyleSetName

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/EditorDebugToolsStyle.cpp, строка 30 · function

```
FName FEditorDebugToolsStyle::GetStyleSetName()
```

AST · строки 30–34

```
32 Объявляет — static FName StyleSetName(TEXT("EditorDebugToolsStyle"));
33 Возвращает StyleSetName
```

<a id="sym-169126"></a>

## FEditorDebugToolsStyle::Create

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/EditorDebugToolsStyle.cpp, строка 41 · function

```
TSharedRef<FSlateStyleSet> FEditorDebugToolsStyle::Create()
```

AST · строки 41–50

```
43 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet("EditorDebugToolsStyle"));
44 Вызывает Style->SetContentRoot(IPluginManager::Get().FindPlugin("EditorDebugTools")->GetBaseDir() / TEXT("Resources/Slate"))
47 Вызывает Style->Set("GammaReference", new IMAGE_PLUGIN_BRUSH("GammaReference", FVector2D(256, 128)))
49 Возвращает Style
```

<a id="sym-169127"></a>

## FEditorDebugToolsStyle::Get

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/EditorDebugToolsStyle.cpp, строка 54 · function

```
const ISlateStyle & FEditorDebugToolsStyle::Get()
```

Границы Ctags · строки 54–57

```
56 Возвращает *StyleInstance
```

<a id="sym-169128"></a>

## SGammaUIPanel::Construct

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/GammaUIPanel.cpp, строка 8 · function

```
void SGammaUIPanel::Construct(const SGammaUIPanel::FArguments & InArgs)
```

AST · строки 8–41

```
10 Операция — ChildSlot .Padding( FMargin(8) ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(NSLOCTEXT("GammaUI", "GammaUILabel", "Gamma")) ] + SVerticalBox::Slot() .AutoHeight() .Padding( 0.0f, 4.0f, 0.0f, 4.0f ) [ SNew( SSpinBox<float> ) .Delta(0.01f) .MinValue(1.0f) .MaxValue(3.0f) .Value( this, &SGammaUIPanel::OnGetGamma ) .OnValueChanged( this, &SGammaUIPanel::OnGammaChanged ) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 4.0f) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FEditorDebugToolsStyle::Get().GetBrush(TEXT("GammaReference"))) ] ]
```

<a id="sym-169129"></a>

## SGammaUIPanel::OnGetGamma

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/GammaUIPanel.cpp, строка 43 · function

```
float SGammaUIPanel::OnGetGamma() const
```

Выбирает возвращаемое выражение по условию GEngine. При истинном условии вычисляется GEngine->DisplayGamma, при ложном — 2.2f.

AST · строки 43–46

```
45 Возвращает GEngine ? GEngine->DisplayGamma : 2.2f
```

<a id="sym-169130"></a>

## SGammaUIPanel::OnGammaChanged

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/GammaUIPanel.cpp, строка 48 · function

```
void SGammaUIPanel::OnGammaChanged(float NewValue)
```

AST · строки 48–54

```
50 Если ( GEngine )
52   Записывает в GEngine->DisplayGamma значение NewValue
```

<a id="sym-169131"></a>

## SGammaUIPanel::SLATE_BEGIN_ARGS

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/GammaUIPanel.h, строка 12 · function

```
SGammaUIPanel::SLATE_BEGIN_ARGS(SGammaUIPanel)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-169132"></a>

## SGammaUIPanel::SLATE_END_ARGS

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/GammaUIPanel.h, строка 13 · prototype

```
SGammaUIPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-169133"></a>

## SGammaUIPanel::OnGetGamma

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/GammaUIPanel.h, строка 17 · prototype

```
float SGammaUIPanel::OnGetGamma() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169129)

<a id="sym-169134"></a>

## SGammaUIPanel::OnGammaChanged

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/GammaUIPanel.h, строка 18 · prototype

```
void SGammaUIPanel::OnGammaChanged(float NewValue)
```

[Разбор связанной реализации](symbols-0170.md#sym-169130)

<a id="sym-169135"></a>

## SDebugPanel::Construct

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SDebugPanel.cpp, строка 16 · function

```
void SDebugPanel::Construct(const FArguments & InArgs)
```

AST · строки 16–59

```
18 Операция — ChildSlot [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .Padding( 4.0f ) .HAlign(HAlign_Left) [ SNew( SButton ) .Text( NSLOCTEXT("DeveloperToolbox", "ReloadTextures", "Reload Textures") ) .OnClicked( this, &SDebugPanel::OnReloadTexturesClicked ) ] + SVerticalBox::Slot() .AutoHeight() .Padding( 4.0f ) .HAlign(HAlign_Left) [ SNew( SButton ) .Text( NSLOCTEXT("DeveloperToolbox", "FlushFontCache", "Flush Font Cache") ) .OnClicked( this, &SDebugPanel::OnFlushFontCacheClicked ) ] + SVerticalBox::Slot() .AutoHeight() .Padding( 4.0f ) .HAlign(HAlign_Left) [ SNew( SButton ) .Text( NSLOCTEXT("DeveloperToolbox", "DisplayTextureAtlases", "Display Texture Atlases") ) .OnClicked( this, &SDebugPanel::OnDisplayTextureAtlases ) ] + SVerticalBox::Slot() .AutoHeight() .Padding( 4.0f ) .HAlign(HAlign_Left) [ SNew( SButton ) .Text( NSLOCTEXT("DeveloperToolbox", "DisplayFontAtlases", "Display Font Atlases") ) .OnClicked( this, &SDebugPanel::OnDisplayFontAtlases ) ] ]
```

<a id="sym-169136"></a>

## SDebugPanel::OnReloadTexturesClicked

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SDebugPanel.cpp, строка 61 · function

```
FReply SDebugPanel::OnReloadTexturesClicked()
```

AST · строки 61–65

```
63 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
64 Возвращает FReply::Handled()
```

<a id="sym-169137"></a>

## SDebugPanel::OnDisplayTextureAtlases

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SDebugPanel.cpp, строка 67 · function

```
FReply SDebugPanel::OnDisplayTextureAtlases()
```

AST · строки 67–74

```
69 Ветка препроцессора — #if !UE_BUILD_SHIPPING
70   Объявляет — static const FName SlateReflectorModuleName("SlateReflector");
71   Вызывает FModuleManager::LoadModuleChecked<ISlateReflectorModule>(SlateReflectorModuleName).DisplayTextureAtlasVisualizer()
73 Возвращает FReply::Handled()
```

<a id="sym-169138"></a>

## SDebugPanel::OnDisplayFontAtlases

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SDebugPanel.cpp, строка 76 · function

```
FReply SDebugPanel::OnDisplayFontAtlases()
```

AST · строки 76–83

```
78 Ветка препроцессора — #if !UE_BUILD_SHIPPING
79   Объявляет — static const FName SlateReflectorModuleName("SlateReflector");
80   Вызывает FModuleManager::LoadModuleChecked<ISlateReflectorModule>(SlateReflectorModuleName).DisplayFontAtlasVisualizer()
82 Возвращает FReply::Handled()
```

<a id="sym-169139"></a>

## SDebugPanel::OnFlushFontCacheClicked

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SDebugPanel.cpp, строка 85 · function

```
FReply SDebugPanel::OnFlushFontCacheClicked()
```

AST · строки 85–89

```
87 Вызывает FSlateApplication::Get().GetRenderer()->FlushFontCache(TEXT("SDebugPanel::OnFlushFontCacheClicked"))
88 Возвращает FReply::Handled()
```

<a id="sym-169140"></a>

## SDebugPanel::SLATE_BEGIN_ARGS

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SDebugPanel.h, строка 11 · function

```
SDebugPanel::SLATE_BEGIN_ARGS(SDebugPanel)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-169141"></a>

## SDebugPanel::SLATE_END_ARGS

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SDebugPanel.h, строка 12 · prototype

```
SDebugPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-169142"></a>

## SDebugPanel::OnReloadTexturesClicked

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SDebugPanel.h, строка 17 · prototype

```
FReply SDebugPanel::OnReloadTexturesClicked()
```

[Разбор связанной реализации](symbols-0170.md#sym-169136)

<a id="sym-169143"></a>

## SDebugPanel::OnDisplayTextureAtlases

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SDebugPanel.h, строка 18 · prototype

```
FReply SDebugPanel::OnDisplayTextureAtlases()
```

[Разбор связанной реализации](symbols-0170.md#sym-169137)

<a id="sym-169144"></a>

## SDebugPanel::OnDisplayFontAtlases

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SDebugPanel.h, строка 19 · prototype

```
FReply SDebugPanel::OnDisplayFontAtlases()
```

[Разбор связанной реализации](symbols-0170.md#sym-169138)

<a id="sym-169145"></a>

## SDebugPanel::OnFlushFontCacheClicked

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SDebugPanel.h, строка 20 · prototype

```
FReply SDebugPanel::OnFlushFontCacheClicked()
```

[Разбор связанной реализации](symbols-0170.md#sym-169139)

<a id="sym-169146"></a>

## SDebugPanel::OnTestSuiteClicked

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SDebugPanel.h, строка 21 · prototype

```
FReply SDebugPanel::OnTestSuiteClicked()
```

Реализация для этой записи пока не установлена.

<a id="sym-169147"></a>

## CanAccessSourceCode

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 18 · function

```
bool CanAccessSourceCode()
```

AST · строки 18–22

```
20 Объявляет — ISourceCodeAccessModule* SourceCodeAccessModule = FModuleManager::GetModulePtr<ISourceCodeAccessModule>("SourceCodeAccess");
21 Возвращает SourceCodeAccessModule != nullptr && SourceCodeAccessModule->GetAccessor().CanAccessSourceCode()
```

<a id="sym-169148"></a>

## SModuleUI::Construct

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 25 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SModuleUI::Construct(const SModuleUI::FArguments & InArgs)
```

AST · строки 25–70

```
27 Операция — #define LOCTEXT_NAMESPACE "ModuleUI"
29 Операция — ChildSlot .Padding( FMargin(8) ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ModuleNameSearchBox, SSearchBox) .OnTextChanged(this, &SModuleUI::OnFilterTextChanged) ] // List of modules + SVerticalBox::Slot() .FillHeight( 1.0f ) // We want the list to stretch vertically to fill up the user-resizable space [ SAssignNew( ModuleListView, SModuleListView ) .ListItemsSource( &ModuleListItems ) .OnGenerateRow( this, &SModuleUI::OnGenerateWidgetForModuleListView ) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column("ModuleName") .DefaultLabel(NSLOCTEXT("ModuleUI", "ModuleName", "Module")) .FillWidth(200) +SHeaderRow::Column("ModuleActions") .DefaultLabel(NSLOCTEXT("ModuleUI", "ModuleActions", "Actions")) .FillWidth(1000) ) ] ]
61 Операция — #undef LOCTEXT_NAMESPACE
65 Вызывает FModuleManager::Get().OnModulesChanged().AddSP( this, &SModuleUI::OnModulesChanged )
69 Вызывает UpdateModuleListItems()
```

<a id="sym-169149"></a>

## SModuleUI::~SModuleUI

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 74 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION SModuleUI::~SModuleUI()
```

AST · строки 74–78

```
77 Вызывает FModuleManager::Get().OnModulesChanged().RemoveAll( this )
```

<a id="sym-169150"></a>

## SModuleUI::OnFilterTextChanged

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 80 · function

```
void SModuleUI::OnFilterTextChanged(const FText & InFilterText)
```

Передаёт управление UpdateModuleListItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает UpdateModuleListItems()
```

<a id="sym-169151"></a>

## SModuleUI::OnGenerateWidgetForModuleListView

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 84 · function

```
TSharedRef<ITableRow> SModuleUI::OnGenerateWidgetForModuleListView(TSharedPtr<FModuleListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST с фрагментами · строки 84–171

```
86 Операция — #define LOCTEXT_NAMESPACE "ModuleUI"
88 Операция — class SModuleItemWidget : public SMultiColumnTableRow< TSharedPtr< FModuleListItem > > { public: SLATE_BEGIN_ARGS( SModuleItemWidget ){} SLATE_END_ARGS() void Construct( const FArguments& InArgs, const TSharedRef<STableViewBase>& InOwnerTable, TSharedPtr<FModuleListItem> InListItem ) { Item = InListItem; SMultiColumnTableRow< TSharedPtr< FModuleListItem > >::Construct( FSuperRowType::FArguments(), InOwnerTable ); } TSharedRef<SWidget> GenerateWidgetForColumn( const FName& ColumnName ) { if ( ColumnName == "ModuleName" ) { return SNew( STextBlock ) .Text( FText::FromName(Item->ModuleName) ); } else if ( ColumnName == "ModuleActions" ) { return SNew( SHorizontalBox ) // Load button + SHorizontalBox::Slot() .AutoWidth() .Padding( 2.0f, 0.0f ) [ SNew( SButton ) .Visibility( Item.ToSharedRef(), &FModuleListItem::GetVisibilityBasedOnUnloadedState ) .Text( LOCTEXT("Load", "Load") ) .OnClicked( Item.ToSharedRef(), &FModuleListItem::OnLoadClicked ) ] // Unload button + SHorizontalBox::Slot() .AutoWidth() .Padding( 2.0f, 0.0f ) [ SNew( SButton ) .Visibility( Item.ToSharedRef(), &FModuleListItem::GetVisibilityBasedOnLoadedAndShutdownableState ) .Text( LOCTEXT("Unload", "Unload") ) .OnClicked( Item.ToSharedRef(), &FModuleListItem::OnUnloadClicked ) ] // Reload button + SHorizontalBox::Slot() .AutoWidth() .Padding( 2.0f, 0.0f ) [ SNew( SButton ) .Visibility( Item.ToSharedRef(), &FModuleListItem::GetVisibilityBasedOnReloadableState ) .Text( LOCTEXT("Reload", "Reload") ) .OnClicked( Item.ToSharedRef(), &FModuleListItem::OnReloadClicked ) ] // Recompile button + SHorizontalBox::Slot() .AutoWidth() .Padding( 2.0f, 0.0f ) [ SNew( SButton ) .Visibility( Item.ToSharedRef(), &FModuleListItem::GetVisibilityBasedOnRecompilableState ) .Text( LOCTEXT("Recompile", "Recompile") ) .OnClicked( Item.ToSharedRef(), &FModuleListItem::OnRecompileClicked ) ]; } else { return SNew(STextBlock) .Text(LOCTEXT("UnknownColumn", "Unknown Column")); } } TSharedPtr< FModuleListItem > Item; }
168 Возвращает SNew( SModuleItemWidget, OwnerTable, InItem )
170 Операция — #undef LOCTEXT_NAMESPACE
```

<a id="sym-169152"></a>

## SModuleUI::OnGenerateWidgetForModuleListView::SModuleItemWidget::SLATE_BEGIN_ARGS

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 91 · function

```
SModuleUI::OnGenerateWidgetForModuleListView::SModuleItemWidget::SLATE_BEGIN_ARGS(SModuleItemWidget)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-169153"></a>

## SModuleUI::OnGenerateWidgetForModuleListView::SModuleItemWidget::SLATE_END_ARGS

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 92 · function

```
SModuleUI::OnGenerateWidgetForModuleListView::SModuleItemWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 92–99

```
96 Записывает в Item значение InListItem
98 Вызывает SMultiColumnTableRow< TSharedPtr< FModuleListItem > >::Construct( FSuperRowType::FArguments(), InOwnerTable )
```

<a id="sym-169154"></a>

## SModuleUI::OnGenerateWidgetForModuleListView::SModuleItemWidget::GenerateWidgetForColumn

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 101 · function

```
TSharedRef<SWidget> SModuleUI::OnGenerateWidgetForModuleListView::SModuleItemWidget::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 101–163

```
103 Если ( ColumnName == "ModuleName" )
105   Возвращает SNew( STextBlock ) .Text( FText::FromName(Item->ModuleName) )
109 Иначе
109   Если ( ColumnName == "ModuleActions" )
111     Возвращает SNew( SHorizontalBox ) // Load button + SHorizontalBox::Slot() .AutoWidth() .Padding( 2.0f, 0.0f ) [ SNew( SButton ) .Visibility( Item.ToSharedRef(), &FModuleListItem::GetVisibilityBasedOnUnloadedState ) .Text( LOCTEXT("Load", "Load") ) .OnClicked( Item.ToSharedRef(), &FModuleListItem::OnLoadClicked ) ] // Unload button + SHorizontalBox::Slot() .AutoWidth() .Padding( 2.0f, 0.0f ) [ SNew( SButton ) .Visibility( Item.ToSharedRef(), &FModuleListItem::GetVisibilityBasedOnLoadedAndShutdownableState ) .Text( LOCTEXT("Unload", "Unload") ) .OnClicked( Item.ToSharedRef(), &FModuleListItem::OnUnloadClicked ) ] // Reload button + SHorizontalBox::Slot() .AutoWidth() .Padding( 2.0f, 0.0f ) [ SNew( SButton ) .Visibility( Item.ToSharedRef(), &FModuleListItem::GetVisibilityBasedOnReloadableState ) .Text( LOCTEXT("Reload", "Reload") ) .OnClicked( Item.ToSharedRef(), &FModuleListItem::OnReloadClicked ) ] // Recompile button + SHorizontalBox::Slot() .AutoWidth() .Padding( 2.0f, 0.0f ) [ SNew( SButton ) .Visibility( Item.ToSharedRef(), &FModuleListItem::GetVisibilityBasedOnRecompilableState ) .Text( LOCTEXT("Recompile", "Recompile") ) .OnClicked( Item.ToSharedRef(), &FModuleListItem::OnRecompileClicked ) ]
158   Иначе
160     Возвращает SNew(STextBlock) .Text(LOCTEXT("UnknownColumn", "Unknown Column"))
```

<a id="sym-169155"></a>

## SModuleUI::OnModulesChanged

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 174 · function

```
void SModuleUI::OnModulesChanged(FName ModuleThatChanged,EModuleChangeReason ReasonForChange)
```

Передаёт управление UpdateModuleListItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–178

```
177 Вызывает UpdateModuleListItems()
```

<a id="sym-169156"></a>

## SModuleUI::UpdateModuleListItems

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 180 · function

```
void SModuleUI::UpdateModuleListItems()
```

AST с фрагментами · строки 180–221

```
182 Вызывает ModuleListItems.Reset()
184 Объявляет — TArray< FModuleStatus > ModuleStatuses;
185 Вызывает FModuleManager::Get().QueryModules( ModuleStatuses )
187 Цикл — for( TArray< FModuleStatus >::TConstIterator ModuleIt( ModuleStatuses ); ModuleIt; ++ModuleIt )
189   Объявляет — const FModuleStatus& ModuleStatus = *ModuleIt;
191   Объявляет — FName ModuleName(*ModuleStatus.Name);
193   Объявляет — FString ModuleNameStr = ModuleName.ToString();
194   Объявляет — FString FilterStr = ModuleNameSearchBox->GetText().ToString();
195   Вызывает FilterStr.TrimStartAndEndInline()
196   Если ( (!FilterStr.IsEmpty() && ModuleNameStr.Contains(FilterStr)) || FilterStr.IsEmpty() )
199     Объявляет — TSharedRef< FModuleListItem > NewItem(new FModuleListItem());
200     Записывает в NewItem->ModuleName значение ModuleName
201     Вызывает ModuleListItems.Add(NewItem)
207 Операция — struct FModuleSorter { FORCEINLINE bool operator()( const TSharedPtr<FModuleListItem>& A, const TSharedPtr<FModuleListItem>& B ) const { return A->ModuleName.LexicalLess(B->ModuleName); } }
214 Вызывает ModuleListItems.Sort( FModuleSorter() )
217 Если ( ModuleListView.IsValid() )
219   Вызывает ModuleListView->RequestListRefresh()
```

<a id="sym-169157"></a>

## SModuleUI::UpdateModuleListItems::FModuleSorter::operator ()

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 209 · function

```
bool SModuleUI::UpdateModuleListItems::FModuleSorter::operator ()(const TSharedPtr<FModuleListItem> & A,const TSharedPtr<FModuleListItem> & B) const
```

Возвращает результат A->ModuleName.LexicalLess с аргументами B->ModuleName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает A->ModuleName.LexicalLess(B->ModuleName)
```

<a id="sym-169158"></a>

## SModuleUI::FModuleListItem::OnLoadClicked

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 224 · function

```
FReply SModuleUI::FModuleListItem::OnLoadClicked()
```

Границы Ctags · строки 224–228

```
226 Вызывает GEngine->DeferredCommands.Add( FString::Printf( TEXT( "Module Load %s" ), *ModuleName.ToString() ) )
227 Возвращает FReply::Handled()
```

<a id="sym-169159"></a>

## SModuleUI::FModuleListItem::OnUnloadClicked

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 231 · function

```
FReply SModuleUI::FModuleListItem::OnUnloadClicked()
```

Границы Ctags · строки 231–235

```
233 Вызывает GEngine->DeferredCommands.Add( FString::Printf( TEXT( "Module Unload %s" ), *ModuleName.ToString() ) )
234 Возвращает FReply::Handled()
```

<a id="sym-169160"></a>

## SModuleUI::FModuleListItem::OnReloadClicked

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 238 · function

```
FReply SModuleUI::FModuleListItem::OnReloadClicked()
```

Границы Ctags · строки 238–242

```
240 Вызывает GEngine->DeferredCommands.Add( FString::Printf( TEXT( "Module Reload %s" ), *ModuleName.ToString() ) )
241 Возвращает FReply::Handled()
```

<a id="sym-169161"></a>

## SModuleUI::FModuleListItem::OnRecompileClicked

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 245 · function

```
FReply SModuleUI::FModuleListItem::OnRecompileClicked()
```

Границы Ctags · строки 245–305

```
247 Объявляет — const bool bShowProgressDialog = true;
248 Объявляет — const bool bShowCancelButton = false;
250 Объявляет — FFormatNamedArguments Args;
251 Вызывает Args.Add( TEXT("ModuleName"), FText::FromName( ModuleName ) )
252 Вызывает GWarn->BeginSlowTask( FText::Format( NSLOCTEXT("ModuleUI", "Recompile_SlowTaskName", "Compiling {ModuleName}..."), Args ), bShowProgressDialog, bShowCancelButton )
255 Объявляет — FModuleStatus ModuleStatus;
256 Если ( ensure( FModuleManager::Get().QueryModule( ModuleName, ModuleStatus ) ) )
260   Если (FPaths::IsProjectFilePathSet())
262     Если (ModuleStatus.bIsLoaded == false)
264       Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*ModuleStatus.FilePath) == false)
266         Вызывает UE_LOGF(LogTemp, Display, "Unable to recompile module %ls... Is it a content-only module?", *ModuleName.ToString())
267         Вызывает GWarn->EndSlowTask()
268         Возвращает FReply::Handled()
273   Объявляет — TArray< UPackage* > PackagesToRebind;
274   Если ( ModuleStatus.bIsLoaded )
276     Объявляет — const bool bIsHotReloadable = FModuleManager::Get().DoesLoadedModuleHaveUObjects( ModuleName );
277     Если ( bIsHotReloadable )
280       Объявляет — FString PotentialPackageName = FString(TEXT("/Script/")) + ModuleName.ToString();
281       Объявляет — UPackage* Package = FindPackage( NULL, *PotentialPackageName);
282       Если ( Package != NULL )
284         Вызывает PackagesToRebind.Add( Package )
289   Объявляет — IHotReloadInterface& HotReloadSupport = FModuleManager::LoadModuleChecked<IHotReloadInterface>("HotReload");
290   Если ( PackagesToRebind.Num() > 0 )
293     Объявляет — ECompilationResult::Type Result = HotReloadSupport.RebindPackages(PackagesToRebind, EHotReloadFlags::WaitForCompletion, *GLog);
295   Иначе
298     Объявляет — const bool bRecompileSucceeded = HotReloadSupport.RecompileModule(ModuleName, *GLog, ERecompileModuleFlags::ReloadAfterRecompile | ERecompileModuleFlags::FailIfGeneratedCodeChanges);
302 Вызывает GWarn->EndSlowTask()
304 Возвращает FReply::Handled()
```

<a id="sym-169162"></a>

## SModuleUI::FModuleListItem::GetVisibilityBasedOnLoadedAndShutdownableState

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 308 · function

```
EVisibility SModuleUI::FModuleListItem::GetVisibilityBasedOnLoadedAndShutdownableState() const
```

Границы Ctags · строки 308–321

```
310 Если ( UE::IsSavingPackage() || IsGarbageCollecting() )
312   Возвращает EVisibility::Hidden
315 Объявляет — const bool bIsHotReloadable = FModuleManager::Get().DoesLoadedModuleHaveUObjects(ModuleName);
316 Объявляет — const bool bCanShutDown = ( FModuleManager::Get().IsModuleLoaded(ModuleName) && !bIsHotReloadable && FModuleManager::Get().GetModule(ModuleName)->SupportsDynamicReloading() );
320 Возвращает bCanShutDown ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-169163"></a>

## SModuleUI::FModuleListItem::GetVisibilityBasedOnReloadableState

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 324 · function

```
EVisibility SModuleUI::FModuleListItem::GetVisibilityBasedOnReloadableState() const
```

Возвращает результат GetVisibilityBasedOnLoadedAndShutdownableState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 324–327

```
326 Возвращает GetVisibilityBasedOnLoadedAndShutdownableState()
```

<a id="sym-169164"></a>

## SModuleUI::FModuleListItem::GetVisibilityBasedOnRecompilableState

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 330 · function

```
EVisibility SModuleUI::FModuleListItem::GetVisibilityBasedOnRecompilableState() const
```

Границы Ctags · строки 330–348

```
332 Если ( UE::IsSavingPackage() || IsGarbageCollecting() )
334   Возвращает EVisibility::Hidden
337 Если (!CanAccessSourceCode())
339   Возвращает EVisibility::Hidden
342 Объявляет — const bool bIsHotReloadable = FModuleManager::Get().DoesLoadedModuleHaveUObjects(ModuleName);
343 Объявляет — const bool bCanReload = ( !FModuleManager::Get().IsModuleLoaded(ModuleName) || FModuleManager::Get().GetModule(ModuleName)->SupportsDynamicReloading() || bIsHotReloadable );
347 Возвращает bCanReload ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-169165"></a>

## SModuleUI::FModuleListItem::GetVisibilityBasedOnUnloadedState

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.cpp, строка 351 · function

```
EVisibility SModuleUI::FModuleListItem::GetVisibilityBasedOnUnloadedState() const
```

Границы Ctags · строки 351–354

```
353 Возвращает FModuleManager::Get().IsModuleLoaded( ModuleName ) ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-169166"></a>

## SModuleUI::SLATE_BEGIN_ARGS

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.h, строка 18 · function

```
SModuleUI::SLATE_BEGIN_ARGS(SModuleUI)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-169167"></a>

## SModuleUI::SLATE_END_ARGS

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.h, строка 19 · prototype

```
SModuleUI::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-169168"></a>

## SModuleUI::~SModuleUI

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.h, строка 30 · prototype

```
SModuleUI::~SModuleUI()
```

Комментарий исходника

```
SModuleUI destructor
```

<a id="sym-169169"></a>

## SModuleUI::FModuleListItem::OnLoadClicked

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.h, строка 42 · prototype

```
FReply SModuleUI::FModuleListItem::OnLoadClicked()
```

[Разбор связанной реализации](symbols-0170.md#sym-169158)

Комментарий исходника

```
Called when 'Load' is clicked in the UI
```

<a id="sym-169170"></a>

## SModuleUI::FModuleListItem::OnUnloadClicked

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.h, строка 45 · prototype

```
FReply SModuleUI::FModuleListItem::OnUnloadClicked()
```

[Разбор связанной реализации](symbols-0170.md#sym-169159)

Комментарий исходника

```
Called when 'Unload' is clicked in the UI
```

<a id="sym-169171"></a>

## SModuleUI::FModuleListItem::OnReloadClicked

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.h, строка 48 · prototype

```
FReply SModuleUI::FModuleListItem::OnReloadClicked()
```

[Разбор связанной реализации](symbols-0170.md#sym-169160)

Комментарий исходника

```
Called when 'Reload' is clicked in the UI
```

<a id="sym-169172"></a>

## SModuleUI::FModuleListItem::OnRecompileClicked

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.h, строка 51 · prototype

```
FReply SModuleUI::FModuleListItem::OnRecompileClicked()
```

[Разбор связанной реализации](symbols-0170.md#sym-169161)

Комментарий исходника

```
Called when 'Recompile' is clicked in the UI
```

<a id="sym-169173"></a>

## SModuleUI::FModuleListItem::GetVisibilityBasedOnLoadedAndShutdownableState

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.h, строка 54 · prototype

```
EVisibility SModuleUI::FModuleListItem::GetVisibilityBasedOnLoadedAndShutdownableState() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169162)

Комментарий исходника

```
@return Returns Visible for modules that are currently loaded and shutdown-able, otherwise Collapsed
```

<a id="sym-169174"></a>

## SModuleUI::FModuleListItem::GetVisibilityBasedOnReloadableState

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.h, строка 57 · prototype

```
EVisibility SModuleUI::FModuleListItem::GetVisibilityBasedOnReloadableState() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169163)

Комментарий исходника

```
@return Returns Visible for modules that are currently loaded and reload-able, otherwise Collapsed
```

<a id="sym-169175"></a>

## SModuleUI::FModuleListItem::GetVisibilityBasedOnRecompilableState

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.h, строка 60 · prototype

```
EVisibility SModuleUI::FModuleListItem::GetVisibilityBasedOnRecompilableState() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169164)

Комментарий исходника

```
@return Returns Visible for modules that are either not yet loaded or can be shutdown, otherwise Collapsed
```

<a id="sym-169176"></a>

## SModuleUI::FModuleListItem::GetVisibilityBasedOnUnloadedState

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.h, строка 63 · prototype

```
EVisibility SModuleUI::FModuleListItem::GetVisibilityBasedOnUnloadedState() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169165)

Комментарий исходника

```
@return Returns Collapsed for modules that are currently loaded, otherwise Visible
```

<a id="sym-169177"></a>

## SModuleUI::OnGenerateWidgetForModuleListView

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.h, строка 75 · prototype

```
TSharedRef<ITableRow> SModuleUI::OnGenerateWidgetForModuleListView(TSharedPtr<FModuleListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0170.md#sym-169151)

Комментарий исходника

```
Given a data item, reutrns a widget to represent that item in the list view

@param InItem      The list item to return a widget for
@param OwnerTable  The TableView that this TableRow is being generated for

@return	The widget to represent the specified list item
```

<a id="sym-169178"></a>

## SModuleUI::OnModulesChanged

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.h, строка 81 · prototype

```
void SModuleUI::OnModulesChanged(FName ModuleThatChanged,EModuleChangeReason ReasonForChange)
```

[Разбор связанной реализации](symbols-0170.md#sym-169155)

Комментарий исходника

```
Called by the engine's module manager when a module is loaded, unloaded, or the list of known
modules has changed
```

<a id="sym-169179"></a>

## SModuleUI::UpdateModuleListItems

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.h, строка 86 · prototype

```
void SModuleUI::UpdateModuleListItems()
```

[Разбор связанной реализации](symbols-0170.md#sym-169156)

Комментарий исходника

```
Updates our module list items
```

<a id="sym-169180"></a>

## SModuleUI::OnFilterTextChanged

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Private/SModuleUI.h, строка 91 · prototype

```
void SModuleUI::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0170.md#sym-169150)

Комментарий исходника

```
module list item filter
```

<a id="sym-169181"></a>

## FEditorDebugToolsModule::StartupModule

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Public/EditorDebugTools.h, строка 15 · prototype

```
void FEditorDebugToolsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0170.md#sym-169121)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-169182"></a>

## FEditorDebugToolsModule::ShutdownModule

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Public/EditorDebugTools.h, строка 16 · prototype

```
void FEditorDebugToolsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0170.md#sym-169122)

<a id="sym-169183"></a>

## FEditorDebugToolsCommands::FEditorDebugToolsCommands

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Public/EditorDebugToolsCommands.h, строка 12 · function

```
FEditorDebugToolsCommands::FEditorDebugToolsCommands()
```

AST · строки 12–15

```
13 Инициализирует — : TCommands<FEditorDebugToolsCommands>(TEXT("EditorDebugTools"), NSLOCTEXT("Contexts", "EditorDebugTools", "EditorDebugTools Plugin"), NAME_None, FEditorDebugToolsStyle::GetStyleSetName())
14 Пустое тело функции.
```

<a id="sym-169184"></a>

## FEditorDebugToolsCommands::RegisterCommands

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Public/EditorDebugToolsCommands.h, строка 18 · prototype

```
void FEditorDebugToolsCommands::RegisterCommands()
```

Комментарий исходника

```
TCommands<> interface
```

<a id="sym-169185"></a>

## FEditorDebugToolsStyle::Initialize

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Public/EditorDebugToolsStyle.h, строка 14 · prototype

```
void FEditorDebugToolsStyle::Initialize()
```

[Разбор связанной реализации](symbols-0170.md#sym-169123)

<a id="sym-169186"></a>

## FEditorDebugToolsStyle::Shutdown

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Public/EditorDebugToolsStyle.h, строка 16 · prototype

```
void FEditorDebugToolsStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0170.md#sym-169124)

<a id="sym-169187"></a>

## FEditorDebugToolsStyle::Get

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Public/EditorDebugToolsStyle.h, строка 20 · prototype

```
const ISlateStyle & FEditorDebugToolsStyle::Get()
```

[Разбор связанной реализации](symbols-0170.md#sym-169127)

Комментарий исходника

```
@return The Slate style set for the Shooter game
```

<a id="sym-169188"></a>

## FEditorDebugToolsStyle::GetStyleSetName

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Public/EditorDebugToolsStyle.h, строка 22 · prototype

```
FName FEditorDebugToolsStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0170.md#sym-169125)

<a id="sym-169189"></a>

## FEditorDebugToolsStyle::Create

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/Public/EditorDebugToolsStyle.h, строка 26 · prototype

```
TSharedRef<class FSlateStyleSet> FEditorDebugToolsStyle::Create()
```

[Разбор связанной реализации](symbols-0170.md#sym-169126)

<a id="sym-169190"></a>

## InternalEditorLevelLibrary::ListAssetDatas

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 21 · prototype

```
bool InternalEditorLevelLibrary::ListAssetDatas(const FString & AnyAssetPathOrAnyDirectoryPath,bool bRecursive,bool & bOutIsFolder,TArray<FAssetData> & OutResult,FString & OutValidDirectoryPath,FString & OutFailureReason)
```

[Разбор связанной реализации](symbols-0170.md#sym-169196)

<a id="sym-169191"></a>

## InternalEditorLevelLibrary::ListAssetDatasForDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 22 · prototype

```
bool InternalEditorLevelLibrary::ListAssetDatasForDirectory(const FString & AnyDirectoryPath,bool bRecursive,TArray<FAssetData> & OutResult,FString & OutValidDirectoryPath,FString & OutFailureReason)
```

[Разбор связанной реализации](symbols-0170.md#sym-169195)

<a id="sym-169192"></a>

## InternalEditorLevelLibrary::IsAssetRegistryModuleLoading

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 24 · function

```
bool InternalEditorLevelLibrary::IsAssetRegistryModuleLoading()
```

AST · строки 24–33

```
26 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
27 Если (AssetRegistryModule.Get().IsLoadingAssets())
29   Вызывает UE_LOGF(LogEditorScripting, Error, "The AssetRegistry is currently loading.")
30   Возвращает false
32 Возвращает true
```

<a id="sym-169193"></a>

## InternalEditorLevelLibrary::LoadAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 35 · function

```
UObject * InternalEditorLevelLibrary::LoadAsset(const FString & AssetPath,bool bAllowMapAsset,FString & OutFailureReason)
```

AST · строки 35–43

```
37 Объявляет — FAssetData AssetData = EditorScriptingUtils::FindAssetDataFromAnyPath(AssetPath, OutFailureReason);
38 Если (!AssetData.IsValid())
40   Возвращает nullptr
42 Возвращает EditorScriptingUtils::LoadAsset(AssetData, bAllowMapAsset, OutFailureReason)
```

<a id="sym-169194"></a>

## InternalEditorLevelLibrary::GetContentBrowserPackagesForDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 45 · function

```
bool InternalEditorLevelLibrary::GetContentBrowserPackagesForDirectory(const FString & AnyDirectoryPath,bool bOnlyIfIsDirty,bool bRecursive,TArray<UPackage * > & OutResult,FString & OutFailureReason)
```

AST · строки 45–85

```
47 Объявляет — FString ValidDirectoryPath;
48 Объявляет — TArray<FAssetData> AssetDatas;
49 Если (!ListAssetDatasForDirectory(AnyDirectoryPath, bRecursive, AssetDatas, ValidDirectoryPath, OutFailureReason))
51   Возвращает false
54 Если (bOnlyIfIsDirty)
56   Перебор — for (const FAssetData& AssetData : AssetDatas)
59     Если (AssetData.IsAssetLoaded())
61       Объявляет — UPackage* Package = AssetData.GetPackage();
62       Если (Package && Package->IsDirty())
64         Вызывает Package->FullyLoad()
65         Вызывает OutResult.AddUnique(Package)
70 Иначе
73   Перебор — for (const FAssetData& AssetData : AssetDatas)
75     Объявляет — UPackage* Package = AssetData.GetPackage();
76     Если (Package)
78       Вызывает Package->FullyLoad()
79       Вызывает OutResult.AddUnique(Package)
84 Возвращает true
```

<a id="sym-169195"></a>

## InternalEditorLevelLibrary::ListAssetDatasForDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 88 · function

```
bool InternalEditorLevelLibrary::ListAssetDatasForDirectory(const FString & AnyPathDirectoryPath,bool bRecursive,TArray<FAssetData> & OutResult,FString & OutValidDirectoryPath,FString & OutFailureReason)
```

AST · строки 88–101

```
90 Вызывает OutResult.Reset()
91 Вызывает OutValidDirectoryPath.Reset()
93 Записывает в OutValidDirectoryPath значение EditorScriptingUtils::ConvertAnyPathToLongPackagePath(AnyPathDirectoryPath, OutFailureReason)
94 Если (OutValidDirectoryPath.IsEmpty())
96   Возвращает false
99 Объявляет — TArray<FAssetData> MapAssetDatas;
100 Возвращает EditorScriptingUtils::GetAssetsInPath(OutValidDirectoryPath, bRecursive, OutResult, MapAssetDatas, OutFailureReason)
```

<a id="sym-169196"></a>

## InternalEditorLevelLibrary::ListAssetDatas

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 104 · function

```
bool InternalEditorLevelLibrary::ListAssetDatas(const FString & AnyAssetPathOrAnyDirectoryPath,bool bRecursive,bool & bOutIsFolder,TArray<FAssetData> & OutResult,FString & OutValidDirectoryPath,FString & OutFailureReason)
```

AST · строки 104–126

```
106 Вызывает OutResult.Reset()
107 Вызывает OutValidDirectoryPath.Reset()
108 Записывает в bOutIsFolder значение false
111 Объявляет — FAssetData AssetData = EditorScriptingUtils::FindAssetDataFromAnyPath(AnyAssetPathOrAnyDirectoryPath, OutFailureReason);
112 Если (AssetData.IsValid())
114   Если (EditorScriptingUtils::IsPackageFlagsSupportedForAssetLibrary(AssetData.PackageFlags))
116     Вызывает OutResult.Add(AssetData)
119 Иначе
121   Записывает в bOutIsFolder значение true
122   Возвращает ListAssetDatasForDirectory(AnyAssetPathOrAnyDirectoryPath, bRecursive, OutResult, OutValidDirectoryPath, OutFailureReason)
125 Возвращает true
```

<a id="sym-169197"></a>

## InternalEditorLevelLibrary::FValidatedObjectInfos::Reset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 139 · function

```
void InternalEditorLevelLibrary::FValidatedObjectInfos::Reset()
```

AST · строки 139–143

```
141 Вызывает PreviousLoadedAssets.Reset()
142 Вызывает NewAssetsDirectoryPath.Reset()
```

<a id="sym-169198"></a>

## InternalEditorLevelLibrary::ValidateSourceAndDestinationForOperation

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 145 · function

```
bool InternalEditorLevelLibrary::ValidateSourceAndDestinationForOperation(const FString & SourceDirectoryPath,const FString & DestinationDirectoryPath,bool bValidIfOnlyAllAssetCanBeOperatedOn,const TCHAR * CommandName,FValidatedPaths & OutValidatedPaths,FValidatedObjectInfos & OutObjectInfos)
```

AST · строки 145–257

```
148 Объявляет — FString FailureReason;
149 Записывает в OutValidatedPaths.SourceValidDirectoryPath значение EditorScriptingUtils::ConvertAnyPathToLongPackagePath(SourceDirectoryPath, FailureReason)
150 Если (OutValidatedPaths.SourceValidDirectoryPath.IsEmpty())
152   Вызывает UE_LOGF(LogEditorScripting, Error, "%ls. Failed to convert the source path. %ls", CommandName, *FailureReason)
153   Возвращает false
156 Записывает в OutValidatedPaths.SourceFilePath значение FPaths::ConvertRelativePathToFull(FPackageName::LongPackageNameToFilename(OutValidatedPaths.SourceValidDirectoryPath))
157 Если (OutValidatedPaths.SourceFilePath.IsEmpty())
159   Вызывает UE_LOGF(LogEditorScripting, Error, "%ls. Failed to convert the source path '%ls' to a full path. Was it rooted?", CommandName, *OutValidatedPaths.SourceValidDirectoryPath)
160   Возвращает false
163 Записывает в OutValidatedPaths.DestinationValidDirectoryPath значение EditorScriptingUtils::ConvertAnyPathToLongPackagePath(DestinationDirectoryPath, FailureReason)
164 Если (OutValidatedPaths.DestinationValidDirectoryPath.IsEmpty())
166   Вызывает UE_LOGF(LogEditorScripting, Error, "%ls. Failed to convert the destination path. %ls", CommandName, *FailureReason)
167   Возвращает false
170 Записывает в OutValidatedPaths.DestinationFilePath значение FPaths::ConvertRelativePathToFull(FPackageName::LongPackageNameToFilename(OutValidatedPaths.DestinationValidDirectoryPath))
171 Если (OutValidatedPaths.DestinationFilePath.IsEmpty())
173   Вызывает UE_LOGF(LogEditorScripting, Error, "%ls. Failed to convert the destination path '%ls' to a full path. Was it rooted?", CommandName, *OutValidatedPaths.DestinationFilePath)
174   Возвращает false
178 Если (!IFileManager::Get().DirectoryExists(*OutValidatedPaths.SourceFilePath))
180   Вызывает UE_LOGF(LogEditorScripting, Error, "%ls. The source directory do not exist.", CommandName)
181   Возвращает false
185 Если (!IFileManager::Get().DirectoryExists(*OutValidatedPaths.DestinationFilePath))
187   Объявляет — const bool bTree = true;
188   Если (!IFileManager::Get().MakeDirectory(*OutValidatedPaths.DestinationFilePath, bTree))
190     Вызывает UE_LOGF(LogEditorScripting, Error, "%ls. The destination directory could not be created.", CommandName)
191     Возвращает false
197 Объявляет — TArray<FAssetData> CouldNotLoadAssetData;
198 Объявляет — TArray<FString> FailureReasons;
199 Объявляет — bool bFailedToGetLoadedAssets = !EditorScriptingUtils::GetAssetsInPath(OutValidatedPaths.SourceValidDirectoryPath, true, OutObjectInfos.PreviousLoadedAssets, CouldNotLoadAssetData, FailureReasons);
200 Если (bFailedToGetLoadedAssets && bValidIfOnlyAllAssetCanBeOperatedOn)
202   Записывает в bFailedToGetLoadedAssets значение CouldNotLoadAssetData.Num() > 0
204 Если (bFailedToGetLoadedAssets)
206   Вызывает UE_LOGF(LogEditorScripting, Error, "%ls. Failed to validate all assets.", CommandName)
207   Перебор — for (const FString& Reason : FailureReasons)
209     Вызывает UE_LOGF(LogEditorScripting, Error, "  %ls", *Reason)
211   Возвращает false
215 Если (OutObjectInfos.PreviousLoadedAssets.Num())
217   Перебор — for (UObject* Object : OutObjectInfos.PreviousLoadedAssets)
219     Объявляет — FString ObjectPackageName = Object->GetOutermost()->GetName();
220     Объявляет — FString ObjectLongPackagePath = FPackageName::GetLongPackagePath(ObjectPackageName);
223     Вызывает ObjectLongPackagePath.MidInline(OutValidatedPaths.SourceValidDirectoryPath.Len(), MAX_int32, EAllowShrinking::No)
226     Объявляет — FString NewAssetPackageName;
227     Если (ObjectLongPackagePath.IsEmpty())
229       Записывает в NewAssetPackageName значение FString::Printf(TEXT("%s/%s.%s"), *OutValidatedPaths.DestinationValidDirectoryPath, *Object->GetName(), *Object->GetName())
231     Иначе
233       Записывает в NewAssetPackageName значение FString::Printf(TEXT("%s%s/%s.%s"), *OutValidatedPaths.DestinationValidDirectoryPath, *ObjectLongPackagePath, *Object->GetName(), *Object->GetName())
236     Если (!EditorScriptingUtils::IsAValidPathForCreateNewAsset(NewAssetPackageName, FailureReason))
238       Вызывает UE_LOGF(LogEditorScripting, Error, "%ls. Failed to validate the destination for asset '%ls'. %ls", CommandName, *Object->GetName(), *FailureReason)
239       Вызывает OutObjectInfos.Reset()
240       Возвращает false
244     Если (FPackageName::DoesPackageExist(NewAssetPackageName))
246       Вызывает UE_LOGF(LogEditorScripting, Error, "%ls. Failed to validate the destination for asset '%ls'. There's alreay an asset at the destination.", CommandName, *NewAssetPackageName)
247       Вызывает OutObjectInfos.Reset()
248       Возвращает false
252     Вызывает OutObjectInfos.NewAssetsDirectoryPath.Add(FPackageName::GetLongPackagePath(NewAssetPackageName))
256 Возвращает true
```

<a id="sym-169199"></a>

## UEditorAssetLibrary::LoadAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 268 · function

```
UObject * UEditorAssetLibrary::LoadAsset(const FString & AssetPath)
```

AST · строки 268–272

```
270 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
271 Возвращает EditorAssetSubsystem->LoadAsset(AssetPath)
```

<a id="sym-169200"></a>

## UEditorAssetLibrary::LoadBlueprintClass

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 274 · function

```
UClass * UEditorAssetLibrary::LoadBlueprintClass(const FString & AssetPath)
```

AST · строки 274–278

```
276 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
277 Возвращает EditorAssetSubsystem->LoadBlueprintClass(AssetPath)
```

<a id="sym-169201"></a>

## UEditorAssetLibrary::GetPathNameForLoadedAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 280 · function

```
FString UEditorAssetLibrary::GetPathNameForLoadedAsset(UObject * LoadedAsset)
```

AST · строки 280–284

```
282 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
283 Возвращает EditorAssetSubsystem->GetPathNameForLoadedAsset(LoadedAsset)
```

<a id="sym-169202"></a>

## UEditorAssetLibrary::FindAssetData

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 286 · function

```
FAssetData UEditorAssetLibrary::FindAssetData(const FString & AssetPath)
```

AST · строки 286–290

```
288 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
289 Возвращает EditorAssetSubsystem->FindAssetData(AssetPath)
```

<a id="sym-169203"></a>

## UEditorAssetLibrary::DoesAssetExist

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 292 · function

```
bool UEditorAssetLibrary::DoesAssetExist(const FString & AssetPath)
```

AST · строки 292–296

```
294 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
295 Возвращает EditorAssetSubsystem->DoesAssetExist(AssetPath)
```

<a id="sym-169204"></a>

## UEditorAssetLibrary::DoAssetsExist

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 298 · function

```
bool UEditorAssetLibrary::DoAssetsExist(const TArray<FString> & AssetPaths)
```

AST · строки 298–302

```
300 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
301 Возвращает EditorAssetSubsystem->DoAssetsExist(AssetPaths)
```

<a id="sym-169205"></a>

## UEditorAssetLibrary::GetPackageForObject

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 304 · function

```
UPackage * UEditorAssetLibrary::GetPackageForObject(UObject * Object)
```

AST · строки 304–307

```
306 Возвращает Object ? Object->GetPackage() : nullptr
```

<a id="sym-169206"></a>

## UEditorAssetLibrary::FindPackageReferencersForAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 309 · function

```
TArray<FString> UEditorAssetLibrary::FindPackageReferencersForAsset(const FString & AnyAssetPath,bool bLoadAssetsToConfirm)
```

AST · строки 309–313

```
311 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
312 Возвращает EditorAssetSubsystem->FindPackageReferencersForAsset(AnyAssetPath, bLoadAssetsToConfirm)
```

<a id="sym-169207"></a>

## UEditorAssetLibrary::ConsolidateAssets

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 315 · function

```
bool UEditorAssetLibrary::ConsolidateAssets(UObject * AssetToConsolidateTo,const TArray<UObject * > & AssetsToConsolidate)
```

AST · строки 315–319

```
317 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
318 Возвращает EditorAssetSubsystem->ConsolidateAssets(AssetToConsolidateTo, AssetsToConsolidate)
```

<a id="sym-169208"></a>

## UEditorAssetLibrary::DeleteLoadedAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 327 · function

```
bool UEditorAssetLibrary::DeleteLoadedAsset(UObject * AssetToDelete)
```

AST · строки 327–331

```
329 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
330 Возвращает EditorAssetSubsystem->DeleteLoadedAsset(AssetToDelete)
```

<a id="sym-169209"></a>

## UEditorAssetLibrary::DeleteLoadedAssets

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 333 · function

```
bool UEditorAssetLibrary::DeleteLoadedAssets(const TArray<UObject * > & AssetsToDelete)
```

AST · строки 333–337

```
335 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
336 Возвращает EditorAssetSubsystem->DeleteLoadedAssets(AssetsToDelete)
```

<a id="sym-169210"></a>

## UEditorAssetLibrary::DeleteAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 339 · function

```
bool UEditorAssetLibrary::DeleteAsset(const FString & AssetPathToDelete)
```

AST · строки 339–343

```
341 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
342 Возвращает EditorAssetSubsystem->DeleteAsset(AssetPathToDelete)
```

<a id="sym-169211"></a>

## UEditorAssetLibrary::DeleteDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 345 · function

```
bool UEditorAssetLibrary::DeleteDirectory(const FString & DirectoryPath)
```

AST · строки 345–349

```
347 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
348 Возвращает EditorAssetSubsystem->DeleteDirectory(DirectoryPath)
```

<a id="sym-169212"></a>

## UEditorAssetLibrary::DuplicateLoadedAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 357 · function

```
UObject * UEditorAssetLibrary::DuplicateLoadedAsset(UObject * SourceAsset,const FString & DestinationAssetPath)
```

AST · строки 357–361

```
359 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
360 Возвращает EditorAssetSubsystem->DuplicateLoadedAsset(SourceAsset, DestinationAssetPath)
```

<a id="sym-169213"></a>

## UEditorAssetLibrary::DuplicateAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 363 · function

```
UObject * UEditorAssetLibrary::DuplicateAsset(const FString & SourceAssetPath,const FString & DestinationAssetPath)
```

AST · строки 363–367

```
365 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
366 Возвращает EditorAssetSubsystem->DuplicateAsset(SourceAssetPath, DestinationAssetPath)
```

<a id="sym-169214"></a>

## UEditorAssetLibrary::DuplicateDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 369 · function

```
bool UEditorAssetLibrary::DuplicateDirectory(const FString & SourceDirectoryPath,const FString & DestinationDirectoryPath)
```

AST · строки 369–373

```
371 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
372 Возвращает EditorAssetSubsystem->DuplicateDirectory(SourceDirectoryPath, DestinationDirectoryPath)
```

<a id="sym-169215"></a>

## UEditorAssetLibrary::RenameLoadedAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 381 · function

```
bool UEditorAssetLibrary::RenameLoadedAsset(UObject * SourceAsset,const FString & DestinationAssetPath)
```

AST · строки 381–385

```
383 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
384 Возвращает EditorAssetSubsystem->RenameLoadedAsset(SourceAsset, DestinationAssetPath)
```

<a id="sym-169216"></a>

## UEditorAssetLibrary::RenameAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 387 · function

```
bool UEditorAssetLibrary::RenameAsset(const FString & SourceAssetPath,const FString & DestinationAssetPath)
```

AST · строки 387–391

```
389 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
390 Возвращает EditorAssetSubsystem->RenameAsset(SourceAssetPath, DestinationAssetPath)
```

<a id="sym-169217"></a>

## UEditorAssetLibrary::RenameDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 393 · function

```
bool UEditorAssetLibrary::RenameDirectory(const FString & SourceDirectoryPath,const FString & DestinationDirectoryPath)
```

AST · строки 393–397

```
395 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
396 Возвращает EditorAssetSubsystem->RenameDirectory(SourceDirectoryPath, DestinationDirectoryPath)
```

<a id="sym-169218"></a>

## UEditorAssetLibrary::CheckoutLoadedAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 405 · function

```
bool UEditorAssetLibrary::CheckoutLoadedAsset(UObject * AssetToCheckout)
```

AST · строки 405–409

```
407 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
408 Возвращает EditorAssetSubsystem->CheckoutLoadedAsset(AssetToCheckout)
```

<a id="sym-169219"></a>

## UEditorAssetLibrary::CheckoutLoadedAssets

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 411 · function

```
bool UEditorAssetLibrary::CheckoutLoadedAssets(const TArray<UObject * > & AssetsToCheckout)
```

AST · строки 411–415

```
413 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
414 Возвращает EditorAssetSubsystem->CheckoutLoadedAssets(AssetsToCheckout)
```

<a id="sym-169220"></a>

## UEditorAssetLibrary::CheckoutAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 417 · function

```
bool UEditorAssetLibrary::CheckoutAsset(const FString & AssetsToCheckout)
```

AST · строки 417–421

```
419 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
420 Возвращает EditorAssetSubsystem->CheckoutAsset(AssetsToCheckout)
```

<a id="sym-169221"></a>

## UEditorAssetLibrary::CheckoutDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 423 · function

```
bool UEditorAssetLibrary::CheckoutDirectory(const FString & DirectoryPath,bool bRecursive)
```

AST · строки 423–427

```
425 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
426 Возвращает EditorAssetSubsystem->CheckoutDirectory(DirectoryPath, bRecursive)
```

<a id="sym-169222"></a>

## UEditorAssetLibrary::SaveLoadedAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 435 · function

```
bool UEditorAssetLibrary::SaveLoadedAsset(UObject * AssetToSave,bool bOnlyIfIsDirty)
```

AST · строки 435–439

```
437 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
438 Возвращает EditorAssetSubsystem->SaveLoadedAsset(AssetToSave, bOnlyIfIsDirty)
```

<a id="sym-169223"></a>

## UEditorAssetLibrary::SaveLoadedAssets

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 441 · function

```
bool UEditorAssetLibrary::SaveLoadedAssets(const TArray<UObject * > & AssetsToSave,bool bOnlyIfIsDirty)
```

AST · строки 441–445

```
443 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
444 Возвращает EditorAssetSubsystem->SaveLoadedAssets(AssetsToSave, bOnlyIfIsDirty)
```

<a id="sym-169224"></a>

## UEditorAssetLibrary::SaveAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 447 · function

```
bool UEditorAssetLibrary::SaveAsset(const FString & AssetsToSave,bool bOnlyIfIsDirty)
```

AST · строки 447–451

```
449 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
450 Возвращает EditorAssetSubsystem->SaveAsset(AssetsToSave, bOnlyIfIsDirty)
```

<a id="sym-169225"></a>

## UEditorAssetLibrary::SaveDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 453 · function

```
bool UEditorAssetLibrary::SaveDirectory(const FString & DirectoryPath,bool bOnlyIfIsDirty,bool bRecursive)
```

AST · строки 453–457

```
455 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
456 Возвращает EditorAssetSubsystem->SaveDirectory(DirectoryPath, bOnlyIfIsDirty, bRecursive)
```

<a id="sym-169226"></a>

## UEditorAssetLibrary::DoesDirectoryExist

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 465 · function

```
bool UEditorAssetLibrary::DoesDirectoryExist(const FString & DirectoryPath)
```

AST · строки 465–469

```
467 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
468 Возвращает EditorAssetSubsystem->DoesDirectoryExist(DirectoryPath)
```

<a id="sym-169227"></a>

## UEditorAssetLibrary::DoesDirectoryHaveAssets

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 471 · function

```
bool UEditorAssetLibrary::DoesDirectoryHaveAssets(const FString & DirectoryPath,bool bRecursive)
```

AST · строки 471–475

```
473 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
474 Возвращает EditorAssetSubsystem->DoesDirectoryContainAssets(DirectoryPath, bRecursive)
```

<a id="sym-169228"></a>

## UEditorAssetLibrary::MakeDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 477 · function

```
bool UEditorAssetLibrary::MakeDirectory(const FString & DirectoryPath)
```

AST · строки 477–481

```
479 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
480 Возвращает EditorAssetSubsystem->MakeDirectory(DirectoryPath)
```

<a id="sym-169229"></a>

## UEditorAssetLibrary::ListAssets

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 489 · function

```
TArray<FString> UEditorAssetLibrary::ListAssets(const FString & DirectoryPath,bool bRecursive,bool bIncludeFolder)
```

AST · строки 489–493

```
491 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
492 Возвращает EditorAssetSubsystem->ListAssets(DirectoryPath, bRecursive, bIncludeFolder)
```

<a id="sym-169230"></a>

## UEditorAssetLibrary::ListAssetByTagValue

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 495 · function

```
TArray<FString> UEditorAssetLibrary::ListAssetByTagValue(FName TagName,const FString & TagValue)
```

AST · строки 495–499

```
497 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
498 Возвращает EditorAssetSubsystem->ListAssetsByTagValue(TagName, TagValue)
```

<a id="sym-169231"></a>

## UEditorAssetLibrary::GetTagValues

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 501 · function

```
TMap<FName,FString> UEditorAssetLibrary::GetTagValues(const FString & AssetPath)
```

AST · строки 501–505

```
503 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
504 Возвращает EditorAssetSubsystem->GetTagValues(AssetPath)
```

<a id="sym-169232"></a>

## UEditorAssetLibrary::GetProjectRootAssetDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 514 · function

```
FString UEditorAssetLibrary::GetProjectRootAssetDirectory()
```

AST · строки 514–518

```
516 Объявляет — using namespace UE::Private;
517 Возвращает ProjectRootAssetDirectory
```

<a id="sym-169233"></a>

## UEditorAssetLibrary::OverrideProjectRootAssetDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 520 · function

```
void UEditorAssetLibrary::OverrideProjectRootAssetDirectory(FStringView InProjectRootAssetDirectory)
```

AST · строки 520–528

```
522 Объявляет — using namespace UE::Private;
523 Если (ensureMsgf(!InProjectRootAssetDirectory.StartsWith(TEXT("/")), TEXT("Expected root directory name without path")))
525   Записывает в ProjectRootAssetDirectory значение InProjectRootAssetDirectory
```

<a id="sym-169234"></a>

## UEditorAssetLibrary::ResetProjectRootAssetDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 530 · function

```
void UEditorAssetLibrary::ResetProjectRootAssetDirectory()
```

AST · строки 530–534

```
532 Объявляет — using namespace UE::Private;
533 Записывает в ProjectRootAssetDirectory значение DefaultRootAssetDirectory
```

<a id="sym-169235"></a>

## UEditorAssetLibrary::GetMetadataTagValues

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 536 · function

```
TMap<FName,FString> UEditorAssetLibrary::GetMetadataTagValues(UObject * Object)
```

AST · строки 536–540

```
538 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
539 Возвращает EditorAssetSubsystem->GetMetadataTagValues(Object)
```

<a id="sym-169236"></a>

## UEditorAssetLibrary::GetMetadataTag

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 542 · function

```
FString UEditorAssetLibrary::GetMetadataTag(UObject * Object,FName Tag)
```

AST · строки 542–546

```
544 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
545 Возвращает EditorAssetSubsystem->GetMetadataTag(Object, Tag)
```

<a id="sym-169237"></a>

## UEditorAssetLibrary::SetMetadataTag

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 548 · function

```
void UEditorAssetLibrary::SetMetadataTag(UObject * Object,FName Tag,const FString & Value)
```

AST · строки 548–552

```
550 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
551 Возвращает EditorAssetSubsystem->SetMetadataTag(Object, Tag, Value)
```

<a id="sym-169238"></a>

## UEditorAssetLibrary::RemoveMetadataTag

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 554 · function

```
void UEditorAssetLibrary::RemoveMetadataTag(UObject * Object,FName Tag)
```

AST · строки 554–558

```
556 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
557 Возвращает EditorAssetSubsystem->RemoveMetadataTag(Object, Tag)
```

<a id="sym-169239"></a>

## UEditorAssetLibrary::SyncBrowserToObjects

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorAssetLibrary.cpp, строка 560 · function

```
void UEditorAssetLibrary::SyncBrowserToObjects(const TArray<FString> & AssetPaths)
```

AST · строки 560–590

```
562 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
564 Если (!EditorScriptingUtils::IsInEditorAndNotPlaying() || !InternalEditorLevelLibrary::IsAssetRegistryModuleLoading())
566   Завершает вызов без значения
569 Если (GEditor)
571   Объявляет — TArray<FAssetData> Assets;
572   Перебор — for (const FString& AssetPath : AssetPaths)
574     Объявляет — FString FailureReason;
575     Объявляет — FAssetData Asset = EditorScriptingUtils::FindAssetDataFromAnyPath(AssetPath, FailureReason);
576     Если (Asset.IsValid())
578       Вызывает Assets.Add(Asset)
580     Иначе
582       Вызывает UE_LOGF(LogEditorScripting, Warning, "SyncBrowserToObjects. Cannot sync %ls : %ls", *AssetPath, *FailureReason)
585   Если (Assets.Num() > 0)
587     Вызывает GEditor->SyncBrowserToObjects(Assets)
```

<a id="sym-169240"></a>

## UEditorDialogLibrary::ShowMessage

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorDialogLibrary.cpp, строка 21 · function

```
TEnumAsByte<EAppReturnType::Type> UEditorDialogLibrary::ShowMessage(const FText & Title,const FText & Message,TEnumAsByte<EAppMsgType::Type> MessageType,TEnumAsByte<EAppReturnType::Type> DefaultValue,EAppMsgCategory MessageCategory)
```

Возвращает результат FMessageDialog::Open с аргументами MessageCategory, MessageType, DefaultValue, Message, Title. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FMessageDialog::Open(MessageCategory, MessageType, DefaultValue, Message, Title)
```

<a id="sym-169241"></a>

## UEditorDialogLibrary::ShowSuppressableWarningDialog

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorDialogLibrary.cpp, строка 26 · function

```
bool UEditorDialogLibrary::ShowSuppressableWarningDialog(const FText & Title,const FText & Message,const FString & InIniSettingName,const FString & InIniSettingFileNameOverride,bool bDefaultValue)
```

AST · строки 26–42

```
28 Объявляет — const FString& IniSettingFileName = InIniSettingFileNameOverride.IsEmpty()? GEditorPerProjectIni : InIniSettingFileNameOverride;
29 Объявляет — FSuppressableWarningDialog::FSetupInfo Info(Message, Title, InIniSettingName, IniSettingFileName);
30 Записывает в Info.ConfirmText значение LOCTEXT("SuppressableWarning_Yes", "Yes")
31 Записывает в Info.CancelText значение LOCTEXT("SuppressableWarning_No", "No")
33 Объявляет — const FSuppressableWarningDialog WarningDialog(Info);
34 Объявляет — const FSuppressableWarningDialog::EResult Result = WarningDialog.ShowModal();
36 Если (Result == FSuppressableWarningDialog::Suppressed)
38   Возвращает bDefaultValue
41 Возвращает Result == FSuppressableWarningDialog::Confirm? true : false
```

<a id="sym-169242"></a>

## SObjParamDialog::SLATE_BEGIN_ARGS

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorDialogLibrary.cpp, строка 48 · function

```
SObjParamDialog::SLATE_BEGIN_ARGS(SObjParamDialog)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-169243"></a>

## SObjParamDialog::SLATE_END_ARGS

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorDialogLibrary.cpp, строка 49 · function

```
SObjParamDialog::SLATE_END_ARGS()
```

Границы Ctags · строки 49–147

```
53 Записывает в bOKPressed значение false
56 Объявляет — FDetailsViewArgs DetailsViewArgs;
58 Записывает в DetailsViewArgs.bLockable значение false
59 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
60 Записывает в DetailsViewArgs.bAllowSearch значение Options.bAllowSearch
61 Записывает в DetailsViewArgs.ColumnWidth значение Options.ValueColumnWidthRatio
63 Если (Options.bShowObjectName)
65   Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ENameAreaSettings::ObjectsUseNameArea
67 Иначе
69   Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ENameAreaSettings::HideNameArea
72 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
73 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
76 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
77 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
79 Вызывает DetailsView->SetObjects(Objects, true)
81 Объявляет — FVector2D DefaultWindowSize = FAppStyle::Get().GetVector("WindowSize.Medium");
83 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(Options.MinWidth <= 0 ? DefaultWindowSize.X : Options.MinWidth) .MinDesiredHeight(Options.MinHeight <= 0 ? DefaultWindowSize.Y : Options.MinWidth) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBox) +SScrollBox::Slot() [ DetailsView->AsShared() ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SButton) .ContentPadding(FCoreStyle::Get().GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OKButton", "OK")) .HAlign(HAlign_Center) .OnClicked_Lambda([this, InParentWindow, InArgs]() { if(InParentWindow.IsValid()) { InParentWindow.Pin()->RequestDestroyWindow(); } bOKPressed = true; return FReply::Handled(); }) ] +SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SButton) .ContentPadding(FCoreStyle::Get().GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("CancelButton", "Cancel")) .HAlign(HAlign_Center) .OnClicked_Lambda([InParentWindow]() { if(InParentWindow.IsValid()) { InParentWindow.Pin()->RequestDestroyWindow(); } return FReply::Handled(); }) ] ] ] ] ]
```

<a id="sym-169244"></a>

## SObjParamDialog::SLATE_END_ARGS::__anona63f9cbd0102

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorDialogLibrary.cpp, строка 117 · function

```
SObjParamDialog::SLATE_END_ARGS::__anona63f9cbd0102()
```

Лямбда AST · строки 117–124

```
116 Захват лямбды — [this, InParentWindow, InArgs]
118 Если (InParentWindow.IsValid())
120   Вызывает InParentWindow.Pin()->RequestDestroyWindow()
122 Записывает в bOKPressed значение true
123 Возвращает FReply::Handled()
```

<a id="sym-169245"></a>

## SObjParamDialog::SLATE_END_ARGS::__anona63f9cbd0202

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorDialogLibrary.cpp, строка 135 · function

```
SObjParamDialog::SLATE_END_ARGS::__anona63f9cbd0202()
```

Лямбда AST · строки 135–141

```
134 Захват лямбды — [InParentWindow]
136 Если (InParentWindow.IsValid())
138   Вызывает InParentWindow.Pin()->RequestDestroyWindow()
140 Возвращает FReply::Handled()
```

<a id="sym-169246"></a>

## SObjParamDialog::WasOkPressed

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorDialogLibrary.cpp, строка 149 · function

```
bool SObjParamDialog::WasOkPressed() const
```

AST · строки 149–149

```
149 Возвращает bOKPressed
```

<a id="sym-169247"></a>

## UEditorDialogLibrary::ShowObjectDetailsView

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorDialogLibrary.cpp, строка 154 · function

```
bool UEditorDialogLibrary::ShowObjectDetailsView(const FText & Title,UObject * InOutObject,const FEditorDialogLibraryObjectDetailsViewOptions & Options)
```

AST · строки 154–158

```
156 Объявляет — TArray<UObject*> ViewObjects = { InOutObject};
157 Возвращает ShowObjectsDetailsView(Title, ViewObjects, Options)
```

<a id="sym-169248"></a>

## UEditorDialogLibrary::ShowObjectsDetailsView

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorDialogLibrary.cpp, строка 160 · function

```
bool UEditorDialogLibrary::ShowObjectsDetailsView(const FText & Title,const TArray<UObject * > & InOutObjects,const FEditorDialogLibraryObjectDetailsViewOptions & Options)
```

AST · строки 160–191

```
162 Если (!FApp::IsUnattended() && !GIsRunningUnattendedScript)
164   Объявляет — TArray<UObject*> ViewObjects = InOutObjects;
165   Вызывает ViewObjects.Remove(nullptr)
167   Если (ViewObjects.Num())
169     Объявляет — FVector2D DefaultWindowSize = FAppStyle::Get().GetVector("WindowSize.Medium");
170     Объявляет — FVector2D MinSize = FVector2D(Options.MinWidth <= 0 ? DefaultWindowSize.X : Options.MinWidth,Options.MinHeight <= 0 ? DefaultWindowSize.Y : Options.MinHeight);
172     Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(Title) .SizingRule(Options.bAllowResizing ? ESizingRule::UserSized : ESizingRule::Autosized) .MinWidth(MinSize.X) .MinHeight(MinSize.Y) .ClientSize(Options.bAllowResizing ? MinSize : FVector2D()) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMinimize(false) .SupportsMaximize(false);
182     Объявляет — TSharedPtr<SObjParamDialog> Dialog;
183     Вызывает Window->SetContent(SAssignNew(Dialog, SObjParamDialog, Window, ViewObjects, Options))
184     Вызывает GEditor->EditorAddModalWindow(Window)
186     Возвращает Dialog->WasOkPressed()
190 Возвращает false
```

<a id="sym-169249"></a>

## InternalEditorFilterLibrary::Filter

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 20 · function

```
TArray<T * > InternalEditorFilterLibrary::Filter(const TArray<T * > & TargetArray,EEditorScriptingFilterType FilterType,BinaryOperation Op)
```

AST · строки 20–47

```
22 Объявляет — TArray<T*> Result;
23 Вызывает Result.Reserve(TargetArray.Num())
25 Если (FilterType == EEditorScriptingFilterType::Exclude)
27   Перебор — for (T* Itt : TargetArray)
29     Если (IsValid(Itt) && !Op(Itt))
31       Вызывает Result.Add(Itt)
35 Иначе
35   Если (FilterType == EEditorScriptingFilterType::Include)
37     Перебор — for (T* Itt : TargetArray)
39       Если (IsValid(Itt) && Op(Itt))
41         Вызывает Result.Add(Itt)
46 Возвращает Result
```

<a id="sym-169250"></a>

## InternalEditorFilterLibrary::StringFilter

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 50 · function

```
TArray<T * > InternalEditorFilterLibrary::StringFilter(const TArray<T * > & TargetArray,const FString & SearchString,EEditorScriptingFilterType FilterType,EEditorScriptingStringMatchType StringMatch,bool bIgnoreCase,GetStringOperation Operator)
```

AST · строки 50–74

```
52 Объявляет — const ESearchCase::Type SearchCase = bIgnoreCase ? ESearchCase::IgnoreCase : ESearchCase::CaseSensitive;
53 Если (StringMatch == EEditorScriptingStringMatchType::Contains)
55   Возвращает InternalEditorFilterLibrary::Filter(TargetArray, FilterType, [&](T* Obj) { return Operator(Obj).Contains(SearchString, SearchCase); })
60 Иначе
60   Если (StringMatch == EEditorScriptingStringMatchType::ExactMatch)
62     Возвращает InternalEditorFilterLibrary::Filter(TargetArray, FilterType, [&](T* Obj) { return Operator(Obj).Compare(SearchString, SearchCase) == 0; })
67   Иначе
69     Возвращает InternalEditorFilterLibrary::Filter(TargetArray, FilterType, [&](T* Obj) { return Operator(Obj).MatchesWildcard(SearchString, SearchCase); })
```

<a id="sym-169251"></a>

## InternalEditorFilterLibrary::StringFilter::__anonaac589330102

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 56 · function

```
InternalEditorFilterLibrary::StringFilter::__anonaac589330102(T* Obj)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — [&]
57 Возвращает Operator(Obj).Contains(SearchString, SearchCase)
```

<a id="sym-169252"></a>

## InternalEditorFilterLibrary::StringFilter::__anonaac589330202

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 63 · function

```
InternalEditorFilterLibrary::StringFilter::__anonaac589330202(T* Obj)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [&]
64 Возвращает Operator(Obj).Compare(SearchString, SearchCase) == 0
```

<a id="sym-169253"></a>

## InternalEditorFilterLibrary::StringFilter::__anonaac589330302

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 70 · function

```
InternalEditorFilterLibrary::StringFilter::__anonaac589330302(T* Obj)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [&]
71 Возвращает Operator(Obj).MatchesWildcard(SearchString, SearchCase)
```

<a id="sym-169254"></a>

## UEditorFilterLibrary::ByClass

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 77 · function

```
TArray<UObject * > UEditorFilterLibrary::ByClass(const TArray<UObject * > & TargetArray,TSubclassOf<class UObject> ObjectClass,EEditorScriptingFilterType FilterType)
```

AST · строки 77–100

```
79 Если (ObjectClass.Get())
81   Если (ObjectClass.Get() == UObject::StaticClass())
83     Возвращает InternalEditorFilterLibrary::Filter(TargetArray, FilterType, [&](UObject* Obj) { return true; })
88   Иначе
90     Возвращает InternalEditorFilterLibrary::Filter(TargetArray, FilterType, [&](UObject* Obj) { return Obj->IsA(ObjectClass.Get()); })
96 Иначе
98   Возвращает TargetArray
```

<a id="sym-169255"></a>

## UEditorFilterLibrary::ByClass::__anonaac589330402

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 84 · function

```
UEditorFilterLibrary::ByClass::__anonaac589330402(UObject* Obj)
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [&]
85 Возвращает true
```

<a id="sym-169256"></a>

## UEditorFilterLibrary::ByClass::__anonaac589330502

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 91 · function

```
UEditorFilterLibrary::ByClass::__anonaac589330502(UObject* Obj)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [&]
92 Возвращает Obj->IsA(ObjectClass.Get())
```

<a id="sym-169257"></a>

## UEditorFilterLibrary::ByIDName

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 102 · function

```
TArray<UObject * > UEditorFilterLibrary::ByIDName(const TArray<UObject * > & TargetArray,const FString & InName,EEditorScriptingStringMatchType StringMatch,EEditorScriptingFilterType FilterType)
```

AST · строки 102–108

```
104 Возвращает InternalEditorFilterLibrary::StringFilter(TargetArray, InName, FilterType, StringMatch, true, [&](UObject* Obj) { return Obj->GetName(); })
```

<a id="sym-169258"></a>

## UEditorFilterLibrary::ByIDName::__anonaac589330602

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 105 · function

```
UEditorFilterLibrary::ByIDName::__anonaac589330602(UObject* Obj)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [&]
106 Возвращает Obj->GetName()
```

<a id="sym-169259"></a>

## UEditorFilterLibrary::ByActorLabel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 110 · function

```
TArray<AActor * > UEditorFilterLibrary::ByActorLabel(const TArray<AActor * > & TargetArray,const FString & InName,EEditorScriptingStringMatchType StringMatch,EEditorScriptingFilterType FilterType,bool bIgnoreCase)
```

AST · строки 110–116

```
112 Возвращает InternalEditorFilterLibrary::StringFilter(TargetArray, InName, FilterType, StringMatch, bIgnoreCase, [&](AActor* Obj) { return Obj->GetActorLabel(); })
```

<a id="sym-169260"></a>

## UEditorFilterLibrary::ByActorLabel::__anonaac589330702

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 113 · function

```
UEditorFilterLibrary::ByActorLabel::__anonaac589330702(AActor* Obj)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [&]
114 Возвращает Obj->GetActorLabel()
```

<a id="sym-169261"></a>

## UEditorFilterLibrary::ByActorTag

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 118 · function

```
TArray<AActor * > UEditorFilterLibrary::ByActorTag(const TArray<AActor * > & TargetArray,FName Tag,EEditorScriptingFilterType FilterType)
```

AST · строки 118–124

```
120 Возвращает InternalEditorFilterLibrary::Filter(TargetArray, FilterType, [&](AActor* Obj) { return Obj->ActorHasTag(Tag); })
```

<a id="sym-169262"></a>

## UEditorFilterLibrary::ByActorTag::__anonaac589330802

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 121 · function

```
UEditorFilterLibrary::ByActorTag::__anonaac589330802(AActor* Obj)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [&]
122 Возвращает Obj->ActorHasTag(Tag)
```

<a id="sym-169263"></a>

## UEditorFilterLibrary::ByLayer

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 126 · function

```
TArray<AActor * > UEditorFilterLibrary::ByLayer(const TArray<AActor * > & TargetArray,FName LayerName,EEditorScriptingFilterType FilterType)
```

AST · строки 126–132

```
128 Возвращает InternalEditorFilterLibrary::Filter(TargetArray, FilterType, [&](AActor* Obj) { return Obj->Layers.Contains(LayerName); })
```

<a id="sym-169264"></a>

## UEditorFilterLibrary::ByLayer::__anonaac589330902

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 129 · function

```
UEditorFilterLibrary::ByLayer::__anonaac589330902(AActor* Obj)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [&]
130 Возвращает Obj->Layers.Contains(LayerName)
```

<a id="sym-169265"></a>

## UEditorFilterLibrary::ByLevelName

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 134 · function

```
TArray<AActor * > UEditorFilterLibrary::ByLevelName(const TArray<AActor * > & TargetArray,FName LevelName,EEditorScriptingFilterType FilterType)
```

AST · строки 134–141

```
136 Объявляет — FString LevelNameStr = LevelName.ToString();
137 Возвращает InternalEditorFilterLibrary::Filter(TargetArray, FilterType, [&](AActor* Obj) { return FPackageName::GetShortName(Obj->GetOutermost()) == LevelNameStr; })
```

<a id="sym-169266"></a>

## UEditorFilterLibrary::ByLevelName::__anonaac589330a02

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 138 · function

```
UEditorFilterLibrary::ByLevelName::__anonaac589330a02(AActor* Obj)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [&]
139 Возвращает FPackageName::GetShortName(Obj->GetOutermost()) == LevelNameStr
```

<a id="sym-169267"></a>

## UEditorFilterLibrary::BySelection

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 143 · function

```
TArray<AActor * > UEditorFilterLibrary::BySelection(const TArray<AActor * > & TargetArray,EEditorScriptingFilterType FilterType)
```

AST · строки 143–149

```
145 Возвращает InternalEditorFilterLibrary::Filter(TargetArray, FilterType, [&](AActor* Obj) { return Obj->IsSelected(); })
```

<a id="sym-169268"></a>

## UEditorFilterLibrary::BySelection::__anonaac589330b02

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorFilterLibrary.cpp, строка 146 · function

```
UEditorFilterLibrary::BySelection::__anonaac589330b02(AActor* Obj)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [&]
147 Возвращает Obj->IsSelected()
```

<a id="sym-169269"></a>

## InternalEditorLevelLibrary::ConvertJoinStaticMeshActorsOptions

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 28 · function

```
FJoinStaticMeshActorsOptions InternalEditorLevelLibrary::ConvertJoinStaticMeshActorsOptions(const FEditorScriptingJoinStaticMeshActorsOptions_Deprecated & Options)
```

AST · строки 28–37

```
30 Объявляет — FJoinStaticMeshActorsOptions JoinOptions;
32 Записывает в JoinOptions.bDestroySourceActors значение Options.bDestroySourceActors
33 Записывает в JoinOptions.NewActorLabel значение Options.NewActorLabel
34 Записывает в JoinOptions.bRenameComponentsFromSource значение Options.bRenameComponentsFromSource
36 Возвращает JoinOptions
```

<a id="sym-169270"></a>

## InternalEditorLevelLibrary::ConvertMergeStaticMeshActorsOptions

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 39 · function

```
FMergeStaticMeshActorsOptions InternalEditorLevelLibrary::ConvertMergeStaticMeshActorsOptions(const FEditorScriptingMergeStaticMeshActorsOptions_Deprecated & Options)
```

AST · строки 39–52

```
41 Объявляет — FMergeStaticMeshActorsOptions MergeOptions;
43 Записывает в MergeOptions.bDestroySourceActors значение Options.bDestroySourceActors
44 Записывает в MergeOptions.NewActorLabel значение Options.NewActorLabel
45 Записывает в MergeOptions.bRenameComponentsFromSource значение Options.bRenameComponentsFromSource
47 Записывает в MergeOptions.bSpawnMergedActor значение Options.bSpawnMergedActor
48 Записывает в MergeOptions.BasePackageName значение Options.BasePackageName
49 Записывает в MergeOptions.MeshMergingSettings значение Options.MeshMergingSettings
51 Возвращает MergeOptions
```

<a id="sym-169271"></a>

## InternalEditorLevelLibrary::ConvertCreateProxyStaticMeshActorsOptions

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 54 · function

```
FCreateProxyMeshActorOptions InternalEditorLevelLibrary::ConvertCreateProxyStaticMeshActorsOptions(const FEditorScriptingCreateProxyMeshActorOptions_Deprecated & Options)
```

AST · строки 54–67

```
56 Объявляет — FCreateProxyMeshActorOptions CreateProxyOptions;
58 Записывает в CreateProxyOptions.bDestroySourceActors значение Options.bDestroySourceActors
59 Записывает в CreateProxyOptions.NewActorLabel значение Options.NewActorLabel
60 Записывает в CreateProxyOptions.bRenameComponentsFromSource значение Options.bRenameComponentsFromSource
62 Записывает в CreateProxyOptions.bSpawnMergedActor значение Options.bSpawnMergedActor
63 Записывает в CreateProxyOptions.BasePackageName значение Options.BasePackageName
64 Записывает в CreateProxyOptions.MeshProxySettings значение Options.MeshProxySettings
66 Возвращает CreateProxyOptions
```

<a id="sym-169272"></a>

## UEditorLevelLibrary::GetAllLevelActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 70 · function

```
TArray<AActor * > UEditorLevelLibrary::GetAllLevelActors()
```

AST · строки 70–75

```
72 Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>();
74 Возвращает EditorActorSubsystem ? EditorActorSubsystem->GetAllLevelActors() : TArray<AActor*>()
```

<a id="sym-169273"></a>

## UEditorLevelLibrary::GetAllLevelActorsComponents

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 77 · function

```
TArray<UActorComponent * > UEditorLevelLibrary::GetAllLevelActorsComponents()
```

AST · строки 77–82

```
79 Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>();
81 Возвращает EditorActorSubsystem ? EditorActorSubsystem->GetAllLevelActorsComponents() : TArray<UActorComponent*>()
```

<a id="sym-169274"></a>

## UEditorLevelLibrary::GetSelectedLevelActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 84 · function

```
TArray<AActor * > UEditorLevelLibrary::GetSelectedLevelActors()
```

AST · строки 84–89

```
86 Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>();
88 Возвращает EditorActorSubsystem ? EditorActorSubsystem->GetSelectedLevelActors() : TArray<AActor*>()
```

<a id="sym-169275"></a>

## UEditorLevelLibrary::SetSelectedLevelActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 91 · function

```
void UEditorLevelLibrary::SetSelectedLevelActors(const TArray<class AActor * > & ActorsToSelect)
```

AST · строки 91–99

```
93 Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>();
95 Если (EditorActorSubsystem)
97   Возвращает EditorActorSubsystem->SetSelectedLevelActors(ActorsToSelect)
```

<a id="sym-169276"></a>

## UEditorLevelLibrary::PilotLevelActor

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 101 · function

```
void UEditorLevelLibrary::PilotLevelActor(AActor * ActorToPilot)
```

AST · строки 101–109

```
103 Объявляет — ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>();
105 Если (LevelEditorSubsystem)
107   Возвращает LevelEditorSubsystem->PilotLevelActor(ActorToPilot)
```

<a id="sym-169277"></a>

## UEditorLevelLibrary::EjectPilotLevelActor

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 111 · function

```
void UEditorLevelLibrary::EjectPilotLevelActor()
```

AST · строки 111–119

```
113 Объявляет — ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>();
115 Если (LevelEditorSubsystem)
117   Возвращает LevelEditorSubsystem->EjectPilotLevelActor()
```

<a id="sym-169278"></a>

## UEditorLevelLibrary::GetLevelViewportCameraInfo

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 122 · function

```
bool UEditorLevelLibrary::GetLevelViewportCameraInfo(FVector & CameraLocation,FRotator & CameraRotation)
```

AST · строки 122–127

```
124 Объявляет — UUnrealEditorSubsystem* UnrealEditorSubsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>();
126 Возвращает UnrealEditorSubsystem ? UnrealEditorSubsystem->GetLevelViewportCameraInfo(CameraLocation, CameraRotation) : false
```

<a id="sym-169279"></a>

## UEditorLevelLibrary::SetLevelViewportCameraInfo

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 130 · function

```
void UEditorLevelLibrary::SetLevelViewportCameraInfo(FVector CameraLocation,FRotator CameraRotation)
```

AST · строки 130–138

```
132 Объявляет — UUnrealEditorSubsystem* UnrealEditorSubsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>();
134 Если (UnrealEditorSubsystem)
136   Возвращает UnrealEditorSubsystem->SetLevelViewportCameraInfo(CameraLocation, CameraRotation)
```

<a id="sym-169280"></a>

## UEditorLevelLibrary::ClearActorSelectionSet

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 140 · function

```
void UEditorLevelLibrary::ClearActorSelectionSet()
```

AST · строки 140–148

```
142 Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>();
144 Если (EditorActorSubsystem)
146   Возвращает EditorActorSubsystem->ClearActorSelectionSet()
```

<a id="sym-169281"></a>

## UEditorLevelLibrary::SelectNothing

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 150 · function

```
void UEditorLevelLibrary::SelectNothing()
```

AST · строки 150–158

```
152 Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>();
154 Если (EditorActorSubsystem)
156   Возвращает EditorActorSubsystem->SelectNothing()
```

<a id="sym-169282"></a>

## UEditorLevelLibrary::SetActorSelectionState

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 160 · function

```
void UEditorLevelLibrary::SetActorSelectionState(AActor * Actor,bool bShouldBeSelected)
```

AST · строки 160–168

```
162 Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>();
164 Если (EditorActorSubsystem)
166   Возвращает EditorActorSubsystem->SetActorSelectionState(Actor, bShouldBeSelected)
```

<a id="sym-169283"></a>

## UEditorLevelLibrary::GetActorReference

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 170 · function

```
AActor * UEditorLevelLibrary::GetActorReference(FString PathToActor)
```

AST · строки 170–175

```
172 Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>();
174 Возвращает EditorActorSubsystem ? EditorActorSubsystem->GetActorReference(PathToActor) : nullptr
```

<a id="sym-169284"></a>

## UEditorLevelLibrary::EditorSetGameView

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 177 · function

```
void UEditorLevelLibrary::EditorSetGameView(bool bGameView)
```

AST · строки 177–185

```
179 Объявляет — ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>();
181 Если (LevelEditorSubsystem)
183   Возвращает LevelEditorSubsystem->EditorSetGameView(bGameView)
```

<a id="sym-169285"></a>

## UEditorLevelLibrary::EditorPlaySimulate

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 187 · function

```
void UEditorLevelLibrary::EditorPlaySimulate()
```

AST · строки 187–195

```
189 Объявляет — ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>();
191 Если (LevelEditorSubsystem)
193   Возвращает LevelEditorSubsystem->EditorPlaySimulate()
```

<a id="sym-169286"></a>

## UEditorLevelLibrary::EditorEndPlay

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 197 · function

```
void UEditorLevelLibrary::EditorEndPlay()
```

Передаёт управление GUnrealEd->RequestEndPlayMap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает GUnrealEd->RequestEndPlayMap()
```

<a id="sym-169287"></a>

## UEditorLevelLibrary::EditorInvalidateViewports

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 202 · function

```
void UEditorLevelLibrary::EditorInvalidateViewports()
```

AST · строки 202–210

```
204 Объявляет — ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>();
206 Если (LevelEditorSubsystem)
208   Возвращает LevelEditorSubsystem->EditorInvalidateViewports()
```

<a id="sym-169288"></a>

## UEditorLevelLibrary::ReplaceSelectedActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 212 · function

```
void UEditorLevelLibrary::ReplaceSelectedActors(const FString & InAssetPath)
```

AST · строки 212–260

```
214 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
216 Если (InAssetPath.IsEmpty())
218   Вызывает UE_LOGF(LogEditorScripting, Error, "ReplaceSelectedActors: Asset path is empty.")
219   Завершает вызов без значения
222 Объявляет — FString OutFailureReason;
223 Объявляет — FAssetData AssetData = EditorScriptingUtils::FindAssetDataFromAnyPath(InAssetPath, OutFailureReason);
224 Если (!AssetData.IsValid())
226   Вызывает UE_LOGF(LogEditorScripting, Error, "ReplaceSelectedActors: Asset path not found: %ls. %ls", *InAssetPath, *OutFailureReason)
227   Завершает вызов без значения
230 Если (UClass* AssetClass = AssetData.GetClass())
232   Объявляет — UActorFactory* Factory = nullptr;
234   Если (AssetClass->IsChildOf(UBlueprint::StaticClass()))
236     Записывает в Factory значение GEditor->FindActorFactoryByClass(UActorFactoryBlueprint::StaticClass())
238   Иначе
240     Объявляет — const TArray<UActorFactory*>& ActorFactories = GEditor->ActorFactories;
241     Цикл — for (int32 FactoryIdx = 0; FactoryIdx < ActorFactories.Num(); FactoryIdx++)
243       Объявляет — UActorFactory* ActorFactory = ActorFactories[FactoryIdx];
246       Объявляет — FText ErrorMessage;
247       Если (ActorFactory->CanCreateActorFrom(AssetData, ErrorMessage))
249         Записывает в Factory значение ActorFactory
250         Выходит из ближайшего цикла или switch — break;
255   Если (Factory)
257     Вызывает UEditorActorSubsystem::ReplaceSelectedActors(Factory, AssetData)
```

<a id="sym-169289"></a>

## UEditorLevelLibrary::SpawnActorFromObject

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 262 · function

```
AActor * UEditorLevelLibrary::SpawnActorFromObject(UObject * ObjToUse,FVector Location,FRotator Rotation,bool bTransient)
```

AST · строки 262–267

```
264 Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>();
266 Возвращает EditorActorSubsystem ? EditorActorSubsystem->SpawnActorFromObject(ObjToUse, Location, Rotation, bTransient) : nullptr
```

<a id="sym-169290"></a>

## UEditorLevelLibrary::SpawnActorFromClass

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 269 · function

```
AActor * UEditorLevelLibrary::SpawnActorFromClass(TSubclassOf<class AActor> ActorClass,FVector Location,FRotator Rotation,bool bTransient)
```

AST · строки 269–274

```
271 Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>();
273 Возвращает EditorActorSubsystem ? EditorActorSubsystem->SpawnActorFromClass(ActorClass, Location, Rotation, bTransient) : nullptr
```

<a id="sym-169291"></a>

## UEditorLevelLibrary::DestroyActor

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 277 · function

```
bool UEditorLevelLibrary::DestroyActor(class AActor * ToDestroyActor)
```

AST · строки 277–282

```
279 Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>();
281 Возвращает EditorActorSubsystem ? EditorActorSubsystem->DestroyActor(ToDestroyActor) : false
```

<a id="sym-169292"></a>

## UEditorLevelLibrary::GetEditorWorld

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 284 · function

```
UWorld * UEditorLevelLibrary::GetEditorWorld()
```

AST · строки 284–290

```
286 Объявляет — UUnrealEditorSubsystem* UnrealEditorSubsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>();
288 Возвращает UnrealEditorSubsystem ? UnrealEditorSubsystem->GetEditorWorld() : nullptr
```

<a id="sym-169293"></a>

## UEditorLevelLibrary::GetGameWorld

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 292 · function

```
UWorld * UEditorLevelLibrary::GetGameWorld()
```

AST · строки 292–297

```
294 Объявляет — UUnrealEditorSubsystem* UnrealEditorSubsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>();
296 Возвращает UnrealEditorSubsystem ? UnrealEditorSubsystem->GetGameWorld() : nullptr
```

<a id="sym-169294"></a>

## UEditorLevelLibrary::GetPIEWorlds

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 299 · function

```
TArray<UWorld * > UEditorLevelLibrary::GetPIEWorlds(bool bIncludeDedicatedServer)
```

AST · строки 299–320

```
301 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
303 Объявляет — TArray<UWorld*> PIEWorlds;
305 Если (GEditor)
307   Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
309     Если (WorldContext.WorldType == EWorldType::PIE)
311       Если (bIncludeDedicatedServer || !WorldContext.RunAsDedicated)
313         Вызывает PIEWorlds.Add(WorldContext.World())
319 Возвращает PIEWorlds
```

<a id="sym-169295"></a>

## UEditorLevelLibrary::NewLevel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 322 · function

```
bool UEditorLevelLibrary::NewLevel(const FString & AssetPath)
```

AST · строки 322–327

```
324 Объявляет — ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>();
326 Возвращает LevelEditorSubsystem ? LevelEditorSubsystem->NewLevel(AssetPath) : false
```

<a id="sym-169296"></a>

## UEditorLevelLibrary::NewLevelFromTemplate

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 329 · function

```
bool UEditorLevelLibrary::NewLevelFromTemplate(const FString & AssetPath,const FString & TemplateAssetPath)
```

AST · строки 329–334

```
331 Объявляет — ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>();
333 Возвращает LevelEditorSubsystem ? LevelEditorSubsystem->NewLevelFromTemplate(AssetPath, TemplateAssetPath) : false
```

<a id="sym-169297"></a>

## UEditorLevelLibrary::LoadLevel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 336 · function

```
bool UEditorLevelLibrary::LoadLevel(const FString & AssetPath)
```

AST · строки 336–342

```
338 Объявляет — ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>();
340 Возвращает LevelEditorSubsystem ? LevelEditorSubsystem->LoadLevel(AssetPath) : false
```

<a id="sym-169298"></a>

## UEditorLevelLibrary::SaveCurrentLevel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 344 · function

```
bool UEditorLevelLibrary::SaveCurrentLevel()
```

AST · строки 344–349

```
346 Объявляет — ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>();
348 Возвращает LevelEditorSubsystem ? LevelEditorSubsystem->SaveCurrentLevel() : false
```

<a id="sym-169299"></a>

## UEditorLevelLibrary::SaveAllDirtyLevels

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 351 · function

```
bool UEditorLevelLibrary::SaveAllDirtyLevels()
```

AST · строки 351–356

```
353 Объявляет — ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>();
355 Возвращает LevelEditorSubsystem ? LevelEditorSubsystem->SaveAllDirtyLevels() : false
```

<a id="sym-169300"></a>

## UEditorLevelLibrary::SetCurrentLevelByName

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 358 · function

```
bool UEditorLevelLibrary::SetCurrentLevelByName(FName LevelName)
```

AST · строки 358–363

```
360 Объявляет — ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>();
362 Возвращает LevelEditorSubsystem ? LevelEditorSubsystem->SetCurrentLevelByName(LevelName) : false
```

<a id="sym-169301"></a>

## UEditorLevelLibrary::ReplaceMeshComponentsMaterials

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 365 · function

```
void UEditorLevelLibrary::ReplaceMeshComponentsMaterials(const TArray<UMeshComponent * > & MeshComponents,UMaterialInterface * MaterialToBeReplaced,UMaterialInterface * NewMaterial)
```

AST · строки 365–373

```
367 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
369 Если (StaticMeshEditorSubsystem)
371   Вызывает StaticMeshEditorSubsystem->ReplaceMeshComponentsMaterials(MeshComponents, MaterialToBeReplaced, NewMaterial)
```

<a id="sym-169302"></a>

## UEditorLevelLibrary::ReplaceMeshComponentsMaterialsOnActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 375 · function

```
void UEditorLevelLibrary::ReplaceMeshComponentsMaterialsOnActors(const TArray<AActor * > & Actors,UMaterialInterface * MaterialToBeReplaced,UMaterialInterface * NewMaterial)
```

AST · строки 375–383

```
377 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
379 Если (StaticMeshEditorSubsystem)
381   Вызывает StaticMeshEditorSubsystem->ReplaceMeshComponentsMaterialsOnActors(Actors, MaterialToBeReplaced, NewMaterial)
```

<a id="sym-169303"></a>

## UEditorLevelLibrary::ReplaceMeshComponentsMeshes

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 385 · function

```
void UEditorLevelLibrary::ReplaceMeshComponentsMeshes(const TArray<UStaticMeshComponent * > & MeshComponents,UStaticMesh * MeshToBeReplaced,UStaticMesh * NewMesh)
```

AST · строки 385–393

```
387 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
389 Если (StaticMeshEditorSubsystem)
391   Вызывает StaticMeshEditorSubsystem->ReplaceMeshComponentsMeshes(MeshComponents, MeshToBeReplaced, NewMesh)
```

<a id="sym-169304"></a>

## UEditorLevelLibrary::ReplaceMeshComponentsMeshesOnActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 395 · function

```
void UEditorLevelLibrary::ReplaceMeshComponentsMeshesOnActors(const TArray<AActor * > & Actors,UStaticMesh * MeshToBeReplaced,UStaticMesh * NewMesh)
```

AST · строки 395–403

```
397 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
399 Если (StaticMeshEditorSubsystem)
401   Вызывает StaticMeshEditorSubsystem->ReplaceMeshComponentsMeshesOnActors(Actors, MeshToBeReplaced, NewMesh)
```

<a id="sym-169305"></a>

## UEditorLevelLibrary::ConvertActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 405 · function

```
TArray<class AActor * > UEditorLevelLibrary::ConvertActors(const TArray<class AActor * > & Actors,TSubclassOf<class AActor> ActorClass,const FString & StaticMeshPackagePath)
```

AST · строки 405–411

```
407 Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>();
409 Возвращает EditorActorSubsystem ? EditorActorSubsystem->ConvertActors(Actors, ActorClass, StaticMeshPackagePath) : TArray<class AActor*>()
```

<a id="sym-169306"></a>

## UEditorLevelLibrary::JoinStaticMeshActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 413 · function

```
AActor * UEditorLevelLibrary::JoinStaticMeshActors(const TArray<AStaticMeshActor * > & ActorsToMerge,const FEditorScriptingJoinStaticMeshActorsOptions_Deprecated & JoinOptions)
```

AST · строки 413–418

```
415 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
417 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->JoinStaticMeshActors(ActorsToMerge, InternalEditorLevelLibrary::ConvertJoinStaticMeshActorsOptions(JoinOptions)) : nullptr
```

<a id="sym-169307"></a>

## UEditorLevelLibrary::MergeStaticMeshActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 420 · function

```
bool UEditorLevelLibrary::MergeStaticMeshActors(const TArray<AStaticMeshActor * > & ActorsToMerge,const FEditorScriptingMergeStaticMeshActorsOptions_Deprecated & MergeOptions,AStaticMeshActor * & OutMergedActor)
```

AST · строки 420–426

```
422 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
424 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->MergeStaticMeshActors(ActorsToMerge, InternalEditorLevelLibrary::ConvertMergeStaticMeshActorsOptions(MergeOptions), OutMergedActor) : false
```

<a id="sym-169308"></a>

## UEditorLevelLibrary::CreateProxyMeshActor

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 428 · function

```
bool UEditorLevelLibrary::CreateProxyMeshActor(const TArray<class AStaticMeshActor * > & ActorsToMerge,const FEditorScriptingCreateProxyMeshActorOptions_Deprecated & MergeOptions,class AStaticMeshActor * & OutMergedActor)
```

AST · строки 428–433

```
430 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
432 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->CreateProxyMeshActor(ActorsToMerge, InternalEditorLevelLibrary::ConvertCreateProxyStaticMeshActorsOptions(MergeOptions), OutMergedActor) : false
```

<a id="sym-169309"></a>

## UEditorLevelLibrary::JoinStaticMeshActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 439 · function

```
AActor * UEditorLevelLibrary::JoinStaticMeshActors(const TArray<AStaticMeshActor * > & ActorsToMerge,const FJoinStaticMeshActorsOptions & JoinOptions)
```

AST · строки 439–444

```
441 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
443 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->JoinStaticMeshActors(ActorsToMerge, JoinOptions) : nullptr
```

<a id="sym-169310"></a>

## UEditorLevelLibrary::MergeStaticMeshActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 446 · function

```
bool UEditorLevelLibrary::MergeStaticMeshActors(const TArray<AStaticMeshActor * > & ActorsToMerge,const FMergeStaticMeshActorsOptions & MergeOptions,AStaticMeshActor * & OutMergedActor)
```

AST · строки 446–452

```
448 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
450 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->MergeStaticMeshActors(ActorsToMerge, MergeOptions, OutMergedActor) : false
```

<a id="sym-169311"></a>

## UEditorLevelLibrary::CreateProxyMeshActor

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorLevelLibrary.cpp, строка 454 · function

```
bool UEditorLevelLibrary::CreateProxyMeshActor(const TArray<class AStaticMeshActor * > & ActorsToMerge,const FCreateProxyMeshActorOptions & MergeOptions,class AStaticMeshActor * & OutMergedActor)
```

AST · строки 454–459

```
456 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
458 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->CreateProxyMeshActor(ActorsToMerge, MergeOptions, OutMergedActor) : false
```

<a id="sym-169312"></a>

## FEditorScriptingUtilitiesModule::StartupModule

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtilitiesModule.cpp, строка 11 · function

```
void FEditorScriptingUtilitiesModule::StartupModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-169313"></a>

## FEditorScriptingUtilitiesModule::ShutdownModule

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtilitiesModule.cpp, строка 15 · function

```
void FEditorScriptingUtilitiesModule::ShutdownModule()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-169314"></a>

## DEFINE_LOG_CATEGORY

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogEditorScripting)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-169315"></a>

## EditorScriptingUtils::IsInEditorAndNotPlaying

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.cpp, строка 21 · function

```
bool EditorScriptingUtils::IsInEditorAndNotPlaying()
```

AST · строки 21–39

```
23 Если (!IsInGameThread())
25   Вызывает UE_LOGF(LogEditorScripting, Error, "You are not on the main thread.")
26   Возвращает false
28 Если (!GIsEditor)
30   Вызывает UE_LOGF(LogEditorScripting, Error, "You are not in the Editor.")
31   Возвращает false
33 Если (GEditor->PlayWorld || GIsPlayInEditorWorld)
35   Вызывает UE_LOGF(LogEditorScripting, Error, "The Editor is currently in a play mode.")
36   Возвращает false
38 Возвращает true
```

<a id="sym-169316"></a>

## EditorScriptingUtils::IsPackageFlagsSupportedForAssetLibrary

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.cpp, строка 41 · function

```
bool EditorScriptingUtils::IsPackageFlagsSupportedForAssetLibrary(uint32 PackageFlags)
```

AST · строки 41–44

```
43 Возвращает (PackageFlags & (PKG_ContainsMap | PKG_PlayInEditor | PKG_ContainsMapData)) == 0
```

<a id="sym-169317"></a>

## EditorScriptingUtils::IsAValidPath

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.cpp, строка 47 · function

```
bool EditorScriptingUtils::IsAValidPath(const FString & Path,const TCHAR * InvalidChar,FString & OutFailureReason)
```

AST · строки 47–68

```
51 Объявляет — const int32 StrLen = FCString::Strlen(InvalidChar);
52 Цикл — for (int32 Index = 0; Index < StrLen; ++Index)
54   Объявляет — int32 FoundIndex = 0;
55   Если (Path.FindChar(InvalidChar[Index], FoundIndex))
57     Записывает в OutFailureReason значение FString::Printf(TEXT("Can't convert the path %s because it contains invalid characters."), *Path)
58     Возвращает false
62 Если (Path.Len() > FPlatformMisc::GetMaxPathLength())
64   Записывает в OutFailureReason значение FString::Printf(TEXT("Can't convert the path because it is too long (%d characters). This may interfere with cooking for consoles. Unreal filenames should be no longer than %d characters. Full path value: %s"), Path.Len(), FPlatformMisc::GetMaxPathLength(), *Path)
65   Возвращает false
67 Возвращает true
```

<a id="sym-169318"></a>

## EditorScriptingUtils::IsAValidPathForCreateNewAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.cpp, строка 70 · function

```
bool EditorScriptingUtils::IsAValidPathForCreateNewAsset(const FString & ObjectPath,FString & OutFailureReason)
```

AST с фрагментами · строки 70–105

```
72 Объявляет — const FString ObjectName = FPackageName::ObjectPathToPathWithinPackage(ObjectPath);
75 Объявляет — FText FailureReason;
76 Если (!FFileHelper::IsFilenameValidForSaving(ObjectName, FailureReason))
78   Записывает в OutFailureReason значение FailureReason.ToString()
79   Возвращает false
83 Если (!FName::IsValidXName(ObjectName, INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS, &FailureReason))
85   Записывает в OutFailureReason значение FailureReason.ToString()
86   Возвращает false
90 Если (ObjectPath.Len() >= NAME_SIZE)
92   Записывает в OutFailureReason значение TEXT("This asset name is too long (") + FString::FromInt(ObjectPath.Len()) + TEXT(" characters), the maximum is ") + FString::FromInt(NAME_SIZE) + TEXT(". Please choose a shorter name.")
93   Возвращает false
96 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
97 Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(ObjectPath));
98 Если (AssetData.IsValid())
100   Записывает в OutFailureReason значение TEXT("An asset already exists at this location.")
101   Возвращает false
104 Возвращает true
```

<a id="sym-169319"></a>

## EditorScriptingUtils::RemoveFullName

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.cpp, строка 108 · function

```
FString EditorScriptingUtils::RemoveFullName(const FString & AnyAssetPath,FString & OutFailureReason)
```

AST · строки 108–149

```
110 Объявляет — FString Result = AnyAssetPath.TrimStartAndEnd();
111 Объявляет — int32 NumberOfSpace = Algo::Count(AnyAssetPath, TEXT(' '));
113 Если (NumberOfSpace == 0)
115   Возвращает MoveTemp(Result)
117 Иначе
117   Если (NumberOfSpace > 1)
119     Записывает в OutFailureReason значение FString::Printf(TEXT("Can't convert path '%s' because there are too many spaces."), *AnyAssetPath)
120     Возвращает FString()
122   Иначе
124     Объявляет — int32 FoundIndex = 0;
125     Вызывает AnyAssetPath.FindChar(TEXT(' '), FoundIndex)
126     Вызывает check(FoundIndex > INDEX_NONE && FoundIndex < AnyAssetPath.Len())
129     Объявляет — FString ClassName = AnyAssetPath.Left(FoundIndex);
132     Вызывает ClassName.ReplaceInline(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive)
135     Объявляет — const int32 StrLen = FCString::Strlen(INVALID_OBJECTNAME_CHARACTERS);
136     Цикл — for (int32 Index = 0; Index < StrLen; ++Index)
138       Объявляет — int32 InvalidFoundIndex = 0;
139       Если (ClassName.FindChar(INVALID_OBJECTNAME_CHARACTERS[Index], InvalidFoundIndex))
141         Записывает в OutFailureReason значение FString::Printf(TEXT("Can't convert the path %s because it contains invalid characters (probably spaces)."), *AnyAssetPath)
142         Возвращает FString()
147     Возвращает AnyAssetPath.Mid(FoundIndex + 1)
```

<a id="sym-169320"></a>

## EditorScriptingUtils::ConvertAnyPathToObjectPath

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.cpp, строка 151 · function

```
FString EditorScriptingUtils::ConvertAnyPathToObjectPath(const FString & AnyAssetPath,FString & OutFailureReason)
```

AST · строки 151–229

```
154 Объявляет — FString TextPath = FPackageName::ExportTextPathToObjectPath(AnyAssetPath);
157 Записывает в TextPath значение EditorScriptingUtils::RemoveFullName(TextPath, OutFailureReason)
158 Если (TextPath.IsEmpty())
160   Возвращает FString()
164 Вызывает TextPath.ReplaceInline(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive)
165 Вызывает FPaths::RemoveDuplicateSlashes(TextPath)
168 Объявляет — FString SubObjectPath;
169 Если (int32 SubObjectDelimiterIdx = INDEX_NONE; TextPath.FindChar(SUBOBJECT_DELIMITER_CHAR, SubObjectDelimiterIdx))
172   Записывает в SubObjectPath значение TextPath.Mid(SubObjectDelimiterIdx + 1)
173   Вызывает TextPath.LeftInline(SubObjectDelimiterIdx)
177 Объявляет — FString ObjectName;
178 Если (int32 ObjectDelimiterIdx = INDEX_NONE; TextPath.FindChar(TEXT('.'), ObjectDelimiterIdx))
181   Записывает в ObjectName значение TextPath.Mid(ObjectDelimiterIdx + 1)
182   Вызывает TextPath.LeftInline(ObjectDelimiterIdx)
184 Иначе
187   Записывает в ObjectName значение FPackageName::GetShortName(TextPath)
189 Если (ObjectName.IsEmpty())
191   Записывает в OutFailureReason значение FString::Printf(TEXT("Can't convert the path '%s' because it doesn't contain an asset name."), *AnyAssetPath)
192   Возвращает FString()
194 Если (!EditorScriptingUtils::IsAValidPath(ObjectName, INVALID_OBJECTNAME_CHARACTERS, OutFailureReason))
196   Возвращает FString()
200 Если (!EditorScriptingUtils::IsAValidPath(TextPath, INVALID_LONGPACKAGE_CHARACTERS, OutFailureReason))
202   Возвращает FString()
206 Если (FPackageName::IsScriptPackage(TextPath))
208   Записывает в OutFailureReason значение FString::Printf(TEXT("Can't convert the path '%s' because it start with /Script/"), *AnyAssetPath)
209   Возвращает FString()
211 Если (FPackageName::IsMemoryPackage(TextPath))
213   Записывает в OutFailureReason значение FString::Printf(TEXT("Can't convert the path '%s' because it start with /Memory/"), *AnyAssetPath)
214   Возвращает FString()
218 Если (!FPackageName::IsValidPath(TextPath))
220   Записывает в OutFailureReason значение FString::Printf(TEXT("Can't convert the path '%s' because it does not map to a root."), *AnyAssetPath)
221   Возвращает FString()
225 Обновляет TextPath операцией += с TEXT(".")
226 Обновляет TextPath операцией += с ObjectName
228 Возвращает TextPath
```

<a id="sym-169321"></a>

## EditorScriptingUtils::ConvertAnyPathToLongPackagePath

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.cpp, строка 231 · function

```
FString EditorScriptingUtils::ConvertAnyPathToLongPackagePath(const FString & AnyPath,FString & OutFailureReason)
```

AST · строки 231–280

```
234 Объявляет — FString TextPath = FPackageName::ExportTextPathToObjectPath(AnyPath);
237 Записывает в TextPath значение EditorScriptingUtils::RemoveFullName(TextPath, OutFailureReason)
238 Если (TextPath.IsEmpty())
240   Возвращает FString()
244 Вызывает TextPath.ReplaceInline(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive)
245 Вызывает FPaths::RemoveDuplicateSlashes(TextPath)
248 Если (int32 ObjectDelimiterIdx = INDEX_NONE; TextPath.FindChar(TEXT('.'), ObjectDelimiterIdx))
251   Вызывает TextPath.LeftInline(ObjectDelimiterIdx)
255 Если (!EditorScriptingUtils::IsAValidPath(TextPath, INVALID_LONGPACKAGE_CHARACTERS, OutFailureReason))
257   Возвращает FString()
261 Если (FPackageName::IsScriptPackage(TextPath))
263   Записывает в OutFailureReason значение FString::Printf(TEXT("Can't convert the path '%s' because it start with /Script/"), *AnyPath)
264   Возвращает FString()
266 Если (FPackageName::IsMemoryPackage(TextPath))
268   Записывает в OutFailureReason значение FString::Printf(TEXT("Can't convert the path '%s' because it start with /Memory/"), *AnyPath)
269   Возвращает FString()
273 Если (!FPackageName::IsValidPath(TextPath))
275   Записывает в OutFailureReason значение FString::Printf(TEXT("Can't convert the path '%s' because it does not map to a root."), *AnyPath)
276   Возвращает FString()
279 Возвращает TextPath
```

<a id="sym-169322"></a>

## EditorScriptingUtils::FindAssetDataFromAnyPath

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.cpp, строка 282 · function

```
FAssetData EditorScriptingUtils::FindAssetDataFromAnyPath(const FString & AnyAssetPath,FString & OutFailureReason)
```

AST · строки 282–299

```
284 Объявляет — FString ObjectPath = ConvertAnyPathToObjectPath(AnyAssetPath, OutFailureReason);
285 Если (ObjectPath.IsEmpty())
287   Возвращает FAssetData()
290 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
291 Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(ObjectPath));
292 Если (!AssetData.IsValid())
294   Записывает в OutFailureReason значение FString::Printf(TEXT("The AssetData '%s' could not be found in the Content Browser."), *ObjectPath)
295   Возвращает FAssetData()
298 Возвращает AssetData
```

<a id="sym-169323"></a>

## EditorScriptingUtils::IsAContentBrowserAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.cpp, строка 301 · function

```
bool EditorScriptingUtils::IsAContentBrowserAsset(UObject * Object,FString & OutFailureReason)
```

AST · строки 301–339

```
303 Если (!IsValid(Object))
305   Записывает в OutFailureReason значение TEXT("The Asset is not valid.")
306   Возвращает false
309 Если (!ObjectTools::IsObjectBrowsable(Object))
311   Записывает в OutFailureReason значение FString::Printf(TEXT("The object %s is not an asset."), *Object->GetName())
312   Возвращает false
315 Объявляет — UPackage* NewPackage = Object->GetOutermost();
317 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
318 Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(NewPackage->GetName()));
319 Если (!AssetData.IsValid())
321   Записывает в OutFailureReason значение FString::Printf(TEXT("The AssetData '%s' could not be found in the Content Browser."), *NewPackage->GetName())
322   Возвращает false
325 Если (FEditorFileUtils::IsMapPackageAsset(AssetData.GetObjectPathString()))
327   Записывает в OutFailureReason значение FString::Printf(TEXT("The AssetData '%s' is not accessible because it is of type Map/Level."), *AssetData.GetObjectPathString())
328   Возвращает false
332 Если (!IsPackageFlagsSupportedForAssetLibrary(AssetData.PackageFlags))
334   Записывает в OutFailureReason значение FString::Printf(TEXT("The AssetData '%s' is not accessible because it is of type Map/Level."), *NewPackage->GetName())
335   Возвращает false
338 Возвращает true
```

<a id="sym-169324"></a>

## EditorScriptingUtils::GetAssetsInPath

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.cpp, строка 341 · function

```
bool EditorScriptingUtils::GetAssetsInPath(const FString & LongPackagePath,bool bRecursive,TArray<FAssetData> & OutAssetDatas,TArray<FAssetData> & OutMapAssetDatas,FString & OutFailureReason)
```

AST · строки 341–366

```
343 Вызывает OutAssetDatas.Reset()
344 Вызывает OutMapAssetDatas.Reset()
347 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
348 Если (!AssetRegistryModule.Get().GetAssetsByPath(*LongPackagePath, OutAssetDatas, bRecursive))
350   Записывает в OutFailureReason значение TEXT("The internal search input were not valid.")
351   Возвращает false
355 Цикл — for (int32 Index = OutAssetDatas.Num() - 1; Index >= 0; --Index)
357   Если (FEditorFileUtils::IsMapPackageAsset(OutAssetDatas[Index].GetObjectPathString()) || !IsPackageFlagsSupportedForAssetLibrary(OutAssetDatas[Index].PackageFlags))
360     Вызывает OutMapAssetDatas.Add(OutAssetDatas[Index])
361     Вызывает OutAssetDatas.RemoveAtSwap(Index)
365 Возвращает true
```

<a id="sym-169325"></a>

## EditorScriptingUtils::GetAssetsInPath

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.cpp, строка 368 · function

```
bool EditorScriptingUtils::GetAssetsInPath(const FString & LongPackagePath,bool bRecursive,TArray<UObject * > & OutAssets,TArray<FAssetData> & OutCouldNotLoadAssetData,TArray<FString> & OutFailureReasons)
```

AST · строки 368–398

```
370 Вызывает OutAssets.Reset()
371 Вызывает OutCouldNotLoadAssetData.Reset()
372 Вызывает OutFailureReasons.Reset()
374 Объявляет — TArray<FAssetData> AssetDatas;
375 Объявляет — FString FailureReason;
376 Если (!GetAssetsInPath(LongPackagePath, bRecursive, AssetDatas, OutCouldNotLoadAssetData, FailureReason))
378   Вызывает OutFailureReasons.Add(MoveTemp(FailureReason))
379   Возвращает false
382 Перебор — for (const FAssetData& AssetData : AssetDatas)
384   Объявляет — FString LoadFailureReason;
385   Объявляет — UObject* LoadedObject = LoadAsset(AssetData, false, LoadFailureReason);
386   Если (LoadedObject)
388     Вызывает OutAssets.Add(LoadedObject)
390   Иначе
392     Вызывает OutFailureReasons.Add(MoveTemp(LoadFailureReason))
393     Вызывает OutCouldNotLoadAssetData.Add(AssetData)
397 Возвращает true
```

<a id="sym-169326"></a>

## EditorScriptingUtils::LoadAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.cpp, строка 400 · function

```
UObject * EditorScriptingUtils::LoadAsset(const FAssetData & AssetData,bool bAllowMapAsset,FString & OutFailureReason)
```

AST · строки 400–428

```
402 Если (!AssetData.IsValid())
404   Возвращает nullptr
407 Если (!bAllowMapAsset)
409   Если (FEditorFileUtils::IsMapPackageAsset(AssetData.GetObjectPathString()) || !IsPackageFlagsSupportedForAssetLibrary(AssetData.PackageFlags))
412     Записывает в OutFailureReason значение FString::Printf(TEXT("The AssetData '%s' is not accessible because it is of type Map/Level."), *AssetData.GetObjectPathString())
413     Возвращает nullptr
417 Объявляет — UObject* FoundObject = AssetData.GetAsset();
418 Если (!IsValid(FoundObject))
420   Записывает в OutFailureReason значение FString::Printf(TEXT("The asset '%s' exists but was not able to be loaded."), *AssetData.GetObjectPathString())
422 Иначе
422   Если (!FoundObject->IsAsset())
424     Записывает в OutFailureReason значение FString::Printf(TEXT("'%s' is not a valid asset."), *AssetData.GetObjectPathString())
425     Записывает в FoundObject значение nullptr
427 Возвращает FoundObject
```

<a id="sym-169327"></a>

## EditorScriptingUtils::DeleteEmptyDirectoryFromDisk

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.cpp, строка 431 · function

```
bool EditorScriptingUtils::DeleteEmptyDirectoryFromDisk(const FString & LongPackagePath)
```

AST · строки 431–468

```
433 Операция — struct FEmptyFolderVisitor : public IPlatformFile::FDirectoryVisitor { bool bIsEmpty; FEmptyFolderVisitor() : bIsEmpty(true) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { if (!bIsDirectory) { bIsEmpty = false; return false; // abort searching } return true; // continue searching } }
454 Объявляет — FString PathToDeleteOnDisk;
455 Если (FPackageName::TryConvertLongPackageNameToFilename(LongPackagePath, PathToDeleteOnDisk))
458   Объявляет — FEmptyFolderVisitor EmptyFolderVisitor;
459   Вызывает IFileManager::Get().IterateDirectoryRecursively(*PathToDeleteOnDisk, EmptyFolderVisitor)
461   Если (EmptyFolderVisitor.bIsEmpty)
463     Возвращает IFileManager::Get().DeleteDirectory(*PathToDeleteOnDisk, false, true)
467 Возвращает false
```

<a id="sym-169328"></a>

## EditorScriptingUtils::DeleteEmptyDirectoryFromDisk::FEmptyFolderVisitor::FEmptyFolderVisitor

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.cpp, строка 437 · function

```
EditorScriptingUtils::DeleteEmptyDirectoryFromDisk::FEmptyFolderVisitor::FEmptyFolderVisitor()
```

AST · строки 437–440

```
438 Инициализирует — : bIsEmpty(true)
439 Пустое тело функции.
```

<a id="sym-169329"></a>

## EditorScriptingUtils::DeleteEmptyDirectoryFromDisk::FEmptyFolderVisitor::Visit

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.cpp, строка 442 · function

```
bool EditorScriptingUtils::DeleteEmptyDirectoryFromDisk::FEmptyFolderVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 442–451

```
444 Если (!bIsDirectory)
446   Записывает в bIsEmpty значение false
447   Возвращает false
450 Возвращает true
```

<a id="sym-169330"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEditorScripting,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-169331"></a>

## EditorScriptingUtils::IsInEditorAndNotPlaying

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.h, строка 16 · prototype

```
bool EditorScriptingUtils::IsInEditorAndNotPlaying()
```

[Разбор связанной реализации](symbols-0170.md#sym-169315)

Комментарий исходника

```
Check if the editor is in a valid state to run a command.
```

<a id="sym-169332"></a>

## EditorScriptingUtils::IsPackageFlagsSupportedForAssetLibrary

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.h, строка 21 · prototype

```
bool EditorScriptingUtils::IsPackageFlagsSupportedForAssetLibrary(uint32 PackageFlags)
```

[Разбор связанной реализации](symbols-0170.md#sym-169316)

Комментарий исходника

```
Have any flag that are not supported for Editor Utilities (PIE, Map, MapData).
```

<a id="sym-169333"></a>

## EditorScriptingUtils::IsAContentBrowserAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.h, строка 26 · prototype

```
bool EditorScriptingUtils::IsAContentBrowserAsset(UObject * Object,FString & OutFailureReason)
```

[Разбор связанной реализации](symbols-0170.md#sym-169323)

Комментарий исходника

```
Check if the object has an asset and has a package in the ContentBrowser
```

<a id="sym-169334"></a>

## EditorScriptingUtils::IsAValidPath

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.h, строка 31 · prototype

```
bool EditorScriptingUtils::IsAValidPath(const FString & Path,const TCHAR * InvalidChar,FString & OutFailureReason)
```

[Разбор связанной реализации](symbols-0170.md#sym-169317)

Комментарий исходника

```
Check if the Path is a valid ContentBrowser Path
```

<a id="sym-169335"></a>

## EditorScriptingUtils::IsAValidPathForCreateNewAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.h, строка 36 · prototype

```
bool EditorScriptingUtils::IsAValidPathForCreateNewAsset(const FString & ObjectPath,FString & OutFailureReason)
```

[Разбор связанной реализации](symbols-0170.md#sym-169318)

Комментарий исходника

```
Check if the AssetPath can be used to create a new asset
```

<a id="sym-169336"></a>

## EditorScriptingUtils::ConvertAnyPathToObjectPath

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.h, строка 43 · prototype

```
FString EditorScriptingUtils::ConvertAnyPathToObjectPath(const FString & AssetPath,FString & OutFailureReason)
```

[Разбор связанной реализации](symbols-0170.md#sym-169320)

Комментарий исходника

```
From "AssetClass'/Game/Folder/Package.Asset'", "AssetClass /Game/Folder/Package.Asset", "/Game/Folder/Package.Asset", "/Game/Folder/MyAsset" "/Game/Folder/Package.Asset:InnerAsset.2ndInnerAsset"
and convert to "/Game/Folder/Package.Asset"
@note: Object name is inferred from package name when missing
```

<a id="sym-169337"></a>

## EditorScriptingUtils::ConvertAnyPathToLongPackagePath

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.h, строка 49 · prototype

```
FString EditorScriptingUtils::ConvertAnyPathToLongPackagePath(const FString & Path,FString & OutFailureReason)
```

[Разбор связанной реализации](symbols-0170.md#sym-169321)

Комментарий исходника

```
From "AssetClass'/Game/Folder/MyAsset.MyAsset', "AssetClass /Game/Folder/MyAsset.MyAsset, "/Game/Folder/MyAsset.MyAsset", "/Game/Folder/", "/Game/Folder" "/Game/Folder/MyAsset.MyAsset:InnerAsset.2ndInnerAsset"
and convert to "/Game/Folder"
```

<a id="sym-169338"></a>

## EditorScriptingUtils::FindAssetDataFromAnyPath

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.h, строка 55 · prototype

```
FAssetData EditorScriptingUtils::FindAssetDataFromAnyPath(const FString & AssetPath,FString & OutFailureReason)
```

[Разбор связанной реализации](symbols-0170.md#sym-169322)

Комментарий исходника

```
From "AssetClass'/Game/Folder/MyAsset.MyAsset', "/Game/Folder/MyAsset.MyAsset", "/Game/Folder/", "/Game/Folder" "/Game/Folder/MyAsset.MyAsset:InnerAsset.2ndInnerAsset"
and find the AssetData
```

<a id="sym-169339"></a>

## EditorScriptingUtils::GetAssetsInPath

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.h, строка 61 · prototype

```
bool EditorScriptingUtils::GetAssetsInPath(const FString & LongPackagePath,bool bRecursive,TArray<FAssetData> & OutAssetDatas,TArray<FAssetData> & OutMapAssetDatas,FString & OutFailureReason)
```

[Разбор связанной реализации](symbols-0170.md#sym-169324)

Комментарий исходника

```
Get the list of all the assets in a folder
Valid inputs: "/Game/MyFolder/", "/Game/MyFolder", "/Game/", "/Game"
```

<a id="sym-169340"></a>

## EditorScriptingUtils::GetAssetsInPath

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.h, строка 67 · prototype

```
bool EditorScriptingUtils::GetAssetsInPath(const FString & LongPackagePath,bool bRecursive,TArray<UObject * > & OutAssets,TArray<FAssetData> & OutCouldNotLoadAssetData,TArray<FString> & OutFailureReasons)
```

[Разбор связанной реализации](symbols-0170.md#sym-169325)

Комментарий исходника

```
Get the list of all the assets in a folder
Valid inputs: "/Game/MyFolder/", "/Game/MyFolder", "/Game/", "/Game"
```

<a id="sym-169341"></a>

## EditorScriptingUtils::LoadAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.h, строка 73 · prototype

```
UObject * EditorScriptingUtils::LoadAsset(const FAssetData & AssetData,bool bAllowMapAsset,FString & OutFailureReason)
```

[Разбор связанной реализации](symbols-0170.md#sym-169326)

Комментарий исходника

```
Load the asset from a FAssetData. Will return the blueprint class if it's a blueprint object. Need to be a valid asset from the ContentBrowser
Normally we don't want to load Map assets because they can have side effect with file operations.
```

<a id="sym-169342"></a>

## EditorScriptingUtils::DeleteEmptyDirectoryFromDisk

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorScriptingUtils.h, строка 78 · prototype

```
bool EditorScriptingUtils::DeleteEmptyDirectoryFromDisk(const FString & LongPackagePath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169327)

Комментарий исходника

```
Delete the directory on the disk only if it's empty
```

<a id="sym-169343"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::RegenerateLOD

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorSkeletalMeshLibrary.cpp, строка 15 · function

```
bool UDEPRECATED_EditorSkeletalMeshLibrary::RegenerateLOD(USkeletalMesh * SkeletalMesh,int32 NewLODCount,bool bRegenerateEvenIfImported,bool bGenerateBaseLOD)
```

AST · строки 15–20

```
17 Объявляет — USkeletalMeshEditorSubsystem* SkeletalMeshEditorSubsystem = GEditor->GetEditorSubsystem<USkeletalMeshEditorSubsystem>();
19 Возвращает FLODUtilities::RegenerateLOD(SkeletalMesh, GetTargetPlatformManagerRef().GetRunningTargetPlatform(), NewLODCount, bRegenerateEvenIfImported, bGenerateBaseLOD)
```

<a id="sym-169344"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::GetNumVerts

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorSkeletalMeshLibrary.cpp, строка 22 · function

```
int32 UDEPRECATED_EditorSkeletalMeshLibrary::GetNumVerts(USkeletalMesh * SkeletalMesh,int32 LODIndex)
```

AST · строки 22–27

```
24 Объявляет — USkeletalMeshEditorSubsystem* SkeletalMeshEditorSubsystem = GEditor->GetEditorSubsystem<USkeletalMeshEditorSubsystem>();
26 Возвращает SkeletalMeshEditorSubsystem ? SkeletalMeshEditorSubsystem->GetNumVerts(SkeletalMesh, LODIndex) : 0
```

<a id="sym-169345"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::RenameSocket

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorSkeletalMeshLibrary.cpp, строка 29 · function

```
bool UDEPRECATED_EditorSkeletalMeshLibrary::RenameSocket(USkeletalMesh * SkeletalMesh,FName OldName,FName NewName)
```

AST · строки 29–34

```
31 Объявляет — USkeletalMeshEditorSubsystem* SkeletalMeshEditorSubsystem = GEditor->GetEditorSubsystem<USkeletalMeshEditorSubsystem>();
33 Возвращает SkeletalMeshEditorSubsystem ? SkeletalMeshEditorSubsystem->RenameSocket(SkeletalMesh, OldName, NewName) : 0
```

<a id="sym-169346"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::GetLODCount

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorSkeletalMeshLibrary.cpp, строка 35 · function

```
int32 UDEPRECATED_EditorSkeletalMeshLibrary::GetLODCount(USkeletalMesh * SkeletalMesh)
```

AST · строки 35–40

```
37 Объявляет — USkeletalMeshEditorSubsystem* SkeletalMeshEditorSubsystem = GEditor->GetEditorSubsystem<USkeletalMeshEditorSubsystem>();
39 Возвращает SkeletalMeshEditorSubsystem ? SkeletalMeshEditorSubsystem->GetLODCount(SkeletalMesh) : INDEX_NONE
```

<a id="sym-169347"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::ImportLOD

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorSkeletalMeshLibrary.cpp, строка 42 · function

```
int32 UDEPRECATED_EditorSkeletalMeshLibrary::ImportLOD(USkeletalMesh * BaseMesh,const int32 LODIndex,const FString & SourceFilename)
```

AST · строки 42–47

```
44 Объявляет — USkeletalMeshEditorSubsystem* SkeletalMeshEditorSubsystem = GEditor->GetEditorSubsystem<USkeletalMeshEditorSubsystem>();
46 Возвращает SkeletalMeshEditorSubsystem ? SkeletalMeshEditorSubsystem->ImportLOD(BaseMesh, LODIndex, SourceFilename) : INDEX_NONE
```

<a id="sym-169348"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::ReimportAllCustomLODs

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorSkeletalMeshLibrary.cpp, строка 49 · function

```
bool UDEPRECATED_EditorSkeletalMeshLibrary::ReimportAllCustomLODs(USkeletalMesh * SkeletalMesh)
```

AST · строки 49–54

```
51 Объявляет — USkeletalMeshEditorSubsystem* SkeletalMeshEditorSubsystem = GEditor->GetEditorSubsystem<USkeletalMeshEditorSubsystem>();
53 Возвращает SkeletalMeshEditorSubsystem ? SkeletalMeshEditorSubsystem->ReimportAllCustomLODs(SkeletalMesh) : false
```

<a id="sym-169349"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::GetLodBuildSettings

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorSkeletalMeshLibrary.cpp, строка 56 · function

```
void UDEPRECATED_EditorSkeletalMeshLibrary::GetLodBuildSettings(const USkeletalMesh * SkeletalMesh,const int32 LodIndex,FSkeletalMeshBuildSettings & OutBuildOptions)
```

AST · строки 56–62

```
58 Если (USkeletalMeshEditorSubsystem* SkeletalMeshEditorSubsystem = GEditor->GetEditorSubsystem<USkeletalMeshEditorSubsystem>())
60   Вызывает SkeletalMeshEditorSubsystem->GetLodBuildSettings(SkeletalMesh, LodIndex, OutBuildOptions)
```

<a id="sym-169350"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::SetLodBuildSettings

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorSkeletalMeshLibrary.cpp, строка 64 · function

```
void UDEPRECATED_EditorSkeletalMeshLibrary::SetLodBuildSettings(USkeletalMesh * SkeletalMesh,const int32 LodIndex,const FSkeletalMeshBuildSettings & BuildOptions)
```

AST · строки 64–70

```
66 Если (USkeletalMeshEditorSubsystem* SkeletalMeshEditorSubsystem = GEditor->GetEditorSubsystem<USkeletalMeshEditorSubsystem>())
68   Вызывает SkeletalMeshEditorSubsystem->SetLodBuildSettings(SkeletalMesh, LodIndex, BuildOptions)
```

<a id="sym-169351"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::RemoveLODs

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorSkeletalMeshLibrary.cpp, строка 72 · function

```
bool UDEPRECATED_EditorSkeletalMeshLibrary::RemoveLODs(USkeletalMesh * SkeletalMesh,TArray<int32> ToRemoveLODs)
```

AST · строки 72–77

```
74 Объявляет — USkeletalMeshEditorSubsystem* SkeletalMeshEditorSubsystem = GEditor->GetEditorSubsystem<USkeletalMeshEditorSubsystem>();
76 Возвращает SkeletalMeshEditorSubsystem ? SkeletalMeshEditorSubsystem->RemoveLODs(SkeletalMesh, ToRemoveLODs) : false
```

<a id="sym-169352"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::StripLODGeometry

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorSkeletalMeshLibrary.cpp, строка 79 · function

```
bool UDEPRECATED_EditorSkeletalMeshLibrary::StripLODGeometry(USkeletalMesh * SkeletalMesh,const int32 LODIndex,UTexture2D * TextureMask,const float Threshold)
```

AST · строки 79–84

```
81 Объявляет — USkeletalMeshEditorSubsystem* SkeletalMeshEditorSubsystem = GEditor->GetEditorSubsystem<USkeletalMeshEditorSubsystem>();
83 Возвращает SkeletalMeshEditorSubsystem ? SkeletalMeshEditorSubsystem->StripLODGeometry(SkeletalMesh, LODIndex, TextureMask, Threshold) : false
```

<a id="sym-169353"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::CreatePhysicsAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorSkeletalMeshLibrary.cpp, строка 86 · function

```
UPhysicsAsset * UDEPRECATED_EditorSkeletalMeshLibrary::CreatePhysicsAsset(USkeletalMesh * SkeletalMesh)
```

AST · строки 86–91

```
88 Объявляет — USkeletalMeshEditorSubsystem* SkeletalMeshEditorSubsystem = GEditor->GetEditorSubsystem<USkeletalMeshEditorSubsystem>();
90 Возвращает SkeletalMeshEditorSubsystem ? SkeletalMeshEditorSubsystem->CreatePhysicsAsset(SkeletalMesh) : nullptr
```

<a id="sym-169354"></a>

## UDEPRECATED_EditorStaticMeshLibrary::ConvertReductionOptions

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 20 · function

```
FStaticMeshReductionOptions UDEPRECATED_EditorStaticMeshLibrary::ConvertReductionOptions(const FEditorScriptingMeshReductionOptions_Deprecated & ReductionOptions)
```

AST · строки 20–37

```
22 Объявляет — FStaticMeshReductionOptions MeshReductionOptions;
24 Записывает в MeshReductionOptions.bAutoComputeLODScreenSize значение ReductionOptions.bAutoComputeLODScreenSize
26 Цикл — for (int32 i = 0; i < ReductionOptions.ReductionSettings.Num(); i++)
28   Объявляет — FStaticMeshReductionSettings ReductionSetting;
30   Записывает в ReductionSetting.PercentTriangles значение ReductionOptions.ReductionSettings[i].PercentTriangles
31   Записывает в ReductionSetting.ScreenSize значение ReductionOptions.ReductionSettings[i].ScreenSize
33   Вызывает MeshReductionOptions.ReductionSettings.Add(ReductionSetting)
36 Возвращает MeshReductionOptions
```

<a id="sym-169355"></a>

## UDEPRECATED_EditorStaticMeshLibrary::ConvertCollisionShape

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 40 · function

```
EScriptCollisionShapeType UDEPRECATED_EditorStaticMeshLibrary::ConvertCollisionShape(const EScriptingCollisionShapeType_Deprecated & CollisionShape)
```

AST · строки 40–79

```
42 Выбор ветви — switch (CollisionShape)
44   Ветка EScriptingCollisionShapeType_Deprecated::Box
46     Возвращает EScriptCollisionShapeType::Box
48   Ветка EScriptingCollisionShapeType_Deprecated::Sphere
50     Возвращает EScriptCollisionShapeType::Sphere
52   Ветка EScriptingCollisionShapeType_Deprecated::Capsule
54     Возвращает EScriptCollisionShapeType::Capsule
56   Ветка EScriptingCollisionShapeType_Deprecated::NDOP10_X
58     Возвращает EScriptCollisionShapeType::NDOP10_X
60   Ветка EScriptingCollisionShapeType_Deprecated::NDOP10_Y
62     Возвращает EScriptCollisionShapeType::NDOP10_Y
64   Ветка EScriptingCollisionShapeType_Deprecated::NDOP10_Z
66     Возвращает EScriptCollisionShapeType::NDOP10_Z
68   Ветка EScriptingCollisionShapeType_Deprecated::NDOP18
70     Возвращает EScriptCollisionShapeType::NDOP18
72   Ветка EScriptingCollisionShapeType_Deprecated::NDOP26
74     Возвращает EScriptCollisionShapeType::NDOP26
76   Ветка default
77     Возвращает EScriptCollisionShapeType::Box
```

<a id="sym-169356"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetLodsWithNotification

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 81 · function

```
int32 UDEPRECATED_EditorStaticMeshLibrary::SetLodsWithNotification(UStaticMesh * StaticMesh,const FEditorScriptingMeshReductionOptions_Deprecated & ReductionOptions,bool bApplyChanges)
```

AST · строки 81–86

```
83 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
85 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->SetLodsWithNotification(StaticMesh, ConvertReductionOptions(ReductionOptions), bApplyChanges) : -1
```

<a id="sym-169357"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetLodReductionSettings

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 88 · function

```
void UDEPRECATED_EditorStaticMeshLibrary::GetLodReductionSettings(const UStaticMesh * StaticMesh,const int32 LodIndex,FMeshReductionSettings & OutReductionOptions)
```

AST · строки 88–94

```
90 Если (UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>())
92   Вызывает StaticMeshEditorSubsystem->GetLodReductionSettings(StaticMesh, LodIndex, OutReductionOptions)
```

<a id="sym-169358"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetLodReductionSettings

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 96 · function

```
void UDEPRECATED_EditorStaticMeshLibrary::SetLodReductionSettings(UStaticMesh * StaticMesh,const int32 LodIndex,const FMeshReductionSettings & ReductionOptions)
```

AST · строки 96–102

```
98 Если (UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>())
100   Вызывает StaticMeshEditorSubsystem->SetLodReductionSettings(StaticMesh, LodIndex, ReductionOptions)
```

<a id="sym-169359"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetLodBuildSettings

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 104 · function

```
void UDEPRECATED_EditorStaticMeshLibrary::GetLodBuildSettings(const UStaticMesh * StaticMesh,const int32 LodIndex,FMeshBuildSettings & OutBuildOptions)
```

AST · строки 104–110

```
106 Если (UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>())
108   Вызывает StaticMeshEditorSubsystem->GetLodBuildSettings(StaticMesh, LodIndex, OutBuildOptions)
```

<a id="sym-169360"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetLodBuildSettings

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 112 · function

```
void UDEPRECATED_EditorStaticMeshLibrary::SetLodBuildSettings(UStaticMesh * StaticMesh,const int32 LodIndex,const FMeshBuildSettings & BuildOptions)
```

AST · строки 112–118

```
114 Если (UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>())
116   Вызывает StaticMeshEditorSubsystem->SetLodBuildSettings(StaticMesh, LodIndex, BuildOptions)
```

<a id="sym-169361"></a>

## UDEPRECATED_EditorStaticMeshLibrary::ImportLOD

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 120 · function

```
int32 UDEPRECATED_EditorStaticMeshLibrary::ImportLOD(UStaticMesh * BaseStaticMesh,const int32 LODIndex,const FString & SourceFilename)
```

AST · строки 120–125

```
122 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
124 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->ImportLOD(BaseStaticMesh, LODIndex, SourceFilename) : INDEX_NONE
```

<a id="sym-169362"></a>

## UDEPRECATED_EditorStaticMeshLibrary::ReimportAllCustomLODs

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 127 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::ReimportAllCustomLODs(UStaticMesh * StaticMesh)
```

AST · строки 127–132

```
129 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
131 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->ReimportAllCustomLODs(StaticMesh) : false
```

<a id="sym-169363"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetLodFromStaticMesh

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 134 · function

```
int32 UDEPRECATED_EditorStaticMeshLibrary::SetLodFromStaticMesh(UStaticMesh * DestinationStaticMesh,int32 DestinationLodIndex,UStaticMesh * SourceStaticMesh,int32 SourceLodIndex,bool bReuseExistingMaterialSlots)
```

AST · строки 134–139

```
136 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
138 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->SetLodFromStaticMesh(DestinationStaticMesh, DestinationLodIndex, SourceStaticMesh, SourceLodIndex, bReuseExistingMaterialSlots) : -1
```

<a id="sym-169364"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetLodCount

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 141 · function

```
int32 UDEPRECATED_EditorStaticMeshLibrary::GetLodCount(UStaticMesh * StaticMesh)
```

AST · строки 141–146

```
143 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
145 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->GetLodCount(StaticMesh) : -1
```

<a id="sym-169365"></a>

## UDEPRECATED_EditorStaticMeshLibrary::RemoveLods

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 148 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::RemoveLods(UStaticMesh * StaticMesh)
```

AST · строки 148–153

```
150 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
152 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->RemoveLods(StaticMesh) : false
```

<a id="sym-169366"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetLodScreenSizes

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 155 · function

```
TArray<float> UDEPRECATED_EditorStaticMeshLibrary::GetLodScreenSizes(UStaticMesh * StaticMesh)
```

AST · строки 155–161

```
157 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
158 Объявляет — TArray<float> ScreenSizes;
160 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->GetLodScreenSizes(StaticMesh) : ScreenSizes
```

<a id="sym-169367"></a>

## UDEPRECATED_EditorStaticMeshLibrary::AddSimpleCollisionsWithNotification

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 163 · function

```
int32 UDEPRECATED_EditorStaticMeshLibrary::AddSimpleCollisionsWithNotification(UStaticMesh * StaticMesh,const EScriptingCollisionShapeType_Deprecated ShapeType,bool bApplyChanges)
```

AST · строки 163–168

```
165 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
167 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->AddSimpleCollisionsWithNotification(StaticMesh, ConvertCollisionShape(ShapeType), bApplyChanges) : INDEX_NONE
```

<a id="sym-169368"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetSimpleCollisionCount

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 170 · function

```
int32 UDEPRECATED_EditorStaticMeshLibrary::GetSimpleCollisionCount(UStaticMesh * StaticMesh)
```

AST · строки 170–175

```
172 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
174 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->GetSimpleCollisionCount(StaticMesh) : -1
```

<a id="sym-169369"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetCollisionComplexity

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 177 · function

```
TEnumAsByte<ECollisionTraceFlag> UDEPRECATED_EditorStaticMeshLibrary::GetCollisionComplexity(UStaticMesh * StaticMesh)
```

AST · строки 177–186

```
179 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
181 Если (StaticMeshEditorSubsystem)
183   Возвращает StaticMeshEditorSubsystem->GetCollisionComplexity(StaticMesh)
185 Возвращает ECollisionTraceFlag::CTF_UseDefault
```

<a id="sym-169370"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetConvexCollisionCount

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 188 · function

```
int32 UDEPRECATED_EditorStaticMeshLibrary::GetConvexCollisionCount(UStaticMesh * StaticMesh)
```

AST · строки 188–193

```
190 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
192 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->GetConvexCollisionCount(StaticMesh) : -1
```

<a id="sym-169371"></a>

## UDEPRECATED_EditorStaticMeshLibrary::BulkSetConvexDecompositionCollisionsWithNotification

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 195 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::BulkSetConvexDecompositionCollisionsWithNotification(const TArray<UStaticMesh * > & InStaticMeshes,int32 HullCount,int32 MaxHullVerts,int32 HullPrecision,bool bApplyChanges)
```

AST · строки 195–200

```
197 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
199 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->BulkSetConvexDecompositionCollisionsWithNotification(InStaticMeshes, HullCount, MaxHullVerts, HullPrecision, bApplyChanges) : false
```

<a id="sym-169372"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetConvexDecompositionCollisionsWithNotification

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 202 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::SetConvexDecompositionCollisionsWithNotification(UStaticMesh * StaticMesh,int32 HullCount,int32 MaxHullVerts,int32 HullPrecision,bool bApplyChanges)
```

AST · строки 202–207

```
204 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
206 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->SetConvexDecompositionCollisionsWithNotification(StaticMesh, HullCount, MaxHullVerts, HullPrecision, bApplyChanges) : false
```

<a id="sym-169373"></a>

## UDEPRECATED_EditorStaticMeshLibrary::RemoveCollisionsWithNotification

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 209 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::RemoveCollisionsWithNotification(UStaticMesh * StaticMesh,bool bApplyChanges)
```

AST · строки 209–214

```
211 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
213 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->RemoveCollisionsWithNotification(StaticMesh, bApplyChanges) : false
```

<a id="sym-169374"></a>

## UDEPRECATED_EditorStaticMeshLibrary::EnableSectionCollision

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 216 · function

```
void UDEPRECATED_EditorStaticMeshLibrary::EnableSectionCollision(UStaticMesh * StaticMesh,bool bCollisionEnabled,int32 LODIndex,int32 SectionIndex)
```

AST · строки 216–224

```
218 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
220 Если (StaticMeshEditorSubsystem)
222   Возвращает StaticMeshEditorSubsystem->EnableSectionCollision(StaticMesh, bCollisionEnabled, LODIndex, SectionIndex)
```

<a id="sym-169375"></a>

## UDEPRECATED_EditorStaticMeshLibrary::IsSectionCollisionEnabled

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 226 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::IsSectionCollisionEnabled(UStaticMesh * StaticMesh,int32 LODIndex,int32 SectionIndex)
```

AST · строки 226–231

```
228 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
230 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->IsSectionCollisionEnabled(StaticMesh, LODIndex, SectionIndex) : false
```

<a id="sym-169376"></a>

## UDEPRECATED_EditorStaticMeshLibrary::EnableSectionCastShadow

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 233 · function

```
void UDEPRECATED_EditorStaticMeshLibrary::EnableSectionCastShadow(UStaticMesh * StaticMesh,bool bCastShadow,int32 LODIndex,int32 SectionIndex)
```

AST · строки 233–241

```
235 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
237 Если (StaticMeshEditorSubsystem)
239   Возвращает StaticMeshEditorSubsystem->EnableSectionCastShadow(StaticMesh, bCastShadow, LODIndex, SectionIndex)
```

<a id="sym-169377"></a>

## UDEPRECATED_EditorStaticMeshLibrary::HasVertexColors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 243 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::HasVertexColors(UStaticMesh * StaticMesh)
```

AST · строки 243–248

```
245 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
247 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->HasVertexColors(StaticMesh) : false
```

<a id="sym-169378"></a>

## UDEPRECATED_EditorStaticMeshLibrary::HasInstanceVertexColors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 250 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::HasInstanceVertexColors(UStaticMeshComponent * StaticMeshComponent)
```

AST · строки 250–255

```
252 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
254 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->HasInstanceVertexColors(StaticMeshComponent) : false
```

<a id="sym-169379"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetGenerateLightmapUVs

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 257 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::SetGenerateLightmapUVs(UStaticMesh * StaticMesh,bool bGenerateLightmapUVs)
```

AST · строки 257–262

```
259 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
261 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->SetGenerateLightmapUVs(StaticMesh, bGenerateLightmapUVs) : false
```

<a id="sym-169380"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetNumberVerts

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 264 · function

```
int32 UDEPRECATED_EditorStaticMeshLibrary::GetNumberVerts(UStaticMesh * StaticMesh,int32 LODIndex)
```

AST · строки 264–269

```
266 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
268 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->GetNumberVerts(StaticMesh, LODIndex) : 0
```

<a id="sym-169381"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetNumberMaterials

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 271 · function

```
int32 UDEPRECATED_EditorStaticMeshLibrary::GetNumberMaterials(UStaticMesh * StaticMesh)
```

AST · строки 271–276

```
273 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
275 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->GetNumberMaterials(StaticMesh) : 0
```

<a id="sym-169382"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetAllowCPUAccess

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 278 · function

```
void UDEPRECATED_EditorStaticMeshLibrary::SetAllowCPUAccess(UStaticMesh * StaticMesh,bool bAllowCPUAccess)
```

AST · строки 278–286

```
280 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
282 Если (StaticMeshEditorSubsystem)
284   Возвращает StaticMeshEditorSubsystem->SetAllowCPUAccess(StaticMesh, bAllowCPUAccess)
```

<a id="sym-169383"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetNumUVChannels

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 288 · function

```
int32 UDEPRECATED_EditorStaticMeshLibrary::GetNumUVChannels(UStaticMesh * StaticMesh,int32 LODIndex)
```

AST · строки 288–293

```
290 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
292 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->GetNumUVChannels(StaticMesh, LODIndex) : 0
```

<a id="sym-169384"></a>

## UDEPRECATED_EditorStaticMeshLibrary::AddUVChannel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 295 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::AddUVChannel(UStaticMesh * StaticMesh,int32 LODIndex)
```

AST · строки 295–300

```
297 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
299 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->AddUVChannel(StaticMesh, LODIndex) : false
```

<a id="sym-169385"></a>

## UDEPRECATED_EditorStaticMeshLibrary::InsertUVChannel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 302 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::InsertUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex)
```

AST · строки 302–307

```
304 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
306 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->InsertUVChannel(StaticMesh, LODIndex, UVChannelIndex) : false
```

<a id="sym-169386"></a>

## UDEPRECATED_EditorStaticMeshLibrary::RemoveUVChannel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 309 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::RemoveUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex)
```

AST · строки 309–314

```
311 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
313 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->RemoveUVChannel(StaticMesh, LODIndex, UVChannelIndex) : false
```

<a id="sym-169387"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GeneratePlanarUVChannel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 316 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::GeneratePlanarUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex,const FVector & Position,const FRotator & Orientation,const FVector2D & Tiling)
```

AST · строки 316–321

```
318 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
320 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->GeneratePlanarUVChannel(StaticMesh, LODIndex, UVChannelIndex, Position, Orientation, Tiling) : false
```

<a id="sym-169388"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GenerateCylindricalUVChannel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 323 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::GenerateCylindricalUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex,const FVector & Position,const FRotator & Orientation,const FVector2D & Tiling)
```

AST · строки 323–328

```
325 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
327 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->GenerateCylindricalUVChannel(StaticMesh, LODIndex, UVChannelIndex, Position, Orientation, Tiling) : false
```

<a id="sym-169389"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GenerateBoxUVChannel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 330 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::GenerateBoxUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex,const FVector & Position,const FRotator & Orientation,const FVector & Size)
```

AST · строки 330–335

```
332 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
334 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->GenerateBoxUVChannel(StaticMesh, LODIndex, UVChannelIndex, Position, Orientation, Size) : false
```

<a id="sym-169390"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetLodsWithNotification

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 341 · function

```
int32 UDEPRECATED_EditorStaticMeshLibrary::SetLodsWithNotification(UStaticMesh * StaticMesh,const FStaticMeshReductionOptions & ReductionOptions,bool bApplyChanges)
```

AST · строки 341–346

```
343 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
345 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->SetLodsWithNotification(StaticMesh, ReductionOptions, bApplyChanges) : -1
```

<a id="sym-169391"></a>

## UDEPRECATED_EditorStaticMeshLibrary::AddSimpleCollisionsWithNotification

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Private/EditorStaticMeshLibrary.cpp, строка 348 · function

```
int32 UDEPRECATED_EditorStaticMeshLibrary::AddSimpleCollisionsWithNotification(UStaticMesh * StaticMesh,const EScriptCollisionShapeType ShapeType,bool bApplyChanges)
```

AST · строки 348–353

```
350 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
352 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->AddSimpleCollisionsWithNotification(StaticMesh, ShapeType, bApplyChanges) : INDEX_NONE
```

<a id="sym-169392"></a>

## UEditorAssetLibrary::LoadAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 37 · prototype

```
UE_API UObject * UEditorAssetLibrary::LoadAsset(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169199)

Комментарий исходника

```
Load an asset from the Content Browser. It will verify if the object is already loaded and only load it if it's necessary.
@param	AssetPath		Asset Path of the asset (that is not a level).
@return	Found or loaded asset.
```

<a id="sym-169393"></a>

## UEditorAssetLibrary::LoadBlueprintClass

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 45 · prototype

```
UE_API UClass * UEditorAssetLibrary::LoadBlueprintClass(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169200)

Комментарий исходника

```
Load a Blueprint asset from the Content Browser and return its generated class. It will verify if the object is already loaded and only load it if it's necessary.
@param	AssetPath		Asset Path of the Blueprint asset.
@return	Found or loaded class.
```

<a id="sym-169394"></a>

## UEditorAssetLibrary::GetPathNameForLoadedAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 54 · prototype

```
UE_API FString UEditorAssetLibrary::GetPathNameForLoadedAsset(UObject * LoadedAsset)
```

[Разбор связанной реализации](symbols-0170.md#sym-169201)

Комментарий исходника

```
Return a valid AssetPath for a loaded asset. The asset need to be a valid asset in the Content Browser.
Similar to GetPathName(). The format will be: /Game/MyFolder/MyAsset.MyAsset
@param	LoadedAsset		Loaded Asset that exist in the Content Browser.
@return	If valid, the asset Path of the loaded asset.
```

<a id="sym-169395"></a>

## UEditorAssetLibrary::FindAssetData

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 62 · prototype

```
UE_API FAssetData UEditorAssetLibrary::FindAssetData(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169202)

Комментарий исходника

```
Return the AssetData for the Asset that can then be used with the more complex lib AssetRegistryHelpers.
@param	AssetPath	Asset Path we are trying to find.
@return	The AssetData found.
```

<a id="sym-169396"></a>

## UEditorAssetLibrary::DoesAssetExist

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 70 · prototype

```
UE_API bool UEditorAssetLibrary::DoesAssetExist(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169203)

Комментарий исходника

```
Check if the asset exists in the Content Browser.
@param	AssetPath		Asset Path of the asset (that is not a level).
@return	True if it does exist and it is valid.
```

<a id="sym-169397"></a>

## UEditorAssetLibrary::DoAssetsExist

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 78 · prototype

```
UE_API bool UEditorAssetLibrary::DoAssetsExist(const TArray<FString> & AssetPaths)
```

[Разбор связанной реализации](symbols-0170.md#sym-169204)

Комментарий исходника

```
Check if the assets exist in the Content Browser.
@param	AssetPaths		Asset Path of the assets (that are not a level).
@return	True if they exist and it is valid.
```

<a id="sym-169398"></a>

## UEditorAssetLibrary::GetPackageForObject

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 82 · prototype

```
UE_API UPackage * UEditorAssetLibrary::GetPackageForObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0170.md#sym-169205)

Комментарий исходника

```
Returns the object's containing package
```

<a id="sym-169399"></a>

## UEditorAssetLibrary::FindPackageReferencersForAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 95 · prototype

```
UE_API TArray<FString> UEditorAssetLibrary::FindPackageReferencersForAsset(const FString & AssetPath,bool bLoadAssetsToConfirm=false)
```

[Разбор связанной реализации](symbols-0170.md#sym-169206)

Комментарий исходника

```
Find Package Referencers for an asset. Only Soft and Hard dependencies would be looked for.
Soft are dependencies which don't need to be loaded for the object to be used.
Had are dependencies which are required for correct usage of the source asset and must be loaded at the same time.
Other references may exist. The asset may be currently used in memory by another asset, by the editor or by code.
Package dependencies are cached with the asset. False positive can happen until all the assets are loaded and re-saved.
@param	AssetPath				Asset Path of the asset that we are looking for (that is not a level).
@param	bLoadAssetsToConfirm	The asset and the referencers will be loaded (if not a level) to confirm the dependencies.
@return	The package path of the referencers.
```

<a id="sym-169400"></a>

## UEditorAssetLibrary::ConsolidateAssets

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 110 · prototype

```
UE_API bool UEditorAssetLibrary::ConsolidateAssets(UObject * AssetToConsolidateTo,const TArray<UObject * > & AssetsToConsolidate)
```

[Разбор связанной реализации](symbols-0170.md#sym-169207)

Комментарий исходника

```
Consolidates an asset by replacing all references/uses of the provided AssetsToConsolidate with references to AssetToConsolidateTo.
This is useful when you want all references of assets to be replaced by a single asset.
The function first attempts to directly replace all relevant references located within objects that are already loaded and in memory.
Next, it deletes the AssetsToConsolidate, leaving behind object redirectors to AssetToConsolidateTo.
@param	AssetToConsolidateTo	Asset to which all references of the AssetsToConsolidate will instead refer to after this operation completes.
@param	AssetsToConsolidate		All references to these assets will be modified to reference AssetToConsolidateTo instead.
@note	The AssetsToConsolidate are DELETED by this function.
@note	Modified objects will be saved if the operation succeeds.
@return	True if the operation succeeds.
```

<a id="sym-169401"></a>

## UEditorAssetLibrary::DeleteLoadedAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 122 · prototype

```
UE_API bool UEditorAssetLibrary::DeleteLoadedAsset(UObject * AssetToDelete)
```

[Разбор связанной реализации](symbols-0170.md#sym-169208)

Комментарий исходника

```
Delete an asset from the Content Browser that is already loaded.
This is a Force Delete. It doesn't check if the asset has references in other Levels or by Actors.
It will close all the asset editors and may clear the Transaction buffer (Undo History).
Will try to mark the file as deleted.
@param	AssetToDelete			Asset that we want to delete.
@return	True if the operation succeeds.
```

<a id="sym-169402"></a>

## UEditorAssetLibrary::DeleteLoadedAssets

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 133 · prototype

```
UE_API bool UEditorAssetLibrary::DeleteLoadedAssets(const TArray<UObject * > & AssetsToDelete)
```

[Разбор связанной реализации](symbols-0170.md#sym-169209)

Комментарий исходника

```
Delete assets from the Content Browser that are already loaded.
This is a Force Delete. It doesn't check if the assets have references in other Levels or by Actors.
It will close all the asset editors and may clear the Transaction buffer (Undo History).
Will try to mark the files as deleted.
@param	AssetsToDelete			Assets that we want to delete.
@return	True if the operation succeeds.
```

<a id="sym-169403"></a>

## UEditorAssetLibrary::DeleteAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 144 · prototype

```
UE_API bool UEditorAssetLibrary::DeleteAsset(const FString & AssetPathToDelete)
```

[Разбор связанной реализации](symbols-0170.md#sym-169210)

Комментарий исходника

```
Delete the package the assets live in. All objects that live in the package will be deleted.
This is a Force Delete. It doesn't check if the asset has references in other Levels or by Actors.
It will close all the asset editors and may clear the Transaction buffer (Undo History).
Will try to mark the file as deleted. The Asset will be loaded before being deleted.
@param	AssetPathToDelete		Asset Path of the asset that we want to delete.
@return	True if the operation succeeds.
```

<a id="sym-169404"></a>

## UEditorAssetLibrary::DeleteDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 156 · prototype

```
UE_API bool UEditorAssetLibrary::DeleteDirectory(const FString & DirectoryPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169211)

Комментарий исходника

```
Delete the packages inside a directory. If the directory is then empty, delete the directory.
This is a Force Delete. It doesn't check if the assets have references in other Levels or by Actors.
It will close all the asset editors and may clear the Transaction buffer (Undo History).
Will try to mark the file as deleted. Assets will be loaded before being deleted.
The search is always recursive. It will try to delete the sub folders.
@param	DirectoryPath		Directory that will be mark for delete and deleted.
@return	True if the operation succeeds.
```

<a id="sym-169405"></a>

## UEditorAssetLibrary::DuplicateLoadedAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 166 · prototype

```
UE_API UObject * UEditorAssetLibrary::DuplicateLoadedAsset(UObject * SourceAsset,const FString & DestinationAssetPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169212)

Комментарий исходника

```
Duplicate an asset from the Content Browser that is already loaded. Will try to checkout the file.
@param	SourceAsset				Asset that we want to copy from.
@param	DestinationAssetPath	Asset Path of the duplicated asset.
@return	The duplicated object if the operation succeeds
```

<a id="sym-169406"></a>

## UEditorAssetLibrary::DuplicateAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 175 · prototype

```
UE_API UObject * UEditorAssetLibrary::DuplicateAsset(const FString & SourceAssetPath,const FString & DestinationAssetPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169213)

Комментарий исходника

```
Duplicate an asset from the Content Browser. Will try to checkout the file. The Asset will be loaded before being duplicated.
@param	SourceAssetPath			Asset Path of the asset that we want to copy from.
@param	DestinationAssetPath	Asset Path of the duplicated asset.
@return	The duplicated object if the operation succeeds.
```

<a id="sym-169407"></a>

## UEditorAssetLibrary::DuplicateDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 185 · prototype

```
UE_API bool UEditorAssetLibrary::DuplicateDirectory(const FString & SourceDirectoryPath,const FString & DestinationDirectoryPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169214)

Комментарий исходника

```
Duplicate asset from the Content Browser that are in the folder.
Will try to checkout the files. The Assets will be loaded before being duplicated.
@param	SourceDirectoryPath			Directory of the assets that we want to duplicate from.
@param	DestinationDirectoryPath	Directory of the duplicated asset.
@return	True if the operation succeeds.
```

<a id="sym-169408"></a>

## UEditorAssetLibrary::RenameLoadedAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 196 · prototype

```
UE_API bool UEditorAssetLibrary::RenameLoadedAsset(UObject * SourceAsset,const FString & DestinationAssetPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169215)

Комментарий исходника

```
Rename an asset from the Content Browser that is already loaded.
Equivalent to a Move operation. Will try to checkout the files.
@param	SourceAsset				Asset that we want to copy from.
@param	DestinationAssetPath	Asset Path of the duplicated asset.
@return	True if the operation succeeds.
```

<a id="sym-169409"></a>

## UEditorAssetLibrary::RenameAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 206 · prototype

```
UE_API bool UEditorAssetLibrary::RenameAsset(const FString & SourceAssetPath,const FString & DestinationAssetPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169216)

Комментарий исходника

```
Rename an asset from the Content Browser. Equivalent to a Move operation.
Will try to checkout the file. The Asset will be loaded before being renamed.
@param	SourceAssetPath			Asset Path of the asset that we want to copy from.
@param	DestinationAssetPath	Asset Path of the renamed asset.
@return	True if the operation succeeds.
```

<a id="sym-169410"></a>

## UEditorAssetLibrary::RenameDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 217 · prototype

```
UE_API bool UEditorAssetLibrary::RenameDirectory(const FString & SourceDirectoryPath,const FString & DestinationDirectoryPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169217)

Комментарий исходника

```
Rename assets from the Content Browser that are in the folder.
Equivalent to a Move operation. Will try to checkout the files. The Assets will be loaded before being renamed.
@param	SourceDirectoryPath			Directory of the assets that we want to rename from.
@param	DestinationDirectoryPath	Directory of the renamed asset.
@return	True if the operation succeeds.
```

<a id="sym-169411"></a>

## UEditorAssetLibrary::CheckoutLoadedAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 226 · prototype

```
UE_API bool UEditorAssetLibrary::CheckoutLoadedAsset(UObject * AssetToCheckout)
```

[Разбор связанной реализации](symbols-0170.md#sym-169218)

Комментарий исходника

```
Checkout the asset from the Content Browser.
@param	AssetToCheckout		Asset to checkout.
@return	True if the operation succeeds.
```

<a id="sym-169412"></a>

## UEditorAssetLibrary::CheckoutLoadedAssets

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 234 · prototype

```
UE_API bool UEditorAssetLibrary::CheckoutLoadedAssets(const TArray<UObject * > & AssetsToCheckout)
```

[Разбор связанной реализации](symbols-0170.md#sym-169219)

Комментарий исходника

```
Checkout the assets from the Content Browser.
@param	AssetToCheckout		Assets to checkout.
@return	True if the operation succeeds.
```

<a id="sym-169413"></a>

## UEditorAssetLibrary::CheckoutAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 242 · prototype

```
UE_API bool UEditorAssetLibrary::CheckoutAsset(const FString & AssetToCheckout)
```

[Разбор связанной реализации](symbols-0170.md#sym-169220)

Комментарий исходника

```
Checkout the asset from the Content Browser.
@param	AssetToCheckout		Asset Path of the asset that we want to checkout.
@return	True if the operation succeeds.
```

<a id="sym-169414"></a>

## UEditorAssetLibrary::CheckoutDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 252 · prototype

```
UE_API bool UEditorAssetLibrary::CheckoutDirectory(const FString & DirectoryPath,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-0170.md#sym-169221)

Комментарий исходника

```
Checkout assets from the Content Browser. It will load the assets if needed.
All objects that are in the directory will be checkout. Assets will be loaded before being checkout.
@param	DirectoryPath		Directory of the assets that to checkout.
@param	bRecursive			If the AssetPath is a folder, the search will be recursive and will checkout the asset in the sub folders.
@return	True if the operation succeeds.
```

<a id="sym-169415"></a>

## UEditorAssetLibrary::SaveLoadedAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 262 · prototype

```
UE_API bool UEditorAssetLibrary::SaveLoadedAsset(UObject * AssetToSave,bool bOnlyIfIsDirty=true)
```

[Разбор связанной реализации](symbols-0170.md#sym-169222)

Комментарий исходника

```
Save the packages the assets live in. All objects that live in the package will be saved. Will try to checkout the file.
@param	AssetToSave			Asset that we want to save.
@param	bOnlyIfIsDirty		Only checkout asset that are dirty.
@return	True if the operation succeeds.
```

<a id="sym-169416"></a>

## UEditorAssetLibrary::SaveLoadedAssets

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 271 · prototype

```
UE_API bool UEditorAssetLibrary::SaveLoadedAssets(const TArray<UObject * > & AssetsToSave,bool bOnlyIfIsDirty=true)
```

[Разбор связанной реализации](symbols-0170.md#sym-169223)

Комментарий исходника

```
Save the packages the assets live in. All objects that live in the package will be saved. Will try to checkout the files.
@param	AssetToSaves		Assets that we want to save.
@param	bOnlyIfIsDirty		Only checkout asset that are dirty.
@return	True if the operation succeeds.
```

<a id="sym-169417"></a>

## UEditorAssetLibrary::SaveAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 281 · prototype

```
UE_API bool UEditorAssetLibrary::SaveAsset(const FString & AssetToSave,bool bOnlyIfIsDirty=true)
```

[Разбор связанной реализации](symbols-0170.md#sym-169224)

Комментарий исходника

```
Save the packages the assets live in. All objects that live in the package will be saved.
Will try to checkout the file first. The Asset will be loaded before being saved.
@param	AssetsToSave		Asset Path of the asset that we want to save.
@param	bOnlyIfIsDirty		Only checkout/save the asset if it's dirty.
@return	True if the operation succeeds.
```

<a id="sym-169418"></a>

## UEditorAssetLibrary::SaveDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 292 · prototype

```
UE_API bool UEditorAssetLibrary::SaveDirectory(const FString & DirectoryPath,bool bOnlyIfIsDirty=true,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-0170.md#sym-169225)

Комментарий исходника

```
Save the packages the assets live in inside the directory. All objects that are in the directory will be saved.
Will try to checkout the file first. Assets will be loaded before being saved.
@param	DirectoryPath		Directory that will be checked out and saved.
@param	bOnlyIfIsDirty		Only checkout asset that are dirty.
@param	bRecursive			The search will be recursive and it will save the asset in the sub folders.
@return	True if the operation succeeds.
```

<a id="sym-169419"></a>

## UEditorAssetLibrary::DoesDirectoryExist

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 301 · prototype

```
UE_API bool UEditorAssetLibrary::DoesDirectoryExist(const FString & DirectoryPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169226)

Комментарий исходника

```
Check is the directory exist in the Content Browser.
@param	DirectoryPath		Long Path Name of the directory.
@return	True if it does exist and it is valid.
```

<a id="sym-169420"></a>

## UEditorAssetLibrary::DoesDirectoryHaveAssets

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 309 · prototype

```
UE_API bool UEditorAssetLibrary::DoesDirectoryHaveAssets(const FString & DirectoryPath,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-0170.md#sym-169227)

Комментарий исходника

```
Check if there any asset that exist in the directory.
@param	DirectoryPath		Long Path Name of the directory.
@return	True if there is any assets.
```

<a id="sym-169421"></a>

## UEditorAssetLibrary::MakeDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 317 · prototype

```
UE_API bool UEditorAssetLibrary::MakeDirectory(const FString & DirectoryPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169228)

Комментарий исходника

```
Create the directory on disk and in the Content Browser.
@param	DirectoryPath		Long Path Name of the directory.
@return	True if the operation succeeds.
```

<a id="sym-169422"></a>

## UEditorAssetLibrary::ListAssets

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 328 · prototype

```
UE_API TArray<FString> UEditorAssetLibrary::ListAssets(const FString & DirectoryPath,bool bRecursive=true,bool bIncludeFolder=false)
```

[Разбор связанной реализации](symbols-0170.md#sym-169229)

Комментарий исходника

```
Return the list of all the assets found in the DirectoryPath.
@param	DirectoryPath		Directory path of the asset we want the list from.
@param	bRecursive			The search will be recursive and will look in sub folders.
@param	bIncludeFolder		The result will include folders name.
@return	The list of asset found.
```

<a id="sym-169423"></a>

## UEditorAssetLibrary::ListAssetByTagValue

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 337 · prototype

```
UE_API TArray<FString> UEditorAssetLibrary::ListAssetByTagValue(FName TagName,const FString & TagValue)
```

[Разбор связанной реализации](symbols-0170.md#sym-169230)

Комментарий исходника

```
Return the list of all the assets that have the pair of Tag/Value.
@param TagName	The tag associated with the assets requested.
@param TagValue	The value associated with the assets requested.
@return	The list of asset found.
```

<a id="sym-169424"></a>

## UEditorAssetLibrary::GetTagValues

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 345 · prototype

```
UE_API TMap<FName,FString> UEditorAssetLibrary::GetTagValues(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169231)

Комментарий исходника

```
Gets all TagValues (from Asset Registry) associated with an (unloaded) asset as strings value.
@param	AssetPath		Asset Path we are trying to find.
@return	The list of all TagName & TagValue.
```

<a id="sym-169425"></a>

## UEditorAssetLibrary::GetProjectRootAssetDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 355 · prototype

```
UE_API FString UEditorAssetLibrary::GetProjectRootAssetDirectory()
```

[Разбор связанной реализации](symbols-0170.md#sym-169232)

Комментарий исходника

```
Historically, all project assets were stored in the logical "/Game/" directory
when using plugins or UEFN projects, we want to ease asset reuse, and so the ambiguous
"/Game/" directory is untenable. This function will return the useful project name.

@return	The current project name in UEFN, otherwise /Game/ for .uprojects
```

<a id="sym-169426"></a>

## UEditorAssetLibrary::OverrideProjectRootAssetDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 358 · prototype

```
UE_API void UEditorAssetLibrary::OverrideProjectRootAssetDirectory(FStringView InProjectRootAssetDirectory)
```

[Разбор связанной реализации](symbols-0170.md#sym-169233)

Комментарий исходника

```
These are intentionally not exposed to scripts, used by editor state machines:
```

<a id="sym-169427"></a>

## UEditorAssetLibrary::ResetProjectRootAssetDirectory

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 359 · prototype

```
UE_API void UEditorAssetLibrary::ResetProjectRootAssetDirectory()
```

[Разбор связанной реализации](symbols-0170.md#sym-169234)

<a id="sym-169428"></a>

## UEditorAssetLibrary::GetMetadataTagValues

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 367 · prototype

```
UE_API TMap<FName,FString> UEditorAssetLibrary::GetMetadataTagValues(UObject * Object)
```

[Разбор связанной реализации](symbols-0170.md#sym-169235)

Комментарий исходника

```
Get all tags/values of a loaded asset's metadata.
@param	Object		The object from which to retrieve the metadata.
@return	The list of all Tags and Values.
```

<a id="sym-169429"></a>

## UEditorAssetLibrary::GetMetadataTag

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 376 · prototype

```
UE_API FString UEditorAssetLibrary::GetMetadataTag(UObject * Object,FName Tag)
```

[Разбор связанной реализации](symbols-0170.md#sym-169236)

Комментарий исходника

```
Get the value associated with the given tag of a loaded asset's metadata.
@param	Object		The object from which to retrieve the metadata.
@param	Tag			The tag to find in the metadata.
@return	The string value associated with the tag.
```

<a id="sym-169430"></a>

## UEditorAssetLibrary::SetMetadataTag

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 385 · prototype

```
UE_API void UEditorAssetLibrary::SetMetadataTag(UObject * Object,FName Tag,const FString & Value)
```

[Разбор связанной реализации](symbols-0170.md#sym-169237)

Комментарий исходника

```
Set the value associated with a given tag of a loaded asset's metadata.
@param	Object		The object from which to retrieve the metadata.
@param	Tag			The tag to set in the metadata.
@param	Value		The string value to associate with the tag.
```

<a id="sym-169431"></a>

## UEditorAssetLibrary::RemoveMetadataTag

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 393 · prototype

```
UE_API void UEditorAssetLibrary::RemoveMetadataTag(UObject * Object,FName Tag)
```

[Разбор связанной реализации](symbols-0170.md#sym-169238)

Комментарий исходника

```
Remove the given tag from a loaded asset's metadata.
@param	Object		The object from which to retrieve the metadata.
@param	Tag			The tag to remove from the metadata.
```

<a id="sym-169432"></a>

## UEditorAssetLibrary::SyncBrowserToObjects

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorAssetLibrary.h, строка 402 · prototype

```
UE_API void UEditorAssetLibrary::SyncBrowserToObjects(const TArray<FString> & AssetPaths)
```

[Разбор связанной реализации](symbols-0170.md#sym-169239)

Комментарий исходника

```
Browses to the associated asset and selects it in the most recently used Content Browser (summoning one if necessary)
This is an asynchronous operation that can take a couple of frames to resolve the request
@param	AssetPaths	The list of asset paths to sync to in the Content Browser
```

<a id="sym-169433"></a>

## FEditorDialogLibraryObjectDetailsViewOptions::GENERATED_USTRUCT_BODY

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorDialogLibrary.h, строка 14 · prototype

```
FEditorDialogLibraryObjectDetailsViewOptions::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-169434"></a>

## UEditorDialogLibrary::ShowMessage

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorDialogLibrary.h, строка 60 · prototype

```
UE_API TEnumAsByte<EAppReturnType::Type> UEditorDialogLibrary::ShowMessage(const FText & Title,const FText & Message,TEnumAsByte<EAppMsgType::Type> MessageType,TEnumAsByte<EAppReturnType::Type> DefaultValue=EAppReturnType::Type::No,EAppMsgCategory MessageCategory=EAppMsgCategory::Warning)
```

[Разбор связанной реализации](symbols-0170.md#sym-169240)

Комментарий исходника

```
Open a modal message box dialog with the given message. If running in "-unattended" mode it will immediately 
return the value specified by DefaultValue. If not running in "-unattended" mode then it will block execution
until the user makes a decision, at which point their decision will be returned.
@param Title 		The title of the created dialog window
@param Message 		Text of the message to show
@param MessageType 	Specifies which buttons the dialog should have
@param DefaultValue 	If the application is Unattended, the function will log and return DefaultValue
@param MessageCategory The category of the message (affects the icon used)
@return The result of the users decision, or DefaultValue if running in unattended mode.
```

<a id="sym-169435"></a>

## UEditorDialogLibrary::ShowSuppressableWarningDialog

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorDialogLibrary.h, строка 72 · prototype

```
UE_API bool UEditorDialogLibrary::ShowSuppressableWarningDialog(const FText & Title,const FText & Message,const FString & InIniSettingName,const FString & InIniSettingFileNameOverride=TEXT (""),bool bDefaultValue=true)
```

[Разбор связанной реализации](symbols-0170.md#sym-169241)

Комментарий исходника

```
Open a modal suppressable warning window, if suppressed will return the default value
@param Title							The title of the created dialog window
@param Message 						Text of the message to show
@param InIniSettingName				The name of the entry in the INI where the state of the "Disable this warning" check box is stored
@param InIniSettingFileNameOverride	The name of the INI where the state of the InIniSettingName flag is stored (defaults to GEditorPerProjectIni)
@param bDefaultValue 					If the warning is suppressed, the function will log and return DefaultValue
@return The result of the users decision, or DefaultValue if suppressed.
```

<a id="sym-169436"></a>

## UEditorDialogLibrary::ShowObjectDetailsView

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorDialogLibrary.h, строка 82 · prototype

```
UE_API bool UEditorDialogLibrary::ShowObjectDetailsView(const FText & Title,UObject * InOutObject,const FEditorDialogLibraryObjectDetailsViewOptions & Options=FEditorDialogLibraryObjectDetailsViewOptions ())
```

[Разбор связанной реализации](symbols-0170.md#sym-169247)

Комментарий исходника

```
Open a modal message box dialog containing a details view for inspecting / modifying a UObject. 
@param Title 		The title of the created dialog window
@param InOutObject 	Object instance of ClassOfObject which is supposed to be viewed
@param Options 		Optional settings to customize the look of the details view
@return The result of the users decision, true=Ok, false=Cancel, or false if running in unattended mode.
```

<a id="sym-169437"></a>

## UEditorDialogLibrary::ShowObjectsDetailsView

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorDialogLibrary.h, строка 92 · prototype

```
UE_API bool UEditorDialogLibrary::ShowObjectsDetailsView(const FText & Title,const TArray<UObject * > & InOutObjects,const FEditorDialogLibraryObjectDetailsViewOptions & Options=FEditorDialogLibraryObjectDetailsViewOptions ())
```

[Разбор связанной реализации](symbols-0170.md#sym-169248)

Комментарий исходника

```
Open a modal message box dialog containing a details view for inspecting / modifying multiples UObjects. 
@param Title 		The title of the created dialog window
@param InOutObjects 	Array of object instances which are supposed to be viewed
@param Options 		Optional settings to customize the look of the details view
@return The result of the users decision, true=Ok, false=Cancel, or false if running in unattended mode.
```

<a id="sym-169438"></a>

## UEditorFilterLibrary::ByClass

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorFilterLibrary.h, строка 45 · prototype

```
UE_API TArray<class UObject * > UEditorFilterLibrary::ByClass(const TArray<class UObject * > & TargetArray,TSubclassOf<class UObject> ObjectClass,EEditorScriptingFilterType FilterType=EEditorScriptingFilterType::Include)
```

[Разбор связанной реализации](symbols-0170.md#sym-169254)

Комментарий исходника

```
Filter the array based on the Object's class.
@param	TargetArray		Array of Object to filter. The array will not change.
@param	ObjectClass		The Class of the object.
@param	FilterType		Should include or not the array's item if it respects the condition.
@return	The filtered list.
```

<a id="sym-169439"></a>

## UEditorFilterLibrary::ByIDName

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorFilterLibrary.h, строка 58 · prototype

```
UE_API TArray<class UObject * > UEditorFilterLibrary::ByIDName(const TArray<class UObject * > & TargetArray,const FString & NameSubString,EEditorScriptingStringMatchType StringMatch=EEditorScriptingStringMatchType::Contains,EEditorScriptingFilterType FilterType=EEditorScriptingFilterType::Include)
```

[Разбор связанной реализации](symbols-0170.md#sym-169257)

Комментарий исходника

```
Filter the array based on the Object's ID name.
@param	TargetArray		Array of Object to filter. The array will not change.
@param	NameSubString	The text the Object's ID name.
@param	FilterType		Should include or not the array's item if it respects the condition.
@param	StringMatch		Contains the NameSubString OR matches with the wildcard *? OR exactly the same value.
@return	The filtered list.
```

<a id="sym-169440"></a>

## UEditorFilterLibrary::ByActorLabel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorFilterLibrary.h, строка 73 · prototype

```
UE_API TArray<class AActor * > UEditorFilterLibrary::ByActorLabel(const TArray<class AActor * > & TargetArray,const FString & NameSubString,EEditorScriptingStringMatchType StringMatch=EEditorScriptingStringMatchType::Contains,EEditorScriptingFilterType FilterType=EEditorScriptingFilterType::Include,bool bIgnoreCase=true)
```

[Разбор связанной реализации](symbols-0170.md#sym-169259)

Комментарий исходника

```
Filter the array based on the Actor's label (what we see in the editor)
@param	TargetArray		Array of Actor to filter. The array will not change.
@param	NameSubString	The text the Actor's Label.
@param	FilterType		Should include or not the array's item if it respects the condition.
@param	StringMatch		Contains the NameSubString OR matches with the wildcard *? OR exactly the same value.
@param	bIgnoreCase		Determines case sensitivity options for string comparisons.
@return	The filtered list.
```

<a id="sym-169441"></a>

## UEditorFilterLibrary::ByActorTag

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorFilterLibrary.h, строка 87 · prototype

```
UE_API TArray<class AActor * > UEditorFilterLibrary::ByActorTag(const TArray<class AActor * > & TargetArray,FName Tag,EEditorScriptingFilterType FilterType=EEditorScriptingFilterType::Include)
```

[Разбор связанной реализации](symbols-0170.md#sym-169261)

Комментарий исходника

```
Filter the array by Tag the Actor contains
@param	TargetArray		Array of Actor to filter. The array will not change.
@param	Tag				The exact name of the Tag the actor contains.
@param	FilterType		Should include or not the array's item if it respects the condition.
@return	The filtered list.
```

<a id="sym-169442"></a>

## UEditorFilterLibrary::ByLayer

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorFilterLibrary.h, строка 97 · prototype

```
UE_API TArray<class AActor * > UEditorFilterLibrary::ByLayer(const TArray<class AActor * > & TargetArray,FName LayerName,EEditorScriptingFilterType FilterType=EEditorScriptingFilterType::Include)
```

[Разбор связанной реализации](symbols-0170.md#sym-169263)

Комментарий исходника

```
Filter the array by Layer the Actor belongs to.
@param	TargetArray		Array of Actor to filter. The array will not change.
@param	LayerName		The exact name of the Layer the actor belongs to.
@param	FilterType		Should include or not the array's item if it respects the condition.
@return	The filtered list.
```

<a id="sym-169443"></a>

## UEditorFilterLibrary::ByLevelName

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorFilterLibrary.h, строка 107 · prototype

```
UE_API TArray<class AActor * > UEditorFilterLibrary::ByLevelName(const TArray<class AActor * > & TargetArray,FName LevelName,EEditorScriptingFilterType FilterType=EEditorScriptingFilterType::Include)
```

[Разбор связанной реализации](symbols-0170.md#sym-169265)

Комментарий исходника

```
Filter the array by Level the Actor belongs to.
@param	TargetArray		Array of Actor to filter. The array will not change.
@param	LevelName		The name of the Level the actor belongs to (same name as in the ContentBrowser).
@param	FilterType		Should include or not the array's item if it respects the condition.
@return	The filtered list.
```

<a id="sym-169444"></a>

## UEditorFilterLibrary::BySelection

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorFilterLibrary.h, строка 116 · prototype

```
UE_API TArray<class AActor * > UEditorFilterLibrary::BySelection(const TArray<class AActor * > & TargetArray,EEditorScriptingFilterType FilterType=EEditorScriptingFilterType::Include)
```

[Разбор связанной реализации](symbols-0170.md#sym-169267)

Комментарий исходника

```
Filter the array based on Object's selection.
@param	TargetArray		Array of Object to filter. The array will not change.
@param	FilterType		Should include or not the array's item if it respects the condition.
@return	The filtered list.
```

<a id="sym-169445"></a>

## FEditorScriptingJoinStaticMeshActorsOptions_Deprecated::FEditorScriptingJoinStaticMeshActorsOptions_Deprecated

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 19 · function

```
FEditorScriptingJoinStaticMeshActorsOptions_Deprecated::FEditorScriptingJoinStaticMeshActorsOptions_Deprecated()
```

AST · строки 19–22

```
20 Инициализирует — : bDestroySourceActors(true) , bRenameComponentsFromSource(true)
22 Пустое тело функции.
```

<a id="sym-169446"></a>

## FEditorScriptingMergeStaticMeshActorsOptions_Deprecated::FEditorScriptingMergeStaticMeshActorsOptions_Deprecated

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 42 · function

```
FEditorScriptingMergeStaticMeshActorsOptions_Deprecated::FEditorScriptingMergeStaticMeshActorsOptions_Deprecated()
```

AST · строки 42–44

```
43 Инициализирует — : bSpawnMergedActor(true)
44 Пустое тело функции.
```

<a id="sym-169447"></a>

## FEditorScriptingCreateProxyMeshActorOptions_Deprecated::FEditorScriptingCreateProxyMeshActorOptions_Deprecated

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 63 · function

```
FEditorScriptingCreateProxyMeshActorOptions_Deprecated::FEditorScriptingCreateProxyMeshActorOptions_Deprecated()
```

AST · строки 63–65

```
64 Инициализирует — : bSpawnMergedActor(true)
65 Пустое тело функции.
```

<a id="sym-169448"></a>

## UEditorLevelLibrary::GetAllLevelActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 95 · prototype

```
TArray<class AActor * > UEditorLevelLibrary::GetAllLevelActors()
```

[Разбор связанной реализации](symbols-0170.md#sym-169272)

Комментарий исходника

```
Find all loaded Actors in the world editor. Exclude actor that are pending kill, in PIE, PreviewEditor, ...
@return	List of found Actors
```

<a id="sym-169449"></a>

## UEditorLevelLibrary::GetAllLevelActorsComponents

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 103 · prototype

```
TArray<class UActorComponent * > UEditorLevelLibrary::GetAllLevelActorsComponents()
```

[Разбор связанной реализации](symbols-0170.md#sym-169273)

Комментарий исходника

```
Find all loaded ActorComponent own by an actor in the world editor. Exclude actor that are pending kill, in PIE, PreviewEditor, ...
@return	List of found ActorComponent
```

<a id="sym-169450"></a>

## UEditorLevelLibrary::GetSelectedLevelActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 112 · prototype

```
TArray<class AActor * > UEditorLevelLibrary::GetSelectedLevelActors()
```

[Разбор связанной реализации](symbols-0170.md#sym-169274)

Комментарий исходника

```
Find all loaded Actors that are selected in the world editor. Exclude actor that are pending kill, in PIE, PreviewEditor, ...
@param	ActorClass	Actor Class to find.
@return	List of found Actors
```

<a id="sym-169451"></a>

## UEditorLevelLibrary::SetSelectedLevelActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 120 · prototype

```
void UEditorLevelLibrary::SetSelectedLevelActors(const TArray<class AActor * > & ActorsToSelect)
```

[Разбор связанной реализации](symbols-0170.md#sym-169275)

Комментарий исходника

```
Clear the current world editor selection and select the provided actors. Exclude actor that are pending kill, in PIE, PreviewEditor, ...
@param	ActorsToSelect	Actor that should be selected in the world editor.
```

<a id="sym-169452"></a>

## UEditorLevelLibrary::PilotLevelActor

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 124 · prototype

```
void UEditorLevelLibrary::PilotLevelActor(AActor * ActorToPilot)
```

[Разбор связанной реализации](symbols-0170.md#sym-169276)

<a id="sym-169453"></a>

## UEditorLevelLibrary::EjectPilotLevelActor

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 128 · prototype

```
void UEditorLevelLibrary::EjectPilotLevelActor()
```

[Разбор связанной реализации](symbols-0170.md#sym-169277)

<a id="sym-169454"></a>

## UEditorLevelLibrary::EditorPlaySimulate

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 134 · prototype

```
void UEditorLevelLibrary::EditorPlaySimulate()
```

[Разбор связанной реализации](symbols-0170.md#sym-169285)

<a id="sym-169455"></a>

## UEditorLevelLibrary::EditorEndPlay

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 137 · prototype

```
void UEditorLevelLibrary::EditorEndPlay()
```

[Разбор связанной реализации](symbols-0170.md#sym-169286)

<a id="sym-169456"></a>

## UEditorLevelLibrary::EditorInvalidateViewports

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 141 · prototype

```
void UEditorLevelLibrary::EditorInvalidateViewports()
```

[Разбор связанной реализации](symbols-0170.md#sym-169287)

<a id="sym-169457"></a>

## UEditorLevelLibrary::ReplaceSelectedActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 148 · prototype

```
void UEditorLevelLibrary::ReplaceSelectedActors(const FString & InAssetPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169288)

Комментарий исходника

```
Replaces the selected Actors with the same number of a different kind of Actor using the specified factory to spawn the new Actors
note that only Location, Rotation, Drawscale, Drawscale3D, Tag, and Group are copied from the old Actors
```

<a id="sym-169458"></a>

## UEditorLevelLibrary::GetLevelViewportCameraInfo

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 161 · prototype

```
bool UEditorLevelLibrary::GetLevelViewportCameraInfo(FVector & CameraLocation,FRotator & CameraRotation)
```

[Разбор связанной реализации](symbols-0170.md#sym-169278)

Комментарий исходника

```
Gets information about the camera position for the primary level editor viewport.  In non-editor builds, these will be zeroed

@param	CameraLocation	(out) Current location of the level editing viewport camera, or zero if none found
@param	CameraRotation	(out) Current rotation of the level editing viewport camera, or zero if none found
@return	Whether or not we were able to get a camera for a level editing viewport
```

<a id="sym-169459"></a>

## UEditorLevelLibrary::SetLevelViewportCameraInfo

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 171 · prototype

```
void UEditorLevelLibrary::SetLevelViewportCameraInfo(FVector CameraLocation,FRotator CameraRotation)
```

[Разбор связанной реализации](symbols-0170.md#sym-169279)

Комментарий исходника

```
Sets information about the camera position for the primary level editor viewport.

@param	CameraLocation	Location the camera will be moved to.
@param	CameraRotation	Rotation the camera will be set to.
```

<a id="sym-169460"></a>

## UEditorLevelLibrary::ClearActorSelectionSet

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 176 · prototype

```
void UEditorLevelLibrary::ClearActorSelectionSet()
```

[Разбор связанной реализации](symbols-0170.md#sym-169280)

Комментарий исходника

```
Remove all actors from the selection set
```

<a id="sym-169461"></a>

## UEditorLevelLibrary::SelectNothing

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 181 · prototype

```
void UEditorLevelLibrary::SelectNothing()
```

[Разбор связанной реализации](symbols-0170.md#sym-169281)

Комментарий исходника

```
Selects nothing in the editor (another way to clear the selection)
```

<a id="sym-169462"></a>

## UEditorLevelLibrary::SetActorSelectionState

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 186 · prototype

```
void UEditorLevelLibrary::SetActorSelectionState(AActor * Actor,bool bShouldBeSelected)
```

[Разбор связанной реализации](symbols-0170.md#sym-169282)

Комментарий исходника

```
Set the selection state for the selected actor
```

<a id="sym-169463"></a>

## UEditorLevelLibrary::GetActorReference

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 195 · prototype

```
AActor * UEditorLevelLibrary::GetActorReference(FString PathToActor)
```

[Разбор связанной реализации](symbols-0170.md#sym-169283)

Комментарий исходника

```
Attempts to find the actor specified by PathToActor in the current editor world
@param	PathToActor	The path to the actor (e.g. PersistentLevel.PlayerStart)
@return	A reference to the actor, or none if it wasn't found
```

<a id="sym-169464"></a>

## UEditorLevelLibrary::EditorSetGameView

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 199 · prototype

```
void UEditorLevelLibrary::EditorSetGameView(bool bGameView)
```

[Разбор связанной реализации](symbols-0170.md#sym-169284)

<a id="sym-169465"></a>

## UEditorLevelLibrary::SpawnActorFromObject

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 210 · prototype

```
AActor * UEditorLevelLibrary::SpawnActorFromObject(class UObject * ObjectToUse,FVector Location,FRotator Rotation=FRotator::ZeroRotator,bool bTransient=false)
```

[Разбор связанной реализации](symbols-0170.md#sym-169289)

Комментарий исходника

```
Create an actor and place it in the world editor. The Actor can be created from a Factory, Archetype, Blueprint, Class or an Asset.
The actor will be created in the current level and will be selected.
@param	ObjectToUse		Asset to attempt to use for an actor to place.
@param	Location		Location of the new actor.
@return	The created actor.
```

<a id="sym-169466"></a>

## UEditorLevelLibrary::SpawnActorFromClass

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 221 · prototype

```
AActor * UEditorLevelLibrary::SpawnActorFromClass(TSubclassOf<class AActor> ActorClass,FVector Location,FRotator Rotation=FRotator::ZeroRotator,bool bTransient=false)
```

[Разбор связанной реализации](symbols-0170.md#sym-169290)

Комментарий исходника

```
Create an actor and place it in the world editor. Can be created from a Blueprint or a Class.
The actor will be created in the current level and will be selected.
@param	ActorClass		Asset to attempt to use for an actor to place.
@param	Location		Location of the new actor.
@return	The created actor.
```

<a id="sym-169467"></a>

## UEditorLevelLibrary::DestroyActor

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 230 · prototype

```
bool UEditorLevelLibrary::DestroyActor(class AActor * ActorToDestroy)
```

[Разбор связанной реализации](symbols-0170.md#sym-169291)

Комментарий исходника

```
Destroy the actor from the world editor. Notify the Editor that the actor got destroyed.
@param	ToDestroyActor	Actor to destroy.
@return	True if the operation succeePlugin is deprecated - Use ds.
```

<a id="sym-169468"></a>

## UEditorLevelLibrary::GetEditorWorld

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 238 · prototype

```
UWorld * UEditorLevelLibrary::GetEditorWorld()
```

[Разбор связанной реализации](symbols-0170.md#sym-169292)

Комментарий исходника

```
Find the World in the world editor. It can then be used as WorldContext by other libraries like GameplayStatics.
@return	The World used by the world editor.
```

<a id="sym-169469"></a>

## UEditorLevelLibrary::GetGameWorld

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 242 · prototype

```
UWorld * UEditorLevelLibrary::GetGameWorld()
```

[Разбор связанной реализации](symbols-0170.md#sym-169293)

<a id="sym-169470"></a>

## UEditorLevelLibrary::GetPIEWorlds

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 245 · prototype

```
TArray<UWorld * > UEditorLevelLibrary::GetPIEWorlds(bool bIncludeDedicatedServer)
```

[Разбор связанной реализации](symbols-0170.md#sym-169294)

<a id="sym-169471"></a>

## UEditorLevelLibrary::NewLevel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 256 · prototype

```
bool UEditorLevelLibrary::NewLevel(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169295)

Комментарий исходника

```
Close the current Persistent Level (without saving it). Create a new blank Level and save it. Load the new created level.
@param	AssetPath		Asset Path of where the level will be saved.
	ie. /Game/MyFolder/MyAsset
@return	True if the operation succeeds.
```

<a id="sym-169472"></a>

## UEditorLevelLibrary::NewLevelFromTemplate

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 268 · prototype

```
bool UEditorLevelLibrary::NewLevelFromTemplate(const FString & AssetPath,const FString & TemplateAssetPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169296)

Комментарий исходника

```
Close the current Persistent Level (without saving it). Create a new Level base on another level and save it. Load the new created level.
@param	AssetPath				Asset Path of where the level will be saved.
	ie. /Game/MyFolder/MyAsset
@param	TemplateAssetPath		Level to be used as Template.
	ie. /Game/MyFolder/MyAsset
@return	True if the operation succeeds.
```

<a id="sym-169473"></a>

## UEditorLevelLibrary::LoadLevel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 278 · prototype

```
bool UEditorLevelLibrary::LoadLevel(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169297)

Комментарий исходника

```
Close the current Persistent Level (without saving it). Loads the specified level.
@param	AssetPath				Asset Path of the level to be loaded.
	ie. /Game/MyFolder/MyAsset
@return	True if the operation succeeds.
```

<a id="sym-169474"></a>

## UEditorLevelLibrary::SaveCurrentLevel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 286 · prototype

```
bool UEditorLevelLibrary::SaveCurrentLevel()
```

[Разбор связанной реализации](symbols-0170.md#sym-169298)

Комментарий исходника

```
Saves the specified Level. Must already be saved at lease once to have a valid path.
@return	True if the operation succeeds.
```

<a id="sym-169475"></a>

## UEditorLevelLibrary::SaveAllDirtyLevels

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 294 · prototype

```
bool UEditorLevelLibrary::SaveAllDirtyLevels()
```

[Разбор связанной реализации](symbols-0170.md#sym-169299)

Комментарий исходника

```
Saves all Level currently loaded by the World Editor.
@return	True if the operation succeeds.
```

<a id="sym-169476"></a>

## UEditorLevelLibrary::SetCurrentLevelByName

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 304 · prototype

```
bool UEditorLevelLibrary::SetCurrentLevelByName(FName LevelName)
```

[Разбор связанной реализации](symbols-0170.md#sym-169300)

Комментарий исходника

```
Set the current level used by the world editor.
If more than one level shares the same name, the first one encounter of that level name will be used.
@param	LevelName	The name of the Level the actor belongs to (same name as in the ContentBrowser).
@return	True if the operation succeeds.
```

<a id="sym-169477"></a>

## UEditorLevelLibrary::ReplaceMeshComponentsMaterials

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 315 · prototype

```
void UEditorLevelLibrary::ReplaceMeshComponentsMaterials(const TArray<class UMeshComponent * > & MeshComponents,class UMaterialInterface * MaterialToBeReplaced,class UMaterialInterface * NewMaterial)
```

[Разбор связанной реализации](symbols-0170.md#sym-169301)

Комментарий исходника

```
Find the references of the material MaterialToReplaced on all the MeshComponents provided and replace it by NewMaterial.
@param	MeshComponents			List of MeshComponent to search from.
@param	MaterialToBeReplaced	Material we want to replace.
@param	NewMaterial				Material to replace MaterialToBeReplaced by.
```

<a id="sym-169478"></a>

## UEditorLevelLibrary::ReplaceMeshComponentsMaterialsOnActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 325 · prototype

```
void UEditorLevelLibrary::ReplaceMeshComponentsMaterialsOnActors(const TArray<class AActor * > & Actors,class UMaterialInterface * MaterialToBeReplaced,class UMaterialInterface * NewMaterial)
```

[Разбор связанной реализации](symbols-0170.md#sym-169302)

Комментарий исходника

```
Find the references of the material MaterialToReplaced on all the MeshComponents of all the Actors provided and replace it by NewMaterial.
@param	Actors					List of Actors to search from.
@param	MaterialToBeReplaced	Material we want to replace.
@param	NewMaterial				Material to replace MaterialToBeReplaced by.
```

<a id="sym-169479"></a>

## UEditorLevelLibrary::ReplaceMeshComponentsMeshes

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 336 · prototype

```
void UEditorLevelLibrary::ReplaceMeshComponentsMeshes(const TArray<class UStaticMeshComponent * > & MeshComponents,class UStaticMesh * MeshToBeReplaced,class UStaticMesh * NewMesh)
```

[Разбор связанной реализации](symbols-0170.md#sym-169303)

Комментарий исходника

```
Find the references of the mesh MeshToBeReplaced on all the MeshComponents provided and replace it by NewMesh.
The editor should not be in play in editor mode.
@param	MeshComponents			List of MeshComponent to search from.
@param	MeshToBeReplaced		Mesh we want to replace.
@param	NewMesh					Mesh to replace MeshToBeReplaced by.
```

<a id="sym-169480"></a>

## UEditorLevelLibrary::ReplaceMeshComponentsMeshesOnActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 346 · prototype

```
void UEditorLevelLibrary::ReplaceMeshComponentsMeshesOnActors(const TArray<class AActor * > & Actors,class UStaticMesh * MeshToBeReplaced,class UStaticMesh * NewMesh)
```

[Разбор связанной реализации](symbols-0170.md#sym-169304)

Комментарий исходника

```
Find the references of the mesh MeshToBeReplaced on all the MeshComponents of all the Actors provided and replace it by NewMesh.
@param	Actors					List of Actors to search from.
@param	MeshToBeReplaced		Mesh we want to replace.
@param	NewMesh					Mesh to replace MeshToBeReplaced by.
```

<a id="sym-169481"></a>

## UEditorLevelLibrary::ConvertActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 356 · prototype

```
TArray<class AActor * > UEditorLevelLibrary::ConvertActors(const TArray<class AActor * > & Actors,TSubclassOf<class AActor> ActorClass,const FString & StaticMeshPackagePath)
```

[Разбор связанной реализации](symbols-0170.md#sym-169305)

Комментарий исходника

```
Replace in the level all Actors provided with a new actor of type ActorClass. Destroy all Actors provided.
@param	Actors					List of Actors to replace.
@param	ActorClass				Class/Blueprint of the new actor that will be spawn.
@param	StaticMeshPackagePath	If the list contains Brushes and it is requested to change them to StaticMesh, StaticMeshPackagePath is the package path to where the StaticMesh will be created. ie. /Game/MyFolder/
```

<a id="sym-169482"></a>

## UEditorLevelLibrary::JoinStaticMeshActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 368 · prototype

```
class:AActor * UEditorLevelLibrary::JoinStaticMeshActors(const TArray<class AStaticMeshActor * > & ActorsToJoin,const FEditorScriptingJoinStaticMeshActorsOptions_Deprecated & JoinOptions)
```

[Разбор связанной реализации](symbols-0170.md#sym-169306)

Комментарий исходника

```
Create a new Actor in the level that contains a duplicate of all the Actors Static Meshes Component.
The ActorsToJoin need to be in the same Level.
This will have a low impact on performance but may help the edition by grouping the meshes under a single Actor.
@param	ActorsToJoin			List of Actors to join.
@param	JoinOptions				Options on how to join the actors.
@return The new created actor.
```

<a id="sym-169483"></a>

## UEditorLevelLibrary::MergeStaticMeshActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 380 · prototype

```
bool UEditorLevelLibrary::MergeStaticMeshActors(const TArray<class AStaticMeshActor * > & ActorsToMerge,const FEditorScriptingMergeStaticMeshActorsOptions_Deprecated & MergeOptions,class AStaticMeshActor * & OutMergedActor)
```

[Разбор связанной реализации](symbols-0170.md#sym-169307)

Комментарий исходника

```
Merge the meshes into a unique mesh with the provided StaticMeshActors. There are multiple options on how to merge the meshes and their materials.
The ActorsToMerge need to be in the same Level.
This may have a high impact on performance depending of the MeshMergingSettings options.
@param	ActorsToMerge			List of Actors to merge.
@param	MergeOptions			Options on how to merge the actors.
@param	OutMergedActor			The new created actor, if requested.
@return	if the operation is successful.
```

<a id="sym-169484"></a>

## UEditorLevelLibrary::CreateProxyMeshActor

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 390 · prototype

```
bool UEditorLevelLibrary::CreateProxyMeshActor(const TArray<class AStaticMeshActor * > & ActorsToMerge,const FEditorScriptingCreateProxyMeshActorOptions_Deprecated & MergeOptions,class AStaticMeshActor * & OutMergedActor)
```

[Разбор связанной реализации](symbols-0170.md#sym-169308)

Комментарий исходника

```
Build a proxy mesh actor that can replace a set of mesh actors.
@param   ActorsToMerge  List of actors to build a proxy for.
@param   MergeOptions
@param   OutMergedActor generated actor if requested
@return  Success of the proxy creation
```

<a id="sym-169485"></a>

## UEditorLevelLibrary::JoinStaticMeshActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 410 · prototype

```
class:AActor * UEditorLevelLibrary::JoinStaticMeshActors(const TArray<class AStaticMeshActor * > & ActorsToJoin,const FJoinStaticMeshActorsOptions & JoinOptions)
```

[Разбор связанной реализации](symbols-0170.md#sym-169309)

Комментарий исходника

```
Create a new Actor in the level that contains a duplicate of all the Actors Static Meshes Component.
The ActorsToJoin need to be in the same Level.
This will have a low impact on performance but may help the edition by grouping the meshes under a single Actor.
@param	ActorsToJoin			List of Actors to join.
@param	JoinOptions				Options on how to join the actors.
@return The new created actor.
```

<a id="sym-169486"></a>

## UEditorLevelLibrary::MergeStaticMeshActors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 423 · prototype

```
bool UEditorLevelLibrary::MergeStaticMeshActors(const TArray<class AStaticMeshActor * > & ActorsToMerge,const FMergeStaticMeshActorsOptions & MergeOptions,class AStaticMeshActor * & OutMergedActor)
```

[Разбор связанной реализации](symbols-0170.md#sym-169310)

Комментарий исходника

```
Merge the meshes into a unique mesh with the provided StaticMeshActors. There are multiple options on how to merge the meshes and their materials.
The ActorsToMerge need to be in the same Level.
This may have a high impact on performance depending of the MeshMergingSettings options.
@param	ActorsToMerge			List of Actors to merge.
@param	MergeOptions			Options on how to merge the actors.
@param	OutMergedActor			The new created actor, if requested.
@return	if the operation is successful.
```

<a id="sym-169487"></a>

## UEditorLevelLibrary::CreateProxyMeshActor

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h, строка 434 · prototype

```
bool UEditorLevelLibrary::CreateProxyMeshActor(const TArray<class AStaticMeshActor * > & ActorsToMerge,const FCreateProxyMeshActorOptions & MergeOptions,class AStaticMeshActor * & OutMergedActor)
```

[Разбор связанной реализации](symbols-0170.md#sym-169311)

Комментарий исходника

```
Build a proxy mesh actor that can replace a set of mesh actors.
@param   ActorsToMerge  List of actors to build a proxy for.
@param   MergeOptions
@param   OutMergedActor generated actor if requested
@return  Success of the proxy creation
```

<a id="sym-169488"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::RegenerateLOD

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorSkeletalMeshLibrary.h, строка 39 · prototype

```
UE_API bool UDEPRECATED_EditorSkeletalMeshLibrary::RegenerateLOD(USkeletalMesh * SkeletalMesh,int32 NewLODCount=0,bool bRegenerateEvenIfImported=false,bool bGenerateBaseLOD=false)
```

[Разбор связанной реализации](symbols-0170.md#sym-169343)

Комментарий исходника

```
Regenerate LODs of the mesh

@param SkeletalMesh	The mesh that will regenerate LOD
@param NewLODCount	Set valid value (>0) if you want to change LOD count.
					Otherwise, it will use the current LOD and regenerate
@param bRegenerateEvenIfImported	If this is true, it only regenerate even if this LOD was imported before
								If false, it will regenerate for only previously auto generated ones
@param bGenerateBaseLOD If this is true and there is some reduction data, the base LOD will be reduce according to the settings
@return	true if succeed. If mesh reduction is not available this will return false.
```

<a id="sym-169489"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::GetNumVerts

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorSkeletalMeshLibrary.h, строка 49 · prototype

```
UE_API int32 UDEPRECATED_EditorSkeletalMeshLibrary::GetNumVerts(USkeletalMesh * SkeletalMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0170.md#sym-169344)

Комментарий исходника

```
Get number of mesh vertices for an LOD of a Skeletal Mesh

@param SkeletalMesh		Mesh to get number of vertices from.
@param LODIndex			Index of the mesh LOD.
@return Number of vertices. Returns 0 if invalid mesh or LOD index.
```

<a id="sym-169490"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::RenameSocket

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorSkeletalMeshLibrary.h, строка 59 · prototype

```
UE_API bool UDEPRECATED_EditorSkeletalMeshLibrary::RenameSocket(USkeletalMesh * SkeletalMesh,FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-0170.md#sym-169345)

Комментарий исходника

```
Rename a socket within a skeleton
@param SkeletalMesh	The mesh inside which we are renaming a socket
@param OldName       The old name of the socket
@param NewName		The new name of the socket
@return true if the renaming succeeded.
```

<a id="sym-169491"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::GetLODCount

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorSkeletalMeshLibrary.h, строка 70 · prototype

```
UE_API int32 UDEPRECATED_EditorSkeletalMeshLibrary::GetLODCount(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0170.md#sym-169346)

Комментарий исходника

```
Retrieve the number of LOD contain in the specified skeletal mesh.

@param SkeletalMesh: The static mesh we import or re-import a LOD.

@return The LOD number.
```

<a id="sym-169492"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::ImportLOD

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorSkeletalMeshLibrary.h, строка 83 · prototype

```
UE_API int32 UDEPRECATED_EditorSkeletalMeshLibrary::ImportLOD(USkeletalMesh * BaseMesh,const int32 LODIndex,const FString & SourceFilename)
```

[Разбор связанной реализации](symbols-0170.md#sym-169347)

Комментарий исходника

```
Import or re-import a LOD into the specified base mesh. If the LOD do not exist it will import it and add it to the base static mesh. If the LOD already exist it will re-import the specified LOD.

@param BaseSkeletalMesh: The static mesh we import or re-import a LOD.
@param LODIndex: The index of the LOD to import or re-import. Valid value should be between 0 and the base skeletal mesh LOD number. Invalid value will return INDEX_NONE
@param SourceFilename: The fbx source filename. If we are re-importing an existing LOD, it can be empty in this case it will use the last import file. Otherwise it must be an existing fbx file.

@return The index of the LOD that was imported or re-imported. Will return INDEX_NONE if anything goes bad.
```

<a id="sym-169493"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::ReimportAllCustomLODs

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorSkeletalMeshLibrary.h, строка 94 · prototype

```
UE_API bool UDEPRECATED_EditorSkeletalMeshLibrary::ReimportAllCustomLODs(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0170.md#sym-169348)

Комментарий исходника

```
Re-import the specified skeletal mesh and all the custom LODs.

@param SkeletalMesh: is the skeletal mesh we import or re-import a LOD.

@return true if re-import works, false otherwise see log for explanation.
```

<a id="sym-169494"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::GetLodBuildSettings

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorSkeletalMeshLibrary.h, строка 104 · prototype

```
UE_API void UDEPRECATED_EditorSkeletalMeshLibrary::GetLodBuildSettings(const USkeletalMesh * SkeletalMesh,const int32 LodIndex,FSkeletalMeshBuildSettings & OutBuildOptions)
```

[Разбор связанной реализации](symbols-0170.md#sym-169349)

Комментарий исходника

```
Copy the build options with the specified LOD build settings.
@param SkeletalMesh - Mesh to process.
@param LodIndex - The LOD we get the reduction settings.
@param OutBuildOptions - The build settings where we copy the build options.
```

<a id="sym-169495"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::SetLodBuildSettings

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorSkeletalMeshLibrary.h, строка 114 · prototype

```
UE_API void UDEPRECATED_EditorSkeletalMeshLibrary::SetLodBuildSettings(USkeletalMesh * SkeletalMesh,const int32 LodIndex,const FSkeletalMeshBuildSettings & BuildOptions)
```

[Разбор связанной реализации](symbols-0170.md#sym-169350)

Комментарий исходника

```
Set the LOD build options for the specified LOD index.
@param SkeletalMesh - Mesh to process.
@param LodIndex - The LOD we will apply the build settings.
@param BuildOptions - The build settings we want to apply to the LOD.
```

<a id="sym-169496"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::RemoveLODs

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorSkeletalMeshLibrary.h, строка 126 · prototype

```
UE_API bool UDEPRECATED_EditorSkeletalMeshLibrary::RemoveLODs(USkeletalMesh * SkeletalMesh,TArray<int32> ToRemoveLODs)
```

[Разбор связанной реализации](symbols-0170.md#sym-169351)

Комментарий исходника

```
Remove all the specified LODs. This function will remove all the valid LODs in the list.
Valid LOD is any LOD greater then 0 that exist in the skeletalmesh. We cannot remove the base LOD 0.

@param SkeletalMesh	The mesh inside which we are renaming a socket
@param ToRemoveLODs	The LODs we need to remove
@return true if the successfully remove all the LODs. False otherwise, but evedn if it return false it
will have removed all valid LODs.
```

<a id="sym-169497"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::StripLODGeometry

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorSkeletalMeshLibrary.h, строка 139 · prototype

```
UE_API bool UDEPRECATED_EditorSkeletalMeshLibrary::StripLODGeometry(USkeletalMesh * SkeletalMesh,const int32 LODIndex,UTexture2D * TextureMask,const float Threshold)
```

[Разбор связанной реализации](symbols-0170.md#sym-169352)

Комментарий исходника

```
This function will strip all triangle in the specified LOD that don't have any UV area pointing on a black pixel in the TextureMask.
We use the UVChannel 0 to find the pixels in the texture.

@Param SkeletalMesh: The skeletalmesh we want to optimize
@Param LODIndex: The LOD we want to optimize
@Param TextureMask: The texture containing the stripping mask. non black pixel strip triangle, black pixel keep them.
@Param Threshold: The threshold we want when comparing the texture value with zero.
```

<a id="sym-169498"></a>

## UDEPRECATED_EditorSkeletalMeshLibrary::CreatePhysicsAsset

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorSkeletalMeshLibrary.h, строка 148 · prototype

```
UE_API UPhysicsAsset * UDEPRECATED_EditorSkeletalMeshLibrary::CreatePhysicsAsset(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0170.md#sym-169353)

Комментарий исходника

```
This function creates a PhysicsAsset for the given SkeletalMesh with the same settings as if it were created through FBX import

@Param SkeletalMesh: The SkeletalMesh we want to create the PhysicsAsset for
```

<a id="sym-169499"></a>

## FEditorScriptingMeshReductionSettings_Deprecated::FEditorScriptingMeshReductionSettings_Deprecated

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 21 · function

```
FEditorScriptingMeshReductionSettings_Deprecated::FEditorScriptingMeshReductionSettings_Deprecated()
```

AST · строки 21–24

```
22 Инициализирует — : PercentTriangles(0.5f) , ScreenSize(0.5f)
24 Пустое тело функции.
```

<a id="sym-169500"></a>

## FEditorScriptingMeshReductionOptions_Deprecated::FEditorScriptingMeshReductionOptions_Deprecated

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 41 · function

```
FEditorScriptingMeshReductionOptions_Deprecated::FEditorScriptingMeshReductionOptions_Deprecated()
```

AST · строки 41–43

```
42 Инициализирует — : bAutoComputeLODScreenSize(true)
43 Пустое тело функции.
```

<a id="sym-169501"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetLodsWithNotification

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 93 · prototype

```
UE_API int32 UDEPRECATED_EditorStaticMeshLibrary::SetLodsWithNotification(UStaticMesh * StaticMesh,const FEditorScriptingMeshReductionOptions_Deprecated & ReductionOptions,bool bApplyChanges)
```

[Разбор связанной реализации](symbols-0170.md#sym-169356)

Комментарий исходника

```
Remove then add LODs on a static mesh.
The static mesh must have at least LOD 0.
The LOD 0 of the static mesh is kept after removal.
The build settings of LOD 0 will be applied to all subsequent LODs.
@param	StaticMesh				Mesh to process.
@param	ReductionOptions		Options on how to generate LODs on the mesh.
@param	bApplyChanges				Indicates if change must be notified.
@return the number of LODs generated on the input mesh.
An negative value indicates that the reduction could not be performed. See log for explanation.
No action will be performed if ReductionOptions.ReductionSettings is empty
```

<a id="sym-169502"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetLods

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 99 · function

```
int32 UDEPRECATED_EditorStaticMeshLibrary::SetLods(UStaticMesh * StaticMesh,const FEditorScriptingMeshReductionOptions_Deprecated & ReductionOptions)
```

AST · строки 99–104

```
101 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
103 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->SetLods(StaticMesh, ConvertReductionOptions(ReductionOptions)) : -1
```

<a id="sym-169503"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetLodReductionSettings

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 114 · prototype

```
UE_API void UDEPRECATED_EditorStaticMeshLibrary::GetLodReductionSettings(const UStaticMesh * StaticMesh,const int32 LodIndex,FMeshReductionSettings & OutReductionOptions)
```

[Разбор связанной реализации](symbols-0170.md#sym-169357)

Комментарий исходника

```
Copy the reduction options with the specified LOD reduction settings.
@param StaticMesh - Mesh to process.
@param LodIndex - The LOD we get the reduction settings.
@param OutReductionOptions - The reduction settings where we copy the reduction options.
```

<a id="sym-169504"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetLodReductionSettings

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 124 · prototype

```
UE_API void UDEPRECATED_EditorStaticMeshLibrary::SetLodReductionSettings(UStaticMesh * StaticMesh,const int32 LodIndex,const FMeshReductionSettings & ReductionOptions)
```

[Разбор связанной реализации](symbols-0170.md#sym-169358)

Комментарий исходника

```
Set the LOD reduction for the specified LOD index.
@param StaticMesh - Mesh to process.
@param LodIndex - The LOD we will apply the reduction settings.
@param ReductionOptions - The reduction settings we want to apply to the LOD.
```

<a id="sym-169505"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetLodBuildSettings

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 134 · prototype

```
UE_API void UDEPRECATED_EditorStaticMeshLibrary::GetLodBuildSettings(const UStaticMesh * StaticMesh,const int32 LodIndex,FMeshBuildSettings & OutBuildOptions)
```

[Разбор связанной реализации](symbols-0170.md#sym-169359)

Комментарий исходника

```
Copy the build options with the specified LOD build settings.
@param StaticMesh - Mesh to process.
@param LodIndex - The LOD we get the reduction settings.
@param OutBuildOptions - The build settings where we copy the build options.
```

<a id="sym-169506"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetLodBuildSettings

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 144 · prototype

```
UE_API void UDEPRECATED_EditorStaticMeshLibrary::SetLodBuildSettings(UStaticMesh * StaticMesh,const int32 LodIndex,const FMeshBuildSettings & BuildOptions)
```

[Разбор связанной реализации](symbols-0170.md#sym-169360)

Комментарий исходника

```
Set the LOD build options for the specified LOD index.
@param StaticMesh - Mesh to process.
@param LodIndex - The LOD we will apply the build settings.
@param BuildOptions - The build settings we want to apply to the LOD.
```

<a id="sym-169507"></a>

## UDEPRECATED_EditorStaticMeshLibrary::ImportLOD

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 157 · prototype

```
UE_API int32 UDEPRECATED_EditorStaticMeshLibrary::ImportLOD(UStaticMesh * BaseStaticMesh,const int32 LODIndex,const FString & SourceFilename)
```

[Разбор связанной реализации](symbols-0170.md#sym-169361)

Комментарий исходника

```
Import or re-import a LOD into the specified base mesh. If the LOD do not exist it will import it and add it to the base static mesh. If the LOD already exist it will re-import the specified LOD.

@param BaseStaticMesh: The static mesh we import or re-import a LOD.
@param LODIndex: The index of the LOD to import or re-import. Valid value should be between 0 and the base static mesh LOD number. Invalid value will return INDEX_NONE
@param SourceFilename: The fbx source filename. If we are re-importing an existing LOD, it can be empty in this case it will use the last import file. Otherwise it must be an existing fbx file.

@return the index of the LOD that was imported or re-imported. Will return INDEX_NONE if anything goes bad.
```

<a id="sym-169508"></a>

## UDEPRECATED_EditorStaticMeshLibrary::ReimportAllCustomLODs

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 168 · prototype

```
UE_API bool UDEPRECATED_EditorStaticMeshLibrary::ReimportAllCustomLODs(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0170.md#sym-169362)

Комментарий исходника

```
Re-import all the custom LODs present in the specified static mesh.

@param StaticMesh: is the static mesh we import or re-import all LODs.

@return true if re-import all LODs works, false otherwise see log for explanation.
```

<a id="sym-169509"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetLodFromStaticMesh

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 183 · prototype

```
UE_API int32 UDEPRECATED_EditorStaticMeshLibrary::SetLodFromStaticMesh(UStaticMesh * DestinationStaticMesh,int32 DestinationLodIndex,UStaticMesh * SourceStaticMesh,int32 SourceLodIndex,bool bReuseExistingMaterialSlots)
```

[Разбор связанной реализации](symbols-0170.md#sym-169363)

Комментарий исходника

```
Adds or create a LOD at DestinationLodIndex using the geometry from SourceStaticMesh SourceLodIndex
@param	DestinationStaticMesh		The static mesh to set the LOD in.
@param	DestinationLodIndex			The index of the LOD to set.
@param	SourceStaticMesh			The static mesh to get the LOD from.
@param	SourceLodIndex				The index of the LOD to get.
@param	bReuseExistingMaterialSlots	If true, sections from SourceStaticMesh will be remapped to match the material slots of DestinationStaticMesh
when they have the same material assigned. If false, all material slots of SourceStaticMesh will be appended in DestinationStaticMesh.
@return	The index of the LOD that was set. It can be different than DestinationLodIndex if it wasn't a valid index.
		A negative value indicates that the LOD was not set. See log for explanation.
```

<a id="sym-169510"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetLodCount

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 193 · prototype

```
UE_API int32 UDEPRECATED_EditorStaticMeshLibrary::GetLodCount(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0170.md#sym-169364)

Комментарий исходника

```
Get number of LODs present on a static mesh.
@param	StaticMesh				Mesh to process.
@return the number of LODs present on the input mesh.
An negative value indicates that the command could not be executed. See log for explanation.
```

<a id="sym-169511"></a>

## UDEPRECATED_EditorStaticMeshLibrary::RemoveLods

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 202 · prototype

```
UE_API bool UDEPRECATED_EditorStaticMeshLibrary::RemoveLods(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0170.md#sym-169365)

Комментарий исходника

```
Remove LODs on a static mesh except LOD 0.
@param	StaticMesh			Mesh to remove LOD from.
@return A boolean indicating if the removal was successful, true, or not.
```

<a id="sym-169512"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetLodScreenSizes

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 211 · prototype

```
UE_API TArray<float> UDEPRECATED_EditorStaticMeshLibrary::GetLodScreenSizes(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0170.md#sym-169366)

Комментарий исходника

```
Get an array of LOD screen sizes for evaluation.
@param	StaticMesh			Mesh to process.
@return array of LOD screen sizes.
```

<a id="sym-169513"></a>

## UDEPRECATED_EditorStaticMeshLibrary::AddSimpleCollisionsWithNotification

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 224 · prototype

```
UE_API int32 UDEPRECATED_EditorStaticMeshLibrary::AddSimpleCollisionsWithNotification(UStaticMesh * StaticMesh,const EScriptingCollisionShapeType_Deprecated ShapeType,bool bApplyChanges)
```

[Разбор связанной реализации](symbols-0170.md#sym-169367)

Комментарий исходника

```
Add simple collisions to a static mesh.
This method replicates what is done when invoking menu entries "Collision > Add [...] Simplified Collision" in the Mesh Editor.
@param	StaticMesh			Mesh to generate simple collision for.
@param	ShapeType			Options on which simple collision to add to the mesh.
@param	bApplyChanges		Indicates if changes must be apply or not.
@return An integer indicating the index of the collision newly created.
A negative value indicates the addition failed.
```

<a id="sym-169514"></a>

## UDEPRECATED_EditorStaticMeshLibrary::AddSimpleCollisions

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 230 · function

```
int32 UDEPRECATED_EditorStaticMeshLibrary::AddSimpleCollisions(UStaticMesh * StaticMesh,const EScriptingCollisionShapeType_Deprecated ShapeType)
```

AST · строки 230–235

```
232 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
234 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->AddSimpleCollisions(StaticMesh, ConvertCollisionShape(ShapeType)) : INDEX_NONE
```

<a id="sym-169515"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetSimpleCollisionCount

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 245 · prototype

```
UE_API int32 UDEPRECATED_EditorStaticMeshLibrary::GetSimpleCollisionCount(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0170.md#sym-169368)

Комментарий исходника

```
Get number of simple collisions present on a static mesh.
@param	StaticMesh				Mesh to query on.
@return An integer representing the number of simple collisions on the input static mesh.
An negative value indicates that the command could not be executed. See log for explanation.
```

<a id="sym-169516"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetCollisionComplexity

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 254 · prototype

```
UE_API TEnumAsByte<ECollisionTraceFlag> UDEPRECATED_EditorStaticMeshLibrary::GetCollisionComplexity(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0170.md#sym-169369)

Комментарий исходника

```
Get the Collision Trace behavior of a static mesh
@param	StaticMesh				Mesh to query on.
@return the Collision Trace behavior.
```

<a id="sym-169517"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetConvexCollisionCount

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 264 · prototype

```
UE_API int32 UDEPRECATED_EditorStaticMeshLibrary::GetConvexCollisionCount(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0170.md#sym-169370)

Комментарий исходника

```
Get number of convex collisions present on a static mesh.
@param	StaticMesh				Mesh to query on.
@return An integer representing the number of convex collisions on the input static mesh.
An negative value indicates that the command could not be executed. See log for explanation.
```

<a id="sym-169518"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetConvexDecompositionCollisionsWithNotification

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 279 · prototype

```
UE_API bool UDEPRECATED_EditorStaticMeshLibrary::SetConvexDecompositionCollisionsWithNotification(UStaticMesh * StaticMesh,int32 HullCount,int32 MaxHullVerts,int32 HullPrecision,bool bApplyChanges)
```

[Разбор связанной реализации](symbols-0170.md#sym-169372)

Комментарий исходника

```
Add a convex collision to a static mesh.
Any existing collisions will be removed from the static mesh.
This method replicates what is done when invoking menu entry "Collision > Auto Convex Collision" in the Mesh Editor.
@param	StaticMesh				Static mesh to add convex collision on.
@param	HullCount				Maximum number of convex pieces that will be created. Must be positive.
@param	MaxHullVerts			Maximum number of vertices allowed for any generated convex hull.
@param	HullPrecision			Number of voxels to use when generating collision. Must be positive.
@param	bApplyChanges			Indicates if changes must be apply or not.
@return A boolean indicating if the addition was successful or not.
```

<a id="sym-169519"></a>

## UDEPRECATED_EditorStaticMeshLibrary::BulkSetConvexDecompositionCollisionsWithNotification

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 294 · prototype

```
UE_API bool UDEPRECATED_EditorStaticMeshLibrary::BulkSetConvexDecompositionCollisionsWithNotification(const TArray<UStaticMesh * > & StaticMeshes,int32 HullCount,int32 MaxHullVerts,int32 HullPrecision,bool bApplyChanges)
```

[Разбор связанной реализации](symbols-0170.md#sym-169371)

Комментарий исходника

```
Compute convex collisions for a set of static meshes.
Any existing collisions will be removed from the static meshes.
This method replicates what is done when invoking menu entry "Collision > Auto Convex Collision" in the Mesh Editor.
@param	StaticMeshes			Set of Static mesh to add convex collision on.
@param	HullCount				Maximum number of convex pieces that will be created. Must be positive.
@param	MaxHullVerts			Maximum number of vertices allowed for any generated convex hull.
@param	HullPrecision			Number of voxels to use when generating collision. Must be positive.
@param	bApplyChanges			Indicates if changes must be apply or not.
@return A boolean indicating if the addition was successful or not.
```

<a id="sym-169520"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetConvexDecompositionCollisions

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 301 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::SetConvexDecompositionCollisions(UStaticMesh * StaticMesh,int32 HullCount,int32 MaxHullVerts,int32 HullPrecision)
```

AST · строки 301–306

```
303 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
305 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->SetConvexDecompositionCollisions(StaticMesh, HullCount, MaxHullVerts, HullPrecision) : false
```

<a id="sym-169521"></a>

## UDEPRECATED_EditorStaticMeshLibrary::BulkSetConvexDecompositionCollisions

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 313 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::BulkSetConvexDecompositionCollisions(const TArray<UStaticMesh * > & StaticMeshes,int32 HullCount,int32 MaxHullVerts,int32 HullPrecision)
```

AST · строки 313–318

```
315 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
317 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->BulkSetConvexDecompositionCollisions(StaticMeshes, HullCount, MaxHullVerts, HullPrecision) : false
```

<a id="sym-169522"></a>

## UDEPRECATED_EditorStaticMeshLibrary::RemoveCollisionsWithNotification

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 329 · prototype

```
UE_API bool UDEPRECATED_EditorStaticMeshLibrary::RemoveCollisionsWithNotification(UStaticMesh * StaticMesh,bool bApplyChanges)
```

[Разбор связанной реализации](symbols-0170.md#sym-169373)

Комментарий исходника

```
Remove collisions from a static mesh.
This method replicates what is done when invoking menu entries "Collision > Remove Collision" in the Mesh Editor.
@param	StaticMesh			Static mesh to remove collisions from.
@param	bApplyChanges		Indicates if changes must be apply or not.
@return A boolean indicating if the removal was successful or not.
```

<a id="sym-169523"></a>

## UDEPRECATED_EditorStaticMeshLibrary::RemoveCollisions

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 336 · function

```
bool UDEPRECATED_EditorStaticMeshLibrary::RemoveCollisions(UStaticMesh * StaticMesh)
```

AST · строки 336–341

```
338 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
340 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->RemoveCollisions(StaticMesh) : false
```

<a id="sym-169524"></a>

## UDEPRECATED_EditorStaticMeshLibrary::EnableSectionCollision

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 352 · prototype

```
UE_API void UDEPRECATED_EditorStaticMeshLibrary::EnableSectionCollision(UStaticMesh * StaticMesh,bool bCollisionEnabled,int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0170.md#sym-169374)

Комментарий исходника

```
Enables/disables mesh section collision for a specific LOD.
@param	StaticMesh			Static mesh to Enables/disables collisions from.
@param	bCollisionEnabled	If the collision is enabled or not.
@param	LODIndex			Index of the StaticMesh LOD.
@param	SectionIndex		Index of the StaticMesh Section.
```

<a id="sym-169525"></a>

## UDEPRECATED_EditorStaticMeshLibrary::IsSectionCollisionEnabled

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 363 · prototype

```
UE_API bool UDEPRECATED_EditorStaticMeshLibrary::IsSectionCollisionEnabled(UStaticMesh * StaticMesh,int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0170.md#sym-169375)

Комментарий исходника

```
Checks if a specific LOD mesh section has collision.
@param	StaticMesh			Static mesh to remove collisions from.
@param	LODIndex			Index of the StaticMesh LOD.
@param	SectionIndex		Index of the StaticMesh Section.
@return True if the collision is enabled for the specified LOD of the StaticMesh section.
```

<a id="sym-169526"></a>

## UDEPRECATED_EditorStaticMeshLibrary::EnableSectionCastShadow

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 376 · prototype

```
UE_API void UDEPRECATED_EditorStaticMeshLibrary::EnableSectionCastShadow(UStaticMesh * StaticMesh,bool bCastShadow,int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0170.md#sym-169376)

Комментарий исходника

```
Enables/disables mesh section shadow casting for a specific LOD.
@param	StaticMesh			Static mesh to Enables/disables shadow casting from.
@param	bCastShadow			If the section should cast shadow.
@param	LODIndex			Index of the StaticMesh LOD.
@param	SectionIndex		Index of the StaticMesh Section.
```

<a id="sym-169527"></a>

## UDEPRECATED_EditorStaticMeshLibrary::HasVertexColors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 381 · prototype

```
UE_API bool UDEPRECATED_EditorStaticMeshLibrary::HasVertexColors(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0170.md#sym-169377)

Комментарий исходника

```
Check whether a static mesh has vertex colors
```

<a id="sym-169528"></a>

## UDEPRECATED_EditorStaticMeshLibrary::HasInstanceVertexColors

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 386 · prototype

```
UE_API bool UDEPRECATED_EditorStaticMeshLibrary::HasInstanceVertexColors(UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-0170.md#sym-169378)

Комментарий исходника

```
Check whether a static mesh component has vertex colors
```

<a id="sym-169529"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetGenerateLightmapUVs

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 391 · prototype

```
UE_API bool UDEPRECATED_EditorStaticMeshLibrary::SetGenerateLightmapUVs(UStaticMesh * StaticMesh,bool bGenerateLightmapUVs)
```

[Разбор связанной реализации](symbols-0170.md#sym-169379)

Комментарий исходника

```
Set Generate Lightmap UVs for StaticMesh
```

<a id="sym-169530"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetNumberVerts

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 396 · prototype

```
UE_API int32 UDEPRECATED_EditorStaticMeshLibrary::GetNumberVerts(UStaticMesh * StaticMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0170.md#sym-169380)

Комментарий исходника

```
Get number of StaticMesh verts for an LOD
```

<a id="sym-169531"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetNumberMaterials

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 401 · prototype

```
UE_API int32 UDEPRECATED_EditorStaticMeshLibrary::GetNumberMaterials(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0170.md#sym-169381)

Комментарий исходника

```
Get number of Materials for a StaticMesh
```

<a id="sym-169532"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetAllowCPUAccess

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 406 · prototype

```
UE_API void UDEPRECATED_EditorStaticMeshLibrary::SetAllowCPUAccess(UStaticMesh * StaticMesh,bool bAllowCPUAccess)
```

[Разбор связанной реализации](symbols-0170.md#sym-169382)

Комментарий исходника

```
Sets StaticMeshFlag bAllowCPUAccess
```

<a id="sym-169533"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GetNumUVChannels

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 418 · prototype

```
UE_API int32 UDEPRECATED_EditorStaticMeshLibrary::GetNumUVChannels(UStaticMesh * StaticMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0170.md#sym-169383)

Комментарий исходника

```
Returns the number of UV channels for the given LOD of a StaticMesh.
@param	StaticMesh			Static mesh to query.
@param	LODIndex			Index of the StaticMesh LOD.
@return the number of UV channels.
```

<a id="sym-169534"></a>

## UDEPRECATED_EditorStaticMeshLibrary::AddUVChannel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 428 · prototype

```
UE_API bool UDEPRECATED_EditorStaticMeshLibrary::AddUVChannel(UStaticMesh * StaticMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0170.md#sym-169384)

Комментарий исходника

```
Adds an empty UV channel at the end of the existing channels on the given LOD of a StaticMesh.
@param	StaticMesh			Static mesh on which to add a UV channel.
@param	LODIndex			Index of the StaticMesh LOD.
@return true if a UV channel was added.
```

<a id="sym-169535"></a>

## UDEPRECATED_EditorStaticMeshLibrary::InsertUVChannel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 439 · prototype

```
UE_API bool UDEPRECATED_EditorStaticMeshLibrary::InsertUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex)
```

[Разбор связанной реализации](symbols-0170.md#sym-169385)

Комментарий исходника

```
Inserts an empty UV channel at the specified channel index on the given LOD of a StaticMesh.
@param	StaticMesh			Static mesh on which to insert a UV channel.
@param	LODIndex			Index of the StaticMesh LOD.
@param	UVChannelIndex		Index where to insert the UV channel.
@return true if a UV channel was added.
```

<a id="sym-169536"></a>

## UDEPRECATED_EditorStaticMeshLibrary::RemoveUVChannel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 450 · prototype

```
UE_API bool UDEPRECATED_EditorStaticMeshLibrary::RemoveUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex)
```

[Разбор связанной реализации](symbols-0170.md#sym-169386)

Комментарий исходника

```
Removes the UV channel at the specified channel index on the given LOD of a StaticMesh.
@param	StaticMesh			Static mesh on which to remove the UV channel.
@param	LODIndex			Index of the StaticMesh LOD.
@param	UVChannelIndex		Index where to remove the UV channel.
@return true if the UV channel was removed.
```

<a id="sym-169537"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GeneratePlanarUVChannel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 464 · prototype

```
UE_API bool UDEPRECATED_EditorStaticMeshLibrary::GeneratePlanarUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex,const FVector & Position,const FRotator & Orientation,const FVector2D & Tiling)
```

[Разбор связанной реализации](symbols-0170.md#sym-169387)

Комментарий исходника

```
Generates planar UV mapping in the specified UV channel on the given LOD of a StaticMesh.
@param	StaticMesh			Static mesh on which to generate the UV mapping.
@param	LODIndex			Index of the StaticMesh LOD.
@param	UVChannelIndex		Channel where to save the UV mapping.
@param	Position			Position of the center of the projection gizmo.
@param	Orientation			Rotation to apply to the projection gizmo.
@param	Tiling				The UV tiling to use to generate the UV mapping.
@return true if the UV mapping was generated.
```

<a id="sym-169538"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GenerateCylindricalUVChannel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 478 · prototype

```
UE_API bool UDEPRECATED_EditorStaticMeshLibrary::GenerateCylindricalUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex,const FVector & Position,const FRotator & Orientation,const FVector2D & Tiling)
```

[Разбор связанной реализации](symbols-0170.md#sym-169388)

Комментарий исходника

```
Generates cylindrical UV mapping in the specified UV channel on the given LOD of a StaticMesh.
@param	StaticMesh			Static mesh on which to generate the UV mapping.
@param	LODIndex			Index of the StaticMesh LOD.
@param	UVChannelIndex		Channel where to save the UV mapping.
@param	Position			Position of the center of the projection gizmo.
@param	Orientation			Rotation to apply to the projection gizmo.
@param	Tiling				The UV tiling to use to generate the UV mapping.
@return true if the UV mapping was generated.
```

<a id="sym-169539"></a>

## UDEPRECATED_EditorStaticMeshLibrary::GenerateBoxUVChannel

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 492 · prototype

```
UE_API bool UDEPRECATED_EditorStaticMeshLibrary::GenerateBoxUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex,const FVector & Position,const FRotator & Orientation,const FVector & Size)
```

[Разбор связанной реализации](symbols-0170.md#sym-169389)

Комментарий исходника

```
Generates box UV mapping in the specified UV channel on the given LOD of a StaticMesh.
@param	StaticMesh			Static mesh on which to generate the UV mapping.
@param	LODIndex			Index of the StaticMesh LOD.
@param	UVChannelIndex		Channel where to save the UV mapping.
@param	Position			Position of the center of the projection gizmo.
@param	Orientation			Rotation to apply to the projection gizmo.
@param	Size				The size of the box projection gizmo.
@return true if the UV mapping was generated.
```

<a id="sym-169540"></a>

## UDEPRECATED_EditorStaticMeshLibrary::ConvertReductionOptions

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 495 · prototype

```
UE_API FStaticMeshReductionOptions UDEPRECATED_EditorStaticMeshLibrary::ConvertReductionOptions(const FEditorScriptingMeshReductionOptions_Deprecated & ReductionOptions)
```

[Разбор связанной реализации](symbols-0170.md#sym-169354)

Комментарий исходника

```
Converts the deprecated FEditorScriptingMeshReductionOptions to the new FStaticMeshReductionOptions
```

<a id="sym-169541"></a>

## UDEPRECATED_EditorStaticMeshLibrary::ConvertCollisionShape

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 498 · prototype

```
UE_API EScriptCollisionShapeType UDEPRECATED_EditorStaticMeshLibrary::ConvertCollisionShape(const EScriptingCollisionShapeType_Deprecated & CollisionShape)
```

[Разбор связанной реализации](symbols-0170.md#sym-169355)

Комментарий исходника

```
Converts the deprecated EScriptingCollisionShapeType_Deprecated to the new EScriptCollisionShapeType
```

<a id="sym-169542"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetLodsWithNotification

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 510 · prototype

```
UE_API int32 UDEPRECATED_EditorStaticMeshLibrary::SetLodsWithNotification(UStaticMesh * StaticMesh,const FStaticMeshReductionOptions & ReductionOptions,bool bApplyChanges)
```

[Разбор связанной реализации](symbols-0170.md#sym-169390)

<a id="sym-169543"></a>

## UDEPRECATED_EditorStaticMeshLibrary::SetLods

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 517 · function

```
int32 UDEPRECATED_EditorStaticMeshLibrary::SetLods(UStaticMesh * StaticMesh,const FStaticMeshReductionOptions & ReductionOptions)
```

AST · строки 517–522

```
519 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
521 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->SetLods(StaticMesh, ReductionOptions) : -1
```

<a id="sym-169544"></a>

## UDEPRECATED_EditorStaticMeshLibrary::AddSimpleCollisionsWithNotification

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 526 · prototype

```
UE_API int32 UDEPRECATED_EditorStaticMeshLibrary::AddSimpleCollisionsWithNotification(UStaticMesh * StaticMesh,const EScriptCollisionShapeType ShapeType,bool bApplyChanges)
```

[Разбор связанной реализации](symbols-0170.md#sym-169391)

<a id="sym-169545"></a>

## UDEPRECATED_EditorStaticMeshLibrary::AddSimpleCollisions

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorStaticMeshLibrary.h, строка 533 · function

```
int32 UDEPRECATED_EditorStaticMeshLibrary::AddSimpleCollisions(UStaticMesh * StaticMesh,const EScriptCollisionShapeType ShapeType)
```

AST · строки 533–538

```
535 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
537 Возвращает StaticMeshEditorSubsystem ? StaticMeshEditorSubsystem->AddSimpleCollisions(StaticMesh, ShapeType) : INDEX_NONE
```

<a id="sym-169546"></a>

## FEditorSysConfigAssistantModule::FEditorSysConfigAssistantModule

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantModule.cpp, строка 26 · prototype

```
FEditorSysConfigAssistantModule::FEditorSysConfigAssistantModule()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-169547"></a>

## FEditorSysConfigAssistantModule::~FEditorSysConfigAssistantModule

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantModule.cpp, строка 27 · prototype

```
FEditorSysConfigAssistantModule::~FEditorSysConfigAssistantModule()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-169548"></a>

## FEditorSysConfigAssistantModule::StartupModule

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantModule.cpp, строка 30 · prototype

```
void FEditorSysConfigAssistantModule::StartupModule()
```

[Разбор связанной реализации](symbols-0170.md#sym-169553)

Комментарий исходника

```
~Begin IModuleInterface
```

<a id="sym-169549"></a>

## FEditorSysConfigAssistantModule::ShutdownModule

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantModule.cpp, строка 31 · prototype

```
void FEditorSysConfigAssistantModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0170.md#sym-169554)

<a id="sym-169550"></a>

## FEditorSysConfigAssistantModule::CanShowSystemConfigAssistant

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantModule.cpp, строка 34 · prototype

```
bool FEditorSysConfigAssistantModule::CanShowSystemConfigAssistant()
```

[Разбор связанной реализации](symbols-0170.md#sym-169555)

<a id="sym-169551"></a>

## FEditorSysConfigAssistantModule::ShowSystemConfigAssistant

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantModule.cpp, строка 35 · prototype

```
void FEditorSysConfigAssistantModule::ShowSystemConfigAssistant()
```

[Разбор связанной реализации](symbols-0170.md#sym-169556)

<a id="sym-169552"></a>

## SpawnEditorSysConfigAssistantTab

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantModule.cpp, строка 43 · function

```
TSharedRef<SDockTab> SpawnEditorSysConfigAssistantTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 43–51

```
45 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
48 Вызывает DockTab->SetContent(SNew(SEditorSysConfigAssistant, DockTab, SpawnTabArgs.GetOwnerWindow()))
50 Возвращает DockTab
```

<a id="sym-169553"></a>

## FEditorSysConfigAssistantModule::StartupModule

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantModule.cpp, строка 53 · function

```
void FEditorSysConfigAssistantModule::StartupModule()
```

AST · строки 53–65

```
55 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(EditorSysConfigAssistantTabName, FOnSpawnTab::CreateStatic(&SpawnEditorSysConfigAssistantTab)) .SetDisplayName(NSLOCTEXT("EditorSysConfigAssistant", "EditorSysConfigAssistantTabTitle", "System Config")) .SetTooltipText(NSLOCTEXT("EditorSysConfigAssistant", "EditorSysConfigAssistantTooltipText", "Open the System Config Assistant.")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorPreferences.TabIcon")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory())
61 Ветка препроцессора — #if PLATFORM_WINDOWS
62   Вызывает IModularFeatures::Get().RegisterModularFeature(LastAccessTimeFeature.GetModularFeatureName(), &LastAccessTimeFeature)
63   Вызывает IModularFeatures::Get().RegisterModularFeature(USNJournalFeature.GetModularFeatureName(), &USNJournalFeature)
```

<a id="sym-169554"></a>

## FEditorSysConfigAssistantModule::ShutdownModule

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantModule.cpp, строка 67 · function

```
void FEditorSysConfigAssistantModule::ShutdownModule()
```

AST · строки 67–73

```
69 Ветка препроцессора — #if PLATFORM_WINDOWS
70   Вызывает IModularFeatures::Get().UnregisterModularFeature(USNJournalFeature.GetModularFeatureName(), &USNJournalFeature)
71   Вызывает IModularFeatures::Get().UnregisterModularFeature(LastAccessTimeFeature.GetModularFeatureName(), &LastAccessTimeFeature)
```

<a id="sym-169555"></a>

## FEditorSysConfigAssistantModule::CanShowSystemConfigAssistant

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantModule.cpp, строка 75 · function

```
bool FEditorSysConfigAssistantModule::CanShowSystemConfigAssistant()
```

AST · строки 75–78

```
77 Возвращает FGlobalTabmanager::Get()->GetTabPermissionList()->PassesFilter(EditorSysConfigAssistantTabName)
```

<a id="sym-169556"></a>

## FEditorSysConfigAssistantModule::ShowSystemConfigAssistant

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantModule.cpp, строка 80 · function

```
void FEditorSysConfigAssistantModule::ShowSystemConfigAssistant()
```

AST · строки 80–83

```
82 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(EditorSysConfigAssistantTabName)
```

<a id="sym-169557"></a>

## IsUsingCookedEditorContent

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 35 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END bool IsUsingCookedEditorContent()
```

AST · строки 35–38

```
37 Возвращает FPaths::FileExists(*FPaths::Combine(FPaths::ProjectDir(), TEXT("EditorClientAssetRegistry.bin")))
```

<a id="sym-169558"></a>

## UEditorSysConfigAssistantSubsystem::ShouldCreateSubsystem

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 40 · function

```
bool UEditorSysConfigAssistantSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 40–52

```
42 Ветка препроцессора — #if IS_PROGRAM || !WITH_EDITOR
43   Возвращает false
46 Если (FApp::IsUnattended() || IsRunningCommandlet() || GIsRunningUnattendedScript || IsUsingCookedEditorContent() || !FSlateApplication::IsInitialized())
48   Возвращает false
51 Возвращает Super::ShouldCreateSubsystem(Outer)
```

<a id="sym-169559"></a>

## UEditorSysConfigAssistantSubsystem::Initialize

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 54 · function

```
void UEditorSysConfigAssistantSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 54–59

```
56 Вызывает Super::Initialize(Collection)
58 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.AddUObject(this,&UEditorSysConfigAssistantSubsystem::HandleAssistantInitializationEvent)
```

<a id="sym-169560"></a>

## UEditorSysConfigAssistantSubsystem::Deinitialize

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 61 · function

```
void UEditorSysConfigAssistantSubsystem::Deinitialize()
```

AST · строки 61–69

```
63 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.RemoveAll(this)
64 Вызывает Super::Deinitialize()
66 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
67 Вызывает ModularFeatures.OnModularFeatureRegistered().RemoveAll(this)
68 Вызывает ModularFeatures.OnModularFeatureUnregistered().RemoveAll(this)
```

<a id="sym-169561"></a>

## UEditorSysConfigAssistantSubsystem::HandleModularFeatureRegistered

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 71 · function

```
void UEditorSysConfigAssistantSubsystem::HandleModularFeatureRegistered(const FName & InFeatureName,IModularFeature * InFeature)
```

AST · строки 71–78

```
73 Если (InFeatureName == IEditorSysConfigFeature::GetModularFeatureName())
75   Объявляет — IEditorSysConfigFeature* NewSysConfigFeature = static_cast<IEditorSysConfigFeature*>(InFeature);
76   Вызывает NewSysConfigFeature->StartSystemCheck()
```

<a id="sym-169562"></a>

## UEditorSysConfigAssistantSubsystem::HandleModularFeatureUnregistered

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 80 · function

```
void UEditorSysConfigAssistantSubsystem::HandleModularFeatureUnregistered(const FName & InFeatureName,IModularFeature * InFeature)
```

AST · строки 80–91

```
82 Если (InFeatureName == IEditorSysConfigFeature::GetModularFeatureName())
84   Объявляет — IEditorSysConfigFeature* RemovedSysConfigFeature = static_cast<IEditorSysConfigFeature*>(InFeature);
85   Объявляет — FWriteScopeLock _(IssuesLock);
86   Вызывает Issues.RemoveAll([RemovedSysConfigFeature](const TSharedPtr<FEditorSysConfigIssue>& Issue) { return Issue->Feature == RemovedSysConfigFeature; })
```

<a id="sym-169563"></a>

## UEditorSysConfigAssistantSubsystem::HandleModularFeatureUnregistered::__anonb50e3ff60102

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 87 · function

```
UEditorSysConfigAssistantSubsystem::HandleModularFeatureUnregistered::__anonb50e3ff60102(const TSharedPtr<FEditorSysConfigIssue>& Issue)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [RemovedSysConfigFeature]
88 Возвращает Issue->Feature == RemovedSysConfigFeature
```

<a id="sym-169564"></a>

## UEditorSysConfigAssistantSubsystem::HandleAssistantInitializationEvent

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 93 · function

```
void UEditorSysConfigAssistantSubsystem::HandleAssistantInitializationEvent()
```

AST · строки 93–108

```
95 Если (IEditorSysConfigAssistantModule::Get().CanShowSystemConfigAssistant())
97   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
98   Объявляет — IModularFeatures::FScopedLockModularFeatureList LockModularFeatureList;
99   Объявляет — TArray<IEditorSysConfigFeature*> SysConfigFeatures = IModularFeatures::Get().GetModularFeatureImplementations<IEditorSysConfigFeature>(IEditorSysConfigFeature::GetModularFeatureName());
100   Перебор — for (IEditorSysConfigFeature* SysConfigFeature : SysConfigFeatures)
102     Вызывает SysConfigFeature->StartSystemCheck()
105   Вызывает ModularFeatures.OnModularFeatureRegistered().AddUObject(this, &UEditorSysConfigAssistantSubsystem::HandleModularFeatureRegistered)
106   Вызывает ModularFeatures.OnModularFeatureUnregistered().AddUObject(this, &UEditorSysConfigAssistantSubsystem::HandleModularFeatureUnregistered)
```

<a id="sym-169565"></a>

## UEditorSysConfigAssistantSubsystem::NotifySystemConfigIssues

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 110 · function

```
void UEditorSysConfigAssistantSubsystem::NotifySystemConfigIssues()
```

AST · строки 110–140

```
112 Вызывает check(IsInGameThread())
114 Объявляет — UEditorSysConfigAssistantSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorSysConfigAssistantSubsystem>();
115 Если (!Subsystem)
117   Завершает вызов без значения
120 Объявляет — FNotificationInfo Info(LOCTEXT("SystemConfigurationIssuesExist", "System configuration is impacting editor experience"));
121 Записывает в Info.bUseSuccessFailIcons значение true
122 Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("MessageLog.Warning"))
123 Записывает в Info.bFireAndForget значение false
124 Записывает в Info.bUseThrobber значение true
125 Записывает в Info.FadeOutDuration значение 0.0f
126 Записывает в Info.ExpireDuration значение 0.0f
128 Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("OpenSysConfig", "System Config"), FText(), FSimpleDelegate::CreateLambda([]() { IEditorSysConfigAssistantModule::Get().ShowSystemConfigAssistant(); }), SNotificationItem::ECompletionState::CS_Fail))
134 Записывает в Subsystem->IssueNotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
136 Если (Subsystem->IssueNotificationItem.IsValid())
138   Вызывает Subsystem->IssueNotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-169566"></a>

## UEditorSysConfigAssistantSubsystem::NotifySystemConfigIssues::__anonb50e3ff60202

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 128 · function

```
UEditorSysConfigAssistantSubsystem::NotifySystemConfigIssues::__anonb50e3ff60202()
```

Лямбда AST · строки 128–130

```
128 Захват лямбды — []
129 Вызывает IEditorSysConfigAssistantModule::Get().ShowSystemConfigAssistant()
```

<a id="sym-169567"></a>

## UEditorSysConfigAssistantSubsystem::NotifyRestart

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 142 · function

```
void UEditorSysConfigAssistantSubsystem::NotifyRestart(bool bApplicationOnly)
```

AST · строки 142–191

```
144 Объявляет — TSharedPtr<SNotificationItem> NotificationPin = RestartNotificationItem.Pin();
145 Если (NotificationPin.IsValid())
147   Завершает вызов без значения
150 Объявляет — FText RestartText;
151 Если (bApplicationOnly)
153   Записывает в RestartText значение LOCTEXT("ApplicationRestartRequiredTitle", "Application restart required to apply new system configuration")
155 Иначе
157   Записывает в RestartText значение LOCTEXT("SystemRestartRequiredTitle", "System restart required to apply new system configuration")
159 Объявляет — FNotificationInfo Info(RestartText);
162 Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("RestartNow", "Restart Now"), LOCTEXT("RestartNowToolTip", "Restart now to finish applying your new system configuration."), FSimpleDelegate::CreateUObject(this, bApplicationOnly ? &UEditorSysConfigAssistantSubsystem::OnApplicationRestartClicked : &UEditorSysConfigAssistantSubsystem::OnSystemRestartClicked)) )
167 Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("RestartLater", "Restart Later"), LOCTEXT("RestartLaterToolTip", "Dismiss this notificaton without restarting. Some new system configuration will not be applied."), FSimpleDelegate::CreateUObject(this, &UEditorSysConfigAssistantSubsystem::OnRestartDismissClicked)) )
174 Записывает в Info.bFireAndForget значение false
177 Записывает в Info.WidthOverride значение 300.0f
179 Записывает в Info.bUseLargeFont значение false
180 Записывает в Info.bUseThrobber значение false
181 Записывает в Info.bUseSuccessFailIcons значение false
184 Записывает в RestartNotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
185 Записывает в NotificationPin значение RestartNotificationItem.Pin()
187 Если (NotificationPin.IsValid())
189   Вызывает NotificationPin->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-169568"></a>

## UEditorSysConfigAssistantSubsystem::OnApplicationRestartClicked

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 193 · function

```
void UEditorSysConfigAssistantSubsystem::OnApplicationRestartClicked()
```

AST · строки 193–206

```
195 Объявляет — TSharedPtr<SNotificationItem> NotificationPin = RestartNotificationItem.Pin();
196 Если (NotificationPin.IsValid())
198   Вызывает NotificationPin->SetText(LOCTEXT("RestartingNow", "Restarting..."))
199   Вызывает NotificationPin->SetCompletionState(SNotificationItem::CS_Success)
200   Вызывает NotificationPin->ExpireAndFadeout()
201   Вызывает RestartNotificationItem.Reset()
204 Объявляет — const bool bWarn = false;
205 Вызывает FUnrealEdMisc::Get().RestartEditor(bWarn)
```

<a id="sym-169569"></a>

## UEditorSysConfigAssistantSubsystem::OnSystemRestartClicked

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 208 · function

```
void UEditorSysConfigAssistantSubsystem::OnSystemRestartClicked()
```

AST · строки 208–225

```
210 Объявляет — TSharedPtr<SNotificationItem> NotificationPin = RestartNotificationItem.Pin();
211 Если (NotificationPin.IsValid())
213   Вызывает NotificationPin->SetText(LOCTEXT("RestartingNow", "Restarting..."))
214   Вызывает NotificationPin->SetCompletionState(SNotificationItem::CS_Success)
215   Вызывает NotificationPin->ExpireAndFadeout()
216   Вызывает RestartNotificationItem.Reset()
219 Ветка препроцессора — #if PLATFORM_WINDOWS
220   Вызывает CA_SUPPRESS(28159)
221   Вызывает ::InitiateSystemShutdownEx(nullptr, nullptr, 0, false, true, SHTDN_REASON_MAJOR_OTHER | SHTDN_REASON_MINOR_MAINTENANCE | SHTDN_REASON_FLAG_PLANNED)
223 Вызывает RequestEngineExit(TEXT("Restarting system to apply system config changes"))
```

<a id="sym-169570"></a>

## UEditorSysConfigAssistantSubsystem::OnRestartDismissClicked

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 227 · function

```
void UEditorSysConfigAssistantSubsystem::OnRestartDismissClicked()
```

AST · строки 227–237

```
229 Объявляет — TSharedPtr<SNotificationItem> NotificationPin = RestartNotificationItem.Pin();
230 Если (NotificationPin.IsValid())
232   Вызывает NotificationPin->SetText(LOCTEXT("RestartDismissed", "Restart Dismissed..."))
233   Вызывает NotificationPin->SetCompletionState(SNotificationItem::CS_None)
234   Вызывает NotificationPin->ExpireAndFadeout()
235   Вызывает RestartNotificationItem.Reset()
```

<a id="sym-169571"></a>

## UEditorSysConfigAssistantSubsystem::AddIssue

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 240 · function

```
void UEditorSysConfigAssistantSubsystem::AddIssue(const FEditorSysConfigIssue & Issue)
```

AST · строки 240–273

```
242 Объявляет — FWriteScopeLock _(IssuesLock);
243 Объявляет — const TSharedPtr<FEditorSysConfigIssue>* ExistingIssue = Issues.FindByPredicate([&Issue](const TSharedPtr<FEditorSysConfigIssue>& ExistingIssue) { return ExistingIssue->Feature == Issue.Feature; });
248 Объявляет — bool bIssueAddedOrUpgraded = false;
249 Если (ExistingIssue)
251   Если ((*ExistingIssue)->Severity < Issue.Severity)
253     Записывает в **ExistingIssue значение Issue
254     Записывает в bIssueAddedOrUpgraded значение true
257 Иначе
259   Вызывает Issues.Add(MakeShared<FEditorSysConfigIssue>(Issue))
260   Записывает в bIssueAddedOrUpgraded значение true
262 Если (bIssueAddedOrUpgraded && (Issue.Severity == EEditorSysConfigIssueSeverity::High))
264   Если (IsInGameThread())
266     Вызывает NotifySystemConfigIssues()
268   Иначе
270     Вызывает Async(EAsyncExecution::TaskGraphMainThread, NotifySystemConfigIssues)
```

<a id="sym-169572"></a>

## UEditorSysConfigAssistantSubsystem::AddIssue::__anonb50e3ff60302

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 244 · function

```
UEditorSysConfigAssistantSubsystem::AddIssue::__anonb50e3ff60302(const TSharedPtr<FEditorSysConfigIssue>& ExistingIssue)
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [&Issue]
245 Возвращает ExistingIssue->Feature == Issue.Feature
```

<a id="sym-169573"></a>

## UEditorSysConfigAssistantSubsystem::GetIssues

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 275 · function

```
TArray<TSharedPtr<FEditorSysConfigIssue>> UEditorSysConfigAssistantSubsystem::GetIssues()
```

AST · строки 275–279

```
277 Объявляет — FReadScopeLock _(IssuesLock);
278 Возвращает Issues
```

<a id="sym-169574"></a>

## UEditorSysConfigAssistantSubsystem::ApplySysConfigChanges

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 281 · function

```
void UEditorSysConfigAssistantSubsystem::ApplySysConfigChanges(TArrayView<const TSharedPtr<FEditorSysConfigIssue>> InIssues)
```

AST с фрагментами · строки 281–355

```
283 Объявляет — TArray<IEditorSysConfigFeature*> FeaturesToRecheck;
284 Объявляет — TArray<FString> ElevatedCommands;
285 Объявляет — EEditorSysConfigFeatureRemediationFlags AccumulatedFlags = EEditorSysConfigFeatureRemediationFlags::NoAutomatedRemediation;
286 Перебор — for (const TSharedPtr<FEditorSysConfigIssue>& Issue : InIssues)
288   Объявляет — EEditorSysConfigFeatureRemediationFlags Flags = Issue->Feature->GetRemediationFlags();
289   Если (EnumHasAnyFlags(Flags, EEditorSysConfigFeatureRemediationFlags::NoAutomatedRemediation))
291     Переходит к следующей итерации — continue;
294   Обновляет AccumulatedFlags операцией |= с Flags
296   Вызывает Issue->Feature->ApplySysConfigChanges(ElevatedCommands)
298   Ветка препроцессора — #if PLATFORM_WINDOWS
299     Если (!EnumHasAnyFlags(Flags, EEditorSysConfigFeatureRemediationFlags::RequiresSystemRestart | EEditorSysConfigFeatureRemediationFlags::RequiresApplicationRestart))
301       Если (!EnumHasAnyFlags(Flags, EEditorSysConfigFeatureRemediationFlags::RequiresApplicationRestart))
301         Операция — 
305   Объявляет — FWriteScopeLock _(IssuesLock);
306   Вызывает Issues.RemoveAll([Issue](const TSharedPtr<FEditorSysConfigIssue>& ExistingIssue) { return ExistingIssue->Feature == Issue->Feature; })
311   Вызывает FeaturesToRecheck.Add(Issue->Feature)
315 Если (!ElevatedCommands.IsEmpty())
317   Ветка препроцессора — #if PLATFORM_WINDOWS
318     Объявляет — const TCHAR* CommandFileBaseName = TEXT("UESysConfig.bat");
319     Ветка препроцессора — #elif PLATFORM_MAC || PLATFORM_LINUX
320       Объявляет — const TCHAR* CommandFileBaseName = TEXT("UESysConfig.sh");
322   Объявляет — const FString CommandFilename = FPaths::Combine(FPlatformProcess::UserTempDir(), CommandFileBaseName);
323   Вызывает FFileHelper::SaveStringArrayToFile(ElevatedCommands, *CommandFilename)
325   Объявляет — FString URL;
326   Объявляет — FString Params;
327   Ветка препроцессора — #if PLATFORM_WINDOWS
328     Записывает в URL значение TEXT("cmd.exe")
329     Записывает в Params значение FString::Printf(TEXT("/c \"\"%s\"\""), *CommandFilename)
330     Ветка препроцессора — #elif PLATFORM_MAC || PLATFORM_LINUX
331       Записывает в URL значение TEXT("/usr/bin/env")
332       Записывает в Params значение FString::Printf(TEXT(" -- \"%s\""), *CommandFilename)
335   Объявляет — int32 ExecutionReturnCode = 0;
336   Вызывает FPlatformProcess::ExecElevatedProcess(*URL, *Params, &ExecutionReturnCode)
339 Перебор — for (IEditorSysConfigFeature* FeatureToRecheck : FeaturesToRecheck)
341   Вызывает FeatureToRecheck->StartSystemCheck()
344 Ветка препроцессора — #if PLATFORM_WINDOWS
345   Если (EnumHasAnyFlags(AccumulatedFlags, EEditorSysConfigFeatureRemediationFlags::RequiresSystemRestart))
347     Вызывает NotifyRestart(/* bAppplicationOnly */false)
348     Завершает вызов без значения
351 Если (EnumHasAnyFlags(AccumulatedFlags, EEditorSysConfigFeatureRemediationFlags::RequiresApplicationRestart))
353   Вызывает NotifyRestart(/* bAppplicationOnly */true)
```

<a id="sym-169575"></a>

## UEditorSysConfigAssistantSubsystem::ApplySysConfigChanges::__anonb50e3ff60402

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 307 · function

```
UEditorSysConfigAssistantSubsystem::ApplySysConfigChanges::__anonb50e3ff60402(const TSharedPtr<FEditorSysConfigIssue>& ExistingIssue)
```

Лямбда AST · строки 307–309

```
306 Захват лямбды — [Issue]
308 Возвращает ExistingIssue->Feature == Issue->Feature
```

<a id="sym-169576"></a>

## UEditorSysConfigAssistantSubsystem::DismissSystemConfigNotification

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/EditorSysConfigAssistantSubsystem.cpp, строка 357 · function

```
void UEditorSysConfigAssistantSubsystem::DismissSystemConfigNotification()
```

AST · строки 357–363

```
359 Если (IssueNotificationItem.IsValid())
361   Вызывает IssueNotificationItem->ExpireAndFadeout()
```

<a id="sym-169577"></a>

## SEditorSysConfigAssistant::SEditorSysConfigAssistant

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistant.cpp, строка 32 · function

```
SEditorSysConfigAssistant::SEditorSysConfigAssistant()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-169578"></a>

## SEditorSysConfigAssistant::~SEditorSysConfigAssistant

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistant.cpp, строка 37 · function

```
SEditorSysConfigAssistant::~SEditorSysConfigAssistant()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-169579"></a>

## SEditorSysConfigAssistant::Construct

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistant.cpp, строка 42 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SEditorSysConfigAssistant::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST · строки 42–131

```
45 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin(0, 6)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.8f) .HAlign(HAlign_Fill) .Padding(14, 0, 0, 0) [ SNew(STextBlock) .AutoWrapText(true) .Text_Lambda([this]() { return LOCTEXT("IssuesPreamble", "The list below shows system configuration issues that are impacting editor experience.\n" "These are machine and operating system issues that exist outside of the editor, and addressing them can have consequences to software outside of the editor." " If you are uncertain about applying the changes or lack permission to make the changes, please discuss with your system administrator." " A button next to each item can be used to fix the configuration issue, or you can press the 'Apply All Changes' button to address all the identified issues."); }) ] + SHorizontalBox::Slot() .FillWidth(0.2f) .HAlign(HAlign_Right) .Padding(0.0f, 0.0f) [ SNew(SSimpleButton) .Text(LOCTEXT("ApplyAllChangesButton", "Apply All Changes")) .OnClicked_Lambda([this]() { UEditorSysConfigAssistantSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorSysConfigAssistantSubsystem>(); if (!Subsystem) { return FReply::Handled(); } TArray<TSharedPtr<FEditorSysConfigIssue>> IssuesCopy = Subsystem->GetIssues(); Subsystem->ApplySysConfigChanges(IssuesCopy); IssueListView->RefreshIssueList(); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { UEditorSysConfigAssistantSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorSysConfigAssistantSubsystem>(); if (!Subsystem) { return false; } return !Subsystem->GetIssues().IsEmpty(); }) ] ] ] + SVerticalBox::Slot() .FillHeight(1) .Padding(0) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) [ SAssignNew(IssueListView, SEditorSysConfigAssistantIssueListView) .OnApplySysConfigChange(this, &SEditorSysConfigAssistant::OnApplySysConfigChange) ] ] ]
124 Объявляет — UEditorSysConfigAssistantSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorSysConfigAssistantSubsystem>();
125 Если (!Subsystem)
127   Завершает вызов без значения
130 Вызывает Subsystem->DismissSystemConfigNotification()
```

<a id="sym-169580"></a>

## SEditorSysConfigAssistant::Construct::__anona70f91a00102

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistant.cpp, строка 67 · function

```
SEditorSysConfigAssistant::Construct::__anona70f91a00102()
```

Лямбда AST · строки 67–72

```
66 Захват лямбды — [this]
68 Возвращает LOCTEXT("IssuesPreamble", "The list below shows system configuration issues that are impacting editor experience.\n" "These are machine and operating system issues that exist outside of the editor, and addressing them can have consequences to software outside of the editor." " If you are uncertain about applying the changes or lack permission to make the changes, please discuss with your system administrator." " A button next to each item can be used to fix the configuration issue, or you can press the 'Apply All Changes' button to address all the identified issues.")
```

<a id="sym-169581"></a>

## SEditorSysConfigAssistant::Construct::__anona70f91a00202

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistant.cpp, строка 83 · function

```
SEditorSysConfigAssistant::Construct::__anona70f91a00202()
```

Лямбда AST · строки 83–95

```
82 Захват лямбды — [this]
84 Объявляет — UEditorSysConfigAssistantSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorSysConfigAssistantSubsystem>();
85 Если (!Subsystem)
87   Возвращает FReply::Handled()
90 Объявляет — TArray<TSharedPtr<FEditorSysConfigIssue>> IssuesCopy = Subsystem->GetIssues();
91 Вызывает Subsystem->ApplySysConfigChanges(IssuesCopy)
92 Вызывает IssueListView->RefreshIssueList()
94 Возвращает FReply::Handled()
```

<a id="sym-169582"></a>

## SEditorSysConfigAssistant::Construct::__anona70f91a00302

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistant.cpp, строка 97 · function

```
SEditorSysConfigAssistant::Construct::__anona70f91a00302()
```

Лямбда AST · строки 97–105

```
96 Захват лямбды — [this]
98 Объявляет — UEditorSysConfigAssistantSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorSysConfigAssistantSubsystem>();
99 Если (!Subsystem)
101   Возвращает false
104 Возвращает !Subsystem->GetIssues().IsEmpty()
```

<a id="sym-169583"></a>

## SEditorSysConfigAssistant::OnApplySysConfigChange

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistant.cpp, строка 134 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SEditorSysConfigAssistant::OnApplySysConfigChange(const TSharedPtr<FEditorSysConfigIssue> & Issue)
```

AST · строки 134–144

```
136 Объявляет — UEditorSysConfigAssistantSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorSysConfigAssistantSubsystem>();
137 Если (!Subsystem)
139   Завершает вызов без значения
142 Вызывает Subsystem->ApplySysConfigChanges({Issue})
143 Вызывает IssueListView->RefreshIssueList()
```

<a id="sym-169584"></a>

## SEditorSysConfigAssistant::SLATE_BEGIN_ARGS

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistant.h, строка 28 · function

```
SEditorSysConfigAssistant::SLATE_BEGIN_ARGS(SEditorSysConfigAssistant)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-169585"></a>

## SEditorSysConfigAssistant::SEditorSysConfigAssistant

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistant.h, строка 34 · prototype

```
SEditorSysConfigAssistant::SEditorSysConfigAssistant()
```

[Разбор связанной реализации](symbols-0170.md#sym-169577)

Комментарий исходника

```
Constructor.
```

<a id="sym-169586"></a>

## SEditorSysConfigAssistant::~SEditorSysConfigAssistant

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistant.h, строка 37 · prototype

```
SEditorSysConfigAssistant::~SEditorSysConfigAssistant()
```

[Разбор связанной реализации](symbols-0170.md#sym-169578)

Комментарий исходника

```
Destructor.
```

<a id="sym-169587"></a>

## SEditorSysConfigAssistant::Construct

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistant.h, строка 49 · prototype

```
void SEditorSysConfigAssistant::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

Комментарий исходника

```
Constructs the widget.

@param InArgs The Slate argument list.
@param ConstructUnderMajorTab The major tab which will contain the session front-end.
@param ConstructUnderWindow The window in which this widget is being constructed.
@param InModel The view model to use.
```

<a id="sym-169588"></a>

## SEditorSysConfigAssistant::OnApplySysConfigChange

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistant.h, строка 54 · prototype

```
void SEditorSysConfigAssistant::OnApplySysConfigChange(const TSharedPtr<FEditorSysConfigIssue> & Issue)
```

Реализация для этой записи пока не установлена.

<a id="sym-169589"></a>

## SEditorSysConfigAssistantIssueApplyButton::SLATE_BEGIN_ARGS

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueApplyButton.h, строка 30 · function

```
SEditorSysConfigAssistantIssueApplyButton::SLATE_BEGIN_ARGS(SEditorSysConfigAssistantIssueApplyButton)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-169590"></a>

## SEditorSysConfigAssistantIssueApplyButton::Construct

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueApplyButton.h, строка 36 · function

```
void SEditorSysConfigAssistantIssueApplyButton::Construct(const FArguments & InArgs,bool InShowText)
```

AST · строки 36–59

```
38 Объявляет — TSharedPtr<SVerticalBox> VerticalBoxWidget;
39 Операция — ChildSlot [ SNew(SSimpleButton) .OnClicked(InArgs._OnClicked) .IsEnabled(this, &SEditorSysConfigAssistantIssueApplyButton::ButtonEnabled) .Icon(this, &SEditorSysConfigAssistantIssueApplyButton::GetApplyIcon) ]
47 Если (InShowText && VerticalBoxWidget.IsValid())
49   Операция — VerticalBoxWidget->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("ApplyChangeButtonText", "Apply Change")) ]
58 Вызывает SetToolTipText(LOCTEXT("ApplyChangeButtonTooltip", "Apply changes to address this issue"))
```

<a id="sym-169591"></a>

## SEditorSysConfigAssistantIssueApplyButton::GetToolTip

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueApplyButton.h, строка 61 · function

```
TSharedPtr<IToolTip> SEditorSysConfigAssistantIssueApplyButton::GetToolTip()
```

Возвращает результат SWidget::GetToolTip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает SWidget::GetToolTip()
```

<a id="sym-169592"></a>

## SEditorSysConfigAssistantIssueApplyButton::HasError

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueApplyButton.h, строка 68 · function

```
bool SEditorSysConfigAssistantIssueApplyButton::HasError() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–71

```
70 Возвращает false
```

<a id="sym-169593"></a>

## SEditorSysConfigAssistantIssueApplyButton::ButtonEnabled

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueApplyButton.h, строка 73 · function

```
bool SEditorSysConfigAssistantIssueApplyButton::ButtonEnabled() const
```

AST · строки 73–76

```
75 Возвращает !HasError()
```

<a id="sym-169594"></a>

## SEditorSysConfigAssistantIssueApplyButton::GetApplyIcon

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueApplyButton.h, строка 78 · function

```
const FSlateBrush * SEditorSysConfigAssistantIssueApplyButton::GetApplyIcon() const
```

AST · строки 78–81

```
80 Возвращает HasError() ? FAppStyle::Get().GetBrush(TEXT("Icons.Error")) : FAppStyle::Get().GetBrush("Icons.Play")
```

<a id="sym-169595"></a>

## SEditorSysConfigAssistantIssueListRow::SLATE_BEGIN_ARGS

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListRow.h, строка 38 · function

```
SEditorSysConfigAssistantIssueListRow::SLATE_BEGIN_ARGS(SEditorSysConfigAssistantIssueListRow)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-169596"></a>

## SEditorSysConfigAssistantIssueListRow::~SEditorSysConfigAssistantIssueListRow

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListRow.h, строка 53 · prototype

```
SEditorSysConfigAssistantIssueListRow::~SEditorSysConfigAssistantIssueListRow()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-169597"></a>

## SEditorSysConfigAssistantIssueListRow::Construct

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListRow.h, строка 55 · function

```
void SEditorSysConfigAssistantIssueListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 55–170

```
57 Вызывает STableRow< TSharedPtr<FEditorSysConfigIssue> >::ConstructInternal( STableRow::FArguments() .ShowSelection(false), InOwnerTableView )
63 Записывает в Issue значение InArgs._Issue.ToSharedRef()
64 Записывает в OnApplySysConfigChange значение InArgs._OnApplySysConfigChange
66 Объявляет — TSharedRef<SUniformGridPanel> NameGrid = SNew(SUniformGridPanel).SlotPadding(FMargin(0.0f, 1.0f));
67 Объявляет — TSharedRef<SUniformGridPanel> ValueGrid = SNew(SUniformGridPanel).SlotPadding(FMargin(0.0f, 1.0f));
69 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) .Padding(0,0,0,1) [ SNew(SBorder) .Padding(2) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(14, 0, 12, 0) [ SNew(SBox) .WidthOverride(44.f) .HeightOverride(44.f) [ SNew(SImage) .Image(this, &SEditorSysConfigAssistantIssueListRow::HandleIssueImage) ] ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2,9,2,4) [ SNew(STextBlock) .Text(this, &SEditorSysConfigAssistantIssueListRow::HandleIssueNameText) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2, 4, 2, 9) [ SNew(STextBlock) .AutoWrapText(true) .Text(this, &SEditorSysConfigAssistantIssueListRow::HandleIssueDescriptionText) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ // This Vertical box ensures the NameGrid spans only the vertical space the ValueGrid forces. SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 30, 0) [ NameGrid ] + SHorizontalBox::Slot() .AutoWidth() [ ValueGrid ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(12, 5, 0, 5) [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(1.f) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(20, 0, 20, 0) [ SNew(SEditorSysConfigAssistantIssueApplyButton, true) .OnClicked(this, &SEditorSysConfigAssistantIssueListRow::OnApplySysConfigChangeClicked) ] ] ] ]
```

<a id="sym-169598"></a>

## SEditorSysConfigAssistantIssueListRow::OnApplySysConfigChangeClicked

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListRow.h, строка 174 · function

```
FReply SEditorSysConfigAssistantIssueListRow::OnApplySysConfigChangeClicked()
```

AST · строки 174–182

```
176 Если (OnApplySysConfigChange.IsBound())
178   Вызывает OnApplySysConfigChange.Execute(Issue)
181 Возвращает FReply::Handled()
```

<a id="sym-169599"></a>

## SEditorSysConfigAssistantIssueListRow::HandleIssueImage

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListRow.h, строка 185 · function

```
const FSlateBrush * SEditorSysConfigAssistantIssueListRow::HandleIssueImage() const
```

Возвращает результат FStyleDefaults::GetNoBrush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-169600"></a>

## SEditorSysConfigAssistantIssueListRow::HandleIssueNameText

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListRow.h, строка 191 · function

```
FText SEditorSysConfigAssistantIssueListRow::HandleIssueNameText() const
```

Возвращает результат Issue->Feature->GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает Issue->Feature->GetDisplayName()
```

<a id="sym-169601"></a>

## SEditorSysConfigAssistantIssueListRow::HandleIssueDescriptionText

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListRow.h, строка 196 · function

```
FText SEditorSysConfigAssistantIssueListRow::HandleIssueDescriptionText() const
```

Возвращает результат Issue->Feature->GetDisplayDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает Issue->Feature->GetDisplayDescription()
```

<a id="sym-169602"></a>

## SEditorSysConfigAssistantIssueListView::~SEditorSysConfigAssistantIssueListView

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListView.cpp, строка 21 · function

```
SEditorSysConfigAssistantIssueListView::~SEditorSysConfigAssistantIssueListView()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-169603"></a>

## SEditorSysConfigAssistantIssueListView::Construct

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListView.cpp, строка 26 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SEditorSysConfigAssistantIssueListView::Construct(const FArguments & InArgs)
```

AST · строки 26–51

```
28 Записывает в OnApplySysConfigChange значение InArgs._OnApplySysConfigChange
30 Вызывает SAssignNew(IssueListView, SListView<TSharedPtr<FEditorSysConfigIssue>>) .SelectionMode(ESelectionMode::None) .ListItemsSource(&IssueList) .OnGenerateRow(this, &SEditorSysConfigAssistantIssueListView::HandleIssueListViewGenerateRow)
35 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0) [ SNew(SScrollBorder, IssueListView.ToSharedRef()) [ IssueListView.ToSharedRef() ] ] ]
50 Вызывает RefreshIssueList()
```

<a id="sym-169604"></a>

## SEditorSysConfigAssistantIssueListView::RefreshIssueList

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListView.cpp, строка 54 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SEditorSysConfigAssistantIssueListView::RefreshIssueList()
```

AST · строки 54–66

```
56 Вызывает IssueList.Empty()
58 Объявляет — UEditorSysConfigAssistantSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorSysConfigAssistantSubsystem>();
59 Если (!Subsystem)
61   Завершает вызов без значения
64 Записывает в IssueList значение Subsystem->GetIssues()
65 Вызывает IssueListView->RequestListRefresh()
```

<a id="sym-169605"></a>

## SEditorSysConfigAssistantIssueListView::HandleIssueListRowIsEnabled

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListView.cpp, строка 68 · function

```
bool SEditorSysConfigAssistantIssueListView::HandleIssueListRowIsEnabled(TSharedPtr<FEditorSysConfigIssue> Issue) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–71

```
70 Возвращает true
```

<a id="sym-169606"></a>

## SEditorSysConfigAssistantIssueListView::HandleIssueListViewGenerateRow

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListView.cpp, строка 73 · function

```
TSharedRef<ITableRow> SEditorSysConfigAssistantIssueListView::HandleIssueListViewGenerateRow(TSharedPtr<FEditorSysConfigIssue> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 73–79

```
75 Возвращает SNew(SEditorSysConfigAssistantIssueListRow, OwnerTable) .OnApplySysConfigChange(OnApplySysConfigChange) .Issue(InItem) .IsEnabled(this, &SEditorSysConfigAssistantIssueListView::HandleIssueListRowIsEnabled, InItem)
```

<a id="sym-169607"></a>

## SEditorSysConfigAssistantIssueListView::HandleIssueAdded

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListView.cpp, строка 82 · function

```
void SEditorSysConfigAssistantIssueListView::HandleIssueAdded(const TSharedPtr<FEditorSysConfigIssue> AddedIssue)
```

Передаёт управление RefreshIssueList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает RefreshIssueList()
```

<a id="sym-169608"></a>

## SEditorSysConfigAssistantIssueListView::HandleIssueRemoved

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListView.cpp, строка 88 · function

```
void SEditorSysConfigAssistantIssueListView::HandleIssueRemoved(const TSharedPtr<FEditorSysConfigIssue> AddedIssue)
```

Передаёт управление RefreshIssueList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает RefreshIssueList()
```

<a id="sym-169609"></a>

## SEditorSysConfigAssistantIssueListView::SLATE_BEGIN_ARGS

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListView.h, строка 26 · function

```
SEditorSysConfigAssistantIssueListView::SLATE_BEGIN_ARGS(SEditorSysConfigAssistantIssueListView)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-169610"></a>

## SEditorSysConfigAssistantIssueListView::~SEditorSysConfigAssistantIssueListView

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListView.h, строка 33 · prototype

```
SEditorSysConfigAssistantIssueListView::~SEditorSysConfigAssistantIssueListView()
```

[Разбор связанной реализации](symbols-0170.md#sym-169602)

Комментарий исходника

```
Destructor.
```

<a id="sym-169611"></a>

## SEditorSysConfigAssistantIssueListView::Construct

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListView.h, строка 40 · prototype

```
void SEditorSysConfigAssistantIssueListView::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Constructs the widget.

@param InArgs The Slate argument list.
```

<a id="sym-169612"></a>

## SEditorSysConfigAssistantIssueListView::RefreshIssueList

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListView.h, строка 44 · prototype

```
void SEditorSysConfigAssistantIssueListView::RefreshIssueList()
```

Комментарий исходника

```
Refresh the list of issues.
```

<a id="sym-169613"></a>

## SEditorSysConfigAssistantIssueListView::HandleIssueListRowIsEnabled

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListView.h, строка 49 · prototype

```
bool SEditorSysConfigAssistantIssueListView::HandleIssueListRowIsEnabled(TSharedPtr<FEditorSysConfigIssue> Issue) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169605)

Комментарий исходника

```
Callback for getting the enabled state of a issue list row.
```

<a id="sym-169614"></a>

## SEditorSysConfigAssistantIssueListView::HandleIssueListViewGenerateRow

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListView.h, строка 52 · prototype

```
TSharedRef<ITableRow> SEditorSysConfigAssistantIssueListView::HandleIssueListViewGenerateRow(TSharedPtr<FEditorSysConfigIssue> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169606)

Комментарий исходника

```
Callback for generating a row in the issue view.
```

<a id="sym-169615"></a>

## SEditorSysConfigAssistantIssueListView::HandleIssueAdded

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListView.h, строка 55 · prototype

```
void SEditorSysConfigAssistantIssueListView::HandleIssueAdded(const TSharedPtr<FEditorSysConfigIssue> AddedIssue)
```

[Разбор связанной реализации](symbols-0170.md#sym-169607)

Комментарий исходника

```
Callback for when an issue has been added to the issue list.
```

<a id="sym-169616"></a>

## SEditorSysConfigAssistantIssueListView::HandleIssueRemoved

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Widgets/SEditorSysConfigAssistantIssueListView.h, строка 58 · prototype

```
void SEditorSysConfigAssistantIssueListView::HandleIssueRemoved(const TSharedPtr<FEditorSysConfigIssue> RemovedIssue)
```

[Разбор связанной реализации](symbols-0170.md#sym-169608)

Комментарий исходника

```
Callback for when an issue has been added to the issue list.
```

<a id="sym-169617"></a>

## FEditorSysConfigFeatureLastAccessTime::GetDisplayName

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureLastAccessTime.cpp, строка 22 · function

```
FText FEditorSysConfigFeatureLastAccessTime::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "EditorSysConfigAssistant", "LastAccessTimeAssistantName", "Last Access Time Tracking". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает NSLOCTEXT("EditorSysConfigAssistant", "LastAccessTimeAssistantName", "Last Access Time Tracking")
```

<a id="sym-169618"></a>

## FEditorSysConfigFeatureLastAccessTime::GetDisplayDescription

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureLastAccessTime.cpp, строка 27 · function

```
FText FEditorSysConfigFeatureLastAccessTime::GetDisplayDescription() const
```

Возвращает результат NSLOCTEXT с аргументами "EditorSysConfigAssistant", "LastAccessTimeAssistantDescription", "Last access time tracking is enabled on your system and this can slow down asset registry scans and other operations. It is recommended that you disable last access time tracking machine-wide. Previous versions of Windows have had this disabled by default.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–31

```
29 Возвращает NSLOCTEXT("EditorSysConfigAssistant", "LastAccessTimeAssistantDescription", "Last access time tracking is enabled on your system and this can slow down asset registry scans and other operations. It is recommended that you disable last access time tracking machine-wide. Previous versions of Windows have had this disabled by default.")
```

<a id="sym-169619"></a>

## FEditorSysConfigFeatureLastAccessTime::GetVersion

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureLastAccessTime.cpp, строка 33 · function

```
FGuid FEditorSysConfigFeatureLastAccessTime::GetVersion() const
```

AST · строки 33–37

```
35 Объявляет — static FGuid VersionGuid(0xe1f5a6ac, 0x86b24293, 0x8413c9af, 0xdbf49c89);
36 Возвращает VersionGuid
```

<a id="sym-169620"></a>

## FEditorSysConfigFeatureLastAccessTime::GetRemediationFlags

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureLastAccessTime.cpp, строка 39 · function

```
EEditorSysConfigFeatureRemediationFlags FEditorSysConfigFeatureLastAccessTime::GetRemediationFlags() const
```

AST · строки 39–43

```
41 Возвращает EEditorSysConfigFeatureRemediationFlags::HasAutomatedRemediation | EEditorSysConfigFeatureRemediationFlags::RequiresElevation
```

<a id="sym-169621"></a>

## FEditorSysConfigFeatureLastAccessTime::StartSystemCheck

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureLastAccessTime.cpp, строка 45 · function

```
void FEditorSysConfigFeatureLastAccessTime::StartSystemCheck()
```

AST · строки 45–74

```
47 Вызывает Async(EAsyncExecution::TaskGraph, [this]() { UEditorSysConfigAssistantSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorSysConfigAssistantSubsystem>(); if (!Subsystem) { return; } FString LastAccessUpdateValueString; if (FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, TEXT("SYSTEM\\CurrentControlSet\\Control\\FileSystem"), TEXT("NtfsDisableLastAccessUpdate"), LastAccessUpdateValueString)) { uint32 KeyValue = 0; LexFromString(KeyValue, *LastAccessUpdateValueString); if (KeyValue & 1) { // Lowest bit being set means last access time updates are disabled return; } } FEditorSysConfigIssue NewIssue; NewIssue.Feature = this; // TODO: The severity should only be High if the asset count for the project (as obtained from the Asset Registry) is greater than some threshold // so that we're not putting notifications in front of people working on small projects. NewIssue.Severity = EEditorSysConfigIssueSeverity::High; Subsystem->AddIssue(NewIssue); })
```

<a id="sym-169622"></a>

## FEditorSysConfigFeatureLastAccessTime::StartSystemCheck::__anon80df9d680102

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureLastAccessTime.cpp, строка 48 · function

```
FEditorSysConfigFeatureLastAccessTime::StartSystemCheck::__anon80df9d680102()
```

Лямбда AST · строки 48–73

```
47 Захват лямбды — [this]
49 Объявляет — UEditorSysConfigAssistantSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorSysConfigAssistantSubsystem>();
50 Если (!Subsystem)
52   Завершает вызов без значения
55 Объявляет — FString LastAccessUpdateValueString;
56 Если (FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, TEXT("SYSTEM\\CurrentControlSet\\Control\\FileSystem"), TEXT("NtfsDisableLastAccessUpdate"), LastAccessUpdateValueString))
58   Объявляет — uint32 KeyValue = 0;
59   Вызывает LexFromString(KeyValue, *LastAccessUpdateValueString)
60   Если (KeyValue & 1)
63     Завершает вызов без значения
67 Объявляет — FEditorSysConfigIssue NewIssue;
68 Записывает в NewIssue.Feature значение this
71 Записывает в NewIssue.Severity значение EEditorSysConfigIssueSeverity::High
72 Вызывает Subsystem->AddIssue(NewIssue)
```

<a id="sym-169623"></a>

## FEditorSysConfigFeatureLastAccessTime::ApplySysConfigChanges

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureLastAccessTime.cpp, строка 76 · function

```
void FEditorSysConfigFeatureLastAccessTime::ApplySysConfigChanges(TArray<FString> & OutElevatedCommands)
```

AST · строки 76–79

```
78 Вызывает OutElevatedCommands.Add(TEXT("fsutil behavior set disableLastAccess 1"))
```

<a id="sym-169624"></a>

## FEditorSysConfigFeatureLastAccessTime::~FEditorSysConfigFeatureLastAccessTime

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureLastAccessTime.h, строка 13 · prototype

```
FEditorSysConfigFeatureLastAccessTime::~FEditorSysConfigFeatureLastAccessTime()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-169625"></a>

## FEditorSysConfigFeatureLastAccessTime::GetDisplayName

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureLastAccessTime.h, строка 15 · prototype

```
FText FEditorSysConfigFeatureLastAccessTime::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169617)

<a id="sym-169626"></a>

## FEditorSysConfigFeatureLastAccessTime::GetDisplayDescription

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureLastAccessTime.h, строка 16 · prototype

```
FText FEditorSysConfigFeatureLastAccessTime::GetDisplayDescription() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169618)

<a id="sym-169627"></a>

## FEditorSysConfigFeatureLastAccessTime::GetVersion

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureLastAccessTime.h, строка 17 · prototype

```
FGuid FEditorSysConfigFeatureLastAccessTime::GetVersion() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169619)

<a id="sym-169628"></a>

## FEditorSysConfigFeatureLastAccessTime::GetRemediationFlags

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureLastAccessTime.h, строка 18 · prototype

```
EEditorSysConfigFeatureRemediationFlags FEditorSysConfigFeatureLastAccessTime::GetRemediationFlags() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169620)

<a id="sym-169629"></a>

## FEditorSysConfigFeatureLastAccessTime::StartSystemCheck

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureLastAccessTime.h, строка 20 · prototype

```
void FEditorSysConfigFeatureLastAccessTime::StartSystemCheck()
```

[Разбор связанной реализации](symbols-0170.md#sym-169621)

<a id="sym-169630"></a>

## FEditorSysConfigFeatureLastAccessTime::ApplySysConfigChanges

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureLastAccessTime.h, строка 21 · prototype

```
void FEditorSysConfigFeatureLastAccessTime::ApplySysConfigChanges(TArray<FString> & OutElevatedCommands)
```

[Разбор связанной реализации](symbols-0170.md#sym-169623)

<a id="sym-169631"></a>

## FEditorSysConfigFeatureUSNJournal::GetDisplayName

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureUSNJournal.cpp, строка 24 · function

```
FText FEditorSysConfigFeatureUSNJournal::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "EditorSysConfigAssistant", "USNJournalAssistantName", "USN Journal Configuration". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает NSLOCTEXT("EditorSysConfigAssistant", "USNJournalAssistantName", "USN Journal Configuration")
```

<a id="sym-169632"></a>

## FEditorSysConfigFeatureUSNJournal::GetDisplayDescription

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureUSNJournal.cpp, строка 29 · function

```
FText FEditorSysConfigFeatureUSNJournal::GetDisplayDescription() const
```

AST · строки 29–33

```
31 Возвращает NSLOCTEXT("EditorSysConfigAssistant", "USNJournalAssistantDescription", "The Update Sequence Number (USN) Journal is not configured correctly for the drive your project is stored on. This will result in slower asset discovery operations slowing down your Editor startup time. It is recommended that you create a 1 GiB USN journal on each drive you plan to store project files on.")
```

<a id="sym-169633"></a>

## FEditorSysConfigFeatureUSNJournal::GetVersion

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureUSNJournal.cpp, строка 35 · function

```
FGuid FEditorSysConfigFeatureUSNJournal::GetVersion() const
```

AST · строки 35–40

```
37 Объявляет — static FGuid VersionGuid(0x52a34c4c, 0x93bb42c6, 0x96b5b787, 0x69b42f1c);
39 Возвращает VersionGuid
```

<a id="sym-169634"></a>

## FEditorSysConfigFeatureUSNJournal::GetRemediationFlags

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureUSNJournal.cpp, строка 42 · function

```
EEditorSysConfigFeatureRemediationFlags FEditorSysConfigFeatureUSNJournal::GetRemediationFlags() const
```

AST · строки 42–46

```
44 Возвращает EEditorSysConfigFeatureRemediationFlags::HasAutomatedRemediation | EEditorSysConfigFeatureRemediationFlags::RequiresElevation
```

<a id="sym-169635"></a>

## FEditorSysConfigFeatureUSNJournal::StartSystemCheck

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureUSNJournal.cpp, строка 48 · function

```
void FEditorSysConfigFeatureUSNJournal::StartSystemCheck()
```

AST · строки 48–79

```
50 Вызывает Async(EAsyncExecution::TaskGraph, [this]() { UEditorSysConfigAssistantSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorSysConfigAssistantSubsystem>(); if (!Subsystem) { return; } FString ProjectDir = FPaths::ProjectDir(); IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); VolumeName = PlatformFile.FileJournalGetVolumeName(ProjectDir); if (VolumeName.Len() < 2 || !VolumeName.EndsWith(TEXT(":"))) { // If the volume isn't a root drive such (e.g. a network path, //mount/) simply return; there is nothing more we can do. return; } uint64 JournalMaximumSize = PlatformFile.FileJournalGetMaximumSize(*VolumeName); if (JournalMaximumSize >= RecommendedJournalSizeBytes) { // Journal exists and is at or larger than the recommended amount return; } FEditorSysConfigIssue NewIssue; NewIssue.Feature = this; NewIssue.Severity = EEditorSysConfigIssueSeverity::High; Subsystem->AddIssue(NewIssue); })
```

<a id="sym-169636"></a>

## FEditorSysConfigFeatureUSNJournal::StartSystemCheck::__anonecffbe040102

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureUSNJournal.cpp, строка 51 · function

```
FEditorSysConfigFeatureUSNJournal::StartSystemCheck::__anonecffbe040102()
```

Лямбда AST · строки 51–78

```
50 Захват лямбды — [this]
52 Объявляет — UEditorSysConfigAssistantSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorSysConfigAssistantSubsystem>();
53 Если (!Subsystem)
55   Завершает вызов без значения
58 Объявляет — FString ProjectDir = FPaths::ProjectDir();
59 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
60 Записывает в VolumeName значение PlatformFile.FileJournalGetVolumeName(ProjectDir)
61 Если (VolumeName.Len() < 2 || !VolumeName.EndsWith(TEXT(":")))
64   Завершает вызов без значения
67 Объявляет — uint64 JournalMaximumSize = PlatformFile.FileJournalGetMaximumSize(*VolumeName);
68 Если (JournalMaximumSize >= RecommendedJournalSizeBytes)
71   Завершает вызов без значения
74 Объявляет — FEditorSysConfigIssue NewIssue;
75 Записывает в NewIssue.Feature значение this
76 Записывает в NewIssue.Severity значение EEditorSysConfigIssueSeverity::High
77 Вызывает Subsystem->AddIssue(NewIssue)
```

<a id="sym-169637"></a>

## FEditorSysConfigFeatureUSNJournal::ApplySysConfigChanges

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureUSNJournal.cpp, строка 81 · function

```
void FEditorSysConfigFeatureUSNJournal::ApplySysConfigChanges(TArray<FString> & OutElevatedCommands)
```

AST с фрагментами · строки 81–84

```
83 Вызывает OutElevatedCommands.Add(FString::Printf(TEXT("fsutil usn createjournal %s m=%" UINT64_FMT ""), *VolumeName, RecommendedJournalSizeBytes))
```

<a id="sym-169638"></a>

## FEditorSysConfigFeatureUSNJournal::~FEditorSysConfigFeatureUSNJournal

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureUSNJournal.h, строка 13 · prototype

```
FEditorSysConfigFeatureUSNJournal::~FEditorSysConfigFeatureUSNJournal()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-169639"></a>

## FEditorSysConfigFeatureUSNJournal::GetDisplayName

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureUSNJournal.h, строка 15 · prototype

```
FText FEditorSysConfigFeatureUSNJournal::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169631)

<a id="sym-169640"></a>

## FEditorSysConfigFeatureUSNJournal::GetDisplayDescription

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureUSNJournal.h, строка 16 · prototype

```
FText FEditorSysConfigFeatureUSNJournal::GetDisplayDescription() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169632)

<a id="sym-169641"></a>

## FEditorSysConfigFeatureUSNJournal::GetVersion

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureUSNJournal.h, строка 17 · prototype

```
FGuid FEditorSysConfigFeatureUSNJournal::GetVersion() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169633)

<a id="sym-169642"></a>

## FEditorSysConfigFeatureUSNJournal::GetRemediationFlags

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureUSNJournal.h, строка 18 · prototype

```
EEditorSysConfigFeatureRemediationFlags FEditorSysConfigFeatureUSNJournal::GetRemediationFlags() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169634)

<a id="sym-169643"></a>

## FEditorSysConfigFeatureUSNJournal::StartSystemCheck

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureUSNJournal.h, строка 20 · prototype

```
void FEditorSysConfigFeatureUSNJournal::StartSystemCheck()
```

[Разбор связанной реализации](symbols-0170.md#sym-169635)

<a id="sym-169644"></a>

## FEditorSysConfigFeatureUSNJournal::ApplySysConfigChanges

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Private/Windows/EditorSysConfigFeatureUSNJournal.h, строка 21 · prototype

```
void FEditorSysConfigFeatureUSNJournal::ApplySysConfigChanges(TArray<FString> & OutElevatedCommands)
```

[Разбор связанной реализации](symbols-0170.md#sym-169637)

<a id="sym-169645"></a>

## IEditorSysConfigAssistantModule::Get

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantModule.h, строка 11 · function

```
IEditorSysConfigAssistantModule & IEditorSysConfigAssistantModule::Get()
```

Границы Ctags · строки 11–14

```
13 Возвращает FModuleManager::LoadModuleChecked<IEditorSysConfigAssistantModule>("EditorSysConfigAssistant")
```

<a id="sym-169646"></a>

## IEditorSysConfigAssistantModule::CanShowSystemConfigAssistant

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantModule.h, строка 17 · prototype

```
bool IEditorSysConfigAssistantModule::CanShowSystemConfigAssistant()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-169647"></a>

## IEditorSysConfigAssistantModule::ShowSystemConfigAssistant

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantModule.h, строка 20 · prototype

```
void IEditorSysConfigAssistantModule::ShowSystemConfigAssistant()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-169648"></a>

## UEditorSysConfigAssistantSubsystem::Initialize

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantSubsystem.h, строка 22 · prototype

```
UE_API void UEditorSysConfigAssistantSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0170.md#sym-169559)

<a id="sym-169649"></a>

## UEditorSysConfigAssistantSubsystem::Deinitialize

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantSubsystem.h, строка 23 · prototype

```
UE_API void UEditorSysConfigAssistantSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0170.md#sym-169560)

<a id="sym-169650"></a>

## UEditorSysConfigAssistantSubsystem::ShouldCreateSubsystem

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantSubsystem.h, строка 24 · prototype

```
UE_API bool UEditorSysConfigAssistantSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169558)

<a id="sym-169651"></a>

## UEditorSysConfigAssistantSubsystem::AddIssue

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantSubsystem.h, строка 27 · prototype

```
UE_API void UEditorSysConfigAssistantSubsystem::AddIssue(const FEditorSysConfigIssue & Issue)
```

[Разбор связанной реализации](symbols-0170.md#sym-169571)

Комментарий исходника

```
Can be called on any thread
```

<a id="sym-169652"></a>

## UEditorSysConfigAssistantSubsystem::GetIssues

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantSubsystem.h, строка 29 · prototype

```
UE_API TArray<TSharedPtr<FEditorSysConfigIssue>> UEditorSysConfigAssistantSubsystem::GetIssues()
```

[Разбор связанной реализации](symbols-0170.md#sym-169573)

Комментарий исходника

```
Can be called on any thread
```

<a id="sym-169653"></a>

## UEditorSysConfigAssistantSubsystem::ApplySysConfigChanges

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantSubsystem.h, строка 32 · prototype

```
UE_API void UEditorSysConfigAssistantSubsystem::ApplySysConfigChanges(TArrayView<const TSharedPtr<FEditorSysConfigIssue>> Issues)
```

[Разбор связанной реализации](symbols-0170.md#sym-169574)

Комментарий исходника

```
Must be called on the game thread
```

<a id="sym-169654"></a>

## UEditorSysConfigAssistantSubsystem::DismissSystemConfigNotification

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantSubsystem.h, строка 35 · prototype

```
UE_API void UEditorSysConfigAssistantSubsystem::DismissSystemConfigNotification()
```

[Разбор связанной реализации](symbols-0170.md#sym-169576)

Комментарий исходника

```
Must be called on the game thread
```

<a id="sym-169655"></a>

## UEditorSysConfigAssistantSubsystem::HandleModularFeatureRegistered

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantSubsystem.h, строка 38 · prototype

```
UE_API void UEditorSysConfigAssistantSubsystem::HandleModularFeatureRegistered(const FName & InFeatureName,IModularFeature * InFeature)
```

[Разбор связанной реализации](symbols-0170.md#sym-169561)

<a id="sym-169656"></a>

## UEditorSysConfigAssistantSubsystem::HandleModularFeatureUnregistered

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantSubsystem.h, строка 39 · prototype

```
UE_API void UEditorSysConfigAssistantSubsystem::HandleModularFeatureUnregistered(const FName & InFeatureName,IModularFeature * InFeature)
```

[Разбор связанной реализации](symbols-0170.md#sym-169562)

<a id="sym-169657"></a>

## UEditorSysConfigAssistantSubsystem::HandleAssistantInitializationEvent

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantSubsystem.h, строка 41 · prototype

```
UE_API void UEditorSysConfigAssistantSubsystem::HandleAssistantInitializationEvent()
```

[Разбор связанной реализации](symbols-0170.md#sym-169564)

<a id="sym-169658"></a>

## UEditorSysConfigAssistantSubsystem::NotifySystemConfigIssues

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantSubsystem.h, строка 44 · prototype

```
UE_API void UEditorSysConfigAssistantSubsystem::NotifySystemConfigIssues()
```

[Разбор связанной реализации](symbols-0170.md#sym-169565)

Комментарий исходника

```
Must be called on the game thread
```

<a id="sym-169659"></a>

## UEditorSysConfigAssistantSubsystem::NotifyRestart

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantSubsystem.h, строка 47 · prototype

```
UE_API void UEditorSysConfigAssistantSubsystem::NotifyRestart(bool bApplicationOnly)
```

[Разбор связанной реализации](symbols-0170.md#sym-169567)

Комментарий исходника

```
Must be called on the game thread
```

<a id="sym-169660"></a>

## UEditorSysConfigAssistantSubsystem::OnApplicationRestartClicked

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantSubsystem.h, строка 49 · prototype

```
UE_API void UEditorSysConfigAssistantSubsystem::OnApplicationRestartClicked()
```

[Разбор связанной реализации](symbols-0170.md#sym-169568)

<a id="sym-169661"></a>

## UEditorSysConfigAssistantSubsystem::OnSystemRestartClicked

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantSubsystem.h, строка 50 · prototype

```
UE_API void UEditorSysConfigAssistantSubsystem::OnSystemRestartClicked()
```

[Разбор связанной реализации](symbols-0170.md#sym-169569)

<a id="sym-169662"></a>

## UEditorSysConfigAssistantSubsystem::OnRestartDismissClicked

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigAssistantSubsystem.h, строка 51 · prototype

```
UE_API void UEditorSysConfigAssistantSubsystem::OnRestartDismissClicked()
```

[Разбор связанной реализации](symbols-0170.md#sym-169570)

<a id="sym-169663"></a>

## ENUM_CLASS_FLAGS

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigFeature.h, строка 25 · prototype

```
ENUM_CLASS_FLAGS(EEditorSysConfigFeatureRemediationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-169664"></a>

## IEditorSysConfigFeature::~IEditorSysConfigFeature

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigFeature.h, строка 30 · prototype

```
IEditorSysConfigFeature::~IEditorSysConfigFeature()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-169665"></a>

## IEditorSysConfigFeature::GetModularFeatureName

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigFeature.h, строка 32 · function

```
FName IEditorSysConfigFeature::GetModularFeatureName()
```

AST · строки 32–36

```
34 Объявляет — static FName FeatureName = FName(TEXT("EditorSysConfigFeature"));
35 Возвращает FeatureName
```

<a id="sym-169666"></a>

## IEditorSysConfigFeature::GetDisplayName

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigFeature.h, строка 38 · prototype

```
FText IEditorSysConfigFeature::GetDisplayName() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-169667"></a>

## IEditorSysConfigFeature::GetDisplayDescription

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigFeature.h, строка 39 · prototype

```
FText IEditorSysConfigFeature::GetDisplayDescription() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-169668"></a>

## IEditorSysConfigFeature::GetVersion

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigFeature.h, строка 40 · prototype

```
FGuid IEditorSysConfigFeature::GetVersion() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-169669"></a>

## IEditorSysConfigFeature::GetRemediationFlags

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigFeature.h, строка 41 · prototype

```
EEditorSysConfigFeatureRemediationFlags IEditorSysConfigFeature::GetRemediationFlags() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-169670"></a>

## IEditorSysConfigFeature::StartSystemCheck

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigFeature.h, строка 44 · prototype

```
void IEditorSysConfigFeature::StartSystemCheck()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-169671"></a>

## IEditorSysConfigFeature::ApplySysConfigChanges

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/Public/EditorSysConfigFeature.h, строка 47 · prototype

```
void IEditorSysConfigFeature::ApplySysConfigChanges(TArray<FString> & OutElevatedCommands)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-169672"></a>

## UAssetDefinition_AimOffset::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AimOffset.h, строка 19 · function

```
FText UAssetDefinition_AimOffset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AimOffset", "Aim Offset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AimOffset", "Aim Offset")
```

<a id="sym-169673"></a>

## UAssetDefinition_AimOffset::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AimOffset.h, строка 20 · function

```
FLinearColor UAssetDefinition_AimOffset::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(0, 162, 232))
```

<a id="sym-169674"></a>

## UAssetDefinition_AimOffset::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AimOffset.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AimOffset::GetAssetClass() const
```

Возвращает результат UAimOffsetBlendSpace::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает UAimOffsetBlendSpace::StaticClass()
```

<a id="sym-169675"></a>

## UAssetDefinition_AimOffset1D::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AimOffset1D.h, строка 19 · function

```
FText UAssetDefinition_AimOffset1D::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AimOffset1D", "Aim Offset 1D". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AimOffset1D", "Aim Offset 1D")
```

<a id="sym-169676"></a>

## UAssetDefinition_AimOffset1D::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AimOffset1D.h, строка 20 · function

```
FLinearColor UAssetDefinition_AimOffset1D::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(0, 162, 232))
```

<a id="sym-169677"></a>

## UAssetDefinition_AimOffset1D::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AimOffset1D.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AimOffset1D::GetAssetClass() const
```

Возвращает результат UAimOffsetBlendSpace1D::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает UAimOffsetBlendSpace1D::StaticClass()
```

<a id="sym-169678"></a>

## UAssetDefinition_AimOffset1D::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AimOffset1D.h, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AimOffset1D::GetAssetCategories() const
```

AST · строки 22–26

```
24 Объявляет — static const auto Categories = { EAssetCategoryPaths::Animation / NSLOCTEXT("AssetTypeActions", "AnimLegacySubMenu", "Legacy") };
25 Возвращает Categories
```

<a id="sym-169679"></a>

## UAssetDefinition_AnimBank::GetThumbnailOverlay

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBank.cpp, строка 31 · function

```
TSharedPtr<SWidget> UAssetDefinition_AnimBank::GetThumbnailOverlay(const FAssetData & AssetData) const
```

AST · строки 31–45

```
33 Объявляет — const FSlateBrush* Icon = FSlateIconFinder::FindIconBrushForClass(UAnimBank::StaticClass());
35 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetNoBrush()) .Visibility(EVisibility::HitTestInvisible) .Padding(FMargin(0.0f, 0.0f, 0.0f, 3.0f)) .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SImage) .Image(Icon) ]
```

<a id="sym-169680"></a>

## UAssetDefinition_AnimBank::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBank.h, строка 18 · function

```
FText UAssetDefinition_AnimBank::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AnimBank", "Animation Bank". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AnimBank", "Animation Bank")
```

<a id="sym-169681"></a>

## UAssetDefinition_AnimBank::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBank.h, строка 23 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimBank::GetAssetClass() const
```

Возвращает результат UAnimBank::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UAnimBank::StaticClass()
```

<a id="sym-169682"></a>

## UAssetDefinition_AnimBank::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBank.h, строка 28 · function

```
FLinearColor UAssetDefinition_AnimBank::GetAssetColor() const
```

AST · строки 28–31

```
30 Возвращает FLinearColor(FColor(237, 100, 36))
```

<a id="sym-169683"></a>

## UAssetDefinition_AnimBank::GetThumbnailOverlay

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBank.h, строка 33 · prototype

```
TSharedPtr<SWidget> UAssetDefinition_AnimBank::GetThumbnailOverlay(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169679)

<a id="sym-169684"></a>

## UAssetDefinition_AnimBankData::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBank.h, строка 43 · function

```
FText UAssetDefinition_AnimBankData::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AnimBankData", "Animation Bank Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AnimBankData", "Animation Bank Data")
```

<a id="sym-169685"></a>

## UAssetDefinition_AnimBankData::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBank.h, строка 44 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimBankData::GetAssetClass() const
```

Возвращает результат UAnimBankData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает UAnimBankData::StaticClass()
```

<a id="sym-169686"></a>

## UE::AnimBlueprint::ReplaceMissingSkeleton

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 35 · function

```
bool UE::AnimBlueprint::ReplaceMissingSkeleton(const TArray<TObjectPtr<UObject>> & InAnimationAssets)
```

AST · строки 35–44

```
38 Объявляет — const TArray<TWeakObjectPtr<UObject>> AnimsToFix = TArray<TWeakObjectPtr<UObject>>(InAnimationAssets);
41 Объявляет — const TSharedPtr<SReplaceMissingSkeletonDialog> PickSkeletonWindow = SNew(SReplaceMissingSkeletonDialog).AnimAssets(AnimsToFix);
42 Объявляет — const bool bWasSkeletonReplaced = PickSkeletonWindow.Get()->ShowModal();
43 Возвращает bWasSkeletonReplaced
```

<a id="sym-169687"></a>

## UE::AnimBlueprint::GetBlueprintType

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 46 · function

```
EBlueprintType UE::AnimBlueprint::GetBlueprintType(const FAssetData & InAssetData)
```

AST · строки 46–52

```
48 Объявляет — const UEnum* BlueprintTypeEnum = StaticEnum<EBlueprintType>();
49 Объявляет — const FString EnumString = InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UBlueprint, BlueprintType));
50 Объявляет — const EBlueprintType BlueprintType = (!EnumString.IsEmpty() ? static_cast<EBlueprintType>(BlueprintTypeEnum->GetValueByName(*EnumString)) : BPTYPE_Normal);
51 Возвращает BlueprintType
```

<a id="sym-169688"></a>

## UE::AnimBlueprint::IsAnimBlueprintTemplate

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 54 · function

```
bool UE::AnimBlueprint::IsAnimBlueprintTemplate(const FAssetData & InAssetData)
```

AST · строки 54–57

```
56 Возвращает InAssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UAnimBlueprint, bIsTemplate))
```

<a id="sym-169689"></a>

## UE::AnimBlueprint::GetAnimBlueprintTargetSkeleton

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 59 · function

```
TSoftObjectPtr<USkeleton> UE::AnimBlueprint::GetAnimBlueprintTargetSkeleton(const FAssetData & InAssetData)
```

AST · строки 59–62

```
61 Возвращает TSoftObjectPtr<USkeleton>(FSoftObjectPath(InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UAnimBlueprint, TargetSkeleton))))
```

<a id="sym-169690"></a>

## UAssetDefinition_AnimBlueprint::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 65 · function

```
FText UAssetDefinition_AnimBlueprint::GetAssetDisplayName(const FAssetData & AssetData) const
```

AST · строки 65–77

```
67 Объявляет — FString OutBlueprintType;
68 Если (AssetData.GetTagValue(GET_MEMBER_NAME_CHECKED(UBlueprint, BlueprintType), OutBlueprintType))
70   Если (OutBlueprintType == TEXT("BPTYPE_Interface"))
72     Возвращает LOCTEXT("AssetTypeActions_AnimLayerInterface", "Animation Layer Interface")
76 Возвращает Super::GetAssetDisplayName(AssetData)
```

<a id="sym-169691"></a>

## UAssetDefinition_AnimBlueprint::BuildFilters

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 79 · function

```
void UAssetDefinition_AnimBlueprint::BuildFilters(TArray<FAssetFilterData> & OutFilters) const
```

AST · строки 79–93

```
82 Вызывает UAssetDefinition::BuildFilters(OutFilters)
85 Объявляет — FAssetFilterData Filter;
86 Записывает в Filter.Name значение GetAssetClass().ToSoftObjectPath().ToString() + TEXT("Interface")
87 Записывает в Filter.DisplayText значение LOCTEXT("AssetTypeActions_AnimLayerInterface", "Animation Layer Interface")
88 Записывает в Filter.FilterCategories значение { EAssetCategoryPaths::Animation }
89 Вызывает Filter.Filter.ClassPaths.Add(GetAssetClass().ToSoftObjectPath().GetAssetPath())
90 Вызывает Filter.Filter.TagsAndValues.Add(GET_MEMBER_NAME_CHECKED(UBlueprint, BlueprintType), FString(TEXT("BPTYPE_Interface")))
91 Вызывает OutFilters.Add(MoveTemp(Filter))
```

<a id="sym-169692"></a>

## UAssetDefinition_AnimBlueprint::GetFactoryForBlueprintType

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 95 · function

```
UFactory * UAssetDefinition_AnimBlueprint::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

AST · строки 95–111

```
97 Объявляет — UAnimBlueprint* AnimBlueprint = CastChecked<UAnimBlueprint>(InBlueprint);
99 Если (InBlueprint->BlueprintType == BPTYPE_Interface)
101   Возвращает NewObject<UAnimLayerInterfaceFactory>()
103 Иначе
105   Объявляет — UAnimBlueprintFactory* AnimBlueprintFactory = NewObject<UAnimBlueprintFactory>();
106   Записывает в AnimBlueprintFactory->ParentClass значение TSubclassOf<UAnimInstance>(*InBlueprint->GeneratedClass)
107   Записывает в AnimBlueprintFactory->TargetSkeleton значение AnimBlueprint->TargetSkeleton
108   Записывает в AnimBlueprintFactory->bTemplate значение AnimBlueprint->bIsTemplate
109   Возвращает AnimBlueprintFactory
```

<a id="sym-169693"></a>

## UAssetDefinition_AnimBlueprint::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 113 · function

```
EAssetCommandResult UAssetDefinition_AnimBlueprint::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 113–125

```
115 Объявляет — const UBlueprint* OldBlueprint = Cast<UBlueprint>(DiffArgs.OldAsset);
116 Объявляет — const UBlueprint* NewBlueprint = Cast<UBlueprint>(DiffArgs.NewAsset);
118 Если (NewBlueprint == nullptr && OldBlueprint == nullptr)
120   Возвращает EAssetCommandResult::Unhandled
123 Вызывает SBlueprintDiff::CreateDiffWindow(OldBlueprint, NewBlueprint, DiffArgs.OldRevision, DiffArgs.NewRevision, UAnimBlueprint::StaticClass())
124 Возвращает EAssetCommandResult::Handled
```

<a id="sym-169694"></a>

## UAssetDefinition_AnimBlueprint::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 128 · function

```
EAssetCommandResult UAssetDefinition_AnimBlueprint::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST с фрагментами · строки 128–220

```
130 Объявляет — TArray<FAssetData> OutAssetsThatFailedToLoad;
131 Перебор — for (UAnimBlueprint* AnimBlueprint : OpenArgs.LoadObjects<UAnimBlueprint>({}, &OutAssetsThatFailedToLoad))
133   Если (AnimBlueprint->SkeletonGeneratedClass && AnimBlueprint->GeneratedClass)
135     Если (AnimBlueprint->BlueprintType != BPTYPE_Interface && !AnimBlueprint->TargetSkeleton && !AnimBlueprint->bIsTemplate)
138       Объявляет — UAnimBlueprint* RootAnimBlueprint = UAnimBlueprint::FindRootAnimBlueprint(AnimBlueprint);
140       Объявляет — FText ShouldRetargetMessage = LOCTEXT("ShouldRetarget_Message", "Could not find the skeleton for Anim Blueprint '{BlueprintName}' Would you like to choose a new one?");
142       Если (RootAnimBlueprint && RootAnimBlueprint->TargetSkeleton)
145         Записывает в ShouldRetargetMessage значение LOCTEXT("ShouldRetargetToParent_Message", "Anim Blueprint '{BlueprintName}' does not have a skeleton. But parent '{RootAnimBlueprint}' does. Would you like to update to the parent skeleton?")
147       Иначе
147         Если (RootAnimBlueprint)
150           Записывает в ShouldRetargetMessage значение LOCTEXT("ShouldRetargetParent_Message", "Could not find the skeleton for Anim Blueprint '{BlueprintName}' in parent '{RootAnimBlueprint}' Would you like to choose a new parent skeleton?")
153       Объявляет — FFormatNamedArguments Arguments;
154       Вызывает Arguments.Add( TEXT("BlueprintName"), FText::FromString(AnimBlueprint->GetName()))
155       Если (RootAnimBlueprint)
157         Вызывает Arguments.Add(TEXT("RootAnimBlueprint"), FText::FromString(RootAnimBlueprint->GetName()))
160       Если (FMessageDialog::Open(EAppMsgType::YesNo, FText::Format(ShouldRetargetMessage, Arguments)) == EAppReturnType::Yes)
162         Объявляет — bool bSkeletonReplaced = false;
163         Если (RootAnimBlueprint && RootAnimBlueprint->TargetSkeleton)
166           Объявляет — constexpr bool bRetargetReferredAssets = true;
167           Объявляет — constexpr bool bConvertSpaces = false;
169           Объявляет — FAnimationRetargetContext RetargetContext({ TWeakObjectPtr<UObject>(AnimBlueprint) }, bRetargetReferredAssets, bConvertSpaces);
170           Объявляет — const FNameDuplicationRule* NameRule = nullptr;
172           Вызывает EditorAnimUtils::RetargetAnimations(nullptr, RootAnimBlueprint->TargetSkeleton, RetargetContext, bRetargetReferredAssets, NameRule)
173           Записывает в bSkeletonReplaced значение true
175         Иначе
177           Объявляет — TArray<TObjectPtr<UObject>> AssetsToRetarget;
179           Если (RootAnimBlueprint && !RootAnimBlueprint->TargetSkeleton)
181             Вызывает AssetsToRetarget.Add(RootAnimBlueprint)
183           Вызывает AssetsToRetarget.Add(AnimBlueprint)
186           Записывает в bSkeletonReplaced значение UE::AnimBlueprint::ReplaceMissingSkeleton(AssetsToRetarget)
189         Если (!bSkeletonReplaced)
191           Возвращает EAssetCommandResult::Handled
194       Иначе
196         Возвращает EAssetCommandResult::Handled
200     Объявляет — const bool bBringToFrontIfOpen = true;
201     Ветка препроцессора — #if WITH_EDITOR
202       Если (IAssetEditorInstance* EditorInstance = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimBlueprint, bBringToFrontIfOpen))
204         Вызывает EditorInstance->FocusWindow(AnimBlueprint)
206       Фрагмент с неоднозначным синтаксисом — else
209     Объявляет — IAnimationBlueprintEditorModule& AnimationBlueprintEditorModule = FModuleManager::LoadModuleChecked<IAnimationBlueprintEditorModule>("AnimationBlueprintEditor");
210     Вызывает AnimationBlueprintEditorModule.CreateAnimationBlueprintEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, AnimBlueprint)
213   Иначе
215     Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("FailedToLoadCorruptAnimBlueprint", "The Anim Blueprint could not be loaded because it is corrupt."))
219 Возвращает EAssetCommandResult::Handled
```

<a id="sym-169695"></a>

## MenuExtension_AnimBlueprint::ExecuteFindSkeleton

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 227 · function

```
void MenuExtension_AnimBlueprint::ExecuteFindSkeleton(const FToolMenuContext & InContext)
```

AST · строки 227–244

```
229 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
231 Объявляет — TArray<UObject*> ObjectsToSync;
232 Перебор — for (UAnimBlueprint* AnimBlueprint : CBContext->LoadSelectedObjects<UAnimBlueprint>())
234   Если (USkeleton* Skeleton = AnimBlueprint->TargetSkeleton)
236     Вызывает ObjectsToSync.AddUnique(Skeleton)
240 Если ( ObjectsToSync.Num() > 0 )
242   Вызывает IAssetTools::Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-169696"></a>

## MenuExtension_AnimBlueprint::CompileAnimBlueprintWithLog

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 246 · function

```
void MenuExtension_AnimBlueprint::CompileAnimBlueprintWithLog(UAnimBlueprint * AnimBlueprint)
```

AST · строки 246–265

```
248 Объявляет — FCompilerResultsLog ResultsLog;
249 Вызывает ResultsLog.SetSourcePath(AnimBlueprint->GetPathName())
250 Вызывает ResultsLog.BeginEvent(TEXT("Compile"))
252 Вызывает FKismetEditorUtilities::CompileBlueprint(AnimBlueprint, EBlueprintCompileOptions::None, &ResultsLog)
253 Вызывает ResultsLog.EndEvent()
254 Объявляет — FMessageLog BlueprintLogger("AnimBlueprintLog");
255 Вызывает BlueprintLogger.NewPage(FText::Format(LOCTEXT("CompileAnimBPPageLabel", "{0}"), FText::FromString(AnimBlueprint->GetName())))
256 Вызывает BlueprintLogger.AddMessages(ResultsLog.Messages)
257 Если ((ResultsLog.NumErrors) > 0)
259   Вызывает BlueprintLogger.Notify(FText::Format(LOCTEXT("CompileAnimBPErrors", "AnimBP compilation generated {0} error(s)"), ResultsLog.NumErrors))
261 Иначе
261   Если (ResultsLog.NumWarnings)
263     Вызывает BlueprintLogger.Notify(FText::Format(LOCTEXT("CompileAnimBPWarnings", "AnimBP compilation generated {0} warnings(s)"), ResultsLog.NumWarnings))
```

<a id="sym-169697"></a>

## MenuExtension_AnimBlueprint::ExecuteAssignSkeleton

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 267 · function

```
void MenuExtension_AnimBlueprint::ExecuteAssignSkeleton(const FToolMenuContext & InContext)
```

AST · строки 267–310

```
269 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
271 Объявляет — TSharedRef<SWindow> WidgetWindow = SNew(SWindow) .Title(LOCTEXT("ChooseSkeletonWindowTitle", "Choose Skeleton")) .ClientSize(FVector2D(400, 600));
275 Объявляет — TSharedPtr<SSkeletonSelectorWindow> SkeletonSelectorWindow;
276 Вызывает WidgetWindow->SetContent ( SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(SkeletonSelectorWindow, SSkeletonSelectorWindow) .WidgetWindow(WidgetWindow) ] )
286 Вызывает GEditor->EditorAddModalWindow(WidgetWindow)
288 Если (USkeleton* SelectedSkeleton = SkeletonSelectorWindow->GetSelectedSkeleton())
290   Перебор — for (UAnimBlueprint* AnimBlueprint : CBContext->LoadSelectedObjects<UAnimBlueprint>())
292     Если (AnimBlueprint->TargetSkeleton != SelectedSkeleton)
294       Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
295       Объявляет — const int32 NumEditorsClosed = AssetEditorSubsystem->CloseAllEditorsForAsset(AnimBlueprint);
297       Вызывает AnimBlueprint->Modify()
298       Записывает в AnimBlueprint->TargetSkeleton значение SelectedSkeleton
299       Вызывает AnimBlueprint->PostEditChange()
301       Вызывает CompileAnimBlueprintWithLog(AnimBlueprint)
303       Если (NumEditorsClosed > 0)
305         Вызывает AssetEditorSubsystem->OpenEditorForAsset(AnimBlueprint)
```

<a id="sym-169698"></a>

## MenuExtension_AnimBlueprint::ExecuteCreateTemplate

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 312 · function

```
void MenuExtension_AnimBlueprint::ExecuteCreateTemplate(const FToolMenuContext & InContext,const FAssetData InAnimBlueprintAsset)
```

AST · строки 312–340

```
314 Если (UAnimBlueprint* SourceBP = Cast<UAnimBlueprint>(InAnimBlueprintAsset.GetAsset()))
316   Объявляет — UClass* TargetParentClass = SourceBP->GeneratedClass;
318   Если (!FKismetEditorUtilities::CanCreateBlueprintOfClass(TargetParentClass))
320     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("InvalidClassToMakeBlueprintFrom", "Invalid class with which to make a Blueprint."))
321     Завершает вызов без значения
324   Объявляет — FString TargetName;
325   Объявляет — FString TargetPackageName;
326   Вызывает IAssetTools::Get().CreateUniqueAssetName(SourceBP->GetOutermost()->GetName(), TEXT("_Template"), TargetPackageName, TargetName)
327   Если (UAnimBlueprint* NewAnimBP = Cast<UAnimBlueprint>(IAssetTools::Get().DuplicateAssetWithDialog(TargetName, TargetPackageName, SourceBP)))
329     Вызывает NewAnimBP->Modify()
330     Записывает в NewAnimBP->bIsTemplate значение true
331     Записывает в NewAnimBP->TargetSkeleton значение nullptr
332     Вызывает NewAnimBP->PostEditChange()
334     Вызывает CompileAnimBlueprintWithLog(NewAnimBP)
336     Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
337     Вызывает AssetEditorSubsystem->OpenEditorForAsset(NewAnimBP)
```

<a id="sym-169699"></a>

## MenuExtension_AnimBlueprint::ExecuteNewSkeletonChildBlueprint

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 342 · function

```
void MenuExtension_AnimBlueprint::ExecuteNewSkeletonChildBlueprint(const FToolMenuContext & InContext,const FAssetData InAnimBlueprintAsset)
```

AST · строки 342–469

```
344 Объявляет — TArray<FSoftObjectPath> CompatibleSkeletonPaths;
345 Объявляет — TSoftObjectPtr<USkeleton> AnimBlueprintSkeletonPtr = UE::AnimBlueprint::GetAnimBlueprintTargetSkeleton(InAnimBlueprintAsset);
346 Если (USkeleton* AnimBlueprintSkeleton = AnimBlueprintSkeletonPtr.LoadSynchronous())
348   Объявляет — TArray<FAssetData> CompatibleSkeletonAssets;
349   Вызывает AnimBlueprintSkeleton->GetCompatibleSkeletonAssets(CompatibleSkeletonAssets)
351   Вызывает Algo::Transform(CompatibleSkeletonAssets, CompatibleSkeletonPaths, [](const FAssetData& InAsset) { return InAsset.GetSoftObjectPath(); })
354 Объявляет — FAssetData SelectedSkeletonAsset;
355 Объявляет — auto HandleAssetSelected = [&SelectedSkeletonAsset](const FAssetData& InSelectedSkeletonAsset) { SelectedSkeletonAsset = InSelectedSkeletonAsset; };
360 Объявляет — FAssetPickerConfig AssetPickerConfig;
361 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateLambda([HandleAssetSelected](const TArray<FAssetData>& SelectedAssetData) { if (SelectedAssetData.Num() == 1) { HandleAssetSelected(SelectedAssetData[0]); } })
368 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda(HandleAssetSelected)
369 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
370 Записывает в AssetPickerConfig.bAllowNullSelection значение false
371 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
372 Записывает в AssetPickerConfig.Filter.SoftObjectPaths значение MoveTemp(CompatibleSkeletonPaths)
373 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USkeleton::StaticClass()->GetClassPathName())
375 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
377 Объявляет — bool bClickedOk = false;
378 Объявляет — TSharedPtr<SWindow> Dialog;
379 Записывает в Dialog значение SNew(SWindow) .Title(FText(LOCTEXT("CompatibleSkeletonDialog", "Compatible Skeleton for Animation Blueprint"))) .SizingRule(ESizingRule::Autosized)
383 Вызывает Dialog->SetContent( SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) [ SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5.0f) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SPrimaryButton) .OnClicked_Lambda([&bClickedOk, WeakDialog = TWeakPtr<SWindow>(Dialog)]() { bClickedOk = true; if(TSharedPtr<SWindow> PinnedDialog = WeakDialog.Pin()) { PinnedDialog->RequestDestroyWindow(); } return FReply::Handled(); }) .IsEnabled_Lambda([&SelectedSkeletonAsset]() { return SelectedSkeletonAsset.IsValid(); }) .Text(LOCTEXT("CreateChildButton", "Create Child")) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .OnClicked_Lambda([WeakDialog = TWeakPtr<SWindow>(Dialog)]() { if(TSharedPtr<SWindow> PinnedDialog = WeakDialog.Pin()) { PinnedDialog->RequestDestroyWindow(); } return FReply::Handled(); }) .Text(LOCTEXT("CancelButton", "Cancel")) ] ])
441 Вызывает FSlateApplication::Get().AddModalWindow(Dialog.ToSharedRef(), FGlobalTabmanager::Get()->GetRootWindow())
443 Если (bClickedOk && SelectedSkeletonAsset.IsValid())
445   Если (UAnimBlueprint* TargetParentBP = Cast<UAnimBlueprint>(InAnimBlueprintAsset.GetAsset()))
447     Объявляет — USkeleton* TargetSkeleton = CastChecked<USkeleton>(SelectedSkeletonAsset.GetAsset());
448     Объявляет — UClass* TargetParentClass = TargetParentBP->GeneratedClass;
450     Если (!FKismetEditorUtilities::CanCreateBlueprintOfClass(TargetParentClass))
452       Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("InvalidClassToMakeBlueprintFrom", "Invalid class with which to make a Blueprint."))
453       Завершает вызов без значения
456     Объявляет — FString Name;
457     Объявляет — FString PackageName;
458     Вызывает IAssetTools::Get().CreateUniqueAssetName(TargetParentBP->GetOutermost()->GetName(), TEXT("_Child"), PackageName, Name)
459     Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
461     Объявляет — UAnimBlueprintFactory* AnimBlueprintFactory = NewObject<UAnimBlueprintFactory>();
462     Записывает в AnimBlueprintFactory->ParentClass значение TSubclassOf<UAnimInstance>(*TargetParentBP->GeneratedClass)
463     Записывает в AnimBlueprintFactory->TargetSkeleton значение TargetSkeleton
464     Записывает в AnimBlueprintFactory->bTemplate значение false
466     Вызывает ContentBrowserModule.Get().CreateNewAsset(Name, PackagePath, TargetParentBP->GetClass(), AnimBlueprintFactory)
```

<a id="sym-169700"></a>

## MenuExtension_AnimBlueprint::ExecuteNewSkeletonChildBlueprint::__anon89bbcb590102

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 351 · function

```
MenuExtension_AnimBlueprint::ExecuteNewSkeletonChildBlueprint::__anon89bbcb590102(const FAssetData& InAsset)
```

Лямбда AST · строки 351–351

```
351 Захват лямбды — []
351 Возвращает InAsset.GetSoftObjectPath()
```

<a id="sym-169701"></a>

## MenuExtension_AnimBlueprint::ExecuteNewSkeletonChildBlueprint::__anon89bbcb590202

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 356 · function

```
MenuExtension_AnimBlueprint::ExecuteNewSkeletonChildBlueprint::__anon89bbcb590202(const FAssetData& InSelectedSkeletonAsset)
```

Лямбда AST · строки 356–358

```
355 Захват лямбды — [&SelectedSkeletonAsset]
357 Записывает в SelectedSkeletonAsset значение InSelectedSkeletonAsset
```

<a id="sym-169702"></a>

## MenuExtension_AnimBlueprint::ExecuteNewSkeletonChildBlueprint::__anon89bbcb590302

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 362 · function

```
MenuExtension_AnimBlueprint::ExecuteNewSkeletonChildBlueprint::__anon89bbcb590302(const TArray<FAssetData>& SelectedAssetData)
```

Лямбда AST · строки 362–367

```
361 Захват лямбды — [HandleAssetSelected]
363 Если (SelectedAssetData.Num() == 1)
365   Вызывает HandleAssetSelected(SelectedAssetData[0])
```

<a id="sym-169703"></a>

## MenuExtension_AnimBlueprint::ExecuteNewSkeletonChildBlueprint::__anon89bbcb590402

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 409 · function

```
MenuExtension_AnimBlueprint::ExecuteNewSkeletonChildBlueprint::__anon89bbcb590402()
```

Лямбда AST · строки 409–417

```
408 Захват лямбды — [&bClickedOk, WeakDialog = TWeakPtr<SWindow>(Dialog)]
410 Записывает в bClickedOk значение true
411 Если (TSharedPtr<SWindow> PinnedDialog = WeakDialog.Pin())
413   Вызывает PinnedDialog->RequestDestroyWindow()
416 Возвращает FReply::Handled()
```

<a id="sym-169704"></a>

## MenuExtension_AnimBlueprint::ExecuteNewSkeletonChildBlueprint::__anon89bbcb590502

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 419 · function

```
MenuExtension_AnimBlueprint::ExecuteNewSkeletonChildBlueprint::__anon89bbcb590502()
```

Лямбда AST · строки 419–421

```
418 Захват лямбды — [&SelectedSkeletonAsset]
420 Возвращает SelectedSkeletonAsset.IsValid()
```

<a id="sym-169705"></a>

## MenuExtension_AnimBlueprint::ExecuteNewSkeletonChildBlueprint::__anon89bbcb590602

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 429 · function

```
MenuExtension_AnimBlueprint::ExecuteNewSkeletonChildBlueprint::__anon89bbcb590602()
```

Лямбда AST · строки 429–436

```
428 Захват лямбды — [WeakDialog = TWeakPtr<SWindow>(Dialog)]
430 Если (TSharedPtr<SWindow> PinnedDialog = WeakDialog.Pin())
432   Вызывает PinnedDialog->RequestDestroyWindow()
435 Возвращает FReply::Handled()
```

<a id="sym-169706"></a>

## MenuExtension_AnimBlueprint::__anon89bbcb590702

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 471 · function

```
MenuExtension_AnimBlueprint::__anon89bbcb590702
```

Лямбда AST · строки 471–548

```
471 Захват лямбды — []
472 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UAnimBlueprint::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { if (const FAssetData* SelectedAnimBlueprintPtr = CBContext->GetSingleSelectedAssetOfType(UAnimBlueprint::StaticClass(), EIncludeSubclasses::No)) { // Accept (non-interface) template anim BPs or anim BPs with compatible skeletons if (SelectedAnimBlueprintPtr && UE::AnimBlueprint::GetBlueprintType(*SelectedAnimBlueprintPtr) != BPTYPE_Interface && ( (UE::AnimBlueprint::GetAnimBlueprintTargetSkeleton(*SelectedAnimBlueprintPtr).IsNull() && UE::AnimBlueprint::IsAnimBlueprintTemplate(*SelectedAnimBlueprintPtr)) || (!UE::AnimBlueprint::GetAnimBlueprintTargetSkeleton(*SelectedAnimBlueprintPtr).IsNull()) ) ) { const TAttribute<FText> Label = LOCTEXT("AnimBlueprint_NewSkeletonChildBlueprint", "Create Child Anim Blueprint with Skeleton"); const TAttribute<FText> ToolTip = LOCTEXT("AnimBlueprint_NewSkeletonChildBlueprint_Tooltip", "Create a child Anim Blueprint that uses a different compatible skeleton."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Blueprint"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewSkeletonChildBlueprint, *SelectedAnimBlueprintPtr); InSection.AddMenuEntry("AnimBlueprint_NewSkeletonChildBlueprint", Label, ToolTip, Icon, UIAction); } } if (Algo::NoneOf(CBContext->SelectedAssets, &UE::AnimBlueprint::IsAnimBlueprintTemplate) && Algo::AllOf(CBContext->SelectedAssets, [](const auto& AssetData) { return BPTYPE_Normal == UE::AnimBlueprint::GetBlueprintType(AssetData); } )) { { const TAttribute<FText> Label = LOCTEXT("AnimBlueprint_FindSkeleton", "Find Skeleton"); const TAttribute<FText> ToolTip = LOCTEXT("AnimBlueprint_FindSkeletonTooltip", "Finds the skeleton used by the selected Anim Blueprints in the content browser."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Find"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindSkeleton); InSection.AddMenuEntry("AnimBlueprint_FindSkeleton", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("AnimBlueprint_AssignSkeleton", "Assign Skeleton"); const TAttribute<FText> ToolTip = LOCTEXT("AnimBlueprint_AssignSkeletonTooltip", "Assigns a skeleton to the selected Animation Blueprint(s)."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.AssignSkeleton"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteAssignSkeleton); InSection.AddMenuEntry("AnimBlueprint_AssignSkeleton", Label, ToolTip, Icon, UIAction); } { if (const FAssetData* SelectedAnimBlueprintPtr = CBContext->GetSingleSelectedAssetOfType(UAnimBlueprint::StaticClass(), EIncludeSubclasses::No)) { // Accept (non-interface) non templated anim BPs or anim BPs if (SelectedAnimBlueprintPtr && UE::AnimBlueprint::GetBlueprintType(*SelectedAnimBlueprintPtr) != BPTYPE_Interface && !UE::AnimBlueprint::IsAnimBlueprintTemplate(*SelectedAnimBlueprintPtr)) { const TAttribute<FText> Label = LOCTEXT("AnimBlueprint_CreateTemplate", "Create Template Animation Blueprint"); const TAttribute<FText> ToolTip = LOCTEXT("AnimBlueprint_CreateTemplateTooltip", "Creates AnimBP Template(s) from the selected Animation Blueprint(s)."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.CreateAnimAsset"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateTemplate, *SelectedAnimBlueprintPtr); InSection.AddMenuEntry("AnimBlueprint_CreateTemplate", Label, ToolTip, Icon, UIAction); } } } } } })); }))
```

<a id="sym-169707"></a>

## MenuExtension_AnimBlueprint::__anon89bbcb590702::__anon89bbcb590802

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 473 · function

```
MenuExtension_AnimBlueprint::__anon89bbcb590702::__anon89bbcb590802()
```

Лямбда AST · строки 473–547

```
472 Захват лямбды — []
474 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
475 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UAnimBlueprint::StaticClass());
477 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
478 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { if (const FAssetData* SelectedAnimBlueprintPtr = CBContext->GetSingleSelectedAssetOfType(UAnimBlueprint::StaticClass(), EIncludeSubclasses::No)) { // Accept (non-interface) template anim BPs or anim BPs with compatible skeletons if (SelectedAnimBlueprintPtr && UE::AnimBlueprint::GetBlueprintType(*SelectedAnimBlueprintPtr) != BPTYPE_Interface && ( (UE::AnimBlueprint::GetAnimBlueprintTargetSkeleton(*SelectedAnimBlueprintPtr).IsNull() && UE::AnimBlueprint::IsAnimBlueprintTemplate(*SelectedAnimBlueprintPtr)) || (!UE::AnimBlueprint::GetAnimBlueprintTargetSkeleton(*SelectedAnimBlueprintPtr).IsNull()) ) ) { const TAttribute<FText> Label = LOCTEXT("AnimBlueprint_NewSkeletonChildBlueprint", "Create Child Anim Blueprint with Skeleton"); const TAttribute<FText> ToolTip = LOCTEXT("AnimBlueprint_NewSkeletonChildBlueprint_Tooltip", "Create a child Anim Blueprint that uses a different compatible skeleton."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Blueprint"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewSkeletonChildBlueprint, *SelectedAnimBlueprintPtr); InSection.AddMenuEntry("AnimBlueprint_NewSkeletonChildBlueprint", Label, ToolTip, Icon, UIAction); } } if (Algo::NoneOf(CBContext->SelectedAssets, &UE::AnimBlueprint::IsAnimBlueprintTemplate) && Algo::AllOf(CBContext->SelectedAssets, [](const auto& AssetData) { return BPTYPE_Normal == UE::AnimBlueprint::GetBlueprintType(AssetData); } )) { { const TAttribute<FText> Label = LOCTEXT("AnimBlueprint_FindSkeleton", "Find Skeleton"); const TAttribute<FText> ToolTip = LOCTEXT("AnimBlueprint_FindSkeletonTooltip", "Finds the skeleton used by the selected Anim Blueprints in the content browser."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Find"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindSkeleton); InSection.AddMenuEntry("AnimBlueprint_FindSkeleton", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("AnimBlueprint_AssignSkeleton", "Assign Skeleton"); const TAttribute<FText> ToolTip = LOCTEXT("AnimBlueprint_AssignSkeletonTooltip", "Assigns a skeleton to the selected Animation Blueprint(s)."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.AssignSkeleton"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteAssignSkeleton); InSection.AddMenuEntry("AnimBlueprint_AssignSkeleton", Label, ToolTip, Icon, UIAction); } { if (const FAssetData* SelectedAnimBlueprintPtr = CBContext->GetSingleSelectedAssetOfType(UAnimBlueprint::StaticClass(), EIncludeSubclasses::No)) { // Accept (non-interface) non templated anim BPs or anim BPs if (SelectedAnimBlueprintPtr && UE::AnimBlueprint::GetBlueprintType(*SelectedAnimBlueprintPtr) != BPTYPE_Interface && !UE::AnimBlueprint::IsAnimBlueprintTemplate(*SelectedAnimBlueprintPtr)) { const TAttribute<FText> Label = LOCTEXT("AnimBlueprint_CreateTemplate", "Create Template Animation Blueprint"); const TAttribute<FText> ToolTip = LOCTEXT("AnimBlueprint_CreateTemplateTooltip", "Creates AnimBP Template(s) from the selected Animation Blueprint(s)."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.CreateAnimAsset"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateTemplate, *SelectedAnimBlueprintPtr); InSection.AddMenuEntry("AnimBlueprint_CreateTemplate", Label, ToolTip, Icon, UIAction); } } } } } }))
```

<a id="sym-169708"></a>

## MenuExtension_AnimBlueprint::__anon89bbcb590702::__anon89bbcb590802::__anon89bbcb590902

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 479 · function

```
MenuExtension_AnimBlueprint::__anon89bbcb590702::__anon89bbcb590802::__anon89bbcb590902(FToolMenuSection& InSection)
```

Лямбда AST · строки 479–546

```
478 Захват лямбды — []
480 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
482   Если (const FAssetData* SelectedAnimBlueprintPtr = CBContext->GetSingleSelectedAssetOfType(UAnimBlueprint::StaticClass(), EIncludeSubclasses::No))
485     Если (SelectedAnimBlueprintPtr && UE::AnimBlueprint::GetBlueprintType(*SelectedAnimBlueprintPtr) != BPTYPE_Interface && ( (UE::AnimBlueprint::GetAnimBlueprintTargetSkeleton(*SelectedAnimBlueprintPtr).IsNull() && UE::AnimBlueprint::IsAnimBlueprintTemplate(*SelectedAnimBlueprintPtr)) || (!UE::AnimBlueprint::GetAnimBlueprintTargetSkeleton(*SelectedAnimBlueprintPtr).IsNull()) ) )
494       Объявляет — const TAttribute<FText> Label = LOCTEXT("AnimBlueprint_NewSkeletonChildBlueprint", "Create Child Anim Blueprint with Skeleton");
495       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AnimBlueprint_NewSkeletonChildBlueprint_Tooltip", "Create a child Anim Blueprint that uses a different compatible skeleton.");
496       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Blueprint");
498       Объявляет — FToolUIAction UIAction;
499       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteNewSkeletonChildBlueprint, *SelectedAnimBlueprintPtr)
500       Вызывает InSection.AddMenuEntry("AnimBlueprint_NewSkeletonChildBlueprint", Label, ToolTip, Icon, UIAction)
504   Если (Algo::NoneOf(CBContext->SelectedAssets, &UE::AnimBlueprint::IsAnimBlueprintTemplate) && Algo::AllOf(CBContext->SelectedAssets, [](const auto& AssetData) { return BPTYPE_Normal == UE::AnimBlueprint::GetBlueprintType(AssetData); } ))
508     Объявляет — const TAttribute<FText> Label = LOCTEXT("AnimBlueprint_FindSkeleton", "Find Skeleton");
509     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AnimBlueprint_FindSkeletonTooltip", "Finds the skeleton used by the selected Anim Blueprints in the content browser.");
510     Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Find");
512     Объявляет — FToolUIAction UIAction;
513     Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteFindSkeleton)
514     Вызывает InSection.AddMenuEntry("AnimBlueprint_FindSkeleton", Label, ToolTip, Icon, UIAction)
517     Объявляет — const TAttribute<FText> Label = LOCTEXT("AnimBlueprint_AssignSkeleton", "Assign Skeleton");
518     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AnimBlueprint_AssignSkeletonTooltip", "Assigns a skeleton to the selected Animation Blueprint(s).");
519     Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.AssignSkeleton");
521     Объявляет — FToolUIAction UIAction;
522     Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteAssignSkeleton)
523     Вызывает InSection.AddMenuEntry("AnimBlueprint_AssignSkeleton", Label, ToolTip, Icon, UIAction)
527     Если (const FAssetData* SelectedAnimBlueprintPtr = CBContext->GetSingleSelectedAssetOfType(UAnimBlueprint::StaticClass(), EIncludeSubclasses::No))
530       Если (SelectedAnimBlueprintPtr && UE::AnimBlueprint::GetBlueprintType(*SelectedAnimBlueprintPtr) != BPTYPE_Interface && !UE::AnimBlueprint::IsAnimBlueprintTemplate(*SelectedAnimBlueprintPtr))
534         Объявляет — const TAttribute<FText> Label = LOCTEXT("AnimBlueprint_CreateTemplate", "Create Template Animation Blueprint");
535         Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AnimBlueprint_CreateTemplateTooltip", "Creates AnimBP Template(s) from the selected Animation Blueprint(s).");
536         Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.CreateAnimAsset");
538         Объявляет — FToolUIAction UIAction;
539         Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteCreateTemplate, *SelectedAnimBlueprintPtr)
540         Вызывает InSection.AddMenuEntry("AnimBlueprint_CreateTemplate", Label, ToolTip, Icon, UIAction)
```

<a id="sym-169709"></a>

## MenuExtension_AnimBlueprint::__anon89bbcb590702::__anon89bbcb590802::__anon89bbcb590902::__anon89bbcb590a02

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.cpp, строка 505 · function

```
MenuExtension_AnimBlueprint::__anon89bbcb590702::__anon89bbcb590802::__anon89bbcb590902::__anon89bbcb590a02(const auto& AssetData)
```

Лямбда AST · строки 505–505

```
505 Захват лямбды — []
505 Возвращает BPTYPE_Normal == UE::AnimBlueprint::GetBlueprintType(AssetData)
```

<a id="sym-169710"></a>

## UAssetDefinition_AnimBlueprint::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.h, строка 21 · function

```
FText UAssetDefinition_AnimBlueprint::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AnimBlueprint", "Animation Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AnimBlueprint", "Animation Blueprint")
```

<a id="sym-169711"></a>

## UAssetDefinition_AnimBlueprint::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.h, строка 22 · prototype

```
FText UAssetDefinition_AnimBlueprint::GetAssetDisplayName(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169690)

<a id="sym-169712"></a>

## UAssetDefinition_AnimBlueprint::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.h, строка 23 · function

```
FLinearColor UAssetDefinition_AnimBlueprint::GetAssetColor() const
```

AST · строки 23–23

```
23 Возвращает FLinearColor(FColor(200, 116, 0))
```

<a id="sym-169713"></a>

## UAssetDefinition_AnimBlueprint::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.h, строка 24 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimBlueprint::GetAssetClass() const
```

Возвращает результат UAnimBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает UAnimBlueprint::StaticClass()
```

<a id="sym-169714"></a>

## UAssetDefinition_AnimBlueprint::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.h, строка 25 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AnimBlueprint::GetAssetCategories() const
```

AST · строки 25–29

```
27 Объявляет — static const auto Categories = { EAssetCategoryPaths::Basic, EAssetCategoryPaths::Animation };
28 Возвращает Categories
```

<a id="sym-169715"></a>

## UAssetDefinition_AnimBlueprint::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.h, строка 31 · prototype

```
EAssetCommandResult UAssetDefinition_AnimBlueprint::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169693)

<a id="sym-169716"></a>

## UAssetDefinition_AnimBlueprint::BuildFilters

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.h, строка 33 · prototype

```
void UAssetDefinition_AnimBlueprint::BuildFilters(TArray<FAssetFilterData> & OutFilters) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169691)

<a id="sym-169717"></a>

## UAssetDefinition_AnimBlueprint::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.h, строка 35 · prototype

```
EAssetCommandResult UAssetDefinition_AnimBlueprint::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169694)

<a id="sym-169718"></a>

## UAssetDefinition_AnimBlueprint::GetFactoryForBlueprintType

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprint.h, строка 39 · prototype

```
UFactory * UAssetDefinition_AnimBlueprint::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169692)

Комментарий исходника

```
UAssetDefinition_Blueprint Implementation
```

<a id="sym-169719"></a>

## UAssetDefinition_AnimBlueprintGeneratedClass::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprintGeneratedClass.h, строка 17 · function

```
FText UAssetDefinition_AnimBlueprintGeneratedClass::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AnimBlueprintGeneratedClass", "Compiled Anim Blueprint Class". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AnimBlueprintGeneratedClass", "Compiled Anim Blueprint Class")
```

<a id="sym-169720"></a>

## UAssetDefinition_AnimBlueprintGeneratedClass::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprintGeneratedClass.h, строка 18 · function

```
FLinearColor UAssetDefinition_AnimBlueprintGeneratedClass::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(240, 156, 0))
```

<a id="sym-169721"></a>

## UAssetDefinition_AnimBlueprintGeneratedClass::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprintGeneratedClass.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimBlueprintGeneratedClass::GetAssetClass() const
```

Возвращает результат UAnimBlueprintGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UAnimBlueprintGeneratedClass::StaticClass()
```

<a id="sym-169722"></a>

## UAssetDefinition_AnimBlueprintGeneratedClass::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimBlueprintGeneratedClass.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AnimBlueprintGeneratedClass::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::Animation };
23 Возвращает Categories
```

<a id="sym-169723"></a>

## UAssetDefinition_AnimComposite::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimComposite.h, строка 19 · function

```
FText UAssetDefinition_AnimComposite::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AnimComposite", "Animation Composite". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AnimComposite", "Animation Composite")
```

<a id="sym-169724"></a>

## UAssetDefinition_AnimComposite::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimComposite.h, строка 20 · function

```
FLinearColor UAssetDefinition_AnimComposite::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(181, 230, 29))
```

<a id="sym-169725"></a>

## UAssetDefinition_AnimComposite::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimComposite.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimComposite::GetAssetClass() const
```

Возвращает результат UAnimComposite::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает UAnimComposite::StaticClass()
```

<a id="sym-169726"></a>

## MenuExtension_AnimMontage::HasParentAsset

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimMontage.cpp, строка 21 · function

```
TOptional<bool> MenuExtension_AnimMontage::HasParentAsset(const FAssetData & AnimMontage)
```

AST · строки 21–30

```
23 Объявляет — bool bHasParentAsset = false;
24 Если (!AnimMontage.GetTagValue<bool>(NAME_HasParentAsset, bHasParentAsset))
26   Возвращает TOptional<bool>()
29 Возвращает bHasParentAsset
```

<a id="sym-169727"></a>

## MenuExtension_AnimMontage::ExecuteCreateChildAnimMontage

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimMontage.cpp, строка 32 · function

```
void MenuExtension_AnimMontage::ExecuteCreateChildAnimMontage(const FToolMenuContext & InContext)
```

AST · строки 32–64

```
34 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
35 Объявляет — TArray<UAnimMontage*> AnimMontages = Context->LoadSelectedObjects<UAnimMontage>();
38 Объявляет — bool bContainsChildMontage = false;
39 Перебор — for (UAnimMontage* AnimMontage : AnimMontages)
41   Обновляет bContainsChildMontage операцией |= с AnimMontage->HasParentAsset()
42   Если (bContainsChildMontage)
44     Выходит из ближайшего цикла или switch — break;
48 Если (!bContainsChildMontage && AnimMontages.Num() > 0)
50   Объявляет — TArray<UObject*> ObjectsToSync;
52   Перебор — for (UAnimMontage* ParentMontage : AnimMontages)
54     Объявляет — UAnimMontage* NewAsset = AnimationEditorUtils::CreateAnimationAsset<UAnimMontage>(ParentMontage->GetSkeleton(), ParentMontage->GetOutermost()->GetName(), TEXT("_Child"));
55     Если (NewAsset)
57       Вызывает NewAsset->SetParentAsset(ParentMontage)
58       Вызывает ObjectsToSync.Add(NewAsset)
62   Вызывает IAssetTools::Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-169728"></a>

## MenuExtension_AnimMontage::__anon3b52214f0102

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimMontage.cpp, строка 66 · function

```
MenuExtension_AnimMontage::__anon3b52214f0102
```

Лямбда AST · строки 66–90

```
66 Захват лямбды — []
67 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UAnimMontage::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection); // Only show create child montage option if none of the selected assets are child montages. if (!CBContext->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return HasParentAsset(InAsset).Get(false); })) { const TAttribute<FText> Label = LOCTEXT("AnimMontage_CreateChildMontage", "Create Child Montage"); const TAttribute<FText> ToolTip = LOCTEXT("AnimMontage_CreateChildMontageTooltip", "Create Child Animation Montage and remap to another animation assets."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimMontage"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateChildAnimMontage); InSection.AddMenuEntry("AnimMontage_CreateChildMontage", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-169729"></a>

## MenuExtension_AnimMontage::__anon3b52214f0102::__anon3b52214f0202

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimMontage.cpp, строка 68 · function

```
MenuExtension_AnimMontage::__anon3b52214f0102::__anon3b52214f0202()
```

Лямбда AST · строки 68–89

```
67 Захват лямбды — []
69 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
70 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UAnimMontage::StaticClass());
72 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
73 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection); // Only show create child montage option if none of the selected assets are child montages. if (!CBContext->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return HasParentAsset(InAsset).Get(false); })) { const TAttribute<FText> Label = LOCTEXT("AnimMontage_CreateChildMontage", "Create Child Montage"); const TAttribute<FText> ToolTip = LOCTEXT("AnimMontage_CreateChildMontageTooltip", "Create Child Animation Montage and remap to another animation assets."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimMontage"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateChildAnimMontage); InSection.AddMenuEntry("AnimMontage_CreateChildMontage", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-169730"></a>

## MenuExtension_AnimMontage::__anon3b52214f0102::__anon3b52214f0202::__anon3b52214f0302

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimMontage.cpp, строка 74 · function

```
MenuExtension_AnimMontage::__anon3b52214f0102::__anon3b52214f0202::__anon3b52214f0302(FToolMenuSection& InSection)
```

Лямбда AST · строки 74–88

```
73 Захват лямбды — []
75 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection);
78 Если (!CBContext->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return HasParentAsset(InAsset).Get(false); }))
80   Объявляет — const TAttribute<FText> Label = LOCTEXT("AnimMontage_CreateChildMontage", "Create Child Montage");
81   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AnimMontage_CreateChildMontageTooltip", "Create Child Animation Montage and remap to another animation assets.");
82   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimMontage");
84   Объявляет — FToolUIAction UIAction;
85   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteCreateChildAnimMontage)
86   Вызывает InSection.AddMenuEntry("AnimMontage_CreateChildMontage", Label, ToolTip, Icon, UIAction)
```

<a id="sym-169731"></a>

## MenuExtension_AnimMontage::__anon3b52214f0102::__anon3b52214f0202::__anon3b52214f0302::__anon3b52214f0402

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimMontage.cpp, строка 78 · function

```
MenuExtension_AnimMontage::__anon3b52214f0102::__anon3b52214f0202::__anon3b52214f0302::__anon3b52214f0402(const FAssetData& InAsset)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — []
78 Возвращает HasParentAsset(InAsset).Get(false)
```

<a id="sym-169732"></a>

## UAssetDefinition_AnimMontage::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimMontage.h, строка 19 · function

```
FText UAssetDefinition_AnimMontage::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AnimMontage", "Animation Montage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AnimMontage", "Animation Montage")
```

<a id="sym-169733"></a>

## UAssetDefinition_AnimMontage::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimMontage.h, строка 20 · function

```
FLinearColor UAssetDefinition_AnimMontage::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(100, 100, 255))
```

<a id="sym-169734"></a>

## UAssetDefinition_AnimMontage::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimMontage.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimMontage::GetAssetClass() const
```

Возвращает результат UAnimMontage::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает UAnimMontage::StaticClass()
```

<a id="sym-169735"></a>

## MenuExtension_AnimSequence::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimSequence.cpp, строка 31 · prototype

```
MenuExtension_AnimSequence::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnConfigureFactory,class UFactory *,class UAnimSequence *)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnConfigureFactory,class UFactory *,class UAnimSequence *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-169736"></a>

## MenuExtension_AnimSequence::ExecuteNewAnimComposite

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimSequence.cpp, строка 41 · function

```
void MenuExtension_AnimSequence::ExecuteNewAnimComposite(const FToolMenuContext & InContext)
```

AST · строки 41–53

```
43 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
45 Вызывает IAssetTools::Get().CreateAssetsFrom<UAnimSequence>( CBContext->LoadSelectedObjects<UAnimSequence>(), UAnimComposite::StaticClass(), TEXT("_Composite"), [](UAnimSequence* SourceObject) { UAnimCompositeFactory* Factory = NewObject<UAnimCompositeFactory>(); Factory->SourceAnimation = SourceObject; return Factory; } )
```

<a id="sym-169737"></a>

## MenuExtension_AnimSequence::ExecuteNewAnimComposite::__anone142339d0102

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimSequence.cpp, строка 47 · function

```
MenuExtension_AnimSequence::ExecuteNewAnimComposite::__anone142339d0102(UAnimSequence* SourceObject)
```

Лямбда AST · строки 47–51

```
46 Захват лямбды — []
48 Объявляет — UAnimCompositeFactory* Factory = NewObject<UAnimCompositeFactory>();
49 Записывает в Factory->SourceAnimation значение SourceObject
50 Возвращает Factory
```

<a id="sym-169738"></a>

## MenuExtension_AnimSequence::ExecuteNewAnimMontage

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimSequence.cpp, строка 55 · function

```
void MenuExtension_AnimSequence::ExecuteNewAnimMontage(const FToolMenuContext & InContext)
```

AST · строки 55–67

```
57 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
59 Вызывает IAssetTools::Get().CreateAssetsFrom<UAnimSequence>( CBContext->LoadSelectedObjects<UAnimSequence>(), UAnimMontage::StaticClass(), TEXT("_Montage"), [](UAnimSequence* SourceObject) { UAnimMontageFactory* Factory = NewObject<UAnimMontageFactory>(); Factory->SourceAnimation = SourceObject; return Factory; } )
```

<a id="sym-169739"></a>

## MenuExtension_AnimSequence::ExecuteNewAnimMontage::__anone142339d0202

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimSequence.cpp, строка 61 · function

```
MenuExtension_AnimSequence::ExecuteNewAnimMontage::__anone142339d0202(UAnimSequence* SourceObject)
```

Лямбда AST · строки 61–65

```
60 Захват лямбды — []
62 Объявляет — UAnimMontageFactory* Factory = NewObject<UAnimMontageFactory>();
63 Записывает в Factory->SourceAnimation значение SourceObject
64 Возвращает Factory
```

<a id="sym-169740"></a>

## MenuExtension_AnimSequence::ExecuteNewAnimStreamable

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimSequence.cpp, строка 69 · function

```
void MenuExtension_AnimSequence::ExecuteNewAnimStreamable(const FToolMenuContext & InContext)
```

AST · строки 69–81

```
71 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
73 Вызывает IAssetTools::Get().CreateAssetsFrom<UAnimSequence>( CBContext->LoadSelectedObjects<UAnimSequence>(), UAnimStreamable::StaticClass(), TEXT("_Streamable"), [](UAnimSequence* SourceObject) { UAnimStreamableFactory* Factory = NewObject<UAnimStreamableFactory>(); Factory->SourceAnimation = SourceObject; return Factory; } )
```

<a id="sym-169741"></a>

## MenuExtension_AnimSequence::ExecuteNewAnimStreamable::__anone142339d0302

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimSequence.cpp, строка 75 · function

```
MenuExtension_AnimSequence::ExecuteNewAnimStreamable::__anone142339d0302(UAnimSequence* SourceObject)
```

Лямбда AST · строки 75–79

```
74 Захват лямбды — []
76 Объявляет — UAnimStreamableFactory* Factory = NewObject<UAnimStreamableFactory>();
77 Записывает в Factory->SourceAnimation значение SourceObject
78 Возвращает Factory
```

<a id="sym-169742"></a>

## MenuExtension_AnimSequence::ExecuteNewPoseAsset

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimSequence.cpp, строка 83 · function

```
void MenuExtension_AnimSequence::ExecuteNewPoseAsset(const FToolMenuContext & InContext)
```

AST · строки 83–95

```
85 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
87 Вызывает IAssetTools::Get().CreateAssetsFrom<UAnimSequence>( CBContext->LoadSelectedObjects<UAnimSequence>(), UPoseAsset::StaticClass(), TEXT("_PoseAsset"), [](UAnimSequence* SourceObject) { UPoseAssetFactory* Factory = NewObject<UPoseAssetFactory>(); Factory->SourceAnimation = SourceObject; return Factory->ConfigureProperties() ? Factory : nullptr; } )
```

<a id="sym-169743"></a>

## MenuExtension_AnimSequence::ExecuteNewPoseAsset::__anone142339d0402

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimSequence.cpp, строка 89 · function

```
MenuExtension_AnimSequence::ExecuteNewPoseAsset::__anone142339d0402(UAnimSequence* SourceObject)
```

Лямбда AST · строки 89–93

```
88 Захват лямбды — []
90 Объявляет — UPoseAssetFactory* Factory = NewObject<UPoseAssetFactory>();
91 Записывает в Factory->SourceAnimation значение SourceObject
92 Возвращает Factory->ConfigureProperties() ? Factory : nullptr
```

<a id="sym-169744"></a>

## MenuExtension_AnimSequence::FillCreateMenu

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimSequence.cpp, строка 97 · function

```
void MenuExtension_AnimSequence::FillCreateMenu(UToolMenu * Menu)
```

AST · строки 97–149

```
99 Объявляет — IAssetTools& AssetTools = IAssetTools::Get();
101 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("CreateAssetsMenu");
103 Если (AssetTools.IsAssetClassSupported(UAnimComposite::StaticClass()))
105   Объявляет — const TAttribute<FText> Label = LOCTEXT("AnimSequence_NewAnimComposite", "Create AnimComposite");
106   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AnimSequence_NewAnimCompositeTooltip", "Creates an AnimComposite using the selected anim sequence.");
107   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimComposite");
109   Объявляет — FToolUIAction UIAction;
110   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteNewAnimComposite)
111   Вызывает Section.AddMenuEntry("AnimSequence_NewAnimComposite", Label, ToolTip, Icon, UIAction)
114 Если (AssetTools.IsAssetClassSupported(UAnimMontage::StaticClass()))
116   Объявляет — const TAttribute<FText> Label = LOCTEXT("AnimSequence_NewAnimMontage", "Create AnimMontage");
117   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AnimSequence_NewAnimMontageTooltip", "Creates an AnimMontage using the selected anim sequence.");
118   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimMontage");
120   Объявляет — FToolUIAction UIAction;
121   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteNewAnimMontage)
122   Вызывает Section.AddMenuEntry("AnimSequence_NewAnimMontage", Label, ToolTip, Icon, UIAction)
125 Если (GEnableAnimStreamable == 1)
127   Если (AssetTools.IsAssetClassSupported(UAnimStreamable::StaticClass()))
129     Объявляет — const TAttribute<FText> Label = LOCTEXT("AnimSequence_NewAnimStreamable", "Create AnimStreamable");
130     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AnimSequence_NewAnimStreamableTooltip", "Creates an AnimStreamable using the selected anim sequence.");
131     Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimMontage");
133     Объявляет — FToolUIAction UIAction;
134     Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteNewAnimStreamable)
135     Вызывает Section.AddMenuEntry("AnimSequence_NewAnimStreamable", Label, ToolTip, Icon, UIAction)
139 Если (AssetTools.IsAssetClassSupported(UPoseAsset::StaticClass()))
141   Объявляет — const TAttribute<FText> Label = LOCTEXT("AnimSequence_NewPoseAsset", "Create PoseAsset");
142   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AnimSequence_NewPoseAssetTooltip", "Creates an PoseAsset using the selected anim sequence.");
143   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.PoseAsset");
145   Объявляет — FToolUIAction UIAction;
146   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteNewPoseAsset)
147   Вызывает Section.AddMenuEntry("AnimSequence_NewPoseAsset", Label, ToolTip, Icon, UIAction)
```

<a id="sym-169745"></a>

## MenuExtension_AnimSequence::ExecuteReimportWithNewSource

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimSequence.cpp, строка 151 · function

```
void MenuExtension_AnimSequence::ExecuteReimportWithNewSource(const FToolMenuContext & InContext)
```

AST · строки 151–160

```
153 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
154 Объявляет — TArray<UObject*> ReimportAssets = CBContext->LoadSelectedObjects<UObject>();
156 Объявляет — const bool bShowNotification = !FApp::IsUnattended();
157 Объявляет — const bool bReimportWithNewFile = true;
158 Объявляет — const int32 SourceFileIndex = INDEX_NONE;
159 Вызывает FReimportManager::Instance()->ValidateAllSourceFileAndReimport(ReimportAssets, bShowNotification, SourceFileIndex, bReimportWithNewFile)
```

<a id="sym-169746"></a>

## MenuExtension_AnimSequence::__anone142339d0502

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimSequence.cpp, строка 162 · function

```
MenuExtension_AnimSequence::__anone142339d0502
```

Лямбда AST · строки 162–198

```
162 Захват лямбды — []
163 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UAnimSequence::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { IAssetTools& AssetTools = IAssetTools::Get(); if (AssetTools.IsAssetClassSupported(UAnimComposite::StaticClass()) || AssetTools.IsAssetClassSupported(UAnimMontage::StaticClass()) || AssetTools.IsAssetClassSupported(UAnimStreamable::StaticClass()) || AssetTools.IsAssetClassSupported(UPoseAsset::StaticClass())) { InSection.AddSubMenu( "AnimSequence_CreateAnimSubmenu", LOCTEXT("CreateAnimSubmenu", "Create"), LOCTEXT("CreateAnimSubmenu_ToolTip", "Create assets from this anim sequence"), FNewToolMenuDelegate::CreateStatic(&FillCreateMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.CreateAnimAsset") ); } { const TAttribute<FText> Label = LOCTEXT("AnimSequence_ReimportWithNewSource", "Reimport with New Source"); const TAttribute<FText> ToolTip = LOCTEXT("AnimSequence_ReimportWithNewSourceTooltip", "Reimport the selected sequence(s) from a new source file."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.ReimportAnim"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteReimportWithNewSource); InSection.AddMenuEntry("AnimSequence_ReimportWithNewSource", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-169747"></a>

## MenuExtension_AnimSequence::__anone142339d0502::__anone142339d0602

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimSequence.cpp, строка 164 · function

```
MenuExtension_AnimSequence::__anone142339d0502::__anone142339d0602()
```

Лямбда AST · строки 164–197

```
163 Захват лямбды — []
165 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
166 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UAnimSequence::StaticClass());
168 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
169 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { IAssetTools& AssetTools = IAssetTools::Get(); if (AssetTools.IsAssetClassSupported(UAnimComposite::StaticClass()) || AssetTools.IsAssetClassSupported(UAnimMontage::StaticClass()) || AssetTools.IsAssetClassSupported(UAnimStreamable::StaticClass()) || AssetTools.IsAssetClassSupported(UPoseAsset::StaticClass())) { InSection.AddSubMenu( "AnimSequence_CreateAnimSubmenu", LOCTEXT("CreateAnimSubmenu", "Create"), LOCTEXT("CreateAnimSubmenu_ToolTip", "Create assets from this anim sequence"), FNewToolMenuDelegate::CreateStatic(&FillCreateMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.CreateAnimAsset") ); } { const TAttribute<FText> Label = LOCTEXT("AnimSequence_ReimportWithNewSource", "Reimport with New Source"); const TAttribute<FText> ToolTip = LOCTEXT("AnimSequence_ReimportWithNewSourceTooltip", "Reimport the selected sequence(s) from a new source file."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.ReimportAnim"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteReimportWithNewSource); InSection.AddMenuEntry("AnimSequence_ReimportWithNewSource", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-169748"></a>

## MenuExtension_AnimSequence::__anone142339d0502::__anone142339d0602::__anone142339d0702

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimSequence.cpp, строка 170 · function

```
MenuExtension_AnimSequence::__anone142339d0502::__anone142339d0602::__anone142339d0702(FToolMenuSection& InSection)
```

Лямбда AST · строки 170–196

```
169 Захват лямбды — []
171 Объявляет — IAssetTools& AssetTools = IAssetTools::Get();
173 Если (AssetTools.IsAssetClassSupported(UAnimComposite::StaticClass()) || AssetTools.IsAssetClassSupported(UAnimMontage::StaticClass()) || AssetTools.IsAssetClassSupported(UAnimStreamable::StaticClass()) || AssetTools.IsAssetClassSupported(UPoseAsset::StaticClass()))
178   Вызывает InSection.AddSubMenu( "AnimSequence_CreateAnimSubmenu", LOCTEXT("CreateAnimSubmenu", "Create"), LOCTEXT("CreateAnimSubmenu_ToolTip", "Create assets from this anim sequence"), FNewToolMenuDelegate::CreateStatic(&FillCreateMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.CreateAnimAsset") )
188 Объявляет — const TAttribute<FText> Label = LOCTEXT("AnimSequence_ReimportWithNewSource", "Reimport with New Source");
189 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AnimSequence_ReimportWithNewSourceTooltip", "Reimport the selected sequence(s) from a new source file.");
190 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.ReimportAnim");
192 Объявляет — FToolUIAction UIAction;
193 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteReimportWithNewSource)
194 Вызывает InSection.AddMenuEntry("AnimSequence_ReimportWithNewSource", Label, ToolTip, Icon, UIAction)
```

<a id="sym-169749"></a>

## UAssetDefinition_AnimSequence::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimSequence.h, строка 19 · function

```
FText UAssetDefinition_AnimSequence::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AnimSequence", "Animation Sequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AnimSequence", "Animation Sequence")
```

<a id="sym-169750"></a>

## UAssetDefinition_AnimSequence::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimSequence.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimSequence::GetAssetClass() const
```

Возвращает результат UAnimSequence::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UAnimSequence::StaticClass()
```

<a id="sym-169751"></a>

## UAssetDefinition_AnimSequence::CanImport

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimSequence.h, строка 21 · function

```
bool UAssetDefinition_AnimSequence::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-169752"></a>

## UAssetDefinition_AnimStreamable::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimStreamable.h, строка 19 · function

```
FText UAssetDefinition_AnimStreamable::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AnimStreamable", "Streamable Animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AnimStreamable", "Streamable Animation")
```

<a id="sym-169753"></a>

## UAssetDefinition_AnimStreamable::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimStreamable.h, строка 20 · function

```
FLinearColor UAssetDefinition_AnimStreamable::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(181, 230, 29))
```

<a id="sym-169754"></a>

## UAssetDefinition_AnimStreamable::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimStreamable.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimStreamable::GetAssetClass() const
```

Возвращает результат UAnimStreamable::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает UAnimStreamable::StaticClass()
```

<a id="sym-169755"></a>

## UE::AnimationAsset::ReplaceMissingSkeleton

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimationAsset.cpp, строка 24 · function

```
bool UE::AnimationAsset::ReplaceMissingSkeleton(const TArray<TWeakObjectPtr<UAnimationAsset>> & InAnimationAssets)
```

AST · строки 24–33

```
27 Объявляет — const TArray<TWeakObjectPtr<UObject>> AnimsToFix = TArray<TWeakObjectPtr<UObject>>(InAnimationAssets);
30 Объявляет — const TSharedPtr<SReplaceMissingSkeletonDialog> PickSkeletonWindow = SNew(SReplaceMissingSkeletonDialog).AnimAssets(AnimsToFix);
31 Объявляет — const bool bWasSkeletonReplaced = PickSkeletonWindow.Get()->ShowModal();
32 Возвращает bWasSkeletonReplaced
```

<a id="sym-169756"></a>

## UE::AnimationAsset::OpenAnimAssetEditor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimationAsset.cpp, строка 35 · function

```
void UE::AnimationAsset::OpenAnimAssetEditor(const TArrayView<UAnimationAsset * > & InAnimAssets,bool bForceNewEditor,EToolkitMode::Type Mode,TSharedPtr<IToolkitHost> ToolkitHost)
```

AST с фрагментами · строки 35–139

```
37 Ветка препроцессора — #if WITH_EDITOR
39   Объявляет — const UPersonaOptions* PersonaOptions = GetDefault<UPersonaOptions>();
40   Вызывает check(PersonaOptions)
41   Обновляет bForceNewEditor операцией |= с PersonaOptions->bAlwaysOpenAnimationAssetsInNewTab
45 Обновляет bForceNewEditor операцией |= с FSlateApplication::Get().GetModifierKeys().IsShiftDown()
48 Перебор — for (UAnimationAsset* AnimAsset : InAnimAssets)
50   Объявляет — USkeleton* AnimSkeleton = AnimAsset->GetSkeleton();
51   Если (!AnimSkeleton)
53     Объявляет — FText ShouldRetargetMessage = LOCTEXT("ShouldRetargetAnimAsset_Message", "Could not find the skeleton for Anim '{AnimName}' Would you like to choose a new one?");
55     Объявляет — FFormatNamedArguments Arguments;
56     Вызывает Arguments.Add(TEXT("AnimName"), FText::FromString(AnimAsset->GetName()))
58     Если (FMessageDialog::Open(EAppMsgType::YesNo, FText::Format(ShouldRetargetMessage, Arguments)) == EAppReturnType::Yes)
60       Объявляет — TArray<TWeakObjectPtr<UAnimationAsset>> AssetsToRetarget;
61       Вызывает AssetsToRetarget.Add(AnimAsset)
62       Объявляет — const bool bSkeletonReplaced = ReplaceMissingSkeleton(AssetsToRetarget);
63       Если (!bSkeletonReplaced)
65         Завершает вызов без значения
68     Иначе
70       Завершает вызов без значения
75   Объявляет — const bool bBringToFrontIfOpen = true;
76   Ветка препроцессора — #if WITH_EDITOR
77     Если (IAssetEditorInstance* EditorInstance = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimAsset, bBringToFrontIfOpen))
79       Вызывает EditorInstance->FocusWindow()
81     Фрагмент с неоднозначным синтаксисом — else
85   Объявляет — bool bSingleAsset = InAnimAssets.Num() == 1;
86   Объявляет — bool bFoundEditor = false;
87   Если (bSingleAsset && !bForceNewEditor)
90     Объявляет — TArray<UObject*> AllEditedAssets;
91     Ветка препроцессора — #if WITH_EDITOR
92       Записывает в AllEditedAssets значение GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->GetAllEditedAssets()
94     Объявляет — UAnimationAsset* CompatibleEditedAsset = nullptr;
95     Перебор — for (UObject* EditedAsset : AllEditedAssets)
97       Объявляет — UAnimationAsset* EditedAnimAsset = Cast<UAnimationAsset>(EditedAsset);
98       Если (EditedAnimAsset && EditedAnimAsset->GetSkeleton() == AnimAsset->GetSkeleton())
100         Записывает в CompatibleEditedAsset значение EditedAnimAsset
101         Выходит из ближайшего цикла или switch — break;
106     Если (CompatibleEditedAsset)
109       Объявляет — TArray<IAssetEditorInstance*> AssetEditors;
110       Ветка препроцессора — #if WITH_EDITOR
111         Записывает в AssetEditors значение GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorsForAsset(CompatibleEditedAsset)
113       Перебор — for (IAssetEditorInstance* ExistingEditor : AssetEditors)
115         Если (ExistingEditor->GetEditorName() == FName("AnimationEditor"))
118           Объявляет — IAnimationEditor* AnimEditor = static_cast<IAnimationEditor*>(ExistingEditor);
119           Если (AnimEditor->GetPersonaToolkit()->GetSkeleton() == AnimAsset->GetSkeleton())
121             Вызывает AnimEditor->SetAnimationAsset(AnimAsset)
122             Вызывает AnimEditor->FocusWindow()
123             Записывает в bFoundEditor значение true
124             Выходит из ближайшего цикла или switch — break;
132   Если (!bFoundEditor)
134     Объявляет — IAnimationEditorModule& AnimationEditorModule = FModuleManager::LoadModuleChecked<IAnimationEditorModule>("AnimationEditor");
135     Вызывает AnimationEditorModule.CreateAnimationEditor(Mode, ToolkitHost, AnimAsset)
```

<a id="sym-169757"></a>

## UAssetDefinition_AnimationAsset::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimationAsset.cpp, строка 142 · function

```
EAssetCommandResult UAssetDefinition_AnimationAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 142–147

```
144 Вызывает UE::AnimationAsset::OpenAnimAssetEditor(OpenArgs.LoadObjects<UAnimationAsset>(), false, OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost)
146 Возвращает EAssetCommandResult::Handled
```

<a id="sym-169758"></a>

## UAssetDefinition_AnimationAsset::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimationAsset.cpp, строка 149 · function

```
UThumbnailInfo * UAssetDefinition_AnimationAsset::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

AST · строки 149–152

```
151 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAssetData.GetAsset(), USceneThumbnailInfo::StaticClass())
```

<a id="sym-169759"></a>

## MenuExtension_AnimationAsset::ExecuteOpenInNewWindow

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimationAsset.cpp, строка 159 · function

```
void MenuExtension_AnimationAsset::ExecuteOpenInNewWindow(const FToolMenuContext & InContext)
```

AST · строки 159–165

```
161 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
162 Объявляет — TArray<UAnimationAsset*> AnimationAssets = Context->LoadSelectedObjects<UAnimationAsset>();
164 Вызывает UE::AnimationAsset::OpenAnimAssetEditor(AnimationAssets, true, EToolkitMode::Standalone, nullptr)
```

<a id="sym-169760"></a>

## MenuExtension_AnimationAsset::ExecuteFindSkeleton

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimationAsset.cpp, строка 167 · function

```
void MenuExtension_AnimationAsset::ExecuteFindSkeleton(const FToolMenuContext & InContext)
```

AST · строки 167–184

```
169 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
171 Объявляет — TArray<UObject*> ObjectsToSync;
172 Перебор — for (UAnimationAsset* AnimationAsset : Context->LoadSelectedObjects<UAnimationAsset>())
174   Если (USkeleton* Skeleton = AnimationAsset->GetSkeleton())
176     Вызывает ObjectsToSync.AddUnique(Skeleton)
180 Если ( ObjectsToSync.Num() > 0 )
182   Вызывает IAssetTools::Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-169761"></a>

## MenuExtension_AnimationAsset::ExecuteReplaceSkeleton

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimationAsset.cpp, строка 186 · function

```
void MenuExtension_AnimationAsset::ExecuteReplaceSkeleton(const FToolMenuContext & InContext)
```

AST · строки 186–192

```
188 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
189 Объявляет — TArray<UAnimationAsset*> AnimationAssets = Context->LoadSelectedObjects<UAnimationAsset>();
191 Вызывает UE::AnimationAsset::ReplaceMissingSkeleton(TArray<TWeakObjectPtr<UAnimationAsset>>(AnimationAssets))
```

<a id="sym-169762"></a>

## MenuExtension_AnimationAsset::__anon9c91f8ff0102

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimationAsset.cpp, строка 194 · function

```
MenuExtension_AnimationAsset::__anon9c91f8ff0102
```

Лямбда AST · строки 194–232

```
194 Захват лямбды — []
195 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UAnimationAsset::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("AnimSequenceBase_OpenInNewWindow", "Open In New Window"); const TAttribute<FText> ToolTip = LOCTEXT("AnimSequenceBase_OpenInNewWindowTooltip", "Will always open asset in a new window, and not re-use existing window. (Shift+Double-Click)"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.OpenInExternalEditor"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteOpenInNewWindow); InSection.AddMenuEntry("AnimSequenceBase_OpenInNewWindow", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("AnimSequenceBase_FindSkeleton", "Find Skeleton"); const TAttribute<FText> ToolTip = LOCTEXT("AnimSequenceBase_FindSkeletonTooltip", "Finds the skeleton for the selected assets in the content browser."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Find"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindSkeleton); InSection.AddMenuEntry("AnimSequenceBase_FindSkeleton", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("AnimSequenceBase_ReplaceSkeleton", "Replace Skeleton"); const TAttribute<FText> ToolTip = LOCTEXT("AnimSequenceBase_ReplaceSkeletonTooltip", "Associate a different skeleton with the selected animation assets in the content browser."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.RetargetManager"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteReplaceSkeleton); InSection.AddMenuEntry("AnimSequenceBase_ReplaceSkeleton", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-169763"></a>

## MenuExtension_AnimationAsset::__anon9c91f8ff0102::__anon9c91f8ff0202

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimationAsset.cpp, строка 196 · function

```
MenuExtension_AnimationAsset::__anon9c91f8ff0102::__anon9c91f8ff0202()
```

Лямбда AST · строки 196–231

```
195 Захват лямбды — []
197 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
198 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UAnimationAsset::StaticClass());
200 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
201 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("AnimSequenceBase_OpenInNewWindow", "Open In New Window"); const TAttribute<FText> ToolTip = LOCTEXT("AnimSequenceBase_OpenInNewWindowTooltip", "Will always open asset in a new window, and not re-use existing window. (Shift+Double-Click)"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.OpenInExternalEditor"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteOpenInNewWindow); InSection.AddMenuEntry("AnimSequenceBase_OpenInNewWindow", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("AnimSequenceBase_FindSkeleton", "Find Skeleton"); const TAttribute<FText> ToolTip = LOCTEXT("AnimSequenceBase_FindSkeletonTooltip", "Finds the skeleton for the selected assets in the content browser."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Find"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteFindSkeleton); InSection.AddMenuEntry("AnimSequenceBase_FindSkeleton", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("AnimSequenceBase_ReplaceSkeleton", "Replace Skeleton"); const TAttribute<FText> ToolTip = LOCTEXT("AnimSequenceBase_ReplaceSkeletonTooltip", "Associate a different skeleton with the selected animation assets in the content browser."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.RetargetManager"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteReplaceSkeleton); InSection.AddMenuEntry("AnimSequenceBase_ReplaceSkeleton", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-169764"></a>

## MenuExtension_AnimationAsset::__anon9c91f8ff0102::__anon9c91f8ff0202::__anon9c91f8ff0302

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimationAsset.cpp, строка 202 · function

```
MenuExtension_AnimationAsset::__anon9c91f8ff0102::__anon9c91f8ff0202::__anon9c91f8ff0302(FToolMenuSection& InSection)
```

Лямбда AST · строки 202–230

```
201 Захват лямбды — []
204 Объявляет — const TAttribute<FText> Label = LOCTEXT("AnimSequenceBase_OpenInNewWindow", "Open In New Window");
205 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AnimSequenceBase_OpenInNewWindowTooltip", "Will always open asset in a new window, and not re-use existing window. (Shift+Double-Click)");
206 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.OpenInExternalEditor");
208 Объявляет — FToolUIAction UIAction;
209 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteOpenInNewWindow)
210 Вызывает InSection.AddMenuEntry("AnimSequenceBase_OpenInNewWindow", Label, ToolTip, Icon, UIAction)
213 Объявляет — const TAttribute<FText> Label = LOCTEXT("AnimSequenceBase_FindSkeleton", "Find Skeleton");
214 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AnimSequenceBase_FindSkeletonTooltip", "Finds the skeleton for the selected assets in the content browser.");
215 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Find");
217 Объявляет — FToolUIAction UIAction;
218 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteFindSkeleton)
219 Вызывает InSection.AddMenuEntry("AnimSequenceBase_FindSkeleton", Label, ToolTip, Icon, UIAction)
222 Объявляет — const TAttribute<FText> Label = LOCTEXT("AnimSequenceBase_ReplaceSkeleton", "Replace Skeleton");
223 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AnimSequenceBase_ReplaceSkeletonTooltip", "Associate a different skeleton with the selected animation assets in the content browser.");
224 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.RetargetManager");
226 Объявляет — FToolUIAction UIAction;
227 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteReplaceSkeleton)
228 Вызывает InSection.AddMenuEntry("AnimSequenceBase_ReplaceSkeleton", Label, ToolTip, Icon, UIAction)
```

<a id="sym-169765"></a>

## UAssetDefinition_AnimationAsset::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimationAsset.h, строка 17 · function

```
FText UAssetDefinition_AnimationAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AnimationAsset", "AnimationAsset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AnimationAsset", "AnimationAsset")
```

<a id="sym-169766"></a>

## UAssetDefinition_AnimationAsset::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimationAsset.h, строка 18 · function

```
FLinearColor UAssetDefinition_AnimationAsset::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(80, 123, 72))
```

<a id="sym-169767"></a>

## UAssetDefinition_AnimationAsset::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimationAsset.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimationAsset::GetAssetClass() const
```

Возвращает результат UAnimationAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UAnimationAsset::StaticClass()
```

<a id="sym-169768"></a>

## UAssetDefinition_AnimationAsset::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimationAsset.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AnimationAsset::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::Animation };
23 Возвращает Categories
```

<a id="sym-169769"></a>

## UAssetDefinition_AnimationAsset::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimationAsset.h, строка 25 · prototype

```
UThumbnailInfo * UAssetDefinition_AnimationAsset::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169758)

<a id="sym-169770"></a>

## UAssetDefinition_AnimationAsset::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_AnimationAsset.h, строка 26 · prototype

```
EAssetCommandResult UAssetDefinition_AnimationAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169757)

<a id="sym-169771"></a>

## UAssetDefinition_BlendSpace::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_BlendSpace.h, строка 19 · function

```
FText UAssetDefinition_BlendSpace::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_BlendSpace", "Blend Space". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_BlendSpace", "Blend Space")
```

<a id="sym-169772"></a>

## UAssetDefinition_BlendSpace::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_BlendSpace.h, строка 20 · function

```
FLinearColor UAssetDefinition_BlendSpace::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(255, 168, 111))
```

<a id="sym-169773"></a>

## UAssetDefinition_BlendSpace::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_BlendSpace.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_BlendSpace::GetAssetClass() const
```

Возвращает результат UBlendSpace::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает UBlendSpace::StaticClass()
```

<a id="sym-169774"></a>

## UAssetDefinition_BlendSpace1D::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_BlendSpace1D.h, строка 19 · function

```
FText UAssetDefinition_BlendSpace1D::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_BlendSpace1D", "Blend Space 1D". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_BlendSpace1D", "Blend Space 1D")
```

<a id="sym-169775"></a>

## UAssetDefinition_BlendSpace1D::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_BlendSpace1D.h, строка 20 · function

```
FLinearColor UAssetDefinition_BlendSpace1D::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(255, 180, 130))
```

<a id="sym-169776"></a>

## UAssetDefinition_BlendSpace1D::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_BlendSpace1D.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_BlendSpace1D::GetAssetClass() const
```

Возвращает результат UBlendSpace1D::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает UBlendSpace1D::StaticClass()
```

<a id="sym-169777"></a>

## UAssetDefinition_BlendSpace1D::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_BlendSpace1D.h, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_BlendSpace1D::GetAssetCategories() const
```

AST · строки 22–26

```
24 Объявляет — static const auto Categories = { EAssetCategoryPaths::Animation / NSLOCTEXT("AssetTypeActions", "AnimLegacySubMenu", "Legacy") };
25 Возвращает Categories
```

<a id="sym-169778"></a>

## MenuExtension_PoseAsset::ExecuteUpdateSource

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_PoseAsset.cpp, строка 21 · function

```
void MenuExtension_PoseAsset::ExecuteUpdateSource(const FToolMenuContext & InContext)
```

AST · строки 21–43

```
23 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
25 Объявляет — FScopedTransaction Transaction(LOCTEXT("PoseUpdateSource", "Updating Source Animation for Pose"));
26 Перебор — for (UPoseAsset* PoseAsset : CBContext->LoadSelectedObjects<UPoseAsset>())
28   Если (UAnimSequence* SourceAnimation = PoseAsset->SourceAnimation)
30     Если (IAnimationDataModel* SourceAnimationDataModel = SourceAnimation->GetDataModel())
32       Если (PoseAsset->SourceAnimationRawDataGUID.IsValid() && PoseAsset->SourceAnimationRawDataGUID != PoseAsset->GetSourceAnimationGuid())
34         Если (PoseAsset->GetSkeleton()->IsCompatibleForEditor(SourceAnimation->GetSkeleton()))
36           Вызывает PoseAsset->Modify()
37           Вызывает PoseAsset->UpdatePoseFromAnimation(SourceAnimation)
```

<a id="sym-169779"></a>

## MenuExtension_PoseAsset::__anon709c87f60102

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_PoseAsset.cpp, строка 45 · function

```
MenuExtension_PoseAsset::__anon709c87f60102
```

Лямбда AST · строки 45–67

```
45 Захват лямбды — []
46 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UPoseAsset::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection); { const TAttribute<FText> Label = LOCTEXT("PoseAsset_UpdateSource", "Update Source Animation"); const TAttribute<FText> ToolTip = LOCTEXT("PoseAsset_UpdateSourceTooltip", "Updates the source animation for this pose"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimMontage"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteUpdateSource); InSection.AddMenuEntry("PoseAsset_UpdateSource", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-169780"></a>

## MenuExtension_PoseAsset::__anon709c87f60102::__anon709c87f60202

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_PoseAsset.cpp, строка 47 · function

```
MenuExtension_PoseAsset::__anon709c87f60102::__anon709c87f60202()
```

Лямбда AST · строки 47–66

```
46 Захват лямбды — []
48 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
49 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UPoseAsset::StaticClass());
51 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
52 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection); { const TAttribute<FText> Label = LOCTEXT("PoseAsset_UpdateSource", "Update Source Animation"); const TAttribute<FText> ToolTip = LOCTEXT("PoseAsset_UpdateSourceTooltip", "Updates the source animation for this pose"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimMontage"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteUpdateSource); InSection.AddMenuEntry("PoseAsset_UpdateSource", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-169781"></a>

## MenuExtension_PoseAsset::__anon709c87f60102::__anon709c87f60202::__anon709c87f60302

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_PoseAsset.cpp, строка 53 · function

```
MenuExtension_PoseAsset::__anon709c87f60102::__anon709c87f60202::__anon709c87f60302(FToolMenuSection& InSection)
```

Лямбда AST · строки 53–65

```
52 Захват лямбды — []
54 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection);
57 Объявляет — const TAttribute<FText> Label = LOCTEXT("PoseAsset_UpdateSource", "Update Source Animation");
58 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("PoseAsset_UpdateSourceTooltip", "Updates the source animation for this pose");
59 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimMontage");
61 Объявляет — FToolUIAction UIAction;
62 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteUpdateSource)
63 Вызывает InSection.AddMenuEntry("PoseAsset_UpdateSource", Label, ToolTip, Icon, UIAction)
```

<a id="sym-169782"></a>

## UAssetDefinition_PoseAsset::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_PoseAsset.h, строка 19 · function

```
FText UAssetDefinition_PoseAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_PoseAsset", "Pose Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_PoseAsset", "Pose Asset")
```

<a id="sym-169783"></a>

## UAssetDefinition_PoseAsset::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_PoseAsset.h, строка 20 · function

```
FLinearColor UAssetDefinition_PoseAsset::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(237, 28, 36))
```

<a id="sym-169784"></a>

## UAssetDefinition_PoseAsset::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_PoseAsset.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PoseAsset::GetAssetClass() const
```

Возвращает результат UPoseAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает UPoseAsset::StaticClass()
```

<a id="sym-169785"></a>

## UAssetDefinition_SkeletalMesh::UAssetDefinition_SkeletalMesh

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 31 · function

```
UAssetDefinition_SkeletalMesh::UAssetDefinition_SkeletalMesh()
```

AST · строки 31–36

```
34 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
35 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddUObject(this, &UAssetDefinition_SkeletalMesh::OnAssetRemoved)
```

<a id="sym-169786"></a>

## UAssetDefinition_SkeletalMesh::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 38 · function

```
EAssetCommandResult UAssetDefinition_SkeletalMesh::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 38–80

```
40 Перебор — for (USkeletalMesh* Mesh : OpenArgs.LoadObjects<USkeletalMesh>())
42   Если (Mesh->GetSkeleton() == nullptr)
44     Если ( FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("MissingSkeleton", "This mesh currently has no valid Skeleton. Would you like to create a new Skeleton?")) == EAppReturnType::Yes )
46       Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
48       Объявляет — const FString DefaultSuffix = TEXT("_Skeleton");
51       Объявляет — FString Name;
52       Объявляет — FString PackageName;
53       Вызывает AssetToolsModule.Get().CreateUniqueAssetName(Mesh->GetOutermost()->GetName(), DefaultSuffix, PackageName, Name)
55       Объявляет — USkeletonFactory* Factory = NewObject<USkeletonFactory>();
56       Записывает в Factory->TargetSkeletalMesh значение Mesh
58       Вызывает AssetToolsModule.Get().CreateAsset(Name, FPackageName::GetLongPackagePath(PackageName), USkeleton::StaticClass(), Factory)
60     Иначе
62       Вызывает UE::SkeletalMeshUtilities::AssignSkeletonToMesh(Mesh)
65     Если ( Mesh->GetSkeleton() == nullptr )
68       Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("CreateSkeletonOrAssign", "You need to create a Skeleton or assign one in order to open this in Persona."))
72   Если ( Mesh->GetSkeleton() != nullptr )
74     Объявляет — ISkeletalMeshEditorModule& SkeletalMeshEditorModule = FModuleManager::LoadModuleChecked<ISkeletalMeshEditorModule>("SkeletalMeshEditor");
75     Вызывает SkeletalMeshEditorModule.CreateSkeletalMeshEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Mesh)
79 Возвращает EAssetCommandResult::Handled
```

<a id="sym-169787"></a>

## UAssetDefinition_SkeletalMesh::GetAssetStatusInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 82 · function

```
void UAssetDefinition_SkeletalMesh::GetAssetStatusInfo(const TSharedPtr<IAssetStatusInfoProvider> & InAssetStatusInfoProvider,TArray<FAssetDisplayInfo> & OutStatusInfo) const
```

AST · строки 82–98

```
84 Вызывает Super::GetAssetStatusInfo(InAssetStatusInfoProvider, OutStatusInfo)
86 Объявляет — const FAssetData AssetData = InAssetStatusInfoProvider->TryGetAssetData();
87 Если (AssetData.IsValid())
89   Вызывает ThumbnailSkinningOverlayAssetNames.AddUnique(AssetData.GetFullName())
92 Объявляет — FAssetDisplayInfo SkinningStatus;
93 Записывает в SkinningStatus.StatusIcon значение FAppStyle::GetBrush("ClassThumbnailOverlays.SkeletalMesh_NeedSkinning")
94 Записывает в SkinningStatus.Priority значение FAssetStatusPriority(EStatusSeverity::Warning, 1)
95 Записывает в SkinningStatus.StatusDescription значение LOCTEXT("AssetDefintion_SkeletalMesh_NeedSkinningStatus_ToolTip", "Asset geometry was imported, the skinning needs to be validated")
96 Записывает в SkinningStatus.IsVisible значение MakeAttributeUObject(this, &UAssetDefinition_SkeletalMesh::GetThumbnailSkinningStatusVisibility, InAssetStatusInfoProvider)
97 Вызывает OutStatusInfo.Add(SkinningStatus)
```

<a id="sym-169788"></a>

## UAssetDefinition_SkeletalMesh::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 100 · function

```
UThumbnailInfo * UAssetDefinition_SkeletalMesh::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

AST · строки 100–103

```
102 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAssetData.GetAsset(), USceneThumbnailInfo::StaticClass())
```

<a id="sym-169789"></a>

## UAssetDefinition_SkeletalMesh::GetThumbnailSkinningOverlayVisibility

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 105 · function

```
EVisibility UAssetDefinition_SkeletalMesh::GetThumbnailSkinningOverlayVisibility(const FAssetData AssetData) const
```

AST · строки 105–135

```
109 Если (!ThumbnailSkinningOverlayAssetNames.Contains(AssetData.GetFullName()))
111   Возвращает EVisibility::Collapsed
117 Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = AssetData.TagsAndValues.FindTag(GET_MEMBER_NAME_CHECKED(UFbxSkeletalMeshImportData, LastImportContentType));
118 Если (Result.IsSet() && Result.GetValue() == TEXT("FBXICT_Geometry"))
121   Возвращает EVisibility::HitTestInvisible
124 Ветка препроцессора — #if WITH_EDITORONLY_DATA
126   Записывает в Result значение AssetData.TagsAndValues.FindTag(NSSkeletalMeshSourceFileLabels::GetSkeletalMeshLastImportContentTypeMetadataKey())
127   Если (Result.IsSet() && Result.GetValue().Equals(NSSkeletalMeshSourceFileLabels::GeometryMetaDataValue()))
130     Возвращает EVisibility::HitTestInvisible
134 Возвращает EVisibility::Collapsed
```

<a id="sym-169790"></a>

## UAssetDefinition_SkeletalMesh::GetThumbnailSkinningStatusVisibility

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 137 · function

```
EVisibility UAssetDefinition_SkeletalMesh::GetThumbnailSkinningStatusVisibility(const TSharedPtr<IAssetStatusInfoProvider> InAssetStatusInfoProvider) const
```

AST · строки 137–145

```
139 Объявляет — const FAssetData AssetData = InAssetStatusInfoProvider->TryGetAssetData();
140 Если (AssetData.IsValid())
142   Возвращает GetThumbnailSkinningOverlayVisibility(AssetData)
144 Возвращает EVisibility::Collapsed
```

<a id="sym-169791"></a>

## UAssetDefinition_SkeletalMesh::OnAssetRemoved

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 147 · function

```
void UAssetDefinition_SkeletalMesh::OnAssetRemoved(const FAssetData & AssetData) const
```

AST · строки 147–154

```
150 Если (ThumbnailSkinningOverlayAssetNames.Contains(AssetData.GetFullName()))
152   Вызывает ThumbnailSkinningOverlayAssetNames.Remove(AssetData.GetFullName())
```

<a id="sym-169792"></a>

## UAssetDefinition_SkeletalMesh::GetThumbnailOverlay

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 156 · function

```
TSharedPtr<SWidget> UAssetDefinition_SkeletalMesh::GetThumbnailOverlay(const FAssetData & AssetData) const
```

AST · строки 156–173

```
158 Объявляет — const FSlateBrush* Icon = FAppStyle::GetBrush("ClassThumbnailOverlays.SkeletalMesh_NeedSkinning");
160 Вызывает ThumbnailSkinningOverlayAssetNames.AddUnique(AssetData.GetFullName())
162 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetNoBrush()) .Visibility_UObject(this, &UAssetDefinition_SkeletalMesh::GetThumbnailSkinningOverlayVisibility, AssetData) .Padding(FMargin(0.0f, 0.0f, 3.0f, 3.0f)) .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SImage) .ToolTipText(LOCTEXT("FAssetTypeActions_SkeletalMesh_NeedSkinning_ToolTip", "Asset geometry was imported, the skinning need to be validate")) .Image(Icon) ]
```

<a id="sym-169793"></a>

## MenuExtension_SkeletalMesh::ExecuteNewPhysicsAsset

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 180 · function

```
void MenuExtension_SkeletalMesh::ExecuteNewPhysicsAsset(const FToolMenuContext & InContext,bool bSetAssetToMesh)
```

AST · строки 180–207

```
182 Объявляет — TArray<UObject*> CreatedObjects;
184 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
185 Перебор — for (USkeletalMesh* SkeletalMesh : Context->LoadSelectedObjects<USkeletalMesh>())
187   Если (SkeletalMesh->GetOutermost()->bIsCookedForEditor)
189     Вызывает FAssetNotifications::CannotEditCookedAsset(SkeletalMesh)
190     Переходит к следующей итерации — continue;
193   Если (UObject* PhysicsAsset = UPhysicsAssetFactory::CreatePhysicsAssetFromMesh(NAME_None, nullptr, SkeletalMesh, bSetAssetToMesh))
195     Вызывает CreatedObjects.Add(PhysicsAsset)
199 Если (CreatedObjects.Num() > 0)
201   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
202   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(CreatedObjects)
203   Ветка препроцессора — #if WITH_EDITOR
204     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(CreatedObjects)
```

<a id="sym-169794"></a>

## MenuExtension_SkeletalMesh::GetPhysicsAssetMenu

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 209 · function

```
void MenuExtension_SkeletalMesh::GetPhysicsAssetMenu(UToolMenu * Menu)
```

AST · строки 209–234

```
211 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(*Menu);
213 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("PhysicsActions");
216 Объявляет — const TAttribute<FText> Label = LOCTEXT("PhysAsset_Create", "Create");
217 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("PhysAsset_Create_ToolTip", "Create new physics assets without assigning it to the selected meshes");
218 Объявляет — const FSlateIcon Icon = FSlateIcon();
220 Объявляет — FToolUIAction UIAction;
221 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteNewPhysicsAsset, false)
222 Вызывает Section.AddMenuEntry("PhysAsset_Create", Label, ToolTip, Icon, UIAction)
226 Объявляет — const TAttribute<FText> Label = LOCTEXT("PhysAsset_CreateAssign", "Create and Assign");
227 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("PhysAsset_CreateAssign_ToolTip", "Create new physics assets and assign it to each of the selected meshes");
228 Объявляет — const FSlateIcon Icon = FSlateIcon();
230 Объявляет — FToolUIAction UIAction;
231 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteNewPhysicsAsset, true)
232 Вызывает Section.AddMenuEntry("PhysAsset_CreateAssign", Label, ToolTip, Icon, UIAction)
```

<a id="sym-169795"></a>

## MenuExtension_SkeletalMesh::OnAssetCreated

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 236 · function

```
bool MenuExtension_SkeletalMesh::OnAssetCreated(TArray<UObject * > NewAssets)
```

AST · строки 236–244

```
238 Если (NewAssets.Num() > 1)
240   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
241   Вызывает AssetToolsModule.Get().SyncBrowserToAssets(NewAssets)
243 Возвращает true
```

<a id="sym-169796"></a>

## MenuExtension_SkeletalMesh::FillCreateMenu

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 246 · function

```
void MenuExtension_SkeletalMesh::FillCreateMenu(UToolMenu * Menu)
```

AST · строки 246–266

```
248 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
249 Если (AssetTools.IsAssetClassSupported(UPhysicsAsset::StaticClass()))
251   Объявляет — FToolMenuSection& Section = Menu->AddSection("CreatePhysicsAsset", LOCTEXT("CreatePhysicsAssetMenuHeading", "Physics Asset"));
252   Вызывает Section.AddSubMenu( "NewPhysicsAssetMenu", LOCTEXT("SkeletalMesh_NewPhysicsAssetMenu", "Physics Asset"), LOCTEXT("SkeletalMesh_NewPhysicsAssetMenu_ToolTip", "Options for creating new physics assets from the selected meshes."), FNewToolMenuDelegate::CreateStatic(&GetPhysicsAssetMenu))
259 Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegateLegacy::CreateLambda([](FMenuBuilder& MenuBuilder, UToolMenu* Menu) { const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(*Menu); const TArray<TSoftObjectPtr<UObject>> SkeletalMeshes = Context->GetSelectedAssetSoftObjects<UObject>(); AnimationEditorUtils::FillCreateAssetMenu(MenuBuilder, SkeletalMeshes, FAnimAssetCreated::CreateStatic(&OnAssetCreated)); }))
```

<a id="sym-169797"></a>

## MenuExtension_SkeletalMesh::FillCreateMenu::__anonc9db84610102

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 260 · function

```
MenuExtension_SkeletalMesh::FillCreateMenu::__anonc9db84610102(FMenuBuilder& MenuBuilder, UToolMenu* Menu)
```

Лямбда AST · строки 260–265

```
259 Захват лямбды — []
261 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(*Menu);
262 Объявляет — const TArray<TSoftObjectPtr<UObject>> SkeletalMeshes = Context->GetSelectedAssetSoftObjects<UObject>();
264 Вызывает AnimationEditorUtils::FillCreateAssetMenu(MenuBuilder, SkeletalMeshes, FAnimAssetCreated::CreateStatic(&OnAssetCreated))
```

<a id="sym-169798"></a>

## MenuExtension_SkeletalMesh::GetResolvedSourceFilePaths

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 268 · function

```
void MenuExtension_SkeletalMesh::GetResolvedSourceFilePaths(const TArray<UObject * > & TypeAssets,TArray<FString> & OutSourceFilePaths)
```

AST · строки 268–275

```
270 Перебор — for (auto& Asset : TypeAssets)
272   Объявляет — const auto SkeletalMesh = CastChecked<USkeletalMesh>(Asset);
273   Вызывает SkeletalMesh->GetAssetImportData()->ExtractFilenames(OutSourceFilePaths)
```

<a id="sym-169799"></a>

## MenuExtension_SkeletalMesh::GetSourceFileLabels

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 277 · function

```
void MenuExtension_SkeletalMesh::GetSourceFileLabels(const TArray<UObject * > & TypeAssets,TArray<FString> & OutSourceFileLabels)
```

AST · строки 277–290

```
279 Перебор — for (auto& Asset : TypeAssets)
281   Объявляет — const auto SkeletalMesh = CastChecked<USkeletalMesh>(Asset);
282   Объявляет — TArray<FString> SourceFilePaths;
283   Вызывает SkeletalMesh->GetAssetImportData()->ExtractFilenames(SourceFilePaths)
284   Цикл — for (int32 SourceIndex = 0; SourceIndex < SourceFilePaths.Num(); ++SourceIndex)
286     Объявляет — FText SourceIndexLabel = USkeletalMesh::GetSourceFileLabelFromIndex(SourceIndex);
287     Вызывает OutSourceFileLabels.Add(SourceIndexLabel.ToString())
```

<a id="sym-169800"></a>

## MenuExtension_SkeletalMesh::ExecuteImportMeshLOD

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 292 · function

```
void MenuExtension_SkeletalMesh::ExecuteImportMeshLOD(const FToolMenuContext &,TSoftObjectPtr<USkeletalMesh> SkeletalMeshPtr,int32 LOD)
```

AST · строки 292–314

```
294 Если (USkeletalMesh* SkeletalMesh = SkeletalMeshPtr.LoadSynchronous())
296   Если (SkeletalMesh->GetOutermost()->bIsCookedForEditor)
298     Вызывает FAssetNotifications::CannotEditCookedAsset(SkeletalMesh)
299     Завершает вызов без значения
302   Если (LOD == 0)
305     Объявляет — TArray<UObject*> AssetArray;
306     Вызывает AssetArray.Add(SkeletalMesh)
307     Вызывает FReimportManager::Instance()->ValidateAllSourceFileAndReimport(AssetArray)
309   Иначе
311     Вызывает FbxMeshUtils::ImportMeshLODDialog(SkeletalMesh, LOD)
```

<a id="sym-169801"></a>

## MenuExtension_SkeletalMesh::GetNumberOfLODs

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 317 · function

```
int32 MenuExtension_SkeletalMesh::GetNumberOfLODs(const FAssetData & SkeletalMeshAsset)
```

AST · строки 317–321

```
319 Объявляет — int32 NumberOfLODs = 0;
320 Возвращает SkeletalMeshAsset.GetTagValue<int32>(NAME_LODs, NumberOfLODs) ? NumberOfLODs : 0
```

<a id="sym-169802"></a>

## MenuExtension_SkeletalMesh::IsNaniteEnabled

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 327 · function

```
bool MenuExtension_SkeletalMesh::IsNaniteEnabled(const FAssetData & SkeletalMeshAsset)
```

AST · строки 327–331

```
329 Объявляет — bool bNaniteEnabled = false;
330 Возвращает SkeletalMeshAsset.GetTagValue<bool>(NAME_NaniteEnabled, bNaniteEnabled) && bNaniteEnabled
```

<a id="sym-169803"></a>

## MenuExtension_SkeletalMesh::ModifyNaniteEnable

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 333 · function

```
void MenuExtension_SkeletalMesh::ModifyNaniteEnable(const TArray<USkeletalMesh * > & Objects,bool bNaniteEnable)
```

AST · строки 333–352

```
335 Объявляет — TArray<USkeletalMesh*> Meshes;
336 Вызывает Meshes.Reserve(Objects.Num())
338 Перебор — for (USkeletalMesh* Mesh: Objects)
340   Если (Mesh && Mesh->NaniteSettings.bEnabled != bNaniteEnable)
342     Вызывает Meshes.Add(Mesh)
346 Перебор — for (USkeletalMesh* Mesh : Meshes)
348   Записывает в Mesh->NaniteSettings.bEnabled значение bNaniteEnable
349   Вызывает Mesh->Build()
350   Вызывает Mesh->MarkPackageDirty()
```

<a id="sym-169804"></a>

## MenuExtension_SkeletalMesh::ExecuteNaniteEnable

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 354 · function

```
void MenuExtension_SkeletalMesh::ExecuteNaniteEnable(const FToolMenuContext & InContext)
```

AST · строки 354–362

```
356 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
357 Объявляет — TArray<USkeletalMesh*> RegularMeshes = Context->LoadSelectedObjectsIf<USkeletalMesh>([](const FAssetData& AssetData) { return !IsNaniteEnabled(AssetData); });
361 Вызывает ModifyNaniteEnable(RegularMeshes, true)
```

<a id="sym-169805"></a>

## MenuExtension_SkeletalMesh::ExecuteNaniteEnable::__anonc9db84610202

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 358 · function

```
MenuExtension_SkeletalMesh::ExecuteNaniteEnable::__anonc9db84610202(const FAssetData& AssetData)
```

Лямбда AST · строки 358–360

```
357 Захват лямбды — []
359 Возвращает !IsNaniteEnabled(AssetData)
```

<a id="sym-169806"></a>

## MenuExtension_SkeletalMesh::ExecuteNaniteDisable

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 364 · function

```
void MenuExtension_SkeletalMesh::ExecuteNaniteDisable(const FToolMenuContext & InContext)
```

AST · строки 364–372

```
366 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
367 Объявляет — TArray<USkeletalMesh*> NaniteMeshes = Context->LoadSelectedObjectsIf<USkeletalMesh>([](const FAssetData& AssetData) { return IsNaniteEnabled(AssetData); });
371 Вызывает ModifyNaniteEnable(NaniteMeshes, false)
```

<a id="sym-169807"></a>

## MenuExtension_SkeletalMesh::ExecuteNaniteDisable::__anonc9db84610302

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 368 · function

```
MenuExtension_SkeletalMesh::ExecuteNaniteDisable::__anonc9db84610302(const FAssetData& AssetData)
```

Лямбда AST · строки 368–370

```
367 Захват лямбды — []
369 Возвращает IsNaniteEnabled(AssetData)
```

<a id="sym-169808"></a>

## MenuExtension_SkeletalMesh::GetNaniteMenu

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 374 · function

```
void MenuExtension_SkeletalMesh::GetNaniteMenu(UToolMenu * Menu)
```

AST · строки 374–449

```
376 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(*Menu);
378 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("NaniteActions");
381 Объявляет — const TAttribute<FText> Label = LOCTEXT("SkeletalMesh_NaniteToggle", "Nanite");
382 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("SkeletalMesh_NaniteToggleTooltip", "Toggle Nanite support on the selected meshes.");
383 Объявляет — const FSlateIcon Icon = FSlateIcon();
385 Объявляет — FToolUIAction UIAction;
386 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& InContext) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext)) { const bool bContainsTrue = Context->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return IsNaniteEnabled(InAsset); }); const bool bContainsFalse = Context->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return !IsNaniteEnabled(InAsset); }); if ((bContainsTrue && bContainsFalse) || bContainsTrue) { ExecuteNaniteDisable(InContext); } else { ExecuteNaniteEnable(InContext); } } })
403 Записывает в UIAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([](const FToolMenuContext& InContext) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext)) { const bool bContainsTrue = Context->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return IsNaniteEnabled(InAsset); }); const bool bContainsFalse = Context->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return !IsNaniteEnabled(InAsset); }); return bContainsTrue && bContainsFalse ? ECheckBoxState::Undetermined : (bContainsTrue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked); } return ECheckBoxState::Undetermined; })
415 Вызывает Section.AddMenuEntry("SkeletalMesh_NaniteToggle", Label, ToolTip, Icon, UIAction, EUserInterfaceActionType::ToggleButton)
418 Вызывает Section.AddSeparator("Nanite_EnableDisableOptions")
420 Объявляет — const int32 NaniteMeshes = Algo::Accumulate(Context->SelectedAssets, 0, [](int32 Value, const FAssetData& SkeletalMeshAsset) { bool bNaniteEnabled = false; return (SkeletalMeshAsset.GetTagValue<bool>(NAME_NaniteEnabled, bNaniteEnabled) && bNaniteEnabled) ? Value + 1 : Value; });
427 Объявляет — const int32 RegularMeshes = Context->SelectedAssets.Num() - NaniteMeshes;
429 Объявляет — const TAttribute<FText> Label = FText::Format(LOCTEXT("SkeletalMesh_NaniteEnableAll", "Enable Nanite ({0} Meshes)"), RegularMeshes);
430 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("SkeletalMesh_NaniteEnableAllTooltip", "Enables support for Nanite on the selected meshes.");
431 Объявляет — const FSlateIcon Icon = FSlateIcon();
433 Объявляет — FToolUIAction UIAction;
434 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteNaniteEnable)
435 Вызывает UIAction.CanExecuteAction.BindLambda([RegularMeshes](const FToolMenuContext&) { return RegularMeshes > 0; })
436 Вызывает Section.AddMenuEntry("SkeletalMesh_EnableNanite", Label, ToolTip, Icon, UIAction)
440 Объявляет — const TAttribute<FText> Label = FText::Format(LOCTEXT("SkeletalMesh_NaniteDisableAll", "Disable Nanite ({0} Meshes)"), NaniteMeshes);
441 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("SkeletalMesh_NaniteDisableAllTooltip", "Disables support for Nanite on the selected meshes.");
442 Объявляет — const FSlateIcon Icon = FSlateIcon();
444 Объявляет — FToolUIAction UIAction;
445 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteNaniteDisable)
446 Вызывает UIAction.CanExecuteAction.BindLambda([NaniteMeshes](const FToolMenuContext&) { return NaniteMeshes > 0; })
447 Вызывает Section.AddMenuEntry("SkeletalMesh_DisableNanite", Label, ToolTip, Icon, UIAction)
```

<a id="sym-169809"></a>

## MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610402

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 387 · function

```
MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610402(const FToolMenuContext& InContext)
```

Лямбда AST · строки 387–402

```
386 Захват лямбды — []
388 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
390   Объявляет — const bool bContainsTrue = Context->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return IsNaniteEnabled(InAsset); });
391   Объявляет — const bool bContainsFalse = Context->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return !IsNaniteEnabled(InAsset); });
393   Если ((bContainsTrue && bContainsFalse) || bContainsTrue)
395     Вызывает ExecuteNaniteDisable(InContext)
397   Иначе
399     Вызывает ExecuteNaniteEnable(InContext)
```

<a id="sym-169810"></a>

## MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610402::__anonc9db84610502

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 390 · function

```
MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610402::__anonc9db84610502(const FAssetData& InAsset)
```

Лямбда AST · строки 390–390

```
390 Захват лямбды — []
390 Возвращает IsNaniteEnabled(InAsset)
```

<a id="sym-169811"></a>

## MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610402::__anonc9db84610602

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 391 · function

```
MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610402::__anonc9db84610602(const FAssetData& InAsset)
```

Лямбда AST · строки 391–391

```
391 Захват лямбды — []
391 Возвращает !IsNaniteEnabled(InAsset)
```

<a id="sym-169812"></a>

## MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610702

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 404 · function

```
MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610702(const FToolMenuContext& InContext)
```

Лямбда AST · строки 404–413

```
403 Захват лямбды — []
405 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
407   Объявляет — const bool bContainsTrue = Context->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return IsNaniteEnabled(InAsset); });
408   Объявляет — const bool bContainsFalse = Context->SelectedAssets.ContainsByPredicate([](const FAssetData& InAsset) { return !IsNaniteEnabled(InAsset); });
409   Возвращает bContainsTrue && bContainsFalse ? ECheckBoxState::Undetermined : (bContainsTrue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)
412 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-169813"></a>

## MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610702::__anonc9db84610802

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 407 · function

```
MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610702::__anonc9db84610802(const FAssetData& InAsset)
```

Лямбда AST · строки 407–407

```
407 Захват лямбды — []
407 Возвращает IsNaniteEnabled(InAsset)
```

<a id="sym-169814"></a>

## MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610702::__anonc9db84610902

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 408 · function

```
MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610702::__anonc9db84610902(const FAssetData& InAsset)
```

Лямбда AST · строки 408–408

```
408 Захват лямбды — []
408 Возвращает !IsNaniteEnabled(InAsset)
```

<a id="sym-169815"></a>

## MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610a02

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 421 · function

```
MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610a02(int32 Value, const FAssetData& SkeletalMeshAsset)
```

Лямбда AST · строки 421–424

```
420 Захват лямбды — []
422 Объявляет — bool bNaniteEnabled = false;
423 Возвращает (SkeletalMeshAsset.GetTagValue<bool>(NAME_NaniteEnabled, bNaniteEnabled) && bNaniteEnabled) ? Value + 1 : Value
```

<a id="sym-169816"></a>

## MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610b02

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 435 · function

```
MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610b02(const FToolMenuContext&)
```

Лямбда AST · строки 435–435

```
435 Захват лямбды — [RegularMeshes]
435 Возвращает RegularMeshes > 0
```

<a id="sym-169817"></a>

## MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610c02

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 446 · function

```
MenuExtension_SkeletalMesh::GetNaniteMenu::__anonc9db84610c02(const FToolMenuContext&)
```

Лямбда AST · строки 446–446

```
446 Захват лямбды — [NaniteMeshes]
446 Возвращает NaniteMeshes > 0
```

<a id="sym-169818"></a>

## MenuExtension_SkeletalMesh::GetLODMenu

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 451 · function

```
void MenuExtension_SkeletalMesh::GetLODMenu(UToolMenu * Menu)
```

AST · строки 451–470

```
453 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(*Menu);
454 Объявляет — const FAssetData SkeletalMeshAsset = Context->SelectedAssets[0];
455 Объявляет — TSoftObjectPtr<USkeletalMesh> SkeletalMeshPtr = TSoftObjectPtr<USkeletalMesh>(SkeletalMeshAsset.ToSoftObjectPath());
457 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("LODImport");
459 Объявляет — const int32 LODMax = GetNumberOfLODs(SkeletalMeshAsset);
460 Цикл — for(int32 LOD = 1; LOD <= LODMax; ++LOD)
462   Объявляет — const TAttribute<FText> Label = (LOD == LODMax) ? FText::Format(LOCTEXT("AddLODLevel", "Add LOD {0}"), FText::AsNumber(LOD)) : FText::Format( LOCTEXT("LODLevel", "Reimport LOD {0}"), FText::AsNumber( LOD ) );
463   Объявляет — const TAttribute<FText> ToolTip = ( LOD == LODMax ) ? LOCTEXT("NewImportTip", "Import new LOD") : LOCTEXT("ReimportTip", "Reimport over existing LOD");
464   Объявляет — const FSlateIcon Icon = FSlateIcon();
466   Объявляет — FToolUIAction UIAction;
467   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteImportMeshLOD, SkeletalMeshPtr, LOD)
468   Вызывает Section.AddMenuEntry(*FString::Printf(TEXT("LOD_%d"), LOD), Label, ToolTip, Icon, UIAction)
```

<a id="sym-169819"></a>

## MenuExtension_SkeletalMesh::ExecuteNewSkeleton

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 472 · function

```
void MenuExtension_SkeletalMesh::ExecuteNewSkeleton(const FToolMenuContext & InContext)
```

AST · строки 472–491

```
474 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
476 Вызывает IAssetTools::Get().CreateAssetsFrom<USkeletalMesh>( CBContext->LoadSelectedObjects<USkeletalMesh>(), USkeleton::StaticClass(), TEXT("_Skeleton"), [](USkeletalMesh* SourceObject) { if (SourceObject->GetOutermost()->bIsCookedForEditor) { FAssetNotifications::CannotEditCookedAsset(SourceObject); return static_cast<USkeletonFactory*>(nullptr); } USkeletonFactory* Factory = NewObject<USkeletonFactory>(); Factory->TargetSkeletalMesh = SourceObject; return Factory; } )
```

<a id="sym-169820"></a>

## MenuExtension_SkeletalMesh::ExecuteNewSkeleton::__anonc9db84610d02

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 478 · function

```
MenuExtension_SkeletalMesh::ExecuteNewSkeleton::__anonc9db84610d02(USkeletalMesh* SourceObject)
```

Лямбда AST · строки 478–489

```
477 Захват лямбды — []
479 Если (SourceObject->GetOutermost()->bIsCookedForEditor)
481   Вызывает FAssetNotifications::CannotEditCookedAsset(SourceObject)
482   Возвращает static_cast<USkeletonFactory*>(nullptr)
485 Объявляет — USkeletonFactory* Factory = NewObject<USkeletonFactory>();
486 Записывает в Factory->TargetSkeletalMesh значение SourceObject
488 Возвращает Factory
```

<a id="sym-169821"></a>

## MenuExtension_SkeletalMesh::ExecuteAssignSkeleton

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 493 · function

```
void MenuExtension_SkeletalMesh::ExecuteAssignSkeleton(const FToolMenuContext & InContext)
```

AST · строки 493–501

```
495 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
497 Перебор — for (USkeletalMesh* SkeletalMesh : CBContext->LoadSelectedObjects<USkeletalMesh>())
499   Вызывает UE::SkeletalMeshUtilities::AssignSkeletonToMesh(SkeletalMesh)
```

<a id="sym-169822"></a>

## MenuExtension_SkeletalMesh::ExecuteFindSkeleton

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 503 · function

```
void MenuExtension_SkeletalMesh::ExecuteFindSkeleton(const FToolMenuContext & InContext)
```

AST · строки 503–520

```
505 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
507 Объявляет — TArray<UObject*> ObjectsToSync;
508 Перебор — for (USkeletalMesh* SkeletalMesh : Context->LoadSelectedObjects<USkeletalMesh>())
510   Если (USkeleton* Skeleton = SkeletalMesh->GetSkeleton())
512     Вызывает ObjectsToSync.AddUnique(Skeleton)
516 Если ( ObjectsToSync.Num() > 0 )
518   Вызывает IAssetTools::Get().SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-169823"></a>

## MenuExtension_SkeletalMesh::FillSkeletonMenu

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 522 · function

```
void MenuExtension_SkeletalMesh::FillSkeletonMenu(UToolMenu * Menu)
```

AST · строки 522–556

```
524 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("SkeletonMenu");
525 Записывает в Section.Label значение LOCTEXT("SkeletonMenuHeading", "Skeleton")
528 Объявляет — const TAttribute<FText> Label = LOCTEXT("SkeletalMesh_NewSkeleton", "Create Skeleton");
529 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("SkeletalMesh_NewSkeletonTooltip", "Creates a new skeleton for each of the selected meshes.");
530 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetIcons.Skeleton");
532 Объявляет — FToolUIAction UIAction;
533 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteNewSkeleton)
534 Вызывает Section.AddMenuEntry("SkeletalMesh_NewSkeleton", Label, ToolTip, Icon, UIAction)
538 Объявляет — const TAttribute<FText> Label = LOCTEXT("SkeletalMesh_AssignSkeleton", "Assign Skeleton");
539 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("SkeletalMesh_AssignSkeletonTooltip", "Assigns a skeleton to the selected meshes.");
540 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.AssignSkeleton");
542 Объявляет — FToolUIAction UIAction;
543 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteAssignSkeleton)
544 Вызывает Section.AddMenuEntry("SkeletalMesh_AssignSkeleton", Label, ToolTip, Icon, UIAction)
548 Объявляет — const TAttribute<FText> Label = LOCTEXT("SkeletalMesh_FindSkeleton", "Find Skeleton");
549 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("SkeletalMesh_FindSkeletonTooltip", "Finds the skeleton used by the selected meshes in the content browser.");
550 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.FindSkeleton");
552 Объявляет — FToolUIAction UIAction;
553 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteFindSkeleton)
554 Вызывает Section.AddMenuEntry("SkeletalMesh_FindSkeleton", Label, ToolTip, Icon, UIAction)
```

<a id="sym-169824"></a>

## MenuExtension_SkeletalMesh::__anonc9db84610e02

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 559 · function

```
MenuExtension_SkeletalMesh::__anonc9db84610e02
```

Лямбда AST · строки 559–621

```
559 Захват лямбды — []
560 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(USkeletalMesh::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection); if (Context && Context->bCanBeModified) { { InSection.AddSubMenu( "CreateSkeletalMeshSubmenu", LOCTEXT("CreateSkeletalMeshSubmenu", "Create"), LOCTEXT("CreateSkeletalMeshSubmenu_ToolTip", "Create related assets"), FNewToolMenuDelegate::CreateStatic(&FillCreateMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.CreateAnimAsset") ); } static const auto AllowSkinnedMeshes = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.AllowSkinnedMeshes")); static const bool bAllowSkinnedMeshes = (AllowSkinnedMeshes && AllowSkinnedMeshes->GetValueOnAnyThread() != 0); if (bAllowSkinnedMeshes) { InSection.AddSubMenu( "SkeletalMesh_NaniteSubmenu", LOCTEXT("SkeletalMesh_NaniteMenu", "Nanite"), LOCTEXT("SkeletalMesh_NaniteTooltip", "Nanite Options and Tools"), FNewToolMenuDelegate::CreateStatic(&GetNaniteMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Adjust") ); } if (UContentBrowserAssetContextMenuContext::GetNumAssetsSelected(InSection)) { InSection.AddSubMenu( "SkeletalMesh_LODImport", LOCTEXT("SkeletalMesh_LODImport", "Import LOD"), LOCTEXT("SkeletalMesh_LODImportTooltip", "Select which LODs to import."), FNewToolMenuDelegate::CreateStatic(&GetLODMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.LOD") ); } { InSection.AddSubMenu( "SkeletonSubmenu", LOCTEXT("SkeletonSubmenu", "Skeleton"), LOCTEXT("SkeletonSubmenu_ToolTip", "Skeleton related actions"), FNewToolMenuDelegate::CreateStatic(&FillSkeletonMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.SkeletalMesh") ); } } })); }))
```

<a id="sym-169825"></a>

## MenuExtension_SkeletalMesh::__anonc9db84610e02::__anonc9db84610f02

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 561 · function

```
MenuExtension_SkeletalMesh::__anonc9db84610e02::__anonc9db84610f02()
```

Лямбда AST · строки 561–620

```
560 Захват лямбды — []
562 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
563 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(USkeletalMesh::StaticClass());
565 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
566 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection); if (Context && Context->bCanBeModified) { { InSection.AddSubMenu( "CreateSkeletalMeshSubmenu", LOCTEXT("CreateSkeletalMeshSubmenu", "Create"), LOCTEXT("CreateSkeletalMeshSubmenu_ToolTip", "Create related assets"), FNewToolMenuDelegate::CreateStatic(&FillCreateMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.CreateAnimAsset") ); } static const auto AllowSkinnedMeshes = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.AllowSkinnedMeshes")); static const bool bAllowSkinnedMeshes = (AllowSkinnedMeshes && AllowSkinnedMeshes->GetValueOnAnyThread() != 0); if (bAllowSkinnedMeshes) { InSection.AddSubMenu( "SkeletalMesh_NaniteSubmenu", LOCTEXT("SkeletalMesh_NaniteMenu", "Nanite"), LOCTEXT("SkeletalMesh_NaniteTooltip", "Nanite Options and Tools"), FNewToolMenuDelegate::CreateStatic(&GetNaniteMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Adjust") ); } if (UContentBrowserAssetContextMenuContext::GetNumAssetsSelected(InSection)) { InSection.AddSubMenu( "SkeletalMesh_LODImport", LOCTEXT("SkeletalMesh_LODImport", "Import LOD"), LOCTEXT("SkeletalMesh_LODImportTooltip", "Select which LODs to import."), FNewToolMenuDelegate::CreateStatic(&GetLODMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.LOD") ); } { InSection.AddSubMenu( "SkeletonSubmenu", LOCTEXT("SkeletonSubmenu", "Skeleton"), LOCTEXT("SkeletonSubmenu_ToolTip", "Skeleton related actions"), FNewToolMenuDelegate::CreateStatic(&FillSkeletonMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.SkeletalMesh") ); } } }))
```

<a id="sym-169826"></a>

## MenuExtension_SkeletalMesh::__anonc9db84610e02::__anonc9db84610f02::__anonc9db84611002

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.cpp, строка 567 · function

```
MenuExtension_SkeletalMesh::__anonc9db84610e02::__anonc9db84610f02::__anonc9db84611002(FToolMenuSection& InSection)
```

Лямбда AST · строки 567–619

```
566 Захват лямбды — []
568 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection);
569 Если (Context && Context->bCanBeModified)
572   Вызывает InSection.AddSubMenu( "CreateSkeletalMeshSubmenu", LOCTEXT("CreateSkeletalMeshSubmenu", "Create"), LOCTEXT("CreateSkeletalMeshSubmenu_ToolTip", "Create related assets"), FNewToolMenuDelegate::CreateStatic(&FillCreateMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.CreateAnimAsset") )
582   Объявляет — static const auto AllowSkinnedMeshes = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.AllowSkinnedMeshes"));
583   Объявляет — static const bool bAllowSkinnedMeshes = (AllowSkinnedMeshes && AllowSkinnedMeshes->GetValueOnAnyThread() != 0);
584   Если (bAllowSkinnedMeshes)
586     Вызывает InSection.AddSubMenu( "SkeletalMesh_NaniteSubmenu", LOCTEXT("SkeletalMesh_NaniteMenu", "Nanite"), LOCTEXT("SkeletalMesh_NaniteTooltip", "Nanite Options and Tools"), FNewToolMenuDelegate::CreateStatic(&GetNaniteMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Adjust") )
596   Если (UContentBrowserAssetContextMenuContext::GetNumAssetsSelected(InSection))
598     Вызывает InSection.AddSubMenu( "SkeletalMesh_LODImport", LOCTEXT("SkeletalMesh_LODImport", "Import LOD"), LOCTEXT("SkeletalMesh_LODImportTooltip", "Select which LODs to import."), FNewToolMenuDelegate::CreateStatic(&GetLODMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.LOD") )
609   Вызывает InSection.AddSubMenu( "SkeletonSubmenu", LOCTEXT("SkeletonSubmenu", "Skeleton"), LOCTEXT("SkeletonSubmenu_ToolTip", "Skeleton related actions"), FNewToolMenuDelegate::CreateStatic(&FillSkeletonMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.SkeletalMesh") )
```

<a id="sym-169827"></a>

## UAssetDefinition_SkeletalMesh::UAssetDefinition_SkeletalMesh

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.h, строка 18 · prototype

```
UAssetDefinition_SkeletalMesh::UAssetDefinition_SkeletalMesh()
```

[Разбор связанной реализации](symbols-0170.md#sym-169785)

<a id="sym-169828"></a>

## UAssetDefinition_SkeletalMesh::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.h, строка 21 · function

```
FText UAssetDefinition_SkeletalMesh::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SkeletalMesh", "Skeletal Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SkeletalMesh", "Skeletal Mesh")
```

<a id="sym-169829"></a>

## UAssetDefinition_SkeletalMesh::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.h, строка 22 · function

```
FLinearColor UAssetDefinition_SkeletalMesh::GetAssetColor() const
```

AST · строки 22–22

```
22 Возвращает FLinearColor(FColor(241,163,241))
```

<a id="sym-169830"></a>

## UAssetDefinition_SkeletalMesh::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.h, строка 23 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SkeletalMesh::GetAssetClass() const
```

Возвращает результат USkeletalMesh::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает USkeletalMesh::StaticClass()
```

<a id="sym-169831"></a>

## UAssetDefinition_SkeletalMesh::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.h, строка 24 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SkeletalMesh::GetAssetCategories() const
```

AST · строки 24–28

```
26 Объявляет — static const auto Categories = { EAssetCategoryPaths::Basic, EAssetCategoryPaths::Animation };
27 Возвращает Categories
```

<a id="sym-169832"></a>

## UAssetDefinition_SkeletalMesh::GetAssetStatusInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.h, строка 29 · prototype

```
void UAssetDefinition_SkeletalMesh::GetAssetStatusInfo(const TSharedPtr<IAssetStatusInfoProvider> & InAssetStatusInfoProvider,TArray<FAssetDisplayInfo> & OutStatusInfo) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169787)

<a id="sym-169833"></a>

## UAssetDefinition_SkeletalMesh::CanImport

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.h, строка 30 · function

```
bool UAssetDefinition_SkeletalMesh::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-169834"></a>

## UAssetDefinition_SkeletalMesh::LoadThumbnailInfo

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.h, строка 31 · prototype

```
UThumbnailInfo * UAssetDefinition_SkeletalMesh::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169788)

<a id="sym-169835"></a>

## UAssetDefinition_SkeletalMesh::GetThumbnailOverlay

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.h, строка 32 · prototype

```
TSharedPtr<class SWidget> UAssetDefinition_SkeletalMesh::GetThumbnailOverlay(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169792)

<a id="sym-169836"></a>

## UAssetDefinition_SkeletalMesh::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.h, строка 33 · prototype

```
EAssetCommandResult UAssetDefinition_SkeletalMesh::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169786)

<a id="sym-169837"></a>

## UAssetDefinition_SkeletalMesh::OnAssetRemoved

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.h, строка 37 · prototype

```
void UAssetDefinition_SkeletalMesh::OnAssetRemoved(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169791)

<a id="sym-169838"></a>

## UAssetDefinition_SkeletalMesh::GetThumbnailSkinningOverlayVisibility

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.h, строка 38 · prototype

```
EVisibility UAssetDefinition_SkeletalMesh::GetThumbnailSkinningOverlayVisibility(const FAssetData AssetData) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169789)

<a id="sym-169839"></a>

## UAssetDefinition_SkeletalMesh::GetThumbnailSkinningStatusVisibility

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_SkeletalMesh.h, строка 39 · prototype

```
EVisibility UAssetDefinition_SkeletalMesh::GetThumbnailSkinningStatusVisibility(const TSharedPtr<IAssetStatusInfoProvider> InAssetStatusInfoProvider) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169790)

<a id="sym-169840"></a>

## UAssetDefinition_Skeleton::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_Skeleton.cpp, строка 15 · function

```
EAssetCommandResult UAssetDefinition_Skeleton::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 15–25

```
17 Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
19 Перебор — for (USkeleton* Skeleton : OpenArgs.LoadObjects<USkeleton>())
21   Вызывает SkeletonEditorModule.CreateSkeletonEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Skeleton)
24 Возвращает EAssetCommandResult::Handled
```

<a id="sym-169841"></a>

## MenuExtension_Skeleton::GetCreateAssetsForSkeletonMenu

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_Skeleton.cpp, строка 32 · function

```
void MenuExtension_Skeleton::GetCreateAssetsForSkeletonMenu(UToolMenu * Menu)
```

AST · строки 32–49

```
34 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(*Menu);
35 Объявляет — TArray<TSoftObjectPtr<UObject>> Skeletons = Context->GetSelectedAssetSoftObjects<UObject>();
37 Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegateLegacy::CreateLambda([Skeletons](FMenuBuilder& MenuBuilder, UToolMenu* Menu) { AnimationEditorUtils::FillCreateAssetMenu(MenuBuilder, Skeletons, FAnimAssetCreated::CreateLambda([](TArray<UObject*> NewAssets) { if(NewAssets.Num() > 1) { FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get().SyncBrowserToAssets(NewAssets); } return true; }) ); }))
```

<a id="sym-169842"></a>

## MenuExtension_Skeleton::GetCreateAssetsForSkeletonMenu::__anon696600240102

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_Skeleton.cpp, строка 38 · function

```
MenuExtension_Skeleton::GetCreateAssetsForSkeletonMenu::__anon696600240102(FMenuBuilder& MenuBuilder, UToolMenu* Menu)
```

Лямбда AST · строки 38–48

```
37 Захват лямбды — [Skeletons]
39 Вызывает AnimationEditorUtils::FillCreateAssetMenu(MenuBuilder, Skeletons, FAnimAssetCreated::CreateLambda([](TArray<UObject*> NewAssets) { if(NewAssets.Num() > 1) { FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get().SyncBrowserToAssets(NewAssets); } return true; }) )
```

<a id="sym-169843"></a>

## MenuExtension_Skeleton::GetCreateAssetsForSkeletonMenu::__anon696600240102::__anon696600240202

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_Skeleton.cpp, строка 40 · function

```
MenuExtension_Skeleton::GetCreateAssetsForSkeletonMenu::__anon696600240102::__anon696600240202(TArray<UObject*> NewAssets)
```

Лямбда AST · строки 40–46

```
39 Захват лямбды — []
41 Если (NewAssets.Num() > 1)
43   Вызывает FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get().SyncBrowserToAssets(NewAssets)
45 Возвращает true
```

<a id="sym-169844"></a>

## MenuExtension_Skeleton::__anon696600240302

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_Skeleton.cpp, строка 51 · function

```
MenuExtension_Skeleton::__anon696600240302
```

Лямбда AST · строки 51–70

```
51 Захват лямбды — []
52 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(USkeleton::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { InSection.AddSubMenu( "CreateSkeletonSubmenu", LOCTEXT("CreateSkeletonSubmenu", "Create"), LOCTEXT("CreateSkeletonSubmenu_ToolTip", "Create assets for this skeleton"), FNewToolMenuDelegate::CreateStatic(&GetCreateAssetsForSkeletonMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.CreateAnimAsset") ); })); }))
```

<a id="sym-169845"></a>

## MenuExtension_Skeleton::__anon696600240302::__anon696600240402

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_Skeleton.cpp, строка 53 · function

```
MenuExtension_Skeleton::__anon696600240302::__anon696600240402()
```

Лямбда AST · строки 53–69

```
52 Захват лямбды — []
54 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
55 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(USkeleton::StaticClass());
57 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
58 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { InSection.AddSubMenu( "CreateSkeletonSubmenu", LOCTEXT("CreateSkeletonSubmenu", "Create"), LOCTEXT("CreateSkeletonSubmenu_ToolTip", "Create assets for this skeleton"), FNewToolMenuDelegate::CreateStatic(&GetCreateAssetsForSkeletonMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.CreateAnimAsset") ); }))
```

<a id="sym-169846"></a>

## MenuExtension_Skeleton::__anon696600240302::__anon696600240402::__anon696600240502

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_Skeleton.cpp, строка 59 · function

```
MenuExtension_Skeleton::__anon696600240302::__anon696600240402::__anon696600240502(FToolMenuSection& InSection)
```

Лямбда AST · строки 59–68

```
58 Захват лямбды — []
60 Вызывает InSection.AddSubMenu( "CreateSkeletonSubmenu", LOCTEXT("CreateSkeletonSubmenu", "Create"), LOCTEXT("CreateSkeletonSubmenu_ToolTip", "Create assets for this skeleton"), FNewToolMenuDelegate::CreateStatic(&GetCreateAssetsForSkeletonMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetActions.CreateAnimAsset") )
```

<a id="sym-169847"></a>

## UAssetDefinition_Skeleton::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_Skeleton.h, строка 17 · function

```
FText UAssetDefinition_Skeleton::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_Skeleton", "Skeleton". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_Skeleton", "Skeleton")
```

<a id="sym-169848"></a>

## UAssetDefinition_Skeleton::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_Skeleton.h, строка 18 · function

```
FLinearColor UAssetDefinition_Skeleton::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(105,181,205))
```

<a id="sym-169849"></a>

## UAssetDefinition_Skeleton::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_Skeleton.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_Skeleton::GetAssetClass() const
```

Возвращает результат USkeleton::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает USkeleton::StaticClass()
```

<a id="sym-169850"></a>

## UAssetDefinition_Skeleton::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_Skeleton.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_Skeleton::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::Animation };
23 Возвращает Categories
```

<a id="sym-169851"></a>

## UAssetDefinition_Skeleton::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_Skeleton.h, строка 25 · prototype

```
EAssetCommandResult UAssetDefinition_Skeleton::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169840)

<a id="sym-169852"></a>

## UAssetDefinition_TransformProviderData::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_TransformProviderData.h, строка 15 · function

```
FText UAssetDefinition_TransformProviderData::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_TransformProviderData", "Transform Provider Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_TransformProviderData", "Transform Provider Data")
```

<a id="sym-169853"></a>

## UAssetDefinition_TransformProviderData::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_TransformProviderData.h, строка 16 · function

```
FLinearColor UAssetDefinition_TransformProviderData::GetAssetColor() const
```

AST · строки 16–16

```
16 Возвращает FLinearColor(FColor(78, 40, 165))
```

<a id="sym-169854"></a>

## UAssetDefinition_TransformProviderData::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/AssetDefinition_TransformProviderData.h, строка 17 · function

```
TSoftClassPtr<UObject> UAssetDefinition_TransformProviderData::GetAssetClass() const
```

Возвращает результат UTransformProviderData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает UTransformProviderData::StaticClass()
```

<a id="sym-169855"></a>

## UE::SkeletalMeshUtilities::FDlgMergeSkeleton::FDlgMergeSkeleton

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/SkeletalMeshUtilities.cpp, строка 46 · prototype

```
UE::SkeletalMeshUtilities::FDlgMergeSkeleton::FDlgMergeSkeleton(USkeletalMesh * InMesh,USkeleton * InSkeleton)
```

[Разбор связанной реализации](symbols-0170.md#sym-169867)

<a id="sym-169856"></a>

## UE::SkeletalMeshUtilities::FDlgMergeSkeleton::ShowModal

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/SkeletalMeshUtilities.cpp, строка 49 · prototype

```
EResult UE::SkeletalMeshUtilities::FDlgMergeSkeleton::ShowModal()
```

[Разбор связанной реализации](symbols-0170.md#sym-169868)

Комментарий исходника

```
Shows the dialog box and waits for the user to respond.
```

<a id="sym-169857"></a>

## UE::SkeletalMeshUtilities::SDlgMergeSkeleton::SLATE_BEGIN_ARGS

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/SkeletalMeshUtilities.cpp, строка 74 · function

```
UE::SkeletalMeshUtilities::SDlgMergeSkeleton::SLATE_BEGIN_ARGS(SDlgMergeSkeleton)
```

AST · строки 74–75

```
75 Пустое тело функции.
```

<a id="sym-169858"></a>

## UE::SkeletalMeshUtilities::SDlgMergeSkeleton::SLATE_ATTRIBUTE

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/SkeletalMeshUtilities.cpp, строка 77 · function

```
UE::SkeletalMeshUtilities::SDlgMergeSkeleton::SLATE_ATTRIBUTE(TSharedPtr<SWindow>,ParentWindow)
```

Границы Ctags · строки 77–178

```
88 Записывает в UserResponse значение FDlgMergeSkeleton::Cancel
89 Записывает в ParentWindow значение InArgs._ParentWindow.Get()
91 Операция — this->ChildSlot[ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew( STextBlock ) .Text( LOCTEXT("MergeSkeletonDlgDescription", "Would you like to add following bones to the skeleton?")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SSeparator) ] +SVerticalBox::Slot() .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SBorder) [ SNew(SScrollBox) +SScrollBox::Slot() [ //Save this widget so we can populate it later with check boxes SAssignNew(CheckBoxContainer, SVerticalBox) ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SDlgMergeSkeleton::ChangeAllOptions, true) .Text(LOCTEXT("SkeletonMergeSelectAll", "Select All")) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SDlgMergeSkeleton::ChangeAllOptions, false) .Text(LOCTEXT("SkeletonMergeDeselectAll", "Deselect All")) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SSeparator) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked( this, &SDlgMergeSkeleton::OnButtonClick, FDlgMergeSkeleton::Confirm ) .Text(LOCTEXT("SkeletonMergeOk", "OK")) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked( this, &SDlgMergeSkeleton::OnButtonClick, FDlgMergeSkeleton::Cancel ) .Text(LOCTEXT("SkeletonMergeCancel", "Cancel")) ] ] ]
```

<a id="sym-169859"></a>

## UE::SkeletalMeshUtilities::SDlgMergeSkeleton::CreateCheckBox

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/SkeletalMeshUtilities.cpp, строка 188 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::SkeletalMeshUtilities::SDlgMergeSkeleton::CreateCheckBox(const FString & Label,int32 ButtonId)
```

AST · строки 188–197

```
190 Возвращает SNew(SCheckBox) .IsChecked( this, &SDlgMergeSkeleton::IsCheckboxChecked, ButtonId ) .OnCheckStateChanged( this, &SDlgMergeSkeleton::OnCheckboxChanged, ButtonId ) [ SNew(STextBlock).Text(FText::FromString(Label)) ]
```

<a id="sym-169860"></a>

## UE::SkeletalMeshUtilities::SDlgMergeSkeleton::IsCheckboxChecked

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/SkeletalMeshUtilities.cpp, строка 205 · function

```
ECheckBoxState UE::SkeletalMeshUtilities::SDlgMergeSkeleton::IsCheckboxChecked(int32 ButtonId) const
```

AST · строки 205–208

```
207 Возвращает CheckBoxInfoMap.FindChecked(ButtonId).bUsed ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-169861"></a>

## UE::SkeletalMeshUtilities::SDlgMergeSkeleton::OnCheckboxChanged

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/SkeletalMeshUtilities.cpp, строка 216 · function

```
void UE::SkeletalMeshUtilities::SDlgMergeSkeleton::OnCheckboxChanged(ECheckBoxState NewCheckboxState,int32 CheckboxThatChanged)
```

AST · строки 216–220

```
218 Объявляет — FBoneCheckboxInfo& Info = CheckBoxInfoMap.FindChecked(CheckboxThatChanged);
219 Записывает в Info.bUsed значение !Info.bUsed
```

<a id="sym-169862"></a>

## UE::SkeletalMeshUtilities::SDlgMergeSkeleton::ChangeAllOptions

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/SkeletalMeshUtilities.cpp, строка 227 · function

```
FReply UE::SkeletalMeshUtilities::SDlgMergeSkeleton::ChangeAllOptions(bool bNewCheckedState)
```

AST · строки 227–235

```
229 Цикл — for(auto Iter = CheckBoxInfoMap.CreateIterator(); Iter; ++Iter)
231   Объявляет — FBoneCheckboxInfo& Info = Iter.Value();
232   Записывает в Info.bUsed значение bNewCheckedState
234 Возвращает FReply::Handled()
```

<a id="sym-169863"></a>

## UE::SkeletalMeshUtilities::SDlgMergeSkeleton::PopulateOptions

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/SkeletalMeshUtilities.cpp, строка 242 · function

```
void UE::SkeletalMeshUtilities::SDlgMergeSkeleton::PopulateOptions(TArray<FBoneCheckboxInfo> & BoneInfos)
```

AST · строки 242–257

```
244 Цикл — for(auto Iter = BoneInfos.CreateIterator(); Iter; ++Iter)
246   Объявляет — FBoneCheckboxInfo& Info = (*Iter);
247   Записывает в Info.bUsed значение true
249   Вызывает CheckBoxInfoMap.Add(Info.BoneID, Info)
251   Операция — CheckBoxContainer->AddSlot() .AutoHeight() [ CreateCheckBox(Info.BoneName.GetPlainNameString(), Info.BoneID) ]
```

<a id="sym-169864"></a>

## UE::SkeletalMeshUtilities::SDlgMergeSkeleton::GetUserResponse

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/SkeletalMeshUtilities.cpp, строка 263 · function

```
FDlgMergeSkeleton::EResult UE::SkeletalMeshUtilities::SDlgMergeSkeleton::GetUserResponse() const
```

AST · строки 263–266

```
265 Возвращает UserResponse
```

<a id="sym-169865"></a>

## UE::SkeletalMeshUtilities::SDlgMergeSkeleton::IsBoneIncluded

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/SkeletalMeshUtilities.cpp, строка 271 · function

```
bool UE::SkeletalMeshUtilities::SDlgMergeSkeleton::IsBoneIncluded(int32 BoneID)
```

AST · строки 271–275

```
273 Объявляет — auto* Item = CheckBoxInfoMap.Find(BoneID);
274 Возвращает Item ? Item->bUsed : false
```

<a id="sym-169866"></a>

## UE::SkeletalMeshUtilities::SDlgMergeSkeleton::OnButtonClick

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/SkeletalMeshUtilities.cpp, строка 284 · function

```
FReply UE::SkeletalMeshUtilities::SDlgMergeSkeleton::OnButtonClick(FDlgMergeSkeleton::EResult ButtonID)
```

AST · строки 284–290

```
286 Вызывает ParentWindow->RequestDestroyWindow()
287 Записывает в UserResponse значение ButtonID
289 Возвращает FReply::Handled()
```

<a id="sym-169867"></a>

## UE::SkeletalMeshUtilities::FDlgMergeSkeleton::FDlgMergeSkeleton

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/SkeletalMeshUtilities.cpp, строка 304 · function

```
UE::SkeletalMeshUtilities::FDlgMergeSkeleton::FDlgMergeSkeleton(USkeletalMesh * InMesh,USkeleton * InSkeleton)
```

AST · строки 304–327

```
306 Записывает в Mesh значение InMesh
307 Записывает в Skeleton значение InSkeleton
309 Если (FSlateApplication::IsInitialized())
311   Записывает в DialogWindow значение SNew(SWindow) .Title( LOCTEXT("MergeSkeletonDlgTitle", "Merge Bones") ) .SupportsMinimize(false) .SupportsMaximize(false) .ClientSize(FVector2D(350, 500))
316   Объявляет — TSharedPtr<SBorder> DialogWrapper = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(4.0f) [ SAssignNew(DialogWidget, SDlgMergeSkeleton) .ParentWindow(DialogWindow) ];
325   Вызывает DialogWindow->SetContent(DialogWrapper.ToSharedRef())
```

<a id="sym-169868"></a>

## UE::SkeletalMeshUtilities::FDlgMergeSkeleton::ShowModal

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/SkeletalMeshUtilities.cpp, строка 329 · function

```
FDlgMergeSkeleton::EResult UE::SkeletalMeshUtilities::FDlgMergeSkeleton::ShowModal()
```

AST · строки 329–414

```
331 Вызывает RequiredBones.Empty()
333 Объявляет — TMap<FName, int32> BoneIndicesMap;
334 Объявляет — TArray<FBoneCheckboxInfo> BoneInfos;
337 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
338 Цикл — for ( int32 BoneTreeId=0; BoneTreeId<RefSkeleton.GetRawBoneNum(); ++BoneTreeId )
340   Объявляет — const FName& BoneName = RefSkeleton.GetBoneName(BoneTreeId);
341   Вызывает BoneIndicesMap.Add(BoneName, BoneTreeId)
344 Цикл — for ( int32 RefBoneId=0 ; RefBoneId< Mesh->GetRefSkeleton().GetRawBoneNum() ; ++RefBoneId )
346   Объявляет — const FName& BoneName = Mesh->GetRefSkeleton().GetBoneName(RefBoneId);
348   Если (BoneIndicesMap.Find(BoneName)==NULL)
350     Объявляет — FBoneCheckboxInfo Info;
351     Записывает в Info.BoneID значение RefBoneId
352     Записывает в Info.BoneName значение BoneName
353     Вызывает BoneInfos.Add(Info)
357 Если (BoneInfos.Num() == 0)
361   Цикл — for ( int32 RefBoneId= 0 ; RefBoneId< Mesh->GetRefSkeleton().GetRawBoneNum() ; ++RefBoneId )
363     Объявляет — const FName& BoneName = Mesh->GetRefSkeleton().GetBoneName(RefBoneId);
364     Вызывает RequiredBones.Add(RefBoneId)
367   Возвращает EResult::Confirm
370 Вызывает DialogWidget->PopulateOptions(BoneInfos)
373 Вызывает GEditor->EditorAddModalWindow(DialogWindow.ToSharedRef())
374 Объявляет — EResult UserResponse = (EResult)DialogWidget->GetUserResponse();
376 Если (UserResponse == EResult::Confirm)
378   Цикл — for ( int32 RefBoneId= 0 ; RefBoneId< Mesh->GetRefSkeleton().GetRawBoneNum() ; ++RefBoneId )
380     Если ( DialogWidget->IsBoneIncluded(RefBoneId) )
382       Объявляет — TArray<int32> ParentList;
385       Объявляет — int32 ParentIndex = Mesh->GetRefSkeleton().GetParentIndex(RefBoneId);
388       Цикл с условием — while (ParentIndex >= 0 )
391         Если ( RequiredBones.Contains(ParentIndex)==false )
393           Вызывает ParentList.Add(ParentIndex)
396         Записывает в ParentIndex значение Mesh->GetRefSkeleton().GetParentIndex(ParentIndex)
399       Если ( ParentList.Num() > 0 )
403         Цикл — for (int32 I=ParentList.Num()-1; I>=0; --I)
405           Вызывает RequiredBones.Add(ParentList[I])
409       Вызывает RequiredBones.Add(RefBoneId)
413 Возвращает UserResponse
```

<a id="sym-169869"></a>

## UE::SkeletalMeshUtilities::AssignSkeletonToMesh

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/SkeletalMeshUtilities.cpp, строка 416 · function

```
void UE::SkeletalMeshUtilities::AssignSkeletonToMesh(USkeletalMesh * SkelMesh)
```

AST · строки 416–488

```
418 Если (!SkelMesh || SkelMesh->GetOutermost()->bIsCookedForEditor)
420   Вызывает FAssetNotifications::CannotEditCookedAsset(SkelMesh)
421   Завершает вызов без значения
425 Объявляет — TSharedRef<SWindow> WidgetWindow = SNew(SWindow) .Title(LOCTEXT("ChooseSkeletonWindowTitle", "Choose Skeleton")) .ClientSize(FVector2D(400,600));
428 Объявляет — TSharedPtr<SSkeletonSelectorWindow> SkeletonSelectorWindow;
429 Вызывает WidgetWindow->SetContent ( SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(SkeletonSelectorWindow, SSkeletonSelectorWindow) .Object(SkelMesh) .WidgetWindow(WidgetWindow) ] )
440 Вызывает GEditor->EditorAddModalWindow(WidgetWindow)
441 Объявляет — USkeleton* SelectedSkeleton = SkeletonSelectorWindow->GetSelectedSkeleton();
444 Если ( SelectedSkeleton )
446   Объявляет — FDlgMergeSkeleton AssetDlg( SkelMesh, SelectedSkeleton );
447   Если (AssetDlg.ShowModal() == FDlgMergeSkeleton::Confirm)
449     Объявляет — TArray<int32> RequiredBones;
450     Вызывает RequiredBones.Append(AssetDlg.RequiredBones)
452     Если ( RequiredBones.Num() > 0 )
455       Объявляет — bool bSuccess = SelectedSkeleton->MergeBonesToBoneTree( SkelMesh, RequiredBones );
456       Если ( bSuccess )
458         Если (SkelMesh->GetSkeleton() != SelectedSkeleton)
460           Вызывает SkelMesh->SetSkeleton(SelectedSkeleton)
461           Вызывает SkelMesh->MarkPackageDirty()
463         Вызывает FAssetNotifications::SkeletonNeedsToBeSaved(SelectedSkeleton)
465       Иначе
468         Если ( EAppReturnType::Yes == FMessageDialog::Open( EAppMsgType::YesNo, LOCTEXT("SkeletonMergeBones_Override", "FAILED TO MERGE BONES:  \n\nThis could happen if significant hierarchical changes have been made,\ne.g. inserting a bone between nodes.\nWould you like to regenerate the skeleton from this mesh? \n\n***WARNING: THIS WILL INVALIDATE ALL ANIMATION DATA THAT IS LINKED TO THIS SKELETON***\n")))
471           Если ( SelectedSkeleton->RecreateBoneTree( SkelMesh ) )
473             Вызывает FAssetNotifications::SkeletonNeedsToBeSaved( SelectedSkeleton )
476         Иначе
478           Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("SkeletonMergeBonesFailure", "Failed to merge bones to Skeleton") )
482     Иначе
484       Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("SkeletonMergeBonesFailure", "Failed to merge bones to Skeleton") )
```

<a id="sym-169870"></a>

## UE::SkeletalMeshUtilities::AssignSkeletonToMesh

Plugins/Editor/EngineAssetDefinitions/Source/Private/Animation/SkeletalMeshUtilities.h, строка 10 · prototype

```
void UE::SkeletalMeshUtilities::AssignSkeletonToMesh(USkeletalMesh * SkelMesh)
```

[Разбор связанной реализации](symbols-0170.md#sym-169869)

<a id="sym-169871"></a>

## UAssetDefinition_Actor::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Actor.cpp, строка 9 · function

```
EAssetCommandResult UAssetDefinition_Actor::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 9–23

```
11 Перебор — for (const FAssetData& Asset : OpenArgs.Assets)
13   Если (AActor* Actor = Cast<AActor>(Asset.GetAsset()))
15     Если (Actor->OpenAssetEditor())
17       Возвращает EAssetCommandResult::Handled
22 Возвращает EAssetCommandResult::Handled
```

<a id="sym-169872"></a>

## UAssetDefinition_Actor::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Actor.h, строка 21 · function

```
FText UAssetDefinition_Actor::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_Actor", "Actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_Actor", "Actor")
```

<a id="sym-169873"></a>

## UAssetDefinition_Actor::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Actor.h, строка 22 · function

```
FLinearColor UAssetDefinition_Actor::GetAssetColor() const
```

AST · строки 22–22

```
22 Возвращает FLinearColor(FColor(0,232,0))
```

<a id="sym-169874"></a>

## UAssetDefinition_Actor::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Actor.h, строка 23 · function

```
TSoftClassPtr<UObject> UAssetDefinition_Actor::GetAssetClass() const
```

Возвращает результат AActor::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает AActor::StaticClass()
```

<a id="sym-169875"></a>

## UAssetDefinition_Actor::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Actor.h, строка 24 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_Actor::GetAssetCategories() const
```

AST · строки 24–27

```
26 Возвращает TConstArrayView<FAssetCategoryPath>()
```

<a id="sym-169876"></a>

## UAssetDefinition_Actor::GetObjectDisplayNameText

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Actor.h, строка 28 · function

```
FText UAssetDefinition_Actor::GetObjectDisplayNameText(UObject * Object) const
```

AST · строки 28–28

```
28 Возвращает FText::FromString(CastChecked<AActor>(Object)->GetActorLabel())
```

<a id="sym-169877"></a>

## UAssetDefinition_Actor::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Actor.h, строка 30 · prototype

```
EAssetCommandResult UAssetDefinition_Actor::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169871)

<a id="sym-169878"></a>

## UAssetDefinition_ActorFolder::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ActorFolder.h, строка 19 · function

```
FText UAssetDefinition_ActorFolder::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_ActorFolder", "Actor Folder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_ActorFolder", "Actor Folder")
```

<a id="sym-169879"></a>

## UAssetDefinition_ActorFolder::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ActorFolder.h, строка 20 · function

```
FLinearColor UAssetDefinition_ActorFolder::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(182, 143, 85))
```

<a id="sym-169880"></a>

## UAssetDefinition_ActorFolder::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ActorFolder.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ActorFolder::GetAssetClass() const
```

Возвращает результат UActorFolder::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает UActorFolder::StaticClass()
```

<a id="sym-169881"></a>

## UAssetDefinition_ActorFolder::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ActorFolder.h, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ActorFolder::GetAssetCategories() const
```

AST · строки 22–25

```
24 Возвращает TConstArrayView<FAssetCategoryPath>()
```

<a id="sym-169882"></a>

## UAssetDefinition_ActorFolder::GetObjectDisplayNameText

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ActorFolder.h, строка 26 · function

```
FText UAssetDefinition_ActorFolder::GetObjectDisplayNameText(UObject * Object) const
```

AST · строки 26–30

```
28 Объявляет — UActorFolder* ActorFolder = CastChecked<UActorFolder>(Object);
29 Возвращает FText::FromString(ActorFolder->GetDisplayName())
```

<a id="sym-169883"></a>

## UAssetDefinition_ActorFoliageSettings::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ActorFoliageSettings.h, строка 17 · function

```
FText UAssetDefinition_ActorFoliageSettings::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_ActorFoliageSettings", "Actor Foliage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_ActorFoliageSettings", "Actor Foliage")
```

<a id="sym-169884"></a>

## UAssetDefinition_ActorFoliageSettings::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ActorFoliageSettings.h, строка 18 · function

```
FLinearColor UAssetDefinition_ActorFoliageSettings::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(12, 65, 12))
```

<a id="sym-169885"></a>

## UAssetDefinition_ActorFoliageSettings::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ActorFoliageSettings.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ActorFoliageSettings::GetAssetClass() const
```

Возвращает результат UFoliageType_Actor::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UFoliageType_Actor::StaticClass()
```

<a id="sym-169886"></a>

## UAssetDefinition_ActorFoliageSettings::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ActorFoliageSettings.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ActorFoliageSettings::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::Foliage };
23 Возвращает Categories
```

<a id="sym-169887"></a>

## UAssetDefinition_CanvasRenderTarget2D::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_CanvasRenderTarget2D.h, строка 17 · function

```
FText UAssetDefinition_CanvasRenderTarget2D::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_CanvasRenderTarget2D", "Canvas Render Target". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_CanvasRenderTarget2D", "Canvas Render Target")
```

<a id="sym-169888"></a>

## UAssetDefinition_CanvasRenderTarget2D::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_CanvasRenderTarget2D.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CanvasRenderTarget2D::GetAssetClass() const
```

Возвращает результат UCanvasRenderTarget2D::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает UCanvasRenderTarget2D::StaticClass()
```

<a id="sym-169889"></a>

## UAssetDefinition_CanvasRenderTarget2D::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_CanvasRenderTarget2D.h, строка 19 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CanvasRenderTarget2D::GetAssetCategories() const
```

AST · строки 19–23

```
21 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Texture) };
22 Возвращает Categories
```

<a id="sym-169890"></a>

## UAssetDefinition_Curve::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Curve.cpp, строка 24 · function

```
EAssetCommandResult UAssetDefinition_Curve::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 24–34

```
26 Объявляет — FCurveAssetEditorModule& CurveAssetEditorModule = FModuleManager::LoadModuleChecked<FCurveAssetEditorModule>("CurveAssetEditor");
28 Перебор — for (UCurveBase* Curve : OpenArgs.LoadObjects<UCurveBase>())
30   Объявляет — TSharedRef<ICurveAssetEditor> NewCurveAssetEditor = CurveAssetEditorModule.CreateCurveAssetEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Curve);
33 Возвращает EAssetCommandResult::Handled
```

<a id="sym-169891"></a>

## UAssetDefinition_Curve::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Curve.cpp, строка 36 · function

```
EAssetCommandResult UAssetDefinition_Curve::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 36–83

```
38 Объявляет — const UCurveBase* OldCurve = Cast<UCurveBase>(DiffArgs.OldAsset);
39 Объявляет — const UCurveBase* NewCurve = Cast<UCurveBase>(DiffArgs.NewAsset);
41 Если (NewCurve == nullptr && OldCurve == nullptr)
43   Возвращает EAssetCommandResult::Unhandled
47 Объявляет — const auto AssetNameFallback = [OldCurve, NewCurve]() { if (OldCurve) { return OldCurve->GetName(); } if (NewCurve) { return NewCurve->GetName(); } return FString(); };
60 Объявляет — const FString OldAssetName = OldCurve ? OldCurve->GetName() : AssetNameFallback();
61 Объявляет — const FString RelOldTempFileName = FString::Printf(TEXT("%sTemp%s-%s.json"), *FPaths::DiffDir(), *OldAssetName, *DiffArgs.OldRevision.Revision);
62 Объявляет — const FString AbsoluteOldTempFileName = FPaths::ConvertRelativePathToFull(RelOldTempFileName);
64 Объявляет — const FString NewAssetName = NewCurve ? NewCurve->GetName() : AssetNameFallback();
65 Объявляет — const FString RelNewTempFileName = FString::Printf(TEXT("%sTemp%s-%s.json"), *FPaths::DiffDir(), *NewAssetName, *DiffArgs.NewRevision.Revision);
66 Объявляет — const FString AbsoluteNewTempFileName = FPaths::ConvertRelativePathToFull(RelNewTempFileName);
69 Объявляет — const FString OldJson = OldCurve ? OldCurve->ExportAsJSONString() : TEXT("");
70 Объявляет — const bool OldResult = FFileHelper::SaveStringToFile(OldJson, *AbsoluteOldTempFileName);
71 Объявляет — const FString NewJson = NewCurve ? NewCurve->ExportAsJSONString() : TEXT("");
72 Объявляет — const bool NewResult = FFileHelper::SaveStringToFile(NewJson, *AbsoluteNewTempFileName);
74 Если (OldResult && NewResult)
76   Объявляет — const FString DiffCommand = GetDefault<UEditorLoadingSavingSettings>()->TextDiffToolPath.FilePath;
77   Вызывает IAssetTools::Get().CreateDiffProcess(DiffCommand, AbsoluteOldTempFileName, AbsoluteNewTempFileName)
79   Возвращает EAssetCommandResult::Handled
82 Возвращает Super::PerformAssetDiff(DiffArgs)
```

<a id="sym-169892"></a>

## UAssetDefinition_Curve::PerformAssetDiff::__anon67cc47d50102

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Curve.cpp, строка 48 · function

```
UAssetDefinition_Curve::PerformAssetDiff::__anon67cc47d50102()
```

Лямбда AST · строки 48–58

```
47 Захват лямбды — [OldCurve, NewCurve]
49 Если (OldCurve)
51   Возвращает OldCurve->GetName()
53 Если (NewCurve)
55   Возвращает NewCurve->GetName()
57 Возвращает FString()
```

<a id="sym-169893"></a>

## MenuExtension_CurveBase::ExecuteImportFromJSON

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Curve.cpp, строка 90 · function

```
void MenuExtension_CurveBase::ExecuteImportFromJSON(const FToolMenuContext & InContext)
```

AST · строки 90–142

```
92 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
94 Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
96 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
98   Перебор — for (UCurveBase* Curve : CBContext->LoadSelectedObjects<UCurveBase>())
100     Объявляет — const FText Title = FText::Format(LOCTEXT("Curve_ImportJSONDialogTitle", "Import '{0}' from JSON..."), FText::FromString(*Curve->GetName()));
101     Объявляет — const FString CurrentFilename = Curve->AssetImportData->GetFirstFilename();
102     Объявляет — const FString FileTypes = TEXT("Curve JSON (*.json)|*.json");
104     Объявляет — TArray<FString> OutFilenames;
105     Вызывает DesktopPlatform->OpenFileDialog( ParentWindowWindowHandle, Title.ToString(), (CurrentFilename.IsEmpty()) ? TEXT("") : FPaths::GetPath(CurrentFilename), (CurrentFilename.IsEmpty()) ? TEXT("") : FPaths::GetBaseFilename(CurrentFilename) + TEXT(".json"), FileTypes, EFileDialogFlags::None, OutFilenames )
115     Если (OutFilenames.Num() > 0)
117       Объявляет — FString FileContent;
118       Вызывает FFileHelper::LoadFileToString(FileContent, *OutFilenames[0])
121       Объявляет — FString JSONString;
122       Если (!FParse::QuotedString(*FileContent, JSONString))
124         Записывает в JSONString значение FileContent
127       Объявляет — TArray<FString> Problems;
128       Вызывает Curve->ImportFromJSONString(JSONString, Problems)
129       Если (Problems.Num() > 0)
131         Объявляет — FString BigProblem;
132         Перебор — for (const FString& Problem : Problems)
134           Вызывает BigProblem.Append(Problem).Append(FString(TEXT("\n")))
136         Объявляет — FText WarningText = FText::FromString(FString::Format(TEXT("Couldn't import file {0} into {1}:\n\n{2}"), { OutFilenames[0], Curve->GetName(), BigProblem }));
137         Вызывает FMessageDialog::Open(EAppMsgType::Ok, WarningText)
```

<a id="sym-169894"></a>

## MenuExtension_CurveBase::ExecuteExportAsJSON

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Curve.cpp, строка 144 · function

```
void MenuExtension_CurveBase::ExecuteExportAsJSON(const FToolMenuContext & InContext)
```

AST · строки 144–175

```
146 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
148 Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
150 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
152   Перебор — for (UCurveBase* Curve : CBContext->LoadSelectedObjects<UCurveBase>())
154     Объявляет — const FText Title = FText::Format(LOCTEXT("Curve_ExportJSONDialogTitle", "Export '{0}' as JSON..."), FText::FromString(*Curve->GetName()));
155     Объявляет — const FString CurrentFilename = Curve->AssetImportData->GetFirstFilename();
156     Объявляет — const FString FileTypes = TEXT("Curve JSON (*.json)|*.json");
158     Объявляет — TArray<FString> OutFilenames;
159     Вызывает DesktopPlatform->SaveFileDialog( ParentWindowWindowHandle, Title.ToString(), (CurrentFilename.IsEmpty()) ? TEXT("") : FPaths::GetPath(CurrentFilename), (CurrentFilename.IsEmpty()) ? TEXT("") : FPaths::GetBaseFilename(CurrentFilename) + TEXT(".json"), FileTypes, EFileDialogFlags::None, OutFilenames )
169     Если (OutFilenames.Num() > 0)
171       Вызывает FFileHelper::SaveStringToFile(Curve->ExportAsJSONString(), *OutFilenames[0])
```

<a id="sym-169895"></a>

## MenuExtension_CurveBase::__anon67cc47d50202

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Curve.cpp, строка 177 · function

```
MenuExtension_CurveBase::__anon67cc47d50202
```

Лямбда AST · строки 177–205

```
177 Захват лямбды — []
178 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UCurveBase::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { { const TAttribute<FText> Label = LOCTEXT("Curve_ImportFromJSON", "Import from JSON"); const TAttribute<FText> ToolTip = LOCTEXT("Curve_ImportFromJSONTooltip", "Import the curve from a file containing JSON data."); const FSlateIcon Icon = FSlateIcon(); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteImportFromJSON); InSection.AddMenuEntry("Curve_ImportFromJSON", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("Curve_ExportAsJSON", "Export as JSON"); const TAttribute<FText> ToolTip = LOCTEXT("Curve_ExportAsJSONTooltip", "Export the curve as a file containing JSON data."); const FSlateIcon Icon = FSlateIcon(); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportAsJSON); InSection.AddMenuEntry("Curve_ExportAsJSON", Label, ToolTip, Icon, UIAction); } } })); }))
```

<a id="sym-169896"></a>

## MenuExtension_CurveBase::__anon67cc47d50202::__anon67cc47d50302

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Curve.cpp, строка 179 · function

```
MenuExtension_CurveBase::__anon67cc47d50202::__anon67cc47d50302()
```

Лямбда AST · строки 179–204

```
178 Захват лямбды — []
180 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
181 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UCurveBase::StaticClass());
183 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
184 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { { const TAttribute<FText> Label = LOCTEXT("Curve_ImportFromJSON", "Import from JSON"); const TAttribute<FText> ToolTip = LOCTEXT("Curve_ImportFromJSONTooltip", "Import the curve from a file containing JSON data."); const FSlateIcon Icon = FSlateIcon(); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteImportFromJSON); InSection.AddMenuEntry("Curve_ImportFromJSON", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("Curve_ExportAsJSON", "Export as JSON"); const TAttribute<FText> ToolTip = LOCTEXT("Curve_ExportAsJSONTooltip", "Export the curve as a file containing JSON data."); const FSlateIcon Icon = FSlateIcon(); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportAsJSON); InSection.AddMenuEntry("Curve_ExportAsJSON", Label, ToolTip, Icon, UIAction); } } }))
```

<a id="sym-169897"></a>

## MenuExtension_CurveBase::__anon67cc47d50202::__anon67cc47d50302::__anon67cc47d50402

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Curve.cpp, строка 185 · function

```
MenuExtension_CurveBase::__anon67cc47d50202::__anon67cc47d50302::__anon67cc47d50402(FToolMenuSection& InSection)
```

Лямбда AST · строки 185–203

```
184 Захват лямбды — []
186 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
189   Объявляет — const TAttribute<FText> Label = LOCTEXT("Curve_ImportFromJSON", "Import from JSON");
190   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Curve_ImportFromJSONTooltip", "Import the curve from a file containing JSON data.");
191   Объявляет — const FSlateIcon Icon = FSlateIcon();
192   Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteImportFromJSON);
193   Вызывает InSection.AddMenuEntry("Curve_ImportFromJSON", Label, ToolTip, Icon, UIAction)
196   Объявляет — const TAttribute<FText> Label = LOCTEXT("Curve_ExportAsJSON", "Export as JSON");
197   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Curve_ExportAsJSONTooltip", "Export the curve as a file containing JSON data.");
198   Объявляет — const FSlateIcon Icon = FSlateIcon();
199   Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportAsJSON);
200   Вызывает InSection.AddMenuEntry("Curve_ExportAsJSON", Label, ToolTip, Icon, UIAction)
```

<a id="sym-169898"></a>

## UAssetDefinition_Curve::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Curve.h, строка 21 · function

```
FText UAssetDefinition_Curve::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_Curve", "Curve". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_Curve", "Curve")
```

<a id="sym-169899"></a>

## UAssetDefinition_Curve::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Curve.h, строка 22 · function

```
FLinearColor UAssetDefinition_Curve::GetAssetColor() const
```

AST · строки 22–22

```
22 Возвращает FLinearColor(FColor(78, 40, 165))
```

<a id="sym-169900"></a>

## UAssetDefinition_Curve::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Curve.h, строка 23 · function

```
TSoftClassPtr<UObject> UAssetDefinition_Curve::GetAssetClass() const
```

Возвращает результат UCurveBase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает UCurveBase::StaticClass()
```

<a id="sym-169901"></a>

## UAssetDefinition_Curve::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Curve.h, строка 24 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_Curve::GetAssetCategories() const
```

AST · строки 24–28

```
26 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Data, NSLOCTEXT("AssetDefinition", "Curve", "Curve"), ECategoryMenuType::Section) };
27 Возвращает Categories
```

<a id="sym-169902"></a>

## UAssetDefinition_Curve::CanImport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Curve.h, строка 29 · function

```
bool UAssetDefinition_Curve::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-169903"></a>

## UAssetDefinition_Curve::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Curve.h, строка 31 · prototype

```
EAssetCommandResult UAssetDefinition_Curve::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169890)

<a id="sym-169904"></a>

## UAssetDefinition_Curve::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Curve.h, строка 32 · prototype

```
EAssetCommandResult UAssetDefinition_Curve::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169891)

<a id="sym-169905"></a>

## UAssetDefinition_CurveFloat::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_CurveFloat.h, строка 17 · function

```
FText UAssetDefinition_CurveFloat::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_CurveFloat", "Float Curve". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_CurveFloat", "Float Curve")
```

<a id="sym-169906"></a>

## UAssetDefinition_CurveFloat::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_CurveFloat.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CurveFloat::GetAssetClass() const
```

Возвращает результат UCurveFloat::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает UCurveFloat::StaticClass()
```

<a id="sym-169907"></a>

## UAssetDefinition_CurveLinearColor::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_CurveLinearColor.h, строка 17 · function

```
FText UAssetDefinition_CurveLinearColor::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_CurveLinearColor", "Color Curve". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_CurveLinearColor", "Color Curve")
```

<a id="sym-169908"></a>

## UAssetDefinition_CurveLinearColor::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_CurveLinearColor.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CurveLinearColor::GetAssetClass() const
```

Возвращает результат UCurveLinearColor::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает UCurveLinearColor::StaticClass()
```

<a id="sym-169909"></a>

## UAssetDefinition_CurveLinearColorAtlas::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_CurveLinearColorAtlas.h, строка 17 · function

```
FText UAssetDefinition_CurveLinearColorAtlas::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_CurveLinearColorAtlas", "Curve Atlas". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_CurveLinearColorAtlas", "Curve Atlas")
```

<a id="sym-169910"></a>

## UAssetDefinition_CurveLinearColorAtlas::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_CurveLinearColorAtlas.h, строка 18 · function

```
FLinearColor UAssetDefinition_CurveLinearColorAtlas::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(128,64,64))
```

<a id="sym-169911"></a>

## UAssetDefinition_CurveLinearColorAtlas::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_CurveLinearColorAtlas.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CurveLinearColorAtlas::GetAssetClass() const
```

Возвращает результат UCurveLinearColorAtlas::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UCurveLinearColorAtlas::StaticClass()
```

<a id="sym-169912"></a>

## UAssetDefinition_CurveLinearColorAtlas::CanImport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_CurveLinearColorAtlas.h, строка 20 · function

```
bool UAssetDefinition_CurveLinearColorAtlas::CanImport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-169913"></a>

## UAssetDefinition_CurveLinearColorAtlas::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_CurveLinearColorAtlas.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CurveLinearColorAtlas::GetAssetCategories() const
```

AST · строки 21–25

```
23 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Data, NSLOCTEXT("AssetDefinition", "CurveLinearColorAtlas", "Curve"), ECategoryMenuType::Section) };
24 Возвращает Categories
```

<a id="sym-169914"></a>

## UAssetDefinition_CurveVector::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_CurveVector.h, строка 17 · function

```
FText UAssetDefinition_CurveVector::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_CurveVector", "Vector Curve". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_CurveVector", "Vector Curve")
```

<a id="sym-169915"></a>

## UAssetDefinition_CurveVector::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_CurveVector.h, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CurveVector::GetAssetClass() const
```

Возвращает результат UCurveVector::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает UCurveVector::StaticClass()
```

<a id="sym-169916"></a>

## MenuExtension_DataAsset::FNewNodeClassFilter::FNewNodeClassFilter

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataAsset.cpp, строка 28 · function

```
MenuExtension_DataAsset::FNewNodeClassFilter::FNewNodeClassFilter(UClass * InBaseClass)
```

AST · строки 28–32

```
29 Инициализирует — : BaseClass(InBaseClass) , DisallowedClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_HideDropDown)
31 Пустое тело функции.
```

<a id="sym-169917"></a>

## MenuExtension_DataAsset::FNewNodeClassFilter::IsClassAllowed

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataAsset.cpp, строка 34 · function

```
bool MenuExtension_DataAsset::FNewNodeClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 34–41

```
36 Если (InClass != nullptr)
38   Возвращает InClass->IsChildOf(BaseClass) && !InClass->HasAnyClassFlags(DisallowedClassFlags)
40 Возвращает false
```

<a id="sym-169918"></a>

## MenuExtension_DataAsset::FNewNodeClassFilter::IsUnloadedClassAllowed

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataAsset.cpp, строка 43 · function

```
bool MenuExtension_DataAsset::FNewNodeClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 43–46

```
45 Возвращает InUnloadedClassData->IsChildOf(BaseClass) && !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags)
```

<a id="sym-169919"></a>

## MenuExtension_DataAsset::IsChangeDataAssetClassVisible

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataAsset.cpp, строка 54 · function

```
bool MenuExtension_DataAsset::IsChangeDataAssetClassVisible(const FToolMenuContext & MenuContext)
```

AST · строки 54–67

```
56 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
58   Перебор — for (const FContentBrowserItem& SelectedItem : Context->GetSelectedItems())
60     Если (SelectedItem.CanEdit())
62       Возвращает true
66 Возвращает false
```

<a id="sym-169920"></a>

## MenuExtension_DataAsset::ExecuteChangeDataAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataAsset.cpp, строка 69 · function

```
void MenuExtension_DataAsset::ExecuteChangeDataAssetClass(const FToolMenuContext & MenuContext)
```

AST · строки 69–130

```
71 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
73   Объявляет — const FText TitleText = LOCTEXT("DataAsset_PickNewDataAssetClass", "Pick New DataAsset Class");
74   Объявляет — FClassViewerInitializationOptions Options;
75   Вызывает Options.ClassFilters.Add(MakeShared<FNewNodeClassFilter>(UDataAsset::StaticClass()))
76   Объявляет — UClass* OutNewDataAssetClass = nullptr;
77   Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, OutNewDataAssetClass, UDataAsset::StaticClass());
79   Если (bPressedOk && OutNewDataAssetClass != nullptr)
81     Объявляет — TSet<FName> EditableAssets;
83     Объявляет — const TArray<FContentBrowserItem>& SelectedItems = Context->GetSelectedItems();
84     Вызывает EditableAssets.Reserve(SelectedItems.Num())
85     Перебор — for (const FContentBrowserItem& SelectedItem : Context->GetSelectedItems())
87       Если (SelectedItem.CanEdit())
89         Вызывает EditableAssets.Add(SelectedItem.GetInternalPath())
93     Вызывает ensure(!EditableAssets.IsEmpty())
95     Объявляет — TArray<UDataAsset*> DataAssets = Context->LoadSelectedObjectsIf<UDataAsset>([&EditableAssets](const FAssetData& AssetData) { return EditableAssets.Contains(*AssetData.GetObjectPathString()); });
100     Перебор — for (TWeakObjectPtr<UDataAsset> DataAssetPtr : DataAssets)
102       Если (UDataAsset* OldDataAsset = DataAssetPtr.Get())
104         Если (OldDataAsset && OldDataAsset->IsValidLowLevel())
106           Объявляет — FName ObjectName = OldDataAsset->GetFName();
107           Объявляет — UObject* Outer = OldDataAsset->GetOuter();
108           Вызывает OldDataAsset->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors)
110           Объявляет — UObject* NewDataAsset = NewObject<UObject>(Outer, OutNewDataAssetClass, ObjectName, OldDataAsset->GetFlags());
114           Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams CopyOptions;
115           Записывает в CopyOptions.bNotifyObjectReplacement значение true
116           Вызывает UEngine::CopyPropertiesForUnrelatedObjects(OldDataAsset, NewDataAsset, CopyOptions)
119           Вызывает NewDataAsset->MarkPackageDirty()
122           Объявляет — bool bShowDeleteConfirmation = false;
123           Объявляет — TArray<UObject*> OldDataAssetArray({ (UObject*)OldDataAsset });
124           Вызывает ObjectTools::ConsolidateObjects(NewDataAsset, OldDataAssetArray, bShowDeleteConfirmation)
```

<a id="sym-169921"></a>

## MenuExtension_DataAsset::ExecuteChangeDataAssetClass::__anonb67a442a0102

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataAsset.cpp, строка 96 · function

```
MenuExtension_DataAsset::ExecuteChangeDataAssetClass::__anonb67a442a0102(const FAssetData& AssetData)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [&EditableAssets]
97 Возвращает EditableAssets.Contains(*AssetData.GetObjectPathString())
```

<a id="sym-169922"></a>

## MenuExtension_DataAsset::__anonb67a442a0202

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataAsset.cpp, строка 132 · function

```
MenuExtension_DataAsset::__anonb67a442a0202
```

Лямбда AST · строки 132–154

```
132 Захват лямбды — []
133 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UDataAsset::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateStatic([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("DataAsset_ChangeClass", "Convert to Different DataAsset Type"); const TAttribute<FText> ToolTip = LOCTEXT("DataAsset_ChangeClassTip", "Change the class these Data Assets are subclassed from."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.DataAsset"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteChangeDataAssetClass); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&IsChangeDataAssetClassVisible); InSection.AddMenuEntry("DataAsset_ChangeClass", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-169923"></a>

## MenuExtension_DataAsset::__anonb67a442a0202::__anonb67a442a0302

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataAsset.cpp, строка 134 · function

```
MenuExtension_DataAsset::__anonb67a442a0202::__anonb67a442a0302()
```

Лямбда AST · строки 134–153

```
133 Захват лямбды — []
135 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
136 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UDataAsset::StaticClass());
138 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
139 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateStatic([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("DataAsset_ChangeClass", "Convert to Different DataAsset Type"); const TAttribute<FText> ToolTip = LOCTEXT("DataAsset_ChangeClassTip", "Change the class these Data Assets are subclassed from."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.DataAsset"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteChangeDataAssetClass); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&IsChangeDataAssetClassVisible); InSection.AddMenuEntry("DataAsset_ChangeClass", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-169924"></a>

## MenuExtension_DataAsset::__anonb67a442a0202::__anonb67a442a0302::__anonb67a442a0402

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataAsset.cpp, строка 140 · function

```
MenuExtension_DataAsset::__anonb67a442a0202::__anonb67a442a0302::__anonb67a442a0402(FToolMenuSection& InSection)
```

Лямбда AST · строки 140–152

```
139 Захват лямбды — []
142 Объявляет — const TAttribute<FText> Label = LOCTEXT("DataAsset_ChangeClass", "Convert to Different DataAsset Type");
143 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("DataAsset_ChangeClassTip", "Change the class these Data Assets are subclassed from.");
144 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.DataAsset");
146 Объявляет — FToolUIAction UIAction;
147 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteChangeDataAssetClass)
148 Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateStatic(&IsChangeDataAssetClassVisible)
150 Вызывает InSection.AddMenuEntry("DataAsset_ChangeClass", Label, ToolTip, Icon, UIAction)
```

<a id="sym-169925"></a>

## UAssetDefinition_DataAsset::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataAsset.cpp, строка 158 · function

```
FText UAssetDefinition_DataAsset::GetAssetDisplayName(const FAssetData & AssetData) const
```

AST · строки 158–173

```
160 Если (AssetData.IsValid())
162   Объявляет — const FAssetDataTagMapSharedView::FFindTagResult NativeClassTag = AssetData.TagsAndValues.FindTag(UDataAsset::NativeClassTag);
163   Если (NativeClassTag.IsSet())
165     Если (UClass* FoundClass = FindObjectSafe<UClass>(nullptr, *NativeClassTag.GetValue()))
167       Возвращает FText::Format(LOCTEXT("DataAssetWithType", "Data Asset ({0})"), FoundClass->GetDisplayNameText())
172 Возвращает FText::GetEmpty()
```

<a id="sym-169926"></a>

## UAssetDefinition_DataAsset::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataAsset.cpp, строка 175 · function

```
EAssetCommandResult UAssetDefinition_DataAsset::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 175–189

```
177 Если (DiffArgs.OldAsset == nullptr && DiffArgs.NewAsset == nullptr)
179   Возвращает EAssetCommandResult::Unhandled
182 Объявляет — const TSharedRef<SDetailsDiff> DetailsDiff = SDetailsDiff::CreateDiffWindow(DiffArgs.OldAsset, DiffArgs.NewAsset, DiffArgs.OldRevision, DiffArgs.NewRevision, UDataAsset::StaticClass());
184 Если (DiffArgs.NewAsset != nullptr && !FPackageName::IsTempPackage(DiffArgs.NewAsset->GetPackage()->GetName()))
186   Вызывает DetailsDiff->SetOutputObject(DiffArgs.NewAsset)
188 Возвращает EAssetCommandResult::Handled
```

<a id="sym-169927"></a>

## UAssetDefinition_DataAsset::CanMerge

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataAsset.cpp, строка 191 · function

```
bool UAssetDefinition_DataAsset::CanMerge() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 191–194

```
193 Возвращает true
```

<a id="sym-169928"></a>

## UAssetDefinition_DataAsset::Merge

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataAsset.cpp, строка 196 · function

```
EAssetCommandResult UAssetDefinition_DataAsset::Merge(const FAssetAutomaticMergeArgs & MergeArgs) const
```

Возвращает результат MergeUtils::Merge с аргументами MergeArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает MergeUtils::Merge(MergeArgs)
```

<a id="sym-169929"></a>

## UAssetDefinition_DataAsset::Merge

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataAsset.cpp, строка 201 · function

```
EAssetCommandResult UAssetDefinition_DataAsset::Merge(const FAssetManualMergeArgs & MergeArgs) const
```

Возвращает результат MergeUtils::Merge с аргументами MergeArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает MergeUtils::Merge(MergeArgs)
```

<a id="sym-169930"></a>

## UAssetDefinition_DataLayer::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataLayer.h, строка 18 · function

```
FText UAssetDefinition_DataLayer::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_DataLayer", "Data Layer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_DataLayer", "Data Layer")
```

<a id="sym-169931"></a>

## UAssetDefinition_DataLayer::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataLayer.h, строка 19 · function

```
FLinearColor UAssetDefinition_DataLayer::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(12, 65, 12))
```

<a id="sym-169932"></a>

## UAssetDefinition_DataLayer::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataLayer.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DataLayer::GetAssetClass() const
```

Возвращает результат UDataLayerAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UDataLayerAsset::StaticClass()
```

<a id="sym-169933"></a>

## UAssetDefinition_DataLayer::CanLocalize

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataLayer.h, строка 21 · function

```
FAssetSupportResponse UAssetDefinition_DataLayer::CanLocalize(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::NotSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FAssetSupportResponse::NotSupported()
```

<a id="sym-169934"></a>

## UAssetDefinition_DataLayer::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataLayer.h, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DataLayer::GetAssetCategories() const
```

AST · строки 22–26

```
24 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::World, NSLOCTEXT("AssetDefinition", "DataLayer_SubMenu", "World"), ECategoryMenuType::Section) };
25 Возвращает Categories
```

<a id="sym-169935"></a>

## UAssetDefinition_DataLayerInstance::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataLayerInstance.h, строка 19 · function

```
FText UAssetDefinition_DataLayerInstance::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_DataLayerInstance", "Data Layer Instance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_DataLayerInstance", "Data Layer Instance")
```

<a id="sym-169936"></a>

## UAssetDefinition_DataLayerInstance::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataLayerInstance.h, строка 20 · function

```
FLinearColor UAssetDefinition_DataLayerInstance::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(52, 213, 235))
```

<a id="sym-169937"></a>

## UAssetDefinition_DataLayerInstance::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataLayerInstance.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DataLayerInstance::GetAssetClass() const
```

Возвращает результат UDataLayerInstance::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает UDataLayerInstance::StaticClass()
```

<a id="sym-169938"></a>

## UAssetDefinition_DataLayerInstance::CanLocalize

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataLayerInstance.h, строка 22 · function

```
FAssetSupportResponse UAssetDefinition_DataLayerInstance::CanLocalize(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::NotSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает FAssetSupportResponse::NotSupported()
```

<a id="sym-169939"></a>

## UAssetDefinition_DataLayerInstance::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataLayerInstance.h, строка 23 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DataLayerInstance::GetAssetCategories() const
```

AST · строки 23–26

```
25 Возвращает TConstArrayView<FAssetCategoryPath>()
```

<a id="sym-169940"></a>

## UAssetDefinition_DataLayerInstance::GetObjectDisplayNameText

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_DataLayerInstance.h, строка 27 · function

```
FText UAssetDefinition_DataLayerInstance::GetObjectDisplayNameText(UObject * Object) const
```

AST · строки 27–31

```
29 Объявляет — UDataLayerInstance* DataLayerInstance = CastChecked<UDataLayerInstance>(Object);
30 Возвращает FText::FromString(DataLayerInstance->GetDataLayerShortName())
```

<a id="sym-169941"></a>

## UAssetDefinition_EditorUtilityBlueprint::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityBlueprint.cpp, строка 21 · function

```
FText UAssetDefinition_EditorUtilityBlueprint::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_EditorUtilityBlueprintUpdate", "Editor Utility Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("AssetTypeActions_EditorUtilityBlueprintUpdate", "Editor Utility Blueprint")
```

<a id="sym-169942"></a>

## UAssetDefinition_EditorUtilityBlueprint::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityBlueprint.cpp, строка 26 · function

```
FLinearColor UAssetDefinition_EditorUtilityBlueprint::GetAssetColor() const
```

Возвращает результат FColor с аргументами 0, 169, 255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FColor(0, 169, 255)
```

<a id="sym-169943"></a>

## UAssetDefinition_EditorUtilityBlueprint::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityBlueprint.cpp, строка 31 · function

```
TSoftClassPtr<> UAssetDefinition_EditorUtilityBlueprint::GetAssetClass() const
```

Возвращает результат UEditorUtilityBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает UEditorUtilityBlueprint::StaticClass()
```

<a id="sym-169944"></a>

## UAssetDefinition_EditorUtilityBlueprint::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityBlueprint.cpp, строка 36 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_EditorUtilityBlueprint::GetAssetCategories() const
```

AST · строки 36–40

```
38 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Blueprint, LOCTEXT("EditorUtilityBlueprint_SubMenus", "Editor Utilities"), ECategoryMenuType::Section) };
39 Возвращает Categories
```

<a id="sym-169945"></a>

## MenuExtension_EditorUtilityBlueprint::ExecuteEditorUtilityRun

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityBlueprint.cpp, строка 46 · function

```
void MenuExtension_EditorUtilityBlueprint::ExecuteEditorUtilityRun(const FToolMenuContext & InContext,TArray<UObject * > Objects)
```

AST · строки 46–56

```
48 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
50   Объявляет — UEditorUtilitySubsystem* EditorUtilitySubsystem = GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>();
51   Перебор — for (UObject* Object : Objects)
53     Вызывает EditorUtilitySubsystem->TryRun(Object)
```

<a id="sym-169946"></a>

## MenuExtension_EditorUtilityBlueprint::__anon4b7e09a00102

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityBlueprint.cpp, строка 59 · function

```
MenuExtension_EditorUtilityBlueprint::__anon4b7e09a00102
```

Лямбда AST · строки 59–98

```
58 Захват лямбды — []
60 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UEditorUtilityBlueprint::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { UEditorUtilitySubsystem* EUSubsystem = GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>(); // It would be ideal to not load selected object here, instead to defer the load to // ExecuteEditorUtilityRun(). Unfortunately, the GeneratedClass of a UBlueprint // is not accessible from AssetData without loading the asset. This is required for the CanRun() // check. Results in an asset load on opening the context menu with these selected. TSet<FName> LoadTags; TArray<UObject*> SelectedAssets = Context->LoadSelectedObjects(LoadTags); const int32 EndOfRange = Algo::StableRemoveIf(SelectedAssets, [&EUSubsystem](UObject* Object) { return !EUSubsystem->CanRun(Object); }); SelectedAssets.SetNum(EndOfRange); if (!SelectedAssets.IsEmpty()) { const TAttribute<FText> Label = LOCTEXT("EditorUtility_Run", "Run Editor Utility Blueprint"); const TAttribute<FText> ToolTip = LOCTEXT("EditorUtility_RunTooltip", "Runs this Editor Utility Blueprint."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteEditorUtilityRun, MoveTemp(SelectedAssets)); InSection.AddMenuEntry("EditorUtility_Run", Label, ToolTip, Icon, UIAction); } } })); }))
```

<a id="sym-169947"></a>

## MenuExtension_EditorUtilityBlueprint::__anon4b7e09a00102::__anon4b7e09a00202

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityBlueprint.cpp, строка 61 · function

```
MenuExtension_EditorUtilityBlueprint::__anon4b7e09a00102::__anon4b7e09a00202()
```

Лямбда AST · строки 61–97

```
60 Захват лямбды — []
62 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
63 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UEditorUtilityBlueprint::StaticClass());
65 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
66 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { UEditorUtilitySubsystem* EUSubsystem = GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>(); // It would be ideal to not load selected object here, instead to defer the load to // ExecuteEditorUtilityRun(). Unfortunately, the GeneratedClass of a UBlueprint // is not accessible from AssetData without loading the asset. This is required for the CanRun() // check. Results in an asset load on opening the context menu with these selected. TSet<FName> LoadTags; TArray<UObject*> SelectedAssets = Context->LoadSelectedObjects(LoadTags); const int32 EndOfRange = Algo::StableRemoveIf(SelectedAssets, [&EUSubsystem](UObject* Object) { return !EUSubsystem->CanRun(Object); }); SelectedAssets.SetNum(EndOfRange); if (!SelectedAssets.IsEmpty()) { const TAttribute<FText> Label = LOCTEXT("EditorUtility_Run", "Run Editor Utility Blueprint"); const TAttribute<FText> ToolTip = LOCTEXT("EditorUtility_RunTooltip", "Runs this Editor Utility Blueprint."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteEditorUtilityRun, MoveTemp(SelectedAssets)); InSection.AddMenuEntry("EditorUtility_Run", Label, ToolTip, Icon, UIAction); } } }))
```

<a id="sym-169948"></a>

## MenuExtension_EditorUtilityBlueprint::__anon4b7e09a00102::__anon4b7e09a00202::__anon4b7e09a00302

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityBlueprint.cpp, строка 67 · function

```
MenuExtension_EditorUtilityBlueprint::__anon4b7e09a00102::__anon4b7e09a00202::__anon4b7e09a00302(FToolMenuSection& InSection)
```

Лямбда AST · строки 67–96

```
66 Захват лямбды — []
68 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
70   Объявляет — UEditorUtilitySubsystem* EUSubsystem = GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>();
76   Объявляет — TSet<FName> LoadTags;
77   Объявляет — TArray<UObject*> SelectedAssets = Context->LoadSelectedObjects(LoadTags);
79   Объявляет — const int32 EndOfRange = Algo::StableRemoveIf(SelectedAssets, [&EUSubsystem](UObject* Object) { return !EUSubsystem->CanRun(Object); });
83   Вызывает SelectedAssets.SetNum(EndOfRange)
85   Если (!SelectedAssets.IsEmpty())
87     Объявляет — const TAttribute<FText> Label = LOCTEXT("EditorUtility_Run", "Run Editor Utility Blueprint");
88     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("EditorUtility_RunTooltip", "Runs this Editor Utility Blueprint.");
89     Объявляет — const FSlateIcon Icon = FSlateIcon();
91     Объявляет — FToolUIAction UIAction;
92     Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteEditorUtilityRun, MoveTemp(SelectedAssets))
93     Вызывает InSection.AddMenuEntry("EditorUtility_Run", Label, ToolTip, Icon, UIAction)
```

<a id="sym-169949"></a>

## MenuExtension_EditorUtilityBlueprint::__anon4b7e09a00102::__anon4b7e09a00202::__anon4b7e09a00302::__anon4b7e09a00402

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityBlueprint.cpp, строка 80 · function

```
MenuExtension_EditorUtilityBlueprint::__anon4b7e09a00102::__anon4b7e09a00202::__anon4b7e09a00302::__anon4b7e09a00402(UObject* Object)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [&EUSubsystem]
81 Возвращает !EUSubsystem->CanRun(Object)
```

<a id="sym-169950"></a>

## UAssetDefinition_EditorUtilityBlueprint::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityBlueprint.h, строка 15 · prototype

```
FText UAssetDefinition_EditorUtilityBlueprint::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169941)

Комментарий исходника

```
~ UAssetDefinition_Blueprint Begin
```

<a id="sym-169951"></a>

## UAssetDefinition_EditorUtilityBlueprint::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityBlueprint.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_EditorUtilityBlueprint::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169942)

<a id="sym-169952"></a>

## UAssetDefinition_EditorUtilityBlueprint::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityBlueprint.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_EditorUtilityBlueprint::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-169953"></a>

## UAssetDefinition_EditorUtilityBlueprint::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityBlueprint.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_EditorUtilityBlueprint::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169944)

<a id="sym-169954"></a>

## UAssetDefinition_EditorUtilityWidgetBlueprint::UAssetDefinition_EditorUtilityWidgetBlueprint

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.cpp, строка 20 · prototype

```
UAssetDefinition_EditorUtilityWidgetBlueprint::UAssetDefinition_EditorUtilityWidgetBlueprint()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-169955"></a>

## UAssetDefinition_EditorUtilityWidgetBlueprint::~UAssetDefinition_EditorUtilityWidgetBlueprint

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.cpp, строка 22 · prototype

```
UAssetDefinition_EditorUtilityWidgetBlueprint::~UAssetDefinition_EditorUtilityWidgetBlueprint()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-169956"></a>

## UAssetDefinition_EditorUtilityWidgetBlueprint::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.cpp, строка 24 · function

```
FText UAssetDefinition_EditorUtilityWidgetBlueprint::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_EditorUtilityWidget", "Editor Utility Widget". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("AssetTypeActions_EditorUtilityWidget", "Editor Utility Widget")
```

<a id="sym-169957"></a>

## UAssetDefinition_EditorUtilityWidgetBlueprint::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.cpp, строка 29 · function

```
FLinearColor UAssetDefinition_EditorUtilityWidgetBlueprint::GetAssetColor() const
```

Возвращает результат FColor с аргументами 0, 169, 255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FColor(0, 169, 255)
```

<a id="sym-169958"></a>

## UAssetDefinition_EditorUtilityWidgetBlueprint::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.cpp, строка 34 · function

```
TSoftClassPtr<> UAssetDefinition_EditorUtilityWidgetBlueprint::GetAssetClass() const
```

Возвращает результат UEditorUtilityWidgetBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает UEditorUtilityWidgetBlueprint::StaticClass()
```

<a id="sym-169959"></a>

## UAssetDefinition_EditorUtilityWidgetBlueprint::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.cpp, строка 39 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_EditorUtilityWidgetBlueprint::GetAssetCategories() const
```

AST · строки 39–43

```
41 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Blueprint, LOCTEXT("EditorUtilityWidgetBlueprint_SubMenus", "Editor Utilities"), ECategoryMenuType::Section) };
42 Возвращает Categories
```

<a id="sym-169960"></a>

## UAssetDefinition_EditorUtilityWidgetBlueprint::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.cpp, строка 45 · function

```
EAssetCommandResult UAssetDefinition_EditorUtilityWidgetBlueprint::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 45–67

```
47 Объявляет — EToolkitMode::Type Mode = OpenArgs.GetToolkitMode();
49 Перебор — for (UBlueprint* Blueprint : OpenArgs.LoadObjects<UBlueprint>())
51   Если (Blueprint && Blueprint->SkeletonGeneratedClass && Blueprint->GeneratedClass)
53     Объявляет — TSharedRef<FWidgetBlueprintEditor> NewBlueprintEditor(new FWidgetBlueprintEditor());
55     Объявляет — const bool bShouldOpenInDefaultsMode = false;
56     Объявляет — TArray<UBlueprint*> Blueprints;
57     Вызывает Blueprints.Add(Blueprint)
59     Вызывает NewBlueprintEditor->InitWidgetBlueprintEditor(EToolkitMode::Standalone, nullptr, Blueprints, bShouldOpenInDefaultsMode)
61   Иначе
63     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("FailedToLoadEditorUtilityWidgetBlueprint", "Editor Utility Widget could not be loaded because it derives from an invalid class.\nCheck to make sure the parent class for this blueprint hasn't been removed!"))
66 Возвращает EAssetCommandResult::Handled
```

<a id="sym-169961"></a>

## UAssetDefinition_EditorUtilityWidgetBlueprint::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.cpp, строка 69 · function

```
EAssetCommandResult UAssetDefinition_EditorUtilityWidgetBlueprint::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 69–75

```
71 Объявляет — const UBlueprint* OldBlueprint = Cast<UBlueprint>(DiffArgs.OldAsset);
72 Объявляет — const UBlueprint* NewBlueprint = Cast<UBlueprint>(DiffArgs.NewAsset);
73 Вызывает SBlueprintDiff::CreateDiffWindow(OldBlueprint, NewBlueprint, DiffArgs.OldRevision, DiffArgs.NewRevision, GetAssetClass().Get())
74 Возвращает EAssetCommandResult::Handled
```

<a id="sym-169962"></a>

## MenuExtension_EditorUtilityWidgetBlueprint::ExecuteEditorUtilityEdit

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.cpp, строка 79 · function

```
void MenuExtension_EditorUtilityWidgetBlueprint::ExecuteEditorUtilityEdit(const FToolMenuContext & InContext,TArray<FAssetData> AssetData)
```

AST · строки 79–101

```
81 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
83   Если (UEditorUtilitySubsystem* EditorUtilitySubsystem = GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>())
85     Объявляет — TSet<FName> LoadTags;
86     Объявляет — TArray<UWidgetBlueprint*> WidgetBlueprints = Context->LoadSelectedObjects<UWidgetBlueprint>(LoadTags);
88     Перебор — for (UWidgetBlueprint* WidgetBlueprint : WidgetBlueprints)
90       Вызывает ensureMsgf(WidgetBlueprint->GeneratedClass, TEXT("Null generated class for WidgetBlueprint [%s]"), *WidgetBlueprint->GetName())
91       Если (WidgetBlueprint->GeneratedClass && WidgetBlueprint->GeneratedClass->IsChildOf(UEditorUtilityWidget::StaticClass()))
93         Если (UEditorUtilityWidgetBlueprint* EditorWidget = Cast<UEditorUtilityWidgetBlueprint>(WidgetBlueprint))
95           Вызывает EditorUtilitySubsystem->SpawnAndRegisterTab(EditorWidget)
```

<a id="sym-169963"></a>

## MenuExtension_EditorUtilityWidgetBlueprint::ExecuteConvertToEditorUtilityBlueprint

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.cpp, строка 103 · function

```
void MenuExtension_EditorUtilityWidgetBlueprint::ExecuteConvertToEditorUtilityBlueprint(const FToolMenuContext & InContext,TArray<FAssetData> AssetData)
```

AST · строки 103–113

```
105 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
107   Объявляет — TArray<UWidgetBlueprint*> WidgetBlueprints = Context->LoadSelectedObjects<UWidgetBlueprint>();
108   Перебор — for(UWidgetBlueprint* WidgetBP : WidgetBlueprints)
110     Вызывает UEditorUtilityLibrary::ConvertToEditorUtilityWidget(WidgetBP)
```

<a id="sym-169964"></a>

## MenuExtension_EditorUtilityWidgetBlueprint::__anon77b3b4c40102

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.cpp, строка 116 · function

```
MenuExtension_EditorUtilityWidgetBlueprint::__anon77b3b4c40102
```

Лямбда AST · строки 116–178

```
115 Захват лямбды — []
117 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UEditorUtilityWidgetBlueprint::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { TArray<FAssetData> SelectedAssets(Context->SelectedAssets); const int32 EndOfRange = Algo::StableRemoveIf(SelectedAssets, [](const FAssetData& AssetData) { return !AssetData.IsInstanceOf(UWidgetBlueprint::StaticClass()); }); SelectedAssets.SetNum(EndOfRange); if (!SelectedAssets.IsEmpty()) { const TAttribute<FText> Label = LOCTEXT("EditorUtilityWidget_Edit", "Run Editor Utility Widget"); const TAttribute<FText> ToolTip = LOCTEXT("EditorUtilityWidget_EditTooltip", "Opens the tab built by this Editor Utility Widget Blueprint."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteEditorUtilityEdit, MoveTemp(SelectedAssets)); InSection.AddMenuEntry("EditorUtility_Run", Label, ToolTip, Icon, UIAction); } } })); UToolMenu* WigetBPMenu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.WidgetBlueprint.AssetActionsSubMenu"); FToolMenuSection& WidgetBPSection = WigetBPMenu->FindOrAddSection("AssetContextAdvancedActions"); WidgetBPSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { TArray<FAssetData> SelectedAssets(Context->SelectedAssets); const int32 EndOfRange = Algo::StableRemoveIf(SelectedAssets, [](const FAssetData& AssetData) { return !AssetData.IsInstanceOf(UWidgetBlueprint::StaticClass()); }); SelectedAssets.SetNum(EndOfRange); if (!SelectedAssets.IsEmpty()) { const TAttribute<FText> Label = LOCTEXT("EditorUtilityWidget_Convert", "Convert to Editor Utility Widget"); const TAttribute<FText> ToolTip = LOCTEXT("ConvertTooltip", "Convert this Widget Blueprint to an Editor Utility Widget"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteConvertToEditorUtilityBlueprint, MoveTemp(SelectedAssets)); InSection.AddMenuEntry("EditorUtility_Convert", Label, ToolTip, Icon, UIAction); } } })); }))
```

<a id="sym-169965"></a>

## MenuExtension_EditorUtilityWidgetBlueprint::__anon77b3b4c40102::__anon77b3b4c40202

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.cpp, строка 118 · function

```
MenuExtension_EditorUtilityWidgetBlueprint::__anon77b3b4c40102::__anon77b3b4c40202()
```

Лямбда AST · строки 118–177

```
117 Захват лямбды — []
119 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
120 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UEditorUtilityWidgetBlueprint::StaticClass());
122 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
123 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { TArray<FAssetData> SelectedAssets(Context->SelectedAssets); const int32 EndOfRange = Algo::StableRemoveIf(SelectedAssets, [](const FAssetData& AssetData) { return !AssetData.IsInstanceOf(UWidgetBlueprint::StaticClass()); }); SelectedAssets.SetNum(EndOfRange); if (!SelectedAssets.IsEmpty()) { const TAttribute<FText> Label = LOCTEXT("EditorUtilityWidget_Edit", "Run Editor Utility Widget"); const TAttribute<FText> ToolTip = LOCTEXT("EditorUtilityWidget_EditTooltip", "Opens the tab built by this Editor Utility Widget Blueprint."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteEditorUtilityEdit, MoveTemp(SelectedAssets)); InSection.AddMenuEntry("EditorUtility_Run", Label, ToolTip, Icon, UIAction); } } }))
149 Объявляет — UToolMenu* WigetBPMenu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.WidgetBlueprint.AssetActionsSubMenu");
151 Объявляет — FToolMenuSection& WidgetBPSection = WigetBPMenu->FindOrAddSection("AssetContextAdvancedActions");
152 Вызывает WidgetBPSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { TArray<FAssetData> SelectedAssets(Context->SelectedAssets); const int32 EndOfRange = Algo::StableRemoveIf(SelectedAssets, [](const FAssetData& AssetData) { return !AssetData.IsInstanceOf(UWidgetBlueprint::StaticClass()); }); SelectedAssets.SetNum(EndOfRange); if (!SelectedAssets.IsEmpty()) { const TAttribute<FText> Label = LOCTEXT("EditorUtilityWidget_Convert", "Convert to Editor Utility Widget"); const TAttribute<FText> ToolTip = LOCTEXT("ConvertTooltip", "Convert this Widget Blueprint to an Editor Utility Widget"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteConvertToEditorUtilityBlueprint, MoveTemp(SelectedAssets)); InSection.AddMenuEntry("EditorUtility_Convert", Label, ToolTip, Icon, UIAction); } } }))
```

<a id="sym-169966"></a>

## MenuExtension_EditorUtilityWidgetBlueprint::__anon77b3b4c40102::__anon77b3b4c40202::__anon77b3b4c40302

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.cpp, строка 124 · function

```
MenuExtension_EditorUtilityWidgetBlueprint::__anon77b3b4c40102::__anon77b3b4c40202::__anon77b3b4c40302(FToolMenuSection& InSection)
```

Лямбда AST · строки 124–147

```
123 Захват лямбды — []
125 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
127   Объявляет — TArray<FAssetData> SelectedAssets(Context->SelectedAssets);
129   Объявляет — const int32 EndOfRange = Algo::StableRemoveIf(SelectedAssets, [](const FAssetData& AssetData) { return !AssetData.IsInstanceOf(UWidgetBlueprint::StaticClass()); });
134   Вызывает SelectedAssets.SetNum(EndOfRange)
136   Если (!SelectedAssets.IsEmpty())
138     Объявляет — const TAttribute<FText> Label = LOCTEXT("EditorUtilityWidget_Edit", "Run Editor Utility Widget");
139     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("EditorUtilityWidget_EditTooltip", "Opens the tab built by this Editor Utility Widget Blueprint.");
140     Объявляет — const FSlateIcon Icon = FSlateIcon();
142     Объявляет — FToolUIAction UIAction;
143     Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteEditorUtilityEdit, MoveTemp(SelectedAssets))
144     Вызывает InSection.AddMenuEntry("EditorUtility_Run", Label, ToolTip, Icon, UIAction)
```

<a id="sym-169967"></a>

## MenuExtension_EditorUtilityWidgetBlueprint::__anon77b3b4c40102::__anon77b3b4c40202::__anon77b3b4c40302::__anon77b3b4c40402

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.cpp, строка 130 · function

```
MenuExtension_EditorUtilityWidgetBlueprint::__anon77b3b4c40102::__anon77b3b4c40202::__anon77b3b4c40302::__anon77b3b4c40402(const FAssetData& AssetData)
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — []
131 Возвращает !AssetData.IsInstanceOf(UWidgetBlueprint::StaticClass())
```

<a id="sym-169968"></a>

## MenuExtension_EditorUtilityWidgetBlueprint::__anon77b3b4c40102::__anon77b3b4c40202::__anon77b3b4c40502

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.cpp, строка 153 · function

```
MenuExtension_EditorUtilityWidgetBlueprint::__anon77b3b4c40102::__anon77b3b4c40202::__anon77b3b4c40502(FToolMenuSection& InSection)
```

Лямбда AST · строки 153–176

```
152 Захват лямбды — []
154 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
156   Объявляет — TArray<FAssetData> SelectedAssets(Context->SelectedAssets);
158   Объявляет — const int32 EndOfRange = Algo::StableRemoveIf(SelectedAssets, [](const FAssetData& AssetData) { return !AssetData.IsInstanceOf(UWidgetBlueprint::StaticClass()); });
163   Вызывает SelectedAssets.SetNum(EndOfRange)
165   Если (!SelectedAssets.IsEmpty())
167     Объявляет — const TAttribute<FText> Label = LOCTEXT("EditorUtilityWidget_Convert", "Convert to Editor Utility Widget");
168     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ConvertTooltip", "Convert this Widget Blueprint to an Editor Utility Widget");
169     Объявляет — const FSlateIcon Icon = FSlateIcon();
171     Объявляет — FToolUIAction UIAction;
172     Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteConvertToEditorUtilityBlueprint, MoveTemp(SelectedAssets))
173     Вызывает InSection.AddMenuEntry("EditorUtility_Convert", Label, ToolTip, Icon, UIAction)
```

<a id="sym-169969"></a>

## MenuExtension_EditorUtilityWidgetBlueprint::__anon77b3b4c40102::__anon77b3b4c40202::__anon77b3b4c40502::__anon77b3b4c40602

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.cpp, строка 159 · function

```
MenuExtension_EditorUtilityWidgetBlueprint::__anon77b3b4c40102::__anon77b3b4c40202::__anon77b3b4c40502::__anon77b3b4c40602(const FAssetData& AssetData)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — []
160 Возвращает !AssetData.IsInstanceOf(UWidgetBlueprint::StaticClass())
```

<a id="sym-169970"></a>

## UAssetDefinition_EditorUtilityWidgetBlueprint::UAssetDefinition_EditorUtilityWidgetBlueprint

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.h, строка 14 · prototype

```
UAssetDefinition_EditorUtilityWidgetBlueprint::UAssetDefinition_EditorUtilityWidgetBlueprint()
```

[Разбор связанной реализации](symbols-0170.md#sym-169954)

<a id="sym-169971"></a>

## UAssetDefinition_EditorUtilityWidgetBlueprint::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.h, строка 18 · prototype

```
FText UAssetDefinition_EditorUtilityWidgetBlueprint::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169956)

Комментарий исходника

```
~ UAssetDefinition Begin
```

<a id="sym-169972"></a>

## UAssetDefinition_EditorUtilityWidgetBlueprint::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_EditorUtilityWidgetBlueprint::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169957)

<a id="sym-169973"></a>

## UAssetDefinition_EditorUtilityWidgetBlueprint::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.h, строка 20 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_EditorUtilityWidgetBlueprint::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-169974"></a>

## UAssetDefinition_EditorUtilityWidgetBlueprint::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.h, строка 21 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_EditorUtilityWidgetBlueprint::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0170.md#sym-169959)

<a id="sym-169975"></a>

## UAssetDefinition_EditorUtilityWidgetBlueprint::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.h, строка 23 · prototype

```
EAssetCommandResult UAssetDefinition_EditorUtilityWidgetBlueprint::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169960)

<a id="sym-169976"></a>

## UAssetDefinition_EditorUtilityWidgetBlueprint::PerformAssetDiff

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_EditorUtilityWidgetBlueprint.h, строка 24 · prototype

```
EAssetCommandResult UAssetDefinition_EditorUtilityWidgetBlueprint::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169961)

<a id="sym-169977"></a>

## UAssetDefinition_ExternalDataLayer::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ExternalDataLayer.h, строка 18 · function

```
FText UAssetDefinition_ExternalDataLayer::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_ExternalDataLayer", "External Data Layer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_ExternalDataLayer", "External Data Layer")
```

<a id="sym-169978"></a>

## UAssetDefinition_ExternalDataLayer::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ExternalDataLayer.h, строка 19 · function

```
FLinearColor UAssetDefinition_ExternalDataLayer::GetAssetColor() const
```

Возвращает результат FLinearColor с аргументами UExternalDataLayerAsset::EditorUXColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает FLinearColor(UExternalDataLayerAsset::EditorUXColor)
```

<a id="sym-169979"></a>

## UAssetDefinition_ExternalDataLayer::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_ExternalDataLayer.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ExternalDataLayer::GetAssetClass() const
```

Возвращает результат UExternalDataLayerAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UExternalDataLayerAsset::StaticClass()
```

<a id="sym-169980"></a>

## UAssetDefinition_FbxSceneImportData::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_FbxSceneImportData.h, строка 17 · function

```
FText UAssetDefinition_FbxSceneImportData::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SceneImportData", "Fbx Scene Import Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SceneImportData", "Fbx Scene Import Data")
```

<a id="sym-169981"></a>

## UAssetDefinition_FbxSceneImportData::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_FbxSceneImportData.h, строка 18 · function

```
FLinearColor UAssetDefinition_FbxSceneImportData::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(255,0,255))
```

<a id="sym-169982"></a>

## UAssetDefinition_FbxSceneImportData::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_FbxSceneImportData.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_FbxSceneImportData::GetAssetClass() const
```

Возвращает результат UFbxSceneImportData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UFbxSceneImportData::StaticClass()
```

<a id="sym-169983"></a>

## UAssetDefinition_FbxSceneImportData::CanImport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_FbxSceneImportData.h, строка 20 · function

```
bool UAssetDefinition_FbxSceneImportData::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-169984"></a>

## UAssetDefinition_Font::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Font.cpp, строка 16 · function

```
EAssetCommandResult UAssetDefinition_Font::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 16–26

```
18 Объявляет — IFontEditorModule* FontEditorModule = &FModuleManager::LoadModuleChecked<IFontEditorModule>("FontEditor");
20 Перебор — for (UFont* Font : OpenArgs.LoadObjects<UFont>())
22   Вызывает FontEditorModule->CreateFontEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Font)
25 Возвращает EAssetCommandResult::Handled
```

<a id="sym-169985"></a>

## MenuExtension_Font::ExecuteReimport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Font.cpp, строка 33 · function

```
void MenuExtension_Font::ExecuteReimport(const FToolMenuContext & InContext)
```

AST · строки 33–45

```
35 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
36 Перебор — for (UFont* Font : Context->LoadSelectedObjects<UFont>())
39   Если (Font->FontCacheType == EFontCacheType::Offline)
42     Вызывает FReimportManager::Instance()->Reimport(Font, /*bAskForNewFileIfMissing=*/false)
```

<a id="sym-169986"></a>

## MenuExtension_Font::__anon555067a70102

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Font.cpp, строка 47 · function

```
MenuExtension_Font::__anon555067a70102
```

Лямбда AST · строки 47–75

```
47 Захват лямбды — []
48 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UFont::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { // TODO NDarnell Having reimporting as a right click option for something like fonts is probably a // bit much, I think for something more complex that isn't always re-importable maybe they shouldn't // be right click options. Though...I mean shouldn't even online fonts be reimportable? They come // from OTF and TTF files...those things *can* be reloaded. // Also why do we even bother with this when we have IsImportable Asset()? // TODO Investigate, see if anyone remembers. const TAttribute<FText> Label = LOCTEXT("ReimportFontLabel", "Reimport"); const TAttribute<FText> ToolTip = LOCTEXT("ReimportFontTooltip", "Reimport the selected font(s)."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.ReimportAsset"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteReimport); InSection.AddMenuEntry("ReimportFont", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-169987"></a>

## MenuExtension_Font::__anon555067a70102::__anon555067a70202

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Font.cpp, строка 49 · function

```
MenuExtension_Font::__anon555067a70102::__anon555067a70202()
```

Лямбда AST · строки 49–74

```
48 Захват лямбды — []
50 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
51 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UFont::StaticClass());
53 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
54 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { // TODO NDarnell Having reimporting as a right click option for something like fonts is probably a // bit much, I think for something more complex that isn't always re-importable maybe they shouldn't // be right click options. Though...I mean shouldn't even online fonts be reimportable? They come // from OTF and TTF files...those things *can* be reloaded. // Also why do we even bother with this when we have IsImportable Asset()? // TODO Investigate, see if anyone remembers. const TAttribute<FText> Label = LOCTEXT("ReimportFontLabel", "Reimport"); const TAttribute<FText> ToolTip = LOCTEXT("ReimportFontTooltip", "Reimport the selected font(s)."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.ReimportAsset"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteReimport); InSection.AddMenuEntry("ReimportFont", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-169988"></a>

## MenuExtension_Font::__anon555067a70102::__anon555067a70202::__anon555067a70302

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Font.cpp, строка 55 · function

```
MenuExtension_Font::__anon555067a70102::__anon555067a70202::__anon555067a70302(FToolMenuSection& InSection)
```

Лямбда AST · строки 55–73

```
54 Захват лямбды — []
56 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
65   Объявляет — const TAttribute<FText> Label = LOCTEXT("ReimportFontLabel", "Reimport");
66   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ReimportFontTooltip", "Reimport the selected font(s).");
67   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.ReimportAsset");
69   Объявляет — FToolUIAction UIAction;
70   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteReimport)
71   Вызывает InSection.AddMenuEntry("ReimportFont", Label, ToolTip, Icon, UIAction)
```

<a id="sym-169989"></a>

## UAssetDefinition_Font::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Font.h, строка 17 · function

```
FText UAssetDefinition_Font::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_Font", "Font". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_Font", "Font")
```

<a id="sym-169990"></a>

## UAssetDefinition_Font::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Font.h, строка 18 · function

```
FLinearColor UAssetDefinition_Font::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(128,128,64))
```

<a id="sym-169991"></a>

## UAssetDefinition_Font::GetAssetClass

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Font.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_Font::GetAssetClass() const
```

Возвращает результат UFont::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UFont::StaticClass()
```

<a id="sym-169992"></a>

## UAssetDefinition_Font::GetAssetCategories

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Font.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_Font::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::UI, NSLOCTEXT("AssetDefinition", "Font_SubMenu", "Font"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-169993"></a>

## UAssetDefinition_Font::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_Font.h, строка 26 · prototype

```
EAssetCommandResult UAssetDefinition_Font::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0170.md#sym-169984)

<a id="sym-169994"></a>

## UAssetDefinition_FontFace::OpenAssets

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_FontFace.cpp, строка 18 · function

```
EAssetCommandResult UAssetDefinition_FontFace::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 18–31

```
21 Объявляет — IFontEditorModule* FontEditorModule = &FModuleManager::LoadModuleChecked<IFontEditorModule>("FontEditor");
25 Перебор — for (UFontFace* FontFace : OpenArgs.LoadObjects<UFontFace>())
27   Вызывает FontEditorModule->CreateFontFaceEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, FontFace)
30 Возвращает EAssetCommandResult::Handled
```

<a id="sym-169995"></a>

## MenuExtension_FontFace::ExecuteReimport

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_FontFace.cpp, строка 38 · function

```
void MenuExtension_FontFace::ExecuteReimport(const FToolMenuContext & InContext)
```

AST · строки 38–50

```
40 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
41 Перебор — for (UFontFace* Font : Context->LoadSelectedObjects<UFontFace>())
44   Если (!Font->SourceFilename.IsEmpty())
47     Вызывает FReimportManager::Instance()->Reimport(Font, /*bAskForNewFileIfMissing=*/false)
```

<a id="sym-169996"></a>

## MenuExtension_FontFace::__anon3e322e760102

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_FontFace.cpp, строка 52 · function

```
MenuExtension_FontFace::__anon3e322e760102
```

Лямбда AST · строки 52–80

```
52 Захват лямбды — []
53 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UFontFace::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { // TODO NDarnell Having reimporting as a right click option for something like fonts is probably a // bit much, I think for something more complex that isn't always re-importable maybe they shouldn't // be right click options. Though...I mean shouldn't even online fonts be reimportable? They come // from OTF and TTF files...those things *can* be reloaded. // Also why do we even bother with this when we have IsImportable Asset()? // TODO Investigate, see if anyone remembers. const TAttribute<FText> Label = LOCTEXT("ReimportFontLabel", "Reimport"); const TAttribute<FText> ToolTip = LOCTEXT("ReimportFontTooltip", "Reimport the selected font(s)."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.ReimportAsset"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteReimport); InSection.AddMenuEntry("ReimportFont", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-169997"></a>

## MenuExtension_FontFace::__anon3e322e760102::__anon3e322e760202

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_FontFace.cpp, строка 54 · function

```
MenuExtension_FontFace::__anon3e322e760102::__anon3e322e760202()
```

Лямбда AST · строки 54–79

```
53 Захват лямбды — []
55 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
56 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UFontFace::StaticClass());
58 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
59 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { // TODO NDarnell Having reimporting as a right click option for something like fonts is probably a // bit much, I think for something more complex that isn't always re-importable maybe they shouldn't // be right click options. Though...I mean shouldn't even online fonts be reimportable? They come // from OTF and TTF files...those things *can* be reloaded. // Also why do we even bother with this when we have IsImportable Asset()? // TODO Investigate, see if anyone remembers. const TAttribute<FText> Label = LOCTEXT("ReimportFontLabel", "Reimport"); const TAttribute<FText> ToolTip = LOCTEXT("ReimportFontTooltip", "Reimport the selected font(s)."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.ReimportAsset"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteReimport); InSection.AddMenuEntry("ReimportFont", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-169998"></a>

## MenuExtension_FontFace::__anon3e322e760102::__anon3e322e760202::__anon3e322e760302

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_FontFace.cpp, строка 60 · function

```
MenuExtension_FontFace::__anon3e322e760102::__anon3e322e760202::__anon3e322e760302(FToolMenuSection& InSection)
```

Лямбда AST · строки 60–78

```
59 Захват лямбды — []
61 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
70   Объявляет — const TAttribute<FText> Label = LOCTEXT("ReimportFontLabel", "Reimport");
71   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ReimportFontTooltip", "Reimport the selected font(s).");
72   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.ReimportAsset");
74   Объявляет — FToolUIAction UIAction;
75   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteReimport)
76   Вызывает InSection.AddMenuEntry("ReimportFont", Label, ToolTip, Icon, UIAction)
```

<a id="sym-169999"></a>

## UAssetDefinition_FontFace::GetAssetDisplayName

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_FontFace.h, строка 17 · function

```
FText UAssetDefinition_FontFace::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_FontFace", "Font Face". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_FontFace", "Font Face")
```

<a id="sym-170000"></a>

## UAssetDefinition_FontFace::GetAssetColor

Plugins/Editor/EngineAssetDefinitions/Source/Private/AssetDefinition_FontFace.h, строка 18 · function

```
FLinearColor UAssetDefinition_FontFace::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(184,184,112))
```


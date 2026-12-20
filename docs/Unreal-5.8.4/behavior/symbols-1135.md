# Записи 1134001–1135000

[По модулям](README.md) · [Предыдущий том](symbols-1134.md) · [Следующий том](symbols-1136.md)

<a id="sym-1134001"></a>

## FAutomationEditorCommonUtils::GetAssetDataFromPackagePath

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 618 · function

```
FAssetData FAutomationEditorCommonUtils::GetAssetDataFromPackagePath(const FString & PackagePath)
```

AST · строки 618–628

```
620 Объявляет — FString AssetPath = FAutomationEditorCommonUtils::ConvertPackagePathToAssetPath(PackagePath);
621 Если (AssetPath.Len() > 0)
623   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
624   Возвращает AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(AssetPath))
627 Возвращает FAssetData()
```

<a id="sym-1134002"></a>

## FAutomationEditorCommonUtils::CollectTestsByClass

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 637 · function

```
void FAutomationEditorCommonUtils::CollectTestsByClass(UClass * Class,TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands)
```

AST · строки 637–662

```
639 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
640 Объявляет — TArray<FAssetData> ObjectList;
641 Вызывает AssetRegistryModule.Get().GetAssetsByClass(Class->GetClassPathName(), ObjectList)
643 Цикл — for (TObjectIterator<UClass> AllClassesIt; AllClassesIt; ++AllClassesIt)
645   Объявляет — UClass* ClassList = *AllClassesIt;
646   Объявляет — FName ClassName = ClassList->GetFName();
649 Цикл — for (auto ObjIter = ObjectList.CreateConstIterator(); ObjIter; ++ObjIter)
651   Объявляет — const FAssetData& Asset = *ObjIter;
652   Объявляет — FString Filename = Asset.GetObjectPathString();
654   Записывает в Filename значение FPackageName::LongPackageNameToFilename(Filename)
655   Если (FAutomationTestFramework::Get().ShouldTestContent(Filename))
657     Объявляет — FString BeautifiedFilename = Asset.AssetName.ToString();
658     Вызывает OutBeautifiedNames.Add(BeautifiedFilename)
659     Вызывает OutTestCommands.Add(Asset.GetObjectPathString())
```

<a id="sym-1134003"></a>

## FAutomationEditorCommonUtils::CollectGameContentTestsByClass

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 668 · function

```
void FAutomationEditorCommonUtils::CollectGameContentTestsByClass(UClass * Class,bool bRecursiveClass,TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands)
```

AST · строки 668–705

```
671 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
674 Объявляет — TArray<FAssetData> ObjectList;
675 Объявляет — FARFilter AssetFilter;
679 Вызывает AssetFilter.ClassPaths.Add(Class->GetClassPathName())
683 Записывает в AssetFilter.bRecursiveClasses значение bRecursiveClass
684 Записывает в AssetFilter.bRecursivePaths значение true
685 Вызывает AssetRegistryModule.Get().GetAssets(AssetFilter, ObjectList)
688 Цикл — for (auto ObjIter = ObjectList.CreateConstIterator(); ObjIter; ++ObjIter)
690   Объявляет — const FAssetData& Asset = *ObjIter;
691   Объявляет — FString Filename = Asset.GetObjectPathString();
693   Если (Filename.StartsWith("/Game"))
696     Записывает в Filename значение FPackageName::LongPackageNameToFilename(Filename)
697     Если (FAutomationTestFramework::Get().ShouldTestContent(Filename))
699       Объявляет — FString BeautifiedFilename = Asset.AssetName.ToString();
700       Вызывает OutBeautifiedNames.Add(BeautifiedFilename)
701       Вызывает OutTestCommands.Add(Asset.GetObjectPathString())
```

<a id="sym-1134004"></a>

## FAutomationEditorCommonUtils::LoadMap

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 707 · function

```
void FAutomationEditorCommonUtils::LoadMap(const FString & MapName)
```

AST · строки 707–712

```
709 Объявляет — bool bLoadAsTemplate = false;
710 Объявляет — bool bShowProgress = false;
711 Вызывает FEditorFileUtils::LoadMap(MapName, bLoadAsTemplate, bShowProgress)
```

<a id="sym-1134005"></a>

## FAutomationEditorCommonUtils::RunPIE

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 714 · function

```
void FAutomationEditorCommonUtils::RunPIE(float PIEDuration)
```

AST · строки 714–729

```
716 Объявляет — bool bInSimulateInEditor = true;
718 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FStartPIECommand(true))
719 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitLatentCommand(PIEDuration))
720 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEndPlayMapCommand())
723 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitLatentCommand(1.0f))
726 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FStartPIECommand(false))
727 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitLatentCommand(PIEDuration))
728 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEndPlayMapCommand())
```

<a id="sym-1134006"></a>

## FAutomationEditorCommonUtils::CollectGameContentTests

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 735 · function

```
void FAutomationEditorCommonUtils::CollectGameContentTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands)
```

AST · строки 735–776

```
738 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
741 Объявляет — TArray<FAssetData> ObjectList;
742 Объявляет — FARFilter AssetFilter;
745 Вызывает AssetFilter.PackagePaths.Add("/Game")
746 Записывает в AssetFilter.bRecursiveClasses значение true
747 Записывает в AssetFilter.bRecursivePaths значение true
748 Вызывает AssetRegistryModule.Get().GetAssets(AssetFilter, ObjectList)
751 Цикл — for (auto ObjIter = ObjectList.CreateConstIterator(); ObjIter; ++ObjIter)
753   Объявляет — const FAssetData& Asset = *ObjIter;
754   Если (Asset.GetClass() == nullptr)
757     Вызывает UE_LOGF(LogAutomationEditorCommon, Warning, "GetClass for %ls (%ls) returned nullptr. Asset ignored", *Asset.AssetName.ToString(), *Asset.GetObjectPathString())
759   Иначе
761     Объявляет — FString Filename = Asset.GetObjectPathString();
763     Если (Filename.StartsWith("/Game"))
766       Записывает в Filename значение FPackageName::LongPackageNameToFilename(Filename)
767       Если (FAutomationTestFramework::Get().ShouldTestContent(Filename))
769         Объявляет — FString BeautifiedFilename = FString::Printf(TEXT("%s.%s"), *Asset.AssetClassPath.ToString(), *Asset.AssetName.ToString());
770         Вызывает OutBeautifiedNames.Add(BeautifiedFilename)
771         Вызывает OutTestCommands.Add(Asset.GetObjectPathString())
```

<a id="sym-1134007"></a>

## FUndoRedoCommand::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 790 · function

```
bool FUndoRedoCommand::Update()
```

AST · строки 790–804

```
792 Если ( bUndo == true )
795   Вызывает GEditor->UndoTransaction()
797 Иначе
800   Вызывает GEditor->RedoTransaction()
803 Возвращает true
```

<a id="sym-1134008"></a>

## FOpenEditorForAssetCommand::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 809 · function

```
bool FOpenEditorForAssetCommand::Update()
```

AST · строки 809–838

```
811 Объявляет — UObject* Object = StaticLoadObject(UObject::StaticClass(), NULL, *AssetName);
812 Если ( Object )
815   Объявляет — TWeakObjectPtr<UObject> WeakObject = Object;
817   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Object)
820   Если (!WeakObject.IsValid() && !AssetName.IsEmpty())
822     Записывает в Object значение FindObject<UObject>(nullptr, *AssetName)
826   Если ( GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(Object, true) != NULL )
828     Вызывает UE_LOGF(LogEditorAutomationTests, Log, "Verified asset editor for: %ls.", *AssetName)
829     Вызывает UE_LOGF(LogEditorAutomationTests, Display, "The editor successfully loaded for: %ls.", *AssetName)
830     Возвращает true
833 Иначе
835   Вызывает UE_LOGF(LogEditorAutomationTests, Error, "Failed to find object: %ls.", *AssetName)
837 Возвращает true
```

<a id="sym-1134009"></a>

## FCloseAllAssetEditorsCommand::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 843 · function

```
bool FCloseAllAssetEditorsCommand::Update()
```

AST · строки 843–857

```
845 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllAssetEditors()
848 Если ( GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->GetAllEditedAssets().Num() >= 1 )
850   Вызывает UE_LOGF(LogEditorAutomationTests, Warning, "Not all of the editors were closed.")
851   Возвращает true
854 Вызывает UE_LOGF(LogEditorAutomationTests, Log, "Verified asset editors were closed")
855 Вызывает UE_LOGF(LogEditorAutomationTests, Display, "The asset editors closed successfully")
856 Возвращает true
```

<a id="sym-1134010"></a>

## FStartPIECommand::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 862 · function

```
bool FStartPIECommand::Update()
```

AST · строки 862–881

```
864 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
866 Объявляет — FRequestPlaySessionParams Params;
867 Записывает в Params.DestinationSlateViewport значение LevelEditorModule.GetFirstActiveViewport()
868 Если (bSimulateInEditor)
870   Записывает в Params.WorldType значение EPlaySessionWorldType::SimulateInEditor
874 Если (GUnrealEd->CheckForPlayerStart() == nullptr)
876   Вызывает FAutomationEditorCommonUtils::SetPlaySessionStartToActiveViewport(Params)
879 Вызывает GUnrealEd->RequestPlaySession(Params)
880 Возвращает true
```

<a id="sym-1134011"></a>

## FEndPlayMapCommand::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 886 · function

```
bool FEndPlayMapCommand::Update()
```

AST · строки 886–890

```
888 Вызывает GUnrealEd->RequestEndPlayMap()
889 Возвращает true
```

<a id="sym-1134012"></a>

## FEditorLoadMap::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 895 · function

```
bool FEditorLoadMap::Update()
```

AST · строки 895–921

```
898 Объявляет — FString ShortMapName = FPaths::GetBaseFilename(MapName);
901 Объявляет — double MapLoadStartTime = FPlatformTime::Seconds();
904 Вызывает FAutomationEditorCommonUtils::LoadMap(MapName)
907 Объявляет — double MapLoadTime = FPlatformTime::Seconds() - MapLoadStartTime;
910 Объявляет — const IMainFrameModule& MainFrameModule = FModuleManager::GetModuleChecked< IMainFrameModule >("MainFrame");
911 Объявляет — FString LoadedMapName = MainFrameModule.GetLoadedLevelName();
913 Вызывает UE_LOGF(LogEditorAutomationTests, Log, "%ls has been loaded.", *ShortMapName)
916 Вызывает FAutomationEditorCommonUtils::WriteToTextFile(TEXT("Performance"), LoadedMapName, TEXT("RAWMapLoadTime.txt"), MapLoadTime, TEXT(","))
918 Вызывает UE_LOGF(LogEditorAutomationTests, Display, "%ls took %.3f to load.", *LoadedMapName, MapLoadTime)
920 Возвращает true
```

<a id="sym-1134013"></a>

## FWaitForShadersToFinishCompiling::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 926 · function

```
bool FWaitForShadersToFinishCompiling::Update()
```

AST · строки 926–974

```
928 Объявляет — static double TimeShadersFinishedCompiling = 0;
929 Объявляет — static double LastReportTime = FPlatformTime::Seconds();
930 Объявляет — const double TimeToWaitForJobs = 2.0;
932 Объявляет — bool ShadersCompiling = GShaderCompilingManager && GShaderCompilingManager->IsCompiling();
933 Объявляет — bool TexturesCompiling = FTextureCompilingManager::Get().GetNumRemainingTextures() > 0;
935 Объявляет — double TimeNow = FPlatformTime::Seconds();
937 Если (ShadersCompiling || TexturesCompiling)
939   Если (TimeNow - LastReportTime > 5.0)
941     Записывает в LastReportTime значение TimeNow
943     Если (ShadersCompiling)
945       Вызывает UE_LOGF(LogEditorAutomationTests, Log, "Waiting for %i shaders to finish.", GShaderCompilingManager->GetNumRemainingJobs() + GShaderCompilingManager->GetNumPendingJobs())
948     Если (TexturesCompiling)
950       Вызывает UE_LOGF(LogEditorAutomationTests, Log, "Waiting for %i texures to finish.", FTextureCompilingManager::Get().GetNumRemainingTextures())
954   Записывает в TimeShadersFinishedCompiling значение 0
956   Возвращает false
960 Если (TimeShadersFinishedCompiling == 0)
962   Записывает в TimeShadersFinishedCompiling значение FPlatformTime::Seconds()
965 Если (FPlatformTime::Seconds() - TimeShadersFinishedCompiling < TimeToWaitForJobs)
967   Возвращает false
971 Вызывает GShaderCompilingManager->FinishAllCompilation()
972 Вызывает UE_LOGF(LogEditorAutomationTests, Log, "Done waiting for shaders to finish.")
973 Возвращает true
```

<a id="sym-1134014"></a>

## FChangeViewportToFirstAvailableBookmarkCommand::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 979 · function

```
bool FChangeViewportToFirstAvailableBookmarkCommand::Update()
```

AST · строки 979–1000

```
981 Объявляет — uint32 ViewportIndex = 0;
983 Вызывает UE_LOGF(LogEditorAutomationTests, Log, "Attempting to change the editor viewports view to the first set bookmark.")
986 Перебор — for (FLevelEditorViewportClient* ViewportClient : GEditor->GetLevelViewportClients())
988   Объявляет — const uint32 NumberOfBookmarks = IBookmarkTypeTools::Get().GetMaxNumberOfBookmarks(ViewportClient);
989   Цикл — for ( ViewportIndex = 0; ViewportIndex <= NumberOfBookmarks; ViewportIndex++ )
991     Если (IBookmarkTypeTools::Get().CheckBookmark(ViewportIndex, ViewportClient) )
993       Вызывает UE_LOGF(LogEditorAutomationTests, VeryVerbose, "Changing a viewport view to the set bookmark %i", ViewportIndex)
994       Вызывает IBookmarkTypeTools::Get().JumpToBookmark(ViewportIndex, TSharedPtr<struct FBookmarkBaseJumpToSettings>(), ViewportClient)
995       Выходит из ближайшего цикла или switch — break;
999 Возвращает true
```

<a id="sym-1134015"></a>

## FAddStaticMeshCommand::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 1005 · function

```
bool FAddStaticMeshCommand::Update()
```

AST с фрагментами · строки 1005–1017

```
1008 Объявляет — UObject* Cube = (UStaticMesh*)StaticLoadObject(UStaticMesh::StaticClass(), NULL, TEXT("/Engine/EngineMeshes/Cube.Cube"), NULL, LOAD_None, NULL);
1010 Объявляет — AStaticMeshActor* StaticMesh = Cast<AStaticMeshActor>(FActorFactoryAssetProxy::AddActorForAsset(Cube));
1011 Вызывает StaticMesh->TeleportTo(FVector(0.0f, 0.0f, 0.0f), FRotator(0, 0, 0))
1012 Вызывает StaticMesh->SetActorRelativeScale3D(FVector(1.0f, 1.0f, 1.0f))
1014 Вызывает UE_LOGF(LogEditorAutomationTests, Log, "Static Mesh cube has been added to 0, 0, 0.")
1016 Возвращает true
```

<a id="sym-1134016"></a>

## FBuildLightingCommand::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 1022 · function

```
bool FBuildLightingCommand::Update()
```

AST · строки 1022–1058

```
1025 Если ( GUsingNullRHI )
1027   Вызывает UE_LOGF(LogEditorAutomationTests, Log, "SKIPPED Build Lighting Step.  You're currently running with -NullRHI.")
1028   Возвращает true
1031 Если ( GUnrealEd->WarnIfLightingBuildIsCurrentlyRunning() )
1033   Вызывает UE_LOGF(LogEditorAutomationTests, Warning, "Lighting is already being built.")
1034   Возвращает true
1037 Объявляет — UWorld* CurrentWorld = GEditor->GetEditorWorldContext().World();
1038 Вызывает GUnrealEd->Exec(CurrentWorld, TEXT("MAP REBUILD"))
1040 Объявляет — FLightingBuildOptions LightingBuildOptions;
1043 Вызывает GConfig->GetBool(TEXT("LightingBuildOptions"), TEXT("OnlyBuildSelected"), LightingBuildOptions.bOnlyBuildSelected, GEditorPerProjectIni)
1044 Вызывает GConfig->GetBool(TEXT("LightingBuildOptions"), TEXT("OnlyBuildCurrentLevel"), LightingBuildOptions.bOnlyBuildCurrentLevel, GEditorPerProjectIni)
1045 Вызывает GConfig->GetBool(TEXT("LightingBuildOptions"), TEXT("OnlyBuildSelectedLevels"), LightingBuildOptions.bOnlyBuildSelectedLevels, GEditorPerProjectIni)
1046 Вызывает GConfig->GetBool(TEXT("LightingBuildOptions"), TEXT("OnlyBuildVisibility"), LightingBuildOptions.bOnlyBuildVisibility, GEditorPerProjectIni)
1047 Вызывает GConfig->GetBool(TEXT("LightingBuildOptions"), TEXT("UseErrorColoring"), LightingBuildOptions.bUseErrorColoring, GEditorPerProjectIni)
1048 Вызывает GConfig->GetBool(TEXT("LightingBuildOptions"), TEXT("ShowLightingBuildInfo"), LightingBuildOptions.bShowLightingBuildInfo, GEditorPerProjectIni)
1049 Объявляет — int32 QualityLevel;
1050 Вызывает GConfig->GetInt(TEXT("LightingBuildOptions"), TEXT("QualityLevel"), QualityLevel, GEditorPerProjectIni)
1051 Записывает в QualityLevel значение FMath::Clamp<int32>(QualityLevel, Quality_Preview, Quality_Production)
1052 Записывает в LightingBuildOptions.QualityLevel значение Quality_Production
1054 Вызывает UE_LOGF(LogEditorAutomationTests, Log, "Building lighting in Production Quality.")
1055 Вызывает GUnrealEd->BuildLighting(LightingBuildOptions)
1057 Возвращает true
```

<a id="sym-1134017"></a>

## FSaveLevelCommand::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 1061 · function

```
bool FSaveLevelCommand::Update()
```

AST · строки 1061–1074

```
1063 Если ( !GUnrealEd->IsLightingBuildCurrentlyExporting() && !GUnrealEd->IsLightingBuildCurrentlyRunning() )
1065   Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
1066   Объявляет — ULevel* Level = World->GetCurrentLevel();
1067   Обновляет MapName операцией += с TEXT("_Copy.umap")
1068   Объявляет — FString TempMapLocation = FPaths::Combine(*FPaths::ProjectContentDir(), TEXT("Maps"), TEXT("Automation_TEMP"), *MapName);
1069   Вызывает FEditorFileUtils::SaveLevel(Level, TempMapLocation)
1071   Возвращает true
1073 Возвращает false
```

<a id="sym-1134018"></a>

## FLaunchOnCommand::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 1076 · function

```
bool FLaunchOnCommand::Update()
```

AST · строки 1076–1091

```
1078 Объявляет — FRequestPlaySessionParams::FLauncherDeviceInfo LaunchedDeviceInfo;
1079 Записывает в LaunchedDeviceInfo.DeviceId значение InLauncherDeviceID
1080 Записывает в LaunchedDeviceInfo.DeviceName значение InLauncherDeviceID.Right(InLauncherDeviceID.Find(TEXT("@")))
1082 Объявляет — FRequestPlaySessionParams Params;
1083 Записывает в Params.LauncherTargetDevice значение LaunchedDeviceInfo
1085 Вызывает GUnrealEd->RequestPlaySession(Params)
1088 Вызывает GUnrealEd->StartQueuedPlaySessionRequest()
1090 Возвращает true
```

<a id="sym-1134019"></a>

## FWaitToFinishCookByTheBookCommand::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 1093 · function

```
bool FWaitToFinishCookByTheBookCommand::Update()
```

AST · строки 1093–1110

```
1095 Если ( !GUnrealEd->CookServer->IsCookByTheBookRunning() )
1097   Если ( GUnrealEd->IsCookByTheBookInEditorFinished() )
1099     Вызывает UE_LOGF(LogEditorAutomationTests, Log, "The cook by the book operation has finished.")
1101   Возвращает true
1103 Иначе
1103   Если ( ( FPlatformTime::Seconds() - StartTime ) == COOK_TIMEOUT )
1105     Вызывает GUnrealEd->CancelCookByTheBookInEditor()
1106     Вызывает UE_LOGF(LogEditorAutomationTests, Error, "It has been an hour or more since the cook has started.")
1107     Возвращает false
1109 Возвращает false
```

<a id="sym-1134020"></a>

## FDeleteDirCommand::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 1112 · function

```
bool FDeleteDirCommand::Update()
```

AST · строки 1112–1120

```
1114 Объявляет — FString FullFolderPath = FPaths::ConvertRelativePathToFull(*InFolderLocation);
1115 Если (IFileManager::Get().DirectoryExists(*FullFolderPath))
1117   Вызывает IFileManager::Get().DeleteDirectory(*FullFolderPath, false, true)
1119 Возвращает true
```

<a id="sym-1134021"></a>

## FWaitToFinishBuildDeployCommand::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 1122 · function

```
bool FWaitToFinishBuildDeployCommand::Update()
```

AST · строки 1122–1135

```
1124 Если (GEditor->LauncherWorker->GetStatus() == ELauncherWorkerStatus::Completed)
1126   Вызывает UE_LOGF(LogEditorAutomationTests, Log, "The build game and deploy operation has finished.")
1127   Возвращает true
1129 Иначе
1129   Если (GEditor->LauncherWorker->GetStatus() == ELauncherWorkerStatus::Canceled || GEditor->LauncherWorker->GetStatus() == ELauncherWorkerStatus::Canceling)
1131     Вызывает UE_LOGF(LogEditorAutomationTests, Warning, "The build was canceled.")
1132     Возвращает true
1134 Возвращает false
```

<a id="sym-1134022"></a>

## FWaitForEditorNavMeshBuildCommand::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 1137 · function

```
bool FWaitForEditorNavMeshBuildCommand::Update()
```

AST · строки 1137–1174

```
1141 Объявляет — const float ConfiguredTimeout = GetDefault<UAutomationTestSettings>()->NavMeshBuildTimeoutSeconds;
1142 Объявляет — const float NavMeshBuildTimeoutSeconds = FMath::Max(ConfiguredTimeout, 1.0f);
1143 Если (ConfiguredTimeout < 1.0f)
1145   Объявляет — static bool bWarnedAboutNavMeshTimeout = false;
1146   Если (!bWarnedAboutNavMeshTimeout)
1148     Записывает в bWarnedAboutNavMeshTimeout значение true
1149     Вызывает UE_LOGF(LogAutomationEditorCommon, Warning, "FWaitForEditorNavMeshBuildCommand: NavMeshBuildTimeoutSeconds is %.1f, which is invalid. Using %.1f instead.", ConfiguredTimeout, NavMeshBuildTimeoutSeconds)
1152 Если (GetCurrentRunTime() > NavMeshBuildTimeoutSeconds)
1154   Вызывает UE_LOGF(LogAutomationEditorCommon, Warning, "FWaitForEditorNavMeshBuildCommand timed out after %.0f seconds waiting for editor navmesh build to complete.", NavMeshBuildTimeoutSeconds)
1155   Возвращает true
1158 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
1160   Если (Context.WorldType == EWorldType::Editor && Context.World())
1162     Объявляет — UNavigationSystemV1* NavigationSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Context.World());
1163     Если (NavigationSys)
1167       Возвращает !NavigationSys->IsNavigationBuildInProgress() && !NavigationSys->HasDirtyAreasQueued()
1169     Выходит из ближайшего цикла или switch — break;
1173 Возвращает true
```

<a id="sym-1134023"></a>

## FStartPIEForAutomationCommand::FStartPIEForAutomationCommand

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 1176 · function

```
FStartPIEForAutomationCommand::FStartPIEForAutomationCommand(FRequestPlaySessionParams InRequestParams)
```

AST · строки 1176–1184

```
1177 Инициализирует — : RequestParams(InRequestParams) , bPIEStarted(false) , bPIEFailed(false) , bSessionRequested(false)
1182 Вызывает FEditorDelegates::PostPIEStarted.AddRaw(this, &FStartPIEForAutomationCommand::OnPostPIEStarted)
1183 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FStartPIEForAutomationCommand::OnEndPIE)
```

<a id="sym-1134024"></a>

## FStartPIEForAutomationCommand::~FStartPIEForAutomationCommand

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 1186 · function

```
FStartPIEForAutomationCommand::~FStartPIEForAutomationCommand()
```

AST · строки 1186–1197

```
1188 Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
1189 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
1193 Если (ULevelEditorPlaySettings* EditorPlaySettings = RequestParams.EditorPlaySettings.Get())
1195   Вызывает EditorPlaySettings->RemoveFromRoot()
```

<a id="sym-1134025"></a>

## FStartPIEForAutomationCommand::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 1199 · function

```
bool FStartPIEForAutomationCommand::Update()
```

AST · строки 1199–1306

```
1202 Если (!bSessionRequested)
1204   Записывает в bSessionRequested значение true
1205   Вызывает GEditor->RequestPlaySession(RequestParams)
1206   Вызывает GEditor->StartQueuedPlaySessionRequest()
1207   Возвращает false
1210 Объявляет — const float ConfiguredPIETimeout = GetDefault<UAutomationTestSettings>()->PIEStartTimeoutSeconds;
1211 Объявляет — const float TimeoutSeconds = FMath::Max(ConfiguredPIETimeout, 1.0f);
1212 Если (ConfiguredPIETimeout < 1.0f)
1214   Объявляет — static bool bWarnedAboutPIETimeout = false;
1215   Если (!bWarnedAboutPIETimeout)
1217     Записывает в bWarnedAboutPIETimeout значение true
1218     Вызывает UE_LOGF(LogAutomationEditorCommon, Warning, "FStartPIEForAutomationCommand: PIEStartTimeoutSeconds is %.1f, which is invalid. Using %.1f instead.", ConfiguredPIETimeout, TimeoutSeconds)
1226 Если (bPIEStarted)
1229   Если (bPIEFailed)
1231     Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
1233       Вызывает CurrentTest->AddError(TEXT("FStartPIEForAutomationCommand: PIE ended before the world became ready."))
1235     Иначе
1237       Вызывает UE_LOGF(LogAutomationEditorCommon, Error, "FStartPIEForAutomationCommand: PIE ended before the world became ready.")
1239     Возвращает true
1242   Объявляет — UWorld* GameWorld = AutomationCommon::GetAnyGameWorld();
1243   Если (GameWorld && GameWorld->AreActorsInitialized())
1245     Объявляет — AGameStateBase* GameState = GameWorld->GetGameState();
1246     Если (GameState && GameState->HasMatchStarted())
1248       Возвращает true
1253   Если (GetCurrentRunTime() > TimeoutSeconds)
1255     Объявляет — const FText ErrorMsg = FText::Format( FText::FromString(TEXT("FStartPIEForAutomationCommand: world did not become ready after {0} seconds (PIEStartTimeoutSeconds = {1}).")), FText::AsNumber(FMath::RoundToInt(GetCurrentRunTime())), FText::AsNumber(TimeoutSeconds));
1259     Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
1261       Вызывает CurrentTest->AddError(ErrorMsg.ToString())
1263     Иначе
1265       Вызывает UE_LOGF(LogAutomationEditorCommon, Error, "%ls", *ErrorMsg.ToString())
1267     Возвращает true
1270   Возвращает false
1274 Если (bPIEFailed)
1276   Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
1278     Вызывает CurrentTest->AddError(TEXT("FStartPIEForAutomationCommand: PIE failed to start (Blueprint compilation error or other startup failure)."))
1280   Иначе
1282     Вызывает UE_LOGF(LogAutomationEditorCommon, Error, "FStartPIEForAutomationCommand: PIE failed to start (Blueprint compilation error or other startup failure).")
1284   Возвращает true
1288 Если (GetCurrentRunTime() > TimeoutSeconds)
1290   Объявляет — const FText ErrorMsg = FText::Format( FText::FromString(TEXT("FStartPIEForAutomationCommand: PIE did not start after {0} seconds (PIEStartTimeoutSeconds = {1}).")), FText::AsNumber(FMath::RoundToInt(GetCurrentRunTime())), FText::AsNumber(TimeoutSeconds));
1294   Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
1296     Вызывает CurrentTest->AddError(ErrorMsg.ToString())
1298   Иначе
1300     Вызывает UE_LOGF(LogAutomationEditorCommon, Error, "%ls", *ErrorMsg.ToString())
1302   Возвращает true
1305 Возвращает false
```

<a id="sym-1134026"></a>

## FStartPIEForAutomationCommand::OnPostPIEStarted

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 1308 · function

```
void FStartPIEForAutomationCommand::OnPostPIEStarted(const bool bInSimulateInEditor)
```

Выполняет присваивание bPIEStarted из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1308–1311

```
1310 Записывает в bPIEStarted значение true
```

<a id="sym-1134027"></a>

## FStartPIEForAutomationCommand::OnEndPIE

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 1313 · function

```
void FStartPIEForAutomationCommand::OnEndPIE(const bool bInSimulateInEditor)
```

Выполняет присваивание bPIEFailed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1313–1318

```
1317 Записывает в bPIEFailed значение true
```

<a id="sym-1134028"></a>

## EditorAutomationPrivate::GetAnyGameWorld

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 1325 · function

```
UWorld * EditorAutomationPrivate::GetAnyGameWorld()
```

AST · строки 1325–1339

```
1327 Объявляет — UWorld* TestWorld = nullptr;
1328 Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
1329 Перебор — for (const FWorldContext& Context : WorldContexts)
1331   Если (((Context.WorldType == EWorldType::PIE) || (Context.WorldType == EWorldType::Game)) && (Context.World() != NULL))
1333     Записывает в TestWorld значение Context.World()
1334     Выходит из ближайшего цикла или switch — break;
1338 Возвращает TestWorld
```

<a id="sym-1134029"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 1344 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FWaitForSpecifiedPIEMapToEndCommand,FString,MapName)
```

[Одноимённые определения макроса](macros.md#macro-418)

Комментарий исходника

```
agrant-todo: Use the standard version in AutomationCommon.cpp for 4.27
```

<a id="sym-1134030"></a>

## FWaitForSpecifiedPIEMapToEndCommand::Update

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 1346 · function

```
bool FWaitForSpecifiedPIEMapToEndCommand::Update()
```

AST · строки 1346–1366

```
1348 Объявляет — UWorld* TestWorld = EditorAutomationPrivate::GetAnyGameWorld();
1350 Если (!TestWorld)
1352   Возвращает true
1356 Объявляет — FString ShortMapName = FPackageName::GetShortName(MapName);
1357 Записывает в ShortMapName значение FPaths::GetBaseFilename(ShortMapName)
1360 Если (TestWorld->GetName() != ShortMapName)
1362   Возвращает true
1365 Возвращает false
```

<a id="sym-1134031"></a>

## FProjectMapsPIETest::RunTest

Source/Editor/UnrealEd/Private/Tests/AutomationEditorCommon.cpp, строка 1385 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FProjectMapsPIETest,"Project.Maps.PIE",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool FProjectMapsPIETest::RunTest(const FString & Parameters)
```

AST · строки 1385–1504

```
1387 Объявляет — UAutomationTestSettings const* AutomationTestSettings = GetDefault<UAutomationTestSettings>();
1388 Вызывает check(AutomationTestSettings)
1390 Объявляет — TArray<FString> PIEMaps;
1394 Объявляет — const TCHAR* ParsedCmdLine = FCommandLine::Get();
1395 Объявляет — FString ParsedMapName;
1396 Объявляет — bool FirstMapAlreadyLoaded = false;
1399 Если (FParse::Value(FCommandLine::Get(), TEXT("-maps="), ParsedMapName) || FParse::Value(FCommandLine::Get(), TEXT("-map="), ParsedMapName))
1401   Вызывает ParsedMapName.ParseIntoArray(PIEMaps, TEXT("+"), true)
1403   Вызывает UE_LOGF(LogEditorAutomationTests, Display, "Found Maps %ls on command line. PIE Test will use these maps", *ParsedMapName)
1405 Иначе
1405   Если (FParse::Token(ParsedCmdLine, ParsedMapName, false) && ParsedMapName.StartsWith(TEXT("-")) == false)
1408     Объявляет — FString InitialMapName;
1411     Если (FPackageName::SearchForPackageOnDisk(ParsedMapName, NULL, &InitialMapName) && // and it's a valid map file FPaths::GetExtension(InitialMapName, /*bIncludeDot=*/true) == FPackageName::GetMapPackageExtension())
1415       Вызывает PIEMaps.Add(InitialMapName)
1416       Записывает в FirstMapAlreadyLoaded значение true
1417       Вызывает UE_LOGF(LogEditorAutomationTests, Display, "Found Map %ls on command line. PIE Test will be restricted to this map", *InitialMapName)
1422 Если (PIEMaps.Num() == 0)
1425   Если (AutomationTestSettings->MapsToPIETest.Num())
1427     Перебор — for (const FString& Map : AutomationTestSettings->MapsToPIETest)
1429       Вызывает PIEMaps.Add(Map)
1432   Иначе
1435     Вызывает UE_LOGF(LogEditorAutomationTests, Display, "No MapsToPIE or MapsToTest specified in DefaultEngine.ini [/Script/Engine.AutomationTestSettings]. Using GameStartup or EditorStartup Map")
1437     Объявляет — UGameMapsSettings const* MapSettings = GetDefault<UGameMapsSettings>();
1439     Если (MapSettings->EditorStartupMap.IsValid())
1441       Вызывает PIEMaps.Add(MapSettings->EditorStartupMap.GetLongPackageName())
1444     Если (MapSettings->GetGameDefaultMap().Len() && MapSettings->GetGameDefaultMap() != MapSettings->EditorStartupMap.GetLongPackageName())
1446       Вызывает PIEMaps.Add(MapSettings->GetGameDefaultMap())
1452 Если (PIEMaps.Num() == 0)
1454   Вызывает UE_LOGF(LogEditorAutomationTests, Fatal, "No automation or default maps are configured for PIE!")
1458 Объявляет — UEditorPerformanceSettings* Settings = GetMutableDefault<UEditorPerformanceSettings>();
1459 Записывает в Settings->bThrottleCPUWhenNotForeground значение false
1460 Записывает в Settings->bMonitorEditorPerformance значение false
1461 Вызывает Settings->PostEditChange()
1463 Перебор — for (const FString& Map : PIEMaps)
1469   Объявляет — FString MapPackageName = Map;
1471   Если (FPackageName::IsValidObjectPath(Map))
1473     Записывает в MapPackageName значение FPackageName::ObjectPathToPackageName(Map)
1476   Если (!FPackageName::SearchForPackageOnDisk(Map, NULL, &MapPackageName))
1478     Вызывает UE_LOGF(LogEditorAutomationTests, Error, "Couldn't resolve map for PIE test from %ls to valid package name!", *MapPackageName)
1479     Переходит к следующей итерации — continue;
1482   Вызывает UE_LOGF(LogEditorAutomationTests, Display, "Queueing Map %ls for PIE Automation", *MapPackageName)
1484   Вызывает AddCommand(new FEditorAutomationLogCommand(FString::Printf(TEXT("LoadMap-Begin: %s"), *MapPackageName)))
1485   Если (!FirstMapAlreadyLoaded)
1487     Вызывает AddCommand(new FEditorLoadMap(MapPackageName))
1489   Вызывает AddCommand(new FWaitLatentCommand(1.0f))
1490   Вызывает AddCommand(new FEditorAutomationLogCommand(FString::Printf(TEXT("LoadMap-End: %s"), *MapPackageName)))
1491   Вызывает AddCommand(new FEditorAutomationLogCommand(FString::Printf(TEXT("PIE-Begin: %s"), *MapPackageName)))
1492   Вызывает AddCommand(new FStartPIECommand(false))
1493   Вызывает AddCommand(new FWaitForSpecifiedMapToLoadCommand(MapPackageName))
1494   Вызывает AddCommand(new FWaitForInteractiveFrameRate())
1495   Вызывает AddCommand(new FWaitLatentCommand(AutomationTestSettings->PIETestDuration))
1496   Вызывает AddCommand(new FEndPlayMapCommand())
1497   Вызывает AddCommand(new FWaitForSpecifiedPIEMapToEndCommand(MapPackageName))
1498   Вызывает AddCommand(new FEditorAutomationLogCommand(FString::Printf(TEXT("PIE-End: %s"), *MapPackageName)))
1500   Записывает в FirstMapAlreadyLoaded значение false
1503 Возвращает true
```

<a id="sym-1134032"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/Tests/AutomationEditorPromotionCommon.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEditorPromotionTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1134033"></a>

## FEditorPromotionTestUtilities::FindFirstWidgetByClass

Source/Editor/UnrealEd/Private/Tests/AutomationEditorPromotionCommon.cpp, строка 36 · function

```
TSharedPtr<SWidget> FEditorPromotionTestUtilities::FindFirstWidgetByClass(TSharedRef<SWidget> InParent,const FName & InWidgetType)
```

AST · строки 36–53

```
38 Если (InParent->GetType() == InWidgetType)
40   Возвращает InParent
42 Объявляет — FChildren* Children = InParent->GetChildren();
43 Цикл — for (int32 i = 0; i < Children->Num(); ++i)
45   Объявляет — TSharedRef<SWidget> ChildWidget = Children->GetChildAt(i);
46   Объявляет — TSharedPtr<SWidget> FoundWidget = FindFirstWidgetByClass(ChildWidget, InWidgetType);
47   Если (FoundWidget.IsValid())
49     Возвращает FoundWidget
52 Возвращает NULL
```

<a id="sym-1134034"></a>

## FEditorPromotionTestUtilities::GetGamePath

Source/Editor/UnrealEd/Private/Tests/AutomationEditorPromotionCommon.cpp, строка 58 · function

```
FString FEditorPromotionTestUtilities::GetGamePath()
```

Возвращает результат TEXT с аргументами "/Game/BuildPromotionTest". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает TEXT("/Game/BuildPromotionTest")
```

<a id="sym-1134035"></a>

## FEditorPromotionTestUtilities::CreateMaterialFromTexture

Source/Editor/UnrealEd/Private/Tests/AutomationEditorPromotionCommon.cpp, строка 68 · function

```
UMaterial * FEditorPromotionTestUtilities::CreateMaterialFromTexture(UTexture * InTexture)
```

AST · строки 68–92

```
71 Объявляет — UMaterialFactoryNew* Factory = NewObject<UMaterialFactoryNew>();
72 Записывает в Factory->InitialTexture значение InTexture
75 Объявляет — const FString AssetName = FString::Printf(TEXT("%s_Mat"), *InTexture->GetName());
76 Объявляет — const FString PackageName = FEditorPromotionTestUtilities::GetGamePath() + TEXT("/") + AssetName;
77 Объявляет — UPackage* AssetPackage = CreatePackage( *PackageName);
78 Объявляет — EObjectFlags Flags = RF_Public | RF_Standalone;
80 Объявляет — UObject* CreatedAsset = Factory->FactoryCreateNew(UMaterial::StaticClass(), AssetPackage, FName(*AssetName), Flags, NULL, GWarn);
82 Если (CreatedAsset)
85   Вызывает FAssetRegistryModule::AssetCreated(CreatedAsset)
88   Вызывает AssetPackage->MarkPackageDirty()
91 Возвращает Cast<UMaterial>(CreatedAsset)
```

<a id="sym-1134036"></a>

## FEditorPromotionTestUtilities::SetEditorKeybinding

Source/Editor/UnrealEd/Private/Tests/AutomationEditorPromotionCommon.cpp, строка 101 · function

```
bool FEditorPromotionTestUtilities::SetEditorKeybinding(const FString & CommandContext,const FString & Command,const FInputChord & NewChord,const FInputChord & NewAlternateChord)
```

AST · строки 101–115

```
103 Объявляет — TSharedPtr<FUICommandInfo> UICommand = FInputBindingManager::Get().FindCommandInContext(*CommandContext, *Command);
104 Если (UICommand.IsValid())
106   Вызывает UICommand->SetActiveChord(NewChord, EMultipleKeyBindingIndex::Primary)
107   Вызывает UICommand->SetActiveChord(NewAlternateChord, EMultipleKeyBindingIndex::Secondary)
108   Вызывает FInputBindingManager::Get().SaveInputBindings()
109   Возвращает true
111 Иначе
113   Возвращает false
```

<a id="sym-1134037"></a>

## FEditorPromotionTestUtilities::GetEditorKeybinding

Source/Editor/UnrealEd/Private/Tests/AutomationEditorPromotionCommon.cpp, строка 123 · function

```
FInputChord FEditorPromotionTestUtilities::GetEditorKeybinding(const FString & CommandContext,const FString & Command)
```

AST · строки 123–132

```
125 Объявляет — FInputChord Keybinding;
126 Объявляет — TSharedPtr<FUICommandInfo> UICommand = FInputBindingManager::Get().FindCommandInContext(*CommandContext, *Command);
127 Если (UICommand.IsValid())
129   Записывает в Keybinding значение UICommand->GetFirstValidChord().Get()
131 Возвращает Keybinding
```

<a id="sym-1134038"></a>

## FEditorPromotionTestUtilities::GetOrSetUICommand

Source/Editor/UnrealEd/Private/Tests/AutomationEditorPromotionCommon.cpp, строка 140 · function

```
FInputChord FEditorPromotionTestUtilities::GetOrSetUICommand(const FString & Context,const FString & Command)
```

AST · строки 140–153

```
142 Объявляет — FInputChord CurrentChord = GetEditorKeybinding(Context, Command);
145 Если (!CurrentChord.Key.IsValid())
147   Объявляет — FInputChord NewChord(EKeys::J, EModifierKey::Control);
148   Вызывает SetEditorKeybinding(Context, Command, NewChord)
149   Записывает в CurrentChord значение NewChord
152 Возвращает CurrentChord
```

<a id="sym-1134039"></a>

## FEditorPromotionTestUtilities::SendCommandToCurrentEditor

Source/Editor/UnrealEd/Private/Tests/AutomationEditorPromotionCommon.cpp, строка 161 · function

```
void FEditorPromotionTestUtilities::SendCommandToCurrentEditor(const FInputChord & InChord,const FName & WidgetTypeToFocus)
```

AST · строки 161–188

```
163 Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
164 Объявляет — TSharedPtr<SWindow> ParentWindow = MainFrame.GetParentWindow();
165 Если (ParentWindow.IsValid() == false)
167   Вызывает UE_LOGF(LogEditorPromotionTests, Error, "Failed to find main editor window to send commands to.")
168   Завершает вызов без значения
171 Вызывает FSlateApplication::Get().ProcessWindowActivatedEvent(FWindowActivateEvent(FWindowActivateEvent::EA_Activate, ParentWindow.ToSharedRef()))
173 Объявляет — TSharedPtr<SWidget> FocusWidget = FindFirstWidgetByClass(ParentWindow.ToSharedRef(), WidgetTypeToFocus);
174 Если (FocusWidget.IsValid())
176   Вызывает FSlateApplication::Get().SetKeyboardFocus(FocusWidget.ToSharedRef(), EFocusCause::SetDirectly)
179   Объявляет — FModifierKeysState ModifierKeys(InChord.NeedsShift(), false, InChord.NeedsControl(), false, InChord.NeedsAlt(), false, InChord.NeedsCommand(), false, false);
180   Объявляет — FKeyEvent KeyEvent(InChord.Key, ModifierKeys, 0/*UserIndex*/, false, 0, 0);
181   Вызывает FSlateApplication::Get().ProcessKeyDownEvent(KeyEvent)
182   Вызывает FSlateApplication::Get().ProcessKeyUpEvent(KeyEvent)
184 Иначе
```

<a id="sym-1134040"></a>

## FEditorPromotionTestUtilities::GetPropertyByName

Source/Editor/UnrealEd/Private/Tests/AutomationEditorPromotionCommon.cpp, строка 196 · function

```
FString FEditorPromotionTestUtilities::GetPropertyByName(UObject * TargetObject,const FString & InVariableName)
```

AST · строки 196–206

```
198 Объявляет — FProperty* FoundProperty = FindFProperty<FProperty>(TargetObject->GetClass(), *InVariableName);
199 Если (FoundProperty)
201   Объявляет — FString ValueString;
202   Вызывает FoundProperty->ExportTextItem_InContainer(ValueString, TargetObject, NULL, NULL, PPF_None)
203   Возвращает ValueString
205 Возвращает TEXT("")
```

<a id="sym-1134041"></a>

## FEditorPromotionTestUtilities::SetPropertyByName

Source/Editor/UnrealEd/Private/Tests/AutomationEditorPromotionCommon.cpp, строка 215 · function

```
void FEditorPromotionTestUtilities::SetPropertyByName(UObject * TargetObject,const FString & InVariableName,const FString & NewValueString)
```

AST · строки 215–229

```
217 Объявляет — FProperty* FoundProperty = FindFProperty<FProperty>(TargetObject->GetClass(), *InVariableName);
218 Если (FoundProperty)
220   Объявляет — const FScopedTransaction PropertyChanged(LOCTEXT("PropertyChanged", "Object Property Change"));
222   Вызывает TargetObject->Modify()
224   Вызывает TargetObject->PreEditChange(FoundProperty)
225   Вызывает FoundProperty->ImportText_InContainer(*NewValueString, TargetObject, TargetObject, 0)
226   Объявляет — FPropertyChangedEvent PropertyChangedEvent(FoundProperty, EPropertyChangeType::ValueSet);
227   Вызывает TargetObject->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1134042"></a>

## FEditorPromotionTestUtilities::StartPIE

Source/Editor/UnrealEd/Private/Tests/AutomationEditorPromotionCommon.cpp, строка 234 · function

```
void FEditorPromotionTestUtilities::StartPIE(bool bSimulateInEditor)
```

AST · строки 234–247

```
236 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
237 Объявляет — TSharedPtr<class IAssetViewport> ActiveLevelViewport = LevelEditorModule.GetFirstActiveViewport();
239 Объявляет — FRequestPlaySessionParams SessionParams;
240 Записывает в SessionParams.DestinationSlateViewport значение ActiveLevelViewport
241 Если (bSimulateInEditor)
243   Записывает в SessionParams.WorldType значение EPlaySessionWorldType::SimulateInEditor
246 Вызывает GUnrealEd->RequestPlaySession(SessionParams)
```

<a id="sym-1134043"></a>

## FEditorPromotionTestUtilities::EndPIE

Source/Editor/UnrealEd/Private/Tests/AutomationEditorPromotionCommon.cpp, строка 252 · function

```
void FEditorPromotionTestUtilities::EndPIE()
```

Передаёт управление GUnrealEd->RequestEndPlayMap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает GUnrealEd->RequestEndPlayMap()
```

<a id="sym-1134044"></a>

## FEditorPromotionTestUtilities::TakeScreenshot

Source/Editor/UnrealEd/Private/Tests/AutomationEditorPromotionCommon.cpp, строка 262 · function

```
void FEditorPromotionTestUtilities::TakeScreenshot(const FString & ScreenshotName,const FAutomationScreenshotOptions & Options,bool bUseTopWindow)
```

AST · строки 262–320

```
264 Объявляет — TSharedPtr<SWindow> Window;
266 Если (bUseTopWindow)
268   Записывает в Window значение FSlateApplication::Get().GetActiveTopLevelWindow()
270 Иначе
273   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
274   Объявляет — TSharedPtr<SWindow> ParentWindow = MainFrame.GetParentWindow();
275   Если (ParentWindow.IsValid() == false)
277     Вызывает UE_LOGF(LogEditorPromotionTests, Error, "ERROR: Could not find the main editor window.")
278     Завершает вызов без значения
281   Записывает в Window значение ParentWindow
284 Если (Window.IsValid())
286   Объявляет — TSharedRef<SWidget> WindowRef = Window.ToSharedRef();
288   Объявляет — TArray<FColor> OutImageData;
289   Объявляет — FIntVector OutImageSize;
290   Если (FSlateApplication::Get().TakeScreenshot(WindowRef, OutImageData, OutImageSize))
292     Объявляет — FAutomationScreenshotData Data = AutomationCommon::BuildScreenshotData(TEXT("Editor"), TEXT("PromotionTest"), ScreenshotName, OutImageSize.X, OutImageSize.Y);
295     Записывает в Data.bHasComparisonRules значение true
296     Записывает в Data.ToleranceRed значение Options.ToleranceAmount.Red
297     Записывает в Data.ToleranceGreen значение Options.ToleranceAmount.Green
298     Записывает в Data.ToleranceBlue значение Options.ToleranceAmount.Blue
299     Записывает в Data.ToleranceAlpha значение Options.ToleranceAmount.Alpha
300     Записывает в Data.ToleranceMinBrightness значение Options.ToleranceAmount.MinBrightness
301     Записывает в Data.ToleranceMaxBrightness значение Options.ToleranceAmount.MaxBrightness
302     Записывает в Data.bIgnoreAntiAliasing значение Options.bIgnoreAntiAliasing
303     Записывает в Data.bIgnoreColors значение Options.bIgnoreColors
304     Записывает в Data.MaximumLocalError значение Options.MaximumLocalError
305     Записывает в Data.MaximumGlobalError значение Options.MaximumGlobalError
307     Вызывает FAutomationTestFramework::Get().OnScreenshotCaptured().ExecuteIfBound(OutImageData, Data)
310     Если ( GIsAutomationTesting )
316 Иначе
318   Вызывает UE_LOGF(LogEditorPromotionTests, Error, "Failed to find editor window for screenshot (%ls)", *ScreenshotName)
```

<a id="sym-1134045"></a>

## UE::Editor::Tests::END_DEFINE_SPEC

Source/Editor/UnrealEd/Private/Tests/CameraSpeedSettingsTests.cpp, строка 13 · function

```
FCameraSpeedSettingsTextFixture,"Editor.Settings.Camera",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter UE::Editor::Tests::END_DEFINE_SPEC(FCameraSpeedSettingsTextFixture)
```

Границы Ctags · строки 13–67

```
17 Вызывает It("Constrains the current speed with the min and max", [this] { FEditorViewportCameraSpeedSettings Settings; Settings.SetCurrentSpeed(0.0f); AddErrorIfFalse(Settings.GetCurrentSpeed() >= Settings.GetAbsoluteMinSpeed(), TEXT("Setting the current speed below the min speed should constrain it.")); Settings.SetCurrentSpeed(1000000000.0f); AddErrorIfFalse(Settings.GetCurrentSpeed() <= Settings.GetAbsoluteMaxSpeed(), TEXT("Setting the current speed below the min speed should constrain it.")); Settings.SetCurrentSpeed(10.0f); AddErrorIfFalse(Settings.GetCurrentSpeed() == 10.0f, TEXT("Setting the current speed within the min & max should succeed.")); })
31 Вызывает It("Updates UI & Current values when setting speed range", [this] { FEditorViewportCameraSpeedSettings Settings; Settings.SetAbsoluteSpeedRange(4.0f, 10.0f); AddErrorIfFalse(Settings.GetAbsoluteMinSpeed() == 4.0f, TEXT("Setting min speed to a valid value should not fail.")); AddErrorIfFalse(Settings.GetAbsoluteMaxSpeed() == 10.0f, TEXT("Setting max speed to a valid value should not fail.")); AddErrorIfFalse(Settings.GetMinUISpeed() >= Settings.GetAbsoluteMinSpeed(), TEXT("Setting the min speed above min UI should adjust the UI speed.")); AddErrorIfFalse(Settings.GetMaxUISpeed() <= Settings.GetAbsoluteMaxSpeed(), TEXT("Setting the max speed below max UI should adjust the UI speed.")); AddErrorIfFalse(Settings.GetCurrentSpeed() >= Settings.GetAbsoluteMinSpeed(), TEXT("Setting a min speed should adjust the current speed upwards.")); })
43 Вызывает It("Constrains setting the UI speed range to the absolute range", [this] { FEditorViewportCameraSpeedSettings Settings; Settings.SetAbsoluteSpeedRange(4.0f, 10.0f); Settings.SetUISpeedRange(0.0f, 20.0f); AddErrorIfFalse(Settings.GetAbsoluteMinSpeed() == 4.0f, TEXT("Min speed should not change.")); AddErrorIfFalse(Settings.GetAbsoluteMaxSpeed() == 10.0f, TEXT("Max speed should not change.")); AddErrorIfFalse(Settings.GetAbsoluteMinSpeed() == Settings.GetMinUISpeed(), TEXT("Min UI speed is constrained to Min speed.")); AddErrorIfFalse(Settings.GetAbsoluteMaxSpeed() == Settings.GetMaxUISpeed(), TEXT("Max UI speed is constrained to Max speed.")); Settings.SetUISpeedRange(8.0f, 6.0f); AddErrorIfFalse(Settings.GetMinUISpeed() == 6.0f && Settings.GetMaxUISpeed() == 8.0f, TEXT("Swap poorly ordered min & max UI speeds.")); Settings.SetUISpeedRange(20.0f, 20.0f); AddErrorIfFalse(Settings.GetMaxUISpeed() <= Settings.GetAbsoluteMaxSpeed(), TEXT("Max UI speed must be constrained.")); AddErrorIfFalse(Settings.GetMinUISpeed() < Settings.GetMaxUISpeed(), TEXT("The Min UI speed must always be lower than max UI.")); AddErrorIfFalse(Settings.GetMinUISpeed() < Settings.GetAbsoluteMaxSpeed(), TEXT("The Min UI speed must always be lower than max.")); Settings.SetUISpeedRange(2.0f, 2.0f); AddErrorIfFalse(Settings.GetMinUISpeed() >= Settings.GetAbsoluteMinSpeed(), TEXT("Min UI speed must be constrained.")); AddErrorIfFalse(Settings.GetMinUISpeed() < Settings.GetMaxUISpeed(), TEXT("The Min UI speed must always be lower than Max UI.")); AddErrorIfFalse(Settings.GetAbsoluteMinSpeed() < Settings.GetMaxUISpeed(), TEXT("The Max UI speed must always be higher than min.")); })
```

<a id="sym-1134046"></a>

## UE::Editor::Tests::END_DEFINE_SPEC::__anon6c2301150102

Source/Editor/UnrealEd/Private/Tests/CameraSpeedSettingsTests.cpp, строка 18 · function

```
UE::Editor::Tests::END_DEFINE_SPEC::__anon6c2301150102
```

Лямбда AST · строки 18–29

```
17 Захват лямбды — [this]
19 Объявляет — FEditorViewportCameraSpeedSettings Settings;
21 Вызывает Settings.SetCurrentSpeed(0.0f)
22 Вызывает AddErrorIfFalse(Settings.GetCurrentSpeed() >= Settings.GetAbsoluteMinSpeed(), TEXT("Setting the current speed below the min speed should constrain it."))
24 Вызывает Settings.SetCurrentSpeed(1000000000.0f)
25 Вызывает AddErrorIfFalse(Settings.GetCurrentSpeed() <= Settings.GetAbsoluteMaxSpeed(), TEXT("Setting the current speed below the min speed should constrain it."))
27 Вызывает Settings.SetCurrentSpeed(10.0f)
28 Вызывает AddErrorIfFalse(Settings.GetCurrentSpeed() == 10.0f, TEXT("Setting the current speed within the min & max should succeed."))
```

<a id="sym-1134047"></a>

## UE::Editor::Tests::END_DEFINE_SPEC::__anon6c2301150202

Source/Editor/UnrealEd/Private/Tests/CameraSpeedSettingsTests.cpp, строка 32 · function

```
UE::Editor::Tests::END_DEFINE_SPEC::__anon6c2301150202
```

Лямбда AST · строки 32–41

```
31 Захват лямбды — [this]
33 Объявляет — FEditorViewportCameraSpeedSettings Settings;
34 Вызывает Settings.SetAbsoluteSpeedRange(4.0f, 10.0f)
36 Вызывает AddErrorIfFalse(Settings.GetAbsoluteMinSpeed() == 4.0f, TEXT("Setting min speed to a valid value should not fail."))
37 Вызывает AddErrorIfFalse(Settings.GetAbsoluteMaxSpeed() == 10.0f, TEXT("Setting max speed to a valid value should not fail."))
38 Вызывает AddErrorIfFalse(Settings.GetMinUISpeed() >= Settings.GetAbsoluteMinSpeed(), TEXT("Setting the min speed above min UI should adjust the UI speed."))
39 Вызывает AddErrorIfFalse(Settings.GetMaxUISpeed() <= Settings.GetAbsoluteMaxSpeed(), TEXT("Setting the max speed below max UI should adjust the UI speed."))
40 Вызывает AddErrorIfFalse(Settings.GetCurrentSpeed() >= Settings.GetAbsoluteMinSpeed(), TEXT("Setting a min speed should adjust the current speed upwards."))
```

<a id="sym-1134048"></a>

## UE::Editor::Tests::END_DEFINE_SPEC::__anon6c2301150302

Source/Editor/UnrealEd/Private/Tests/CameraSpeedSettingsTests.cpp, строка 44 · function

```
UE::Editor::Tests::END_DEFINE_SPEC::__anon6c2301150302
```

Лямбда AST · строки 44–66

```
43 Захват лямбды — [this]
45 Объявляет — FEditorViewportCameraSpeedSettings Settings;
46 Вызывает Settings.SetAbsoluteSpeedRange(4.0f, 10.0f)
47 Вызывает Settings.SetUISpeedRange(0.0f, 20.0f)
49 Вызывает AddErrorIfFalse(Settings.GetAbsoluteMinSpeed() == 4.0f, TEXT("Min speed should not change."))
50 Вызывает AddErrorIfFalse(Settings.GetAbsoluteMaxSpeed() == 10.0f, TEXT("Max speed should not change."))
51 Вызывает AddErrorIfFalse(Settings.GetAbsoluteMinSpeed() == Settings.GetMinUISpeed(), TEXT("Min UI speed is constrained to Min speed."))
52 Вызывает AddErrorIfFalse(Settings.GetAbsoluteMaxSpeed() == Settings.GetMaxUISpeed(), TEXT("Max UI speed is constrained to Max speed."))
54 Вызывает Settings.SetUISpeedRange(8.0f, 6.0f)
55 Вызывает AddErrorIfFalse(Settings.GetMinUISpeed() == 6.0f && Settings.GetMaxUISpeed() == 8.0f, TEXT("Swap poorly ordered min & max UI speeds."))
57 Вызывает Settings.SetUISpeedRange(20.0f, 20.0f)
58 Вызывает AddErrorIfFalse(Settings.GetMaxUISpeed() <= Settings.GetAbsoluteMaxSpeed(), TEXT("Max UI speed must be constrained."))
59 Вызывает AddErrorIfFalse(Settings.GetMinUISpeed() < Settings.GetMaxUISpeed(), TEXT("The Min UI speed must always be lower than max UI."))
60 Вызывает AddErrorIfFalse(Settings.GetMinUISpeed() < Settings.GetAbsoluteMaxSpeed(), TEXT("The Min UI speed must always be lower than max."))
62 Вызывает Settings.SetUISpeedRange(2.0f, 2.0f)
63 Вызывает AddErrorIfFalse(Settings.GetMinUISpeed() >= Settings.GetAbsoluteMinSpeed(), TEXT("Min UI speed must be constrained."))
64 Вызывает AddErrorIfFalse(Settings.GetMinUISpeed() < Settings.GetMaxUISpeed(), TEXT("The Min UI speed must always be lower than Max UI."))
65 Вызывает AddErrorIfFalse(Settings.GetAbsoluteMinSpeed() < Settings.GetMaxUISpeed(), TEXT("The Max UI speed must always be higher than min."))
```

<a id="sym-1134049"></a>

## FChunkDependencyHighestSharedTest::RunTest

Source/Editor/UnrealEd/Private/Tests/ChunkDependencyTests.cpp, строка 12 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FChunkDependencyHighestSharedTest,"System.Core.ChunkDependency.HighestSharedChunk",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FChunkDependencyHighestSharedTest::RunTest(const FString & Parameters)
```

AST · строки 12–49

```
14 Объявляет — UChunkDependencyInfo* ChunkDependencyInfo = NewObject<UChunkDependencyInfo>();
15 Вызывает ChunkDependencyInfo->DependencyArray.Empty()
16 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(5, 0))
17 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(10, 0))
18 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(20, 0))
19 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(30, 20))
20 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(40, 20))
21 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(50, 20))
22 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(60, 40))
23 Вызывает ChunkDependencyInfo->BuildChunkDependencyGraph(60)
32 Вызывает UTEST_EQUAL(TEXT("Invalid"), ChunkDependencyInfo->FindHighestSharedChunk({INDEX_NONE}), INDEX_NONE)
33 Вызывает UTEST_EQUAL(TEXT("Non existent"), ChunkDependencyInfo->FindHighestSharedChunk({100}), INDEX_NONE)
34 Вызывает UTEST_EQUAL(TEXT("Partial Invalid"), ChunkDependencyInfo->FindHighestSharedChunk({0, INDEX_NONE}), INDEX_NONE)
35 Вызывает UTEST_EQUAL(TEXT("Empty"), ChunkDependencyInfo->FindHighestSharedChunk({}), INDEX_NONE)
36 Вызывает UTEST_EQUAL(TEXT("Single"), ChunkDependencyInfo->FindHighestSharedChunk({ 10 }), 10)
37 Вызывает UTEST_EQUAL(TEXT("Duplicate"), ChunkDependencyInfo->FindHighestSharedChunk({ 10, 10 }), 10)
38 Вызывает UTEST_EQUAL(TEXT("Two leaf nodes are able to find a parent"), ChunkDependencyInfo->FindHighestSharedChunk({ 5, 10 }), 0)
39 Вызывает UTEST_EQUAL(TEXT("Non leaf nodes are able to find a parent"), ChunkDependencyInfo->FindHighestSharedChunk({ 10, 20 }), 0)
40 Вызывает UTEST_EQUAL(TEXT("Parent and Leaf results in parent"), ChunkDependencyInfo->FindHighestSharedChunk({ 20, 30 }), 20)
41 Вызывает UTEST_EQUAL(TEXT("separatend leaves find parent"), ChunkDependencyInfo->FindHighestSharedChunk({ 30, 60 }), 20)
42 Вызывает UTEST_EQUAL(TEXT("Complex parent"), ChunkDependencyInfo->FindHighestSharedChunk({ 30, 40, 60 }), 20)
43 Вызывает UTEST_EQUAL(TEXT("(20, 40, 60) = 20"), ChunkDependencyInfo->FindHighestSharedChunk({ 20, 40, 60 }), 20)
44 Вызывает UTEST_EQUAL(TEXT("(20, 40, 30) = 20"), ChunkDependencyInfo->FindHighestSharedChunk({ 20, 40, 30 }), 20)
45 Вызывает UTEST_EQUAL(TEXT("(40, 60) = 40"), ChunkDependencyInfo->FindHighestSharedChunk({ 40, 60 }), 40)
46 Вызывает UTEST_EQUAL(TEXT("(5, 60) = 0"), ChunkDependencyInfo->FindHighestSharedChunk({ 5, 60 }), 0)
47 Вызывает UTEST_EQUAL(TEXT("(0, 5) = 0"), ChunkDependencyInfo->FindHighestSharedChunk({ 0, 5 }), 0)
48 Возвращает true
```

<a id="sym-1134050"></a>

## FChunkDependencyMultipleParentTest::RunTest

Source/Editor/UnrealEd/Private/Tests/ChunkDependencyTests.cpp, строка 58 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FChunkDependencyMultipleParentTest,"System.Core.ChunkDependency.MultipleParent",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FChunkDependencyMultipleParentTest::RunTest(const FString & Parameters)
```

AST · строки 58–94

```
60 Объявляет — UChunkDependencyInfo* ChunkDependencyInfo = NewObject<UChunkDependencyInfo>();
61 Вызывает ChunkDependencyInfo->DependencyArray.Empty()
62 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(5, 0))
63 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(10, 0))
64 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(20, 0))
65 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(30, 20))
66 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(40, 20))
67 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(50, 20))
68 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(60, 40))
69 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(60, 30))
70 Вызывает ChunkDependencyInfo->BuildChunkDependencyGraph(60)
80 Вызывает UTEST_EQUAL(TEXT("Single"), ChunkDependencyInfo->FindHighestSharedChunk({ 10 }), 10)
81 Вызывает UTEST_EQUAL(TEXT("Duplicate"), ChunkDependencyInfo->FindHighestSharedChunk({ 10, 10 }), 10)
82 Вызывает UTEST_EQUAL(TEXT("Two leaf nodes are able to find a parent"), ChunkDependencyInfo->FindHighestSharedChunk({ 5, 10 }), 0)
83 Вызывает UTEST_EQUAL(TEXT("Non leaf nodes are able to find a parent"), ChunkDependencyInfo->FindHighestSharedChunk({ 10, 20 }), 0)
84 Вызывает UTEST_EQUAL(TEXT("Parent and Leaf results in parent"), ChunkDependencyInfo->FindHighestSharedChunk({ 20, 30 }), 20)
85 Вызывает UTEST_EQUAL(TEXT("separatend leaves find parent"), ChunkDependencyInfo->FindHighestSharedChunk({ 30, 60 }), 20)
86 Вызывает UTEST_EQUAL(TEXT("Complex parent"), ChunkDependencyInfo->FindHighestSharedChunk({ 30, 40, 60 }), 20)
87 Вызывает UTEST_EQUAL(TEXT("(20, 40, 60) = 20"), ChunkDependencyInfo->FindHighestSharedChunk({ 20, 40, 60 }), 20)
88 Вызывает UTEST_EQUAL(TEXT("(20, 40, 30) = 20"), ChunkDependencyInfo->FindHighestSharedChunk({ 20, 40, 30 }), 20)
89 Вызывает UTEST_EQUAL(TEXT("(40, 60) = 40"), ChunkDependencyInfo->FindHighestSharedChunk({ 40, 60 }), 40)
90 Вызывает UTEST_EQUAL(TEXT("(30, 40, 60) = 20"), ChunkDependencyInfo->FindHighestSharedChunk({ 30, 40, 60 }), 20)
91 Вызывает UTEST_EQUAL(TEXT("(30, 60) = 20 - multiple parents not supported."), ChunkDependencyInfo->FindHighestSharedChunk({ 30, 60 }), 20)
92 Вызывает UTEST_EQUAL(TEXT("(10, 60) = 0"), ChunkDependencyInfo->FindHighestSharedChunk({ 10, 60 }), 0)
93 Возвращает true
```

<a id="sym-1134051"></a>

## FChunkDependencyCycleTest::RunTest

Source/Editor/UnrealEd/Private/Tests/ChunkDependencyTests.cpp, строка 99 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FChunkDependencyCycleTest,"System.Core.ChunkDependency.Cycle",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FChunkDependencyCycleTest::RunTest(const FString & Parameters)
```

AST · строки 99–128

```
101 Объявляет — UChunkDependencyInfo* ChunkDependencyInfo = NewObject<UChunkDependencyInfo>();
102 Вызывает ChunkDependencyInfo->DependencyArray.Empty()
103 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(5, 0))
104 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(10, 0))
105 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(20, 0))
106 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(30, 20))
107 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(40, 20))
108 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(60, 40))
109 Вызывает ChunkDependencyInfo->DependencyArray.Add(FChunkDependency(60, 20))
110 Вызывает ChunkDependencyInfo->BuildChunkDependencyGraph(60)
121 Вызывает UTEST_EQUAL(TEXT("Two leaf nodes are able to find a parent"), ChunkDependencyInfo->FindHighestSharedChunk({ 5, 10 }), 0)
122 Вызывает UTEST_EQUAL(TEXT("separatend leaves find parent"), ChunkDependencyInfo->FindHighestSharedChunk({ 30, 60 }), 20)
123 Вызывает UTEST_EQUAL(TEXT("Complex parent"), ChunkDependencyInfo->FindHighestSharedChunk({ 30, 40, 60 }), 20)
124 Вызывает UTEST_EQUAL(TEXT("(20, 40, 60) = 20"), ChunkDependencyInfo->FindHighestSharedChunk({ 20, 40, 60 }), 20)
125 Вызывает UTEST_EQUAL(TEXT("(20, 60) = 20"), ChunkDependencyInfo->FindHighestSharedChunk({ 20, 60 }), 20)
126 Вызывает UTEST_EQUAL(TEXT("(40, 60) = 40"), ChunkDependencyInfo->FindHighestSharedChunk({ 40, 60 }), 40)
127 Возвращает true
```

<a id="sym-1134052"></a>

## UE::DiffWriter::Tests::FBasicDiffState::Serialize

Source/Editor/UnrealEd/Private/Tests/DiffWriterArchiveTests.cpp, строка 22 · function

```
FORCENOINLINE void UE::DiffWriter::Tests::FBasicDiffState::Serialize(FArchive & Ar)
```

AST · строки 22–27

```
24 Операция — Ar << FirstParam
25 Операция — Ar << SecondParam
26 Операция — Ar << ThirdParam
```

<a id="sym-1134053"></a>

## UE::DiffWriter::Tests::ToPackageData

Source/Editor/UnrealEd/Private/Tests/DiffWriterArchiveTests.cpp, строка 30 · function

```
ICookedPackageWriter::FPreviousCookedBytesData UE::DiffWriter::Tests::ToPackageData(FLargeMemoryWriter & Ar)
```

AST · строки 30–38

```
32 Объявляет — int64 Size = Ar.TotalSize();
33 Возвращает ICookedPackageWriter::FPreviousCookedBytesData { TUniquePtr<uint8, ICookedPackageWriter::FDeleteByFree>(Ar.ReleaseOwnership()), Size, 0 /* HeaderSize */, 0 /* StartOffset */ }
```

<a id="sym-1134054"></a>

## UE::DiffWriter::Tests::MakeOutputRecorder

Source/Editor/UnrealEd/Private/Tests/DiffWriterArchiveTests.cpp, строка 40 · function

```
TSharedPtr<FDiffOutputRecorder> UE::DiffWriter::Tests::MakeOutputRecorder()
```

AST · строки 40–45

```
42 Объявляет — auto EmptyCallback = [](ELogVerbosity::Type Verbosity, FStringView Message) {};
44 Возвращает MakeShared<FDiffOutputRecorder>(EmptyCallback, nullptr)
```

<a id="sym-1134055"></a>

## UE::DiffWriter::Tests::MakeOutputRecorder::__anon2ac4c3620102

Source/Editor/UnrealEd/Private/Tests/DiffWriterArchiveTests.cpp, строка 42 · function

```
UE::DiffWriter::Tests::MakeOutputRecorder::__anon2ac4c3620102(ELogVerbosity::Type Verbosity, FStringView Message)
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — []
42 Пустое тело функции.
```

<a id="sym-1134056"></a>

## FDiffWriterArchiveTestsCallstacks::RunTest

Source/Editor/UnrealEd/Private/Tests/DiffWriterArchiveTests.cpp, строка 52 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiffWriterArchiveTestsCallstacks,"System.Core.Cooker.DiffWriterArchive.Callstacks",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FDiffWriterArchiveTestsCallstacks::RunTest(const FString & Parameters)
```

AST · строки 52–89

```
54 Объявляет — using namespace UE::DiffWriter;
55 Объявляет — using namespace UE::DiffWriter::Tests;
57 Объявляет — const int32 MaxDiffsToLog = 1000;
58 Объявляет — bool bIgnoreHeaderDiffs = false;
59 Объявляет — FName PackageName(TEXT("PackageName"));
60 Объявляет — EPackageHeaderFormat HeaderFormat(EPackageHeaderFormat::PackageFileSummary);
61 Объявляет — UE::DiffWriter::FAccumulatorGlobals AccumulatorGlobals;
63 Объявляет — TRefCountPtr<FAccumulator> Accumulator = new FAccumulator(AccumulatorGlobals, nullptr, PackageName, MaxDiffsToLog, bIgnoreHeaderDiffs, UE::DiffWriter::Tests::MakeOutputRecorder(), HeaderFormat);
65 Объявляет — FBasicDiffState State = FBasicDiffState{ 1,2,3 };
66 Объявляет — FDiffArchiveForLinker Ar(*Accumulator);
68 Вызывает State.Serialize(Ar)
73 Объявляет — FCallstacks& Callstacks = Accumulator->LinkerCallstacks;
74 Вызывает TestTrueExpr(Callstacks.Num() == 3)
75 Вызывает TestTrueExpr(Callstacks.GetEndOffset() == sizeof(FBasicDiffState))
76 Вызывает TestTrueExpr(Callstacks.GetCallstack(0).Offset == 0)
77 Вызывает TestTrueExpr(Callstacks.GetCallstack(0).Callstack != nullptr && Callstacks.GetCallstack(0).Callstack->Callstack == nullptr)
79 Вызывает TestTrueExpr(Callstacks.GetCallstack(0).bSuppressLogging == false)
80 Вызывает TestTrueExpr(Callstacks.GetCallstack(1).Offset == 4)
81 Вызывает TestTrueExpr(Callstacks.GetCallstack(1).Callstack != nullptr && Callstacks.GetCallstack(1).Callstack->Callstack == nullptr)
83 Вызывает TestTrueExpr(Callstacks.GetCallstack(1).bSuppressLogging == false)
84 Вызывает TestTrueExpr(Callstacks.GetCallstack(2).Offset == 8)
85 Вызывает TestTrueExpr(Callstacks.GetCallstack(2).Callstack != nullptr && Callstacks.GetCallstack(2).Callstack->Callstack == nullptr)
87 Вызывает TestTrueExpr(Callstacks.GetCallstack(2).bSuppressLogging == false)
88 Возвращает true
```

<a id="sym-1134057"></a>

## FDiffWriterArchiveTestsBasic::RunTest

Source/Editor/UnrealEd/Private/Tests/DiffWriterArchiveTests.cpp, строка 94 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiffWriterArchiveTestsBasic,"System.Core.Cooker.DiffWriterArchive.Basic",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FDiffWriterArchiveTestsBasic::RunTest(const FString & Parameters)
```

AST · строки 94–191

```
96 Объявляет — using namespace UE::DiffWriter;
97 Объявляет — using namespace UE::DiffWriter::Tests;
99 Объявляет — const int32 MaxDiffsToLog = 1000;
100 Объявляет — bool bIgnoreHeaderDiffs = false;
101 Объявляет — FName PackageName(TEXT("PackageName"));
102 Объявляет — FString Filename(TEXT("Filename"));
103 Объявляет — EPackageHeaderFormat HeaderFormat(EPackageHeaderFormat::PackageFileSummary);
104 Объявляет — UE::DiffWriter::FAccumulatorGlobals AccumulatorGlobals;
108 Объявляет — TRefCountPtr<FAccumulator> Accumulator = new FAccumulator(AccumulatorGlobals, nullptr, PackageName, MaxDiffsToLog, bIgnoreHeaderDiffs, UE::DiffWriter::Tests::MakeOutputRecorder(), HeaderFormat);
112 Объявляет — FLargeMemoryWriter InitialState;
114 Объявляет — FBasicDiffState State = FBasicDiffState {1,2,3};
115 Вызывает State.Serialize(InitialState)
118 Объявляет — FDiffArchiveForLinker NewState(*Accumulator);
120 Объявляет — FBasicDiffState State = FBasicDiffState {1,2,3};
121 Вызывает State.Serialize(NewState)
124 Объявляет — ICookedPackageWriter::FPreviousCookedBytesData InitialData = ToPackageData(InitialState);
125 Вызывает Accumulator->OnFirstSaveComplete(Filename, 0, 0, MoveTemp(InitialData))
127 Вызывает TestTrueExpr(!Accumulator->HasDifferences())
132 Объявляет — TRefCountPtr<FAccumulator> Accumulator = new FAccumulator(AccumulatorGlobals, nullptr, PackageName, MaxDiffsToLog, bIgnoreHeaderDiffs, UE::DiffWriter::Tests::MakeOutputRecorder(), HeaderFormat);
136 Объявляет — FLargeMemoryWriter InitialState;
138 Объявляет — FBasicDiffState State = FBasicDiffState {1,2,3};
139 Вызывает State.Serialize(InitialState)
142 Объявляет — FDiffArchiveForLinker NewState(*Accumulator);
144 Объявляет — FBasicDiffState State = FBasicDiffState {1,2,4};
145 Вызывает State.Serialize(NewState)
148 Объявляет — ICookedPackageWriter::FPreviousCookedBytesData InitialData = ToPackageData(InitialState);
149 Вызывает Accumulator->OnFirstSaveComplete(Filename, 0, 0, MoveTemp(InitialData))
151 Вызывает TestTrueExpr(Accumulator->HasDifferences())
156 Объявляет — TRefCountPtr<FAccumulator> Accumulator = new FAccumulator(AccumulatorGlobals, nullptr, PackageName, MaxDiffsToLog, bIgnoreHeaderDiffs, UE::DiffWriter::Tests::MakeOutputRecorder(), HeaderFormat);
160 Объявляет — FBasicDiffState InitialState = FBasicDiffState {1,2,3};
161 Объявляет — FLargeMemoryWriter InitialMemory;
162 Вызывает InitialMemory.SetByteSwapping(false)
163 Вызывает InitialState.Serialize(InitialMemory)
164 Объявляет — ICookedPackageWriter::FPreviousCookedBytesData InitialData = ToPackageData(InitialMemory);
166 Объявляет — FBasicDiffState NewState = FBasicDiffState {1,22,33};
167 Объявляет — TUniquePtr<FDiffArchiveForLinker> NewMemory = MakeUnique<FDiffArchiveForLinker>(*Accumulator);
168 Вызывает NewMemory->SetByteSwapping(false)
169 Вызывает NewState.Serialize(*NewMemory)
173 Вызывает Accumulator->OnFirstSaveComplete(Filename, 0, 0, MoveTemp(InitialData))
174 Вызывает TestTrueExpr(Accumulator->HasDifferences())
177 Вызывает NewMemory.Reset()
178 Записывает в NewMemory значение MakeUnique<FDiffArchiveForLinker>(*Accumulator)
179 Вызывает NewMemory->SetByteSwapping(false)
180 Вызывает NewState.Serialize(*NewMemory)
181 Вызывает Accumulator->OnSecondSaveComplete(0)
185 Объявляет — TMap<FName, FArchiveDiffStats> DiffStats;
186 Вызывает Accumulator->CompareWithPrevious(TEXT("BasicDiffTest"), DiffStats)
187 Вызывает TestTrueExpr(DiffStats[NAME_None].NumDiffs == 2)
190 Возвращает true
```

<a id="sym-1134058"></a>

## FbxAutomationTestsAPI::ReadFbxOptions

Source/Editor/UnrealEd/Private/Tests/FbxAutomationCommon.cpp, строка 26 · function

```
void FbxAutomationTestsAPI::ReadFbxOptions(const FString & FileOptionAndResult,TArray<UFbxTestPlan * > & TestPlanArray)
```

AST · строки 26–89

```
28 Объявляет — FString ImportUIJsonString;
29 Объявляет — TSharedPtr<FJsonObject> RootObject;
30 Если (FFileHelper::LoadFileToString(ImportUIJsonString, *FileOptionAndResult))
32   Объявляет — TSharedRef< TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(ImportUIJsonString);
33   Если (!FJsonSerializer::Deserialize(JsonReader, RootObject))
35     Завершает вызов без значения
38 Объявляет — const TArray< TSharedPtr<FJsonValue> > TestPlanArrayJson = RootObject->GetArrayField(TEXT("TestPlanArray"));
39 Перебор — for (TSharedPtr<FJsonValue> TestplanValue : TestPlanArrayJson)
42   Объявляет — const TSharedPtr<FJsonObject> TestPlanObjectObject = TestplanValue->AsObject();
43   Если (!TestPlanObjectObject.IsValid())
45     Переходит к следующей итерации — continue;
47   Объявляет — UFbxTestPlan* FbxTestPlan = NewObject<UFbxTestPlan>();
48   Вызывает FbxTestPlan->AddToRoot()
51   Объявляет — const TSharedPtr<FJsonObject> TestPlanPropertiesObject = TestPlanObjectObject->GetObjectField(TEXT("TestPlanProperties"));
52   Вызывает FJsonObjectConverter::JsonObjectToUStruct(TestPlanPropertiesObject.ToSharedRef(), UFbxTestPlan::StaticClass(), FbxTestPlan, 0, 0)
54   Записывает в FbxTestPlan->ImportUI значение NewObject<UFbxImportUI>()
55   Вызывает FbxTestPlan->ImportUI->AddToRoot()
58   Объявляет — const TSharedPtr<FJsonObject> StaticMeshImportDataObject = TestPlanObjectObject->GetObjectField(UFbxStaticMeshImportData::StaticClass()->GetPathName());
59   Вызывает FJsonObjectConverter::JsonObjectToUStruct(StaticMeshImportDataObject.ToSharedRef(), UFbxStaticMeshImportData::StaticClass(), FbxTestPlan->ImportUI->StaticMeshImportData, 0, 0)
62   Объявляет — const TSharedPtr<FJsonObject> SkeletalMeshImportDataObject = TestPlanObjectObject->GetObjectField(UFbxSkeletalMeshImportData::StaticClass()->GetPathName());
63   Вызывает FJsonObjectConverter::JsonObjectToUStruct(SkeletalMeshImportDataObject.ToSharedRef(), UFbxSkeletalMeshImportData::StaticClass(), FbxTestPlan->ImportUI->SkeletalMeshImportData, 0, 0)
66   Объявляет — const TSharedPtr<FJsonObject> AnimSequenceImportDataObject = TestPlanObjectObject->GetObjectField(UFbxAnimSequenceImportData::StaticClass()->GetPathName());
67   Вызывает FJsonObjectConverter::JsonObjectToUStruct(AnimSequenceImportDataObject.ToSharedRef(), UFbxAnimSequenceImportData::StaticClass(), FbxTestPlan->ImportUI->AnimSequenceImportData, 0, 0)
70   Объявляет — const TSharedPtr<FJsonObject> TextureImportDataObject = TestPlanObjectObject->GetObjectField(UFbxTextureImportData::StaticClass()->GetPathName());
71   Вызывает FJsonObjectConverter::JsonObjectToUStruct(TextureImportDataObject.ToSharedRef(), UFbxTextureImportData::StaticClass(), FbxTestPlan->ImportUI->TextureImportData, 0, 0)
74   Объявляет — UFbxStaticMeshImportData *SavedStaticMeshData = FbxTestPlan->ImportUI->StaticMeshImportData;
75   Объявляет — UFbxSkeletalMeshImportData *SavedSkeletalMeshData = FbxTestPlan->ImportUI->SkeletalMeshImportData;
76   Объявляет — UFbxAnimSequenceImportData *SavedAnimSequenceData = FbxTestPlan->ImportUI->AnimSequenceImportData;
77   Объявляет — UFbxTextureImportData *SavedTextureData = FbxTestPlan->ImportUI->TextureImportData;
79   Объявляет — const TSharedPtr<FJsonObject> ImportUiObject = TestPlanObjectObject->GetObjectField(UFbxImportUI::StaticClass()->GetPathName());
80   Вызывает FJsonObjectConverter::JsonObjectToUStruct(ImportUiObject.ToSharedRef(), UFbxImportUI::StaticClass(), FbxTestPlan->ImportUI, 0, 0)
82   Записывает в FbxTestPlan->ImportUI->StaticMeshImportData значение SavedStaticMeshData
83   Записывает в FbxTestPlan->ImportUI->SkeletalMeshImportData значение SavedSkeletalMeshData
84   Записывает в FbxTestPlan->ImportUI->AnimSequenceImportData значение SavedAnimSequenceData
85   Записывает в FbxTestPlan->ImportUI->TextureImportData значение SavedTextureData
87   Вызывает TestPlanArray.Add(FbxTestPlan)
```

<a id="sym-1134059"></a>

## FbxAutomationTestsAPI::WriteFbxOptions

Source/Editor/UnrealEd/Private/Tests/FbxAutomationCommon.cpp, строка 91 · function

```
void FbxAutomationTestsAPI::WriteFbxOptions(const FString & Filename,TArray<UFbxTestPlan * > & TestPlanArray)
```

AST · строки 91–146

```
93 Объявляет — TSharedRef<FJsonObject> RootObject = MakeShareable(new FJsonObject);
94 Объявляет — TArray< TSharedPtr<FJsonValue> > TestPlanArrayJson;
95 Перебор — for (UFbxTestPlan* TestPlan : TestPlanArray)
97   Объявляет — TSharedRef<FJsonObject> TestPlanObject = MakeShareable(new FJsonObject);
99   Объявляет — TSharedRef<FJsonObject> TestPlanPropertiesObject = MakeShareable(new FJsonObject);
100   Если (FJsonObjectConverter::UStructToJsonObject(UFbxTestPlan::StaticClass(), TestPlan, TestPlanPropertiesObject, 0, 0))
102     Вызывает TestPlanObject->SetField(TEXT("TestPlanProperties"), MakeShareable(new FJsonValueObject(TestPlanPropertiesObject)))
105   Объявляет — TSharedRef<FJsonObject> ImportUiObject = MakeShareable(new FJsonObject);
106   Если (FJsonObjectConverter::UStructToJsonObject(TestPlan->ImportUI->GetClass(), TestPlan->ImportUI, ImportUiObject, 0, 0))
108     Вызывает TestPlanObject->SetField(TestPlan->ImportUI->GetClass()->GetPathName(), MakeShareable(new FJsonValueObject(ImportUiObject)))
111   Объявляет — TSharedRef<FJsonObject> StaticMeshImportData = MakeShareable(new FJsonObject);
112   Если (FJsonObjectConverter::UStructToJsonObject(TestPlan->ImportUI->StaticMeshImportData->GetClass(), TestPlan->ImportUI->StaticMeshImportData, StaticMeshImportData, 0, 0))
114     Вызывает TestPlanObject->SetField(TestPlan->ImportUI->StaticMeshImportData->GetClass()->GetPathName(), MakeShareable(new FJsonValueObject(StaticMeshImportData)))
117   Объявляет — TSharedRef<FJsonObject> SkeletalMeshImportData = MakeShareable(new FJsonObject);
118   Если (FJsonObjectConverter::UStructToJsonObject(TestPlan->ImportUI->SkeletalMeshImportData->GetClass(), TestPlan->ImportUI->SkeletalMeshImportData, SkeletalMeshImportData, 0, 0))
120     Вызывает TestPlanObject->SetField(TestPlan->ImportUI->SkeletalMeshImportData->GetClass()->GetPathName(), MakeShareable(new FJsonValueObject(SkeletalMeshImportData)))
123   Объявляет — TSharedRef<FJsonObject> AnimSequenceImportData = MakeShareable(new FJsonObject);
124   Если (FJsonObjectConverter::UStructToJsonObject(TestPlan->ImportUI->AnimSequenceImportData->GetClass(), TestPlan->ImportUI->AnimSequenceImportData, AnimSequenceImportData, 0, 0))
126     Вызывает TestPlanObject->SetField(TestPlan->ImportUI->AnimSequenceImportData->GetClass()->GetPathName(), MakeShareable(new FJsonValueObject(AnimSequenceImportData)))
129   Объявляет — TSharedRef<FJsonObject> TextureImportData = MakeShareable(new FJsonObject);
130   Если (FJsonObjectConverter::UStructToJsonObject(TestPlan->ImportUI->TextureImportData->GetClass(), TestPlan->ImportUI->TextureImportData, TextureImportData, 0, 0))
132     Вызывает TestPlanObject->SetField(TestPlan->ImportUI->TextureImportData->GetClass()->GetPathName(), MakeShareable(new FJsonValueObject(TextureImportData)))
134   Вызывает TestPlanArrayJson.Add(MakeShareable(new FJsonValueObject(TestPlanObject)))
137 Вызывает RootObject->SetArrayField(TEXT("TestPlanArray"), TestPlanArrayJson)
140 Объявляет — FString Json;
141 Объявляет — TSharedRef<TJsonWriter<> > JsonWriter = TJsonWriterFactory<>::Create(&Json, 0);
142 Если (FJsonSerializer::Serialize(RootObject, JsonWriter))
144   Вызывает FFileHelper::SaveStringToFile(Json, *Filename)
```

<a id="sym-1134060"></a>

## UFbxTestPlan::UFbxTestPlan

Source/Editor/UnrealEd/Private/Tests/FbxAutomationCommon.cpp, строка 149 · function

```
UFbxTestPlan::UFbxTestPlan(const FObjectInitializer & ObjectInitializer)
```

AST · строки 149–153

```
150 Инициализирует — : Super(ObjectInitializer)
152 Записывает в ImportUI значение nullptr
```

<a id="sym-1134061"></a>

## GetMajorAxis

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 20 · function

```
int32 GetMajorAxis(FVector3f InNormal,int32 InForceAxis)
```

AST · строки 20–34

```
23 Объявляет — int32 Axis = TAXIS_X;
24 Если ( FMath::Abs(InNormal.Y) >= 0.5f )
24   Записывает в Axis значение TAXIS_Y
25 Иначе
28   Если ( InForceAxis != TAXIS_WALLS )
29     Если ( FMath::Abs(InNormal.Z) >= 0.5f )
29       Записывает в Axis значение TAXIS_Z
32 Возвращает Axis
```

<a id="sym-1134062"></a>

## ShouldFlipVectors

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 37 · function

```
bool ShouldFlipVectors(FVector3f InNormal,int32 InAxis)
```

AST · строки 37–48

```
39 Если ( InAxis == TAXIS_X )
40   Если ( InNormal.X < 0 )
40     Возвращает 1
41 Если ( InAxis == TAXIS_Y )
42   Если ( InNormal.Y < 0 )
42     Возвращает 1
43 Если ( InAxis == TAXIS_Z )
44   Если ( InNormal.Z < 0 )
44     Возвращает 1
46 Возвращает 0
```

<a id="sym-1134063"></a>

## UTexAligner::UTexAligner

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 51 · function

```
UTexAligner::UTexAligner(const FObjectInitializer & ObjectInitializer)
```

AST · строки 51–54

```
52 Инициализирует — : Super(ObjectInitializer)
53 Пустое тело функции.
```

<a id="sym-1134064"></a>

## UTexAligner::PostInitProperties

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 57 · function

```
void UTexAligner::PostInitProperties()
```

AST · строки 57–64

```
59 Вызывает Super::PostInitProperties()
60 Записывает в Desc значение TEXT("N/A")
61 Записывает в TAxis значение TAXIS_AUTO
62 Записывает в UTile значение VTile = 1.f
63 Записывает в DefTexAlign значение TEXALIGN_Default
```

<a id="sym-1134065"></a>

## UTexAligner::Align

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 66 · function

```
void UTexAligner::Align(UWorld * InWorld,ETexAlign InTexAlignType)
```

AST · строки 66–73

```
68 Цикл — for( int32 LevelIndex = 0; LevelIndex < InWorld->GetNumLevels(); ++LevelIndex )
70   Объявляет — ULevel* Level = InWorld->GetLevel(LevelIndex);
71   Вызывает Align( InWorld, InTexAlignType, Level->Model )
```

<a id="sym-1134066"></a>

## UTexAligner::Align

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 75 · function

```
void UTexAligner::Align(UWorld * InWorld,ETexAlign InTexAlignType,UModel * InModel)
```

AST · строки 75–142

```
81 Объявляет — FPoly EdPoly;
82 Объявляет — TArray<FBspSurfIdx> InitialSurfList;
84 Цикл — for( int32 i = 0 ; i < InModel->Surfs.Num() ; i++ )
86   Объявляет — FBspSurf* Surf = &InModel->Surfs[i];
88   Если ( Surf->PolyFlags & PF_Selected )
90     Операция — new(InitialSurfList)FBspSurfIdx( Surf, i )
101 Объявляет — TArray<FBspSurfIdx> FinalSurfList;
102 Объявляет — FVector Normal;
104 Цикл — for( int32 i = 0 ; i < InitialSurfList.Num() ; i++ )
106   Объявляет — FBspSurfIdx* Surf = &InitialSurfList[i];
110   Объявляет — bool bOK = 1;
117   Если ( bOK )
118     Операция — new(FinalSurfList)FBspSurfIdx( Surf->Surf, Surf->Idx )
125 Цикл — for( int32 i = 0 ; i < FinalSurfList.Num() ; i++ )
127   Объявляет — FBspSurfIdx* Surf = &FinalSurfList[i];
128   Вызывает GEditor->polyFindBrush( InModel, Surf->Idx, EdPoly )
129   Записывает в Normal значение (FVector)InModel->Vectors[ Surf->Surf->vNormal ]
131   Вызывает AlignSurf( InTexAlignType == TEXALIGN_None ? (ETexAlign)DefTexAlign : InTexAlignType, InModel, Surf, &EdPoly, &Normal )
133   Объявляет — const bool bUpdateTexCoords = true;
134   Объявляет — const bool bOnlyRefreshSurfaceMaterials = true;
135   Вызывает GEditor->polyUpdateBrush(InModel, Surf->Idx, bUpdateTexCoords, bOnlyRefreshSurfaceMaterials)
138 Вызывает GEditor->RedrawLevelEditingViewports()
140 Вызывает InWorld->MarkPackageDirty()
141 Вызывает ULevel::LevelDirtiedEvent.Broadcast()
```

<a id="sym-1134067"></a>

## UTexAligner::AlignSurf

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 144 · function

```
void UTexAligner::AlignSurf(ETexAlign InTexAlignType,UModel * InModel,FBspSurfIdx * InSurfIdx,FPoly * InPoly,FVector * InNormal)
```

AST · строки 144–146

```
145 Пустое тело функции.
```

<a id="sym-1134068"></a>

## UTexAlignerPlanar::UTexAlignerPlanar

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 148 · function

```
UTexAlignerPlanar::UTexAlignerPlanar(const FObjectInitializer & ObjectInitializer)
```

AST · строки 148–151

```
149 Инициализирует — : Super(ObjectInitializer)
150 Пустое тело функции.
```

<a id="sym-1134069"></a>

## UTexAlignerPlanar::PostInitProperties

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 153 · function

```
void UTexAlignerPlanar::PostInitProperties()
```

AST · строки 153–158

```
155 Вызывает Super::PostInitProperties()
156 Записывает в Desc значение NSLOCTEXT("UnrealEd", "Planar", "Planar").ToString()
157 Записывает в DefTexAlign значение TEXALIGN_Planar
```

<a id="sym-1134070"></a>

## UTexAlignerPlanar::AlignSurf

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 160 · function

```
void UTexAlignerPlanar::AlignSurf(ETexAlign InTexAlignType,UModel * InModel,FBspSurfIdx * InSurfIdx,FPoly * InPoly,FVector * InNormal)
```

AST · строки 160–203

```
162 Если ( InTexAlignType == TEXALIGN_PlanarAuto )
163   Записывает в TAxis значение TAXIS_AUTO
164 Иначе
164   Если ( InTexAlignType == TEXALIGN_PlanarWall )
165     Записывает в TAxis значение TAXIS_WALLS
166   Иначе
166     Если ( InTexAlignType == TEXALIGN_PlanarFloor )
167       Записывает в TAxis значение TAXIS_Z
169 Объявляет — int32 Axis = GetMajorAxis( (FVector3f)*InNormal, TAxis );
171 Если ( TAxis != TAXIS_AUTO && TAxis != TAXIS_WALLS )
172   Записывает в Axis значение TAxis
174 Объявляет — bool bFlip = ShouldFlipVectors( (FVector3f)*InNormal, Axis );
177 Объявляет — FVector U, V;
178 Если ( Axis == TAXIS_X )
180   Записывает в U значение FVector(0, (bFlip ? 1 : -1) ,0)
181   Записывает в V значение FVector(0,0,-1)
183 Иначе
183   Если ( Axis == TAXIS_Y )
185     Записывает в U значение FVector((bFlip ? -1 : 1),0,0)
186     Записывает в V значение FVector(0,0,-1)
188   Иначе
190     Записывает в U значение FVector((bFlip ? 1 : -1),0,0)
191     Записывает в V значение FVector(0,-1,0)
194 Объявляет — FVector Base = FVector::ZeroVector;
196 Обновляет U операцией *= с UTile
197 Обновляет V операцией *= с VTile
199 Записывает в InSurfIdx->Surf->pBase значение FBSPOps::bspAddPoint(InModel,&Base,0)
200 Записывает в InSurfIdx->Surf->vTextureU значение FBSPOps::bspAddVector( InModel, &U, 0)
201 Записывает в InSurfIdx->Surf->vTextureV значение FBSPOps::bspAddVector( InModel, &V, 0)
```

<a id="sym-1134071"></a>

## UTexAlignerDefault::UTexAlignerDefault

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 205 · function

```
UTexAlignerDefault::UTexAlignerDefault(const FObjectInitializer & ObjectInitializer)
```

AST · строки 205–208

```
206 Инициализирует — : Super(ObjectInitializer)
207 Пустое тело функции.
```

<a id="sym-1134072"></a>

## UTexAlignerDefault::PostInitProperties

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 210 · function

```
void UTexAlignerDefault::PostInitProperties()
```

AST · строки 210–215

```
212 Вызывает Super::PostInitProperties()
213 Записывает в Desc значение NSLOCTEXT("UnrealEd", "Default", "Default").ToString()
214 Записывает в DefTexAlign значение TEXALIGN_Default
```

<a id="sym-1134073"></a>

## UTexAlignerDefault::AlignSurf

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 217 · function

```
void UTexAlignerDefault::AlignSurf(ETexAlign InTexAlignType,UModel * InModel,FBspSurfIdx * InSurfIdx,FPoly * InPoly,FVector * InNormal)
```

AST · строки 217–241

```
219 Записывает в InPoly->Base значение InPoly->Vertices[0]
220 Записывает в InPoly->TextureU значение FVector3f::ZeroVector
221 Записывает в InPoly->TextureV значение FVector3f::ZeroVector
222 Вызывает InPoly->Finalize( NULL, 0 )
224 Обновляет InPoly->TextureU операцией *= с UTile
225 Обновляет InPoly->TextureV операцией *= с VTile
227 Объявляет — ABrush* Actor = InSurfIdx->Surf->Actor;
228 Объявляет — const FVector PrePivot = Actor->GetPivotOffset();
229 Объявляет — const FVector Location = Actor->GetActorLocation();
230 Объявляет — const FRotator Rotation = Actor->GetActorRotation();
231 Объявляет — const FVector Scale = Actor->GetActorScale();
232 Объявляет — const FRotationMatrix RotMatrix(Rotation);
234 Объявляет — FVector Base = RotMatrix.TransformVector(((FVector)InPoly->Base - PrePivot) * Scale) + Location;
235 Объявляет — FVector TextureU = RotMatrix.TransformVector((FVector)InPoly->TextureU / Scale);
236 Объявляет — FVector TextureV = RotMatrix.TransformVector((FVector)InPoly->TextureV / Scale);
238 Записывает в InSurfIdx->Surf->pBase значение FBSPOps::bspAddPoint(InModel, &Base, 0)
239 Записывает в InSurfIdx->Surf->vTextureU значение FBSPOps::bspAddVector( InModel, &TextureU, 0)
240 Записывает в InSurfIdx->Surf->vTextureV значение FBSPOps::bspAddVector( InModel, &TextureV, 0)
```

<a id="sym-1134074"></a>

## UTexAlignerBox::UTexAlignerBox

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 243 · function

```
UTexAlignerBox::UTexAlignerBox(const FObjectInitializer & ObjectInitializer)
```

AST · строки 243–246

```
244 Инициализирует — : Super(ObjectInitializer)
245 Пустое тело функции.
```

<a id="sym-1134075"></a>

## UTexAlignerBox::PostInitProperties

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 248 · function

```
void UTexAlignerBox::PostInitProperties()
```

AST · строки 248–253

```
250 Вызывает Super::PostInitProperties()
251 Записывает в Desc значение NSLOCTEXT("UnrealEd", "Box", "Box").ToString()
252 Записывает в DefTexAlign значение TEXALIGN_Box
```

<a id="sym-1134076"></a>

## UTexAlignerBox::AlignSurf

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 255 · function

```
void UTexAlignerBox::AlignSurf(ETexAlign InTexAlignType,UModel * InModel,FBspSurfIdx * InSurfIdx,FPoly * InPoly,FVector * InNormal)
```

AST · строки 255–273

```
257 Объявляет — FVector U, V;
259 Объявляет — FVector Normal = *InNormal;
260 Вызывает Normal.FindBestAxisVectors( V, U )
261 Обновляет U операцией *= с -1.0
262 Обновляет V операцией *= с -1.0
264 Обновляет U операцией *= с UTile
265 Обновляет V операцией *= с VTile
267 Объявляет — FVector Base = FVector::ZeroVector;
269 Записывает в InSurfIdx->Surf->pBase значение FBSPOps::bspAddPoint(InModel,&Base,0)
270 Записывает в InSurfIdx->Surf->vTextureU значение FBSPOps::bspAddVector( InModel, &U, 0 )
271 Записывает в InSurfIdx->Surf->vTextureV значение FBSPOps::bspAddVector( InModel, &V, 0 )
```

<a id="sym-1134077"></a>

## UTexAlignerFit::UTexAlignerFit

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 275 · function

```
UTexAlignerFit::UTexAlignerFit(const FObjectInitializer & ObjectInitializer)
```

AST · строки 275–278

```
276 Инициализирует — : Super(ObjectInitializer)
277 Пустое тело функции.
```

<a id="sym-1134078"></a>

## UTexAlignerFit::PostInitProperties

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 280 · function

```
void UTexAlignerFit::PostInitProperties()
```

AST · строки 280–285

```
282 Вызывает Super::PostInitProperties()
283 Записывает в Desc значение NSLOCTEXT("UnrealEd", "Fit", "Fit").ToString()
284 Записывает в DefTexAlign значение TEXALIGN_Fit
```

<a id="sym-1134079"></a>

## UTexAlignerFit::AlignSurf

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 287 · function

```
void UTexAlignerFit::AlignSurf(ETexAlign InTexAlignType,UModel * InModel,FBspSurfIdx * InSurfIdx,FPoly * InPoly,FVector * InNormal)
```

AST · строки 287–450

```
296 Объявляет — TArray< FVector > WorldSpacePolyVertices;
297 Цикл — for( int32 VertexIndex = 0; VertexIndex < InPoly->Vertices.Num(); ++VertexIndex )
299   Вызывает WorldSpacePolyVertices.Add( InSurfIdx->Surf->Actor->ActorToWorld().TransformPosition( (FVector)InPoly->Vertices[ VertexIndex ] ) )
304 Объявляет — FMatrix WorldToPolyRotationMatrix;
305 Объявляет — const FVector& FirstPolyVertex = WorldSpacePolyVertices[ 0 ];
307 Объявляет — const FVector& VertexA = FirstPolyVertex;
308 Объявляет — const FVector& VertexB = WorldSpacePolyVertices[ 1 ];
309 Объявляет — FVector UpVec = ( VertexB - VertexA ).GetSafeNormal();
310 Объявляет — FVector RightVec = (FVector)InPoly->Normal ^ UpVec;
311 Вызывает WorldToPolyRotationMatrix.SetIdentity()
312 Объявляет — FVector Normal = (FVector)InPoly->Normal;
313 Вызывает WorldToPolyRotationMatrix.SetAxes( &RightVec, &UpVec, &Normal )
319 Объявляет — const double DesiredAbsDotProduct = 0.0f;
320 Объявляет — int32 BestVertexIndex = INDEX_NONE;
321 Объявляет — double BestDotProductDiff = 10000.0f;
322 Объявляет — double BestPositivity = 10000.0f;
323 Цикл — for( int32 VertexIndex = 0; VertexIndex < WorldSpacePolyVertices.Num(); ++VertexIndex )
326   Объявляет — const int32 PrevWindingVertexIndex = ( VertexIndex > 0 ) ? ( VertexIndex - 1 ) : ( WorldSpacePolyVertices.Num() - 1 );
327   Объявляет — const int32 NextWindingVertexIndex = ( VertexIndex < WorldSpacePolyVertices.Num() - 1 ) ? ( VertexIndex + 1 ) : 0;
329   Объявляет — const FVector& PrevVertex = WorldSpacePolyVertices[ PrevWindingVertexIndex ];
330   Объявляет — const FVector& CurVertex = WorldSpacePolyVertices[ VertexIndex ];
331   Объявляет — const FVector& NextVertex = WorldSpacePolyVertices[ NextWindingVertexIndex ];
334   Объявляет — double AbsDotProduct = FMath::Abs( ( PrevVertex - CurVertex ).GetSafeNormal() | ( NextVertex - CurVertex ).GetSafeNormal() );
337   Объявляет — FVector PolySpaceVertex = WorldToPolyRotationMatrix.InverseTransformVector( CurVertex - FirstPolyVertex );
338   Объявляет — const double Positivity = PolySpaceVertex.X + PolySpaceVertex.Y;
341   Объявляет — const double DotProductDiff = FMath::Abs( AbsDotProduct - DesiredAbsDotProduct );
342   Если ( FMath::IsNearlyEqual( DotProductDiff, BestDotProductDiff, 0.1f ) )
346     Если ( Positivity < BestPositivity )
349       Записывает в BestVertexIndex значение VertexIndex
350       Если ( DotProductDiff < BestDotProductDiff )
353         Записывает в BestDotProductDiff значение DotProductDiff
355       Записывает в BestPositivity значение Positivity
358   Иначе
358     Если ( DotProductDiff <= BestDotProductDiff )
361       Записывает в BestVertexIndex значение VertexIndex
362       Записывает в BestDotProductDiff значение DotProductDiff
363       Записывает в BestPositivity значение Positivity
370 Объявляет — const FVector& BestVertex = WorldSpacePolyVertices[ BestVertexIndex ];
371 Объявляет — const int32 NextWindingVertexIndex = ( BestVertexIndex < WorldSpacePolyVertices.Num() - 1 ) ? ( BestVertexIndex + 1 ) : 0;
372 Объявляет — const FVector& NextVertex = WorldSpacePolyVertices[ NextWindingVertexIndex ];
374 Объявляет — FVector TextureUpVec = ( NextVertex - BestVertex ).GetSafeNormal();
375 Объявляет — FVector TextureRightVec = (FVector)InPoly->Normal ^ TextureUpVec;
377 Объявляет — FMatrix WorldToTextureRotationMatrix;
378 Вызывает WorldToTextureRotationMatrix.SetIdentity()
379 Объявляет — FVector PolyNormal = (FVector)InPoly->Normal;
380 Вызывает WorldToTextureRotationMatrix.SetAxes( &TextureRightVec, &TextureUpVec, &PolyNormal )
385 Объявляет — double MinX = std::numeric_limits<double>::max();
386 Объявляет — double MaxX = std::numeric_limits<double>::min();
387 Объявляет — double MinY = std::numeric_limits<double>::max();
388 Объявляет — double MaxY = std::numeric_limits<double>::min();
389 Цикл — for( int32 VertexIndex = 0; VertexIndex < WorldSpacePolyVertices.Num(); ++VertexIndex )
391   Объявляет — const FVector& CurVertex = WorldSpacePolyVertices[ VertexIndex ];
394   Объявляет — FVector TextureSpaceVertex = WorldToTextureRotationMatrix.InverseTransformVector( CurVertex - BestVertex );
396   Если ( TextureSpaceVertex.X < MinX )
398     Записывает в MinX значение TextureSpaceVertex.X
400   Если ( TextureSpaceVertex.X > MaxX )
402     Записывает в MaxX значение TextureSpaceVertex.X
405   Если ( TextureSpaceVertex.Y < MinY )
407     Записывает в MinY значение TextureSpaceVertex.Y
409   Если ( TextureSpaceVertex.Y > MaxY )
411     Записывает в MaxY значение TextureSpaceVertex.Y
418 Объявляет — const FVector TextureSpaceBasePos( MinX, MinY, 0.0f );
419 Объявляет — FVector WorldSpaceBasePos = WorldToTextureRotationMatrix.TransformVector( TextureSpaceBasePos ) + BestVertex;
423 Объявляет — const float WorldTexelScale = UModel::GetGlobalBSPTexelScale();
424 Объявляет — const double TextureSizeU = FMath::Abs( MaxX - MinX );
425 Объявляет — const double TextureSizeV = FMath::Abs( MaxY - MinY );
426 Объявляет — FVector TextureUVector = UTile * TextureRightVec * WorldTexelScale / TextureSizeU;
427 Объявляет — FVector TextureVVector = VTile * TextureUpVec * WorldTexelScale / TextureSizeV;
430 Объявляет — const bool bFlipVertically = true;
431 Если ( bFlipVertically )
433   Обновляет WorldSpaceBasePos операцией += с TextureUpVec * TextureSizeV
434   Обновляет TextureVVector операцией *= с -1.0f
440 Объявляет — const bool bExactMatch = false;
441 Записывает в InSurfIdx->Surf->pBase значение FBSPOps::bspAddPoint( InModel, const_cast< FVector* >( &WorldSpaceBasePos ), bExactMatch )
446 Объявляет — const bool bExactMatch = false;
447 Записывает в InSurfIdx->Surf->vTextureU значение FBSPOps::bspAddVector( InModel, const_cast< FVector* >( &TextureUVector ), bExactMatch )
448 Записывает в InSurfIdx->Surf->vTextureV значение FBSPOps::bspAddVector( InModel, const_cast< FVector* >( &TextureVVector ), bExactMatch )
```

<a id="sym-1134080"></a>

## FTexAlignTools::Init

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 460 · function

```
void FTexAlignTools::Init()
```

AST · строки 460–476

```
463 Вызывает check(!bIsInit)
465 Вызывает Aligners.Empty()
466 Вызывает Aligners.Add(NewObject<UTexAlignerDefault>(GetTransientPackage(), NAME_None, RF_Public | RF_Standalone))
467 Вызывает Aligners.Add(NewObject<UTexAlignerPlanar>(GetTransientPackage(), NAME_None, RF_Public | RF_Standalone))
468 Вызывает Aligners.Add(NewObject<UTexAlignerBox>(GetTransientPackage(), NAME_None, RF_Public | RF_Standalone))
469 Вызывает Aligners.Add(NewObject<UTexAlignerFit>(GetTransientPackage(), NAME_None, RF_Public | RF_Standalone))
470 Перебор — for (UObject* Aligner : Aligners)
472   Вызывает Aligner->AddToRoot()
474 Вызывает FEditorDelegates::FitTextureToSurface.AddRaw(this, &FTexAlignTools::OnEditorFitTextureToSurface)
475 Записывает в bIsInit значение true
```

<a id="sym-1134081"></a>

## FTexAlignTools::Release

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 478 · function

```
void FTexAlignTools::Release()
```

AST · строки 478–490

```
480 Если (bIsInit)
482   Перебор — for (UObject* Aligner : Aligners)
484     Вызывает Aligner->RemoveFromRoot()
486   Вызывает Aligners.Empty()
487   Вызывает FEditorDelegates::FitTextureToSurface.RemoveAll(this)
489 Записывает в bIsInit значение false
```

<a id="sym-1134082"></a>

## FTexAlignTools::FTexAlignTools

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 492 · function

```
FTexAlignTools::FTexAlignTools()
```

Выполняет присваивание bIsInit из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 492–495

```
494 Записывает в bIsInit значение false
```

<a id="sym-1134083"></a>

## FTexAlignTools::~FTexAlignTools

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 498 · function

```
FTexAlignTools::~FTexAlignTools()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 498–501

```
500 Вызывает Release()
```

<a id="sym-1134084"></a>

## FTexAlignTools::GetAligner

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 504 · function

```
UTexAligner * FTexAlignTools::GetAligner(ETexAlign InTexAlign)
```

AST · строки 504–527

```
506 Выбор ветви — switch( InTexAlign )
508   Ветка TEXALIGN_Planar
509   Ветка TEXALIGN_PlanarAuto
510   Ветка TEXALIGN_PlanarWall
511   Ветка TEXALIGN_PlanarFloor
512     Возвращает Aligners[1]
514   Ветка TEXALIGN_Default
515     Возвращает Aligners[0]
517   Ветка TEXALIGN_Box
518     Возвращает Aligners[2]
520   Ветка TEXALIGN_Fit
521     Возвращает Aligners[3]
524 Вызывает check(0)
525 Возвращает NULL
```

<a id="sym-1134085"></a>

## FTexAlignTools::OnEditorFitTextureToSurface

Source/Editor/UnrealEd/Private/TexAlignTools.cpp, строка 529 · function

```
void FTexAlignTools::OnEditorFitTextureToSurface(UWorld * InWorld)
```

AST · строки 529–537

```
531 Объявляет — UTexAligner* FitAligner = GTexAlignTools.Aligners[ 3 ];
532 Цикл — for ( int32 LevelIndex = 0; LevelIndex < InWorld->GetNumLevels() ; ++LevelIndex )
534   Объявляет — ULevel* Level = InWorld->GetLevel(LevelIndex);
535   Вызывает FitAligner->Align( InWorld, TEXALIGN_None, Level->Model )
```

<a id="sym-1134086"></a>

## FWhiteSpaceTextRun::Create

Source/Editor/UnrealEd/Private/Text/HLSLSyntaxHighlighterMarshaller.cpp, строка 15 · function

```
TSharedRef<FWhiteSpaceTextRun> FWhiteSpaceTextRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & Style,const FTextRange & InRange,int32 NumSpacesPerTab)
```

AST · строки 15–23

```
22 Возвращает MakeShareable(new FWhiteSpaceTextRun(InRunInfo, InText, Style, InRange, NumSpacesPerTab))
```

<a id="sym-1134087"></a>

## FWhiteSpaceTextRun::Measure

Source/Editor/UnrealEd/Private/Text/HLSLSyntaxHighlighterMarshaller.cpp, строка 26 · function

```
FVector2D FWhiteSpaceTextRun::Measure(int32 StartIndex,int32 EndIndex,float Scale,const FRunTextContext & TextContext) const
```

AST · строки 26–57

```
33 Объявляет — const FVector2D ShadowOffsetToApply((EndIndex == Range.EndIndex) ? FMath::Abs(Style.ShadowOffset.X * Scale) : 0.0f, FMath::Abs(Style.ShadowOffset.Y * Scale));
35 Если (EndIndex - StartIndex == 0)
37   Возвращает FVector2D(ShadowOffsetToApply.X * Scale, GetMaxHeight(Scale))
41 Объявляет — int32 TabCount = 0;
42 Цикл — for (int32 Index = StartIndex; Index < EndIndex; Index++)
44   Если ((*Text)[Index] == TEXT('\t'))
46     Операция — TabCount++
50 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
51 Объявляет — FVector2D Size = FontMeasure->Measure(**Text, StartIndex, EndIndex, Style.Font, true, Scale) + ShadowOffsetToApply;
53 Обновляет Size.X операцией -= с TabWidth * TabCount * Scale
54 Обновляет Size.X операцией += с SpaceWidth * TabCount * NumSpacesPerTab * Scale
56 Возвращает Size
```

<a id="sym-1134088"></a>

## FWhiteSpaceTextRun::FWhiteSpaceTextRun

Source/Editor/UnrealEd/Private/Text/HLSLSyntaxHighlighterMarshaller.cpp, строка 60 · function

```
FWhiteSpaceTextRun::FWhiteSpaceTextRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & InStyle,const FTextRange & InRange,int32 InNumSpacesPerTab)
```

AST · строки 60–73

```
65 Инициализирует — : FSlateTextRun(InRunInfo, InText, InStyle, InRange), NumSpacesPerTab(InNumSpacesPerTab)
70 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
71 Записывает в TabWidth значение FontMeasure->Measure(TEXT("\t"), 0, 1, Style.Font, true, 1.0f).X
72 Записывает в SpaceWidth значение FontMeasure->Measure(TEXT(" "), 0, 1, Style.Font, true, 1.0f).X
```

<a id="sym-1134089"></a>

## FHLSLSyntaxHighlighterMarshaller::Create

Source/Editor/UnrealEd/Private/Text/HLSLSyntaxHighlighterMarshaller.cpp, строка 84 · function

```
TSharedRef<FHLSLSyntaxHighlighterMarshaller> FHLSLSyntaxHighlighterMarshaller::Create(const FSyntaxTextStyle & InSyntaxTextStyle)
```

AST · строки 84–87

```
86 Возвращает MakeShareable(new FHLSLSyntaxHighlighterMarshaller(CreateTokenizer(), InSyntaxTextStyle))
```

<a id="sym-1134090"></a>

## FHLSLSyntaxHighlighterMarshaller::CreateTokenizer

Source/Editor/UnrealEd/Private/Text/HLSLSyntaxHighlighterMarshaller.cpp, строка 89 · function

```
TSharedPtr<ISyntaxTokenizer> FHLSLSyntaxHighlighterMarshaller::CreateTokenizer()
```

Возвращает результат FHlslSyntaxTokenizer::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–93

```
92 Возвращает FHlslSyntaxTokenizer::Create()
```

<a id="sym-1134091"></a>

## FHLSLSyntaxHighlighterMarshaller::ParseTokens

Source/Editor/UnrealEd/Private/Text/HLSLSyntaxHighlighterMarshaller.cpp, строка 95 · function

```
void FHLSLSyntaxHighlighterMarshaller::ParseTokens(const FString & SourceString,FTextLayout & TargetTextLayout,TArray<ISyntaxTokenizer::FTokenizedLine> TokenizedLines)
```

AST · строки 95–110

```
97 Объявляет — TArray<FTextLayout::FNewLineData> LinesToAdd;
98 Вызывает LinesToAdd.Reserve(TokenizedLines.Num())
101 Объявляет — int32 LineNo = 0;
102 Объявляет — EParseState ParseState = EParseState::None;
103 Перебор — for(const ISyntaxTokenizer::FTokenizedLine& TokenizedLine : TokenizedLines)
105   Вызывает LinesToAdd.Add(ProcessTokenizedLine(TokenizedLine, LineNo, SourceString, ParseState))
106   Операция — LineNo++
109 Вызывает TargetTextLayout.AddLines(LinesToAdd)
```

<a id="sym-1134092"></a>

## FHLSLSyntaxHighlighterMarshaller::ProcessTokenizedLine

Source/Editor/UnrealEd/Private/Text/HLSLSyntaxHighlighterMarshaller.cpp, строка 112 · function

```
FTextLayout::FNewLineData FHLSLSyntaxHighlighterMarshaller::ProcessTokenizedLine(const ISyntaxTokenizer::FTokenizedLine & TokenizedLine,const int32 & LineNumber,const FString & SourceString,EParseState & ParseState)
```

AST · строки 112–239

```
114 Объявляет — TSharedRef<FString> ModelString = MakeShareable(new FString());
115 Объявляет — TArray< TSharedRef< IRun > > Runs;
117 Перебор — for(const ISyntaxTokenizer::FToken& Token : TokenizedLine.Tokens)
119   Объявляет — const FString TokenText = SourceString.Mid(Token.Range.BeginIndex, Token.Range.Len());
121   Объявляет — const FTextRange ModelRange(ModelString->Len(), ModelString->Len() + TokenText.Len());
122   Вызывает ModelString->Append(TokenText)
124   Объявляет — FRunInfo RunInfo(TEXT("SyntaxHighlight.HLSL.Normal"));
125   Объявляет — FTextBlockStyle TextBlockStyle = SyntaxTextStyle.NormalTextStyle;
127   Объявляет — const bool bIsWhitespace = FString(TokenText).TrimEnd().IsEmpty();
128   Если (!bIsWhitespace)
130     Объявляет — bool bHasMatchedSyntax = false;
131     Если (Token.Type == ISyntaxTokenizer::ETokenType::Syntax)
133       Если (ParseState == EParseState::None && TokenText == TEXT("\""))
135         Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.HLSL.String")
136         Записывает в TextBlockStyle значение SyntaxTextStyle.StringTextStyle
137         Записывает в ParseState значение EParseState::LookingForString
138         Записывает в bHasMatchedSyntax значение true
140       Иначе
140         Если (ParseState == EParseState::LookingForString && TokenText == TEXT("\""))
142           Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.HLSL.Normal")
143           Записывает в TextBlockStyle значение SyntaxTextStyle.NormalTextStyle
144           Записывает в ParseState значение EParseState::None
146         Иначе
146           Если (ParseState == EParseState::None && TokenText == TEXT("\'"))
148             Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.HLSL.String")
149             Записывает в TextBlockStyle значение SyntaxTextStyle.StringTextStyle
150             Записывает в ParseState значение EParseState::LookingForCharacter
151             Записывает в bHasMatchedSyntax значение true
153           Иначе
153             Если (ParseState == EParseState::LookingForCharacter && TokenText == TEXT("\'"))
155               Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.HLSL.Normal")
156               Записывает в TextBlockStyle значение SyntaxTextStyle.NormalTextStyle
157               Записывает в ParseState значение EParseState::None
159             Иначе
159               Если (ParseState == EParseState::None && TokenText.StartsWith(TEXT("#")))
161                 Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.HLSL.PreProcessorKeyword")
162                 Записывает в TextBlockStyle значение SyntaxTextStyle.PreProcessorKeywordTextStyle
163                 Записывает в ParseState значение EParseState::None
165               Иначе
165                 Если (ParseState == EParseState::None && TokenText == TEXT("//"))
167                   Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.HLSL.Comment")
168                   Записывает в TextBlockStyle значение SyntaxTextStyle.CommentTextStyle
169                   Записывает в ParseState значение EParseState::LookingForSingleLineComment
171                 Иначе
171                   Если (ParseState == EParseState::None && TokenText == TEXT("/*"))
173                     Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.HLSL.Comment")
174                     Записывает в TextBlockStyle значение SyntaxTextStyle.CommentTextStyle
175                     Записывает в ParseState значение EParseState::LookingForMultiLineComment
177                   Иначе
177                     Если (ParseState == EParseState::LookingForMultiLineComment && TokenText == TEXT("*/"))
179                       Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.HLSL.Comment")
180                       Записывает в TextBlockStyle значение SyntaxTextStyle.CommentTextStyle
181                       Записывает в ParseState значение EParseState::None
183                     Иначе
183                       Если (ParseState == EParseState::None && TChar<TCHAR>::IsIdentifier(TokenText[0]))
185                         Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.HLSL.Keyword")
186                         Записывает в TextBlockStyle значение SyntaxTextStyle.KeywordTextStyle
187                         Записывает в ParseState значение EParseState::None
189                       Иначе
189                         Если (ParseState == EParseState::None && !TChar<TCHAR>::IsIdentifier(TokenText[0]))
191                           Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.HLSL.Operator")
192                           Записывает в TextBlockStyle значение SyntaxTextStyle.OperatorTextStyle
193                           Записывает в ParseState значение EParseState::None
199     Если (Token.Type == ISyntaxTokenizer::ETokenType::Literal || !bHasMatchedSyntax)
201       Если (ParseState == EParseState::LookingForString)
203         Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.HLSL.String")
204         Записывает в TextBlockStyle значение SyntaxTextStyle.StringTextStyle
206       Иначе
206         Если (ParseState == EParseState::LookingForCharacter)
208           Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.HLSL.String")
209           Записывает в TextBlockStyle значение SyntaxTextStyle.StringTextStyle
211         Иначе
211           Если (ParseState == EParseState::LookingForSingleLineComment)
213             Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.HLSL.Comment")
214             Записывает в TextBlockStyle значение SyntaxTextStyle.CommentTextStyle
216           Иначе
216             Если (ParseState == EParseState::LookingForMultiLineComment)
218               Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.HLSL.Comment")
219               Записывает в TextBlockStyle значение SyntaxTextStyle.CommentTextStyle
223     Объявляет — TSharedRef< ISlateRun > Run = FSlateTextRun::Create(RunInfo, ModelString, TextBlockStyle, ModelRange);
224     Вызывает Runs.Add(Run)
226   Иначе
228     Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.HLSL.WhiteSpace")
229     Объявляет — TSharedRef< ISlateRun > Run = FWhiteSpaceTextRun::Create(RunInfo, ModelString, TextBlockStyle, ModelRange, 4);
230     Вызывает Runs.Add(Run)
234 Если (ParseState != EParseState::LookingForMultiLineComment)
236   Записывает в ParseState значение EParseState::None
238 Возвращает FTextLayout::FNewLineData(MoveTemp(ModelString), MoveTemp(Runs))
```

<a id="sym-1134093"></a>

## FHLSLSyntaxHighlighterMarshaller::FHLSLSyntaxHighlighterMarshaller

Source/Editor/UnrealEd/Private/Text/HLSLSyntaxHighlighterMarshaller.cpp, строка 241 · function

```
FHLSLSyntaxHighlighterMarshaller::FHLSLSyntaxHighlighterMarshaller(TSharedPtr<ISyntaxTokenizer> InTokenizer,const FSyntaxTextStyle & InSyntaxTextStyle)
```

AST · строки 241–245

```
241 Инициализирует — : FSyntaxHighlighterTextLayoutMarshaller(MoveTemp(InTokenizer)) , SyntaxTextStyle(InSyntaxTextStyle)
244 Пустое тело функции.
```

<a id="sym-1134094"></a>

## FHlslSyntaxTokenizer::Create

Source/Editor/UnrealEd/Private/Text/HLSLSyntaxTokenizer.cpp, строка 399 · function

```
TSharedRef<FHlslSyntaxTokenizer> FHlslSyntaxTokenizer::Create()
```

AST · строки 399–402

```
401 Возвращает MakeShareable(new FHlslSyntaxTokenizer())
```

<a id="sym-1134095"></a>

## FHlslSyntaxTokenizer::Process

Source/Editor/UnrealEd/Private/Text/HLSLSyntaxTokenizer.cpp, строка 404 · function

```
void FHlslSyntaxTokenizer::Process(TArray<FTokenizedLine> & OutTokenizedLines,const FString & Input)
```

AST · строки 404–416

```
406 Ветка препроцессора — #if UE_ENABLE_ICU
407   Объявляет — TArray<FTextRange> LineRanges;
408   Вызывает FTextRange::CalculateLineRangesFromString(Input, LineRanges)
409   Вызывает TokenizeLineRanges(Input, LineRanges, OutTokenizedLines)
410   Ветка препроцессора — #else
411     Объявляет — FTokenizedLine FakeTokenizedLine;
412     Записывает в FakeTokenizedLine.Range значение FTextRange(0, Input.Len())
413     Вызывает FakeTokenizedLine.Tokens.Emplace(FToken(ETokenType::Literal, FakeTokenizedLine.Range))
414     Вызывает OutTokenizedLines.Add(FakeTokenizedLine)
```

<a id="sym-1134096"></a>

## FHlslSyntaxTokenizer::FHlslSyntaxTokenizer

Source/Editor/UnrealEd/Private/Text/HLSLSyntaxTokenizer.cpp, строка 418 · function

```
FHlslSyntaxTokenizer::FHlslSyntaxTokenizer()
```

AST · строки 418–443

```
421 Перебор — for(const auto& Operator : HlslOperators)
423   Вызывает Operators.Emplace(Operator)
427 Перебор — for(const auto& Keyword : HlslKeywords)
429   Вызывает Keywords.Emplace(Keyword)
433 Перебор — for(const auto& PreProcessorKeyword : HlslPreProcessorKeywords)
435   Вызывает Keywords.Emplace(PreProcessorKeyword)
439 Перебор — for (const auto& Function : HlslSymbols)
441   Вызывает Keywords.Emplace(Function)
```

<a id="sym-1134097"></a>

## FHlslSyntaxTokenizer::TokenizeLineRanges

Source/Editor/UnrealEd/Private/Text/HLSLSyntaxTokenizer.cpp, строка 445 · function

```
void FHlslSyntaxTokenizer::TokenizeLineRanges(const FString & Input,const TArray<FTextRange> & LineRanges,TArray<FTokenizedLine> & OutTokenizedLines)
```

AST · строки 445–556

```
448 Перебор — for(const FTextRange& LineRange : LineRanges)
450   Объявляет — FTokenizedLine TokenizedLine;
451   Записывает в TokenizedLine.Range значение LineRange
453   Если (TokenizedLine.Range.IsEmpty())
455     Вызывает TokenizedLine.Tokens.Emplace(FToken(ETokenType::Literal, TokenizedLine.Range))
457   Иначе
459     Объявляет — int32 CurrentOffset = LineRange.BeginIndex;
461     Цикл с условием — while(CurrentOffset < LineRange.EndIndex)
463       Объявляет — const TCHAR* CurrentString = &Input[CurrentOffset];
464       Объявляет — const TCHAR CurrentChar = Input[CurrentOffset];
466       Объявляет — bool bHasMatchedSyntax = false;
469       Перебор — for(const FString& Operator : Operators)
471         Если (FCString::Strncmp(CurrentString, *Operator, Operator.Len()) == 0)
473           Объявляет — const int32 SyntaxTokenEnd = CurrentOffset + Operator.Len();
474           Вызывает TokenizedLine.Tokens.Emplace(FToken(ETokenType::Syntax, FTextRange(CurrentOffset, SyntaxTokenEnd)))
476           Вызывает check(SyntaxTokenEnd <= LineRange.EndIndex)
478           Записывает в bHasMatchedSyntax значение true
479           Записывает в CurrentOffset значение SyntaxTokenEnd
480           Выходит из ближайшего цикла или switch — break;
484       Если (bHasMatchedSyntax)
486         Переходит к следующей итерации — continue;
489       Объявляет — int32 PeekOffset = CurrentOffset + 1;
490       Если (CurrentChar == TEXT('#'))
494         Цикл с условием — while(PeekOffset < LineRange.EndIndex)
496           Объявляет — const TCHAR PeekChar = Input[PeekOffset];
498           Если (!TChar<TCHAR>::IsAlpha(PeekChar))
500             Выходит из ближайшего цикла или switch — break;
503           Операция — PeekOffset++
506       Иначе
506         Если (TChar<TCHAR>::IsAlpha(CurrentChar))
511           Цикл с условием — while(PeekOffset < LineRange.EndIndex)
513             Объявляет — const TCHAR PeekChar = Input[PeekOffset];
515             Если (!TChar<TCHAR>::IsIdentifier(PeekChar))
517               Выходит из ближайшего цикла или switch — break;
520             Операция — PeekOffset++
524       Объявляет — const int32 CurrentStringLength = PeekOffset - CurrentOffset;
527       Перебор — for(const FString& Keyword : Keywords)
529         Если (FCString::Strncmp(CurrentString, *Keyword, FMath::Max(CurrentStringLength, Keyword.Len())) == 0)
531           Объявляет — const int32 SyntaxTokenEnd = CurrentOffset + CurrentStringLength;
532           Вызывает TokenizedLine.Tokens.Emplace(FToken(ETokenType::Syntax, FTextRange(CurrentOffset, SyntaxTokenEnd)))
534           Вызывает check(SyntaxTokenEnd <= LineRange.EndIndex)
536           Записывает в bHasMatchedSyntax значение true
537           Записывает в CurrentOffset значение SyntaxTokenEnd
538           Выходит из ближайшего цикла или switch — break;
542       Если (bHasMatchedSyntax)
544         Переходит к следующей итерации — continue;
548       Объявляет — const int32 TextTokenEnd = CurrentOffset + CurrentStringLength;
549       Вызывает TokenizedLine.Tokens.Emplace(FToken(ETokenType::Literal, FTextRange(CurrentOffset, TextTokenEnd)))
550       Записывает в CurrentOffset значение TextTokenEnd
554   Вызывает OutTokenizedLines.Add(TokenizedLine)
```

<a id="sym-1134098"></a>

## FSimpleElementTexture2DPreviewPS::DECLARE_GLOBAL_SHADER

Source/Editor/UnrealEd/Private/Texture2DPreview.cpp, строка 29 · prototype

```
FSimpleElementTexture2DPreviewPS::DECLARE_GLOBAL_SHADER(FSimpleElementTexture2DPreviewPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1134099"></a>

## FSimpleElementTexture2DPreviewPS::SHADER_USE_PARAMETER_STRUCT

Source/Editor/UnrealEd/Private/Texture2DPreview.cpp, строка 30 · prototype

```
FSimpleElementTexture2DPreviewPS::SHADER_USE_PARAMETER_STRUCT(FSimpleElementTexture2DPreviewPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1134100"></a>

## FSimpleElementTexture2DPreviewPS::ShouldCompilePermutation

Source/Editor/UnrealEd/Private/Texture2DPreview.cpp, строка 38 · function

```
bool FSimpleElementTexture2DPreviewPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 38–59

```
40 Если (!IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5))
42   Возвращает false
45 Если (IsConsolePlatform(Parameters.Platform))
47   Возвращает false
50 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
53 Если (PermutationVector.Get<FVirtualTextureDim>() && PermutationVector.Get<FTexture2DArrayDim>())
55   Возвращает false
58 Возвращает true
```

<a id="sym-1134101"></a>

## FBatchedElementTexture2DPreviewParameters::BindShaders

Source/Editor/UnrealEd/Private/Texture2DPreview.cpp, строка 85 · function

```
void FBatchedElementTexture2DPreviewParameters::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

AST · строки 85–172

```
94 Объявляет — TShaderMapRef<FSimpleElementVS> VertexShader(GetGlobalShaderMap(InFeatureLevel));
96 Объявляет — FSimpleElementTexture2DPreviewPS::FPermutationDomain PermutationVector;
97 Вызывает PermutationVector.Set<FSimpleElementTexture2DPreviewPS::FVirtualTextureDim>(bIsVirtualTexture)
98 Вызывает PermutationVector.Set<FSimpleElementTexture2DPreviewPS::FTexture2DArrayDim>(bIsTextureArray)
99 Объявляет — TShaderMapRef<FSimpleElementTexture2DPreviewPS> PixelShader(GetGlobalShaderMap(InFeatureLevel), PermutationVector);
101 Объявляет — FSimpleElementTexture2DPreviewPS::FParameters Parameters{};
103 Если (bIsVirtualTexture)
105   Объявляет — FVirtualTexture2DResource* VirtualTextureValue = (FVirtualTexture2DResource*)Texture;
106   Объявляет — IAllocatedVirtualTexture* AllocatedVT = VirtualTextureValue->AcquireAllocatedVT();
108   Записывает в Parameters.InPhysicalTexture значение AllocatedVT->GetPhysicalTextureSRV((uint32)LayerIndex, Texture->bSRGB)
109   Записывает в Parameters.InTextureSampler значение VirtualTextureValue->SamplerStateRHI.GetReference()
111   Записывает в Parameters.InPageTableTexture0 значение AllocatedVT->GetPageTableTexture(0u)
112   Записывает в Parameters.InPageTableTexture1 значение AllocatedVT->GetNumPageTableTextures() > 1u ? AllocatedVT->GetPageTableTexture(1u) : GBlackTexture->TextureRHI.GetReference()
114   Объявляет — FUintVector4 VTPackedPageTableUniform[2];
115   Объявляет — FUintVector4 VTPackedUniform;
117   Вызывает AllocatedVT->GetPackedPageTableUniform(VTPackedPageTableUniform)
118   Вызывает AllocatedVT->GetPackedUniform(&VTPackedUniform, (uint32)LayerIndex)
120   Записывает в Parameters.VTPackedPageTableUniform[0] значение VTPackedPageTableUniform[0]
121   Записывает в Parameters.VTPackedPageTableUniform[1] значение VTPackedPageTableUniform[1]
122   Записывает в Parameters.VTPackedUniform значение VTPackedUniform
124 Иначе
124   Если (Texture != nullptr)
126     Если (bIsTextureArray)
128       Записывает в Parameters.InTextureArray значение Texture->TextureRHI
130     Иначе
132       Записывает в Parameters.InTexture значение Texture->TextureRHI
134     Записывает в Parameters.InTextureSampler значение Texture->SamplerStateRHI.GetReference()
137 Если (bUsePointSampling)
139   Записывает в Parameters.InTextureSampler значение TStaticSamplerState<SF_Point>::GetRHI()
142 Записывает в Parameters.ColorWeights значение FMatrix44f(ColorWeights)
143 Записывает в Parameters.PackedParams значение FVector4f(InGamma, MipLevel, bIsNormalMap ? 1.0f : -1.0f, bIsSingleVTPhysicalSpace ? 0 : LayerIndex)
146 Если (bIsTextureArray)
148   Записывает в Parameters.NumSlices значение Texture != nullptr ? static_cast<float>(Texture->GetSizeZ()) : 1.0f
149   Записывает в Parameters.SliceIndex значение SliceIndex
152 Записывает в Parameters.TextureComponentReplicate значение (Texture && Texture->bGreyScaleFormat) ? FLinearColor(1, 0, 0, 0) : FLinearColor(0, 0, 0, 0)
153 Записывает в Parameters.TextureComponentReplicateAlpha значение (Texture && Texture->bGreyScaleFormat) ? FLinearColor(1, 0, 0, 0) : FLinearColor(0, 0, 0, 1)
156 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GSimpleElementVertexDeclaration.VertexDeclarationRHI
157 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
158 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
159 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
161 Если (bIsSingleChannelFormat)
163   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
166 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
167 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
169 Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, InTransform)
171 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), Parameters)
```

<a id="sym-1134102"></a>

## UE::TextureAssetActionsInternal::STextureActionDlg::STextureActionDlg

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 73 · prototype

```
UE::TextureAssetActionsInternal::STextureActionDlg::STextureActionDlg(const TArray<UTexture * > & Textures,ETextureAction Act)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134158)

<a id="sym-1134103"></a>

## UE::TextureAssetActionsInternal::STextureActionDlg::ShowModal

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 76 · prototype

```
EResult UE::TextureAssetActionsInternal::STextureActionDlg::ShowModal()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134159)

Комментарий исходника

```
Shows the dialog box and waits for the user to respond.
```

<a id="sym-1134104"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 89 · function

```
UE::TextureAssetActionsInternal::STextureAssetList::SLATE_BEGIN_ARGS(STextureAssetList)
```

AST · строки 89–90

```
90 Пустое тело функции.
```

<a id="sym-1134105"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::SLATE_ATTRIBUTE

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 92 · prototype

```
UE::TextureAssetActionsInternal::STextureAssetList::SLATE_ATTRIBUTE(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Window in which this widget resides
```

<a id="sym-1134106"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::Init

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 96 · prototype

```
void UE::TextureAssetActionsInternal::STextureAssetList::Init(const TArray<UTexture * > & Textures,ETextureAction Act)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134132)

<a id="sym-1134107"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetUserResponse

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 98 · prototype

```
STextureActionDlg::EResult UE::TextureAssetActionsInternal::STextureAssetList::GetUserResponse() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134133)

<a id="sym-1134108"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::UpdateList

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 102 · prototype

```
void UE::TextureAssetActionsInternal::STextureAssetList::UpdateList()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134145)

<a id="sym-1134109"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::DoAction

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 103 · prototype

```
void UE::TextureAssetActionsInternal::STextureAssetList::DoAction()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134142)

<a id="sym-1134110"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::CreateAssetLine

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 108 · prototype

```
TSharedRef<SWidget> UE::TextureAssetActionsInternal::STextureAssetList::CreateAssetLine(int index,const UTexture * Texture,const EAssetActionStatus Status,const FString & EnabledActionString,const FString & DescriptionString)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134136)

Комментарий исходника

```
Creates a single line showing an asset and it's status related to VT conversion
```

<a id="sym-1134111"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::OnButtonClick

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 112 · prototype

```
FReply UE::TextureAssetActionsInternal::STextureAssetList::OnButtonClick(STextureActionDlg::EResult ButtonID)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134146)

<a id="sym-1134112"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::OnThresholdChanged

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 114 · prototype

```
void UE::TextureAssetActionsInternal::STextureAssetList::OnThresholdChanged(TSharedPtr<int32> InSelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134147)

<a id="sym-1134113"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetThresholdText

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 116 · prototype

```
FText UE::TextureAssetActionsInternal::STextureAssetList::GetThresholdText() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134148)

<a id="sym-1134114"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::OnGenerateThresholdWidget

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 118 · prototype

```
TSharedRef<SWidget> UE::TextureAssetActionsInternal::STextureAssetList::OnGenerateThresholdWidget(TSharedPtr<int32> InItem)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134149)

<a id="sym-1134115"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::OnExpanderClicked

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 120 · prototype

```
FReply UE::TextureAssetActionsInternal::STextureAssetList::OnExpanderClicked(int index)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134150)

<a id="sym-1134116"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetOkButtonEnabled

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 122 · prototype

```
bool UE::TextureAssetActionsInternal::STextureAssetList::GetOkButtonEnabled() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134151)

<a id="sym-1134117"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetDetailVisibility

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 124 · prototype

```
EVisibility UE::TextureAssetActionsInternal::STextureAssetList::GetDetailVisibility(int index) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134152)

<a id="sym-1134118"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetExpanderImage

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 126 · prototype

```
const FSlateBrush * UE::TextureAssetActionsInternal::STextureAssetList::GetExpanderImage(int index) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134153)

<a id="sym-1134119"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetIntroMessageVisibility

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 128 · prototype

```
EVisibility UE::TextureAssetActionsInternal::STextureAssetList::GetIntroMessageVisibility() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134154)

<a id="sym-1134120"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetErrorMessageVisibility

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 130 · prototype

```
EVisibility UE::TextureAssetActionsInternal::STextureAssetList::GetErrorMessageVisibility() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134155)

<a id="sym-1134121"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetThresholdVisibility

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 132 · function

```
EVisibility UE::TextureAssetActionsInternal::STextureAssetList::GetThresholdVisibility() const
```

AST · строки 132–135

```
134 Возвращает ( Action == ETextureAction::Resize || Action == ETextureAction::ResizePow2 || Action == ETextureAction::JPEG ) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1134122"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetNMK16Visibility

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 137 · function

```
EVisibility UE::TextureAssetActionsInternal::STextureAssetList::GetNMK16Visibility() const
```

AST · строки 137–140

```
139 Возвращает ( Action == ETextureAction::ConvertTo8bit ) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1134123"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::HandleNMK16CheckBoxIsChecked

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 141 · function

```
ECheckBoxState UE::TextureAssetActionsInternal::STextureAssetList::HandleNMK16CheckBoxIsChecked() const
```

Выбирает возвращаемое выражение по условию bNormalMapsKeep16bits. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 141–144

```
143 Возвращает bNormalMapsKeep16bits ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1134124"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::HandleNMK16CheckBoxCheckedStateChanged

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 145 · function

```
void UE::TextureAssetActionsInternal::STextureAssetList::HandleNMK16CheckBoxCheckedStateChanged(ECheckBoxState InNewState)
```

AST · строки 145–149

```
147 Записывает в bNormalMapsKeep16bits значение ( InNewState == ECheckBoxState::Checked )
148 Вызывает UpdateList()
```

<a id="sym-1134125"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::HandleShowExcludedCheckBoxIsChecked

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 151 · function

```
ECheckBoxState UE::TextureAssetActionsInternal::STextureAssetList::HandleShowExcludedCheckBoxIsChecked() const
```

Выбирает возвращаемое выражение по условию bShowExcluded. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 151–154

```
153 Возвращает bShowExcluded ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1134126"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::HandleShowExcludedCheckBoxCheckedStateChanged

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 155 · function

```
void UE::TextureAssetActionsInternal::STextureAssetList::HandleShowExcludedCheckBoxCheckedStateChanged(ECheckBoxState InNewState)
```

AST · строки 155–159

```
157 Записывает в bShowExcluded значение ( InNewState == ECheckBoxState::Checked )
158 Вызывает UpdateList()
```

<a id="sym-1134127"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetIntroMessage

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 161 · prototype

```
FText UE::TextureAssetActionsInternal::STextureAssetList::GetIntroMessage() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134156)

<a id="sym-1134128"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetErrorMessage

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 163 · prototype

```
FText UE::TextureAssetActionsInternal::STextureAssetList::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134157)

<a id="sym-1134129"></a>

## UE::TextureAssetActionsInternal::TAA_DialogTitle

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 198 · function

```
FText UE::TextureAssetActionsInternal::TAA_DialogTitle(ETextureAction Act)
```

AST · строки 198–208

```
200 Выбор ветви — switch(Act)
202   Ветка ETextureAction::Resize
202     Возвращает LOCTEXT("TAA_Title_Resize", "Texture Asset : Resize Source")
203   Ветка ETextureAction::ResizePow2
203     Возвращает LOCTEXT("TAA_Title_ResizePow2", "Texture Asset : Resize Source To Power of Two")
204   Ветка ETextureAction::ConvertTo8bit
204     Возвращает LOCTEXT("TAA_Title_Convert", "Texture Asset : Convert To 8 bit or minimum viable bit depth")
205   Ветка ETextureAction::JPEG
205     Возвращает LOCTEXT("TAA_Title_JPEG", "Texture Asset : Compress with JPEG")
206   Ветка default
206     Вызывает check(0)
206     Возвращает FText()
```

<a id="sym-1134130"></a>

## UE::TextureAssetActionsInternal::TAA_Intro

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 210 · function

```
FText UE::TextureAssetActionsInternal::TAA_Intro(ETextureAction Act)
```

AST · строки 210–220

```
212 Выбор ветви — switch(Act)
214   Ветка ETextureAction::Resize
214     Возвращает LOCTEXT("TAA_Intro_Resize", "Reduce size of Texture Source to compact uassets.  Resizing is done using mip filter, in power of two steps.  LODBias is adjusted but platform built size may change.")
215   Ветка ETextureAction::ResizePow2
215     Возвращает LOCTEXT("TAA_Intro_ResizePow2", "Change Texture Source dimensions to the nearest power or two.  May shrink or enlarge depending on which is closer.  Only textures larger than threshold are changed.  Does not resize to be <= threshold size, that's just a selection filter.")
216   Ветка ETextureAction::ConvertTo8bit
216     Возвращает LOCTEXT("TAA_Intro_Convert", "Convert Texture Source to 8 bit, Normals to 8 or 16, HDR to 16F.  Only converts if bits per pixel goes down.  Output built texture may change.  Make sure CompressionSetting and SRGB are set correctly first!")
217   Ветка ETextureAction::JPEG
217     Возвращает LOCTEXT("TAA_Intro_JPEG", "Compress Texture Source with JPEG.  Only works on 8 bit, 2D simple textures.  Greatly reduces uasset size with some loss of quality.  Does not affect in-game size.")
218   Ветка default
218     Вызывает check(0)
218     Возвращает FText()
```

<a id="sym-1134131"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::Construct

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 222 · function

```
void UE::TextureAssetActionsInternal::STextureAssetList::Construct(const FArguments & InArgs)
```

AST · строки 222–427

```
227 Записывает в UserResponse значение STextureActionDlg::Cancel
228 Записывает в ParentWindow значение InArgs._ParentWindow.Get()
229 Объявляет — static FName ErrorIcon = "MessageLog.Error";
231 Цикл — for (int i = 0; i < 16; i++)
233   Вызывает TextureSizes.Add(MakeShareable(new int32(1 << i)))
235 Записывает в ThresholdValue значение *TextureSizes[10]
237 Операция — this->ChildSlot[ SNew(SVerticalBox) // Textbox at the top giving an introductory message + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(STextBlock) .AutoWrapText(true) .Visibility(this, &STextureAssetList::GetIntroMessageVisibility) .Text(this, &STextureAssetList::GetIntroMessage) ] // Error message at the top giving a common error message + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SHorizontalBox) .Visibility(this, &STextureAssetList::GetErrorMessageVisibility) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(ErrorIcon)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .AutoWrapText(true) .Text(this, &STextureAssetList::GetErrorMessage) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SSeparator) ] // The actual list of assets + SVerticalBox::Slot() .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SBorder) [ SNew(SScrollBox) + SScrollBox::Slot() [ SAssignNew(AssetListContainer, SVerticalBox) ] ] ] // The bottom row of widgets: texture size selector + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SHorizontalBox) .Visibility(this, &STextureAssetList::GetThresholdVisibility) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TAA_Size", "Texture size threshold: ")) .AutoWrapText(true) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SComboBox<TSharedPtr<int32>>) .OptionsSource(&TextureSizes) .OnSelectionChanged(this, &STextureAssetList::OnThresholdChanged) .OnGenerateWidget(this, &STextureAssetList::OnGenerateThresholdWidget) .InitiallySelectedItem(TextureSizes[10]) [ SNew(STextBlock) .Text(this, &STextureAssetList::GetThresholdText) ] ] /* // cannot do Action-dependent setup here :( +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text( Action == ETextureAction::JPEG ? LOCTEXT("TAA_Threshold_JPEG", "included if pixel count >= threshold^2") : LOCTEXT("TAA_Threshold_Resize", "resizes so larger dimension is <= threshold") ) .AutoWrapText(true) ] */ ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SHorizontalBox) .Visibility(this, &STextureAssetList::GetNMK16Visibility) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TAA_NormalMapsKeep16bits", "Normal Maps keep 16 bits: ")) .AutoWrapText(true) ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 2.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &STextureAssetList::HandleNMK16CheckBoxIsChecked) .OnCheckStateChanged(this, &STextureAssetList::HandleNMK16CheckBoxCheckedStateChanged) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TAA_ShowExcluded", "Show Excluded Textures: ")) .AutoWrapText(true) ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 2.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &STextureAssetList::HandleShowExcludedCheckBoxIsChecked) .OnCheckStateChanged(this, &STextureAssetList::HandleShowExcludedCheckBoxCheckedStateChanged) ] ] // Separator + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SSeparator) ] // Dialog ok/cancel buttons + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &STextureAssetList::OnButtonClick, STextureActionDlg::Confirm) .IsEnabled(this, &STextureAssetList::GetOkButtonEnabled) .Text(LOCTEXT("TAA_OK", "OK")) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &STextureAssetList::OnButtonClick, STextureActionDlg::Cancel) .Text(LOCTEXT("TAA_Cancel", "Cancel")) ] ] ]
```

<a id="sym-1134132"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::Init

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 429 · function

```
void UE::TextureAssetActionsInternal::STextureAssetList::Init(const TArray<UTexture * > & Textures,ETextureAction InAction)
```

AST · строки 429–443

```
431 Записывает в Action значение InAction
433 Записывает в IntroMessage значение TAA_Intro(Action)
435 Вызывает TextureList.SetNum(Textures.Num())
436 Цикл — for(int i=0;i<Textures.Num();i++)
438   Записывает в TextureList[i].Texture значение Textures[i]
439   Записывает в TextureList[i].IsEnabled значение true
442 Вызывает UpdateList()
```

<a id="sym-1134133"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetUserResponse

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 445 · function

```
STextureActionDlg::EResult UE::TextureAssetActionsInternal::STextureAssetList::GetUserResponse() const
```

AST · строки 445–448

```
447 Возвращает UserResponse
```

<a id="sym-1134134"></a>

## UE::TextureAssetActionsInternal::AssetActionStatus_Text

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 450 · function

```
FText UE::TextureAssetActionsInternal::AssetActionStatus_Text(EAssetActionStatus Status)
```

AST · строки 450–468

```
452 Выбор ветви — switch(Status)
454   Ветка EAssetActionStatus::Enabled
454     Возвращает FText()
455   Ветка EAssetActionStatus::NoSource
455     Возвращает LOCTEXT("TAAStatus_NoSource", "The texture has no source data; cooked Editor?")
456   Ветка EAssetActionStatus::WrongType
456     Возвращает LOCTEXT("TAAStatus_WrongType", "The texture is not a supported type.")
457   Ветка EAssetActionStatus::UnderSized
457     Возвращает LOCTEXT("TAAStatus_UnderSized", "The texture was under or equal the threshold size.")
458   Ветка EAssetActionStatus::AlreadyPow2
458     Возвращает LOCTEXT("TAAStatus_AlreadyPow2", "The texture is already power of two.")
459   Ветка EAssetActionStatus::HasLayers
459     Возвращает LOCTEXT("TAAStatus_HasLayers", "Textures with more than 1 layer not supported.")
460   Ветка EAssetActionStatus::HasMipsLeaveExisting
460     Возвращает LOCTEXT("TAAStatus_HasMipsLeaveExisting", "Textures has imported mips and LeaveExisting, will not change. (change MipGen if wanted)")
461   Ветка EAssetActionStatus::Already8bit
461     Возвращает LOCTEXT("TAAStatus_Already8", "Texture format is already minimum bit depth.")
462   Ветка EAssetActionStatus::DontChangeJPEG
462     Возвращает LOCTEXT("TAAStatus_JPEG", "Texture source is JPEG compressed, will not change.")
463   Ветка EAssetActionStatus::MustBe8BitForJPEG
463     Возвращает LOCTEXT("TAAStatus_MustBe8BitForJPEG", "Texture source must be 8 bit for JPEG; change bit depth first.")
464   Ветка default
465     Вызывает check(0)
466     Возвращает FText()
```

<a id="sym-1134135"></a>

## UE::TextureAssetActionsInternal::GetTextureClassIconName

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 470 · function

```
FName UE::TextureAssetActionsInternal::GetTextureClassIconName(ETextureClass TC)
```

AST · строки 470–501

```
474 Объявляет — static const FName NameTexture2d("ClassIcon.Texture2D");
475 Объявляет — static const FName NameTexture2dArray("ClassIcon.Texture2DArray");
476 Объявляет — static const FName NameTextureCube("ClassIcon.TextureCube");
477 Объявляет — static const FName NameTextureCubeArray("ClassIcon.TextureCubeArray");
478 Объявляет — static const FName NameVolume("ClassIcon.VolumeTexture");
479 Объявляет — static const FName NameRenderTarget("ClassIcon.TextureRenderTarget2D");
480 Объявляет — static const FName NameDefault("ClassIcon.Default");
482 Выбор ветви — switch(TC)
484   Ветка ETextureClass::TwoD
484     Возвращает NameTexture2d
485   Ветка ETextureClass::Cube
485     Возвращает NameTextureCube
486   Ветка ETextureClass::Array
486     Возвращает NameTexture2dArray
487   Ветка ETextureClass::CubeArray
487     Возвращает NameTextureCubeArray
488   Ветка ETextureClass::Volume
488     Возвращает NameVolume
489   Ветка ETextureClass::TwoDDynamic
489     Возвращает NameTexture2d
490   Ветка ETextureClass::RenderTarget
490     Возвращает NameRenderTarget
491   Ветка ETextureClass::Other2DNoSource
491     Возвращает NameTexture2d
493   Ветка ETextureClass::Invalid
494   Ветка ETextureClass::OtherUnknown
495     Возвращает NameDefault
497   Ветка default
498     Вызывает check(0)
499     Возвращает NameDefault
```

<a id="sym-1134136"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::CreateAssetLine

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 503 · function

```
TSharedRef<SWidget> UE::TextureAssetActionsInternal::STextureAssetList::CreateAssetLine(int index,const UTexture * Texture,const EAssetActionStatus Status,const FString & EnabledActionString,const FString & DescriptionString)
```

AST · строки 503–662

```
507 Объявляет — const FAssetData Asset(Texture);
509 Объявляет — FSlateIcon ClassIcon = FSlateIconFinder::FindIconForClass(Texture->GetClass());
510 Если (!ClassIcon.IsSet())
512   Объявляет — FName TextureClassIconName = GetTextureClassIconName(Texture->GetTextureClass());
513   Записывает в ClassIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), TextureClassIconName)
516 Объявляет — FName SeverityIcon = NAME_None;
517 Объявляет — FText DetailedInfoText;
519 Объявляет — bool IsEnabled = ( Status == EAssetActionStatus::Enabled );
521 Если ( IsEnabled )
524   Записывает в DetailedInfoText значение FText::FromString(EnabledActionString)
526 Иначе
529   Записывает в DetailedInfoText значение AssetActionStatus_Text(Status)
531   Если ( Status == EAssetActionStatus::UnderSized || Status == EAssetActionStatus::Already8bit || Status == EAssetActionStatus::AlreadyPow2 )
535     Записывает в SeverityIcon значение "MessageLog.Note"
537   Иначе
539     Записывает в SeverityIcon значение "MessageLog.Error"
553 Объявляет — auto Result = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) // use the whole line [ // Class icon SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SBox) .Padding(2.0f) [ SNew(SImage) .Image(ClassIcon.GetIcon()) ] ] // Error/warning icon + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .Padding(2.0f) [ (SeverityIcon == NAME_None) ? SNullWidget::NullWidget : static_cast<TSharedRef<SWidget>>(SNew(SImage).Image(FAppStyle::GetBrush(SeverityIcon))) ] ] // Fold out button with asset name + SHorizontalBox::Slot() .FillWidth(500.f) // take all the remaining space for this slot //.AutoWidth() .HAlign(HAlign_Left) // this applies to the stuff inside this slot, not the slot itself .VAlign(VAlign_Center) [ (DetailedInfoText.IsEmpty()) ? static_cast<TSharedRef<SWidget>>( SNew(STextBlock) .Text(FText::FromString(Asset.GetObjectPathString())) .Clipping(EWidgetClipping::ClipToBounds) ) : SNew(SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ClickMethod(EButtonClickMethod::MouseDown) .OnClicked(this, &STextureAssetList::OnExpanderClicked, index) .ContentPadding(0.f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) .Clipping(EWidgetClipping::ClipToBounds) //.Text(FText::FromName(Asset.GetObjectPathString())) [ // Fold out icon SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(this, &STextureAssetList::GetExpanderImage, index) .ColorAndOpacity(FSlateColor::UseForeground()) ] // Fold out text + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(Asset.GetObjectPathString())) .ColorAndOpacity( IsEnabled ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()) ] // change color for enabled/not ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Justification(ETextJustify::Right) .Text(FText::FromString(DescriptionString)) .ColorAndOpacity( IsEnabled ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()) ] ] ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(DetailedInfoText) .Visibility(this, &STextureAssetList::GetDetailVisibility, index) ] ;
661 Возвращает Result
```

<a id="sym-1134137"></a>

## UE::TextureAssetActionsInternal::ResizeTextureSourceToPowerOfTwo

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 664 · function

```
bool UE::TextureAssetActionsInternal::ResizeTextureSourceToPowerOfTwo(UTexture * Texture)
```

AST · строки 664–710

```
666 Если ( Texture->Source.AreAllBlocksPowerOfTwo() )
668   Возвращает false
671 Объявляет — const FIntPoint BeforeSourceSize = Texture->Source.GetLogicalSize();
673 Если ( ! UE::TextureUtilitiesCommon::Experimental::ResizeTextureSourceDataToNearestPowerOfTwo(Texture) )
675   Вызывает UE_LOGF(LogTexture, Display, "Texture (%ls) did not resize.", *Texture->GetName())
678   Возвращает false
681 Объявляет — const FIntPoint AfterSourceSize = Texture->Source.GetLogicalSize();
683 Вызывает UE_LOGF(LogTexture, Display, "Texture (%ls) did resize Before Size=%dx%d After Size=%dx%d", *Texture->GetName(), BeforeSourceSize.X,BeforeSourceSize.Y,AfterSourceSize.X,AfterSourceSize.Y)
691 Если ( Texture->MipGenSettings == TMGS_NoMipmaps )
693   Записывает в Texture->MipGenSettings значение TMGS_FromTextureGroup
695 Записывает в Texture->NeverStream значение false
698 Если ( Texture->CompressionSettings == TC_EditorIcon )
700   Записывает в Texture->CompressionSettings значение TC_Default
704 Вызывает UE::TextureUtilitiesCommon::ApplyDefaultsForNewlyImportedTextures(Texture,true)
707 Вызывает Texture->PostEditChange()
709 Возвращает true
```

<a id="sym-1134138"></a>

## UE::TextureAssetActionsInternal::ResizeTextureSource

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 714 · function

```
bool UE::TextureAssetActionsInternal::ResizeTextureSource(UTexture * Texture,int TargetSize)
```

AST · строки 714–775

```
717 Объявляет — const ITargetPlatform* RunningPlatform = GetTargetPlatformManagerRef().GetRunningTargetPlatform();
719 Объявляет — int32 BeforeSizeX;
720 Объявляет — int32 BeforeSizeY;
721 Вызывает Texture->GetBuiltTextureSize(RunningPlatform, BeforeSizeX, BeforeSizeY)
723 Объявляет — const FIntPoint BeforeSourceSize = Texture->Source.GetLogicalSize();
724 Вызывает UE_LOGF(LogTexture, Display, "Texture (%ls) Resizing to <= %d Source Size=%dx%d Built Size=%dx%d", *Texture->GetName() , TargetSize, BeforeSourceSize.X,BeforeSourceSize.Y,BeforeSizeX,BeforeSizeY)
727 Если ( ! UE::TextureUtilitiesCommon::Experimental::DownsizeTextureSourceData(Texture, TargetSize, RunningPlatform))
729   Вызывает UE_LOGF(LogTexture, Display, "Texture (%ls) did not resize.", *Texture->GetName())
732   Возвращает false
735 Объявляет — const FIntPoint AfterSourceSize = Texture->Source.GetLogicalSize();
737 Записывает в Texture->LODBias значение 0
739 Объявляет — int32 AfterSizeX;
740 Объявляет — int32 AfterSizeY;
741 Вызывает Texture->GetBuiltTextureSize(RunningPlatform, AfterSizeX, AfterSizeY)
745 Записывает в Texture->LODBias значение FMath::RoundToInt32( FMath::Log2( (double) FMath::Max(AfterSizeX,AfterSizeY) / FMath::Max(BeforeSizeX,BeforeSizeY) ) )
746 Записывает в Texture->LODBias значение FMath::Max(0,Texture->LODBias)
749 Если ( Texture->LODBias != 0 )
751   Вызывает Texture->GetBuiltTextureSize(RunningPlatform, AfterSizeX, AfterSizeY)
754 Вызывает UE_LOGF(LogTexture, Display, "Texture (%ls) did resize Source Size=%dx%d Built Size=%dx%d", *Texture->GetName(), AfterSourceSize.X,AfterSourceSize.Y,AfterSizeX,AfterSizeY)
757 Если ( BeforeSizeX != AfterSizeX || BeforeSizeY != AfterSizeY )
762   Вызывает UE_LOGF(LogTexture,Display,"DoResizeTextureSource failed to preserve built size; was: %dx%d now: %dx%d on [%ls]", BeforeSizeX,BeforeSizeY, AfterSizeX,AfterSizeY, *Texture->GetFullName())
769 Вызывает UE::TextureUtilitiesCommon::ApplyDefaultsForNewlyImportedTextures(Texture,true)
772 Вызывает Texture->PostEditChange()
774 Возвращает true
```

<a id="sym-1134139"></a>

## UE::TextureAssetActionsInternal::GetReducedTextureSourceFormat

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 777 · function

```
ETextureSourceFormat UE::TextureAssetActionsInternal::GetReducedTextureSourceFormat(const TextureCompressionSettings TC,const ETextureSourceFormat InTSF,const bool NormalMapsKeep16bits)
```

AST · строки 777–899

```
779 Если ( InTSF == TSF_BGRE8 )
782   Возвращает InTSF
785 Объявляет — bool Out8bit = false;
786 Объявляет — bool OutBC45 = false;
787 Объявляет — bool OutHDR = false;
788 Объявляет — bool OutSingleChannel = false;
790 Выбор ветви — switch(TC)
792   Ветка TC_Grayscale
793   Ветка TC_Displacementmap
796     Если ( InTSF == TSF_G16 && NormalMapsKeep16bits )
796       Возвращает InTSF
799   Ветка TC_DistanceFieldFont
800     Записывает в Out8bit значение true
801     Записывает в OutSingleChannel значение true
802     Выходит из ближайшего цикла или switch — break;
804   Ветка TC_Default
805   Ветка TC_Masks
806   Ветка TC_VectorDisplacementmap
807   Ветка TC_EditorIcon
808   Ветка TC_BC7
809   Ветка TC_LQ
810     Записывает в Out8bit значение true
811     Выходит из ближайшего цикла или switch — break;
813   Ветка TC_Normalmap
814     Записывает в OutBC45 значение true
815     Выходит из ближайшего цикла или switch — break;
817   Ветка TC_Alpha
818     Записывает в OutBC45 значение true
819     Записывает в OutSingleChannel значение true
820     Выходит из ближайшего цикла или switch — break;
822   Ветка TC_HDR
823   Ветка TC_HDR_Compressed
824     Записывает в OutHDR значение true
825     Выходит из ближайшего цикла или switch — break;
827   Ветка TC_HalfFloat
828   Ветка TC_SingleFloat
829     Записывает в OutHDR значение true
830     Записывает в OutSingleChannel значение true
831     Выходит из ближайшего цикла или switch — break;
833   Ветка TC_EncodedReflectionCapture
834   Ветка TC_HDR_F32
836     Возвращает InTSF
838   Ветка default
839     Вызывает check(0)
840     Возвращает InTSF
843 Если ( OutBC45 && ! NormalMapsKeep16bits )
846   Записывает в Out8bit значение true
849 Объявляет — ETextureSourceFormat OutTSF = InTSF;
851 Если ( Out8bit )
853   Записывает в OutTSF значение ( OutSingleChannel ) ? TSF_G8 : TSF_BGRA8
855 Иначе
855   Если ( OutBC45 )
857     Вызывает check( NormalMapsKeep16bits )
861     Записывает в OutTSF значение ( OutSingleChannel ) ? TSF_G16 : TSF_RGBA16
863     Если ( OutSingleChannel && InTSF == TSF_BGRA8 )
866       Записывает в OutTSF значение TSF_G8
869   Иначе
871     Вызывает check(OutHDR)
872     Вызывает check( TC != TC_HDR_F32 )
874     Если ( TC == TC_SingleFloat && (InTSF == TSF_RGBA32F || InTSF == TSF_R32F) )
878       Записывает в OutTSF значение TSF_R32F
880     Иначе
882       Записывает в OutTSF значение ( OutSingleChannel ) ? TSF_R16F : TSF_RGBA16F
886 Объявляет — int64 InBPP = FTextureSource::GetBytesPerPixel(InTSF);
887 Объявляет — int64 OutBPP = FTextureSource::GetBytesPerPixel(OutTSF);
889 Если ( InBPP <= OutBPP )
892   Возвращает InTSF
894 Иначе
897   Возвращает OutTSF
```

<a id="sym-1134140"></a>

## UE::TextureAssetActionsInternal::ConvertTo8bitTextureSource

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 901 · function

```
bool UE::TextureAssetActionsInternal::ConvertTo8bitTextureSource(UTexture * Texture,bool NormalMapsKeep16bits)
```

AST · строки 901–926

```
903 Если ( Texture->Source.GetNumLayers() > 1 )
905   Возвращает false
908 Объявляет — ETextureSourceFormat InTSF = Texture->Source.GetFormat();
909 Объявляет — ETextureSourceFormat OutTSF = GetReducedTextureSourceFormat(Texture->CompressionSettings,InTSF,NormalMapsKeep16bits);
910 Если ( InTSF == OutTSF )
912   Возвращает false
915 Вызывает UE_LOGF(LogTexture, Display, "Texture (%ls) changing format from %ls to %ls, TC = %ls", *Texture->GetName() , *StaticEnum<ETextureSourceFormat>()->GetDisplayNameTextByValue(InTSF).ToString(), // these have TSF_ on the strings *StaticEnum<ETextureSourceFormat>()->GetDisplayNameTextByValue(OutTSF).ToString(), *StaticEnum<TextureCompressionSettings>()->GetDisplayNameTextByValue(Texture->CompressionSettings).ToString() )
923 Вызывает UE::TextureUtilitiesCommon::Experimental::ChangeTextureSourceFormat(Texture,OutTSF)
925 Возвращает true
```

<a id="sym-1134141"></a>

## UE::TextureAssetActionsInternal::CompressTextureSourceWithJPEG

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 928 · function

```
bool UE::TextureAssetActionsInternal::CompressTextureSourceWithJPEG(UTexture * Texture)
```

AST · строки 928–939

```
931 Объявляет — bool bDid = UE::TextureUtilitiesCommon::Experimental::CompressTextureSourceWithJPEG(Texture);
933 Вызывает UE_LOGF(LogTexture, Display, "Texture (%ls) %ls", *Texture->GetName() , bDid ? TEXT("was changed to JPEG compression.") : TEXT("was not changed.") )
938 Возвращает bDid
```

<a id="sym-1134142"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::DoAction

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 941 · function

```
void UE::TextureAssetActionsInternal::STextureAssetList::DoAction()
```

AST · строки 941–995

```
943 Объявляет — int NumEnabled = 0;
944 Перебор — for (TextureListEntry & Entry : TextureList)
946   Объявляет — UTexture * Texture = Entry.Texture;
948   Вызывает UE_LOGF(LogTexture, Display, "Texture (%ls) Enabled=%d", *Texture->GetName() , (int)Entry.IsEnabled)
950   Если ( Entry.IsEnabled )
952     Операция — NumEnabled ++
956 Если ( NumEnabled == 0 )
958   Завершает вызов без значения
961 Объявляет — FScopedSlowTask Progress(NumEnabled, LOCTEXT("TAA_Progress", "Applying action to TextureSources ..."));
962 Вызывает Progress.MakeDialog(/*ShowCancelButton*/true)
964 Перебор — for (TextureListEntry & Entry : TextureList)
966   Если ( ! Entry.IsEnabled )
966     Переходит к следующей итерации — continue;
968   Объявляет — UTexture * Texture = Entry.Texture;
970   Вызывает Progress.EnterProgressFrame(1.f)
971   Если (Progress.ShouldCancel())
973     Выходит из ближайшего цикла или switch — break;
976   Выбор ветви — switch(Action)
978     Ветка ETextureAction::Resize
979       Вызывает UE::TextureAssetActionsInternal::ResizeTextureSource(Texture,ThresholdValue)
980       Выходит из ближайшего цикла или switch — break;
981     Ветка ETextureAction::ResizePow2
982       Вызывает UE::TextureAssetActionsInternal::ResizeTextureSourceToPowerOfTwo(Texture)
983       Выходит из ближайшего цикла или switch — break;
984     Ветка ETextureAction::ConvertTo8bit
985       Вызывает UE::TextureAssetActionsInternal::ConvertTo8bitTextureSource(Texture,bNormalMapsKeep16bits)
986       Выходит из ближайшего цикла или switch — break;
987     Ветка ETextureAction::JPEG
988       Вызывает UE::TextureAssetActionsInternal::CompressTextureSourceWithJPEG(Texture)
989       Выходит из ближайшего цикла или switch — break;
990     Ветка default
991       Вызывает check(0)
992       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1134143"></a>

## UE::TextureAssetActionsInternal::GetTextureFilterStatus

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 997 · function

```
EAssetActionStatus UE::TextureAssetActionsInternal::GetTextureFilterStatus(UTexture * Texture,ETextureAction Action,int ThresholdValue,bool bNormalMapsKeep16bits,FString & EnabledActionString,FString & DescriptionString)
```

AST · строки 997–1132

```
1002 Объявляет — EAssetActionStatus Status = EAssetActionStatus::Enabled;
1004 Объявляет — ETextureClass Class = Texture->GetTextureClass();
1008 Если ( Class != ETextureClass::TwoD && Class != ETextureClass::Cube && Class != ETextureClass::Array && Class != ETextureClass::CubeArray && Class != ETextureClass::Volume )
1015   Записывает в Status значение EAssetActionStatus::WrongType
1017 Иначе
1017   Если ( ! Texture->Source.IsValid() )
1019     Записывает в Status значение EAssetActionStatus::NoSource
1021   Иначе
1021     Если ( Texture->Source.GetNumLayers() != 1 )
1023       Записывает в Status значение EAssetActionStatus::HasLayers
1025     Иначе
1025       Если ( Texture->Source.GetNumMips() != 1 && Texture->MipGenSettings == TMGS_LeaveExistingMips )
1027         Записывает в Status значение EAssetActionStatus::HasMipsLeaveExisting
1029       Иначе
1034         Объявляет — const FIntPoint SourceSize = Texture->Source.GetLogicalSize();
1035         Объявляет — const ETextureSourceFormat InTSF = Texture->Source.GetFormat();
1037         Записывает в DescriptionString значение FString::Printf(TEXT("%dx%d %s"),SourceSize.X,SourceSize.Y, ERawImageFormat::GetName( FImageCoreUtils::ConvertToRawImageFormat(InTSF) ))
1039         Если ( Texture->VirtualTextureStreaming )
1041           Обновляет DescriptionString операцией += с FString(TEXT(" VT"))
1043         Если ( Texture->Source.GetSourceCompression() == ETextureSourceCompressionFormat::TSCF_JPEG )
1045           Обновляет DescriptionString операцией += с FString(TEXT(" JPEG"))
1049         Если ( Action == ETextureAction::Resize || Action == ETextureAction::ResizePow2 )
1051           Объявляет — int MaxSize = FMath::Max(SourceSize.X,SourceSize.Y);
1053           Если ( Class != ETextureClass::TwoD && Class != ETextureClass::Cube )
1056             Записывает в Status значение EAssetActionStatus::WrongType
1058           Иначе
1058             Если ( Action == ETextureAction::ResizePow2 && Texture->Source.AreAllBlocksPowerOfTwo() )
1060               Записывает в Status значение EAssetActionStatus::AlreadyPow2
1062             Иначе
1062               Если ( MaxSize <= ThresholdValue )
1064                 Записывает в Status значение EAssetActionStatus::UnderSized
1066               Иначе
1072         Иначе
1072           Если ( Action == ETextureAction::ConvertTo8bit )
1074             Объявляет — ETextureSourceFormat OutTSF = GetReducedTextureSourceFormat(Texture->CompressionSettings,InTSF,bNormalMapsKeep16bits);
1075             Если ( InTSF == OutTSF )
1077               Записывает в Status значение EAssetActionStatus::Already8bit
1079             Иначе
1079               Если ( Texture->Source.GetSourceCompression() == ETextureSourceCompressionFormat::TSCF_JPEG )
1082                 Записывает в Status значение EAssetActionStatus::DontChangeJPEG
1084               Иначе
1089                 Записывает в EnabledActionString значение FString::Printf(TEXT("TC=%s will convert to %s"), *StaticEnum<TextureCompressionSettings>()->GetDisplayNameTextByValue(Texture->CompressionSettings).ToString(), ERawImageFormat::GetName( FImageCoreUtils::ConvertToRawImageFormat( OutTSF ) ) )
1094           Иначе
1094             Если ( Action == ETextureAction::JPEG )
1096               Если ( Class != ETextureClass::TwoD || Texture->Source.GetNumBlocks() > 1 || Texture->Source.GetNumSlices() > 1 )
1100                 Записывает в Status значение EAssetActionStatus::WrongType
1102               Иначе
1102                 Если ( Texture->Source.GetSourceCompression() == ETextureSourceCompressionFormat::TSCF_JPEG )
1105                   Записывает в Status значение EAssetActionStatus::DontChangeJPEG
1107                 Иначе
1107                   Если ( InTSF != TSF_BGRA8 && InTSF != TSF_G8 )
1109                     Записывает в Status значение EAssetActionStatus::MustBe8BitForJPEG
1111                   Иначе
1111                     Если ( SourceSize.X < 16 || SourceSize.Y < 16 )
1114                       Записывает в Status значение EAssetActionStatus::UnderSized
1116                     Иначе
1116                       Если ( (int64)SourceSize.X*SourceSize.Y < (int64)ThresholdValue*ThresholdValue )
1118                         Записывает в Status значение EAssetActionStatus::UnderSized
1120                       Иначе
1125             Иначе
1127               Вызывает check(0)
1131 Возвращает Status
```

<a id="sym-1134144"></a>

## UE::TextureAssetActionsInternal::GetTextureFilterEnabled

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1134 · function

```
bool UE::TextureAssetActionsInternal::GetTextureFilterEnabled(UTexture * Texture,ETextureAction Action,int ThresholdValue,bool bNormalMapsKeep16bits,bool * bOutExcludedBecauseAlreadySatisfied)
```

AST · строки 1134–1176

```
1137 Объявляет — FString EnabledActionString;
1138 Объявляет — FString DescriptionString;
1140 Объявляет — EAssetActionStatus Status = GetTextureFilterStatus( Texture, Action, ThresholdValue, bNormalMapsKeep16bits, EnabledActionString, DescriptionString );
1146 Объявляет — bool bDummy;
1147 Если ( bOutExcludedBecauseAlreadySatisfied == nullptr )
1149   Записывает в bOutExcludedBecauseAlreadySatisfied значение &bDummy
1152 Если ( Action == ETextureAction::Resize && Status == EAssetActionStatus::UnderSized )
1154   Записывает в *bOutExcludedBecauseAlreadySatisfied значение true
1155   Возвращает false
1157 Если ( Action == ETextureAction::ResizePow2 && Status == EAssetActionStatus::AlreadyPow2 )
1159   Записывает в *bOutExcludedBecauseAlreadySatisfied значение true
1160   Возвращает false
1162 Если ( Action == ETextureAction::ConvertTo8bit && Status == EAssetActionStatus::Already8bit )
1164   Записывает в *bOutExcludedBecauseAlreadySatisfied значение true
1165   Возвращает false
1167 Если ( Action == ETextureAction::JPEG && Status == EAssetActionStatus::DontChangeJPEG )
1169   Записывает в *bOutExcludedBecauseAlreadySatisfied значение true
1170   Возвращает false
1173 Записывает в *bOutExcludedBecauseAlreadySatisfied значение false
1175 Возвращает ( Status == EAssetActionStatus::Enabled )
```

<a id="sym-1134145"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::UpdateList

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1178 · function

```
void UE::TextureAssetActionsInternal::STextureAssetList::UpdateList()
```

AST · строки 1178–1211

```
1180 Вызывает ExpandedIndexes.SetNum(0)
1182 Вызывает AssetListContainer->ClearChildren()
1183 Объявляет — int32 AssetListContainerIndex = 0;
1186 Цикл — for (int Index=0;Index<TextureList.Num();Index++)
1188   Объявляет — TextureListEntry & Entry = TextureList[Index];
1189   Объявляет — UTexture * Texture = Entry.Texture;
1191   Объявляет — FString EnabledActionString;
1192   Объявляет — FString DescriptionString;
1194   Объявляет — EAssetActionStatus Status = GetTextureFilterStatus( Texture, Action, ThresholdValue, bNormalMapsKeep16bits, EnabledActionString, DescriptionString );
1197   Записывает в Entry.IsEnabled значение ( Status == EAssetActionStatus::Enabled )
1199   Если ( Entry.IsEnabled || bShowExcluded )
1201     Операция — AssetListContainer->AddSlot() .AutoHeight() [ CreateAssetLine(AssetListContainerIndex, Texture, Status, EnabledActionString, DescriptionString) ]
1206     Операция — AssetListContainerIndex++
1210 Записывает в ErrorMessage значение FText()
```

<a id="sym-1134146"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::OnButtonClick

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1213 · function

```
FReply UE::TextureAssetActionsInternal::STextureAssetList::OnButtonClick(STextureActionDlg::EResult ButtonID)
```

AST · строки 1213–1224

```
1215 Вызывает ParentWindow->RequestDestroyWindow()
1216 Записывает в UserResponse значение ButtonID
1218 Если (ButtonID == STextureActionDlg::EResult::Confirm)
1220   Вызывает DoAction()
1223 Возвращает FReply::Handled()
```

<a id="sym-1134147"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::OnThresholdChanged

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1226 · function

```
void UE::TextureAssetActionsInternal::STextureAssetList::OnThresholdChanged(TSharedPtr<int32> InSelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 1226–1230

```
1228 Записывает в ThresholdValue значение *InSelectedItem
1229 Вызывает UpdateList()
```

<a id="sym-1134148"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetThresholdText

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1232 · function

```
FText UE::TextureAssetActionsInternal::STextureAssetList::GetThresholdText() const
```

AST · строки 1232–1235

```
1234 Возвращает FText::FromString(FString::Format(TEXT("{0}"), TArray<FStringFormatArg>({ ThresholdValue })))
```

<a id="sym-1134149"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::OnGenerateThresholdWidget

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1237 · function

```
TSharedRef<SWidget> UE::TextureAssetActionsInternal::STextureAssetList::OnGenerateThresholdWidget(TSharedPtr<int32> InItem)
```

AST · строки 1237–1241

```
1239 Возвращает SNew(STextBlock) .Text(FText::FromString(FString::Format(TEXT("{0}"), TArray<FStringFormatArg>({ *InItem }))))
```

<a id="sym-1134150"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::OnExpanderClicked

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1243 · function

```
FReply UE::TextureAssetActionsInternal::STextureAssetList::OnExpanderClicked(int index)
```

AST · строки 1243–1254

```
1245 Если (ExpandedIndexes.Contains(index))
1247   Вызывает ExpandedIndexes.Remove(index)
1249 Иначе
1251   Вызывает ExpandedIndexes.Add(index)
1253 Возвращает FReply::Handled()
```

<a id="sym-1134151"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetOkButtonEnabled

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1256 · function

```
bool UE::TextureAssetActionsInternal::STextureAssetList::GetOkButtonEnabled() const
```

Возвращает результат ErrorMessage.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1256–1259

```
1258 Возвращает ErrorMessage.IsEmpty()
```

<a id="sym-1134152"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetDetailVisibility

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1261 · function

```
EVisibility UE::TextureAssetActionsInternal::STextureAssetList::GetDetailVisibility(int index) const
```

AST · строки 1261–1264

```
1263 Возвращает (ExpandedIndexes.Contains(index)) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1134153"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetExpanderImage

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1266 · function

```
const FSlateBrush * UE::TextureAssetActionsInternal::STextureAssetList::GetExpanderImage(int index) const
```

AST · строки 1266–1280

```
1268 Объявляет — FName ResourceName;
1269 Если (GetDetailVisibility(index) == EVisibility::Visible)
1271   Объявляет — static FName ExpandedName = "TreeArrow_Expanded";
1272   Записывает в ResourceName значение ExpandedName
1274 Иначе
1276   Объявляет — static FName CollapsedName = "TreeArrow_Collapsed";
1277   Записывает в ResourceName значение CollapsedName
1279 Возвращает FCoreStyle::Get().GetBrush(ResourceName)
```

<a id="sym-1134154"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetIntroMessageVisibility

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1282 · function

```
EVisibility UE::TextureAssetActionsInternal::STextureAssetList::GetIntroMessageVisibility() const
```

AST · строки 1282–1285

```
1284 Возвращает (IntroMessage.IsEmpty()) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1134155"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetErrorMessageVisibility

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1287 · function

```
EVisibility UE::TextureAssetActionsInternal::STextureAssetList::GetErrorMessageVisibility() const
```

AST · строки 1287–1290

```
1289 Возвращает (ErrorMessage.IsEmpty()) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1134156"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetIntroMessage

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1292 · function

```
FText UE::TextureAssetActionsInternal::STextureAssetList::GetIntroMessage() const
```

AST · строки 1292–1295

```
1294 Возвращает IntroMessage
```

<a id="sym-1134157"></a>

## UE::TextureAssetActionsInternal::STextureAssetList::GetErrorMessage

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1297 · function

```
FText UE::TextureAssetActionsInternal::STextureAssetList::GetErrorMessage() const
```

AST · строки 1297–1300

```
1299 Возвращает ErrorMessage
```

<a id="sym-1134158"></a>

## UE::TextureAssetActionsInternal::STextureActionDlg::STextureActionDlg

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1302 · function

```
UE::TextureAssetActionsInternal::STextureActionDlg::STextureActionDlg(const TArray<UTexture * > & Textures,ETextureAction Act)
```

AST · строки 1302–1324

```
1304 Если (FSlateApplication::IsInitialized())
1306   Записывает в DialogWindow значение SNew(SWindow) .Title(TAA_DialogTitle(Act)) .SupportsMinimize(false).SupportsMaximize(false) .ClientSize(FVector2D(1200, 600))
1311   Объявляет — TSharedPtr<SBorder> DialogWrapper = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(4.0f) [ SAssignNew(DialogWidget, STextureAssetList) .ParentWindow(DialogWindow) ];
1321   Вызывает DialogWidget->Init(Textures,Act)
1322   Вызывает DialogWindow->SetContent(DialogWrapper.ToSharedRef())
```

<a id="sym-1134159"></a>

## UE::TextureAssetActionsInternal::STextureActionDlg::ShowModal

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1326 · function

```
STextureActionDlg::EResult UE::TextureAssetActionsInternal::STextureActionDlg::ShowModal()
```

AST · строки 1326–1333

```
1329 Вызывает GEditor->EditorAddModalWindow(DialogWindow.ToSharedRef())
1330 Объявляет — EResult UserResponse = (EResult)DialogWidget->GetUserResponse();
1331 Вызывает DialogWindow->GetParentWindow()->RemoveDescendantWindow(DialogWindow.ToSharedRef())
1332 Возвращает UserResponse
```

<a id="sym-1134160"></a>

## UE::TextureAssetActions::TextureSource_Resize_WithDialog

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1338 · function

```
void UE::TextureAssetActions::TextureSource_Resize_WithDialog(const TArray<UTexture * > & InTextures)
```

Границы Ctags · строки 1338–1342

```
1340 Объявляет — UE::TextureAssetActionsInternal::STextureActionDlg Dlg(InTextures,UE::TextureAssetActionsInternal::ETextureAction::Resize);
1341 Вызывает Dlg.ShowModal()
```

<a id="sym-1134161"></a>

## UE::TextureAssetActions::TextureSource_ConvertTo8bit_WithDialog

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1344 · function

```
void UE::TextureAssetActions::TextureSource_ConvertTo8bit_WithDialog(const TArray<UTexture * > & InTextures)
```

Границы Ctags · строки 1344–1348

```
1346 Объявляет — UE::TextureAssetActionsInternal::STextureActionDlg Dlg(InTextures,UE::TextureAssetActionsInternal::ETextureAction::ConvertTo8bit);
1347 Вызывает Dlg.ShowModal()
```

<a id="sym-1134162"></a>

## UE::TextureAssetActions::TextureSource_JPEG_WithDialog

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1350 · function

```
void UE::TextureAssetActions::TextureSource_JPEG_WithDialog(const TArray<UTexture * > & InTextures)
```

Границы Ctags · строки 1350–1354

```
1352 Объявляет — UE::TextureAssetActionsInternal::STextureActionDlg Dlg(InTextures,UE::TextureAssetActionsInternal::ETextureAction::JPEG);
1353 Вызывает Dlg.ShowModal()
```

<a id="sym-1134163"></a>

## UE::TextureAssetActions::TextureSource_ResizeToPowerOfTwo_WithDialog

Source/Editor/UnrealEd/Private/TextureAssetActions.cpp, строка 1356 · function

```
void UE::TextureAssetActions::TextureSource_ResizeToPowerOfTwo_WithDialog(const TArray<UTexture * > & InTextures)
```

Границы Ctags · строки 1356–1360

```
1358 Объявляет — UE::TextureAssetActionsInternal::STextureActionDlg Dlg(InTextures,UE::TextureAssetActionsInternal::ETextureAction::ResizePow2);
1359 Вызывает Dlg.ShowModal()
```

<a id="sym-1134164"></a>

## UTextureAssetActionsBlueprintFns::ResizeTextureSourceToPowerOfTwo

Source/Editor/UnrealEd/Private/TextureAssetActionsBP.cpp, строка 10 · function

```
ETextureAssetActionsBlueprintReturn UTextureAssetActionsBlueprintFns::ResizeTextureSourceToPowerOfTwo(UTexture * Texture,int FilterThresholdValue)
```

Границы Ctags · строки 10–21

```
12 Объявляет — bool bExcludedBecauseAlreadySatisfied = false;
14 Если ( ! UE::TextureAssetActionsInternal::GetTextureFilterEnabled(Texture,UE::TextureAssetActionsInternal::ETextureAction::ResizePow2,FilterThresholdValue,false,&bExcludedBecauseAlreadySatisfied) )
16   Возвращает bExcludedBecauseAlreadySatisfied ? ETextureAssetActionsBlueprintReturn::AlreadyDone : ETextureAssetActionsBlueprintReturn::Error
19 Объявляет — bool bSuccess = UE::TextureAssetActionsInternal::ResizeTextureSourceToPowerOfTwo(Texture);
20 Возвращает bSuccess ? ETextureAssetActionsBlueprintReturn::Success : ETextureAssetActionsBlueprintReturn::Error
```

<a id="sym-1134165"></a>

## UTextureAssetActionsBlueprintFns::ConvertTo8bitTextureSource

Source/Editor/UnrealEd/Private/TextureAssetActionsBP.cpp, строка 23 · function

```
ETextureAssetActionsBlueprintReturn UTextureAssetActionsBlueprintFns::ConvertTo8bitTextureSource(UTexture * Texture,bool bNormalMapsKeep16bits)
```

Границы Ctags · строки 23–35

```
25 Объявляет — bool bExcludedBecauseAlreadySatisfied = false;
26 Объявляет — int FilterThresholdValue = 1;
28 Если ( ! UE::TextureAssetActionsInternal::GetTextureFilterEnabled(Texture,UE::TextureAssetActionsInternal::ETextureAction::ConvertTo8bit,FilterThresholdValue,bNormalMapsKeep16bits,&bExcludedBecauseAlreadySatisfied) )
30   Возвращает bExcludedBecauseAlreadySatisfied ? ETextureAssetActionsBlueprintReturn::AlreadyDone : ETextureAssetActionsBlueprintReturn::Error
33 Объявляет — bool bSuccess = UE::TextureAssetActionsInternal::ConvertTo8bitTextureSource(Texture,bNormalMapsKeep16bits);
34 Возвращает bSuccess ? ETextureAssetActionsBlueprintReturn::Success : ETextureAssetActionsBlueprintReturn::Error
```

<a id="sym-1134166"></a>

## UTextureAssetActionsBlueprintFns::ResizeTextureSource

Source/Editor/UnrealEd/Private/TextureAssetActionsBP.cpp, строка 37 · function

```
ETextureAssetActionsBlueprintReturn UTextureAssetActionsBlueprintFns::ResizeTextureSource(UTexture * Texture,int TargetSize)
```

Границы Ctags · строки 37–49

```
39 Объявляет — bool bExcludedBecauseAlreadySatisfied = false;
40 Объявляет — int FilterThresholdValue = TargetSize;
42 Если ( ! UE::TextureAssetActionsInternal::GetTextureFilterEnabled(Texture,UE::TextureAssetActionsInternal::ETextureAction::Resize,FilterThresholdValue,false,&bExcludedBecauseAlreadySatisfied) )
44   Возвращает bExcludedBecauseAlreadySatisfied ? ETextureAssetActionsBlueprintReturn::AlreadyDone : ETextureAssetActionsBlueprintReturn::Error
47 Объявляет — bool bSuccess = UE::TextureAssetActionsInternal::ResizeTextureSource(Texture,TargetSize);
48 Возвращает bSuccess ? ETextureAssetActionsBlueprintReturn::Success : ETextureAssetActionsBlueprintReturn::Error
```

<a id="sym-1134167"></a>

## UTextureAssetActionsBlueprintFns::CompressTextureSourceWithJPEG

Source/Editor/UnrealEd/Private/TextureAssetActionsBP.cpp, строка 51 · function

```
ETextureAssetActionsBlueprintReturn UTextureAssetActionsBlueprintFns::CompressTextureSourceWithJPEG(UTexture * Texture,int FilterThresholdValue)
```

Границы Ctags · строки 51–62

```
53 Объявляет — bool bExcludedBecauseAlreadySatisfied = false;
55 Если ( ! UE::TextureAssetActionsInternal::GetTextureFilterEnabled(Texture,UE::TextureAssetActionsInternal::ETextureAction::JPEG,FilterThresholdValue,false,&bExcludedBecauseAlreadySatisfied) )
57   Возвращает bExcludedBecauseAlreadySatisfied ? ETextureAssetActionsBlueprintReturn::AlreadyDone : ETextureAssetActionsBlueprintReturn::Error
60 Объявляет — bool bSuccess = UE::TextureAssetActionsInternal::CompressTextureSourceWithJPEG(Texture);
61 Возвращает bSuccess ? ETextureAssetActionsBlueprintReturn::Success : ETextureAssetActionsBlueprintReturn::Error
```

<a id="sym-1134168"></a>

## FTextureStreamingNotificationImpl::FTextureStreamingNotificationImpl

Source/Editor/UnrealEd/Private/TextureStreamingNotification.cpp, строка 13 · function

```
FTextureStreamingNotificationImpl::FTextureStreamingNotificationImpl()
```

AST · строки 13–15

```
14 Инициализирует — : FGlobalEditorProgressNotification(NSLOCTEXT("StreamingTextures", "StreamingTexturesInProgress", "Streaming Textures"))
15 Пустое тело функции.
```

<a id="sym-1134169"></a>

## FTextureStreamingNotificationImpl::AllowedToStartNotification

Source/Editor/UnrealEd/Private/TextureStreamingNotification.cpp, строка 19 · function

```
bool FTextureStreamingNotificationImpl::AllowedToStartNotification() const
```

AST · строки 19–25

```
23 Объявляет — const int32 NumStreamingTextures = GetNumStreamingTextures();
24 Возвращает !GEditor->PlayWorld && NumStreamingTextures > 300
```

<a id="sym-1134170"></a>

## FTextureStreamingNotificationImpl::UpdateProgress

Source/Editor/UnrealEd/Private/TextureStreamingNotification.cpp, строка 27 · function

```
int32 FTextureStreamingNotificationImpl::UpdateProgress()
```

AST · строки 27–38

```
29 Объявляет — const int32 NumStreamingTextures = GetNumStreamingTextures();
30 Если (NumStreamingTextures > 0)
32   Объявляет — FFormatNamedArguments Args;
33   Вызывает Args.Add(TEXT("NumTextures"), FText::AsNumber(NumStreamingTextures))
34   Вызывает UpdateProgressMessage(FText::Format(NSLOCTEXT("StreamingTextures", "StreamingTexturesInProgressFormat", "Streaming Textures ({NumTextures})"), Args))
37 Возвращает NumStreamingTextures
```

<a id="sym-1134171"></a>

## FTextureStreamingNotificationImpl::GetNumStreamingTextures

Source/Editor/UnrealEd/Private/TextureStreamingNotification.cpp, строка 41 · prototype

```
int32 FTextureStreamingNotificationImpl::GetNumStreamingTextures()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134172)

<a id="sym-1134172"></a>

## FTextureStreamingNotificationImpl::GetNumStreamingTextures

Source/Editor/UnrealEd/Private/TextureStreamingNotification.cpp, строка 47 · function

```
int32 FTextureStreamingNotificationImpl::GetNumStreamingTextures()
```

AST · строки 47–58

```
49 Объявляет — FStreamingManagerCollection& StreamingManagerCollection = IStreamingManager::Get();
51 Если (StreamingManagerCollection.IsTextureStreamingEnabled())
53   Объявляет — IRenderAssetStreamingManager& TextureStreamingManager = StreamingManagerCollection.GetTextureStreamingManager();
54   Возвращает TextureStreamingManager.GetNumWantingResources()
57 Возвращает 0
```

<a id="sym-1134173"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogThumbnailExternalCache,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1134174"></a>

## ThumbnailExternalCache::ResizeThumbnailImage

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 31 · function

```
void ThumbnailExternalCache::ResizeThumbnailImage(FObjectThumbnail & Thumbnail,const int32 NewWidth,const int32 NewHeight)
```

AST · строки 31–39

```
33 Объявляет — FImageView SrcImage = Thumbnail.GetImage();
35 Объявляет — FImage DestImage;
36 Вызывает FImageCore::ResizeImageAllocDest(SrcImage,DestImage,NewWidth,NewHeight)
38 Вызывает Thumbnail.SetImage( MoveTemp(DestImage) )
```

<a id="sym-1134175"></a>

## ThumbnailExternalCache::ResizeThumbnailIfNeeded

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 42 · function

```
bool ThumbnailExternalCache::ResizeThumbnailIfNeeded(FObjectThumbnail & Thumbnail,const int32 MaxImageSize)
```

AST · строки 42–59

```
44 Объявляет — const int32 Width = Thumbnail.GetImageWidth();
45 Объявляет — const int32 Height = Thumbnail.GetImageHeight();
48 Если (Width > MaxImageSize || Height > MaxImageSize)
50   Объявляет — const double ShrinkModifier = (double)FMath::Max<int32>(Width, Height) / (double)MaxImageSize;
51   Объявляет — const int32 NewWidth = FMath::RoundToInt((double)Width / ShrinkModifier);
52   Объявляет — const int32 NewHeight = FMath::RoundToInt((double)Height / ShrinkModifier);
53   Вызывает ResizeThumbnailImage(Thumbnail, NewWidth, NewHeight)
55   Возвращает true
58 Возвращает false
```

<a id="sym-1134176"></a>

## FSaveThumbnailCache::FSaveThumbnailCache

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 71 · prototype

```
FSaveThumbnailCache::FSaveThumbnailCache()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134180)

<a id="sym-1134177"></a>

## FSaveThumbnailCache::~FSaveThumbnailCache

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 72 · prototype

```
FSaveThumbnailCache::~FSaveThumbnailCache()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134181)

<a id="sym-1134178"></a>

## FSaveThumbnailCache::Save

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 74 · prototype

```
void FSaveThumbnailCache::Save(FArchive & Ar,const TArrayView<FAssetData> InAssetDatas,const FThumbnailExternalCacheSettings & InSettings)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134185)

<a id="sym-1134179"></a>

## FSaveThumbnailCache::Save

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 75 · prototype

```
void FSaveThumbnailCache::Save(FArchive & Ar,FCombinedThumbnailCacheToSave & CombinedCache,bool bSort)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134184)

<a id="sym-1134180"></a>

## FSaveThumbnailCache::FSaveThumbnailCache

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 78 · function

```
FSaveThumbnailCache::FSaveThumbnailCache()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-1134181"></a>

## FSaveThumbnailCache::~FSaveThumbnailCache

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 82 · function

```
FSaveThumbnailCache::~FSaveThumbnailCache()
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-1134182"></a>

## FThumbnailExternalCache::LoadCompressAndAppend

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 86 · function

```
void FThumbnailExternalCache::LoadCompressAndAppend(const TArrayView<FAssetData> InAssetDatas,FCombinedThumbnailCacheToSave & CombinedCache)
```

AST · строки 86–156

```
88 Объявляет — const double StartTime = FPlatformTime::Seconds();
90 Операция — struct FAssetToProcess { const FAssetData* AssetData = nullptr; TSharedPtr<FSaveThumbnailCacheTask> Task; }
96 Объявляет — TArray<FAssetToProcess> AssetsToProcess;
97 Вызывает AssetsToProcess.Reserve(InAssetDatas.Num())
99 Вызывает CombinedCache.Tasks.Reserve(CombinedCache.Tasks.Num() + InAssetDatas.Num())
101 Перебор — for (const FAssetData& AssetData : InAssetDatas)
103   Объявляет — FNameBuilder ObjectFullNameBuilder;
104   Вызывает AssetData.GetFullName(ObjectFullNameBuilder)
105   Объявляет — FName ObjectFullName(ObjectFullNameBuilder);
107   Если (!CombinedCache.Tasks.Contains(ObjectFullName))
109     Объявляет — FAssetToProcess& AssetToProcess = AssetsToProcess.AddDefaulted_GetRef();
110     Записывает в AssetToProcess.AssetData значение &AssetData
111     Записывает в AssetToProcess.Task значение MakeShared<FSaveThumbnailCacheTask>()
112     Записывает в AssetToProcess.Task->Name значение ObjectFullName
114     Вызывает CombinedCache.Tasks.Add(ObjectFullName, AssetToProcess.Task)
119 Вызывает Init()
122 Вызывает ParallelFor(AssetsToProcess.Num(), [&AssetsToProcess, &CombinedCache](int32 Index) { FAssetToProcess& AssetToProcess = AssetsToProcess[Index]; if (ThumbnailTools::LoadThumbnailFromPackage(*AssetToProcess.AssetData, AssetToProcess.Task->ObjectThumbnail) && !AssetToProcess.Task->ObjectThumbnail.IsEmpty()) { AssetToProcess.Task->Compress(CombinedCache.Settings); } else { AssetToProcess.Task.Reset(); } })
137 Вызывает CombinedCache.DeduplicateMap.Reserve(CombinedCache.DeduplicateMap.Num() + AssetsToProcess.Num())
138 Перебор — for (FAssetToProcess& AssetToProcess : AssetsToProcess)
140   Если (AssetToProcess.Task.IsValid() && !AssetToProcess.Task->ObjectThumbnail.IsEmpty())
142     Объявляет — FSaveThumbnailCacheDeduplicateKey DeduplicateKey(AssetToProcess.Task->CompressedBytesHash, AssetToProcess.Task->ObjectThumbnail.GetCompressedDataSize());
143     Если (TSharedPtr<FSaveThumbnailCacheTask>* ExistingData = CombinedCache.DeduplicateMap.Find(DeduplicateKey))
146       Записывает в CombinedCache.Tasks[AssetToProcess.Task->Name] значение *ExistingData
148     Иначе
150       Вызывает CombinedCache.DeduplicateMap.Add(DeduplicateKey, AssetToProcess.Task)
155 Обновляет CombinedCache.AccumlatedLoadTime операцией += с FPlatformTime::Seconds() - StartTime
```

<a id="sym-1134183"></a>

## FThumbnailExternalCache::LoadCompressAndAppend::__anon901db1d00102

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 123 · function

```
FThumbnailExternalCache::LoadCompressAndAppend::__anon901db1d00102(int32 Index)
```

Лямбда AST · строки 123–133

```
122 Захват лямбды — [&AssetsToProcess, &CombinedCache]
124 Объявляет — FAssetToProcess& AssetToProcess = AssetsToProcess[Index];
125 Если (ThumbnailTools::LoadThumbnailFromPackage(*AssetToProcess.AssetData, AssetToProcess.Task->ObjectThumbnail) && !AssetToProcess.Task->ObjectThumbnail.IsEmpty())
127   Вызывает AssetToProcess.Task->Compress(CombinedCache.Settings)
129 Иначе
131   Вызывает AssetToProcess.Task.Reset()
```

<a id="sym-1134184"></a>

## FSaveThumbnailCache::Save

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 158 · function

```
void FSaveThumbnailCache::Save(FArchive & Ar,FCombinedThumbnailCacheToSave & CombinedCache,bool bSort)
```

AST · строки 158–269

```
160 Объявляет — const double TimeStart = FPlatformTime::Seconds();
163 Если (bSort)
165   Вызывает CombinedCache.Tasks.KeyStableSort(FNameLexicalLess())
169 Объявляет — TArray<TPair<FName, TSharedPtr<FSaveThumbnailCacheTask>>> AssetsToWrite;
170 Вызывает AssetsToWrite.Reserve(CombinedCache.Tasks.Num())
171 Перебор — for (TPair<FName, TSharedPtr<FSaveThumbnailCacheTask>>& It : CombinedCache.Tasks)
173   Если (It.Value.IsValid() && !It.Value->ObjectThumbnail.IsEmpty())
175     Вызывает AssetsToWrite.Add(It)
179 Объявляет — const int32 NumAssetDatas = AssetsToWrite.Num();
181 Вызывает UE_LOGF(LogThumbnailExternalCache, Log, "Saving thumbnails for %d/%d assets (%d unique thumbnails) to %ls", NumAssetDatas, CombinedCache.Tasks.Num(), CombinedCache.DeduplicateMap.Num(), *Ar.GetArchiveName())
183 Объявляет — FText StatusText = LOCTEXT("SaveStatus", "Saving Thumbnails: {0}");
184 Объявляет — FScopedSlowTask SlowTask((float)NumAssetDatas, FText::Format(StatusText, FText::AsNumber(NumAssetDatas)));
185 Вызывает SlowTask.MakeDialog(/*bShowCancelButton*/ false)
187 Объявляет — const double SaveTimeStart = FPlatformTime::Seconds();
189 Объявляет — TArray<FPackageThumbnailRecord> PackageThumbnailRecords;
190 Вызывает PackageThumbnailRecords.Reset()
191 Вызывает PackageThumbnailRecords.Reserve(NumAssetDatas)
193 Объявляет — TMap<FSaveThumbnailCacheDeduplicateKey, int64> DeduplicateMap;
194 Вызывает DeduplicateMap.Reset()
195 Вызывает DeduplicateMap.Reserve(CombinedCache.DeduplicateMap.Num())
196 Объявляет — int32 NumDuplicates = 0;
197 Объявляет — int64 DuplicateBytesSaved = 0;
199 Объявляет — int64 TotalCompressedBytes = 0;
203 Объявляет — FThumbnailExternalCache::FThumbnailExternalCacheHeader Header;
204 Записывает в Header.HeaderId значение ThumbnailExternalCache::ExpectedHeaderId
205 Записывает в Header.Version значение ThumbnailExternalCache::LatestVersion
206 Записывает в Header.Flags значение 0
207 Записывает в Header.ImageFormatName значение ThumbnailExternalCache::ThumbnailImageFormatName
208 Вызывает Header.Serialize(Ar)
210 Объявляет — const int64 ThumbnailTableOffsetPos = Ar.Tell() - sizeof(int64);
213 Перебор — for (TPair<FName, TSharedPtr<FSaveThumbnailCacheTask>>& It : AssetsToWrite)
216   Объявляет — FPackageThumbnailRecord& PackageThumbnailRecord = PackageThumbnailRecords.AddDefaulted_GetRef();
217   Записывает в PackageThumbnailRecord.Name значение It.Key
220   Объявляет — FSaveThumbnailCacheTask& Task = *It.Value;
221   Объявляет — FSaveThumbnailCacheDeduplicateKey DeduplicateKey(Task.CompressedBytesHash, Task.ObjectThumbnail.GetCompressedDataSize());
222   Если (const int64* ExistingOffset = DeduplicateMap.Find(DeduplicateKey))
225     Записывает в PackageThumbnailRecord.Offset значение *ExistingOffset
226     Обновляет DuplicateBytesSaved операцией += с DeduplicateKey.NumBytes
227     Операция — ++NumDuplicates
229   Иначе
232     Записывает в PackageThumbnailRecord.Offset значение Ar.Tell()
233     Вызывает Task.ObjectThumbnail.Serialize(Ar)
234     Вызывает DeduplicateMap.Add(DeduplicateKey, PackageThumbnailRecord.Offset)
235     Обновляет TotalCompressedBytes операцией += с DeduplicateKey.NumBytes
239   Вызывает Task.ObjectThumbnail.AccessCompressedImageData().Empty()
243 Объявляет — int64 NewThumbnailTableOffset = Ar.Tell();
245 Объявляет — int64 NumThumbnails = PackageThumbnailRecords.Num();
246 Операция — Ar << NumThumbnails
248 Объявляет — FString ThumbnailNameString;
249 Объявляет — int64 Index = 0;
250 Перебор — for (FPackageThumbnailRecord& PackageThumbnailRecord : PackageThumbnailRecords)
252   Вызывает ThumbnailNameString.Reset()
253   Вызывает PackageThumbnailRecord.Name.AppendString(ThumbnailNameString)
254   Вызывает UE_LOGF(LogThumbnailExternalCache, Verbose, "\t[%lld] %ls", Index++, *ThumbnailNameString)
255   Операция — Ar << ThumbnailNameString
256   Операция — Ar << PackageThumbnailRecord.Offset
261 Вызывает Ar.Seek(ThumbnailTableOffsetPos)
262 Операция — Ar << NewThumbnailTableOffset
264 Объявляет — const double SaveTime = FPlatformTime::Seconds() - SaveTimeStart;
266 Вызывает UE_LOGF(LogThumbnailExternalCache, Log, "Load Time: %f secs, Save Time: %f secs, Total Time: %f secs", CombinedCache.AccumlatedLoadTime, SaveTime, (FPlatformTime::Seconds() - TimeStart) + CombinedCache.AccumlatedLoadTime)
267 Вызывает UE_LOGF(LogThumbnailExternalCache, Log, "Thumbnails: %d, %f MB", PackageThumbnailRecords.Num(), (TotalCompressedBytes / (1024.0 * 1024.0)))
268 Вызывает UE_LOGF(LogThumbnailExternalCache, Log, "Duplicates: %d, %f MB", NumDuplicates, (DuplicateBytesSaved / (1024.0 * 1024.0)))
```

<a id="sym-1134185"></a>

## FSaveThumbnailCache::Save

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 271 · function

```
void FSaveThumbnailCache::Save(FArchive & Ar,const TArrayView<FAssetData> InAssetDatas,const FThumbnailExternalCacheSettings & InSettings)
```

AST · строки 271–278

```
273 Объявляет — FCombinedThumbnailCacheToSave CombinedCache;
274 Записывает в CombinedCache.Settings значение InSettings
276 Вызывает FThumbnailExternalCache::Get().LoadCompressAndAppend(InAssetDatas, CombinedCache)
277 Вызывает Save(Ar, CombinedCache, true)
```

<a id="sym-1134186"></a>

## FSaveThumbnailCacheTask::Compress

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 280 · function

```
void FSaveThumbnailCacheTask::Compress(const FThumbnailExternalCacheSettings & InSettings)
```

AST · строки 280–314

```
282 Вызывает ThumbnailExternalCache::ResizeThumbnailIfNeeded(ObjectThumbnail, InSettings.MaxImageSize)
284 Если (ObjectThumbnail.GetCompressedDataSize() > 0)
286   Если (InSettings.bRecompressLossless)
289     Объявляет — FThumbnailCompressionInterface* SourceCompressor = ObjectThumbnail.GetCompressor();
290     Объявляет — FThumbnailCompressionInterface* DestCompressor = ObjectThumbnail.ChooseNewCompressor();
291     Если (SourceCompressor != DestCompressor && SourceCompressor && DestCompressor)
294       Если (SourceCompressor->IsLosslessCompression())
297         Вызывает ObjectThumbnail.GetUncompressedImageData()
300         Вызывает ObjectThumbnail.CompressImageData()
305 Иначе
307   Вызывает ObjectThumbnail.CompressImageData()
310 Записывает в CompressedBytesHash значение CityHash64(reinterpret_cast<const char*>(ObjectThumbnail.AccessCompressedImageData().GetData()), ObjectThumbnail.GetCompressedDataSize())
313 Вызывает ObjectThumbnail.AccessImageData().Empty()
```

<a id="sym-1134187"></a>

## FThumbnailExternalCache::FThumbnailExternalCache

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 316 · function

```
FThumbnailExternalCache::FThumbnailExternalCache()
```

AST · строки 316–318

```
317 Пустое тело функции.
```

<a id="sym-1134188"></a>

## FThumbnailExternalCache::~FThumbnailExternalCache

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 320 · function

```
FThumbnailExternalCache::~FThumbnailExternalCache()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 320–323

```
322 Вызывает Cleanup()
```

<a id="sym-1134189"></a>

## FThumbnailExternalCache::Get

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 325 · function

```
FThumbnailExternalCache & FThumbnailExternalCache::Get()
```

Границы Ctags · строки 325–329

```
327 Объявляет — static FThumbnailExternalCache ThumbnailExternalCache;
328 Возвращает ThumbnailExternalCache
```

<a id="sym-1134190"></a>

## FThumbnailExternalCache::GetCachedEditorThumbnailsFilename

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 331 · function

```
const FString & FThumbnailExternalCache::GetCachedEditorThumbnailsFilename()
```

Границы Ctags · строки 331–335

```
333 Объявляет — static const FString Filename = TEXT("CachedEditorThumbnails.bin");
334 Возвращает Filename
```

<a id="sym-1134191"></a>

## FThumbnailExternalCache::Init

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 337 · function

```
void FThumbnailExternalCache::Init()
```

AST · строки 337–359

```
339 Если (!bHasInit)
341   Записывает в bHasInit значение true
344   Вызывает LoadCacheFileIndex(FPaths::ProjectDir() / FThumbnailExternalCache::GetCachedEditorThumbnailsFilename())
347   Объявляет — TArray<TSharedRef<IPlugin>> ContentPlugins = IPluginManager::Get().GetEnabledPluginsWithContent();
348   Перебор — for (const TSharedRef<IPlugin>& ContentPlugin : ContentPlugins)
350     Вызывает LoadCacheFileIndexForPlugin(ContentPlugin)
354   Вызывает FPackageName::OnContentPathMounted().AddRaw(this, &FThumbnailExternalCache::OnContentPathMounted)
357   Вызывает FPackageName::OnContentPathDismounted().AddRaw(this, &FThumbnailExternalCache::OnContentPathDismounted)
```

<a id="sym-1134192"></a>

## FThumbnailExternalCache::Cleanup

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 361 · function

```
void FThumbnailExternalCache::Cleanup()
```

AST · строки 361–368

```
363 Если (bHasInit)
365   Вызывает FPackageName::OnContentPathMounted().RemoveAll(this)
366   Вызывает FPackageName::OnContentPathDismounted().RemoveAll(this)
```

<a id="sym-1134193"></a>

## FThumbnailExternalCache::LoadThumbnailsFromExternalCache

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 370 · function

```
bool FThumbnailExternalCache::LoadThumbnailsFromExternalCache(const TSet<FName> & InObjectFullNames,FThumbnailMap & InOutThumbnails)
```

AST · строки 370–438

```
372 Если (bIsSavingCache)
374   Возвращает false
377 Вызывает Init()
379 Если (CacheFiles.Num() == 0)
381   Возвращает false
384 Объявляет — static const FString BlueprintGeneratedClassPrefix = TEXT("/Script/Engine.BlueprintGeneratedClass ");
386 Объявляет — int32 NumLoaded = 0;
387 Перебор — for (const FName ObjectFullName : InObjectFullNames)
389   Объявляет — FName ThumbnailName = ObjectFullName;
391   Объявляет — FNameBuilder NameBuilder(ObjectFullName);
392   Объявляет — FStringView NameView(NameBuilder);
395   Если (NameView.StartsWith(BlueprintGeneratedClassPrefix) && NameView.EndsWith(TEXT("_C")))
398     Объявляет — FNameBuilder ModifiedNameBuilder;
399     Вызывает ModifiedNameBuilder.Append(TEXT("/Script/Engine.Blueprint "))
400     Объявляет — FStringView ViewToAppend = NameView;
401     Вызывает ViewToAppend.RightChopInline(BlueprintGeneratedClassPrefix.Len())
402     Вызывает ViewToAppend.LeftChopInline(2)
403     Вызывает ModifiedNameBuilder.Append(ViewToAppend)
404     Записывает в ThumbnailName значение FName(ModifiedNameBuilder.ToView())
407   Перебор — for (TPair<FString, TSharedPtr<FThumbnailCacheFile>>& It : CacheFiles)
409     Объявляет — TSharedPtr<FThumbnailCacheFile>& ThumbnailCacheFile = It.Value;
410     Если (FThumbnailEntry* Found = ThumbnailCacheFile->NameToEntry.Find(ThumbnailName))
412       Если (ThumbnailCacheFile->bUnableToOpenFile == false)
414         Если (TUniquePtr<FArchive> FileReader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*ThumbnailCacheFile->Filename)))
416           Вызывает FileReader->Seek(Found->Offset)
418           Если (ensure(!FileReader->IsError()))
420             Объявляет — FObjectThumbnail ObjectThumbnail;
421             Операция — (*FileReader) << ObjectThumbnail
423             Вызывает InOutThumbnails.Add(ObjectFullName, ObjectThumbnail)
424             Операция — ++NumLoaded
427         Иначе
430           Записывает в ThumbnailCacheFile->bUnableToOpenFile значение true
437 Возвращает NumLoaded > 0
```

<a id="sym-1134194"></a>

## FThumbnailExternalCache::SortAssetDatas

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 440 · function

```
void FThumbnailExternalCache::SortAssetDatas(TArray<FAssetData> & AssetDatas)
```

AST · строки 440–443

```
442 Вызывает Algo::SortBy(AssetDatas, [](const FAssetData& Data) { return Data.PackageName; }, FNameLexicalLess())
```

<a id="sym-1134195"></a>

## FThumbnailExternalCache::SortAssetDatas::__anon901db1d00202

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 442 · function

```
FThumbnailExternalCache::SortAssetDatas::__anon901db1d00202(const FAssetData& Data)
```

Лямбда AST · строки 442–442

```
442 Захват лямбды — []
442 Возвращает Data.PackageName
```

<a id="sym-1134196"></a>

## FThumbnailExternalCache::SaveExternalCache

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 445 · function

```
bool FThumbnailExternalCache::SaveExternalCache(const FString & InFilename,FCombinedThumbnailCacheToSave & InCache,const bool bSort)
```

AST · строки 445–459

```
447 Записывает в bIsSavingCache значение true
448 Если (TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*InFilename)))
450   Объявляет — FSaveThumbnailCache SaveJob;
451   Вызывает SaveJob.Save(*FileWriter, InCache, bSort)
452   Записывает в bIsSavingCache значение false
453   Возвращает true
456 Записывает в bIsSavingCache значение false
458 Возвращает false
```

<a id="sym-1134197"></a>

## FThumbnailExternalCache::SaveExternalCache

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 461 · function

```
bool FThumbnailExternalCache::SaveExternalCache(const FString & InFilename,const TArrayView<FAssetData> InAssetDatas,const FThumbnailExternalCacheSettings & InSettings)
```

AST · строки 461–474

```
463 Записывает в bIsSavingCache значение true
464 Если (TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*InFilename)))
466   Вызывает SaveExternalCache(*FileWriter, InAssetDatas, InSettings)
467   Записывает в bIsSavingCache значение false
468   Возвращает true
471 Записывает в bIsSavingCache значение false
473 Возвращает false
```

<a id="sym-1134198"></a>

## FThumbnailExternalCache::SaveExternalCache

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 476 · function

```
void FThumbnailExternalCache::SaveExternalCache(FArchive & Ar,const TArrayView<FAssetData> InAssetDatas,const FThumbnailExternalCacheSettings & InSettings)
```

AST · строки 476–482

```
478 Записывает в bIsSavingCache значение true
479 Объявляет — FSaveThumbnailCache SaveJob;
480 Вызывает SaveJob.Save(Ar, InAssetDatas, InSettings)
481 Записывает в bIsSavingCache значение false
```

<a id="sym-1134199"></a>

## FThumbnailExternalCache::OnContentPathMounted

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 484 · function

```
void FThumbnailExternalCache::OnContentPathMounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

AST · строки 484–490

```
486 Если (TSharedPtr<IPlugin> FoundPlugin = IPluginManager::Get().FindPluginFromPath(InAssetPath))
488   Вызывает LoadCacheFileIndexForPlugin(FoundPlugin)
```

<a id="sym-1134200"></a>

## FThumbnailExternalCache::OnContentPathDismounted

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 492 · function

```
void FThumbnailExternalCache::OnContentPathDismounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

AST · строки 492–502

```
494 Если (TSharedPtr<IPlugin> FoundPlugin = IPluginManager::Get().FindPluginFromPath(InAssetPath))
496   Если (FoundPlugin->CanContainContent())
498     Объявляет — const FString Filename = FoundPlugin->GetBaseDir() / FThumbnailExternalCache::GetCachedEditorThumbnailsFilename();
499     Вызывает CacheFiles.Remove(Filename)
```

<a id="sym-1134201"></a>

## FThumbnailExternalCache::LoadCacheFileIndexForPlugin

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 504 · function

```
void FThumbnailExternalCache::LoadCacheFileIndexForPlugin(const TSharedPtr<IPlugin> InPlugin)
```

AST · строки 504–514

```
506 Если (InPlugin && InPlugin->CanContainContent())
508   Объявляет — const FString Filename = InPlugin->GetBaseDir() / FThumbnailExternalCache::GetCachedEditorThumbnailsFilename();
509   Если (IFileManager::Get().FileExists(*Filename))
511     Вызывает LoadCacheFileIndex(Filename)
```

<a id="sym-1134202"></a>

## FThumbnailExternalCache::LoadCacheFileIndex

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 516 · function

```
bool FThumbnailExternalCache::LoadCacheFileIndex(const FString & Filename)
```

AST · строки 516–541

```
519 Если (CacheFiles.Contains(Filename))
521   Возвращает true
525 Объявляет — TSharedPtr<FThumbnailCacheFile> ThumbnailCacheFile = MakeShared<FThumbnailCacheFile>();
526 Записывает в ThumbnailCacheFile->Filename значение Filename
527 Записывает в ThumbnailCacheFile->bUnableToOpenFile значение true
528 Вызывает CacheFiles.Add(Filename, ThumbnailCacheFile)
531 Если (TUniquePtr<FArchive> FileReader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*Filename)))
533   Если (LoadCacheFileIndex(*FileReader, ThumbnailCacheFile))
535     Записывает в ThumbnailCacheFile->bUnableToOpenFile значение false
536     Возвращает true
540 Возвращает false
```

<a id="sym-1134203"></a>

## FThumbnailExternalCache::LoadCacheFileIndex

Source/Editor/UnrealEd/Private/ThumbnailExternalCache.cpp, строка 543 · function

```
bool FThumbnailExternalCache::LoadCacheFileIndex(FArchive & Ar,const TSharedPtr<FThumbnailCacheFile> & CacheFile)
```

AST · строки 543–578

```
545 Объявляет — FThumbnailExternalCacheHeader& Header = CacheFile->Header;
546 Вызывает Header.Serialize(Ar)
548 Если (Header.HeaderId != ThumbnailExternalCache::ExpectedHeaderId)
550   Возвращает false
553 Если (Header.Version != 0)
555   Возвращает false
558 Вызывает Ar.Seek(Header.ThumbnailTableOffset)
560 Объявляет — int64 NumPackages = 0;
561 Операция — Ar << NumPackages
563 Вызывает CacheFile->NameToEntry.Reserve(IntCastChecked<int32>(NumPackages))
565 Объявляет — FString PackageNameString;
566 Цикл — for (int64 i=0; i < NumPackages; ++i)
568   Вызывает PackageNameString.Reset()
569   Операция — Ar << PackageNameString
571   Объявляет — FThumbnailEntry NewEntry;
572   Операция — Ar << NewEntry.Offset
574   Вызывает CacheFile->NameToEntry.Add(FName(PackageNameString), NewEntry)
577 Возвращает true
```

<a id="sym-1134204"></a>

## FThumbnailPreviewScene::FThumbnailPreviewScene

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 38 · function

```
FThumbnailPreviewScene::FThumbnailPreviewScene(const FConstructionValues & InCVS)
```

AST · строки 38–87

```
39 Инициализирует — : FPreviewScene(FPreviewScene::ConstructionValues() .SetLightRotation( FRotator(304.736, 39.84, 0) ) .SetSkyBrightness(1.69f) .SetCreatePhysicsScene(false) .SetTransactional(false))
46 Если (InCVS.bCreateSkySphere)
48   Объявляет — UStaticMeshComponent* BackgroundComponent = NewObject<UStaticMeshComponent>();
49   Вызывает BackgroundComponent->SetStaticMesh( GUnrealEd->GetThumbnailManager()->EditorSkySphere )
50   Объявляет — const float SkySphereScale = 2000.0f;
51   Объявляет — const FTransform BackgroundTransform(FRotator(0,0,0), FVector(0,0,0), FVector(SkySphereScale));
52   Вызывает FPreviewScene::AddComponent(BackgroundComponent, BackgroundTransform)
56 Записывает в DirectionalLight->Intensity значение 0.2f
58 Если (InCVS.bDefaultLightingThumbnailScene)
61   Объявляет — UDirectionalLightComponent* DirectionalLight2 = NewObject<UDirectionalLightComponent>();
62   Записывает в DirectionalLight2->Intensity значение InCVS.LightBrightness2
63   Записывает в DirectionalLight2->ForwardShadingPriority значение 1
64   Вызывает AddComponent(DirectionalLight2, FTransform(InCVS.LightRotation2))
66   Объявляет — UDirectionalLightComponent* DirectionalLight3 = NewObject<UDirectionalLightComponent>();
67   Записывает в DirectionalLight3->Intensity значение InCVS.LightBrightness3
68   Записывает в DirectionalLight2->ForwardShadingPriority значение 2
69   Вызывает AddComponent(DirectionalLight3, FTransform(InCVS.LightRotation3))
72 Если (InCVS.bSetSkyCubeMap)
74   Вызывает SetSkyCubemap(GUnrealEd->GetThumbnailManager()->AmbientCubemap)
78 Если (InCVS.bCreateFloorPlane)
80   Объявляет — const float FloorPlaneScale = 10000.f;
81   Объявляет — const FTransform FloorPlaneTransform(FRotator(-90.f,0,0), FVector::ZeroVector, FVector(FloorPlaneScale));
82   Объявляет — UStaticMeshComponent* FloorPlaneComponent = NewObject<UStaticMeshComponent>();
83   Вызывает FloorPlaneComponent->SetStaticMesh( GUnrealEd->GetThumbnailManager()->EditorPlane )
84   Вызывает FloorPlaneComponent->SetMaterial( 0, GUnrealEd->GetThumbnailManager()->FloorPlaneMaterial )
85   Вызывает FPreviewScene::AddComponent(FloorPlaneComponent, FloorPlaneTransform)
```

<a id="sym-1134205"></a>

## FThumbnailPreviewScene::GetView

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 90 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FThumbnailPreviewScene::GetView(FSceneViewFamily * ViewFamily,int32 X,int32 Y,uint32 SizeX,uint32 SizeY) const
```

AST · строки 90–94

```
93 Вызывает static_cast<void>(CreateView(ViewFamily, X, Y, SizeX, SizeY))
```

<a id="sym-1134206"></a>

## FThumbnailPreviewScene::CreateView

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 97 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FSceneView * FThumbnailPreviewScene::CreateView(FSceneViewFamily * ViewFamily,int32 X,int32 Y,uint32 SizeX,uint32 SizeY) const
```

AST · строки 97–174

```
99 Вызывает check(ViewFamily)
101 Объявляет — FIntRect ViewRect( FMath::Max<int32>(X,0), FMath::Max<int32>(Y,0), FMath::Max<int32>(X+SizeX,0), FMath::Max<int32>(Y+SizeY,0));
107 Если (ViewRect.Area() <= 0)
109   Возвращает nullptr
112 Объявляет — const float FOVDegrees = GetFOV();
113 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(FOVDegrees) * 0.5f;
114 Объявляет — const float NearPlane = 1.0f;
115 Объявляет — FMatrix ProjectionMatrix = FReversedZPerspectiveMatrix( HalfFOVRadians, 1.0f, 1.0f, NearPlane );
122 Объявляет — FVector Origin(0);
123 Объявляет — float OrbitPitch = 0;
124 Объявляет — float OrbitYaw = 0;
125 Объявляет — float OrbitZoom = 0;
126 Вызывает GetViewMatrixParameters(FOVDegrees, Origin, OrbitPitch, OrbitYaw, OrbitZoom)
129 Если (ShouldClampOrbitZoom())
131   Объявляет — const float MinCameraDistance = 48;
132   Записывает в OrbitZoom значение FMath::Max<float>(MinCameraDistance, OrbitZoom)
135 Объявляет — const FRotator RotationOffsetToViewCenter(0.f, 90.f, 0.f);
136 Объявляет — FMatrix ViewRotationMatrix = FRotationMatrix( FRotator(0, OrbitYaw, 0) ) * FRotationMatrix( FRotator(0, 0, OrbitPitch) ) * FTranslationMatrix( FVector(0, OrbitZoom, 0) ) * FInverseRotationMatrix( RotationOffsetToViewCenter );
141 Записывает в ViewRotationMatrix значение ViewRotationMatrix * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
147 Обновляет Origin операцией -= с ViewRotationMatrix.InverseTransformPosition(FVector::ZeroVector)
148 Записывает в ViewRotationMatrix значение ViewRotationMatrix.RemoveTranslation()
150 Объявляет — FSceneViewInitOptions ViewInitOptions;
151 Записывает в ViewInitOptions.ViewFamily значение ViewFamily
152 Вызывает ViewInitOptions.SetViewRectangle(ViewRect)
153 Записывает в ViewInitOptions.ViewOrigin значение -Origin
154 Записывает в ViewInitOptions.ViewRotationMatrix значение ViewRotationMatrix
155 Записывает в ViewInitOptions.ProjectionMatrix значение ProjectionMatrix
156 Записывает в ViewInitOptions.BackgroundColor значение FLinearColor::Black
158 Объявляет — FSceneView* NewView = new FSceneView(ViewInitOptions);
160 Вызывает ViewFamily->Views.Add(NewView)
162 Вызывает NewView->StartFinalPostprocessSettings( ViewInitOptions.ViewOrigin )
163 Вызывает NewView->EndFinalPostprocessSettings(ViewInitOptions)
169 Объявляет — float ScreenSize = static_cast<float>(SizeX);
170 Объявляет — float FOVScreenSize = static_cast<float>(SizeX) / FMath::Tan(FOVDegrees);
171 Вызывает IStreamingManager::Get().AddViewInformation(Origin, ScreenSize, FOVScreenSize)
173 Возвращает NewView
```

<a id="sym-1134207"></a>

## FThumbnailPreviewScene::Tick

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 176 · function

```
void FThumbnailPreviewScene::Tick(float DeltaTime)
```

Передаёт управление UpdateCaptureContents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает UpdateCaptureContents()
```

<a id="sym-1134208"></a>

## FThumbnailPreviewScene::GetStatId

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 181 · function

```
TStatId FThumbnailPreviewScene::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает TStatId()
```

<a id="sym-1134209"></a>

## FThumbnailPreviewScene::GetBoundsZOffset

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 186 · function

```
float FThumbnailPreviewScene::GetBoundsZOffset(const FBoxSphereBounds & Bounds) const
```

AST · строки 186–190

```
189 Возвращает static_cast<float>(Bounds.BoxExtent.Z + 1.0)
```

<a id="sym-1134210"></a>

## FThumbnailPreviewScene::GetFOV

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 192 · function

```
float FThumbnailPreviewScene::GetFOV() const
```

AST · строки 192–196

```
195 Возвращает 30.0f
```

<a id="sym-1134211"></a>

## FParticleSystemThumbnailScene::FParticleSystemThumbnailScene

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 204 · function

```
FParticleSystemThumbnailScene::FParticleSystemThumbnailScene()
```

AST · строки 204–212

```
205 Инициализирует — : FThumbnailPreviewScene()
207 Записывает в bForceAllUsedMipsResident значение false
208 Записывает в PartComponent значение NULL
210 Записывает в ThumbnailFXSystem значение FFXSystemInterface::Create(GetScene()->GetFeatureLevel(), GetScene())
211 Вызывает GetScene()->SetFXSystem( ThumbnailFXSystem.Get())
```

<a id="sym-1134212"></a>

## FParticleSystemThumbnailScene::~FParticleSystemThumbnailScene

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 214 · function

```
FParticleSystemThumbnailScene::~FParticleSystemThumbnailScene()
```

AST · строки 214–217

```
216 Вызывает FFXSystemInterface::MarkPendingKill( ThumbnailFXSystem.Get() )
```

<a id="sym-1134213"></a>

## FParticleSystemThumbnailScene::SetParticleSystem

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 219 · function

```
void FParticleSystemThumbnailScene::SetParticleSystem(UParticleSystem * ParticleSystem)
```

AST · строки 219–270

```
221 Объявляет — bool bNewComponent = false;
224 Если ( ParticleSystem && !ParticleSystem->PreviewComponent)
226   Записывает в ParticleSystem->PreviewComponent значение NewObject<UParticleSystemComponent>()
227   Записывает в ParticleSystem->PreviewComponent->Template значение ParticleSystem
229   Вызывает ParticleSystem->PreviewComponent->SetComponentToWorld(FTransform::Identity)
231   Записывает в bNewComponent значение true
234 Если ( ParticleSystem == NULL || PartComponent != ParticleSystem->PreviewComponent )
236   Если ( PartComponent != NULL )
238     Вызывает PartComponent->ResetParticles(/*bEmptyInstances=*/ true)
239     Вызывает FPreviewScene::RemoveComponent(PartComponent)
242   Если ( ParticleSystem != NULL )
244     Записывает в PartComponent значение ParticleSystem->PreviewComponent
245     Вызывает check(PartComponent)
248     Вызывает FPreviewScene::AddComponent(PartComponent,FTransform::Identity)
250     Вызывает PartComponent->InitializeSystem()
251     Вызывает PartComponent->ActivateSystem()
255     Если (PartComponent->WarmupTime == 0.0f)
257       Вызывает ParticleSystem->PreviewComponent->ResetBurstLists()
259       Объявляет — float WarmupElapsed = 0.f;
260       Объявляет — float WarmupTimestep = 0.02f;
261       Цикл с условием — while(WarmupElapsed < ParticleSystem->ThumbnailWarmup)
263         Вызывает ParticleSystem->PreviewComponent->TickComponent(WarmupTimestep, LEVELTICK_All, NULL)
264         Обновляет WarmupElapsed операцией += с WarmupTimestep
265         Вызывает ThumbnailFXSystem->Tick(ParticleSystem->PreviewComponent->GetWorld(), WarmupTimestep)
```

<a id="sym-1134214"></a>

## FParticleSystemThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 272 · function

```
void FParticleSystemThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 272–283

```
274 Вызывает check(PartComponent)
275 Вызывает check(PartComponent->Template)
277 Объявляет — UParticleSystem* ParticleSystem = PartComponent->Template;
279 Записывает в OutOrigin значение FVector::ZeroVector
280 Записывает в OutOrbitPitch значение -11.25f
281 Записывает в OutOrbitYaw значение -157.5f
282 Записывает в OutOrbitZoom значение ParticleSystem->ThumbnailDistance
```

<a id="sym-1134215"></a>

## FMaterialThumbnailScene::FMaterialThumbnailScene

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 292 · function

```
FMaterialThumbnailScene::FMaterialThumbnailScene()
```

AST · строки 292–309

```
293 Инициализирует — : FThumbnailPreviewScene()
295 Записывает в bForceAllUsedMipsResident значение false
299 Объявляет — FActorSpawnParameters SpawnInfo;
300 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
301 Записывает в SpawnInfo.bNoFail значение true
302 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
303 Записывает в PreviewActor значение GetWorld()->SpawnActor<AStaticMeshActor>( SpawnInfo )
305 Вызывает PreviewActor->GetStaticMeshComponent()->SetCanEverAffectNavigation(false)
306 Вызывает PreviewActor->GetStaticMeshComponent()->SetMobility(EComponentMobility::Movable)
307 Записывает в PreviewActor->GetStaticMeshComponent()->bSelectable значение false
308 Вызывает PreviewActor->SetActorEnableCollision(false)
```

<a id="sym-1134216"></a>

## FMaterialThumbnailScene::SetMaterialInterface

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 311 · function

```
void FMaterialThumbnailScene::SetMaterialInterface(UMaterialInterface * InMaterial)
```

AST · строки 311–406

```
313 Вызывает check(PreviewActor)
314 Вызывает check(PreviewActor->GetStaticMeshComponent())
316 Записывает в bForcePlaneThumbnail значение false
318 Если ( InMaterial )
321   Объявляет — FTransform Transform = FTransform::Identity;
323   Объявляет — const USceneThumbnailInfoWithPrimitive* ThumbnailInfo = Cast<USceneThumbnailInfoWithPrimitive>(InMaterial->ThumbnailInfo);
324   Если ( !ThumbnailInfo )
326     Записывает в ThumbnailInfo значение USceneThumbnailInfoWithPrimitive::StaticClass()->GetDefaultObject<USceneThumbnailInfoWithPrimitive>()
329   Объявляет — UMaterial* BaseMaterial = InMaterial->GetBaseMaterial();
331   Если (BaseMaterial)
333     Записывает в bForcePlaneThumbnail значение BaseMaterial->ShouldForcePlanePreview()
335   Иначе
337     Записывает в bForcePlaneThumbnail значение InMaterial->ShouldForcePlanePreview()
340   Объявляет — EThumbnailPrimType PrimitiveType = bForcePlaneThumbnail ? TPT_Plane : ThumbnailInfo->PrimitiveType.GetValue();
342   Выбор ветви — switch( PrimitiveType )
344     Ветка TPT_None
346       Объявляет — bool bFoundCustomMesh = false;
347       Если ( ThumbnailInfo->PreviewMesh.IsValid() )
349         Объявляет — UStaticMesh* MeshToUse = Cast<UStaticMesh>(ThumbnailInfo->PreviewMesh.ResolveObject());
350         Если ( MeshToUse )
352           Вызывает PreviewActor->GetStaticMeshComponent()->SetStaticMesh(MeshToUse)
353           Записывает в bFoundCustomMesh значение true
357       Если ( !bFoundCustomMesh )
360         Вызывает Transform.SetRotation(FQuat(FRotator(0, -90, 0)))
361         Вызывает PreviewActor->GetStaticMeshComponent()->SetStaticMesh(GUnrealEd->GetThumbnailManager()->EditorPlane)
364       Выходит из ближайшего цикла или switch — break;
366     Ветка TPT_Cube
367       Вызывает PreviewActor->GetStaticMeshComponent()->SetStaticMesh(GUnrealEd->GetThumbnailManager()->EditorCube)
368       Выходит из ближайшего цикла или switch — break;
370     Ветка TPT_Sphere
372       Вызывает Transform.SetScale3D( FVector(0.8f) )
373       Вызывает PreviewActor->GetStaticMeshComponent()->SetStaticMesh(GUnrealEd->GetThumbnailManager()->EditorSphere)
374       Выходит из ближайшего цикла или switch — break;
376     Ветка TPT_Cylinder
377       Вызывает PreviewActor->GetStaticMeshComponent()->SetStaticMesh(GUnrealEd->GetThumbnailManager()->EditorCylinder)
378       Выходит из ближайшего цикла или switch — break;
380     Ветка TPT_Plane
382       Вызывает Transform.SetRotation(FQuat(FRotator(0, -90, 0)))
383       Вызывает PreviewActor->GetStaticMeshComponent()->SetStaticMesh(GUnrealEd->GetThumbnailManager()->EditorPlane)
384       Выходит из ближайшего цикла или switch — break;
386     Ветка TPT_ShaderBall
387       Вызывает PreviewActor->GetStaticMeshComponent()->SetStaticMesh(GUnrealEd->GetThumbnailManager()->EditorShaderBall)
388       Выходит из ближайшего цикла или switch — break;
390     Ветка default
391       Вызывает check(0)
394   Вызывает PreviewActor->GetStaticMeshComponent()->SetRelativeTransform(Transform)
395   Вызывает PreviewActor->GetStaticMeshComponent()->UpdateBounds()
398   Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetStaticMeshComponent()->Bounds);
399   Вызывает Transform.SetLocation(-PreviewActor->GetStaticMeshComponent()->Bounds.Origin + FVector(0, 0, BoundsZOffset))
401   Вызывает PreviewActor->GetStaticMeshComponent()->SetRelativeTransform(Transform)
404 Вызывает PreviewActor->GetStaticMeshComponent()->SetMaterial(0, InMaterial)
405 Вызывает PreviewActor->GetStaticMeshComponent()->RecreateRenderState_Concurrent()
```

<a id="sym-1134217"></a>

## FMaterialThumbnailScene::ShouldSetSeparateTranslucency

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 408 · function

```
bool FMaterialThumbnailScene::ShouldSetSeparateTranslucency(class UMaterialInterface * InMaterial) const
```

AST · строки 408–411

```
410 Возвращает InMaterial->GetMaterialResource(GMaxRHIShaderPlatform) != nullptr ? InMaterial->GetMaterialResource(GMaxRHIShaderPlatform)->IsTranslucencyAfterDOFEnabled() : false
```

<a id="sym-1134218"></a>

## FMaterialThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 413 · function

```
void FMaterialThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 413–446

```
415 Вызывает check(PreviewActor)
416 Вызывает check(PreviewActor->GetStaticMeshComponent())
417 Вызывает check(PreviewActor->GetStaticMeshComponent()->GetMaterial(0))
421 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(InFOVDegrees) * 0.5f;
423 Объявляет — const float BoundsMultiplier = 1.15f;
424 Объявляет — const float HalfMeshSize = static_cast<float>(PreviewActor->GetStaticMeshComponent()->Bounds.SphereRadius * BoundsMultiplier);
425 Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetStaticMeshComponent()->Bounds);
426 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
429 Объявляет — USceneThumbnailInfoWithPrimitive* ThumbnailInfo = Cast<USceneThumbnailInfoWithPrimitive>(PreviewActor->GetStaticMeshComponent()->GetMaterial(0)->ThumbnailInfo);
430 Если ( ThumbnailInfo )
432   Если ( TargetDistance + ThumbnailInfo->OrbitZoom < 0 )
434     Записывает в ThumbnailInfo->OrbitZoom значение -TargetDistance
437 Иначе
439   Записывает в ThumbnailInfo значение USceneThumbnailInfoWithPrimitive::StaticClass()->GetDefaultObject<USceneThumbnailInfoWithPrimitive>()
442 Записывает в OutOrigin значение FVector(0, 0, -BoundsZOffset)
443 Записывает в OutOrbitPitch значение bForcePlaneThumbnail ? 0.0f : ThumbnailInfo->OrbitPitch
444 Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
445 Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
```

<a id="sym-1134219"></a>

## FSkeletalMeshThumbnailScene::FSkeletalMeshThumbnailScene

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 455 · function

```
FSkeletalMeshThumbnailScene::FSkeletalMeshThumbnailScene()
```

AST · строки 455–468

```
456 Инициализирует — : FThumbnailPreviewScene()
458 Записывает в bForceAllUsedMipsResident значение false
461 Объявляет — FActorSpawnParameters SpawnInfo;
462 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
463 Записывает в SpawnInfo.bNoFail значение true
464 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
465 Записывает в PreviewActor значение GetWorld()->SpawnActor<ASkeletalMeshActor>( SpawnInfo )
467 Вызывает PreviewActor->SetActorEnableCollision(false)
```

<a id="sym-1134220"></a>

## FSkeletalMeshThumbnailScene::SetSkeletalMesh

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 470 · function

```
void FSkeletalMeshThumbnailScene::SetSkeletalMesh(USkeletalMesh * InSkeletalMesh)
```

AST · строки 470–493

```
472 Вызывает PreviewActor->GetSkeletalMeshComponent()->OverrideMaterials.Empty()
473 Вызывает PreviewActor->GetSkeletalMeshComponent()->SetSkeletalMesh(InSkeletalMesh, false)
474 Вызывает PreviewActor->GetSkeletalMeshComponent()->SetDrawDebugSkeleton(bDrawDebugSkeleton)
475 Вызывает PreviewActor->GetSkeletalMeshComponent()->SetDebugDrawColor(DrawDebugColor)
477 Если ( InSkeletalMesh )
479   Объявляет — FTransform MeshTransform = FTransform::Identity;
481   Вызывает PreviewActor->SetActorLocation(FVector(0,0,0), false)
482   Вызывает PreviewActor->GetSkeletalMeshComponent()->UpdateBounds()
485   Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetSkeletalMeshComponent()->Bounds);
486   Вызывает PreviewActor->SetActorLocation( -PreviewActor->GetSkeletalMeshComponent()->Bounds.Origin + FVector(0, 0, BoundsZOffset), false )
487   Вызывает PreviewActor->GetSkeletalMeshComponent()->RecreateRenderState_Concurrent()
489 Иначе
491   Вызывает PreviewActor->GetSkeletalMeshComponent()->ClearAnimScriptInstance()
```

<a id="sym-1134221"></a>

## FSkeletalMeshThumbnailScene::SetDrawDebugSkeleton

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 495 · function

```
void FSkeletalMeshThumbnailScene::SetDrawDebugSkeleton(bool bInDrawDebugSkeleton,const FLinearColor & InSkeletonColor)
```

AST · строки 495–502

```
497 Записывает в bDrawDebugSkeleton значение bInDrawDebugSkeleton
498 Записывает в DrawDebugColor значение InSkeletonColor
499 Вызывает PreviewActor->GetSkeletalMeshComponent()->SetDrawDebugSkeleton(bDrawDebugSkeleton)
500 Вызывает PreviewActor->GetSkeletalMeshComponent()->SetDebugDrawColor(DrawDebugColor)
501 Вызывает PreviewActor->GetSkeletalMeshComponent()->RecreateRenderState_Concurrent()
```

<a id="sym-1134222"></a>

## FSkeletalMeshThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 504 · function

```
void FSkeletalMeshThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 504–536

```
506 Вызывает check(PreviewActor->GetSkeletalMeshComponent())
508 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(InFOVDegrees) * 0.5f;
510 Объявляет — const float HalfMeshSize = static_cast<float>(PreviewActor->GetSkeletalMeshComponent()->Bounds.SphereRadius);
511 Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetSkeletalMeshComponent()->Bounds);
512 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
514 Объявляет — USceneThumbnailInfo* ThumbnailInfo = nullptr;
515 Если (PreviewActor->GetSkeletalMeshComponent()->GetSkeletalMeshAsset())
517   Записывает в ThumbnailInfo значение Cast<USceneThumbnailInfo>(PreviewActor->GetSkeletalMeshComponent()->GetSkeletalMeshAsset()->GetThumbnailInfo())
520 Если ( ThumbnailInfo )
522   Если ( TargetDistance + ThumbnailInfo->OrbitZoom < 0 )
524     Записывает в ThumbnailInfo->OrbitZoom значение -TargetDistance
527 Иначе
529   Записывает в ThumbnailInfo значение USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>()
532 Записывает в OutOrigin значение FVector(0, 0, -BoundsZOffset)
533 Записывает в OutOrbitPitch значение ThumbnailInfo->OrbitPitch
534 Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
535 Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
```

<a id="sym-1134223"></a>

## FStaticMeshThumbnailScene::FStaticMeshThumbnailScene

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 544 · function

```
FStaticMeshThumbnailScene::FStaticMeshThumbnailScene()
```

AST · строки 544–560

```
545 Инициализирует — : FThumbnailPreviewScene()
547 Записывает в bForceAllUsedMipsResident значение false
551 Объявляет — FActorSpawnParameters SpawnInfo;
552 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
553 Записывает в SpawnInfo.bNoFail значение true
554 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
555 Записывает в PreviewActor значение GetWorld()->SpawnActor<AStaticMeshActor>( SpawnInfo )
557 Вызывает PreviewActor->GetStaticMeshComponent()->SetCanEverAffectNavigation(false)
558 Вызывает PreviewActor->GetStaticMeshComponent()->SetMobility(EComponentMobility::Movable)
559 Вызывает PreviewActor->SetActorEnableCollision(false)
```

<a id="sym-1134224"></a>

## FStaticMeshThumbnailScene::SetStaticMesh

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 562 · function

```
void FStaticMeshThumbnailScene::SetStaticMesh(UStaticMesh * StaticMesh)
```

AST · строки 562–583

```
564 Вызывает PreviewActor->GetStaticMeshComponent()->SetStaticMesh(StaticMesh)
566 Если ( StaticMesh )
568   Объявляет — FTransform MeshTransform = FTransform::Identity;
570   Вызывает PreviewActor->SetActorLocation(FVector(0,0,0), false)
573   Записывает в PreviewActor->GetStaticMeshComponent()->ForcedLodModel значение 1
575   Вызывает PreviewActor->GetStaticMeshComponent()->UpdateBounds()
578   Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetStaticMeshComponent()->Bounds);
579   Вызывает PreviewActor->SetActorLocation( -PreviewActor->GetStaticMeshComponent()->Bounds.Origin + FVector(0, 0, BoundsZOffset), false )
582 Вызывает PreviewActor->GetStaticMeshComponent()->RecreateRenderState_Concurrent()
```

<a id="sym-1134225"></a>

## FStaticMeshThumbnailScene::SetOverrideMaterials

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 585 · function

```
void FStaticMeshThumbnailScene::SetOverrideMaterials(const TArray<class UMaterialInterface * > & OverrideMaterials)
```

AST · строки 585–589

```
587 Записывает в PreviewActor->GetStaticMeshComponent()->OverrideMaterials значение OverrideMaterials
588 Вызывает PreviewActor->GetStaticMeshComponent()->MarkRenderStateDirty()
```

<a id="sym-1134226"></a>

## FStaticMeshThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 591 · function

```
void FStaticMeshThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 591–620

```
593 Вызывает check(PreviewActor)
594 Вызывает check(PreviewActor->GetStaticMeshComponent())
595 Вызывает check(PreviewActor->GetStaticMeshComponent()->GetStaticMesh())
597 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(InFOVDegrees) * 0.5f;
599 Объявляет — const float HalfMeshSize = static_cast<float>(PreviewActor->GetStaticMeshComponent()->Bounds.SphereRadius * 1.15);
600 Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetStaticMeshComponent()->Bounds);
601 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
603 Объявляет — USceneThumbnailInfo* ThumbnailInfo = Cast<USceneThumbnailInfo>(PreviewActor->GetStaticMeshComponent()->GetStaticMesh()->GetThumbnailInfo());
604 Если ( ThumbnailInfo )
606   Если ( TargetDistance + ThumbnailInfo->OrbitZoom < 0 )
608     Записывает в ThumbnailInfo->OrbitZoom значение -TargetDistance
611 Иначе
613   Записывает в ThumbnailInfo значение USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>()
616 Записывает в OutOrigin значение FVector(0, 0, -BoundsZOffset)
617 Записывает в OutOrbitPitch значение ThumbnailInfo->OrbitPitch
618 Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
619 Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
```

<a id="sym-1134227"></a>

## AAnimationThumbnailSkeletalMeshActor::AAnimationThumbnailSkeletalMeshActor

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 627 · function

```
AAnimationThumbnailSkeletalMeshActor::AAnimationThumbnailSkeletalMeshActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 627–631

```
628 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UDebugSkelMeshComponent>(TEXT("SkeletalMeshComponent0")))
629 Пустое тело функции.
```

<a id="sym-1134228"></a>

## FAnimationSequenceThumbnailScene::FAnimationSequenceThumbnailScene

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 633 · function

```
FAnimationSequenceThumbnailScene::FAnimationSequenceThumbnailScene()
```

AST · строки 633–650

```
634 Инициализирует — : FThumbnailPreviewScene()
636 Записывает в bForceAllUsedMipsResident значение false
639 Объявляет — FActorSpawnParameters SpawnInfo;
640 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
641 Записывает в SpawnInfo.bNoFail значение true
642 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
643 Записывает в PreviewActor значение GetWorld()->SpawnActor<AAnimationThumbnailSkeletalMeshActor>(SpawnInfo)
645 Вызывает PreviewActor->SetActorEnableCollision(false)
646 Если (USkeletalMeshComponent* SkelMeshComp = PreviewActor->GetSkeletalMeshComponent())
648   Записывает в SkelMeshComp->bSuppressNotifyEventDispatch значение true
```

<a id="sym-1134229"></a>

## FAnimationSequenceThumbnailScene::SetAnimation

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 652 · function

```
bool FAnimationSequenceThumbnailScene::SetAnimation(UAnimSequenceBase * InAnimation)
```

AST · строки 652–716

```
654 Вызывает PreviewActor->GetSkeletalMeshComponent()->OverrideMaterials.Empty()
656 Объявляет — bool bSetSucessfully = false;
658 Записывает в PreviewAnimation значение InAnimation
660 Если (InAnimation)
662   Если (USkeleton* Skeleton = InAnimation->GetSkeleton())
664     Объявляет — USkeletalMesh* PreviewSkeletalMesh = Skeleton->GetAssetPreviewMesh(InAnimation);
665     Если (!PreviewSkeletalMesh)
667       Записывает в PreviewSkeletalMesh значение Skeleton->FindCompatibleMesh()
669     Вызывает PreviewActor->GetSkeletalMeshComponent()->SetSkeletalMesh(PreviewSkeletalMesh)
671     Если (PreviewSkeletalMesh)
673       Записывает в bSetSucessfully значение true
675       Если (InAnimation->IsValidToPlay())
678         Объявляет — const float AnimPosition = InAnimation->GetPlayLength() / 2.f;
680         Объявляет — UDebugSkelMeshComponent* MeshComponent = CastChecked<UDebugSkelMeshComponent>(PreviewActor->GetSkeletalMeshComponent());
682         Вызывает MeshComponent->EnablePreview(true, InAnimation)
683         Вызывает MeshComponent->Play(false)
684         Вызывает MeshComponent->Stop()
685         Вызывает MeshComponent->SetPosition(AnimPosition, false)
687         Объявляет — UAnimSingleNodeInstance* SingleNodeInstance = PreviewActor->GetSkeletalMeshComponent()->GetSingleNodeInstance();
688         Если (SingleNodeInstance)
690           Вызывает SingleNodeInstance->UpdateMontageWeightForTimeSkip(AnimPosition)
693         Вызывает PreviewActor->GetSkeletalMeshComponent()->RefreshBoneTransforms(nullptr)
696       Вызывает PreviewActor->SetActorLocation(FVector(0, 0, 0), false)
697       Вызывает PreviewActor->GetSkeletalMeshComponent()->UpdateBounds()
700       Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetSkeletalMeshComponent()->Bounds);
701       Вызывает PreviewActor->SetActorLocation(-PreviewActor->GetSkeletalMeshComponent()->Bounds.Origin + FVector(0, 0, BoundsZOffset), false)
702       Вызывает PreviewActor->GetSkeletalMeshComponent()->RecreateRenderState_Concurrent()
707 Если (!bSetSucessfully)
709   Вызывает CleanupComponentChildren(PreviewActor->GetSkeletalMeshComponent())
710   Вызывает PreviewActor->GetSkeletalMeshComponent()->SetAnimation(NULL)
711   Вызывает PreviewActor->GetSkeletalMeshComponent()->SetSkeletalMesh(nullptr)
712   Вызывает PreviewActor->GetSkeletalMeshComponent()->ClearAnimScriptInstance()
715 Возвращает bSetSucessfully
```

<a id="sym-1134230"></a>

## FAnimationSequenceThumbnailScene::CleanupComponentChildren

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 718 · function

```
void FAnimationSequenceThumbnailScene::CleanupComponentChildren(USceneComponent * Component)
```

AST · строки 718–729

```
720 Если (Component)
722   Цикл — for(int32 ComponentIdx = Component->GetAttachChildren().Num() - 1 ; ComponentIdx >= 0 ; --ComponentIdx)
724     Вызывает CleanupComponentChildren(Component->GetAttachChildren()[ComponentIdx])
725     Вызывает Component->GetAttachChildren()[ComponentIdx]->DestroyComponent()
727   Вызывает check(Component->GetAttachChildren().Num() == 0)
```

<a id="sym-1134231"></a>

## FAnimationSequenceThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 731 · function

```
void FAnimationSequenceThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 731–760

```
733 Вызывает check(PreviewAnimation)
734 Вызывает check(PreviewActor->GetSkeletalMeshComponent())
735 Вызывает check(PreviewActor->GetSkeletalMeshComponent()->GetSkeletalMeshAsset())
737 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(InFOVDegrees) * 0.5f;
739 Объявляет — const float HalfMeshSize = static_cast<float>(PreviewActor->GetSkeletalMeshComponent()->Bounds.SphereRadius);
740 Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetSkeletalMeshComponent()->Bounds);
741 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
743 Объявляет — USceneThumbnailInfo* ThumbnailInfo = Cast<USceneThumbnailInfo>(PreviewAnimation->ThumbnailInfo);
744 Если (ThumbnailInfo)
746   Если (TargetDistance + ThumbnailInfo->OrbitZoom < 0)
748     Записывает в ThumbnailInfo->OrbitZoom значение -TargetDistance
751 Иначе
753   Записывает в ThumbnailInfo значение USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>()
756 Записывает в OutOrigin значение FVector(0, 0, -BoundsZOffset)
757 Записывает в OutOrbitPitch значение ThumbnailInfo->OrbitPitch
758 Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
759 Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
```

<a id="sym-1134232"></a>

## FBlendSpaceThumbnailScene::FBlendSpaceThumbnailScene

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 768 · function

```
FBlendSpaceThumbnailScene::FBlendSpaceThumbnailScene()
```

AST · строки 768–785

```
769 Инициализирует — : FThumbnailPreviewScene()
771 Записывает в bForceAllUsedMipsResident значение false
774 Объявляет — FActorSpawnParameters SpawnInfo;
775 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
776 Записывает в SpawnInfo.bNoFail значение true
777 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
778 Записывает в PreviewActor значение GetWorld()->SpawnActor<AAnimationThumbnailSkeletalMeshActor>(SpawnInfo)
780 Вызывает PreviewActor->SetActorEnableCollision(false)
781 Если (USkeletalMeshComponent* SkelMeshComp = PreviewActor->GetSkeletalMeshComponent())
783   Записывает в SkelMeshComp->bSuppressNotifyEventDispatch значение true
```

<a id="sym-1134233"></a>

## FBlendSpaceThumbnailScene::SetBlendSpace

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 787 · function

```
bool FBlendSpaceThumbnailScene::SetBlendSpace(class UBlendSpace * InBlendSpace)
```

AST · строки 787–854

```
789 Вызывает PreviewActor->GetSkeletalMeshComponent()->OverrideMaterials.Empty()
791 Объявляет — bool bSetSucessfully = false;
793 Записывает в PreviewAnimation значение InBlendSpace
795 Если (InBlendSpace)
797   Если (USkeleton* Skeleton = InBlendSpace->GetSkeleton())
799     Объявляет — USkeletalMesh* PreviewSkeletalMesh = Skeleton->GetAssetPreviewMesh(InBlendSpace);
800     Если (!PreviewSkeletalMesh)
802       Записывает в PreviewSkeletalMesh значение Skeleton->FindCompatibleMesh()
804     Вызывает PreviewActor->GetSkeletalMeshComponent()->SetSkeletalMesh(PreviewSkeletalMesh)
806     Если (PreviewSkeletalMesh)
808       Записывает в bSetSucessfully значение true
810       Объявляет — UDebugSkelMeshComponent* MeshComponent = CastChecked<UDebugSkelMeshComponent>(PreviewActor->GetSkeletalMeshComponent());
813       Вызывает MeshComponent->EnablePreview(true, InBlendSpace)
814       Вызывает MeshComponent->Play(false)
815       Вызывает MeshComponent->Stop()
817       Объявляет — UAnimSingleNodeInstance* AnimInstance = MeshComponent->GetSingleNodeInstance();
818       Если (AnimInstance)
820         Объявляет — FVector BlendInput(0.f);
821         Объявляет — const int32 NumDimensions = InBlendSpace->IsA<UBlendSpace1D>() ? 1 : 2;
822         Цикл — for (int32 i = 0; i < NumDimensions; ++i)
824           Объявляет — const FBlendParameter& Param = InBlendSpace->GetBlendParameter(i);
825           Записывает в BlendInput[i] значение (Param.GetRange() / 2.f) + Param.Min
827         Вызывает AnimInstance->UpdateBlendspaceSamples(BlendInput)
830       Вызывает MeshComponent->TickAnimation(0.f, false)
831       Вызывает MeshComponent->RefreshBoneTransforms(nullptr)
833       Объявляет — FTransform MeshTransform = FTransform::Identity;
835       Вызывает PreviewActor->SetActorLocation(FVector(0, 0, 0), false)
836       Вызывает PreviewActor->GetSkeletalMeshComponent()->UpdateBounds()
839       Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetSkeletalMeshComponent()->Bounds);
840       Вызывает PreviewActor->SetActorLocation(-PreviewActor->GetSkeletalMeshComponent()->Bounds.Origin + FVector(0, 0, BoundsZOffset), false)
841       Вызывает PreviewActor->GetSkeletalMeshComponent()->RecreateRenderState_Concurrent()
846 Если (!bSetSucessfully)
848   Вызывает CleanupComponentChildren(PreviewActor->GetSkeletalMeshComponent())
849   Вызывает PreviewActor->GetSkeletalMeshComponent()->SetAnimation(NULL)
850   Вызывает PreviewActor->GetSkeletalMeshComponent()->SetSkeletalMesh(nullptr)
853 Возвращает bSetSucessfully
```

<a id="sym-1134234"></a>

## FBlendSpaceThumbnailScene::CleanupComponentChildren

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 856 · function

```
void FBlendSpaceThumbnailScene::CleanupComponentChildren(USceneComponent * Component)
```

AST · строки 856–867

```
858 Если (Component)
860   Цикл — for (int32 ComponentIdx = Component->GetAttachChildren().Num() - 1; ComponentIdx >= 0; --ComponentIdx)
862     Вызывает CleanupComponentChildren(Component->GetAttachChildren()[ComponentIdx])
863     Вызывает Component->GetAttachChildren()[ComponentIdx]->DestroyComponent()
865   Вызывает check(Component->GetAttachChildren().Num() == 0)
```

<a id="sym-1134235"></a>

## FBlendSpaceThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 869 · function

```
void FBlendSpaceThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 869–898

```
871 Вызывает check(PreviewAnimation)
872 Вызывает check(PreviewActor->GetSkeletalMeshComponent())
873 Вызывает check(PreviewActor->GetSkeletalMeshComponent()->GetSkeletalMeshAsset())
875 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(InFOVDegrees) * 0.5f;
877 Объявляет — const float HalfMeshSize = static_cast<float>(PreviewActor->GetSkeletalMeshComponent()->Bounds.SphereRadius);
878 Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetSkeletalMeshComponent()->Bounds);
879 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
881 Объявляет — USceneThumbnailInfo* ThumbnailInfo = Cast<USceneThumbnailInfo>(PreviewAnimation->ThumbnailInfo);
882 Если (ThumbnailInfo)
884   Если (TargetDistance + ThumbnailInfo->OrbitZoom < 0)
886     Записывает в ThumbnailInfo->OrbitZoom значение -TargetDistance
889 Иначе
891   Записывает в ThumbnailInfo значение USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>()
894 Записывает в OutOrigin значение FVector(0, 0, -BoundsZOffset)
895 Записывает в OutOrbitPitch значение ThumbnailInfo->OrbitPitch
896 Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
897 Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
```

<a id="sym-1134236"></a>

## FAnimBlueprintThumbnailScene::FAnimBlueprintThumbnailScene

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 906 · function

```
FAnimBlueprintThumbnailScene::FAnimBlueprintThumbnailScene()
```

AST · строки 906–923

```
907 Инициализирует — : FThumbnailPreviewScene()
909 Записывает в bForceAllUsedMipsResident значение false
912 Объявляет — FActorSpawnParameters SpawnInfo;
913 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
914 Записывает в SpawnInfo.bNoFail значение true
915 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
916 Записывает в PreviewActor значение GetWorld()->SpawnActor<ASkeletalMeshActor>(SpawnInfo)
918 Вызывает PreviewActor->SetActorEnableCollision(false)
919 Если (USkeletalMeshComponent* SkelMeshComp = PreviewActor->GetSkeletalMeshComponent())
921   Записывает в SkelMeshComp->bSuppressNotifyEventDispatch значение true
```

<a id="sym-1134237"></a>

## FAnimBlueprintThumbnailScene::SetAnimBlueprint

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 925 · function

```
bool FAnimBlueprintThumbnailScene::SetAnimBlueprint(class UAnimBlueprint * InBlueprint)
```

AST · строки 925–971

```
927 Вызывает PreviewActor->GetSkeletalMeshComponent()->OverrideMaterials.Empty()
929 Объявляет — bool bSetSucessfully = false;
931 Записывает в PreviewBlueprint значение InBlueprint
933 Если (InBlueprint)
935   Если (USkeleton* Skeleton = InBlueprint->TargetSkeleton)
937     Объявляет — USkeletalMesh* PreviewSkeletalMesh = Skeleton->GetAssetPreviewMesh(InBlueprint);
938     Если (!PreviewSkeletalMesh)
940       Записывает в PreviewSkeletalMesh значение Skeleton->FindCompatibleMesh()
942     Вызывает PreviewActor->GetSkeletalMeshComponent()->SetSkeletalMesh(PreviewSkeletalMesh)
944     Если (PreviewSkeletalMesh)
946       Записывает в bSetSucessfully значение true
948       Вызывает PreviewActor->GetSkeletalMeshComponent()->SetAnimInstanceClass(InBlueprint->GeneratedClass)
950       Объявляет — FTransform MeshTransform = FTransform::Identity;
952       Вызывает PreviewActor->SetActorLocation(FVector(0, 0, 0), false)
953       Вызывает PreviewActor->GetSkeletalMeshComponent()->UpdateBounds()
956       Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetSkeletalMeshComponent()->Bounds);
957       Вызывает PreviewActor->SetActorLocation(-PreviewActor->GetSkeletalMeshComponent()->Bounds.Origin + FVector(0, 0, BoundsZOffset), false)
958       Вызывает PreviewActor->GetSkeletalMeshComponent()->RecreateRenderState_Concurrent()
963 Если (!bSetSucessfully)
965   Вызывает CleanupComponentChildren(PreviewActor->GetSkeletalMeshComponent())
966   Вызывает PreviewActor->GetSkeletalMeshComponent()->SetSkeletalMesh(nullptr)
967   Вызывает PreviewActor->GetSkeletalMeshComponent()->SetAnimInstanceClass(nullptr)
970 Возвращает bSetSucessfully
```

<a id="sym-1134238"></a>

## FAnimBlueprintThumbnailScene::CleanupComponentChildren

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 973 · function

```
void FAnimBlueprintThumbnailScene::CleanupComponentChildren(USceneComponent * Component)
```

AST · строки 973–984

```
975 Если (Component)
977   Цикл — for (int32 ComponentIdx = Component->GetAttachChildren().Num() - 1; ComponentIdx >= 0; --ComponentIdx)
979     Вызывает CleanupComponentChildren(Component->GetAttachChildren()[ComponentIdx])
980     Вызывает Component->GetAttachChildren()[ComponentIdx]->DestroyComponent()
982   Вызывает check(Component->GetAttachChildren().Num() == 0)
```

<a id="sym-1134239"></a>

## FAnimBlueprintThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 986 · function

```
void FAnimBlueprintThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 986–1015

```
988 Вызывает check(PreviewBlueprint)
989 Вызывает check(PreviewActor->GetSkeletalMeshComponent())
990 Вызывает check(PreviewActor->GetSkeletalMeshComponent()->GetSkeletalMeshAsset())
992 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(InFOVDegrees) * 0.5f;
994 Объявляет — const float HalfMeshSize = static_cast<float>(PreviewActor->GetSkeletalMeshComponent()->Bounds.SphereRadius);
995 Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetSkeletalMeshComponent()->Bounds);
996 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
998 Объявляет — USceneThumbnailInfo* ThumbnailInfo = Cast<USceneThumbnailInfo>(PreviewBlueprint->ThumbnailInfo);
999 Если (ThumbnailInfo)
1001   Если (TargetDistance + ThumbnailInfo->OrbitZoom < 0)
1003     Записывает в ThumbnailInfo->OrbitZoom значение -TargetDistance
1006 Иначе
1008   Записывает в ThumbnailInfo значение USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>()
1011 Записывает в OutOrigin значение FVector(0, 0, -BoundsZOffset)
1012 Записывает в OutOrbitPitch значение ThumbnailInfo->OrbitPitch
1013 Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
1014 Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
```

<a id="sym-1134240"></a>

## FPhysicsAssetThumbnailScene::FPhysicsAssetThumbnailScene

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 1023 · function

```
FPhysicsAssetThumbnailScene::FPhysicsAssetThumbnailScene()
```

AST · строки 1023–1036

```
1024 Инициализирует — : FThumbnailPreviewScene()
1026 Записывает в bForceAllUsedMipsResident значение false
1029 Объявляет — FActorSpawnParameters SpawnInfo;
1030 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
1031 Записывает в SpawnInfo.bNoFail значение true
1032 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
1033 Записывает в PreviewActor значение GetWorld()->SpawnActor<ASkeletalMeshActor>( SpawnInfo )
1035 Вызывает PreviewActor->SetActorEnableCollision(false)
```

<a id="sym-1134241"></a>

## FPhysicsAssetThumbnailScene::SetPhysicsAsset

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 1038 · function

```
void FPhysicsAssetThumbnailScene::SetPhysicsAsset(UPhysicsAsset * InPhysicsAsset)
```

AST · строки 1038–1066

```
1040 Вызывает PreviewActor->GetSkeletalMeshComponent()->OverrideMaterials.Empty()
1041 Вызывает PreviewActor->SetActorEnableCollision(true)
1043 Если (InPhysicsAsset)
1045   Объявляет — USkeletalMesh* SkeletalMesh = InPhysicsAsset->PreviewSkeletalMesh.LoadSynchronous();
1046   Если (SkeletalMesh)
1048     Вызывает PreviewActor->GetSkeletalMeshComponent()->SetSkeletalMesh(SkeletalMesh)
1050     Объявляет — FTransform MeshTransform = FTransform::Identity;
1052     Вызывает PreviewActor->SetActorLocation(FVector(0,0,0), false)
1053     Вызывает PreviewActor->GetSkeletalMeshComponent()->UpdateBounds()
1056     Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetSkeletalMeshComponent()->Bounds);
1057     Вызывает PreviewActor->SetActorLocation( -PreviewActor->GetSkeletalMeshComponent()->Bounds.Origin + FVector(0, 0, BoundsZOffset), false )
1058     Вызывает PreviewActor->GetSkeletalMeshComponent()->RecreateRenderState_Concurrent()
1061 Иначе
1063   Вызывает PreviewActor->GetSkeletalMeshComponent()->SetSkeletalMesh(nullptr)
1064   Вызывает PreviewActor->GetSkeletalMeshComponent()->ClearAnimScriptInstance()
```

<a id="sym-1134242"></a>

## FPhysicsAssetThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 1068 · function

```
void FPhysicsAssetThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 1068–1095

```
1070 Вызывает check(PreviewActor->GetSkeletalMeshComponent())
1072 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(InFOVDegrees) * 0.5f;
1074 Объявляет — const float HalfMeshSize = static_cast<float>(PreviewActor->GetSkeletalMeshComponent()->Bounds.SphereRadius);
1075 Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetSkeletalMeshComponent()->Bounds);
1076 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
1078 Объявляет — USceneThumbnailInfo* ThumbnailInfo = USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>();
1079 Если (PreviewActor->GetSkeletalMeshComponent()->GetSkeletalMeshAsset() && PreviewActor->GetSkeletalMeshComponent()->GetSkeletalMeshAsset()->GetPhysicsAsset())
1081   Если ( USceneThumbnailInfo* InteralThumbnailInfo = Cast<USceneThumbnailInfo>(PreviewActor->GetSkeletalMeshComponent()->GetSkeletalMeshAsset()->GetPhysicsAsset()->ThumbnailInfo) )
1083     Записывает в ThumbnailInfo значение InteralThumbnailInfo
1084     Если ( TargetDistance + InteralThumbnailInfo->OrbitZoom < 0 )
1086       Записывает в InteralThumbnailInfo->OrbitZoom значение -TargetDistance
1091 Записывает в OutOrigin значение FVector(0, 0, -BoundsZOffset)
1092 Записывает в OutOrbitPitch значение ThumbnailInfo->OrbitPitch
1093 Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
1094 Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
```

<a id="sym-1134243"></a>

## FClassActorThumbnailScene::FClassActorThumbnailScene

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 1103 · function

```
FClassActorThumbnailScene::FClassActorThumbnailScene()
```

AST · строки 1103–1109

```
1104 Инициализирует — : FThumbnailPreviewScene() , NumStartingActors(0) , PreviewActor(nullptr)
1108 Записывает в NumStartingActors значение GetWorld()->GetCurrentLevel()->Actors.Num()
```

<a id="sym-1134244"></a>

## FClassActorThumbnailScene::SpawnPreviewActor

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 1111 · function

```
void FClassActorThumbnailScene::SpawnPreviewActor(UClass * InClass)
```

AST · строки 1111–1147

```
1113 Если (PreviewActor.IsStale())
1115   Записывает в PreviewActor значение nullptr
1116   Вызывает ClearStaleActors()
1119 Если (PreviewActor.IsValid())
1121   Если (PreviewActor->GetClass() == InClass)
1123     Завершает вызов без значения
1126   Вызывает PreviewActor->Destroy()
1127   Записывает в PreviewActor значение nullptr
1129 Если (InClass && !InClass->HasAnyClassFlags(CLASS_Deprecated | CLASS_Abstract))
1132   Объявляет — FActorSpawnParameters SpawnInfo;
1133   Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
1134   Записывает в SpawnInfo.bNoFail значение true
1135   Записывает в SpawnInfo.ObjectFlags значение RF_Transient
1136   Записывает в PreviewActor значение GetWorld()->SpawnActor<AActor>(InClass, SpawnInfo)
1138   Если (PreviewActor.IsValid())
1140     Объявляет — const FBoxSphereBounds Bounds = GetPreviewActorBounds();
1141     Объявляет — const float BoundsZOffset = GetBoundsZOffset(Bounds);
1142     Объявляет — const FVector TargetLocation(-Bounds.Origin + FVector(0, 0, BoundsZOffset));
1144     Вызывает PreviewActor->SetActorLocation(TargetLocation)
```

<a id="sym-1134245"></a>

## FClassActorThumbnailScene::ClearStaleActors

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 1149 · function

```
void FClassActorThumbnailScene::ClearStaleActors()
```

AST · строки 1149–1160

```
1151 Объявляет — ULevel* Level = GetWorld()->GetCurrentLevel();
1153 Цикл — for (int32 i = NumStartingActors; i < Level->Actors.Num(); ++i)
1155   Если (Level->Actors[i])
1157     Вызывает Level->Actors[i]->Destroy()
```

<a id="sym-1134246"></a>

## FClassActorThumbnailScene::IsValidComponentForVisualization

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 1162 · function

```
bool FClassActorThumbnailScene::IsValidComponentForVisualization(const UActorComponent * Component)
```

AST · строки 1162–1190

```
1164 Объявляет — const UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(Component);
1165 Если ( PrimComp && PrimComp->IsVisible() && !PrimComp->bHiddenInGame )
1167   Объявляет — const UStaticMeshComponent* StaticMeshComp = Cast<UStaticMeshComponent>(Component);
1168   Если ( StaticMeshComp && StaticMeshComp->GetStaticMesh())
1170     Возвращает true
1173   Объявляет — const USkeletalMeshComponent* SkelMeshComp = Cast<USkeletalMeshComponent>(Component);
1174   Если ( SkelMeshComp && SkelMeshComp->GetSkeletalMeshAsset())
1176     Возвращает true
1181   Объявляет — const FName ClassName = Component->GetClass()->GetFName();
1182   Объявляет — const FName GeometryCollectionClassName("GeometryCollectionComponent");
1183   Если (ClassName == GeometryCollectionClassName)
1185     Возвращает true
1189 Возвращает false
```

<a id="sym-1134247"></a>

## FClassActorThumbnailScene::GetPreviewActorBounds

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 1192 · function

```
FBoxSphereBounds FClassActorThumbnailScene::GetPreviewActorBounds() const
```

AST · строки 1192–1211

```
1194 Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
1195 Если (PreviewActor.IsValid() && PreviewActor->GetRootComponent())
1197   Объявляет — TArray<USceneComponent*> PreviewComponents;
1198   Вызывает PreviewActor->GetRootComponent()->GetChildrenComponents(true, PreviewComponents)
1199   Вызывает PreviewComponents.Add(PreviewActor->GetRootComponent())
1201   Перебор — for (USceneComponent* PreviewComponent : PreviewComponents)
1203     Если (IsValidComponentForVisualization(PreviewComponent))
1205       Обновляет BoundsBuilder операцией += с PreviewComponent->Bounds
1210 Возвращает BoundsBuilder
```

<a id="sym-1134248"></a>

## FClassActorThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 1213 · function

```
void FClassActorThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 1213–1230

```
1215 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(InFOVDegrees) * 0.5f;
1217 Объявляет — const FBoxSphereBounds Bounds = GetPreviewActorBounds();
1219 Объявляет — const float HalfMeshSize = static_cast<float>(Bounds.SphereRadius * 1.15);
1220 Объявляет — const float BoundsZOffset = GetBoundsZOffset(Bounds);
1221 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
1223 Объявляет — USceneThumbnailInfo* ThumbnailInfo = GetSceneThumbnailInfo(TargetDistance);
1224 Вызывает check(ThumbnailInfo)
1226 Записывает в OutOrigin значение FVector(0, 0, -BoundsZOffset)
1227 Записывает в OutOrbitPitch значение ThumbnailInfo->OrbitPitch
1228 Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
1229 Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
```

<a id="sym-1134249"></a>

## FBlueprintThumbnailScene::FBlueprintThumbnailScene

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 1238 · function

```
FBlueprintThumbnailScene::FBlueprintThumbnailScene()
```

AST · строки 1238–1242

```
1239 Инициализирует — : FClassActorThumbnailScene() , CurrentBlueprint(nullptr)
1241 Пустое тело функции.
```

<a id="sym-1134250"></a>

## FBlueprintThumbnailScene::SetBlueprint

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 1244 · function

```
void FBlueprintThumbnailScene::SetBlueprint(UBlueprint * Blueprint)
```

AST · строки 1244–1249

```
1246 Записывает в CurrentBlueprint значение Blueprint
1247 Объявляет — UClass* BPClass = (Blueprint ? *Blueprint->GeneratedClass : nullptr);
1248 Вызывает SpawnPreviewActor(BPClass)
```

<a id="sym-1134251"></a>

## FBlueprintThumbnailScene::BlueprintChanged

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 1251 · function

```
void FBlueprintThumbnailScene::BlueprintChanged(UBlueprint * Blueprint)
```

AST · строки 1251–1258

```
1253 Если (CurrentBlueprint == Blueprint)
1255   Объявляет — UClass* BPClass = (Blueprint ? *Blueprint->GeneratedClass : nullptr);
1256   Вызывает SpawnPreviewActor(BPClass)
```

<a id="sym-1134252"></a>

## FBlueprintThumbnailScene::GetSceneThumbnailInfo

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 1260 · function

```
USceneThumbnailInfo * FBlueprintThumbnailScene::GetSceneThumbnailInfo(const float TargetDistance) const
```

AST · строки 1260–1279

```
1262 Объявляет — UBlueprint* Blueprint = CurrentBlueprint.Get();
1263 Вызывает check(Blueprint)
1265 Объявляет — USceneThumbnailInfo* ThumbnailInfo = Cast<USceneThumbnailInfo>(Blueprint->ThumbnailInfo);
1266 Если ( ThumbnailInfo )
1268   Если ( TargetDistance + ThumbnailInfo->OrbitZoom < 0 )
1270     Записывает в ThumbnailInfo->OrbitZoom значение -TargetDistance
1273 Иначе
1275   Записывает в ThumbnailInfo значение USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>()
1278 Возвращает ThumbnailInfo
```

<a id="sym-1134253"></a>

## FClassThumbnailScene::FClassThumbnailScene

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 1287 · function

```
FClassThumbnailScene::FClassThumbnailScene()
```

AST · строки 1287–1291

```
1288 Инициализирует — : FClassActorThumbnailScene() , CurrentClass(nullptr)
1290 Пустое тело функции.
```

<a id="sym-1134254"></a>

## FClassThumbnailScene::SetClass

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 1293 · function

```
void FClassThumbnailScene::SetClass(UClass * Class)
```

AST · строки 1293–1297

```
1295 Записывает в CurrentClass значение Class
1296 Вызывает SpawnPreviewActor(CurrentClass)
```

<a id="sym-1134255"></a>

## FClassThumbnailScene::GetSceneThumbnailInfo

Source/Editor/UnrealEd/Private/ThumbnailHelpers.cpp, строка 1299 · function

```
USceneThumbnailInfo * FClassThumbnailScene::GetSceneThumbnailInfo(const float TargetDistance) const
```

AST · строки 1299–1304

```
1302 Объявляет — USceneThumbnailInfo* ThumbnailInfo = USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>();
1303 Возвращает ThumbnailInfo
```

<a id="sym-1134256"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogThumbnailManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1134257"></a>

## UThumbnailManager::UThumbnailManager

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 33 · function

```
UThumbnailManager::UThumbnailManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 33–75

```
34 Инициализирует — : Super(ObjectInitializer)
36 Если (!IsRunningCommandlet())
39   Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UStaticMesh> EditorCubeMesh; ConstructorHelpers::FObjectFinder<UStaticMesh> EditorSphereMesh; ConstructorHelpers::FObjectFinder<UStaticMesh> EditorCylinderMesh; ConstructorHelpers::FObjectFinder<UStaticMesh> EditorPlaneMesh; ConstructorHelpers::FObjectFinder<UStaticMesh> EditorShaderBallMesh; ConstructorHelpers::FObjectFinder<UStaticMesh> EditorSkySphereMesh; ConstructorHelpers::FObjectFinder<UMaterial> FloorPlaneMaterial; ConstructorHelpers::FObjectFinder<UTextureCube> DaylightAmbientCubemap; FConstructorStatics() : EditorCubeMesh(TEXT("/Engine/EditorMeshes/EditorCube")) , EditorSphereMesh(TEXT("/Engine/EditorMeshes/EditorSphere")) , EditorCylinderMesh(TEXT("/Engine/EditorMeshes/EditorCylinder")) , EditorPlaneMesh(TEXT("/Engine/EditorMeshes/EditorPlane")) , EditorShaderBallMesh(TEXT("/Engine/EditorMeshes/EditorShaderBall")) , EditorSkySphereMesh(TEXT("/Engine/EditorMeshes/EditorSkySphere")) , FloorPlaneMaterial(TEXT("/Engine/EditorMaterials/Thumbnails/FloorPlaneMaterial")) , DaylightAmbientCubemap(TEXT("/Engine/MapTemplates/Sky/DaylightAmbientCubemap")) { } }
62   Объявляет — static FConstructorStatics ConstructorStatics;
64   Записывает в EditorCube значение ConstructorStatics.EditorCubeMesh.Object
65   Записывает в EditorSphere значение ConstructorStatics.EditorSphereMesh.Object
66   Записывает в EditorCylinder значение ConstructorStatics.EditorCylinderMesh.Object
67   Записывает в EditorPlane значение ConstructorStatics.EditorPlaneMesh.Object
68   Записывает в EditorShaderBall значение ConstructorStatics.EditorShaderBallMesh.Object
69   Записывает в EditorSkySphere значение ConstructorStatics.EditorSkySphereMesh.Object
70   Записывает в FloorPlaneMaterial значение ConstructorStatics.FloorPlaneMaterial.Object
71   Записывает в AmbientCubemap значение ConstructorStatics.DaylightAmbientCubemap.Object
73   Вызывает SetupCheckerboardTexture()
```

<a id="sym-1134258"></a>

## UThumbnailManager::UThumbnailManager::FConstructorStatics::FConstructorStatics

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 50 · function

```
UThumbnailManager::UThumbnailManager::FConstructorStatics::FConstructorStatics()
```

AST · строки 50–60

```
51 Инициализирует — : EditorCubeMesh(TEXT("/Engine/EditorMeshes/EditorCube")) , EditorSphereMesh(TEXT("/Engine/EditorMeshes/EditorSphere")) , EditorCylinderMesh(TEXT("/Engine/EditorMeshes/EditorCylinder")) , EditorPlaneMesh(TEXT("/Engine/EditorMeshes/EditorPlane")) , EditorShaderBallMesh(TEXT("/Engine/EditorMeshes/EditorShaderBall")) , EditorSkySphereMesh(TEXT("/Engine/EditorMeshes/EditorSkySphere")) , FloorPlaneMaterial(TEXT("/Engine/EditorMaterials/Thumbnails/FloorPlaneMaterial")) , DaylightAmbientCubemap(TEXT("/Engine/MapTemplates/Sky/DaylightAmbientCubemap"))
59 Пустое тело функции.
```

<a id="sym-1134259"></a>

## UThumbnailManager::Initialize

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 77 · function

```
void UThumbnailManager::Initialize(void)
```

AST · строки 77–95

```
79 Если (bIsInitialized == false)
81   Вызывает InitializeRenderTypeArray(RenderableThumbnailTypes)
84   Записывает в SharedThumbnailPool значение MakeShared<FAssetThumbnailPool>(4096)
86   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &UThumbnailManager::OnObjectPropertyChanged)
88   Если (GEditor)
90     Вызывает GEditor->OnActorMoved().AddUObject(this, &UThumbnailManager::OnActorPostEditMove)
93   Записывает в bIsInitialized значение true
```

<a id="sym-1134260"></a>

## UThumbnailManager::InitializeRenderTypeArray

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 97 · function

```
void UThumbnailManager::InitializeRenderTypeArray(TArray<FThumbnailRenderingInfo> & ThumbnailRendererTypes)
```

AST · строки 97–128

```
100 Цикл — for (int32 Index = 0; Index < ThumbnailRendererTypes.Num(); Index++)
102   Объявляет — FThumbnailRenderingInfo& RenderInfo = ThumbnailRendererTypes[Index];
105   Если (RenderInfo.ClassNeedingThumbnailName.Len() > 0)
108     Записывает в RenderInfo.ClassNeedingThumbnail значение LoadObject<UClass>(nullptr, *RenderInfo.ClassNeedingThumbnailName, nullptr, LOAD_None, nullptr)
111   Если (RenderInfo.RendererClassName.Len() > 0)
115     Объявляет — UClass* RenderClass = LoadObject<UClass>(nullptr, *RenderInfo.RendererClassName, nullptr, LOAD_None, nullptr);
116     Если (RenderClass != nullptr)
118       Записывает в RenderInfo.Renderer значение NewObject<UThumbnailRenderer>(GetTransientPackage(), RenderClass)
123   Если (RenderInfo.Renderer != nullptr)
125     Вызывает RenderInfoMap.Add(RenderInfo.ClassNeedingThumbnail, &RenderInfo)
```

<a id="sym-1134261"></a>

## UThumbnailManager::BeginDestroy

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 130 · function

```
void UThumbnailManager::BeginDestroy()
```

AST · строки 130–135

```
132 Вызывает Super::BeginDestroy()
134 Вызывает SharedThumbnailPool.Reset()
```

<a id="sym-1134262"></a>

## UThumbnailManager::GetRenderingInfo

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 137 · function

```
FThumbnailRenderingInfo * UThumbnailManager::GetRenderingInfo(UObject * Object)
```

AST · строки 137–208

```
140 Если (bMapNeedsUpdate == true)
142   Вызывает RenderInfoMap.Empty()
143   Записывает в bMapNeedsUpdate значение false
146 Вызывает check(Object)
148 Объявляет — TArray<FThumbnailRenderingInfo>& ThumbnailTypes = RenderableThumbnailTypes;
150 Объявляет — auto FindThumbnailRendererForClass = [&](UObject* Object, UClass* ClassToCheck) -> FThumbnailRenderingInfo* { // Search for the cached entry and do the slower if not found FThumbnailRenderingInfo* RenderInfo = RenderInfoMap.FindRef(ClassToCheck); if (RenderInfo == nullptr) { // Loop through searching for the right thumbnail entry for (int32 Index = ThumbnailTypes.Num() - 1; (Index >= 0) && (RenderInfo == nullptr); Index--) { RenderInfo = &ThumbnailTypes[Index]; // See if this thumbnail renderer will work for the specified class or // if there is some data reason not to render the thumbnail if ((ClassToCheck->IsChildOf(RenderInfo->ClassNeedingThumbnail) == false) || (RenderInfo->Renderer == nullptr)) { RenderInfo = nullptr; } } // Make sure to add it to the cache if it is missing RenderInfoMap.Add(ClassToCheck, (RenderInfo != nullptr) ? RenderInfo : &NotSupported); } if (RenderInfo && RenderInfo->Renderer && !RenderInfo->Renderer->CanVisualizeAsset(Object)) { // This is an asset with a thumbnail renderer, but it can't visualized (i.e it is something like a blueprint that doesn't contain any visible primitive components) RenderInfo = nullptr; } return RenderInfo; };
182 Объявляет — FThumbnailRenderingInfo* RenderInfo = FindThumbnailRendererForClass(Object, Object->GetClass());
185 Если (RenderInfo == nullptr)
187   Если (UBlueprint* Blueprint = Cast<UBlueprint>(Object))
189     Если (Blueprint->GeneratedClass != nullptr)
191       Объявляет — UObject* ClassCDO = Blueprint->GeneratedClass->GetDefaultObject(false);
192       Записывает в RenderInfo значение FindThumbnailRendererForClass(ClassCDO, Blueprint->GeneratedClass)
193       Если (RenderInfo != nullptr)
195         Записывает в RenderInfo->bUseClassDefaultObject значение true
202 Если (RenderInfo == &NotSupported)
204   Записывает в RenderInfo значение nullptr
207 Возвращает RenderInfo
```

<a id="sym-1134263"></a>

## UThumbnailManager::GetRenderingInfo::__anon86563a540102

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 151 · function

```
FThumbnailRenderingInfo * UThumbnailManager::GetRenderingInfo::__anon86563a540102(UObject* Object, UClass* ClassToCheck)
```

Лямбда AST · строки 151–180

```
150 Захват лямбды — [&]
153 Объявляет — FThumbnailRenderingInfo* RenderInfo = RenderInfoMap.FindRef(ClassToCheck);
154 Если (RenderInfo == nullptr)
157   Цикл — for (int32 Index = ThumbnailTypes.Num() - 1; (Index >= 0) && (RenderInfo == nullptr); Index--)
159     Записывает в RenderInfo значение &ThumbnailTypes[Index]
163     Если ((ClassToCheck->IsChildOf(RenderInfo->ClassNeedingThumbnail) == false) || (RenderInfo->Renderer == nullptr))
165       Записывает в RenderInfo значение nullptr
170   Вызывает RenderInfoMap.Add(ClassToCheck, (RenderInfo != nullptr) ? RenderInfo : &NotSupported)
173 Если (RenderInfo && RenderInfo->Renderer && !RenderInfo->Renderer->CanVisualizeAsset(Object))
176   Записывает в RenderInfo значение nullptr
179 Возвращает RenderInfo
```

<a id="sym-1134264"></a>

## UThumbnailManager::Serialize

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 210 · function

```
void UThumbnailManager::Serialize(FArchive & Ar)
```

AST · строки 210–216

```
212 Вызывает Super::Serialize(Ar)
215 Записывает в bMapNeedsUpdate значение true
```

<a id="sym-1134265"></a>

## UThumbnailManager::RegisterCustomRenderer

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 218 · function

```
void UThumbnailManager::RegisterCustomRenderer(UClass * Class,TSubclassOf<UThumbnailRenderer> RendererClass)
```

AST · строки 218–252

```
220 Вызывает check(Class != nullptr)
221 Вызывает check(*RendererClass != nullptr)
223 Объявляет — const FString NewClassPathName = Class->GetPathName();
226 Цикл — for (int32 Index = 0; Index < RenderableThumbnailTypes.Num(); ++Index)
228   Если (ensure(RenderableThumbnailTypes[Index].ClassNeedingThumbnailName != NewClassPathName))
231   Иначе
233     Завершает вызов без значения
238 Объявляет — FThumbnailRenderingInfo& Info = *(new (RenderableThumbnailTypes) FThumbnailRenderingInfo());
239 Записывает в Info.ClassNeedingThumbnailName значение NewClassPathName
240 Записывает в Info.ClassNeedingThumbnail значение Class
241 Если (FApp::CanEverRender())
243   Записывает в Info.Renderer значение NewObject<UThumbnailRenderer>(GetTransientPackage(), RendererClass)
245 Иначе
247   Записывает в Info.Renderer значение nullptr
249 Записывает в Info.RendererClassName значение RendererClass->GetPathName()
251 Записывает в bMapNeedsUpdate значение true
```

<a id="sym-1134266"></a>

## UThumbnailManager::UnregisterCustomRenderer

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 254 · function

```
void UThumbnailManager::UnregisterCustomRenderer(UClass * Class)
```

AST · строки 254–273

```
256 Вызывает check(Class != nullptr)
258 Объявляет — const FString OldClassPathName = Class->GetPathName();
260 Цикл — for (int32 Index = 0; Index < RenderableThumbnailTypes.Num(); )
262   Если (RenderableThumbnailTypes[Index].ClassNeedingThumbnailName == OldClassPathName)
264     Вызывает RenderableThumbnailTypes.RemoveAtSwap(Index)
266   Иначе
268     Операция — ++Index
272 Записывает в bMapNeedsUpdate значение true
```

<a id="sym-1134267"></a>

## UThumbnailManager::Get

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 275 · function

```
UThumbnailManager & UThumbnailManager::Get()
```

Границы Ctags · строки 275–306

```
278 Если (ThumbnailManagerSingleton == nullptr)
280   Объявляет — FString ClassName = GetDefault<UThumbnailManager>()->ThumbnailManagerClassName;
281   Если (!ClassName.IsEmpty())
284     Объявляет — UClass* Class = LoadObject<UClass>(nullptr, *ClassName, nullptr, LOAD_None, nullptr);
285     Если (Class != nullptr)
288       Записывает в ThumbnailManagerSingleton значение NewObject<UThumbnailManager>(GetTransientPackage(), Class)
293   Если (ThumbnailManagerSingleton == nullptr)
295     Записывает в ThumbnailManagerSingleton значение NewObject<UThumbnailManager>()
299   Вызывает ThumbnailManagerSingleton->AddToRoot()
302   Вызывает ThumbnailManagerSingleton->Initialize()
305 Возвращает *ThumbnailManagerSingleton
```

<a id="sym-1134268"></a>

## UThumbnailManager::TryGet

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 308 · function

```
UThumbnailManager * UThumbnailManager::TryGet()
```

AST · строки 308–311

```
310 Возвращает ThumbnailManagerSingleton
```

<a id="sym-1134269"></a>

## UThumbnailManager::SetupCheckerboardTexture

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 313 · function

```
void UThumbnailManager::SetupCheckerboardTexture()
```

AST · строки 313–321

```
315 Если (CheckerboardTexture)
317   Завершает вызов без значения
320 Записывает в CheckerboardTexture значение FImageUtils::CreateCheckerboardTexture(FColor(128, 128, 128), FColor(64, 64, 64), 32)
```

<a id="sym-1134270"></a>

## UThumbnailManager::CaptureProjectThumbnail

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 323 · function

```
bool UThumbnailManager::CaptureProjectThumbnail(FViewport * Viewport,const FString & OutputFilename,bool bUseSCCIfPossible)
```

AST · строки 323–429

```
325 Объявляет — const uint32 AutoScreenshotSize = 192;
328 Объявляет — uint32 SrcWidth = Viewport->GetSizeXY().X;
329 Объявляет — uint32 SrcHeight = Viewport->GetSizeXY().Y;
331 Объявляет — TArray<FColor> OrigBitmap;
332 Если (Viewport->ReadPixels(OrigBitmap))
334   Вызывает check(OrigBitmap.Num() == SrcWidth * SrcHeight)
337   Объявляет — int32 CropSize = FMath::Min<uint32>(SrcWidth, SrcHeight);
339   Объявляет — int32 ScaledSize = FMath::Min<uint32>(AutoScreenshotSize, CropSize);
342   Объявляет — TArray64<FColor> CroppedBitmap;
343   Вызывает CroppedBitmap.AddUninitialized(CropSize*CropSize)
346   Объявляет — int32 CroppedSrcTop = (SrcHeight - CropSize) / 2;
347   Объявляет — int32 CroppedSrcLeft = (SrcWidth - CropSize) / 2;
349   Цикл — for (int32 Row = 0; Row < CropSize; ++Row)
352     Объявляет — int32 SrcPixelIndex = (CroppedSrcTop+Row) * SrcWidth + CroppedSrcLeft;
353     Объявляет — const void* SrcPtr = &(OrigBitmap[SrcPixelIndex]);
354     Объявляет — void* DstPtr = &(CroppedBitmap[Row * CropSize]);
355     Вызывает FMemory::Memcpy(DstPtr, SrcPtr, CropSize * 4)
358   Объявляет — FImageView CroppedImage(CroppedBitmap.GetData(),CropSize,CropSize);
360   Вызывает FImageCore::SetAlphaOpaque(CroppedImage)
363   Объявляет — FImage ScaledImage;
364   Объявляет — FImageView SaveImage;
365   Если (ScaledSize < CropSize)
367     Вызывает FImageCore::ResizeTo(CroppedImage,ScaledImage,ScaledSize,ScaledSize,ERawImageFormat::BGRA8,EGammaSpace::sRGB)
368     Записывает в SaveImage значение ScaledImage
370   Иначе
373     Записывает в SaveImage значение CroppedImage
378   Объявляет — TArray64<uint8> ScaledPng;
379   Если ( ! FImageUtils::CompressImage(ScaledPng, *OutputFilename, SaveImage) )
381     Возвращает false
385   Объявляет — const FString ScreenShotPath = FPaths::GetPath(OutputFilename);
386   Если ( IFileManager::Get().MakeDirectory(*ScreenShotPath, true) )
390     Объявляет — bool bMarkFileForAdd = false;
391     Объявляет — FString AbsoluteFilename = FPaths::ConvertRelativePathToFull(OutputFilename);
392     Объявляет — TArray<FString> FilesToBeCheckedOut;
393     Вызывает FilesToBeCheckedOut.Add(AbsoluteFilename)
395     Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
396     Если ( bUseSCCIfPossible && ISourceControlModule::Get().IsEnabled() && SourceControlProvider.IsAvailable() )
398       Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(AbsoluteFilename, EStateCacheUsage::ForceUpdate);
399       Если (SourceControlState.IsValid())
401         Если ( SourceControlState->CanCheckout() )
403           Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FCheckOut>(), FilesToBeCheckedOut)
405         Иначе
405           Если ( !SourceControlState->IsSourceControlled() )
407             Записывает в bMarkFileForAdd значение true
412     Если ( FFileHelper::SaveArrayToFile( ScaledPng, *OutputFilename ) )
414       Если ( bMarkFileForAdd )
416         Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), FilesToBeCheckedOut)
419       Возвращает true
422   Иначе
428 Возвращает false
```

<a id="sym-1134271"></a>

## UThumbnailManager::OnObjectPropertyChanged

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 431 · function

```
void UThumbnailManager::OnObjectPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 431–437

```
433 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
435   Вызывает DirtyThumbnailForObject(ObjectBeingModified)
```

<a id="sym-1134272"></a>

## UThumbnailManager::OnActorPostEditMove

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 439 · function

```
void UThumbnailManager::OnActorPostEditMove(AActor * Actor)
```

Передаёт управление DirtyThumbnailForObject с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 439–442

```
441 Вызывает DirtyThumbnailForObject(Actor)
```

<a id="sym-1134273"></a>

## UThumbnailManager::DirtyThumbnailForObject

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 444 · function

```
void UThumbnailManager::DirtyThumbnailForObject(UObject * ObjectBeingModified)
```

AST · строки 444–518

```
446 Если (!ObjectBeingModified)
448   Завершает вызов без значения
451 Если (ObjectBeingModified->HasAnyFlags(RF_ClassDefaultObject))
453   Если (ObjectBeingModified->GetClass()->ClassGeneratedBy != nullptr)
456     Записывает в ObjectBeingModified значение ObjectBeingModified->GetClass()->ClassGeneratedBy
459 Иначе
459   Если (AActor* ActorBeingModified = Cast<AActor>(ObjectBeingModified))
462     Записывает в ObjectBeingModified значение ActorBeingModified->GetWorld()
465 Если (ObjectBeingModified)
469   Объявляет — FObjectThumbnail* Thumbnail = ThumbnailTools::GetThumbnailForObject(ObjectBeingModified);
472   Если (Thumbnail == nullptr)
474     Объявляет — UPackage* ObjectPackage = ObjectBeingModified->GetOutermost();
476     Объявляет — const bool bMemoryPackage = FPackageName::IsMemoryPackage(ObjectBeingModified->GetPathName());
477     Объявляет — const bool bUnsavedPackage = ObjectPackage->HasAnyPackageFlags(PKG_NewlyCreated);
478     Объявляет — const bool bPackageDirty = ObjectPackage->IsDirty();
479     Объявляет — const bool bIsGarbageCollecting = IsGarbageCollecting();
480     Объявляет — const bool bUsesGenericThumbnail = [ObjectBeingModified, this]() -> bool // No need to dirty generic thumbnails { if (FThumbnailRenderingInfo* RenderingInfo = GetRenderingInfo(ObjectBeingModified)) { return RenderingInfo->Renderer == nullptr; } else { return true; } }();
492     Объявляет — const bool bTryLoadThumbnailFromDisk = !bIsGarbageCollecting && !bMemoryPackage && !bUnsavedPackage && !bUsesGenericThumbnail && bPackageDirty;
493     Если (bTryLoadThumbnailFromDisk)
495       Объявляет — FName ObjectFullName = FName(*ObjectBeingModified->GetFullName());
497       Объявляет — FThumbnailMap LoadedThumbnails;
498       Если (ThumbnailTools::ConditionallyLoadThumbnailsForObjects({ ObjectFullName }, LoadedThumbnails))
500         Записывает в Thumbnail значение LoadedThumbnails.Find(ObjectFullName)
502         Если (Thumbnail != nullptr)
504           Записывает в Thumbnail значение ThumbnailTools::CacheThumbnail(ObjectBeingModified->GetFullName(), Thumbnail, ObjectPackage)
510   Если (Thumbnail != nullptr)
513     Вызывает Thumbnail->MarkAsDirty()
516   Вызывает OnThumbnailDirtied.Broadcast(FSoftObjectPath(ObjectBeingModified))
```

<a id="sym-1134274"></a>

## UThumbnailManager::DirtyThumbnailForObject::__anon86563a540202

Source/Editor/UnrealEd/Private/ThumbnailManager.cpp, строка 481 · function

```
bool UThumbnailManager::DirtyThumbnailForObject::__anon86563a540202()
```

Лямбда AST · строки 481–490

```
480 Захват лямбды — [ObjectBeingModified, this]
482 Если (FThumbnailRenderingInfo* RenderingInfo = GetRenderingInfo(ObjectBeingModified))
484   Возвращает RenderingInfo->Renderer == nullptr
486 Иначе
488   Возвращает true
```

<a id="sym-1134275"></a>

## UAnimBlueprintThumbnailRenderer::UAnimBlueprintThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/AnimBlueprintThumbnailRenderer.cpp, строка 13 · function

```
UAnimBlueprintThumbnailRenderer::UAnimBlueprintThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-1134276"></a>

## UAnimBlueprintThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/AnimBlueprintThumbnailRenderer.cpp, строка 18 · function

```
bool UAnimBlueprintThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 18–40

```
20 Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Object);
22 Если (AnimBlueprint)
24   Если (USkeleton* Skeleton = AnimBlueprint->TargetSkeleton)
26     Объявляет — USkeletalMesh* PreviewSkeletalMesh = Skeleton->GetAssetPreviewMesh(AnimBlueprint);
27     Если (PreviewSkeletalMesh == nullptr)
29       Записывает в PreviewSkeletalMesh значение Skeleton->FindCompatibleMesh()
32     Если (PreviewSkeletalMesh && (PreviewSkeletalMesh->IsCompiling() || PreviewSkeletalMesh->GetResourceForRendering() == nullptr))
34       Возвращает false
39 Возвращает AnimBlueprint && AnimBlueprint->BlueprintType != BPTYPE_Interface && !AnimBlueprint->bIsTemplate
```

<a id="sym-1134277"></a>

## UAnimBlueprintThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/AnimBlueprintThumbnailRenderer.cpp, строка 42 · function

```
void UAnimBlueprintThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 42–66

```
44 Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Object);
45 Если (AnimBlueprint && AnimBlueprint->GeneratedClass)
47   Если (!ThumbnailScene)
49     Вызывает ThumbnailScene.Emplace()
52   Если (ThumbnailScene->SetAnimBlueprint(AnimBlueprint))
54     Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game)) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
58     Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
59     Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
60     Записывает в ViewFamily.EngineShowFlags.LOD значение 0
62     Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
63     Вызывает ThumbnailScene->SetAnimBlueprint(nullptr)
```

<a id="sym-1134278"></a>

## UAnimBlueprintThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Private/ThumbnailRendering/AnimBlueprintThumbnailRenderer.cpp, строка 68 · function

```
void UAnimBlueprintThumbnailRenderer::BeginDestroy()
```

AST · строки 68–73

```
70 Вызывает ThumbnailScene.Reset()
72 Вызывает Super::BeginDestroy()
```

<a id="sym-1134279"></a>

## UAnimSequenceThumbnailRenderer::UAnimSequenceThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/AnimSequenceThumbnailRenderer.cpp, строка 14 · function

```
UAnimSequenceThumbnailRenderer::UAnimSequenceThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–18

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в ThumbnailScene значение nullptr
```

<a id="sym-1134280"></a>

## UAnimSequenceThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/AnimSequenceThumbnailRenderer.cpp, строка 20 · function

```
bool UAnimSequenceThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 20–41

```
22 Объявляет — UAnimSequenceBase* AnimSequence = Cast<UAnimSequenceBase>(Object);
23 Если (AnimSequence != nullptr)
25   Если (USkeleton* Skeleton = AnimSequence->GetSkeleton())
27     Объявляет — USkeletalMesh* PreviewSkeletalMesh = Skeleton->GetAssetPreviewMesh(AnimSequence);
28     Если (PreviewSkeletalMesh == nullptr)
30       Записывает в PreviewSkeletalMesh значение Skeleton->FindCompatibleMesh()
33     Если (PreviewSkeletalMesh && (PreviewSkeletalMesh->IsCompiling() || PreviewSkeletalMesh->GetResourceForRendering() == nullptr))
35       Возвращает false
40 Возвращает true
```

<a id="sym-1134281"></a>

## UAnimSequenceThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/AnimSequenceThumbnailRenderer.cpp, строка 43 · function

```
void UAnimSequenceThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 43–67

```
45 Объявляет — UAnimSequenceBase* Anim = Cast<UAnimSequenceBase>(Object);
46 Если (Anim != nullptr)
48   Если ( ThumbnailScene == nullptr )
50     Записывает в ThumbnailScene значение new FAnimationSequenceThumbnailScene()
53   Если (ThumbnailScene->SetAnimation(Anim))
55     Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game)) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
59     Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
60     Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
61     Записывает в ViewFamily.EngineShowFlags.LOD значение 0
63     Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
64     Вызывает ThumbnailScene->SetAnimation(nullptr)
```

<a id="sym-1134282"></a>

## UAnimSequenceThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Private/ThumbnailRendering/AnimSequenceThumbnailRenderer.cpp, строка 69 · function

```
void UAnimSequenceThumbnailRenderer::BeginDestroy()
```

AST · строки 69–78

```
71 Если ( ThumbnailScene != nullptr )
73   Операция — delete ThumbnailScene
74   Записывает в ThumbnailScene значение nullptr
77 Вызывает Super::BeginDestroy()
```

<a id="sym-1134283"></a>

## UBlendSpaceThumbnailRenderer::UBlendSpaceThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/BlendSpaceThumbnailRenderer.cpp, строка 14 · function

```
UBlendSpaceThumbnailRenderer::UBlendSpaceThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–18

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в ThumbnailScene значение nullptr
```

<a id="sym-1134284"></a>

## UBlendSpaceThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/BlendSpaceThumbnailRenderer.cpp, строка 20 · function

```
bool UBlendSpaceThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 20–41

```
22 Объявляет — UBlendSpace* BlendSpace = Cast<UBlendSpace>(Object);
23 Если (BlendSpace != nullptr)
25   Если (USkeleton* Skeleton = BlendSpace->GetSkeleton())
27     Объявляет — USkeletalMesh* PreviewSkeletalMesh = Skeleton->GetAssetPreviewMesh(BlendSpace);
28     Если (PreviewSkeletalMesh == nullptr)
30       Записывает в PreviewSkeletalMesh значение Skeleton->FindCompatibleMesh()
33     Если (PreviewSkeletalMesh && (PreviewSkeletalMesh->IsCompiling() || PreviewSkeletalMesh->GetResourceForRendering() == nullptr))
35       Возвращает false
40 Возвращает true
```

<a id="sym-1134285"></a>

## UBlendSpaceThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/BlendSpaceThumbnailRenderer.cpp, строка 43 · function

```
void UBlendSpaceThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 43–67

```
45 Объявляет — UBlendSpace* BlendSpace = Cast<UBlendSpace>(Object);
46 Если (BlendSpace != nullptr)
48   Если (ThumbnailScene == nullptr)
50     Записывает в ThumbnailScene значение new FBlendSpaceThumbnailScene()
53   Если (ThumbnailScene->SetBlendSpace(BlendSpace))
55     Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game)) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
59     Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
60     Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
61     Записывает в ViewFamily.EngineShowFlags.LOD значение 0
63     Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
64     Вызывает ThumbnailScene->SetBlendSpace(nullptr)
```

<a id="sym-1134286"></a>

## UBlendSpaceThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Private/ThumbnailRendering/BlendSpaceThumbnailRenderer.cpp, строка 69 · function

```
void UBlendSpaceThumbnailRenderer::BeginDestroy()
```

AST · строки 69–78

```
71 Если ( ThumbnailScene != nullptr )
73   Операция — delete ThumbnailScene
74   Записывает в ThumbnailScene значение nullptr
77 Вызывает Super::BeginDestroy()
```

<a id="sym-1134287"></a>

## UBlueprintThumbnailRenderer::UBlueprintThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/BlueprintThumbnailRenderer.cpp, строка 13 · function

```
UBlueprintThumbnailRenderer::UBlueprintThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
14 Инициализирует — : Super(ObjectInitializer)
16 Вызывает FKismetEditorUtilities::OnBlueprintUnloaded.AddUObject(this, &UBlueprintThumbnailRenderer::OnBlueprintUnloaded)
```

<a id="sym-1134288"></a>

## UBlueprintThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/BlueprintThumbnailRenderer.cpp, строка 19 · function

```
bool UBlueprintThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 19–36

```
21 Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(Object);
23 Объявляет — bool bCanVisualizeAsset = false;
26 Если (Blueprint && Blueprint->GeneratedClass && Blueprint->GeneratedClass->IsChildOf(AActor::StaticClass()))
28   Вызывает AActor::ForEachComponentOfActorClassDefault<UActorComponent>(TSubclassOf<AActor>(Blueprint->GeneratedClass), [&](const UActorComponent* Component) { bCanVisualizeAsset = FBlueprintThumbnailScene::IsValidComponentForVisualization(Component); return !bCanVisualizeAsset; })
35 Возвращает bCanVisualizeAsset
```

<a id="sym-1134289"></a>

## UBlueprintThumbnailRenderer::CanVisualizeAsset::__anon60b934f60102

Source/Editor/UnrealEd/Private/ThumbnailRendering/BlueprintThumbnailRenderer.cpp, строка 29 · function

```
UBlueprintThumbnailRenderer::CanVisualizeAsset::__anon60b934f60102(const UActorComponent* Component)
```

Лямбда AST · строки 29–32

```
28 Захват лямбды — [&]
30 Записывает в bCanVisualizeAsset значение FBlueprintThumbnailScene::IsValidComponentForVisualization(Component)
31 Возвращает !bCanVisualizeAsset
```

<a id="sym-1134290"></a>

## UBlueprintThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/BlueprintThumbnailRenderer.cpp, строка 38 · function

```
void UBlueprintThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 38–66

```
40 Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(Object);
43 Объявляет — const bool bIsBlueprintValid = IsValid(Blueprint) && IsValid(Blueprint->GeneratedClass) && Blueprint->bHasBeenRegenerated //&& Blueprint->IsUpToDate() - This condition makes the thumbnail blank whenever the BP is dirty. It seems too strict. && !Blueprint->bBeingCompiled && !Blueprint->HasAnyFlags(RF_Transient);
49 Если (bIsBlueprintValid)
51   Если (!ThumbnailScene)
53     Вызывает ThumbnailScene.Emplace()
56   Вызывает ThumbnailScene->SetBlueprint(Blueprint)
57   Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game) ) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
61   Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
62   Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
64   Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
```

<a id="sym-1134291"></a>

## UBlueprintThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Private/ThumbnailRendering/BlueprintThumbnailRenderer.cpp, строка 68 · function

```
void UBlueprintThumbnailRenderer::BeginDestroy()
```

AST · строки 68–74

```
70 Вызывает FKismetEditorUtilities::OnBlueprintUnloaded.RemoveAll(this)
71 Вызывает ThumbnailScene.Reset()
73 Вызывает Super::BeginDestroy()
```

<a id="sym-1134292"></a>

## UBlueprintThumbnailRenderer::BlueprintChanged

Source/Editor/UnrealEd/Private/ThumbnailRendering/BlueprintThumbnailRenderer.cpp, строка 76 · function

```
void UBlueprintThumbnailRenderer::BlueprintChanged(UBlueprint * Blueprint)
```

AST · строки 76–85

```
78 Если (Blueprint && Blueprint->GeneratedClass)
80   Если (ThumbnailScene)
82     Вызывает ThumbnailScene->BlueprintChanged(Blueprint)
```

<a id="sym-1134293"></a>

## UBlueprintThumbnailRenderer::OnBlueprintUnloaded

Source/Editor/UnrealEd/Private/ThumbnailRendering/BlueprintThumbnailRenderer.cpp, строка 87 · function

```
void UBlueprintThumbnailRenderer::OnBlueprintUnloaded(UBlueprint * Blueprint)
```

AST · строки 87–96

```
89 Если (Blueprint && Blueprint->GeneratedClass)
91   Если (ThumbnailScene && ThumbnailScene->GetCurrentBlueprint() == Blueprint)
93     Вызывает ThumbnailScene.Reset()
```

<a id="sym-1134294"></a>

## UClassThumbnailRenderer::UClassThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/ClassThumbnailRenderer.cpp, строка 11 · function

```
UClassThumbnailRenderer::UClassThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjectInitializer)
14 Вызывает FKismetEditorUtilities::OnBlueprintGeneratedClassUnloaded.AddUObject(this, &UClassThumbnailRenderer::OnBlueprintGeneratedClassUnloaded)
```

<a id="sym-1134295"></a>

## UClassThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/ClassThumbnailRenderer.cpp, строка 17 · function

```
bool UClassThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 17–37

```
19 Объявляет — UClass* Class = Cast<UClass>(Object);
22 Если (Class && Class->IsChildOf(AActor::StaticClass()))
25   Объявляет — AActor* CDO = Class->GetDefaultObject<AActor>();
27   Перебор — for (UActorComponent* Component : CDO->GetComponents())
29     Если (FClassThumbnailScene::IsValidComponentForVisualization(Component))
31       Возвращает true
36 Возвращает false
```

<a id="sym-1134296"></a>

## UClassThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/ClassThumbnailRenderer.cpp, строка 39 · function

```
void UClassThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 39–59

```
41 Объявляет — UClass* Class = Cast<UClass>(Object);
42 Если (Class != nullptr)
44   Если (!ThumbnailScene)
46     Вызывает ThumbnailScene.Emplace()
49   Вызывает ThumbnailScene->SetClass(Class)
50   Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game) ) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
54   Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
55   Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
57   Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
```

<a id="sym-1134297"></a>

## UClassThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Private/ThumbnailRendering/ClassThumbnailRenderer.cpp, строка 61 · function

```
void UClassThumbnailRenderer::BeginDestroy()
```

AST · строки 61–67

```
63 Вызывает FKismetEditorUtilities::OnBlueprintGeneratedClassUnloaded.RemoveAll(this)
64 Вызывает ThumbnailScene.Reset()
66 Вызывает Super::BeginDestroy()
```

<a id="sym-1134298"></a>

## UClassThumbnailRenderer::OnBlueprintGeneratedClassUnloaded

Source/Editor/UnrealEd/Private/ThumbnailRendering/ClassThumbnailRenderer.cpp, строка 69 · function

```
void UClassThumbnailRenderer::OnBlueprintGeneratedClassUnloaded(UBlueprintGeneratedClass * BPGC)
```

AST · строки 69–75

```
71 Если (ThumbnailScene && ThumbnailScene->GetCurrentClass() == BPGC)
73   Вызывает ThumbnailScene.Reset()
```

<a id="sym-1134299"></a>

## UCurveLinearColorThumbnailRenderer::UCurveLinearColorThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/CurveThumbnailRenderer.cpp, строка 18 · function

```
UCurveLinearColorThumbnailRenderer::UCurveLinearColorThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–21

```
19 Инициализирует — : Super(ObjectInitializer)
20 Пустое тело функции.
```

<a id="sym-1134300"></a>

## UCurveFloatThumbnailRenderer::UCurveFloatThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/CurveThumbnailRenderer.cpp, строка 23 · function

```
UCurveFloatThumbnailRenderer::UCurveFloatThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–26

```
24 Инициализирует — : Super(ObjectInitializer)
25 Пустое тело функции.
```

<a id="sym-1134301"></a>

## UCurveVector3ThumbnailRenderer::UCurveVector3ThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/CurveThumbnailRenderer.cpp, строка 28 · function

```
UCurveVector3ThumbnailRenderer::UCurveVector3ThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–31

```
29 Инициализирует — : Super(ObjectInitializer)
30 Пустое тело функции.
```

<a id="sym-1134302"></a>

## UCurveFloatThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Private/ThumbnailRendering/CurveThumbnailRenderer.cpp, строка 33 · function

```
void UCurveFloatThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 33–46

```
35 Объявляет — UCurveFloat* Curve = Cast<UCurveFloat>(Object);
36 Если (Curve && !Curve->FloatCurve.IsEmpty())
38   Записывает в OutWidth значение 255
39   Записывает в OutHeight значение 255
41 Иначе
43   Записывает в OutWidth значение 0
44   Записывает в OutHeight значение 0
```

<a id="sym-1134303"></a>

## DrawCurve

Source/Editor/UnrealEd/Private/ThumbnailRendering/CurveThumbnailRenderer.cpp, строка 48 · function

```
void DrawCurve(const FRichCurve & Curve,FCanvas * Canvas,const FLinearColor & Color,float MinTime,float MaxTime,float MinValue,float MaxValue)
```

AST · строки 48–92

```
50 Объявляет — FVector2D TextureSize = Canvas->GetRenderTarget()->GetSizeXY();
51 Если (TextureSize.X == 0 || TextureSize.Y == 0)
53   Завершает вызов без значения
57 Объявляет — FVector2D PrevPos;
58 Объявляет — int Samples = TextureSize.X / 2.5;
59 Объявляет — float Padding = Samples / 5.0;
60 Цикл — for (int i = 0; i < Samples; i++)
62   Объявляет — float Time;
63   Если (i < Padding / 2)
65     Записывает в Time значение MinTime
67   Иначе
67     Если (i > (Samples - Padding / 2))
69       Записывает в Time значение MaxTime
71     Иначе
73       Объявляет — float TimeRange = (Samples - Padding) * (MaxTime - MinTime);
74       Записывает в Time значение TimeRange == 0 ? 0 : (i - Padding / 2) / TimeRange + MinTime
77   Объявляет — float Value = Curve.Eval(Time);
78   Объявляет — FVector2D Pos;
79   Записывает в Pos.X значение i * TextureSize.X / Samples
80   Объявляет — float NormalizedValue = 1 - (Value - MinValue) / (MaxValue - MinValue);
81   Записывает в Pos.Y значение NormalizedValue * (TextureSize.Y - Padding * 2) + Padding
83   Если (i > 0)
85     Объявляет — FCanvasLineItem Line(PrevPos, Pos);
86     Записывает в Line.LineThickness значение 1.5
87     Вызывает Line.SetColor(Color)
88     Вызывает Line.Draw(Canvas)
90   Записывает в PrevPos значение Pos
```

<a id="sym-1134304"></a>

## UCurveFloatThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/CurveThumbnailRenderer.cpp, строка 94 · function

```
void UCurveFloatThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 94–120

```
96 Если (UCurveFloat* Curve = Cast<UCurveFloat>(Object))
98   Объявляет — FVector2D TextureSize = Canvas->GetRenderTarget()->GetSizeXY();
99   Если (!bAdditionalViewFamily)
101     Вызывает Canvas->Clear(FLinearColor::Black)
104   Если (Curve->FloatCurve.GetNumKeys() < 2)
106     Объявляет — FCanvasLineItem Line(FVector2D(0, TextureSize.Y / 2), FVector2D(TextureSize.X, TextureSize.Y / 2));
107     Записывает в Line.LineThickness значение 1.5
108     Вызывает Line.SetColor(FLinearColor::Gray)
109     Вызывает Line.Draw(Canvas)
110     Завершает вызов без значения
113   Объявляет — float MinTime, MaxTime;
114   Вызывает Curve->FloatCurve.GetTimeRange(MinTime, MaxTime)
116   Объявляет — float MinValue, MaxValue;
117   Вызывает Curve->FloatCurve.GetValueRange( MinValue, MaxValue)
118   Вызывает DrawCurve(Curve->FloatCurve, Canvas, FLinearColor::Gray, MinTime, MaxTime, MinValue, MaxValue)
```

<a id="sym-1134305"></a>

## UCurveFloatThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/CurveThumbnailRenderer.cpp, строка 122 · function

```
bool UCurveFloatThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 122–125

```
124 Возвращает Cast<UCurveFloat>(Object) != nullptr
```

<a id="sym-1134306"></a>

## UCurveVector3ThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/CurveThumbnailRenderer.cpp, строка 127 · function

```
void UCurveVector3ThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 127–160

```
129 Если (UCurveVector* VectorCurve = Cast<UCurveVector>(Object))
131   Объявляет — FVector2D TextureSize = Canvas->GetRenderTarget()->GetSizeXY();
132   Если (!bAdditionalViewFamily)
134     Вызывает Canvas->Clear(FLinearColor::Black)
137   Объявляет — static FLinearColor Colors[3] = {FLinearColor::Red, FLinearColor::Green, FLinearColor(0.2f, 0.2f, 1)};
139   Объявляет — float MinTime, MaxTime;
140   Вызывает VectorCurve->GetTimeRange(MinTime, MaxTime)
142   Объявляет — float MinValue, MaxValue;
143   Вызывает VectorCurve->GetValueRange( MinValue, MaxValue)
145   Цикл — for (int i = 0; i < 3; i++)
147     Объявляет — FRichCurve& SubCurve = VectorCurve->FloatCurves[i];
148     Если (SubCurve.GetNumKeys() == 0)
151       Объявляет — FCanvasLineItem Line(FVector2D(0, TextureSize.Y / 2), FVector2D(TextureSize.X, TextureSize.Y / 2));
152       Записывает в Line.LineThickness значение 1.5
153       Вызывает Line.SetColor(Colors[i])
154       Вызывает Line.Draw(Canvas)
155       Переходит к следующей итерации — continue;
157     Вызывает DrawCurve(SubCurve, Canvas, Colors[i], MinTime, MaxTime, MinValue, MaxValue)
```

<a id="sym-1134307"></a>

## UCurveVector3ThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Private/ThumbnailRendering/CurveThumbnailRenderer.cpp, строка 162 · function

```
void UCurveVector3ThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 162–174

```
164 Если (UCurveVector* Curve = Cast<UCurveVector>(Object))
166   Записывает в OutWidth значение 255
167   Записывает в OutHeight значение 255
169 Иначе
171   Записывает в OutWidth значение 0
172   Записывает в OutHeight значение 0
```

<a id="sym-1134308"></a>

## UCurveVector3ThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/CurveThumbnailRenderer.cpp, строка 176 · function

```
bool UCurveVector3ThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 176–179

```
178 Возвращает Cast<UCurveVector>(Object) != nullptr
```

<a id="sym-1134309"></a>

## UCurveLinearColorThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Private/ThumbnailRendering/CurveThumbnailRenderer.cpp, строка 181 · function

```
void UCurveLinearColorThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 181–193

```
183 Если (UCurveLinearColor* GradientCurve = Cast<UCurveLinearColor>(Object))
185   Записывает в OutWidth значение 255
186   Записывает в OutHeight значение 255
188 Иначе
190   Записывает в OutWidth значение 0
191   Записывает в OutHeight значение 0
```

<a id="sym-1134310"></a>

## UCurveLinearColorThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/CurveThumbnailRenderer.cpp, строка 195 · function

```
void UCurveLinearColorThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * Viewport,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 195–202

```
197 Если (UCurveLinearColor* GradientCurve = Cast<UCurveLinearColor>(Object))
199   Объявляет — FVector2D TextureSize = Canvas->GetRenderTarget()->GetSizeXY();
200   Вызывает GradientCurve->DrawThumbnail(Canvas, FVector2D(0.f, 0.f), TextureSize)
```

<a id="sym-1134311"></a>

## UCurveLinearColorThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/CurveThumbnailRenderer.cpp, строка 204 · function

```
bool UCurveLinearColorThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 204–207

```
206 Возвращает Cast<UCurveLinearColor>(Object) != nullptr
```

<a id="sym-1134312"></a>

## UDefaultSizedThumbnailRenderer::UDefaultSizedThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/DefaultSizedThumbnailRenderer.cpp, строка 11 · function

```
UDefaultSizedThumbnailRenderer::UDefaultSizedThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1134313"></a>

## UDefaultSizedThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Private/ThumbnailRendering/DefaultSizedThumbnailRenderer.cpp, строка 16 · function

```
void UDefaultSizedThumbnailRenderer::GetThumbnailSize(UObject *,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 16–20

```
18 Записывает в OutWidth значение FMath::TruncToInt(DefaultSizeX * Zoom)
19 Записывает в OutHeight значение FMath::TruncToInt(DefaultSizeY * Zoom)
```

<a id="sym-1134314"></a>

## UFontThumbnailRenderer::UFontThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/FontThumbnailRenderer.cpp, строка 16 · function

```
UFontThumbnailRenderer::UFontThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-1134315"></a>

## UFontThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Private/ThumbnailRendering/FontThumbnailRenderer.cpp, строка 21 · function

```
void UFontThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 21–54

```
23 Объявляет — UFont* const Font = Cast<UFont>(Object);
25 Если (Font)
27   Выбор ветви — switch(Font->FontCacheType)
29     Ветка EFontCacheType::Offline
30       Если (Font->Textures.Num() > 0 && Font->Textures[0])
33         Объявляет — UTexture2D* const Tex = Font->Textures[0];
34         Записывает в OutWidth значение FMath::TruncToInt(Zoom * (float)Tex->GetSurfaceWidth())
35         Записывает в OutHeight значение FMath::TruncToInt(Zoom * (float)Tex->GetSurfaceHeight())
36         Завершает вызов без значения
38       Выходит из ближайшего цикла или switch — break;
40     Ветка EFontCacheType::Runtime
41       Если (const FCompositeFont* CompositeFont = Font->GetCompositeFont(); CompositeFont && CompositeFont->DefaultTypeface.Fonts.Num() > 0)
44         Записывает в OutWidth значение OutHeight = static_cast<uint32>(Zoom * 256.0f)
46       Выходит из ближайшего цикла или switch — break;
48     Ветка default
49       Выходит из ближайшего цикла или switch — break;
50   Операция — ;
53 Записывает в OutWidth значение OutHeight = 0
```

<a id="sym-1134316"></a>

## UFontThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/FontThumbnailRenderer.cpp, строка 56 · function

```
void UFontThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 56–110

```
58 Объявляет — UFont* const Font = Cast<UFont>(Object);
60 Если (Font)
62   Выбор ветви — switch(Font->FontCacheType)
64     Ветка EFontCacheType::Offline
65       Если (Font->Textures.Num() > 0 && Font->Textures[0] && Font->Textures[0]->GetResource())
67         Объявляет — FCanvasTileItem TileItem(FVector2D(X, Y), Font->Textures[0]->GetResource(), FLinearColor::White);
68         Записывает в TileItem.BlendMode значение (Font->ImportOptions.bUseDistanceFieldAlpha) ? SE_BLEND_TranslucentDistanceField : SE_BLEND_Translucent
69         Вызывает Canvas->DrawItem(TileItem)
71       Выходит из ближайшего цикла или switch — break;
73     Ветка EFontCacheType::Runtime
74       Если (const FCompositeFont* CompositeFont = Font->GetCompositeFont(); CompositeFont && CompositeFont->DefaultTypeface.Fonts.Num() > 0)
77         Объявляет — static const int32 FontSize = 28;
78         Объявляет — static const float FontScale = 1.0f;
80         Объявляет — const FString FontName = Object->GetName();
81         Объявляет — const TextBiDi::ETextDirection FontNameBaseTextDirection = TextBiDi::ComputeBaseDirection(FontName);
83         Объявляет — TSharedRef<FSlateFontCache> FontCache = FSlateApplication::Get().GetRenderer()->GetFontCache();
86         Объявляет — FVector2D CurPos(X, Y);
87         Перебор — for(const FTypefaceEntry& TypefaceEntry : CompositeFont->DefaultTypeface.Fonts)
89           Объявляет — FSlateFontInfo FontInfo(Font, FontSize, TypefaceEntry.Name);
90           Объявляет — FShapedGlyphSequenceRef FontNameShapedText = FontCache->ShapeBidirectionalText(FontName, FontInfo, FontScale, FontNameBaseTextDirection, ETextShapingMethod::Auto);
92           Объявляет — FVector2D TextDrawPos = CurPos;
93           Если (FontNameBaseTextDirection == TextBiDi::ETextDirection::RightToLeft)
95             Записывает в TextDrawPos.X значение Width - CurPos.X - FontNameShapedText->GetMeasuredWidth()
98           Объявляет — FCanvasShapedTextItem TextItem(TextDrawPos, FontNameShapedText, FLinearColor::White);
99           Вызывает Canvas->DrawItem(TextItem)
101           Обновляет CurPos.Y операцией += с FontNameShapedText->GetMaxTextHeight()
104       Выходит из ближайшего цикла или switch — break;
106     Ветка default
107       Выходит из ближайшего цикла или switch — break;
108   Операция — ;
```

<a id="sym-1134317"></a>

## ULevelThumbnailRenderer::ULevelThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/LevelThumbnailRenderer.cpp, строка 14 · function

```
ULevelThumbnailRenderer::ULevelThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-1134318"></a>

## ULevelThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/LevelThumbnailRenderer.cpp, строка 19 · function

```
void ULevelThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 19–35

```
21 Объявляет — ULevel* Level = Cast<ULevel>(Object);
22 Если (Level != nullptr)
24   Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( RenderTarget, Level->OwningWorld->Scene, FEngineShowFlags(ESFIM_Game) ) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
28   Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
29   Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
30   Вызывает ViewFamily.EngineShowFlags.SetDistanceCulledPrimitives(true)
31   Вызывает ViewFamily.EngineShowFlags.SetPostProcessing(false)
33   Вызывает RenderViewFamily(Canvas, &ViewFamily, CreateView(Level, &ViewFamily, X, Y, Width, Height))
```

<a id="sym-1134319"></a>

## ULevelThumbnailRenderer::CreateView

Source/Editor/UnrealEd/Private/ThumbnailRendering/LevelThumbnailRenderer.cpp, строка 37 · function

```
FSceneView * ULevelThumbnailRenderer::CreateView(ULevel * Level,FSceneViewFamily * ViewFamily,int32 X,int32 Y,uint32 SizeX,uint32 SizeY) const
```

AST · строки 37–87

```
39 Вызывает check(ViewFamily)
41 Объявляет — FIntRect ViewRect( FMath::Max<int32>(X,0), FMath::Max<int32>(Y,0), FMath::Max<int32>(X+SizeX,0), FMath::Max<int32>(Y+SizeY,0));
47 Объявляет — FBox LevelBox(ForceInit);
49 Если (Level->LevelBoundsActor.IsValid())
51   Записывает в LevelBox значение Level->LevelBoundsActor.Get()->GetComponentsBoundingBox()
53 Иначе
55   Записывает в LevelBox значение ALevelBounds::CalculateLevelBounds(Level)
58 Если (ViewRect.Area() <= 0)
60   Возвращает nullptr
64 Объявляет — FSceneViewInitOptions ViewInitOptions;
66 Вызывает ViewInitOptions.SetViewRectangle(ViewRect)
67 Записывает в ViewInitOptions.ViewFamily значение ViewFamily
69 Объявляет — const FVector ViewPoint = LevelBox.GetCenter();
70 Записывает в ViewInitOptions.ViewOrigin значение FVector(ViewPoint.X, ViewPoint.Y, 0)
71 Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix( FPlane(1, 0, 0, 0), FPlane(0, -1, 0, 0), FPlane(0, 0, -1, 0), FPlane(0, 0, 0, 1))
77 Объявляет — const FMatrix::FReal ZOffset = UE_OLD_WORLD_MAX;
78 Записывает в ViewInitOptions.ProjectionMatrix значение FReversedZOrthoMatrix( LevelBox.GetSize().X/2.f, LevelBox.GetSize().Y/2.f, 0.5f / ZOffset, ZOffset )
84 Объявляет — FSceneView* NewView = new FSceneView(ViewInitOptions);
85 Вызывает ViewFamily->Views.Add(NewView)
86 Возвращает NewView
```

<a id="sym-1134320"></a>

## UMaterialFunctionThumbnailRenderer::UMaterialFunctionThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/MaterialFunctionThumbnailRenderer.cpp, строка 22 · function

```
UMaterialFunctionThumbnailRenderer::UMaterialFunctionThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–29

```
23 Инициализирует — : Super(ObjectInitializer) , ThumbnailScene(nullptr) , WidgetRenderer(nullptr) , UIMaterialBrush(nullptr)
28 Записывает в ThumbnailScene значение nullptr
```

<a id="sym-1134321"></a>

## UMaterialFunctionThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/MaterialFunctionThumbnailRenderer.cpp, строка 31 · function

```
void UMaterialFunctionThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 31–126

```
33 Объявляет — UMaterialFunctionInterface* MatFunc = Cast<UMaterialFunctionInterface>(Object);
34 Объявляет — UMaterialFunctionInstance* MatFuncInst = Cast<UMaterialFunctionInstance>(Object);
35 Объявляет — const bool bIsFunctionInstancePreview = MatFuncInst && MatFuncInst->GetBaseFunction();
37 Если (MatFunc || bIsFunctionInstancePreview)
39   Объявляет — UMaterialInterface* PreviewMaterial = bIsFunctionInstancePreview ? MatFuncInst->GetPreviewMaterial() : MatFunc->GetPreviewMaterial();
40   Объявляет — UMaterial* Mat = PreviewMaterial ? PreviewMaterial->GetMaterial() : nullptr;
42   Если (Mat != nullptr && Mat->IsUIMaterial())
44     Если (WidgetRenderer == nullptr)
46       Объявляет — const bool bUseGammaCorrection = true;
47       Записывает в WidgetRenderer значение new FWidgetRenderer(bUseGammaCorrection)
48       Вызывает check(WidgetRenderer)
51     Если (UIMaterialBrush == nullptr)
53       Записывает в UIMaterialBrush значение new FSlateMaterialBrush(FVector2D(SlateBrushDefs::DefaultImageSize, SlateBrushDefs::DefaultImageSize))
54       Вызывает check(UIMaterialBrush)
57     Вызывает UIMaterialBrush->SetMaterial(PreviewMaterial)
59     Объявляет — UTexture2D* CheckerboardTexture = UThumbnailManager::Get().CheckerboardTexture;
61     Объявляет — FSlateBrush CheckerboardBrush;
62     Вызывает CheckerboardBrush.SetResourceObject(CheckerboardTexture)
63     Записывает в CheckerboardBrush.ImageSize значение FVector2D(CheckerboardTexture->GetSizeX(), CheckerboardTexture->GetSizeY())
64     Записывает в CheckerboardBrush.Tiling значение ESlateBrushTileType::Both
66     Объявляет — TSharedRef<SWidget> Thumbnail = SNew(SOverlay) // Checkerboard + SOverlay::Slot() [ SNew(SImage) .Image(&CheckerboardBrush) ] + SOverlay::Slot() [ SNew(SImage) .Image(UIMaterialBrush) ];
82     Объявляет — const FVector2D DrawSize((float)Width, (float)Height);
83     Объявляет — const float DeltaTime = 0.f;
84     Вызывает WidgetRenderer->DrawWidget(RenderTarget, Thumbnail, DrawSize, DeltaTime)
86     Вызывает UIMaterialBrush->SetMaterial(nullptr)
88   Иначе
90     Если (ThumbnailScene == nullptr || ensure(ThumbnailScene->GetWorld() != nullptr) == false)
92       Если (ThumbnailScene)
94         Вызывает FlushRenderingCommands()
95         Операция — delete ThumbnailScene
98       Записывает в ThumbnailScene значение new FMaterialThumbnailScene()
101     Объявляет — EMaterialFunctionUsage FunctionUsage = bIsFunctionInstancePreview ? MatFuncInst->GetMaterialFunctionUsage() : MatFunc->GetMaterialFunctionUsage();
102     Объявляет — UThumbnailInfo* ThumbnailInfo = bIsFunctionInstancePreview ? MatFuncInst->ThumbnailInfo : MatFunc->ThumbnailInfo;
104     Если (PreviewMaterial)
106       Записывает в PreviewMaterial->ThumbnailInfo значение ThumbnailInfo
107       Если (FunctionUsage == EMaterialFunctionUsage::MaterialLayerBlend)
109         Вызывает PreviewMaterial->SetShouldForcePlanePreview(true)
111       Вызывает ThumbnailScene->SetMaterialInterface(PreviewMaterial)
113       Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game) ) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
117       Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
118       Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
120       Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
122       Вызывает ThumbnailScene->SetMaterialInterface(nullptr)
```

<a id="sym-1134322"></a>

## UMaterialFunctionThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/MaterialFunctionThumbnailRenderer.cpp, строка 128 · function

```
bool UMaterialFunctionThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 128–131

```
130 Возвращает GetDefault<UContentBrowserSettings>()->bEnableRealtimeMaterialInstanceThumbnails
```

<a id="sym-1134323"></a>

## UMaterialFunctionThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Private/ThumbnailRendering/MaterialFunctionThumbnailRenderer.cpp, строка 133 · function

```
void UMaterialFunctionThumbnailRenderer::BeginDestroy()
```

AST · строки 133–154

```
135 Если (ThumbnailScene != nullptr)
137   Операция — delete ThumbnailScene
138   Записывает в ThumbnailScene значение nullptr
141 Если (WidgetRenderer != nullptr)
143   Вызывает BeginCleanup(WidgetRenderer)
144   Записывает в WidgetRenderer значение nullptr
147 Если (UIMaterialBrush != nullptr)
149   Операция — delete UIMaterialBrush
150   Записывает в UIMaterialBrush значение nullptr
153 Вызывает Super::BeginDestroy()
```

<a id="sym-1134324"></a>

## UMaterialInstanceThumbnailRenderer::UMaterialInstanceThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/MaterialInstanceThumbnailRenderer.cpp, строка 19 · function

```
UMaterialInstanceThumbnailRenderer::UMaterialInstanceThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–25

```
20 Инициализирует — : Super(ObjectInitializer) , ThumbnailScene(nullptr) , WidgetRenderer(nullptr) , UIMaterialBrush(nullptr)
24 Пустое тело функции.
```

<a id="sym-1134325"></a>

## UMaterialInstanceThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/MaterialInstanceThumbnailRenderer.cpp, строка 27 · function

```
void UMaterialInstanceThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 27–124

```
29 Объявляет — UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(Object);
30 Если (MaterialInterface != nullptr)
32   Объявляет — UMaterial* BaseMaterial = MaterialInterface->GetMaterial();
33   Если (BaseMaterial != nullptr && BaseMaterial->IsUIMaterial())
35     Если (WidgetRenderer == nullptr)
37       Объявляет — const bool bUseGammaCorrection = true;
38       Записывает в WidgetRenderer значение new FWidgetRenderer(bUseGammaCorrection)
39       Вызывает check(WidgetRenderer)
42     Если (UIMaterialBrush == nullptr)
44       Записывает в UIMaterialBrush значение new FSlateMaterialBrush(FVector2D(SlateBrushDefs::DefaultImageSize, SlateBrushDefs::DefaultImageSize))
45       Вызывает check(UIMaterialBrush)
48     Вызывает UIMaterialBrush->SetMaterial(MaterialInterface)
50     Объявляет — UTexture2D* CheckerboardTexture = UThumbnailManager::Get().CheckerboardTexture;
52     Объявляет — FSlateBrush CheckerboardBrush;
53     Вызывает CheckerboardBrush.SetResourceObject(CheckerboardTexture)
54     Записывает в CheckerboardBrush.ImageSize значение FVector2D(CheckerboardTexture->GetSizeX(), CheckerboardTexture->GetSizeY())
55     Записывает в CheckerboardBrush.Tiling значение ESlateBrushTileType::Both
57     Объявляет — TSharedRef<SWidget> Thumbnail = SNew(SOverlay) // Checkerboard + SOverlay::Slot() [ SNew(SImage) .Image(&CheckerboardBrush) ] + SOverlay::Slot() [ SNew(SImage) .Image(UIMaterialBrush) ];
73     Объявляет — const FVector2D DrawSize((float)Width, (float)Height);
74     Объявляет — const float DeltaTime = 0.f;
75     Вызывает WidgetRenderer->DrawWidget(RenderTarget, Thumbnail, DrawSize, DeltaTime)
77     Вызывает UIMaterialBrush->SetMaterial(nullptr)
79   Иначе
81     Если ( ThumbnailScene == nullptr || ensure(ThumbnailScene->GetWorld() != nullptr) == false )
83       Если (ThumbnailScene)
85         Вызывает FlushRenderingCommands()
86         Операция — delete ThumbnailScene
88       Записывает в ThumbnailScene значение new FMaterialThumbnailScene()
93     Если (!MaterialInterface->GetUsageByFlag(MATUSAGE_StaticMesh))
95       Если (!OverrideMaterialInstance || OverrideMaterialInstance->Parent != MaterialInterface)
97         Записывает в OverrideMaterialInstance значение NewObject<UMaterialInstanceConstant>()
98         Вызывает OverrideMaterialInstance->SetParentEditorOnly(MaterialInterface)
99         Записывает в OverrideMaterialInstance->BasePropertyOverrides.bOverride_UsageFlags значение (1 << MATUSAGE_StaticMesh)
100         Записывает в OverrideMaterialInstance->BasePropertyOverrides.UsageFlags значение (1 << MATUSAGE_StaticMesh)
101         Вызывает OverrideMaterialInstance->UpdateStaticPermutation()
103       Вызывает ThumbnailScene->SetMaterialInterface(OverrideMaterialInstance)
105     Иначе
107       Вызывает ThumbnailScene->SetMaterialInterface(MaterialInterface)
110     Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game) ) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
114     Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
115     Вызывает ViewFamily.EngineShowFlags.SetSeparateTranslucency(ThumbnailScene->ShouldSetSeparateTranslucency(MaterialInterface))
116     Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
117     Записывает в ViewFamily.EngineShowFlags.AntiAliasing значение 0
119     Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
121     Вызывает ThumbnailScene->SetMaterialInterface(nullptr)
```

<a id="sym-1134326"></a>

## UMaterialInstanceThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/MaterialInstanceThumbnailRenderer.cpp, строка 126 · function

```
bool UMaterialInstanceThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 126–136

```
128 Если (UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(Object))
130   Если (MaterialInterface->IsCompiling())
132     Возвращает false
135 Возвращает true
```

<a id="sym-1134327"></a>

## UMaterialInstanceThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Private/ThumbnailRendering/MaterialInstanceThumbnailRenderer.cpp, строка 138 · function

```
void UMaterialInstanceThumbnailRenderer::BeginDestroy()
```

AST · строки 138–159

```
140 Если (ThumbnailScene != nullptr)
142   Операция — delete ThumbnailScene
143   Записывает в ThumbnailScene значение nullptr
146 Если (WidgetRenderer != nullptr)
148   Вызывает BeginCleanup(WidgetRenderer)
149   Записывает в WidgetRenderer значение nullptr
152 Если (UIMaterialBrush != nullptr)
154   Операция — delete UIMaterialBrush
155   Записывает в UIMaterialBrush значение nullptr
158 Вызывает Super::BeginDestroy()
```

<a id="sym-1134328"></a>

## UNeuralProfileRenderer::UNeuralProfileRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/NeuralProfileRenderer.cpp, строка 12 · function

```
UNeuralProfileRenderer::UNeuralProfileRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1134329"></a>

## UNeuralProfileRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Private/ThumbnailRendering/NeuralProfileRenderer.cpp, строка 17 · function

```
void UNeuralProfileRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 17–21

```
19 Записывает в OutWidth значение 128
20 Записывает в OutHeight значение 128
```

<a id="sym-1134330"></a>

## UNeuralProfileRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/NeuralProfileRenderer.cpp, строка 23 · function

```
void UNeuralProfileRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 23–46

```
25 Объявляет — UNeuralProfile* LocalNeuralProfile = Cast<UNeuralProfile>(Object);
26 Если (LocalNeuralProfile)
28   Объявляет — const bool bHasProfile = LocalNeuralProfile->Settings.NNEModelData != nullptr;
29   Объявляет — FLinearColor Col;
31   Записывает в Col значение bHasProfile? FLinearColor(0.0f,1.0f,0.0f):FLinearColor(0.0f,0.0f,0.0f)
31   Записывает в Col.A значение 1
32   Вызывает Canvas->DrawTile(0, 0, Width, Height / 2, 0, 0, 1, 1, Col)
33   Записывает в Col значение FLinearColor(0.0f, 0.0f, 0.0f)
33   Записывает в Col.A значение 1
34   Вызывает Canvas->DrawTile(0, Height / 2, Width, Height / 2, 0, 0, 1, 1, Col)
36   Объявляет — FText ChannelText = FText::AsNumber(LocalNeuralProfile->Settings.InputDimension.Y);
40   Объявляет — FCanvasTextItem TextItem(FVector2D(5.0f, 5.0f), ChannelText, GEngine->GetLargeFont(), FLinearColor::White);
41   Вызывает TextItem.EnableShadow(FLinearColor::Black)
42   Записывает в TextItem.Scale значение FVector2D(Width / 128.0f, Height / 128.0f)
43   Вызывает TextItem.Draw(Canvas)
```

<a id="sym-1134331"></a>

## UParticleSystemThumbnailRenderer::UParticleSystemThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/ParticleSystemThumbnailRenderer.cpp, строка 22 · function

```
UParticleSystemThumbnailRenderer::UParticleSystemThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–41

```
23 Инициализирует — : Super(ObjectInitializer)
26 Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UTexture2D> PSysThumbnail_NoImage; ConstructorHelpers::FObjectFinder<UTexture2D> PSysThumbnail_OOD; FConstructorStatics() : PSysThumbnail_NoImage(TEXT("/Engine/EditorMaterials/ParticleSystems/PSysThumbnail_NoImage")) , PSysThumbnail_OOD(TEXT("/Engine/EditorMaterials/ParticleSystems/PSysThumbnail_OOD")) { } }
36 Объявляет — static FConstructorStatics ConstructorStatics;
38 Записывает в NoImage значение ConstructorStatics.PSysThumbnail_NoImage.Object
39 Записывает в OutOfDate значение ConstructorStatics.PSysThumbnail_OOD.Object
40 Записывает в ThumbnailScene значение nullptr
```

<a id="sym-1134332"></a>

## UParticleSystemThumbnailRenderer::UParticleSystemThumbnailRenderer::FConstructorStatics::FConstructorStatics

Source/Editor/UnrealEd/Private/ThumbnailRendering/ParticleSystemThumbnailRenderer.cpp, строка 30 · function

```
UParticleSystemThumbnailRenderer::UParticleSystemThumbnailRenderer::FConstructorStatics::FConstructorStatics()
```

AST · строки 30–34

```
31 Инициализирует — : PSysThumbnail_NoImage(TEXT("/Engine/EditorMaterials/ParticleSystems/PSysThumbnail_NoImage")) , PSysThumbnail_OOD(TEXT("/Engine/EditorMaterials/ParticleSystems/PSysThumbnail_OOD"))
33 Пустое тело функции.
```

<a id="sym-1134333"></a>

## UParticleSystemThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Private/ThumbnailRendering/ParticleSystemThumbnailRenderer.cpp, строка 43 · function

```
void UParticleSystemThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 43–66

```
46 Объявляет — UParticleSystem* PSys = Cast<UParticleSystem>(Object);
47 Если (PSys != nullptr)
49   Если ((PSys->bUseRealtimeThumbnail) || (PSys->ThumbnailImage) || (NoImage))
53     Записывает в OutWidth значение FMath::TruncToInt(1024 * Zoom)
54     Записывает в OutHeight значение FMath::TruncToInt(1024 * Zoom)
56   Иначе
59     Записывает в OutWidth значение OutHeight = 0
62 Иначе
64   Записывает в OutWidth значение OutHeight = 0
```

<a id="sym-1134334"></a>

## UParticleSystemThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/ParticleSystemThumbnailRenderer.cpp, строка 68 · function

```
void UParticleSystemThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 68–111

```
70 Если (GUnrealEd->GetThumbnailManager())
72   Объявляет — UParticleSystem* ParticleSystem = Cast<UParticleSystem>(Object);
73   Если (ParticleSystem != nullptr)
75     Если ( ParticleSystem->bUseRealtimeThumbnail )
77       Если ( ThumbnailScene == nullptr )
79         Записывает в ThumbnailScene значение new FParticleSystemThumbnailScene()
82       Вызывает ThumbnailScene->SetParticleSystem(ParticleSystem)
83       Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game)) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
87       Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
88       Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
90       Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
91       Вызывает ThumbnailScene->SetParticleSystem(nullptr)
93     Иначе
93       Если (ParticleSystem->ThumbnailImage)
95         Вызывает Canvas->DrawTile(X,Y,Width,Height,0.f,0.f,1.f,1.f,FLinearColor::White, ParticleSystem->ThumbnailImage->GetResource(),false)
97         Если (ParticleSystem->ThumbnailImageOutOfDate == true)
99           Вызывает Canvas->DrawTile(X,Y,Width/2,Height/2,0.f,0.f,1.f,1.f,FLinearColor::White, OutOfDate->GetResource(),true)
103       Иначе
103         Если (NoImage)
106           Вызывает Canvas->DrawTile(X,Y,Width,Height,0.f,0.f,1.f,1.f,FLinearColor::White, NoImage->GetResource(),false)
```

<a id="sym-1134335"></a>

## UParticleSystemThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Private/ThumbnailRendering/ParticleSystemThumbnailRenderer.cpp, строка 113 · function

```
void UParticleSystemThumbnailRenderer::BeginDestroy()
```

AST · строки 113–122

```
115 Если ( ThumbnailScene != nullptr )
117   Операция — delete ThumbnailScene
118   Записывает в ThumbnailScene значение nullptr
121 Вызывает Super::BeginDestroy()
```

<a id="sym-1134336"></a>

## UPhysicalMaterialMaskThumbnailRenderer::UPhysicalMaterialMaskThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/PhysicalMaterialMaskThumbnailRenderer.cpp, строка 12 · function

```
UPhysicalMaterialMaskThumbnailRenderer::UPhysicalMaterialMaskThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1134337"></a>

## UPhysicalMaterialMaskThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Private/ThumbnailRendering/PhysicalMaterialMaskThumbnailRenderer.cpp, строка 17 · function

```
void UPhysicalMaterialMaskThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 17–24

```
19 Объявляет — UPhysicalMaterialMask* PhysMatMask = Cast<UPhysicalMaterialMask>(Object);
20 Если (PhysMatMask->MaskTexture != nullptr)
22   Вызывает Super::GetThumbnailSize(PhysMatMask->MaskTexture, Zoom, OutWidth, OutHeight)
```

<a id="sym-1134338"></a>

## UPhysicalMaterialMaskThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/PhysicalMaterialMaskThumbnailRenderer.cpp, строка 26 · function

```
void UPhysicalMaterialMaskThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 26–33

```
28 Объявляет — UPhysicalMaterialMask* PhysMatMask = Cast<UPhysicalMaterialMask>(Object);
29 Если (PhysMatMask->MaskTexture != nullptr)
31   Вызывает Super::Draw(PhysMatMask->MaskTexture, X, Y, Width, Height, RenderTarget, Canvas, bAdditionalViewFamily)
```

<a id="sym-1134339"></a>

## UPhysicsAssetThumbnailRenderer::UPhysicsAssetThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/PhysicsAssetThumbnailRenderer.cpp, строка 13 · function

```
UPhysicsAssetThumbnailRenderer::UPhysicsAssetThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в ThumbnailScene значение nullptr
```

<a id="sym-1134340"></a>

## UPhysicsAssetThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/PhysicsAssetThumbnailRenderer.cpp, строка 19 · function

```
bool UPhysicsAssetThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 19–37

```
21 Если (!Super::CanVisualizeAsset(Object))
23   Возвращает false
25 Объявляет — UPhysicsAsset* PhysicsAsset = Cast<UPhysicsAsset>(Object);
26 Если (!PhysicsAsset)
28   Возвращает false
30 Объявляет — USkeletalMesh* SkeletalMesh = PhysicsAsset->PreviewSkeletalMesh.LoadSynchronous();
31 Объявляет — const bool bValidRenderData = SkeletalMesh && SkeletalMesh->IsReadyToRenderInThumbnail();
32 Если (!bValidRenderData)
34   Возвращает false
36 Возвращает true
```

<a id="sym-1134341"></a>

## UPhysicsAssetThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/PhysicsAssetThumbnailRenderer.cpp, строка 39 · function

```
void UPhysicsAssetThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 39–67

```
41 Объявляет — UPhysicsAsset* PhysicsAsset = Cast<UPhysicsAsset>(Object);
42 Если (PhysicsAsset)
44   Объявляет — USkeletalMesh* SkeletalMesh = PhysicsAsset->PreviewSkeletalMesh.LoadSynchronous();
45   Объявляет — const bool bValidRenderData = SkeletalMesh && SkeletalMesh->IsReadyToRenderInThumbnail();
46   Если (!bValidRenderData)
48     Завершает вызов без значения
50   Если (!ThumbnailScene)
52     Записывает в ThumbnailScene значение new FPhysicsAssetThumbnailScene()
55   Вызывает ThumbnailScene->SetPhysicsAsset(PhysicsAsset)
56   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game)) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
60   Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
61   Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
62   Записывает в ViewFamily.EngineShowFlags.LOD значение 0
64   Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
65   Вызывает ThumbnailScene->SetPhysicsAsset(nullptr)
```

<a id="sym-1134342"></a>

## UPhysicsAssetThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Private/ThumbnailRendering/PhysicsAssetThumbnailRenderer.cpp, строка 69 · function

```
void UPhysicsAssetThumbnailRenderer::BeginDestroy()
```

AST · строки 69–78

```
71 Если ( ThumbnailScene != nullptr )
73   Операция — delete ThumbnailScene
74   Записывает в ThumbnailScene значение nullptr
77 Вызывает Super::BeginDestroy()
```

<a id="sym-1134343"></a>

## USceneThumbnailInfo::USceneThumbnailInfo

Source/Editor/UnrealEd/Private/ThumbnailRendering/SceneThumbnailInfo.cpp, строка 11 · function

```
USceneThumbnailInfo::USceneThumbnailInfo(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в OrbitPitch значение -11.25
15 Записывает в OrbitYaw значение -157.5
16 Записывает в OrbitZoom значение 0
```

<a id="sym-1134344"></a>

## USceneThumbnailInfo::ResetToDefault

Source/Editor/UnrealEd/Private/ThumbnailRendering/SceneThumbnailInfo.cpp, строка 19 · function

```
void USceneThumbnailInfo::ResetToDefault()
```

AST · строки 19–25

```
21 Объявляет — const USceneThumbnailInfo* Default = GetDefault<USceneThumbnailInfo>();
22 Записывает в OrbitPitch значение Default->OrbitPitch
23 Записывает в OrbitYaw значение Default->OrbitYaw
24 Записывает в OrbitZoom значение Default->OrbitZoom
```

<a id="sym-1134345"></a>

## USceneThumbnailInfo::DiffersFromDefault

Source/Editor/UnrealEd/Private/ThumbnailRendering/SceneThumbnailInfo.cpp, строка 27 · function

```
bool USceneThumbnailInfo::DiffersFromDefault() const
```

AST · строки 27–33

```
29 Объявляет — const USceneThumbnailInfo* Default = GetDefault<USceneThumbnailInfo>();
30 Возвращает OrbitPitch != Default->OrbitPitch || OrbitYaw != Default->OrbitYaw || OrbitZoom != Default->OrbitZoom
```

<a id="sym-1134346"></a>

## USceneThumbnailInfo::Serialize

Source/Editor/UnrealEd/Private/ThumbnailRendering/SceneThumbnailInfo.cpp, строка 35 · function

```
void USceneThumbnailInfo::Serialize(FArchive & Ar)
```

AST · строки 35–45

```
37 Вызывает Super::Serialize(Ar)
39 Вызывает Ar.UsingCustomVersion(FAnimPhysObjectVersion::GUID)
41 Если (Ar.CustomVer(FAnimPhysObjectVersion::GUID) < FAnimPhysObjectVersion::ThumbnailSceneInfoAndAssetImportDataAreTransactional)
43   Вызывает SetFlags(RF_Transactional)
```

<a id="sym-1134347"></a>

## USceneThumbnailInfoWithPrimitive::USceneThumbnailInfoWithPrimitive

Source/Editor/UnrealEd/Private/ThumbnailRendering/SceneThumbnailInfoWithPrimitive.cpp, строка 11 · function

```
USceneThumbnailInfoWithPrimitive::USceneThumbnailInfoWithPrimitive(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–19

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в PrimitiveType значение TPT_Sphere
15 Записывает в OrbitPitch значение -35
16 Записывает в OrbitYaw значение -180.f
17 Записывает в OrbitZoom значение 0.f
18 Записывает в bUserModifiedShape значение false
```

<a id="sym-1134348"></a>

## USceneThumbnailInfoWithPrimitive::Serialize

Source/Editor/UnrealEd/Private/ThumbnailRendering/SceneThumbnailInfoWithPrimitive.cpp, строка 21 · function

```
void USceneThumbnailInfoWithPrimitive::Serialize(FArchive & Ar)
```

AST · строки 21–26

```
23 Вызывает Super::Serialize(Ar)
25 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
```

<a id="sym-1134349"></a>

## USceneThumbnailInfoWithPrimitive::PostLoad

Source/Editor/UnrealEd/Private/ThumbnailRendering/SceneThumbnailInfoWithPrimitive.cpp, строка 28 · function

```
void USceneThumbnailInfoWithPrimitive::PostLoad()
```

AST · строки 28–36

```
30 Вызывает Super::PostLoad()
32 Если (GetLinkerCustomVersion(FEditorObjectVersion::GUID) < FEditorObjectVersion::MaterialThumbnailRenderingChanges)
34   Записывает в bUserModifiedShape значение PrimitiveType != TPT_Sphere
```

<a id="sym-1134350"></a>

## USceneThumbnailInfoWithPrimitive::ResetToDefault

Source/Editor/UnrealEd/Private/ThumbnailRendering/SceneThumbnailInfoWithPrimitive.cpp, строка 38 · function

```
void USceneThumbnailInfoWithPrimitive::ResetToDefault()
```

AST · строки 38–46

```
40 Объявляет — const USceneThumbnailInfoWithPrimitive* Default = GetDefault<USceneThumbnailInfoWithPrimitive>();
41 Записывает в PrimitiveType значение Default->PrimitiveType
42 Записывает в OrbitPitch значение Default->OrbitPitch
43 Записывает в OrbitYaw значение Default->OrbitYaw
44 Записывает в OrbitZoom значение Default->OrbitZoom
45 Записывает в bUserModifiedShape значение false
```

<a id="sym-1134351"></a>

## USceneThumbnailInfoWithPrimitive::DiffersFromDefault

Source/Editor/UnrealEd/Private/ThumbnailRendering/SceneThumbnailInfoWithPrimitive.cpp, строка 48 · function

```
bool USceneThumbnailInfoWithPrimitive::DiffersFromDefault() const
```

AST · строки 48–57

```
50 Объявляет — const USceneThumbnailInfoWithPrimitive* Default = GetDefault<USceneThumbnailInfoWithPrimitive>();
51 Возвращает PrimitiveType != Default->PrimitiveType || OrbitPitch != Default->OrbitPitch || OrbitYaw != Default->OrbitYaw || OrbitZoom != Default->OrbitZoom
```

<a id="sym-1134352"></a>

## USkeletalMeshThumbnailRenderer::USkeletalMeshThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/SkeletalMeshThumbnailRenderer.cpp, строка 13 · function

```
USkeletalMeshThumbnailRenderer::USkeletalMeshThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в PackageReloadedHandle значение FCoreUObjectDelegates::OnPackageReloaded.AddUObject(this, &USkeletalMeshThumbnailRenderer::HandlePackageReloaded)
```

<a id="sym-1134353"></a>

## USkeletalMeshThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/SkeletalMeshThumbnailRenderer.cpp, строка 19 · function

```
void USkeletalMeshThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 19–40

```
21 Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Object);
22 Объявляет — TSharedRef<FSkeletalMeshThumbnailScene> ThumbnailScene = ThumbnailSceneCache.EnsureThumbnailScene(Object);
24 Если (SkeletalMesh)
26   Вызывает ThumbnailScene->SetSkeletalMesh(SkeletalMesh)
28 Вызывает AddAdditionalPreviewSceneContent(Object, ThumbnailScene->GetWorld())
30 Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game) ) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
34 Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
35 Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
36 Записывает в ViewFamily.EngineShowFlags.LOD значение 0
38 Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
39 Вызывает ThumbnailScene->SetSkeletalMesh(nullptr)
```

<a id="sym-1134354"></a>

## USkeletalMeshThumbnailRenderer::GetThumbnailRenderFrequency

Source/Editor/UnrealEd/Private/ThumbnailRendering/SkeletalMeshThumbnailRenderer.cpp, строка 42 · function

```
EThumbnailRenderFrequency USkeletalMeshThumbnailRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

AST · строки 42–48

```
44 Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Object);
45 Возвращает SkeletalMesh && SkeletalMesh->GetResourceForRendering() ? EThumbnailRenderFrequency::Realtime : EThumbnailRenderFrequency::OnPropertyChange
```

<a id="sym-1134355"></a>

## USkeletalMeshThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/SkeletalMeshThumbnailRenderer.cpp, строка 50 · function

```
bool USkeletalMeshThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 50–59

```
52 Если (!Super::CanVisualizeAsset(Object))
54   Возвращает false
56 Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Object);
57 Объявляет — const bool bValidRenderData = SkeletalMesh && SkeletalMesh->IsReadyToRenderInThumbnail();
58 Возвращает bValidRenderData
```

<a id="sym-1134356"></a>

## USkeletalMeshThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Private/ThumbnailRendering/SkeletalMeshThumbnailRenderer.cpp, строка 61 · function

```
void USkeletalMeshThumbnailRenderer::BeginDestroy()
```

AST · строки 61–68

```
63 Вызывает FCoreUObjectDelegates::OnPackageReloaded.Remove(PackageReloadedHandle)
65 Вызывает ThumbnailSceneCache.Clear()
67 Вызывает Super::BeginDestroy()
```

<a id="sym-1134357"></a>

## USkeletalMeshThumbnailRenderer::HandlePackageReloaded

Source/Editor/UnrealEd/Private/ThumbnailRendering/SkeletalMeshThumbnailRenderer.cpp, строка 70 · function

```
void USkeletalMeshThumbnailRenderer::HandlePackageReloaded(EPackageReloadPhase Phase,FPackageReloadedEvent * Event)
```

AST · строки 70–86

```
72 Если (Phase != EPackageReloadPhase::PrePackageFixup || Event == nullptr)
74   Завершает вызов без значения
77 Перебор — for (const TPair<UObject*, UObject*>& Pair : Event->GetRepointedObjects())
81   Если (Pair.Value && Pair.Value->IsA<USkeletalMesh>())
83     Вызывает ThumbnailSceneCache.RemoveThumbnailScene(Pair.Value)
```

<a id="sym-1134358"></a>

## USkeletonThumbnailRenderer::USkeletonThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/SkeletonThumbnailRenderer.cpp, строка 16 · function

```
USkeletonThumbnailRenderer::USkeletonThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–20

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в PackageReloadedHandle значение FCoreUObjectDelegates::OnPackageReloaded.AddUObject(this, &USkeletonThumbnailRenderer::HandlePackageReloaded)
```

<a id="sym-1134359"></a>

## USkeletonThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/SkeletonThumbnailRenderer.cpp, строка 22 · function

```
bool USkeletonThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 22–38

```
26 Объявляет — const USkeleton* ConstSkeleton = Cast<USkeleton>(Object);
27 Объявляет — USkeletalMesh* SkeletalMesh = ConstSkeleton->GetPreviewMesh();
28 Если (!SkeletalMesh || !SkeletalMesh->IsCompiling())
30   Объявляет — USkeleton* Skeleton = Cast<USkeleton>(Object);
33   Объявляет — constexpr bool bFindIfNotSet = true;
34   Записывает в SkeletalMesh значение Skeleton->GetPreviewMesh(bFindIfNotSet)
37 Возвращает (SkeletalMesh && SkeletalMesh->IsReadyToRenderInThumbnail())
```

<a id="sym-1134360"></a>

## USkeletonThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/SkeletonThumbnailRenderer.cpp, строка 40 · function

```
void USkeletonThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 40–69

```
42 Объявляет — USkeleton* Skeleton = Cast<USkeleton>(Object);
43 Объявляет — TSharedRef<FSkeletalMeshThumbnailScene> ThumbnailScene = ThumbnailSceneCache.EnsureThumbnailScene(Object);
45 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
46 Объявляет — const TSharedPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(USkeleton::StaticClass()).Pin();
47 Вызывает ThumbnailScene->SetDrawDebugSkeleton(true, AssetTypeActions->GetTypeColor())
49 Если (Skeleton)
51   Объявляет — constexpr bool bFindIfNotSet = true;
52   Если (USkeletalMesh* SkeletalMesh = Skeleton->GetPreviewMesh(bFindIfNotSet))
54     Вызывает ThumbnailScene->SetSkeletalMesh(SkeletalMesh)
57 Вызывает AddAdditionalPreviewSceneContent(Object, ThumbnailScene->GetWorld())
59 Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game) ) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
63 Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
64 Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
65 Записывает в ViewFamily.EngineShowFlags.LOD значение 0
67 Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
68 Вызывает ThumbnailScene->SetSkeletalMesh(nullptr)
```

<a id="sym-1134361"></a>

## USkeletonThumbnailRenderer::GetThumbnailRenderFrequency

Source/Editor/UnrealEd/Private/ThumbnailRendering/SkeletonThumbnailRenderer.cpp, строка 71 · function

```
EThumbnailRenderFrequency USkeletonThumbnailRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

AST · строки 71–84

```
73 Объявляет — USkeleton* Skeleton = Cast<USkeleton>(Object);
74 Если (Skeleton)
76   Если (USkeletalMesh* SkeletalMesh = Skeleton->GetPreviewMesh())
78     Возвращает SkeletalMesh->GetResourceForRendering() != nullptr ? EThumbnailRenderFrequency::Realtime : EThumbnailRenderFrequency::OnPropertyChange
83 Возвращает EThumbnailRenderFrequency::OnPropertyChange
```

<a id="sym-1134362"></a>

## USkeletonThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Private/ThumbnailRendering/SkeletonThumbnailRenderer.cpp, строка 86 · function

```
void USkeletonThumbnailRenderer::BeginDestroy()
```

AST · строки 86–93

```
88 Вызывает FCoreUObjectDelegates::OnPackageReloaded.Remove(PackageReloadedHandle)
90 Вызывает ThumbnailSceneCache.Clear()
92 Вызывает Super::BeginDestroy()
```

<a id="sym-1134363"></a>

## USkeletonThumbnailRenderer::HandlePackageReloaded

Source/Editor/UnrealEd/Private/ThumbnailRendering/SkeletonThumbnailRenderer.cpp, строка 95 · function

```
void USkeletonThumbnailRenderer::HandlePackageReloaded(EPackageReloadPhase Phase,FPackageReloadedEvent * Event)
```

AST · строки 95–120

```
97 Если (Phase != EPackageReloadPhase::PrePackageFixup || Event == nullptr)
99   Завершает вызов без значения
102 Перебор — for (const TPair<UObject*, UObject*>& Pair : Event->GetRepointedObjects())
106   Если (Pair.Value)
108     Если (Pair.Value->IsA<USkeleton>())
110       Вызывает ThumbnailSceneCache.RemoveThumbnailScene(Pair.Value)
112     Иначе
112       Если (Pair.Value->IsA<USkeletalMesh>())
116         Вызывает ThumbnailSceneCache.Clear()
```

<a id="sym-1134364"></a>

## USlateBrushThumbnailRenderer::USlateBrushThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/SlateBrushThumbnailRenderer.cpp, строка 24 · function

```
USlateBrushThumbnailRenderer::USlateBrushThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–28

```
25 Инициализирует — : Super(ObjectInitializer) , bIsLastFrequencyRealTime(false)
27 Пустое тело функции.
```

<a id="sym-1134365"></a>

## USlateBrushThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/SlateBrushThumbnailRenderer.cpp, строка 30 · function

```
void USlateBrushThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 30–217

```
32 Объявляет — USlateBrushAsset* SlateBrushAsset = Cast<USlateBrushAsset>(Object);
33 Если (SlateBrushAsset)
35   Объявляет — FSlateBrush Brush = SlateBrushAsset->Brush;
36   Объявляет — UTexture2D* Texture = Cast<UTexture2D>( Brush.GetResourceObject() );
37   Объявляет — UMaterialInterface* Material = Cast<UMaterialInterface>(Brush.GetResourceObject());
39   Если (bIsLastFrequencyRealTime)
41     Записывает в bIsLastFrequencyRealTime значение false
44   Если (Texture)
46     Выбор ветви — switch(Brush.DrawAs)
48       Ветка ESlateBrushDrawType::Image
49       Ветка ESlateBrushDrawType::Border
50       Ветка ESlateBrushDrawType::NoDrawType
52         Вызывает CreateTextureThumbnailOnCanvas(X, Y, Width, Height, RenderTarget, Brush, Canvas, Texture)
54         Выходит из ближайшего цикла или switch — break;
55       Ветка ESlateBrushDrawType::Box
58         Объявляет — const int32 CheckerDensity = 8;
59         Объявляет — auto Checker = ToRawPtr(UThumbnailManager::Get().CheckerboardTexture);
60         Вызывает Canvas->DrawTile( 0.0f, 0.0f, Width, Height, // Dimensions 0.0f, 0.0f, CheckerDensity, CheckerDensity, // UVs FLinearColor::White, Checker->GetResource(), // Tint & Texture true)
66         Объявляет — float NaturalWidth = Texture->GetSurfaceWidth();
67         Объявляет — float NaturalHeight = Texture->GetSurfaceHeight();
69         Объявляет — float TopPx = FMath::Clamp<float>(NaturalHeight * Brush.Margin.Top, 0, Height);
70         Объявляет — float BottomPx = FMath::Clamp<float>(NaturalHeight * Brush.Margin.Bottom, 0, Height);
71         Объявляет — float VerticalCenterPx = FMath::Clamp<float>(Height - TopPx - BottomPx, 0, Height);
72         Объявляет — float LeftPx = FMath::Clamp<float>(NaturalWidth * Brush.Margin.Left, 0, Width);
73         Объявляет — float RightPx = FMath::Clamp<float>(NaturalWidth * Brush.Margin.Right, 0, Width);
74         Объявляет — float HorizontalCenterPx = FMath::Clamp<float>(Width - LeftPx - RightPx, 0, Width);
77         Объявляет — FVector2D TopLeftSize( LeftPx, TopPx );
79         Объявляет — FVector2D UV0( 0, 0 );
80         Объявляет — FVector2D UV1( Brush.Margin.Left, Brush.Margin.Top );
82         Объявляет — FCanvasTileItem CanvasTile( FVector2D( X, Y ), Texture->GetResource(), TopLeftSize, UV0, UV1, Brush.TintColor.GetSpecifiedColor() );
83         Записывает в CanvasTile.BlendMode значение SE_BLEND_Translucent
84         Вызывает CanvasTile.Draw( Canvas )
88         Объявляет — FVector2D BottomLeftSize( LeftPx, BottomPx );
90         Объявляет — FVector2D UV0( 0, 1 - Brush.Margin.Bottom );
91         Объявляет — FVector2D UV1( Brush.Margin.Left, 1 );
93         Объявляет — FCanvasTileItem CanvasTile( FVector2D( X, Y + Height - BottomPx ), Texture->GetResource(), BottomLeftSize, UV0, UV1, Brush.TintColor.GetSpecifiedColor() );
94         Записывает в CanvasTile.BlendMode значение SE_BLEND_Translucent
95         Вызывает CanvasTile.Draw( Canvas )
99         Объявляет — FVector2D TopRightSize( RightPx, TopPx );
101         Объявляет — FVector2D UV0( 1 - Brush.Margin.Right, 0 );
102         Объявляет — FVector2D UV1( 1, Brush.Margin.Top );
104         Объявляет — FCanvasTileItem CanvasTile( FVector2D( X + Width - RightPx, Y ), Texture->GetResource(), TopRightSize, UV0, UV1, Brush.TintColor.GetSpecifiedColor() );
105         Записывает в CanvasTile.BlendMode значение SE_BLEND_Translucent
106         Вызывает CanvasTile.Draw( Canvas )
110         Объявляет — FVector2D BottomRightSize( RightPx, BottomPx );
112         Объявляет — FVector2D UV0( 1 - Brush.Margin.Right, 1 - Brush.Margin.Bottom );
113         Объявляет — FVector2D UV1( 1, 1 );
115         Объявляет — FCanvasTileItem CanvasTile( FVector2D( X + Width - RightPx, Y + Height - BottomPx ), Texture->GetResource(), BottomRightSize, UV0, UV1, Brush.TintColor.GetSpecifiedColor() );
116         Записывает в CanvasTile.BlendMode значение SE_BLEND_Translucent
117         Вызывает CanvasTile.Draw( Canvas )
123         Объявляет — FVector2D CenterVerticalLeftSize( LeftPx, VerticalCenterPx );
125         Объявляет — FVector2D UV0( 0, Brush.Margin.Top );
126         Объявляет — FVector2D UV1( Brush.Margin.Left, 1 - Brush.Margin.Bottom );
128         Объявляет — FCanvasTileItem CanvasTile( FVector2D( X, Y + TopPx), Texture->GetResource(), CenterVerticalLeftSize, UV0, UV1, Brush.TintColor.GetSpecifiedColor() );
129         Записывает в CanvasTile.BlendMode значение SE_BLEND_Translucent
130         Вызывает CanvasTile.Draw( Canvas )
134         Объявляет — FVector2D CenterVerticalRightSize( RightPx, VerticalCenterPx );
136         Объявляет — FVector2D UV0( 1 - Brush.Margin.Right, Brush.Margin.Top );
137         Объявляет — FVector2D UV1( 1, 1 - Brush.Margin.Bottom );
139         Объявляет — FCanvasTileItem CanvasTile( FVector2D( X + Width - RightPx, Y + TopPx), Texture->GetResource(), CenterVerticalRightSize, UV0, UV1, Brush.TintColor.GetSpecifiedColor() );
140         Записывает в CanvasTile.BlendMode значение SE_BLEND_Translucent
141         Вызывает CanvasTile.Draw( Canvas )
147         Объявляет — FVector2D CenterHorizontalTopSize( HorizontalCenterPx, TopPx );
149         Объявляет — FVector2D UV0( Brush.Margin.Left, 0 );
150         Объявляет — FVector2D UV1( 1 - Brush.Margin.Right, Brush.Margin.Top );
152         Объявляет — FCanvasTileItem CanvasTile( FVector2D( X + LeftPx, Y), Texture->GetResource(), CenterHorizontalTopSize, UV0, UV1, Brush.TintColor.GetSpecifiedColor() );
153         Записывает в CanvasTile.BlendMode значение SE_BLEND_Translucent
154         Вызывает CanvasTile.Draw( Canvas )
158         Объявляет — FVector2D CenterHorizontalBottomSize( HorizontalCenterPx, BottomPx );
160         Объявляет — FVector2D UV0( Brush.Margin.Left, 1 - Brush.Margin.Bottom );
161         Объявляет — FVector2D UV1( 1 - Brush.Margin.Right, 1 );
163         Объявляет — FCanvasTileItem CanvasTile( FVector2D( X + LeftPx, Y + Height - BottomPx ), Texture->GetResource(), CenterHorizontalBottomSize, UV0, UV1, Brush.TintColor.GetSpecifiedColor() );
164         Записывает в CanvasTile.BlendMode значение SE_BLEND_Translucent
165         Вызывает CanvasTile.Draw( Canvas )
171         Объявляет — FVector2D CenterSize( HorizontalCenterPx, VerticalCenterPx );
173         Объявляет — FVector2D UV0( Brush.Margin.Left, Brush.Margin.Top );
174         Объявляет — FVector2D UV1( 1 - Brush.Margin.Right, 1 - Brush.Margin.Bottom );
176         Объявляет — FCanvasTileItem CanvasTile( FVector2D( X + LeftPx, Y + TopPx), Texture->GetResource(), CenterSize, UV0, UV1, Brush.TintColor.GetSpecifiedColor() );
177         Записывает в CanvasTile.BlendMode значение SE_BLEND_Translucent
178         Вызывает CanvasTile.Draw( Canvas )
181         Выходит из ближайшего цикла или switch — break;
182       Ветка ESlateBrushDrawType::RoundedBox
184         Вызывает CreateThumbnailAsImage(Width, Height, RenderTarget, Brush)
186         Выходит из ближайшего цикла или switch — break;
187       Ветка default
189         Вызывает check(false)
192   Иначе
192     Если (Material)
194       Объявляет — UMaterial* Mat = Material->GetMaterial();
195       Если (Mat && Mat->IsUIMaterial())
197         Выбор ветви — switch (Brush.DrawAs)
199           Ветка ESlateBrushDrawType::Image
200           Ветка ESlateBrushDrawType::Border
201           Ветка ESlateBrushDrawType::Box
202           Ветка ESlateBrushDrawType::NoDrawType
203           Ветка ESlateBrushDrawType::RoundedBox
205             Записывает в bIsLastFrequencyRealTime значение true
206             Вызывает CreateThumbnailAsImage(Width, Height, RenderTarget, Brush)
208             Выходит из ближайшего цикла или switch — break;
209           Ветка default
211             Вызывает check(false)
```

<a id="sym-1134366"></a>

## USlateBrushThumbnailRenderer::GetThumbnailRenderFrequency

Source/Editor/UnrealEd/Private/ThumbnailRendering/SlateBrushThumbnailRenderer.cpp, строка 219 · function

```
EThumbnailRenderFrequency USlateBrushThumbnailRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

AST · строки 219–238

```
221 Если (USlateBrushAsset* SlateBrushAsset = Cast<USlateBrushAsset>(Object))
223   Объявляет — FSlateBrush Brush = SlateBrushAsset->Brush;
224   Если (UMaterialInterface* Material = Cast<UMaterialInterface>(Brush.GetResourceObject()))
226     Объявляет — UMaterial* Mat = Material->GetMaterial();
227     Если (Mat && Mat->IsUIMaterial())
229       Возвращает EThumbnailRenderFrequency::Realtime
236 Возвращает bIsLastFrequencyRealTime ? EThumbnailRenderFrequency::Once : EThumbnailRenderFrequency::OnAssetSave
```

<a id="sym-1134367"></a>

## USlateBrushThumbnailRenderer::CreateThumbnailAsImage

Source/Editor/UnrealEd/Private/ThumbnailRendering/SlateBrushThumbnailRenderer.cpp, строка 239 · function

```
void USlateBrushThumbnailRenderer::CreateThumbnailAsImage(uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FSlateBrush & Brush)
```

AST · строки 239–293

```
241 Объявляет — const bool bUseGammaCorrection = true;
242 Объявляет — FWidgetRenderer* WidgetRenderer = new FWidgetRenderer(bUseGammaCorrection, true);
244 Объявляет — UTexture2D* CheckerboardTexture = UThumbnailManager::Get().CheckerboardTexture;
245 Объявляет — FSlateBrush CheckerboardBrush;
246 Вызывает CheckerboardBrush.SetResourceObject(CheckerboardTexture)
247 Записывает в CheckerboardBrush.ImageSize значение FVector2D(CheckerboardTexture->GetSizeX(), CheckerboardTexture->GetSizeY())
248 Записывает в CheckerboardBrush.Tiling значение ESlateBrushTileType::Both
250 Объявляет — const FVector2D DrawSize((float)Width, (float)Height);
251 Объявляет — const float DeltaTime = 0.f;
253 Если (Brush.GetResourceObject())
255   Объявляет — TSharedRef<SWidget> Thumbnail = SNew(SOverlay) // Checkerboard + SOverlay::Slot() [ SNew(SImage) .Image(&CheckerboardBrush) ] + SOverlay::Slot() [ SNew(SImage) .Image(&Brush) ];
271   Вызывает WidgetRenderer->DrawWidget(RenderTarget, Thumbnail, DrawSize, DeltaTime)
273 Иначе
275   Объявляет — TSharedRef<SWidget> Thumbnail = SNew(SOverlay) // Checkerboard + SOverlay::Slot() [ SNew(SImage) .Image(&CheckerboardBrush) ];
285   Вызывает WidgetRenderer->DrawWidget(RenderTarget, Thumbnail, DrawSize, DeltaTime)
288 Если (WidgetRenderer)
290   Вызывает BeginCleanup(WidgetRenderer)
291   Записывает в WidgetRenderer значение nullptr
```

<a id="sym-1134368"></a>

## USlateBrushThumbnailRenderer::CreateTextureThumbnailOnCanvas

Source/Editor/UnrealEd/Private/ThumbnailRendering/SlateBrushThumbnailRenderer.cpp, строка 295 · function

```
void USlateBrushThumbnailRenderer::CreateTextureThumbnailOnCanvas(int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FSlateBrush & Brush,FCanvas * Canvas,UTexture2D * Texture)
```

AST · строки 295–308

```
298 Объявляет — const int32 CheckerDensity = 8;
299 Объявляет — auto Checker = ToRawPtr(UThumbnailManager::Get().CheckerboardTexture);
300 Вызывает Canvas->DrawTile( 0.0f, 0.0f, Width, Height, // Dimensions 0.0f, 0.0f, CheckerDensity, CheckerDensity, // UVs FLinearColor::White, Checker->GetResource(), // Tint & Texture true)
305 Объявляет — FCanvasTileItem CanvasTile(FVector2D(X, Y), Texture->GetResource(), FVector2D(Width, Height), Brush.TintColor.GetSpecifiedColor());
306 Записывает в CanvasTile.BlendMode значение SE_BLEND_Translucent
307 Вызывает CanvasTile.Draw(Canvas)
```

<a id="sym-1134369"></a>

## USoundWaveThumbnailRenderer::USoundWaveThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/SoundWaveThumbnailRenderer.cpp, строка 11 · function

```
USoundWaveThumbnailRenderer::USoundWaveThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1134370"></a>

## USoundWaveThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/SoundWaveThumbnailRenderer.cpp, строка 16 · function

```
bool USoundWaveThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 16–25

```
18 Объявляет — USoundWave* SoundWave = Cast<USoundWave>(Object);
19 Если (!SoundWave)
21   Возвращает false
24 Возвращает SoundWave->CanVisualizeAsset()
```

<a id="sym-1134371"></a>

## USoundWaveThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/SoundWaveThumbnailRenderer.cpp, строка 27 · function

```
void USoundWaveThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 27–178

```
29 Объявляет — USoundWave* SoundWave = Cast<USoundWave>(Object);
30 Если (!SoundWave)
32   Завершает вызов без значения
35 Вызывает SoundWave->SetRedrawThumbnail(false)
36 Если (SoundWave->NumChannels == 0 || !SoundWave->RawData.HasPayloadData())
38   Завершает вызов без значения
42 Объявляет — FCanvasLineItem LineItem;
43 Вызывает LineItem.SetColor(FLinearColor::White)
45 Объявляет — TFuture<FSharedBuffer> BufferFuture = SoundWave->RawData.GetPayload();
46 Объявляет — const uint8* RawWaveData = (const uint8 *)BufferFuture.Get().GetData();
47 Объявляет — int32 RawDataSize = BufferFuture.Get().GetSize();
49 Если (!RawWaveData || RawDataSize <= 0)
51   Завершает вызов без значения
55 Объявляет — const float SampleYScale = Height / (2.f * 32767 * SoundWave->NumChannels);
58 Объявляет — const uint32 NumPackedWaveFiles = SoundWave->NumChannels > 2 ? SoundWave->NumChannels : 1;
61 Объявляет — uint32 CurrentRawWaveByteIndex = 0;
62 Цикл — for (uint32 ChannelWaveFileIndex = 0; ChannelWaveFileIndex < NumPackedWaveFiles; ++ChannelWaveFileIndex)
64   Объявляет — uint32 RawChannelFileByteSize = 0;
65   Если (SoundWave->NumChannels > 2)
68     Вызывает check((int32)ChannelWaveFileIndex < SoundWave->ChannelSizes.Num())
69     Записывает в RawChannelFileByteSize значение SoundWave->ChannelSizes[ChannelWaveFileIndex]
71   Иначе
74     Записывает в RawChannelFileByteSize значение RawDataSize
78   Если (RawChannelFileByteSize == 0)
80     Переходит к следующей итерации — continue;
84   Объявляет — FWaveModInfo WaveInfo;
85   Если (WaveInfo.ReadWaveHeader(RawWaveData + CurrentRawWaveByteIndex, RawChannelFileByteSize, 0))
88     Если (SoundWave->NumChannels > 2)
90       Объявляет — bool bLooksSane = (WaveInfo.pChannels && *WaveInfo.pChannels == 1);
91       Если (!bLooksSane)
93         Вызывает UE_LOGF(LogAudio, Warning, "USoundWaveThumbnailRenderer::Draw: Not rendering thumbnail for Wave '%ls', as its supposed to be mono and has '%d' channels.", *GetNameSafe(SoundWave), WaveInfo.pChannels ? *WaveInfo.pChannels : -1)
96         Переходит к следующей итерации — continue;
99     Иначе
101       Объявляет — bool bLooksSane = WaveInfo.pChannels && *WaveInfo.pChannels == SoundWave->NumChannels;
102       Если (!bLooksSane)
104         Вызывает UE_LOGF(LogAudio, Warning, "USoundWaveThumbnailRenderer::Draw: Not rendering thumbnail for Wave '%ls', as pChannels('%d') != SoundWave->NumChannels('%d')", *GetNameSafe(SoundWave), WaveInfo.pChannels ? *WaveInfo.pChannels : -1, SoundWave->NumChannels)
107         Переходит к следующей итерации — continue;
112     Объявляет — const uint32 TotalSampleCount = WaveInfo.SampleDataSize / sizeof(int16);
113     Объявляет — const uint32 TotalFrameCount = SoundWave->NumChannels == 2 ? TotalSampleCount / 2 : TotalSampleCount;
114     Объявляет — const uint32 NumChannelsInWaveFile = *WaveInfo.pChannels;
115     Объявляет — const uint32 FramesPerPixel = TotalFrameCount / Width;
118     Объявляет — const int16* SamplePtr = reinterpret_cast<const int16*>(WaveInfo.SampleDataStart);
122     Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < NumChannelsInWaveFile; ++ChannelIndex)
126       Объявляет — uint32 CurrentFrameCount = 0;
129       Цикл — for (uint32 PixelIndex = 0; PixelIndex < Width; ++PixelIndex)
132         Объявляет — int64 SampleSum = 0;
133         Объявляет — int32 NumSamplesInPixel = 0;
136         Цикл — for (uint32 PixelFrameIndex = 0; PixelFrameIndex < FramesPerPixel && CurrentFrameCount < TotalFrameCount; ++PixelFrameIndex)
139           Объявляет — const uint32 SampleIndex = CurrentFrameCount * NumChannelsInWaveFile + ChannelIndex;
140           Вызывает check(SampleIndex < TotalSampleCount)
141           Объявляет — int16 SampleValue = SamplePtr[SampleIndex];
144           Обновляет SampleSum операцией += с FMath::Abs(SampleValue)
147           Операция — ++NumSamplesInPixel
150           Операция — ++CurrentFrameCount
154         Если (NumSamplesInPixel > 0)
156           Объявляет — const float AverageSampleValue = (float)SampleSum / NumSamplesInPixel;
157           Объявляет — const float AverageSampleValueScaled = AverageSampleValue * SampleYScale;
160           Если (AverageSampleValueScaled > 0.001f)
164             Объявляет — uint32 Channel = SoundWave->NumChannels == 2 ? ChannelIndex : ChannelWaveFileIndex;
167             Объявляет — const float YCenter = Y + ((2 * Channel) + 1) * Height / (2.f * SoundWave->NumChannels);
168             Вызывает LineItem.Draw(Canvas, FVector2D(X + PixelIndex, YCenter - AverageSampleValueScaled), FVector2D(X + PixelIndex, YCenter + AverageSampleValueScaled))
175   Обновляет CurrentRawWaveByteIndex операцией += с RawChannelFileByteSize
```

<a id="sym-1134372"></a>

## USoundWaveThumbnailRenderer::GetThumbnailRenderFrequency

Source/Editor/UnrealEd/Private/ThumbnailRendering/SoundWaveThumbnailRenderer.cpp, строка 180 · function

```
EThumbnailRenderFrequency USoundWaveThumbnailRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

AST · строки 180–190

```
182 Если (USoundWave* SoundWave = Cast<USoundWave>(Object))
184   Возвращает SoundWave->CanVisualizeAsset() ? EThumbnailRenderFrequency::Realtime : EThumbnailRenderFrequency::OnPropertyChange
189 Возвращает EThumbnailRenderFrequency::OnPropertyChange
```

<a id="sym-1134373"></a>

## USpecularProfileRenderer::USpecularProfileRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/SpecularProfileRenderer.cpp, строка 12 · function

```
USpecularProfileRenderer::USpecularProfileRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1134374"></a>

## USpecularProfileRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Private/ThumbnailRendering/SpecularProfileRenderer.cpp, строка 17 · function

```
void USpecularProfileRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 17–21

```
19 Записывает в OutWidth значение 128
20 Записывает в OutHeight значение 128
```

<a id="sym-1134375"></a>

## USpecularProfileRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/SpecularProfileRenderer.cpp, строка 23 · function

```
void USpecularProfileRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 23–39

```
25 Объявляет — USpecularProfile* LocalSpecularProfile = Cast<USpecularProfile>(Object);
26 Если (LocalSpecularProfile)
28   Объявляет — FLinearColor Col;
29   Записывает в Col значение LocalSpecularProfile->Settings.ViewColor.GetLinearColorValue(1.0f)
29   Записывает в Col.A значение 1
30   Вызывает Canvas->DrawTile(0, 0, Width, Height / 2, 0, 0, 1, 1, Col)
31   Записывает в Col значение LocalSpecularProfile->Settings.LightColor.GetLinearColorValue(1.0f)
31   Записывает в Col.A значение 1
32   Вызывает Canvas->DrawTile(0, Height / 2, Width, Height / 2, 0, 0, 1, 1, Col)
34   Объявляет — FCanvasTextItem TextItem(FVector2D(5.0f, 5.0f), FText::FromString(LocalSpecularProfile->Settings.IsProcedural() ? TEXT("Procedural") : TEXT("Texture")), GEngine->GetLargeFont(), FLinearColor::White);
35   Вызывает TextItem.EnableShadow(FLinearColor::Black)
36   Записывает в TextItem.Scale значение FVector2D(Width / 128.0f, Height / 128.0f)
37   Вызывает TextItem.Draw(Canvas)
```

<a id="sym-1134376"></a>

## USpecularProfileRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/SpecularProfileRenderer.cpp, строка 41 · function

```
bool USpecularProfileRenderer::CanVisualizeAsset(UObject * Object)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–44

```
43 Возвращает true
```

<a id="sym-1134377"></a>

## USpecularProfileRenderer::GetThumbnailRenderFrequency

Source/Editor/UnrealEd/Private/ThumbnailRendering/SpecularProfileRenderer.cpp, строка 46 · function

```
EThumbnailRenderFrequency USpecularProfileRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

AST · строки 46–49

```
48 Возвращает EThumbnailRenderFrequency::OnPropertyChange
```

<a id="sym-1134378"></a>

## UStaticMeshThumbnailRenderer::UStaticMeshThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/StaticMeshThumbnailRenderer.cpp, строка 14 · function

```
UStaticMeshThumbnailRenderer::UStaticMeshThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–18

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в ThumbnailScene значение nullptr
```

<a id="sym-1134379"></a>

## UStaticMeshThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/StaticMeshThumbnailRenderer.cpp, строка 20 · function

```
void UStaticMeshThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 20–49

```
22 Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMesh>(Object);
23 Если (IsValid(StaticMesh))
25   Если (ThumbnailScene == nullptr || ensure(ThumbnailScene->GetWorld() != nullptr) == false)
27     Если (ThumbnailScene)
29       Вызывает FlushRenderingCommands()
30       Операция — delete ThumbnailScene
32     Записывает в ThumbnailScene значение new FStaticMeshThumbnailScene()
35   Вызывает ThumbnailScene->SetStaticMesh(StaticMesh)
36   Вызывает ThumbnailScene->GetScene()->UpdateSpeedTreeWind(0.0)
38   Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game) ) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
42   Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
43   Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
44   Записывает в ViewFamily.EngineShowFlags.LOD значение 0
46   Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
47   Вызывает ThumbnailScene->SetStaticMesh(nullptr)
```

<a id="sym-1134380"></a>

## UStaticMeshThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Private/ThumbnailRendering/StaticMeshThumbnailRenderer.cpp, строка 51 · function

```
void UStaticMeshThumbnailRenderer::BeginDestroy()
```

AST · строки 51–60

```
53 Если ( ThumbnailScene != nullptr )
55   Операция — delete ThumbnailScene
56   Записывает в ThumbnailScene значение nullptr
59 Вызывает Super::BeginDestroy()
```

<a id="sym-1134381"></a>

## USubsurfaceProfileRenderer::USubsurfaceProfileRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/SubsurfaceProfileRenderer.cpp, строка 12 · function

```
USubsurfaceProfileRenderer::USubsurfaceProfileRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1134382"></a>

## USubsurfaceProfileRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Private/ThumbnailRendering/SubsurfaceProfileRenderer.cpp, строка 17 · function

```
void USubsurfaceProfileRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 17–21

```
19 Записывает в OutWidth значение 128
20 Записывает в OutHeight значение 128
```

<a id="sym-1134383"></a>

## USubsurfaceProfileRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/SubsurfaceProfileRenderer.cpp, строка 23 · function

```
void USubsurfaceProfileRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 23–41

```
25 Объявляет — USubsurfaceProfile* LocalSubsurfaceProfile = Cast<USubsurfaceProfile>(Object);
26 Если (LocalSubsurfaceProfile)
28   Объявляет — FLinearColor Col;
30   Записывает в Col значение LocalSubsurfaceProfile->Settings.Tint
30   Записывает в Col.A значение 1
31   Вызывает Canvas->DrawTile(0, 0, Width, Height / 2, 0, 0, 1, 1, Col)
32   Записывает в Col значение LocalSubsurfaceProfile->Settings.SurfaceAlbedo
32   Записывает в Col.A значение 1
33   Вызывает Canvas->DrawTile(0, Height / 2, Width, Height / 2, 0, 0, 1, 1, Col)
35   Объявляет — FText MeanFreePathDistanceText = FText::AsNumber(LocalSubsurfaceProfile->Settings.MeanFreePathDistance);
36   Объявляет — FCanvasTextItem TextItem(FVector2D(5.0f, 5.0f), MeanFreePathDistanceText, GEngine->GetLargeFont(), FLinearColor::White);
37   Вызывает TextItem.EnableShadow(FLinearColor::Black)
38   Записывает в TextItem.Scale значение FVector2D(Width / 128.0f, Height / 128.0f)
39   Вызывает TextItem.Draw(Canvas)
```

<a id="sym-1134384"></a>

## USubsurfaceProfileRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/SubsurfaceProfileRenderer.cpp, строка 43 · function

```
bool USubsurfaceProfileRenderer::CanVisualizeAsset(UObject * Object)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-1134385"></a>

## USubsurfaceProfileRenderer::GetThumbnailRenderFrequency

Source/Editor/UnrealEd/Private/ThumbnailRendering/SubsurfaceProfileRenderer.cpp, строка 48 · function

```
EThumbnailRenderFrequency USubsurfaceProfileRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

AST · строки 48–51

```
50 Возвращает EThumbnailRenderFrequency::OnPropertyChange
```

<a id="sym-1134386"></a>

## UTexture2DArrayThumbnailRenderer::UTexture2DArrayThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/Texture2DArrayThumbnailRenderer.cpp, строка 7 · function

```
UTexture2DArrayThumbnailRenderer::UTexture2DArrayThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1134387"></a>

## UTexture2DArrayThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Private/ThumbnailRendering/Texture2DArrayThumbnailRenderer.cpp, строка 12 · function

```
void UTexture2DArrayThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 12–24

```
14 Записывает в OutWidth значение 0
15 Записывает в OutHeight значение 0
17 Объявляет — UTexture2DArray* TextureArray = Cast<UTexture2DArray>(Object);
18 Если (TextureArray != nullptr)
21   Вызывает Super::GetThumbnailSize(TextureArray, Zoom, OutWidth, OutHeight)
```

<a id="sym-1134388"></a>

## UTexture2DArrayThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/Texture2DArrayThumbnailRenderer.cpp, строка 26 · function

```
void UTexture2DArrayThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 26–33

```
28 Объявляет — UTexture2DArray* TextureArray = Cast<UTexture2DArray>(Object);
29 Если (TextureArray != nullptr)
31   Вызывает Super::Draw(TextureArray, X, Y, Width, Height, nullptr, Canvas, bAdditionalViewFamily)
```

<a id="sym-1134389"></a>

## UTextureCubeArrayThumbnailRenderer::UTextureCubeArrayThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/TextureCubeArrayThumbnailRenderer.cpp, строка 8 · function

```
UTextureCubeArrayThumbnailRenderer::UTextureCubeArrayThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1134390"></a>

## UTextureCubeArrayThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Private/ThumbnailRendering/TextureCubeArrayThumbnailRenderer.cpp, строка 13 · function

```
void UTextureCubeArrayThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 13–24

```
15 Записывает в OutWidth значение 0
16 Записывает в OutHeight значение 0
18 Объявляет — UTextureCubeArray* CubeMap = Cast<UTextureCubeArray>(Object);
19 Если (CubeMap != nullptr)
22   Вызывает Super::GetThumbnailSize(CubeMap, Zoom, OutWidth, OutHeight)
```

<a id="sym-1134391"></a>

## UTextureCubeArrayThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/TextureCubeArrayThumbnailRenderer.cpp, строка 26 · function

```
void UTextureCubeArrayThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 26–33

```
28 Объявляет — UTextureCubeArray* CubeMap = Cast<UTextureCubeArray>(Object);
29 Если (CubeMap != nullptr)
31   Вызывает Super::Draw(CubeMap, X, Y, Width, Height, nullptr, Canvas, bAdditionalViewFamily)
```

<a id="sym-1134392"></a>

## UTextureCubeThumbnailRenderer::UTextureCubeThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/TextureCubeThumbnailRenderer.cpp, строка 8 · function

```
UTextureCubeThumbnailRenderer::UTextureCubeThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1134393"></a>

## UTextureCubeThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Private/ThumbnailRendering/TextureCubeThumbnailRenderer.cpp, строка 13 · function

```
void UTextureCubeThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 13–24

```
15 Записывает в OutWidth значение 0
16 Записывает в OutHeight значение 0
18 Объявляет — UTextureCube* CubeMap = Cast<UTextureCube>(Object);
19 Если (CubeMap != nullptr)
22   Вызывает Super::GetThumbnailSize(CubeMap, Zoom, OutWidth, OutHeight)
```

<a id="sym-1134394"></a>

## UTextureCubeThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/TextureCubeThumbnailRenderer.cpp, строка 26 · function

```
void UTextureCubeThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 26–33

```
28 Объявляет — UTextureCube* CubeMap = Cast<UTextureCube>(Object);
29 Если (CubeMap != nullptr)
31   Вызывает Super::Draw(CubeMap, X, Y, Width, Height, nullptr, Canvas, bAdditionalViewFamily)
```

<a id="sym-1134395"></a>

## UTextureThumbnailRenderer::UTextureThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/TextureThumbnailRenderer.cpp, строка 25 · function

```
UTextureThumbnailRenderer::UTextureThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–28

```
26 Инициализирует — : Super(ObjectInitializer)
27 Пустое тело функции.
```

<a id="sym-1134396"></a>

## UTextureThumbnailRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Private/ThumbnailRendering/TextureThumbnailRenderer.cpp, строка 30 · function

```
void UTextureThumbnailRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 30–67

```
32 Объявляет — UTexture* Texture = Cast<UTexture>(Object);
33 Объявляет — UTextureLightProfile* TextureLightProfile = Cast<UTextureLightProfile>(Object);
35 Если (TextureLightProfile)
38   Записывает в OutWidth значение 192
39   Записывает в OutHeight значение 192
40   Завершает вызов без значения
43 Если (Texture != nullptr)
45   Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(Texture);
46   Объявляет — FSharedImageConstRef CpuCopy;
47   Если (Texture2D)
49     Записывает в CpuCopy значение Texture2D->GetCPUCopy()
52   Если (CpuCopy.IsValid())
54     Записывает в OutWidth значение FMath::TruncToInt(Zoom * (float)CpuCopy->GetWidth())
55     Записывает в OutHeight значение FMath::TruncToInt(Zoom * (float)CpuCopy->GetHeight())
57   Иначе
59     Записывает в OutWidth значение FMath::TruncToInt(Zoom * (float)Texture->GetSurfaceWidth())
60     Записывает в OutHeight значение FMath::TruncToInt(Zoom * (float)Texture->GetSurfaceHeight())
63 Иначе
65   Записывает в OutWidth значение OutHeight = 0
```

<a id="sym-1134397"></a>

## UTextureThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/TextureThumbnailRenderer.cpp, строка 69 · function

```
void UTextureThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 69–244

```
71 Объявляет — UTexture* Texture = Cast<UTexture>(Object);
72 Если (Texture != nullptr && Texture->GetResource() != nullptr)
74   Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(Texture);
75   Объявляет — UTexture* CpuCopyTexture = nullptr;
76   Если (Texture2D)
78     Записывает в CpuCopyTexture значение Texture2D->GetCPUCopyTexture()
83   Если (CpuCopyTexture == nullptr)
90     Объявляет — const bool bUseTranslucentBlend = Texture2D && Texture2D->HasAlphaChannel() && ((Texture2D->LODGroup == TEXTUREGROUP_UI) || (Texture2D->LODGroup == TEXTUREGROUP_Pixels2D));
92     Объявляет — UTextureCube* TextureCube = Cast<UTextureCube>(Texture);
93     Объявляет — UTexture2DArray* Texture2DArray = Cast<UTexture2DArray>(Texture);
94     Объявляет — UTextureCubeArray* TextureCubeArray = Cast<UTextureCubeArray>(Texture);
95     Объявляет — UTextureRenderTargetCube* RTTextureCube = Cast<UTextureRenderTargetCube>(Texture);
96     Объявляет — UTextureLightProfile* TextureLightProfile = Cast<UTextureLightProfile>(Texture);
97     Объявляет — const bool bIsVirtualTexture = Texture->IsCurrentlyVirtualTextured();
99     Объявляет — TRefCountPtr<FBatchedElementParameters> BatchedElementParameters;
102     Если (TextureCube || TextureCubeArray || RTTextureCube)
105       Объявляет — float MipLevel = -1.f;
106       Объявляет — float SliceIndex = -1.f;
107       Объявляет — bool bShowLongLatUnwrap = true;
108       Записывает в BatchedElementParameters значение new FMipLevelBatchedElementParameters(MipLevel, SliceIndex, TextureCubeArray != nullptr, FMatrix44f::Identity, bShowLongLatUnwrap, false, false)
111       Если (Width == Height)
113         Записывает в Height значение Width / 2
114         Обновляет Y операцией += с Height / 2
117     Иначе
117       Если (TextureLightProfile)
119         Записывает в BatchedElementParameters значение new FIESLightProfileBatchedElementParameters(TextureLightProfile->Brightness)
121       Иначе
121         Если (Texture2D || Texture2DArray)
123           Объявляет — bool bIsNormalMap = Texture->IsNormalMap();
124           Объявляет — bool bIsSingleChannel = Texture->CompressionSettings == TC_Grayscale || Texture->CompressionSettings == TC_Alpha;
125           Объявляет — bool bSingleVTPhysicalSpace = Texture2D && Texture2D->IsVirtualTexturedWithSinglePhysicalSpace();
126           Объявляет — float MipLevel = -1.f;
127           Объявляет — float LayerIndex = 0;
128           Объявляет — float SliceIndex = -1.f;
129           Объявляет — bool bIsTextureArray = (Texture2DArray != nullptr);
130           Объявляет — bool bUsePointSampling = false;
139           Объявляет — bool bSampleAsVirtualTexture = false;
141           Записывает в BatchedElementParameters значение new FBatchedElementTexture2DPreviewParameters(MipLevel, LayerIndex, SliceIndex, bIsNormalMap, bIsSingleChannel, bSingleVTPhysicalSpace, bSampleAsVirtualTexture, bIsTextureArray, bUsePointSampling)
143         Иначе
155     Если (bUseTranslucentBlend)
158       Объявляет — const int32 CheckerDensity = 8;
159       Объявляет — auto Checker = UThumbnailManager::Get().CheckerboardTexture;
160       Вызывает Canvas->DrawTile( 0.0f, 0.0f, Width, Height, // Dimensions 0.0f, 0.0f, CheckerDensity, CheckerDensity, // UVs FLinearColor::White, Checker->GetResource())
167     Объявляет — FCanvasTileItem CanvasTile( FVector2D( X, Y ), Texture->GetResource(), FVector2D( Width,Height ), FLinearColor::White );
168     Если ( BatchedElementParameters == nullptr )
171       Записывает в CanvasTile.BlendMode значение bUseTranslucentBlend ? SE_BLEND_Translucent : SE_BLEND_Opaque
173     Иначе
177       Записывает в CanvasTile.BlendMode значение bUseTranslucentBlend ? (ESimpleElementBlendMode)(SE_BLEND_RGBA_MASK_START+0xF) : SE_BLEND_Opaque
179     Записывает в CanvasTile.BatchedElementParameters значение BatchedElementParameters
180     Если (bIsVirtualTexture && Texture->Source.GetNumBlocks() > 1)
185       Объявляет — const FIntPoint BlockSize = Texture->Source.GetSizeInBlocks();
186       Объявляет — const float RcpBlockSizeY = 1.0f / (float)BlockSize.Y;
187       Записывает в CanvasTile.UV0.Y значение (1.0f - (float)BlockSize.Y) * RcpBlockSizeY
188       Записывает в CanvasTile.UV1.Y значение RcpBlockSizeY
190     Вызывает CanvasTile.Draw( Canvas )
192     Если (TextureLightProfile)
194       Объявляет — float Brightness = TextureLightProfile->Brightness;
197       Объявляет — FText BrightnessText = FText::AsNumber( Brightness );
198       Объявляет — FCanvasTextItem TextItem( FVector2D( 5.0f, 5.0f ), BrightnessText, GEngine->GetLargeFont(), FLinearColor::White );
199       Вызывает TextItem.EnableShadow(FLinearColor::Black)
200       Записывает в TextItem.Scale значение FVector2D(Width / 128.0f, Height / 128.0f)
201       Вызывает TextItem.Draw(Canvas)
204     Если (bIsVirtualTexture)
206       Объявляет — auto VTChars = TEXT("VT");
207       Объявляет — int32 VTWidth = 0;
208       Объявляет — int32 VTHeight = 0;
209       Вызывает StringSize(GEngine->GetLargeFont(), VTWidth, VTHeight, VTChars)
210       Объявляет — float PaddingX = Width / 128.0f;
211       Объявляет — float PaddingY = Height / 128.0f;
212       Объявляет — float ScaleX = Width / 64.0f;
213       Объявляет — float ScaleY = Height / 64.0f;
215       Объявляет — FCanvasTextItem TextItem(FVector2D(Width - PaddingX - VTWidth * ScaleX, Height - PaddingY - VTHeight * ScaleY), FText::FromString(VTChars), GEngine->GetLargeFont(), FLinearColor::White);
216       Вызывает TextItem.EnableShadow(FLinearColor::Black)
217       Записывает в TextItem.Scale значение FVector2D(ScaleX, ScaleY)
218       Вызывает TextItem.Draw(Canvas)
221   Иначе
224     Вызывает Canvas->DrawTile( 0.0f, 0.0f, Width, Height, // Dimensions 0.0f, 0.0f, 1.0f, 1.0f, // UVs FLinearColor::White, CpuCopyTexture->GetResource())
229     Объявляет — const TCHAR* Chars = TEXT("CPU");
230     Объявляет — int32 TextWidth = 0;
231     Объявляет — int32 TextHeight = 0;
232     Вызывает StringSize(GEngine->GetLargeFont(), TextWidth, TextHeight, Chars)
233     Объявляет — float PaddingX = Width / 128.0f;
234     Объявляет — float PaddingY = Height / 128.0f;
235     Объявляет — float ScaleX = Width / 64.0f;
236     Объявляет — float ScaleY = Height / 64.0f;
238     Объявляет — FCanvasTextItem TextItem(FVector2D(Width - PaddingX - TextWidth * ScaleX, Height - PaddingY - TextHeight * ScaleY), FText::FromString(Chars), GEngine->GetLargeFont(), FLinearColor::White);
239     Вызывает TextItem.EnableShadow(FLinearColor::Black)
240     Записывает в TextItem.Scale значение FVector2D(ScaleX, ScaleY)
241     Вызывает TextItem.Draw(Canvas)
```

<a id="sym-1134398"></a>

## UTextureThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/TextureThumbnailRenderer.cpp, строка 246 · function

```
bool UTextureThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 246–250

```
248 Объявляет — UTexture* Texture = Cast<UTexture>(Object);
249 Возвращает (Texture && !Texture->IsCompiling())
```

<a id="sym-1134399"></a>

## UThumbnailRenderer::UThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/ThumbnailRenderer.cpp, строка 13 · function

```
UThumbnailRenderer::UThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-1134400"></a>

## UThumbnailRenderer::RenderViewFamily

Source/Editor/UnrealEd/Private/ThumbnailRendering/ThumbnailRenderer.cpp, строка 19 · function

```
void UThumbnailRenderer::RenderViewFamily(FCanvas * Canvas,FSceneViewFamily * ViewFamily,FSceneView * View)
```

AST · строки 19–42

```
21 Если ((ViewFamily == nullptr) || (View == nullptr))
23   Завершает вызов без значения
26 Вызывает check(ViewFamily->Views.Num() == 1 && (ViewFamily->Views[0] == View))
28 Записывает в ViewFamily->EngineShowFlags.ScreenPercentage значение false
29 Вызывает ViewFamily->SetScreenPercentageInterface(new FLegacyScreenPercentageDriver( *ViewFamily, /* GlobalResolutionFraction = */ 1.0f))
32 Записывает в ViewFamily->ViewExtensions значение GEngine->ViewExtensions->GatherActiveExtensions(FSceneViewExtensionContext(ViewFamily->Scene))
35 Перебор — for (const FSceneViewExtensionRef& Extension : ViewFamily->ViewExtensions)
37   Вызывает Extension->SetupViewFamily(*ViewFamily)
38   Вызывает Extension->SetupView(*ViewFamily, *View)
41 Вызывает GetRendererModule().BeginRenderingViewFamily(Canvas, ViewFamily)
```

<a id="sym-1134401"></a>

## UThumbnailRenderer::GetTime

Source/Editor/UnrealEd/Private/ThumbnailRendering/ThumbnailRenderer.cpp, строка 45 · function

```
FGameTime UThumbnailRenderer::GetTime()
```

Возвращает результат FGameTime::GetTimeSinceAppStart без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает FGameTime::GetTimeSinceAppStart()
```

<a id="sym-1134402"></a>

## UToonProfileRenderer::UToonProfileRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/ToonProfileRenderer.cpp, строка 12 · function

```
UToonProfileRenderer::UToonProfileRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1134403"></a>

## UToonProfileRenderer::GetThumbnailSize

Source/Editor/UnrealEd/Private/ThumbnailRendering/ToonProfileRenderer.cpp, строка 17 · function

```
void UToonProfileRenderer::GetThumbnailSize(UObject * Object,float Zoom,uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 17–21

```
19 Записывает в OutWidth значение 128
20 Записывает в OutHeight значение 128
```

<a id="sym-1134404"></a>

## UToonProfileRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/ToonProfileRenderer.cpp, строка 23 · function

```
void UToonProfileRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 23–47

```
25 Объявляет — UToonProfile* LocalToonProfile = Cast<UToonProfile>(Object);
26 Если (LocalToonProfile)
28   Объявляет — FLinearColor Col;
30   Объявляет — const float TimeStep = 0.1f;
31   Цикл — for (float Time = 0.0f; Time < 1.0f; Time += TimeStep)
33     Записывает в Col значение LocalToonProfile->Settings.DiffuseRamp.GetLinearColorValue(Time)
34     Записывает в Col.A значение 1
35     Вызывает Canvas->DrawTile(float(Width) * Time, 0, float(Width) * (Time + TimeStep), Height/2, 0, 0, 1, 1, Col)
37     Записывает в Col значение LocalToonProfile->Settings.SpecularRamp.GetLinearColorValue(Time)
38     Записывает в Col.A значение 1
39     Вызывает Canvas->DrawTile(float(Width) * Time, Height / 2, float(Width) * (Time + TimeStep), Height, 0, 0, 1, 1, Col)
42   Объявляет — FCanvasTextItem TextItem(FVector2D(5.0f, 5.0f), FText::FromString(TEXT("TOON")), GEngine->GetLargeFont(), FLinearColor::White);
43   Вызывает TextItem.EnableShadow(FLinearColor::Black)
44   Записывает в TextItem.Scale значение FVector2D(Width / 128.0f, Height / 128.0f)
45   Вызывает TextItem.Draw(Canvas)
```

<a id="sym-1134405"></a>

## UToonProfileRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/ToonProfileRenderer.cpp, строка 49 · function

```
bool UToonProfileRenderer::CanVisualizeAsset(UObject * Object)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–52

```
51 Возвращает true
```

<a id="sym-1134406"></a>

## UToonProfileRenderer::GetThumbnailRenderFrequency

Source/Editor/UnrealEd/Private/ThumbnailRendering/ToonProfileRenderer.cpp, строка 54 · function

```
EThumbnailRenderFrequency UToonProfileRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

AST · строки 54–57

```
56 Возвращает EThumbnailRenderFrequency::OnPropertyChange
```

<a id="sym-1134407"></a>

## FVolumeTextureThumbnailScene::FVolumeTextureThumbnailScene

Source/Editor/UnrealEd/Private/ThumbnailRendering/VolumeTextureThumbnailRenderer.cpp, строка 34 · prototype

```
FVolumeTextureThumbnailScene::FVolumeTextureThumbnailScene()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134410)

Комментарий исходника

```
Constructor
```

<a id="sym-1134408"></a>

## FVolumeTextureThumbnailScene::SetMaterialInterface

Source/Editor/UnrealEd/Private/ThumbnailRendering/VolumeTextureThumbnailRenderer.cpp, строка 37 · prototype

```
void FVolumeTextureThumbnailScene::SetMaterialInterface(UMaterialInstance * InMaterial)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134411)

Комментарий исходника

```
Sets the material to use in the next CreateView()
```

<a id="sym-1134409"></a>

## FVolumeTextureThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Private/ThumbnailRendering/VolumeTextureThumbnailRenderer.cpp, строка 41 · prototype

```
void FVolumeTextureThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134412)

Комментарий исходника

```
FThumbnailPreviewScene implementation
```

<a id="sym-1134410"></a>

## FVolumeTextureThumbnailScene::FVolumeTextureThumbnailScene

Source/Editor/UnrealEd/Private/ThumbnailRendering/VolumeTextureThumbnailRenderer.cpp, строка 50 · function

```
FVolumeTextureThumbnailScene::FVolumeTextureThumbnailScene()
```

AST · строки 50–65

```
51 Инициализирует — : FThumbnailPreviewScene()
53 Записывает в bForceAllUsedMipsResident значение false
57 Объявляет — FActorSpawnParameters SpawnInfo;
58 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
59 Записывает в SpawnInfo.bNoFail значение true
60 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
61 Записывает в PreviewActor значение GetWorld()->SpawnActor<AStaticMeshActor>( SpawnInfo )
63 Вызывает PreviewActor->GetStaticMeshComponent()->SetMobility(EComponentMobility::Movable)
64 Вызывает PreviewActor->SetActorEnableCollision(false)
```

<a id="sym-1134411"></a>

## FVolumeTextureThumbnailScene::SetMaterialInterface

Source/Editor/UnrealEd/Private/ThumbnailRendering/VolumeTextureThumbnailRenderer.cpp, строка 67 · function

```
void FVolumeTextureThumbnailScene::SetMaterialInterface(UMaterialInstance * InMaterial)
```

AST · строки 67–96

```
69 Вызывает check(PreviewActor)
70 Вызывает check(PreviewActor->GetStaticMeshComponent())
72 Если (InMaterial)
75   Объявляет — FTransform Transform = FTransform::Identity;
77   Объявляет — const USceneThumbnailInfoWithPrimitive* ThumbnailInfo = Cast<USceneThumbnailInfoWithPrimitive>(InMaterial->ThumbnailInfo);
78   Если ( !ThumbnailInfo )
80     Записывает в ThumbnailInfo значение USceneThumbnailInfoWithPrimitive::StaticClass()->GetDefaultObject<USceneThumbnailInfoWithPrimitive>()
83   Вызывает PreviewActor->GetStaticMeshComponent()->SetStaticMesh(GUnrealEd->GetThumbnailManager()->EditorCube)
84   Вызывает PreviewActor->GetStaticMeshComponent()->SetRelativeTransform(Transform)
85   Вызывает PreviewActor->GetStaticMeshComponent()->UpdateBounds()
88   Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetStaticMeshComponent()->Bounds);
89   Вызывает Transform.SetLocation(-PreviewActor->GetStaticMeshComponent()->Bounds.Origin + FVector(0, 0, BoundsZOffset))
91   Вызывает PreviewActor->GetStaticMeshComponent()->SetRelativeTransform(Transform)
94 Вызывает PreviewActor->GetStaticMeshComponent()->SetMaterial(0, InMaterial)
95 Вызывает PreviewActor->GetStaticMeshComponent()->RecreateRenderState_Concurrent()
```

<a id="sym-1134412"></a>

## FVolumeTextureThumbnailScene::GetViewMatrixParameters

Source/Editor/UnrealEd/Private/ThumbnailRendering/VolumeTextureThumbnailRenderer.cpp, строка 98 · function

```
void FVolumeTextureThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 98–131

```
100 Вызывает check(PreviewActor)
101 Вызывает check(PreviewActor->GetStaticMeshComponent())
102 Вызывает check(PreviewActor->GetStaticMeshComponent()->GetMaterial(0))
106 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(InFOVDegrees) * 0.5f;
108 Объявляет — const float BoundsMultiplier = 1.15f;
109 Объявляет — const float HalfMeshSize = PreviewActor->GetStaticMeshComponent()->Bounds.SphereRadius * BoundsMultiplier;
110 Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetStaticMeshComponent()->Bounds);
111 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
114 Объявляет — USceneThumbnailInfoWithPrimitive* ThumbnailInfo = Cast<USceneThumbnailInfoWithPrimitive>(PreviewActor->GetStaticMeshComponent()->GetMaterial(0)->ThumbnailInfo);
115 Если ( ThumbnailInfo )
117   Если ( TargetDistance + ThumbnailInfo->OrbitZoom < 0 )
119     Записывает в ThumbnailInfo->OrbitZoom значение -TargetDistance
122 Иначе
124   Записывает в ThumbnailInfo значение USceneThumbnailInfoWithPrimitive::StaticClass()->GetDefaultObject<USceneThumbnailInfoWithPrimitive>()
127 Записывает в OutOrigin значение FVector(0, 0, -BoundsZOffset)
128 Записывает в OutOrbitPitch значение ThumbnailInfo->OrbitPitch
129 Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
130 Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
```

<a id="sym-1134413"></a>

## UVolumeTextureThumbnailRenderer::UVolumeTextureThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/VolumeTextureThumbnailRenderer.cpp, строка 133 · function

```
UVolumeTextureThumbnailRenderer::UVolumeTextureThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 133–137

```
134 Инициализирует — : Super(ObjectInitializer) , ThumbnailScene(nullptr)
136 Пустое тело функции.
```

<a id="sym-1134414"></a>

## UVolumeTextureThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/VolumeTextureThumbnailRenderer.cpp, строка 139 · function

```
void UVolumeTextureThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 139–179

```
141 Объявляет — UVolumeTexture* VolumeTexture = Cast<UVolumeTexture>(Object);
142 Если (VolumeTexture != nullptr)
144   Если (!ThumbnailScene)
146     Записывает в ThumbnailScene значение new FVolumeTextureThumbnailScene()
149   Если (!MaterialInstance)
151     Объявляет — UMaterial* BaseMaterial = LoadObject<UMaterial>(nullptr, TEXT("/Engine/EngineMaterials/VolumeTextureThumbnailMaterial.VolumeTextureThumbnailMaterial"), nullptr, LOAD_None, nullptr);
152     Если (BaseMaterial)
154       Записывает в MaterialInstance значение NewObject<UMaterialInstanceConstant>(GetTransientPackage())
155       Вызывает MaterialInstance->SetParentEditorOnly(BaseMaterial)
159   Если (MaterialInstance)
161     Вызывает MaterialInstance->SetTextureParameterValueEditorOnly(FName("PreviewVolume"), VolumeTexture)
162     Вызывает MaterialInstance->PostEditChange()
164     Вызывает ThumbnailScene->SetMaterialInterface(MaterialInstance)
165     Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game) ) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
169     Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
170     Вызывает ViewFamily.EngineShowFlags.SetSeparateTranslucency(true)
171     Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
172     Записывает в ViewFamily.EngineShowFlags.AntiAliasing значение 0
174     Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
177   Вызывает ThumbnailScene->SetMaterialInterface(nullptr)
```

<a id="sym-1134415"></a>

## UVolumeTextureThumbnailRenderer::BeginDestroy

Source/Editor/UnrealEd/Private/ThumbnailRendering/VolumeTextureThumbnailRenderer.cpp, строка 181 · function

```
void UVolumeTextureThumbnailRenderer::BeginDestroy()
```

AST · строки 181–190

```
183 Если ( ThumbnailScene != nullptr )
185   Операция — delete ThumbnailScene
186   Записывает в ThumbnailScene значение nullptr
189 Вызывает Super::BeginDestroy()
```

<a id="sym-1134416"></a>

## UWorldThumbnailInfo::UWorldThumbnailInfo

Source/Editor/UnrealEd/Private/ThumbnailRendering/WorldThumbnailInfo.cpp, строка 7 · function

```
UWorldThumbnailInfo::UWorldThumbnailInfo(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–12

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в CameraMode значение ECameraProjectionMode::Perspective
11 Записывает в OrthoDirection значение EOrthoThumbnailDirection::Top
```

<a id="sym-1134417"></a>

## UWorldThumbnailRenderer::UWorldThumbnailRenderer

Source/Editor/UnrealEd/Private/ThumbnailRendering/WorldThumbnailRenderer.cpp, строка 18 · function

```
UWorldThumbnailRenderer::UWorldThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–25

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в GlobalOrbitPitchOffset значение 0.f
22 Записывает в GlobalOrbitYawOffset значение 0.f
23 Записывает в bUseUnlitScene значение false
24 Записывает в bAllowWorldThumbnails значение false
```

<a id="sym-1134418"></a>

## UWorldThumbnailRenderer::CanVisualizeAsset

Source/Editor/UnrealEd/Private/ThumbnailRendering/WorldThumbnailRenderer.cpp, строка 27 · function

```
bool UWorldThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

AST · строки 27–40

```
29 Если (bAllowWorldThumbnails)
31   Объявляет — UWorld* World = Cast<UWorld>(Object);
32   Если (World && World->PersistentLevel)
35     Возвращает World->bIsWorldInitialized
39 Возвращает false
```

<a id="sym-1134419"></a>

## UWorldThumbnailRenderer::Draw

Source/Editor/UnrealEd/Private/ThumbnailRendering/WorldThumbnailRenderer.cpp, строка 42 · function

```
void UWorldThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 42–85

```
44 Объявляет — UWorld* World = Cast<UWorld>(Object);
45 Если (World != nullptr && World->Scene)
47   Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( RenderTarget, World->Scene, FEngineShowFlags(ESFIM_All0) ) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
51   Записывает в ViewFamily.bThumbnailRendering значение true
53   Вызывает ViewFamily.EngineShowFlags.SetDiffuse(true)
54   Вызывает ViewFamily.EngineShowFlags.SetSkeletalMeshes(true)
55   Вызывает ViewFamily.EngineShowFlags.SetTranslucency(true)
56   Вызывает ViewFamily.EngineShowFlags.SetBillboardSprites(true)
57   Вызывает ViewFamily.EngineShowFlags.SetLOD(true)
58   Вызывает ViewFamily.EngineShowFlags.SetMaterials(true)
59   Вызывает ViewFamily.EngineShowFlags.SetStaticMeshes(true)
60   Вызывает ViewFamily.EngineShowFlags.SetNaniteMeshes(true)
61   Вызывает ViewFamily.EngineShowFlags.SetLandscape(true)
62   Вызывает ViewFamily.EngineShowFlags.SetGame(true)
63   Вызывает ViewFamily.EngineShowFlags.SetBSP(true)
64   Вызывает ViewFamily.EngineShowFlags.SetRendering(true)
65   Вызывает ViewFamily.EngineShowFlags.SetPaper2DSprites(true)
66   Вызывает ViewFamily.EngineShowFlags.SetDistanceCulledPrimitives(true)
68   Если ( !bUseUnlitScene )
70     Вызывает ViewFamily.EngineShowFlags.SetSpecular(true)
71     Вызывает ViewFamily.EngineShowFlags.SetLighting(true)
72     Вызывает ViewFamily.EngineShowFlags.SetDirectLighting(true)
73     Вызывает ViewFamily.EngineShowFlags.SetIndirectLightingCache(true)
74     Вызывает ViewFamily.EngineShowFlags.SetDeferredLighting(true)
75     Вызывает ViewFamily.EngineShowFlags.SetDirectionalLights(true)
76     Вызывает ViewFamily.EngineShowFlags.SetGlobalIllumination(true)
77     Вызывает ViewFamily.EngineShowFlags.SetPointLights(true)
78     Вызывает ViewFamily.EngineShowFlags.SetSpotLights(true)
79     Вызывает ViewFamily.EngineShowFlags.SetSkyLighting(true)
80     Вызывает ViewFamily.EngineShowFlags.SetReflectionEnvironment(true)
83   Вызывает RenderViewFamily(Canvas, &ViewFamily, CreateView(World, &ViewFamily, X, Y, Width, Height))
```

<a id="sym-1134420"></a>

## UWorldThumbnailRenderer::CreateView

Source/Editor/UnrealEd/Private/ThumbnailRendering/WorldThumbnailRenderer.cpp, строка 87 · function

```
FSceneView * UWorldThumbnailRenderer::CreateView(UWorld * World,FSceneViewFamily * ViewFamily,int32 X,int32 Y,uint32 SizeX,uint32 SizeY) const
```

AST · строки 87–316

```
89 Вызывает check(ViewFamily)
90 Вызывает check(World)
91 Вызывает check(World->PersistentLevel)
93 Объявляет — FIntRect ViewRect( FMath::Max<int32>(X, 0), FMath::Max<int32>(Y, 0), FMath::Max<int32>(X + SizeX, 0), FMath::Max<int32>(Y + SizeY, 0));
99 Если (ViewRect.Area() <= 0)
101   Возвращает nullptr
104 Объявляет — FBox WorldBox(ForceInit);
105 Объявляет — TArray<ULevel*> LevelsToRender = World->GetLevels();
106 Перебор — for ( ULevel* Level : LevelsToRender )
108   Если (Level && Level->bIsVisible)
110     Объявляет — ALevelBounds* LevelBounds = Level->LevelBoundsActor.Get();
112     Если (!LevelBounds && !Level->HasAllFlags(RF_Transient))
115       Объявляет — FActorSpawnParameters SpawnParameters;
116       Обновляет SpawnParameters.ObjectFlags операцией |= с RF_Transient
117       Записывает в SpawnParameters.OverrideLevel значение Level
118       Записывает в LevelBounds значение World->SpawnActor<ALevelBounds>(SpawnParameters)
119       Вызывает LevelBounds->UpdateLevelBoundsImmediately()
120       Записывает в Level->LevelBoundsActor значение LevelBounds
123     Если (LevelBounds)
125       Если (!LevelBounds->IsUsingDefaultBounds())
127         Обновляет WorldBox операцией += с LevelBounds->GetComponentsBoundingBox()
130     Иначе
132       Объявляет — FBox LevelBox = ALevelBounds::CalculateLevelBounds(Level);
133       Если (LevelBox.IsValid)
135         Обновляет WorldBox операцией += с LevelBox
141 Объявляет — UWorldThumbnailInfo* ThumbnailInfo = Cast<UWorldThumbnailInfo>(World->ThumbnailInfo);
142 Если (!ThumbnailInfo)
144   Записывает в ThumbnailInfo значение UWorldThumbnailInfo::StaticClass()->GetDefaultObject<UWorldThumbnailInfo>()
147 Объявляет — const FVector Origin = WorldBox.GetCenter();
148 Объявляет — FMatrix ViewRotationMatrix = FMatrix::Identity;
149 Объявляет — FMatrix ProjectionMatrix = FMatrix::Identity;
150 Объявляет — float FOVScreenSize = 0;
151 Если (ThumbnailInfo->CameraMode == ECameraProjectionMode::Perspective)
153   Объявляет — const float FOVDegrees = 30.f;
154   Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(FOVDegrees) * 0.5f;
155   Объявляет — const float WorldRadius = WorldBox.GetSize().Size() / 2.f;
156   Объявляет — float TargetDistance = WorldRadius / FMath::Tan(HalfFOVRadians);
158   Если (TargetDistance + ThumbnailInfo->OrbitZoom < 0)
160     Записывает в ThumbnailInfo->OrbitZoom значение -TargetDistance
163   Объявляет — float OrbitPitch = GlobalOrbitPitchOffset + ThumbnailInfo->OrbitPitch;
164   Объявляет — float OrbitYaw = GlobalOrbitYawOffset + ThumbnailInfo->OrbitYaw;
165   Объявляет — float OrbitZoom = TargetDistance + ThumbnailInfo->OrbitZoom;
168   Объявляет — const float MinCameraDistance = 48;
169   Записывает в OrbitZoom значение FMath::Max<float>(MinCameraDistance, OrbitZoom)
171   Объявляет — const FRotator RotationOffsetToViewCenter(0.f, 90.f, 0.f);
172   Записывает в ViewRotationMatrix значение FRotationMatrix(FRotator(0, OrbitYaw, 0)) * FRotationMatrix(FRotator(0, 0, OrbitPitch)) * FTranslationMatrix(FVector(0, OrbitZoom, 0)) * FInverseRotationMatrix(RotationOffsetToViewCenter)
177   Записывает в ViewRotationMatrix значение ViewRotationMatrix * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
183   Объявляет — const float NearPlane = 1.0f;
184   Записывает в ProjectionMatrix значение FReversedZPerspectiveMatrix( HalfFOVRadians, 1.0f, 1.0f, NearPlane )
191   Записывает в FOVScreenSize значение SizeX / FMath::Tan(FOVDegrees)
193 Иначе
193   Если (ThumbnailInfo->CameraMode == ECameraProjectionMode::Orthographic)
195     Объявляет — FVector2D WorldSizeMin2D;
196     Объявляет — FVector2D WorldSizeMax2D;
197     Выбор ветви — switch (ThumbnailInfo->OrthoDirection)
199       Ветка EOrthoThumbnailDirection::Top
200         Записывает в ViewRotationMatrix значение FMatrix( FPlane(1, 0, 0, 0), FPlane(0, -1, 0, 0), FPlane(0, 0, -1, 0), FPlane(0, 0, Origin.Z, 1))
205         Записывает в WorldSizeMin2D значение FVector2D(WorldBox.Min.X,WorldBox.Min.Y)
206         Записывает в WorldSizeMax2D значение FVector2D(WorldBox.Max.X,WorldBox.Max.Y)
207         Выходит из ближайшего цикла или switch — break;
208       Ветка EOrthoThumbnailDirection::Bottom
209         Записывает в ViewRotationMatrix значение FMatrix( FPlane(1, 0, 0, 0), FPlane(0, -1, 0, 0), FPlane(0, 0, 1, 0), FPlane(0, 0, Origin.Z, 1))
214         Записывает в WorldSizeMin2D значение FVector2D(WorldBox.Min.X, WorldBox.Min.Y)
215         Записывает в WorldSizeMax2D значение FVector2D(WorldBox.Max.X, WorldBox.Max.Y)
216         Выходит из ближайшего цикла или switch — break;
217       Ветка EOrthoThumbnailDirection::Front
218         Записывает в ViewRotationMatrix значение FMatrix( FPlane(1, 0, 0, 0), FPlane(0, 0, -1, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, Origin.Y, 1))
223         Записывает в WorldSizeMin2D значение FVector2D(WorldBox.Min.X, WorldBox.Min.Z)
224         Записывает в WorldSizeMax2D значение FVector2D(WorldBox.Max.X, WorldBox.Max.Z)
225         Выходит из ближайшего цикла или switch — break;
226       Ветка EOrthoThumbnailDirection::Back
227         Записывает в ViewRotationMatrix значение FMatrix( FPlane(-1, 0, 0, 0), FPlane(0, 0, 1, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, Origin.Y, 1))
232         Записывает в WorldSizeMin2D значение FVector2D(WorldBox.Min.X, WorldBox.Min.Z)
233         Записывает в WorldSizeMax2D значение FVector2D(WorldBox.Max.X, WorldBox.Max.Z)
234         Выходит из ближайшего цикла или switch — break;
235       Ветка EOrthoThumbnailDirection::Left
236         Записывает в ViewRotationMatrix значение FMatrix( FPlane(0, 0, -1, 0), FPlane(-1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, Origin.X, 1))
241         Записывает в WorldSizeMin2D значение FVector2D(WorldBox.Min.Y, WorldBox.Min.Z)
242         Записывает в WorldSizeMax2D значение FVector2D(WorldBox.Max.Y, WorldBox.Max.Z)
243         Выходит из ближайшего цикла или switch — break;
244       Ветка EOrthoThumbnailDirection::Right
245         Записывает в ViewRotationMatrix значение FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, Origin.X, 1))
250         Записывает в WorldSizeMin2D значение FVector2D(WorldBox.Min.Y, WorldBox.Min.Z)
251         Записывает в WorldSizeMax2D значение FVector2D(WorldBox.Max.Y, WorldBox.Max.Z)
252         Выходит из ближайшего цикла или switch — break;
253       Ветка default
255         Вызывает ensureMsgf(false, TEXT("Unknown thumbnail OrthoDirection"))
256         Выходит из ближайшего цикла или switch — break;
259     Объявляет — FVector2D WorldSize2D = (WorldSizeMax2D - WorldSizeMin2D);
260     Записывает в WorldSize2D.X значение FMath::Abs(WorldSize2D.X)
261     Записывает в WorldSize2D.Y значение FMath::Abs(WorldSize2D.Y)
262     Объявляет — const bool bUseXAxis = (WorldSize2D.X / WorldSize2D.Y) > 1.f;
263     Объявляет — const FVector2D::FReal WorldAxisSize = bUseXAxis ? WorldSize2D.X : WorldSize2D.Y;
264     Объявляет — const uint32 ViewportAxisSize = bUseXAxis ? SizeX : SizeY;
265     Объявляет — const FVector2D::FReal OrthoZoom = WorldAxisSize / ViewportAxisSize / 2.f;
266     Объявляет — const float OrthoWidth = FMath::Max(1.f, SizeX * OrthoZoom);
267     Объявляет — const float OrthoHeight = FMath::Max(1.f, SizeY * OrthoZoom);
269     Объявляет — const FMatrix::FReal ZOffset = UE_OLD_HALF_WORLD_MAX;
270     Записывает в ProjectionMatrix значение FReversedZOrthoMatrix( OrthoWidth, OrthoHeight, 0.5f / ZOffset, ZOffset )
277     Записывает в FOVScreenSize значение SizeX
279   Иначе
282     Вызывает ensureMsgf(false, TEXT("Unknown thumbnail CameraMode"))
285 Вызывает ensureMsgf(!ViewRotationMatrix.ContainsNaN(), TEXT("Nans found on ViewRotationMatrix"))
286 Если (ViewRotationMatrix.ContainsNaN())
288   Вызывает ViewRotationMatrix.SetIdentity()
291 Вызывает ensureMsgf(!ProjectionMatrix.ContainsNaN(), TEXT("Nans found on ProjectionMatrix"))
292 Если (ProjectionMatrix.ContainsNaN())
294   Вызывает ProjectionMatrix.SetIdentity()
297 Объявляет — FSceneViewInitOptions ViewInitOptions;
298 Записывает в ViewInitOptions.ViewFamily значение ViewFamily
299 Вызывает ViewInitOptions.SetViewRectangle(ViewRect)
300 Записывает в ViewInitOptions.BackgroundColor значение FLinearColor::Black
301 Записывает в ViewInitOptions.ViewOrigin значение Origin
302 Записывает в ViewInitOptions.ViewRotationMatrix значение ViewRotationMatrix
303 Записывает в ViewInitOptions.ProjectionMatrix значение ProjectionMatrix
305 Объявляет — FSceneView* NewView = new FSceneView(ViewInitOptions);
307 Вызывает ViewFamily->Views.Add(NewView)
313 Вызывает IStreamingManager::Get().AddViewInformation(Origin, SizeX, FOVScreenSize)
315 Возвращает NewView
```

<a id="sym-1134421"></a>

## FTickableEditorObject::GetStatics

Source/Editor/UnrealEd/Private/TickableEditorObject.cpp, строка 6 · function

```
FTickableObjectBase::FTickableStatics & FTickableEditorObject::GetStatics()
```

Границы Ctags · строки 6–10

```
8 Объявляет — static FTickableStatics Singleton;
9 Возвращает Singleton
```

<a id="sym-1134422"></a>

## FTickableCookObject::GetStatics

Source/Editor/UnrealEd/Private/TickableEditorObject.cpp, строка 12 · function

```
FTickableObjectBase::FTickableStatics & FTickableCookObject::GetStatics()
```

Границы Ctags · строки 12–16

```
14 Объявляет — static FTickableStatics Singleton;
15 Возвращает Singleton
```

<a id="sym-1134423"></a>

## FAssetEditorCommonCommands::RegisterCommands

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorCommonCommands.cpp, строка 12 · function

```
void FAssetEditorCommonCommands::RegisterCommands()
```

AST · строки 12–19

```
14 Вызывает UI_COMMAND( SaveAsset, "Save", "Saves this asset", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::S) )
15 Вызывает UI_COMMAND( SaveAssetAs, "Save As...", "Saves this asset under a different name", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Alt, EKeys::S) )
16 Вызывает UI_COMMAND( ReimportAsset, "Reimport", "Reimports the asset being edited", EUserInterfaceActionType::Button, FInputChord())
17 Вызывает UI_COMMAND( SwitchToStandaloneEditor, "Switch to Standalone Editor", "Closes the level-centric asset editor and reopens it in 'standalone' mode", EUserInterfaceActionType::Button, FInputChord() )
18 Вызывает UI_COMMAND( SwitchToWorldCentricEditor, "Switch to World-Centric Editor", "Closes the standalone asset editor and reopens it in 'world-centric' mode, docked within the level editor that it was originally opened in.", EUserInterfaceActionType::Button, FInputChord() )
```

<a id="sym-1134424"></a>

## FAssetEditorCommonCommands::FAssetEditorCommonCommands

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorCommonCommands.h, строка 20 · function

```
FAssetEditorCommonCommands::FAssetEditorCommonCommands()
```

AST · строки 20–23

```
21 Инициализирует — : TCommands< FAssetEditorCommonCommands >( TEXT("AssetEditor"), NSLOCTEXT("Contexts", "AssetEditor", "Asset Editor"), TEXT("EditorViewport"), FAppStyle::GetAppStyleSetName() )
22 Пустое тело функции.
```

<a id="sym-1134425"></a>

## FAssetEditorCommonCommands::RegisterCommands

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorCommonCommands.h, строка 25 · prototype

```
void FAssetEditorCommonCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134423)

<a id="sym-1134426"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 53 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAssetEditorToolkit,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1134427"></a>

## FAssetEditorToolkit::FAssetEditorToolkit

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 62 · function

```
FAssetEditorToolkit::FAssetEditorToolkit()
```

AST · строки 62–77

```
63 Инициализирует — : GCEditingObjects(*this) , bCheckDirtyOnAssetSave(false) , AssetEditorModeManager(nullptr) , bIsToolbarFocusable(false) , bIsToolbarUsingSmallIcons(false) , OpenMethod(EAssetOpenMethod::Edit)
70 Записывает в WorkspaceMenuCategory значение FWorkspaceItem::NewGroup(LOCTEXT("WorkspaceMenu_BaseAssetEditor", "Asset Editor"))
72 Если (!FAssetEditorCommonCommands::IsRegistered())
75   Вызывает FAssetEditorCommonCommands::Register()
```

<a id="sym-1134428"></a>

## FAssetEditorToolkit::InitAssetEditor

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 79 · function

```
void FAssetEditorToolkit::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,const FName AppIdentifier,const TSharedRef<FTabManager::FLayout> & StandaloneDefaultLayout,const bool bCreateDefaultStandaloneMenu,const bool bCreateDefaultToolbar,UObject * ObjectToEdit,const bool bInIsToolbarFocusable,const bool bInUseSmallToolbarIcons,const TOptional<EAssetOpenMethod> & InOpenMethod)
```

AST · строки 79–85

```
81 Объявляет — TArray< UObject* > ObjectsToEdit;
82 Вызывает ObjectsToEdit.Add( ObjectToEdit )
84 Вызывает InitAssetEditor( Mode, InitToolkitHost, AppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectsToEdit, bInIsToolbarFocusable, bInUseSmallToolbarIcons )
```

<a id="sym-1134429"></a>

## FAssetEditorToolkit::InitAssetEditor

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 87 · function

```
void FAssetEditorToolkit::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,const FName AppIdentifier,const TSharedRef<FTabManager::FLayout> & StandaloneDefaultLayout,const bool bCreateDefaultStandaloneMenu,const bool bCreateDefaultToolbar,const TArray<UObject * > & ObjectsToEdit,const bool bInIsToolbarFocusable,const bool bInUseSmallToolbarIcons,const TOptional<EAssetOpenMethod> & InOpenMethod)
```

AST · строки 87–338

```
90 Вызывает check( ObjectsToEdit.Num() > 0 )
91 Вызывает check( EditingObjects.Num() == 0 )
93 Записывает в bIsToolbarFocusable значение bInIsToolbarFocusable
94 Записывает в bIsToolbarUsingSmallIcons значение bInUseSmallToolbarIcons
97 Объявляет — FToolkitManager& ToolkitManager = FToolkitManager::Get();
99 Вызывает EditingObjects.Append( ObjectsToEdit )
102 Если (InOpenMethod.IsSet())
104   Записывает в OpenMethod значение InOpenMethod.GetValue()
107 Иначе
109   Объявляет — TOptional<EAssetOpenMethod> CachedOpenMethod = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->GetAssetsBeingOpenedMethod(EditingObjects);
111   Если (CachedOpenMethod.IsSet())
113     Записывает в OpenMethod значение CachedOpenMethod.GetValue()
118 Записывает в PreviousWorldCentricToolkitHost значение PreviousWorldCentricToolkitHostForNewAssetEditor
119 Вызывает PreviousWorldCentricToolkitHostForNewAssetEditor.Reset()
121 Записывает в ToolkitMode значение Mode
123 Объявляет — TSharedPtr<SWindow> ParentWindow;
125 Объявляет — TSharedPtr<SDockTab> NewMajorTab;
127 Объявляет — TSharedPtr< SStandaloneAssetEditorToolkitHost > NewStandaloneHost;
128 Если ( ToolkitMode == EToolkitMode::WorldCentric )
131   Записывает в ToolkitHost значение InitToolkitHost
133 Иначе
133   Если ( ensure( ToolkitMode == EToolkitMode::Standalone ) )
136     Вызывает check( AppIdentifier != NAME_None )
139     Объявляет — TAttribute<FText> Label = TAttribute<FText>( this, &FAssetEditorToolkit::GetToolkitName );
140     Объявляет — TAttribute<FText> LabelSuffix = TAttribute<FText>(this, &FAssetEditorToolkit::GetTabSuffix);
141     Объявляет — TAttribute<FText> ToolTipText = TAttribute<FText>( this, &FAssetEditorToolkit::GetToolkitToolTipText );
142     Объявляет — FString DocLink = GetDocumentationLink();
143     Если ( !DocLink.StartsWith( "Shared/" ) )
145       Записывает в DocLink значение FString("Shared/") + DocLink
149     Записывает в NewMajorTab значение SNew(SDockTab) .OnExtendContextMenu(SDockTab::FExtendContextMenu::CreateSP(this, &FAssetEditorToolkit::OnExtendTabContextMenu)) .ContentPadding(0.0f) .TabRole(ETabRole::MajorTab) .ToolTip(IDocumentation::Get()->CreateToolTip(ToolTipText, nullptr, DocLink, GetToolkitFName().ToString())) .IconColor(this, &FAssetEditorToolkit::GetDefaultTabColor) .Label(Label) .LabelOverflowPolicy(FGlobalTabmanager::Get()->GetShouldUseMiddleEllipsisForDockTabLabel() ? ETextOverflowPolicy::MiddleEllipsis : ETextOverflowPolicy::Ellipsis) .LabelSuffix(LabelSuffix)
158     Объявляет — const TAttribute<const FSlateBrush*> TabIcon = TAttribute<const FSlateBrush*>::CreateSP(this, &FAssetEditorToolkit::GetDefaultTabIcon);
159     Вызывает NewMajorTab->SetTabIcon(TabIcon)
161     Операция — static_assert(sizeof(EAssetEditorToolkitTabLocation) == sizeof(int32), "EAssetEditorToolkitTabLocation is the incorrect size");
163     Объявляет — const UEditorStyleSettings* StyleSettings = GetDefault<UEditorStyleSettings>();
165     Объявляет — FName PlaceholderId(TEXT("StandaloneToolkit"));
166     Объявляет — TSharedPtr<FTabManager::FSearchPreference> SearchPreference = nullptr;
167     Если ( StyleSettings->AssetEditorOpenLocation == EAssetEditorOpenLocation::Default )
170       Объявляет — EAssetEditorToolkitTabLocation SavedAssetEditorToolkitTabLocation = EAssetEditorToolkitTabLocation::Standalone;
171       Вызывает GConfig->GetInt( TEXT("AssetEditorToolkitTabLocation"), *ObjectsToEdit[0]->GetPathName(), reinterpret_cast<int32&>( SavedAssetEditorToolkitTabLocation ), GEditorPerProjectIni )
178       Записывает в PlaceholderId значение ( SavedAssetEditorToolkitTabLocation == EAssetEditorToolkitTabLocation::Docked ) ? TEXT("DockedToolkit") : TEXT("StandaloneToolkit")
179       Записывает в SearchPreference значение MakeShareable(new FTabManager::FLiveTabSearch())
181     Иначе
181       Если ( StyleSettings->AssetEditorOpenLocation == EAssetEditorOpenLocation::NewWindow )
183         Записывает в PlaceholderId значение TEXT("StandaloneToolkit")
184         Записывает в SearchPreference значение MakeShareable(new FTabManager::FRequireClosedTab())
186       Иначе
186         Если ( StyleSettings->AssetEditorOpenLocation == EAssetEditorOpenLocation::MainWindow )
188           Записывает в PlaceholderId значение TEXT("DockedToolkit")
189           Записывает в SearchPreference значение MakeShareable(new FTabManager::FLiveTabSearch(TEXT("LevelEditor")))
191         Иначе
191           Если ( StyleSettings->AssetEditorOpenLocation == EAssetEditorOpenLocation::ContentBrowser )
193             Записывает в PlaceholderId значение TEXT("DockedToolkit")
194             Записывает в SearchPreference значение MakeShareable(new FTabManager::FLiveTabSearch(TEXT("ContentBrowserTab1")))
196           Иначе
196             Если ( StyleSettings->AssetEditorOpenLocation == EAssetEditorOpenLocation::LastDockedWindowOrNewWindow )
198               Записывает в PlaceholderId значение TEXT("StandaloneToolkit")
199               Записывает в SearchPreference значение MakeShareable(new FTabManager::FLastMajorOrNomadTab(NAME_None))
201             Иначе
201               Если ( StyleSettings->AssetEditorOpenLocation == EAssetEditorOpenLocation::LastDockedWindowOrMainWindow )
203                 Записывает в PlaceholderId значение TEXT("StandaloneToolkit")
204                 Записывает в SearchPreference значение MakeShareable(new FTabManager::FLastMajorOrNomadTab(TEXT("LevelEditor")))
206               Иначе
206                 Если ( StyleSettings->AssetEditorOpenLocation == EAssetEditorOpenLocation::LastDockedWindowOrContentBrowser )
208                   Записывает в PlaceholderId значение TEXT("StandaloneToolkit")
209                   Записывает в SearchPreference значение MakeShareable(new FTabManager::FLastMajorOrNomadTab(TEXT("ContentBrowserTab1")))
211                 Иначе
214                   Вызывает check(false)
217     Если (FName OverrideTabId = GetOverrideTabId(); !OverrideTabId.IsNone())
219       Записывает в PlaceholderId значение OverrideTabId
222     Вызывает FGlobalTabmanager::Get()->InsertNewDocumentTab(PlaceholderId, *SearchPreference, NewMajorTab.ToSharedRef())
226     Объявляет — TSharedPtr<SWindow> Window = NewMajorTab->GetParentWindow();
227     Если (Window.IsValid())
229       Вызывает Window->BringToFront()
233     Объявляет — const TSharedRef<FTabManager> NewTabManager = FGlobalTabmanager::Get()->NewTabManager( NewMajorTab.ToSharedRef() );
234     Вызывает NewTabManager->SetOnPersistLayout(FTabManager::FOnPersistLayout::CreateRaw(this, &FAssetEditorToolkit::HandleTabManagerPersistLayout))
235     Вызывает NewTabManager->SetAllowWindowMenuBar(true)
236     Вызывает NewTabManager->SetReadOnly(OpenMethod == EAssetOpenMethod::View)
238     Записывает в this->TabManager значение NewTabManager
240     Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsToEditWeak;
241     Объявляет — EVisibility VisibilityWhileCompiling = GetVisibilityWhileAssetCompiling();
243     Вызывает ObjectsToEditWeak.Reserve(ObjectsToEdit.Num())
244     Перебор — for (UObject* Object : ObjectsToEdit)
246       Вызывает ObjectsToEditWeak.Add(Object)
248     Вызывает NewMajorTab->SetContent ( SAssignNew( NewStandaloneHost, SStandaloneAssetEditorToolkitHost, NewTabManager, AppIdentifier ) .Visibility_Lambda([ObjectsToEditWeak,VisibilityWhileCompiling]() { for (const TWeakObjectPtr<UObject> Object : ObjectsToEditWeak) { if (const IInterface_AsyncCompilation* AsyncAsset = Cast<IInterface_AsyncCompilation>(Object.Get())) { if (AsyncAsset->IsCompiling()) { return VisibilityWhileCompiling; } } } return EVisibility::Visible; }) .OnRequestClose(this, &FAssetEditorToolkit::OnRequestClose, EAssetEditorCloseReason::AssetEditorHostClosed) .OnClose(this, &FAssetEditorToolkit::OnClose) )
271     Записывает в ToolkitHost значение NewStandaloneHost
273     Записывает в StandaloneHost значение NewStandaloneHost
276 Вызывает check( ToolkitHost.IsValid() )
277 Вызывает ToolkitManager.RegisterNewToolkit( SharedThis( this ) )
279 Вызывает MapToolkitCommands()
281 Вызывает InitializeReadOnlyMenuProfiles()
284 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->NotifyEditorOpeningPreWidgets(ObjectPtrDecay(EditingObjects), this)
287 Если (ToolkitMode == EToolkitMode::Standalone)
289   Вызывает AddMenuExtender(GetSharedMenuExtensibilityManager()->GetAllExtenders(ToolkitCommands, ObjectPtrDecay(EditingObjects)))
291   Объявляет — TSharedRef<FTabManager::FLayout> LayoutToUse = FLayoutSaveRestore::LoadFromConfig(LayoutIni, StandaloneDefaultLayout);
294   Если (NewStandaloneHost)
296     Вызывает NewStandaloneHost->SetupInitialContent(LayoutToUse, NewMajorTab, bCreateDefaultStandaloneMenu)
301 Вызывает AddToolbarExtender(GetSharedToolBarExtensibilityManager()->GetAllExtenders(ToolkitCommands, ObjectPtrDecay(EditingObjects)))
303 Если (bCreateDefaultToolbar)
305   Вызывает GenerateToolbar()
307 Иначе
309   Записывает в Toolbar значение SNullWidget::NullWidget
312 Если (NewStandaloneHost)
314   Вызывает NewStandaloneHost->SetToolbar(Toolbar)
318 Если (!EditorModeManager)
320   Вызывает CreateEditorModeManager()
323 Если (EditorModeManager)
325   Вызывает EditorModeManager->SetToolkitHost(ToolkitHost.Pin().ToSharedRef())
327   Если (UModeManagerInteractiveToolsContext* ToolsContext = EditorModeManager->GetInteractiveToolsContext())
329     Вызывает ToolsContext->OnBuildViewportInteractions().AddRaw(this, &FAssetEditorToolkit::OnBuildViewportInteractions)
330     Вызывает ToolsContext->PostBuildViewportInteractions().AddRaw(this, &FAssetEditorToolkit::PostBuildViewportInteractions)
334 Вызывает PostInitAssetEditor()
337 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->NotifyAssetsOpened( ObjectPtrDecay(EditingObjects), this )
```

<a id="sym-1134430"></a>

## FAssetEditorToolkit::InitAssetEditor::__anon8f100a0a0102

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 252 · function

```
FAssetEditorToolkit::InitAssetEditor::__anon8f100a0a0102()
```

Лямбда AST · строки 252–264

```
251 Захват лямбды — [ObjectsToEditWeak,VisibilityWhileCompiling]
253 Перебор — for (const TWeakObjectPtr<UObject> Object : ObjectsToEditWeak)
255   Если (const IInterface_AsyncCompilation* AsyncAsset = Cast<IInterface_AsyncCompilation>(Object.Get()))
257     Если (AsyncAsset->IsCompiling())
259       Возвращает VisibilityWhileCompiling
263 Возвращает EVisibility::Visible
```

<a id="sym-1134431"></a>

## FAssetEditorToolkit::~FAssetEditorToolkit

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 341 · function

```
FAssetEditorToolkit::~FAssetEditorToolkit()
```

AST с фрагментами · строки 341–368

```
343 Вызывает EditingObjects.Empty()
346 Если (GEditor)
348   Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
350     Вызывает AssetEditorSubsystem->NotifyEditorClosed(this)
354 Если (EditorModeManager)
356   Если (UModeManagerInteractiveToolsContext* ToolsContext = EditorModeManager->GetInteractiveToolsContext())
358     Вызывает ToolsContext->OnBuildViewportInteractions().RemoveAll(this)
359     Вызывает ToolsContext->PostBuildViewportInteractions().RemoveAll(this)
363 Вызывает EditorModeManager.Reset()
365 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AssetEditorModeManager = nullptr;
367 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1134432"></a>

## FAssetEditorToolkit::RegisterTabSpawners

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 370 · function

```
void FAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 370–375

```
373 Объявляет — const auto& LocalCategories = InTabManager->GetLocalWorkspaceMenuRoot()->GetChildItems();
374 Записывает в AssetEditorTabsCategory значение LocalCategories.Num() > 0 ? LocalCategories[0] : InTabManager->GetLocalWorkspaceMenuRoot()
```

<a id="sym-1134433"></a>

## FAssetEditorToolkit::UnregisterTabSpawners

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 377 · function

```
void FAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

Передаёт управление InTabManager->ClearLocalWorkspaceMenuCategories без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает InTabManager->ClearLocalWorkspaceMenuCategories()
```

<a id="sym-1134434"></a>

## FAssetEditorToolkit::IsAssetEditor

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 382 · function

```
bool FAssetEditorToolkit::IsAssetEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 382–385

```
384 Возвращает true
```

<a id="sym-1134435"></a>

## FAssetEditorToolkit::GetToolkitName

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 387 · function

```
FText FAssetEditorToolkit::GetToolkitName() const
```

AST · строки 387–394

```
389 Объявляет — const UObject* EditingObject = GetEditingObject();
391 Вызывает check (EditingObject != NULL)
393 Возвращает GetLabelForObject(EditingObject)
```

<a id="sym-1134436"></a>

## FAssetEditorToolkit::GetTabSuffix

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 396 · function

```
FText FAssetEditorToolkit::GetTabSuffix() const
```

AST · строки 396–408

```
398 Объявляет — bool bDirtyState = false;
399 Цикл — for (int32 x = 0; x < EditingObjects.Num(); ++x)
401   Если (EditingObjects[x]->GetOutermost()->IsDirty())
403     Записывает в bDirtyState значение true
404     Выходит из ближайшего цикла или switch — break;
407 Возвращает bDirtyState ? LOCTEXT("TabSuffixAsterix", "*") : FText::GetEmpty()
```

<a id="sym-1134437"></a>

## FAssetEditorToolkit::GetEditingAssetTypeName

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 410 · function

```
FName FAssetEditorToolkit::GetEditingAssetTypeName() const
```

AST · строки 410–423

```
412 Если (EditingObjects.IsEmpty())
414   Возвращает NAME_None
417 Если (UClass* EditingClass = EditingObjects[0]->GetClass())
419   Возвращает EditingClass->GetFName()
422 Возвращает NAME_None
```

<a id="sym-1134438"></a>

## FAssetEditorToolkit::GetToolkitToolTipText

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 425 · function

```
FText FAssetEditorToolkit::GetToolkitToolTipText() const
```

AST · строки 425–432

```
427 Объявляет — const UObject* EditingObject = GetEditingObject();
429 Вызывает check (EditingObject != NULL)
431 Возвращает GetToolTipTextForObject(EditingObject)
```

<a id="sym-1134439"></a>

## FAssetEditorToolkit::GetLabelForObject

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 434 · function

```
FText FAssetEditorToolkit::GetLabelForObject(const UObject * InObject)
```

AST · строки 434–447

```
436 Объявляет — FString NameString;
437 Если (const AActor* ObjectAsActor = Cast<AActor>(InObject))
439   Записывает в NameString значение ObjectAsActor->GetActorLabel()
441 Иначе
443   Записывает в NameString значение InObject->GetName()
446 Возвращает FText::FromString(NameString)
```

<a id="sym-1134440"></a>

## FAssetEditorToolkit::GetToolTipTextForObject

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 449 · function

```
FText FAssetEditorToolkit::GetToolTipTextForObject(const UObject * InObject)
```

AST · строки 449–484

```
451 Объявляет — FString ToolTipString;
452 Если (const AActor* ObjectAsActor = Cast<AActor>(InObject))
454   Обновляет ToolTipString операцией += с LOCTEXT("ToolTipActorLabel", "Actor").ToString()
455   Обновляет ToolTipString операцией += с TEXT(": ")
456   Обновляет ToolTipString операцией += с ObjectAsActor->GetActorLabel()
458 Иначе
460   Обновляет ToolTipString операцией += с LOCTEXT("ToolTipAssetLabel", "Asset").ToString()
461   Обновляет ToolTipString операцией += с TEXT(": ")
462   Обновляет ToolTipString операцией += с InObject->GetName()
464   Объявляет — FCollectionManagerModule& CollectionManagerModule = FCollectionManagerModule::GetModule();
466   Объявляет — TArray<TSharedPtr<ICollectionContainer>> CollectionContainers;
467   Вызывает CollectionManagerModule.Get().GetVisibleCollectionContainers(CollectionContainers)
469   Перебор — for (const TSharedPtr<ICollectionContainer>& CollectionContainer : CollectionContainers)
471     Объявляет — const FString CollectionNames = CollectionContainer->GetCollectionsStringForObject(FSoftObjectPath(InObject), ECollectionShareType::CST_All);
472     Если (!CollectionNames.IsEmpty())
474       Обновляет ToolTipString операцией += с TEXT("\n")
476       Обновляет ToolTipString операцией += с CollectionContainer->GetCollectionSource()->GetTitle().ToString()
477       Обновляет ToolTipString операцией += с TEXT(": ")
478       Обновляет ToolTipString операцией += с CollectionNames
483 Возвращает FText::FromString(ToolTipString)
```

<a id="sym-1134441"></a>

## FAssetEditorToolkit::GetEditorModeManager

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 486 · function

```
FEditorModeTools & FAssetEditorToolkit::GetEditorModeManager() const
```

Границы Ctags · строки 486–495

```
488 Если (IsWorldCentricAssetEditor() && IsHosted())
490   Возвращает GetToolkitHost()->GetEditorModeManager()
493 Вызывает check(EditorModeManager.IsValid())
494 Возвращает *EditorModeManager.Get()
```

<a id="sym-1134442"></a>

## FAssetEditorToolkit::GetObjectsCurrentlyBeingEdited

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 497 · function

```
const TArray<UObject * > * FAssetEditorToolkit::GetObjectsCurrentlyBeingEdited() const
```

AST · строки 497–500

```
499 Возвращает &ObjectPtrDecay(EditingObjects)
```

<a id="sym-1134443"></a>

## FAssetEditorToolkit::GetEditorName

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 502 · function

```
FName FAssetEditorToolkit::GetEditorName() const
```

Возвращает результат GetToolkitFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает GetToolkitFName()
```

<a id="sym-1134444"></a>

## FAssetEditorToolkit::FocusWindow

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 507 · function

```
void FAssetEditorToolkit::FocusWindow(UObject * ObjectToFocusOn)
```

Передаёт управление BringToolkitToFront без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 507–510

```
509 Вызывает BringToolkitToFront()
```

<a id="sym-1134445"></a>

## FAssetEditorToolkit::OnRequestClose

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 512 · function

```
bool FAssetEditorToolkit::OnRequestClose(EAssetEditorCloseReason)
```

AST с фрагментами · строки 512–517

```
514 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return OnRequestClose();
516 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1134446"></a>

## FAssetEditorToolkit::CloseWindow

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 519 · function

```
bool FAssetEditorToolkit::CloseWindow()
```

Возвращает результат CloseWindow с аргументами EAssetEditorCloseReason::AssetEditorHostClosed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–523

```
522 Возвращает CloseWindow(EAssetEditorCloseReason::AssetEditorHostClosed)
```

<a id="sym-1134447"></a>

## FAssetEditorToolkit::CloseWindow

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 525 · function

```
bool FAssetEditorToolkit::CloseWindow(EAssetEditorCloseReason InCloseReason)
```

AST · строки 525–541

```
527 Если (DoesSharedInstanceExist() && OnRequestClose(InCloseReason))
530   Если (TSharedPtr<SStandaloneAssetEditorToolkitHost> StandaloneHostPtr = StandaloneHost.Pin())
532     Вызывает StandaloneHostPtr->UnbindEditorCloseRequestFromHostTab()
535   Вызывает OnClose()
538   Вызывает FToolkitManager::Get().CloseToolkit( AsShared() )
540 Возвращает true
```

<a id="sym-1134448"></a>

## FAssetEditorToolkit::InvokeTab

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 543 · function

```
void FAssetEditorToolkit::InvokeTab(const FTabId & TabId)
```

AST · строки 543–546

```
545 Вызывает GetTabManager()->TryInvokeTab(TabId)
```

<a id="sym-1134449"></a>

## FAssetEditorToolkit::GetAssociatedTabManager

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 548 · function

```
TSharedPtr<class FTabManager> FAssetEditorToolkit::GetAssociatedTabManager()
```

AST · строки 548–551

```
550 Возвращает TabManager
```

<a id="sym-1134450"></a>

## FAssetEditorToolkit::GetLastActivationTime

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 553 · function

```
double FAssetEditorToolkit::GetLastActivationTime()
```

AST · строки 553–567

```
555 Объявляет — double MostRecentTime = 0.0;
557 Если (TabManager.IsValid())
559   Объявляет — TSharedPtr<SDockTab> OwnerTab = TabManager->GetOwnerTab();
560   Если (OwnerTab.IsValid())
562     Записывает в MostRecentTime значение OwnerTab->GetLastActivationTime()
566 Возвращает MostRecentTime
```

<a id="sym-1134451"></a>

## FAssetEditorToolkit::GetPreviousWorldCentricToolkitHost

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 569 · function

```
TSharedPtr<IToolkitHost> FAssetEditorToolkit::GetPreviousWorldCentricToolkitHost()
```

Возвращает результат PreviousWorldCentricToolkitHost.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–572

```
571 Возвращает PreviousWorldCentricToolkitHost.Pin()
```

<a id="sym-1134452"></a>

## FAssetEditorToolkit::SetPreviousWorldCentricToolkitHostForNewAssetEditor

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 575 · function

```
void FAssetEditorToolkit::SetPreviousWorldCentricToolkitHostForNewAssetEditor(TSharedRef<IToolkitHost> ToolkitHost)
```

Выполняет присваивание PreviousWorldCentricToolkitHostForNewAssetEditor из ToolkitHost. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 575–578

```
577 Записывает в PreviousWorldCentricToolkitHostForNewAssetEditor значение ToolkitHost
```

<a id="sym-1134453"></a>

## FAssetEditorToolkit::GetEditingObject

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 581 · function

```
UObject * FAssetEditorToolkit::GetEditingObject() const
```

AST · строки 581–585

```
583 Вызывает check( EditingObjects.Num() == 1 )
584 Возвращает EditingObjects[ 0 ]
```

<a id="sym-1134454"></a>

## FAssetEditorToolkit::GetEditingObjects

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 588 · function

```
const TArray<UObject * > & FAssetEditorToolkit::GetEditingObjects() const
```

Границы Ctags · строки 588–592

```
590 Вызывает check( EditingObjects.Num() > 0 )
591 Возвращает ObjectPtrDecay(EditingObjects)
```

<a id="sym-1134455"></a>

## FAssetEditorToolkit::GetEditingObjectPtrs

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 594 · function

```
TArray<TObjectPtr<UObject>> & FAssetEditorToolkit::GetEditingObjectPtrs()
```

Границы Ctags · строки 594–598

```
596 Вызывает check(EditingObjects.Num() > 0)
597 Возвращает EditingObjects
```

<a id="sym-1134456"></a>

## FAssetEditorToolkit::GetSaveableObjects

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 600 · function

```
void FAssetEditorToolkit::GetSaveableObjects(TArray<UObject * > & OutObjects) const
```

AST · строки 600–615

```
602 Перебор — for (const TObjectPtr<UObject>& Object : EditingObjects)
606   Цикл — for (UObject* TestObject = Object; TestObject != nullptr; TestObject = TestObject->GetOuter())
608     Если (TestObject->IsAsset())
610       Вызывает OutObjects.AddUnique(TestObject)
611       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1134457"></a>

## FAssetEditorToolkit::AddEditingObject

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 618 · function

```
void FAssetEditorToolkit::AddEditingObject(UObject * Object)
```

AST · строки 618–628

```
621 Если (EditingObjects.Contains(Object))
623   Завершает вызов без значения
626 Вызывает EditingObjects.Add(Object)
627 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->NotifyAssetOpened( Object, this )
```

<a id="sym-1134458"></a>

## FAssetEditorToolkit::RemoveEditingObject

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 631 · function

```
void FAssetEditorToolkit::RemoveEditingObject(UObject * Object)
```

AST · строки 631–635

```
633 Вызывает EditingObjects.Remove(Object)
634 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->NotifyAssetClosed( Object, this )
```

<a id="sym-1134459"></a>

## FAssetEditorToolkit::CanSaveAsset_Internal

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 637 · function

```
bool FAssetEditorToolkit::CanSaveAsset_Internal() const
```

AST · строки 637–645

```
639 Если (GetOpenMethod() != EAssetOpenMethod::Edit)
641   Возвращает false
644 Возвращает CanSaveAsset()
```

<a id="sym-1134460"></a>

## FAssetEditorToolkit::IsSaveAssetVisible

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 647 · function

```
bool FAssetEditorToolkit::IsSaveAssetVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 647–650

```
649 Возвращает true
```

<a id="sym-1134461"></a>

## FAssetEditorToolkit::SaveAsset_Execute

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 652 · function

```
void FAssetEditorToolkit::SaveAsset_Execute()
```

AST · строки 652–689

```
654 Если (EditingObjects.Num() == 0)
656   Завершает вызов без значения
659 Объявляет — TArray<UObject*> ObjectsToSave;
660 Вызывает GetSaveableObjects(ObjectsToSave)
662 Если (ObjectsToSave.Num() == 0)
664   Завершает вызов без значения
667 Объявляет — TArray<UObject*> SavedObjects;
668 Вызывает SavedObjects.Reserve(ObjectsToSave.Num())
670 Объявляет — TArray<UPackage*> PackagesToSave;
672 Перебор — for (UObject* Object : ObjectsToSave)
674   Если ((Object == nullptr) || !Object->IsAsset())
677     Вызывает UE_LOGF(LogAssetEditorToolkit, Log, "Invalid object to save: %ls", (Object != nullptr) ? *Object->GetFullName() : TEXT("Null Object"))
679   Иначе
681     Вызывает PackagesToSave.Add(Object->GetOutermost())
682     Вызывает SavedObjects.Add(Object)
686 Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirtyOnAssetSave, /*bPromptToSave=*/ false)
688 Вызывает OnAssetsSaved(SavedObjects)
```

<a id="sym-1134462"></a>

## FAssetEditorToolkit::CanSaveAssetAs_Internal

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 691 · function

```
bool FAssetEditorToolkit::CanSaveAssetAs_Internal() const
```

AST · строки 691–699

```
693 Если (GetOpenMethod() != EAssetOpenMethod::Edit)
695   Возвращает false
698 Возвращает CanSaveAssetAs()
```

<a id="sym-1134463"></a>

## FAssetEditorToolkit::IsSaveAssetAsVisible

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 701 · function

```
bool FAssetEditorToolkit::IsSaveAssetAsVisible() const
```

Возвращает результат IsActuallyAnAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 701–704

```
703 Возвращает IsActuallyAnAsset()
```

<a id="sym-1134464"></a>

## FAssetEditorToolkit::SaveAssetAs_Execute

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 706 · function

```
void FAssetEditorToolkit::SaveAssetAs_Execute()
```

AST · строки 706–778

```
708 Если (EditingObjects.Num() == 0)
710   Завершает вызов без значения
713 Объявляет — TSharedPtr<IToolkitHost> MyToolkitHost = ToolkitHost.Pin();
715 Если (!MyToolkitHost.IsValid())
717   Завершает вызов без значения
721 Объявляет — TArray<UObject*> ObjectsToSave;
722 Вызывает GetSaveableObjects(ObjectsToSave)
724 Если (ObjectsToSave.Num() == 0)
726   Завершает вызов без значения
730 Объявляет — TArray<UObject*> SavedObjects;
731 Вызывает FEditorFileUtils::SaveAssetsAs(ObjectsToSave, SavedObjects)
733 Если (SavedObjects.Num() == 0)
735   Завершает вызов без значения
739 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
754 Объявляет — TArray<UObject*> ObjectsToReopen;
755 Перебор — for (auto Object : EditingObjects)
757   Если (Object->IsAsset() && !ObjectsToSave.Contains(Object))
759     Вызывает ObjectsToReopen.Add(Object)
762 Перебор — for (auto Object : SavedObjects)
764   Если (ShouldReopenEditorForSavedAsset(Object))
766     Вызывает ObjectsToReopen.AddUnique(Object)
769 Перебор — for (auto Object : EditingObjects)
771   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(Object)
772   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->NotifyAssetClosed(Object, this)
774 Вызывает AssetEditorSubsystem->OpenEditorForAssets_Advanced(ObjectsToReopen, ToolkitMode, MyToolkitHost.ToSharedRef())
777 Вызывает OnAssetsSavedAs(SavedObjects)
```

<a id="sym-1134465"></a>

## FAssetEditorToolkit::GetDefaultTabIcon

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 781 · function

```
const FSlateBrush * FAssetEditorToolkit::GetDefaultTabIcon() const
```

AST · строки 781–818

```
783 Если (EditingObjects.Num() == 0)
785   Возвращает nullptr
788 Объявляет — const FSlateBrush* IconBrush = nullptr;
790 Перебор — for (UObject* Object : EditingObjects)
792   Если (Object)
794     Объявляет — UClass* IconClass = Object->GetClass();
796     Если (IconClass->IsChildOf<UBlueprint>())
798       Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(Object);
799       Записывает в IconClass значение Blueprint->GeneratedClass
803     Объявляет — const FSlateBrush* ThisAssetBrush = FSlateIconFinder::FindIconBrushForClass(IconClass);
804     Если (ThisAssetBrush != nullptr)
806       Записывает в IconBrush значение ThisAssetBrush
807       Выходит из ближайшего цикла или switch — break;
812 Если (!IconBrush)
814   Записывает в IconBrush значение FAppStyle::GetBrush(TEXT("ClassIcon.Default"))
814   Операция — ;
817 Возвращает IconBrush
```

<a id="sym-1134466"></a>

## FAssetEditorToolkit::GetDefaultTabColor

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 820 · function

```
FLinearColor FAssetEditorToolkit::GetDefaultTabColor() const
```

AST · строки 820–844

```
822 Объявляет — FLinearColor TabColor = FLinearColor::White;
823 Если (EditingObjects.Num() == 0 || !GetDefault<UEditorStyleSettings>()->bEnableColorizedEditorTabs)
825   Возвращает TabColor
828 Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
829 Объявляет — IAssetTools& AssetTools = AssetToolsModule.Get();
830 Цикл — for (auto ObjectIt = EditingObjects.CreateConstIterator(); ObjectIt; ++ObjectIt)
832   Объявляет — TWeakPtr<IAssetTypeActions> AssetTypeActions = AssetTools.GetAssetTypeActionsForClass((*ObjectIt)->GetClass());
833   Если (AssetTypeActions.IsValid())
835     Объявляет — const FLinearColor ThisAssetColor = AssetTypeActions.Pin()->GetTypeColor();
836     Если (ThisAssetColor != FLinearColor::Transparent)
838       Возвращает ThisAssetColor
843 Возвращает TabColor
```

<a id="sym-1134467"></a>

## FAssetEditorToolkit::CreateEditorModeManager

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 846 · function

```
void FAssetEditorToolkit::CreateEditorModeManager()
```

AST · строки 846–849

```
848 Записывает в EditorModeManager значение MakeShared<FEditorModeTools>()
```

<a id="sym-1134468"></a>

## FAssetEditorToolkit::MapToolkitCommands

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 851 · function

```
void FAssetEditorToolkit::MapToolkitCommands()
```

AST · строки 851–900

```
853 Вызывает ToolkitCommands->MapAction( FAssetEditorCommonCommands::Get().SaveAsset, FExecuteAction::CreateSP(this, &FAssetEditorToolkit::SaveAsset_Execute), FCanExecuteAction::CreateSP(this, &FAssetEditorToolkit::CanSaveAsset_Internal), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FAssetEditorToolkit::IsSaveAssetVisible))
860 Вызывает ToolkitCommands->MapAction( FAssetEditorCommonCommands::Get().SaveAssetAs, FExecuteAction::CreateSP(this, &FAssetEditorToolkit::SaveAssetAs_Execute), FCanExecuteAction::CreateSP(this, &FAssetEditorToolkit::CanSaveAssetAs_Internal), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FAssetEditorToolkit::IsSaveAssetAsVisible))
867 Вызывает ToolkitCommands->MapAction( FGlobalEditorCommonCommands::Get().FindInContentBrowser, FExecuteAction::CreateSP(this, &FAssetEditorToolkit::FindInContentBrowser_Execute), FCanExecuteAction::CreateSP(this, &FAssetEditorToolkit::CanFindInContentBrowser), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FAssetEditorToolkit::IsFindInContentBrowserButtonVisible))
874 Вызывает ToolkitCommands->MapAction( FGlobalEditorCommonCommands::Get().OpenDocumentation, FExecuteAction::CreateSP(this, &FAssetEditorToolkit::BrowseDocumentation_Execute))
878 Вызывает ToolkitCommands->MapAction( FAssetEditorCommonCommands::Get().ReimportAsset, FExecuteAction::CreateSP(this, &FAssetEditorToolkit::Reimport_Execute), FCanExecuteAction::CreateSP(this, &FAssetEditorToolkit::CanReimport_Internal))
883 Вызывает FGlobalEditorCommonCommands::MapActions(ToolkitCommands)
885 Если (IsWorldCentricAssetEditor())
887   Вызывает ToolkitCommands->MapAction( FAssetEditorCommonCommands::Get().SwitchToStandaloneEditor, FExecuteAction::CreateStatic(&FAssetEditorToolkit::SwitchToStandaloneEditor_Execute, TWeakPtr< FAssetEditorToolkit >(AsShared())))
891 Иначе
893   Если (GetPreviousWorldCentricToolkitHost().IsValid())
895     Вызывает ToolkitCommands->MapAction( FAssetEditorCommonCommands::Get().SwitchToWorldCentricEditor, FExecuteAction::CreateStatic(&FAssetEditorToolkit::SwitchToWorldCentricEditor_Execute, TWeakPtr< FAssetEditorToolkit >(AsShared())))
```

<a id="sym-1134469"></a>

## FAssetEditorToolkit::RestoreFromLayout

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 902 · function

```
void FAssetEditorToolkit::RestoreFromLayout(const TSharedRef<FTabManager::FLayout> & NewLayout,bool bLoadUserLayout)
```

AST · строки 902–925

```
904 Объявляет — TSharedPtr< class SStandaloneAssetEditorToolkitHost > HostWidget = StandaloneHost.Pin();
905 Если (HostWidget.IsValid())
908   Вызывает FLayoutSaveRestore::SaveToConfig(LayoutIni, TabManager->PersistLayout())
910   Объявляет — TSharedRef<FTabManager::FLayout> UserConfiguredNewLayout = NewLayout;
911   Если (bLoadUserLayout)
914     Записывает в UserConfiguredNewLayout значение FLayoutSaveRestore::LoadFromConfig(LayoutIni, NewLayout)
917   Перебор — for (TSharedPtr<FLayoutExtender> LayoutExtender : LayoutExtenders)
919     Вызывает NewLayout->ProcessExtensions(*LayoutExtender)
923   Вызывает HostWidget->RestoreFromLayout(UserConfiguredNewLayout)
```

<a id="sym-1134470"></a>

## FAssetEditorToolkit::OnBuildViewportInteractions

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 927 · function

```
void FAssetEditorToolkit::OnBuildViewportInteractions(UViewportInteractionsBehaviorSource * Source)
```

AST · строки 927–932

```
929 Вызывает UE::Editor::ViewportInteractions::AddDefaultCameraMovementInteractions(Source)
931 Вызывает Source->AddInteraction<UViewportLegacyClickInteraction>()
```

<a id="sym-1134471"></a>

## FAssetEditorToolkit::GetAssetEditorModeManager

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 934 · function

```
FAssetEditorModeManager * FAssetEditorToolkit::GetAssetEditorModeManager() const
```

AST с фрагментами · строки 934–939

```
936 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return AssetEditorModeManager;
938 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1134472"></a>

## FAssetEditorToolkit::SetAssetEditorModeManager

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 941 · function

```
void FAssetEditorToolkit::SetAssetEditorModeManager(FAssetEditorModeManager * InModeManager)
```

AST с фрагментами · строки 941–954

```
943 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AssetEditorModeManager = InModeManager;
945 Если (AssetEditorModeManager && !AssetEditorModeManager->DoesSharedInstanceExist())
947   Записывает в EditorModeManager значение MakeShareable(AssetEditorModeManager)
949 Иначе
951   Записывает в EditorModeManager значение AssetEditorModeManager->AsShared()
953 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1134473"></a>

## FAssetEditorToolkit::OnViewportDrop

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 956 · function

```
FReply FAssetEditorToolkit::OnViewportDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 956–959

```
958 Возвращает FReply::Unhandled()
```

<a id="sym-1134474"></a>

## FAssetEditorToolkit::OnExtendTabContextMenu

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 961 · function

```
void FAssetEditorToolkit::OnExtendTabContextMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 961–976

```
963 Вызывает InMenuBuilder.BeginSection("DockingTabAssetOptions", LOCTEXT("AssetTabSection", "Assets"))
965 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("BrowseAssetInContentBrowser", "Browse to Asset"), LOCTEXT("BrowseAssetInContentBrowserTooltip", "Browse to asset in content browser"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.BrowseContent"), FUIAction( FExecuteAction::CreateSP(this, &FAssetEditorToolkit::OnBrowseAssetInContentBrowser), FCanExecuteAction::CreateSP(this, &FAssetEditorToolkit::OnCanBrowseAssetInContentBrowser) ) )
975 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1134475"></a>

## FAssetEditorToolkit::OnCanBrowseAssetInContentBrowser

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 978 · function

```
bool FAssetEditorToolkit::OnCanBrowseAssetInContentBrowser() const
```

AST · строки 978–989

```
980 Перебор — for (const TObjectPtr<UObject>& EditingObject : EditingObjects)
982   Если (EditingObject && EditingObject->IsAsset())
984     Возвращает true
988 Возвращает false
```

<a id="sym-1134476"></a>

## FAssetEditorToolkit::OnBrowseAssetInContentBrowser

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 991 · function

```
void FAssetEditorToolkit::OnBrowseAssetInContentBrowser()
```

AST · строки 991–1000

```
993 Если (HasEditingObject())
995   Если (const FContentBrowserModule* ContentBrowserModule = FModuleManager::GetModulePtr<FContentBrowserModule>("ContentBrowser"))
997     Вызывает ContentBrowserModule->Get().SyncBrowserToAssets(EditingObjects)
```

<a id="sym-1134477"></a>

## FAssetEditorToolkit::RemoveEditingAsset

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1002 · function

```
void FAssetEditorToolkit::RemoveEditingAsset(UObject * Asset)
```

AST · строки 1002–1013

```
1005 Если (EditingObjects.Num() == 1 && EditingObjects.Contains(Asset))
1007   Вызывает CloseWindow(EAssetEditorCloseReason::AssetUnloadingOrInvalid)
1009 Иначе
1011   Вызывает RemoveEditingObject(Asset)
```

<a id="sym-1134478"></a>

## FAssetEditorToolkit::SwitchToStandaloneEditor_Execute

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1015 · function

```
void FAssetEditorToolkit::SwitchToStandaloneEditor_Execute(TWeakPtr<FAssetEditorToolkit> ThisToolkitWeakRef)
```

AST · строки 1015–1059

```
1022 Объявляет — TArray< FWeakObjectPtr > ObjectsToEditStandaloneWeak;
1023 Объявляет — TSharedPtr< IToolkitHost > PreviousWorldCentricToolkitHost;
1025 Объявляет — TSharedRef< FAssetEditorToolkit > ThisToolkit = ThisToolkitWeakRef.Pin().ToSharedRef();
1026 Вызывает check( ThisToolkit->IsWorldCentricAssetEditor() )
1027 Записывает в PreviousWorldCentricToolkitHost значение ThisToolkit->GetToolkitHost()
1029 Объявляет — const auto& EditingObjects = *ThisToolkit->GetObjectsCurrentlyBeingEdited();
1031 Цикл — for( auto ObjectIter = EditingObjects.CreateConstIterator(); ObjectIter; ++ObjectIter )
1033   Вызывает ObjectsToEditStandaloneWeak.Add( *ObjectIter )
1036 Вызывает FToolkitManager::Get().CloseToolkit( ThisToolkit )
1040 Вызывает ensure( ThisToolkit.IsUnique() )
1044 Объявляет — TArray< UObject* > ObjectsToEdit;
1046 Цикл — for( auto ObjectPtrItr = ObjectsToEditStandaloneWeak.CreateIterator(); ObjectPtrItr; ++ObjectPtrItr )
1048   Объявляет — const auto WeakObjectPtr = *ObjectPtrItr;
1049   Если ( WeakObjectPtr.IsValid() )
1051     Вызывает ObjectsToEdit.Add( WeakObjectPtr.Get() )
1055 Если ( ObjectsToEdit.Num() > 0 )
1057   Вызывает ensure( GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets_Advanced( ObjectsToEdit, EToolkitMode::Standalone, PreviousWorldCentricToolkitHost.ToSharedRef() ) )
```

<a id="sym-1134479"></a>

## FAssetEditorToolkit::SwitchToWorldCentricEditor_Execute

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1062 · function

```
void FAssetEditorToolkit::SwitchToWorldCentricEditor_Execute(TWeakPtr<FAssetEditorToolkit> ThisToolkitWeakRef)
```

AST · строки 1062–1107

```
1071 Объявляет — TArray< FWeakObjectPtr > ObjectToEditWorldCentricWeak;
1072 Объявляет — TSharedPtr< IToolkitHost > WorldCentricLevelEditor;
1074 Объявляет — TSharedRef< FAssetEditorToolkit > ThisToolkit = ThisToolkitWeakRef.Pin().ToSharedRef();
1075 Объявляет — const auto& EditingObjects = *ThisToolkit->GetObjectsCurrentlyBeingEdited();
1077 Цикл — for( auto ObjectIter = EditingObjects.CreateConstIterator(); ObjectIter; ++ObjectIter )
1079   Вызывает ObjectToEditWorldCentricWeak.Add( *ObjectIter )
1082 Вызывает check( !ThisToolkit->IsWorldCentricAssetEditor() )
1083 Записывает в WorldCentricLevelEditor значение ThisToolkit->GetPreviousWorldCentricToolkitHost()
1085 Вызывает FToolkitManager::Get().CloseToolkit( ThisToolkit )
1089 Вызывает ensure( ThisToolkit.IsUnique() )
1093 Объявляет — TArray< UObject* > ObjectsToEdit;
1094 Цикл — for( auto ObjectPtrItr = ObjectToEditWorldCentricWeak.CreateIterator(); ObjectPtrItr; ++ObjectPtrItr )
1096   Объявляет — const auto WeakObjectPtr = *ObjectPtrItr;
1097   Если ( WeakObjectPtr.IsValid() )
1099     Вызывает ObjectsToEdit.Add( WeakObjectPtr.Get() )
1103 Если ( ObjectsToEdit.Num() > 0 )
1105   Вызывает ensure( GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets_Advanced( ObjectsToEdit, EToolkitMode::WorldCentric, WorldCentricLevelEditor ) )
```

<a id="sym-1134480"></a>

## FAssetEditorToolkit::GetVisibilityWhileAssetCompiling

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1111 · function

```
EVisibility FAssetEditorToolkit::GetVisibilityWhileAssetCompiling() const
```

AST · строки 1111–1117

```
1116 Возвращает EVisibility::Collapsed
```

<a id="sym-1134481"></a>

## FAssetEditorToolkit::FindInContentBrowser_Execute

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1119 · function

```
void FAssetEditorToolkit::FindInContentBrowser_Execute()
```

AST · строки 1119–1128

```
1121 Объявляет — TArray< UObject* > ObjectsToSyncTo;
1122 Вызывает GetSaveableObjects(ObjectsToSyncTo)
1124 Если (ObjectsToSyncTo.Num() > 0)
1126   Вызывает GEditor->SyncBrowserToObjects( ObjectsToSyncTo )
```

<a id="sym-1134482"></a>

## FAssetEditorToolkit::BrowseDocumentation_Execute

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1130 · function

```
void FAssetEditorToolkit::BrowseDocumentation_Execute() const
```

AST · строки 1130–1133

```
1132 Вызывает IDocumentation::Get()->Open(GetDocumentationLink(), FDocumentationSourceInfo(TEXT("help_menu_asset")))
```

<a id="sym-1134483"></a>

## FAssetEditorToolkit::GetDocumentationLink

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1135 · function

```
FString FAssetEditorToolkit::GetDocumentationLink() const
```

AST · строки 1135–1138

```
1137 Возвращает FString(TEXT("%ROOT%"))
```

<a id="sym-1134484"></a>

## FAssetEditorToolkit::CanReimport

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1140 · function

```
bool FAssetEditorToolkit::CanReimport() const
```

AST · строки 1140–1151

```
1142 Цикл — for( auto ObjectIter = EditingObjects.CreateConstIterator(); ObjectIter; ++ObjectIter )
1144   Объявляет — auto EditingObject = *ObjectIter;
1145   Если ( CanReimport( EditingObject ) )
1147     Возвращает true
1150 Возвращает false
```

<a id="sym-1134485"></a>

## FAssetEditorToolkit::CanReimport_Internal

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1153 · function

```
bool FAssetEditorToolkit::CanReimport_Internal() const
```

AST · строки 1153–1161

```
1155 Если (GetOpenMethod() != EAssetOpenMethod::Edit)
1157   Возвращает false
1160 Возвращает CanReimport()
```

<a id="sym-1134486"></a>

## FAssetEditorToolkit::CanReimport

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1163 · function

```
bool FAssetEditorToolkit::CanReimport(UObject * EditingObject) const
```

AST · строки 1163–1183

```
1166 Если ( EditingObject != NULL && EditingObject->IsAsset() )
1169   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
1170   Объявляет — UClass* EditingClass = EditingObject->GetClass();
1171   Объявляет — auto AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(EditingClass).Pin();
1172   Если (!AssetTypeActions.IsValid() || !AssetTypeActions->IsImportedAsset())
1174     Возвращает false
1177   Если ( FReimportManager::Instance()->CanReimport( EditingObject ) )
1179     Возвращает true
1182 Возвращает false
```

<a id="sym-1134487"></a>

## FAssetEditorToolkit::Reimport_Execute

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1186 · function

```
void FAssetEditorToolkit::Reimport_Execute()
```

AST · строки 1186–1196

```
1188 Если ( ensure( EditingObjects.Num() > 0 ) )
1190   Цикл — for( auto ObjectIter = EditingObjects.CreateConstIterator(); ObjectIter; ++ObjectIter )
1192     Объявляет — const auto EditingObject = *ObjectIter;
1193     Вызывает Reimport_Execute( EditingObject )
```

<a id="sym-1134488"></a>

## FAssetEditorToolkit::Reimport_Execute

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1199 · function

```
void FAssetEditorToolkit::Reimport_Execute(UObject * EditingObject)
```

AST · строки 1199–1207

```
1202 Если ( EditingObject != NULL && EditingObject->IsAsset() )
1205   Вызывает FReimportManager::Instance()->Reimport(EditingObject, ShouldPromptForNewFilesOnReload(*EditingObject))
```

<a id="sym-1134489"></a>

## FAssetEditorToolkit::ShouldPromptForNewFilesOnReload

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1209 · function

```
bool FAssetEditorToolkit::ShouldPromptForNewFilesOnReload(const UObject & EditingObject) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1209–1212

```
1211 Возвращает true
```

<a id="sym-1134490"></a>

## FAssetEditorToolkit::FillDefaultFileMenuOpenCommands

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1214 · function

```
void FAssetEditorToolkit::FillDefaultFileMenuOpenCommands(FToolMenuSection & InSection)
```

AST · строки 1214–1217

```
1216 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CreateRecentAssetsMenuForEditor(this, InSection)
```

<a id="sym-1134491"></a>

## FAssetEditorToolkit::FillDefaultFileMenuCommands

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1219 · function

```
void FAssetEditorToolkit::FillDefaultFileMenuCommands(FToolMenuSection & InSection)
```

AST · строки 1219–1247

```
1221 Объявляет — const FToolMenuInsert InsertPosition(NAME_None, EToolMenuInsertType::First);
1223 Если (UAssetEditorToolkitMenuContext* Context = InSection.FindContext<UAssetEditorToolkitMenuContext>())
1225   Записывает в InSection.AddMenuEntry(FAssetEditorCommonCommands::Get().SaveAsset, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.SaveAsset")).InsertPosition значение InsertPosition
1226   Записывает в InSection.AddMenuEntry(FAssetEditorCommonCommands::Get().SaveAssetAs, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.SaveAssetAs")).InsertPosition значение InsertPosition
1229 Если ( IsWorldCentricAssetEditor() )
1233   Записывает в InSection.AddMenuEntry( FAssetEditorCommonCommands::Get().SwitchToStandaloneEditor ).InsertPosition значение InsertPosition
1233   Операция — ;
1235 Иначе
1237   Если ( GetPreviousWorldCentricToolkitHost().IsValid() )
1240     Ветка препроцессора — #if 0
1242       Записывает в InSection.AddMenuEntry( FAssetEditorCommonCommands::Get().SwitchToWorldCentricEditor ).InsertPosition значение InsertPosition
1242       Операция — ;
```

<a id="sym-1134492"></a>

## FAssetEditorToolkit::FillDefaultAssetMenuCommands

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1250 · function

```
void FAssetEditorToolkit::FillDefaultAssetMenuCommands(FToolMenuSection & InSection)
```

AST · строки 1250–1282

```
1252 Вызывает InSection.AddMenuEntry(FGlobalEditorCommonCommands::Get().FindInContentBrowser, LOCTEXT("FindInContentBrowser", "Find in Content Browser..."))
1255 Если ( IsActuallyAnAsset() )
1257   Объявляет — FName ReimportEntryName = TEXT("Reimport");
1258   Объявляет — int32 MenuEntryCount = 0;
1260   Цикл — for( auto ObjectIter = EditingObjects.CreateConstIterator(); ObjectIter; ++ObjectIter )
1262     Объявляет — const auto EditingObject = *ObjectIter;
1263     Если ( EditingObject != NULL && EditingObject->IsAsset() )
1265       Если ( CanReimport( EditingObject ) )
1267         Объявляет — FFormatNamedArguments LabelArguments;
1268         Вызывает LabelArguments.Add(TEXT("Name"), FText::FromString( EditingObject->GetName() ))
1269         Объявляет — const FText LabelText = FText::Format( LOCTEXT("Reimport_Label", "Reimport {Name}..."), LabelArguments );
1270         Объявляет — FFormatNamedArguments ToolTipArguments;
1271         Вызывает ToolTipArguments.Add(TEXT("Type"), FText::FromString( EditingObject->GetClass()->GetName() ))
1272         Объявляет — const FText ToolTipText = FText::Format( LOCTEXT("Reimport_ToolTip", "Reimports this {Type}"), ToolTipArguments );
1273         Объявляет — const FName IconName = TEXT( "AssetEditor.ReimportAsset" );
1274         Объявляет — FUIAction UIAction;
1275         Вызывает UIAction.ExecuteAction.BindRaw( this, &FAssetEditorToolkit::Reimport_Execute, EditingObject.Get() )
1276         Вызывает ReimportEntryName.SetNumber(MenuEntryCount++)
1277         Вызывает InSection.AddMenuEntry( ReimportEntryName, LabelText, ToolTipText, FSlateIcon(FAppStyle::GetAppStyleSetName(), IconName), UIAction )
```

<a id="sym-1134493"></a>

## FAssetEditorToolkit::FillDefaultHelpMenuCommands

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1284 · function

```
void FAssetEditorToolkit::FillDefaultHelpMenuCommands(FToolMenuSection & InSection)
```

AST · строки 1284–1296

```
1287 Объявляет — FString DocLink = GetDocumentationLink();
1288 Если (DocLink != "%ROOT%")
1290   Объявляет — FFormatNamedArguments Args;
1291   Вызывает Args.Add(TEXT("Editor"), GetBaseToolkitName())
1293   Объявляет — const FText ToolTip = FText::Format(LOCTEXT("BrowseDocumentationTooltip", "Details on using the {Editor}"), Args);
1294   Вызывает InSection.AddMenuEntry(FGlobalEditorCommonCommands::Get().OpenDocumentation, FText::Format(LOCTEXT("AssetEditorDocumentationMenuLabel", "{Editor} Documentation"), Args), ToolTip)
```

<a id="sym-1134494"></a>

## FAssetEditorToolkit::GetToolMenuAppName

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1298 · function

```
FName FAssetEditorToolkit::GetToolMenuAppName() const
```

AST · строки 1298–1306

```
1300 Если (IsSimpleAssetEditor() && EditingObjects.Num() == 1 && EditingObjects[0])
1302   Возвращает *(EditingObjects[0]->GetClass()->GetFName().ToString() + TEXT("Editor"))
1305 Возвращает GetToolkitFName()
```

<a id="sym-1134495"></a>

## FAssetEditorToolkit::GetToolMenuName

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1308 · function

```
FName FAssetEditorToolkit::GetToolMenuName() const
```

AST · строки 1308–1311

```
1310 Возвращает *(TEXT("AssetEditor.") + GetToolMenuAppName().ToString() + TEXT(".MainMenu"))
```

<a id="sym-1134496"></a>

## FAssetEditorToolkit::GetToolMenuToolbarName

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1313 · function

```
FName FAssetEditorToolkit::GetToolMenuToolbarName() const
```

AST · строки 1313–1317

```
1315 Объявляет — FName ParentName;
1316 Возвращает GetToolMenuToolbarName(ParentName)
```

<a id="sym-1134497"></a>

## FAssetEditorToolkit::GetToolMenuToolbarName

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1319 · function

```
FName FAssetEditorToolkit::GetToolMenuToolbarName(FName & OutParentName) const
```

AST · строки 1319–1324

```
1321 Записывает в OutParentName значение DefaultAssetEditorToolBarName
1323 Возвращает *(TEXT("AssetEditor.") + GetToolMenuAppName().ToString() + TEXT(".ToolBar"))
```

<a id="sym-1134498"></a>

## FAssetEditorToolkit::RegisterDefaultToolBar

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1326 · function

```
void FAssetEditorToolkit::RegisterDefaultToolBar()
```

AST · строки 1326–1334

```
1328 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1329 Если (!ToolMenus->IsMenuRegistered(DefaultAssetEditorToolBarName))
1331   Объявляет — UToolMenu* ToolbarBuilder = ToolMenus->RegisterMenu(DefaultAssetEditorToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
1332   Объявляет — FToolMenuSection& Section = ToolbarBuilder->AddSection("Asset");
```

<a id="sym-1134499"></a>

## FAssetEditorToolkit::InitializeReadOnlyMenuProfiles

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1336 · function

```
void FAssetEditorToolkit::InitializeReadOnlyMenuProfiles()
```

AST · строки 1336–1394

```
1341 Вызывает ReadOnlyCustomization.ToolbarPermissionList.AddAllowListItem(ReadOnlyMenuProfileName, FGlobalEditorCommonCommands::Get().FindInContentBrowser->GetCommandName())
1346 Объявляет — TArray<FName> MainMenuSubmenus({"File", "Edit", "Asset", "Window", "Tools", "Help"});
1349 Перебор — for(const FName& Submenu : MainMenuSubmenus)
1351   Вызывает ReadOnlyCustomization.MainMenuPermissionList.AddAllowListItem(ReadOnlyMenuProfileName, Submenu)
1352   Вызывает ReadOnlyCustomization.MainMenuSubmenuPermissionLists.Add(Submenu, FNamePermissionList())
1356 Объявляет — FNamePermissionList& FileMenuPermissionList = ReadOnlyCustomization.MainMenuSubmenuPermissionLists.FindOrAdd("File");
1358 Вызывает FileMenuPermissionList.AddDenyListItem(ReadOnlyMenuProfileName, FAssetEditorCommonCommands::Get().SaveAsset->GetCommandName())
1359 Вызывает FileMenuPermissionList.AddDenyListItem(ReadOnlyMenuProfileName, FAssetEditorCommonCommands::Get().SaveAssetAs->GetCommandName())
1363 Объявляет — FNamePermissionList& AssetMenuPermissionList = ReadOnlyCustomization.MainMenuSubmenuPermissionLists.FindOrAdd("Asset");
1365 Объявляет — FName ReimportEntryName = TEXT("Reimport");
1366 Объявляет — int32 MenuEntryCount = 0;
1368 Цикл — for( auto ObjectIter = EditingObjects.CreateConstIterator(); ObjectIter; ++ObjectIter )
1370   Вызывает ReimportEntryName.SetNumber(MenuEntryCount++)
1371   Вызывает AssetMenuPermissionList.AddDenyListItem(ReadOnlyMenuProfileName, ReimportEntryName)
1375 Вызывает SetupReadOnlyMenuProfiles(ReadOnlyCustomization)
1378 Объявляет — FToolMenuProfile* MainMenuProfile = UToolMenus::Get()->AddRuntimeMenuProfile(GetToolMenuName(), ReadOnlyMenuProfileName);
1379 Объявляет — FToolMenuProfile* ToolbarProfile = UToolMenus::Get()->AddRuntimeMenuProfile(GetToolMenuToolbarName(), ReadOnlyMenuProfileName);
1380 Объявляет — FToolMenuProfile* CommonActionsToolbarProfile = UToolMenus::Get()->AddRuntimeMenuProfile("AssetEditorToolbar.CommonActions", ReadOnlyMenuProfileName);
1382 Записывает в MainMenuProfile->MenuPermissions значение ReadOnlyCustomization.MainMenuPermissionList
1383 Записывает в ToolbarProfile->MenuPermissions значение ReadOnlyCustomization.ToolbarPermissionList
1384 Записывает в CommonActionsToolbarProfile->MenuPermissions значение ReadOnlyCustomization.ToolbarPermissionList
1386 Перебор — for(const FName& Submenu : MainMenuSubmenus)
1388   Объявляет — const FName SubmenuName = *(GetToolMenuName().ToString() + TEXT(".") + Submenu.ToString());
1390   Объявляет — FToolMenuProfile* SubmenuProfile = UToolMenus::Get()->AddRuntimeMenuProfile(SubmenuName, ReadOnlyMenuProfileName);
1391   Записывает в SubmenuProfile->MenuPermissions значение ReadOnlyCustomization.MainMenuSubmenuPermissionLists[Submenu]
```

<a id="sym-1134500"></a>

## FAssetEditorToolkit::InitToolMenuContext

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1396 · function

```
void FAssetEditorToolkit::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 1396–1412

```
1398 Объявляет — UAssetEditorToolkitMenuContext* ToolkitMenuContext = MenuContext.FindContext<UAssetEditorToolkitMenuContext>();
1400 Если (!ToolkitMenuContext || !ToolkitMenuContext->Toolkit.IsValid())
1402   Завершает вызов без значения
1406 Если (ToolkitMenuContext->Toolkit.Pin()->GetOpenMethod() == EAssetOpenMethod::View)
1408   Объявляет — UToolMenuProfileContext* ProfileContext = NewObject<UToolMenuProfileContext>();
1409   Вызывает ProfileContext->ActiveProfiles.Add(ReadOnlyMenuProfileName)
1410   Вызывает MenuContext.AddObject(ProfileContext)
```

<a id="sym-1134501"></a>

## FAssetEditorToolkit::GenerateCommonActionsToolbar

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1414 · function

```
UToolMenu * FAssetEditorToolkit::GenerateCommonActionsToolbar(FToolMenuContext & MenuContext)
```

AST · строки 1414–1446

```
1416 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1417 Объявляет — FName ToolBarName = "AssetEditorToolbar.CommonActions";
1419 Объявляет — UToolMenu* FoundMenu = ToolMenus->FindMenu(ToolBarName);
1421 Если (!FoundMenu || !FoundMenu->IsRegistered())
1423   Записывает в FoundMenu значение ToolMenus->RegisterMenu(ToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar)
1424   Записывает в FoundMenu->StyleName значение "AssetEditorToolbar"
1426   Объявляет — FToolMenuSection& Section = FoundMenu->AddSection("CommonActions");
1428   Вызывает Section.AddDynamicEntry("CommonActionsDynamic", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { UAssetEditorToolkitMenuContext* AssetEditorToolkitMenuContext = InSection.FindContext<UAssetEditorToolkitMenuContext>(); if (AssetEditorToolkitMenuContext) { if(TSharedPtr<FAssetEditorToolkit> AssetEditorToolkit = AssetEditorToolkitMenuContext->Toolkit.Pin()) { InSection.AddEntry(FToolMenuEntry::InitToolBarButton(FAssetEditorCommonCommands::Get().SaveAsset)); } } }))
1441   Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(FGlobalEditorCommonCommands::Get().FindInContentBrowser, LOCTEXT("FindInContentBrowserButton", "Browse")))
1442   Вызывает Section.AddSeparator(NAME_None)
1445 Возвращает ToolMenus->GenerateMenu(ToolBarName, MenuContext)
```

<a id="sym-1134502"></a>

## FAssetEditorToolkit::GenerateCommonActionsToolbar::__anon8f100a0a0202

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1429 · function

```
FAssetEditorToolkit::GenerateCommonActionsToolbar::__anon8f100a0a0202(FToolMenuSection& InSection)
```

Лямбда AST · строки 1429–1439

```
1428 Захват лямбды — [this]
1430 Объявляет — UAssetEditorToolkitMenuContext* AssetEditorToolkitMenuContext = InSection.FindContext<UAssetEditorToolkitMenuContext>();
1432 Если (AssetEditorToolkitMenuContext)
1434   Если (TSharedPtr<FAssetEditorToolkit> AssetEditorToolkit = AssetEditorToolkitMenuContext->Toolkit.Pin())
1436     Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton(FAssetEditorCommonCommands::Get().SaveAsset))
```

<a id="sym-1134503"></a>

## FAssetEditorToolkit::GenerateReadOnlyToolbar

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1448 · function

```
UToolMenu * FAssetEditorToolkit::GenerateReadOnlyToolbar(FToolMenuContext & MenuContext)
```

AST · строки 1448–1508

```
1450 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1451 Объявляет — FName ToolBarName = "AssetEditorToolbar.ReadOnly";
1453 Объявляет — UToolMenu* FoundMenu = ToolMenus->FindMenu(ToolBarName);
1455 Если (!FoundMenu || !FoundMenu->IsRegistered())
1457   Записывает в FoundMenu значение ToolMenus->RegisterMenu(ToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar)
1458   Записывает в FoundMenu->StyleName значение "AssetEditorToolbar"
1459   Объявляет — FToolMenuSection& Section = FoundMenu->AddSection("ReadOnly");
1461   Вызывает Section.AddDynamicEntry("ReadOnlyDynamic", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { // A custom widget to show the read only status of the asset editor TSharedRef<SWidget> ReadOnlyIndicatorWidget = SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(20.0f, 0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("AssetEditor.ReadOnlyBorder")) .Padding(0.0f, 0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .HeightOverride(16.0f) .WidthOverride(16.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("AssetEditor.ReadOnlyOpenable")) .ColorAndOpacity(FStyleColors::AccentBlack) ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 8.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("ReadOnlyText", "Read Only")) .ColorAndOpacity(FStyleColors::AccentBlack) ] ] ]; InSection.AddSeparator(NAME_None); InSection.AddEntry(FToolMenuEntry::InitWidget("ReadOnlyIndicatorWidget", ReadOnlyIndicatorWidget, FText::GetEmpty())); }))
1507 Возвращает ToolMenus->GenerateMenu(ToolBarName, MenuContext)
1507 Операция — ;
```

<a id="sym-1134504"></a>

## FAssetEditorToolkit::GenerateReadOnlyToolbar::__anon8f100a0a0302

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1462 · function

```
FAssetEditorToolkit::GenerateReadOnlyToolbar::__anon8f100a0a0302(FToolMenuSection& InSection)
```

Лямбда AST · строки 1462–1504

```
1461 Захват лямбды — [this]
1464 Объявляет — TSharedRef<SWidget> ReadOnlyIndicatorWidget = SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(20.0f, 0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("AssetEditor.ReadOnlyBorder")) .Padding(0.0f, 0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .HeightOverride(16.0f) .WidthOverride(16.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("AssetEditor.ReadOnlyOpenable")) .ColorAndOpacity(FStyleColors::AccentBlack) ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 8.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("ReadOnlyText", "Read Only")) .ColorAndOpacity(FStyleColors::AccentBlack) ] ] ];
1502 Вызывает InSection.AddSeparator(NAME_None)
1503 Вызывает InSection.AddEntry(FToolMenuEntry::InitWidget("ReadOnlyIndicatorWidget", ReadOnlyIndicatorWidget, FText::GetEmpty()))
```

<a id="sym-1134505"></a>

## FAssetEditorToolkit::GenerateToolbar

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1510 · function

```
void FAssetEditorToolkit::GenerateToolbar()
```

AST · строки 1510–1613

```
1512 Объявляет — TSharedPtr<FExtender> Extender = FExtender::Combine(ToolbarExtenders);
1514 Вызывает RegisterDefaultToolBar()
1516 Объявляет — FName ParentToolbarName;
1517 Объявляет — const FName ToolBarName = GetToolMenuToolbarName(ParentToolbarName);
1518 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1519 Объявляет — UToolMenu* FoundMenu = ToolMenus->FindMenu(ToolBarName);
1520 Если (!FoundMenu || !FoundMenu->IsRegistered())
1522   Записывает в FoundMenu значение ToolMenus->RegisterMenu(ToolBarName, ParentToolbarName, EMultiBoxType::SlimHorizontalToolBar)
1525 Объявляет — FToolMenuContext MenuContext(GetToolkitCommands(), Extender);
1527 Объявляет — UAssetEditorToolkitMenuContext* ToolkitMenuContext = NewObject<UAssetEditorToolkitMenuContext>(FoundMenu);
1528 Записывает в ToolkitMenuContext->Toolkit значение AsShared()
1529 Вызывает MenuContext.AddObject(ToolkitMenuContext)
1531 Вызывает InitToolMenuContext(MenuContext)
1533 Объявляет — UToolMenu* GeneratedToolbar = ToolMenus->GenerateMenu(ToolBarName, MenuContext);
1534 Записывает в GeneratedToolbar->bToolBarIsFocusable значение bIsToolbarFocusable
1535 Записывает в GeneratedToolbar->bToolBarForceSmallIcons значение bIsToolbarUsingSmallIcons
1536 Объявляет — TSharedRef< class SWidget > ToolBarWidget = ToolMenus->GenerateWidget(GeneratedToolbar);
1538 Объявляет — UToolMenu* CommonActionsToolbar = GenerateCommonActionsToolbar(MenuContext);
1539 Объявляет — TSharedRef< class SWidget > CommonActionsToolbarWidget = ToolMenus->GenerateWidget(CommonActionsToolbar);
1541 Объявляет — UToolMenu* ReadOnlyToolbar = GenerateReadOnlyToolbar(MenuContext);
1542 Объявляет — TSharedRef< class SWidget > ReadOnlyWidget = ToolMenus->GenerateWidget(ReadOnlyToolbar);
1544 Объявляет — TSharedRef<SWidget> MiscWidgets = SNullWidget::NullWidget;
1546 Если (ToolbarWidgets.Num() > 0)
1548   Объявляет — TSharedRef<SHorizontalBox> MiscWidgetsHBox = SNew(SHorizontalBox);
1550   Цикл — for (int32 WidgetIdx = 0; WidgetIdx < ToolbarWidgets.Num(); ++WidgetIdx)
1552     Операция — MiscWidgetsHBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ ToolbarWidgets[WidgetIdx] ]
1560   Записывает в MiscWidgets значение MiscWidgetsHBox
1563 Записывает в Toolbar значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ CommonActionsToolbarWidget ] +SHorizontalBox::Slot() [ SNew(SBorder) .VAlign(VAlign_Center) .BorderImage(FAppStyle::Get().GetBrush("AssetEditorToolbar.Background")) .Padding(FMargin(0.0f)) [ ToolBarWidget ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(SBorder) .VAlign(VAlign_Center) .BorderImage(FAppStyle::Get().GetBrush("AssetEditorToolbar.Background")) .Padding(MiscWidgets == SNullWidget::NullWidget ? FMargin(0.0f) : FMargin(4.f, 0.f, 0.f, 0.f)) [ MiscWidgets ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(SBorder) .VAlign(VAlign_Center) .Visibility_Lambda([this]() { return GetOpenMethod() == EAssetOpenMethod::View ? EVisibility::Visible : EVisibility::Collapsed; }) .BorderImage(FAppStyle::Get().GetBrush("AssetEditorToolbar.Background")) .Padding(FMargin(0.0f)) [ ReadOnlyWidget ] ]
1609 Если (ToolbarWidgetContent.IsValid())
1611   Вызывает ToolbarWidgetContent->SetContent(Toolbar.ToSharedRef())
```

<a id="sym-1134506"></a>

## FAssetEditorToolkit::GenerateToolbar::__anon8f100a0a0402

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1599 · function

```
FAssetEditorToolkit::GenerateToolbar::__anon8f100a0a0402()
```

Лямбда AST · строки 1599–1601

```
1598 Захват лямбды — [this]
1600 Возвращает GetOpenMethod() == EAssetOpenMethod::View ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1134507"></a>

## FAssetEditorToolkit::RegenerateMenusAndToolbars

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1615 · function

```
void FAssetEditorToolkit::RegenerateMenusAndToolbars()
```

AST · строки 1615–1636

```
1617 Вызывает RemoveAllToolbarWidgets()
1619 Объявляет — TSharedPtr<SStandaloneAssetEditorToolkitHost> HostWidget = StandaloneHost.Pin();
1620 Если (HostWidget)
1622   Вызывает HostWidget->GenerateMenus(false)
1625 Если (Toolbar != SNullWidget::NullWidget)
1627   Вызывает GenerateToolbar()
1630 Вызывает PostRegenerateMenusAndToolbars()
1632 Если (HostWidget)
1634   Вызывает HostWidget->SetToolbar(Toolbar)
```

<a id="sym-1134508"></a>

## FAssetEditorToolkit::RegisterDrawer

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1638 · function

```
void FAssetEditorToolkit::RegisterDrawer(FWidgetDrawerConfig && Drawer,int32 SlotIndex)
```

AST · строки 1638–1645

```
1640 Объявляет — TSharedPtr< class SStandaloneAssetEditorToolkitHost > HostWidget = StandaloneHost.Pin();
1641 Если (HostWidget.IsValid())
1643   Вызывает HostWidget->RegisterDrawer(MoveTemp(Drawer), SlotIndex)
```

<a id="sym-1134509"></a>

## FAssetEditorToolkit::RestoreFromLayout

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1647 · function

```
void FAssetEditorToolkit::RestoreFromLayout(const TSharedRef<FTabManager::FLayout> & NewLayout)
```

AST · строки 1647–1651

```
1649 Объявляет — constexpr bool bLoadUserLayout = true;
1650 Вызывает RestoreFromLayout(NewLayout, bLoadUserLayout)
```

<a id="sym-1134510"></a>

## FAssetEditorToolkit::IsActuallyAnAsset

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1653 · function

```
bool FAssetEditorToolkit::IsActuallyAnAsset() const
```

AST · строки 1653–1663

```
1656 Объявляет — bool bIsActuallyAnAsset = false;
1657 Цикл — for( auto ObjectIter = GetObjectsCurrentlyBeingEdited()->CreateConstIterator(); !bIsActuallyAnAsset && ObjectIter; ++ObjectIter )
1659   Объявляет — const auto ObjectBeingEdited = *ObjectIter;
1660   Обновляет bIsActuallyAnAsset операцией |= с ObjectBeingEdited != NULL && ObjectBeingEdited->IsAsset()
1662 Возвращает bIsActuallyAnAsset
```

<a id="sym-1134511"></a>

## FAssetEditorToolkit::GetStatusBarCreationOptions

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1665 · function

```
UE::Editor::Toolbars::ECreateStatusBarOptions FAssetEditorToolkit::GetStatusBarCreationOptions() const
```

AST · строки 1665–1668

```
1667 Возвращает UE::Editor::Toolbars::ECreateStatusBarOptions::Default
```

<a id="sym-1134512"></a>

## FAssetEditorToolkit::AddMenuExtender

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1670 · function

```
void FAssetEditorToolkit::AddMenuExtender(TSharedPtr<FExtender> Extender)
```

AST · строки 1670–1676

```
1672 Если (TSharedPtr<SStandaloneAssetEditorToolkitHost> StandaloneHostPtr = StandaloneHost.Pin())
1674   Вызывает StandaloneHostPtr->GetMenuExtenders().AddUnique(Extender)
```

<a id="sym-1134513"></a>

## FAssetEditorToolkit::RemoveMenuExtender

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1678 · function

```
void FAssetEditorToolkit::RemoveMenuExtender(TSharedPtr<FExtender> Extender)
```

AST · строки 1678–1684

```
1680 Если (TSharedPtr<SStandaloneAssetEditorToolkitHost> StandaloneHostPtr = StandaloneHost.Pin())
1682   Вызывает StandaloneHostPtr->GetMenuExtenders().Remove(Extender)
```

<a id="sym-1134514"></a>

## FAssetEditorToolkit::AddToolbarExtender

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1686 · function

```
void FAssetEditorToolkit::AddToolbarExtender(TSharedPtr<FExtender> Extender)
```

Передаёт управление ToolbarExtenders.AddUnique с аргументами Extender. Сам вызов записан как отдельная инструкция.

AST · строки 1686–1689

```
1688 Вызывает ToolbarExtenders.AddUnique(Extender)
```

<a id="sym-1134515"></a>

## FAssetEditorToolkit::RemoveToolbarExtender

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1691 · function

```
void FAssetEditorToolkit::RemoveToolbarExtender(TSharedPtr<FExtender> Extender)
```

Передаёт управление ToolbarExtenders.Remove с аргументами Extender. Сам вызов записан как отдельная инструкция.

AST · строки 1691–1694

```
1693 Вызывает ToolbarExtenders.Remove(Extender)
```

<a id="sym-1134516"></a>

## FAssetEditorToolkit::GetSharedMenuExtensibilityManager

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1696 · function

```
TSharedPtr<FExtensibilityManager> FAssetEditorToolkit::GetSharedMenuExtensibilityManager()
```

AST · строки 1696–1703

```
1698 Если (!SharedMenuExtensibilityManager.IsValid())
1700   Записывает в SharedMenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
1702 Возвращает SharedMenuExtensibilityManager
```

<a id="sym-1134517"></a>

## FAssetEditorToolkit::GetSharedToolBarExtensibilityManager

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1705 · function

```
TSharedPtr<FExtensibilityManager> FAssetEditorToolkit::GetSharedToolBarExtensibilityManager()
```

AST · строки 1705–1712

```
1707 Если (!SharedToolBarExtensibilityManager.IsValid())
1709   Записывает в SharedToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
1711 Возвращает SharedToolBarExtensibilityManager
```

<a id="sym-1134518"></a>

## FAssetEditorToolkit::SetMenuOverlay

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1714 · function

```
void FAssetEditorToolkit::SetMenuOverlay(TSharedRef<SWidget> Widget)
```

AST · строки 1714–1720

```
1716 Если (TSharedPtr<SStandaloneAssetEditorToolkitHost> StandaloneHostPtr = StandaloneHost.Pin())
1718   Вызывает StandaloneHostPtr->SetMenuOverlay(Widget)
```

<a id="sym-1134519"></a>

## FAssetEditorToolkit::AddToolbarWidget

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1722 · function

```
void FAssetEditorToolkit::AddToolbarWidget(TSharedRef<SWidget> Widget)
```

Передаёт управление ToolbarWidgets.AddUnique с аргументами Widget. Сам вызов записан как отдельная инструкция.

AST · строки 1722–1725

```
1724 Вызывает ToolbarWidgets.AddUnique(Widget)
```

<a id="sym-1134520"></a>

## FAssetEditorToolkit::RemoveAllToolbarWidgets

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1727 · function

```
void FAssetEditorToolkit::RemoveAllToolbarWidgets()
```

Передаёт управление ToolbarWidgets.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1727–1730

```
1729 Вызывает ToolbarWidgets.Empty()
```

<a id="sym-1134521"></a>

## FAssetEditorToolkit::FGCEditingObjects::AddReferencedObjects

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1733 · function

```
void FAssetEditorToolkit::FGCEditingObjects::AddReferencedObjects(FReferenceCollector & Collector)
```

Границы Ctags · строки 1733–1739

```
1735 Вызывает Collector.AddReferencedObjects(OwnerToolkit.EditingObjects)
1738 Вызывает OwnerToolkit.EditingObjects.RemoveAllSwap([](UObject* Obj) { return Obj == nullptr; })
```

<a id="sym-1134522"></a>

## FAssetEditorToolkit::FGCEditingObjects::AddReferencedObjects::__anon8f100a0a0502

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1738 · function

```
FAssetEditorToolkit::FGCEditingObjects::AddReferencedObjects::__anon8f100a0a0502(UObject* Obj)
```

Лямбда AST · строки 1738–1738

```
1738 Захват лямбды — []
1738 Возвращает Obj == nullptr
```

<a id="sym-1134523"></a>

## FAssetEditorToolkit::FGCEditingObjects::GetReferencerName

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1741 · function

```
FString FAssetEditorToolkit::FGCEditingObjects::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FAssetEditorToolkit::FGCEditorObjects". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1741–1744

```
1743 Возвращает TEXT("FAssetEditorToolkit::FGCEditorObjects")
```

<a id="sym-1134524"></a>

## FExtensibilityManager::GetAllExtenders

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1746 · function

```
TSharedPtr<FExtender> FExtensibilityManager::GetAllExtenders()
```

Возвращает результат FExtender::Combine с аргументами Extenders. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1746–1749

```
1748 Возвращает FExtender::Combine(Extenders)
```

<a id="sym-1134525"></a>

## FExtensibilityManager::GetAllExtenders

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1751 · function

```
TSharedPtr<FExtender> FExtensibilityManager::GetAllExtenders(const TSharedRef<FUICommandList> & CommandList,const TArray<UObject * > & ContextSensitiveObjects)
```

AST · строки 1751–1762

```
1753 Объявляет — auto OutExtenders = Extenders;
1754 Цикл — for (int32 i = 0; i < ExtenderDelegates.Num(); ++i)
1756   Если (ExtenderDelegates[i].IsBound())
1758     Вызывает OutExtenders.Add(ExtenderDelegates[i].Execute(CommandList, ContextSensitiveObjects))
1761 Возвращает FExtender::Combine(OutExtenders)
```

<a id="sym-1134526"></a>

## UAssetEditorToolkitMenuContext::GetEditingObjects

Source/Editor/UnrealEd/Private/Toolkits/AssetEditorToolkit.cpp, строка 1764 · function

```
TArray<UObject * > UAssetEditorToolkitMenuContext::GetEditingObjects() const
```

AST · строки 1764–1779

```
1766 Объявляет — TArray<UObject*> Result;
1767 Если (TSharedPtr<FAssetEditorToolkit> Pinned = Toolkit.Pin())
1769   Перебор — for (UObject* Object : Pinned->GetEditingObjects())
1771     Если (Object)
1773       Вызывает Result.Add(Object)
1778 Возвращает Result
```

<a id="sym-1134527"></a>

## FBaseToolkit::FBaseToolkit

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 28 · function

```
FBaseToolkit::FBaseToolkit()
```

AST · строки 28–33

```
29 Инициализирует — : ToolkitMode( EToolkitMode::Standalone ), ToolkitCommands( new FUICommandList() )
32 Записывает в WorkspaceMenuCategory значение FWorkspaceItem::NewGroup(LOCTEXT("WorkspaceMenu_BaseToolkit", "Toolkit"))
```

<a id="sym-1134528"></a>

## FBaseToolkit::~FBaseToolkit

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 36 · function

```
FBaseToolkit::~FBaseToolkit()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1134529"></a>

## FBaseToolkit::IsWorldCentricAssetEditor

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 42 · function

```
bool FBaseToolkit::IsWorldCentricAssetEditor() const
```

Результат определяет оператор == для левого операнда ToolkitMode и правого операнда EToolkitMode::WorldCentric.

AST · строки 42–45

```
44 Возвращает ToolkitMode == EToolkitMode::WorldCentric
```

<a id="sym-1134530"></a>

## FBaseToolkit::IsHosted

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 49 · function

```
bool FBaseToolkit::IsHosted() const
```

Возвращает результат ToolkitHost.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает ToolkitHost.IsValid()
```

<a id="sym-1134531"></a>

## FBaseToolkit::GetToolkitHost

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 55 · function

```
const TSharedRef<IToolkitHost> FBaseToolkit::GetToolkitHost() const
```

AST · строки 55–58

```
57 Возвращает ToolkitHost.Pin().ToSharedRef()
```

<a id="sym-1134532"></a>

## FBaseToolkit::GetToolkitContextFName

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 60 · function

```
FName FBaseToolkit::GetToolkitContextFName() const
```

Возвращает результат GetToolkitFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает GetToolkitFName()
```

<a id="sym-1134533"></a>

## FBaseToolkit::ProcessCommandBindings

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 66 · function

```
bool FBaseToolkit::ProcessCommandBindings(const FKeyEvent & InKeyEvent) const
```

AST · строки 66–74

```
68 Если ( ToolkitCommands->ProcessCommandBindings( InKeyEvent ) )
70   Возвращает true
73 Возвращает false
```

<a id="sym-1134534"></a>

## FBaseToolkit::GetTabPrefix

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 76 · function

```
FString FBaseToolkit::GetTabPrefix() const
```

AST · строки 76–86

```
78 Если ( IsWorldCentricAssetEditor() )
80   Возвращает GetWorldCentricTabPrefix()
82 Иначе
84   Возвращает TEXT( "" )
```

<a id="sym-1134535"></a>

## FBaseToolkit::GetTabColorScale

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 89 · function

```
FLinearColor FBaseToolkit::GetTabColorScale() const
```

AST · строки 89–92

```
91 Возвращает IsWorldCentricAssetEditor() ? GetWorldCentricTabColorScale() : FLinearColor( 0, 0, 0, 0 )
```

<a id="sym-1134536"></a>

## FBaseToolkit::CreateEditorModeManager

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 94 · function

```
void FBaseToolkit::CreateEditorModeManager()
```

AST · строки 94–96

```
95 Пустое тело функции.
```

<a id="sym-1134537"></a>

## FBaseToolkit::BringToolkitToFront

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 98 · function

```
void FBaseToolkit::BringToolkitToFront()
```

AST · строки 98–107

```
100 Если ( ensure( ToolkitHost.IsValid() ) )
103   Вызывает ToolkitHost.Pin()->BringToFront()
105   Вызывает ToolkitBroughtToFront()
```

<a id="sym-1134538"></a>

## FBaseToolkit::GetInlineContent

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 109 · function

```
TSharedPtr<class SWidget> FBaseToolkit::GetInlineContent() const
```

AST · строки 109–112

```
111 Возвращает TSharedPtr<class SWidget>()
```

<a id="sym-1134539"></a>

## FBaseToolkit::IsBlueprintEditor

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 115 · function

```
bool FBaseToolkit::IsBlueprintEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–118

```
117 Возвращает false
```

<a id="sym-1134540"></a>

## FModeToolkit::Init

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 120 · function

```
void FModeToolkit::Init(const TSharedPtr<class IToolkitHost> & InitToolkitHost)
```

AST · строки 120–123

```
122 Вызывает Init(InitToolkitHost, TWeakObjectPtr<UEdMode>())
```

<a id="sym-1134541"></a>

## FModeToolkit::Init

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 125 · function

```
void FModeToolkit::Init(const TSharedPtr<class IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

AST · строки 125–189

```
127 Вызывает check( InitToolkitHost.IsValid() )
129 Записывает в ToolkitMode значение EToolkitMode::Type::Standalone
130 Записывает в ToolkitHost значение InitToolkitHost
131 Записывает в OwningEditorMode значение InOwningMode
132 Записывает в PrimaryTabInfo значение FMinorTabConfig()
133 Записывает в ToolbarInfo значение FMinorTabConfig()
135 Если (OwningEditorMode.IsValid())
137   Объявляет — UInteractiveToolManager* EditorToolManager = OwningEditorMode->GetToolManager(EToolsContextScope::Editor);
138   Если (EditorToolManager)
140     Вызывает EditorToolManager->OnToolStarted.AddSP(this, &FModeToolkit::OnToolStarted)
141     Вызывает EditorToolManager->OnToolEnded.AddSP(this, &FModeToolkit::OnToolEnded)
144   Объявляет — UInteractiveToolManager* ModeToolManager = OwningEditorMode->GetToolManager(EToolsContextScope::EdMode);
145   Если (ModeToolManager)
147     Вызывает ModeToolManager->OnToolStarted.AddSP(this, &FModeToolkit::OnToolStarted)
148     Вызывает ModeToolManager->OnToolEnded.AddSP(this, &FModeToolkit::OnToolEnded)
153 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
156 Объявляет — FDetailsViewArgs ModeDetailsViewArgs;
157 Записывает в ModeDetailsViewArgs.bAllowSearch значение false
158 Записывает в ModeDetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
159 Записывает в ModeDetailsViewArgs.bHideSelectionTip значение true
160 Записывает в ModeDetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
161 Записывает в ModeDetailsViewArgs.bShowOptions значение false
162 Записывает в ModeDetailsViewArgs.bAllowMultipleTopLevelObjects значение true
164 Вызывает CustomizeModeDetailsViewArgs(ModeDetailsViewArgs)
166 Записывает в ModeDetailsView значение PropertyEditorModule.CreateDetailView(ModeDetailsViewArgs)
170 Объявляет — FDetailsViewArgs DetailsViewArgs;
171 Записывает в DetailsViewArgs.bAllowSearch значение false
172 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
173 Записывает в DetailsViewArgs.bHideSelectionTip значение true
174 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
175 Записывает в DetailsViewArgs.bShowOptions значение false
176 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
178 Вызывает CustomizeDetailsViewArgs(DetailsViewArgs)
180 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
183 Вызывает GetEditorModeManager().OnEditorModeIDChanged().AddSP(this, &FModeToolkit::OnModeIDChanged)
185 Если (HasToolkitBuilder())
187   Вызывает ToolkitBuilder->VerticalToolbarElement->GenerateWidget()
```

<a id="sym-1134542"></a>

## FModeToolkit::~FModeToolkit

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 192 · function

```
FModeToolkit::~FModeToolkit()
```

AST · строки 192–227

```
194 Если (IsHosted())
196   Вызывает GetEditorModeManager().OnEditorModeIDChanged().RemoveAll(this)
197   Если (OwningEditorMode.IsValid())
199     Объявляет — UInteractiveToolManager* EditorToolManager = OwningEditorMode->GetToolManager(EToolsContextScope::Editor);
200     Если (EditorToolManager)
202       Вызывает EditorToolManager->OnToolStarted.RemoveAll(this)
203       Вызывает EditorToolManager->OnToolEnded.RemoveAll(this)
206     Объявляет — UInteractiveToolManager* ModeToolManager = OwningEditorMode->GetToolManager(EToolsContextScope::EdMode);
207     Если (ModeToolManager)
209       Вызывает ModeToolManager->OnToolStarted.RemoveAll(this)
210       Вызывает ModeToolManager->OnToolEnded.RemoveAll(this)
214 Если (ModeToolBarContainer)
216   Вызывает ModeToolBarContainer->SetContent(SNullWidget::NullWidget)
218 Если (ModeToolHeader)
220   Вызывает ModeToolHeader->SetContent(SNullWidget::NullWidget)
222 Если (InlineContentHolder)
224   Вызывает InlineContentHolder->SetContent(SNullWidget::NullWidget)
226 Вызывает OwningEditorMode.Reset()
```

<a id="sym-1134543"></a>

## FModeToolkit::SetModeUILayer

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 229 · function

```
void FModeToolkit::SetModeUILayer(const TSharedPtr<FAssetEditorModeUILayer> InLayer)
```

AST · строки 229–240

```
231 Записывает в ModeUILayer значение InLayer
235 Вызывает ModeUILayer.Pin()->GetModeCommands()->Append(GetToolkitCommands())
236 Вызывает ModeUILayer.Pin()->ToolkitHostReadyForUI().BindSP(this, &FModeToolkit::InvokeUI)
237 Вызывает ModeUILayer.Pin()->ToolkitHostShutdownUI().BindSP(this, &FModeToolkit::ShutdownUI)
239 Вызывает ModeUILayer.Pin()->RegisterSecondaryModeToolbarExtension().BindSP(this, &FModeToolkit::ExtendSecondaryModeToolbar)
```

<a id="sym-1134544"></a>

## FModeToolkit::RegisterTabSpawners

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 242 · function

```
void FModeToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

Передаёт управление RequestModeUITabs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает RequestModeUITabs()
```

<a id="sym-1134545"></a>

## FModeToolkit::UnregisterTabSpawners

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 247 · function

```
void FModeToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

AST · строки 247–249

```
248 Пустое тело функции.
```

<a id="sym-1134546"></a>

## FModeToolkit::GetToolkitFName

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 251 · function

```
FName FModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "EditorModeToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает FName("EditorModeToolkit")
```

<a id="sym-1134547"></a>

## FModeToolkit::GetBaseToolkitName

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 256 · function

```
FText FModeToolkit::GetBaseToolkitName() const
```

Возвращает результат NSLOCTEXT с аргументами "EditorModeToolkit", "DisplayName", "EditorMode Tool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает NSLOCTEXT("EditorModeToolkit", "DisplayName", "EditorMode Tool")
```

<a id="sym-1134548"></a>

## FModeToolkit::GetWorldCentricTabPrefix

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 261 · function

```
FString FModeToolkit::GetWorldCentricTabPrefix() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает FString()
```

<a id="sym-1134549"></a>

## FModeToolkit::IsAssetEditor

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 266 · function

```
bool FModeToolkit::IsAssetEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 266–269

```
268 Возвращает false
```

<a id="sym-1134550"></a>

## FModeToolkit::GetObjectsCurrentlyBeingEdited

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 271 · function

```
const TArray<UObject * > * FModeToolkit::GetObjectsCurrentlyBeingEdited() const
```

AST · строки 271–274

```
273 Возвращает NULL
```

<a id="sym-1134551"></a>

## FModeToolkit::GetWorldCentricTabColorScale

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 276 · function

```
FLinearColor FModeToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает FLinearColor()
```

<a id="sym-1134552"></a>

## FModeToolkit::OnToolStarted

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 281 · function

```
void FModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 281–299

```
284 Если (!OwningEditorMode.IsValid())
286   Завершает вызов без значения
289 Объявляет — UInteractiveTool* CurTool = OwningEditorMode->GetToolManager(EToolsContextScope::Editor)->GetActiveTool(EToolSide::Left);
290 Если (CurTool == nullptr)
292   Записывает в CurTool значение OwningEditorMode->GetToolManager(EToolsContextScope::EdMode)->GetActiveTool(EToolSide::Left)
295 Если (CurTool)
297   Вызывает DetailsView->SetObjects(CurTool->GetToolProperties())
```

<a id="sym-1134553"></a>

## FModeToolkit::OnToolEnded

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 301 · function

```
void FModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

Передаёт управление DetailsView->SetObject с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает DetailsView->SetObject(nullptr)
```

<a id="sym-1134554"></a>

## FModeToolkit::GetEditorMode

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 306 · function

```
class:FEdMode * FModeToolkit::GetEditorMode() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 306–309

```
308 Возвращает nullptr
```

<a id="sym-1134555"></a>

## FModeToolkit::GetEditorModeDisplayName

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 311 · function

```
FText FModeToolkit::GetEditorModeDisplayName() const
```

AST · строки 311–319

```
313 Если (const FEditorModeInfo* ModeInfo = GetEditorModeInfo())
315   Возвращает ModeInfo->Name
318 Возвращает FText::GetEmpty()
```

<a id="sym-1134556"></a>

## FModeToolkit::GetEditorModeIcon

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 321 · function

```
FSlateIcon FModeToolkit::GetEditorModeIcon() const
```

AST · строки 321–329

```
323 Если (const FEditorModeInfo* ModeInfo = GetEditorModeInfo())
325   Возвращает ModeInfo->IconBrush
328 Возвращает FSlateIcon()
```

<a id="sym-1134557"></a>

## FModeToolkit::GetEditorModeManager

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 331 · function

```
FEditorModeTools & FModeToolkit::GetEditorModeManager() const
```

Границы Ctags · строки 331–335

```
333 Вызывает check(IsHosted())
334 Возвращает GetToolkitHost()->GetEditorModeManager()
```

<a id="sym-1134558"></a>

## FModeToolkit::GetScriptableEditorMode

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 337 · function

```
TWeakObjectPtr<UEdMode> FModeToolkit::GetScriptableEditorMode() const
```

AST · строки 337–340

```
339 Возвращает OwningEditorMode
```

<a id="sym-1134559"></a>

## FModeToolkit::GetInlineContent

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 342 · function

```
TSharedPtr<SWidget> FModeToolkit::GetInlineContent() const
```

AST · строки 342–354

```
344 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ ModeDetailsView.ToSharedRef() ] + SVerticalBox::Slot() [ DetailsView.ToSharedRef() ]
```

<a id="sym-1134560"></a>

## FModeToolkit::BuildToolPalette

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 356 · function

```
void FModeToolkit::BuildToolPalette(FName PaletteName,class FToolBarBuilder & ToolbarBuilder)
```

AST · строки 356–374

```
358 Если (!OwningEditorMode.IsValid())
360   Завершает вызов без значения
363 Объявляет — TMap<FName, TArray<TSharedPtr<FUICommandInfo>>> CommandLists = OwningEditorMode->GetModeCommands();
364 Объявляет — TArray<TSharedPtr<FUICommandInfo>>* CurrentCommandListPtr = CommandLists.Find(PaletteName);
365 Если (CurrentCommandListPtr)
367   Объявляет — TArray<TSharedPtr<FUICommandInfo>> CurrentCommandList = *CurrentCommandListPtr;
368   Перебор — for (TSharedPtr<FUICommandInfo> Command : CurrentCommandList)
370     Вызывает ToolbarBuilder.AddToolBarButton(Command)
```

<a id="sym-1134561"></a>

## FModeToolkit::GetCurrentPalette

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 376 · function

```
FName FModeToolkit::GetCurrentPalette() const
```

AST · строки 376–379

```
378 Возвращает CurrentPaletteName
```

<a id="sym-1134562"></a>

## FModeToolkit::SetCurrentPalette

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 381 · function

```
void FModeToolkit::SetCurrentPalette(FName InPalette)
```

AST · строки 381–386

```
383 Записывает в CurrentPaletteName значение InPalette
384 Вызывает OnToolPaletteChanged(CurrentPaletteName)
385 Вызывает OnPaletteChangedDelegate.Broadcast(InPalette)
```

<a id="sym-1134563"></a>

## FModeToolkit::SetModeSettingsObject

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 388 · function

```
void FModeToolkit::SetModeSettingsObject(UObject * InSettingsObject)
```

Передаёт управление ModeDetailsView->SetObject с аргументами InSettingsObject. Сам вызов записан как отдельная инструкция.

AST · строки 388–391

```
390 Вызывает ModeDetailsView->SetObject(InSettingsObject)
```

<a id="sym-1134564"></a>

## FModeToolkit::InvokeUI

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 393 · function

```
void FModeToolkit::InvokeUI()
```

AST · строки 393–426

```
395 Если (ModeUILayer.IsValid())
397   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
398   Объявляет — TSharedPtr<SDockTab> CreatedTab = ModeUILayerPtr->GetTabManager()->TryInvokeTab(UAssetEditorUISubsystem::TopLeftTabID);
399   Вызывает UpdatePrimaryModePanel()
400   Объявляет — TSharedPtr<FUICommandList> CommandList;
401   Если (!HasIntegratedToolPalettes())
403     Если (GetScriptableEditorMode().IsValid())
405       Объявляет — UEdMode* ScriptableMode = GetScriptableEditorMode().Get();
406       Записывает в CommandList значение GetToolkitCommands()
409       Объявляет — TArray<FName> PaletteNames;
410       Вызывает GetToolPaletteNames(PaletteNames)
411       Перебор — for (const FName& Palette : PaletteNames)
413         Объявляет — TSharedRef<SWidget> PaletteWidget = CreatePaletteWidget(CommandList, ScriptableMode->GetModeInfo().ToolbarCustomizationName, Palette);
414         Вызывает ActiveToolBarRows.Emplace(ScriptableMode->GetID(), Palette, GetToolPaletteDisplayName(Palette), PaletteWidget)
417     Если (!HasToolkitBuilder())
419       Объявляет — const TSharedPtr<SDockTab> CreatedToolbarTab = ModeUILayerPtr->GetTabManager()->TryInvokeTab(UAssetEditorUISubsystem::VerticalToolbarID);
420       Записывает в ModeToolbarTab значение CreatedToolbarTab
```

<a id="sym-1134565"></a>

## FModeToolkit::RebuildModeToolPalette

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 430 · function

```
void FModeToolkit::RebuildModeToolPalette()
```

AST · строки 430–456

```
432 Если (ModeUILayer.IsValid() && HasIntegratedToolPalettes() == false)
434   Если ( TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin() )
436     Объявляет — TSharedPtr<FUICommandList> CommandList;
437     Если (GetScriptableEditorMode().IsValid())
439       Объявляет — UEdMode* ScriptableMode = GetScriptableEditorMode().Get();
440       Записывает в CommandList значение GetToolkitCommands()
441       Вызывает ActiveToolBarRows.Reset()
443       Объявляет — TArray<FName> PaletteNames;
444       Вызывает GetToolPaletteNames(PaletteNames)
445       Перебор — for (const FName& Palette : PaletteNames)
447         Объявляет — TSharedRef<SWidget> PaletteWidget = CreatePaletteWidget(CommandList, ScriptableMode->GetModeInfo().ToolbarCustomizationName, Palette);
448         Вызывает ActiveToolBarRows.Emplace(ScriptableMode->GetID(), Palette, GetToolPaletteDisplayName(Palette), PaletteWidget)
451       Вызывает RebuildModeToolBar()
```

<a id="sym-1134566"></a>

## FModeToolkit::HasToolkitBuilder

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 458 · function

```
bool FModeToolkit::HasToolkitBuilder() const
```

AST · строки 458–461

```
460 Возвращает bUsesToolkitBuilder && ToolkitBuilder != nullptr
```

<a id="sym-1134567"></a>

## FModeToolkit::CreatePrimaryModePanel

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 463 · function

```
TSharedRef<SDockTab> FModeToolkit::CreatePrimaryModePanel(const FSpawnTabArgs & Args)
```

AST · строки 463–533

```
465 Объявляет — TSharedPtr<SWidget> TabContent;
466 Если (!HasToolkitBuilder())
468   Записывает в TabContent значение SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) [ SAssignNew(ModeToolBarContainer, SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(4, 0, 0, 0)) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0, 8.0, 0.0, 0.0) .AutoHeight() [ SAssignNew(ModeToolHeader, SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) ] + SVerticalBox::Slot() .FillHeight(1) [ SAssignNew(InlineContentHolder, SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Visibility(this, &FModeToolkit::GetInlineContentHolderVisibility) ] ] ]
506 Иначе
508   Записывает в TabContent значение SAssignNew(InlineContentHolder, SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) [ SAssignNew(ModeToolBarContainer, SBorder) .Padding(FMargin(4, 0, 0, 0)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) ] ]
524 Объявляет — const TSharedPtr<SDockTab> CreatedTab = SNew(SDockTab);
525 Если (TabContent)
527   Вызывает CreatedTab->SetContent(TabContent.ToSharedRef())
529 Записывает в PrimaryTab значение CreatedTab
530 Вызывает UpdatePrimaryModePanel()
531 Возвращает CreatedTab.ToSharedRef()
```

<a id="sym-1134568"></a>

## FModeToolkit::UpdatePrimaryModePanel

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 537 · function

```
void FModeToolkit::UpdatePrimaryModePanel()
```

AST · строки 537–659

```
539 Если (GetEditorMode() || GetScriptableEditorMode().IsValid())
541   Объявляет — const FText TabName = GetEditorModeDisplayName();
542   Объявляет — const FSlateBrush* TabIcon = GetEditorModeIcon().GetSmallIcon();
543   Если (PrimaryTab.IsValid())
545     Объявляет — TSharedPtr<SDockTab> TabPtr = PrimaryTab.Pin();
546     Вызывает TabPtr->SetTabIcon(TabIcon)
547     Вызывает TabPtr->SetLabel(TabName)
549     Если (HasToolkitBuilder())
551       Вызывает TabPtr->SetParentDockTabStackTabWellHidden(HasToolkitBuilder())
552       Объявляет — const TSharedPtr<SWidget> Content = GetInlineContent() ;
554       Если ( Content && InlineContentHolder.IsValid() )
556         Вызывает InlineContentHolder->SetContent( Content.ToSharedRef() )
558       Завершает вызов без значения
562   Если (HasIntegratedToolPalettes())
564     Объявляет — TSharedRef<SSegmentedControl<FName>> PaletteTabBox = SNew(SSegmentedControl<FName>) .UniformPadding(FMargin(8.f, 3.f)) .Value_Lambda([this]() { return GetCurrentPalette(); } ) .OnValueChanged_Lambda([this](const FName& Palette) { SetCurrentPalette(Palette); } );
570     Вызывает PaletteTabBox->SetVisibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([PaletteTabBox]() -> EVisibility { return PaletteTabBox->NumSlots() > 1 ? EVisibility::Visible : EVisibility::Collapsed; })))
576     Объявляет — TArray<FName> PaletteNames;
577     Вызывает GetToolPaletteNames(PaletteNames)
579     Объявляет — TSharedPtr<FUICommandList> CommandList;
580     Записывает в CommandList значение GetToolkitCommands()
582     Объявляет — TSharedRef< SWidgetSwitcher > PaletteSwitcher = SNew(SWidgetSwitcher) .WidgetIndex_Lambda( [this, PaletteNames]() -> int32 { int32 FoundIndex; if (PaletteNames.Find(GetCurrentPalette(), FoundIndex)) { return FoundIndex; } return 0; });
595     Перебор — for (auto Palette : PaletteNames)
597       Объявляет — FName ToolbarCustomizationName = GetEditorMode() ? GetEditorMode()->GetModeInfo().ToolbarCustomizationName : GetScriptableEditorMode()->GetModeInfo().ToolbarCustomizationName;
598       Объявляет — TSharedRef<SWidget> PaletteWidget = CreatePaletteWidget(CommandList, ToolbarCustomizationName, Palette);
600       Объявляет — const bool bRebuildChildren = false;
601       Вызывает PaletteTabBox->AddSlot(Palette, false) .Text(GetToolPaletteDisplayName(Palette))
604       Операция — PaletteSwitcher->AddSlot() [ PaletteWidget ]
610     Вызывает PaletteTabBox->RebuildChildren()
612     Если (ModeToolHeader)
614       Вызывает ModeToolHeader->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f, 0.f, 0.f, 8.f) .HAlign(HAlign_Center) .AutoHeight() [ PaletteTabBox ] + SVerticalBox::Slot() .AutoHeight() [ PaletteSwitcher ] )
632   Иначе
634     Если (ModeToolHeader)
636       Вызывает ModeToolHeader->SetContent(SNullWidget::NullWidget)
638     Если (ModeToolBarContainer)
640       Вызывает ModeToolBarContainer->SetContent(SNullWidget::NullWidget)
644   Если (InlineContentHolder.IsValid())
646     Если (TSharedPtr<SWidget> InlineContent = GetInlineContent())
648       Вызывает InlineContentHolder->SetContent( SNew(SScrollBox) + SScrollBox::Slot() [ InlineContent.ToSharedRef() ])
```

<a id="sym-1134569"></a>

## FModeToolkit::UpdatePrimaryModePanel::__anon534a531e0102

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 566 · function

```
FModeToolkit::UpdatePrimaryModePanel::__anon534a531e0102()
```

Лямбда AST · строки 566–566

```
566 Захват лямбды — [this]
566 Возвращает GetCurrentPalette()
```

<a id="sym-1134570"></a>

## FModeToolkit::UpdatePrimaryModePanel::__anon534a531e0202

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 567 · function

```
FModeToolkit::UpdatePrimaryModePanel::__anon534a531e0202(const FName& Palette)
```

Лямбда AST · строки 567–567

```
567 Захват лямбды — [this]
567 Вызывает SetCurrentPalette(Palette)
```

<a id="sym-1134571"></a>

## FModeToolkit::UpdatePrimaryModePanel::__anon534a531e0302

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 571 · function

```
EVisibility FModeToolkit::UpdatePrimaryModePanel::__anon534a531e0302()
```

Лямбда AST · строки 571–573

```
570 Захват лямбды — [PaletteTabBox]
572 Возвращает PaletteTabBox->NumSlots() > 1 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1134572"></a>

## FModeToolkit::UpdatePrimaryModePanel::__anon534a531e0402

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 585 · function

```
int32 FModeToolkit::UpdatePrimaryModePanel::__anon534a531e0402()
```

Лямбда AST · строки 585–592

```
584 Захват лямбды — [this, PaletteNames]
586 Объявляет — int32 FoundIndex;
587 Если (PaletteNames.Find(GetCurrentPalette(), FoundIndex))
589   Возвращает FoundIndex
591 Возвращает 0
```

<a id="sym-1134573"></a>

## FModeToolkit::GetInlineContentHolderVisibility

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 661 · function

```
EVisibility FModeToolkit::GetInlineContentHolderVisibility() const
```

AST · строки 661–668

```
663 Если (InlineContentHolder)
665   Возвращает InlineContentHolder->GetContent() == SNullWidget::NullWidget ? EVisibility::Collapsed : EVisibility::Visible
667 Возвращает EVisibility::Collapsed
```

<a id="sym-1134574"></a>

## FModeToolkit::GetNoToolSelectedTextVisibility

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 670 · function

```
EVisibility FModeToolkit::GetNoToolSelectedTextVisibility() const
```

AST · строки 670–677

```
672 Если (InlineContentHolder)
674   Возвращает InlineContentHolder->GetContent() == SNullWidget::NullWidget ? EVisibility::Visible : EVisibility::Collapsed
676 Возвращает EVisibility::Collapsed
```

<a id="sym-1134575"></a>

## FModeToolkit::MakeModeToolbarTab

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 679 · function

```
TSharedRef<SDockTab> FModeToolkit::MakeModeToolbarTab(const FSpawnTabArgs & Args)
```

AST · строки 679–693

```
681 Объявляет — TSharedRef<SDockTab> ToolbarTabRef = SNew(SDockTab) .Label(NSLOCTEXT("EditorModes", "EditorModesToolbarTitle", "Mode Toolbar")) .ContentPadding(0.0f) [ SAssignNew(ModeToolbarBox, SVerticalBox) ];
689 Записывает в ModeToolbarTab значение ToolbarTabRef
690 Вызывает SpawnOrUpdateModeToolbar()
691 Возвращает ToolbarTabRef
```

<a id="sym-1134576"></a>

## FModeToolkit::RequestModeUITabs

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 695 · function

```
void FModeToolkit::RequestModeUITabs()
```

AST · строки 695–713

```
697 Если (ModeUILayer.IsValid())
699   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
700   Записывает в PrimaryTabInfo.OnSpawnTab значение FOnSpawnTab::CreateSP(SharedThis(this), &FModeToolkit::CreatePrimaryModePanel)
701   Записывает в PrimaryTabInfo.TabLabel значение LOCTEXT("ModesToolboxTab", "Mode Toolbox")
702   Записывает в PrimaryTabInfo.TabTooltip значение LOCTEXT("ModesToolboxTabTooltipText", "Open the  Modes tab, which contains the active editor mode's settings.")
703   Вызывает ModeUILayerPtr->SetModePanelInfo(UAssetEditorUISubsystem::TopLeftTabID, PrimaryTabInfo)
704   Если (!HasIntegratedToolPalettes() && !HasToolkitBuilder())
707     Записывает в ToolbarInfo.OnSpawnTab значение FOnSpawnTab::CreateSP(SharedThis(this), &FModeToolkit::MakeModeToolbarTab)
708     Записывает в ToolbarInfo.TabLabel значение LOCTEXT("ModesToolbarTab", "Mode Toolbar")
709     Записывает в ToolbarInfo.TabTooltip значение LOCTEXT("LevelEditorModesToolbarTabTooltipText", "Opens a toolbar for the active editor mode")
710     Вызывает ModeUILayerPtr->SetModePanelInfo(UAssetEditorUISubsystem::VerticalToolbarID, ToolbarInfo)
```

<a id="sym-1134577"></a>

## FModeToolkit::OnModeIDChanged

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 715 · function

```
void FModeToolkit::OnModeIDChanged(const FEditorModeID & InID,bool bIsEntering)
```

AST · строки 715–724

```
717 Если (const FEditorModeInfo* ModeInfo = GetEditorModeInfo())
719   Если (ModeInfo->ID != NAME_None && ModeInfo->ID == InID && bIsEntering)
721     Вызывает FToolkitManager::Get().RegisterNewToolkit(SharedThis(this))
```

<a id="sym-1134578"></a>

## FModeToolkit::GetEditorModeInfo

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 726 · function

```
const FEditorModeInfo * FModeToolkit::GetEditorModeInfo() const
```

AST · строки 726–738

```
728 Если (const FEdMode* EdMode = GetEditorMode())
730   Возвращает &EdMode->GetModeInfo()
732 Иначе
732   Если (OwningEditorMode.IsValid())
734     Возвращает &OwningEditorMode->GetModeInfo()
737 Возвращает nullptr
```

<a id="sym-1134579"></a>

## FModeToolkit::ShouldShowModeToolbar

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 740 · function

```
bool FModeToolkit::ShouldShowModeToolbar() const
```

AST · строки 740–743

```
742 Возвращает ActiveToolBarRows.Num() > 0
```

<a id="sym-1134580"></a>

## FModeToolkit::CreatePaletteWidget

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 745 · function

```
TSharedRef<SWidget> FModeToolkit::CreatePaletteWidget(TSharedPtr<FUICommandList> InCommandList,FName InToolbarCustomizationName,FName InPaletteName)
```

AST · строки 745–753

```
747 Объявляет — FUniformToolBarBuilder ModeToolbarBuilder(InCommandList, FMultiBoxCustomization(InToolbarCustomizationName));
748 Вызывает ModeToolbarBuilder.SetStyle(&FAppStyle::Get(), "PaletteToolBar")
750 Вызывает BuildToolPalette(InPaletteName, ModeToolbarBuilder)
752 Возвращает ModeToolbarBuilder.MakeWidget()
```

<a id="sym-1134581"></a>

## FModeToolkit::SpawnOrUpdateModeToolbar

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 755 · function

```
void FModeToolkit::SpawnOrUpdateModeToolbar()
```

AST · строки 755–768

```
757 Если (ShouldShowModeToolbar())
759   Если (ModeToolbarTab.IsValid())
761     Вызывает RebuildModeToolBar()
763   Иначе
763     Если (ModeUILayer.IsValid())
765       Вызывает ModeUILayer.Pin()->GetTabManager()->TryInvokeTab(UAssetEditorUISubsystem::VerticalToolbarID)
```

<a id="sym-1134582"></a>

## FModeToolkit::RebuildModeToolBar

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 770 · function

```
void FModeToolkit::RebuildModeToolBar()
```

AST · строки 770–892

```
772 Объявляет — TSharedPtr<SDockTab> ToolbarTabPtr = ModeToolbarTab.Pin();
773 Если (ToolbarTabPtr && HasToolkitBuilder())
775   Вызывает ToolbarTabPtr->SetParentDockTabStackTabWellHidden(true)
779 Объявляет — TSharedPtr<SVerticalBox> ModeToolbarBoxPinned = ModeToolbarBox.Pin();
780 Если (ModeToolbarTab.IsValid() && ModeToolbarBoxPinned)
782   Вызывает ModeToolbarBoxPinned->ClearChildren()
783   Объявляет — bool bExclusivePalettes = true;
784   Объявляет — TSharedRef<SVerticalBox> ToolBoxVBox = SNew(SVerticalBox);
786   Объявляет — TSharedRef< SUniformWrapPanel> PaletteTabBox = SNew(SUniformWrapPanel) .SlotPadding(FMargin(1.f, 2.f)) .HAlign(HAlign_Left);
789   Объявляет — TSharedRef< SWidgetSwitcher > PaletteSwitcher = SNew(SWidgetSwitcher);
791   Объявляет — int32 PaletteCount = ActiveToolBarRows.Num();
792   Если (PaletteCount > 0)
794     Цикл — for (int32 RowIdx = 0; RowIdx < PaletteCount; ++RowIdx)
796       Объявляет — const FEdModeToolbarRow& Row = ActiveToolBarRows[RowIdx];
797       Если (ensure(Row.ToolbarWidget.IsValid()))
799         Объявляет — TSharedRef<SWidget> PaletteWidget = Row.ToolbarWidget.ToSharedRef();
801         Записывает в bExclusivePalettes значение HasExclusiveToolPalettes()
803         Если (!bExclusivePalettes)
805           Операция — ToolBoxVBox->AddSlot() .AutoHeight() .Padding(FMargin(2.0, 2.0)) [ SNew(SExpandableArea) .AreaTitle(Row.DisplayName) .AreaTitleFont(FAppStyle::Get().GetFontStyle("NormalFont")) .BorderImage(FAppStyle::Get().GetBrush("PaletteToolbar.ExpandableAreaHeader")) .BodyBorderImage(FAppStyle::Get().GetBrush("PaletteToolbar.ExpandableAreaBody")) .HeaderPadding(FMargin(4.f)) .Padding(FMargin(4.0, 0.0)) .BodyContent() [ PaletteWidget ] ]
822         Иначе
825           Если (PaletteCount > 1)
827             Операция — PaletteTabBox->AddSlot() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToolPalette.DockingTab") .OnCheckStateChanged_Lambda([PaletteSwitcher, Row, this](const ECheckBoxState) { PaletteSwitcher->SetActiveWidget(Row.ToolbarWidget.ToSharedRef()); SetCurrentPalette(Row.PaletteName); } ) .IsChecked_Lambda([PaletteSwitcher, PaletteWidget]() -> ECheckBoxState { return PaletteSwitcher->GetActiveWidget() == PaletteWidget ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(STextBlock) .Text(Row.DisplayName) ] ]
844           Операция — PaletteSwitcher->AddSlot() [ PaletteWidget ]
852     Операция — ModeToolbarBoxPinned->AddSlot() .AutoHeight() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(FAppStyle::GetBrush("ToolPalette.DockingWell")) ] + SOverlay::Slot() [ PaletteTabBox ] ]
868     Операция — ModeToolbarBoxPinned->AddSlot() .AutoHeight() .Padding(1.f) [ SNew(SBox) .HeightOverride(PaletteSwitcher->GetNumWidgets() > 0 ? 45.f : 0.f) [ PaletteSwitcher ] ]
879     Операция — ModeToolbarBoxPinned->AddSlot() [ SNew(SScrollBox) + SScrollBox::Slot() [ ToolBoxVBox ] ]
889     Записывает в ModeToolbarPaletteSwitcher значение PaletteSwitcher
```

<a id="sym-1134583"></a>

## FModeToolkit::RebuildModeToolBar::__anon534a531e0502

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 831 · function

```
FModeToolkit::RebuildModeToolBar::__anon534a531e0502(const ECheckBoxState)
```

Лямбда AST · строки 831–834

```
831 Захват лямбды — [PaletteSwitcher, Row, this]
832 Вызывает PaletteSwitcher->SetActiveWidget(Row.ToolbarWidget.ToSharedRef())
833 Вызывает SetCurrentPalette(Row.PaletteName)
```

<a id="sym-1134584"></a>

## FModeToolkit::RebuildModeToolBar::__anon534a531e0602

Source/Editor/UnrealEd/Private/Toolkits/BaseToolkit.cpp, строка 836 · function

```
ECheckBoxState FModeToolkit::RebuildModeToolBar::__anon534a531e0602()
```

Лямбда AST · строки 836–836

```
836 Захват лямбды — [PaletteSwitcher, PaletteWidget]
836 Возвращает PaletteSwitcher->GetActiveWidget() == PaletteWidget ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1134585"></a>

## FConsoleCommandExecutor::StaticName

Source/Editor/UnrealEd/Private/Toolkits/FConsoleCommandExecutor.cpp, строка 13 · function

```
FName FConsoleCommandExecutor::StaticName()
```

AST · строки 13–17

```
15 Объявляет — static const FName CmdExecName = TEXT("Cmd");
16 Возвращает CmdExecName
```

<a id="sym-1134586"></a>

## FConsoleCommandExecutor::GetName

Source/Editor/UnrealEd/Private/Toolkits/FConsoleCommandExecutor.cpp, строка 19 · function

```
FName FConsoleCommandExecutor::GetName() const
```

Возвращает результат StaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает StaticName()
```

<a id="sym-1134587"></a>

## FConsoleCommandExecutor::GetDisplayName

Source/Editor/UnrealEd/Private/Toolkits/FConsoleCommandExecutor.cpp, строка 24 · function

```
FText FConsoleCommandExecutor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ConsoleCommandExecutorDisplayName", "Cmd". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("ConsoleCommandExecutorDisplayName", "Cmd")
```

<a id="sym-1134588"></a>

## FConsoleCommandExecutor::GetDescription

Source/Editor/UnrealEd/Private/Toolkits/FConsoleCommandExecutor.cpp, строка 29 · function

```
FText FConsoleCommandExecutor::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ConsoleCommandExecutorDescription", "Execute Unreal Console Commands". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("ConsoleCommandExecutorDescription", "Execute Unreal Console Commands")
```

<a id="sym-1134589"></a>

## FConsoleCommandExecutor::GetHintText

Source/Editor/UnrealEd/Private/Toolkits/FConsoleCommandExecutor.cpp, строка 34 · function

```
FText FConsoleCommandExecutor::GetHintText() const
```

Возвращает результат LOCTEXT с аргументами "ConsoleCommandExecutorHintText", "Enter Console Command". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает LOCTEXT("ConsoleCommandExecutorHintText", "Enter Console Command")
```

<a id="sym-1134590"></a>

## FConsoleCommandExecutor::GetSuggestedCompletions

Source/Editor/UnrealEd/Private/Toolkits/FConsoleCommandExecutor.cpp, строка 39 · function

```
void FConsoleCommandExecutor::GetSuggestedCompletions(const TCHAR * Input,TArray<FConsoleSuggestion> & Out)
```

AST · строки 39–62

```
41 Объявляет — auto OnConsoleVariable = [&Out](const TCHAR *Name, IConsoleObject* CVar) { if (CVar->IsEnabled()) { Out.Add(FConsoleSuggestion(Name, CVar->GetDetailedHelp().ToString())); } };
49 Объявляет — IConsoleManager& ConsoleManager = IConsoleManager::Get();
50 Вызывает ConsoleManager.ForEachConsoleObjectThatContains(FConsoleObjectVisitor::CreateLambda(OnConsoleVariable), Input)
51 Перебор — for (const FString& CommandName : GetDefault<UConsoleSettings>()->GetFilteredManualAutoCompleteCommands(Input))
53   Объявляет — FString HelpString;
55   Объявляет — const TCHAR* CommandNamePtr = *CommandName;
56   Если (IConsoleObject* CObj = ConsoleManager.FindConsoleObject(*FParse::Token(CommandNamePtr, /*UseEscape = */false), /*bTrackFrequentCalls = */false); CObj && CObj->IsEnabled())
58     Записывает в HelpString значение CObj->GetDetailedHelp().ToString()
60   Вызывает Out.Add(FConsoleSuggestion(CommandName, HelpString))
```

<a id="sym-1134591"></a>

## FConsoleCommandExecutor::GetSuggestedCompletions::__anon7d56ca840102

Source/Editor/UnrealEd/Private/Toolkits/FConsoleCommandExecutor.cpp, строка 42 · function

```
FConsoleCommandExecutor::GetSuggestedCompletions::__anon7d56ca840102(const TCHAR *Name, IConsoleObject* CVar)
```

Лямбда AST · строки 42–47

```
41 Захват лямбды — [&Out]
43 Если (CVar->IsEnabled())
45   Вызывает Out.Add(FConsoleSuggestion(Name, CVar->GetDetailedHelp().ToString()))
```

<a id="sym-1134592"></a>

## FConsoleCommandExecutor::GetExecHistory

Source/Editor/UnrealEd/Private/Toolkits/FConsoleCommandExecutor.cpp, строка 64 · function

```
void FConsoleCommandExecutor::GetExecHistory(TArray<FString> & Out)
```

AST · строки 64–67

```
66 Вызывает IConsoleManager::Get().GetConsoleHistory(TEXT(""), Out)
```

<a id="sym-1134593"></a>

## FConsoleCommandExecutor::Exec

Source/Editor/UnrealEd/Private/Toolkits/FConsoleCommandExecutor.cpp, строка 69 · function

```
bool FConsoleCommandExecutor::Exec(const TCHAR * Input)
```

AST · строки 69–86

```
71 Вызывает IConsoleManager::Get().AddConsoleHistoryEntry(TEXT(""), Input)
73 Объявляет — int32 Len = FCString::Strlen(Input);
74 Объявляет — TArray<TCHAR> Buffer;
75 Вызывает Buffer.AddZeroed(Len+1)
77 Объявляет — bool bHandled = false;
78 Объявляет — const TCHAR* ParseCursor = Input;
79 Цикл с условием — while (FParse::Line(&ParseCursor, Buffer.GetData(), Buffer.Num()))
81   Записывает в bHandled значение ExecInternal(Buffer.GetData()) || bHandled
85 Возвращает bHandled
```

<a id="sym-1134594"></a>

## FConsoleCommandExecutor::ExecInternal

Source/Editor/UnrealEd/Private/Toolkits/FConsoleCommandExecutor.cpp, строка 88 · function

```
bool FConsoleCommandExecutor::ExecInternal(const TCHAR * Input) const
```

AST · строки 88–152

```
90 Объявляет — bool bWasHandled = false;
91 Объявляет — UWorld* World = nullptr;
92 Объявляет — UWorld* OldWorld = nullptr;
95 Если (GIsEditor && GEditor->PlayWorld && !GIsPlayInEditorWorld)
97   Записывает в World значение GEditor->PlayWorld
98   Записывает в OldWorld значение SetPlayInEditorWorld(GEditor->PlayWorld)
101 Объявляет — ULocalPlayer* Player = GEngine->GetDebugLocalPlayer();
102 Если (Player)
104   Объявляет — UWorld* PlayerWorld = Player->GetWorld();
105   Если (!World)
107     Записывает в World значение PlayerWorld
109   Записывает в bWasHandled значение Player->Exec(PlayerWorld, Input, *GLog)
112 Если (!World)
114   Записывает в World значение GEditor->GetEditorWorldContext().World()
116 Если (World)
118   Если (!bWasHandled)
120     Объявляет — AGameModeBase* const GameMode = World->GetAuthGameMode();
121     Объявляет — AGameStateBase* const GameState = World->GetGameState();
122     Если (GameMode && GameMode->ProcessConsoleExec(Input, *GLog, nullptr))
124       Записывает в bWasHandled значение true
126     Иначе
126       Если (GameState && GameState->ProcessConsoleExec(Input, *GLog, nullptr))
128         Записывает в bWasHandled значение true
132   Если (!bWasHandled && !Player)
134     Если (GIsEditor)
136       Записывает в bWasHandled значение GEditor->Exec(World, Input, *GLog)
138     Иначе
140       Записывает в bWasHandled значение GEngine->Exec(World, Input, *GLog)
146 Если (OldWorld)
148   Вызывает RestoreEditorWorld(OldWorld)
151 Возвращает bWasHandled
```

<a id="sym-1134595"></a>

## FConsoleCommandExecutor::AllowHotKeyClose

Source/Editor/UnrealEd/Private/Toolkits/FConsoleCommandExecutor.cpp, строка 154 · function

```
bool FConsoleCommandExecutor::AllowHotKeyClose() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 154–157

```
156 Возвращает true
```

<a id="sym-1134596"></a>

## FConsoleCommandExecutor::AllowMultiLine

Source/Editor/UnrealEd/Private/Toolkits/FConsoleCommandExecutor.cpp, строка 159 · function

```
bool FConsoleCommandExecutor::AllowMultiLine() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–162

```
161 Возвращает true
```

<a id="sym-1134597"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/UnrealEd/Private/Toolkits/GlobalEditorCommonCommands.cpp, строка 29 · function

```
UE_DEFINE_TCOMMANDS(FGlobalEditorCommonCommands)
```

Границы Ctags · строки 29–38

```
34 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner("GlobalAssetPicker", FOnSpawnTab::CreateStatic(&FGlobalEditorCommonCommands::SpawnAssetPicker)) .SetDisplayName(LOCTEXT("AssetPickerTabTitle", "Open Asset")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.SummonOpenAssetDialog")) .SetMenuType(ETabSpawnerMenuType::Hidden)
```

<a id="sym-1134598"></a>

## FGlobalEditorCommonCommands::~FGlobalEditorCommonCommands

Source/Editor/UnrealEd/Private/Toolkits/GlobalEditorCommonCommands.cpp, строка 41 · function

```
FGlobalEditorCommonCommands::~FGlobalEditorCommonCommands()
```

AST · строки 41–44

```
43 Вызывает FGlobalTabmanager::Get()->UnregisterTabSpawner("GlobalAssetPicker")
```

<a id="sym-1134599"></a>

## FGlobalEditorCommonCommands::RegisterCommands

Source/Editor/UnrealEd/Private/Toolkits/GlobalEditorCommonCommands.cpp, строка 46 · function

```
void FGlobalEditorCommonCommands::RegisterCommands()
```

AST · строки 46–85

```
48 Вызывает UI_COMMAND(SummonControlTabNavigation, "Tab Navigation", "Summons a list of open assets and tabs, and navigates forwards in it.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Tab))
49 Вызывает UI_COMMAND(SummonControlTabNavigationAlternate, "Tab Navigation", "Summons a list of open assets and tabs, and navigates forward in its.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Command, EKeys::Tab))
51 Вызывает UI_COMMAND(SummonControlTabNavigationBackwards, "Tab Navigation Backwards", "Summons a list of open assets and tabs, and navigates backwards in it.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::Tab))
52 Вызывает UI_COMMAND(SummonControlTabNavigationBackwardsAlternate, "Tab Navigation Backwards", "Summons a list of open assets and tabs, and navigates backwards in it.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Command | EModifierKey::Shift, EKeys::Tab))
54 Вызывает UI_COMMAND(SummonOpenAssetDialog, "Open Asset...", "Summons an asset picker", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::P))
55 Вызывает UI_COMMAND(SummonOpenAssetDialogAlternate, "Open Asset...", "Summons an asset picker", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt | EModifierKey::Shift, EKeys::O))
56 Вызывает UI_COMMAND(FindInContentBrowser, "Browse to Asset(s)", "Browses and selects the associated asset(s) in the most recently used Content Browser (summoning one if necessary)", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::B))
58 Вызывает UI_COMMAND(OpenConsoleCommandBox, "Open Console Command Box", "Opens an edit box where you can type in a console command", EUserInterfaceActionType::Button, FInputChord(EKeys::Tilde))
59 Вызывает UI_COMMAND(SelectNextConsoleExecutor, "Iterate Console Executor", "Iterates through active Console Executors (Python, Cmd, etc.)", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Tilde))
61 Вызывает UI_COMMAND(OpenOutputLogDrawer, "Open Output Log Drawer", "Opens the output log drawer from the active asset editor status bar", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::Tilde))
63 Вызывает UI_COMMAND(OpenDocumentation, "Open Documentation...", "Opens documentation for this tool", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::F1))
65 Вызывает UI_COMMAND(OpenLevel, "Open Level...", "Loads an existing level", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::O))
67 Ветка препроцессора — #if PLATFORM_MAC
69   Вызывает UI_COMMAND(OpenContentBrowserDrawer, "Open Content Browser Drawer", "Opens the content browser drawer from the status bar and focuses the search field", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Command, EKeys::SpaceBar))
70   Ветка препроцессора — #else
71     Вызывает UI_COMMAND(OpenContentBrowserDrawer, "Open Content Browser Drawer", "Opens the content browser drawer from the status bar and focuses the search field", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::SpaceBar))
74 Вызывает UI_COMMAND(OpenFindInAllBlueprints, "Open Find in all Blueprints", "Opens the Find in all Blueprints dialogue", EUserInterfaceActionType::Button, FInputChord())
76 Ветка препроцессора — #if PLATFORM_MAC
77   Объявляет — EModifierKey::Type ModifierKey = EModifierKey::Command;
78   Ветка препроцессора — #else
79     Объявляет — EModifierKey::Type ModifierKey = EModifierKey::Control;
82 Вызывает UI_COMMAND(OpenEditorPreferences, "Editor Preferences...", "Configure the behavior and features of the Unreal Editor.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt | ModifierKey, EKeys::E))
83 Вызывает UI_COMMAND(OpenKeyboardShortcuts, "Keyboard Shortcuts...", "Configure the keyboard shortcuts of the Unreal Editor.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt | ModifierKey, EKeys::K))
84 Вызывает UI_COMMAND(OpenProjectSettings, "Project Settings...", "Change the settings of the currently loaded project.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt | ModifierKey, EKeys::P))
```

<a id="sym-1134600"></a>

## FGlobalEditorCommonCommands::MapActions

Source/Editor/UnrealEd/Private/Toolkits/GlobalEditorCommonCommands.cpp, строка 87 · function

```
void FGlobalEditorCommonCommands::MapActions(TSharedRef<FUICommandList> & ToolkitCommands)
```

AST · строки 87–159

```
89 Вызывает Register()
91 Объявляет — FGlobalEditorCommonCommands& GlobalEditorCommands = Get();
93 Вызывает ToolkitCommands->MapAction( GlobalEditorCommands.SummonControlTabNavigation, FExecuteAction::CreateStatic(&FGlobalEditorCommonCommands::OnPressedCtrlTab, GlobalEditorCommands.SummonControlTabNavigation))
97 Вызывает ToolkitCommands->MapAction( GlobalEditorCommands.SummonControlTabNavigationAlternate, FExecuteAction::CreateStatic(&FGlobalEditorCommonCommands::OnPressedCtrlTab, GlobalEditorCommands.SummonControlTabNavigationAlternate))
101 Вызывает ToolkitCommands->MapAction( GlobalEditorCommands.SummonControlTabNavigationBackwards, FExecuteAction::CreateStatic(&FGlobalEditorCommonCommands::OnPressedCtrlTab, GlobalEditorCommands.SummonControlTabNavigationBackwards))
105 Вызывает ToolkitCommands->MapAction( GlobalEditorCommands.SummonControlTabNavigationBackwardsAlternate, FExecuteAction::CreateStatic(&FGlobalEditorCommonCommands::OnPressedCtrlTab, GlobalEditorCommands.SummonControlTabNavigationBackwardsAlternate))
109 Вызывает ToolkitCommands->MapAction( GlobalEditorCommands.SummonOpenAssetDialog, FExecuteAction::CreateStatic(&FGlobalEditorCommonCommands::OnSummonedAssetPicker))
113 Вызывает ToolkitCommands->MapAction( GlobalEditorCommands.SummonOpenAssetDialogAlternate, FExecuteAction::CreateStatic(&FGlobalEditorCommonCommands::OnSummonedAssetPicker))
117 Вызывает ToolkitCommands->MapAction( GlobalEditorCommands.OpenConsoleCommandBox, FExecuteAction::CreateStatic(&FGlobalEditorCommonCommands::OnSummonedConsoleCommandBox))
121 Вызывает ToolkitCommands->MapAction( GlobalEditorCommands.OpenContentBrowserDrawer, FExecuteAction::CreateStatic(&FGlobalEditorCommonCommands::OnOpenContentBrowserDrawer))
125 Вызывает ToolkitCommands->MapAction( GlobalEditorCommands.OpenOutputLogDrawer, FExecuteAction::CreateStatic(&FGlobalEditorCommonCommands::OnOpenOutputLogDrawer))
129 Вызывает ToolkitCommands->MapAction( GlobalEditorCommands.OpenLevel, FExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::OpenLevel), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::OpenLevel_CanExecute))
134 Вызывает ToolkitCommands->MapAction( GlobalEditorCommands.OpenFindInAllBlueprints, FExecuteAction::CreateStatic(&FGlobalEditorCommonCommands::OnOpenFindInAllBlueprints))
139 Объявляет — FName CategoryName = NAME_None;
140 Объявляет — FName SectionName = NAME_None;
141 Если (IMainFrameModule* MainFrameModule = FModuleManager::GetModulePtr<IMainFrameModule>("MainFrame"))
143   Вызывает MainFrameModule->GetEditorSettingsDefaultSelectionOverride(CategoryName, SectionName)
146 Вызывает ToolkitCommands->MapAction( GlobalEditorCommands.OpenEditorPreferences, FExecuteAction::CreateStatic(&FGlobalEditorCommonCommands::OpenSettings, FName("Editor"), CategoryName, SectionName))
150 Вызывает ToolkitCommands->MapAction( GlobalEditorCommands.OpenKeyboardShortcuts, FExecuteAction::CreateStatic(&FGlobalEditorCommonCommands::OpenSettings, FName("InputBinding"), FName("Shortcuts"), FName("InputBindings")))
154 Записывает в CategoryName значение NAME_None
155 Записывает в SectionName значение NAME_None
156 Вызывает ToolkitCommands->MapAction( GlobalEditorCommands.OpenProjectSettings, FExecuteAction::CreateStatic(&FGlobalEditorCommonCommands::OpenSettings, FName("Project"), CategoryName, SectionName))
```

<a id="sym-1134601"></a>

## FGlobalEditorCommonCommands::OnPressedCtrlTab

Source/Editor/UnrealEd/Private/Toolkits/GlobalEditorCommonCommands.cpp, строка 161 · function

```
void FGlobalEditorCommonCommands::OnPressedCtrlTab(TSharedPtr<FUICommandInfo> TriggeringCommand)
```

AST · строки 161–172

```
163 Если (!SGlobalTabSwitchingDialog::IsAlreadyOpen())
165   Объявляет — const FVector2D TabListSize(700.0f, 486.0f);
168   Объявляет — TSharedRef<SWidget> ActualWidget = SNew(SGlobalTabSwitchingDialog, TabListSize, *TriggeringCommand->GetFirstValidChord());
170   Вызывает OpenPopupMenu(ActualWidget, TabListSize)
```

<a id="sym-1134602"></a>

## FGlobalEditorCommonCommands::SpawnAssetPicker

Source/Editor/UnrealEd/Private/Toolkits/GlobalEditorCommonCommands.cpp, строка 174 · function

```
TSharedRef<SDockTab> FGlobalEditorCommonCommands::SpawnAssetPicker(const FSpawnTabArgs & InArgs)
```

AST · строки 174–194

```
176 Объявляет — const FVector2D AssetPickerSize(600.0f, 586.0f);
178 Объявляет — TSharedRef<SWidget> ActualWidget = SNew(SGlobalOpenAssetDialog, AssetPickerSize);
187 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
190 Вызывает DockTab->SetContent(ActualWidget)
192 Возвращает DockTab
```

<a id="sym-1134603"></a>

## FGlobalEditorCommonCommands::OnSummonedAssetPicker

Source/Editor/UnrealEd/Private/Toolkits/GlobalEditorCommonCommands.cpp, строка 196 · function

```
void FGlobalEditorCommonCommands::OnSummonedAssetPicker()
```

AST · строки 196–207

```
198 Если (TSharedPtr<SDockTab> AssetPickerTab = FGlobalTabmanager::Get()->FindExistingLiveTab(FTabId("GlobalAssetPicker")))
200   Вызывает AssetPickerTab->RequestCloseTab()
202 Иначе
204   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId("GlobalAssetPicker"))
```

<a id="sym-1134604"></a>

## FGlobalEditorCommonCommands::OpenPopupMenu

Source/Editor/UnrealEd/Private/Toolkits/GlobalEditorCommonCommands.cpp, строка 209 · function

```
TSharedPtr<IMenu> FGlobalEditorCommonCommands::OpenPopupMenu(TSharedRef<SWidget> WindowContents,const FVector2D & PopupDesiredSize)
```

AST · строки 209–233

```
212 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().GetActiveTopLevelRegularWindow();
213 Объявляет — FVector2D WindowPosition = FSlateApplication::Get().GetCursorPos();
214 Если (!ParentWindow.IsValid())
216   Объявляет — TSharedPtr<SDockTab> LevelEditorTab = FModuleManager::Get().GetModuleChecked<FLevelEditorModule>("LevelEditor").GetLevelEditorTab();
217   Записывает в ParentWindow значение LevelEditorTab->GetParentWindow()
218   Вызывает check(ParentWindow.IsValid())
221 Если (ParentWindow.IsValid())
223   Объявляет — FSlateRect ParentMonitorRect = ParentWindow->GetFullScreenInfo();
224   Объявляет — const FVector2D MonitorCenter((ParentMonitorRect.Right + ParentMonitorRect.Left) * 0.5f, (ParentMonitorRect.Top + ParentMonitorRect.Bottom) * 0.5f);
225   Записывает в WindowPosition значение MonitorCenter - PopupDesiredSize * 0.5f
228   Объявляет — FPopupTransitionEffect TransitionEffect(FPopupTransitionEffect::None);
229   Возвращает FSlateApplication::Get().PushMenu(ParentWindow.ToSharedRef(), FWidgetPath(), WindowContents, WindowPosition, TransitionEffect, /*bFocusImmediately=*/ true)
232 Возвращает TSharedPtr<IMenu>()
```

<a id="sym-1134605"></a>

## FGlobalEditorCommonCommands::OpenSettings

Source/Editor/UnrealEd/Private/Toolkits/GlobalEditorCommonCommands.cpp, строка 235 · function

```
void FGlobalEditorCommonCommands::OpenSettings(FName InContainerName,FName InCategoryName,FName InSectionName)
```

AST · строки 235–238

```
237 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer(InContainerName, InCategoryName, InSectionName)
```

<a id="sym-1134606"></a>

## CloseDebugConsole

Source/Editor/UnrealEd/Private/Toolkits/GlobalEditorCommonCommands.cpp, строка 240 · function

```
void CloseDebugConsole()
```

AST · строки 240–244

```
242 Объявляет — FOutputLogModule& OutputLogModule = FModuleManager::LoadModuleChecked< FOutputLogModule >(TEXT("OutputLog"));
243 Вызывает OutputLogModule.CloseDebugConsole()
```

<a id="sym-1134607"></a>

## FGlobalEditorCommonCommands::OnSummonedConsoleCommandBox

Source/Editor/UnrealEd/Private/Toolkits/GlobalEditorCommonCommands.cpp, строка 246 · function

```
void FGlobalEditorCommonCommands::OnSummonedConsoleCommandBox()
```

AST · строки 246–278

```
248 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().GetActiveTopLevelWindow();
249 Если (!ParentWindow.IsValid())
251   Если (TSharedPtr<SDockTab> ActiveTab = FGlobalTabmanager::Get()->GetActiveTab())
253     Если (TSharedPtr<FTabManager> ActiveTabManager = ActiveTab->GetTabManagerPtr())
255       Если (TSharedPtr<SDockTab> ActiveMajorTab = FGlobalTabmanager::Get()->GetMajorTabForTabManager(ActiveTabManager.ToSharedRef()))
257         Записывает в ParentWindow значение ActiveMajorTab->GetParentWindow()
263 Если (ParentWindow.IsValid() && ParentWindow->GetType() == EWindowType::Normal)
265   Объявляет — TSharedRef<SWindow> WindowRef = ParentWindow.ToSharedRef();
266   Объявляет — FOutputLogModule& OutputLogModule = FModuleManager::LoadModuleChecked<FOutputLogModule>(TEXT("OutputLog"));
268   Если (!GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->ToggleDebugConsole(ParentWindow.ToSharedRef()))
271     Объявляет — FDebugConsoleDelegates Delegates;
272     Записывает в Delegates.OnConsoleCommandExecuted значение FSimpleDelegate::CreateStatic(&CloseDebugConsole)
273     Записывает в Delegates.OnCloseConsole значение FSimpleDelegate::CreateStatic(&CloseDebugConsole)
275     Вызывает OutputLogModule.ToggleDebugConsoleForWindow(WindowRef, EDebugConsoleStyle::Compact, Delegates)
```

<a id="sym-1134608"></a>

## FGlobalEditorCommonCommands::OnOpenContentBrowserDrawer

Source/Editor/UnrealEd/Private/Toolkits/GlobalEditorCommonCommands.cpp, строка 280 · function

```
void FGlobalEditorCommonCommands::OnOpenContentBrowserDrawer()
```

AST · строки 280–283

```
282 Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->ToggleContentBrowserDrawer()
```

<a id="sym-1134609"></a>

## FGlobalEditorCommonCommands::OnOpenOutputLogDrawer

Source/Editor/UnrealEd/Private/Toolkits/GlobalEditorCommonCommands.cpp, строка 285 · function

```
void FGlobalEditorCommonCommands::OnOpenOutputLogDrawer()
```

AST · строки 285–288

```
287 Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->OpenOutputLogDrawer()
```

<a id="sym-1134610"></a>

## FGlobalEditorCommonCommands::OnOpenFindInAllBlueprints

Source/Editor/UnrealEd/Private/Toolkits/GlobalEditorCommonCommands.cpp, строка 290 · function

```
void FGlobalEditorCommonCommands::OnOpenFindInAllBlueprints()
```

AST · строки 290–296

```
292 Если (const TSharedPtr<SFindInBlueprints> Dialogue = FFindInBlueprintSearchManager::Get().GetGlobalFindResults())
294   Вызывает Dialogue->FocusForUse(false)
```

<a id="sym-1134611"></a>

## SGlobalOpenAssetDialog::Construct

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.cpp, строка 29 · function

```
void SGlobalOpenAssetDialog::Construct(const FArguments & InArgs,FVector2D InSize)
```

AST · строки 29–73

```
31 Объявляет — IContentBrowserSingleton& ContentBrowser = GetContentBrowser();
33 Объявляет — FAssetPickerConfig AssetPickerConfig;
34 Записывает в AssetPickerConfig.OnAssetDoubleClicked значение FOnAssetSelected::CreateSP(this, &SGlobalOpenAssetDialog::OnAssetSelectedFromPicker)
35 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateSP(this, &SGlobalOpenAssetDialog::OnPressedEnterOnAssetsInPicker)
36 Записывает в AssetPickerConfig.OnGetAssetContextMenu значение FOnGetAssetContextMenu::CreateSP(this, &SGlobalOpenAssetDialog::OnGetAssetContextMenu)
37 Вызывает AssetPickerConfig.GetCurrentSelectionDelegates.Add(&GetCurrentSelectionDelegate)
38 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
39 Записывает в AssetPickerConfig.bAllowNullSelection значение false
40 Записывает в AssetPickerConfig.bShowBottomToolbar значение true
41 Записывает в AssetPickerConfig.bAutohideSearchBar значение false
42 Записывает в AssetPickerConfig.bCanShowClasses значение false
43 Записывает в AssetPickerConfig.bAddFilterUI значение true
44 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("GlobalAssetPicker")
46 Если (!UToolMenus::Get()->IsMenuRegistered(GlobalOpenAssetDialogUtils::ContextMenuName))
48   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(GlobalOpenAssetDialogUtils::ContextMenuName);
49   Объявляет — FToolMenuSection& AssetSection = Menu->AddSection("Asset", LOCTEXT("AssetSectionLabel", "Asset"));
50   Вызывает AssetSection.AddMenuEntry(FGlobalEditorCommonCommands::Get().FindInContentBrowser)
53 Записывает в Commands значение MakeShared<FUICommandList>()
54 Вызывает Commands->MapAction(FGlobalEditorCommonCommands::Get().FindInContentBrowser, FUIAction( FExecuteAction::CreateSP(this, &SGlobalOpenAssetDialog::FindInContentBrowser), FCanExecuteAction::CreateSP(this, &SGlobalOpenAssetDialog::AreAnyAssetsSelected) ))
59 Операция — ChildSlot [ SNew(SBox) .WidthOverride(static_cast<float>(InSize.X)) .HeightOverride(static_cast<float>(InSize.Y)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ ContentBrowser.CreateAssetPicker(AssetPickerConfig) ] ] ]
```

<a id="sym-1134612"></a>

## SGlobalOpenAssetDialog::OnPreviewKeyDown

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.cpp, строка 76 · function

```
FReply SGlobalOpenAssetDialog::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 76–85

```
78 Если (InKeyEvent.GetKey() == EKeys::Escape)
80   Вызывает RequestCloseAssetPicker()
81   Возвращает FReply::Handled()
84 Возвращает FReply::Unhandled()
```

<a id="sym-1134613"></a>

## SGlobalOpenAssetDialog::OnKeyDown

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.cpp, строка 87 · function

```
FReply SGlobalOpenAssetDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 87–95

```
89 Если (Commands->ProcessCommandBindings(InKeyEvent))
91   Возвращает FReply::Handled()
94 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1134614"></a>

## SGlobalOpenAssetDialog::OnAssetSelectedFromPicker

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.cpp, строка 97 · function

```
void SGlobalOpenAssetDialog::OnAssetSelectedFromPicker(const FAssetData & AssetData)
```

AST · строки 97–105

```
99 Если (UObject* ObjectToEdit = AssetData.GetAsset())
101   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ObjectToEdit)
104 Вызывает RequestCloseAssetPicker()
```

<a id="sym-1134615"></a>

## SGlobalOpenAssetDialog::OnPressedEnterOnAssetsInPicker

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.cpp, строка 107 · function

```
void SGlobalOpenAssetDialog::OnPressedEnterOnAssetsInPicker(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 107–118

```
109 Цикл — for (auto AssetIt = SelectedAssets.CreateConstIterator(); AssetIt; ++AssetIt)
111   Если (UObject* ObjectToEdit = AssetIt->GetAsset())
113     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ObjectToEdit)
117 Вызывает RequestCloseAssetPicker()
```

<a id="sym-1134616"></a>

## SGlobalOpenAssetDialog::RequestCloseAssetPicker

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.cpp, строка 120 · function

```
void SGlobalOpenAssetDialog::RequestCloseAssetPicker()
```

AST · строки 120–126

```
122 Если (TSharedPtr<SDockTab> AssetPickerTab = FGlobalTabmanager::Get()->FindExistingLiveTab(FTabId("GlobalAssetPicker")))
124   Вызывает AssetPickerTab->RequestCloseTab()
```

<a id="sym-1134617"></a>

## SGlobalOpenAssetDialog::OnGetAssetContextMenu

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.cpp, строка 128 · function

```
TSharedPtr<SWidget> SGlobalOpenAssetDialog::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets) const
```

AST · строки 128–136

```
130 Если (SelectedAssets.IsEmpty())
132   Возвращает nullptr
135 Возвращает UToolMenus::Get()->GenerateWidget(GlobalOpenAssetDialogUtils::ContextMenuName, FToolMenuContext(Commands))
```

<a id="sym-1134618"></a>

## SGlobalOpenAssetDialog::GetContentBrowser

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.cpp, строка 138 · function

```
IContentBrowserSingleton & SGlobalOpenAssetDialog::GetContentBrowser() const
```

Границы Ctags · строки 138–141

```
140 Возвращает FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")).Get()
```

<a id="sym-1134619"></a>

## SGlobalOpenAssetDialog::FindInContentBrowser

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.cpp, строка 143 · function

```
void SGlobalOpenAssetDialog::FindInContentBrowser()
```

AST · строки 143–147

```
145 Вызывает GetContentBrowser().SyncBrowserToAssets(GetCurrentSelectionDelegate.Execute())
146 Вызывает RequestCloseAssetPicker()
```

<a id="sym-1134620"></a>

## SGlobalOpenAssetDialog::AreAnyAssetsSelected

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.cpp, строка 149 · function

```
bool SGlobalOpenAssetDialog::AreAnyAssetsSelected() const
```

AST · строки 149–152

```
151 Возвращает !GetCurrentSelectionDelegate.Execute().IsEmpty()
```

<a id="sym-1134621"></a>

## SGlobalOpenAssetDialog::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.h, строка 17 · function

```
SGlobalOpenAssetDialog::SLATE_BEGIN_ARGS(SGlobalOpenAssetDialog)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1134622"></a>

## SGlobalOpenAssetDialog::Construct

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.h, строка 21 · prototype

```
void SGlobalOpenAssetDialog::Construct(const FArguments & InArgs,FVector2D InSize)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134611)

<a id="sym-1134623"></a>

## SGlobalOpenAssetDialog::OnPreviewKeyDown

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.h, строка 24 · prototype

```
FReply SGlobalOpenAssetDialog::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134612)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1134624"></a>

## SGlobalOpenAssetDialog::OnKeyDown

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.h, строка 25 · prototype

```
FReply SGlobalOpenAssetDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134613)

<a id="sym-1134625"></a>

## SGlobalOpenAssetDialog::OnAssetSelectedFromPicker

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.h, строка 29 · prototype

```
void SGlobalOpenAssetDialog::OnAssetSelectedFromPicker(const struct FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134614)

<a id="sym-1134626"></a>

## SGlobalOpenAssetDialog::OnPressedEnterOnAssetsInPicker

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.h, строка 30 · prototype

```
void SGlobalOpenAssetDialog::OnPressedEnterOnAssetsInPicker(const TArray<struct FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134615)

<a id="sym-1134627"></a>

## SGlobalOpenAssetDialog::RequestCloseAssetPicker

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.h, строка 31 · prototype

```
void SGlobalOpenAssetDialog::RequestCloseAssetPicker()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134616)

<a id="sym-1134628"></a>

## SGlobalOpenAssetDialog::OnGetAssetContextMenu

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.h, строка 33 · prototype

```
TSharedPtr<SWidget> SGlobalOpenAssetDialog::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134617)

<a id="sym-1134629"></a>

## SGlobalOpenAssetDialog::GetContentBrowser

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.h, строка 34 · prototype

```
class:IContentBrowserSingleton & SGlobalOpenAssetDialog::GetContentBrowser() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134618)

<a id="sym-1134630"></a>

## SGlobalOpenAssetDialog::FindInContentBrowser

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.h, строка 36 · prototype

```
void SGlobalOpenAssetDialog::FindInContentBrowser()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134619)

<a id="sym-1134631"></a>

## SGlobalOpenAssetDialog::AreAnyAssetsSelected

Source/Editor/UnrealEd/Private/Toolkits/SGlobalOpenAssetDialog.h, строка 37 · prototype

```
bool SGlobalOpenAssetDialog::AreAnyAssetsSelected() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134620)

<a id="sym-1134632"></a>

## FTabSwitchingListItemBase::FTabSwitchingListItemBase

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 38 · function

```
FTabSwitchingListItemBase::FTabSwitchingListItemBase()
```

AST · строки 38–41

```
39 Инициализирует — : LastAccessTime(0.0)
40 Пустое тело функции.
```

<a id="sym-1134633"></a>

## FTabSwitchingListItemBase::~FTabSwitchingListItemBase

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 43 · function

```
FTabSwitchingListItemBase::~FTabSwitchingListItemBase()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1134634"></a>

## FTabSwitchingListItemBase::CreateWidget

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 45 · function

```
TSharedRef<SWidget> FTabSwitchingListItemBase::CreateWidget(TSharedPtr<class FAssetThumbnailPool> AssetThumbnailPool)
```

AST · строки 45–48

```
47 Возвращает SNullWidget::NullWidget
```

<a id="sym-1134635"></a>

## FTabSwitchingListItemBase::GetTypeString

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 50 · function

```
FText FTabSwitchingListItemBase::GetTypeString() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает FText::GetEmpty()
```

<a id="sym-1134636"></a>

## FTabSwitchingListItemBase::GetPathString

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 55 · function

```
FText FTabSwitchingListItemBase::GetPathString() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FText::GetEmpty()
```

<a id="sym-1134637"></a>

## FTabSwitchingListItemBase::ActivateTab

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 60 · function

```
void FTabSwitchingListItemBase::ActivateTab()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1134638"></a>

## FTabSwitchingListItemBase::ShowInContentBrowser

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 62 · function

```
void FTabSwitchingListItemBase::ShowInContentBrowser()
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-1134639"></a>

## FTabSwitchingListItemBase::GetAssociatedTabManager

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 66 · function

```
TSharedPtr<FTabManager> FTabSwitchingListItemBase::GetAssociatedTabManager()
```

AST · строки 66–69

```
68 Возвращает TSharedPtr<FTabManager>()
```

<a id="sym-1134640"></a>

## FTabSwitchingListItem_Asset::FTabSwitchingListItem_Asset

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 80 · function

```
FTabSwitchingListItem_Asset::FTabSwitchingListItem_Asset(UObject * InAsset)
```

AST · строки 80–87

```
81 Инициализирует — : MyAsset(InAsset)
83 Если (IAssetEditorInstance* EditorInstance = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(MyAsset, /*bFocusIfOpen=*/ false))
85   Записывает в LastAccessTime значение EditorInstance->GetLastActivationTime()
```

<a id="sym-1134641"></a>

## FTabSwitchingListItem_Asset::CreateWidget

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 89 · function

```
TSharedRef<SWidget> FTabSwitchingListItem_Asset::CreateWidget(TSharedPtr<class FAssetThumbnailPool> AssetThumbnailPool)
```

AST · строки 89–128

```
92 Объявляет — const bool bDirtyState = MyAsset->GetOutermost()->IsDirty();
93 Объявляет — FFormatNamedArguments Args;
94 Вызывает Args.Add(TEXT("AssetName"), FText::AsCultureInvariant(MyAsset->GetName()))
95 Вызывает Args.Add(TEXT("DirtyState"), bDirtyState ? LOCTEXT("AssetModified", " [Modified]") : FText::GetEmpty())
96 Объявляет — FText AssetText = FText::Format(LOCTEXT("AssetEntryLabel", "{AssetName}{DirtyState}"), Args);
99 Объявляет — constexpr int32 ThumbnailSize = 32;
101 Объявляет — FAssetData AssetData(MyAsset);
102 Записывает в Thumbnail значение MakeShareable(new FAssetThumbnail(MyAsset, ThumbnailSize, ThumbnailSize, AssetThumbnailPool))
104 Объявляет — FAssetThumbnailConfig ThumbnailConfig;
106 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.f) [ SNew(SBox) .WidthOverride(static_cast<float>(ThumbnailSize)) .HeightOverride(static_cast<float>(ThumbnailSize)) [ Thumbnail->MakeThumbnailWidget(ThumbnailConfig) ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(5.f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ControlTabMenu.AssetNameStyle") .Text(AssetText) ]
```

<a id="sym-1134642"></a>

## FTabSwitchingListItem_Asset::ShowInContentBrowser

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 130 · function

```
void FTabSwitchingListItem_Asset::ShowInContentBrowser()
```

AST · строки 130–135

```
132 Объявляет — TArray<UObject*> ObjectsToSync;
133 Вызывает ObjectsToSync.Add(MyAsset)
134 Вызывает GEditor->SyncBrowserToObjects(ObjectsToSync)
```

<a id="sym-1134643"></a>

## FTabSwitchingListItem_Asset::GetTypeString

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 137 · function

```
FText FTabSwitchingListItem_Asset::GetTypeString() const
```

AST · строки 137–140

```
139 Возвращает MyAsset->GetClass()->GetDisplayNameText()
```

<a id="sym-1134644"></a>

## FTabSwitchingListItem_Asset::GetPathString

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 142 · function

```
FText FTabSwitchingListItem_Asset::GetPathString() const
```

AST · строки 142–145

```
144 Возвращает FText::AsCultureInvariant(MyAsset->GetOutermost()->GetName())
```

<a id="sym-1134645"></a>

## FTabSwitchingListItem_Asset::ActivateTab

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 147 · function

```
void FTabSwitchingListItem_Asset::ActivateTab()
```

AST · строки 147–157

```
149 Если (const TSharedPtr<FTabManager> AssetEditorTabManager = GetAssociatedTabManager())
151   Если (const TSharedPtr<SDockTab> DockTab = AssetEditorTabManager->GetOwnerTab())
154     Вызывает DockTab->ActivateInParent(ETabActivationCause::SetDirectly)
```

<a id="sym-1134646"></a>

## FTabSwitchingListItem_Asset::GetAssociatedTabManager

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 159 · function

```
TSharedPtr<FTabManager> FTabSwitchingListItem_Asset::GetAssociatedTabManager()
```

AST · строки 159–168

```
161 Объявляет — IAssetEditorInstance* Instance = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(MyAsset, /*bFocusIfOpen=*/ false);
162 Если (Instance)
164   Возвращает Instance->GetAssociatedTabManager()
167 Возвращает nullptr
```

<a id="sym-1134647"></a>

## FTabSwitchingListItem_World::MakeWorldItem

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 181 · function

```
TSharedPtr<FTabSwitchingListItem_World> FTabSwitchingListItem_World::MakeWorldItem()
```

AST · строки 181–199

```
183 Объявляет — UWorld* MyWorld = nullptr;
184 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
186   Если (Context.WorldType == EWorldType::PIE)
188     Записывает в MyWorld значение Context.World()
189     Выходит из ближайшего цикла или switch — break;
191   Иначе
191     Если (Context.WorldType == EWorldType::Editor)
193       Записывает в MyWorld значение Context.World()
197 Вызывает check(MyWorld != nullptr)
198 Возвращает MakeShareable(new FTabSwitchingListItem_World(MyWorld))
```

<a id="sym-1134648"></a>

## FTabSwitchingListItem_World::ActivateTab

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 201 · function

```
void FTabSwitchingListItem_World::ActivateTab()
```

AST · строки 201–211

```
203 Если (const TSharedPtr<FTabManager> LevelEditorTabManager = GetAssociatedTabManager())
205   Если (const TSharedPtr<SDockTab> DockTab = LevelEditorTabManager->GetOwnerTab())
208     Вызывает DockTab->ActivateInParent(ETabActivationCause::SetDirectly)
```

<a id="sym-1134649"></a>

## FTabSwitchingListItem_World::GetAssociatedTabManager

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 213 · function

```
TSharedPtr<FTabManager> FTabSwitchingListItem_World::GetAssociatedTabManager()
```

AST · строки 213–216

```
215 Возвращает FModuleManager::Get().GetModuleChecked<FLevelEditorModule>("LevelEditor").GetLevelEditorTabManager()
```

<a id="sym-1134650"></a>

## FTabSwitchingListItem_World::FTabSwitchingListItem_World

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 219 · function

```
FTabSwitchingListItem_World::FTabSwitchingListItem_World(UWorld * InWorld)
```

AST · строки 219–224

```
220 Инициализирует — : FTabSwitchingListItem_Asset(InWorld)
222 Объявляет — const TSharedPtr<SDockTab> LevelEditorTabPtr = FModuleManager::Get().GetModuleChecked<FLevelEditorModule>("LevelEditor").GetLevelEditorTab();
223 Записывает в LastAccessTime значение LevelEditorTabPtr->GetLastActivationTime()
```

<a id="sym-1134651"></a>

## FTabSwitchingListItem_DockTab::FTabSwitchingListItem_DockTab

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 230 · function

```
FTabSwitchingListItem_DockTab::FTabSwitchingListItem_DockTab(const TSharedPtr<SDockTab> & InTab)
```

AST · строки 230–233

```
231 Инициализирует — : DockTab(InTab)
232 Пустое тело функции.
```

<a id="sym-1134652"></a>

## FTabSwitchingListItem_DockTab::CreateWidget

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 235 · function

```
TSharedRef<SWidget> FTabSwitchingListItem_DockTab::CreateWidget(TSharedPtr<class FAssetThumbnailPool> AssetThumbnailPool)
```

AST · строки 235–267

```
237 Если (!DockTab.IsValid())
239   Возвращает SNullWidget::NullWidget
242 Объявляет — constexpr int32 ThumbnailSize = 32;
244 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.f) [ SNew(SBox) .WidthOverride(static_cast<float>(ThumbnailSize)) .HeightOverride(static_cast<float>(ThumbnailSize)) [ SNew(SImage) .Image(DockTab->GetTabIcon()) ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(5.f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ControlTabMenu.AssetNameStyle") .Text(DockTab->GetTabLabel()) ]
```

<a id="sym-1134653"></a>

## FTabSwitchingListItem_DockTab::ShowInContentBrowser

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 269 · function

```
void FTabSwitchingListItem_DockTab::ShowInContentBrowser()
```

AST · строки 269–272

```
270 Пустое тело функции.
```

<a id="sym-1134654"></a>

## FTabSwitchingListItem_DockTab::GetTypeString

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 274 · function

```
FText FTabSwitchingListItem_DockTab::GetTypeString() const
```

AST · строки 274–277

```
276 Возвращает DockTab.IsValid() ? DockTab->GetTabLabel() : FText::GetEmpty()
```

<a id="sym-1134655"></a>

## FTabSwitchingListItem_DockTab::GetPathString

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 279 · function

```
FText FTabSwitchingListItem_DockTab::GetPathString() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает FText::GetEmpty()
```

<a id="sym-1134656"></a>

## FTabSwitchingListItem_DockTab::ActivateTab

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 284 · function

```
void FTabSwitchingListItem_DockTab::ActivateTab()
```

AST · строки 284–291

```
286 Если (DockTab.IsValid())
289   Вызывает DockTab->ActivateInParent(ETabActivationCause::SetDirectly)
```

<a id="sym-1134657"></a>

## FTabSwitchingListItem_DockTab::GetAssociatedTabManager

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 293 · function

```
TSharedPtr<FTabManager> FTabSwitchingListItem_DockTab::GetAssociatedTabManager()
```

AST · строки 293–296

```
295 Возвращает DockTab.IsValid() ? DockTab->GetTabManagerPtr() : nullptr
```

<a id="sym-1134658"></a>

## SGlobalTabSwitchingDialog::~SGlobalTabSwitchingDialog

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 307 · function

```
SGlobalTabSwitchingDialog::~SGlobalTabSwitchingDialog()
```

AST · строки 307–314

```
309 Записывает в bIsAlreadyOpen значение false
311 Ветка препроцессора — #if PLATFORM_MAC
312   Вызывает MacApplication->SetIsRightClickEmulationEnabled(true)
```

<a id="sym-1134659"></a>

## SGlobalTabSwitchingDialog::GetMainTabListSelectedItem

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 316 · function

```
SGlobalTabSwitchingDialog::FTabListItemPtr SGlobalTabSwitchingDialog::GetMainTabListSelectedItem() const
```

AST · строки 316–327

```
318 Объявляет — TArray<FTabListItemPtr> SelectedItems = MainTabsListWidget->GetSelectedItems();
319 Если (SelectedItems.Num() > 0)
321   Возвращает SelectedItems[0]
323 Иначе
325   Возвращает FTabListItemPtr()
```

<a id="sym-1134660"></a>

## SGlobalTabSwitchingDialog::OnBrowseToSelectedAsset

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 329 · function

```
FReply SGlobalTabSwitchingDialog::OnBrowseToSelectedAsset()
```

AST · строки 329–340

```
331 Объявляет — FTabListItemPtr SelectedItem = GetMainTabListSelectedItem();
332 Если (SelectedItem.IsValid())
334   Вызывает SelectedItem->ShowInContentBrowser()
336   Объявляет — constexpr bool ActivateTab = false;
337   Вызывает DismissDialog(ActivateTab)
339 Возвращает FReply::Handled()
```

<a id="sym-1134661"></a>

## SGlobalTabSwitchingDialog::OnMainTabListSelectionChanged

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 342 · function

```
void SGlobalTabSwitchingDialog::OnMainTabListSelectionChanged(FTabListItemPtr InItem,ESelectInfo::Type SelectInfo)
```

AST · строки 342–405

```
344 Объявляет — TSharedRef<SWidget> NewTopContents = SNullWidget::NullWidget;
345 Объявляет — TSharedRef<SWidget> NewBottomContents = SNullWidget::NullWidget;
346 Объявляет — TSharedRef<SWidget> NewToolTabsContent = SNullWidget::NullWidget;
348 Объявляет — TArray<FTabListItemPtr> SelectedItems = MainTabsListWidget->GetSelectedItems();
350 Если (SelectedItems.Num() > 0)
352   Объявляет — const FTabListItemPtr SelectedItem = SelectedItems[0];
354   Объявляет — const FText ItemPathString = SelectedItem->GetPathString();
355   Записывает в NewTopContents значение SelectedItem->CreateWidget(UThumbnailManager::Get().GetSharedThumbnailPool())
357   Записывает в NewBottomContents значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverOnlyHyperlinkButton") .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Visibility(ItemPathString.IsEmpty() ? EVisibility::Hidden : EVisibility::Visible) .OnClicked(this, &SGlobalTabSwitchingDialog::OnBrowseToSelectedAsset) .ToolTipText(LOCTEXT("BrowseButtonToolTipText", "Browse to Asset in Content Browser")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Search")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ControlTabMenu.AssetPathStyle") .Text(ItemPathString) ] ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNullWidget::NullWidget ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ControlTabMenu.AssetTypeStyle") .Text(SelectedItem->GetTypeString()) ]
403 Вызывает NewTabItemToActivateDisplayBox->SetContent(NewTopContents)
404 Вызывает NewTabItemToActivatePathBox->SetContent(NewBottomContents)
```

<a id="sym-1134662"></a>

## SGlobalTabSwitchingDialog::OnMainTabListItemClicked

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 407 · function

```
void SGlobalTabSwitchingDialog::OnMainTabListItemClicked(FTabListItemPtr InItem)
```

AST · строки 407–410

```
409 Вызывает DismissDialog(InItem.IsValid())
```

<a id="sym-1134663"></a>

## SGlobalTabSwitchingDialog::CycleSelection

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 412 · function

```
void SGlobalTabSwitchingDialog::CycleSelection(bool bForwards)
```

AST · строки 412–440

```
416 Если ((MainTabsListWidget->GetNumItemsSelected() == 0) && (MainTabsListDataSource.Num() > 0))
418   Вызывает MainTabsListWidget->SetSelection(MainTabsListDataSource[0])
422 Объявляет — FTabListItemPtr OldSelectedItem = GetMainTabListSelectedItem();
423 Если (OldSelectedItem.IsValid())
425   Объявляет — int32 OldSelectionIndex;
426   Если (MainTabsListDataSource.Find(OldSelectedItem, /*out*/ OldSelectionIndex))
428     Объявляет — const int32 NewSelectionIndex = (OldSelectionIndex + MainTabsListDataSource.Num() + (bForwards ? 1 : -1)) % MainTabsListDataSource.Num();
429     Если (NewSelectionIndex != OldSelectionIndex)
431       Объявляет — FTabListItemPtr NewSelectedItem = MainTabsListDataSource[NewSelectionIndex];
432       Вызывает MainTabsListWidget->SetSelection(NewSelectedItem)
433       Вызывает MainTabsListWidget->RequestScrollIntoView(NewSelectedItem)
436       Вызывает NewSelectedItem->ActivateTab()
```

<a id="sym-1134664"></a>

## SGlobalTabSwitchingDialog::DismissDialog

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 442 · function

```
void SGlobalTabSwitchingDialog::DismissDialog(bool bInActivateTab)
```

AST · строки 442–454

```
444 Если (bInActivateTab)
446   Объявляет — const FTabListItemPtr SelectedItem = GetMainTabListSelectedItem();
447   Если (SelectedItem.IsValid())
449     Вызывает SelectedItem->ActivateTab()
453 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1134665"></a>

## SGlobalTabSwitchingDialog::Construct

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 456 · function

```
void SGlobalTabSwitchingDialog::Construct(const FArguments & InArgs,FVector2D InSize,FInputChord InTriggerChord)
```

AST · строки 456–617

```
458 Вызывает check(!bIsAlreadyOpen)
459 Записывает в bIsAlreadyOpen значение true
461 Ветка препроцессора — #if PLATFORM_MAC
463   Вызывает MacApplication->SetIsRightClickEmulationEnabled(false)
466 Записывает в TriggerChord значение InTriggerChord
468 Объявляет — const UEditorPerProjectUserSettings* EditorUserSettings = GetDefault<UEditorPerProjectUserSettings>();
470 Вызывает ensureMsgf(EditorUserSettings != nullptr, TEXT("Editor Per Project User Settings cannot be retrieved"))
472 Если (!EditorUserSettings || EditorUserSettings->TabSwitchingBehavior == EGlobalTabSwitchingBehavior::LastAccessedAsset)
475   Объявляет — TArray<UObject*> OpenAssetList = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->GetAllEditedAssets();
476   Перебор — for (UObject* OpenAsset : OpenAssetList)
478     Если (OpenAsset->GetOuter() != GetTransientPackage())
480       Вызывает MainTabsListDataSource.Add(MakeShareable(new FTabSwitchingListItem_Asset(OpenAsset)))
484   Вызывает MainTabsListDataSource.Add(FTabSwitchingListItem_World::MakeWorldItem())
487   Вызывает MainTabsListDataSource.Sort([](const FTabListItemPtr& A, const FTabListItemPtr& B) { return (A->LastAccessTime > B->LastAccessTime); })
489 Иначе
491   Объявляет — const TSharedPtr<SWindow> Window = FSlateApplication::Get().GetActiveTopLevelWindow();
493   Если (ensureMsgf(Window.IsValid(), TEXT("Active top level window cannot be invalid")))
495     Объявляет — const TSharedRef<FGlobalTabmanager> TabManager = FGlobalTabmanager::Get();
496     Объявляет — const FGlobalTabmanager::FWindowMajorTabsInfo TabsInfo = TabManager->GetDockableWindowMajorTabsInfo(Window.ToSharedRef());
498     Если (TabsInfo.ActiveTab.IsValid() && !TabsInfo.DockTabs.IsEmpty())
501       Объявляет — const int32 IndexActiveTab = TabsInfo.DockTabs.Find(TabsInfo.ActiveTab);
503       Объявляет — const FText HomeScreenTabName = IMainFrameModule::GetHomeScreenTabLabel();
506       Цикл — for (int32 Index = IndexActiveTab; Index < TabsInfo.DockTabs.Num(); Index++)
509         Если (TabsInfo.DockTabs[Index]->GetTabLabel().EqualToCaseIgnored(HomeScreenTabName))
511           Переходит к следующей итерации — continue;
513         Вызывает MainTabsListDataSource.Add(MakeShared<FTabSwitchingListItem_DockTab>(TabsInfo.DockTabs[Index]))
517       Цикл — for (int32 Index = 0; Index < IndexActiveTab; Index++)
520         Если (TabsInfo.DockTabs[Index]->GetTabLabel().EqualToCaseIgnored(HomeScreenTabName))
522           Переходит к следующей итерации — continue;
524         Вызывает MainTabsListDataSource.Add(MakeShared<FTabSwitchingListItem_DockTab>(TabsInfo.DockTabs[Index]))
531 Записывает в NewTabItemToActivateDisplayBox значение SNew(SBox) .Padding(5.f) .HeightOverride(40.0f) .VAlign(VAlign_Top)
537 Записывает в NewTabItemToActivatePathBox значение SNew(SBox) .Padding(5.f) .HeightOverride(40.0f) .VAlign(VAlign_Center)
543 Записывает в MainTabsListWidget значение SNew(STabListWidget) .ListItemsSource(&MainTabsListDataSource) .ConsumeMouseWheel(EConsumeMouseWheel::WhenScrollingPossible) .OnGenerateRow(this, &SGlobalTabSwitchingDialog::OnGenerateTabSwitchListItemWidget) .OnSelectionChanged(this, &SGlobalTabSwitchingDialog::OnMainTabListSelectionChanged) .OnMouseButtonClick(this, &SGlobalTabSwitchingDialog::OnMainTabListItemClicked) .SelectionMode(ESelectionMode::Single)
551 Объявляет — TSharedRef<SWidget> DocumentTabList = SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(5.f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ControlTabMenu.HeadingStyle") .Text(LOCTEXT("OpenAssetsHeading", "Active Files")) ] +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(5.f) [ MainTabsListWidget.ToSharedRef() ];
568 Объявляет — const EVisibility ChildVisibility = (!EditorUserSettings || EditorUserSettings->bShowTabSwitchingDialog) ? EVisibility::Visible : EVisibility::Collapsed;
572 Операция — ChildSlot [ SNew(SBorder) .Padding(5.f) .Visibility(ChildVisibility) .BorderImage(FAppStyle::Get().GetBrush("ControlTabMenu.Background")) .ForegroundColor(FCoreStyle::Get().GetSlateColor("DefaultForeground")) [ SNew(SBox) .WidthOverride(static_cast<float>(InSize.X)) .HeightOverride(static_cast<float>(InSize.Y)) .Padding(5.f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(5.f) .AutoHeight() [ SNew(SBox) .HeightOverride(50.f) [ NewTabItemToActivateDisplayBox.ToSharedRef() ] ] +SVerticalBox::Slot() .Padding(5.f) .FillHeight(1.0f) [ DocumentTabList ] +SVerticalBox::Slot() .Padding(5.f) .AutoHeight() [ NewTabItemToActivatePathBox.ToSharedRef() ] ] ] ]
613 Если (MainTabsListDataSource.Num() > 0)
615   Вызывает CycleSelection(/*bForwards=*/ !FSlateApplication::Get().GetModifierKeys().IsShiftDown())
```

<a id="sym-1134666"></a>

## SGlobalTabSwitchingDialog::Construct::__anonbe1572780102

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 487 · function

```
SGlobalTabSwitchingDialog::Construct::__anonbe1572780102(const FTabListItemPtr& A, const FTabListItemPtr& B)
```

Лямбда AST · строки 487–487

```
487 Захват лямбды — []
487 Возвращает (A->LastAccessTime > B->LastAccessTime)
```

<a id="sym-1134667"></a>

## SGlobalTabSwitchingDialog::OnKeyUp

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 619 · function

```
FReply SGlobalTabSwitchingDialog::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 619–640

```
622 Объявляет — const bool bCloseViaControl = TriggerChord.NeedsControl() && ((InKeyEvent.GetKey() == EKeys::LeftControl) || (InKeyEvent.GetKey() == EKeys::RightControl));
623 Объявляет — const bool bCloseViaCommand = TriggerChord.NeedsCommand() && ((InKeyEvent.GetKey() == EKeys::LeftCommand) || (InKeyEvent.GetKey() == EKeys::RightCommand));
624 Объявляет — const bool bCloseViaAlt = TriggerChord.NeedsAlt() && ((InKeyEvent.GetKey() == EKeys::LeftAlt) || (InKeyEvent.GetKey() == EKeys::RightAlt));
626 Если (bCloseViaControl || bCloseViaCommand || bCloseViaAlt)
628   Объявляет — constexpr bool bActivateTab = true;
629   Вызывает DismissDialog(bActivateTab)
630   Возвращает FReply::Handled()
634 Если (TriggerChord.Key == InKeyEvent.GetKey())
636   Записывает в LastProcessedTime значение 0.0
639 Возвращает FReply::Unhandled()
```

<a id="sym-1134668"></a>

## SGlobalTabSwitchingDialog::OnMouseWheel

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 642 · function

```
FReply SGlobalTabSwitchingDialog::OnMouseWheel(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 642–669

```
644 Если (MainTabsListWidget)
649   Объявляет — FPointerEvent ModifiedEvent( InMouseEvent.GetUserIndex(), InMouseEvent.GetPointerIndex(), InMouseEvent.GetScreenSpacePosition(), InMouseEvent.GetLastScreenSpacePosition(), InMouseEvent.GetPressedButtons(), FKey(), InMouseEvent.GetWheelDelta(), FModifierKeysState() );
660   Объявляет — FReply Reply = MainTabsListWidget->OnMouseWheel(InGeometry, ModifiedEvent);
662   Если (Reply.IsEventHandled())
664     Возвращает Reply
668 Возвращает SCompoundWidget::OnMouseWheel(InGeometry, InMouseEvent)
```

<a id="sym-1134669"></a>

## SGlobalTabSwitchingDialog::OnKeyDown

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 671 · function

```
FReply SGlobalTabSwitchingDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 671–687

```
673 Если (TriggerChord.Key == InKeyEvent.GetKey())
676   Объявляет — constexpr double ProcessingDelay = 0.3;
677   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
678   Если (CurrentTime - LastProcessedTime > ProcessingDelay)
680     Объявляет — const bool bCycleForward = !InKeyEvent.IsShiftDown();
681     Вызывает CycleSelection(bCycleForward)
682     Записывает в LastProcessedTime значение CurrentTime
686 Возвращает FReply::Unhandled()
```

<a id="sym-1134670"></a>

## SGlobalTabSwitchingDialog::OnPreviewKeyDown

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 689 · function

```
FReply SGlobalTabSwitchingDialog::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 689–699

```
691 Если (InKeyEvent.GetKey() == EKeys::Escape)
693   Объявляет — constexpr bool bActivateTab = false;
694   Вызывает DismissDialog(bActivateTab)
695   Возвращает FReply::Handled()
698 Возвращает FReply::Unhandled()
```

<a id="sym-1134671"></a>

## SGlobalTabSwitchingDialog::OnGenerateTabSwitchListItemWidget

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.cpp, строка 701 · function

```
TSharedRef<ITableRow> SGlobalTabSwitchingDialog::OnGenerateTabSwitchListItemWidget(FTabListItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 701–704

```
703 Возвращает SNew(STableRow<FTabListItemPtr>, OwnerTable)[InItem->CreateWidget(UThumbnailManager::Get().GetSharedThumbnailPool())]
```

<a id="sym-1134672"></a>

## SGlobalTabSwitchingDialog::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.h, строка 25 · function

```
SGlobalTabSwitchingDialog::SLATE_BEGIN_ARGS(SGlobalTabSwitchingDialog)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1134673"></a>

## SGlobalTabSwitchingDialog::SLATE_END_ARGS

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.h, строка 26 · prototype

```
SGlobalTabSwitchingDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1134674"></a>

## SGlobalTabSwitchingDialog::OnPreviewKeyDown

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.h, строка 33 · prototype

```
FReply SGlobalTabSwitchingDialog::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134670)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-1134675"></a>

## SGlobalTabSwitchingDialog::OnKeyDown

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.h, строка 34 · prototype

```
FReply SGlobalTabSwitchingDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134669)

<a id="sym-1134676"></a>

## SGlobalTabSwitchingDialog::OnKeyUp

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.h, строка 35 · prototype

```
FReply SGlobalTabSwitchingDialog::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134667)

<a id="sym-1134677"></a>

## SGlobalTabSwitchingDialog::SupportsKeyboardFocus

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.h, строка 36 · function

```
bool SGlobalTabSwitchingDialog::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-1134678"></a>

## SGlobalTabSwitchingDialog::OnMouseWheel

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.h, строка 37 · prototype

```
FReply SGlobalTabSwitchingDialog::OnMouseWheel(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134668)

<a id="sym-1134679"></a>

## SGlobalTabSwitchingDialog::IsAlreadyOpen

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.h, строка 41 · function

```
bool SGlobalTabSwitchingDialog::IsAlreadyOpen()
```

AST · строки 41–44

```
43 Возвращает bIsAlreadyOpen
```

<a id="sym-1134680"></a>

## SGlobalTabSwitchingDialog::OnGenerateTabSwitchListItemWidget

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.h, строка 50 · prototype

```
TSharedRef<ITableRow> SGlobalTabSwitchingDialog::OnGenerateTabSwitchListItemWidget(FTabListItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134671)

<a id="sym-1134681"></a>

## SGlobalTabSwitchingDialog::CycleSelection

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.h, строка 52 · prototype

```
void SGlobalTabSwitchingDialog::CycleSelection(bool bForwards)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134663)

<a id="sym-1134682"></a>

## SGlobalTabSwitchingDialog::OnMainTabListSelectionChanged

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.h, строка 53 · prototype

```
void SGlobalTabSwitchingDialog::OnMainTabListSelectionChanged(FTabListItemPtr InItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134661)

<a id="sym-1134683"></a>

## SGlobalTabSwitchingDialog::OnMainTabListItemClicked

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.h, строка 54 · prototype

```
void SGlobalTabSwitchingDialog::OnMainTabListItemClicked(FTabListItemPtr InItem)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134662)

<a id="sym-1134684"></a>

## SGlobalTabSwitchingDialog::DismissDialog

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.h, строка 55 · prototype

```
void SGlobalTabSwitchingDialog::DismissDialog(bool bInActivateTab)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134664)

<a id="sym-1134685"></a>

## SGlobalTabSwitchingDialog::OnBrowseToSelectedAsset

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.h, строка 56 · prototype

```
FReply SGlobalTabSwitchingDialog::OnBrowseToSelectedAsset()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134660)

<a id="sym-1134686"></a>

## SGlobalTabSwitchingDialog::GetMainTabListSelectedItem

Source/Editor/UnrealEd/Private/Toolkits/SGlobalTabSwitchingDialog.h, строка 58 · prototype

```
FTabListItemPtr SGlobalTabSwitchingDialog::GetMainTabListSelectedItem() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134659)

<a id="sym-1134687"></a>

## SStandaloneAssetEditorToolkitHost::Construct

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 26 · function

```
void SStandaloneAssetEditorToolkitHost::Construct(const SStandaloneAssetEditorToolkitHost::FArguments & InArgs,const TSharedPtr<FTabManager> & InTabManager,const FName InitAppName)
```

AST · строки 26–41

```
28 Записывает в ToolbarSlot значение nullptr
30 Записывает в EditorCloseRequest значение InArgs._OnRequestClose
31 Записывает в EditorClosing значение InArgs._OnClose
32 Записывает в AppName значение InitAppName
35 Записывает в StatusBarName значение FName(AppName, ++StatusBarIdGenerator)
37 Записывает в MyTabManager значение InTabManager
39 Записывает в CommonActions значение NewObject<UTypedElementCommonActions>()
40 Вызывает CommonActions->AddToRoot()
```

<a id="sym-1134688"></a>

## SStandaloneAssetEditorToolkitHost::SetupInitialContent

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 43 · function

```
void SStandaloneAssetEditorToolkitHost::SetupInitialContent(const TSharedRef<FTabManager::FLayout> & DefaultLayout,const TSharedPtr<SDockTab> & InHostTab,const bool bCreateDefaultStandaloneMenu)
```

AST · строки 43–94

```
61 Объявляет — const FName AssetEditorMenuName = GetMenuName();
62 Если (!UToolMenus::Get()->IsMenuRegistered(AssetEditorMenuName))
64   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(AssetEditorMenuName, "MainFrame.MainMenu");
66   Если (bCreateDefaultStandaloneMenu)
68     Вызывает CreateDefaultStandaloneMenuBar(Menu)
72 Записывает в DefaultMenuWidget значение SNullWidget::NullWidget
74 Записывает в HostTabPtr значение InHostTab
76 Записывает в MenuOverlayWidgetContent значение SNew(SBox)
78 Вызывает RestoreFromLayout(DefaultLayout)
79 Вызывает GenerateMenus(bCreateDefaultStandaloneMenu)
81 Если (InHostTab)
83   Вызывает InHostTab->SetRightContent( SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 8.0f, 0.0f) [ MenuOverlayWidgetContent.ToSharedRef() ] )
```

<a id="sym-1134689"></a>

## SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 96 · function

```
void SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar(UToolMenu * MenuBar)
```

AST · строки 96–175

```
98 Операция — struct Local { static void ExtendFileMenu(UToolMenu* InMenuBar) { const FName MenuName = *(InMenuBar->GetMenuName().ToString() + TEXT(".") + TEXT("File")); UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(MenuName); FToolMenuSection& FileAssetSection = Menu->FindOrAddSection("FileAsset"); FileAssetSection.Label = LOCTEXT("FileAssetSectionHeading", "Open"); FileAssetSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (UAssetEditorToolkitMenuContext* Context = InSection.FindContext<UAssetEditorToolkitMenuContext>()) { Context->Toolkit.Pin()->FillDefaultFileMenuOpenCommands(InSection); } })); FToolMenuSection& Section = Menu->FindOrAddSection("FileLoadAndSave"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (UAssetEditorToolkitMenuContext* Context = InSection.FindContext<UAssetEditorToolkitMenuContext>()) { Context->Toolkit.Pin()->FillDefaultFileMenuCommands(InSection); } })); } static void FillAssetMenu(UToolMenu* InMenu) { FToolMenuSection& Section = InMenu->AddSection("AssetEditorActions", LOCTEXT("ActionsHeading", "Actions")); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (UAssetEditorToolkitMenuContext* Context = InSection.FindContext<UAssetEditorToolkitMenuContext>()) { Context->Toolkit.Pin()->FillDefaultAssetMenuCommands(InSection); } })); } static void ExtendHelpMenu(UToolMenu* InMenuBar) { const FName MenuName = *(InMenuBar->GetMenuName().ToString() + TEXT(".") + TEXT("Help")); UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(MenuName); Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { TSharedPtr<FAssetEditorToolkit> Toolkit = InMenu->FindContext<UAssetEditorToolkitMenuContext>()->Toolkit.Pin(); FFormatNamedArguments Args; Args.Add(TEXT("Editor"), Toolkit->GetBaseToolkitName()); FToolMenuSection& Section = InMenu->AddSection("HelpResources", FText::Format(NSLOCTEXT("MainHelpMenu", "AssetEditorHelpResources", "{Editor} Resources"), Args)); Section.InsertPosition = FToolMenuInsert("Learn", EToolMenuInsertType::First); Toolkit->FillDefaultHelpMenuCommands(Section); })); } }
156 Вызывает Local::ExtendFileMenu(MenuBar)
159 Вызывает MenuBar->FindOrAddSection(NAME_None).AddDynamicEntry("DynamicAssetEntry", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { UAssetEditorToolkitMenuContext* Context = InSection.FindContext<UAssetEditorToolkitMenuContext>(); if (Context && Context->Toolkit.IsValid() && Context->Toolkit.Pin()->IsActuallyAnAsset()) { InSection.AddSubMenu( "Asset", LOCTEXT("AssetMenuLabel", "Asset"), // @todo toolkit major: Either use "Asset", "File", or the asset type name e.g. "Blueprint" (Also update custom pull-down menus) LOCTEXT("AssetMenuLabel_ToolTip", "Opens a menu with commands for managing this asset"), FNewToolMenuDelegate::CreateStatic(&Local::FillAssetMenu) ).InsertPosition = FToolMenuInsert("Edit", EToolMenuInsertType::After); } }))
174 Вызывает Local::ExtendHelpMenu(MenuBar)
```

<a id="sym-1134690"></a>

## SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar::Local::ExtendFileMenu

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 100 · function

```
void SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar::Local::ExtendFileMenu(UToolMenu * InMenuBar)
```

AST · строки 100–125

```
102 Объявляет — const FName MenuName = *(InMenuBar->GetMenuName().ToString() + TEXT(".") + TEXT("File"));
103 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(MenuName);
105 Объявляет — FToolMenuSection& FileAssetSection = Menu->FindOrAddSection("FileAsset");
107 Записывает в FileAssetSection.Label значение LOCTEXT("FileAssetSectionHeading", "Open")
109 Вызывает FileAssetSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (UAssetEditorToolkitMenuContext* Context = InSection.FindContext<UAssetEditorToolkitMenuContext>()) { Context->Toolkit.Pin()->FillDefaultFileMenuOpenCommands(InSection); } }))
117 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("FileLoadAndSave");
118 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (UAssetEditorToolkitMenuContext* Context = InSection.FindContext<UAssetEditorToolkitMenuContext>()) { Context->Toolkit.Pin()->FillDefaultFileMenuCommands(InSection); } }))
```

<a id="sym-1134691"></a>

## SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar::Local::ExtendFileMenu::__anon9265ada40102

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 110 · function

```
SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar::Local::ExtendFileMenu::__anon9265ada40102(FToolMenuSection& InSection)
```

Лямбда AST · строки 110–115

```
109 Захват лямбды — []
111 Если (UAssetEditorToolkitMenuContext* Context = InSection.FindContext<UAssetEditorToolkitMenuContext>())
113   Вызывает Context->Toolkit.Pin()->FillDefaultFileMenuOpenCommands(InSection)
```

<a id="sym-1134692"></a>

## SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar::Local::ExtendFileMenu::__anon9265ada40202

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 119 · function

```
SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar::Local::ExtendFileMenu::__anon9265ada40202(FToolMenuSection& InSection)
```

Лямбда AST · строки 119–124

```
118 Захват лямбды — []
120 Если (UAssetEditorToolkitMenuContext* Context = InSection.FindContext<UAssetEditorToolkitMenuContext>())
122   Вызывает Context->Toolkit.Pin()->FillDefaultFileMenuCommands(InSection)
```

<a id="sym-1134693"></a>

## SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar::Local::FillAssetMenu

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 127 · function

```
void SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar::Local::FillAssetMenu(UToolMenu * InMenu)
```

AST · строки 127–137

```
129 Объявляет — FToolMenuSection& Section = InMenu->AddSection("AssetEditorActions", LOCTEXT("ActionsHeading", "Actions"));
130 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (UAssetEditorToolkitMenuContext* Context = InSection.FindContext<UAssetEditorToolkitMenuContext>()) { Context->Toolkit.Pin()->FillDefaultAssetMenuCommands(InSection); } }))
```

<a id="sym-1134694"></a>

## SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar::Local::FillAssetMenu::__anon9265ada40302

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 131 · function

```
SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar::Local::FillAssetMenu::__anon9265ada40302(FToolMenuSection& InSection)
```

Лямбда AST · строки 131–136

```
130 Захват лямбды — []
132 Если (UAssetEditorToolkitMenuContext* Context = InSection.FindContext<UAssetEditorToolkitMenuContext>())
134   Вызывает Context->Toolkit.Pin()->FillDefaultAssetMenuCommands(InSection)
```

<a id="sym-1134695"></a>

## SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar::Local::ExtendHelpMenu

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 139 · function

```
void SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar::Local::ExtendHelpMenu(UToolMenu * InMenuBar)
```

AST · строки 139–152

```
141 Объявляет — const FName MenuName = *(InMenuBar->GetMenuName().ToString() + TEXT(".") + TEXT("Help"));
142 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(MenuName);
143 Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { TSharedPtr<FAssetEditorToolkit> Toolkit = InMenu->FindContext<UAssetEditorToolkitMenuContext>()->Toolkit.Pin(); FFormatNamedArguments Args; Args.Add(TEXT("Editor"), Toolkit->GetBaseToolkitName()); FToolMenuSection& Section = InMenu->AddSection("HelpResources", FText::Format(NSLOCTEXT("MainHelpMenu", "AssetEditorHelpResources", "{Editor} Resources"), Args)); Section.InsertPosition = FToolMenuInsert("Learn", EToolMenuInsertType::First); Toolkit->FillDefaultHelpMenuCommands(Section); }))
```

<a id="sym-1134696"></a>

## SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar::Local::ExtendHelpMenu::__anon9265ada40402

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 144 · function

```
SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar::Local::ExtendHelpMenu::__anon9265ada40402(UToolMenu* InMenu)
```

Лямбда AST · строки 144–151

```
143 Захват лямбды — []
145 Объявляет — TSharedPtr<FAssetEditorToolkit> Toolkit = InMenu->FindContext<UAssetEditorToolkitMenuContext>()->Toolkit.Pin();
146 Объявляет — FFormatNamedArguments Args;
147 Вызывает Args.Add(TEXT("Editor"), Toolkit->GetBaseToolkitName())
148 Объявляет — FToolMenuSection& Section = InMenu->AddSection("HelpResources", FText::Format(NSLOCTEXT("MainHelpMenu", "AssetEditorHelpResources", "{Editor} Resources"), Args));
149 Записывает в Section.InsertPosition значение FToolMenuInsert("Learn", EToolMenuInsertType::First)
150 Вызывает Toolkit->FillDefaultHelpMenuCommands(Section)
```

<a id="sym-1134697"></a>

## SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar::__anon9265ada40502

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 160 · function

```
SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar::__anon9265ada40502(FToolMenuSection& InSection)
```

Лямбда AST · строки 160–171

```
159 Захват лямбды — []
161 Объявляет — UAssetEditorToolkitMenuContext* Context = InSection.FindContext<UAssetEditorToolkitMenuContext>();
162 Если (Context && Context->Toolkit.IsValid() && Context->Toolkit.Pin()->IsActuallyAnAsset())
164   Записывает в InSection.AddSubMenu( "Asset", LOCTEXT("AssetMenuLabel", "Asset"), // @todo toolkit major: Either use "Asset", "File", or the asset type name e.g. "Blueprint" (Also update custom pull-down menus) LOCTEXT("AssetMenuLabel_ToolTip", "Opens a menu with commands for managing this asset"), FNewToolMenuDelegate::CreateStatic(&Local::FillAssetMenu) ).InsertPosition значение FToolMenuInsert("Edit", EToolMenuInsertType::After)
```

<a id="sym-1134698"></a>

## SStandaloneAssetEditorToolkitHost::RestoreFromLayout

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 178 · function

```
void SStandaloneAssetEditorToolkitHost::RestoreFromLayout(const TSharedRef<FTabManager::FLayout> & NewLayout)
```

AST · строки 178–248

```
180 Вызывает BindEditorCloseRequestToHostTab()
182 Объявляет — TSharedPtr<SDockTab> HostTab = HostTabPtr.Pin();
183 Если (!HostTab.IsValid())
185   Завершает вызов без значения
187 Вызывает HostTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateSP(this, &SStandaloneAssetEditorToolkitHost::OnTabClosed))
188 Вызывает HostTab->SetOnTabRelocated(FSimpleDelegate::CreateSP(this, &SStandaloneAssetEditorToolkitHost::OnTabRelocated))
191 Вызывает MyTabManager->CloseAllAreas()
193 Операция — this->ChildSlot[SNullWidget::NullWidget]
195 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow( HostTab.ToSharedRef() );
196 Объявляет — TSharedPtr<SWidget> RestoredUI = MyTabManager->RestoreFrom( NewLayout, ParentWindow );
198 Вызывает checkf(RestoredUI.IsValid(), TEXT("The layout must have a primary dock area"))
200 Объявляет — UE::Editor::Toolbars::ECreateStatusBarOptions StatusBarCreationOptions = UE::Editor::Toolbars::ECreateStatusBarOptions::Default;
201 Если (HostedAssetEditorToolkit.IsValid())
203   Записывает в StatusBarCreationOptions значение HostedAssetEditorToolkit->GetStatusBarCreationOptions()
206 Объявляет — TSharedRef<SWidget> AssetEditorContent = SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 2.0f)) .AutoHeight() .Expose(ToolbarSlot) + SVerticalBox::Slot() .Padding(4.f, 2.f, 4.f, 2.f) .FillHeight(1.0f) [ RestoredUI.ToSharedRef() ];
223 Если (TSharedPtr<SWidget> PanelDrawer = MyTabManager->RestorePanelDrawer(AssetEditorContent, ParentWindow.ToSharedRef()))
225   Записывает в AssetEditorContent значение PanelDrawer.ToSharedRef()
228 Если (UStatusBarSubsystem* StatusBarSubsystem = GEditor ? GEditor->GetEditorSubsystem<UStatusBarSubsystem>() : nullptr)
230   Записывает в StatusBarWidget значение StatusBarSubsystem->MakeStatusBarWidget(StatusBarName, HostTab.ToSharedRef(), StatusBarCreationOptions)
233 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ AssetEditorContent ] + SVerticalBox::Slot() .Padding(0.0f, 2.0f, 0.0f, 0.0f) .AutoHeight() [ StatusBarWidget.IsValid() ? StatusBarWidget.ToSharedRef() : SNullWidget::NullWidget ] ]
```

<a id="sym-1134699"></a>

## SStandaloneAssetEditorToolkitHost::GetMenuName

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 250 · function

```
FName SStandaloneAssetEditorToolkitHost::GetMenuName() const
```

AST · строки 250–263

```
252 Объявляет — FName MenuAppName;
253 Если (HostedAssetEditorToolkit.IsValid())
255   Записывает в MenuAppName значение HostedAssetEditorToolkit->GetToolMenuAppName()
257 Иначе
259   Записывает в MenuAppName значение AppName
262 Возвращает *(FString(TEXT("AssetEditor.")) + MenuAppName.ToString() + TEXT(".MainMenu"))
```

<a id="sym-1134700"></a>

## SStandaloneAssetEditorToolkitHost::CreateMenuBar

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 265 · function

```
TSharedRef<SWidget> SStandaloneAssetEditorToolkitHost::CreateMenuBar(FToolMenuContext & ToolMenuContext) const
```

AST · строки 265–283

```
267 Объявляет — TSharedPtr<SWidget> ToolbarMenu;
269 Объявляет — const FName AssetEditorMenuName = GetMenuName();
270 Если (HostedAssetEditorToolkit.IsValid())
273   Записывает в ToolbarMenu значение HostedAssetEditorToolkit->CreateMenuBar(MyTabManager, AssetEditorMenuName, ToolMenuContext)
276 Если (!ToolbarMenu)
278   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>( "MainFrame" );
279   Записывает в ToolbarMenu значение MainFrameModule.MakeMainMenu(MyTabManager, AssetEditorMenuName, ToolMenuContext)
282 Возвращает ToolbarMenu.ToSharedRef()
```

<a id="sym-1134701"></a>

## SStandaloneAssetEditorToolkitHost::GenerateMenus

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 285 · function

```
void SStandaloneAssetEditorToolkitHost::GenerateMenus(bool bForceCreateMenu)
```

AST · строки 285–295

```
287 Если ( bForceCreateMenu || DefaultMenuWidget != SNullWidget::NullWidget )
289   Объявляет — UAssetEditorToolkitMenuContext* ContextObject = NewObject<UAssetEditorToolkitMenuContext>();
290   Записывает в ContextObject->Toolkit значение HostedAssetEditorToolkit
291   Объявляет — FToolMenuContext ToolMenuContext(HostedAssetEditorToolkit->GetToolkitCommands(), FExtender::Combine(MenuExtenders), ContextObject);
292   Вызывает HostedAssetEditorToolkit->InitToolMenuContext(ToolMenuContext)
293   Записывает в DefaultMenuWidget значение CreateMenuBar(ToolMenuContext)
```

<a id="sym-1134702"></a>

## SStandaloneAssetEditorToolkitHost::SetMenuOverlay

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 297 · function

```
void SStandaloneAssetEditorToolkitHost::SetMenuOverlay(TSharedRef<SWidget> NewOverlay)
```

Передаёт управление MenuOverlayWidgetContent->SetContent с аргументами NewOverlay. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает MenuOverlayWidgetContent->SetContent(NewOverlay)
```

<a id="sym-1134703"></a>

## SStandaloneAssetEditorToolkitHost::SetToolbar

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 302 · function

```
void SStandaloneAssetEditorToolkitHost::SetToolbar(TSharedPtr<SWidget> Toolbar)
```

AST · строки 302–318

```
304 Если (Toolbar)
306   Операция — (*ToolbarSlot) [ Toolbar.ToSharedRef() ]
311 Иначе
313   Операция — (*ToolbarSlot) [ SNullWidget::NullWidget ]
```

<a id="sym-1134704"></a>

## SStandaloneAssetEditorToolkitHost::RegisterDrawer

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 320 · function

```
void SStandaloneAssetEditorToolkitHost::RegisterDrawer(FWidgetDrawerConfig && Drawer,int32 SlotIndex)
```

AST · строки 320–326

```
322 Если (StatusBarWidget.IsValid())
324   Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->RegisterDrawer(StatusBarName, MoveTemp(Drawer), SlotIndex)
```

<a id="sym-1134705"></a>

## SStandaloneAssetEditorToolkitHost::GetEditorModeManager

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 328 · function

```
FEditorModeTools & SStandaloneAssetEditorToolkitHost::GetEditorModeManager() const
```

Границы Ctags · строки 328–333

```
330 Вызывает check(HostedAssetEditorToolkit.IsValid())
332 Возвращает HostedAssetEditorToolkit->GetEditorModeManager()
```

<a id="sym-1134706"></a>

## SStandaloneAssetEditorToolkitHost::BindEditorCloseRequestToHostTab

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 335 · function

```
void SStandaloneAssetEditorToolkitHost::BindEditorCloseRequestToHostTab()
```

AST · строки 335–341

```
337 Если (TSharedPtr<SDockTab> HostTab = HostTabPtr.Pin())
339   Вызывает HostTab->SetCanCloseTab(EditorCloseRequest)
```

<a id="sym-1134707"></a>

## SStandaloneAssetEditorToolkitHost::UnbindEditorCloseRequestFromHostTab

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 343 · function

```
void SStandaloneAssetEditorToolkitHost::UnbindEditorCloseRequestFromHostTab()
```

AST · строки 343–349

```
345 Если (TSharedPtr<SDockTab> HostTab = HostTabPtr.Pin())
347   Вызывает HostTab->SetCanCloseTab(SDockTab::FCanCloseTab())
```

<a id="sym-1134708"></a>

## SStandaloneAssetEditorToolkitHost::~SStandaloneAssetEditorToolkitHost

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 351 · function

```
SStandaloneAssetEditorToolkitHost::~SStandaloneAssetEditorToolkitHost()
```

AST · строки 351–356

```
353 Вызывает ShutdownToolkitHost()
355 Вызывает CommonActions->RemoveFromRoot()
```

<a id="sym-1134709"></a>

## SStandaloneAssetEditorToolkitHost::GetParentWidget

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 359 · function

```
TSharedRef<SWidget> SStandaloneAssetEditorToolkitHost::GetParentWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает AsShared()
```

<a id="sym-1134710"></a>

## SStandaloneAssetEditorToolkitHost::BringToFront

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 365 · function

```
void SStandaloneAssetEditorToolkitHost::BringToFront()
```

AST · строки 365–380

```
369 Объявляет — const TSharedPtr<SDockTab> HostTab = HostTabPtr.Pin();
370 Если (HostTab.IsValid())
372   Объявляет — TSharedPtr<SWindow> ParentWindow = HostTab->GetParentWindow();
373   Если (ParentWindow.IsValid() && !ParentWindow->IsActive())
375     Вызывает ParentWindow->BringToFront()
379 Вызывает FGlobalTabmanager::Get()->DrawAttentionToTabManager( this->MyTabManager.ToSharedRef() )
```

<a id="sym-1134711"></a>

## SStandaloneAssetEditorToolkitHost::OnToolkitHostingStarted

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 382 · function

```
void SStandaloneAssetEditorToolkitHost::OnToolkitHostingStarted(const TSharedRef<class IToolkit> & Toolkit)
```

AST · строки 382–398

```
385 Вызывает HostedToolkits.Add(Toolkit)
388 Вызывает Toolkit->RegisterTabSpawners(MyTabManager.ToSharedRef())
390 Если (!HostedAssetEditorToolkit.IsValid())
392   Записывает в HostedAssetEditorToolkit значение StaticCastSharedRef<FAssetEditorToolkit>(Toolkit)
394 Иначе
396   Вызывает HostedAssetEditorToolkit->OnToolkitHostingStarted(Toolkit)
```

<a id="sym-1134712"></a>

## SStandaloneAssetEditorToolkitHost::ShutdownToolkitHost

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 400 · function

```
void SStandaloneAssetEditorToolkitHost::ShutdownToolkitHost()
```

AST · строки 400–412

```
402 Объявляет — const TSharedPtr<SDockTab> HostTab = HostTabPtr.Pin();
403 Если (HostTab.IsValid())
405   Вызывает HostTab->RequestCloseTab()
409 Вызывает FToolkitManager::Get().OnToolkitHostDestroyed(this)
410 Вызывает HostedToolkits.Reset()
411 Вызывает HostedAssetEditorToolkit.Reset()
```

<a id="sym-1134713"></a>

## SStandaloneAssetEditorToolkitHost::OnToolkitHostingFinished

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 414 · function

```
void SStandaloneAssetEditorToolkitHost::OnToolkitHostingFinished(const TSharedRef<class IToolkit> & Toolkit)
```

AST · строки 414–430

```
417 Вызывает Toolkit->UnregisterTabSpawners(MyTabManager.ToSharedRef())
419 Вызывает HostedToolkits.Remove(Toolkit)
422 Если (Toolkit == HostedAssetEditorToolkit)
424   Вызывает ShutdownToolkitHost()
426 Иначе
426   Если (HostedAssetEditorToolkit.IsValid())
428     Вызывает HostedAssetEditorToolkit->OnToolkitHostingFinished(Toolkit)
```

<a id="sym-1134714"></a>

## SStandaloneAssetEditorToolkitHost::GetWorld

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 433 · function

```
UWorld * SStandaloneAssetEditorToolkitHost::GetWorld() const
```

AST · строки 433–438

```
436 Вызывает UE_LOGF(LogInit, Warning, "IToolkitHost::GetWorld() doesn't make sense in SStandaloneAssetEditorToolkitHost currently")
437 Возвращает NULL
```

<a id="sym-1134715"></a>

## SStandaloneAssetEditorToolkitHost::GetCommonActions

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 441 · function

```
UTypedElementCommonActions * SStandaloneAssetEditorToolkitHost::GetCommonActions() const
```

Возвращает результат CommonActions.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–444

```
443 Возвращает CommonActions.Get()
```

<a id="sym-1134716"></a>

## SStandaloneAssetEditorToolkitHost::AddViewportOverlayWidget

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 446 · function

```
void SStandaloneAssetEditorToolkitHost::AddViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder,TSharedPtr<IAssetViewport> InViewport)
```

AST · строки 446–452

```
448 Если (HostedAssetEditorToolkit.IsValid())
450   Вызывает HostedAssetEditorToolkit->AddViewportOverlayWidget(InOverlaidWidget, ZOrder)
```

<a id="sym-1134717"></a>

## SStandaloneAssetEditorToolkitHost::RemoveViewportOverlayWidget

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 454 · function

```
void SStandaloneAssetEditorToolkitHost::RemoveViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,TSharedPtr<IAssetViewport> InViewport)
```

AST · строки 454–460

```
456 Если (HostedAssetEditorToolkit.IsValid())
458   Вызывает HostedAssetEditorToolkit->RemoveViewportOverlayWidget(InOverlaidWidget)
```

<a id="sym-1134718"></a>

## SStandaloneAssetEditorToolkitHost::OnKeyDown

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 463 · function

```
FReply SStandaloneAssetEditorToolkitHost::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 463–479

```
467 Если (FSlateApplication::Get().IsNormalExecution())
469   Перебор — for (TSharedPtr<IToolkit>& HostedToolkit : HostedToolkits)
471     Если (HostedToolkit->ProcessCommandBindings(InKeyEvent))
473       Возвращает FReply::Handled()
478 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1134719"></a>

## SStandaloneAssetEditorToolkitHost::OnTabClosed

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 482 · function

```
void SStandaloneAssetEditorToolkitHost::OnTabClosed(TSharedRef<SDockTab> TabClosed)
```

AST · строки 482–491

```
484 Вызывает check(TabClosed == HostTabPtr.Pin())
486 Вызывает EditorClosing.ExecuteIfBound()
488 Вызывает MyTabManager->SetMenuMultiBox(nullptr, nullptr)
490 Вызывает SaveTabLocation()
```

<a id="sym-1134720"></a>

## SStandaloneAssetEditorToolkitHost::OnTabRelocated

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 493 · function

```
void SStandaloneAssetEditorToolkitHost::OnTabRelocated()
```

Передаёт управление SaveTabLocation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 493–496

```
495 Вызывает SaveTabLocation()
```

<a id="sym-1134721"></a>

## SStandaloneAssetEditorToolkitHost::SaveTabLocation

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 498 · function

```
void SStandaloneAssetEditorToolkitHost::SaveTabLocation() const
```

AST · строки 498–562

```
500 Если (!HostedAssetEditorToolkit.IsValid())
502   Завершает вызов без значения
505 Объявляет — const TSharedPtr<SDockTab> HostTab = HostTabPtr.Pin();
506 Если (!HostTab.IsValid())
508   Завершает вызов без значения
511 Объявляет — const TArray<UObject*>* const ObjectsBeingEdited = HostedAssetEditorToolkit->GetObjectsCurrentlyBeingEdited();
512 Если (!ObjectsBeingEdited)
514   Завершает вызов без значения
517 Объявляет — bool bConfigChanged = false;
518 Объявляет — const bool IsDockedAssetEditor = HostTab->HasSiblingTab(FName("DockedToolkit"), false/*TreatIndexNoneAsWildcard*/);
519 Объявляет — const EAssetEditorToolkitTabLocation AssetEditorToolkitTabLocation = (IsDockedAssetEditor) ? EAssetEditorToolkitTabLocation::Docked : EAssetEditorToolkitTabLocation::Standalone;
520 Перебор — for (const UObject* ObjectBeingEdited : *ObjectsBeingEdited)
523   Объявляет — UPackage* const Package = ObjectBeingEdited->GetOutermost();
524   Если (Package && Package->GetFileSize())
526     Вызывает GConfig->SetInt( TEXT("AssetEditorToolkitTabLocation"), *ObjectBeingEdited->GetPathName(), static_cast<int32>(AssetEditorToolkitTabLocation), GEditorPerProjectIni )
533     Записывает в bConfigChanged значение true
537 Если (!bConfigChanged)
539   Завершает вызов без значения
543 Если (const FConfigFile* ConfigFile = GConfig->FindConfigFile(GEditorPerProjectIni))
545   Объявляет — const FConfigSection* Section = ConfigFile->FindSection(TEXT("AssetEditorToolkitTabLocation"));
546   Если (Section && ConfigFile->Branch)
548     Объявляет — FString IniPath = ConfigFile->Branch->IniPath;
549     Объявляет — FConfigSection SectionCopy = *Section;
552     Вызывает Async(EAsyncExecution::ThreadPool, [IniPath, SectionCopy = MoveTemp(SectionCopy)]() { FConfigFile DiskFile; DiskFile.Read(IniPath); FConfigSection* MutableSection = const_cast<FConfigSection*>(DiskFile.FindOrAddConfigSection(TEXT("AssetEditorToolkitTabLocation"))); *MutableSection = SectionCopy; DiskFile.Write(IniPath); })
```

<a id="sym-1134722"></a>

## SStandaloneAssetEditorToolkitHost::SaveTabLocation::__anon9265ada40602

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.cpp, строка 553 · function

```
SStandaloneAssetEditorToolkitHost::SaveTabLocation::__anon9265ada40602()
```

Лямбда AST · строки 553–559

```
552 Захват лямбды — [IniPath, SectionCopy = MoveTemp(SectionCopy)]
554 Объявляет — FConfigFile DiskFile;
555 Вызывает DiskFile.Read(IniPath)
556 Объявляет — FConfigSection* MutableSection = const_cast<FConfigSection*>(DiskFile.FindOrAddConfigSection(TEXT("AssetEditorToolkitTabLocation")));
557 Записывает в *MutableSection значение SectionCopy
558 Вызывает DiskFile.Write(IniPath)
```

<a id="sym-1134723"></a>

## SStandaloneAssetEditorToolkitHost::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 26 · function

```
SStandaloneAssetEditorToolkitHost::SLATE_BEGIN_ARGS(SStandaloneAssetEditorToolkitHost)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1134724"></a>

## SStandaloneAssetEditorToolkitHost::SLATE_EVENT

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 27 · prototype

```
SStandaloneAssetEditorToolkitHost::SLATE_EVENT(FRequestAssetEditorClose,OnRequestClose)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1134725"></a>

## SStandaloneAssetEditorToolkitHost::SetupInitialContent

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 50 · prototype

```
void SStandaloneAssetEditorToolkitHost::SetupInitialContent(const TSharedRef<FTabManager::FLayout> & DefaultLayout,const TSharedPtr<SDockTab> & InHostTab,const bool bCreateDefaultStandaloneMenu)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134688)

Комментарий исходника

```
Fills in initial content by loading layout or using the defaults provided.  Must be called after
the widget is constructed.

@param   DefaultLayout                   The default layout to use if one couldn't be loaded
@param   InHostTab                       MajorTab hosting this standalong editor
@param   bCreateDefaultStandaloneMenu    True if the asset editor should automatically generate a default "asset" menu, or false if you're going to do this yourself in your derived asset editor's implementation
```

<a id="sym-1134726"></a>

## SStandaloneAssetEditorToolkitHost::~SStandaloneAssetEditorToolkitHost

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 53 · prototype

```
SStandaloneAssetEditorToolkitHost::~SStandaloneAssetEditorToolkitHost()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134708)

Комментарий исходника

```
Destructor
```

<a id="sym-1134727"></a>

## SStandaloneAssetEditorToolkitHost::GetParentWidget

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 56 · prototype

```
TSharedRef<class SWidget> SStandaloneAssetEditorToolkitHost::GetParentWidget()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134709)

Комментарий исходника

```
IToolkitHost interface
```

<a id="sym-1134728"></a>

## SStandaloneAssetEditorToolkitHost::BringToFront

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 57 · prototype

```
void SStandaloneAssetEditorToolkitHost::BringToFront()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134710)

<a id="sym-1134729"></a>

## SStandaloneAssetEditorToolkitHost::GetTabManager

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 58 · function

```
TSharedPtr<class FTabManager> SStandaloneAssetEditorToolkitHost::GetTabManager() const
```

AST · строки 58–58

```
58 Возвращает MyTabManager
```

<a id="sym-1134730"></a>

## SStandaloneAssetEditorToolkitHost::OnToolkitHostingStarted

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 59 · prototype

```
void SStandaloneAssetEditorToolkitHost::OnToolkitHostingStarted(const TSharedRef<class IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134711)

<a id="sym-1134731"></a>

## SStandaloneAssetEditorToolkitHost::OnToolkitHostingFinished

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 60 · prototype

```
void SStandaloneAssetEditorToolkitHost::OnToolkitHostingFinished(const TSharedRef<class IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134713)

<a id="sym-1134732"></a>

## SStandaloneAssetEditorToolkitHost::GetWorld

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 61 · prototype

```
UWorld * SStandaloneAssetEditorToolkitHost::GetWorld() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134714)

<a id="sym-1134733"></a>

## SStandaloneAssetEditorToolkitHost::GetCommonActions

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 62 · prototype

```
UTypedElementCommonActions * SStandaloneAssetEditorToolkitHost::GetCommonActions() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134715)

<a id="sym-1134734"></a>

## SStandaloneAssetEditorToolkitHost::GetStatusBarName

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 63 · function

```
FName SStandaloneAssetEditorToolkitHost::GetStatusBarName() const
```

AST · строки 63–63

```
63 Возвращает StatusBarName
```

<a id="sym-1134735"></a>

## SStandaloneAssetEditorToolkitHost::AddViewportOverlayWidget

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 64 · prototype

```
void SStandaloneAssetEditorToolkitHost::AddViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder=INDEX_NONE,TSharedPtr<IAssetViewport> InViewport=nullptr)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134716)

<a id="sym-1134736"></a>

## SStandaloneAssetEditorToolkitHost::RemoveViewportOverlayWidget

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 65 · prototype

```
void SStandaloneAssetEditorToolkitHost::RemoveViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,TSharedPtr<IAssetViewport> InViewport=nullptr)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134717)

<a id="sym-1134737"></a>

## SStandaloneAssetEditorToolkitHost::OnActiveViewportChanged

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 66 · function

```
FOnActiveViewportChanged & SStandaloneAssetEditorToolkitHost::OnActiveViewportChanged()
```

Границы Ctags · строки 66–66

```
66 Возвращает OnActiveViewportChangedDelegate
```

<a id="sym-1134738"></a>

## SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 67 · prototype

```
void SStandaloneAssetEditorToolkitHost::CreateDefaultStandaloneMenuBar(UToolMenu * MenuBar)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134689)

<a id="sym-1134739"></a>

## SStandaloneAssetEditorToolkitHost::SupportsKeyboardFocus

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 70 · function

```
bool SStandaloneAssetEditorToolkitHost::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–73

```
72 Возвращает true
```

<a id="sym-1134740"></a>

## SStandaloneAssetEditorToolkitHost::OnKeyDown

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 74 · prototype

```
FReply SStandaloneAssetEditorToolkitHost::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134718)

<a id="sym-1134741"></a>

## SStandaloneAssetEditorToolkitHost::RestoreFromLayout

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 78 · prototype

```
void SStandaloneAssetEditorToolkitHost::RestoreFromLayout(const TSharedRef<FTabManager::FLayout> & NewLayout)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134698)

Комментарий исходника

```
Fills in the content by loading the associated layout or using the defaults provided.  Must be called after
the widget is constructed.
```

<a id="sym-1134742"></a>

## SStandaloneAssetEditorToolkitHost::GenerateMenus

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 81 · prototype

```
void SStandaloneAssetEditorToolkitHost::GenerateMenus(bool bForceCreateMenu)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134701)

Комментарий исходника

```
Generates the ui for all menus and toolbars, potentially forcing the menu to be created even if it shouldn't
```

<a id="sym-1134743"></a>

## SStandaloneAssetEditorToolkitHost::GetMenuExtenders

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 84 · function

```
TArray<TSharedPtr<FExtender>> & SStandaloneAssetEditorToolkitHost::GetMenuExtenders()
```

Границы Ctags · строки 84–84

```
84 Возвращает MenuExtenders
```

<a id="sym-1134744"></a>

## SStandaloneAssetEditorToolkitHost::SetMenuOverlay

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 91 · prototype

```
void SStandaloneAssetEditorToolkitHost::SetMenuOverlay(TSharedRef<SWidget> NewOverlay)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134702)

Комментарий исходника

```
Set a widget to use in the menu bar overlay

@param NewOverlay  The widget to use as the overlay, will appear on the right side of the menu bar.
```

<a id="sym-1134745"></a>

## SStandaloneAssetEditorToolkitHost::SetToolbar

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 96 · prototype

```
void SStandaloneAssetEditorToolkitHost::SetToolbar(TSharedPtr<SWidget> Toolbar)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134703)

Комментарий исходника

```
Sets the contents of the toolbar in this asset editor
```

<a id="sym-1134746"></a>

## SStandaloneAssetEditorToolkitHost::RegisterDrawer

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 101 · prototype

```
void SStandaloneAssetEditorToolkitHost::RegisterDrawer(struct FWidgetDrawerConfig && Drawer,int32 SlotIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134704)

Комментарий исходника

```
Registers a drawer for the asset editor status bar
```

<a id="sym-1134747"></a>

## SStandaloneAssetEditorToolkitHost::GetEditorModeManager

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 103 · prototype

```
FEditorModeTools & SStandaloneAssetEditorToolkitHost::GetEditorModeManager() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134705)

<a id="sym-1134748"></a>

## SStandaloneAssetEditorToolkitHost::BindEditorCloseRequestToHostTab

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 108 · prototype

```
void SStandaloneAssetEditorToolkitHost::BindEditorCloseRequestToHostTab()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134706)

Комментарий исходника

```
Binds EditorCloseRequest to the HostTab so that it triggers when the tab is trying to close.
```

<a id="sym-1134749"></a>

## SStandaloneAssetEditorToolkitHost::UnbindEditorCloseRequestFromHostTab

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 113 · prototype

```
void SStandaloneAssetEditorToolkitHost::UnbindEditorCloseRequestFromHostTab()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134707)

Комментарий исходника

```
Unbinds EditorCloseRequest from the HostTab so that it doesn't trigger when the tab is trying to close.
```

<a id="sym-1134750"></a>

## SStandaloneAssetEditorToolkitHost::OnTabClosed

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 116 · prototype

```
void SStandaloneAssetEditorToolkitHost::OnTabClosed(TSharedRef<SDockTab> TabClosed)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134719)

<a id="sym-1134751"></a>

## SStandaloneAssetEditorToolkitHost::OnTabRelocated

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 117 · prototype

```
void SStandaloneAssetEditorToolkitHost::OnTabRelocated()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134720)

<a id="sym-1134752"></a>

## SStandaloneAssetEditorToolkitHost::SaveTabLocation

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 120 · prototype

```
void SStandaloneAssetEditorToolkitHost::SaveTabLocation() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134721)

Комментарий исходника

```
Saves this tab location into config to reopen properly
```

<a id="sym-1134753"></a>

## SStandaloneAssetEditorToolkitHost::ShutdownToolkitHost

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 122 · prototype

```
void SStandaloneAssetEditorToolkitHost::ShutdownToolkitHost()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134712)

<a id="sym-1134754"></a>

## SStandaloneAssetEditorToolkitHost::CreateMenuBar

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 125 · prototype

```
TSharedRef<SWidget> SStandaloneAssetEditorToolkitHost::CreateMenuBar(struct FToolMenuContext & ToolMenuContext) const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134700)

Комментарий исходника

```
Create the main menu bar, either generated by the toolkit host or by the MainFrame module.
```

<a id="sym-1134755"></a>

## SStandaloneAssetEditorToolkitHost::GetMenuName

Source/Editor/UnrealEd/Private/Toolkits/SStandaloneAssetEditorToolkitHost.h, строка 127 · prototype

```
FName SStandaloneAssetEditorToolkitHost::GetMenuName() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134699)

<a id="sym-1134756"></a>

## FSimpleAssetEditor::RegisterTabSpawners

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 21 · function

```
void FSimpleAssetEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 21–32

```
23 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_GenericAssetEditor", "Asset Editor"))
25 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
27 Вызывает InTabManager->RegisterTabSpawner( PropertiesTabId, FOnSpawnTab::CreateSP(this, &FSimpleAssetEditor::SpawnPropertiesTab) ) .SetDisplayName( LOCTEXT("PropertiesTab", "Details") ) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")) .SetReadOnlyBehavior(ETabReadOnlyBehavior::Custom)
```

<a id="sym-1134757"></a>

## FSimpleAssetEditor::UnregisterTabSpawners

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 34 · function

```
void FSimpleAssetEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 34–39

```
36 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
38 Вызывает InTabManager->UnregisterTabSpawner( PropertiesTabId )
```

<a id="sym-1134758"></a>

## FSimpleAssetEditor::~FSimpleAssetEditor

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 43 · function

```
FSimpleAssetEditor::~FSimpleAssetEditor()
```

AST · строки 43–49

```
45 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.RemoveAll(this)
46 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
48 Вызывает DetailsView.Reset()
```

<a id="sym-1134759"></a>

## FSimpleAssetEditor::InitEditor

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 52 · function

```
void FSimpleAssetEditor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit,FGetDetailsViewObjects GetDetailsViewObjects)
```

AST · строки 52–108

```
54 Записывает в EditingObjects значение ObjectsToEdit
55 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.AddSP(this, &FSimpleAssetEditor::HandleAssetPostImport)
56 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddSP(this, &FSimpleAssetEditor::OnObjectsReplaced)
58 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
59 Объявляет — FDetailsViewArgs DetailsViewArgs;
60 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
61 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
63 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout( "Standalone_SimpleAssetEditor_Layout_v4" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->Split ( FTabManager::NewStack() ->AddTab( PropertiesTabId, ETabState::OpenedTab ) ) ) );
78 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
79 Объявляет — const bool bCreateDefaultToolbar = true;
80 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, FSimpleAssetEditor::SimpleEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectsToEdit )
82 Вызывает RegenerateMenusAndToolbars()
93 Объявляет — const TArray<UObject*> ObjectsToEditInDetailsView = ( GetDetailsViewObjects.IsBound() ) ? GetDetailsViewObjects.Execute( ObjectsToEdit ) : ObjectsToEdit;
96 Перебор — for( UObject* ObjectToEditInDetailsView : ObjectsToEditInDetailsView )
98   Вызывает ObjectToEditInDetailsView->SetFlags(RF_Transactional)
101 Если ( DetailsView.IsValid() )
103   Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &FSimpleAssetEditor::IsPropertyEditingEnabled))
106   Вызывает DetailsView->SetObjects( ObjectsToEditInDetailsView )
```

<a id="sym-1134760"></a>

## FSimpleAssetEditor::GetToolkitFName

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 110 · function

```
FName FSimpleAssetEditor::GetToolkitFName() const
```

AST · строки 110–113

```
112 Возвращает ToolkitFName
```

<a id="sym-1134761"></a>

## FSimpleAssetEditor::GetBaseToolkitName

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 115 · function

```
FText FSimpleAssetEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Generic Asset Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает LOCTEXT("AppLabel", "Generic Asset Editor")
```

<a id="sym-1134762"></a>

## FSimpleAssetEditor::GetToolkitName

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 120 · function

```
FText FSimpleAssetEditor::GetToolkitName() const
```

AST · строки 120–169

```
122 Объявляет — const auto& EditingObjs = GetEditingObjects();
124 Вызывает check( EditingObjs.Num() > 0 )
126 Объявляет — FFormatNamedArguments Args;
127 Вызывает Args.Add( TEXT("ToolkitName"), GetBaseToolkitName() )
129 Если ( EditingObjs.Num() == 1 )
131   Объявляет — const UObject* EditingObject = EditingObjs[ 0 ];
132   Возвращает FText::FromString(EditingObject->GetName())
134 Иначе
136   Объявляет — UClass* SharedBaseClass = nullptr;
137   Цикл — for( int32 x = 0; x < EditingObjs.Num(); ++x )
139     Объявляет — UObject* Obj = EditingObjs[ x ];
140     Вызывает check( Obj )
142     Объявляет — UClass* ObjClass = Cast<UClass>(Obj);
143     Если (ObjClass == nullptr)
145       Записывает в ObjClass значение Obj->GetClass()
147     Вызывает check( ObjClass )
150     Если ( SharedBaseClass == nullptr )
152       Записывает в SharedBaseClass значение ObjClass
157     Цикл с условием — while( !ObjClass->IsChildOf( SharedBaseClass ) )
159       Записывает в SharedBaseClass значение SharedBaseClass->GetSuperClass()
163   Вызывает check(SharedBaseClass)
165   Вызывает Args.Add( TEXT("NumberOfObjects"), EditingObjs.Num() )
166   Вызывает Args.Add( TEXT("ClassName"), FText::FromString( SharedBaseClass->GetName() ) )
167   Возвращает FText::Format( LOCTEXT("ToolkitTitle_EditingMultiple", "{NumberOfObjects} {ClassName} - {ToolkitName}"), Args )
```

<a id="sym-1134763"></a>

## FSimpleAssetEditor::GetToolkitToolTipText

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 171 · function

```
FText FSimpleAssetEditor::GetToolkitToolTipText() const
```

AST · строки 171–220

```
173 Объявляет — const auto& EditingObjs = GetEditingObjects();
175 Вызывает check( EditingObjs.Num() > 0 )
177 Объявляет — FFormatNamedArguments Args;
178 Вызывает Args.Add( TEXT("ToolkitName"), GetBaseToolkitName() )
180 Если ( EditingObjs.Num() == 1 )
182   Объявляет — const UObject* EditingObject = EditingObjs[ 0 ];
183   Возвращает FAssetEditorToolkit::GetToolTipTextForObject(EditingObject)
185 Иначе
187   Объявляет — UClass* SharedBaseClass = NULL;
188   Цикл — for( int32 x = 0; x < EditingObjs.Num(); ++x )
190     Объявляет — UObject* Obj = EditingObjs[ x ];
191     Вызывает check( Obj )
193     Объявляет — UClass* ObjClass = Cast<UClass>(Obj);
194     Если (ObjClass == nullptr)
196       Записывает в ObjClass значение Obj->GetClass()
198     Вызывает check( ObjClass )
201     Если ( SharedBaseClass == nullptr )
203       Записывает в SharedBaseClass значение ObjClass
208     Цикл с условием — while( !ObjClass->IsChildOf( SharedBaseClass ) )
210       Записывает в SharedBaseClass значение SharedBaseClass->GetSuperClass()
214   Вызывает check(SharedBaseClass)
216   Вызывает Args.Add( TEXT("NumberOfObjects"), EditingObjs.Num() )
217   Вызывает Args.Add( TEXT("ClassName"), FText::FromString( SharedBaseClass->GetName() ) )
218   Возвращает FText::Format( LOCTEXT("ToolkitTitle_EditingMultipleToolTip", "{NumberOfObjects} {ClassName} - {ToolkitName}"), Args )
```

<a id="sym-1134764"></a>

## FSimpleAssetEditor::GetWorldCentricTabColorScale

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 222 · function

```
FLinearColor FSimpleAssetEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.5f, 0.0f, 0.0f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает FLinearColor( 0.5f, 0.0f, 0.0f, 0.5f )
```

<a id="sym-1134765"></a>

## FSimpleAssetEditor::SetPropertyVisibilityDelegate

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 227 · function

```
void FSimpleAssetEditor::SetPropertyVisibilityDelegate(FIsPropertyVisible InVisibilityDelegate)
```

AST · строки 227–231

```
229 Вызывает DetailsView->SetIsPropertyVisibleDelegate(InVisibilityDelegate)
230 Вызывает DetailsView->ForceRefresh()
```

<a id="sym-1134766"></a>

## FSimpleAssetEditor::SetPropertyEditingEnabledDelegate

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 233 · function

```
void FSimpleAssetEditor::SetPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled InPropertyEditingDelegate)
```

AST · строки 233–237

```
235 Записывает в IsPropertyEditingEnabledDelegate значение InPropertyEditingDelegate
236 Вызывает DetailsView->ForceRefresh()
```

<a id="sym-1134767"></a>

## FSimpleAssetEditor::SpawnPropertiesTab

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 239 · function

```
TSharedRef<SDockTab> FSimpleAssetEditor::SpawnPropertiesTab(const FSpawnTabArgs & Args)
```

AST · строки 239–250

```
241 Вызывает check( Args.GetTabId() == PropertiesTabId )
243 Возвращает SNew(SDockTab) .Label( LOCTEXT("GenericDetailsTitle", "Details") ) .TabColorScale( GetTabColorScale() ) .OnCanCloseTab_Lambda([]() { return false; }) [ DetailsView.ToSharedRef() ]
```

<a id="sym-1134768"></a>

## FSimpleAssetEditor::SpawnPropertiesTab::__anon06cd502e0102

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 246 · function

```
FSimpleAssetEditor::SpawnPropertiesTab::__anon06cd502e0102()
```

Лямбда AST · строки 246–246

```
246 Захват лямбды — []
246 Возвращает false
```

<a id="sym-1134769"></a>

## FSimpleAssetEditor::HandleAssetPostImport

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 252 · function

```
void FSimpleAssetEditor::HandleAssetPostImport(UFactory * InFactory,UObject * InObject)
```

AST · строки 252–259

```
254 Если (EditingObjects.Contains(InObject))
257   Вызывает DetailsView->SetObjects(EditingObjects)
```

<a id="sym-1134770"></a>

## FSimpleAssetEditor::OnObjectsReplaced

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 261 · function

```
void FSimpleAssetEditor::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 261–282

```
263 Объявляет — bool bChangedAny = false;
266 Цикл — for (int32 i = 0; i < EditingObjects.Num(); i++)
268   Объявляет — UObject* SourceObject = EditingObjects[i];
269   Объявляет — UObject* ReplacedObject = ReplacementMap.FindRef(SourceObject);
271   Если (ReplacedObject && ReplacedObject != SourceObject)
273     Записывает в EditingObjects[i] значение ReplacedObject
274     Записывает в bChangedAny значение true
278 Если (bChangedAny)
280   Вызывает DetailsView->SetObjects(EditingObjects)
```

<a id="sym-1134771"></a>

## FSimpleAssetEditor::GetWorldCentricTabPrefix

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 284 · function

```
FString FSimpleAssetEditor::GetWorldCentricTabPrefix() const
```

AST · строки 284–287

```
286 Возвращает LOCTEXT("WorldCentricTabPrefix", "Generic Asset ").ToString()
```

<a id="sym-1134772"></a>

## FSimpleAssetEditor::CreateEditor

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 289 · function

```
TSharedRef<FSimpleAssetEditor> FSimpleAssetEditor::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit,FGetDetailsViewObjects GetDetailsViewObjects)
```

AST · строки 289–298

```
291 Объявляет — TSharedRef< FSimpleAssetEditor > NewEditor( new FSimpleAssetEditor() );
293 Объявляет — TArray<UObject*> ObjectsToEdit;
294 Вызывает ObjectsToEdit.Add( ObjectToEdit )
295 Вызывает NewEditor->InitEditor( Mode, InitToolkitHost, ObjectsToEdit, GetDetailsViewObjects )
297 Возвращает NewEditor
```

<a id="sym-1134773"></a>

## FSimpleAssetEditor::CreateEditor

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 300 · function

```
TSharedRef<FSimpleAssetEditor> FSimpleAssetEditor::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit,FGetDetailsViewObjects GetDetailsViewObjects)
```

AST · строки 300–305

```
302 Объявляет — TSharedRef< FSimpleAssetEditor > NewEditor( new FSimpleAssetEditor() );
303 Вызывает NewEditor->InitEditor( Mode, InitToolkitHost, ObjectsToEdit, GetDetailsViewObjects )
304 Возвращает NewEditor
```

<a id="sym-1134774"></a>

## FSimpleAssetEditor::OnFindParentClassInContentBrowserClicked

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 307 · function

```
FReply FSimpleAssetEditor::OnFindParentClassInContentBrowserClicked(TObjectPtr<UObject> SyncToClass) const
```

AST · строки 307–316

```
309 Если (SyncToClass)
311   Объявляет — TArray<UObject*> ObjectList { SyncToClass };
312   Вызывает GEditor->SyncBrowserToObjects(ObjectList)
315 Возвращает FReply::Handled()
```

<a id="sym-1134775"></a>

## FSimpleAssetEditor::OnEditParentClassClicked

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 318 · function

```
FReply FSimpleAssetEditor::OnEditParentClassClicked(TObjectPtr<UObject> EditClass) const
```

AST · строки 318–326

```
320 Если (EditClass)
322   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(EditClass)
325 Возвращает FReply::Handled()
```

<a id="sym-1134776"></a>

## FSimpleAssetEditor::IsPropertyEditingEnabled

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 328 · function

```
bool FSimpleAssetEditor::IsPropertyEditingEnabled() const
```

AST · строки 328–342

```
330 Объявляет — bool bIsPropertyEditingEnabled = true;
333 Если (IsPropertyEditingEnabledDelegate.IsBound())
335   Обновляет bIsPropertyEditingEnabled операцией &= с IsPropertyEditingEnabledDelegate.Execute()
339 Обновляет bIsPropertyEditingEnabled операцией &= с (GetOpenMethod() == EAssetOpenMethod::Edit)
341 Возвращает bIsPropertyEditingEnabled
```

<a id="sym-1134777"></a>

## FSimpleAssetEditor::PostRegenerateMenusAndToolbars

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 344 · function

```
void FSimpleAssetEditor::PostRegenerateMenusAndToolbars()
```

AST · строки 344–455

```
347 Объявляет — TArray<UClass*> ClassList;
348 Перебор — for (UObject* Obj : EditingObjects)
350   Вызывает check(Obj)
351   Вызывает ClassList.Add(Obj->GetClass())
354 Объявляет — UClass* CommonDenominatorClass = UClass::FindCommonBase(ClassList);
355 Объявляет — const bool bNotAllSame = (EditingObjects.Num() > 0) && (EditingObjects[0]->GetClass() != CommonDenominatorClass);
358 Если (CommonDenominatorClass)
361   Если (CommonDenominatorClass->ClassGeneratedBy)
364     Объявляет — TSharedRef<SHorizontalBox> MenuOverlayBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("BlueprintEditor_ParentClass", "Parent class: ")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSpacer) .Size(FVector2D(2.0f, 1.0f)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .ShadowOffset(FVector2D::UnitVector) .Text(FText::FromName(CommonDenominatorClass->ClassGeneratedBy->GetFName())) .TextStyle(FAppStyle::Get(), "Common.InheritedFromBlueprintTextStyle") .ToolTipText(LOCTEXT("ParentClassToolTip", "The class that the current Blueprint is based on. The parent provides the base definition, which the current Blueprint extends.")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &FSimpleAssetEditor::OnFindParentClassInContentBrowserClicked, CommonDenominatorClass->ClassGeneratedBy) .ToolTipText(LOCTEXT("FindParentInCBToolTip", "Find parent in Content Browser")) .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Search")) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &FSimpleAssetEditor::OnEditParentClassClicked, CommonDenominatorClass->ClassGeneratedBy) .ToolTipText(LOCTEXT("EditParentClassToolTip", "Open parent in editor")) .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Edit")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSpacer) .Size(FVector2D(8.0f, 1.0f)) ] ;
429     Вызывает SetMenuOverlay(MenuOverlayBox)
431   Иначе
434     Объявляет — TSharedRef<SHorizontalBox> MenuOverlayBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .ShadowOffset(FVector2D::UnitVector) .Text(bNotAllSame ? LOCTEXT("SimpleAssetEditor_AssetType_Varied", "Common Asset Type: ") : LOCTEXT("SimpleAssetEditor_AssetType", "Asset Type: ")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ FEditorClassUtils::GetSourceLink(CommonDenominatorClass) ];
452     Вызывает SetMenuOverlay(MenuOverlayBox)
```

<a id="sym-1134778"></a>

## FSimpleAssetEditor::GetEditingAssetTypeName

Source/Editor/UnrealEd/Private/Toolkits/SimpleAssetEditor.cpp, строка 457 · function

```
FName FSimpleAssetEditor::GetEditingAssetTypeName() const
```

AST · строки 457–461

```
460 Возвращает NAME_None
```

<a id="sym-1134779"></a>

## UAssetEditorContextObject::GetSelectionSet

Source/Editor/UnrealEd/Private/Tools/AssetEditorContextObject.cpp, строка 12 · function

```
const UTypedElementSelectionSet * UAssetEditorContextObject::GetSelectionSet() const
```

AST · строки 12–20

```
14 Если (GetToolkitHost())
16   Возвращает GetToolkitHost()->GetEditorModeManager().GetEditorSelectionSet()
19 Возвращает nullptr
```

<a id="sym-1134780"></a>

## UAssetEditorContextObject::GetMutableSelectionSet

Source/Editor/UnrealEd/Private/Tools/AssetEditorContextObject.cpp, строка 22 · function

```
UTypedElementSelectionSet * UAssetEditorContextObject::GetMutableSelectionSet()
```

AST · строки 22–30

```
24 Если (GetToolkitHost())
26   Возвращает GetToolkitHost()->GetEditorModeManager().GetEditorSelectionSet()
29 Возвращает nullptr
```

<a id="sym-1134781"></a>

## UAssetEditorContextObject::GetCommonActions

Source/Editor/UnrealEd/Private/Tools/AssetEditorContextObject.cpp, строка 32 · function

```
UTypedElementCommonActions * UAssetEditorContextObject::GetCommonActions()
```

AST · строки 32–40

```
34 Если (GetToolkitHost())
36   Возвращает GetToolkitHost()->GetCommonActions()
39 Возвращает nullptr
```

<a id="sym-1134782"></a>

## UAssetEditorContextObject::GetEditingWorld

Source/Editor/UnrealEd/Private/Tools/AssetEditorContextObject.cpp, строка 42 · function

```
UWorld * UAssetEditorContextObject::GetEditingWorld() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает GetWorld()
```

<a id="sym-1134783"></a>

## UAssetEditorContextObject::GetToolkitHost

Source/Editor/UnrealEd/Private/Tools/AssetEditorContextObject.cpp, строка 47 · function

```
const IToolkitHost * UAssetEditorContextObject::GetToolkitHost() const
```

AST · строки 47–50

```
49 Возвращает ToolkitHost
```

<a id="sym-1134784"></a>

## UAssetEditorContextObject::GetMutableToolkitHost

Source/Editor/UnrealEd/Private/Tools/AssetEditorContextObject.cpp, строка 52 · function

```
IToolkitHost * UAssetEditorContextObject::GetMutableToolkitHost()
```

AST · строки 52–55

```
54 Возвращает ToolkitHost
```

<a id="sym-1134785"></a>

## UAssetEditorContextObject::SetToolkitHost

Source/Editor/UnrealEd/Private/Tools/AssetEditorContextObject.cpp, строка 57 · function

```
void UAssetEditorContextObject::SetToolkitHost(IToolkitHost * InToolkitHost)
```

Выполняет присваивание ToolkitHost из InToolkitHost. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в ToolkitHost значение InToolkitHost
```

<a id="sym-1134786"></a>

## UAssetEditorContextObject::GetSelectionSet

Source/Editor/UnrealEd/Private/Tools/AssetEditorContextObject.h, строка 17 · prototype

```
const UTypedElementSelectionSet * UAssetEditorContextObject::GetSelectionSet() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134779)

Комментарий исходника

```
Begin UAssetEditorContextObject interface
```

<a id="sym-1134787"></a>

## UAssetEditorContextObject::GetMutableSelectionSet

Source/Editor/UnrealEd/Private/Tools/AssetEditorContextObject.h, строка 18 · prototype

```
UTypedElementSelectionSet * UAssetEditorContextObject::GetMutableSelectionSet()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134780)

<a id="sym-1134788"></a>

## UAssetEditorContextObject::GetCommonActions

Source/Editor/UnrealEd/Private/Tools/AssetEditorContextObject.h, строка 19 · prototype

```
UTypedElementCommonActions * UAssetEditorContextObject::GetCommonActions()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134781)

<a id="sym-1134789"></a>

## UAssetEditorContextObject::GetEditingWorld

Source/Editor/UnrealEd/Private/Tools/AssetEditorContextObject.h, строка 20 · prototype

```
UWorld * UAssetEditorContextObject::GetEditingWorld() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134782)

<a id="sym-1134790"></a>

## UAssetEditorContextObject::GetToolkitHost

Source/Editor/UnrealEd/Private/Tools/AssetEditorContextObject.h, строка 21 · prototype

```
const IToolkitHost * UAssetEditorContextObject::GetToolkitHost() const
```

[Разбор связанной реализации](symbols-1135.md#sym-1134783)

<a id="sym-1134791"></a>

## UAssetEditorContextObject::GetMutableToolkitHost

Source/Editor/UnrealEd/Private/Tools/AssetEditorContextObject.h, строка 22 · prototype

```
IToolkitHost * UAssetEditorContextObject::GetMutableToolkitHost()
```

[Разбор связанной реализации](symbols-1135.md#sym-1134784)

<a id="sym-1134792"></a>

## UAssetEditorContextObject::SetToolkitHost

Source/Editor/UnrealEd/Private/Tools/AssetEditorContextObject.h, строка 28 · prototype

```
void UAssetEditorContextObject::SetToolkitHost(IToolkitHost * InToolkitHost)
```

[Разбор связанной реализации](symbols-1135.md#sym-1134785)

Комментарий исходника

```
Set the toolkit host associated with our asset editor.
```

<a id="sym-1134793"></a>

## FBaseAssetToolkit::FBaseAssetToolkit

Source/Editor/UnrealEd/Private/Tools/BaseAssetToolkit.cpp, строка 25 · function

```
FBaseAssetToolkit::FBaseAssetToolkit(UAssetEditor * InOwningAssetEditor)
```

AST · строки 25–54

```
26 Инициализирует — : FAssetEditorToolkit()
28 Записывает в OwningAssetEditor значение InOwningAssetEditor
30 Объявляет — FString LayoutString = TEXT("Standalone_Test_Layout_v2_") + LayoutAppendix;
31 Записывает в StandaloneDefaultLayout значение FTabManager::NewLayout(FName(LayoutString)) ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab(ViewportTabID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(DetailsTabID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ) )
```

<a id="sym-1134794"></a>

## FBaseAssetToolkit::~FBaseAssetToolkit

Source/Editor/UnrealEd/Private/Tools/BaseAssetToolkit.cpp, строка 56 · function

```
FBaseAssetToolkit::~FBaseAssetToolkit()
```

Передаёт управление OwningAssetEditor->OnToolkitClosed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает OwningAssetEditor->OnToolkitClosed()
```

<a id="sym-1134795"></a>

## FBaseAssetToolkit::RegisterTabSpawners

Source/Editor/UnrealEd/Private/Tools/BaseAssetToolkit.cpp, строка 61 · function

```
void FBaseAssetToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 61–82

```
63 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
65 Если (!AssetEditorTabsCategory.IsValid())
68   Объявляет — const auto& LocalCategories = InTabManager->GetLocalWorkspaceMenuRoot()->GetChildItems();
69   Записывает в AssetEditorTabsCategory значение LocalCategories.Num() > 0 ? LocalCategories[0] : InTabManager->GetLocalWorkspaceMenuRoot()
72 Вызывает InTabManager->RegisterTabSpawner(ViewportTabID, FOnSpawnTab::CreateSP(this, &FBaseAssetToolkit::SpawnTab_Viewport)) .SetDisplayName(LOCTEXT("ViewportTab", "Viewport")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
77 Вызывает InTabManager->RegisterTabSpawner(DetailsTabID, FOnSpawnTab::CreateSP(this, &FBaseAssetToolkit::SpawnTab_Details)) .SetDisplayName(LOCTEXT("Details", "Details")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-1134796"></a>

## FBaseAssetToolkit::UnregisterTabSpawners

Source/Editor/UnrealEd/Private/Tools/BaseAssetToolkit.cpp, строка 84 · function

```
void FBaseAssetToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 84–90

```
86 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
88 Вызывает InTabManager->UnregisterTabSpawner(ViewportTabID)
89 Вызывает InTabManager->UnregisterTabSpawner(DetailsTabID)
```

<a id="sym-1134797"></a>

## FBaseAssetToolkit::GetDefaultLayout

Source/Editor/UnrealEd/Private/Tools/BaseAssetToolkit.cpp, строка 92 · function

```
const TSharedRef<FTabManager::FLayout> FBaseAssetToolkit::GetDefaultLayout() const
```

Возвращает результат StandaloneDefaultLayout.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает StandaloneDefaultLayout.ToSharedRef()
```

<a id="sym-1134798"></a>

## FBaseAssetToolkit::SpawnTab_Viewport

Source/Editor/UnrealEd/Private/Tools/BaseAssetToolkit.cpp, строка 97 · function

```
TSharedRef<SDockTab> FBaseAssetToolkit::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 97–105

```
99 Объявляет — TSharedRef< SDockTab > DockableTab = SNew(SDockTab);
102 Объявляет — const FString LayoutId = FString("BaseAssetViewport");
103 Вызывает ViewportTabContent->Initialize(ViewportDelegate, DockableTab, LayoutId)
104 Возвращает DockableTab
```

<a id="sym-1134799"></a>

## FBaseAssetToolkit::SpawnTab_Details

Source/Editor/UnrealEd/Private/Tools/BaseAssetToolkit.cpp, строка 107 · function

```
TSharedRef<SDockTab> FBaseAssetToolkit::SpawnTab_Details(const FSpawnTabArgs & Args)
```

AST · строки 107–116

```
109 Объявляет — TSharedPtr<SDockTab> DetailsTab = SNew(SDockTab) .Label(LOCTEXT("BaseDetailsTitle", "Details")) [ DetailsView.ToSharedRef() ];
115 Возвращает DetailsTab.ToSharedRef()
```

<a id="sym-1134800"></a>

## FBaseAssetToolkit::CreateDetailsView

Source/Editor/UnrealEd/Private/Tools/BaseAssetToolkit.cpp, строка 118 · function

```
TSharedRef<IDetailsView> FBaseAssetToolkit::CreateDetailsView()
```

AST · строки 118–125

```
120 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
121 Объявляет — FDetailsViewArgs DetailsViewArgs;
122 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
123 Записывает в DetailsViewArgs.bHideSelectionTip значение true
124 Возвращает PropertyEditorModule.CreateDetailView(DetailsViewArgs)
```

<a id="sym-1134801"></a>

## FBaseAssetToolkit::RegisterToolbar

Source/Editor/UnrealEd/Private/Tools/BaseAssetToolkit.cpp, строка 127 · function

```
void FBaseAssetToolkit::RegisterToolbar()
```

AST · строки 127–129

```
128 Пустое тело функции.
```

<a id="sym-1134802"></a>

## FBaseAssetToolkit::GetViewportDelegate

Source/Editor/UnrealEd/Private/Tools/BaseAssetToolkit.cpp, строка 131 · function

```
AssetEditorViewportFactoryFunction FBaseAssetToolkit::GetViewportDelegate()
```

AST · строки 131–141

```
134 Объявляет — AssetEditorViewportFactoryFunction TempViewportDelegate = [this](const FAssetEditorViewportConstructionArgs& InArgs) { return SNew(SAssetEditorViewport, InArgs) .EditorViewportClient(ViewportClient); };
140 Возвращает TempViewportDelegate
```

<a id="sym-1134803"></a>

## FBaseAssetToolkit::GetViewportDelegate::__anone32816960102

Source/Editor/UnrealEd/Private/Tools/BaseAssetToolkit.cpp, строка 135 · function

```
FBaseAssetToolkit::GetViewportDelegate::__anone32816960102(const FAssetEditorViewportConstructionArgs& InArgs)
```

Лямбда AST · строки 135–138

```
134 Захват лямбды — [this]
136 Возвращает SNew(SAssetEditorViewport, InArgs) .EditorViewportClient(ViewportClient)
```

<a id="sym-1134804"></a>

## FBaseAssetToolkit::CreateEditorViewportClient

Source/Editor/UnrealEd/Private/Tools/BaseAssetToolkit.cpp, строка 143 · function

```
TSharedPtr<FEditorViewportClient> FBaseAssetToolkit::CreateEditorViewportClient() const
```

AST · строки 143–149

```
145 Объявляет — FPreviewScene* PreviewScene = new FPreviewScene(FPreviewScene::ConstructionValues());
146 Вызывает StaticCastSharedPtr<FAssetEditorModeManager>(EditorModeManager)->SetPreviewScene(PreviewScene)
148 Возвращает MakeShared<FEditorViewportClient>(EditorModeManager.Get(), PreviewScene)
```

<a id="sym-1134805"></a>

## FBaseAssetToolkit::CreateWidgets

Source/Editor/UnrealEd/Private/Tools/BaseAssetToolkit.cpp, строка 151 · function

```
void FBaseAssetToolkit::CreateWidgets()
```

AST · строки 151–162

```
153 Вызывает RegisterToolbar()
154 Вызывает CreateEditorModeManager()
155 Записывает в ViewportClient значение CreateEditorViewportClient()
156 Записывает в ViewportDelegate значение GetViewportDelegate()
157 Записывает в ViewportTabContent значение MakeShareable(new FEditorViewportTabContent())
158 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
160 Записывает в DetailsView значение CreateDetailsView()
161 Вызывает check(DetailsView.IsValid())
```

<a id="sym-1134806"></a>

## FBaseAssetToolkit::SetEditingObject

Source/Editor/UnrealEd/Private/Tools/BaseAssetToolkit.cpp, строка 164 · function

```
void FBaseAssetToolkit::SetEditingObject(class UObject * InObject)
```

Передаёт управление DetailsView->SetObject с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает DetailsView->SetObject(InObject)
```

<a id="sym-1134807"></a>

## FBaseAssetToolkit::CreateEditorModeManager

Source/Editor/UnrealEd/Private/Tools/BaseAssetToolkit.cpp, строка 169 · function

```
void FBaseAssetToolkit::CreateEditorModeManager()
```

AST · строки 169–172

```
171 Записывает в EditorModeManager значение MakeShared<FAssetEditorModeManager>()
```

<a id="sym-1134808"></a>

## FLevelEditorSelectModeWidgetHelper::ShouldDrawWidget

Source/Editor/UnrealEd/Private/Tools/DefaultEdMode.cpp, строка 16 · function

```
bool FLevelEditorSelectModeWidgetHelper::ShouldDrawWidget() const
```

AST · строки 16–24

```
18 Если (GCurrentLevelEditingViewportClient)
20   Объявляет — FTypedElementListConstRef ElementsToManipulate = GCurrentLevelEditingViewportClient->GetElementsToManipulate();
21   Возвращает ElementsToManipulate->Num() > 0
23 Возвращает false
```

<a id="sym-1134809"></a>

## FLevelEditorSelectModeWidgetHelper::RequiresLegacyViewportInteractions

Source/Editor/UnrealEd/Private/Tools/DefaultEdMode.cpp, строка 26 · function

```
bool FLevelEditorSelectModeWidgetHelper::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1134810"></a>

## UEdModeDefault::UEdModeDefault

Source/Editor/UnrealEd/Private/Tools/DefaultEdMode.cpp, строка 29 · function

```
UEdModeDefault::UEdModeDefault()
```

AST · строки 29–36

```
31 Записывает в Info значение FEditorModeInfo( FBuiltinEditorModes::EM_Default, NSLOCTEXT("DefaultMode", "DisplayName", "Selection"), FSlateIcon("EditorStyle", "LevelEditor.SelectMode", "LevelEditor.SelectMode.Small"), true, 0)
```

<a id="sym-1134811"></a>

## UEdModeDefault::UsesPropertyWidgets

Source/Editor/UnrealEd/Private/Tools/DefaultEdMode.cpp, строка 38 · function

```
bool UEdModeDefault::UsesPropertyWidgets() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–41

```
40 Возвращает true
```

<a id="sym-1134812"></a>

## UEdModeDefault::UsesToolkits

Source/Editor/UnrealEd/Private/Tools/DefaultEdMode.cpp, строка 43 · function

```
bool UEdModeDefault::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-1134813"></a>

## UEdModeDefault::CreateWidgetHelper

Source/Editor/UnrealEd/Private/Tools/DefaultEdMode.cpp, строка 48 · function

```
TSharedRef<FLegacyEdModeWidgetHelper> UEdModeDefault::CreateWidgetHelper()
```

AST · строки 48–51

```
50 Возвращает MakeShared<FLevelEditorSelectModeWidgetHelper>()
```

<a id="sym-1134814"></a>

## FAssetEdModeWidgetHelper::RequiresLegacyViewportInteractions

Source/Editor/UnrealEd/Private/Tools/DefaultEdMode.cpp, строка 61 · function

```
bool FAssetEdModeWidgetHelper::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-1134815"></a>

## UAssetEdModeDefault::UAssetEdModeDefault

Source/Editor/UnrealEd/Private/Tools/DefaultEdMode.cpp, строка 64 · function

```
UAssetEdModeDefault::UAssetEdModeDefault()
```

AST · строки 64–71

```
66 Записывает в Info значение FEditorModeInfo( FAssetEdModes::EM_AssetDefault, NSLOCTEXT("AssetDefaultMode", "DisplayName", "AssetSelection"), FSlateIcon("EditorStyle", "LevelEditor.SelectMode", "LevelEditor.SelectMode.Small"), false, 0)
```

<a id="sym-1134816"></a>

## UAssetEdModeDefault::CreateWidgetHelper

Source/Editor/UnrealEd/Private/Tools/DefaultEdMode.cpp, строка 73 · function

```
TSharedRef<FLegacyEdModeWidgetHelper> UAssetEdModeDefault::CreateWidgetHelper()
```

AST · строки 73–76

```
75 Возвращает MakeShared<FAssetEdModeWidgetHelper>()
```

<a id="sym-1134817"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 51 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogInteractiveToolsContext,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1134818"></a>

## FEdModeToolsContextQueriesImpl::FEdModeToolsContextQueriesImpl

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 96 · function

```
FEdModeToolsContextQueriesImpl::FEdModeToolsContextQueriesImpl(UEditorInteractiveToolsContext * Context,FEditorModeTools * InEditorModeManager)
```

AST · строки 96–100

```
98 Записывает в ToolsContext значение Context
99 Записывает в EditorModeManager значение InEditorModeManager
```

<a id="sym-1134819"></a>

## FEdModeToolsContextQueriesImpl::CacheCurrentViewState

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 102 · function

```
void FEdModeToolsContextQueriesImpl::CacheCurrentViewState(FEditorViewportClient * ViewportClient)
```

AST · строки 102–152

```
104 Записывает в CachedViewportClient значение ViewportClient
105 Объявляет — FViewportCameraTransform ViewTransform = ViewportClient->GetViewTransform();
106 Записывает в CachedViewState.bIsOrthographic значение ViewportClient->IsOrtho()
107 Записывает в CachedViewState.Position значение ViewTransform.GetLocation()
108 Записывает в CachedViewState.HorizontalFOVDegrees значение ViewportClient->ViewFOV
109 Записывает в CachedViewState.AspectRatio значение ViewportClient->AspectRatio
112 Если (CachedViewState.bIsOrthographic == false)
116   Объявляет — FRotator ViewRotation = (ViewportClient->bUsingOrbitCamera) ? ViewTransform.ComputeOrbitMatrix().InverseFast().Rotator() : ViewTransform.GetRotation();
119   Записывает в CachedViewState.Orientation значение ViewRotation.Quaternion()
121 Иначе
124   Выбор ветви — switch (ViewportClient->ViewportType)
126     Ветка LVT_OrthoXY
127       Записывает в CachedViewState.Orientation значение FQuat(FRotator(-90.0f, -90.0f, 0.0f))
128       Выходит из ближайшего цикла или switch — break;
129     Ветка LVT_OrthoNegativeXY
130       Записывает в CachedViewState.Orientation значение FQuat(FRotator(90.0f, 90.0f, 0.0f))
131       Выходит из ближайшего цикла или switch — break;
132     Ветка LVT_OrthoXZ
133       Записывает в CachedViewState.Orientation значение FQuat(FRotator(0.0f, -90.0f, 0.0f))
134       Выходит из ближайшего цикла или switch — break;
135     Ветка LVT_OrthoNegativeXZ
136       Записывает в CachedViewState.Orientation значение FQuat(FRotator(0.0f, 90.0f, 0.0f))
137       Выходит из ближайшего цикла или switch — break;
138     Ветка LVT_OrthoYZ
139       Записывает в CachedViewState.Orientation значение FQuat(FRotator(0.0f, 0.0f, 0.0f))
140       Выходит из ближайшего цикла или switch — break;
141     Ветка LVT_OrthoNegativeYZ
142       Записывает в CachedViewState.Orientation значение FQuat(FRotator(0.0f, 180.0f, 0.0f))
143       Выходит из ближайшего цикла или switch — break;
144     Ветка default
145       Записывает в CachedViewState.Orientation значение FQuat::Identity
148   Записывает в CachedViewState.OrthoWorldCoordinateWidth значение ViewportClient->GetOrthoUnitsPerPixel(ViewportClient->Viewport) * static_cast<float>(ViewportClient->Viewport->GetSizeXY().X)
151 Записывает в CachedViewState.bIsVR значение false
```

<a id="sym-1134820"></a>

## FEdModeToolsContextQueriesImpl::GetCurrentEditingWorld

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 154 · function

```
UWorld * FEdModeToolsContextQueriesImpl::GetCurrentEditingWorld() const
```

Возвращает результат EditorModeManager->GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает EditorModeManager->GetWorld()
```

<a id="sym-1134821"></a>

## FEdModeToolsContextQueriesImpl::GetCurrentSelectionState

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 159 · function

```
void FEdModeToolsContextQueriesImpl::GetCurrentSelectionState(FToolBuilderState & StateOut) const
```

AST с фрагментами · строки 159–171

```
161 Записывает в StateOut.ToolManager значение ToolsContext->ToolManager
162 Записывает в StateOut.TargetManager значение ToolsContext->TargetManager
163 Записывает в StateOut.GizmoManager значение ToolsContext->GizmoManager
164 Записывает в StateOut.World значение EditorModeManager->GetWorld()
165 Вызывает EditorModeManager->GetSelectedActors()->GetSelectedObjects(StateOut.SelectedActors)
166 Вызывает EditorModeManager->GetSelectedComponents()->GetSelectedObjects(StateOut.SelectedComponents)
168 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS StateOut.TypedElementSelectionSet = EditorModeManager->GetEditorSelectionSet();
170 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1134822"></a>

## FEdModeToolsContextQueriesImpl::GetCurrentViewState

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 173 · function

```
void FEdModeToolsContextQueriesImpl::GetCurrentViewState(FViewCameraState & StateOut) const
```

Выполняет присваивание StateOut из CachedViewState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–176

```
175 Записывает в StateOut значение CachedViewState
```

<a id="sym-1134823"></a>

## FEdModeToolsContextQueriesImpl::GetCurrentCoordinateSystem

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 178 · function

```
EToolContextCoordinateSystem FEdModeToolsContextQueriesImpl::GetCurrentCoordinateSystem() const
```

AST · строки 178–182

```
180 Объявляет — ECoordSystem CoordSys = EditorModeManager->GetCoordSystem();
181 Возвращает (CoordSys == COORD_World) ? EToolContextCoordinateSystem::World : EToolContextCoordinateSystem::Local
```

<a id="sym-1134824"></a>

## FEdModeToolsContextQueriesImpl::GetCurrentTransformGizmoMode

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 184 · function

```
EToolContextTransformGizmoMode FEdModeToolsContextQueriesImpl::GetCurrentTransformGizmoMode() const
```

AST · строки 184–203

```
186 Если (ToolsContext->GetForceCombinedGizmoModeEnabled() == false)
188   Объявляет — UE::Widget::EWidgetMode WidgetMode = EditorModeManager->GetWidgetMode();
189   Выбор ветви — switch (WidgetMode)
191     Ветка UE::Widget::EWidgetMode::WM_None
192       Возвращает EToolContextTransformGizmoMode::NoGizmo
193     Ветка UE::Widget::EWidgetMode::WM_Translate
194       Возвращает EToolContextTransformGizmoMode::Translation
195     Ветка UE::Widget::EWidgetMode::WM_Rotate
196       Возвращает EToolContextTransformGizmoMode::Rotation
197     Ветка UE::Widget::EWidgetMode::WM_Scale
198       Возвращает EToolContextTransformGizmoMode::Scale
202 Возвращает EToolContextTransformGizmoMode::Combined
```

<a id="sym-1134825"></a>

## FEdModeToolsContextQueriesImpl::GetCurrentSnappingSettings

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 205 · function

```
FToolContextSnappingConfiguration FEdModeToolsContextQueriesImpl::GetCurrentSnappingSettings() const
```

AST · строки 205–224

```
207 Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
209 Объявляет — FToolContextSnappingConfiguration Config;
210 Записывает в Config.bIsSnappingActive значение ViewportSettings->bSnappingActive
211 Записывает в Config.bEnablePositionGridSnapping значение (ViewportSettings->GridEnabled != 0)
212 Объявляет — float EditorGridSize = GEditor->GetGridSize();
213 Записывает в Config.PositionGridDimensions значение FVector(EditorGridSize, EditorGridSize, EditorGridSize)
214 Записывает в Config.bEnableRotationGridSnapping значение (ViewportSettings->RotGridEnabled != 0)
215 Записывает в Config.RotationGridAngles значение GEditor->GetRotGridSize()
216 Записывает в Config.bEnableScaleGridSnapping значение (ViewportSettings->SnapScaleEnabled != 0)
217 Записывает в Config.ScaleGridSize значение GEditor->GetScaleGridSize()
218 Записывает в Config.bEnableAbsoluteWorldSnapping значение ToolsContext->GetAbsoluteWorldSnappingEnabled()
220 Записывает в Config.ObjectTransform.bEnable значение (ViewportSettings->bEnableActorSnap != 0)
221 Записывает в Config.ObjectTransform.SnapDistance значение FSnappingUtils::GetActorSnapDistance()
223 Возвращает Config
```

<a id="sym-1134826"></a>

## FEdModeToolsContextQueriesImpl::GetStandardMaterial

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 226 · function

```
UMaterialInterface * FEdModeToolsContextQueriesImpl::GetStandardMaterial(EStandardToolContextMaterials MaterialType) const
```

AST · строки 226–234

```
228 Если (MaterialType == EStandardToolContextMaterials::VertexColorMaterial)
230   Возвращает ToolsContext->StandardVertexColorMaterial
232 Вызывает check(false)
233 Возвращает nullptr
```

<a id="sym-1134827"></a>

## FEdModeToolsContextQueriesImpl::GetHoveredViewport

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 236 · function

```
FViewport * FEdModeToolsContextQueriesImpl::GetHoveredViewport() const
```

AST · строки 236–244

```
238 Если (FEditorViewportClient* HoveredClient = EditorModeManager->GetHoveredViewportClient())
240   Возвращает HoveredClient->Viewport
243 Возвращает nullptr
```

<a id="sym-1134828"></a>

## FEdModeToolsContextQueriesImpl::GetFocusedViewport

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 246 · function

```
FViewport * FEdModeToolsContextQueriesImpl::GetFocusedViewport() const
```

AST · строки 246–254

```
248 Если (FEditorViewportClient* FocusedClient = EditorModeManager->GetFocusedViewportClient())
250   Возвращает FocusedClient->Viewport
253 Возвращает nullptr
```

<a id="sym-1134829"></a>

## FEdModeToolsContextTransactionImpl::FEdModeToolsContextTransactionImpl

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 260 · function

```
FEdModeToolsContextTransactionImpl::FEdModeToolsContextTransactionImpl(UEditorInteractiveToolsContext * Context,FEditorModeTools * InEditorModeManager)
```

AST · строки 260–266

```
261 Инициализирует — : ToolsContext(Context) , EditorModeManager(InEditorModeManager)
264 Вызывает check(EditorModeManager)
265 Вызывает check(ToolsContext)
```

<a id="sym-1134830"></a>

## FEdModeToolsContextTransactionImpl::DisplayMessage

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 269 · function

```
void FEdModeToolsContextTransactionImpl::DisplayMessage(const FText & Message,EToolMessageLevel Level)
```

AST · строки 269–285

```
271 Если (Level == EToolMessageLevel::UserNotification || Level == EToolMessageLevel::UserMessage)
273   Вызывает UE_LOGF(LogInteractiveToolsContext, Display, "%ls", *Message.ToString())
274   Вызывает ToolsContext->PostToolNotificationMessage(Message)
276 Иначе
276   Если (Level == EToolMessageLevel::UserWarning || Level == EToolMessageLevel::UserError)
278     Вызывает UE_LOGF(LogInteractiveToolsContext, Warning, "%ls", *Message.ToString())
279     Вызывает ToolsContext->PostToolWarningMessage(Message)
281   Иначе
283     Вызывает UE_LOGF(LogInteractiveToolsContext, Warning, "%ls", *Message.ToString())
```

<a id="sym-1134831"></a>

## FEdModeToolsContextTransactionImpl::PostInvalidation

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 288 · function

```
void FEdModeToolsContextTransactionImpl::PostInvalidation()
```

Передаёт управление ToolsContext->PostInvalidation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает ToolsContext->PostInvalidation()
```

<a id="sym-1134832"></a>

## FEdModeToolsContextTransactionImpl::BeginUndoTransaction

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 293 · function

```
void FEdModeToolsContextTransactionImpl::BeginUndoTransaction(const FText & Description)
```

AST · строки 293–296

```
295 Записывает в Transaction значение MakeUnique<FScopedTransaction>(Description)
```

<a id="sym-1134833"></a>

## FEdModeToolsContextTransactionImpl::EndUndoTransaction

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 298 · function

```
void FEdModeToolsContextTransactionImpl::EndUndoTransaction()
```

Передаёт управление Transaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает Transaction.Reset()
```

<a id="sym-1134834"></a>

## FEdModeToolsContextTransactionImpl::CancelUndoTransaction

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 303 · function

```
void FEdModeToolsContextTransactionImpl::CancelUndoTransaction()
```

AST · строки 303–315

```
305 Если (Transaction)
307   Если (GUndo)
309     Вызывает GUndo->Apply()
312   Вызывает Transaction->Cancel()
313   Вызывает Transaction.Reset()
```

<a id="sym-1134835"></a>

## FEdModeToolsContextTransactionImpl::AppendChange

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 317 · function

```
void FEdModeToolsContextTransactionImpl::AppendChange(UObject * TargetObject,TUniquePtr<FToolCommandChange> Change,const FText & Description)
```

AST · строки 317–325

```
319 Объявляет — FScopedTransaction ScopedTransaction(Description);
321 Если (GUndo != nullptr)
323   Вызывает GUndo->StoreUndo(TargetObject, MoveTemp(Change))
```

<a id="sym-1134836"></a>

## FEdModeToolsContextTransactionImpl::RequestSelectionChange

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 328 · function

```
bool FEdModeToolsContextTransactionImpl::RequestSelectionChange(const FSelectedObjectsChangeList & SelectionChange)
```

AST · строки 328–358

```
330 Вызывает checkf(SelectionChange.Components.Num() == 0, TEXT("FEdModeToolsContextTransactionImpl::RequestSelectionChange - Component selection not supported yet"))
332 Если (SelectionChange.ModificationType == ESelectedObjectsModificationType::Clear)
334   Вызывает GEditor->SelectNone(true, true, false)
335   Возвращает true
338 Если (SelectionChange.ModificationType == ESelectedObjectsModificationType::Replace )
340   Вызывает GEditor->SelectNone(false, true, false)
343 Объявляет — bool bAdd = (SelectionChange.ModificationType != ESelectedObjectsModificationType::Remove);
344 Объявляет — int NumActors = SelectionChange.Actors.Num();
345 Цикл — for (int k = 0; k < NumActors; ++k)
351   Объявляет — bool bNotify = (k == NumActors-1);
352   Вызывает GEditor->SelectActor(SelectionChange.Actors[k], bAdd, bNotify, true, false)
355 Вызывает GEditor->NoteSelectionChange(true)
357 Возвращает true
```

<a id="sym-1134837"></a>

## UEditorInteractiveToolsContext::UEditorInteractiveToolsContext

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 370 · function

```
UEditorInteractiveToolsContext::UEditorInteractiveToolsContext()
```

AST · строки 370–374

```
372 Записывает в QueriesAPI значение nullptr
373 Записывает в TransactionAPI значение nullptr
```

<a id="sym-1134838"></a>

## UEditorInteractiveToolsContext::Initialize

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 378 · function

```
void UEditorInteractiveToolsContext::Initialize(IToolsContextQueriesAPI * QueriesAPIIn,IToolsContextTransactionsAPI * TransactionsAPIIn)
```

AST · строки 378–393

```
380 Вызывает UInteractiveToolsContext::Initialize(QueriesAPIIn, TransactionsAPIIn)
382 Записывает в InvalidationTimestamp значение 0
385 Записывает в GizmoViewContext значение ToolManager->GetContextObjectStore()->FindContext<UGizmoViewContext>()
387 Объявляет — UToolsContextCursorAPI* ToolsContextCursorAPI = ToolManager->GetContextObjectStore()->FindContext<UToolsContextCursorAPI>();
388 Если (!ToolsContextCursorAPI)
390   Записывает в ToolsContextCursorAPI значение NewObject< UToolsContextCursorAPI >()
391   Вызывает ToolManager->GetContextObjectStore()->AddContextObject(ToolsContextCursorAPI)
```

<a id="sym-1134839"></a>

## UEditorInteractiveToolsContext::Shutdown

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 395 · function

```
void UEditorInteractiveToolsContext::Shutdown()
```

AST · строки 395–403

```
397 Записывает в bIsActive значение false
400 Вызывает DeactivateAllActiveTools(EToolShutdownType::Accept)
402 Вызывает UInteractiveToolsContext::Shutdown()
```

<a id="sym-1134840"></a>

## UEditorInteractiveToolsContext::InitializeContextWithEditorModeManager

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 406 · function

```
void UEditorInteractiveToolsContext::InitializeContextWithEditorModeManager(FEditorModeTools * InEditorModeManager,UInputRouter * UseInputRouter)
```

AST · строки 406–442

```
408 Вызывает check(InEditorModeManager)
409 Записывает в EditorModeManager значение InEditorModeManager
411 Записывает в this->TransactionAPI значение new FEdModeToolsContextTransactionImpl(this, InEditorModeManager)
412 Записывает в this->QueriesAPI значение new FEdModeToolsContextQueriesImpl(this, InEditorModeManager)
414 Вызывает SetCreateGizmoManagerFunc([this](const FContextInitInfo& ContextInfo) { UEditorInteractiveGizmoManager* NewGizmoManager = NewObject<UEditorInteractiveGizmoManager>(ContextInfo.ToolsContext); NewGizmoManager->InitializeWithEditorModeManager(ContextInfo.QueriesAPI, ContextInfo.TransactionsAPI, ContextInfo.InputRouter, EditorModeManager); NewGizmoManager->RegisterDefaultGizmos(); return NewGizmoManager; })
422 Если (UseInputRouter != nullptr)
424   Вызывает SetCreateInputRouterFunc([this, UseInputRouter](const FContextInitInfo& ContextInfo) { return UseInputRouter; })
428   Вызывает SetShutdownInputRouterFunc([this](UInputRouter*) {})
431 Вызывает Initialize(QueriesAPI, TransactionAPI)
433 Если (UseInputRouter != nullptr)
436   Записывает в this->InputRouter->bAutoInvalidateOnHover значение true
437   Записывает в this->InputRouter->bAutoInvalidateOnCapture значение true
441 Записывает в StandardVertexColorMaterial значение GEngine->VertexColorMaterial
```

<a id="sym-1134841"></a>

## UEditorInteractiveToolsContext::InitializeContextWithEditorModeManager::__anon4a6786d70102

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 415 · function

```
UEditorInteractiveToolsContext::InitializeContextWithEditorModeManager::__anon4a6786d70102(const FContextInitInfo& ContextInfo)
```

Лямбда AST · строки 415–420

```
414 Захват лямбды — [this]
416 Объявляет — UEditorInteractiveGizmoManager* NewGizmoManager = NewObject<UEditorInteractiveGizmoManager>(ContextInfo.ToolsContext);
417 Вызывает NewGizmoManager->InitializeWithEditorModeManager(ContextInfo.QueriesAPI, ContextInfo.TransactionsAPI, ContextInfo.InputRouter, EditorModeManager)
418 Вызывает NewGizmoManager->RegisterDefaultGizmos()
419 Возвращает NewGizmoManager
```

<a id="sym-1134842"></a>

## UEditorInteractiveToolsContext::InitializeContextWithEditorModeManager::__anon4a6786d70202

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 425 · function

```
UEditorInteractiveToolsContext::InitializeContextWithEditorModeManager::__anon4a6786d70202(const FContextInitInfo& ContextInfo)
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — [this, UseInputRouter]
426 Возвращает UseInputRouter
```

<a id="sym-1134843"></a>

## UEditorInteractiveToolsContext::InitializeContextWithEditorModeManager::__anon4a6786d70302

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 428 · function

```
UEditorInteractiveToolsContext::InitializeContextWithEditorModeManager::__anon4a6786d70302(UInputRouter*)
```

Лямбда AST · строки 428–428

```
428 Захват лямбды — [this]
428 Пустое тело функции.
```

<a id="sym-1134844"></a>

## UEditorInteractiveToolsContext::ShutdownContext

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 445 · function

```
void UEditorInteractiveToolsContext::ShutdownContext()
```

AST · строки 445–463

```
447 Вызывает Shutdown()
449 Вызывает OnToolNotificationMessage.Clear()
450 Вызывает OnToolWarningMessage.Clear()
452 Если (QueriesAPI != nullptr)
454   Операция — delete QueriesAPI
455   Записывает в QueriesAPI значение nullptr
458 Если (TransactionAPI != nullptr)
460   Операция — delete TransactionAPI
461   Записывает в TransactionAPI значение nullptr
```

<a id="sym-1134845"></a>

## UEditorInteractiveToolsContext::TerminateActiveToolsOnPIEStart

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 466 · function

```
void UEditorInteractiveToolsContext::TerminateActiveToolsOnPIEStart()
```

AST · строки 466–472

```
468 Если (bDeactivateOnPIEStart)
470   Вызывает DeactivateAllActiveTools(EToolShutdownType::Accept)
```

<a id="sym-1134846"></a>

## UEditorInteractiveToolsContext::TerminateActiveToolsOnSaveWorld

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 473 · function

```
void UEditorInteractiveToolsContext::TerminateActiveToolsOnSaveWorld()
```

AST · строки 473–479

```
475 Если (bDeactivateOnSaveWorld)
477   Вызывает DeactivateAllActiveTools(EToolShutdownType::Accept)
```

<a id="sym-1134847"></a>

## UEditorInteractiveToolsContext::TerminateActiveToolsOnWorldTearDown

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 480 · function

```
void UEditorInteractiveToolsContext::TerminateActiveToolsOnWorldTearDown()
```

Передаёт управление DeactivateAllActiveTools с аргументами EToolShutdownType::Cancel. Сам вызов записан как отдельная инструкция.

AST · строки 480–483

```
482 Вызывает DeactivateAllActiveTools(EToolShutdownType::Cancel)
```

<a id="sym-1134848"></a>

## UEditorInteractiveToolsContext::TerminateActiveToolsOnLevelChange

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 484 · function

```
void UEditorInteractiveToolsContext::TerminateActiveToolsOnLevelChange()
```

AST · строки 484–490

```
486 Если (bDeactivateOnLevelChange)
488   Вызывает DeactivateAllActiveTools(EToolShutdownType::Cancel)
```

<a id="sym-1134849"></a>

## UEditorInteractiveToolsContext::PostInvalidation

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 492 · function

```
void UEditorInteractiveToolsContext::PostInvalidation()
```

AST · строки 492–495

```
494 Операция — InvalidationTimestamp++
```

<a id="sym-1134850"></a>

## UEditorInteractiveToolsContext::GetWorld

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 497 · function

```
UWorld * UEditorInteractiveToolsContext::GetWorld() const
```

AST · строки 497–505

```
499 Если (bIsActive && EditorModeManager)
501   Возвращает EditorModeManager->GetWorld()
504 Возвращает nullptr
```

<a id="sym-1134851"></a>

## UEditorInteractiveToolsContext::PropagateInvalidations

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 507 · function

```
void UEditorInteractiveToolsContext::PropagateInvalidations(FEditorViewportClient * ViewportClient)
```

AST · строки 507–521

```
511 Объявляет — const bool bSkipInvalidation = EditorModeManager && EditorModeManager->IsTracking() && ViewportClient != EditorModeManager->GetFocusedViewportClient();
512 Если (!bSkipInvalidation && ViewportClient)
514   Объявляет — int32& ViewportInvalidation = InvalidationMap.FindOrAdd(ViewportClient);
515   Если (ViewportInvalidation < InvalidationTimestamp)
517     Вызывает ViewportClient->Invalidate(false, false)
518     Записывает в ViewportInvalidation значение InvalidationTimestamp
```

<a id="sym-1134852"></a>

## UEditorInteractiveToolsContext::Tick

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 523 · function

```
void UEditorInteractiveToolsContext::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 523–558

```
525 Если ( PendingToolShutdownType )
527   Вызывает UInteractiveToolsContext::EndTool(EToolSide::Mouse, *PendingToolShutdownType)
528   Вызывает PendingToolShutdownType.Reset()
530 Если ( PendingToolToStart )
532   Если (UInteractiveToolsContext::StartTool(EToolSide::Mouse, *PendingToolToStart))
534     Вызывает SetEditorStateForTool()
536   Вызывает PendingToolToStart.Reset()
541 Если (EditorModeManager && EditorModeManager->GetFocusedViewportClient() != ViewportClient)
543   Завершает вызов без значения
549 Если (ViewportClient)
551   Вызывает ((FEdModeToolsContextQueriesImpl*)this->QueriesAPI)->CacheCurrentViewState(ViewportClient)
555 Вызывает ToolManager->Tick(DeltaTime)
556 Вызывает GizmoManager->Tick(DeltaTime)
557 Вызывает OnTick.Broadcast(DeltaTime)
```

<a id="sym-1134853"></a>

## FEdModeTempRenderContext::FEdModeTempRenderContext

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 570 · function

```
FEdModeTempRenderContext::FEdModeTempRenderContext(const FSceneView * View,FViewport * Viewport,FEditorViewportClient * ViewportClient,FPrimitiveDrawInterface * DrawInterface,EViewInteractionState ViewInteractionState)
```

AST · строки 570–574

```
571 Инициализирует — :PDI(DrawInterface), SceneView(View), ViewInteractionState(ViewInteractionState)
573 Вызывает CacheCurrentViewState(Viewport, ViewportClient)
```

<a id="sym-1134854"></a>

## FEdModeTempRenderContext::GetPrimitiveDrawInterface

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 576 · function

```
FPrimitiveDrawInterface * FEdModeTempRenderContext::GetPrimitiveDrawInterface()
```

AST · строки 576–579

```
578 Возвращает PDI
```

<a id="sym-1134855"></a>

## FEdModeTempRenderContext::GetSceneView

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 581 · function

```
const FSceneView * FEdModeTempRenderContext::GetSceneView()
```

AST · строки 581–584

```
583 Возвращает SceneView
```

<a id="sym-1134856"></a>

## FEdModeTempRenderContext::GetCameraState

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 586 · function

```
FViewCameraState FEdModeTempRenderContext::GetCameraState()
```

AST · строки 586–589

```
588 Возвращает ViewCameraState
```

<a id="sym-1134857"></a>

## FEdModeTempRenderContext::GetViewInteractionState

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 591 · function

```
EViewInteractionState FEdModeTempRenderContext::GetViewInteractionState()
```

AST · строки 591–594

```
593 Возвращает ViewInteractionState
```

<a id="sym-1134858"></a>

## FEdModeTempRenderContext::CacheCurrentViewState

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 596 · function

```
void FEdModeTempRenderContext::CacheCurrentViewState(FViewport * Viewport,FEditorViewportClient * ViewportClient)
```

AST · строки 596–651

```
598 Если (!ViewportClient)
600   Завершает вызов без значения
603 Объявляет — FViewportCameraTransform ViewTransform = ViewportClient->GetViewTransform();
604 Записывает в ViewCameraState.bIsOrthographic значение ViewportClient->IsOrtho()
605 Записывает в ViewCameraState.Position значение ViewTransform.GetLocation()
606 Записывает в ViewCameraState.HorizontalFOVDegrees значение ViewportClient->ViewFOV
607 Записывает в ViewCameraState.AspectRatio значение ViewportClient->AspectRatio
608 Записывает в ViewCameraState.DPIScale значение ViewportClient->GetDPIScale()
611 Если (ViewCameraState.bIsOrthographic == false)
615   Объявляет — FRotator ViewRotation = (ViewportClient->bUsingOrbitCamera) ? ViewTransform.ComputeOrbitMatrix().InverseFast().Rotator() : ViewTransform.GetRotation();
618   Записывает в ViewCameraState.Orientation значение ViewRotation.Quaternion()
620 Иначе
623   Выбор ветви — switch (ViewportClient->ViewportType)
625     Ветка LVT_OrthoXY
626       Записывает в ViewCameraState.Orientation значение FQuat(FRotator(-90.0f, -90.0f, 0.0f))
627       Выходит из ближайшего цикла или switch — break;
628     Ветка LVT_OrthoNegativeXY
629       Записывает в ViewCameraState.Orientation значение FQuat(FRotator(90.0f, 90.0f, 0.0f))
630       Выходит из ближайшего цикла или switch — break;
631     Ветка LVT_OrthoXZ
632       Записывает в ViewCameraState.Orientation значение FQuat(FRotator(0.0f, -90.0f, 0.0f))
633       Выходит из ближайшего цикла или switch — break;
634     Ветка LVT_OrthoNegativeXZ
635       Записывает в ViewCameraState.Orientation значение FQuat(FRotator(0.0f, 90.0f, 0.0f))
636       Выходит из ближайшего цикла или switch — break;
637     Ветка LVT_OrthoYZ
638       Записывает в ViewCameraState.Orientation значение FQuat(FRotator(0.0f, 0.0f, 0.0f))
639       Выходит из ближайшего цикла или switch — break;
640     Ветка LVT_OrthoNegativeYZ
641       Записывает в ViewCameraState.Orientation значение FQuat(FRotator(0.0f, 180.0f, 0.0f))
642       Выходит из ближайшего цикла или switch — break;
643     Ветка default
644       Записывает в ViewCameraState.Orientation значение FQuat::Identity
647   Записывает в ViewCameraState.OrthoWorldCoordinateWidth значение ViewportClient->GetOrthoUnitsPerPixel(ViewportClient->Viewport) * static_cast<float>(ViewportClient->Viewport->GetSizeXY().X)
650 Записывает в ViewCameraState.bIsVR значение false
```

<a id="sym-1134859"></a>

## UEditorInteractiveToolsContext::Render

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 656 · function

```
void UEditorInteractiveToolsContext::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 656–685

```
659 Если (PDI->IsHitTesting() && bEnableRenderingDuringHitProxyPass == false)
661   Завершает вызов без значения
668 Объявляет — FEditorViewportClient* ViewportClient = static_cast<FEditorViewportClient*>(Viewport->GetClient());
672 Если (GizmoViewContext && ViewportClient == EditorModeManager->GetHoveredViewportClient())
674   Вызывает GizmoViewContext->ResetFromSceneView(*View)
675   Вызывает GizmoViewContext->SetDPIScale(ViewportClient->GetDPIScale())
679 Объявляет — const EViewInteractionState InteractionState = GetViewInteractionStateFromViewportClient(ViewportClient);
681 Объявляет — FEdModeTempRenderContext RenderContext(View, Viewport, ViewportClient, PDI, InteractionState);
682 Вызывает ToolManager->Render(&RenderContext)
683 Вызывает GizmoManager->Render(&RenderContext)
684 Вызывает OnRender.Broadcast(&RenderContext)
```

<a id="sym-1134860"></a>

## UEditorInteractiveToolsContext::DrawHUD

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 687 · function

```
void UEditorInteractiveToolsContext::DrawHUD(FViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 687–696

```
689 Объявляет — FEditorViewportClient* EditorViewportClient = static_cast<FEditorViewportClient*>(Viewport->GetClient());
690 Объявляет — const EViewInteractionState InteractionState = GetViewInteractionStateFromViewportClient(EditorViewportClient);
692 Объявляет — FEdModeTempRenderContext RenderContext(View, Viewport, EditorViewportClient, nullptr /*PDI*/, InteractionState);
693 Вызывает ToolManager->DrawHUD(Canvas, &RenderContext)
694 Вызывает GizmoManager->DrawHUD(Canvas, &RenderContext)
695 Вызывает OnDrawHUD.Broadcast(Canvas, &RenderContext)
```

<a id="sym-1134861"></a>

## UEditorInteractiveToolsContext::ProcessEditDelete

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 699 · function

```
bool UEditorInteractiveToolsContext::ProcessEditDelete()
```

AST · строки 699–738

```
701 Если (ToolManager->HasAnyActiveTool() == false)
703   Возвращает false
706 Объявляет — bool bSkipDelete = false;
708 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
709 Цикл — for (int i = 0; i < SelectedActors->Num() && bSkipDelete == false; ++i)
711   Объявляет — UObject* SelectedActor = SelectedActors->GetSelectedObject(i);
715   Если ( Cast<AInternalToolFrameworkActor>(SelectedActor) != nullptr)
717     Записывает в bSkipDelete значение true
722   Объявляет — AActor* Actor = Cast<AActor>(SelectedActor);
723   Если (Actor != nullptr)
725     Объявляет — const TSet<UActorComponent*>& Components = Actor->GetComponents();
726     Перебор — for (const UActorComponent* Component : Components)
728       Если ( Component->Implements<UToolFrameworkComponent>() )
730         Записывает в bSkipDelete значение true
737 Возвращает bSkipDelete
```

<a id="sym-1134862"></a>

## UEditorInteractiveToolsContext::GetRayFromMousePos

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 742 · function

```
FRay UEditorInteractiveToolsContext::GetRayFromMousePos(FEditorViewportClient * ViewportClient,FViewport * Viewport,int MouseX,int MouseY)
```

AST · строки 742–746

```
744 Объявляет — constexpr bool bClampMouseToBounds = true;
745 Возвращает GetRayFromMousePos(ViewportClient, Viewport, MouseX, MouseY, bClampMouseToBounds)
```

<a id="sym-1134863"></a>

## UEditorInteractiveToolsContext::GetRayFromMousePos

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 748 · function

```
FRay UEditorInteractiveToolsContext::GetRayFromMousePos(FEditorViewportClient * ViewportClient,FViewport * Viewport,int MouseX,int MouseY,const bool bInClampMouseToBounds)
```

AST · строки 748–775

```
750 Если (!ViewportClient)
752   Возвращает FRay()
755 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( ViewportClient->Viewport, ViewportClient->GetScene(), ViewportClient->EngineShowFlags).SetRealtimeUpdate(ViewportClient->IsRealtime()));
760 Объявляет — FSceneView* View = ViewportClient->CalcSceneView(&ViewFamily);
761 Объявляет — FViewportCursorLocation MouseViewportRay(View, ViewportClient, MouseX, MouseY, bInClampMouseToBounds);
763 Объявляет — FVector RayOrigin = MouseViewportRay.GetOrigin();
764 Объявляет — FVector RayDirection = MouseViewportRay.GetDirection();
769 Если (ViewportClient->IsOrtho())
771   Обновляет RayOrigin операцией -= с UE_FLOAT_HUGE_DISTANCE * RayDirection
774 Возвращает FRay(RayOrigin, RayDirection, true)
```

<a id="sym-1134864"></a>

## UEditorInteractiveToolsContext::CanStartTool

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 778 · function

```
bool UEditorInteractiveToolsContext::CanStartTool(const FString ToolTypeIdentifier) const
```

Возвращает результат UInteractiveToolsContext::CanStartTool с аргументами EToolSide::Mouse, ToolTypeIdentifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 778–781

```
780 Возвращает UInteractiveToolsContext::CanStartTool(EToolSide::Mouse, ToolTypeIdentifier)
```

<a id="sym-1134865"></a>

## UEditorInteractiveToolsContext::HasActiveTool

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 783 · function

```
bool UEditorInteractiveToolsContext::HasActiveTool() const
```

Возвращает результат UInteractiveToolsContext::HasActiveTool с аргументами EToolSide::Mouse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 783–786

```
785 Возвращает UInteractiveToolsContext::HasActiveTool(EToolSide::Mouse)
```

<a id="sym-1134866"></a>

## UEditorInteractiveToolsContext::GetActiveToolName

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 788 · function

```
FString UEditorInteractiveToolsContext::GetActiveToolName() const
```

Возвращает результат UInteractiveToolsContext::GetActiveToolName с аргументами EToolSide::Mouse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 788–791

```
790 Возвращает UInteractiveToolsContext::GetActiveToolName(EToolSide::Mouse)
```

<a id="sym-1134867"></a>

## UEditorInteractiveToolsContext::ActiveToolHasAccept

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 793 · function

```
bool UEditorInteractiveToolsContext::ActiveToolHasAccept() const
```

Возвращает результат UInteractiveToolsContext::ActiveToolHasAccept с аргументами EToolSide::Mouse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 793–796

```
795 Возвращает UInteractiveToolsContext::ActiveToolHasAccept(EToolSide::Mouse)
```

<a id="sym-1134868"></a>

## UEditorInteractiveToolsContext::CanAcceptActiveTool

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 798 · function

```
bool UEditorInteractiveToolsContext::CanAcceptActiveTool() const
```

Возвращает результат UInteractiveToolsContext::CanAcceptActiveTool с аргументами EToolSide::Mouse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–801

```
800 Возвращает UInteractiveToolsContext::CanAcceptActiveTool(EToolSide::Mouse)
```

<a id="sym-1134869"></a>

## UEditorInteractiveToolsContext::CanCancelActiveTool

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 803 · function

```
bool UEditorInteractiveToolsContext::CanCancelActiveTool() const
```

Возвращает результат UInteractiveToolsContext::CanCancelActiveTool с аргументами EToolSide::Mouse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–806

```
805 Возвращает UInteractiveToolsContext::CanCancelActiveTool(EToolSide::Mouse)
```

<a id="sym-1134870"></a>

## UEditorInteractiveToolsContext::CanCompleteActiveTool

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 808 · function

```
bool UEditorInteractiveToolsContext::CanCompleteActiveTool() const
```

Возвращает результат UInteractiveToolsContext::CanCompleteActiveTool с аргументами EToolSide::Mouse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 808–811

```
810 Возвращает UInteractiveToolsContext::CanCompleteActiveTool(EToolSide::Mouse)
```

<a id="sym-1134871"></a>

## UEditorInteractiveToolsContext::StartTool

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 813 · function

```
void UEditorInteractiveToolsContext::StartTool(const FString ToolTypeIdentifier)
```

AST · строки 813–818

```
815 Объявляет — FString LocalIdentifier(ToolTypeIdentifier);
816 Записывает в PendingToolToStart значение LocalIdentifier
817 Вызывает PostInvalidation()
```

<a id="sym-1134872"></a>

## UEditorInteractiveToolsContext::EndTool

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 820 · function

```
void UEditorInteractiveToolsContext::EndTool(EToolShutdownType ShutdownType)
```

AST · строки 820–824

```
822 Записывает в PendingToolShutdownType значение ShutdownType
823 Вызывает PostInvalidation()
```

<a id="sym-1134873"></a>

## UEditorInteractiveToolsContext::Activate

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 826 · function

```
void UEditorInteractiveToolsContext::Activate()
```

Выполняет присваивание bIsActive из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 826–829

```
828 Записывает в bIsActive значение true
```

<a id="sym-1134874"></a>

## UEditorInteractiveToolsContext::Deactivate

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 831 · function

```
void UEditorInteractiveToolsContext::Deactivate()
```

Выполняет присваивание bIsActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 831–834

```
833 Записывает в bIsActive значение false
```

<a id="sym-1134875"></a>

## UEditorInteractiveToolsContext::DeactivateActiveTool

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 837 · function

```
void UEditorInteractiveToolsContext::DeactivateActiveTool(EToolSide WhichSide,EToolShutdownType ShutdownType)
```

AST · строки 837–841

```
839 Вызывает UInteractiveToolsContext::DeactivateActiveTool(WhichSide, ShutdownType)
840 Вызывает RestoreEditorState()
```

<a id="sym-1134876"></a>

## UEditorInteractiveToolsContext::DeactivateAllActiveTools

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 843 · function

```
void UEditorInteractiveToolsContext::DeactivateAllActiveTools(EToolShutdownType ShutdownType)
```

AST · строки 843–847

```
845 Вызывает UInteractiveToolsContext::DeactivateAllActiveTools(ShutdownType)
846 Вызывает RestoreEditorState()
```

<a id="sym-1134877"></a>

## UEditorInteractiveToolsContext::SetEditorStateForTool

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 849 · function

```
void UEditorInteractiveToolsContext::SetEditorStateForTool()
```

AST · строки 849–871

```
851 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
852 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
853 Если (LevelEditor.IsValid())
855   Объявляет — TArray<TSharedPtr<SLevelViewport>> Viewports = LevelEditor->GetViewports();
856   Перебор — for (const TSharedPtr<SLevelViewport>& ViewportWindow : Viewports)
858     Если (ViewportWindow.IsValid())
860       Объявляет — FEditorViewportClient& Viewport = ViewportWindow->GetAssetViewportClient();
861       Вызывает Viewport.EnableOverrideEngineShowFlags([](FEngineShowFlags& Flags) { Flags.SetTemporalAA(false); Flags.SetMotionBlur(false); // disable this as depending on fixed exposure settings the entire scene may turn black //Flags.SetEyeAdaptation(false); })
```

<a id="sym-1134878"></a>

## UEditorInteractiveToolsContext::SetEditorStateForTool::__anon4a6786d70402

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 862 · function

```
UEditorInteractiveToolsContext::SetEditorStateForTool::__anon4a6786d70402(FEngineShowFlags& Flags)
```

Лямбда AST · строки 862–867

```
861 Захват лямбды — []
863 Вызывает Flags.SetTemporalAA(false)
864 Вызывает Flags.SetMotionBlur(false)
```

<a id="sym-1134879"></a>

## UEditorInteractiveToolsContext::RestoreEditorState

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 873 · function

```
void UEditorInteractiveToolsContext::RestoreEditorState()
```

AST · строки 873–895

```
875 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
876 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
877 Если (LevelEditor.IsValid())
879   Объявляет — TArray<TSharedPtr<SLevelViewport>> Viewports = LevelEditor->GetViewports();
880   Перебор — for (const TSharedPtr<SLevelViewport>& ViewportWindow : Viewports)
882     Если (ViewportWindow.IsValid())
884       Объявляет — FEditorViewportClient& ViewportClient = ViewportWindow->GetAssetViewportClient();
885       Вызывает ViewportClient.DisableOverrideEngineShowFlags()
891       Вызывает ViewportClient.RequestInvalidateHitProxy(ViewportClient.Viewport)
```

<a id="sym-1134880"></a>

## UEditorInteractiveToolsContext::OnToolEnded

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 897 · function

```
void UEditorInteractiveToolsContext::OnToolEnded(UInteractiveToolManager * InToolManager,UInteractiveTool * InEndedTool)
```

Передаёт управление RestoreEditorState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 897–900

```
899 Вызывает RestoreEditorState()
```

<a id="sym-1134881"></a>

## UEditorInteractiveToolsContext::OnToolPostBuild

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 902 · function

```
void UEditorInteractiveToolsContext::OnToolPostBuild(UInteractiveToolManager * InToolManager,EToolSide InSide,UInteractiveTool * InBuiltTool,UInteractiveToolBuilder * InToolBuilder,const FToolBuilderState & ToolState)
```

AST · строки 902–905

```
903 Пустое тело функции.
```

<a id="sym-1134882"></a>

## UEditorInteractiveToolsContext::GetViewInteractionStateFromViewportClient

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 907 · function

```
EViewInteractionState UEditorInteractiveToolsContext::GetViewInteractionStateFromViewportClient(const FEditorViewportClient * InViewportClient) const
```

AST · строки 907–927

```
909 Если (!ensure(InViewportClient))
911   Возвращает EViewInteractionState::None
914 Объявляет — const FEditorViewportClient* Focused = EditorModeManager->GetFocusedViewportClient();
915 Объявляет — const FEditorViewportClient* Hovered = EditorModeManager->GetHoveredViewportClient();
916 Объявляет — EViewInteractionState InteractionState = EViewInteractionState::None;
917 Если (InViewportClient == Focused )
919   Обновляет InteractionState операцией |= с EViewInteractionState::Focused
921 Если (InViewportClient == Hovered )
923   Обновляет InteractionState операцией |= с EViewInteractionState::Hovered
926 Возвращает InteractionState
```

<a id="sym-1134883"></a>

## UEditorInteractiveToolsContext::SetEnableRenderingDuringHitProxyPass

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 929 · function

```
void UEditorInteractiveToolsContext::SetEnableRenderingDuringHitProxyPass(bool bEnabled)
```

Выполняет присваивание bEnableRenderingDuringHitProxyPass из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 929–932

```
931 Записывает в bEnableRenderingDuringHitProxyPass значение bEnabled
```

<a id="sym-1134884"></a>

## UEditorInteractiveToolsContext::SetForceCombinedGizmoMode

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 934 · function

```
void UEditorInteractiveToolsContext::SetForceCombinedGizmoMode(bool bEnabled)
```

Выполняет присваивание bForceCombinedGizmoMode из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 934–937

```
936 Записывает в bForceCombinedGizmoMode значение bEnabled
```

<a id="sym-1134885"></a>

## UEditorInteractiveToolsContext::SetAbsoluteWorldSnappingEnabled

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 939 · function

```
void UEditorInteractiveToolsContext::SetAbsoluteWorldSnappingEnabled(bool bEnabled)
```

Выполняет присваивание bEnableAbsoluteWorldSnapping из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 939–942

```
941 Записывает в bEnableAbsoluteWorldSnapping значение bEnabled
```

<a id="sym-1134886"></a>

## UEditorInteractiveToolsContext::SetDeactivateToolsOnPIEStart

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 944 · function

```
void UEditorInteractiveToolsContext::SetDeactivateToolsOnPIEStart(bool bDeactivateTools)
```

Выполняет присваивание bDeactivateOnPIEStart из bDeactivateTools. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 944–947

```
946 Записывает в bDeactivateOnPIEStart значение bDeactivateTools
```

<a id="sym-1134887"></a>

## UEditorInteractiveToolsContext::SetDeactivateToolsOnSaveWorld

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 949 · function

```
void UEditorInteractiveToolsContext::SetDeactivateToolsOnSaveWorld(bool bDeactivateTools)
```

Выполняет присваивание bDeactivateOnSaveWorld из bDeactivateTools. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 949–952

```
951 Записывает в bDeactivateOnSaveWorld значение bDeactivateTools
```

<a id="sym-1134888"></a>

## UEditorInteractiveToolsContext::SetDeactivateToolsOnLevelChange

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 954 · function

```
void UEditorInteractiveToolsContext::SetDeactivateToolsOnLevelChange(bool bDeactivateTools)
```

Выполняет присваивание bDeactivateOnLevelChange из bDeactivateTools. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 954–957

```
956 Записывает в bDeactivateOnLevelChange значение bDeactivateTools
```

<a id="sym-1134889"></a>

## UModeManagerInteractiveToolsContext::PropagateInvalidations

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 959 · function

```
void UModeManagerInteractiveToolsContext::PropagateInvalidations(FEditorViewportClient * ViewportClient)
```

AST · строки 959–966

```
961 Вызывает UEditorInteractiveToolsContext::PropagateInvalidations(ViewportClient)
962 Перебор — for (const TObjectPtr<UEdModeInteractiveToolsContext>& EdModeContext : EdModeToolsContexts)
964   Вызывает EdModeContext->PropagateInvalidations(ViewportClient)
```

<a id="sym-1134890"></a>

## UModeManagerInteractiveToolsContext::Tick

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 968 · function

```
void UModeManagerInteractiveToolsContext::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 968–1003

```
970 Вызывает UEditorInteractiveToolsContext::Tick(ViewportClient, DeltaTime)
971 Перебор — for (const TObjectPtr<UEdModeInteractiveToolsContext>& EdModeContext : EdModeToolsContexts)
973   Вызывает EdModeContext->Tick(ViewportClient, DeltaTime)
976 Если (bViewportInteractionsDirty)
978   Записывает в bViewportInteractionsDirty значение false
980   Если (const FEditorModeTools* ModeTools = GetParentEditorModeManager())
982     Записывает в bModesSupportViewportInteractions значение !ModeTools->RequiresLegacyViewportInteractions() || UE::Editor::Private::CVarIgnoreModeLegacyGizmoRequirements.GetValueOnGameThread()
983     Если (UEditorInteractiveGizmoManager* EditorGizmoManager = Cast<UEditorInteractiveGizmoManager>(GizmoManager))
985       Вызывает EditorGizmoManager->SetAllowEditorGizmos(bModesSupportViewportInteractions)
989   Если (UsesViewportInteractions())
991     Вызывает RegisterViewportInteractions()
993   Иначе
995     Вызывает UnregisterViewportInteractions()
999 Если (ViewportInteractionsBehaviorSource)
1001   Вызывает ViewportInteractionsBehaviorSource->Tick(DeltaTime)
```

<a id="sym-1134891"></a>

## UModeManagerInteractiveToolsContext::Render

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1005 · function

```
void UModeManagerInteractiveToolsContext::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 1005–1021

```
1007 Вызывает UEditorInteractiveToolsContext::Render(View, Viewport, PDI)
1008 Перебор — for (const TObjectPtr<UEdModeInteractiveToolsContext>& EdModeContext : EdModeToolsContexts)
1010   Вызывает EdModeContext->Render(View, Viewport, PDI)
1013 Если (ViewportInteractionsBehaviorSource)
1015   Объявляет — FEditorViewportClient* EditorViewportClient = static_cast<FEditorViewportClient*>(Viewport->GetClient());
1016   Объявляет — const EViewInteractionState InteractionState = GetViewInteractionStateFromViewportClient(EditorViewportClient);
1018   Объявляет — FEdModeTempRenderContext RenderContext(View, Viewport, EditorViewportClient, PDI, InteractionState);
1019   Вызывает ViewportInteractionsBehaviorSource->RenderTools(&RenderContext)
```

<a id="sym-1134892"></a>

## UModeManagerInteractiveToolsContext::DrawHUD

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1023 · function

```
void UModeManagerInteractiveToolsContext::DrawHUD(FViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 1023–1039

```
1025 Вызывает UEditorInteractiveToolsContext::DrawHUD(ViewportClient, Viewport, View, Canvas)
1026 Перебор — for (const TObjectPtr<UEdModeInteractiveToolsContext>& EdModeContext : EdModeToolsContexts)
1028   Вызывает EdModeContext->DrawHUD(ViewportClient, Viewport, View, Canvas)
1031 Если (ViewportInteractionsBehaviorSource)
1033   Объявляет — FEditorViewportClient* EditorViewportClient = static_cast<FEditorViewportClient*>(Viewport->GetClient());
1034   Объявляет — const EViewInteractionState InteractionState = GetViewInteractionStateFromViewportClient(EditorViewportClient);
1036   Объявляет — FEdModeTempRenderContext RenderContext(View, Viewport, EditorViewportClient, nullptr /* canvas-based, no PDI */, InteractionState);
1037   Вызывает ViewportInteractionsBehaviorSource->DrawTools(Canvas, &RenderContext)
```

<a id="sym-1134893"></a>

## UModeManagerInteractiveToolsContext::ProcessEditDelete

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1042 · function

```
bool UModeManagerInteractiveToolsContext::ProcessEditDelete()
```

AST · строки 1042–1050

```
1044 Объявляет — bool bHandled = UEditorInteractiveToolsContext::ProcessEditDelete();
1045 Перебор — for (const TObjectPtr<UEdModeInteractiveToolsContext>& EdModeContext : EdModeToolsContexts)
1047   Обновляет bHandled операцией |= с EdModeContext->ProcessEditDelete()
1049 Возвращает bHandled
```

<a id="sym-1134894"></a>

## UModeManagerInteractiveToolsContext::DeactivateAllActiveTools

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1052 · function

```
void UModeManagerInteractiveToolsContext::DeactivateAllActiveTools(EToolShutdownType ShutdownType)
```

AST · строки 1052–1060

```
1054 Перебор — for (UEdModeInteractiveToolsContext* EdModeContext : EdModeToolsContexts)
1056   Вызывает EdModeContext->DeactivateAllActiveTools(ShutdownType)
1059 Вызывает Super::DeactivateAllActiveTools(ShutdownType)
```

<a id="sym-1134895"></a>

## UModeManagerInteractiveToolsContext::UpdateStateWithoutRoutingInputKey

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1062 · function

```
void UModeManagerInteractiveToolsContext::UpdateStateWithoutRoutingInputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 1062–1086

```
1067 Если ((Event == IE_Pressed || Event == IE_Released) && Key.IsMouseButton())
1070   Если (Key.IsMouseButton())
1072     Если (Key == EKeys::LeftMouseButton)
1074       Записывает в CurrentMouseState.Mouse.Left.bDown значение (Event == IE_Pressed)
1076     Иначе
1076       Если (Key == EKeys::MiddleMouseButton)
1078         Записывает в CurrentMouseState.Mouse.Middle.bDown значение (Event == IE_Pressed)
1080       Иначе
1080         Если (Key == EKeys::RightMouseButton)
1082           Записывает в CurrentMouseState.Mouse.Right.bDown значение (Event == IE_Pressed)
```

<a id="sym-1134896"></a>

## UModeManagerInteractiveToolsContext::InputKey

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1088 · function

```
bool UModeManagerInteractiveToolsContext::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 1088–1210

```
1090 Ветка препроцессора — #ifdef ENABLE_DEBUG_PRINTING
1091   Если (Event == IE_Pressed)
1091     Вызывает UE_LOGF(LogInteractiveToolsContext, Warning, "PRESSED EVENT")
1092   Иначе
1092     Если (Event == IE_Released)
1092       Вызывает UE_LOGF(LogInteractiveToolsContext, Warning, "RELEASED EVENT")
1093     Иначе
1093       Если (Event == IE_Repeat)
1093         Вызывает UE_LOGF(LogInteractiveToolsContext, Warning, "REPEAT EVENT")
1094       Иначе
1094         Если (Event == IE_Axis)
1094           Вызывает UE_LOGF(LogInteractiveToolsContext, Warning, "AXIS EVENT")
1095         Иначе
1095           Если (Event == IE_DoubleClick)
1095             Вызывает UE_LOGF(LogInteractiveToolsContext, Warning, "DOUBLECLICK EVENT")
1099 Вызывает UpdateStateWithoutRoutingInputKey(ViewportClient, Viewport, Key, Event)
1101 Если (Event == IE_Pressed || Event == IE_Released || Event == IE_DoubleClick)
1103   Если (Key.IsMouseButton())
1105     Вызывает UpdateMousePosition(ViewportClient, Viewport, Viewport->GetMouseX(), Viewport->GetMouseY())
1107     Объявляет — bool bIsLeftMouse = (Key == EKeys::LeftMouseButton);
1108     Объявляет — bool bIsMiddleMouse = (Key == EKeys::MiddleMouseButton);
1109     Объявляет — bool bIsRightMouse = (Key == EKeys::RightMouseButton);
1110     Если (bIsLeftMouse || bIsMiddleMouse || bIsRightMouse)
1117       Если (BypassAltModifier())
1119         Если (ViewportClient && ViewportClient->IsAltPressed() && InputRouter->HasActiveMouseCapture() == false)
1121           Возвращает false
1125       Объявляет — FInputDeviceState InputState = CurrentMouseState;
1126       Записывает в InputState.InputDevice значение EInputDevices::Mouse
1128       Объявляет — FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
1129       Вызывает InputState.SetModifierKeyStates( ModifierKeys.IsShiftDown(), ModifierKeys.IsAltDown(), ModifierKeys.IsControlDown(), ModifierKeys.IsCommandDown())
1136       Объявляет — const bool bIsPressed = (Event == IE_Pressed || Event == IE_DoubleClick);
1137       Объявляет — const bool bIsReleased = (Event == IE_Released);
1138       Объявляет — const bool bIsDoubleClick = (Event == IE_DoubleClick);
1139       Если (bIsLeftMouse)
1141         Вызывает InputState.Mouse.Left.SetStates(bIsPressed, bIsPressed, bIsReleased, bIsDoubleClick)
1143       Иначе
1143         Если (bIsMiddleMouse)
1145           Вызывает InputState.Mouse.Middle.SetStates(bIsPressed, bIsPressed, bIsReleased, bIsDoubleClick)
1147         Иначе
1149           Вызывает InputState.Mouse.Right.SetStates(bIsPressed, bIsPressed, bIsReleased, bIsDoubleClick)
1151       Если (InputRouter->PostInputEvent(InputState))
1153         Возвращает true
1156     Иначе
1156       Если (Key == EKeys::MouseScrollUp || Key == EKeys::MouseScrollDown)
1164         Объявляет — FInputDeviceState InputState = CurrentMouseState;
1165         Записывает в InputState.InputDevice значение EInputDevices::Mouse
1167         Объявляет — FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
1168         Вызывает InputState.SetModifierKeyStates( ModifierKeys.IsShiftDown(), ModifierKeys.IsAltDown(), ModifierKeys.IsControlDown(), ModifierKeys.IsCommandDown())
1172         Записывает в InputState.Mouse.WheelDelta значение (Event != IE_Pressed) ? 0.f : (Key == EKeys::MouseScrollUp) ? 1.f : -1.f
1176         Возвращает InputRouter->PostInputEvent(InputState)
1179   Иначе
1179     Если (Key.IsGamepadKey())
1183     Иначе
1183       Если (Key.IsTouch())
1187       Иначе
1187         Если (Key.IsAnalog())
1191         Иначе
1193           Объявляет — FInputDeviceState InputState;
1194           Записывает в InputState.InputDevice значение EInputDevices::Keyboard
1196           Объявляет — FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
1197           Вызывает InputState.SetModifierKeyStates( ModifierKeys.IsShiftDown(), ModifierKeys.IsAltDown(), ModifierKeys.IsControlDown(), ModifierKeys.IsCommandDown())
1201           Записывает в InputState.Keyboard.ActiveKey.Button значение Key
1202           Объявляет — bool bPressed = (Event == IE_Pressed);
1203           Вызывает InputState.Keyboard.ActiveKey.SetStates(bPressed, bPressed, !bPressed)
1204           Вызывает InputState.OnGetButtonStateFallback.BindUObject(this, &UModeManagerInteractiveToolsContext::OnGetButtonStateFallback)
1205           Возвращает InputRouter->PostInputEvent(InputState)
1209 Возвращает false
```

<a id="sym-1134897"></a>

## UModeManagerInteractiveToolsContext::MouseEnter

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1212 · function

```
bool UModeManagerInteractiveToolsContext::MouseEnter(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

AST · строки 1212–1224

```
1214 Ветка препроцессора — #ifdef ENABLE_DEBUG_PRINTING
1215   Вызывает UE_LOG(LogInteractiveToolsContext, Warning, TEXT("MOUSE ENTER"))
1218 Если (!bIsTrackingMouse)
1220   Вызывает UpdateMousePosition(ViewportClient, Viewport, x, y)
1223 Возвращает false
```

<a id="sym-1134898"></a>

## UModeManagerInteractiveToolsContext::MouseMove

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1227 · function

```
bool UModeManagerInteractiveToolsContext::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

AST · строки 1227–1257

```
1229 Ветка препроцессора — #ifdef ENABLE_DEBUG_PRINTING
1230   Вызывает UE_LOGF(LogInteractiveToolsContext, Warning, "HOVER %p", ViewportClient)
1233 Вызывает UpdateMousePosition(ViewportClient, Viewport, x, y)
1235 Объявляет — FInputDeviceState InputState = CurrentMouseState;
1236 Записывает в InputState.InputDevice значение EInputDevices::Mouse
1238 Объявляет — FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
1239 Вызывает InputState.SetModifierKeyStates( ModifierKeys.IsShiftDown(), ModifierKeys.IsAltDown(), ModifierKeys.IsControlDown(), ModifierKeys.IsCommandDown())
1243 Если (InputRouter->HasActiveMouseCapture())
1249   Вызывает InputRouter->PostInputEvent(InputState)
1251 Иначе
1253   Вызывает InputRouter->PostHoverInputEvent(InputState)
1256 Возвращает false
```

<a id="sym-1134899"></a>

## UModeManagerInteractiveToolsContext::LostFocus

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1259 · function

```
bool UModeManagerInteractiveToolsContext::LostFocus(FEditorViewportClient * InViewportClient,FViewport * Viewport) const
```

AST · строки 1259–1264

```
1261 Вызывает InputRouter->ForceTerminateAll()
1263 Возвращает false
```

<a id="sym-1134900"></a>

## UModeManagerInteractiveToolsContext::MouseLeave

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1266 · function

```
bool UModeManagerInteractiveToolsContext::MouseLeave(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

AST · строки 1266–1273

```
1268 Ветка препроцессора — #ifdef ENABLE_DEBUG_PRINTING
1269   Вызывает UE_LOGF(LogInteractiveToolsContext, Warning, "MOUSE LEAVE")
1272 Возвращает false
```

<a id="sym-1134901"></a>

## UModeManagerInteractiveToolsContext::StartTracking

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1277 · function

```
bool UModeManagerInteractiveToolsContext::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 1277–1281

```
1279 Записывает в bIsTrackingMouse значение InputRouter->HasActiveMouseCapture()
1280 Возвращает bIsTrackingMouse
```

<a id="sym-1134902"></a>

## UModeManagerInteractiveToolsContext::CapturedMouseMove

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1283 · function

```
bool UModeManagerInteractiveToolsContext::CapturedMouseMove(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 InMouseX,int32 InMouseY)
```

AST · строки 1283–1323

```
1285 Объявляет — const bool bClampMouseToBoundsWhenCaptured = UE::Editor::Private::CVarUnboundedCursorDrag.GetValueOnGameThread() == 0;
1286 Объявляет — const bool bHasActiveMouseCapture = InputRouter->HasActiveMouseCapture();
1288 Объявляет — FVector2D OldPosition = CurrentMouseState.Mouse.Position2D;
1289 Записывает в CurrentMouseState.Mouse.Position2D значение FVector2D(InMouseX, InMouseY)
1290 Записывает в CurrentMouseState.Mouse.WorldRay значение GetRayFromMousePos(InViewportClient, InViewport, InMouseX, InMouseY, bHasActiveMouseCapture && bClampMouseToBoundsWhenCaptured)
1294 Объявляет — FIntPoint UnboundedMousePos;
1295 Вызывает InViewport->GetUnboundedMousePos(UnboundedMousePos)
1296 Объявляет — const FVector2D UnboundedPosition = UnboundedMousePos;
1298 Записывает в CurrentMouseState.Mouse.UnboundedMouseDelta2D значение UnboundedPosition - CurrentMouseState.Mouse.UnboundedPosition2D
1299 Записывает в CurrentMouseState.Mouse.UnboundedPosition2D значение UnboundedPosition
1300 Записывает в CurrentMouseState.Mouse.UnboundedWorldRay значение GetRayFromMousePos(InViewportClient, InViewport, UnboundedPosition.X, UnboundedPosition.Y, false)
1303 Если (bHasActiveMouseCapture)
1305   Ветка препроцессора — #ifdef ENABLE_DEBUG_PRINTING
1306     Вызывает UE_LOGF(LogInteractiveToolsContext, Warning, "CAPTURED MOUSE MOVE")
1309   Объявляет — FInputDeviceState InputState = CurrentMouseState;
1310   Записывает в InputState.InputDevice значение EInputDevices::Mouse
1312   Объявляет — FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
1313   Вызывает InputState.SetModifierKeyStates( ModifierKeys.IsShiftDown(), ModifierKeys.IsAltDown(), ModifierKeys.IsControlDown(), ModifierKeys.IsCommandDown())
1317   Записывает в InputState.Mouse.Delta2D значение CurrentMouseState.Mouse.Position2D - OldPosition
1318   Вызывает InputRouter->PostInputEvent(InputState)
1319   Возвращает true
1322 Возвращает false
```

<a id="sym-1134903"></a>

## UModeManagerInteractiveToolsContext::EndTracking

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1325 · function

```
bool UModeManagerInteractiveToolsContext::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 1325–1341

```
1327 Если (bIsTrackingMouse)
1330   Объявляет — constexpr bool bForceChildViewportRedraw = true;
1331   Объявляет — constexpr bool bInvalidateHitProxies = true;
1332   Если (InViewportClient)
1334     Вызывает InViewportClient->Invalidate(bForceChildViewportRedraw, bInvalidateHitProxies)
1336   Записывает в bIsTrackingMouse значение false
1337   Возвращает true
1340 Возвращает false
```

<a id="sym-1134904"></a>

## UModeManagerInteractiveToolsContext::UpdateMousePosition

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1343 · function

```
void UModeManagerInteractiveToolsContext::UpdateMousePosition(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 X,int32 Y)
```

AST · строки 1343–1357

```
1345 Объявляет — FVector2D NewPosition(X, Y);
1346 Записывает в CurrentMouseState.Mouse.Position2D значение NewPosition
1347 Записывает в CurrentMouseState.Mouse.WorldRay значение GetRayFromMousePos(InViewportClient, InViewport, X, Y)
1349 Если (InViewport)
1351   Объявляет — FIntPoint UnboundedMousePos;
1352   Вызывает InViewport->GetUnboundedMousePos(UnboundedMousePos)
1354   Записывает в CurrentMouseState.Mouse.UnboundedPosition2D значение UnboundedMousePos
1355   Записывает в CurrentMouseState.Mouse.UnboundedWorldRay значение GetRayFromMousePos(InViewportClient, InViewport, UnboundedMousePos.X, UnboundedMousePos.Y, false)
```

<a id="sym-1134905"></a>

## UModeManagerInteractiveToolsContext::OnApplicationFocusChanged

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1359 · function

```
void UModeManagerInteractiveToolsContext::OnApplicationFocusChanged(bool bInIsFocused)
```

AST · строки 1359–1368

```
1361 Если (!bInIsFocused)
1364   Объявляет — FInputDeviceState ResetState = FInputDeviceState();
1365   Записывает в ResetState.OnGetButtonStateFallback значение CurrentMouseState.OnGetButtonStateFallback
1366   Записывает в CurrentMouseState значение ResetState
```

<a id="sym-1134906"></a>

## UModeManagerInteractiveToolsContext::GetCursor

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1370 · function

```
bool UModeManagerInteractiveToolsContext::GetCursor(EMouseCursor::Type & OutCursor) const
```

AST · строки 1370–1387

```
1372 Объявляет — UToolsContextCursorAPI* ToolsContextCursorAPI = ToolManager->GetContextObjectStore()->FindContext<UToolsContextCursorAPI>();
1374 Если (ToolsContextCursorAPI && ToolsContextCursorAPI->IsCursorOverridden())
1376   Записывает в OutCursor значение ToolsContextCursorAPI->GetCurrentCursorOverride()
1377   Возвращает true
1380 Если (bIsTrackingMouse && UE::Editor::Private::CVarCursorOverrideFallback.GetValueOnAnyThread() == 1)
1382   Записывает в OutCursor значение EMouseCursor::SlashedCircle
1383   Возвращает true
1386 Возвращает false
```

<a id="sym-1134907"></a>

## UModeManagerInteractiveToolsContext::GetCursorWidget

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1389 · function

```
TSharedPtr<SWidget> UModeManagerInteractiveToolsContext::GetCursorWidget() const
```

AST · строки 1389–1400

```
1391 Объявляет — const UToolsContextCursorAPI* ToolsContextCursorAPI = ToolManager->GetContextObjectStore()->FindContext<UToolsContextCursorAPI>();
1392 Если (ToolsContextCursorAPI && ToolsContextCursorAPI->IsCursorOverridden() && ToolsContextCursorAPI->GetCurrentCursorOverride() == EMouseCursor::Custom)
1396   Возвращает ToolsContextCursorAPI->GetCurrentCursorOverrideWidget()
1399 Возвращает nullptr
```

<a id="sym-1134908"></a>

## UModeManagerInteractiveToolsContext::GetCursorVisibilityOverride

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1402 · function

```
bool UModeManagerInteractiveToolsContext::GetCursorVisibilityOverride(bool & bOutHardwareCursorVisible,bool & bOutSoftwareCursorVisible) const
```

AST · строки 1402–1442

```
1404 Объявляет — const int32 ITFSoftwareCursor = UE::Editor::Private::CVarEnableITFSoftwareCursor.GetValueOnAnyThread();
1405 Если (ITFSoftwareCursor > 0 && InputRouter->HasActiveMouseCapture())
1407   Если (const UToolsContextCursorAPI* CursorAPI = ToolManager->GetContextObjectStore()->FindContext<UToolsContextCursorAPI>())
1409     Если (CursorAPI->IsCursorOverridden())
1411       Объявляет — const TOptional<bool> SoftwareCursorOverride = CursorAPI->GetUseSoftwareCursorOverride();
1412       Если (SoftwareCursorOverride.IsSet())
1414         Записывает в bOutSoftwareCursorVisible значение SoftwareCursorOverride.GetValue()
1415         Записывает в bOutHardwareCursorVisible значение !bOutSoftwareCursorVisible
1416         Возвращает true
1419       Если (ITFSoftwareCursor == 2 && CursorAPI->GetCurrentCursorOverride() == EMouseCursor::GrabHandClosed)
1430         Записывает в bOutHardwareCursorVisible значение false
1431         Записывает в bOutSoftwareCursorVisible значение true
1432         Возвращает true
1435       Записывает в bOutHardwareCursorVisible значение true
1436       Записывает в bOutSoftwareCursorVisible значение false
1437       Возвращает true
1441 Возвращает false
```

<a id="sym-1134909"></a>

## UModeManagerInteractiveToolsContext::GetLastWorldRay

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1444 · function

```
FRay UModeManagerInteractiveToolsContext::GetLastWorldRay() const
```

AST · строки 1444–1447

```
1446 Возвращает CurrentMouseState.Mouse.WorldRay
```

<a id="sym-1134910"></a>

## UModeManagerInteractiveToolsContext::GetHoveredViewportClient

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1449 · function

```
FEditorViewportClient * UModeManagerInteractiveToolsContext::GetHoveredViewportClient() const
```

AST · строки 1449–1473

```
1451 Объявляет — FEditorViewportClient* HoveredViewportClient = nullptr;
1453 Если (const FEditorModeTools* const ModeManager = GetParentEditorModeManager())
1455   Записывает в HoveredViewportClient значение ModeManager->GetHoveredViewportClient()
1458 Если (!HoveredViewportClient)
1460   Если (ToolManager)
1462     Если (const IToolsContextQueriesAPI* const ContextQueriesAPI = ToolManager->GetContextQueriesAPI())
1464       Если (const FViewport* const Viewport = ContextQueriesAPI->GetHoveredViewport())
1466         Записывает в HoveredViewportClient значение static_cast<FEditorViewportClient*>(Viewport->GetClient())
1472 Возвращает HoveredViewportClient
```

<a id="sym-1134911"></a>

## UModeManagerInteractiveToolsContext::GetFocusedViewportClient

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1475 · function

```
FEditorViewportClient * UModeManagerInteractiveToolsContext::GetFocusedViewportClient() const
```

AST · строки 1475–1499

```
1477 Объявляет — FEditorViewportClient* FocusedViewportClient = nullptr;
1479 Если (const FEditorModeTools* const ModeManager = GetParentEditorModeManager())
1481   Записывает в FocusedViewportClient значение ModeManager->GetFocusedViewportClient()
1484 Если (!FocusedViewportClient)
1486   Если (ToolManager)
1488     Если (const IToolsContextQueriesAPI* const ContextQueriesAPI = ToolManager->GetContextQueriesAPI())
1490       Если (const FViewport* const Viewport = ContextQueriesAPI->GetFocusedViewport())
1492         Записывает в FocusedViewportClient значение static_cast<FEditorViewportClient*>(Viewport->GetClient())
1498 Возвращает FocusedViewportClient
```

<a id="sym-1134912"></a>

## UModeManagerInteractiveToolsContext::Initialize

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1501 · function

```
void UModeManagerInteractiveToolsContext::Initialize(IToolsContextQueriesAPI * QueriesAPIIn,IToolsContextTransactionsAPI * TransactionsAPIIn)
```

AST · строки 1501–1551

```
1503 Вызывает Super::Initialize(QueriesAPIIn, TransactionsAPIIn)
1505 Записывает в BeginPIEDelegateHandle значение FEditorDelegates::BeginPIE.AddLambda([this](bool bSimulating) { TerminateActiveToolsOnPIEStart(); })
1509 Записывает в PreSaveWorldDelegateHandle значение FEditorDelegates::PreSaveWorldWithContext.AddLambda([this](UWorld* World, FObjectPreSaveContext ObjectSaveContext) { TerminateActiveToolsOnSaveWorld(); })
1514 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
1515 Записывает в WorldTearDownDelegateHandle значение LevelEditor.OnMapChanged().AddLambda([this](UWorld* World, EMapChangeType ChangeType) { if (ChangeType == EMapChangeType::TearDownWorld) { TerminateActiveToolsOnWorldTearDown(); } })
1525 Вызывает FWorldDelegates::PreLevelRemovedFromWorld.AddWeakLambda(this, [this](ULevel*, UWorld*) { TerminateActiveToolsOnLevelChange(); })
1529 Вызывает ToolManager->OnToolEnded.AddUObject(this, &UModeManagerInteractiveToolsContext::OnToolEnded)
1530 Вызывает ToolManager->OnToolPostBuild.AddUObject(this, &UModeManagerInteractiveToolsContext::OnToolPostBuild)
1533 Записывает в ViewportClientListChangedHandle значение GEditor->OnViewportClientListChanged().AddLambda([this]() { RestoreEditorState(); })
1538 Вызывает GetParentEditorModeManager()->OnEditorModeIDChanged().AddUObject(this, &UModeManagerInteractiveToolsContext::OnEditorModeChanged)
1541 Вызывает UE::Editor::ViewportInteractions::OnEditorViewportInteractionsActivated().AddWeakLambda(this, [this]() { bViewportInteractionsDirty = true; })
1542 Вызывает UE::Editor::ViewportInteractions::OnEditorViewportInteractionsDeactivated().AddWeakLambda(this, [this]() { bViewportInteractionsDirty = true; })
1543 Вызывает UEditorInteractiveGizmoManager::OnUsesNewTRSGizmosChangedDelegate().AddWeakLambda(this, [this](const bool) { bViewportInteractionsDirty = true; })
1545 Вызывает CurrentMouseState.OnGetButtonStateFallback.BindUObject(this, &UModeManagerInteractiveToolsContext::OnGetButtonStateFallback)
1547 Если (FSlateApplication::IsInitialized())
1549   Вызывает FSlateApplication::Get().OnApplicationActivationStateChanged().AddUObject(this, &UModeManagerInteractiveToolsContext::OnApplicationFocusChanged)
```

<a id="sym-1134913"></a>

## UModeManagerInteractiveToolsContext::Initialize::__anon4a6786d70502

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1506 · function

```
UModeManagerInteractiveToolsContext::Initialize::__anon4a6786d70502(bool bSimulating)
```

Лямбда AST · строки 1506–1508

```
1505 Захват лямбды — [this]
1507 Вызывает TerminateActiveToolsOnPIEStart()
```

<a id="sym-1134914"></a>

## UModeManagerInteractiveToolsContext::Initialize::__anon4a6786d70602

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1510 · function

```
UModeManagerInteractiveToolsContext::Initialize::__anon4a6786d70602(UWorld* World, FObjectPreSaveContext ObjectSaveContext)
```

Лямбда AST · строки 1510–1512

```
1509 Захват лямбды — [this]
1511 Вызывает TerminateActiveToolsOnSaveWorld()
```

<a id="sym-1134915"></a>

## UModeManagerInteractiveToolsContext::Initialize::__anon4a6786d70702

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1516 · function

```
UModeManagerInteractiveToolsContext::Initialize::__anon4a6786d70702(UWorld* World, EMapChangeType ChangeType)
```

Лямбда AST · строки 1516–1521

```
1515 Захват лямбды — [this]
1517 Если (ChangeType == EMapChangeType::TearDownWorld)
1519   Вызывает TerminateActiveToolsOnWorldTearDown()
```

<a id="sym-1134916"></a>

## UModeManagerInteractiveToolsContext::Initialize::__anon4a6786d70802

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1525 · function

```
UModeManagerInteractiveToolsContext::Initialize::__anon4a6786d70802(ULevel*, UWorld*)
```

Лямбда AST · строки 1525–1527

```
1525 Захват лямбды — [this]
1526 Вызывает TerminateActiveToolsOnLevelChange()
```

<a id="sym-1134917"></a>

## UModeManagerInteractiveToolsContext::Initialize::__anon4a6786d70902

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1534 · function

```
UModeManagerInteractiveToolsContext::Initialize::__anon4a6786d70902()
```

Лямбда AST · строки 1534–1536

```
1533 Захват лямбды — [this]
1535 Вызывает RestoreEditorState()
```

<a id="sym-1134918"></a>

## UModeManagerInteractiveToolsContext::Initialize::__anon4a6786d70a02

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1541 · function

```
UModeManagerInteractiveToolsContext::Initialize::__anon4a6786d70a02()
```

Лямбда AST · строки 1541–1541

```
1541 Захват лямбды — [this]
1541 Записывает в bViewportInteractionsDirty значение true
```

<a id="sym-1134919"></a>

## UModeManagerInteractiveToolsContext::Initialize::__anon4a6786d70b02

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1542 · function

```
UModeManagerInteractiveToolsContext::Initialize::__anon4a6786d70b02()
```

Лямбда AST · строки 1542–1542

```
1542 Захват лямбды — [this]
1542 Записывает в bViewportInteractionsDirty значение true
```

<a id="sym-1134920"></a>

## UModeManagerInteractiveToolsContext::Initialize::__anon4a6786d70c02

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1543 · function

```
UModeManagerInteractiveToolsContext::Initialize::__anon4a6786d70c02(const bool)
```

Лямбда AST · строки 1543–1543

```
1543 Захват лямбды — [this]
1543 Записывает в bViewportInteractionsDirty значение true
```

<a id="sym-1134921"></a>

## UModeManagerInteractiveToolsContext::Shutdown

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1553 · function

```
void UModeManagerInteractiveToolsContext::Shutdown()
```

AST · строки 1553–1584

```
1555 Вызывает UnregisterViewportInteractions()
1557 Вызывает GetParentEditorModeManager()->OnEditorModeIDChanged().RemoveAll(this)
1558 Вызывает UEditorInteractiveGizmoManager::OnUsesNewTRSGizmosChangedDelegate().RemoveAll(this)
1559 Вызывает UE::Editor::ViewportInteractions::OnEditorViewportInteractionsActivated().RemoveAll(this)
1560 Вызывает UE::Editor::ViewportInteractions::OnEditorViewportInteractionsDeactivated().RemoveAll(this)
1562 Если (ToolManager)
1564   Вызывает ToolManager->OnToolPostBuild.RemoveAll(this)
1565   Вызывает ToolManager->OnToolEnded.RemoveAll(this)
1568 Если (FLevelEditorModule* LevelEditor = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
1570   Вызывает LevelEditor->OnMapChanged().Remove(WorldTearDownDelegateHandle)
1571   Вызывает FEditorDelegates::BeginPIE.Remove(BeginPIEDelegateHandle)
1572   Вызывает FEditorDelegates::PreSaveWorldWithContext.Remove(PreSaveWorldDelegateHandle)
1573   Вызывает GEditor->OnViewportClientListChanged().Remove(ViewportClientListChangedHandle)
1576 Вызывает FWorldDelegates::PreLevelRemovedFromWorld.RemoveAll(this)
1578 Если (FSlateApplication::IsInitialized())
1580   Вызывает FSlateApplication::Get().OnApplicationActivationStateChanged().RemoveAll(this)
1583 Вызывает Super::Shutdown()
```

<a id="sym-1134922"></a>

## UModeManagerInteractiveToolsContext::OnGetButtonStateFallback

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1586 · function

```
FDeviceButtonState UModeManagerInteractiveToolsContext::OnGetButtonStateFallback(const FKey & Key) const
```

AST · строки 1586–1598

```
1588 Если (FEditorViewportClient* Client = GetFocusedViewportClient())
1590   Если (Client->Viewport->KeyState(Key))
1592     Объявляет — FDeviceButtonState State(Key);
1593     Записывает в State.bDown значение true
1594     Возвращает State
1597 Возвращает FDeviceButtonState()
```

<a id="sym-1134923"></a>

## UModeManagerInteractiveToolsContext::CreateNewChildEdModeToolsContext

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1600 · function

```
UEdModeInteractiveToolsContext * UModeManagerInteractiveToolsContext::CreateNewChildEdModeToolsContext()
```

AST · строки 1600–1607

```
1602 Объявляет — UEdModeInteractiveToolsContext* NewModeToolsContext = NewObject<UEdModeInteractiveToolsContext>(GetTransientPackage(), UEdModeInteractiveToolsContext::StaticClass(), NAME_None, RF_Transient);
1604 Вызывает NewModeToolsContext->InitializeContextFromModeManagerContext(this)
1606 Возвращает NewModeToolsContext
```

<a id="sym-1134924"></a>

## UModeManagerInteractiveToolsContext::OnChildEdModeActivated

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1609 · function

```
bool UModeManagerInteractiveToolsContext::OnChildEdModeActivated(UEdModeInteractiveToolsContext * ChildToolsContext)
```

AST · строки 1609–1619

```
1611 Если (!ensureMsgf(EdModeToolsContexts.Find(ChildToolsContext), TEXT("Child ToolsContext was already found!")))
1613   Возвращает false
1616 Вызывает EdModeToolsContexts.Add(ChildToolsContext)
1617 Вызывает ChildToolsContext->Activate()
1618 Возвращает true
```

<a id="sym-1134925"></a>

## UModeManagerInteractiveToolsContext::OnChildEdModeDeactivated

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1622 · function

```
bool UModeManagerInteractiveToolsContext::OnChildEdModeDeactivated(UEdModeInteractiveToolsContext * ChildToolsContext)
```

AST · строки 1622–1636

```
1624 Цикл — for (int32 k = 0; k < EdModeToolsContexts.Num(); ++k)
1626   Если (EdModeToolsContexts[k] == ChildToolsContext)
1628     Вызывает ChildToolsContext->DeactivateAllActiveTools(EToolShutdownType::Cancel)
1629     Вызывает ChildToolsContext->Deactivate()
1630     Вызывает EdModeToolsContexts.RemoveAt(k)
1631     Возвращает true
1634 Вызывает ensureMsgf(false, TEXT("Child ToolsContext was not found! It may have already been removed"))
1635 Возвращает false
```

<a id="sym-1134926"></a>

## UModeManagerInteractiveToolsContext::SetBypassAltModifier

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1638 · function

```
void UModeManagerInteractiveToolsContext::SetBypassAltModifier(bool bInBypassAltModifier)
```

Выполняет присваивание bBypassAltModifier из bInBypassAltModifier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1638–1641

```
1640 Записывает в bBypassAltModifier значение bInBypassAltModifier
```

<a id="sym-1134927"></a>

## UModeManagerInteractiveToolsContext::SetViewportInteractionsEnabled

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1643 · function

```
void UModeManagerInteractiveToolsContext::SetViewportInteractionsEnabled(bool bInEnabled)
```

AST · строки 1643–1654

```
1645 Если (bUsesViewportInteractions != bInEnabled)
1647   Записывает в bViewportInteractionsDirty значение true
1648   Записывает в bUsesViewportInteractions значение bInEnabled
1649   Если (!bInEnabled)
1651     Вызывает UnregisterViewportInteractions()
```

<a id="sym-1134928"></a>

## UModeManagerInteractiveToolsContext::UsesViewportInteractions

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1656 · function

```
bool UModeManagerInteractiveToolsContext::UsesViewportInteractions() const
```

AST · строки 1656–1659

```
1658 Возвращает bUsesViewportInteractions && bModesSupportViewportInteractions && UE::Editor::ViewportInteractions::UseEditorViewportInteractions()
```

<a id="sym-1134929"></a>

## UModeManagerInteractiveToolsContext::GetViewportInteractionsBehaviorSource

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1661 · function

```
UViewportInteractionsBehaviorSource * UModeManagerInteractiveToolsContext::GetViewportInteractionsBehaviorSource()
```

AST · строки 1661–1669

```
1663 Если (!ViewportInteractionsBehaviorSource && UsesViewportInteractions())
1665   Вызывает RegisterViewportInteractions()
1668 Возвращает ViewportInteractionsBehaviorSource.Get()
```

<a id="sym-1134930"></a>

## UModeManagerInteractiveToolsContext::RegisterViewportInteractions

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1671 · function

```
void UModeManagerInteractiveToolsContext::RegisterViewportInteractions()
```

AST с фрагментами · строки 1671–1701

```
1673 Если (!UsesViewportInteractions())
1675   Завершает вызов без значения
1678 Если (ViewportInteractionsBehaviorSource)
1680   Вызывает ViewportInteractionsBehaviorSource->Reset()
1682 Иначе
1684   Вызывает SetBypassAltModifier(false)
1686   Записывает в ViewportInteractionsBehaviorSource значение NewObject<UViewportInteractionsBehaviorSource>()
1687   Вызывает ViewportInteractionsBehaviorSource->Initialize(this)
1690 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnRegisterViewportInteractions().Broadcast();
1692 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<FName> UnsupportedInteractions;
1695 Вызывает OnGetUnsupportedInteractions().Broadcast(UnsupportedInteractions)
1696 Вызывает ViewportInteractionsBehaviorSource->SetUnsupportedViewportInteractions(UnsupportedInteractions)
1697 Вызывает OnBuildViewportInteractions().Broadcast(ViewportInteractionsBehaviorSource)
1698 Вызывает PostBuildViewportInteractions().Broadcast(ViewportInteractionsBehaviorSource)
1700 Вызывает ViewportInteractionsBehaviorSource->RegisterBehaviorSources()
```

<a id="sym-1134931"></a>

## UModeManagerInteractiveToolsContext::UnregisterViewportInteractions

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1703 · function

```
void UModeManagerInteractiveToolsContext::UnregisterViewportInteractions()
```

AST · строки 1703–1714

```
1705 Если (ViewportInteractionsBehaviorSource)
1708   Вызывает SetBypassAltModifier(true)
1709   Вызывает ViewportInteractionsBehaviorSource->DeregisterBehaviorSources()
1710   Записывает в ViewportInteractionsBehaviorSource значение nullptr
1712   Вызывает UToolMenus::UnregisterOwner(this)
```

<a id="sym-1134932"></a>

## UModeManagerInteractiveToolsContext::OnEditorModeChanged

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1716 · function

```
void UModeManagerInteractiveToolsContext::OnEditorModeChanged(const FEditorModeID & InModeID,bool bInIsEnteringMode)
```

Выполняет присваивание bViewportInteractionsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1716–1719

```
1718 Записывает в bViewportInteractionsDirty значение true
```

<a id="sym-1134933"></a>

## UEdModeInteractiveToolsContext::InitializeContextFromModeManagerContext

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1721 · function

```
void UEdModeInteractiveToolsContext::InitializeContextFromModeManagerContext(UModeManagerInteractiveToolsContext * ModeManagerToolsContext)
```

AST · строки 1721–1738

```
1723 Вызывает check(ModeManagerToolsContext != nullptr)
1724 Вызывает check(ModeManagerToolsContext->InputRouter != nullptr)
1725 Объявляет — FEditorModeTools* ModeManager = ModeManagerToolsContext->GetParentEditorModeManager();
1726 Вызывает check(ModeManager != nullptr)
1728 Записывает в ParentModeManagerToolsContext значение ModeManagerToolsContext
1731 Вызывает SetCreateContextStoreFunc([this, ModeManagerToolsContext](const FContextInitInfo& ContextInfo) { UContextObjectStore* NewContextStore = NewObject<UContextObjectStore>(ModeManagerToolsContext->ContextObjectStore); return NewContextStore; })
1737 Вызывает InitializeContextWithEditorModeManager(ModeManager, ModeManagerToolsContext->InputRouter)
```

<a id="sym-1134934"></a>

## UEdModeInteractiveToolsContext::InitializeContextFromModeManagerContext::__anon4a6786d70d02

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1732 · function

```
UEdModeInteractiveToolsContext::InitializeContextFromModeManagerContext::__anon4a6786d70d02(const FContextInitInfo& ContextInfo)
```

Лямбда AST · строки 1732–1735

```
1731 Захват лямбды — [this, ModeManagerToolsContext]
1733 Объявляет — UContextObjectStore* NewContextStore = NewObject<UContextObjectStore>(ModeManagerToolsContext->ContextObjectStore);
1734 Возвращает NewContextStore
```

<a id="sym-1134935"></a>

## UEdModeInteractiveToolsContext::GetLastWorldRay

Source/Editor/UnrealEd/Private/Tools/EdModeInteractiveToolsContext.cpp, строка 1741 · function

```
FRay UEdModeInteractiveToolsContext::GetLastWorldRay() const
```

Возвращает результат ParentModeManagerToolsContext->GetLastWorldRay без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1741–1744

```
1743 Возвращает ParentModeManagerToolsContext->GetLastWorldRay()
```

<a id="sym-1134936"></a>

## DisplayCriticalWarningMessage

Source/Editor/UnrealEd/Private/Tools/EditorComponentSourceFactory.cpp, строка 15 · function

```
void DisplayCriticalWarningMessage(const FString & Message)
```

AST · строки 15–22

```
17 Объявляет — FNotificationInfo Info(FText::FromString(Message));
18 Записывает в Info.ExpireDuration значение 5.0f
19 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
21 Вызывает UE_LOGF(LogTemp, Warning, "%ls", *Message)
```

<a id="sym-1134937"></a>

## FStaticMeshComponentTarget::FStaticMeshComponentTarget

Source/Editor/UnrealEd/Private/Tools/EditorComponentSourceFactory.cpp, строка 25 · function

```
FStaticMeshComponentTarget::FStaticMeshComponentTarget(UPrimitiveComponent * Component,EMeshLODIdentifier EditingLODIn)
```

AST · строки 25–60

```
26 Инициализирует — : FPrimitiveComponentTarget(Cast<UStaticMeshComponent>(Component))
28 Записывает в EditingLOD значение EMeshLODIdentifier::LOD0
30 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component);
31 Если (ensure(StaticMeshComponent != nullptr))
33   Объявляет — UStaticMesh* StaticMeshAsset = StaticMeshComponent->GetStaticMesh();
34   Если (ensure(StaticMeshAsset != nullptr))
36     Если (EditingLODIn == EMeshLODIdentifier::MaxQuality)
38       Записывает в EditingLOD значение StaticMeshAsset->IsHiResMeshDescriptionValid() ? EMeshLODIdentifier::HiResSource : EMeshLODIdentifier::LOD0
40     Иначе
40       Если (EditingLODIn == EMeshLODIdentifier::HiResSource)
42         Записывает в EditingLOD значение StaticMeshAsset->IsHiResMeshDescriptionValid() ? EMeshLODIdentifier::HiResSource : EMeshLODIdentifier::LOD0
43         Если (EditingLOD != EMeshLODIdentifier::HiResSource)
45           Вызывает DisplayCriticalWarningMessage(FString(TEXT("HiRes Source selected but not available - Falling Back to LOD0")))
48       Иначе
50         Объявляет — int32 WantLOD = (int)EditingLODIn;
51         Объявляет — int32 MaxExistingLOD = StaticMeshAsset->GetNumSourceModels() - 1;
52         Если (WantLOD > MaxExistingLOD)
54           Вызывает DisplayCriticalWarningMessage(FString::Printf(TEXT("LOD%d Requested but not available - Falling Back to LOD%d"), WantLOD, MaxExistingLOD))
55           Записывает в EditingLOD значение (EMeshLODIdentifier)MaxExistingLOD
```

<a id="sym-1134938"></a>

## FStaticMeshComponentTarget::IsValid

Source/Editor/UnrealEd/Private/Tools/EditorComponentSourceFactory.cpp, строка 65 · function

```
bool FStaticMeshComponentTarget::IsValid() const
```

AST · строки 65–95

```
67 Если (!FPrimitiveComponentTarget::IsValid())
69   Возвращает false
71 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component);
72 Если (StaticMeshComponent == nullptr)
74   Возвращает false
76 Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
77 Если (StaticMesh == nullptr)
79   Возвращает false
82 Если (EditingLOD == EMeshLODIdentifier::HiResSource)
84   Если (StaticMesh->IsHiResMeshDescriptionValid() == false)
86     Возвращает false
89 Иначе
89   Если ( (int32)EditingLOD >= StaticMesh->GetNumSourceModels() )
91     Возвращает false
94 Возвращает true
```

<a id="sym-1134939"></a>

## FStaticMeshComponentTarget::GetMesh

Source/Editor/UnrealEd/Private/Tools/EditorComponentSourceFactory.cpp, строка 97 · function

```
FMeshDescription * FStaticMeshComponentTarget::GetMesh()
```

AST · строки 97–106

```
99 Если (ensure(IsValid()))
101   Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMeshComponent>(Component)->GetStaticMesh();
102   Возвращает (EditingLOD == EMeshLODIdentifier::HiResSource) ? StaticMesh->GetHiResMeshDescription() : StaticMesh->GetMeshDescription((int32)EditingLOD)
105 Возвращает nullptr
```

<a id="sym-1134940"></a>

## FStaticMeshComponentTarget::GetMaterialSet

Source/Editor/UnrealEd/Private/Tools/EditorComponentSourceFactory.cpp, строка 109 · function

```
void FStaticMeshComponentTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bAssetMaterials) const
```

AST · строки 109–127

```
111 Если (ensure(IsValid()) == false)
111   Завершает вызов без значения
113 Если (bAssetMaterials)
115   Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMeshComponent>(Component)->GetStaticMesh();
116   Объявляет — int32 NumMaterials = Component->GetNumMaterials();
117   Вызывает MaterialSetOut.Materials.SetNum(NumMaterials)
118   Цикл — for (int32 k = 0; k < NumMaterials; ++k)
120     Записывает в MaterialSetOut.Materials[k] значение StaticMesh->GetMaterial(k)
123 Иначе
125   Вызывает FPrimitiveComponentTarget::GetMaterialSet(MaterialSetOut, false)
```

<a id="sym-1134941"></a>

## FStaticMeshComponentTarget::CommitMaterialSetUpdate

Source/Editor/UnrealEd/Private/Tools/EditorComponentSourceFactory.cpp, строка 130 · function

```
void FStaticMeshComponentTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

AST · строки 130–190

```
132 Если (ensure(IsValid()) == false)
132   Завершает вызов без значения
134 Если (bApplyToAsset)
136   Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMeshComponent>(Component)->GetStaticMesh();
138   Если (StaticMesh->GetPathName().StartsWith(TEXT("/Engine/")))
140     Вызывает UE_LOGF(LogTemp, Warning, "CANNOT MODIFY BUILT-IN ENGINE ASSET %ls", *StaticMesh->GetPathName())
141     Завершает вызов без значения
145   Вызывает FlushRenderingCommands()
148   Объявляет — TUniquePtr<FComponentReregisterContext> ComponentReregisterContext = MakeUnique<FComponentReregisterContext>(Component);
151   Вызывает StaticMesh->SetFlags(RF_Transactional)
153   Вызывает StaticMesh->Modify()
155   Объявляет — int NewNumMaterials = MaterialSet.Materials.Num();
156   Если (NewNumMaterials != StaticMesh->GetStaticMaterials().Num())
158     Вызывает StaticMesh->GetStaticMaterials().SetNum(NewNumMaterials)
160   Цикл — for (int k = 0; k < NewNumMaterials; ++k)
162     Если (StaticMesh->GetMaterial(k) != MaterialSet.Materials[k])
164       Вызывает StaticMesh->SetMaterial(k, MaterialSet.Materials[k])
168   Вызывает StaticMesh->PostEditChange()
170 Иначе
172   Объявляет — int32 NumMaterialsNeeded = Component->GetNumMaterials();
173   Объявляет — int32 NumMaterialsGiven = MaterialSet.Materials.Num();
179   Вызывает ensure(NumMaterialsNeeded == NumMaterialsGiven)
181   Вызывает check(NumMaterialsGiven > 0)
183   Цикл — for (int32 i = 0; i < NumMaterialsNeeded; ++i)
185     Объявляет — int32 MaterialToUseIndex = FMath::Min(i, NumMaterialsGiven - 1);
186     Вызывает Component->SetMaterial(i, MaterialSet.Materials[MaterialToUseIndex])
```

<a id="sym-1134942"></a>

## FStaticMeshComponentTarget::HasSameSourceData

Source/Editor/UnrealEd/Private/Tools/EditorComponentSourceFactory.cpp, строка 193 · function

```
bool FStaticMeshComponentTarget::HasSameSourceData(const FPrimitiveComponentTarget & OtherTarget) const
```

AST · строки 193–205

```
195 Если (ensure(IsValid()))
197   Объявляет — const UStaticMesh* StaticMesh = Cast<UStaticMeshComponent>(Component)->GetStaticMesh();
198   Объявляет — const UStaticMesh* OtherStaticMesh = Cast<UStaticMeshComponent>(OtherTarget.Component)->GetStaticMesh();
199   Возвращает StaticMesh && StaticMesh == OtherStaticMesh
201 Иначе
203   Возвращает false
```

<a id="sym-1134943"></a>

## FStaticMeshComponentTarget::CommitMesh

Source/Editor/UnrealEd/Private/Tools/EditorComponentSourceFactory.cpp, строка 207 · function

```
void FStaticMeshComponentTarget::CommitMesh(const FCommitter & Committer)
```

AST · строки 207–260

```
209 Если (ensure(IsValid()) == false)
209   Завершает вызов без значения
213 Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMeshComponent>(Component)->GetStaticMesh();
215 Если (StaticMesh->GetPathName().StartsWith(TEXT("/Engine/")))
217   Вызывает DisplayCriticalWarningMessage(FString::Printf(TEXT("CANNOT MODIFY BUILT-IN ENGINE ASSET %s"), *StaticMesh->GetPathName()))
218   Завершает вызов без значения
222 Вызывает FlushRenderingCommands()
225 Объявляет — TUniquePtr<FComponentReregisterContext> ComponentReregisterContext = MakeUnique<FComponentReregisterContext>(Component);
228 Вызывает StaticMesh->SetFlags(RF_Transactional)
230 Вызывает verify(StaticMesh->Modify())
231 Если (EditingLOD == EMeshLODIdentifier::HiResSource)
233   Вызывает verify(StaticMesh->ModifyHiResMeshDescription())
235 Иначе
237   Вызывает verify(StaticMesh->ModifyMeshDescription((int32)EditingLOD))
240 Объявляет — FCommitParams CommitParams;
241 Записывает в CommitParams.MeshDescription значение GetMesh()
243 Вызывает Committer(CommitParams)
245 Если (EditingLOD == EMeshLODIdentifier::HiResSource)
247   Вызывает StaticMesh->CommitHiResMeshDescription()
249 Иначе
251   Вызывает StaticMesh->CommitMeshDescription( (int32)EditingLOD )
254 Вызывает StaticMesh->PostEditChange()
257 Вызывает Component->RecreatePhysicsState()
```

<a id="sym-1134944"></a>

## FStaticMeshComponentTargetFactory::CanBuild

Source/Editor/UnrealEd/Private/Tools/EditorComponentSourceFactory.cpp, строка 262 · function

```
bool FStaticMeshComponentTargetFactory::CanBuild(UActorComponent * Component)
```

AST · строки 262–274

```
264 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component);
265 Если (StaticMeshComponent)
267   Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
268   Если (StaticMesh)
270     Возвращает (StaticMesh->GetNumSourceModels() > 0)
273 Возвращает false
```

<a id="sym-1134945"></a>

## FStaticMeshComponentTargetFactory::Build

Source/Editor/UnrealEd/Private/Tools/EditorComponentSourceFactory.cpp, строка 276 · function

```
TUniquePtr<FPrimitiveComponentTarget> FStaticMeshComponentTargetFactory::Build(UPrimitiveComponent * Component)
```

AST · строки 276–286

```
278 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component);
279 Если (StaticMeshComponent != nullptr && StaticMeshComponent->GetStaticMesh() != nullptr && StaticMeshComponent->GetStaticMesh()->GetNumSourceModels() > 0)
283   Возвращает MakeUnique<FStaticMeshComponentTarget>(Component, CurrentEditingLOD)
285 Возвращает {}
```

<a id="sym-1134946"></a>

## ULegacyEdModeWrapper::ULegacyEdModeWrapper

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 17 · function

```
ULegacyEdModeWrapper::ULegacyEdModeWrapper()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1134947"></a>

## ULegacyEdModeWrapper::CreateLegacyMode

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 21 · function

```
bool ULegacyEdModeWrapper::CreateLegacyMode(FEditorModeID ModeID,FEditorModeTools & ModeManager)
```

AST · строки 21–27

```
23 Записывает в LegacyEditorMode значение FEditorModeRegistry::Get().CreateMode(ModeID, ModeManager)
24 Записывает в Owner значение &ModeManager
26 Возвращает LegacyEditorMode.IsValid()
```

<a id="sym-1134948"></a>

## ULegacyEdModeWrapper::Initialize

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 29 · function

```
void ULegacyEdModeWrapper::Initialize()
```

AST · строки 29–32

```
31 Записывает в Info значение LegacyEditorMode->GetModeInfo()
```

<a id="sym-1134949"></a>

## ULegacyEdModeWrapper::IsSelectionAllowed

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 34 · function

```
bool ULegacyEdModeWrapper::IsSelectionAllowed(AActor * InActor,bool bInSelected) const
```

Возвращает результат LegacyEditorMode->IsSelectionAllowed с аргументами InActor, bInSelected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает LegacyEditorMode->IsSelectionAllowed(InActor, bInSelected)
```

<a id="sym-1134950"></a>

## ULegacyEdModeWrapper::Select

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 39 · function

```
bool ULegacyEdModeWrapper::Select(AActor * InActor,bool bInSelected)
```

Возвращает результат LegacyEditorMode->Select с аргументами InActor, bInSelected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает LegacyEditorMode->Select(InActor, bInSelected)
```

<a id="sym-1134951"></a>

## ULegacyEdModeWrapper::ProcessEditDuplicate

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 44 · function

```
bool ULegacyEdModeWrapper::ProcessEditDuplicate()
```

Возвращает результат LegacyEditorMode->ProcessEditDuplicate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает LegacyEditorMode->ProcessEditDuplicate()
```

<a id="sym-1134952"></a>

## ULegacyEdModeWrapper::ProcessEditDelete

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 49 · function

```
bool ULegacyEdModeWrapper::ProcessEditDelete()
```

Возвращает результат LegacyEditorMode->ProcessEditDelete без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает LegacyEditorMode->ProcessEditDelete()
```

<a id="sym-1134953"></a>

## ULegacyEdModeWrapper::ProcessEditCut

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 54 · function

```
bool ULegacyEdModeWrapper::ProcessEditCut()
```

Возвращает результат LegacyEditorMode->ProcessEditCut без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает LegacyEditorMode->ProcessEditCut()
```

<a id="sym-1134954"></a>

## ULegacyEdModeWrapper::ProcessEditCopy

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 59 · function

```
bool ULegacyEdModeWrapper::ProcessEditCopy()
```

Возвращает результат LegacyEditorMode->ProcessEditCopy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает LegacyEditorMode->ProcessEditCopy()
```

<a id="sym-1134955"></a>

## ULegacyEdModeWrapper::ProcessEditPaste

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 64 · function

```
bool ULegacyEdModeWrapper::ProcessEditPaste()
```

Возвращает результат LegacyEditorMode->ProcessEditPaste без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает LegacyEditorMode->ProcessEditPaste()
```

<a id="sym-1134956"></a>

## ULegacyEdModeWrapper::GetActionEditDuplicate

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 69 · function

```
EEditAction::Type ULegacyEdModeWrapper::GetActionEditDuplicate()
```

Возвращает результат LegacyEditorMode->GetActionEditDuplicate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает LegacyEditorMode->GetActionEditDuplicate()
```

<a id="sym-1134957"></a>

## ULegacyEdModeWrapper::GetActionDragDuplicate

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 74 · function

```
EEditAction::Type ULegacyEdModeWrapper::GetActionDragDuplicate()
```

Возвращает результат LegacyEditorMode->GetActionDragDuplicate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает LegacyEditorMode->GetActionDragDuplicate()
```

<a id="sym-1134958"></a>

## ULegacyEdModeWrapper::GetActionEditDelete

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 79 · function

```
EEditAction::Type ULegacyEdModeWrapper::GetActionEditDelete()
```

Возвращает результат LegacyEditorMode->GetActionEditDelete без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает LegacyEditorMode->GetActionEditDelete()
```

<a id="sym-1134959"></a>

## ULegacyEdModeWrapper::GetActionEditCut

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 84 · function

```
EEditAction::Type ULegacyEdModeWrapper::GetActionEditCut()
```

Возвращает результат LegacyEditorMode->GetActionEditCut без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает LegacyEditorMode->GetActionEditCut()
```

<a id="sym-1134960"></a>

## ULegacyEdModeWrapper::GetActionEditCopy

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 89 · function

```
EEditAction::Type ULegacyEdModeWrapper::GetActionEditCopy()
```

Возвращает результат LegacyEditorMode->GetActionEditCopy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает LegacyEditorMode->GetActionEditCopy()
```

<a id="sym-1134961"></a>

## ULegacyEdModeWrapper::GetActionEditPaste

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 94 · function

```
EEditAction::Type ULegacyEdModeWrapper::GetActionEditPaste()
```

Возвращает результат LegacyEditorMode->GetActionEditPaste без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает LegacyEditorMode->GetActionEditPaste()
```

<a id="sym-1134962"></a>

## ULegacyEdModeWrapper::IsSnapRotationEnabled

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 99 · function

```
bool ULegacyEdModeWrapper::IsSnapRotationEnabled()
```

Возвращает результат LegacyEditorMode->IsSnapRotationEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает LegacyEditorMode->IsSnapRotationEnabled()
```

<a id="sym-1134963"></a>

## ULegacyEdModeWrapper::SnapRotatorToGridOverride

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 104 · function

```
bool ULegacyEdModeWrapper::SnapRotatorToGridOverride(FRotator & Rotation)
```

Возвращает результат LegacyEditorMode->SnapRotatorToGridOverride с аргументами Rotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает LegacyEditorMode->SnapRotatorToGridOverride(Rotation)
```

<a id="sym-1134964"></a>

## ULegacyEdModeWrapper::ActorsDuplicatedNotify

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 109 · function

```
void ULegacyEdModeWrapper::ActorsDuplicatedNotify(TArray<AActor * > & PreDuplicateSelection,TArray<AActor * > & PostDuplicateSelection,bool bOffsetLocations)
```

Передаёт управление LegacyEditorMode->ActorsDuplicatedNotify с аргументами PreDuplicateSelection, PostDuplicateSelection, bOffsetLocations. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает LegacyEditorMode->ActorsDuplicatedNotify(PreDuplicateSelection, PostDuplicateSelection, bOffsetLocations)
```

<a id="sym-1134965"></a>

## ULegacyEdModeWrapper::ActorMoveNotify

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 114 · function

```
void ULegacyEdModeWrapper::ActorMoveNotify()
```

Передаёт управление LegacyEditorMode->ActorMoveNotify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает LegacyEditorMode->ActorMoveNotify()
```

<a id="sym-1134966"></a>

## ULegacyEdModeWrapper::ActorSelectionChangeNotify

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 119 · function

```
void ULegacyEdModeWrapper::ActorSelectionChangeNotify()
```

Передаёт управление LegacyEditorMode->ActorSelectionChangeNotify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает LegacyEditorMode->ActorSelectionChangeNotify()
```

<a id="sym-1134967"></a>

## ULegacyEdModeWrapper::ActorPropChangeNotify

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 124 · function

```
void ULegacyEdModeWrapper::ActorPropChangeNotify()
```

Передаёт управление LegacyEditorMode->ActorPropChangeNotify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает LegacyEditorMode->ActorPropChangeNotify()
```

<a id="sym-1134968"></a>

## ULegacyEdModeWrapper::UpdateInternalData

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 129 · function

```
void ULegacyEdModeWrapper::UpdateInternalData()
```

Передаёт управление LegacyEditorMode->UpdateInternalData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает LegacyEditorMode->UpdateInternalData()
```

<a id="sym-1134969"></a>

## ULegacyEdModeWrapper::MapChangeNotify

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 134 · function

```
void ULegacyEdModeWrapper::MapChangeNotify()
```

Передаёт управление LegacyEditorMode->MapChangeNotify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает LegacyEditorMode->MapChangeNotify()
```

<a id="sym-1134970"></a>

## ULegacyEdModeWrapper::SelectNone

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 139 · function

```
void ULegacyEdModeWrapper::SelectNone()
```

Передаёт управление LegacyEditorMode->SelectNone без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает LegacyEditorMode->SelectNone()
```

<a id="sym-1134971"></a>

## ULegacyEdModeWrapper::GetPivotForOrbit

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 144 · function

```
bool ULegacyEdModeWrapper::GetPivotForOrbit(FVector & OutPivot) const
```

Возвращает результат LegacyEditorMode->GetPivotForOrbit с аргументами OutPivot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает LegacyEditorMode->GetPivotForOrbit(OutPivot)
```

<a id="sym-1134972"></a>

## ULegacyEdModeWrapper::PostUndo

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 149 · function

```
void ULegacyEdModeWrapper::PostUndo()
```

Передаёт управление LegacyEditorMode->PostUndo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает LegacyEditorMode->PostUndo()
```

<a id="sym-1134973"></a>

## ULegacyEdModeWrapper::DisallowMouseDeltaTracking

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 154 · function

```
bool ULegacyEdModeWrapper::DisallowMouseDeltaTracking() const
```

Возвращает результат LegacyEditorMode->DisallowMouseDeltaTracking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает LegacyEditorMode->DisallowMouseDeltaTracking()
```

<a id="sym-1134974"></a>

## ULegacyEdModeWrapper::RequiresLegacyViewportInteractions

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 159 · function

```
bool ULegacyEdModeWrapper::RequiresLegacyViewportInteractions() const
```

Возвращает результат LegacyEditorMode->RequiresLegacyViewportInteractions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает LegacyEditorMode->RequiresLegacyViewportInteractions()
```

<a id="sym-1134975"></a>

## ULegacyEdModeWrapper::GetCursor

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 164 · function

```
bool ULegacyEdModeWrapper::GetCursor(EMouseCursor::Type & OutCursor) const
```

Возвращает результат LegacyEditorMode->GetCursor с аргументами OutCursor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает LegacyEditorMode->GetCursor(OutCursor)
```

<a id="sym-1134976"></a>

## ULegacyEdModeWrapper::GetOverrideCursorVisibility

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 169 · function

```
bool ULegacyEdModeWrapper::GetOverrideCursorVisibility(bool & bWantsOverride,bool & bHardwareCursorVisible,bool bSoftwareCursorVisible) const
```

Возвращает результат LegacyEditorMode->GetOverrideCursorVisibility с аргументами bWantsOverride, bHardwareCursorVisible, bSoftwareCursorVisible. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает LegacyEditorMode->GetOverrideCursorVisibility(bWantsOverride, bHardwareCursorVisible, bSoftwareCursorVisible)
```

<a id="sym-1134977"></a>

## ULegacyEdModeWrapper::CanAutoSave

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 174 · function

```
bool ULegacyEdModeWrapper::CanAutoSave() const
```

Возвращает результат LegacyEditorMode->CanAutoSave без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает LegacyEditorMode->CanAutoSave()
```

<a id="sym-1134978"></a>

## ULegacyEdModeWrapper::IsCompatibleWith

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 179 · function

```
bool ULegacyEdModeWrapper::IsCompatibleWith(FEditorModeID OtherModeID) const
```

Возвращает результат LegacyEditorMode->IsCompatibleWith с аргументами OtherModeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает LegacyEditorMode->IsCompatibleWith(OtherModeID)
```

<a id="sym-1134979"></a>

## ULegacyEdModeWrapper::ComputeBoundingBoxForViewportFocus

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 184 · function

```
bool ULegacyEdModeWrapper::ComputeBoundingBoxForViewportFocus(AActor * Actor,UPrimitiveComponent * PrimitiveComponent,FBox & InOutBox) const
```

Возвращает результат LegacyEditorMode->ComputeBoundingBoxForViewportFocus с аргументами Actor, PrimitiveComponent, InOutBox. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает LegacyEditorMode->ComputeBoundingBoxForViewportFocus(Actor, PrimitiveComponent, InOutBox)
```

<a id="sym-1134980"></a>

## ULegacyEdModeWrapper::AllowsViewportDragTool

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 189 · function

```
bool ULegacyEdModeWrapper::AllowsViewportDragTool() const
```

Возвращает результат LegacyEditorMode->AllowsViewportDragTool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает LegacyEditorMode->AllowsViewportDragTool()
```

<a id="sym-1134981"></a>

## ULegacyEdModeWrapper::UsesToolkits

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 194 · function

```
bool ULegacyEdModeWrapper::UsesToolkits() const
```

Возвращает результат LegacyEditorMode->UsesToolkits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает LegacyEditorMode->UsesToolkits()
```

<a id="sym-1134982"></a>

## ULegacyEdModeWrapper::ProcessCapturedMouseMoves

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 199 · function

```
bool ULegacyEdModeWrapper::ProcessCapturedMouseMoves(FEditorViewportClient * InViewportClient,FViewport * InViewport,const TArrayView<FIntPoint> & CapturedMouseMoves)
```

Возвращает результат LegacyEditorMode->ProcessCapturedMouseMoves с аргументами InViewportClient, InViewport, CapturedMouseMoves. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает LegacyEditorMode->ProcessCapturedMouseMoves(InViewportClient, InViewport, CapturedMouseMoves)
```

<a id="sym-1134983"></a>

## ULegacyEdModeWrapper::InputKey

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 204 · function

```
bool ULegacyEdModeWrapper::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

Возвращает результат LegacyEditorMode->InputKey с аргументами ViewportClient, Viewport, Key, Event. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает LegacyEditorMode->InputKey(ViewportClient, Viewport, Key, Event)
```

<a id="sym-1134984"></a>

## ULegacyEdModeWrapper::InputAxis

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 209 · function

```
bool ULegacyEdModeWrapper::InputAxis(FEditorViewportClient * InViewportClient,FViewport * Viewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

Возвращает результат LegacyEditorMode->InputAxis с аргументами InViewportClient, Viewport, ControllerId, Key, Delta, DeltaTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает LegacyEditorMode->InputAxis(InViewportClient, Viewport, ControllerId, Key, Delta, DeltaTime)
```

<a id="sym-1134985"></a>

## ULegacyEdModeWrapper::InputDelta

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 214 · function

```
bool ULegacyEdModeWrapper::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

Возвращает результат LegacyEditorMode->InputDelta с аргументами InViewportClient, InViewport, InDrag, InRot, InScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает LegacyEditorMode->InputDelta(InViewportClient, InViewport, InDrag, InRot, InScale)
```

<a id="sym-1134986"></a>

## ULegacyEdModeWrapper::BeginTransform

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 219 · function

```
bool ULegacyEdModeWrapper::BeginTransform(const FGizmoState & InState)
```

Возвращает результат LegacyEditorMode->BeginTransform с аргументами InState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает LegacyEditorMode->BeginTransform(InState)
```

<a id="sym-1134987"></a>

## ULegacyEdModeWrapper::EndTransform

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 224 · function

```
bool ULegacyEdModeWrapper::EndTransform(const FGizmoState & InState)
```

Возвращает результат LegacyEditorMode->EndTransform с аргументами InState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает LegacyEditorMode->EndTransform(InState)
```

<a id="sym-1134988"></a>

## ULegacyEdModeWrapper::StartTracking

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 229 · function

```
bool ULegacyEdModeWrapper::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Возвращает результат LegacyEditorMode->StartTracking с аргументами InViewportClient, InViewport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает LegacyEditorMode->StartTracking(InViewportClient, InViewport)
```

<a id="sym-1134989"></a>

## ULegacyEdModeWrapper::EndTracking

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 234 · function

```
bool ULegacyEdModeWrapper::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Возвращает результат LegacyEditorMode->EndTracking с аргументами InViewportClient, InViewport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает LegacyEditorMode->EndTracking(InViewportClient, InViewport)
```

<a id="sym-1134990"></a>

## ULegacyEdModeWrapper::HandleClick

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 239 · function

```
bool ULegacyEdModeWrapper::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

Возвращает результат LegacyEditorMode->HandleClick с аргументами InViewportClient, HitProxy, Click. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает LegacyEditorMode->HandleClick(InViewportClient, HitProxy, Click)
```

<a id="sym-1134991"></a>

## ULegacyEdModeWrapper::Tick

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 244 · function

```
void ULegacyEdModeWrapper::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

Передаёт управление LegacyEditorMode->Tick с аргументами ViewportClient, DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает LegacyEditorMode->Tick(ViewportClient, DeltaTime)
```

<a id="sym-1134992"></a>

## ULegacyEdModeWrapper::CapturedMouseMove

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 249 · function

```
bool ULegacyEdModeWrapper::CapturedMouseMove(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 InMouseX,int32 InMouseY)
```

Возвращает результат LegacyEditorMode->CapturedMouseMove с аргументами InViewportClient, InViewport, InMouseX, InMouseY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает LegacyEditorMode->CapturedMouseMove(InViewportClient, InViewport, InMouseX, InMouseY)
```

<a id="sym-1134993"></a>

## ULegacyEdModeWrapper::MouseEnter

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 254 · function

```
bool ULegacyEdModeWrapper::MouseEnter(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

Возвращает результат LegacyEditorMode->MouseEnter с аргументами ViewportClient, Viewport, x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает LegacyEditorMode->MouseEnter(ViewportClient, Viewport, x, y)
```

<a id="sym-1134994"></a>

## ULegacyEdModeWrapper::MouseLeave

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 259 · function

```
bool ULegacyEdModeWrapper::MouseLeave(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

Возвращает результат LegacyEditorMode->MouseLeave с аргументами ViewportClient, Viewport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает LegacyEditorMode->MouseLeave(ViewportClient, Viewport)
```

<a id="sym-1134995"></a>

## ULegacyEdModeWrapper::MouseMove

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 264 · function

```
bool ULegacyEdModeWrapper::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

Возвращает результат LegacyEditorMode->MouseMove с аргументами ViewportClient, Viewport, x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает LegacyEditorMode->MouseMove(ViewportClient, Viewport, x, y)
```

<a id="sym-1134996"></a>

## ULegacyEdModeWrapper::ReceivedFocus

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 269 · function

```
bool ULegacyEdModeWrapper::ReceivedFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

Возвращает результат LegacyEditorMode->ReceivedFocus с аргументами ViewportClient, Viewport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает LegacyEditorMode->ReceivedFocus(ViewportClient, Viewport)
```

<a id="sym-1134997"></a>

## ULegacyEdModeWrapper::LostFocus

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 274 · function

```
bool ULegacyEdModeWrapper::LostFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

Возвращает результат LegacyEditorMode->LostFocus с аргументами ViewportClient, Viewport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает LegacyEditorMode->LostFocus(ViewportClient, Viewport)
```

<a id="sym-1134998"></a>

## ULegacyEdModeWrapper::Render

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 279 · function

```
void ULegacyEdModeWrapper::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

Передаёт управление LegacyEditorMode->Render с аргументами View, Viewport, PDI. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает LegacyEditorMode->Render(View, Viewport, PDI)
```

<a id="sym-1134999"></a>

## ULegacyEdModeWrapper::DrawHUD

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 284 · function

```
void ULegacyEdModeWrapper::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

Передаёт управление LegacyEditorMode->DrawHUD с аргументами ViewportClient, Viewport, View, Canvas. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает LegacyEditorMode->DrawHUD(ViewportClient, Viewport, View, Canvas)
```

<a id="sym-1135000"></a>

## ULegacyEdModeWrapper::PreConvertMouseMovement

Source/Editor/UnrealEd/Private/Tools/LegacyEdMode.cpp, строка 289 · function

```
bool ULegacyEdModeWrapper::PreConvertMouseMovement(FEditorViewportClient * InViewportClient)
```

Возвращает результат LegacyEditorMode->PreConvertMouseMovement с аргументами InViewportClient. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает LegacyEditorMode->PreConvertMouseMovement(InViewportClient)
```


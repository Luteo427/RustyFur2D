# Записи 121001–122000

[По модулям](README.md) · [Предыдущий том](symbols-0121.md) · [Следующий том](symbols-0123.md)

<a id="sym-121001"></a>

## SChaosVDMainTab::RegisterComponentVisualizer

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 391 · function

```
void SChaosVDMainTab::RegisterComponentVisualizer(FName ClassName,const TSharedPtr<FComponentVisualizer> & Visualizer)
```

AST · строки 391–398

```
393 Если (!ComponentVisualizersMap.Contains(ClassName))
395   Вызывает ComponentVisualizersMap.Add(ClassName, Visualizer)
396   Вызывает ComponentVisualizers.Add(Visualizer)
```

<a id="sym-121002"></a>

## SChaosVDMainTab::GetIndependentDetailsPanelManager

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 400 · function

```
const TSharedPtr<FChaosVDIndependentDetailsPanelManager> & SChaosVDMainTab::GetIndependentDetailsPanelManager()
```

Границы Ctags · строки 400–403

```
402 Возвращает IndependentDetailsPanelManager
```

<a id="sym-121003"></a>

## SChaosVDMainTab::UpdateTraceProcessingNotificationUpdate

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 405 · function

```
void SChaosVDMainTab::UpdateTraceProcessingNotificationUpdate()
```

AST · строки 405–435

```
407 Объявляет — bool bIsTraceAnalysisInProgress = false;
408 Объявляет — TSharedRef<FChaosVDEngine> CVDEngineInstance = GetChaosVDEngineInstance();
411 Если (CVDEngineInstance->GetTraceSessionDescriptors().Num() > 0 && !CVDEngineInstance->HasAnyLiveSessionActive())
413   Вызывает FChaosVDModule::Get().GetTraceSessionsManager()->EnumerateActiveSessions([&bIsTraceAnalysisInProgress](const TSharedRef<const TraceServices::IAnalysisSession>& InSession) { // TODO: We should implement a way to gather the actual progress so we can report that in the UI // but the Trace API don't have that data yet. if (!InSession->IsAnalysisComplete()) { bIsTraceAnalysisInProgress = true; return false; } return true; })
427 Если (bIsTraceAnalysisInProgress)
429   Вызывает ShowTraceDataProcessingNotification()
431 Иначе
433   Вызывает HideTraceDataProcessingNotification()
```

<a id="sym-121004"></a>

## SChaosVDMainTab::UpdateTraceProcessingNotificationUpdate::__anon67dc32fc0602

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 414 · function

```
SChaosVDMainTab::UpdateTraceProcessingNotificationUpdate::__anon67dc32fc0602(const TSharedRef<const TraceServices::IAnalysisSession>& InSession)
```

Лямбда AST · строки 414–424

```
413 Захват лямбды — [&bIsTraceAnalysisInProgress]
417 Если (!InSession->IsAnalysisComplete())
419   Записывает в bIsTraceAnalysisInProgress значение true
420   Возвращает false
423 Возвращает true
```

<a id="sym-121005"></a>

## SChaosVDMainTab::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 437 · function

```
void SChaosVDMainTab::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 437–442

```
439 Вызывает UpdateTraceProcessingNotificationUpdate()
441 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-121006"></a>

## SChaosVDMainTab::CreateProcessingTraceDataNotification

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 444 · function

```
TSharedPtr<SNotificationItem> SChaosVDMainTab::CreateProcessingTraceDataNotification()
```

AST · строки 444–465

```
446 Объявляет — FNotificationInfo Info(LOCTEXT("ProcessingTraceSessionMessage", "Processing Trace Data ..."));
447 Записывает в Info.bFireAndForget значение false
448 Записывает в Info.FadeOutDuration значение 3.0f
449 Записывает в Info.ExpireDuration значение 0.0f
452 Объявляет — TSharedPtr<SDockTab> OwnerTabPtr = OwnerTab.Pin();
453 Записывает в Info.ForWindow значение OwnerTabPtr ? OwnerTabPtr->GetParentWindow() : nullptr
456 Объявляет — TSharedPtr<SNotificationItem> ProcessingDataNotification = FSlateNotificationManager::Get().AddNotification(Info);
458 Если (ProcessingDataNotification.IsValid())
460   Вызывает ProcessingDataNotification->SetCompletionState(SNotificationItem::CS_Pending)
461   Возвращает ProcessingDataNotification
464 Возвращает nullptr
```

<a id="sym-121007"></a>

## SChaosVDMainTab::ShowTraceDataProcessingNotification

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 467 · function

```
void SChaosVDMainTab::ShowTraceDataProcessingNotification()
```

AST · строки 467–483

```
469 Если (ActiveProcessingTraceDataNotification)
471   Если (ActiveProcessingTraceDataNotification->GetCompletionState() != SNotificationItem::CS_Pending)
474     Записывает в ActiveProcessingTraceDataNotification значение CreateProcessingTraceDataNotification()
477 Иначе
479   Записывает в ActiveProcessingTraceDataNotification значение CreateProcessingTraceDataNotification()
482 Вызывает ActiveProcessingTraceDataNotification->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-121008"></a>

## SChaosVDMainTab::HideTraceDataProcessingNotification

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 485 · function

```
void SChaosVDMainTab::HideTraceDataProcessingNotification()
```

AST · строки 485–493

```
487 Если (ActiveProcessingTraceDataNotification)
489   Вызывает ActiveProcessingTraceDataNotification->SetCompletionState(SNotificationItem::CS_Success)
490   Вызывает ActiveProcessingTraceDataNotification->ExpireAndFadeout()
491   Записывает в ActiveProcessingTraceDataNotification значение nullptr
```

<a id="sym-121009"></a>

## SChaosVDMainTab::HandlePersistLayout

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 495 · function

```
void SChaosVDMainTab::HandlePersistLayout(const TSharedRef<FTabManager::FLayout> & InLayoutToSave)
```

AST · строки 495–506

```
497 Если (!bCanTabManagerPersistLayout)
499   Завершает вызов без значения
502 Если (TSharedPtr<FTabManager::FArea> PrimaryArea = InLayoutToSave->GetPrimaryArea().Pin())
504   Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayoutToSave)
```

<a id="sym-121010"></a>

## SChaosVDMainTab::HandlePostInitializationExtensionRegistered

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 508 · function

```
void SChaosVDMainTab::HandlePostInitializationExtensionRegistered(const TSharedRef<FChaosVDExtension> & NewExtension)
```

AST · строки 508–520

```
510 Вызывает NewExtension->RegisterCustomTabSpawners(StaticCastSharedRef<SChaosVDMainTab>(AsShared()))
511 Вызывает NewExtension->RegisterComponentVisualizers(StaticCastSharedRef<SChaosVDMainTab>(AsShared()))
513 Перебор — for (const TWeakPtr<IDetailsView>& DetailsPanel : CustomizedDetailsPanels)
515   Если (TSharedPtr<IDetailsView> DetailsPanelPtr = DetailsPanel.Pin())
517     Вызывает NewExtension->SetCustomPropertyLayouts(DetailsPanelPtr.Get(), StaticCastSharedRef<SChaosVDMainTab>(AsShared()))
```

<a id="sym-121011"></a>

## SChaosVDMainTab::HandleTabSpawned

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 522 · function

```
void SChaosVDMainTab::HandleTabSpawned(TSharedRef<SDockTab> Tab,FName TabID)
```

AST · строки 522–528

```
524 Если (!ActiveTabsByID.Contains(TabID))
526   Вызывает ActiveTabsByID.Add(TabID, Tab)
```

<a id="sym-121012"></a>

## SChaosVDMainTab::HandleTabDestroyed

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 530 · function

```
void SChaosVDMainTab::HandleTabDestroyed(TSharedRef<SDockTab> Tab,FName TabID)
```

Передаёт управление ActiveTabsByID.Remove с аргументами TabID. Сам вызов записан как отдельная инструкция.

AST · строки 530–533

```
532 Вызывает ActiveTabsByID.Remove(TabID)
```

<a id="sym-121013"></a>

## SChaosVDMainTab::GenerateDefaultLayout

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 535 · function

```
TSharedRef<FTabManager::FLayout> SChaosVDMainTab::GenerateDefaultLayout()
```

AST · строки 535–609

```
537 Объявляет — const float DPIScaleFactor = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(10.0f, 10.0f);
539 Возвращает FTabManager::NewLayout("ChaosVisualDebugger_Layout_V1") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->SetExtensionId("TopLevelArea") ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.8f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab(FChaosVDTabID::PlaybackViewport, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(FChaosVDTabID::SolversTrack, ETabState::OpenedTab) ->AddTab(FChaosVDTabID::RecordedOutputLog, ETabState::OpenedTab) ->AddTab(FChaosVDTabID::OutputLog, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.15f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab(FChaosVDTabID::WorldOutliner, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(FChaosVDTabID::DetailsPanel, ETabState::OpenedTab) ->AddTab(FChaosVDTabID::CollisionDataDetails, ETabState::OpenedTab) ->AddTab(FChaosVDTabID::SceneQueryDataDetails, ETabState::OpenedTab) ->AddTab(FChaosVDTabID::ConstraintsInspector, ETabState::ClosedTab) ) ) ) ->AddArea( FTabManager::NewArea(800.0f * DPIScaleFactor, 600.0f * DPIScaleFactor) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.0f) ->AddTab(FChaosVDTabID::SceneQueryBrowser, ETabState::ClosedTab) )) ->AddArea( FTabManager::NewArea(800.0f * DPIScaleFactor, 600.0f * DPIScaleFactor) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.0f) ->AddTab(FChaosVDTabID::IndependentDetailsPanel1, ETabState::ClosedTab) ->AddTab(FChaosVDTabID::IndependentDetailsPanel2, ETabState::ClosedTab) ->AddTab(FChaosVDTabID::IndependentDetailsPanel3, ETabState::ClosedTab) ->AddTab(FChaosVDTabID::IndependentDetailsPanel4, ETabState::ClosedTab) ))
```

<a id="sym-121014"></a>

## SChaosVDMainTab::ResetLayout

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 611 · function

```
void SChaosVDMainTab::ResetLayout()
```

AST · строки 611–620

```
615 Записывает в bCanTabManagerPersistLayout значение false
616 Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, GenerateDefaultLayout())
618 Вызывает TabManager->CloseAllAreas()
619 Вызывает FChaosVDModule::Get().ReloadInstanceUI(GetChaosVDEngineInstance()->GetInstanceGuid())
```

<a id="sym-121015"></a>

## SChaosVDMainTab::CombineOpenSessions

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 622 · function

```
void SChaosVDMainTab::CombineOpenSessions()
```

AST · строки 622–653

```
624 Объявляет — TArray<FString> OutSelectedFilenames;
625 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
627   Объявляет — FString ExtensionStr;
628   Обновляет ExtensionStr операцией += с TEXT("CVD Multi Session|*.cvdmulti")
630   Вызывает DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), LOCTEXT("SaveDialogTitle", "Save Combined Chaos Visual Debug File").ToString(), *FPaths::ProfilingDir(), TEXT(""), *ExtensionStr, EFileDialogFlags::None, OutSelectedFilenames )
641 Если (!OutSelectedFilenames.IsEmpty())
643   Объявляет — const FString& TargetFilePath = OutSelectedFilenames[0];
644   Если (GetChaosVDEngineInstance()->SaveOpenSessionToCombinedFile(TargetFilePath))
646     Вызывает FPlatformProcess::ExploreFolder(*TargetFilePath)
648   Иначе
650     Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, LOCTEXT("FailedCombineFilesMessage", "Failed to combine open recordings into a single file.\n\n See Logs for mor info."), LOCTEXT("FailedCombineFilesMessageTitle", "Failed combine files"))
```

<a id="sym-121016"></a>

## SChaosVDMainTab::GenerateMainWindowMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 655 · function

```
void SChaosVDMainTab::GenerateMainWindowMenu()
```

AST · строки 655–711

```
657 Объявляет — FToolMenuContext MenuContext(GlobalCommandList);
659 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
661 Объявляет — UToolMenu* MenuBar;
663 Если (!ToolMenus->IsMenuRegistered(MainMenuName))
665   Записывает в MenuBar значение ToolMenus->RegisterMenu(MainMenuName, NAME_None, EMultiBoxType::MenuBar)
667 Иначе
669   Записывает в MenuBar значение ToolMenus->ExtendMenu(MainMenuName)
672 Записывает в MenuBar->StyleName значение FName("WindowMenuBar")
674 Объявляет — UToolMenu* FileEntry = MenuBar->AddSubMenu( "MainMenuBar", NAME_None, "File", LOCTEXT("FileMenuLabel", "File"), FText::GetEmpty() );
682 Объявляет — UToolMenu* RecentSubMenu = FileEntry->AddSubMenu("File", NAME_None, "Recent Files", LOCTEXT("RecentFilesMenuLabel", "Recent Files"), LOCTEXT("RecentFilesMenuLabelToolTip", "Shows a list of recently used CVD Files"));
683 Вызывает RecentSubMenu->AddDynamicSection(NAME_None, FNewSectionConstructChoice(FNewToolMenuDelegateLegacy::CreateSP(this, &SChaosVDMainTab::GenerateRecentFilesMenu)))
685 Объявляет — const FChaosVDCommands& Commands = FChaosVDCommands::Get();
686 Объявляет — FToolMenuSection& SessionsSection = FileEntry->AddSection("LegacySessionSection", LOCTEXT("LegacySessionSectionLabel", "Legacy Sessions Management"));
687 Вызывает SessionsSection.AddMenuEntry(Commands.BrowseLiveSessions)
688 Вызывает SessionsSection.AddMenuEntry(Commands.DisconnectFromLiveSession)
690 Объявляет — UToolMenu* WindowEntry = MenuBar->AddSubMenu( "MainMenuBar", NAME_None, "Window", LOCTEXT("WindowMenuLabel", "Window"), FText::GetEmpty() );
698 Вызывает WindowEntry->AddDynamicSection(NAME_None, FNewSectionConstructChoice(FNewToolMenuDelegateLegacy::CreateSPLambda(this, [this](FMenuBuilder& MenuBuilder, UToolMenu* Menu) { TabManager->PopulateLocalTabSpawnerMenu(MenuBuilder); })))
703 Объявляет — TSharedRef<SWidget> MenuBarWidget = UToolMenus::Get()->GenerateWidget(MainMenuName, MenuContext);
704 Если (MenuBarWidget != SNullWidget::NullWidget)
706   Объявляет — TSharedRef<SMultiBoxWidget> MultiBoxWidget = StaticCastSharedRef<SMultiBoxWidget>(MenuBarWidget);
708   Вызывает TabManager->SetAllowWindowMenuBar(true)
709   Вызывает TabManager->SetMenuMultiBox(ConstCastSharedRef<FMultiBox>(MultiBoxWidget->GetMultiBox()), MultiBoxWidget)
```

<a id="sym-121017"></a>

## SChaosVDMainTab::GenerateMainWindowMenu::__anon67dc32fc0702

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 699 · function

```
SChaosVDMainTab::GenerateMainWindowMenu::__anon67dc32fc0702(FMenuBuilder& MenuBuilder, UToolMenu* Menu)
```

Лямбда AST · строки 699–701

```
698 Захват лямбды — [this]
700 Вызывает TabManager->PopulateLocalTabSpawnerMenu(MenuBuilder)
```

<a id="sym-121018"></a>

## SChaosVDMainTab::GenerateRecentFilesMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 713 · function

```
void SChaosVDMainTab::GenerateRecentFilesMenu(FMenuBuilder & MenuBuilder,UToolMenu * Menu)
```

AST · строки 713–727

```
715 Если (UChaosVDMiscSettings* MiscSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDMiscSettings>())
717   Вызывает MiscSettings->RecentFiles.Sort(FChaosVDRecentFile::FRecentFilesSortPredicate())
719   Перебор — for (const FChaosVDRecentFile& RecentFile : MiscSettings->RecentFiles)
721     Объявляет — const FText DisplayName = FText::FromString(FPaths::GetBaseFilename(*RecentFile.FileName));
722     Объявляет — const FText Tooltip = FText::FromString(IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*RecentFile.FileName) );
723     Вызывает MenuBuilder.AddMenuEntry(DisplayName, Tooltip, FSlateIcon(FChaosVDStyle::Get().GetStyleSetName(), "OpenFileIcon"), FUIAction(FExecuteAction::CreateSPLambda(this, [this, FileNameCopy = RecentFile.FileName](){ LoadCVDFile(FileNameCopy, EChaosVDLoadRecordedDataMode::SingleSource); })), NAME_None, EUserInterfaceActionType::Button)
```

<a id="sym-121019"></a>

## SChaosVDMainTab::GenerateRecentFilesMenu::__anon67dc32fc0802

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 723 · function

```
SChaosVDMainTab::GenerateRecentFilesMenu::__anon67dc32fc0802()
```

Лямбда AST · строки 723–723

```
723 Захват лямбды — [this, FileNameCopy = RecentFile.FileName]
723 Вызывает LoadCVDFile(FileNameCopy, EChaosVDLoadRecordedDataMode::SingleSource)
```

<a id="sym-121020"></a>

## SChaosVDMainTab::BrowseAndOpenChaosVDRecording

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 729 · function

```
FReply SChaosVDMainTab::BrowseAndOpenChaosVDRecording()
```

AST · строки 729–769

```
731 Объявляет — const TSharedRef<SChaosBrowseTraceFileSourceModal> SessionBrowserModal = SNew(SChaosBrowseTraceFileSourceModal);
733 Объявляет — EChaosVDBrowseFileModalResponse Response = SessionBrowserModal->ShowModal();
734 Объявляет — EChaosVDLoadRecordedDataMode LoadingMode = SessionBrowserModal->GetSelectedLoadingMode();
735 Выбор ветви — switch(Response)
737   Ветка EChaosVDBrowseFileModalResponse::LastOpened
739     Вызывает BrowseChaosVDRecordingFromFolder(TEXT(""), LoadingMode)
740     Выходит из ближайшего цикла или switch — break;
742   Ветка EChaosVDBrowseFileModalResponse::CurrentSaveFolder
745     Объявляет — const FString FolderPath = FChaosVDModule::Get().GetTraceSessionsManager()->GetSaveDirPath();
746     Вызывает BrowseChaosVDRecordingFromFolder(*FolderPath, LoadingMode)
747     Выходит из ближайшего цикла или switch — break;
749   Ветка EChaosVDBrowseFileModalResponse::LocalTraceStore
751     Объявляет — const FString TraceStorePath = FChaosVDModule::Get().GetTraceSessionsManager()->GetLocalTraceStoreDirPath();
752     Если (TraceStorePath.IsEmpty())
754       Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%s] Failed to access Trace Store...", __func__)
755       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("OpenTraceStoreFailedMessage", "Failed to access the Trace Store, The default profiling folder will be open. \n Please see the logs for mor details... "))
758     Вызывает BrowseChaosVDRecordingFromFolder(TraceStorePath, LoadingMode)
759     Выходит из ближайшего цикла или switch — break;
761   Ветка EChaosVDBrowseFileModalResponse::Cancel
762     Выходит из ближайшего цикла или switch — break;
763   Ветка default
764     Вызывает ensureMsgf(false, TEXT("Invalid response received"))
765     Выходит из ближайшего цикла или switch — break;
768 Возвращает FReply::Handled()
```

<a id="sym-121021"></a>

## SChaosVDMainTab::CreateSimpleButton

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 771 · function

```
TSharedRef<SButton> SChaosVDMainTab::CreateSimpleButton(TFunction<FText ()> && GetTextDelegate,TFunction<FText ()> && ToolTipTextDelegate,const FSlateBrush * ButtonIcon,const UChaosVDMainToolbarMenuContext * MenuContext,const FOnClicked & InButtonClickedCallback)
```

AST · строки 771–803

```
773 Объявляет — const TSharedRef<SChaosVDMainTab> MainTab = MenuContext->MainTab.Pin().ToSharedRef();
775 Объявляет — TSharedRef<SButton> Button = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText_Lambda(MoveTemp(ToolTipTextDelegate)) .ContentPadding(FMargin(6.0f, 0.0f)) .OnClicked(InButtonClickedCallback) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(ButtonIcon) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .Padding(FMargin(4, 0, 0, 0)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText") .Text_Lambda(MoveTemp(GetTextDelegate)) ] ];
802 Возвращает Button
```

<a id="sym-121022"></a>

## SChaosVDMainTab::GenerateMainToolbarWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 805 · function

```
TSharedRef<SWidget> SChaosVDMainTab::GenerateMainToolbarWidget()
```

AST · строки 805–817

```
807 Вызывает CreateMainToolbarMenu()
809 Объявляет — FToolMenuContext MenuContext;
810 Объявляет — UChaosVDMainToolbarMenuContext* CommonContextObject = NewObject<UChaosVDMainToolbarMenuContext>();
811 Записывает в CommonContextObject->MainTab значение SharedThis(this)
812 Вызывает MenuContext.AddObject(CommonContextObject)
814 Вызывает ExtendMainToolbar()
816 Возвращает UToolMenus::Get()->GenerateWidget(MainToolBarName, MenuContext)
```

<a id="sym-121023"></a>

## SChaosVDMainTab::LoadCVDFile

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 819 · function

```
void SChaosVDMainTab::LoadCVDFile(const FString & InFilename,EChaosVDLoadRecordedDataMode LoadingMode)
```

AST с фрагментами · строки 819–829

```
821 Если (ensure(IsSupportedFile(InFilename)))
823   Вызывает GetChaosVDEngineInstance()->LoadRecording(InFilename, LoadingMode)
825 Иначе
827   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Invalid file extension | Only UTrace files are supported | Filename [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *InFilename)
```

<a id="sym-121024"></a>

## SChaosVDMainTab::LoadCVDFiles

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 831 · function

```
void SChaosVDMainTab::LoadCVDFiles(TConstArrayView<FString> InFilenames,EChaosVDLoadRecordedDataMode LoadingMode)
```

AST · строки 831–848

```
834 Объявляет — const bool bHasMultiFileData = InFilenames.Num() > 1 || (InFilenames.IsValidIndex(0) && InFilenames[0].EndsWith(TEXT("cvdmulti")));
836 Если (bHasMultiFileData && LoadingMode == EChaosVDLoadRecordedDataMode::SingleSource)
838   Вызывает GetChaosVDEngineInstance()->CloseActiveTraceSessions()
839   Записывает в LoadingMode значение EChaosVDLoadRecordedDataMode::MultiSource
841   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Single source mode was selected with multiple files. Overriding mode to Multi Source...", ANSI_TO_TCHAR(__FUNCTION__))
844 Перебор — for (const FString& Filename : InFilenames)
846   Вызывает LoadCVDFile(Filename, LoadingMode)
```

<a id="sym-121025"></a>

## SChaosVDMainTab::CreateDetailsView

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 850 · function

```
TSharedRef<IDetailsView> SChaosVDMainTab::CreateDetailsView(const FDetailsViewArgs & InDetailsViewArgs)
```

AST · строки 850–857

```
852 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
853 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(InDetailsViewArgs);
854 Вызывает SetCustomPropertyLayouts(&DetailsView.Get())
856 Возвращает DetailsView
```

<a id="sym-121026"></a>

## SChaosVDMainTab::CreateStructureDetailsView

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 859 · function

```
TSharedRef<IStructureDetailsView> SChaosVDMainTab::CreateStructureDetailsView(const FDetailsViewArgs & InDetailsViewArgs,const FStructureDetailsViewArgs & InStructureDetailsViewArgs,const TSharedPtr<FStructOnScope> & InStructData,const FText & CustomName)
```

AST · строки 859–867

```
861 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
863 Объявляет — TSharedRef<IStructureDetailsView> DetailsView = PropertyEditorModule.CreateStructureDetailView(InDetailsViewArgs, InStructureDetailsViewArgs, InStructData, CustomName);
864 Вызывает SetCustomPropertyLayouts(DetailsView->GetDetailsView())
866 Возвращает DetailsView
```

<a id="sym-121027"></a>

## SChaosVDMainTab::ProccessKeyEventForPlaybackTrackSelector

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 869 · function

```
void SChaosVDMainTab::ProccessKeyEventForPlaybackTrackSelector(const FKeyEvent & InKeyEvent)
```

AST · строки 869–898

```
871 Если (TSharedPtr<FChaosVDPlaybackController> PlaybackController = GetChaosVDEngineInstance()->GetPlaybackController())
873   Объявляет — uint32 KeyCode = InKeyEvent.GetKeyCode();
875   Объявляет — int32 TrackSlotIndex = INDEX_NONE;
877   Объявляет — constexpr int32 AlphaNumKeyCodeLowerBound = 48;
878   Объявляет — constexpr int32 AlphaNumKeyCodeUpperBound = 57;
880   Объявляет — constexpr int32 NumPadNumberKeyCodeLowerBound = 96;
881   Объявляет — constexpr int32 NumPadNumberKeyCodeUpperBound = 105;
883   Если (KeyCode >= AlphaNumKeyCodeLowerBound && KeyCode <= AlphaNumKeyCodeUpperBound)
885     Записывает в TrackSlotIndex значение KeyCode - AlphaNumKeyCodeLowerBound
888   Если (KeyCode >= NumPadNumberKeyCodeLowerBound && KeyCode <= NumPadNumberKeyCodeUpperBound)
890     Записывает в TrackSlotIndex значение KeyCode - NumPadNumberKeyCodeLowerBound
893   Если (TrackSlotIndex != INDEX_NONE)
895     Вызывает PlaybackController->TrySetActiveTrack(TrackSlotIndex)
```

<a id="sym-121028"></a>

## SChaosVDMainTab::OnKeyDown

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 900 · function

```
FReply SChaosVDMainTab::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 900–915

```
902 Если (InKeyEvent.IsControlDown())
904   Записывает в bShowTrackSelectorKeyShortcut значение true
906   Вызывает ProccessKeyEventForPlaybackTrackSelector(InKeyEvent)
909 Если (!GlobalCommandList->ProcessCommandBindings(InKeyEvent))
911   Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
914 Возвращает FReply::Handled()
```

<a id="sym-121029"></a>

## SChaosVDMainTab::OnKeyUp

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 917 · function

```
FReply SChaosVDMainTab::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 917–922

```
919 Записывает в bShowTrackSelectorKeyShortcut значение false
921 Возвращает SCompoundWidget::OnKeyUp(MyGeometry, InKeyEvent)
```

<a id="sym-121030"></a>

## SChaosVDMainTab::ShouldShowTracksKeyShortcuts

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 924 · function

```
bool SChaosVDMainTab::ShouldShowTracksKeyShortcuts()
```

AST · строки 924–927

```
926 Возвращает bShowTrackSelectorKeyShortcut
```

<a id="sym-121031"></a>

## SChaosVDMainTab::SetCustomPropertyLayouts

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 929 · function

```
void SChaosVDMainTab::SetCustomPropertyLayouts(IDetailsView * DetailsView)
```

AST · строки 929–965

```
931 Если (!DetailsView)
933   Завершает вызов без значения
936 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(FChaosVDSceneParticle::StaticStruct(), FOnGetDetailCustomizationInstance::CreateStatic(&FChaosVDSceneParticleCustomization::MakeInstance, StaticCastWeakPtr<SChaosVDMainTab>(AsWeak())))
937 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UChaosVDInstancedStaticMeshComponent::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FChaosVDGeometryComponentCustomization::MakeInstance))
938 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UChaosVDStaticMeshComponent::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FChaosVDGeometryComponentCustomization::MakeInstance))
939 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(FChaosVDQueryVisitStep::StaticStruct(), FOnGetDetailCustomizationInstance::CreateStatic(&FChaosVDQueryVisitDataCustomization::MakeInstance, StaticCastWeakPtr<SChaosVDMainTab>(AsWeak())))
940 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(FChaosVDQueryDataWrapper::StaticStruct(), FOnGetDetailCustomizationInstance::CreateStatic(&FChaosVDQueryDataWrapperCustomization::MakeInstance))
941 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(FChaosVDSelectionMultipleView::StaticStruct(), FOnGetDetailCustomizationInstance::CreateStatic(&FChaosVDSelectionMultipleViewCustomization::MakeInstance))
945 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(TEXT("ChaosVDQueryDataWrapper"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FChaosVDParticleDataWrapperCustomization::MakeInstance))
947 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(TEXT("ChaosVDCollisionResponseParams"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FChaosVDCollisionResponseParamsCustomization::MakeInstance, StaticCastWeakPtr<SChaosVDMainTab>(AsWeak())))
948 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(TEXT("ChaosVDCollisionObjectQueryParams"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FChaosVDCollisionObjectParamsCustomization::MakeInstance,StaticCastWeakPtr<SChaosVDMainTab>(AsWeak())))
949 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(TEXT("ChaosVDShapeCollisionData"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FChaosVDShapeDataCustomization::MakeInstance, StaticCastWeakPtr<SChaosVDMainTab>(AsWeak())))
950 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(TEXT("ChaosVDQueryVisitStep"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FChaosVDQueryVisitDataPropertyCustomization::MakeInstance, StaticCastWeakPtr<SChaosVDMainTab>(AsWeak())))
951 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(TEXT("ChaosVDParticleMetadata"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FChaosVDParticleMetadataCustomization::MakeInstance))
954 Вызывает DetailsView->SetCustomValidatePropertyNodesFunction(FOnValidateDetailsViewPropertyNodes::CreateLambda([](const FRootPropertyNodeList& Root){ return true;}))
958 Вызывает CustomizedDetailsPanels.Add(StaticCastWeakPtr<IDetailsView>(DetailsView->AsWeak()))
960 Вызывает FChaosVDExtensionsManager::Get().EnumerateExtensions([this, DetailsView](const TSharedRef<FChaosVDExtension>& Extension) { Extension->SetCustomPropertyLayouts(DetailsView, StaticCastSharedRef<SChaosVDMainTab>(AsShared())); return true; })
```

<a id="sym-121032"></a>

## SChaosVDMainTab::SetCustomPropertyLayouts::__anon67dc32fc0902

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 954 · function

```
SChaosVDMainTab::SetCustomPropertyLayouts::__anon67dc32fc0902(const FRootPropertyNodeList& Root)
```

Лямбда AST · строки 954–954

```
954 Захват лямбды — []
954 Возвращает true
```

<a id="sym-121033"></a>

## SChaosVDMainTab::SetCustomPropertyLayouts::__anon67dc32fc0a02

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 961 · function

```
SChaosVDMainTab::SetCustomPropertyLayouts::__anon67dc32fc0a02(const TSharedRef<FChaosVDExtension>& Extension)
```

Лямбда AST · строки 961–964

```
960 Захват лямбды — [this, DetailsView]
962 Вызывает Extension->SetCustomPropertyLayouts(DetailsView, StaticCastSharedRef<SChaosVDMainTab>(AsShared()))
963 Возвращает true
```

<a id="sym-121034"></a>

## SChaosVDMainTab::BrowseChaosVDRecordingFromFolder

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 967 · function

```
void SChaosVDMainTab::BrowseChaosVDRecordingFromFolder(FStringView FolderPath,EChaosVDLoadRecordedDataMode LoadingMode)
```

AST · строки 967–990

```
969 Объявляет — TArray<FString> OutOpenFilenames;
970 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
972   Объявляет — FString ExtensionStr;
973   Обновляет ExtensionStr операцией += с TEXT("Unreal Trace|*.utrace|")
974   Обновляет ExtensionStr операцией += с TEXT("CVD Multi Session|*.cvdmulti")
978   Вызывает DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), LOCTEXT("OpenDialogTitle", "Open Chaos Visual Debug File").ToString(), FolderPath.GetData(), TEXT(""), *ExtensionStr, EFileDialogFlags::Multiple, OutOpenFilenames )
989 Вызывает LoadCVDFiles(OutOpenFilenames, LoadingMode)
```

<a id="sym-121035"></a>

## SChaosVDMainTab::ConnectToLiveSession

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 992 · function

```
bool SChaosVDMainTab::ConnectToLiveSession(int32 SessionID,const FString & InSessionAddress,EChaosVDLoadRecordedDataMode LoadingMode) const
```

AST · строки 992–995

```
994 Возвращает GetChaosVDEngineInstance()->ConnectToLiveSession(SessionID, InSessionAddress, LoadingMode)
```

<a id="sym-121036"></a>

## SChaosVDMainTab::ConnectToLiveSession_Direct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 997 · function

```
bool SChaosVDMainTab::ConnectToLiveSession_Direct(EChaosVDLoadRecordedDataMode LoadingMode) const
```

AST · строки 997–1001

```
999 Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%s] This method is no longer supported. Please use the overload that takes a Remote Session ID.", __func__)
1000 Возвращает false
```

<a id="sym-121037"></a>

## SChaosVDMainTab::ConnectToLiveSession_Direct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1003 · function

```
bool SChaosVDMainTab::ConnectToLiveSession_Direct(FGuid RemoteSessionID,EChaosVDLoadRecordedDataMode LoadingMode) const
```

AST · строки 1003–1006

```
1005 Возвращает GetChaosVDEngineInstance()->ConnectToLiveSession_Direct(RemoteSessionID, LoadingMode)
```

<a id="sym-121038"></a>

## SChaosVDMainTab::ConnectToLiveSession_Relay

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1008 · function

```
bool SChaosVDMainTab::ConnectToLiveSession_Relay(FGuid RemoteSessionID,EChaosVDLoadRecordedDataMode LoadingMode) const
```

AST · строки 1008–1011

```
1010 Возвращает GetChaosVDEngineInstance()->ConnectToLiveSession_Relay(RemoteSessionID, LoadingMode)
```

<a id="sym-121039"></a>

## SChaosVDMainTab::IsSupportedFile

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1013 · function

```
bool SChaosVDMainTab::IsSupportedFile(const FString & InFilename)
```

AST · строки 1013–1016

```
1015 Возвращает InFilename.EndsWith(TEXT(".utrace")) || InFilename.EndsWith(TEXT(".cvdmulti"))
```

<a id="sym-121040"></a>

## SChaosVDMainTab::SetUpDisableCPUThrottlingDelegate

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1018 · function

```
void SChaosVDMainTab::SetUpDisableCPUThrottlingDelegate()
```

AST · строки 1018–1025

```
1020 Если (GEditor)
1022   Вызывает GEditor->ShouldDisableCPUThrottlingDelegates.Add(UEditorEngine::FShouldDisableCPUThrottling::CreateSP(this, &SChaosVDMainTab::ShouldDisableCPUThrottling))
1023   Записывает в DisableCPUThrottleHandle значение GEditor->ShouldDisableCPUThrottlingDelegates.Last().GetHandle()
```

<a id="sym-121041"></a>

## SChaosVDMainTab::CleanUpDisableCPUThrottlingDelegate

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1027 · function

```
void SChaosVDMainTab::CleanUpDisableCPUThrottlingDelegate() const
```

AST · строки 1027–1036

```
1029 Если (GEditor)
1031   Вызывает GEditor->ShouldDisableCPUThrottlingDelegates.RemoveAll([this](const UEditorEngine::FShouldDisableCPUThrottling& Delegate) { return Delegate.GetHandle() == DisableCPUThrottleHandle; })
```

<a id="sym-121042"></a>

## SChaosVDMainTab::CleanUpDisableCPUThrottlingDelegate::__anon67dc32fc0b02

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1032 · function

```
SChaosVDMainTab::CleanUpDisableCPUThrottlingDelegate::__anon67dc32fc0b02(const UEditorEngine::FShouldDisableCPUThrottling& Delegate)
```

Лямбда AST · строки 1032–1034

```
1031 Захват лямбды — [this]
1033 Возвращает Delegate.GetHandle() == DisableCPUThrottleHandle
```

<a id="sym-121043"></a>

## SChaosVDMainTab::CreateMainToolbarMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1038 · function

```
void SChaosVDMainTab::CreateMainToolbarMenu()
```

AST · строки 1038–1169

```
1040 Объявляет — const UToolMenus* ToolMenus = UToolMenus::Get();
1041 Если (ToolMenus->IsMenuRegistered(MainToolBarName))
1043   Завершает вызов без значения
1046 Объявляет — UToolMenu* ToolBar = UToolMenus::Get()->RegisterMenu(MainToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
1048 Объявляет — FToolMenuSection& Section = ToolBar->AddSection("LoadRecording");
1049 Вызывает Section.AddDynamicEntry("OpenFile", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UChaosVDMainToolbarMenuContext* Context = InSection.FindContext<UChaosVDMainToolbarMenuContext>(); TSharedPtr<SChaosVDMainTab> MainTabPtr = Context->MainTab.Pin(); if (!MainTabPtr) { return; } TSharedRef<SButton> OpenFileButton = MainTabPtr->CreateSimpleButton( [](){ return LOCTEXT("OpenFile", "Open File"); }, [](){ return LOCTEXT("OpenFileDesc", "Click here to open a Chaos Visual Debugger file."); }, FChaosVDStyle::Get().GetBrush("OpenFileIcon"), Context, FOnClicked::CreateLambda([WeakTab = MainTabPtr.ToWeakPtr()]() { if (TSharedPtr<SChaosVDMainTab> TabPtr = WeakTab.Pin()) { return TabPtr->BrowseAndOpenChaosVDRecording(); } return FReply::Handled(); })); InSection.AddEntry( FToolMenuEntry::InitWidget( "OpenFileButton", OpenFileButton, FText::GetEmpty(), true, false )); }))
1082 Вызывает Section.AddDynamicEntry("CombineFiles", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UChaosVDMainToolbarMenuContext* Context = InSection.FindContext<UChaosVDMainToolbarMenuContext>(); TSharedPtr<SChaosVDMainTab> MainTabPtr = Context->MainTab.Pin(); if (!MainTabPtr) { return; } TSharedRef<SButton> CombineFilesButton = MainTabPtr->CreateSimpleButton( [](){ return LOCTEXT("CombineFilesLabel", "Combine"); }, [](){ return LOCTEXT("CombineFilesLabelDesc", "Click here to combine multiple open recordings into a single file to make sharing easier."); }, FAppStyle::Get().GetBrush("MainFrame.ZipUpProject"), Context, FOnClicked::CreateLambda([WeakTab = MainTabPtr.ToWeakPtr()]() { if (TSharedPtr<SChaosVDMainTab> TabPtr = WeakTab.Pin()) { TabPtr->CombineOpenSessions(); } return FReply::Handled(); })); TAttribute<bool> IsCombineButtonEnabled; IsCombineButtonEnabled.BindSPLambda(MainTabPtr.ToSharedRef(), [WeakTab = MainTabPtr.ToWeakPtr()]() { if (TSharedPtr<SChaosVDMainTab> TabPtr = WeakTab.Pin()) { return TabPtr->GetChaosVDEngineInstance()->CanCombineOpenSessions(); } return false; }); CombineFilesButton->SetEnabled(IsCombineButtonEnabled); InSection.AddEntry( FToolMenuEntry::InitWidget( "CombineFilesLabelButton", CombineFilesButton, FText::GetEmpty(), true, false )); }))
1127 Вызывает Section.AddSeparator(NAME_None)
1135 Вызывает Section.AddDynamicEntry("DataBrowsers", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UChaosVDMainToolbarMenuContext* Context = InSection.FindContext<UChaosVDMainToolbarMenuContext>(); TSharedPtr<SChaosVDMainTab> MainTabPtr = Context->MainTab.Pin(); if (!MainTabPtr) { return; } FOnClicked OnClickedDelegate = FOnClicked::CreateLambda([WeakTab = StaticCastWeakPtr<SChaosVDMainTab>(MainTabPtr->AsWeak())]() { if (TSharedPtr<SChaosVDMainTab> TabPtr = WeakTab.Pin()) { TabPtr->TabManager->TryInvokeTab(FChaosVDTabID::SceneQueryBrowser); } return FReply::Handled(); }); TSharedRef<SButton> ConnectToSessionButton = MainTabPtr->CreateSimpleButton( [](){ return LOCTEXT("SceneQueryBrowserButton", "Scene Query Browser"); }, [](){ return LOCTEXT("SceneQueryBrowserButtonTooltip", "Opens the Scene Query Browser window, which shows all the available scene queries in the current frame."); }, FChaosVDStyle::Get().GetBrush("SceneQueriesInspectorIcon"), Context, MoveTemp(OnClickedDelegate)); InSection.AddEntry( FToolMenuEntry::InitWidget( "SceneQueryBrowser", ConnectToSessionButton, FText::GetEmpty(), true, false )); }))
```

<a id="sym-121044"></a>

## SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc0c02

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1050 · function

```
SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc0c02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1050–1080

```
1049 Захват лямбды — []
1051 Объявляет — const UChaosVDMainToolbarMenuContext* Context = InSection.FindContext<UChaosVDMainToolbarMenuContext>();
1052 Объявляет — TSharedPtr<SChaosVDMainTab> MainTabPtr = Context->MainTab.Pin();
1053 Если (!MainTabPtr)
1055   Завершает вызов без значения
1058 Объявляет — TSharedRef<SButton> OpenFileButton = MainTabPtr->CreateSimpleButton( [](){ return LOCTEXT("OpenFile", "Open File"); }, [](){ return LOCTEXT("OpenFileDesc", "Click here to open a Chaos Visual Debugger file."); }, FChaosVDStyle::Get().GetBrush("OpenFileIcon"), Context, FOnClicked::CreateLambda([WeakTab = MainTabPtr.ToWeakPtr()]() { if (TSharedPtr<SChaosVDMainTab> TabPtr = WeakTab.Pin()) { return TabPtr->BrowseAndOpenChaosVDRecording(); } return FReply::Handled(); }));
1072 Вызывает InSection.AddEntry( FToolMenuEntry::InitWidget( "OpenFileButton", OpenFileButton, FText::GetEmpty(), true, false ))
```

<a id="sym-121045"></a>

## SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc0c02::__anon67dc32fc0d02

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1059 · function

```
SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc0c02::__anon67dc32fc0d02()
```

Лямбда AST · строки 1059–1059

```
1059 Захват лямбды — []
1059 Возвращает LOCTEXT("OpenFile", "Open File")
```

<a id="sym-121046"></a>

## SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc0c02::__anon67dc32fc0e02

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1060 · function

```
SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc0c02::__anon67dc32fc0e02()
```

Лямбда AST · строки 1060–1060

```
1060 Захват лямбды — []
1060 Возвращает LOCTEXT("OpenFileDesc", "Click here to open a Chaos Visual Debugger file.")
```

<a id="sym-121047"></a>

## SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc0c02::__anon67dc32fc0f02

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1063 · function

```
SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc0c02::__anon67dc32fc0f02()
```

Лямбда AST · строки 1063–1070

```
1062 Захват лямбды — [WeakTab = MainTabPtr.ToWeakPtr()]
1064 Если (TSharedPtr<SChaosVDMainTab> TabPtr = WeakTab.Pin())
1066   Возвращает TabPtr->BrowseAndOpenChaosVDRecording()
1069 Возвращает FReply::Handled()
```

<a id="sym-121048"></a>

## SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1002

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1083 · function

```
SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1002(FToolMenuSection& InSection)
```

Лямбда AST · строки 1083–1125

```
1082 Захват лямбды — []
1084 Объявляет — const UChaosVDMainToolbarMenuContext* Context = InSection.FindContext<UChaosVDMainToolbarMenuContext>();
1085 Объявляет — TSharedPtr<SChaosVDMainTab> MainTabPtr = Context->MainTab.Pin();
1086 Если (!MainTabPtr)
1088   Завершает вызов без значения
1091 Объявляет — TSharedRef<SButton> CombineFilesButton = MainTabPtr->CreateSimpleButton( [](){ return LOCTEXT("CombineFilesLabel", "Combine"); }, [](){ return LOCTEXT("CombineFilesLabelDesc", "Click here to combine multiple open recordings into a single file to make sharing easier."); }, FAppStyle::Get().GetBrush("MainFrame.ZipUpProject"), Context, FOnClicked::CreateLambda([WeakTab = MainTabPtr.ToWeakPtr()]() { if (TSharedPtr<SChaosVDMainTab> TabPtr = WeakTab.Pin()) { TabPtr->CombineOpenSessions(); } return FReply::Handled(); }));
1105 Объявляет — TAttribute<bool> IsCombineButtonEnabled;
1106 Вызывает IsCombineButtonEnabled.BindSPLambda(MainTabPtr.ToSharedRef(), [WeakTab = MainTabPtr.ToWeakPtr()]() { if (TSharedPtr<SChaosVDMainTab> TabPtr = WeakTab.Pin()) { return TabPtr->GetChaosVDEngineInstance()->CanCombineOpenSessions(); } return false; })
1115 Вызывает CombineFilesButton->SetEnabled(IsCombineButtonEnabled)
1117 Вызывает InSection.AddEntry( FToolMenuEntry::InitWidget( "CombineFilesLabelButton", CombineFilesButton, FText::GetEmpty(), true, false ))
```

<a id="sym-121049"></a>

## SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1002::__anon67dc32fc1102

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1092 · function

```
SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1002::__anon67dc32fc1102()
```

Лямбда AST · строки 1092–1092

```
1092 Захват лямбды — []
1092 Возвращает LOCTEXT("CombineFilesLabel", "Combine")
```

<a id="sym-121050"></a>

## SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1002::__anon67dc32fc1202

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1093 · function

```
SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1002::__anon67dc32fc1202()
```

Лямбда AST · строки 1093–1093

```
1093 Захват лямбды — []
1093 Возвращает LOCTEXT("CombineFilesLabelDesc", "Click here to combine multiple open recordings into a single file to make sharing easier.")
```

<a id="sym-121051"></a>

## SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1002::__anon67dc32fc1302

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1096 · function

```
SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1002::__anon67dc32fc1302()
```

Лямбда AST · строки 1096–1103

```
1095 Захват лямбды — [WeakTab = MainTabPtr.ToWeakPtr()]
1097 Если (TSharedPtr<SChaosVDMainTab> TabPtr = WeakTab.Pin())
1099   Вызывает TabPtr->CombineOpenSessions()
1102 Возвращает FReply::Handled()
```

<a id="sym-121052"></a>

## SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1002::__anon67dc32fc1402

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1107 · function

```
SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1002::__anon67dc32fc1402()
```

Лямбда AST · строки 1107–1113

```
1106 Захват лямбды — [WeakTab = MainTabPtr.ToWeakPtr()]
1108 Если (TSharedPtr<SChaosVDMainTab> TabPtr = WeakTab.Pin())
1110   Возвращает TabPtr->GetChaosVDEngineInstance()->CanCombineOpenSessions()
1112 Возвращает false
```

<a id="sym-121053"></a>

## SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1502

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1136 · function

```
SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1502(FToolMenuSection& InSection)
```

Лямбда AST · строки 1136–1168

```
1135 Захват лямбды — []
1137 Объявляет — const UChaosVDMainToolbarMenuContext* Context = InSection.FindContext<UChaosVDMainToolbarMenuContext>();
1138 Объявляет — TSharedPtr<SChaosVDMainTab> MainTabPtr = Context->MainTab.Pin();
1139 Если (!MainTabPtr)
1141   Завершает вызов без значения
1144 Объявляет — FOnClicked OnClickedDelegate = FOnClicked::CreateLambda([WeakTab = StaticCastWeakPtr<SChaosVDMainTab>(MainTabPtr->AsWeak())]() { if (TSharedPtr<SChaosVDMainTab> TabPtr = WeakTab.Pin()) { TabPtr->TabManager->TryInvokeTab(FChaosVDTabID::SceneQueryBrowser); } return FReply::Handled(); });
1154 Объявляет — TSharedRef<SButton> ConnectToSessionButton = MainTabPtr->CreateSimpleButton( [](){ return LOCTEXT("SceneQueryBrowserButton", "Scene Query Browser"); }, [](){ return LOCTEXT("SceneQueryBrowserButtonTooltip", "Opens the Scene Query Browser window, which shows all the available scene queries in the current frame."); }, FChaosVDStyle::Get().GetBrush("SceneQueriesInspectorIcon"), Context, MoveTemp(OnClickedDelegate));
1160 Вызывает InSection.AddEntry( FToolMenuEntry::InitWidget( "SceneQueryBrowser", ConnectToSessionButton, FText::GetEmpty(), true, false ))
```

<a id="sym-121054"></a>

## SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1502::__anon67dc32fc1602

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1145 · function

```
SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1502::__anon67dc32fc1602()
```

Лямбда AST · строки 1145–1152

```
1144 Захват лямбды — [WeakTab = StaticCastWeakPtr<SChaosVDMainTab>(MainTabPtr->AsWeak())]
1146 Если (TSharedPtr<SChaosVDMainTab> TabPtr = WeakTab.Pin())
1148   Вызывает TabPtr->TabManager->TryInvokeTab(FChaosVDTabID::SceneQueryBrowser)
1151 Возвращает FReply::Handled()
```

<a id="sym-121055"></a>

## SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1502::__anon67dc32fc1702

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1155 · function

```
SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1502::__anon67dc32fc1702()
```

Лямбда AST · строки 1155–1155

```
1155 Захват лямбды — []
1155 Возвращает LOCTEXT("SceneQueryBrowserButton", "Scene Query Browser")
```

<a id="sym-121056"></a>

## SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1502::__anon67dc32fc1802

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1156 · function

```
SChaosVDMainTab::CreateMainToolbarMenu::__anon67dc32fc1502::__anon67dc32fc1802()
```

Лямбда AST · строки 1156–1156

```
1156 Захват лямбды — []
1156 Возвращает LOCTEXT("SceneQueryBrowserButtonTooltip", "Opens the Scene Query Browser window, which shows all the available scene queries in the current frame.")
```

<a id="sym-121057"></a>

## SChaosVDMainTab::AddSettingsMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1171 · function

```
void SChaosVDMainTab::AddSettingsMenu()
```

AST · строки 1171–1214

```
1173 Объявляет — UToolMenu* ToolBar = UToolMenus::Get()->ExtendMenu(MainToolBarName);
1174 Если (!ToolBar)
1176   Завершает вызов без значения
1179 Объявляет — using namespace Chaos::VisualDebugger::Utils;
1181 Объявляет — FToolMenuSection& Section = ToolBar->AddSection("SettingsMenu");
1183 Объявляет — FNewToolMenuDelegate MainSettingsMenuBuilder = FNewToolMenuDelegate::CreateStatic([](UToolMenu* Menu) { FToolMenuSection& GeneralSection = Menu->AddSection("GeneralSettingsMenu", LOCTEXT("CommonSettingsMenuLabel", "General")); constexpr bool bOpenSubMenuOnClick = false; FNewToolMenuDelegate MainCommonSettingsMenuBuilder = FNewToolMenuDelegate::CreateStatic(&CreateMenuEntryForSettingsObject<UChaosVDGeneralSettings>, EChaosVDSaveSettingsOptions::ShowResetButton); GeneralSection.AddSubMenu(TEXT("MainCommonSettingsMenu"), LOCTEXT("MainCommonSettingsMenuLabel", "Common"), LOCTEXT("MainCommonSettingsMenuTip", "Common Settings that controls general behavior of CVD"), MainCommonSettingsMenuBuilder, bOpenSubMenuOnClick, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Toolbar.Settings"))); FNewToolMenuDelegate LayoutSettingsMenuBuilder = FNewToolMenuDelegate::CreateStatic([](UToolMenu* Menu) { const UChaosVDMainToolbarMenuContext* Context = Menu ? Menu->FindContext<UChaosVDMainToolbarMenuContext>() : nullptr; TSharedPtr<SChaosVDMainTab> MainTabPtr = Context ? Context->MainTab.Pin() : nullptr; if (!MainTabPtr) { return; } FToolMenuEntry ResetMenuEntry = FToolMenuEntry::InitMenuEntry(FName("ResetLayoutMenu"), LOCTEXT("ResetLayoutMenuEntryLabel", "Reset Layout"), LOCTEXT("ResetLayoutMenuEntryLabelToolTip", "Reset the current layout to the defaults one"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Mainframe.LoadLayout")), FUIAction(FExecuteAction::CreateSP(MainTabPtr.ToSharedRef(), &SChaosVDMainTab::ResetLayout))); Menu->AddMenuEntry(NAME_None, ResetMenuEntry); }); FToolMenuSection& AppearanceSection = Menu->AddSection("AppearanceSectionMenu", LOCTEXT("AppearanceSectionMenuLabel", "Appearance")); AppearanceSection.AddSubMenu(TEXT("MainLayoutSettingsMenu"), LOCTEXT("MainLayoutSettingsMenuLabel", "Layout"), LOCTEXT("MainLayoutSettingsMenuTip", "Set of options to alter CVD's UI layout"), LayoutSettingsMenuBuilder, bOpenSubMenuOnClick, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Layout"))); });
1212 Объявляет — constexpr bool bOpenSubMenuOnClick = true;
1213 Вызывает Section.AddSubMenu(TEXT("MainSettingsMenu"), LOCTEXT("MainSettingsMenuLabel", "Settings"), LOCTEXT("MainSettingsMenuTip", "Settings that controls general behavior of CVD"), MainSettingsMenuBuilder, bOpenSubMenuOnClick, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Toolbar.Settings")))
```

<a id="sym-121058"></a>

## SChaosVDMainTab::AddSettingsMenu::__anon67dc32fc1902

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1184 · function

```
SChaosVDMainTab::AddSettingsMenu::__anon67dc32fc1902(UToolMenu* Menu)
```

Лямбда AST · строки 1184–1210

```
1183 Захват лямбды — []
1185 Объявляет — FToolMenuSection& GeneralSection = Menu->AddSection("GeneralSettingsMenu", LOCTEXT("CommonSettingsMenuLabel", "General"));
1186 Объявляет — constexpr bool bOpenSubMenuOnClick = false;
1187 Объявляет — FNewToolMenuDelegate MainCommonSettingsMenuBuilder = FNewToolMenuDelegate::CreateStatic(&CreateMenuEntryForSettingsObject<UChaosVDGeneralSettings>, EChaosVDSaveSettingsOptions::ShowResetButton);
1188 Вызывает GeneralSection.AddSubMenu(TEXT("MainCommonSettingsMenu"), LOCTEXT("MainCommonSettingsMenuLabel", "Common"), LOCTEXT("MainCommonSettingsMenuTip", "Common Settings that controls general behavior of CVD"), MainCommonSettingsMenuBuilder, bOpenSubMenuOnClick, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Toolbar.Settings")))
1190 Объявляет — FNewToolMenuDelegate LayoutSettingsMenuBuilder = FNewToolMenuDelegate::CreateStatic([](UToolMenu* Menu) { const UChaosVDMainToolbarMenuContext* Context = Menu ? Menu->FindContext<UChaosVDMainToolbarMenuContext>() : nullptr; TSharedPtr<SChaosVDMainTab> MainTabPtr = Context ? Context->MainTab.Pin() : nullptr; if (!MainTabPtr) { return; } FToolMenuEntry ResetMenuEntry = FToolMenuEntry::InitMenuEntry(FName("ResetLayoutMenu"), LOCTEXT("ResetLayoutMenuEntryLabel", "Reset Layout"), LOCTEXT("ResetLayoutMenuEntryLabelToolTip", "Reset the current layout to the defaults one"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Mainframe.LoadLayout")), FUIAction(FExecuteAction::CreateSP(MainTabPtr.ToSharedRef(), &SChaosVDMainTab::ResetLayout))); Menu->AddMenuEntry(NAME_None, ResetMenuEntry); });
1208 Объявляет — FToolMenuSection& AppearanceSection = Menu->AddSection("AppearanceSectionMenu", LOCTEXT("AppearanceSectionMenuLabel", "Appearance"));
1209 Вызывает AppearanceSection.AddSubMenu(TEXT("MainLayoutSettingsMenu"), LOCTEXT("MainLayoutSettingsMenuLabel", "Layout"), LOCTEXT("MainLayoutSettingsMenuTip", "Set of options to alter CVD's UI layout"), LayoutSettingsMenuBuilder, bOpenSubMenuOnClick, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Layout")))
```

<a id="sym-121059"></a>

## SChaosVDMainTab::AddSettingsMenu::__anon67dc32fc1902::__anon67dc32fc1a02

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1191 · function

```
SChaosVDMainTab::AddSettingsMenu::__anon67dc32fc1902::__anon67dc32fc1a02(UToolMenu* Menu)
```

Лямбда AST · строки 1191–1206

```
1190 Захват лямбды — []
1192 Объявляет — const UChaosVDMainToolbarMenuContext* Context = Menu ? Menu->FindContext<UChaosVDMainToolbarMenuContext>() : nullptr;
1193 Объявляет — TSharedPtr<SChaosVDMainTab> MainTabPtr = Context ? Context->MainTab.Pin() : nullptr;
1194 Если (!MainTabPtr)
1196   Завершает вызов без значения
1199 Объявляет — FToolMenuEntry ResetMenuEntry = FToolMenuEntry::InitMenuEntry(FName("ResetLayoutMenu"), LOCTEXT("ResetLayoutMenuEntryLabel", "Reset Layout"), LOCTEXT("ResetLayoutMenuEntryLabelToolTip", "Reset the current layout to the defaults one"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Mainframe.LoadLayout")), FUIAction(FExecuteAction::CreateSP(MainTabPtr.ToSharedRef(), &SChaosVDMainTab::ResetLayout)));
1205 Вызывает Menu->AddMenuEntry(NAME_None, ResetMenuEntry)
```

<a id="sym-121060"></a>

## SChaosVDMainTab::BrowseLiveSessionsFromTraceStore

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1216 · function

```
void SChaosVDMainTab::BrowseLiveSessionsFromTraceStore() const
```

AST · строки 1216–1237

```
1218 Объявляет — const TSharedRef<SChaosVDBrowseSessionsModal> SessionBrowserModal = SNew(SChaosVDBrowseSessionsModal);
1220 Если (SessionBrowserModal->ShowModal() != EAppReturnType::Cancel)
1222   Объявляет — bool bSuccess = false;
1223   Объявляет — const FChaosVDTraceSessionInfo SessionInfo = SessionBrowserModal->GetSelectedTraceInfo();
1224   Если (SessionInfo.bIsValid)
1226     Объявляет — const FString SessionAddress = SessionBrowserModal->GetSelectedTraceStoreAddress();
1227     Объявляет — const EChaosVDLoadRecordedDataMode ConnectionMode = SessionBrowserModal->GetSelectedConnectionMode();
1229     Записывает в bSuccess значение ConnectToLiveSession(SessionInfo.TraceID, SessionAddress, ConnectionMode)
1232   Если (!bSuccess)
1234     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("FailedToConnectToSessionMessage", "Failed to connect to session"))
```

<a id="sym-121061"></a>

## SChaosVDMainTab::ShouldDisableCPUThrottling

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1239 · function

```
bool SChaosVDMainTab::ShouldDisableCPUThrottling() const
```

AST · строки 1239–1243

```
1242 Возвращает ChaosVDEngine && ChaosVDEngine->HasAnyLiveSessionActive()
```

<a id="sym-121062"></a>

## SChaosVDMainTab::HandleSessionConnectionClicked

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1245 · function

```
FReply SChaosVDMainTab::HandleSessionConnectionClicked()
```

AST · строки 1245–1249

```
1247 Вызывает BrowseLiveSessionsFromTraceStore()
1248 Возвращает FReply::Handled()
```

<a id="sym-121063"></a>

## SChaosVDMainTab::HandleDisconnectSessionClicked

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1251 · function

```
void SChaosVDMainTab::HandleDisconnectSessionClicked()
```

AST · строки 1251–1271

```
1253 Если (TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = GetChaosVDEngineInstance()->GetPlaybackController())
1255   Объявляет — const bool bIsAlreadyInLiveSession = PlaybackControllerPtr->IsPlayingLiveSession();
1257   Если (bIsAlreadyInLiveSession)
1259     Объявляет — using namespace UE::TraceBasedDebuggers;
1260     Объявляет — const TSharedPtr<FTraceSessionsManager> SessionsManager = FChaosVDModule::Get().GetTraceSessionsManager();
1261     Объявляет — const TArrayView<FTraceSessionDescriptor> ActiveSessions = GetChaosVDEngineInstance()->GetTraceSessionDescriptors();
1262     Перебор — for (FTraceSessionDescriptor& ActiveSession : ActiveSessions)
1264       Вызывает SessionsManager->CloseSession(ActiveSession.SessionName)
1265       Записывает в ActiveSession.bIsLiveSession значение false
1268     Вызывает PlaybackControllerPtr->HandleDisconnectedFromSession()
```

<a id="sym-121064"></a>

## SChaosVDMainTab::GetDisconnectButtonText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 1273 · function

```
FText SChaosVDMainTab::GetDisconnectButtonText() const
```

AST · строки 1273–1284

```
1275 Если (GetChaosVDEngineInstance()->HasAnyLiveSessionActive())
1277   Если (GetChaosVDEngineInstance()->GetTraceSessionDescriptors().Num() > 1)
1279     Возвращает LOCTEXT("DisconnectFromMultipleSessions", "Disconnect from all Sessions")
1283 Возвращает LOCTEXT("DisconnectFromSession", "Disconnect from Session")
```

<a id="sym-121065"></a>

## SChaosVDNameListPicker::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDNameListPicker.cpp, строка 14 · function

```
void SChaosVDNameListPicker::Construct(const FArguments & InArgs)
```

AST · строки 14–67

```
16 Записывает в NameSelectedDelegate значение InArgs._OnNameSleceted
19 Вызывает SAssignNew(DropDownButtonLabelTextBox, STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(this, &SChaosVDNameListPicker::GetCurrentDropDownButtonLabel)
24 Вызывает SAssignNew(NameListWidget, SListView<TSharedPtr<FName>>) .ListItemsSource(&CachedNameList) .SelectionMode( ESelectionMode::Single ) .OnMouseButtonClick(this, &SChaosVDNameListPicker::OnClickItem) .ListViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("SimpleListView")) .OnGenerateRow(this, &SChaosVDNameListPicker::MakeNameItemForList)
32 Операция — SAssignNew(NamesListDropdown, SListViewSelectorDropdownMenu< TSharedPtr<FName> >, nullptr, NameListWidget) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(2) [ SNew(SBox) [ SNew(SVerticalBox) +SVerticalBox::Slot() .MaxHeight(200.0f) [ NameListWidget.ToSharedRef() ] ] ] ]
50 Операция — ChildSlot [ // Combo button that summons the dropdown menu SAssignNew(PickerComboButton, SComboButton) .IsEnabled_Raw(this, &SChaosVDNameListPicker::HasElements) .ButtonContent() [ DropDownButtonLabelTextBox.ToSharedRef() ] .MenuContent() [ NamesListDropdown.ToSharedRef() ] .IsFocusable(true) .ContentPadding(2.0f) .OnComboBoxOpened(this, &SChaosVDNameListPicker::OnListOpened) ]
```

<a id="sym-121066"></a>

## SChaosVDNameListPicker::UpdateNameList

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDNameListPicker.cpp, строка 69 · function

```
void SChaosVDNameListPicker::UpdateNameList(TArray<TSharedPtr<FName>> && NewNameList)
```

AST · строки 69–85

```
71 Если (NewNameList.IsEmpty() && CachedNameList.IsEmpty())
73   Завершает вызов без значения
77 Записывает в CachedNameList значение MoveTemp(NewNameList)
79 Если (!HasElements())
81   Записывает в CurrentSelectedName значение nullptr
84 Вызывает NameListWidget->RebuildList()
```

<a id="sym-121067"></a>

## SChaosVDNameListPicker::SelectName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDNameListPicker.cpp, строка 87 · function

```
void SChaosVDNameListPicker::SelectName(const TSharedPtr<FName> & NameToSelect,ESelectInfo::Type SelectionInfo)
```

AST · строки 87–92

```
89 Вызывает NameListWidget->SetSelection(NameToSelect, ESelectInfo::OnMouseClick)
90 Вызывает NameListWidget->RequestListRefresh()
91 Вызывает OnClickItem(NameToSelect)
```

<a id="sym-121068"></a>

## SChaosVDNameListPicker::HasElements

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDNameListPicker.cpp, строка 94 · function

```
bool SChaosVDNameListPicker::HasElements() const
```

AST · строки 94–97

```
96 Возвращает CachedNameList.Num() > 0
```

<a id="sym-121069"></a>

## SChaosVDNameListPicker::GetCurrentDropDownButtonLabel

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDNameListPicker.cpp, строка 99 · function

```
FText SChaosVDNameListPicker::GetCurrentDropDownButtonLabel() const
```

AST · строки 99–109

```
101 Если (CurrentSelectedName.IsValid())
103   Возвращает FText::FromName(*CurrentSelectedName)
105 Иначе
107   Возвращает HasElements() ? LOCTEXT("NameList", "Pick an element...") : LOCTEXT("EmptyList", "Empty...")
```

<a id="sym-121070"></a>

## SChaosVDNameListPicker::OnClickItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDNameListPicker.cpp, строка 111 · function

```
void SChaosVDNameListPicker::OnClickItem(TSharedPtr<FName> Item)
```

AST · строки 111–121

```
113 Записывает в CurrentSelectedName значение Item
115 Если (PickerComboButton.IsValid())
117   Вызывает PickerComboButton->SetIsOpen(false)
120 Вызывает NameSelectedDelegate.ExecuteIfBound(Item)
```

<a id="sym-121071"></a>

## SChaosVDNameListPicker::OnListOpened

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDNameListPicker.cpp, строка 123 · function

```
void SChaosVDNameListPicker::OnListOpened()
```

AST · строки 123–130

```
125 Если (NameListWidget.IsValid())
127   Вызывает NameListWidget->SetSelection(CurrentSelectedName, ESelectInfo::OnKeyPress)
128   Вызывает NameListWidget->RequestScrollIntoView(CurrentSelectedName)
```

<a id="sym-121072"></a>

## SChaosVDNameListPicker::MakeNameItemForList

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDNameListPicker.cpp, строка 132 · function

```
TSharedRef<ITableRow> SChaosVDNameListPicker::MakeNameItemForList(TSharedPtr<FName> Name,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 132–149

```
134 Объявляет — TSharedPtr<STableRow<TSharedPtr<FString>>> ListTableRow;
136 Операция — SAssignNew(ListTableRow, STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(20.0f, 1.0f, 20.0f, 1.0f) [ SNew(STextBlock) .Text(FText::FromName(Name.IsValid() ? *Name.Get() : FName("Invalid"))) ] ]
148 Возвращает ListTableRow.ToSharedRef()
```

<a id="sym-121073"></a>

## SChaosVDNameListPicker::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDNameListPicker.h, строка 19 · function

```
SChaosVDNameListPicker::SLATE_BEGIN_ARGS(SChaosVDNameListPicker)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-121074"></a>

## SChaosVDNameListPicker::SLATE_EVENT

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDNameListPicker.h, строка 20 · prototype

```
SChaosVDNameListPicker::SLATE_EVENT(FChaosVDNameListSelected,OnNameSleceted)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-121075"></a>

## SChaosVDNameListPicker::UpdateNameList

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDNameListPicker.h, строка 29 · prototype

```
void SChaosVDNameListPicker::UpdateNameList(TArray<TSharedPtr<FName>> && NewNameList)
```

[Разбор связанной реализации](symbols-0122.md#sym-121066)

Комментарий исходника

```
Replaces the names in the list view
@param NewNameList Array of Name to represent.
```

<a id="sym-121076"></a>

## SChaosVDNameListPicker::SelectName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDNameListPicker.h, строка 31 · prototype

```
void SChaosVDNameListPicker::SelectName(const TSharedPtr<FName> & NameToSelect,ESelectInfo::Type SelectionInfo=ESelectInfo::Direct)
```

[Разбор связанной реализации](symbols-0122.md#sym-121067)

<a id="sym-121077"></a>

## SChaosVDNameListPicker::HasElements

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDNameListPicker.h, строка 35 · prototype

```
bool SChaosVDNameListPicker::HasElements() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121068)

<a id="sym-121078"></a>

## SChaosVDNameListPicker::GetCurrentDropDownButtonLabel

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDNameListPicker.h, строка 37 · prototype

```
FText SChaosVDNameListPicker::GetCurrentDropDownButtonLabel() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121069)

<a id="sym-121079"></a>

## SChaosVDNameListPicker::OnClickItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDNameListPicker.h, строка 39 · prototype

```
void SChaosVDNameListPicker::OnClickItem(TSharedPtr<FName> Item)
```

[Разбор связанной реализации](symbols-0122.md#sym-121070)

<a id="sym-121080"></a>

## SChaosVDNameListPicker::OnListOpened

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDNameListPicker.h, строка 41 · prototype

```
void SChaosVDNameListPicker::OnListOpened()
```

[Разбор связанной реализации](symbols-0122.md#sym-121071)

<a id="sym-121081"></a>

## SChaosVDNameListPicker::MakeNameItemForList

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDNameListPicker.h, строка 43 · prototype

```
TSharedRef<ITableRow> SChaosVDNameListPicker::MakeNameItemForList(TSharedPtr<FName> Name,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0122.md#sym-121072)

<a id="sym-121082"></a>

## SChaosVDPlaybackViewport::~SChaosVDPlaybackViewport

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 42 · function

```
SChaosVDPlaybackViewport::~SChaosVDPlaybackViewport()
```

AST · строки 42–53

```
44 Если (ExternalInvalidateHandlerHandle.IsValid())
46   Вызывает ExternalViewportInvalidationRequestHandler.Remove(ExternalInvalidateHandlerHandle)
47   Вызывает ExternalInvalidateHandlerHandle.Reset()
50 Вызывает UnbindFromSceneUpdateEvents()
52 Вызывает PlaybackViewportClient.Reset()
```

<a id="sym-121083"></a>

## SChaosVDPlaybackViewport::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 55 · function

```
void SChaosVDPlaybackViewport::Construct(const FArguments & InArgs,TWeakPtr<FChaosVDScene> InScene,TWeakPtr<FChaosVDPlaybackController> InPlaybackController,TSharedPtr<FEditorModeTools> InEditorModeTools)
```

AST · строки 55–191

```
57 Записывает в Extender значение MakeShared<FExtender>()
59 Записывает в EditorModeTools значение InEditorModeTools
60 Вызывает EditorModeTools->SetWidgetMode(UE::Widget::WM_Translate)
61 Вызывает EditorModeTools->SetDefaultMode(UChaosVDEditorMode::EM_ChaosVisualDebugger)
62 Вызывает EditorModeTools->ActivateDefaultMode()
64 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
66 Записывает в CVDSceneWeakPtr значение InScene
67 Объявляет — TSharedPtr<FChaosVDScene> ScenePtr = InScene.Pin();
68 Вызывает ensure(ScenePtr.IsValid())
69 Вызывает ensure(InPlaybackController.IsValid())
71 Записывает в PlaybackViewportClient значение StaticCastSharedPtr<FChaosVDPlaybackViewportClient>(GetViewportClient())
74 Вызывает check(PlaybackViewportClient.IsValid())
76 Вызывает PlaybackViewportClient->SetScene(InScene)
78 Объявляет — TAttribute<EVisibility> KeyShortcutVisibilityAttribute;
79 Вызывает KeyShortcutVisibilityAttribute.BindLambda([WeakThis = AsWeak()]() { if (TSharedPtr<SChaosVDPlaybackViewport> PlaybackViewportWidget = StaticCastSharedPtr<SChaosVDPlaybackViewport>(WeakThis.Pin())) { return PlaybackViewportWidget->GetTrackSelectorKeyVisibility(); } return EVisibility::Collapsed; })
89 Объявляет — TAttribute<ECheckBoxState> GameTrackIsActiveAttribute;
90 Вызывает GameTrackIsActiveAttribute.BindLambda([WeakThis = AsWeak(), WeakPlaybackController = InPlaybackController]() { TSharedPtr<SChaosVDPlaybackViewport> PlaybackViewportWidget = StaticCastSharedPtr<SChaosVDPlaybackViewport>(WeakThis.Pin()); TSharedPtr<FChaosVDPlaybackController> PlaybackController = StaticCastSharedPtr<FChaosVDPlaybackController>(WeakPlaybackController.Pin()); if (!PlaybackViewportWidget || !PlaybackController) { return ECheckBoxState::Undetermined; } return PlaybackController->GetActiveTrackInfo()->TrackType == EChaosVDTrackType::Game ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
102 Если (UChaosVDEditorMode* CVDEdMode = Cast<UChaosVDEditorMode>(EditorModeTools->GetActiveScriptableMode(UChaosVDEditorMode::EM_ChaosVisualDebugger)))
104   Если (ScenePtr.IsValid())
106     Вызывает CVDEdMode->SetWorld(ScenePtr->GetUnderlyingWorld())
110 Объявляет — TSharedPtr<SWidget> ViewportToolbar = BuildViewportToolbar();
112 Операция — ChildSlot [ // 3D Viewport SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ ViewportToolbar.IsValid() ? ViewportToolbar.ToSharedRef() : SNullWidget::NullWidget ] +SVerticalBox::Slot() .FillHeight(0.9f) [ ViewportWidget.ToSharedRef() ] // Playback controls // TODO: Now that the tool is In-Editor, see if we can/is worth use the Sequencer widgets // instead of these custom ones +SVerticalBox::Slot() .Padding(16.0f, 16.0f, 16.0f, 16.0f) .FillHeight(0.1f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.0f, 0.0f, 0.0f, 2.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(2.0f, 0.0f, 8.0f, 0.0f) [ SNew(SCheckBox) .IsEnabled(false) .Style(FAppStyle::Get(), "Menu.RadioButton") .IsChecked(GameTrackIsActiveAttribute) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(LOCTEXT("PlaybackViewportWidgetGameFramesLabel", "Game Frames" )) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f, 2.0f, 0.0f) [ SNew(SSeparator) .Visibility(KeyShortcutVisibilityAttribute) .Orientation(Orient_Vertical) .Thickness(1.f) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Visibility(KeyShortcutVisibilityAttribute) .Text(FText::AsCultureInvariant(TEXT("CTRL + 0"))) ] ] +SVerticalBox::Slot() [ SAssignNew(GameFramesPlaybackControls, SChaosVDGameFramesPlaybackControls, InPlaybackController) ] ] ]
188 Записывает в ExternalInvalidateHandlerHandle значение ExternalViewportInvalidationRequestHandler.AddSP(this, &SChaosVDPlaybackViewport::HandleExternalViewportInvalidateRequest)
190 Вызывает RegisterNewController(InPlaybackController)
```

<a id="sym-121084"></a>

## SChaosVDPlaybackViewport::Construct::__anon5d73a5270102

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 80 · function

```
SChaosVDPlaybackViewport::Construct::__anon5d73a5270102()
```

Лямбда AST · строки 80–87

```
79 Захват лямбды — [WeakThis = AsWeak()]
81 Если (TSharedPtr<SChaosVDPlaybackViewport> PlaybackViewportWidget = StaticCastSharedPtr<SChaosVDPlaybackViewport>(WeakThis.Pin()))
83   Возвращает PlaybackViewportWidget->GetTrackSelectorKeyVisibility()
86 Возвращает EVisibility::Collapsed
```

<a id="sym-121085"></a>

## SChaosVDPlaybackViewport::Construct::__anon5d73a5270202

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 91 · function

```
SChaosVDPlaybackViewport::Construct::__anon5d73a5270202()
```

Лямбда AST · строки 91–100

```
90 Захват лямбды — [WeakThis = AsWeak(), WeakPlaybackController = InPlaybackController]
92 Объявляет — TSharedPtr<SChaosVDPlaybackViewport> PlaybackViewportWidget = StaticCastSharedPtr<SChaosVDPlaybackViewport>(WeakThis.Pin());
93 Объявляет — TSharedPtr<FChaosVDPlaybackController> PlaybackController = StaticCastSharedPtr<FChaosVDPlaybackController>(WeakPlaybackController.Pin());
94 Если (!PlaybackViewportWidget || !PlaybackController)
96   Возвращает ECheckBoxState::Undetermined
99 Возвращает PlaybackController->GetActiveTrackInfo()->TrackType == EChaosVDTrackType::Game ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-121086"></a>

## SChaosVDPlaybackViewport::GetViewportWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 193 · function

```
TSharedRef<SEditorViewport> SChaosVDPlaybackViewport::GetViewportWidget()
```

AST · строки 193–196

```
195 Возвращает StaticCastSharedRef<SEditorViewport>(AsShared())
```

<a id="sym-121087"></a>

## SChaosVDPlaybackViewport::GetExtenders

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 198 · function

```
TSharedPtr<FExtender> SChaosVDPlaybackViewport::GetExtenders() const
```

AST · строки 198–201

```
200 Возвращает Extender
```

<a id="sym-121088"></a>

## SChaosVDPlaybackViewport::BindGlobalUICommands

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 203 · function

```
void SChaosVDPlaybackViewport::BindGlobalUICommands()
```

AST · строки 203–267

```
205 Объявляет — const FChaosVDCommands& Commands = FChaosVDCommands::Get();
207 Объявляет — TSharedPtr<SChaosVDMainTab> CVDToolkitHost = StaticCastSharedPtr<SChaosVDMainTab>(EditorModeTools->GetToolkitHost());
208 Объявляет — TSharedPtr<FUICommandList> GlobalUICommandsList = CVDToolkitHost ? CVDToolkitHost->GetGlobalUICommandList() : nullptr;
210 Если (!GlobalUICommandsList)
212   Завершает вызов без значения
215 Объявляет — FUIAction PlayPausePlaybackAction;
216 Вызывает PlayPausePlaybackAction.ExecuteAction.BindSPLambda(SharedThis(this), [WeakThis = AsWeak()]() { if (TSharedPtr<SChaosVDPlaybackViewport> PlaybackViewportWidget = StaticCastSharedPtr<SChaosVDPlaybackViewport>(WeakThis.Pin())) { if (TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackViewportWidget->PlaybackController.Pin()) { if (PlaybackControllerPtr->GetActiveTrackInfo()->bIsPlaying) { PlaybackViewportWidget->HandleFramePlaybackControlInput(EChaosVDPlaybackButtonsID::Pause); } else { PlaybackViewportWidget->HandleFramePlaybackControlInput(EChaosVDPlaybackButtonsID::Play); } } } })
234 Вызывает GlobalUICommandsList->MapAction(Commands.PlayPauseTrack, PlayPausePlaybackAction)
236 Объявляет — FUIAction StopPlaybackAction;
237 Вызывает StopPlaybackAction.ExecuteAction.BindSP(SharedThis(this), &SChaosVDPlaybackViewport::HandleFramePlaybackControlInput, EChaosVDPlaybackButtonsID::Stop)
238 Вызывает GlobalUICommandsList->MapAction(Commands.StopTrack, StopPlaybackAction)
240 Объявляет — FUIAction NextFramePlaybackAction;
241 Вызывает NextFramePlaybackAction.ExecuteAction.BindSP(SharedThis(this), &SChaosVDPlaybackViewport::HandleFramePlaybackControlInput, EChaosVDPlaybackButtonsID::Prev)
242 Вызывает GlobalUICommandsList->MapAction(Commands.PrevFrame, NextFramePlaybackAction)
244 Объявляет — FUIAction PrevFramePlaybackAction;
245 Вызывает PrevFramePlaybackAction.ExecuteAction.BindSP(SharedThis(this), &SChaosVDPlaybackViewport::HandleFramePlaybackControlInput, EChaosVDPlaybackButtonsID::Next)
246 Вызывает GlobalUICommandsList->MapAction(Commands.NextFrame, PrevFramePlaybackAction)
248 Объявляет — FUIAction NexStagePlaybackAction;
249 Вызывает NexStagePlaybackAction.ExecuteAction.BindSP(SharedThis(this), &SChaosVDPlaybackViewport::HandleFrameStagePlaybackControlInput, EChaosVDPlaybackButtonsID::Prev)
250 Вызывает GlobalUICommandsList->MapAction(Commands.PrevStage, NexStagePlaybackAction)
252 Объявляет — FUIAction PrevStagePlaybackAction;
253 Вызывает PrevStagePlaybackAction.ExecuteAction.BindSP(SharedThis(this), &SChaosVDPlaybackViewport::HandleFrameStagePlaybackControlInput, EChaosVDPlaybackButtonsID::Next)
254 Вызывает GlobalUICommandsList->MapAction(Commands.NextStage, PrevStagePlaybackAction)
256 Объявляет — FUIAction DeselectAllAction;
257 Вызывает DeselectAllAction.ExecuteAction.BindSP(SharedThis(this), &SChaosVDPlaybackViewport::DeselectAll)
258 Вызывает GlobalUICommandsList->MapAction(Commands.DeselectAll, DeselectAllAction)
260 Объявляет — FUIAction HideSelectedAction;
261 Вызывает HideSelectedAction.ExecuteAction.BindSP(SharedThis(this), &SChaosVDPlaybackViewport::HideSelected)
262 Вызывает GlobalUICommandsList->MapAction(Commands.HideSelected, HideSelectedAction)
264 Объявляет — FUIAction ShowAllAction;
265 Вызывает ShowAllAction.ExecuteAction.BindSP(SharedThis(this), &SChaosVDPlaybackViewport::ShowAll)
266 Вызывает GlobalUICommandsList->MapAction(Commands.ShowAll, ShowAllAction)
```

<a id="sym-121089"></a>

## SChaosVDPlaybackViewport::BindGlobalUICommands::__anon5d73a5270302

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 217 · function

```
SChaosVDPlaybackViewport::BindGlobalUICommands::__anon5d73a5270302()
```

Лямбда AST · строки 217–232

```
216 Захват лямбды — [WeakThis = AsWeak()]
218 Если (TSharedPtr<SChaosVDPlaybackViewport> PlaybackViewportWidget = StaticCastSharedPtr<SChaosVDPlaybackViewport>(WeakThis.Pin()))
220   Если (TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackViewportWidget->PlaybackController.Pin())
222     Если (PlaybackControllerPtr->GetActiveTrackInfo()->bIsPlaying)
224       Вызывает PlaybackViewportWidget->HandleFramePlaybackControlInput(EChaosVDPlaybackButtonsID::Pause)
226     Иначе
228       Вызывает PlaybackViewportWidget->HandleFramePlaybackControlInput(EChaosVDPlaybackButtonsID::Play)
```

<a id="sym-121090"></a>

## SChaosVDPlaybackViewport::UnBindEditorViewportUnsupportedCommands

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 269 · function

```
void SChaosVDPlaybackViewport::UnBindEditorViewportUnsupportedCommands()
```

AST · строки 269–297

```
271 Объявляет — const FEditorViewportCommands& DefaultViewportCommands = FEditorViewportCommands::Get();
273 Если (!CommandList)
275   Завершает вызов без значения
278 Вызывает CommandList->UnmapAction(DefaultViewportCommands.ToggleRealTime)
279 Вызывает CommandList->UnmapAction(DefaultViewportCommands.ToggleStats)
280 Вызывает CommandList->UnmapAction(DefaultViewportCommands.ToggleFPS)
281 Вызывает CommandList->UnmapAction(DefaultViewportCommands.ScreenCaptureForProjectThumbnail)
282 Вызывает CommandList->UnmapAction(DefaultViewportCommands.RelativeCoordinateSystem_World)
283 Вызывает CommandList->UnmapAction(DefaultViewportCommands.RelativeCoordinateSystem_Local)
284 Вызывает CommandList->UnmapAction(DefaultViewportCommands.CycleTransformGizmoCoordSystem)
285 Вызывает CommandList->UnmapAction(DefaultViewportCommands.ToggleInGameExposure)
286 Вызывает CommandList->UnmapAction(DefaultViewportCommands.ToggleAutoExposure)
287 Вызывает CommandList->UnmapAction(DefaultViewportCommands.ToggleInViewportContextMenu)
288 Вызывает CommandList->UnmapAction(DefaultViewportCommands.ToggleOverrideViewportScreenPercentage)
289 Вызывает CommandList->UnmapAction(DefaultViewportCommands.OpenEditorPerformanceProjectSettings)
290 Вызывает CommandList->UnmapAction(DefaultViewportCommands.OpenEditorPerformanceEditorPreferences)
291 Вызывает CommandList->UnmapAction(DefaultViewportCommands.DetailLightingMode)
292 Вызывает CommandList->UnmapAction(DefaultViewportCommands.LightingOnlyMode)
293 Вызывает CommandList->UnmapAction(DefaultViewportCommands.LightComplexityMode)
294 Вызывает CommandList->UnmapAction(DefaultViewportCommands.ShaderComplexityMode)
295 Вызывает CommandList->UnmapAction(DefaultViewportCommands.QuadOverdrawMode)
296 Вызывает CommandList->UnmapAction(DefaultViewportCommands.LightmapDensityMode)
```

<a id="sym-121091"></a>

## SChaosVDPlaybackViewport::BindCommands

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 299 · function

```
void SChaosVDPlaybackViewport::BindCommands()
```

AST · строки 299–339

```
301 Вызывает SEditorViewport::BindCommands()
303 Вызывает UnBindEditorViewportUnsupportedCommands()
305 Объявляет — const FChaosVDCommands& Commands = FChaosVDCommands::Get();
307 Если (ensure(Client))
309   Объявляет — const TSharedRef<FChaosVDPlaybackViewportClient> ViewportClientRef = StaticCastSharedRef<FChaosVDPlaybackViewportClient>(Client.ToSharedRef());
310   Объявляет — FUIAction ToggleObjectTrackingAction;
311   Вызывает ToggleObjectTrackingAction.ExecuteAction.BindSP(ViewportClientRef, &FChaosVDPlaybackViewportClient::ToggleObjectTrackingIfSelected)
312   Вызывает ToggleObjectTrackingAction.GetActionCheckState.BindLambda([WeakViewportClient = ViewportClientRef.ToWeakPtr()]() { TSharedPtr<const FChaosVDPlaybackViewportClient> ViewportPtr = WeakViewportClient.Pin(); return ViewportPtr.IsValid() && ViewportPtr->IsAutoTrackingSelectedObject() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
317   Вызывает CommandList->MapAction(Commands.ToggleFollowSelectedObject, ToggleObjectTrackingAction)
319   Объявляет — FUIAction ToggleOverrideFrameRateAction;
320   Вызывает ToggleOverrideFrameRateAction.ExecuteAction.BindSP(SharedThis(this), &SChaosVDPlaybackViewport::ToggleUseFrameRateOverride)
321   Вызывает ToggleOverrideFrameRateAction.GetActionCheckState.BindLambda([WeakThis = AsWeak()]() { TSharedPtr<const SChaosVDPlaybackViewport> ViewportPtr = StaticCastSharedPtr<const SChaosVDPlaybackViewport>(WeakThis.Pin()); return ViewportPtr.IsValid() && ViewportPtr->IsUsingFrameRateOverride() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
326   Вызывает CommandList->MapAction(Commands.OverridePlaybackFrameRate, ToggleOverrideFrameRateAction)
328   Объявляет — FUIAction ToggleTranslucentGeometrySelectionAction;
329   Вызывает ToggleTranslucentGeometrySelectionAction.ExecuteAction.BindSP(ViewportClientRef, &FChaosVDPlaybackViewportClient::ToggleCanSelectTranslucentGeometry)
330   Вызывает ToggleTranslucentGeometrySelectionAction.GetActionCheckState.BindLambda([WeakViewportClient = ViewportClientRef.ToWeakPtr()]() { TSharedPtr<const FChaosVDPlaybackViewportClient> ViewportPtr = WeakViewportClient.Pin(); return ViewportPtr.IsValid() && ViewportPtr->GetCanSelectTranslucentGeometry() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
335   Вызывает CommandList->MapAction(Commands.AllowTranslucentSelection, ToggleTranslucentGeometrySelectionAction)
338 Вызывает BindGlobalUICommands()
```

<a id="sym-121092"></a>

## SChaosVDPlaybackViewport::BindCommands::__anon5d73a5270402

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 313 · function

```
SChaosVDPlaybackViewport::BindCommands::__anon5d73a5270402()
```

Лямбда AST · строки 313–316

```
312 Захват лямбды — [WeakViewportClient = ViewportClientRef.ToWeakPtr()]
314 Объявляет — TSharedPtr<const FChaosVDPlaybackViewportClient> ViewportPtr = WeakViewportClient.Pin();
315 Возвращает ViewportPtr.IsValid() && ViewportPtr->IsAutoTrackingSelectedObject() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-121093"></a>

## SChaosVDPlaybackViewport::BindCommands::__anon5d73a5270502

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 322 · function

```
SChaosVDPlaybackViewport::BindCommands::__anon5d73a5270502()
```

Лямбда AST · строки 322–325

```
321 Захват лямбды — [WeakThis = AsWeak()]
323 Объявляет — TSharedPtr<const SChaosVDPlaybackViewport> ViewportPtr = StaticCastSharedPtr<const SChaosVDPlaybackViewport>(WeakThis.Pin());
324 Возвращает ViewportPtr.IsValid() && ViewportPtr->IsUsingFrameRateOverride() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-121094"></a>

## SChaosVDPlaybackViewport::BindCommands::__anon5d73a5270602

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 331 · function

```
SChaosVDPlaybackViewport::BindCommands::__anon5d73a5270602()
```

Лямбда AST · строки 331–334

```
330 Захват лямбды — [WeakViewportClient = ViewportClientRef.ToWeakPtr()]
332 Объявляет — TSharedPtr<const FChaosVDPlaybackViewportClient> ViewportPtr = WeakViewportClient.Pin();
333 Возвращает ViewportPtr.IsValid() && ViewportPtr->GetCanSelectTranslucentGeometry() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-121095"></a>

## SChaosVDPlaybackViewport::GetTransformToolbarVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 341 · function

```
EVisibility SChaosVDPlaybackViewport::GetTransformToolbarVisibility() const
```

AST · строки 341–346

```
345 Возвращает EVisibility::Visible
```

<a id="sym-121096"></a>

## SChaosVDPlaybackViewport::GoToLocation

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 348 · function

```
void SChaosVDPlaybackViewport::GoToLocation(const FVector & InLocation) const
```

AST · строки 348–354

```
350 Если (PlaybackViewportClient)
352   Вызывает PlaybackViewportClient->GoToLocation(InLocation)
```

<a id="sym-121097"></a>

## SChaosVDPlaybackViewport::ToggleUseFrameRateOverride

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 356 · function

```
void SChaosVDPlaybackViewport::ToggleUseFrameRateOverride()
```

AST · строки 356–362

```
358 Если (TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
360   Вызывает PlaybackControllerPtr->ToggleUseFrameRateOverride()
```

<a id="sym-121098"></a>

## SChaosVDPlaybackViewport::IsUsingFrameRateOverride

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 364 · function

```
bool SChaosVDPlaybackViewport::IsUsingFrameRateOverride() const
```

AST · строки 364–372

```
366 Если (TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
368   Возвращает PlaybackControllerPtr->IsUsingFrameRateOverride()
371 Возвращает false
```

<a id="sym-121099"></a>

## SChaosVDPlaybackViewport::GetCurrentTargetFrameRateOverride

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 374 · function

```
int32 SChaosVDPlaybackViewport::GetCurrentTargetFrameRateOverride() const
```

AST · строки 374–378

```
376 Объявляет — TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin();
377 Возвращает PlaybackControllerPtr ? PlaybackControllerPtr->GetFrameRateOverride() : FChaosVDPlaybackController::InvalidFrameRateOverride
```

<a id="sym-121100"></a>

## SChaosVDPlaybackViewport::SetCurrentTargetFrameRateOverride

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 380 · function

```
void SChaosVDPlaybackViewport::SetCurrentTargetFrameRateOverride(int32 NewTarget)
```

AST · строки 380–386

```
382 Если (TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
384   Вызывает PlaybackControllerPtr->SetFrameRateOverride(static_cast<float>(NewTarget))
```

<a id="sym-121101"></a>

## SChaosVDPlaybackViewport::ExecuteExternalViewportInvalidateRequest

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 388 · function

```
void SChaosVDPlaybackViewport::ExecuteExternalViewportInvalidateRequest()
```

Передаёт управление ExternalViewportInvalidationRequestHandler.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 388–391

```
390 Вызывает ExternalViewportInvalidationRequestHandler.Broadcast()
```

<a id="sym-121102"></a>

## SChaosVDPlaybackViewport::OnFocusViewportToSelection

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 393 · function

```
void SChaosVDPlaybackViewport::OnFocusViewportToSelection()
```

Передаёт управление PlaybackViewportClient->FocusOnSelectedObject без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 393–396

```
395 Вызывает PlaybackViewportClient->FocusOnSelectedObject()
```

<a id="sym-121103"></a>

## SChaosVDPlaybackViewport::AddViewportOverlayWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 398 · function

```
void SChaosVDPlaybackViewport::AddViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder)
```

AST · строки 398–407

```
400 Если (ViewportOverlay)
402   Операция — ViewportOverlay->AddSlot(ZOrder) [ InOverlaidWidget ]
```

<a id="sym-121104"></a>

## SChaosVDPlaybackViewport::PopulateViewportOverlays

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 409 · function

```
void SChaosVDPlaybackViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

AST · строки 409–417

```
411 Вызывает SEditorViewport::PopulateViewportOverlays(Overlay)
413 Операция — Overlay->AddSlot(0) [ SNew(Chaos::VD::SStreamingStatus) ]
```

<a id="sym-121105"></a>

## SChaosVDPlaybackViewport::OnDragOver

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 419 · function

```
FReply SChaosVDPlaybackViewport::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 419–446

```
421 Объявляет — TSharedPtr<SChaosVDMainTab> AsCVDToolkitHost = StaticCastSharedPtr<SChaosVDMainTab>(EditorModeTools->GetToolkitHost());
422 Если (!AsCVDToolkitHost)
424   Возвращает SEditorViewport::OnDragOver(MyGeometry, DragDropEvent)
427 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
428 Если (const bool bValidOperation = Operation.IsValid() && Operation->IsOfType<FExternalDragOperation>())
430   Объявляет — const TSharedPtr<FExternalDragOperation> AsExternalDragOperation = StaticCastSharedPtr<FExternalDragOperation>(Operation);
431   Если (AsExternalDragOperation->HasFiles())
433     Перебор — for (const FString& DraggedFile : AsExternalDragOperation->GetFiles())
435       Если (!AsCVDToolkitHost->IsSupportedFile(DraggedFile))
437         Возвращает SEditorViewport::OnDragOver(MyGeometry, DragDropEvent)
441     Возвращает FReply::Handled()
445 Возвращает SEditorViewport::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-121106"></a>

## SChaosVDPlaybackViewport::OnDrop

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 448 · function

```
FReply SChaosVDPlaybackViewport::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 448–468

```
450 Объявляет — TSharedPtr<SChaosVDMainTab> AsCVDToolkitHost = StaticCastSharedPtr<SChaosVDMainTab>(EditorModeTools->GetToolkitHost());
451 Если (!AsCVDToolkitHost)
453   Возвращает SEditorViewport::OnDrop(MyGeometry, DragDropEvent)
456 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
457 Если (const bool bValidOperation = Operation.IsValid() && Operation->IsOfType<FExternalDragOperation>())
459   Объявляет — const TSharedPtr<FExternalDragOperation> AsExternalDragOperation = StaticCastSharedPtr<FExternalDragOperation>(Operation);
460   Если (AsExternalDragOperation->HasFiles())
462     Вызывает AsCVDToolkitHost->LoadCVDFiles(AsExternalDragOperation->GetFiles(), EChaosVDLoadRecordedDataMode::SingleSource)
463     Возвращает FReply::Handled()
467 Возвращает SEditorViewport::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-121107"></a>

## SChaosVDPlaybackViewport::GetTrackSelectorKeyVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 470 · function

```
EVisibility SChaosVDPlaybackViewport::GetTrackSelectorKeyVisibility() const
```

AST · строки 470–478

```
472 Если (TSharedPtr<SChaosVDMainTab> CVDToolkitHost = StaticCastSharedPtr<SChaosVDMainTab>(EditorModeTools->GetToolkitHost()))
474   Возвращает CVDToolkitHost->ShouldShowTracksKeyShortcuts() ? EVisibility::Visible : EVisibility::Collapsed
477 Возвращает EVisibility::Collapsed
```

<a id="sym-121108"></a>

## SChaosVDPlaybackViewport::MakeEditorViewportClient

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 480 · function

```
TSharedRef<FEditorViewportClient> SChaosVDPlaybackViewport::MakeEditorViewportClient()
```

AST · строки 480–500

```
482 Объявляет — TSharedPtr<FChaosVDPlaybackViewportClient> NewViewport = MakeShared<FChaosVDPlaybackViewportClient>(EditorModeTools, GetViewportWidget());
484 Вызывает NewViewport->SetAllowCinematicControl(false)
486 Записывает в NewViewport->bSetListenerPosition значение false
487 Записывает в NewViewport->EngineShowFlags значение FEngineShowFlags(ESFIM_Editor)
488 Записывает в NewViewport->LastEngineShowFlags значение FEngineShowFlags(ESFIM_Editor)
489 Записывает в NewViewport->ViewportType значение LVT_Perspective
490 Записывает в NewViewport->bDrawAxes значение true
491 Записывает в NewViewport->bDisableInput значение false
492 Вызывает NewViewport->VisibilityDelegate.BindLambda([] {return true; })
494 Вызывает NewViewport->EngineShowFlags.DisableAdvancedFeatures()
495 Вызывает NewViewport->EngineShowFlags.SetSelectionOutline(true)
496 Вызывает NewViewport->EngineShowFlags.SetSnap(false)
497 Вызывает NewViewport->EngineShowFlags.SetBillboardSprites(true)
499 Возвращает StaticCastSharedRef<FEditorViewportClient>(NewViewport.ToSharedRef())
```

<a id="sym-121109"></a>

## SChaosVDPlaybackViewport::MakeEditorViewportClient::__anon5d73a5270702

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 492 · function

```
SChaosVDPlaybackViewport::MakeEditorViewportClient::__anon5d73a5270702
```

Лямбда AST · строки 492–492

```
492 Захват лямбды — []
492 Возвращает true
```

<a id="sym-121110"></a>

## SChaosVDPlaybackViewport::BuildViewportToolbar

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 502 · function

```
TSharedPtr<SWidget> SChaosVDPlaybackViewport::BuildViewportToolbar()
```

AST · строки 502–547

```
504 Объявляет — const FName ToolbarName = "ChaosVDViewportToolbarBase";
506 Если (!UToolMenus::Get()->IsMenuRegistered(ToolbarName))
508   Объявляет — UToolMenu* Toolbar = UToolMenus::Get()->RegisterMenu(ToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
509   Записывает в Toolbar->StyleName значение "ViewportToolbar"
512   Объявляет — FToolMenuSection& LeftSection = Toolbar->AddSection("Left");
513   Вызывает LeftSection.AddEntry(Chaos::VisualDebugger::Menus::CreateSettingsSubmenu())
517   Объявляет — FToolMenuSection& RightSection = Toolbar->AddSection("Right");
518   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
520   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu(UE::UnrealEd::FViewportCameraMenuOptions().ShowAll()))
521   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
522   Вызывает RightSection.AddEntry(Chaos::VisualDebugger::Menus::CreateShowSubmenu())
526 Объявляет — FToolMenuContext Context;
528 Объявляет — UUnrealEdViewportToolbarContext* ViewportContext = UE::UnrealEd::CreateViewportToolbarDefaultContext(SharedThis(this));
529 Вызывает ViewportContext->IsViewModeSupported.BindLambda([](EViewModeIndex ViewMode) { switch (ViewMode) { case VMI_Lit: case VMI_Unlit: case VMI_BrushWireframe: return true; default: return false; } })
542 Вызывает Context.AddObject(ViewportContext)
543 Вызывает Context.AppendCommandList(GetCommandList())
546 Возвращает UToolMenus::Get()->GenerateWidget(ToolbarName, Context)
```

<a id="sym-121111"></a>

## SChaosVDPlaybackViewport::BuildViewportToolbar::__anon5d73a5270802

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 530 · function

```
SChaosVDPlaybackViewport::BuildViewportToolbar::__anon5d73a5270802(EViewModeIndex ViewMode)
```

Лямбда AST · строки 530–540

```
529 Захват лямбды — []
531 Выбор ветви — switch (ViewMode)
533   Ветка VMI_Lit
534   Ветка VMI_Unlit
535   Ветка VMI_BrushWireframe
536     Возвращает true
537   Ветка default
538     Возвращает false
```

<a id="sym-121112"></a>

## SChaosVDPlaybackViewport::HandlePlaybackControllerDataUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 549 · function

```
void SChaosVDPlaybackViewport::HandlePlaybackControllerDataUpdated(TWeakPtr<FChaosVDPlaybackController> InController)
```

AST · строки 549–557

```
551 Если (PlaybackController != InController)
553   Вызывает RegisterNewController(InController)
556 Записывает в PlaybackViewportClient->bNeedsRedraw значение true
```

<a id="sym-121113"></a>

## SChaosVDPlaybackViewport::HandlePostSelectionChange

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 559 · function

```
void SChaosVDPlaybackViewport::HandlePostSelectionChange(const UTypedElementSelectionSet * ChangesSelectionSet)
```

Выполняет присваивание PlaybackViewportClient->bNeedsRedraw из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 559–562

```
561 Записывает в PlaybackViewportClient->bNeedsRedraw значение true
```

<a id="sym-121114"></a>

## SChaosVDPlaybackViewport::HandleFramePlaybackControlInput

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 564 · function

```
void SChaosVDPlaybackViewport::HandleFramePlaybackControlInput(EChaosVDPlaybackButtonsID ButtonID)
```

AST · строки 564–570

```
566 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
568   Вызывает PlaybackControllerPtr->HandleFramePlaybackControlInput(ButtonID, PlaybackControllerPtr->GetActiveTrackInfo(), GetInstigatorID())
```

<a id="sym-121115"></a>

## SChaosVDPlaybackViewport::HandleFrameStagePlaybackControlInput

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 572 · function

```
void SChaosVDPlaybackViewport::HandleFrameStagePlaybackControlInput(EChaosVDPlaybackButtonsID ButtonID)
```

AST · строки 572–581

```
574 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
576   Если (PlaybackControllerPtr->GetActiveTrackInfo()->TrackType == EChaosVDTrackType::Solver)
578     Вызывает PlaybackControllerPtr->HandleFrameStagePlaybackControlInput(ButtonID, PlaybackControllerPtr->GetActiveTrackInfo(), GetInstigatorID())
```

<a id="sym-121116"></a>

## SChaosVDPlaybackViewport::DeselectAll

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 583 · function

```
void SChaosVDPlaybackViewport::DeselectAll() const
```

AST · строки 583–601

```
585 Объявляет — const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin();
586 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = PlaybackControllerPtr ? PlaybackControllerPtr->GetControllerScene().Pin() : nullptr;
587 Если (!ScenePtr)
589   Завершает вызов без значения
592 Если (UTypedElementSelectionSet* SelectionSet = ScenePtr->GetElementSelectionSet())
594   Вызывает SelectionSet->ClearSelection(FTypedElementSelectionOptions())
597 Если (const TSharedPtr<FChaosVDSolverDataSelection> SolverDataSelection = ScenePtr->GetSolverDataSelectionObject().Pin())
599   Вызывает SolverDataSelection->SelectData(nullptr)
```

<a id="sym-121117"></a>

## SChaosVDPlaybackViewport::HideSelected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 603 · function

```
void SChaosVDPlaybackViewport::HideSelected() const
```

AST · строки 603–626

```
605 Если (UTypedElementSelectionSet* SelectionSet = EditorModeTools->GetEditorSelectionSet())
608   Объявляет — constexpr int32 MaxElements = 1;
609   Объявляет — TArray<FTypedElementHandle, TInlineAllocator<MaxElements>> TypedElementHandles;
610   Вызывает SelectionSet->GetSelectedElementHandles(TypedElementHandles, UChaosVDSelectionInterface::StaticClass())
612   Если (TypedElementHandles.Num() > 0)
614     Объявляет — FTypedElementHandle& SelectionHandle = TypedElementHandles[0];
615     Объявляет — using namespace Chaos::VD::TypedElementDataUtil;
616     Если (FChaosVDSceneParticle* Particle = GetStructDataFromTypedElementHandle<FChaosVDSceneParticle>(SelectionHandle))
618       Вызывает Particle->HideImmediate(EChaosVDHideParticleFlags::HiddenBySceneOutliner)
620     Иначе
620       Если (AChaosVDSolverInfoActor* SolverInfoActor = Cast<AChaosVDSolverInfoActor>(ActorElementDataUtil::GetActorFromHandle(SelectionHandle)))
622         Вызывает SolverInfoActor->SetIsTemporarilyHiddenInEditor(true)
```

<a id="sym-121118"></a>

## SChaosVDPlaybackViewport::ShowAll

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 628 · function

```
void SChaosVDPlaybackViewport::ShowAll() const
```

AST · строки 628–650

```
630 Объявляет — const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin();
631 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = PlaybackControllerPtr ? PlaybackControllerPtr->GetControllerScene().Pin() : nullptr;
632 Если (!ScenePtr)
634   Завершает вызов без значения
637 Объявляет — const FChaosVDSolverInfoByIDMap& SolverInfoActorsByID = ScenePtr->GetSolverInfoActorsMap();
638 Перебор — for (const TPair<int32, AChaosVDSolverInfoActor*>& SolverInfoWithID : SolverInfoActorsByID)
640   Если (SolverInfoWithID.Value)
646     Вызывает SolverInfoWithID.Value->SetIsTemporarilyHiddenInEditor(true)
647     Вызывает SolverInfoWithID.Value->SetIsTemporarilyHiddenInEditor(false)
```

<a id="sym-121119"></a>

## SChaosVDPlaybackViewport::OnPlaybackSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 652 · function

```
void SChaosVDPlaybackViewport::OnPlaybackSceneUpdated()
```

Передаёт управление PlaybackViewportClient->HandleCVDSceneUpdated без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 652–655

```
654 Вызывает PlaybackViewportClient->HandleCVDSceneUpdated()
```

<a id="sym-121120"></a>

## SChaosVDPlaybackViewport::OnSolverVisibilityUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 657 · function

```
void SChaosVDPlaybackViewport::OnSolverVisibilityUpdated(int32 SolverID,bool bNewVisibility)
```

Передаёт управление PlaybackViewportClient->HandleCVDSceneUpdated без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 657–660

```
659 Вызывает PlaybackViewportClient->HandleCVDSceneUpdated()
```

<a id="sym-121121"></a>

## SChaosVDPlaybackViewport::BindToSceneUpdateEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 662 · function

```
void SChaosVDPlaybackViewport::BindToSceneUpdateEvents()
```

AST · строки 662–672

```
664 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
666   Если (TSharedPtr<FChaosVDScene> ScenePtr = PlaybackControllerPtr->GetControllerScene().Pin())
668     Вызывает ScenePtr->OnSceneUpdated().AddSP(this, &SChaosVDPlaybackViewport::OnPlaybackSceneUpdated)
669     Вызывает ScenePtr->OnSolverVisibilityUpdated().AddSP(this, &SChaosVDPlaybackViewport::OnSolverVisibilityUpdated)
```

<a id="sym-121122"></a>

## SChaosVDPlaybackViewport::UnbindFromSceneUpdateEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 674 · function

```
void SChaosVDPlaybackViewport::UnbindFromSceneUpdateEvents()
```

AST · строки 674–684

```
676 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
678   Если (TSharedPtr<FChaosVDScene> ScenePtr = PlaybackControllerPtr->GetControllerScene().Pin())
680     Вызывает ScenePtr->OnSceneUpdated().RemoveAll(this)
681     Вызывает ScenePtr->OnSolverVisibilityUpdated().RemoveAll(this)
```

<a id="sym-121123"></a>

## SChaosVDPlaybackViewport::RegisterNewController

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 686 · function

```
void SChaosVDPlaybackViewport::RegisterNewController(TWeakPtr<FChaosVDPlaybackController> NewController)
```

AST · строки 686–696

```
688 Если (PlaybackController != NewController)
690   Вызывает UnbindFromSceneUpdateEvents()
692   Вызывает FChaosVDPlaybackControllerObserver::RegisterNewController(NewController)
694   Вызывает BindToSceneUpdateEvents()
```

<a id="sym-121124"></a>

## SChaosVDPlaybackViewport::HandleExternalViewportInvalidateRequest

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.cpp, строка 698 · function

```
void SChaosVDPlaybackViewport::HandleExternalViewportInvalidateRequest()
```

AST · строки 698–704

```
700 Если (PlaybackViewportClient)
702   Вызывает PlaybackViewportClient->Invalidate()
```

<a id="sym-121125"></a>

## SChaosVDPlaybackViewport::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 32 · function

```
SChaosVDPlaybackViewport::SLATE_BEGIN_ARGS(SChaosVDPlaybackViewport)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-121126"></a>

## SChaosVDPlaybackViewport::~SChaosVDPlaybackViewport

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 35 · prototype

```
SLATE_END_ARGS () SChaosVDPlaybackViewport::~SChaosVDPlaybackViewport()
```

Реализация для этой записи пока не установлена.

<a id="sym-121127"></a>

## SChaosVDPlaybackViewport::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 37 · prototype

```
void SChaosVDPlaybackViewport::Construct(const FArguments & InArgs,TWeakPtr<FChaosVDScene> InScene,TWeakPtr<FChaosVDPlaybackController> InPlaybackController,TSharedPtr<FEditorModeTools> InEditorModeTools)
```

[Разбор связанной реализации](symbols-0122.md#sym-121083)

<a id="sym-121128"></a>

## SChaosVDPlaybackViewport::GetViewportWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 40 · prototype

```
TSharedRef<SEditorViewport> SChaosVDPlaybackViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0122.md#sym-121086)

Комментарий исходника

```
BEING ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-121129"></a>

## SChaosVDPlaybackViewport::GetExtenders

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 41 · prototype

```
TSharedPtr<FExtender> SChaosVDPlaybackViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121087)

<a id="sym-121130"></a>

## SChaosVDPlaybackViewport::OnFloatingButtonClicked

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 42 · function

```
void SChaosVDPlaybackViewport::OnFloatingButtonClicked()
```

Границы Ctags · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-121131"></a>

## SChaosVDPlaybackViewport::BindCommands

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 45 · prototype

```
void SChaosVDPlaybackViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0122.md#sym-121091)

<a id="sym-121132"></a>

## SChaosVDPlaybackViewport::BindGlobalUICommands

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 47 · prototype

```
void SChaosVDPlaybackViewport::BindGlobalUICommands()
```

[Разбор связанной реализации](symbols-0122.md#sym-121088)

<a id="sym-121133"></a>

## SChaosVDPlaybackViewport::UnBindEditorViewportUnsupportedCommands

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 49 · prototype

```
void SChaosVDPlaybackViewport::UnBindEditorViewportUnsupportedCommands()
```

[Разбор связанной реализации](symbols-0122.md#sym-121090)

<a id="sym-121134"></a>

## SChaosVDPlaybackViewport::GetTransformToolbarVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 51 · prototype

```
EVisibility SChaosVDPlaybackViewport::GetTransformToolbarVisibility() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121095)

<a id="sym-121135"></a>

## SChaosVDPlaybackViewport::GoToLocation

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 53 · prototype

```
void SChaosVDPlaybackViewport::GoToLocation(const FVector & InLocation) const
```

[Разбор связанной реализации](symbols-0122.md#sym-121096)

<a id="sym-121136"></a>

## SChaosVDPlaybackViewport::ToggleUseFrameRateOverride

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 55 · prototype

```
void SChaosVDPlaybackViewport::ToggleUseFrameRateOverride()
```

[Разбор связанной реализации](symbols-0122.md#sym-121097)

<a id="sym-121137"></a>

## SChaosVDPlaybackViewport::IsUsingFrameRateOverride

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 56 · prototype

```
bool SChaosVDPlaybackViewport::IsUsingFrameRateOverride() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121098)

<a id="sym-121138"></a>

## SChaosVDPlaybackViewport::GetCurrentTargetFrameRateOverride

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 58 · prototype

```
int32 SChaosVDPlaybackViewport::GetCurrentTargetFrameRateOverride() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121099)

<a id="sym-121139"></a>

## SChaosVDPlaybackViewport::SetCurrentTargetFrameRateOverride

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 60 · prototype

```
void SChaosVDPlaybackViewport::SetCurrentTargetFrameRateOverride(int32 NewTarget)
```

[Разбор связанной реализации](symbols-0122.md#sym-121100)

<a id="sym-121140"></a>

## SChaosVDPlaybackViewport::GetCVDScene

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 62 · function

```
TWeakPtr<FChaosVDScene> SChaosVDPlaybackViewport::GetCVDScene()
```

AST · строки 62–62

```
62 Возвращает CVDSceneWeakPtr
```

<a id="sym-121141"></a>

## SChaosVDPlaybackViewport::ExecuteExternalViewportInvalidateRequest

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 64 · prototype

```
void SChaosVDPlaybackViewport::ExecuteExternalViewportInvalidateRequest()
```

[Разбор связанной реализации](symbols-0122.md#sym-121101)

<a id="sym-121142"></a>

## SChaosVDPlaybackViewport::OnFocusViewportToSelection

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 66 · prototype

```
void SChaosVDPlaybackViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0122.md#sym-121102)

<a id="sym-121143"></a>

## SChaosVDPlaybackViewport::AddViewportOverlayWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 68 · prototype

```
void SChaosVDPlaybackViewport::AddViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder)
```

[Разбор связанной реализации](symbols-0122.md#sym-121103)

<a id="sym-121144"></a>

## SChaosVDPlaybackViewport::PopulateViewportOverlays

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 72 · prototype

```
void SChaosVDPlaybackViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-0122.md#sym-121104)

<a id="sym-121145"></a>

## SChaosVDPlaybackViewport::OnDragOver

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 74 · prototype

```
FReply SChaosVDPlaybackViewport::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0122.md#sym-121105)

<a id="sym-121146"></a>

## SChaosVDPlaybackViewport::OnDrop

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 75 · prototype

```
FReply SChaosVDPlaybackViewport::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0122.md#sym-121106)

<a id="sym-121147"></a>

## SChaosVDPlaybackViewport::GetTrackSelectorKeyVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 77 · prototype

```
EVisibility SChaosVDPlaybackViewport::GetTrackSelectorKeyVisibility() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121107)

<a id="sym-121148"></a>

## SChaosVDPlaybackViewport::MakeEditorViewportClient

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 79 · prototype

```
TSharedRef<FEditorViewportClient> SChaosVDPlaybackViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0122.md#sym-121108)

<a id="sym-121149"></a>

## SChaosVDPlaybackViewport::BuildViewportToolbar

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 81 · prototype

```
TSharedPtr<SWidget> SChaosVDPlaybackViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0122.md#sym-121110)

<a id="sym-121150"></a>

## SChaosVDPlaybackViewport::RegisterNewController

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 83 · prototype

```
void SChaosVDPlaybackViewport::RegisterNewController(TWeakPtr<FChaosVDPlaybackController> NewController)
```

[Разбор связанной реализации](symbols-0122.md#sym-121123)

<a id="sym-121151"></a>

## SChaosVDPlaybackViewport::HandlePlaybackControllerDataUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 84 · prototype

```
void SChaosVDPlaybackViewport::HandlePlaybackControllerDataUpdated(TWeakPtr<FChaosVDPlaybackController> InController)
```

[Разбор связанной реализации](symbols-0122.md#sym-121112)

<a id="sym-121152"></a>

## SChaosVDPlaybackViewport::HandlePostSelectionChange

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 85 · prototype

```
void SChaosVDPlaybackViewport::HandlePostSelectionChange(const UTypedElementSelectionSet * ChangesSelectionSet)
```

[Разбор связанной реализации](symbols-0122.md#sym-121113)

<a id="sym-121153"></a>

## SChaosVDPlaybackViewport::HandleFramePlaybackControlInput

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 87 · prototype

```
void SChaosVDPlaybackViewport::HandleFramePlaybackControlInput(EChaosVDPlaybackButtonsID ButtonID)
```

[Разбор связанной реализации](symbols-0122.md#sym-121114)

<a id="sym-121154"></a>

## SChaosVDPlaybackViewport::HandleFrameStagePlaybackControlInput

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 88 · prototype

```
void SChaosVDPlaybackViewport::HandleFrameStagePlaybackControlInput(EChaosVDPlaybackButtonsID ButtonID)
```

[Разбор связанной реализации](symbols-0122.md#sym-121115)

<a id="sym-121155"></a>

## SChaosVDPlaybackViewport::DeselectAll

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 90 · prototype

```
void SChaosVDPlaybackViewport::DeselectAll() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121116)

<a id="sym-121156"></a>

## SChaosVDPlaybackViewport::HideSelected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 91 · prototype

```
void SChaosVDPlaybackViewport::HideSelected() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121117)

<a id="sym-121157"></a>

## SChaosVDPlaybackViewport::ShowAll

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 92 · prototype

```
void SChaosVDPlaybackViewport::ShowAll() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121118)

<a id="sym-121158"></a>

## SChaosVDPlaybackViewport::OnPlaybackSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 94 · prototype

```
void SChaosVDPlaybackViewport::OnPlaybackSceneUpdated()
```

[Разбор связанной реализации](symbols-0122.md#sym-121119)

<a id="sym-121159"></a>

## SChaosVDPlaybackViewport::OnSolverVisibilityUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 95 · prototype

```
void SChaosVDPlaybackViewport::OnSolverVisibilityUpdated(int32 SolverID,bool bNewVisibility)
```

[Разбор связанной реализации](symbols-0122.md#sym-121120)

<a id="sym-121160"></a>

## SChaosVDPlaybackViewport::BindToSceneUpdateEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 96 · prototype

```
void SChaosVDPlaybackViewport::BindToSceneUpdateEvents()
```

[Разбор связанной реализации](symbols-0122.md#sym-121121)

<a id="sym-121161"></a>

## SChaosVDPlaybackViewport::UnbindFromSceneUpdateEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 97 · prototype

```
void SChaosVDPlaybackViewport::UnbindFromSceneUpdateEvents()
```

[Разбор связанной реализации](symbols-0122.md#sym-121122)

<a id="sym-121162"></a>

## SChaosVDPlaybackViewport::HandleExternalViewportInvalidateRequest

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 99 · prototype

```
void SChaosVDPlaybackViewport::HandleExternalViewportInvalidateRequest()
```

[Разбор связанной реализации](symbols-0122.md#sym-121124)

<a id="sym-121163"></a>

## SChaosVDPlaybackViewport::DECLARE_MULTICAST_DELEGATE

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDPlaybackViewport.h, строка 113 · prototype

```
SChaosVDPlaybackViewport::DECLARE_MULTICAST_DELEGATE(FChaosVDViewportInvalidationRequestHandler)
```

Явное объявление · строки 113–113

```
Объявляет многоадресный делегат. Аргументы объявления — (FChaosVDViewportInvalidationRequestHandler). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-121164"></a>

## FChaosVDBasicLogFilterExpressionContext::TestBasicStringExpression

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 24 · function

```
bool FChaosVDBasicLogFilterExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 24–29

```
26 Возвращает TextFilterUtils::TestBasicStringExpression(LogEntry->Message, InValue, InTextComparisonMode) || TextFilterUtils::TestBasicStringExpression(LogEntry->Category, InValue, InTextComparisonMode) || TextFilterUtils::TestBasicStringExpression(::ToString(LogEntry->Verbosity), InValue, InTextComparisonMode)
```

<a id="sym-121165"></a>

## FChaosVDLogFilteringAsyncTask::DoWork

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 31 · function

```
void FChaosVDLogFilteringAsyncTask::DoWork()
```

AST · строки 31–54

```
33 Если (TSharedPtr<SChaosVDRecordedLogBrowser> LogBrowserPtr = LogBrowser.Pin())
35   Объявляет — FWriteScopeLock WriteScopeLock(LogBrowserPtr->SourceDataCacheLock);
37   Вызывает LogBrowserPtr->FilteredCachedLogItems->Reset()
39   Перебор — for (const TPair<FName, SChaosVDRecordedLogBrowser::FCategorizedItemsContainer>& CategorisedItemsContainer : LogBrowserPtr->CachedLogItemsByCategory)
41     Если (CategorisedItemsContainer.Value.bIsEnabled)
43       Вызывает LogBrowserPtr->ApplyFilterToData_AssumesLocked(CategorisedItemsContainer.Value.Items, LogBrowserPtr->FilteredCachedLogItems.ToSharedRef())
47   Вызывает LogBrowserPtr->FilteredCachedLogItems->Sort([](const TSharedPtr<FChaosVDLogViewListItem>& ItemA, const TSharedPtr<FChaosVDLogViewListItem>& ItemB) { return ItemA && ItemB ? ItemA->EntryIndex < ItemB->EntryIndex : false; })
52   Вызывает LogBrowserPtr->SetDirtyFlag(EChaosVDLogBrowserDirtyFlags::Filtering)
```

<a id="sym-121166"></a>

## FChaosVDLogFilteringAsyncTask::DoWork::__anon4d23c40e0102

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 48 · function

```
FChaosVDLogFilteringAsyncTask::DoWork::__anon4d23c40e0102(const TSharedPtr<FChaosVDLogViewListItem>& ItemA, const TSharedPtr<FChaosVDLogViewListItem>& ItemB)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — []
49 Возвращает ItemA && ItemB ? ItemA->EntryIndex < ItemB->EntryIndex : false
```

<a id="sym-121167"></a>

## SChaosVDRecordedLogBrowser::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 56 · function

```
void SChaosVDRecordedLogBrowser::Construct(const FArguments & InArgs,const TSharedRef<FChaosVDEngine> & InEngineInstance)
```

AST · строки 56–106

```
58 Записывает в EngineInstanceWeakPtr значение InEngineInstance
60 Записывает в FilteredCachedLogItems значение MakeShared<TArray<TSharedPtr<FChaosVDLogViewListItem>>>()
62 Записывает в FilterEvaluator значение MakeShared<FTextFilterExpressionEvaluator>(ETextFilterExpressionEvaluatorMode::BasicString)
64 Вызывает RegisterNewController(InEngineInstance->GetPlaybackController())
66 Объявляет — constexpr float NoPadding = 0.0f;
67 Объявляет — constexpr float MainContentBoxHorizontalPadding = 2.0f;
68 Объявляет — constexpr float MainContentBoxVerticalPadding = 5.0f;
69 Объявляет — constexpr float StatusBarSlotVerticalPadding = 1.0f;
70 Объявляет — constexpr float StatusBarInnerVerticalPadding = 9.0f;
71 Объявляет — constexpr float StatusBarInnerHorizontalPadding = 14.0f;
73 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(NoPadding) [ SAssignNew(ToolbarPtr, SChaosVDLogBrowserToolbar, StaticCastWeakPtr<SChaosVDRecordedLogBrowser>(AsWeak())) ] +SVerticalBox::Slot() .Padding(MainContentBoxHorizontalPadding, MainContentBoxVerticalPadding, MainContentBoxHorizontalPadding, NoPadding) .FillHeight(1.0f) [ SAssignNew(LogViewWidget, SChaosVDRecordedLogView) .OnItemSelected(this, &SChaosVDRecordedLogBrowser::HandleItemSelected) .OnItemFocused(this, &SChaosVDRecordedLogBrowser::HandleItemFocused) ] +SVerticalBox::Slot() .Padding(NoPadding, StatusBarSlotVerticalPadding, NoPadding, StatusBarSlotVerticalPadding) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header") ) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(StatusBarInnerHorizontalPadding, StatusBarInnerVerticalPadding)) [ SNew(STextBlock) .Text(this, &SChaosVDRecordedLogBrowser::GetFilterStatusText) .ColorAndOpacity(this, &SChaosVDRecordedLogBrowser::GetFilterStatusTextColor) ] ] ]
```

<a id="sym-121168"></a>

## SChaosVDRecordedLogBrowser::~SChaosVDRecordedLogBrowser

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 108 · function

```
SChaosVDRecordedLogBrowser::~SChaosVDRecordedLogBrowser()
```

AST · строки 108–122

```
110 Перебор — for (const TSharedRef<FChaosVDLogInFlightFilteringTaskWrapper>& FilterTask : FilteringTasksBeingCancelled)
112   Если (!FilterTask->GetAsyncTaskRef().IsIdle())
114     Вызывает FilterTask->GetAsyncTaskRef().EnsureCompletion()
118 Если (CurrentFilteringTask)
120   Вызывает CurrentFilteringTask->GetAsyncTaskRef().EnsureCompletion()
```

<a id="sym-121169"></a>

## SChaosVDRecordedLogBrowser::HandleSearchTextChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 124 · function

```
void SChaosVDRecordedLogBrowser::HandleSearchTextChanged(const FText & NewText)
```

AST · строки 124–128

```
126 Вызывает FilterEvaluator->SetFilterText(NewText)
127 Вызывает ApplyFiltersAsync()
```

<a id="sym-121170"></a>

## SChaosVDRecordedLogBrowser::UpdateLogLineSelectionFromGameTrack

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 130 · function

```
void SChaosVDRecordedLogBrowser::UpdateLogLineSelectionFromGameTrack()
```

AST · строки 130–140

```
132 Объявляет — TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin();
133 Если (TSharedPtr<FChaosVDRecording> RecordingData = PlaybackControllerPtr ? PlaybackControllerPtr->GetCurrentRecording().Pin() : nullptr)
135   Если (TSharedPtr<const FChaosVDTrackInfo> GameTrackInfo = PlaybackControllerPtr->GetTrackInfo(EChaosVDTrackType::Game, FChaosVDPlaybackController::GameTrackID))
137     Вызывает PendingTrackUpdatesToProcess.Enqueue(GameTrackInfo)
```

<a id="sym-121171"></a>

## SChaosVDRecordedLogBrowser::SetSessionName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 142 · function

```
void SChaosVDRecordedLogBrowser::SetSessionName(const FString & NewSessionName)
```

AST · строки 142–146

```
144 Записывает в CurrentSessionName значение NewSessionName
145 Вызывает UpdateBrowserContents()
```

<a id="sym-121172"></a>

## SChaosVDRecordedLogBrowser::UpdateBrowserContents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 148 · function

```
void SChaosVDRecordedLogBrowser::UpdateBrowserContents()
```

AST · строки 148–222

```
150 Объявляет — TSharedPtr<FChaosVDEngine> CVDEngineInstance = EngineInstanceWeakPtr.Pin();
151 Если (!CVDEngineInstance)
153   Завершает вызов без значения
156 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = nullptr;
158 Если (!CurrentSessionName.IsEmpty())
160   Записывает в Session значение FChaosVDModule::Get().GetTraceSessionsManager()->GetSession(CurrentSessionName)
163 Если (!Session)
165   Завершает вызов без значения
168 Объявляет — TSharedPtr<SChaosVDRecordedLogView> LogViewList = LogViewWidget.Pin();
169 Если (!LogViewList)
171   Завершает вызов без значения
174 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
175 Объявляет — const TraceServices::ILogProvider& LogProvider = TraceServices::ReadLogProvider(*Session.Get());
177 Объявляет — uint64 LogProviderNumMessages = LogProvider.GetMessageCount();
179 Объявляет — bool bHasNewLogData = false;
180 Объявляет — bool bNeedsReset = false;
181 Объявляет — bool bFirstUpdate = false;
184 Объявляет — FReadScopeLock ReadScopeLock(SourceDataCacheLock);
185 Объявляет — int32 CurrentCachedItemsNum = UnfilteredCachedLogItems.Num();
186 Записывает в bHasNewLogData значение CurrentCachedItemsNum != LogProviderNumMessages
187 Записывает в bNeedsReset значение CurrentCachedItemsNum > LogProviderNumMessages
188 Записывает в bFirstUpdate значение CurrentCachedItemsNum == 0
191 Если (bNeedsReset)
193   Вызывает Reset()
196 Если (bHasNewLogData)
198   Объявляет — FWriteScopeLock WriteScopeLock(SourceDataCacheLock);
200   Цикл — for (uint64 Index = UnfilteredCachedLogItems.Num(); Index < LogProviderNumMessages; Index++)
202     Объявляет — TSharedRef<FChaosVDCachedLogItemEntry> LogEntryData = MakeShared<FChaosVDCachedLogItemEntry>();
203     Вызывает LogProvider.ReadMessage(Index, [LogEntryData](const TraceServices::FLogMessageInfo& MessageInfo) { LogEntryData->Category = MessageInfo.Category->Name; LogEntryData->Verbosity = MessageInfo.Verbosity; LogEntryData->Message = MessageInfo.Message; LogEntryData->Index = MessageInfo.Index; LogEntryData->Time = MessageInfo.Time; })
212     Вызывает CachedReadLogData.Add(LogEntryData)
214     Вызывает UnfilteredCachedLogItems.Add(MakeLogItem_AssumesLocked(LogEntryData))
218 Если (bFirstUpdate || bNeedsReset)
220   Вызывает UpdateLogLineSelectionFromGameTrack()
```

<a id="sym-121173"></a>

## SChaosVDRecordedLogBrowser::UpdateBrowserContents::__anon4d23c40e0202

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 204 · function

```
SChaosVDRecordedLogBrowser::UpdateBrowserContents::__anon4d23c40e0202(const TraceServices::FLogMessageInfo& MessageInfo)
```

Лямбда AST · строки 204–210

```
203 Захват лямбды — [LogEntryData]
205 Записывает в LogEntryData->Category значение MessageInfo.Category->Name
206 Записывает в LogEntryData->Verbosity значение MessageInfo.Verbosity
207 Записывает в LogEntryData->Message значение MessageInfo.Message
208 Записывает в LogEntryData->Index значение MessageInfo.Index
209 Записывает в LogEntryData->Time значение MessageInfo.Time
```

<a id="sym-121174"></a>

## SChaosVDRecordedLogBrowser::GetFilterStatusText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 224 · function

```
FText SChaosVDRecordedLogBrowser::GetFilterStatusText() const
```

AST · строки 224–232

```
226 Объявляет — FReadScopeLock ReadScopeLock(SourceDataCacheLock);
228 Объявляет — const int32 FilteredItemsNum = FilteredCachedLogItems->Num();
229 Объявляет — const int32 UnFilteredItemsNum = UnfilteredCachedLogItems.Num();
231 Возвращает FText::FormatOrdered(LOCTEXT("LogBrowserFilterStatusMessage","Showing {0} Log Entries | {1} entries are hidden by filter."), FilteredItemsNum, UnFilteredItemsNum - FilteredItemsNum)
```

<a id="sym-121175"></a>

## SChaosVDRecordedLogBrowser::GetFilterStatusTextColor

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 234 · function

```
FSlateColor SChaosVDRecordedLogBrowser::GetFilterStatusTextColor() const
```

AST · строки 234–253

```
236 Объявляет — FReadScopeLock ReadScopeLock(SourceDataCacheLock);
238 Объявляет — const int32 FilteredItemsNum = FilteredCachedLogItems->Num();
239 Объявляет — const int32 UnFilteredItemsNum = UnfilteredCachedLogItems.Num();
241 Если (FilterEvaluator->GetFilterText().IsEmpty())
243   Возвращает FSlateColor::UseForeground()
245 Иначе
245   Если (FilteredItemsNum == 0 && UnFilteredItemsNum > 0)
247     Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentRed")
249   Иначе
251     Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentGreen")
```

<a id="sym-121176"></a>

## SChaosVDRecordedLogBrowser::CleanPendingCanceledTaskList

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 255 · function

```
void SChaosVDRecordedLogBrowser::CleanPendingCanceledTaskList()
```

AST · строки 255–268

```
257 Объявляет — bool bAllPendingTasksFullyCanceled = true;
258 Перебор — for (const TSharedRef<FChaosVDLogInFlightFilteringTaskWrapper>& FilterTask : FilteringTasksBeingCancelled)
260   Обновляет bAllPendingTasksFullyCanceled операцией &= с FilterTask->GetAsyncTaskRef().IsIdle()
264 Если (bAllPendingTasksFullyCanceled)
266   Вызывает FilteringTasksBeingCancelled.Reset()
```

<a id="sym-121177"></a>

## SChaosVDRecordedLogBrowser::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 270 · function

```
void SChaosVDRecordedLogBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 270–284

```
272 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
274 Если (GetDirtyFlags() != EChaosVDLogBrowserDirtyFlags::None)
276   Вызывает UpdateBrowserContents()
277   Вызывает ApplyFiltersAsync()
278   Вызывает RefreshLogListView()
279   Вызывает ProcessPendingTrackUpdates()
280   Записывает в DirtyFlags значение EChaosVDLogBrowserDirtyFlags::None
283 Вызывает CleanPendingCanceledTaskList()
```

<a id="sym-121178"></a>

## SChaosVDRecordedLogBrowser::ToggleShowAllCategories

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 286 · function

```
void SChaosVDRecordedLogBrowser::ToggleShowAllCategories()
```

AST · строки 286–300

```
288 Записывает в bShowAllCategories значение !bShowAllCategories
291 Объявляет — FWriteScopeLock WriteScopeLock(SourceDataCacheLock);
293 Перебор — for (TPair<FName, FCategorizedItemsContainer>& Container : CachedLogItemsByCategory)
295   Записывает в Container.Value.bIsEnabled значение bShowAllCategories
299 Вызывает SetDirtyFlag(EChaosVDLogBrowserDirtyFlags::Categories)
```

<a id="sym-121179"></a>

## SChaosVDRecordedLogBrowser::IsCategoryEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 302 · function

```
bool SChaosVDRecordedLogBrowser::IsCategoryEnabled(FName CategoryName)
```

AST · строки 302–312

```
304 Объявляет — FReadScopeLock ReadScopeLock(SourceDataCacheLock);
306 Если (FCategorizedItemsContainer* Container = CachedLogItemsByCategory.Find(CategoryName))
308   Возвращает Container->bIsEnabled
311 Возвращает false
```

<a id="sym-121180"></a>

## SChaosVDRecordedLogBrowser::ToggleCategoryEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 314 · function

```
void SChaosVDRecordedLogBrowser::ToggleCategoryEnabled(FName CategoryName)
```

AST · строки 314–324

```
316 Объявляет — FWriteScopeLock WriteScopeLock(SourceDataCacheLock);
318 Если (FCategorizedItemsContainer* Container = CachedLogItemsByCategory.Find(CategoryName))
320   Записывает в Container->bIsEnabled значение !Container->bIsEnabled
322   Вызывает SetDirtyFlag(EChaosVDLogBrowserDirtyFlags::Categories)
```

<a id="sym-121181"></a>

## SChaosVDRecordedLogBrowser::SetVerbosityFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 326 · function

```
void SChaosVDRecordedLogBrowser::SetVerbosityFlags(EChaosVDLogVerbosityFlags NewFlags)
```

AST · строки 326–334

```
329 Объявляет — FWriteScopeLock WriteScopeLock(VerbosityFlagsLock);
330 Записывает в VerbosityFlags значение NewFlags
333 Вызывает SetDirtyFlag(EChaosVDLogBrowserDirtyFlags::Verbosity)
```

<a id="sym-121182"></a>

## SChaosVDRecordedLogBrowser::MakeLogItem_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 336 · function

```
TSharedPtr<FChaosVDLogViewListItem> SChaosVDRecordedLogBrowser::MakeLogItem_AssumesLocked(const TSharedPtr<FChaosVDCachedLogItemEntry> & InLogData)
```

AST · строки 336–356

```
338 Если (!InLogData)
340   Возвращает nullptr
343 Если (TSharedPtr<FChaosVDLogViewListItem>* FoundItemPtr = CachedLogItemsByID.Find(InLogData->Index))
345   Возвращает *FoundItemPtr
348 Объявляет — TSharedPtr<FChaosVDLogViewListItem> NewLogItem = MakeShared<FChaosVDLogViewListItem>();
349 Записывает в NewLogItem->ItemWeakPtr значение InLogData
350 Записывает в NewLogItem->EntryIndex значение InLogData->Index
352 Вызывает CachedLogItemsByID.Add(InLogData->Index, NewLogItem)
353 Вызывает FindOrAddCategorizedItemsContainer_AssumesLocked(InLogData->Category).Items.Add(NewLogItem)
355 Возвращает NewLogItem
```

<a id="sym-121183"></a>

## SChaosVDRecordedLogBrowser::ApplyFiltersAsync

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 358 · function

```
void SChaosVDRecordedLogBrowser::ApplyFiltersAsync()
```

AST · строки 358–394

```
360 Объявляет — FReadScopeLock ReadScopeLock(SourceDataCacheLock);
362 Объявляет — EChaosVDLogBrowserDirtyFlags FlagsForFilteringContext = GetDirtyFlags();
364 Вызывает EnumRemoveFlags(FlagsForFilteringContext, EChaosVDLogBrowserDirtyFlags::Playback)
367 Вызывает EnumRemoveFlags(FlagsForFilteringContext, EChaosVDLogBrowserDirtyFlags::Filtering)
369 Объявляет — FChaosVDLogInFlightFilteringTaskWrapper::FContext FilteringContext(UnfilteredCachedLogItems.Num(), FilterEvaluator->GetFilterText(), FlagsForFilteringContext, VerbosityFlags);
370 Если (CurrentFilteringTask)
372   Объявляет — FAsyncTask<FChaosVDLogFilteringAsyncTask>& AsyncTask = CurrentFilteringTask->GetAsyncTaskRef();
374   Если (!AsyncTask.IsIdle())
378     Если (CurrentFilteringTask->HasSameContext(FilteringContext))
380       Завершает вызов без значения
382     Иначе
384       Вызывает AsyncTask.Cancel()
387       Вызывает FilteringTasksBeingCancelled.Add(CurrentFilteringTask.ToSharedRef())
392 Записывает в CurrentFilteringTask значение MakeShared<FChaosVDLogInFlightFilteringTaskWrapper>(FilteringContext, SharedThis(this))
393 Вызывает CurrentFilteringTask->GetAsyncTaskRef().StartBackgroundTask()
```

<a id="sym-121184"></a>

## SChaosVDRecordedLogBrowser::ApplyFilterToData_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 396 · function

```
void SChaosVDRecordedLogBrowser::ApplyFilterToData_AssumesLocked(TConstArrayView<TSharedPtr<FChaosVDLogViewListItem>> InDataSource,const TSharedRef<TArray<TSharedPtr<FChaosVDLogViewListItem>>> & OutFilteredData)
```

AST · строки 396–411

```
398 Перебор — for (const TSharedPtr<FChaosVDLogViewListItem>& LogListItem : InDataSource)
400   Объявляет — TSharedPtr<FChaosVDCachedLogItemEntry> LogEntry = LogListItem ? LogListItem->ItemWeakPtr.Pin() : nullptr;
401   Если (!LogEntry)
403     Переходит к следующей итерации — continue;
406   Если (IsVerbosityEnabled(LogEntry->Verbosity) && FilterEvaluator->TestTextFilter(FChaosVDBasicLogFilterExpressionContext(LogEntry.ToSharedRef())))
408     Вызывает OutFilteredData->Emplace(LogListItem)
```

<a id="sym-121185"></a>

## SChaosVDRecordedLogBrowser::RefreshLogListView

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 413 · function

```
void SChaosVDRecordedLogBrowser::RefreshLogListView()
```

AST · строки 413–430

```
415 Объявляет — TSharedPtr<SChaosVDRecordedLogView> LogViewList = LogViewWidget.Pin();
416 Если (!LogViewList)
418   Завершает вызов без значения
421 Объявляет — FReadScopeLock ReadScopeLock(SourceDataCacheLock);
422 Объявляет — static TArray<TSharedPtr<FChaosVDLogViewListItem>> CurrentSelection;
423 Вызывает CurrentSelection.Reset()
425 Вызывает LogViewList->GetSelectedItems(CurrentSelection)
427 Вызывает LogViewList->SetSourceList(FilteredCachedLogItems)
429 Вызывает LogViewList->SelectItems(CurrentSelection, ESelectInfo::Direct)
```

<a id="sym-121186"></a>

## SChaosVDRecordedLogBrowser::HandleItemSelected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 432 · function

```
void SChaosVDRecordedLogBrowser::HandleItemSelected(const TSharedPtr<FChaosVDLogViewListItem> & InLogViewListItem,ESelectInfo::Type SelectInfo)
```

AST · строки 432–438

```
434 Если (SelectInfo != ESelectInfo::Direct)
436   Вызывает HandleItemFocused(InLogViewListItem)
```

<a id="sym-121187"></a>

## SChaosVDRecordedLogBrowser::HandleItemFocused

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 440 · function

```
void SChaosVDRecordedLogBrowser::HandleItemFocused(const TSharedPtr<FChaosVDLogViewListItem> & InLogViewListItem)
```

AST · строки 440–477

```
442 Если (!InLogViewListItem)
444   Завершает вызов без значения
447 Объявляет — TSharedPtr<FChaosVDCachedLogItemEntry> LogEntryPtr = InLogViewListItem->ItemWeakPtr.Pin();
449 Если (!LogEntryPtr)
451   Завершает вызов без значения
454 Объявляет — TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = GetObservedController().Pin();
455 Объявляет — TSharedPtr<FChaosVDRecording> RecordingData = PlaybackControllerPtr ? PlaybackControllerPtr->GetCurrentRecording().Pin() : nullptr;
456 Если (!RecordingData)
458   Завершает вызов без значения
461 Объявляет — TSharedPtr<FChaosVDEngine> CVDEngineInstance = EngineInstanceWeakPtr.Pin();
462 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = CVDEngineInstance && !CurrentSessionName.IsEmpty() ? FChaosVDModule::Get().GetTraceSessionsManager()->GetSession(CurrentSessionName) : nullptr;
466 Если (!Session)
468   Завершает вызов без значения
471 Объявляет — int32 GameFrameNumber = RecordingData->GetLowestGameFrameNumberAtTime(LogEntryPtr->Time);
472 Если (GameFrameNumber != INDEX_NONE)
474   Объявляет — constexpr int32 StageNumber = 0;
475   Вызывает PlaybackControllerPtr->GoToTrackFrameAndSync(GetInstigatorID(), EChaosVDTrackType::Game, FChaosVDPlaybackController::GameTrackID, GameFrameNumber, StageNumber)
```

<a id="sym-121188"></a>

## SChaosVDRecordedLogBrowser::HandlePlaybackControllerDataUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 479 · function

```
void SChaosVDRecordedLogBrowser::HandlePlaybackControllerDataUpdated(TWeakPtr<FChaosVDPlaybackController> InController)
```

AST · строки 479–483

```
481 Вызывает FChaosVDPlaybackControllerObserver::HandlePlaybackControllerDataUpdated(InController)
482 Вызывает SetDirtyFlag(EChaosVDLogBrowserDirtyFlags::Messages)
```

<a id="sym-121189"></a>

## SChaosVDRecordedLogBrowser::HandleControllerTrackFrameUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 485 · function

```
void SChaosVDRecordedLogBrowser::HandleControllerTrackFrameUpdated(TWeakPtr<FChaosVDPlaybackController> InController,TWeakPtr<const FChaosVDTrackInfo> UpdatedTrackInfo,FGuid InstigatorGuid)
```

AST · строки 485–492

```
487 Если (InstigatorGuid != GetInstigatorID())
489   Вызывает PendingTrackUpdatesToProcess.Enqueue(UpdatedTrackInfo)
490   Вызывает SetDirtyFlag(EChaosVDLogBrowserDirtyFlags::Playback)
```

<a id="sym-121190"></a>

## SChaosVDRecordedLogBrowser::SetDirtyFlag

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 494 · function

```
void SChaosVDRecordedLogBrowser::SetDirtyFlag(EChaosVDLogBrowserDirtyFlags Flag)
```

AST · строки 494–498

```
496 Объявляет — FWriteScopeLock WriteLock(DirtyFlagsLock);
497 Вызывает EnumAddFlags(DirtyFlags, Flag)
```

<a id="sym-121191"></a>

## SChaosVDRecordedLogBrowser::RemoveDirtyFlag

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 500 · function

```
void SChaosVDRecordedLogBrowser::RemoveDirtyFlag(EChaosVDLogBrowserDirtyFlags Flag)
```

AST · строки 500–504

```
502 Объявляет — FWriteScopeLock WriteLock(DirtyFlagsLock);
503 Вызывает EnumRemoveFlags(DirtyFlags, Flag)
```

<a id="sym-121192"></a>

## SChaosVDRecordedLogBrowser::ClearAllDirtyFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 506 · function

```
void SChaosVDRecordedLogBrowser::ClearAllDirtyFlags()
```

AST · строки 506–510

```
508 Объявляет — FWriteScopeLock WriteLock(DirtyFlagsLock);
509 Записывает в DirtyFlags значение EChaosVDLogBrowserDirtyFlags::None
```

<a id="sym-121193"></a>

## SChaosVDRecordedLogBrowser::GetDirtyFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 512 · function

```
EChaosVDLogBrowserDirtyFlags SChaosVDRecordedLogBrowser::GetDirtyFlags() const
```

AST · строки 512–516

```
514 Объявляет — FReadScopeLock ReadLock(DirtyFlagsLock);
515 Возвращает DirtyFlags
```

<a id="sym-121194"></a>

## SChaosVDRecordedLogBrowser::FindOrAddCategorizedItemsContainer_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 518 · function

```
SChaosVDRecordedLogBrowser::FCategorizedItemsContainer & SChaosVDRecordedLogBrowser::FindOrAddCategorizedItemsContainer_AssumesLocked(FName CategoryName)
```

Границы Ctags · строки 518–529

```
520 Если (FCategorizedItemsContainer* Container = CachedLogItemsByCategory.Find(CategoryName))
522   Возвращает *Container
525 Объявляет — FCategorizedItemsContainer NewContainer;
526 Записывает в NewContainer.CategoryName значение CategoryName
527 Записывает в NewContainer.bIsEnabled значение bShowAllCategories
528 Возвращает CachedLogItemsByCategory.Add(CategoryName, NewContainer)
```

<a id="sym-121195"></a>

## SChaosVDRecordedLogBrowser::IsVerbosityEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 531 · function

```
bool SChaosVDRecordedLogBrowser::IsVerbosityEnabled(ELogVerbosity::Type VerbosityLevel)
```

AST · строки 531–550

```
533 Объявляет — FReadScopeLock ReadScopeLock(VerbosityFlagsLock);
535 Выбор ветви — switch(VerbosityLevel)
537   Ветка ELogVerbosity::Type::Error
539     Возвращает EnumHasAnyFlags(VerbosityFlags, EChaosVDLogVerbosityFlags::Errors)
541   Ветка ELogVerbosity::Type::Warning
543     Возвращает EnumHasAnyFlags(VerbosityFlags, EChaosVDLogVerbosityFlags::Warnings)
545   Ветка default
547     Возвращает EnumHasAnyFlags(VerbosityFlags, EChaosVDLogVerbosityFlags::Messages)
```

<a id="sym-121196"></a>

## SChaosVDRecordedLogBrowser::ProcessTrackUpdate

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 552 · function

```
void SChaosVDRecordedLogBrowser::ProcessTrackUpdate(const TSharedRef<FChaosVDRecording> & InRecordingData,const TSharedRef<SChaosVDRecordedLogView> & InLogViewList,const TraceServices::ILogProvider & InLogProvider,const TWeakPtr<const FChaosVDTrackInfo> & InPendingTrackInfo)
```

AST · строки 552–591

```
554 Объявляет — TSharedPtr<const FChaosVDTrackInfo> TrackInfoPtr = InPendingTrackInfo.Pin();
555 Если (!TrackInfoPtr)
557   Завершает вызов без значения
560 Объявляет — FMemMark StackMarker(FMemStack::Get());
561 Объявляет — TArray<uint64, TInlineAllocator<64, TMemStackAllocator<>>> MessageIndexesBuffer;
563 Выбор ветви — switch (TrackInfoPtr->TrackType)
565   Ветка EChaosVDTrackType::Game
567     Если (FChaosVDGameFrameData* FrameData = InRecordingData->GetGameFrameData_AssumesLocked(TrackInfoPtr->CurrentFrame))
569       Вызывает GetLogMessageIndexesForFrame(InLogProvider, *FrameData, MessageIndexesBuffer)
571     Выходит из ближайшего цикла или switch — break;
573   Ветка EChaosVDTrackType::Solver
575     Если (FChaosVDSolverFrameData* FrameData = InRecordingData->GetSolverFrameData_AssumesLocked(TrackInfoPtr->TrackID, TrackInfoPtr->CurrentFrame))
577       Вызывает GetLogMessageIndexesForFrame(InLogProvider, *FrameData, MessageIndexesBuffer)
579     Выходит из ближайшего цикла или switch — break;
581   Ветка default
581     Выходит из ближайшего цикла или switch — break;
584 Перебор — for (uint64 MessageIndex : MessageIndexesBuffer)
586   Если (TSharedPtr<FChaosVDLogViewListItem>* FoundItem = CachedLogItemsByID.Find(MessageIndex))
588     Вызывает InLogViewList->SelectItem(*FoundItem, ESelectInfo::Type::Direct)
```

<a id="sym-121197"></a>

## SChaosVDRecordedLogBrowser::ProcessPendingTrackUpdates

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 593 · function

```
void SChaosVDRecordedLogBrowser::ProcessPendingTrackUpdates()
```

AST · строки 593–633

```
595 Если (PendingTrackUpdatesToProcess.IsEmpty())
597   Завершает вызов без значения
600 Объявляет — TSharedPtr<SChaosVDRecordedLogView> LogViewList = LogViewWidget.Pin();
601 Если (!LogViewList)
603   Завершает вызов без значения
606 Объявляет — TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = GetObservedController().Pin();
607 Объявляет — TSharedPtr<FChaosVDRecording> RecordingData = PlaybackControllerPtr ? PlaybackControllerPtr->GetCurrentRecording().Pin() : nullptr;
608 Если (!RecordingData)
610   Завершает вызов без значения
613 Объявляет — TSharedPtr<FChaosVDEngine> CVDEngineInstance = EngineInstanceWeakPtr.Pin();
614 Объявляет — TSharedPtr<UE::TraceBasedDebuggers::FTraceSessionsManager> TraceManager = FChaosVDModule::Get().GetTraceSessionsManager();
615 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = CVDEngineInstance && TraceManager && !CurrentSessionName.IsEmpty() ? TraceManager->GetSession(CurrentSessionName) : nullptr;
618 Если (!Session)
620   Завершает вызов без значения
623 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
624 Объявляет — const TraceServices::ILogProvider& LogProvider = TraceServices::ReadLogProvider(*Session.Get());
626 Вызывает LogViewList->ClearSelection()
628 Объявляет — TWeakPtr<const FChaosVDTrackInfo> PendingTrackInfo;
629 Цикл с условием — while (PendingTrackUpdatesToProcess.Dequeue(PendingTrackInfo))
631   Вызывает ProcessTrackUpdate(RecordingData.ToSharedRef(), LogViewList.ToSharedRef(), LogProvider, PendingTrackInfo)
```

<a id="sym-121198"></a>

## SChaosVDRecordedLogBrowser::Reset

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.cpp, строка 635 · function

```
void SChaosVDRecordedLogBrowser::Reset()
```

AST · строки 635–643

```
637 Объявляет — FWriteScopeLock WriteScopeLock(SourceDataCacheLock);
639 Вызывает CachedReadLogData.Reset()
640 Вызывает CachedLogItemsByID.Reset()
641 Вызывает CachedLogItemsByCategory.Reset()
642 Вызывает UnfilteredCachedLogItems.Reset()
```

<a id="sym-121199"></a>

## FChaosVDBasicLogFilterExpressionContext::FChaosVDBasicLogFilterExpressionContext

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 34 · function

```
FChaosVDBasicLogFilterExpressionContext::FChaosVDBasicLogFilterExpressionContext(const TSharedRef<FChaosVDCachedLogItemEntry> & InTestLogEntry)
```

AST · строки 34–37

```
35 Инициализирует — : LogEntry(InTestLogEntry)
36 Пустое тело функции.
```

<a id="sym-121200"></a>

## FChaosVDBasicLogFilterExpressionContext::TestBasicStringExpression

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 39 · prototype

```
bool FChaosVDBasicLogFilterExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-0122.md#sym-121164)

<a id="sym-121201"></a>

## FChaosVDBasicLogFilterExpressionContext::TestComplexExpression

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 40 · function

```
bool FChaosVDBasicLogFilterExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–43

```
42 Возвращает false
```

<a id="sym-121202"></a>

## FChaosVDLogFilteringAsyncTask::FChaosVDLogFilteringAsyncTask

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 53 · function

```
FChaosVDLogFilteringAsyncTask::FChaosVDLogFilteringAsyncTask(const TWeakPtr<SChaosVDRecordedLogBrowser> & InLogBrowser)
```

AST · строки 53–55

```
53 Инициализирует — : LogBrowser(InLogBrowser)
54 Пустое тело функции.
```

<a id="sym-121203"></a>

## FChaosVDLogFilteringAsyncTask::DoWork

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 57 · prototype

```
void FChaosVDLogFilteringAsyncTask::DoWork()
```

[Разбор связанной реализации](symbols-0122.md#sym-121165)

<a id="sym-121204"></a>

## FChaosVDLogFilteringAsyncTask::GetStatId

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 59 · function

```
TStatId FChaosVDLogFilteringAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FChaosVDLogFilteringAsyncTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FChaosVDLogFilteringAsyncTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-121205"></a>

## FChaosVDLogInFlightFilteringTaskWrapper::FContext::FContext

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 100 · function

```
FChaosVDLogInFlightFilteringTaskWrapper::FContext::FContext(uint64 CurrentLogEntriesNum,const FText & InTextFilter,EChaosVDLogBrowserDirtyFlags InDirtyFlags,EChaosVDLogVerbosityFlags InnVerbosityFlags)
```

AST · строки 100–106

```
101 Инициализирует — : CurrentLogEntriesNum(CurrentLogEntriesNum), DirtyFlags(InDirtyFlags), VerbosityFlags(InnVerbosityFlags), TextFilter(InTextFilter.ToString())
105 Пустое тело функции.
```

<a id="sym-121206"></a>

## FChaosVDLogInFlightFilteringTaskWrapper::FContext::operator ==

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 114 · prototype

```
bool FChaosVDLogInFlightFilteringTaskWrapper::FContext::operator ==(const FContext & OtherContext) const
```

Явное объявление · строки 114–114

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-121207"></a>

## FChaosVDLogInFlightFilteringTaskWrapper::FChaosVDLogInFlightFilteringTaskWrapper

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 117 · function

```
FChaosVDLogInFlightFilteringTaskWrapper::FChaosVDLogInFlightFilteringTaskWrapper(const FContext & InContext,const TWeakPtr<SChaosVDRecordedLogBrowser> & LogBrowser)
```

AST · строки 117–121

```
118 Инициализирует — : Context(InContext)
120 Записывает в AsyncTask значение MakeUnique<FAsyncTask<FChaosVDLogFilteringAsyncTask>>(LogBrowser)
```

<a id="sym-121208"></a>

## FChaosVDLogInFlightFilteringTaskWrapper::HasSameContext

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 123 · function

```
bool FChaosVDLogInFlightFilteringTaskWrapper::HasSameContext(const FContext & InContext) const
```

Результат определяет оператор == для левого операнда InContext и правого операнда Context.

AST · строки 123–126

```
125 Возвращает InContext == Context
```

<a id="sym-121209"></a>

## FChaosVDLogInFlightFilteringTaskWrapper::GetAsyncTaskRef

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 128 · function

```
FAsyncTask<FChaosVDLogFilteringAsyncTask> & FChaosVDLogInFlightFilteringTaskWrapper::GetAsyncTaskRef() const
```

Границы Ctags · строки 128–131

```
130 Возвращает *AsyncTask.Get()
```

<a id="sym-121210"></a>

## SChaosVDRecordedLogBrowser::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 145 · function

```
SChaosVDRecordedLogBrowser::SLATE_BEGIN_ARGS(SChaosVDRecordedLogBrowser)
```

AST · строки 145–147

```
146 Пустое тело функции.
```

<a id="sym-121211"></a>

## SChaosVDRecordedLogBrowser::SLATE_END_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 150 · prototype

```
SChaosVDRecordedLogBrowser::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-121212"></a>

## SChaosVDRecordedLogBrowser::HandleSearchTextChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 157 · prototype

```
void SChaosVDRecordedLogBrowser::HandleSearchTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-0122.md#sym-121169)

<a id="sym-121213"></a>

## SChaosVDRecordedLogBrowser::UpdateLogLineSelectionFromGameTrack

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 158 · prototype

```
void SChaosVDRecordedLogBrowser::UpdateLogLineSelectionFromGameTrack()
```

[Разбор связанной реализации](symbols-0122.md#sym-121170)

<a id="sym-121214"></a>

## SChaosVDRecordedLogBrowser::SetSessionName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 160 · prototype

```
void SChaosVDRecordedLogBrowser::SetSessionName(const FString & NewSessionName)
```

[Разбор связанной реализации](symbols-0122.md#sym-121171)

<a id="sym-121215"></a>

## SChaosVDRecordedLogBrowser::GetToolBar

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 162 · function

```
TSharedPtr<SChaosVDLogBrowserToolbar> SChaosVDRecordedLogBrowser::GetToolBar()
```

AST · строки 162–165

```
164 Возвращает ToolbarPtr
```

<a id="sym-121216"></a>

## SChaosVDRecordedLogBrowser::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 167 · prototype

```
void SChaosVDRecordedLogBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0122.md#sym-121177)

<a id="sym-121217"></a>

## SChaosVDRecordedLogBrowser::GetShowAllCategories

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 171 · function

```
bool SChaosVDRecordedLogBrowser::GetShowAllCategories() const
```

AST · строки 171–174

```
173 Возвращает bShowAllCategories
```

<a id="sym-121218"></a>

## SChaosVDRecordedLogBrowser::ToggleShowAllCategories

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 176 · prototype

```
void SChaosVDRecordedLogBrowser::ToggleShowAllCategories()
```

[Разбор связанной реализации](symbols-0122.md#sym-121178)

<a id="sym-121219"></a>

## SChaosVDRecordedLogBrowser::EnumerateNonEmptyCategories

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 179 · function

```
void SChaosVDRecordedLogBrowser::EnumerateNonEmptyCategories(Visitor VisitorFunc)
```

AST · строки 179–187

```
181 Объявляет — FReadScopeLock ReadScopeLock(SourceDataCacheLock);
183 Перебор — for (const TPair<FName, FCategorizedItemsContainer>& ItemsContainer : CachedLogItemsByCategory)
185   Вызывает VisitorFunc(ItemsContainer.Value)
```

<a id="sym-121220"></a>

## SChaosVDRecordedLogBrowser::IsCategoryEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 189 · prototype

```
bool SChaosVDRecordedLogBrowser::IsCategoryEnabled(FName CategoryName)
```

[Разбор связанной реализации](symbols-0122.md#sym-121179)

<a id="sym-121221"></a>

## SChaosVDRecordedLogBrowser::ToggleCategoryEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 190 · prototype

```
void SChaosVDRecordedLogBrowser::ToggleCategoryEnabled(FName CategoryName)
```

[Разбор связанной реализации](symbols-0122.md#sym-121180)

<a id="sym-121222"></a>

## SChaosVDRecordedLogBrowser::SetVerbosityFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 192 · prototype

```
void SChaosVDRecordedLogBrowser::SetVerbosityFlags(EChaosVDLogVerbosityFlags NewFlags)
```

[Разбор связанной реализации](symbols-0122.md#sym-121181)

<a id="sym-121223"></a>

## SChaosVDRecordedLogBrowser::GetVerbosityFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 194 · function

```
EChaosVDLogVerbosityFlags SChaosVDRecordedLogBrowser::GetVerbosityFlags() const
```

AST · строки 194–197

```
196 Возвращает VerbosityFlags
```

<a id="sym-121224"></a>

## SChaosVDRecordedLogBrowser::HandlePlaybackControllerDataUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 207 · prototype

```
void SChaosVDRecordedLogBrowser::HandlePlaybackControllerDataUpdated(TWeakPtr<FChaosVDPlaybackController> InController)
```

[Разбор связанной реализации](symbols-0122.md#sym-121188)

<a id="sym-121225"></a>

## SChaosVDRecordedLogBrowser::HandleControllerTrackFrameUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 208 · prototype

```
void SChaosVDRecordedLogBrowser::HandleControllerTrackFrameUpdated(TWeakPtr<FChaosVDPlaybackController> InController,TWeakPtr<const FChaosVDTrackInfo> UpdatedTrackInfo,FGuid InstigatorGuid)
```

[Разбор связанной реализации](symbols-0122.md#sym-121189)

<a id="sym-121226"></a>

## SChaosVDRecordedLogBrowser::ProcessTrackUpdate

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 212 · prototype

```
void SChaosVDRecordedLogBrowser::ProcessTrackUpdate(const TSharedRef<FChaosVDRecording> & InRecordingData,const TSharedRef<SChaosVDRecordedLogView> & InLogViewList,const TraceServices::ILogProvider & InLogProvider,const TWeakPtr<const FChaosVDTrackInfo> & InPendingTrackInfo)
```

[Разбор связанной реализации](symbols-0122.md#sym-121196)

<a id="sym-121227"></a>

## SChaosVDRecordedLogBrowser::SetDirtyFlag

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 214 · prototype

```
void SChaosVDRecordedLogBrowser::SetDirtyFlag(EChaosVDLogBrowserDirtyFlags Flag)
```

[Разбор связанной реализации](symbols-0122.md#sym-121190)

<a id="sym-121228"></a>

## SChaosVDRecordedLogBrowser::RemoveDirtyFlag

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 215 · prototype

```
void SChaosVDRecordedLogBrowser::RemoveDirtyFlag(EChaosVDLogBrowserDirtyFlags Flag)
```

[Разбор связанной реализации](symbols-0122.md#sym-121191)

<a id="sym-121229"></a>

## SChaosVDRecordedLogBrowser::ClearAllDirtyFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 216 · prototype

```
void SChaosVDRecordedLogBrowser::ClearAllDirtyFlags()
```

[Разбор связанной реализации](symbols-0122.md#sym-121192)

<a id="sym-121230"></a>

## SChaosVDRecordedLogBrowser::GetDirtyFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 217 · prototype

```
EChaosVDLogBrowserDirtyFlags SChaosVDRecordedLogBrowser::GetDirtyFlags() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121193)

<a id="sym-121231"></a>

## SChaosVDRecordedLogBrowser::FindOrAddCategorizedItemsContainer_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 219 · prototype

```
FCategorizedItemsContainer & SChaosVDRecordedLogBrowser::FindOrAddCategorizedItemsContainer_AssumesLocked(FName CategoryName)
```

[Разбор связанной реализации](symbols-0122.md#sym-121194)

<a id="sym-121232"></a>

## SChaosVDRecordedLogBrowser::IsVerbosityEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 221 · prototype

```
bool SChaosVDRecordedLogBrowser::IsVerbosityEnabled(ELogVerbosity::Type VerbosityLevel)
```

[Разбор связанной реализации](symbols-0122.md#sym-121195)

<a id="sym-121233"></a>

## SChaosVDRecordedLogBrowser::ProcessPendingTrackUpdates

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 223 · prototype

```
void SChaosVDRecordedLogBrowser::ProcessPendingTrackUpdates()
```

[Разбор связанной реализации](symbols-0122.md#sym-121197)

<a id="sym-121234"></a>

## SChaosVDRecordedLogBrowser::Reset

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 225 · prototype

```
void SChaosVDRecordedLogBrowser::Reset()
```

[Разбор связанной реализации](symbols-0122.md#sym-121198)

<a id="sym-121235"></a>

## SChaosVDRecordedLogBrowser::GetFilterStatusText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 227 · prototype

```
FText SChaosVDRecordedLogBrowser::GetFilterStatusText() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121174)

<a id="sym-121236"></a>

## SChaosVDRecordedLogBrowser::GetFilterStatusTextColor

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 228 · prototype

```
FSlateColor SChaosVDRecordedLogBrowser::GetFilterStatusTextColor() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121175)

<a id="sym-121237"></a>

## SChaosVDRecordedLogBrowser::CleanPendingCanceledTaskList

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 230 · prototype

```
void SChaosVDRecordedLogBrowser::CleanPendingCanceledTaskList()
```

[Разбор связанной реализации](symbols-0122.md#sym-121176)

<a id="sym-121238"></a>

## SChaosVDRecordedLogBrowser::UpdateBrowserContents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 231 · prototype

```
void SChaosVDRecordedLogBrowser::UpdateBrowserContents()
```

[Разбор связанной реализации](symbols-0122.md#sym-121172)

<a id="sym-121239"></a>

## SChaosVDRecordedLogBrowser::MakeLogItem_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 233 · prototype

```
TSharedPtr<FChaosVDLogViewListItem> SChaosVDRecordedLogBrowser::MakeLogItem_AssumesLocked(const TSharedPtr<FChaosVDCachedLogItemEntry> & InLogData)
```

[Разбор связанной реализации](symbols-0122.md#sym-121182)

<a id="sym-121240"></a>

## SChaosVDRecordedLogBrowser::ApplyFiltersAsync

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 235 · prototype

```
void SChaosVDRecordedLogBrowser::ApplyFiltersAsync()
```

[Разбор связанной реализации](symbols-0122.md#sym-121183)

<a id="sym-121241"></a>

## SChaosVDRecordedLogBrowser::ApplyFilterToData_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 237 · prototype

```
void SChaosVDRecordedLogBrowser::ApplyFilterToData_AssumesLocked(TConstArrayView<TSharedPtr<FChaosVDLogViewListItem>> InDataSource,const TSharedRef<TArray<TSharedPtr<FChaosVDLogViewListItem>>> & OutFilteredData)
```

[Разбор связанной реализации](symbols-0122.md#sym-121184)

<a id="sym-121242"></a>

## SChaosVDRecordedLogBrowser::RefreshLogListView

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 238 · prototype

```
void SChaosVDRecordedLogBrowser::RefreshLogListView()
```

[Разбор связанной реализации](symbols-0122.md#sym-121185)

<a id="sym-121243"></a>

## SChaosVDRecordedLogBrowser::HandleItemSelected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 240 · prototype

```
void SChaosVDRecordedLogBrowser::HandleItemSelected(const TSharedPtr<FChaosVDLogViewListItem> & InLogViewListItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0122.md#sym-121186)

<a id="sym-121244"></a>

## SChaosVDRecordedLogBrowser::HandleItemFocused

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 241 · prototype

```
void SChaosVDRecordedLogBrowser::HandleItemFocused(const TSharedPtr<FChaosVDLogViewListItem> & InLogViewListItem)
```

[Разбор связанной реализации](symbols-0122.md#sym-121187)

<a id="sym-121245"></a>

## SChaosVDRecordedLogBrowser::GetLogMessageIndexesForFrame

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 244 · prototype

```
void SChaosVDRecordedLogBrowser::GetLogMessageIndexesForFrame(const TraceServices::ILogProvider & InLogProvider,const FrameType & InFrameData,IndexesContainerType & OutIndexesContainer)
```

[Разбор связанной реализации](symbols-0122.md#sym-121246)

<a id="sym-121246"></a>

## SChaosVDRecordedLogBrowser::GetLogMessageIndexesForFrame

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 283 · function

```
void SChaosVDRecordedLogBrowser::GetLogMessageIndexesForFrame(const TraceServices::ILogProvider & InLogProvider,const FrameType & InFrameData,IndexesContainerType & OutIndexesContainer)
```

AST · строки 283–294

```
285 Вызывает InLogProvider.EnumerateMessages(InFrameData.StartTime, InFrameData.EndTime, [&OutIndexesContainer](const TraceServices::FLogMessageInfo& InMessageInfo) { OutIndexesContainer.Add(InMessageInfo.Index); })
290 Если (OutIndexesContainer.IsEmpty())
292   Вызывает OutIndexesContainer.Add(InLogProvider.BinarySearchClosestByTime(InFrameData.StartTime))
```

<a id="sym-121247"></a>

## SChaosVDRecordedLogBrowser::GetLogMessageIndexesForFrame::__anon3cb891b30102

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogBrowser.h, строка 286 · function

```
SChaosVDRecordedLogBrowser::GetLogMessageIndexesForFrame::__anon3cb891b30102(const TraceServices::FLogMessageInfo& InMessageInfo)
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — [&OutIndexesContainer]
287 Вызывает OutIndexesContainer.Add(InMessageInfo.Index)
```

<a id="sym-121248"></a>

## SChaosVDRecordedLogInstances::~SChaosVDRecordedLogInstances

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.cpp, строка 17 · function

```
SChaosVDRecordedLogInstances::~SChaosVDRecordedLogInstances()
```

AST · строки 17–26

```
19 Вызывает InstancesTabManager->CloseAllAreas()
21 Если (TSharedPtr<FChaosVDEngine> EngineInstance = EngineInstanceWeakPtr.Pin())
23   Вызывает EngineInstance->OnTraceSessionOpened().RemoveAll(this)
24   Вызывает EngineInstance->OnTraceSessionClosed().RemoveAll(this)
```

<a id="sym-121249"></a>

## SChaosVDRecordedLogInstances::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.cpp, строка 28 · function

```
void SChaosVDRecordedLogInstances::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & InOwnerTab,const TSharedRef<FChaosVDEngine> & InEngineInstance)
```

AST · строки 28–58

```
30 Записывает в EngineInstanceWeakPtr значение InEngineInstance
32 Записывает в InstancesTabManager значение FGlobalTabmanager::Get()->NewTabManager(InOwnerTab).ToSharedPtr()
34 Записывает в TabsStack значение FTabManager::NewStack() ->SetHideTabWell(true)
37 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ InstancesTabManager->RestoreFrom(GenerateMainLayout(), InstancesTabManager->GetOwnerTab()->GetParentWindow()).ToSharedRef() ] ]
46 Вызывает InEngineInstance->OnTraceSessionClosed().AddSP(this, &SChaosVDRecordedLogInstances::HandleSessionClosed)
47 Вызывает InEngineInstance->OnTraceSessionOpened().AddSP(this, &SChaosVDRecordedLogInstances::HandleSessionOpened)
49 Объявляет — using namespace UE::TraceBasedDebuggers;
50 Объявляет — TArrayView<FTraceSessionDescriptor> SessionDescriptors = InEngineInstance->GetTraceSessionDescriptors();
51 Если (!SessionDescriptors.IsEmpty())
53   Перебор — for (const FTraceSessionDescriptor& SessionDescriptor : SessionDescriptors)
55     Вызывает HandleSessionOpened(SessionDescriptor)
```

<a id="sym-121250"></a>

## SChaosVDRecordedLogInstances::HandleSessionOpened

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.cpp, строка 60 · function

```
void SChaosVDRecordedLogInstances::HandleSessionOpened(const UE::TraceBasedDebuggers::FTraceSessionDescriptor & InSessionDescriptor)
```

AST · строки 60–67

```
62 Объявляет — FName TabID = GetAvailableTabID();
64 Вызывает ActiveTabsBySessionNameByTabID.Add(TabID, InSessionDescriptor.SessionName)
66 Вызывает InstancesTabManager->TryInvokeTab(TabID)
```

<a id="sym-121251"></a>

## SChaosVDRecordedLogInstances::HandleSessionClosed

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.cpp, строка 69 · function

```
void SChaosVDRecordedLogInstances::HandleSessionClosed(const UE::TraceBasedDebuggers::FTraceSessionDescriptor & InSessionDescriptor)
```

AST · строки 69–78

```
71 Если (TWeakPtr<SDockTab>* ActiveTabForSessionPtrPtr = ActiveTabsBySessionName.Find(InSessionDescriptor.SessionName))
73   Если (TSharedPtr<SDockTab> ActiveTabPtr = ActiveTabForSessionPtrPtr->Pin())
75     Вызывает ActiveTabPtr->RequestCloseTab()
```

<a id="sym-121252"></a>

## SChaosVDRecordedLogInstances::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.cpp, строка 80 · function

```
TSharedRef<SDockTab> SChaosVDRecordedLogInstances::HandleTabSpawnRequest(const FSpawnTabArgs & Args,FName TabSessionID)
```

AST · строки 80–120

```
82 Объявляет — TSharedRef<SDockTab> RecordedLogTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("InnerRecordedOutputLogTabLabel", "Output Log"));
85 Если (ensure(!ActiveTabsByID.Contains(TabSessionID)))
87   Если (const TSharedPtr<FChaosVDEngine> EngineInstance = EngineInstanceWeakPtr.Pin())
89     Объявляет — TSharedRef<SChaosVDRecordedLogBrowser> LogBrowser = SNew(SChaosVDRecordedLogBrowser, EngineInstance.ToSharedRef());
91     Вызывает RecordedLogTab->SetContent(LogBrowser)
93     Вызывает LogBrowser->SetSessionName(ActiveTabsBySessionNameByTabID.FindChecked(TabSessionID))
96   Объявляет — const FString& CurrentSessionNameForTab = ActiveTabsBySessionNameByTabID.FindChecked(TabSessionID);
97   Объявляет — TSharedRef<IToolTip> TabToolTip = FSlateApplicationBase::Get().MakeToolTip(FText::AsCultureInvariant(CurrentSessionNameForTab));
99   Вызывает RecordedLogTab->SetTabToolTipWidget(StaticCastSharedRef<SToolTip>(TabToolTip))
100   Вызывает RecordedLogTab->SetTabIcon(FChaosVDStyle::Get().GetBrush("TabIconOutputLog"))
101   Вызывает RecordedLogTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateSP(this, &SChaosVDRecordedLogInstances::HandleTabClosed, TabSessionID))
104   Вызывает ActiveTabsByID.Add(TabSessionID, RecordedLogTab)
105   Вызывает ActiveTabsBySessionName.Add(ActiveTabsBySessionNameByTabID.FindChecked(TabSessionID), RecordedLogTab)
107 Иначе
109   Вызывает RecordedLogTab->SetContent( SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("ChaosVDEditorLogTabSpawnerError", "Failed to create log browser tab.")) ] )
119 Возвращает RecordedLogTab
```

<a id="sym-121253"></a>

## SChaosVDRecordedLogInstances::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.cpp, строка 122 · function

```
void SChaosVDRecordedLogInstances::HandleTabClosed(TSharedRef<SDockTab> InTabClosed,FName TabSessionID)
```

AST · строки 122–128

```
124 Вызывает AvailableTabIDs.Add(TabSessionID)
125 Вызывает ActiveTabsByID.Remove(TabSessionID)
126 Вызывает ActiveTabsBySessionName.Remove(ActiveTabsBySessionNameByTabID.FindChecked(TabSessionID))
127 Вызывает ActiveTabsBySessionNameByTabID.Remove(TabSessionID)
```

<a id="sym-121254"></a>

## SChaosVDRecordedLogInstances::GenerateTabID

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.cpp, строка 130 · function

```
FName SChaosVDRecordedLogInstances::GenerateTabID()
```

AST · строки 130–139

```
132 Объявляет — static FName PerInstanceLogBrowserTab = FName("RecordedLogInstanceTab");
133 Объявляет — FName NewID = FName(PerInstanceLogBrowserTab, LastInstanceNumberUsed);
134 Операция — LastInstanceNumberUsed++
135 Вызывает InstancesTabManager->RegisterTabSpawner(NewID, FOnSpawnTab::CreateSP(this, &SChaosVDRecordedLogInstances::HandleTabSpawnRequest, NewID))
136 Вызывает TabsStack->AddTab(NewID, ETabState::ClosedTab)
138 Возвращает NewID
```

<a id="sym-121255"></a>

## SChaosVDRecordedLogInstances::GetAvailableTabID

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.cpp, строка 141 · function

```
FName SChaosVDRecordedLogInstances::GetAvailableTabID()
```

AST · строки 141–149

```
143 Если (AvailableTabIDs.IsEmpty())
145   Возвращает GenerateTabID()
148 Возвращает AvailableTabIDs.Pop()
```

<a id="sym-121256"></a>

## SChaosVDRecordedLogInstances::GenerateMainLayout

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.cpp, строка 151 · function

```
TSharedRef<FTabManager::FLayout> SChaosVDRecordedLogInstances::GenerateMainLayout()
```

AST · строки 151–173

```
153 Объявляет — constexpr int32 MaxDefaultTabs = 16;
154 Цикл — for (int32 DefaultTabsCounter = 0; DefaultTabsCounter < MaxDefaultTabs; ++DefaultTabsCounter)
156   Объявляет — FName GeneratedTabID = GenerateTabID();
157   Вызывает AvailableTabIDs.Emplace(GeneratedTabID)
159   Вызывает UE_LOGF(LogChaosVDEditor, Verbose, "[%ls] Generated default log browser tab with ID [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *GeneratedTabID.ToString())
162 Возвращает FTabManager::NewLayout("RecordedLogBrowser_Layout") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->SetExtensionId("TopLevelArea") ->Split ( TabsStack.ToSharedRef() ) )
```

<a id="sym-121257"></a>

## SChaosVDRecordedLogInstances::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.h, строка 23 · function

```
SChaosVDRecordedLogInstances::SLATE_BEGIN_ARGS(SChaosVDRecordedLogInstances)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-121258"></a>

## SChaosVDRecordedLogInstances::~SChaosVDRecordedLogInstances

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.h, строка 28 · prototype

```
SLATE_END_ARGS () SChaosVDRecordedLogInstances::~SChaosVDRecordedLogInstances()
```

Реализация для этой записи пока не установлена.

<a id="sym-121259"></a>

## SChaosVDRecordedLogInstances::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.h, строка 30 · prototype

```
void SChaosVDRecordedLogInstances::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & InOwnerTab,const TSharedRef<FChaosVDEngine> & InEngineInstance)
```

[Разбор связанной реализации](symbols-0122.md#sym-121249)

<a id="sym-121260"></a>

## SChaosVDRecordedLogInstances::HandleSessionOpened

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.h, строка 34 · prototype

```
void SChaosVDRecordedLogInstances::HandleSessionOpened(const UE::TraceBasedDebuggers::FTraceSessionDescriptor & InSessionDescriptor)
```

[Разбор связанной реализации](symbols-0122.md#sym-121250)

<a id="sym-121261"></a>

## SChaosVDRecordedLogInstances::HandleSessionClosed

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.h, строка 35 · prototype

```
void SChaosVDRecordedLogInstances::HandleSessionClosed(const UE::TraceBasedDebuggers::FTraceSessionDescriptor & InSessionDescriptor)
```

[Разбор связанной реализации](symbols-0122.md#sym-121251)

<a id="sym-121262"></a>

## SChaosVDRecordedLogInstances::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.h, строка 37 · prototype

```
TSharedRef<SDockTab> SChaosVDRecordedLogInstances::HandleTabSpawnRequest(const FSpawnTabArgs & Args,FName TabSessionID)
```

[Разбор связанной реализации](symbols-0122.md#sym-121252)

<a id="sym-121263"></a>

## SChaosVDRecordedLogInstances::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.h, строка 39 · prototype

```
void SChaosVDRecordedLogInstances::HandleTabClosed(TSharedRef<SDockTab> InTabClosed,FName TabSessionID)
```

[Разбор связанной реализации](symbols-0122.md#sym-121253)

<a id="sym-121264"></a>

## SChaosVDRecordedLogInstances::GenerateTabID

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.h, строка 40 · prototype

```
FName SChaosVDRecordedLogInstances::GenerateTabID()
```

[Разбор связанной реализации](symbols-0122.md#sym-121254)

<a id="sym-121265"></a>

## SChaosVDRecordedLogInstances::GetAvailableTabID

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.h, строка 42 · prototype

```
FName SChaosVDRecordedLogInstances::GetAvailableTabID()
```

[Разбор связанной реализации](symbols-0122.md#sym-121255)

<a id="sym-121266"></a>

## SChaosVDRecordedLogInstances::GenerateMainLayout

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogInstances.h, строка 44 · prototype

```
TSharedRef<FTabManager::FLayout> SChaosVDRecordedLogInstances::GenerateMainLayout()
```

[Разбор связанной реализации](symbols-0122.md#sym-121256)

<a id="sym-121267"></a>

## SChaosVDLogViewRow::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.cpp, строка 11 · function

```
void SChaosVDLogViewRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 11–18

```
13 Записывает в Item значение InArgs._Item
14 Объявляет — FSuperRowType::FArguments Args = FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow"));
17 Вызывает SMultiColumnTableRow<TSharedPtr<const FChaosVDLogViewListItem>>::Construct(Args, InOwnerTableView)
```

<a id="sym-121268"></a>

## SChaosVDLogViewRow::GenerateTextWidgetFromText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.cpp, строка 20 · function

```
TSharedRef<SWidget> SChaosVDLogViewRow::GenerateTextWidgetFromText(const FText & Text,const FLinearColor & InColor)
```

AST · строки 20–29

```
22 Объявляет — constexpr float MarginLeft = 4.0f;
23 Объявляет — constexpr float NoMargin = 0.0f;
25 Возвращает SNew(STextBlock) .Margin(FMargin(MarginLeft, NoMargin, NoMargin, NoMargin)) .ColorAndOpacity(InColor) .Text(Text)
```

<a id="sym-121269"></a>

## SChaosVDLogViewRow::GenerateWidgetForColumn

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.cpp, строка 31 · function

```
TSharedRef<SWidget> SChaosVDLogViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 31–80

```
33 Если (!Item)
35   Возвращает SNullWidget::NullWidget
38 Объявляет — TSharedPtr<const FChaosVDCachedLogItemEntry> LogEntryDataPtr = Item->ItemWeakPtr.Pin();
39 Если (!LogEntryDataPtr)
41   Возвращает SNullWidget::NullWidget
44 Объявляет — FLinearColor LogLineColor = FLinearColor::White;
45 Если (LogEntryDataPtr->Verbosity == ELogVerbosity::Error)
47   Записывает в LogLineColor значение FLinearColor::Red
49 Иначе
49   Если (LogEntryDataPtr->Verbosity == ELogVerbosity::Warning)
51     Записывает в LogLineColor значение FLinearColor::Yellow
54 Если (ColumnName == SChaosVDRecordedLogView::ColumnNames.Time)
56   Объявляет — static const FNumberFormattingOptions RecordedTimeFormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(3) .SetMaximumFractionalDigits(3);
60   Объявляет — const FText RecordingTimeSecondsAsText = FText::AsNumber(LogEntryDataPtr->Time, &RecordedTimeFormatOptions);
61   Возвращает GenerateTextWidgetFromText(FText::FormatOrdered(FText::AsCultureInvariant("{0}s"), RecordingTimeSecondsAsText), LogLineColor)
64 Если (ColumnName == SChaosVDRecordedLogView::ColumnNames.Verbosity)
66   Возвращает GenerateTextWidgetFromText(FText::FromString(::ToString(LogEntryDataPtr->Verbosity)), LogLineColor)
69 Если (ColumnName == SChaosVDRecordedLogView::ColumnNames.Category)
71   Возвращает GenerateTextWidgetFromText(FText::FromName(LogEntryDataPtr->Category), LogLineColor)
74 Если (ColumnName == SChaosVDRecordedLogView::ColumnNames.Message)
76   Возвращает GenerateTextWidgetFromText(FText::FromString(LogEntryDataPtr->Message), LogLineColor)
79 Возвращает SNullWidget::NullWidget
```

<a id="sym-121270"></a>

## SChaosVDRecordedLogView::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.cpp, строка 82 · function

```
void SChaosVDRecordedLogView::Construct(const FArguments & InArgs)
```

AST · строки 82–128

```
84 Записывает в ItemSelectedDelegate значение InArgs._OnItemSelected
85 Записывает в ItemFocusedDelegate значение InArgs._OnItemFocused
87 Объявляет — constexpr float BottomPadding = 2.0f;
88 Объявляет — constexpr float NoPadding = 0.0f;
90 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(NoPadding, NoPadding, NoPadding, BottomPadding) [ SAssignNew(LogListWidget, SListView<TSharedPtr<FChaosVDLogViewListItem>>) .OnGenerateRow(this, &SChaosVDRecordedLogView::GenerateLogEntryRow) .OnSelectionChanged(this, &SChaosVDRecordedLogView::LogItemSelectionChanged) .OnMouseButtonDoubleClick(this, &SChaosVDRecordedLogView::HandleFocusRequest) .SelectionMode(ESelectionMode::Type::Multi) .ListItemsSource(&InternalItemSourceData) .HeaderRow ( // TODO: Add sort support for the columns SNew(SHeaderRow) +SHeaderRow::Column(ColumnNames.Time) .SortMode(EColumnSortMode::None) .ManualWidth(80.0f) .DefaultLabel(LOCTEXT("LogTimeHeader", "Time")) +SHeaderRow::Column(ColumnNames.Category) .SortMode(EColumnSortMode::None) .ManualWidth(160.0f) .DefaultLabel(LOCTEXT("LogCategoryHeader", "Category")) +SHeaderRow::Column(ColumnNames.Verbosity) .SortMode(EColumnSortMode::None) .ManualWidth(80.0f) .DefaultLabel(LOCTEXT("LogVerbosityHeader", "Verbosity")) +SHeaderRow::Column(ColumnNames.Message) .SortMode(EColumnSortMode::None) .FillWidth(1.0f) .DefaultLabel(LOCTEXT("LogMessageHeader", "Message")) ) ] ]
```

<a id="sym-121271"></a>

## SChaosVDRecordedLogView::GenerateLogEntryRow

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.cpp, строка 130 · function

```
TSharedRef<ITableRow> SChaosVDRecordedLogView::GenerateLogEntryRow(TSharedPtr<FChaosVDLogViewListItem> LogEntryData,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 130–148

```
132 Если (!LogEntryData)
134   Возвращает SNew(STableRow< TSharedPtr<FString> >, OwnerTable) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("SChaosVDSceneQueryListErrorMessage", "Failed to read data for solver.")) ] ]
146 Возвращает SNew(SChaosVDLogViewRow, OwnerTable) .Item(LogEntryData)
```

<a id="sym-121272"></a>

## SChaosVDRecordedLogView::LogItemSelectionChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.cpp, строка 150 · function

```
void SChaosVDRecordedLogView::LogItemSelectionChanged(TSharedPtr<FChaosVDLogViewListItem> SelectedLogItem,ESelectInfo::Type Type)
```

Передаёт управление ItemSelectedDelegate.ExecuteIfBound с аргументами SelectedLogItem, Type. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает ItemSelectedDelegate.ExecuteIfBound(SelectedLogItem, Type)
```

<a id="sym-121273"></a>

## SChaosVDRecordedLogView::SelectItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.cpp, строка 155 · function

```
void SChaosVDRecordedLogView::SelectItem(const TSharedPtr<FChaosVDLogViewListItem> & ItemToSelect,ESelectInfo::Type Type)
```

AST · строки 155–165

```
157 Если (LogListWidget->IsItemSelected(ItemToSelect))
159   Завершает вызов без значения
162 Объявляет — constexpr bool bIsSelected = true;
163 Вызывает LogListWidget->SetItemSelection(ItemToSelect, bIsSelected, Type)
164 Вызывает LogListWidget->RequestScrollIntoView(ItemToSelect)
```

<a id="sym-121274"></a>

## SChaosVDRecordedLogView::SelectItems

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.cpp, строка 167 · function

```
void SChaosVDRecordedLogView::SelectItems(TConstArrayView<TSharedPtr<FChaosVDLogViewListItem>> ItemsToSelect,ESelectInfo::Type Type)
```

AST · строки 167–173

```
169 Перебор — for (TSharedPtr<FChaosVDLogViewListItem> Item : ItemsToSelect)
171   Вызывает SelectItem(Item, ESelectInfo::Direct)
```

<a id="sym-121275"></a>

## SChaosVDRecordedLogView::GetSelectedItems

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.cpp, строка 175 · function

```
int32 SChaosVDRecordedLogView::GetSelectedItems(TArray<TSharedPtr<FChaosVDLogViewListItem>> & OutItems)
```

Возвращает результат LogListWidget->GetSelectedItems с аргументами OutItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает LogListWidget->GetSelectedItems(OutItems)
```

<a id="sym-121276"></a>

## SChaosVDRecordedLogView::ClearSelection

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.cpp, строка 180 · function

```
void SChaosVDRecordedLogView::ClearSelection()
```

Передаёт управление LogListWidget->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает LogListWidget->ClearSelection()
```

<a id="sym-121277"></a>

## SChaosVDRecordedLogView::SetSourceList

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.cpp, строка 185 · function

```
void SChaosVDRecordedLogView::SetSourceList(const TSharedPtr<TArray<TSharedPtr<FChaosVDLogViewListItem>>> & InSourceList)
```

AST · строки 185–189

```
187 Вызывает LogListWidget->SetItemsSource(InSourceList.Get())
188 Вызывает LogListWidget->RebuildList()
```

<a id="sym-121278"></a>

## SChaosVDRecordedLogView::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.cpp, строка 191 · function

```
void SChaosVDRecordedLogView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление SCompoundWidget::Tick с аргументами AllottedGeometry, InCurrentTime, InDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-121279"></a>

## SChaosVDRecordedLogView::HandleFocusRequest

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.cpp, строка 196 · function

```
void SChaosVDRecordedLogView::HandleFocusRequest(TSharedPtr<FChaosVDLogViewListItem> InFocusedItem)
```

Передаёт управление ItemFocusedDelegate.ExecuteIfBound с аргументами InFocusedItem. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает ItemFocusedDelegate.ExecuteIfBound(InFocusedItem)
```

<a id="sym-121280"></a>

## SChaosVDLogViewRow::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.h, строка 39 · function

```
SChaosVDLogViewRow::SLATE_BEGIN_ARGS(SChaosVDLogViewRow)
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-121281"></a>

## SChaosVDLogViewRow::SLATE_ARGUMENT

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.h, строка 42 · prototype

```
SChaosVDLogViewRow::SLATE_ARGUMENT(TSharedPtr<FChaosVDLogViewListItem>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-121282"></a>

## SChaosVDLogViewRow::GenerateWidgetForColumn

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.h, строка 48 · prototype

```
TSharedRef<SWidget> SChaosVDLogViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0122.md#sym-121269)

<a id="sym-121283"></a>

## SChaosVDLogViewRow::GenerateTextWidgetFromText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.h, строка 50 · prototype

```
TSharedRef<SWidget> SChaosVDLogViewRow::GenerateTextWidgetFromText(const FText & Text,const FLinearColor & InColor=FLinearColor::White)
```

[Разбор связанной реализации](symbols-0122.md#sym-121268)

<a id="sym-121284"></a>

## SChaosVDRecordedLogView::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.h, строка 62 · function

```
SChaosVDRecordedLogView::SLATE_BEGIN_ARGS(SChaosVDRecordedLogView)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-121285"></a>

## SChaosVDRecordedLogView::SLATE_EVENT

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.h, строка 63 · prototype

```
SChaosVDRecordedLogView::SLATE_EVENT(FChaosVDLogIetmItemSelected,OnItemSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-121286"></a>

## SChaosVDRecordedLogView::GetSelectedItems

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.h, строка 69 · prototype

```
int32 SChaosVDRecordedLogView::GetSelectedItems(TArray<TSharedPtr<FChaosVDLogViewListItem>> & OutItems)
```

[Разбор связанной реализации](symbols-0122.md#sym-121275)

<a id="sym-121287"></a>

## SChaosVDRecordedLogView::SelectItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.h, строка 70 · prototype

```
void SChaosVDRecordedLogView::SelectItem(const TSharedPtr<FChaosVDLogViewListItem> & ItemToSelect,ESelectInfo::Type Type)
```

[Разбор связанной реализации](symbols-0122.md#sym-121273)

<a id="sym-121288"></a>

## SChaosVDRecordedLogView::SelectItems

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.h, строка 71 · prototype

```
void SChaosVDRecordedLogView::SelectItems(TConstArrayView<TSharedPtr<FChaosVDLogViewListItem>> ItemsToSelect,ESelectInfo::Type Type)
```

[Разбор связанной реализации](symbols-0122.md#sym-121274)

<a id="sym-121289"></a>

## SChaosVDRecordedLogView::ClearSelection

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.h, строка 72 · prototype

```
void SChaosVDRecordedLogView::ClearSelection()
```

[Разбор связанной реализации](symbols-0122.md#sym-121276)

<a id="sym-121290"></a>

## SChaosVDRecordedLogView::SetSourceList

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.h, строка 74 · prototype

```
void SChaosVDRecordedLogView::SetSourceList(const TSharedPtr<TArray<TSharedPtr<FChaosVDLogViewListItem>>> & InSourceList)
```

[Разбор связанной реализации](symbols-0122.md#sym-121277)

<a id="sym-121291"></a>

## SChaosVDRecordedLogView::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.h, строка 76 · prototype

```
void SChaosVDRecordedLogView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0122.md#sym-121278)

<a id="sym-121292"></a>

## SChaosVDRecordedLogView::HandleFocusRequest

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.h, строка 80 · prototype

```
void SChaosVDRecordedLogView::HandleFocusRequest(TSharedPtr<FChaosVDLogViewListItem> InFocusedItem)
```

[Разбор связанной реализации](symbols-0122.md#sym-121279)

<a id="sym-121293"></a>

## SChaosVDRecordedLogView::GenerateLogEntryRow

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.h, строка 82 · prototype

```
TSharedRef<ITableRow> SChaosVDRecordedLogView::GenerateLogEntryRow(TSharedPtr<FChaosVDLogViewListItem> LogEntryData,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0122.md#sym-121271)

<a id="sym-121294"></a>

## SChaosVDRecordedLogView::LogItemSelectionChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDRecordedLogView.h, строка 84 · prototype

```
void SChaosVDRecordedLogView::LogItemSelectionChanged(TSharedPtr<FChaosVDLogViewListItem> SelectedLogItem,ESelectInfo::Type Type)
```

[Разбор связанной реализации](symbols-0122.md#sym-121272)

<a id="sym-121295"></a>

## SChaosVDSceneQueryBrowser::~SChaosVDSceneQueryBrowser

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 30 · function

```
SChaosVDSceneQueryBrowser::~SChaosVDSceneQueryBrowser()
```

AST · строки 30–38

```
32 Вызывает UnregisterSceneEvents()
34 Если (UChaosVDSceneQueriesVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDSceneQueriesVisualizationSettings>())
36   Вызывает Settings->OnSettingsChanged().RemoveAll(this)
```

<a id="sym-121296"></a>

## SChaosVDSceneQueryBrowser::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 40 · function

```
void SChaosVDSceneQueryBrowser::Construct(const FArguments & InArgs,TWeakPtr<FChaosVDScene> Scene,TWeakPtr<FEditorModeTools> EditorModeTools)
```

AST · строки 40–113

```
42 Записывает в SceneWeakPtr значение Scene
43 Записывает в EditorModeToolsWeakPtr значение EditorModeTools
45 Записывает в FilteredCachedTreeItems значение MakeShared<TArray<TSharedPtr<FChaosVDSceneQueryTreeItem>>>()
48 Объявляет — constexpr float NoPadding = 0.0f;
49 Объявляет — constexpr float MainContentBoxHorizontalPadding = 2.0f;
50 Объявляет — constexpr float MainContentBoxVerticalPadding = 5.0f;
51 Объявляет — constexpr float StatusBarSlotVerticalPadding = 1.0f;
52 Объявляет — constexpr float StatusBarInnerVerticalPadding = 9.0f;
53 Объявляет — constexpr float StatusBarInnerHorizontalPadding = 14.0f;
55 Вызывает RegisterMainToolbarMenu()
57 Вызывает RegisterSceneEvents()
59 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(NoPadding) [ GenerateMainToolbarWidget() ] +SVerticalBox::Slot() .Padding(MainContentBoxHorizontalPadding, MainContentBoxVerticalPadding, MainContentBoxHorizontalPadding, NoPadding) .AutoHeight() [ SNew(SChaosVDWarningMessageBox) .Visibility(this, &SChaosVDSceneQueryBrowser::GetUpdatesPausedMessageVisibility) .WarningText(LOCTEXT("SceneQueryBrowserDataNoAvailableMessage", "Browser data updates disabled during playback...")) ] +SVerticalBox::Slot() .Padding(MainContentBoxHorizontalPadding, MainContentBoxVerticalPadding, MainContentBoxHorizontalPadding, NoPadding) .FillHeight(1.0f) [ SAssignNew(SceneQueryTreeWidget, SChaosVDSceneQueryTree) .IsEnabled(this, &SChaosVDSceneQueryBrowser::GetQueryTreeWidgetEnabled) .OnItemSelected(this, &SChaosVDSceneQueryBrowser::HandleTreeItemSelected) .OnItemFocused(this, &SChaosVDSceneQueryBrowser::HandleTreeItemFocused) ] +SVerticalBox::Slot() .Padding(NoPadding, StatusBarSlotVerticalPadding, NoPadding, StatusBarSlotVerticalPadding) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header") ) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(StatusBarInnerHorizontalPadding, StatusBarInnerVerticalPadding)) [ SNew(STextBlock) .Text(this, &SChaosVDSceneQueryBrowser::GetFilterStatusText) .ColorAndOpacity(this, &SChaosVDSceneQueryBrowser::GetFilterStatusTextColor) ] ] +SVerticalBox::Slot() .AutoHeight() [ GenerateQueriesPlaybackControls() ] ]
107 Если (UChaosVDSceneQueriesVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDSceneQueriesVisualizationSettings>())
109   Вызывает Settings->OnSettingsChanged().AddSP(this, &SChaosVDSceneQueryBrowser::HandleSettingsChanged)
111   Вызывает HandleSettingsChanged(Settings)
```

<a id="sym-121297"></a>

## SChaosVDSceneQueryBrowser::RegisterSceneEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 115 · function

```
void SChaosVDSceneQueryBrowser::RegisterSceneEvents()
```

AST · строки 115–127

```
117 Если (const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
119   Вызывает ScenePtr->OnSolverVisibilityUpdated().AddRaw(this, &SChaosVDSceneQueryBrowser::HandleSolverVisibilityChanged)
121   Вызывает ScenePtr->OnSceneUpdated().AddRaw(this, &SChaosVDSceneQueryBrowser::HandleSceneUpdated)
122   Если (TSharedPtr<FChaosVDSolverDataSelection> SelectionObject = ScenePtr->GetSolverDataSelectionObject().Pin())
124     Вызывает SelectionObject->GetDataSelectionChangedDelegate().AddRaw(this, &SChaosVDSceneQueryBrowser::HandleExternalSelectionEvent)
```

<a id="sym-121298"></a>

## SChaosVDSceneQueryBrowser::UnregisterSceneEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 129 · function

```
void SChaosVDSceneQueryBrowser::UnregisterSceneEvents()
```

AST · строки 129–141

```
131 Если (const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
133   Вызывает ScenePtr->OnSceneUpdated().RemoveAll(this)
134   Вызывает ScenePtr->OnSolverVisibilityUpdated().RemoveAll(this)
136   Если (TSharedPtr<FChaosVDSolverDataSelection> SelectionObject = ScenePtr->GetSolverDataSelectionObject().Pin())
138     Вызывает SelectionObject->GetDataSelectionChangedDelegate().RemoveAll(this)
```

<a id="sym-121299"></a>

## SChaosVDSceneQueryBrowser::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 143 · function

```
void SChaosVDSceneQueryBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 143–154

```
145 Если (!bIsUpToDate && CanUpdate())
147   Вызывает UpdateBrowserContents()
150 Если (bNeedsToUpdateSettings)
152   Вызывает ApplySettingsChange()
```

<a id="sym-121300"></a>

## SChaosVDSceneQueryBrowser::SelectSceneQuery

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 156 · function

```
void SChaosVDSceneQueryBrowser::SelectSceneQuery(const TSharedPtr<const FChaosVDQueryDataWrapper> & InQuery,ESelectInfo::Type Type)
```

AST · строки 156–162

```
158 Если (TSharedPtr<FChaosVDSceneQueryTreeItem>* ItemFound = CachedTreeItemsByID.Find(HashCombineFast(InQuery->ID, InQuery->WorldSolverID)))
160   Вызывает SelectSceneQuery(*ItemFound, Type)
```

<a id="sym-121301"></a>

## SChaosVDSceneQueryBrowser::SelectSceneQuery

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 164 · function

```
void SChaosVDSceneQueryBrowser::SelectSceneQuery(const TSharedPtr<FChaosVDSceneQueryTreeItem> & SceneQueryTreeItem,ESelectInfo::Type Type)
```

AST · строки 164–176

```
166 Объявляет — TSharedPtr<SChaosVDSceneQueryTree> SceneQueryTreeWidgetPtr = SceneQueryTreeWidget.Pin();
167 Если (!SceneQueryTreeWidgetPtr)
169   Завершает вызов без значения
172 Если (SceneQueryTreeItem)
174   Вызывает SceneQueryTreeWidgetPtr->SelectItem(SceneQueryTreeItem, Type)
```

<a id="sym-121302"></a>

## SChaosVDSceneQueryBrowser::HandleExternalSelectionEvent

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 178 · function

```
void SChaosVDSceneQueryBrowser::HandleExternalSelectionEvent(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InDataSelectionHandle)
```

AST · строки 178–188

```
180 Объявляет — TSharedPtr<FChaosVDQueryDataWrapper> SelectedQueryDataPtr = InDataSelectionHandle ? InDataSelectionHandle->GetDataAsShared<FChaosVDQueryDataWrapper>() : nullptr;
181 Если (!SelectedQueryDataPtr)
183   Завершает вызов без значения
186 Вызывает SelectSceneQuery(SelectedQueryDataPtr, ESelectInfo::Type::Direct)
187 Вызывает UpdateAllTreeItemsVisibility()
```

<a id="sym-121303"></a>

## SChaosVDSceneQueryBrowser::HandleSolverVisibilityChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 190 · function

```
void SChaosVDSceneQueryBrowser::HandleSolverVisibilityChanged(int32 SolverID,bool bNewVisibility)
```

AST · строки 190–201

```
192 Записывает в CachedSolverVisibilityByID.FindOrAdd(SolverID) значение bNewVisibility
194 Перебор — for (const TSharedPtr<FChaosVDSceneQueryTreeItem>& TreeItem : UnfilteredCachedTreeItems)
196   Если (TreeItem && TreeItem->OwnerSolverID == SolverID)
198     Вызывает UpdateTreeItemVisibility(TreeItem)
```

<a id="sym-121304"></a>

## SChaosVDSceneQueryBrowser::RegisterMainToolbarMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 203 · function

```
void SChaosVDSceneQueryBrowser::RegisterMainToolbarMenu()
```

AST · строки 203–261

```
205 Объявляет — const UToolMenus* ToolMenus = UToolMenus::Get();
206 Если (ToolMenus->IsMenuRegistered(ToolBarName))
208   Завершает вызов без значения
211 Объявляет — UToolMenu* ToolBar = UToolMenus::Get()->RegisterMenu(ToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
213 Объявляет — FName MenuSection("SceneQueryBrowser.Toolbar.Settings");
214 Объявляет — FText MenuSectionLabel = LOCTEXT("SceneQueryBrowserMenuLabel", "Scene Query Visualization Settings");
215 Объявляет — FText FlagsMenuLabel = LOCTEXT("SceneQueryBrowserVisFlagsMenuLabel", "Visualization Flags");
216 Объявляет — FText FlagsMenuTooltip = LOCTEXT("SceneQueryBrowserVisFlagsMenuToolTip", "Set of flags to enable/disable visibility of specific types of scene query data");
217 Объявляет — FSlateIcon FlagsMenuIcon = FSlateIcon(FChaosVDStyle::Get().GetStyleSetName(), TEXT("SceneQueriesInspectorIcon"));
219 Объявляет — FText SettingsMenuLabel = LOCTEXT("SceneQueryBrowserVisSettingsMenuLabel", "General Settings");
220 Объявляет — FText SettingsMenuTooltip = LOCTEXT("SceneQueryBrowserVisMenuToolTip", "Options to change how the recorded scene query data is debug drawn");
222 Объявляет — using namespace Chaos::VisualDebugger::Utils;
223 Вызывает CreateVisualizationOptionsMenuSections<UChaosVDSceneQueriesVisualizationSettings, EChaosVDSceneQueryVisualizationFlags>(ToolBar, MenuSection, MenuSectionLabel, FlagsMenuLabel, FlagsMenuTooltip, FlagsMenuIcon, SettingsMenuLabel, SettingsMenuTooltip)
225 Объявляет — FToolMenuSection& Section = ToolBar->AddSection(TEXT("SceneQueryBrowser.Toolbar"));
227 Вызывает Section.AddSeparator(NAME_None)
229 Вызывает Section.AddDynamicEntry("SearchBar", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UChaosVDSceneQueryBrowserToolbarMenuContext* Context = InSection.FindContext<UChaosVDSceneQueryBrowserToolbarMenuContext>(); TSharedRef<SChaosVDSceneQueryBrowser> BrowserWidget = Context->BrowserInstance.Pin().ToSharedRef(); InSection.AddEntry( FToolMenuEntry::InitWidget( "SearchBar", BrowserWidget->GenerateSearchBarWidget(), FText::GetEmpty(), false, false )); }))
245 Вызывает Section.AddDynamicEntry("VisualizationModes", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UChaosVDSceneQueryBrowserToolbarMenuContext* Context = InSection.FindContext<UChaosVDSceneQueryBrowserToolbarMenuContext>(); TSharedRef<SChaosVDSceneQueryBrowser> BrowserWidget = Context->BrowserInstance.Pin().ToSharedRef(); InSection.AddSeparator(NAME_None); InSection.AddEntry( FToolMenuEntry::InitWidget( "VisualizationModes", BrowserWidget->GenerateQueryVisualizationModeWidget(), FText::GetEmpty(), false, false )); }))
```

<a id="sym-121305"></a>

## SChaosVDSceneQueryBrowser::RegisterMainToolbarMenu::__anonf0ddeec80102

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 230 · function

```
SChaosVDSceneQueryBrowser::RegisterMainToolbarMenu::__anonf0ddeec80102(FToolMenuSection& InSection)
```

Лямбда AST · строки 230–243

```
229 Захват лямбды — []
231 Объявляет — const UChaosVDSceneQueryBrowserToolbarMenuContext* Context = InSection.FindContext<UChaosVDSceneQueryBrowserToolbarMenuContext>();
232 Объявляет — TSharedRef<SChaosVDSceneQueryBrowser> BrowserWidget = Context->BrowserInstance.Pin().ToSharedRef();
234 Вызывает InSection.AddEntry( FToolMenuEntry::InitWidget( "SearchBar", BrowserWidget->GenerateSearchBarWidget(), FText::GetEmpty(), false, false ))
```

<a id="sym-121306"></a>

## SChaosVDSceneQueryBrowser::RegisterMainToolbarMenu::__anonf0ddeec80202

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 246 · function

```
SChaosVDSceneQueryBrowser::RegisterMainToolbarMenu::__anonf0ddeec80202(FToolMenuSection& InSection)
```

Лямбда AST · строки 246–260

```
245 Захват лямбды — []
247 Объявляет — const UChaosVDSceneQueryBrowserToolbarMenuContext* Context = InSection.FindContext<UChaosVDSceneQueryBrowserToolbarMenuContext>();
248 Объявляет — TSharedRef<SChaosVDSceneQueryBrowser> BrowserWidget = Context->BrowserInstance.Pin().ToSharedRef();
250 Вызывает InSection.AddSeparator(NAME_None)
252 Вызывает InSection.AddEntry( FToolMenuEntry::InitWidget( "VisualizationModes", BrowserWidget->GenerateQueryVisualizationModeWidget(), FText::GetEmpty(), false, false ))
```

<a id="sym-121307"></a>

## SChaosVDSceneQueryBrowser::GenerateMainToolbarWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 263 · function

```
TSharedRef<SWidget> SChaosVDSceneQueryBrowser::GenerateMainToolbarWidget()
```

AST · строки 263–275

```
265 Вызывает RegisterMainToolbarMenu()
267 Объявляет — FToolMenuContext MenuContext;
269 Объявляет — UChaosVDSceneQueryBrowserToolbarMenuContext* CommonContextObject = NewObject<UChaosVDSceneQueryBrowserToolbarMenuContext>();
270 Записывает в CommonContextObject->BrowserInstance значение SharedThis(this)
272 Вызывает MenuContext.AddObject(CommonContextObject)
274 Возвращает UToolMenus::Get()->GenerateWidget(ToolBarName, MenuContext)
```

<a id="sym-121308"></a>

## SChaosVDSceneQueryBrowser::GenerateSearchBarWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 277 · function

```
TSharedRef<SWidget> SChaosVDSceneQueryBrowser::GenerateSearchBarWidget()
```

AST · строки 277–285

```
279 Объявляет — TSharedPtr<SWidget> SearchBox = SNew(SSearchBox) .IsEnabled(this, &SChaosVDSceneQueryBrowser::GetQueryTreeWidgetEnabled) // If the tree widget is disabled, we can't serach .HintText(FText::FromString(TEXT("Search..."))) .OnTextChanged(this, &SChaosVDSceneQueryBrowser::HandleSearchTextChanged);
284 Возвращает SearchBox.ToSharedRef()
```

<a id="sym-121309"></a>

## SChaosVDSceneQueryBrowser::GenerateQueryVisualizationModeWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 287 · function

```
TSharedRef<SWidget> SChaosVDSceneQueryBrowser::GenerateQueryVisualizationModeWidget()
```

AST · строки 287–310

```
289 Объявляет — TAttribute<int32> GetCurrentMode;
290 Вызывает GetCurrentMode.BindLambda([]() { if (UChaosVDSceneQueriesVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDSceneQueriesVisualizationSettings>()) { return static_cast<int32>(Settings->CurrentVisualizationMode); } return 0; })
299 Объявляет — SEnumComboBox::FOnEnumSelectionChanged ValueChangedDelegate;
300 Вызывает ValueChangedDelegate.BindLambda([](int32 NewValue, ESelectInfo::Type) { if (UChaosVDSceneQueriesVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDSceneQueriesVisualizationSettings>()) { Settings->CurrentVisualizationMode = static_cast<EChaosVDSQFrameVisualizationMode>(NewValue); Settings->OnSettingsChanged().Broadcast(Settings); } })
309 Возвращает Chaos::VisualDebugger::Utils::MakeEnumMenuEntryWidget<EChaosVDSQFrameVisualizationMode>(LOCTEXT("SQVisualizationModeModeMenuLabel", "Visualization Mode"), MoveTemp(ValueChangedDelegate), MoveTemp(GetCurrentMode))
```

<a id="sym-121310"></a>

## SChaosVDSceneQueryBrowser::GenerateQueryVisualizationModeWidget::__anonf0ddeec80302

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 291 · function

```
SChaosVDSceneQueryBrowser::GenerateQueryVisualizationModeWidget::__anonf0ddeec80302()
```

Лямбда AST · строки 291–297

```
290 Захват лямбды — []
292 Если (UChaosVDSceneQueriesVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDSceneQueriesVisualizationSettings>())
294   Возвращает static_cast<int32>(Settings->CurrentVisualizationMode)
296 Возвращает 0
```

<a id="sym-121311"></a>

## SChaosVDSceneQueryBrowser::GenerateQueryVisualizationModeWidget::__anonf0ddeec80402

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 301 · function

```
SChaosVDSceneQueryBrowser::GenerateQueryVisualizationModeWidget::__anonf0ddeec80402(int32 NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 301–307

```
300 Захват лямбды — []
302 Если (UChaosVDSceneQueriesVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDSceneQueriesVisualizationSettings>())
304   Записывает в Settings->CurrentVisualizationMode значение static_cast<EChaosVDSQFrameVisualizationMode>(NewValue)
305   Вызывает Settings->OnSettingsChanged().Broadcast(Settings)
```

<a id="sym-121312"></a>

## SChaosVDSceneQueryBrowser::GetUpdatesPausedMessageVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 312 · function

```
EVisibility SChaosVDSceneQueryBrowser::GetUpdatesPausedMessageVisibility() const
```

AST · строки 312–315

```
314 Возвращает !bIsUpToDate && !CanUpdate() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-121313"></a>

## SChaosVDSceneQueryBrowser::HandleSearchTextChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 317 · function

```
void SChaosVDSceneQueryBrowser::HandleSearchTextChanged(const FText & NewText)
```

AST · строки 317–321

```
319 Записывает в CurrentTextFilter значение NewText
320 Записывает в bIsUpToDate значение false
```

<a id="sym-121314"></a>

## SChaosVDSceneQueryBrowser::HandleSettingsChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 323 · function

```
void SChaosVDSceneQueryBrowser::HandleSettingsChanged(UObject * SettingsObject)
```

Выполняет присваивание bNeedsToUpdateSettings из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 323–326

```
325 Записывает в bNeedsToUpdateSettings значение true
```

<a id="sym-121315"></a>

## SChaosVDSceneQueryBrowser::ApplySettingsChange

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 328 · function

```
void SChaosVDSceneQueryBrowser::ApplySettingsChange()
```

AST · строки 328–370

```
330 Объявляет — UChaosVDSceneQueriesVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDSceneQueriesVisualizationSettings>();
331 Если (!Settings)
333   Завершает вызов без значения
336 Записывает в CurrentVisualizationMode значение Settings->CurrentVisualizationMode
338 Вызывает UpdateBrowserContents()
340 Выбор ветви — switch (CurrentVisualizationMode)
342   Ветка EChaosVDSQFrameVisualizationMode::AllEnabledQueries
344     Записывает в CurrentPlaybackIndex значение 0
345     Выходит из ближайшего цикла или switch — break;
347   Ветка EChaosVDSQFrameVisualizationMode::PerSolverRecordingOrder
350     Если (FilteredCachedTreeItems->IsValidIndex(CurrentPlaybackIndex))
352       Вызывает SelectSceneQuery((*FilteredCachedTreeItems)[CurrentPlaybackIndex], ESelectInfo::Type::OnMouseClick)
354     Выходит из ближайшего цикла или switch — break;
356   Ветка default
357     Выходит из ближайшего цикла или switch — break;
360 Если (TSharedPtr<FEditorModeTools> EditorModeToolsPtr = EditorModeToolsWeakPtr.Pin())
363   Если (FEditorViewportClient* ViewportClient = EditorModeToolsPtr->GetFocusedViewportClient())
365     Вызывает ViewportClient->Invalidate()
369 Записывает в bNeedsToUpdateSettings значение false
```

<a id="sym-121316"></a>

## SChaosVDSceneQueryBrowser::UpdateBrowserContents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 372 · function

```
void SChaosVDSceneQueryBrowser::UpdateBrowserContents()
```

AST · строки 372–453

```
374 Объявляет — TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
375 Если (!ScenePtr)
377   Завершает вызов без значения
380 Объявляет — TSharedPtr<SChaosVDSceneQueryTree> SceneQueryTreeWidgetPtr = SceneQueryTreeWidget.Pin();
381 Если (!SceneQueryTreeWidgetPtr)
383   Завершает вызов без значения
386 Вызывает UnfilteredCachedTreeItems.Reset()
387 Вызывает CachedTreeItemsByID.Reset()
389 Объявляет — const TMap<int32, AChaosVDSolverInfoActor*>& SolverInfoDataMap = ScenePtr->GetSolverInfoActorsMap();
391 Перебор — for (const TPair<int32, AChaosVDSolverInfoActor*>& SolverDataWithID : SolverInfoDataMap)
393   Если (SolverDataWithID.Key)
395     Если (UChaosVDSceneQueryDataComponent* DataComponent = SolverDataWithID.Value->GetSceneQueryDataComponent())
397       Перебор — for (const TSharedPtr<FChaosVDQueryDataWrapper>& QueryData : DataComponent->GetAllQueries())
399         Если (QueryData->ParentQueryID == INDEX_NONE)
401           Если (TSharedPtr<FChaosVDSceneQueryTreeItem> NewTreeItem = MakeSceneQueryTreeItem(QueryData, DataComponent))
403             Вызывает UnfilteredCachedTreeItems.Add(NewTreeItem)
411 Вызывает UpdateAllTreeItemsVisibility()
413 Вызывает ApplyFilterToData(UnfilteredCachedTreeItems, FilteredCachedTreeItems.ToSharedRef())
415 Если (CurrentVisualizationMode == EChaosVDSQFrameVisualizationMode::PerSolverRecordingOrder)
423   Объявляет — FMemMark StackMarker(FMemStack::Get());
424   Операция — typedef TArray<TSharedPtr<FChaosVDSceneQueryTreeItem>, TMemStackAllocator<>> FTempQueryItemsArray;
426   Объявляет — TMap<int32, TSharedPtr<FTempQueryItemsArray>> FilteredItemsBySolverID;
428   Перебор — for (TSharedPtr<FChaosVDSceneQueryTreeItem>& TreeItem : (*FilteredCachedTreeItems))
430     Объявляет — TSharedPtr<FTempQueryItemsArray>& SolverQueries = FilteredItemsBySolverID.FindOrAdd(TreeItem->OwnerSolverID);
431     Если (!SolverQueries)
433       Записывает в SolverQueries значение MakeShared<FTempQueryItemsArray>()
436     Вызывает SolverQueries->HeapPush(TreeItem, [](const TSharedPtr<FChaosVDSceneQueryTreeItem>& ItemA, const TSharedPtr<FChaosVDSceneQueryTreeItem>& ItemB) { return ItemA && ItemB && ItemA->QueryID < ItemB->QueryID; })
442   Вызывает FilteredCachedTreeItems->Reset()
444   Перебор — for (const TPair<int32, TSharedPtr<FTempQueryItemsArray>>& SortedQueriesPerSolverWithID : FilteredItemsBySolverID)
446     Вызывает FilteredCachedTreeItems->Append((*SortedQueriesPerSolverWithID.Value))
450 Вызывает SceneQueryTreeWidgetPtr->SetExternalSourceData(FilteredCachedTreeItems)
452 Записывает в bIsUpToDate значение true
```

<a id="sym-121317"></a>

## SChaosVDSceneQueryBrowser::UpdateBrowserContents::__anonf0ddeec80502

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 437 · function

```
SChaosVDSceneQueryBrowser::UpdateBrowserContents::__anonf0ddeec80502(const TSharedPtr<FChaosVDSceneQueryTreeItem>& ItemA, const TSharedPtr<FChaosVDSceneQueryTreeItem>& ItemB)
```

Лямбда AST · строки 437–439

```
436 Захват лямбды — []
438 Возвращает ItemA && ItemB && ItemA->QueryID < ItemB->QueryID
```

<a id="sym-121318"></a>

## SChaosVDSceneQueryBrowser::HandleSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 455 · function

```
void SChaosVDSceneQueryBrowser::HandleSceneUpdated()
```

Выполняет присваивание bIsUpToDate из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 455–458

```
457 Записывает в bIsUpToDate значение false
```

<a id="sym-121319"></a>

## SChaosVDSceneQueryBrowser::CanUpdate

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 460 · function

```
bool SChaosVDSceneQueryBrowser::CanUpdate() const
```

AST · строки 460–474

```
464 Объявляет — TSharedPtr<FEditorModeTools> EditorModeToolsPtr = EditorModeToolsWeakPtr.Pin();
465 Объявляет — TSharedPtr<SChaosVDMainTab> ToolkitHost = EditorModeToolsPtr ? StaticCastSharedPtr<SChaosVDMainTab>(EditorModeToolsPtr->GetToolkitHost()) : nullptr;
466 Объявляет — TSharedPtr<FChaosVDPlaybackController> PlaybackController = ToolkitHost ? ToolkitHost->GetChaosVDEngineInstance()->GetPlaybackController() : nullptr;
468 Если (PlaybackController)
470   Возвращает !PlaybackController->IsPlaying()
473 Возвращает true
```

<a id="sym-121320"></a>

## SChaosVDSceneQueryBrowser::GetQueryTreeWidgetEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 476 · function

```
bool SChaosVDSceneQueryBrowser::GetQueryTreeWidgetEnabled() const
```

AST · строки 476–479

```
478 Возвращает bIsUpToDate || CanUpdate()
```

<a id="sym-121321"></a>

## SChaosVDSceneQueryBrowser::GetFilterStatusText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 481 · function

```
FText SChaosVDSceneQueryBrowser::GetFilterStatusText() const
```

AST · строки 481–487

```
483 Объявляет — const int32 FilteredItemsNum = FilteredCachedTreeItems->Num();
484 Объявляет — const int32 UnFilteredItemsNum = UnfilteredCachedTreeItems.Num();
486 Возвращает FText::FormatOrdered(LOCTEXT("SceneQueryBrowserFilterStatusMessage","Showing {0} queries | {1} queries are hidden by search filter."), FilteredItemsNum, UnFilteredItemsNum - FilteredItemsNum)
```

<a id="sym-121322"></a>

## SChaosVDSceneQueryBrowser::GetFilterStatusTextColor

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 489 · function

```
FSlateColor SChaosVDSceneQueryBrowser::GetFilterStatusTextColor() const
```

AST · строки 489–506

```
491 Объявляет — const int32 FilteredItemsNum = FilteredCachedTreeItems->Num();
492 Объявляет — const int32 UnFilteredItemsNum = UnfilteredCachedTreeItems.Num();
494 Если (CurrentTextFilter.IsEmpty())
496   Возвращает FSlateColor::UseForeground()
498 Иначе
498   Если (FilteredItemsNum == 0 && UnFilteredItemsNum > 0)
500     Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentRed")
502   Иначе
504     Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentGreen")
```

<a id="sym-121323"></a>

## SChaosVDSceneQueryBrowser::GenerateQueriesPlaybackControls

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 508 · function

```
TSharedRef<SWidget> SChaosVDSceneQueryBrowser::GenerateQueriesPlaybackControls()
```

AST · строки 508–543

```
510 Объявляет — constexpr float NoPadding = 0.0f;
511 Объявляет — constexpr float ContainerHorizontalPadding = 2.0f;
512 Объявляет — constexpr float ContainerTopPadding = 4.0f;
513 Объявляет — constexpr float ContainerBottomPadding = 10.0f;
515 Объявляет — constexpr float ControlsLabelVerticalPadding = 2.0f;
517 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")) .BorderBackgroundColor(FAppStyle::Get().GetSlateColor("Colors.Panel")) .Padding(ContainerHorizontalPadding, ContainerTopPadding, ContainerHorizontalPadding, ContainerBottomPadding) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(NoPadding, ControlsLabelVerticalPadding, NoPadding, ControlsLabelVerticalPadding) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(this, &SChaosVDSceneQueryBrowser::GetPlaybackQueryControlText) ] +SVerticalBox::Slot() [ SAssignNew(PlaybackControlsTimelineWidget, SChaosVDTimelineWidget) .ButtonVisibilityFlags(EChaosVDTimelineElementIDFlags::AllManualStepping) .IsEnabled(this, &SChaosVDSceneQueryBrowser::GetPlaybackControlsEnabled) .OnFrameChanged(this, &SChaosVDSceneQueryBrowser::HandlePlaybackQueryIndexUpdated) .OnButtonClicked(this, &SChaosVDSceneQueryBrowser::HandlePlaybackControlInput) .MinFrames(this, &SChaosVDSceneQueryBrowser::GetCurrentMinPlaybackQueryIndex) .MaxFrames(this, &SChaosVDSceneQueryBrowser::GetCurrentMaxPlaybackQueryIndex) .CurrentFrame(this, &SChaosVDSceneQueryBrowser::GetCurrentPlaybackQueryIndex) ] ]
```

<a id="sym-121324"></a>

## SChaosVDSceneQueryBrowser::GetPlaybackControlsEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 545 · function

```
bool SChaosVDSceneQueryBrowser::GetPlaybackControlsEnabled() const
```

AST · строки 545–548

```
547 Возвращает CurrentVisualizationMode == EChaosVDSQFrameVisualizationMode::PerSolverRecordingOrder && GetCurrentMaxPlaybackQueryIndex() > 0
```

<a id="sym-121325"></a>

## SChaosVDSceneQueryBrowser::HandlePlaybackControlInput

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 550 · function

```
void SChaosVDSceneQueryBrowser::HandlePlaybackControlInput(EChaosVDPlaybackButtonsID InputID)
```

AST · строки 550–581

```
552 Выбор ветви — switch (InputID)
554   Ветка EChaosVDPlaybackButtonsID::Next
556     Объявляет — int32 NextQueryIndex = CurrentPlaybackIndex +1;
557     Если (FilteredCachedTreeItems->IsValidIndex(NextQueryIndex))
559       Вызывает SelectSceneQuery((*FilteredCachedTreeItems)[NextQueryIndex], ESelectInfo::Type::OnMouseClick)
560       Записывает в CurrentPlaybackIndex значение NextQueryIndex
563     Выходит из ближайшего цикла или switch — break;
565   Ветка EChaosVDPlaybackButtonsID::Prev
567     Объявляет — int32 PrevQueryIndex = CurrentPlaybackIndex -1;
568     Если (FilteredCachedTreeItems->IsValidIndex(PrevQueryIndex))
570       Вызывает SelectSceneQuery((*FilteredCachedTreeItems)[PrevQueryIndex], ESelectInfo::Type::OnMouseClick)
571       Записывает в CurrentPlaybackIndex значение PrevQueryIndex
573     Выходит из ближайшего цикла или switch — break;
575   Ветка EChaosVDPlaybackButtonsID::Play
576   Ветка EChaosVDPlaybackButtonsID::Pause
577   Ветка EChaosVDPlaybackButtonsID::Stop
578   Ветка default
579     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-121326"></a>

## SChaosVDSceneQueryBrowser::HandlePlaybackQueryIndexUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 583 · function

```
void SChaosVDSceneQueryBrowser::HandlePlaybackQueryIndexUpdated(int32 NewIndex)
```

AST · строки 583–590

```
585 Записывает в CurrentPlaybackIndex значение NewIndex
586 Если (FilteredCachedTreeItems->IsValidIndex(CurrentPlaybackIndex))
588   Вызывает SelectSceneQuery((*FilteredCachedTreeItems)[CurrentPlaybackIndex], ESelectInfo::Type::OnMouseClick)
```

<a id="sym-121327"></a>

## SChaosVDSceneQueryBrowser::GetPlaybackQueryControlText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 592 · function

```
FText SChaosVDSceneQueryBrowser::GetPlaybackQueryControlText() const
```

Возвращает результат LOCTEXT с аргументами "SceneQueryBrowserPlaybackControlsLabel", "Recorded Scene Queries". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–595

```
594 Возвращает LOCTEXT("SceneQueryBrowserPlaybackControlsLabel", "Recorded Scene Queries")
```

<a id="sym-121328"></a>

## SChaosVDSceneQueryBrowser::GetCurrentMinPlaybackQueryIndex

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 597 · function

```
int32 SChaosVDSceneQueryBrowser::GetCurrentMinPlaybackQueryIndex() const
```

AST · строки 597–600

```
599 Возвращает 0
```

<a id="sym-121329"></a>

## SChaosVDSceneQueryBrowser::GetCurrentMaxPlaybackQueryIndex

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 602 · function

```
int32 SChaosVDSceneQueryBrowser::GetCurrentMaxPlaybackQueryIndex() const
```

AST · строки 602–605

```
604 Возвращает FilteredCachedTreeItems ? FMath::Clamp(FilteredCachedTreeItems->Num() - 1, 0, TNumericLimits<int32>::Max()) : 0
```

<a id="sym-121330"></a>

## SChaosVDSceneQueryBrowser::GetCurrentPlaybackQueryIndex

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 607 · function

```
int32 SChaosVDSceneQueryBrowser::GetCurrentPlaybackQueryIndex() const
```

AST · строки 607–610

```
609 Возвращает CurrentPlaybackIndex
```

<a id="sym-121331"></a>

## SChaosVDSceneQueryBrowser::MakeSceneQueryTreeItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 612 · function

```
TSharedPtr<FChaosVDSceneQueryTreeItem> SChaosVDSceneQueryBrowser::MakeSceneQueryTreeItem(const TSharedPtr<FChaosVDQueryDataWrapper> & InQueryData,const UChaosVDSceneQueryDataComponent * DataComponent)
```

AST · строки 612–646

```
614 Если (!InQueryData || !DataComponent)
616   Возвращает nullptr
619 Если (TSharedPtr<FChaosVDSceneQueryTreeItem>* FoundItemPtr = CachedTreeItemsByID.Find(HashCombineFast(InQueryData->ID, InQueryData->WorldSolverID)))
621   Возвращает *FoundItemPtr
624 Объявляет — TSharedPtr<FChaosVDSceneQueryTreeItem> NewTreeItem = MakeShared<FChaosVDSceneQueryTreeItem>();
625 Записывает в NewTreeItem->ItemWeakPtr значение InQueryData
627 Перебор — for (int32 SubQueryID : InQueryData->SubQueriesIDs)
629   Если (TSharedPtr<FChaosVDSceneQueryTreeItem> NewSubTreeItem = MakeSceneQueryTreeItem(DataComponent->GetQueryByID(SubQueryID), DataComponent))
631     Вызывает NewTreeItem->SubItems.Add(NewSubTreeItem)
635 Записывает в NewTreeItem->QueryID значение InQueryData->ID
636 Записывает в NewTreeItem->OwnerSolverID значение InQueryData->WorldSolverID
638 Если (AChaosVDSolverInfoActor* SolverInfo = Cast<AChaosVDSolverInfoActor>(DataComponent->GetOwner()))
640   Записывает в NewTreeItem->OwnerSolverName значение SolverInfo->GetSolverName()
643 Вызывает CachedTreeItemsByID.Add(HashCombineFast(InQueryData->ID, InQueryData->WorldSolverID), NewTreeItem)
645 Возвращает NewTreeItem
```

<a id="sym-121332"></a>

## SChaosVDSceneQueryBrowser::IsQueryDataVisible

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 648 · function

```
bool SChaosVDSceneQueryBrowser::IsQueryDataVisible(const TSharedRef<FChaosVDQueryDataWrapper> & InQueryData)
```

AST · строки 648–695

```
650 Объявляет — bool bIsVisible = false;
652 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
653 Если (!ScenePtr)
655   Возвращает bIsVisible
658 Объявляет — EChaosVDSceneQueryVisualizationFlags VisualizationFlags = UChaosVDSceneQueriesVisualizationSettings::GetDataVisualizationFlags();
660 Если (!EnumHasAnyFlags(VisualizationFlags, EChaosVDSceneQueryVisualizationFlags::EnableDraw))
662   Возвращает bIsVisible
665 Выбор ветви — switch (InQueryData->Type)
667   Ветка EChaosVDSceneQueryType::RayCast
668     Записывает в bIsVisible значение EnumHasAnyFlags(VisualizationFlags, EChaosVDSceneQueryVisualizationFlags::DrawLineTraceQueries)
669     Выходит из ближайшего цикла или switch — break;
670   Ветка EChaosVDSceneQueryType::Overlap
671     Записывает в bIsVisible значение EnumHasAnyFlags(VisualizationFlags, EChaosVDSceneQueryVisualizationFlags::DrawOverlapQueries)
672     Выходит из ближайшего цикла или switch — break;
673   Ветка EChaosVDSceneQueryType::Sweep
674     Записывает в bIsVisible значение EnumHasAnyFlags(VisualizationFlags, EChaosVDSceneQueryVisualizationFlags::DrawSweepQueries)
675     Выходит из ближайшего цикла или switch — break;
676   Ветка default
677     Выходит из ближайшего цикла или switch — break;
681 Если (bIsVisible)
683   Если (EnumHasAnyFlags(VisualizationFlags, EChaosVDSceneQueryVisualizationFlags::OnlyDrawSelectedQuery))
685     Если (TSharedPtr<FChaosVDSolverDataSelection> SelectionObject = ScenePtr->GetSolverDataSelectionObject().Pin())
687       Записывает в bIsVisible значение SelectionObject->IsDataSelected(InQueryData.ToSharedPtr())
691   Обновляет bIsVisible операцией &= с GetCachedSolverVisibility(InQueryData->WorldSolverID)
694 Возвращает bIsVisible
```

<a id="sym-121333"></a>

## SChaosVDSceneQueryBrowser::UpdateAllTreeItemsVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 697 · function

```
void SChaosVDSceneQueryBrowser::UpdateAllTreeItemsVisibility()
```

AST · строки 697–703

```
699 Перебор — for (const TSharedPtr<FChaosVDSceneQueryTreeItem>& TreeItem : UnfilteredCachedTreeItems)
701   Вызывает UpdateTreeItemVisibility(TreeItem)
```

<a id="sym-121334"></a>

## SChaosVDSceneQueryBrowser::UpdateTreeItemVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 705 · function

```
void SChaosVDSceneQueryBrowser::UpdateTreeItemVisibility(const TSharedPtr<FChaosVDSceneQueryTreeItem> & InTreeItem)
```

AST · строки 705–716

```
707 Если (TSharedPtr<FChaosVDQueryDataWrapper> QueryData = InTreeItem ? InTreeItem->ItemWeakPtr.Pin() : nullptr)
709   Записывает в InTreeItem->bIsVisible значение IsQueryDataVisible(QueryData.ToSharedRef())
711   Перебор — for (const TSharedPtr<FChaosVDSceneQueryTreeItem>& TreeItem : InTreeItem->SubItems)
713     Вызывает UpdateTreeItemVisibility(TreeItem)
```

<a id="sym-121335"></a>

## SChaosVDSceneQueryBrowser::HandleTreeItemSelected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 718 · function

```
void SChaosVDSceneQueryBrowser::HandleTreeItemSelected(const TSharedPtr<FChaosVDSceneQueryTreeItem> & SelectedTreeItem,ESelectInfo::Type Type)
```

AST · строки 718–758

```
721 Если (Type == ESelectInfo::Type::Direct)
723   Завершает вызов без значения
726 Если (!SelectedTreeItem)
728   Завершает вызов без значения
731 Если (const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
733   Если (TSharedPtr<FChaosVDSolverDataSelection> SelectionObject = ScenePtr->GetSolverDataSelectionObject().Pin())
735     Объявляет — TSharedPtr<FChaosVDSolverDataSelectionHandle> SelectionHandle = SelectionObject->MakeSelectionHandle(SelectedTreeItem->ItemWeakPtr.Pin());
736     Вызывает SelectionObject->SelectData(SelectionHandle)
738     Если (TSharedPtr<FEditorModeTools> EditorModeToolsPtr = EditorModeToolsWeakPtr.Pin())
741       Если (TSharedPtr<SChaosVDMainTab> ToolkitHost = StaticCastSharedPtr<SChaosVDMainTab>(EditorModeToolsPtr->GetToolkitHost()))
743         Если (const TSharedPtr<FTabManager> TabManager = ToolkitHost->GetTabManager())
745           Вызывает TabManager->TryInvokeTab(FChaosVDTabID::SceneQueryDataDetails)
751       Если (FEditorViewportClient* ViewportClient = EditorModeToolsPtr->GetFocusedViewportClient())
753         Вызывает ViewportClient->Invalidate()
```

<a id="sym-121336"></a>

## SChaosVDSceneQueryBrowser::HandleTreeItemFocused

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 760 · function

```
void SChaosVDSceneQueryBrowser::HandleTreeItemFocused(const TSharedPtr<FChaosVDSceneQueryTreeItem> & FocusedTreeItem)
```

AST · строки 760–787

```
762 Если (!FocusedTreeItem)
764   Завершает вызов без значения
767 Объявляет — TSharedPtr<FChaosVDQueryDataWrapper> QueryData = FocusedTreeItem->ItemWeakPtr.Pin();
769 Если (!QueryData)
771   Завершает вызов без значения
774 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
775 Если (!ScenePtr)
777   Завершает вызов без значения
780 Объявляет — TSharedPtr<FChaosVDRecording> RecordedData = ScenePtr->GetLoadedRecording();
781 Если (!RecordedData)
783   Завершает вызов без значения
786 Возвращает ScenePtr->OnFocusRequest().Broadcast(Chaos::VisualDebugger::Utils::CalculateSceneQueryShapeBounds(QueryData.ToSharedRef(), RecordedData.ToSharedRef()))
```

<a id="sym-121337"></a>

## SChaosVDSceneQueryBrowser::ApplyFilterToData

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 789 · function

```
void SChaosVDSceneQueryBrowser::ApplyFilterToData(TConstArrayView<TSharedPtr<FChaosVDSceneQueryTreeItem>> InDataSource,const TSharedRef<TArray<TSharedPtr<FChaosVDSceneQueryTreeItem>>> & OutFilteredData)
```

AST · строки 789–816

```
791 Вызывает OutFilteredData->Reset(InDataSource.Num())
793 Если (CurrentTextFilter.IsEmpty())
795   Записывает в *OutFilteredData значение InDataSource
797 Иначе
799   Объявляет — FString CurrentFilterAsString = CurrentTextFilter.ToString();
801   Перебор — for (const TSharedPtr<FChaosVDSceneQueryTreeItem>& QueryDataItem : InDataSource)
803     Объявляет — TSharedPtr<FChaosVDQueryDataWrapper> QueryData = QueryDataItem ? QueryDataItem->ItemWeakPtr.Pin() : nullptr;
804     Если (QueryData)
807       Если (GetCachedStringFromName(QueryData->CollisionQueryParams.TraceTag)->Contains(CurrentFilterAsString) || GetCachedStringFromName(QueryData->CollisionQueryParams.OwnerTag)->Contains(CurrentFilterAsString) || GetCachedStringFromName(QueryDataItem->OwnerSolverName)->Contains(CurrentFilterAsString))
811         Вызывает OutFilteredData->Add(QueryDataItem)
```

<a id="sym-121338"></a>

## SChaosVDSceneQueryBrowser::GetCachedStringFromName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 818 · function

```
TSharedRef<FString> SChaosVDSceneQueryBrowser::GetCachedStringFromName(FName Name)
```

AST · строки 818–831

```
820 Если (TSharedPtr<FString>* FoundStringPtr = CachedNameToStringMap.Find(Name))
822   Возвращает FoundStringPtr->ToSharedRef()
824 Иначе
826   Объявляет — TSharedPtr<FString> NameAsString = MakeShared<FString>(Name.ToString());
827   Вызывает CachedNameToStringMap.Add(Name, NameAsString)
829   Возвращает NameAsString.ToSharedRef()
```

<a id="sym-121339"></a>

## SChaosVDSceneQueryBrowser::GetCachedSolverVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.cpp, строка 833 · function

```
bool SChaosVDSceneQueryBrowser::GetCachedSolverVisibility(int32 SolverID)
```

AST · строки 833–856

```
835 Если (const bool* bIsSolverVisiblePtr = CachedSolverVisibilityByID.Find(SolverID))
837   Возвращает *bIsSolverVisiblePtr
840 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
841 Если (!ScenePtr)
843   Возвращает false
846 Если (AChaosVDSolverInfoActor* OwningSolver = ScenePtr->GetSolverInfoActor(SolverID))
848   Объявляет — bool bIsVisible = OwningSolver->IsVisible();
850   Вызывает CachedSolverVisibilityByID.Add(SolverID, bIsVisible)
852   Возвращает bIsVisible
855 Возвращает false
```

<a id="sym-121340"></a>

## SChaosVDSceneQueryBrowser::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 36 · function

```
SChaosVDSceneQueryBrowser::SLATE_BEGIN_ARGS(SChaosVDSceneQueryBrowser)
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-121341"></a>

## SChaosVDSceneQueryBrowser::~SChaosVDSceneQueryBrowser

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 43 · prototype

```
SLATE_END_ARGS () SChaosVDSceneQueryBrowser::~SChaosVDSceneQueryBrowser()
```

Реализация для этой записи пока не установлена.

<a id="sym-121342"></a>

## SChaosVDSceneQueryBrowser::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 45 · prototype

```
void SChaosVDSceneQueryBrowser::Construct(const FArguments & InArgs,TWeakPtr<FChaosVDScene> Scene,TWeakPtr<FEditorModeTools> EditorModeTools)
```

[Разбор связанной реализации](symbols-0122.md#sym-121296)

<a id="sym-121343"></a>

## SChaosVDSceneQueryBrowser::RegisterSceneEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 46 · prototype

```
void SChaosVDSceneQueryBrowser::RegisterSceneEvents()
```

[Разбор связанной реализации](symbols-0122.md#sym-121297)

<a id="sym-121344"></a>

## SChaosVDSceneQueryBrowser::UnregisterSceneEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 47 · prototype

```
void SChaosVDSceneQueryBrowser::UnregisterSceneEvents()
```

[Разбор связанной реализации](symbols-0122.md#sym-121298)

<a id="sym-121345"></a>

## SChaosVDSceneQueryBrowser::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 51 · prototype

```
void SChaosVDSceneQueryBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0122.md#sym-121299)

<a id="sym-121346"></a>

## SChaosVDSceneQueryBrowser::SelectSceneQuery

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 55 · prototype

```
void SChaosVDSceneQueryBrowser::SelectSceneQuery(const TSharedPtr<const FChaosVDQueryDataWrapper> & InQuery,ESelectInfo::Type Type)
```

[Разбор связанной реализации](symbols-0122.md#sym-121300)

<a id="sym-121347"></a>

## SChaosVDSceneQueryBrowser::SelectSceneQuery

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 56 · prototype

```
void SChaosVDSceneQueryBrowser::SelectSceneQuery(const TSharedPtr<FChaosVDSceneQueryTreeItem> & SceneQueryTreeItem,ESelectInfo::Type Type)
```

[Разбор связанной реализации](symbols-0122.md#sym-121301)

<a id="sym-121348"></a>

## SChaosVDSceneQueryBrowser::HandleExternalSelectionEvent

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 57 · prototype

```
void SChaosVDSceneQueryBrowser::HandleExternalSelectionEvent(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InDataSelectionHandle)
```

[Разбор связанной реализации](symbols-0122.md#sym-121302)

<a id="sym-121349"></a>

## SChaosVDSceneQueryBrowser::HandleSolverVisibilityChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 58 · prototype

```
void SChaosVDSceneQueryBrowser::HandleSolverVisibilityChanged(int32 SolverID,bool bNewVisibility)
```

[Разбор связанной реализации](symbols-0122.md#sym-121303)

<a id="sym-121350"></a>

## SChaosVDSceneQueryBrowser::RegisterMainToolbarMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 60 · prototype

```
void SChaosVDSceneQueryBrowser::RegisterMainToolbarMenu()
```

[Разбор связанной реализации](symbols-0122.md#sym-121304)

<a id="sym-121351"></a>

## SChaosVDSceneQueryBrowser::GenerateMainToolbarWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 62 · prototype

```
TSharedRef<SWidget> SChaosVDSceneQueryBrowser::GenerateMainToolbarWidget()
```

[Разбор связанной реализации](symbols-0122.md#sym-121307)

<a id="sym-121352"></a>

## SChaosVDSceneQueryBrowser::GenerateSearchBarWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 63 · prototype

```
TSharedRef<SWidget> SChaosVDSceneQueryBrowser::GenerateSearchBarWidget()
```

[Разбор связанной реализации](symbols-0122.md#sym-121308)

<a id="sym-121353"></a>

## SChaosVDSceneQueryBrowser::GenerateQueryVisualizationModeWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 64 · prototype

```
TSharedRef<SWidget> SChaosVDSceneQueryBrowser::GenerateQueryVisualizationModeWidget()
```

[Разбор связанной реализации](symbols-0122.md#sym-121309)

<a id="sym-121354"></a>

## SChaosVDSceneQueryBrowser::GetUpdatesPausedMessageVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 66 · prototype

```
EVisibility SChaosVDSceneQueryBrowser::GetUpdatesPausedMessageVisibility() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121312)

<a id="sym-121355"></a>

## SChaosVDSceneQueryBrowser::HandleSearchTextChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 68 · prototype

```
void SChaosVDSceneQueryBrowser::HandleSearchTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-0122.md#sym-121313)

<a id="sym-121356"></a>

## SChaosVDSceneQueryBrowser::HandleSettingsChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 70 · prototype

```
void SChaosVDSceneQueryBrowser::HandleSettingsChanged(UObject * SettingsObject)
```

[Разбор связанной реализации](symbols-0122.md#sym-121314)

<a id="sym-121357"></a>

## SChaosVDSceneQueryBrowser::ApplySettingsChange

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 72 · prototype

```
void SChaosVDSceneQueryBrowser::ApplySettingsChange()
```

[Разбор связанной реализации](symbols-0122.md#sym-121315)

<a id="sym-121358"></a>

## SChaosVDSceneQueryBrowser::UpdateBrowserContents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 74 · prototype

```
void SChaosVDSceneQueryBrowser::UpdateBrowserContents()
```

[Разбор связанной реализации](symbols-0122.md#sym-121316)

<a id="sym-121359"></a>

## SChaosVDSceneQueryBrowser::HandleSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 76 · prototype

```
void SChaosVDSceneQueryBrowser::HandleSceneUpdated()
```

[Разбор связанной реализации](symbols-0122.md#sym-121318)

<a id="sym-121360"></a>

## SChaosVDSceneQueryBrowser::CanUpdate

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 78 · prototype

```
bool SChaosVDSceneQueryBrowser::CanUpdate() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121319)

<a id="sym-121361"></a>

## SChaosVDSceneQueryBrowser::GetQueryTreeWidgetEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 80 · prototype

```
bool SChaosVDSceneQueryBrowser::GetQueryTreeWidgetEnabled() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121320)

<a id="sym-121362"></a>

## SChaosVDSceneQueryBrowser::GetFilterStatusText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 82 · prototype

```
FText SChaosVDSceneQueryBrowser::GetFilterStatusText() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121321)

<a id="sym-121363"></a>

## SChaosVDSceneQueryBrowser::GetFilterStatusTextColor

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 83 · prototype

```
FSlateColor SChaosVDSceneQueryBrowser::GetFilterStatusTextColor() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121322)

<a id="sym-121364"></a>

## SChaosVDSceneQueryBrowser::GenerateQueriesPlaybackControls

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 85 · prototype

```
TSharedRef<SWidget> SChaosVDSceneQueryBrowser::GenerateQueriesPlaybackControls()
```

[Разбор связанной реализации](symbols-0122.md#sym-121323)

<a id="sym-121365"></a>

## SChaosVDSceneQueryBrowser::GetPlaybackControlsEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 87 · prototype

```
bool SChaosVDSceneQueryBrowser::GetPlaybackControlsEnabled() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121324)

<a id="sym-121366"></a>

## SChaosVDSceneQueryBrowser::HandlePlaybackControlInput

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 89 · prototype

```
void SChaosVDSceneQueryBrowser::HandlePlaybackControlInput(EChaosVDPlaybackButtonsID InputID)
```

[Разбор связанной реализации](symbols-0122.md#sym-121325)

<a id="sym-121367"></a>

## SChaosVDSceneQueryBrowser::HandlePlaybackQueryIndexUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 91 · prototype

```
void SChaosVDSceneQueryBrowser::HandlePlaybackQueryIndexUpdated(int32 NewIndex)
```

[Разбор связанной реализации](symbols-0122.md#sym-121326)

<a id="sym-121368"></a>

## SChaosVDSceneQueryBrowser::GetPlaybackQueryControlText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 93 · prototype

```
FText SChaosVDSceneQueryBrowser::GetPlaybackQueryControlText() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121327)

<a id="sym-121369"></a>

## SChaosVDSceneQueryBrowser::GetCurrentMinPlaybackQueryIndex

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 94 · prototype

```
int32 SChaosVDSceneQueryBrowser::GetCurrentMinPlaybackQueryIndex() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121328)

<a id="sym-121370"></a>

## SChaosVDSceneQueryBrowser::GetCurrentMaxPlaybackQueryIndex

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 95 · prototype

```
int32 SChaosVDSceneQueryBrowser::GetCurrentMaxPlaybackQueryIndex() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121329)

<a id="sym-121371"></a>

## SChaosVDSceneQueryBrowser::GetCurrentPlaybackQueryIndex

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 96 · prototype

```
int32 SChaosVDSceneQueryBrowser::GetCurrentPlaybackQueryIndex() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121330)

<a id="sym-121372"></a>

## SChaosVDSceneQueryBrowser::MakeSceneQueryTreeItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 98 · prototype

```
TSharedPtr<FChaosVDSceneQueryTreeItem> SChaosVDSceneQueryBrowser::MakeSceneQueryTreeItem(const TSharedPtr<FChaosVDQueryDataWrapper> & InQueryData,const UChaosVDSceneQueryDataComponent * DataComponent)
```

[Разбор связанной реализации](symbols-0122.md#sym-121331)

<a id="sym-121373"></a>

## SChaosVDSceneQueryBrowser::IsQueryDataVisible

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 100 · prototype

```
bool SChaosVDSceneQueryBrowser::IsQueryDataVisible(const TSharedRef<FChaosVDQueryDataWrapper> & InQueryData)
```

[Разбор связанной реализации](symbols-0122.md#sym-121332)

<a id="sym-121374"></a>

## SChaosVDSceneQueryBrowser::UpdateAllTreeItemsVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 102 · prototype

```
void SChaosVDSceneQueryBrowser::UpdateAllTreeItemsVisibility()
```

[Разбор связанной реализации](symbols-0122.md#sym-121333)

<a id="sym-121375"></a>

## SChaosVDSceneQueryBrowser::UpdateTreeItemVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 103 · prototype

```
void SChaosVDSceneQueryBrowser::UpdateTreeItemVisibility(const TSharedPtr<FChaosVDSceneQueryTreeItem> & InTreeItem)
```

[Разбор связанной реализации](symbols-0122.md#sym-121334)

<a id="sym-121376"></a>

## SChaosVDSceneQueryBrowser::HandleTreeItemSelected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 105 · prototype

```
void SChaosVDSceneQueryBrowser::HandleTreeItemSelected(const TSharedPtr<FChaosVDSceneQueryTreeItem> & SelectedTreeItem,ESelectInfo::Type Type)
```

[Разбор связанной реализации](symbols-0122.md#sym-121335)

<a id="sym-121377"></a>

## SChaosVDSceneQueryBrowser::HandleTreeItemFocused

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 106 · prototype

```
void SChaosVDSceneQueryBrowser::HandleTreeItemFocused(const TSharedPtr<FChaosVDSceneQueryTreeItem> & FocusedTreeItem)
```

[Разбор связанной реализации](symbols-0122.md#sym-121336)

<a id="sym-121378"></a>

## SChaosVDSceneQueryBrowser::ApplyFilterToData

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 108 · prototype

```
void SChaosVDSceneQueryBrowser::ApplyFilterToData(TConstArrayView<TSharedPtr<FChaosVDSceneQueryTreeItem>> InDataSource,const TSharedRef<TArray<TSharedPtr<FChaosVDSceneQueryTreeItem>>> & OutFilteredData)
```

[Разбор связанной реализации](symbols-0122.md#sym-121337)

<a id="sym-121379"></a>

## SChaosVDSceneQueryBrowser::GetCachedStringFromName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 110 · prototype

```
TSharedRef<FString> SChaosVDSceneQueryBrowser::GetCachedStringFromName(FName Name)
```

[Разбор связанной реализации](symbols-0122.md#sym-121338)

<a id="sym-121380"></a>

## SChaosVDSceneQueryBrowser::GetCachedSolverVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryBrowser.h, строка 112 · prototype

```
bool SChaosVDSceneQueryBrowser::GetCachedSolverVisibility(int32 SolverID)
```

[Разбор связанной реализации](symbols-0122.md#sym-121339)

<a id="sym-121381"></a>

## SChaosVDSceneQueryDataInspector::SChaosVDSceneQueryDataInspector

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 30 · function

```
SChaosVDSceneQueryDataInspector::SChaosVDSceneQueryDataInspector()
```

AST · строки 30–33

```
30 Инициализирует — : CurrentSceneQueryBeingInspectedHandle(MakeShared<FChaosVDSolverDataSelectionHandle>())
31 Пустое тело функции.
```

<a id="sym-121382"></a>

## SChaosVDSceneQueryDataInspector::RegisterSceneEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 35 · function

```
void SChaosVDSceneQueryDataInspector::RegisterSceneEvents()
```

AST · строки 35–45

```
37 Если (const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
39   Вызывает ScenePtr->OnSceneUpdated().AddRaw(this, &SChaosVDSceneQueryDataInspector::HandleSceneUpdated)
40   Если (TSharedPtr<FChaosVDSolverDataSelection> SelectionObject = ScenePtr->GetSolverDataSelectionObject().Pin())
42     Вызывает SelectionObject->GetDataSelectionChangedDelegate().AddRaw(this, &SChaosVDSceneQueryDataInspector::SetQueryDataToInspect)
```

<a id="sym-121383"></a>

## SChaosVDSceneQueryDataInspector::UnregisterSceneEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 47 · function

```
void SChaosVDSceneQueryDataInspector::UnregisterSceneEvents()
```

AST · строки 47–58

```
49 Если (const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
51   Вызывает ScenePtr->OnSceneUpdated().RemoveAll(this)
53   Если (TSharedPtr<FChaosVDSolverDataSelection> SelectionObject = ScenePtr->GetSolverDataSelectionObject().Pin())
55     Вызывает SelectionObject->GetDataSelectionChangedDelegate().RemoveAll(this)
```

<a id="sym-121384"></a>

## SChaosVDSceneQueryDataInspector::~SChaosVDSceneQueryDataInspector

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 60 · function

```
SChaosVDSceneQueryDataInspector::~SChaosVDSceneQueryDataInspector()
```

Передаёт управление UnregisterSceneEvents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает UnregisterSceneEvents()
```

<a id="sym-121385"></a>

## SChaosVDSceneQueryDataInspector::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 65 · function

```
void SChaosVDSceneQueryDataInspector::Construct(const FArguments & InArgs,const TWeakPtr<FChaosVDScene> & InScenePtr,const TSharedRef<SChaosVDMainTab> & InMainTab)
```

AST · строки 65–134

```
67 Записывает в SceneWeakPtr значение InScenePtr
68 Записывает в EditorModeToolsWeakPtr значение InMainTab->GetEditorModeManager().AsWeak()
69 Записывает в MainTabWeakPtr значение InMainTab
71 Вызывает RegisterSceneEvents()
73 Записывает в SceneQueryDataDetailsView значение CreateDataDetailsView()
74 Записывает в SceneQueryHitDataDetailsView значение CreateDataDetailsView()
76 Объявляет — constexpr float NoPadding = 0.0f;
77 Объявляет — constexpr float OuterBoxPadding = 2.0f;
78 Объявляет — constexpr float OuterInnerPadding = 5.0f;
79 Объявляет — constexpr float TagTitleBoxHorizontalPadding = 10.0f;
80 Объявляет — constexpr float TagTitleBoxVerticalPadding = 5.0f;
81 Объявляет — constexpr float InnerDetailsPanelsHorizontalPadding = 15.0f;
82 Объявляет — constexpr float InnerDetailsPanelsVerticalPadding = 15.0f;
84 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(OuterInnerPadding) [ SNew(SBox) .Visibility_Raw(this, &SChaosVDSceneQueryDataInspector::GetOutOfDateWarningVisibility) .Padding(OuterBoxPadding, OuterBoxPadding,OuterBoxPadding,NoPadding) [ SNew(SChaosVDWarningMessageBox) .WarningText(LOCTEXT("SceneQueryDataOutOfData", "Scene change detected!. Selected scene query data is out of date...")) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(TagTitleBoxHorizontalPadding, TagTitleBoxVerticalPadding, TagTitleBoxHorizontalPadding, NoPadding) [ GenerateQueryTagInfoRow() ] +SVerticalBox::Slot() .Padding(TagTitleBoxHorizontalPadding, TagTitleBoxVerticalPadding, TagTitleBoxHorizontalPadding, NoPadding) .AutoHeight() [ SNew(STextBlock) .Visibility_Raw(this, &SChaosVDSceneQueryDataInspector::GetNothingSelectedMessageVisibility) .Justification(ETextJustify::Center) .TextStyle(FAppStyle::Get(), "DetailsView.BPMessageTextStyle") .Text(LOCTEXT("SceneQueryDataNoSelectedMessage", "Select a scene query or scene query hit in the viewport to see its details...")) .AutoWrapText(true) ] +SVerticalBox::Slot() .Padding(TagTitleBoxHorizontalPadding, TagTitleBoxVerticalPadding, TagTitleBoxHorizontalPadding, NoPadding) .AutoHeight() [ GenerateQueryNavigationBoxWidget(TagTitleBoxHorizontalPadding, TagTitleBoxVerticalPadding) ] +SVerticalBox::Slot() .Padding(OuterInnerPadding) .FillHeight(0.75f) [ GenerateQueryDetailsPanelSection(InnerDetailsPanelsHorizontalPadding, InnerDetailsPanelsVerticalPadding) ] +SVerticalBox::Slot() .FillHeight(0.1f) [ GenerateVisitStepControls() ] ]
```

<a id="sym-121386"></a>

## SChaosVDSceneQueryDataInspector::GenerateQueryNavigationBoxWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 136 · function

```
TSharedRef<SWidget> SChaosVDSceneQueryDataInspector::GenerateQueryNavigationBoxWidget(float TagTitleBoxHorizontalPadding,float TagTitleBoxVerticalPadding)
```

AST · строки 136–177

```
138 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SUniformGridPanel) .Visibility_Raw(this, &SChaosVDSceneQueryDataInspector::GetParentQuerySelectorVisibility) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("SelectParentQuery", "Go to parent query")) .OnClicked_Raw(this, &SChaosVDSceneQueryDataInspector::SelectParentQuery) ] ] +SVerticalBox::Slot() .Padding(FMargin(TagTitleBoxHorizontalPadding, TagTitleBoxVerticalPadding, TagTitleBoxHorizontalPadding, 0.0f)) [ SNew(SHorizontalBox) .Visibility_Raw(this, &SChaosVDSceneQueryDataInspector::GetSubQuerySelectorVisibility) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SelectSubQueryDropDown", "Go To Subquery")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SAssignNew(SubQueryNamePickerWidget, SChaosVDNameListPicker) .OnNameSleceted_Raw(this, &SChaosVDSceneQueryDataInspector::HandleSubQueryNameSelected) ] ]
```

<a id="sym-121387"></a>

## SChaosVDSceneQueryDataInspector::GenerateQueryDetailsPanelSection

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 179 · function

```
TSharedRef<SWidget> SChaosVDSceneQueryDataInspector::GenerateQueryDetailsPanelSection(float InnerDetailsPanelsHorizontalPadding,float InnerDetailsPanelsVerticalPadding)
```

AST · строки 179–198

```
181 Возвращает SNew(SScrollBox) .Visibility_Raw(this, &SChaosVDSceneQueryDataInspector::GetQueryDetailsSectionVisibility) +SScrollBox::Slot() .Padding(InnerDetailsPanelsHorizontalPadding,0.0f,InnerDetailsPanelsHorizontalPadding,InnerDetailsPanelsVerticalPadding) [ SceneQueryDataDetailsView->GetWidget().ToSharedRef() ] +SScrollBox::Slot() .Padding(InnerDetailsPanelsHorizontalPadding,0.0f,InnerDetailsPanelsHorizontalPadding,0.0f) [ SNew(SVerticalBox) .Visibility_Raw(this, &SChaosVDSceneQueryDataInspector::GetSQVisitDetailsSectionVisibility) +SVerticalBox::Slot() [ SceneQueryHitDataDetailsView->GetWidget().ToSharedRef() ] ]
```

<a id="sym-121388"></a>

## SChaosVDSceneQueryDataInspector::GenerateVisitStepControls

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 200 · function

```
TSharedRef<SWidget> SChaosVDSceneQueryDataInspector::GenerateVisitStepControls()
```

AST · строки 200–259

```
202 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")) .BorderBackgroundColor(FAppStyle::Get().GetSlateColor("Colors.Panel")) [ SNew(SVerticalBox) .Visibility_Raw(this, &SChaosVDSceneQueryDataInspector::GetQueryStepPlaybackControlsVisibility) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor::White) [ SNew(SBox) .VAlign(VAlign_Center) .MinDesiredHeight(26.0f) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text_Raw(this, &SChaosVDSceneQueryDataInspector::GetSQVisitsStepsText) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ] ] ] +SVerticalBox::Slot() .Padding(0.0f, 6.0f, 0.0f, 2.0f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.9) [ SAssignNew(QueryStepsTimelineWidget, SChaosVDTimelineWidget) .ButtonVisibilityFlags(EChaosVDTimelineElementIDFlags::AllManualStepping) .IsEnabled_Raw(this, &SChaosVDSceneQueryDataInspector::GetSQVisitStepsEnabled) .OnFrameChanged_Raw(this, &SChaosVDSceneQueryDataInspector::HandleQueryStepSelectionUpdated) .OnButtonClicked(this, &SChaosVDSceneQueryDataInspector::HandleSQVisitTimelineInput) .MinFrames_Raw(this, &SChaosVDSceneQueryDataInspector::GetCurrentMinSQVisitIndex) .MaxFrames_Raw(this, &SChaosVDSceneQueryDataInspector::GetCurrentMaxSQVisitIndex) .CurrentFrame_Raw(this, &SChaosVDSceneQueryDataInspector::GetCurrentSQVisitIndex) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked_Raw(this, &SChaosVDSceneQueryDataInspector::SelectParticleForCurrentQueryData) .ToolTipText(LOCTEXT("SelectSQVisitToolTip","Selects the current visited particle and collision shape")) [ SNew(SImage) .Image(FAppStyle::GetBrush("GenericCommands.SelectAll")) .DesiredSizeOverride(FVector2D(16.0f,16.0f)) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ]
```

<a id="sym-121389"></a>

## SChaosVDSceneQueryDataInspector::GenerateQueryTagInfoRow

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 261 · function

```
TSharedRef<SWidget> SChaosVDSceneQueryDataInspector::GenerateQueryTagInfoRow()
```

AST · строки 261–279

```
263 Возвращает SNew(SBorder) .Padding(0.5f) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor::White) [ SNew(SBox) .MinDesiredHeight(26.0f) .VAlign(VAlign_Center) .Padding(2.0f) [ SNew(STextBlock) .Text_Raw(this, &SChaosVDSceneQueryDataInspector::GetQueryBeingInspectedTag) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ] ]
```

<a id="sym-121390"></a>

## SChaosVDSceneQueryDataInspector::SetQueryDataToInspect

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 281 · function

```
void SChaosVDSceneQueryDataInspector::SetQueryDataToInspect(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InDataSelectionHandle)
```

AST · строки 281–338

```
283 Вызывает ClearInspector()
285 Если (!InDataSelectionHandle)
287   Завершает вызов без значения
290 Если (const TSharedPtr<FChaosVDQueryDataWrapper> QueryDataToInspect = InDataSelectionHandle->GetDataAsShared<FChaosVDQueryDataWrapper>())
292   Записывает в CurrentSceneQueryBeingInspectedHandle значение InDataSelectionHandle.ToSharedRef()
294   Объявляет — const TSharedPtr<FStructOnScope> QueryDataView = MakeShared<FStructOnScope>(FChaosVDQueryDataWrapper::StaticStruct(), reinterpret_cast<uint8*>(QueryDataToInspect.Get()));
295   Вызывает SceneQueryDataDetailsView->SetStructureData(QueryDataView)
297   Если (FChaosVDSceneQuerySelectionContext* SelectionContext = InDataSelectionHandle->GetContextData<FChaosVDSceneQuerySelectionContext>())
299     Если (QueryDataToInspect->SQVisitData.IsValidIndex(SelectionContext->SQVisitIndex))
301       Объявляет — const TSharedPtr<FStructOnScope> SQVisitDataDataView = MakeShared<FStructOnScope>(FChaosVDQueryVisitStep::StaticStruct(), reinterpret_cast<uint8*>(&QueryDataToInspect->SQVisitData[SelectionContext->SQVisitIndex]));
302       Вызывает SceneQueryHitDataDetailsView->SetStructureData(SQVisitDataDataView)
303       Записывает в QueryDataToInspect->CurrentVisitIndex значение SelectionContext->SQVisitIndex
305       Объявляет — FReply SelectionResponse = SelectParticleForCurrentQueryData();
306       Если (!SelectionResponse.IsEventHandled())
308         Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%s] Failed to auto select visited particle", __func__)
313   Если (QueryDataToInspect->SubQueriesIDs.Num() > 0)
315     Объявляет — TArray<TSharedPtr<FName>> NewSubQueryNameList;
316     Вызывает NewSubQueryNameList.Reserve(QueryDataToInspect->SubQueriesIDs.Num())
317     Вызывает Algo::Transform(QueryDataToInspect->SubQueriesIDs, NewSubQueryNameList, [this, &QueryDataToInspect](int32 QueryID) { TSharedPtr<FName> NewName = MakeShared<FName>(FString::Format(TEXT("Query ID {0}"), {QueryID})); CurrentSubQueriesByName.Add(NewName, {QueryID, QueryDataToInspect->WorldSolverID}); return NewName; })
324     Вызывает SubQueryNamePickerWidget->UpdateNameList(MoveTemp(NewSubQueryNameList))
326   Иначе
328     Вызывает CurrentSubQueriesByName.Empty()
329     Вызывает SubQueryNamePickerWidget->UpdateNameList({})
332 Иначе
334   Вызывает ClearInspector()
337 Записывает в bIsUpToDate значение true
```

<a id="sym-121391"></a>

## SChaosVDSceneQueryDataInspector::SetQueryDataToInspect::__anon0551a9150102

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 318 · function

```
SChaosVDSceneQueryDataInspector::SetQueryDataToInspect::__anon0551a9150102(int32 QueryID)
```

Лямбда AST · строки 318–322

```
317 Захват лямбды — [this, &QueryDataToInspect]
319 Объявляет — TSharedPtr<FName> NewName = MakeShared<FName>(FString::Format(TEXT("Query ID {0}"), {QueryID}));
320 Вызывает CurrentSubQueriesByName.Add(NewName, {QueryID, QueryDataToInspect->WorldSolverID})
321 Возвращает NewName
```

<a id="sym-121392"></a>

## SChaosVDSceneQueryDataInspector::HandleQueryStepSelectionUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 340 · function

```
void SChaosVDSceneQueryDataInspector::HandleQueryStepSelectionUpdated(int32 NewStepIndex)
```

AST с фрагментами · строки 340–408

```
342 Если (!bListenToSelectionEvents)
344   Завершает вызов без значения
347 Объявляет — const TSharedPtr<FChaosVDQueryDataWrapper> QueryDataBeingInspected = CurrentSceneQueryBeingInspectedHandle->GetDataAsShared<FChaosVDQueryDataWrapper>();
348 Если (!QueryDataBeingInspected)
350   Вызывает ClearInspector()
351   Завершает вызов без значения
354 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
355 Если (!ScenePtr)
357   Вызывает ClearInspector()
358   Завершает вызов без значения
361 Объявляет — TSharedPtr<FChaosVDSolverDataSelection> SelectionObject = ScenePtr->GetSolverDataSelectionObject().Pin();
363 Если (!SelectionObject)
365   Вызывает ClearInspector()
366   Завершает вызов без значения
369 Объявляет — AChaosVDSolverInfoActor* SolverInfoActor = ScenePtr->GetSolverInfoActor(QueryDataBeingInspected->WorldSolverID);
370 Объявляет — UChaosVDSceneQueryDataComponent* SQDataComponent = SolverInfoActor ? SolverInfoActor->GetSceneQueryDataComponent() : nullptr;
371 Если (!SQDataComponent)
373   Вызывает ClearInspector()
374   Завершает вызов без значения
378 Если (!QueryDataBeingInspected->SQVisitData.IsValidIndex(NewStepIndex))
380   Вызывает UE_LOGF(LogChaosVDEditor, VeryVerbose, "[%ls] Attempted to process and invalid SQ Visit index | Input Index [%d] | Available SQ Visit Data Num [%d]", ANSI_TO_TCHAR(__FUNCTION__), NewStepIndex, QueryDataBeingInspected->SQVisitData.Num())
384 Объявляет — TSharedPtr<FChaosVDSolverDataSelectionHandle> NewSelection = SelectionObject->MakeSelectionHandle(QueryDataBeingInspected);
385 Объявляет — FChaosVDSceneQuerySelectionContext ContextData;
386 Записывает в ContextData.SQVisitIndex значение NewStepIndex
387 Вызывает NewSelection->SetHandleContext(MoveTemp(ContextData))
389 Записывает в QueryDataBeingInspected->CurrentVisitIndex значение NewStepIndex
391 Объявляет — FScopedSQInspectorSilencedSelectionEvents IgnoreSelectionEventsScope(*this);
392 Вызывает SelectionObject->SelectData(NewSelection)
394 Объявляет — FReply SelectionResponse = SelectParticleForCurrentQueryData();
395 Если (!SelectionResponse.IsEventHandled())
397   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%s] Failed to auto select visited particle", __func__)
400 Если (const TSharedPtr<FEditorModeTools> EditorModeToolsPtr = EditorModeToolsWeakPtr.Pin())
403   Если (FEditorViewportClient* ViewportClient = EditorModeToolsPtr->GetFocusedViewportClient())
405     Записывает в ViewportClient->bNeedsRedraw значение true
```

<a id="sym-121393"></a>

## SChaosVDSceneQueryDataInspector::GetQueryBeingInspectedTag

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 410 · function

```
FText SChaosVDSceneQueryDataInspector::GetQueryBeingInspectedTag() const
```

AST · строки 410–415

```
412 Объявляет — const TSharedPtr<FChaosVDQueryDataWrapper> QueryDataBeingInspected = CurrentSceneQueryBeingInspectedHandle->GetDataAsShared<FChaosVDQueryDataWrapper>();
413 Объявляет — const FText QueryTag = FText::AsCultureInvariant(QueryDataBeingInspected ? QueryDataBeingInspected->CollisionQueryParams.TraceTag.ToString() : TEXT("None"));
414 Возвращает FText::Format(FTextFormat(LOCTEXT("SceneQueriesNameLabel", "Query Tag | {0}")), QueryTag)
```

<a id="sym-121394"></a>

## SChaosVDSceneQueryDataInspector::GetSQVisitsStepsText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 417 · function

```
FText SChaosVDSceneQueryDataInspector::GetSQVisitsStepsText() const
```

Возвращает результат LOCTEXT с аргументами "SQVisitStepsPlaybackControlsTitle", "Visited Particle Shapes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает LOCTEXT("SQVisitStepsPlaybackControlsTitle", "Visited Particle Shapes")
```

<a id="sym-121395"></a>

## SChaosVDSceneQueryDataInspector::SelectParticleForCurrentQueryData

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 422 · function

```
FReply SChaosVDSceneQueryDataInspector::SelectParticleForCurrentQueryData() const
```

AST · строки 422–465

```
424 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
425 Если (!ScenePtr)
427   Возвращает FReply::Handled()
430 Объявляет — const TSharedPtr<FChaosVDQueryDataWrapper> QueryDataBeingInspected = CurrentSceneQueryBeingInspectedHandle->GetDataAsShared<FChaosVDQueryDataWrapper>();
432 Если (!QueryDataBeingInspected || !QueryDataBeingInspected->SQVisitData.IsValidIndex(QueryDataBeingInspected->CurrentVisitIndex))
434   Возвращает FReply::Handled()
437 Если (TSharedPtr<FChaosVDSceneParticle> ParticleActor = ScenePtr->GetParticleInstance(QueryDataBeingInspected->WorldSolverID, QueryDataBeingInspected->SQVisitData[QueryDataBeingInspected->CurrentVisitIndex].ParticleIndex))
439   Объявляет — const int32 ShapeInstanceIndexToSelect = QueryDataBeingInspected->SQVisitData[QueryDataBeingInspected->CurrentVisitIndex].ShapeIndex;
444   Объявляет — const TConstArrayView<TSharedRef<FChaosVDInstancedMeshData>> AvailableMeshInstances = ParticleActor->GetMeshInstances();
445   Перебор — for (const TSharedRef<FChaosVDInstancedMeshData>& MeshInstance : AvailableMeshInstances)
447     Если (MeshInstance->GetState().ImplicitObjectInfo.ShapeInstanceIndex == ShapeInstanceIndexToSelect)
449       Вызывает Chaos::VisualDebugger::SelectParticleWithGeometryInstance(ScenePtr.ToSharedRef(), ParticleActor.Get(), MeshInstance)
450       Выходит из ближайшего цикла или switch — break;
454   Если (const TSharedPtr<FEditorModeTools> EditorModeToolsPtr = EditorModeToolsWeakPtr.Pin())
457     Если (FEditorViewportClient* ViewportClient = EditorModeToolsPtr->GetFocusedViewportClient())
459       Записывает в ViewportClient->bNeedsRedraw значение true
464 Возвращает FReply::Handled()
```

<a id="sym-121396"></a>

## SChaosVDSceneQueryDataInspector::SelectQueryToInspectByID

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 467 · function

```
FReply SChaosVDSceneQueryDataInspector::SelectQueryToInspectByID(int32 QueryID,int32 SolverID)
```

AST · строки 467–492

```
469 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
470 Если (!ScenePtr)
472   Возвращает FReply::Handled()
475 Объявляет — TSharedPtr<FChaosVDSolverDataSelection> SelectionObject = ScenePtr->GetSolverDataSelectionObject().Pin();
476 Если (!SelectionObject)
478   Возвращает FReply::Handled()
481 Объявляет — AChaosVDSolverInfoActor* SolverInfoActor = ScenePtr->GetSolverInfoActor(SolverID);
482 Если (UChaosVDSceneQueryDataComponent* SQDataComponent = SolverInfoActor ? SolverInfoActor->GetSceneQueryDataComponent() : nullptr)
484   Вызывает SelectionObject->SelectData(SelectionObject->MakeSelectionHandle(SQDataComponent->GetQueryByID(QueryID)))
486 Иначе
488   Вызывает ClearInspector()
491 Возвращает FReply::Handled()
```

<a id="sym-121397"></a>

## SChaosVDSceneQueryDataInspector::SelectParentQuery

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 494 · function

```
FReply SChaosVDSceneQueryDataInspector::SelectParentQuery()
```

AST · строки 494–508

```
496 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
498 Если (const TSharedPtr<FChaosVDQueryDataWrapper> SelectedQuery = CurrentSceneQueryBeingInspectedHandle->GetDataAsShared<FChaosVDQueryDataWrapper>())
500   Вызывает SelectQueryToInspectByID(SelectedQuery->ParentQueryID, SelectedQuery->WorldSolverID)
502 Иначе
504   Вызывает ClearInspector()
507 Возвращает FReply::Handled()
```

<a id="sym-121398"></a>

## SChaosVDSceneQueryDataInspector::CreateDataDetailsView

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 510 · function

```
TSharedPtr<IStructureDetailsView> SChaosVDSceneQueryDataInspector::CreateDataDetailsView() const
```

AST · строки 510–526

```
512 Объявляет — TSharedPtr<SChaosVDMainTab> MainTabPtr = MainTabWeakPtr.Pin();
513 Если (!MainTabPtr)
515   Возвращает nullptr
518 Объявляет — const FStructureDetailsViewArgs StructDetailsViewArgs;
519 Объявляет — FDetailsViewArgs DetailsViewArgs;
520 Записывает в DetailsViewArgs.bShowOptions значение false
521 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
522 Записывает в DetailsViewArgs.bAllowSearch значение false
523 Записывает в DetailsViewArgs.bShowScrollBar значение false
525 Возвращает MainTabPtr->CreateStructureDetailsView(DetailsViewArgs,StructDetailsViewArgs, nullptr)
```

<a id="sym-121399"></a>

## SChaosVDSceneQueryDataInspector::HandleSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 528 · function

```
void SChaosVDSceneQueryDataInspector::HandleSceneUpdated()
```

AST · строки 528–538

```
530 Если (GetCurrentDataBeingInspected())
532   Записывает в bIsUpToDate значение false
534 Иначе
536   Вызывает ClearInspector()
```

<a id="sym-121400"></a>

## SChaosVDSceneQueryDataInspector::HandleSubQueryNameSelected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 540 · function

```
void SChaosVDSceneQueryDataInspector::HandleSubQueryNameSelected(TSharedPtr<FName> Name)
```

AST · строки 540–557

```
542 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
543 Если (!ScenePtr)
545   Завершает вызов без значения
548 Если (const FChaosVDSQSubQueryID* SelectedQueryID = CurrentSubQueriesByName.Find(Name))
550   Вызывает SelectQueryToInspectByID(SelectedQueryID->QueryID, SelectedQueryID->SolverID)
551   Завершает вызов без значения
554 Вызывает ClearInspector()
556 Вызывает UE_LOGF(LogChaosVDEditor, Error,"[%ls] Failed to find selected subquery.", ANSI_TO_TCHAR(__FUNCTION__))
```

<a id="sym-121401"></a>

## SChaosVDSceneQueryDataInspector::ClearInspector

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 559 · function

```
void SChaosVDSceneQueryDataInspector::ClearInspector()
```

AST · строки 559–581

```
561 Если (SceneQueryDataDetailsView && SceneQueryDataDetailsView->GetStructureProvider())
563   Вызывает SceneQueryDataDetailsView->SetStructureData(nullptr)
566 Если (SceneQueryHitDataDetailsView && SceneQueryHitDataDetailsView->GetStructureProvider())
568   Вызывает SceneQueryHitDataDetailsView->SetStructureData(nullptr)
571 Если (SubQueryNamePickerWidget)
573   Вызывает SubQueryNamePickerWidget->UpdateNameList({})
576 Вызывает CurrentSubQueriesByName.Empty()
578 Записывает в CurrentSceneQueryBeingInspectedHandle значение MakeShared<FChaosVDSolverDataSelectionHandle>()
580 Записывает в bIsUpToDate значение true
```

<a id="sym-121402"></a>

## SChaosVDSceneQueryDataInspector::GetOutOfDateWarningVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 583 · function

```
EVisibility SChaosVDSceneQueryDataInspector::GetOutOfDateWarningVisibility() const
```

Выбирает возвращаемое выражение по условию bIsUpToDate. При истинном условии вычисляется EVisibility::Collapsed, при ложном — EVisibility::Visible.

AST · строки 583–586

```
585 Возвращает bIsUpToDate ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-121403"></a>

## SChaosVDSceneQueryDataInspector::GetQueryDetailsSectionVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 588 · function

```
EVisibility SChaosVDSceneQueryDataInspector::GetQueryDetailsSectionVisibility() const
```

AST · строки 588–592

```
590 Объявляет — const TSharedPtr<FChaosVDQueryDataWrapper> QueryDataBeingInspected = CurrentSceneQueryBeingInspectedHandle->GetDataAsShared<FChaosVDQueryDataWrapper>();
591 Возвращает QueryDataBeingInspected ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-121404"></a>

## SChaosVDSceneQueryDataInspector::GetQueryStepPlaybackControlsVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 594 · function

```
EVisibility SChaosVDSceneQueryDataInspector::GetQueryStepPlaybackControlsVisibility() const
```

AST · строки 594–599

```
596 Объявляет — const TSharedPtr<FChaosVDQueryDataWrapper> QueryDataBeingInspected = CurrentSceneQueryBeingInspectedHandle->GetDataAsShared<FChaosVDQueryDataWrapper>();
598 Возвращает bIsUpToDate && QueryDataBeingInspected ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-121405"></a>

## SChaosVDSceneQueryDataInspector::GetSQVisitDetailsSectionVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 601 · function

```
EVisibility SChaosVDSceneQueryDataInspector::GetSQVisitDetailsSectionVisibility() const
```

AST · строки 601–605

```
603 Объявляет — const TSharedPtr<FChaosVDQueryDataWrapper> QueryDataBeingInspected = CurrentSceneQueryBeingInspectedHandle->GetDataAsShared<FChaosVDQueryDataWrapper>();
604 Возвращает QueryDataBeingInspected && QueryDataBeingInspected->SQVisitData.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-121406"></a>

## SChaosVDSceneQueryDataInspector::GetNothingSelectedMessageVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 607 · function

```
EVisibility SChaosVDSceneQueryDataInspector::GetNothingSelectedMessageVisibility() const
```

AST · строки 607–611

```
609 Объявляет — const TSharedPtr<FChaosVDQueryDataWrapper> QueryDataBeingInspected = CurrentSceneQueryBeingInspectedHandle->GetDataAsShared<FChaosVDQueryDataWrapper>();
610 Возвращает QueryDataBeingInspected ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-121407"></a>

## SChaosVDSceneQueryDataInspector::GetSubQuerySelectorVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 613 · function

```
EVisibility SChaosVDSceneQueryDataInspector::GetSubQuerySelectorVisibility() const
```

AST · строки 613–617

```
615 Объявляет — const TSharedPtr<FChaosVDQueryDataWrapper> QueryDataBeingInspected = CurrentSceneQueryBeingInspectedHandle->GetDataAsShared<FChaosVDQueryDataWrapper>();
616 Возвращает QueryDataBeingInspected && QueryDataBeingInspected->SubQueriesIDs.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-121408"></a>

## SChaosVDSceneQueryDataInspector::GetParentQuerySelectorVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 619 · function

```
EVisibility SChaosVDSceneQueryDataInspector::GetParentQuerySelectorVisibility() const
```

AST · строки 619–623

```
621 Объявляет — const TSharedPtr<FChaosVDQueryDataWrapper> QueryDataBeingInspected = CurrentSceneQueryBeingInspectedHandle->GetDataAsShared<FChaosVDQueryDataWrapper>();
622 Возвращает QueryDataBeingInspected && QueryDataBeingInspected->ParentQueryID != INDEX_NONE ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-121409"></a>

## SChaosVDSceneQueryDataInspector::GetSelectParticleHitStateEnable

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 625 · function

```
bool SChaosVDSceneQueryDataInspector::GetSelectParticleHitStateEnable() const
```

AST · строки 625–634

```
627 Объявляет — const TSharedPtr<FChaosVDQueryDataWrapper> QueryDataBeingInspected = CurrentSceneQueryBeingInspectedHandle->GetDataAsShared<FChaosVDQueryDataWrapper>();
628 Если (QueryDataBeingInspected && QueryDataBeingInspected->SQVisitData.IsValidIndex(QueryDataBeingInspected->CurrentVisitIndex))
630   Возвращает QueryDataBeingInspected->SQVisitData[QueryDataBeingInspected->CurrentVisitIndex].ParticleIndex != INDEX_NONE
633 Возвращает false
```

<a id="sym-121410"></a>

## SChaosVDSceneQueryDataInspector::GetSQVisitStepsEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 636 · function

```
bool SChaosVDSceneQueryDataInspector::GetSQVisitStepsEnabled() const
```

AST · строки 636–640

```
638 Объявляет — const TSharedPtr<FChaosVDQueryDataWrapper> QueryDataBeingInspected = CurrentSceneQueryBeingInspectedHandle->GetDataAsShared<FChaosVDQueryDataWrapper>();
639 Возвращает QueryDataBeingInspected && QueryDataBeingInspected->SQVisitData.Num() > 0
```

<a id="sym-121411"></a>

## SChaosVDSceneQueryDataInspector::GetCurrentDataBeingInspected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 642 · function

```
TSharedPtr<FChaosVDQueryDataWrapper> SChaosVDSceneQueryDataInspector::GetCurrentDataBeingInspected() const
```

AST · строки 642–646

```
644 Объявляет — const TSharedPtr<FChaosVDQueryDataWrapper> QueryDataBeingInspected = CurrentSceneQueryBeingInspectedHandle->GetDataAsShared<FChaosVDQueryDataWrapper>();
645 Возвращает QueryDataBeingInspected
```

<a id="sym-121412"></a>

## SChaosVDSceneQueryDataInspector::GetCurrentMinSQVisitIndex

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 648 · function

```
int32 SChaosVDSceneQueryDataInspector::GetCurrentMinSQVisitIndex() const
```

AST · строки 648–651

```
650 Возвращает 0
```

<a id="sym-121413"></a>

## SChaosVDSceneQueryDataInspector::GetCurrentMaxSQVisitIndex

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 653 · function

```
int32 SChaosVDSceneQueryDataInspector::GetCurrentMaxSQVisitIndex() const
```

AST · строки 653–662

```
655 Если (const TSharedPtr<FChaosVDQueryDataWrapper> QueryDataBeingInspected = GetCurrentDataBeingInspected())
657   Объявляет — const int32 SQVisitsNum = QueryDataBeingInspected->SQVisitData.Num();
658   Возвращает SQVisitsNum > 0 ? SQVisitsNum -1 : 0
661 Возвращает 0
```

<a id="sym-121414"></a>

## SChaosVDSceneQueryDataInspector::GetCurrentSQVisitIndex

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 664 · function

```
int32 SChaosVDSceneQueryDataInspector::GetCurrentSQVisitIndex() const
```

AST · строки 664–668

```
666 Объявляет — const TSharedPtr<FChaosVDQueryDataWrapper> QueryDataBeingInspected = GetCurrentDataBeingInspected();
667 Возвращает QueryDataBeingInspected ? QueryDataBeingInspected->CurrentVisitIndex : 0
```

<a id="sym-121415"></a>

## SChaosVDSceneQueryDataInspector::HandleSQVisitTimelineInput

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.cpp, строка 670 · function

```
void SChaosVDSceneQueryDataInspector::HandleSQVisitTimelineInput(EChaosVDPlaybackButtonsID InputID)
```

AST · строки 670–693

```
672 Если (const TSharedPtr<FChaosVDQueryDataWrapper> QueryDataBeingInspected = GetCurrentDataBeingInspected())
674   Выбор ветви — switch (InputID)
676     Ветка EChaosVDPlaybackButtonsID::Next
678       Вызывает HandleQueryStepSelectionUpdated(QueryDataBeingInspected->CurrentVisitIndex +1)
679       Выходит из ближайшего цикла или switch — break;
681     Ветка EChaosVDPlaybackButtonsID::Prev
683       Вызывает HandleQueryStepSelectionUpdated(QueryDataBeingInspected->CurrentVisitIndex -1)
684       Выходит из ближайшего цикла или switch — break;
686     Ветка EChaosVDPlaybackButtonsID::Play
687     Ветка EChaosVDPlaybackButtonsID::Pause
688     Ветка EChaosVDPlaybackButtonsID::Stop
689     Ветка default
690       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-121416"></a>

## SChaosVDSceneQueryDataInspector::SChaosVDSceneQueryDataInspector

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 32 · prototype

```
SChaosVDSceneQueryDataInspector::SChaosVDSceneQueryDataInspector()
```

[Разбор связанной реализации](symbols-0122.md#sym-121381)

<a id="sym-121417"></a>

## SChaosVDSceneQueryDataInspector::RegisterSceneEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 33 · prototype

```
void SChaosVDSceneQueryDataInspector::RegisterSceneEvents()
```

[Разбор связанной реализации](symbols-0122.md#sym-121382)

<a id="sym-121418"></a>

## SChaosVDSceneQueryDataInspector::UnregisterSceneEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 34 · prototype

```
void SChaosVDSceneQueryDataInspector::UnregisterSceneEvents()
```

[Разбор связанной реализации](symbols-0122.md#sym-121383)

<a id="sym-121419"></a>

## SChaosVDSceneQueryDataInspector::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 36 · function

```
SChaosVDSceneQueryDataInspector::SLATE_BEGIN_ARGS(SChaosVDSceneQueryDataInspector)
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-121420"></a>

## SChaosVDSceneQueryDataInspector::~SChaosVDSceneQueryDataInspector

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 41 · prototype

```
SLATE_END_ARGS () SChaosVDSceneQueryDataInspector::~SChaosVDSceneQueryDataInspector()
```

Реализация для этой записи пока не установлена.

<a id="sym-121421"></a>

## SChaosVDSceneQueryDataInspector::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 44 · prototype

```
void SChaosVDSceneQueryDataInspector::Construct(const FArguments & InArgs,const TWeakPtr<FChaosVDScene> & InScenePtr,const TSharedRef<SChaosVDMainTab> & InMainTab)
```

[Разбор связанной реализации](symbols-0122.md#sym-121385)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-121422"></a>

## SChaosVDSceneQueryDataInspector::SetQueryDataToInspect

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 47 · prototype

```
void SChaosVDSceneQueryDataInspector::SetQueryDataToInspect(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InDataSelectionHandle)
```

[Разбор связанной реализации](symbols-0122.md#sym-121390)

Комментарий исходника

```
Sets a new query data to be inspected
```

<a id="sym-121423"></a>

## SChaosVDSceneQueryDataInspector::GenerateQueryTagInfoRow

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 51 · prototype

```
TSharedRef<SWidget> SChaosVDSceneQueryDataInspector::GenerateQueryTagInfoRow()
```

[Разбор связанной реализации](symbols-0122.md#sym-121389)

<a id="sym-121424"></a>

## SChaosVDSceneQueryDataInspector::GenerateQueryNavigationBoxWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 52 · prototype

```
TSharedRef<SWidget> SChaosVDSceneQueryDataInspector::GenerateQueryNavigationBoxWidget(float TagTitleBoxHorizontalPadding,float TagTitleBoxVerticalPadding)
```

[Разбор связанной реализации](symbols-0122.md#sym-121386)

<a id="sym-121425"></a>

## SChaosVDSceneQueryDataInspector::GenerateQueryDetailsPanelSection

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 53 · prototype

```
TSharedRef<SWidget> SChaosVDSceneQueryDataInspector::GenerateQueryDetailsPanelSection(float InnerDetailsPanelsHorizontalPadding,float InnerDetailsPanelsVerticalPadding)
```

[Разбор связанной реализации](symbols-0122.md#sym-121387)

<a id="sym-121426"></a>

## SChaosVDSceneQueryDataInspector::GenerateVisitStepControls

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 54 · prototype

```
TSharedRef<SWidget> SChaosVDSceneQueryDataInspector::GenerateVisitStepControls()
```

[Разбор связанной реализации](symbols-0122.md#sym-121388)

<a id="sym-121427"></a>

## SChaosVDSceneQueryDataInspector::HandleQueryStepSelectionUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 56 · prototype

```
void SChaosVDSceneQueryDataInspector::HandleQueryStepSelectionUpdated(int32 NewStepIndex)
```

[Разбор связанной реализации](symbols-0122.md#sym-121392)

<a id="sym-121428"></a>

## SChaosVDSceneQueryDataInspector::GetQueryBeingInspectedTag

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 58 · prototype

```
FText SChaosVDSceneQueryDataInspector::GetQueryBeingInspectedTag() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121393)

<a id="sym-121429"></a>

## SChaosVDSceneQueryDataInspector::GetSQVisitsStepsText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 59 · prototype

```
FText SChaosVDSceneQueryDataInspector::GetSQVisitsStepsText() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121394)

<a id="sym-121430"></a>

## SChaosVDSceneQueryDataInspector::SelectParticleForCurrentQueryData

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 61 · prototype

```
FReply SChaosVDSceneQueryDataInspector::SelectParticleForCurrentQueryData() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121395)

<a id="sym-121431"></a>

## SChaosVDSceneQueryDataInspector::SelectQueryToInspectByID

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 62 · prototype

```
FReply SChaosVDSceneQueryDataInspector::SelectQueryToInspectByID(int32 QueryID,int32 SolverID)
```

[Разбор связанной реализации](symbols-0122.md#sym-121396)

<a id="sym-121432"></a>

## SChaosVDSceneQueryDataInspector::SelectParentQuery

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 63 · prototype

```
FReply SChaosVDSceneQueryDataInspector::SelectParentQuery()
```

[Разбор связанной реализации](symbols-0122.md#sym-121397)

<a id="sym-121433"></a>

## SChaosVDSceneQueryDataInspector::CreateDataDetailsView

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 65 · prototype

```
TSharedPtr<IStructureDetailsView> SChaosVDSceneQueryDataInspector::CreateDataDetailsView() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121398)

<a id="sym-121434"></a>

## SChaosVDSceneQueryDataInspector::HandleSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 67 · prototype

```
void SChaosVDSceneQueryDataInspector::HandleSceneUpdated()
```

[Разбор связанной реализации](symbols-0122.md#sym-121399)

<a id="sym-121435"></a>

## SChaosVDSceneQueryDataInspector::HandleSubQueryNameSelected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 68 · prototype

```
void SChaosVDSceneQueryDataInspector::HandleSubQueryNameSelected(TSharedPtr<FName> Name)
```

[Разбор связанной реализации](symbols-0122.md#sym-121400)

<a id="sym-121436"></a>

## SChaosVDSceneQueryDataInspector::ClearInspector

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 70 · prototype

```
void SChaosVDSceneQueryDataInspector::ClearInspector()
```

[Разбор связанной реализации](symbols-0122.md#sym-121401)

<a id="sym-121437"></a>

## SChaosVDSceneQueryDataInspector::GetOutOfDateWarningVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 72 · prototype

```
EVisibility SChaosVDSceneQueryDataInspector::GetOutOfDateWarningVisibility() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121402)

<a id="sym-121438"></a>

## SChaosVDSceneQueryDataInspector::GetQueryDetailsSectionVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 73 · prototype

```
EVisibility SChaosVDSceneQueryDataInspector::GetQueryDetailsSectionVisibility() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121403)

<a id="sym-121439"></a>

## SChaosVDSceneQueryDataInspector::GetQueryStepPlaybackControlsVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 74 · prototype

```
EVisibility SChaosVDSceneQueryDataInspector::GetQueryStepPlaybackControlsVisibility() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121404)

<a id="sym-121440"></a>

## SChaosVDSceneQueryDataInspector::GetSQVisitDetailsSectionVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 75 · prototype

```
EVisibility SChaosVDSceneQueryDataInspector::GetSQVisitDetailsSectionVisibility() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121405)

<a id="sym-121441"></a>

## SChaosVDSceneQueryDataInspector::GetNothingSelectedMessageVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 76 · prototype

```
EVisibility SChaosVDSceneQueryDataInspector::GetNothingSelectedMessageVisibility() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121406)

<a id="sym-121442"></a>

## SChaosVDSceneQueryDataInspector::GetSubQuerySelectorVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 77 · prototype

```
EVisibility SChaosVDSceneQueryDataInspector::GetSubQuerySelectorVisibility() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121407)

<a id="sym-121443"></a>

## SChaosVDSceneQueryDataInspector::GetParentQuerySelectorVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 78 · prototype

```
EVisibility SChaosVDSceneQueryDataInspector::GetParentQuerySelectorVisibility() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121408)

<a id="sym-121444"></a>

## SChaosVDSceneQueryDataInspector::GetSelectParticleHitStateEnable

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 80 · prototype

```
bool SChaosVDSceneQueryDataInspector::GetSelectParticleHitStateEnable() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121409)

<a id="sym-121445"></a>

## SChaosVDSceneQueryDataInspector::GetSQVisitStepsEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 81 · prototype

```
bool SChaosVDSceneQueryDataInspector::GetSQVisitStepsEnabled() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121410)

<a id="sym-121446"></a>

## SChaosVDSceneQueryDataInspector::GetCurrentDataBeingInspected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 83 · prototype

```
TSharedPtr<FChaosVDQueryDataWrapper> SChaosVDSceneQueryDataInspector::GetCurrentDataBeingInspected() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121411)

<a id="sym-121447"></a>

## SChaosVDSceneQueryDataInspector::GetCurrentMinSQVisitIndex

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 107 · prototype

```
int32 SChaosVDSceneQueryDataInspector::GetCurrentMinSQVisitIndex() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121412)

<a id="sym-121448"></a>

## SChaosVDSceneQueryDataInspector::GetCurrentMaxSQVisitIndex

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 108 · prototype

```
int32 SChaosVDSceneQueryDataInspector::GetCurrentMaxSQVisitIndex() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121413)

<a id="sym-121449"></a>

## SChaosVDSceneQueryDataInspector::GetCurrentSQVisitIndex

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 109 · prototype

```
int32 SChaosVDSceneQueryDataInspector::GetCurrentSQVisitIndex() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121414)

<a id="sym-121450"></a>

## SChaosVDSceneQueryDataInspector::HandleSQVisitTimelineInput

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 111 · prototype

```
void SChaosVDSceneQueryDataInspector::HandleSQVisitTimelineInput(EChaosVDPlaybackButtonsID InputID)
```

[Разбор связанной реализации](symbols-0122.md#sym-121415)

<a id="sym-121451"></a>

## FScopedSQInspectorSilencedSelectionEvents::FScopedSQInspectorSilencedSelectionEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 119 · function

```
FScopedSQInspectorSilencedSelectionEvents::FScopedSQInspectorSilencedSelectionEvents(SChaosVDSceneQueryDataInspector & InInspectorIgnoringEvents)
```

AST · строки 119–122

```
119 Инициализирует — : InspectorIgnoringSelectionEvents(InInspectorIgnoringEvents)
121 Записывает в InspectorIgnoringSelectionEvents.bListenToSelectionEvents значение false
```

<a id="sym-121452"></a>

## FScopedSQInspectorSilencedSelectionEvents::~FScopedSQInspectorSilencedSelectionEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryDataInspector.h, строка 124 · function

```
FScopedSQInspectorSilencedSelectionEvents::~FScopedSQInspectorSilencedSelectionEvents()
```

Выполняет присваивание InspectorIgnoringSelectionEvents.bListenToSelectionEvents из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–127

```
126 Записывает в InspectorIgnoringSelectionEvents.bListenToSelectionEvents значение true
```

<a id="sym-121453"></a>

## SChaosVDSceneQueryTree::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTree.cpp, строка 13 · function

```
void SChaosVDSceneQueryTree::Construct(const FArguments & InArgs)
```

AST · строки 13–89

```
15 Записывает в QueryItemSelectedDelegate значение InArgs._OnItemSelected
16 Записывает в QueryItemFocusedDelegate значение InArgs._OnItemFocused
18 Объявляет — constexpr float BottomPadding = 2.0f;
19 Объявляет — constexpr float NoPadding = 0.0f;
20 Объявляет — constexpr float VerticalPadding = 0.0f;
22 Объявляет — static FMargin ColumHeaderTextMargin(NoPadding,VerticalPadding);
24 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(NoPadding, NoPadding, NoPadding, BottomPadding) [ SAssignNew(SceneQueriesListWidget, STreeView<TSharedPtr<FChaosVDSceneQueryTreeItem>>) .OnGenerateRow(this, &SChaosVDSceneQueryTree::GenerateSceneQueryDataRow) .OnSelectionChanged(this, &SChaosVDSceneQueryTree::QueryTreeSelectionChanged) .OnGetChildren(this, &SChaosVDSceneQueryTree::OnGetChildrenForQueryItem) .TreeItemsSource(&InternalTreeItemSourceData) .OnMouseButtonDoubleClick(this, &SChaosVDSceneQueryTree::HandleFocusRequest) .SelectionMode(ESelectionMode::Type::Single) .HighlightParentNodesForSelection(true) .HeaderRow( // TODO: Add sort support for the columns SNew(SHeaderRow) +SHeaderRow::Column(ColumnNames.Visibility) .SortMode(EColumnSortMode::None) .FixedWidth(24.f) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .HeaderContentPadding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Level.VisibleIcon16x")) ] +SHeaderRow::Column(ColumnNames.TraceTag) .SortMode(EColumnSortMode::None) .HAlignCell(HAlign_Left) [ SNew(STextBlock) .Margin(ColumHeaderTextMargin) .Text(LOCTEXT("QueryListTagHeader", "Trace Tag")) ] +SHeaderRow::Column(ColumnNames.TraceOwner) .SortMode(EColumnSortMode::None) .HAlignCell(HAlign_Left) [ SNew(STextBlock) .Margin(ColumHeaderTextMargin) .Text(LOCTEXT("QueryListOwnerHeader", "Trace Owner")) ] +SHeaderRow::Column(ColumnNames.QueryType) .SortMode(EColumnSortMode::None) .HAlignCell(HAlign_Left) [ SNew(STextBlock) .Margin(ColumHeaderTextMargin) .Text(LOCTEXT("QueryListTypeHeader", "Query Type")) ] +SHeaderRow::Column(ColumnNames.SolverName) .SortMode(EColumnSortMode::None) .HAlignCell(HAlign_Left) [ SNew(STextBlock) .Margin(ColumHeaderTextMargin) .Text(LOCTEXT("QueryListSolverNameHeader", "Solver Name")) ] ) ] ]
```

<a id="sym-121454"></a>

## SChaosVDSceneQueryTree::GenerateSceneQueryDataRow

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTree.cpp, строка 91 · function

```
TSharedRef<ITableRow> SChaosVDSceneQueryTree::GenerateSceneQueryDataRow(TSharedPtr<FChaosVDSceneQueryTreeItem> SceneQueryData,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 91–109

```
93 Если (!SceneQueryData)
95   Возвращает SNew(STableRow< TSharedPtr<FString> >, OwnerTable) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("SChaosVDSceneQueryListErrorMessage", "Failed to read data for solver.")) ] ]
107 Возвращает SNew(SChaosVDSceneQueryTreeRow, OwnerTable) .Item(SceneQueryData)
```

<a id="sym-121455"></a>

## SChaosVDSceneQueryTree::QueryTreeSelectionChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTree.cpp, строка 111 · function

```
void SChaosVDSceneQueryTree::QueryTreeSelectionChanged(TSharedPtr<FChaosVDSceneQueryTreeItem> SelectedQuery,ESelectInfo::Type Type)
```

Передаёт управление QueryItemSelectedDelegate.ExecuteIfBound с аргументами SelectedQuery, Type. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает QueryItemSelectedDelegate.ExecuteIfBound(SelectedQuery, Type)
```

<a id="sym-121456"></a>

## SChaosVDSceneQueryTree::OnGetChildrenForQueryItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTree.cpp, строка 116 · function

```
void SChaosVDSceneQueryTree::OnGetChildrenForQueryItem(TSharedPtr<FChaosVDSceneQueryTreeItem> QueryEntry,TArray<TSharedPtr<FChaosVDSceneQueryTreeItem>> & OutQueries)
```

Передаёт управление OutQueries.Append с аргументами QueryEntry->SubItems. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает OutQueries.Append(QueryEntry->SubItems)
```

<a id="sym-121457"></a>

## SChaosVDSceneQueryTree::SetExternalSourceData

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTree.cpp, строка 121 · function

```
void SChaosVDSceneQueryTree::SetExternalSourceData(const TSharedPtr<TArray<TSharedPtr<FChaosVDSceneQueryTreeItem>>> & InUpdatedSceneQueryDataSource)
```

AST · строки 121–136

```
123 Если (ExternalTreeItemSourceData != InUpdatedSceneQueryDataSource)
125   Записывает в ExternalTreeItemSourceData значение InUpdatedSceneQueryDataSource
126   Вызывает SceneQueriesListWidget->SetTreeItemsSource(ExternalTreeItemSourceData.Get())
129 Перебор — for (const TSharedPtr<FChaosVDSceneQueryTreeItem>& TreeItem : *ExternalTreeItemSourceData)
131   Вызывает SceneQueriesListWidget->SetItemExpansion(TreeItem, true)
134 Вызывает SceneQueriesListWidget->RebuildList()
135 Вызывает SceneQueriesListWidget->RequestTreeRefresh()
```

<a id="sym-121458"></a>

## SChaosVDSceneQueryTree::SelectItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTree.cpp, строка 138 · function

```
void SChaosVDSceneQueryTree::SelectItem(const TSharedPtr<FChaosVDSceneQueryTreeItem> & ItemToSelect,ESelectInfo::Type Type)
```

Передаёт управление SceneQueriesListWidget->SetSelection с аргументами ItemToSelect, Type. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает SceneQueriesListWidget->SetSelection(ItemToSelect, Type)
```

<a id="sym-121459"></a>

## SChaosVDSceneQueryTree::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTree.cpp, строка 143 · function

```
void SChaosVDSceneQueryTree::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление SCompoundWidget::Tick с аргументами AllottedGeometry, InCurrentTime, InDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-121460"></a>

## SChaosVDSceneQueryTree::HandleFocusRequest

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTree.cpp, строка 148 · function

```
void SChaosVDSceneQueryTree::HandleFocusRequest(TSharedPtr<FChaosVDSceneQueryTreeItem> InFocusedItem)
```

Передаёт управление QueryItemFocusedDelegate.ExecuteIfBound с аргументами InFocusedItem. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает QueryItemFocusedDelegate.ExecuteIfBound(InFocusedItem)
```

<a id="sym-121461"></a>

## SChaosVDSceneQueryTree::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTree.h, строка 35 · function

```
SChaosVDSceneQueryTree::SLATE_BEGIN_ARGS(SChaosVDSceneQueryTree)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-121462"></a>

## SChaosVDSceneQueryTree::SLATE_EVENT

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTree.h, строка 36 · prototype

```
SChaosVDSceneQueryTree::SLATE_EVENT(FChaosVDQueryTreeItemSelected,OnItemSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-121463"></a>

## SChaosVDSceneQueryTree::SetExternalSourceData

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTree.h, строка 42 · prototype

```
void SChaosVDSceneQueryTree::SetExternalSourceData(const TSharedPtr<TArray<TSharedPtr<FChaosVDSceneQueryTreeItem>>> & InUpdatedSceneQueryDataSource)
```

[Разбор связанной реализации](symbols-0122.md#sym-121457)

<a id="sym-121464"></a>

## SChaosVDSceneQueryTree::SelectItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTree.h, строка 44 · prototype

```
void SChaosVDSceneQueryTree::SelectItem(const TSharedPtr<FChaosVDSceneQueryTreeItem> & ItemToSelect,ESelectInfo::Type Type)
```

[Разбор связанной реализации](symbols-0122.md#sym-121458)

<a id="sym-121465"></a>

## SChaosVDSceneQueryTree::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTree.h, строка 46 · prototype

```
void SChaosVDSceneQueryTree::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0122.md#sym-121459)

<a id="sym-121466"></a>

## SChaosVDSceneQueryTree::HandleFocusRequest

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTree.h, строка 50 · prototype

```
void SChaosVDSceneQueryTree::HandleFocusRequest(TSharedPtr<FChaosVDSceneQueryTreeItem> InFocusedItem)
```

[Разбор связанной реализации](symbols-0122.md#sym-121460)

<a id="sym-121467"></a>

## SChaosVDSceneQueryTree::GenerateSceneQueryDataRow

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTree.h, строка 52 · prototype

```
TSharedRef<ITableRow> SChaosVDSceneQueryTree::GenerateSceneQueryDataRow(TSharedPtr<FChaosVDSceneQueryTreeItem> SceneQueryData,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0122.md#sym-121454)

<a id="sym-121468"></a>

## SChaosVDSceneQueryTree::QueryTreeSelectionChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTree.h, строка 54 · prototype

```
void SChaosVDSceneQueryTree::QueryTreeSelectionChanged(TSharedPtr<FChaosVDSceneQueryTreeItem> SelectedQuery,ESelectInfo::Type Type)
```

[Разбор связанной реализации](symbols-0122.md#sym-121455)

<a id="sym-121469"></a>

## SChaosVDSceneQueryTree::OnGetChildrenForQueryItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTree.h, строка 56 · prototype

```
void SChaosVDSceneQueryTree::OnGetChildrenForQueryItem(TSharedPtr<FChaosVDSceneQueryTreeItem> QueryEntry,TArray<TSharedPtr<FChaosVDSceneQueryTreeItem>> & OutQueries)
```

[Разбор связанной реализации](symbols-0122.md#sym-121456)

<a id="sym-121470"></a>

## SChaosVDSceneQueryTreeRow::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTreeRow.cpp, строка 15 · function

```
void SChaosVDSceneQueryTreeRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 15–22

```
17 Записывает в Item значение InArgs._Item
18 Объявляет — FSuperRowType::FArguments Args = FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow"));
21 Вызывает SMultiColumnTableRow<TSharedPtr<const FChaosVDSceneQueryTreeItem>>::Construct(Args, InOwnerTableView)
```

<a id="sym-121471"></a>

## SChaosVDSceneQueryTreeRow::GenerateWidgetForColumn

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTreeRow.cpp, строка 24 · function

```
TSharedRef<SWidget> SChaosVDSceneQueryTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 24–86

```
26 Если (!Item)
28   Возвращает SNullWidget::NullWidget
31 Объявляет — TSharedPtr<const FChaosVDQueryDataWrapper> QueryDataPtr = Item->ItemWeakPtr.Pin();
32 Если (!QueryDataPtr)
34   Возвращает SNullWidget::NullWidget
37 Если (ColumnName == SChaosVDSceneQueryTree::ColumnNames.TraceTag)
39   Объявляет — constexpr float NoPadding = 0.0f;
40   Объявляет — constexpr float ExpanderLeftPadding = 6.0f;
41   Объявляет — constexpr float ExpanderIndentAmount = 12.0f;
43   Возвращает SNew(SBox) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(ExpanderLeftPadding, NoPadding, NoPadding, NoPadding) [ SNew(SExpanderArrow, SharedThis(this)).IndentAmount(ExpanderIndentAmount) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ GenerateTextWidgetFromName(QueryDataPtr->CollisionQueryParams.TraceTag) ] ]
60 Если (ColumnName == SChaosVDSceneQueryTree::ColumnNames.TraceOwner)
62   Возвращает GenerateTextWidgetFromName(QueryDataPtr->CollisionQueryParams.OwnerTag)
65 Если (ColumnName == SChaosVDSceneQueryTree::ColumnNames.QueryType)
67   Возвращает GenerateTextWidgetFromText(UEnum::GetDisplayValueAsText(QueryDataPtr->Type))
70 Если (ColumnName == SChaosVDSceneQueryTree::ColumnNames.SolverName)
72   Возвращает GenerateTextWidgetFromName(Item->OwnerSolverName)
75 Если (ColumnName == SChaosVDSceneQueryTree::ColumnNames.Visibility)
77   Возвращает SNew(SImage) .IsEnabled(false) .Visibility(this, &SChaosVDSceneQueryTreeRow::GetVisibilityIconVisibility) .ColorAndOpacity(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("SceneUqreyBrowserItemVisibilityToolTip","Visibility is controlled by the Visualization Flags menu")) .Image(this, &SChaosVDSceneQueryTreeRow::GetVisibilityIconForCurrentItem)
85 Возвращает SNullWidget::NullWidget
```

<a id="sym-121472"></a>

## SChaosVDSceneQueryTreeRow::GetVisibilityIconVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTreeRow.cpp, строка 88 · function

```
EVisibility SChaosVDSceneQueryTreeRow::GetVisibilityIconVisibility() const
```

AST · строки 88–93

```
92 Возвращает Item && Item->bIsVisible ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-121473"></a>

## SChaosVDSceneQueryTreeRow::GenerateTextWidgetFromName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTreeRow.cpp, строка 95 · function

```
TSharedRef<SWidget> SChaosVDSceneQueryTreeRow::GenerateTextWidgetFromName(FName Name)
```

AST · строки 95–98

```
97 Возвращает GenerateTextWidgetFromText(FText::FromName(Name))
```

<a id="sym-121474"></a>

## SChaosVDSceneQueryTreeRow::GenerateTextWidgetFromText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTreeRow.cpp, строка 100 · function

```
TSharedRef<SWidget> SChaosVDSceneQueryTreeRow::GenerateTextWidgetFromText(const FText & Text)
```

AST · строки 100–108

```
102 Объявляет — constexpr float MarginLeft = 4.0f;
103 Объявляет — constexpr float NoMargin = 0.0f;
105 Возвращает SNew(STextBlock) .Margin(FMargin(MarginLeft,NoMargin,NoMargin,NoMargin)) .Text(Text)
```

<a id="sym-121475"></a>

## SChaosVDSceneQueryTreeRow::GetVisibilityIconForCurrentItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTreeRow.cpp, строка 110 · function

```
const FSlateBrush * SChaosVDSceneQueryTreeRow::GetVisibilityIconForCurrentItem() const
```

AST · строки 110–118

```
112 Если (!Item)
114   Возвращает nullptr
117 Возвращает Item->bIsVisible ? FAppStyle::Get().GetBrush(TEXT("Level.VisibleIcon16x")) : FAppStyle::Get().GetBrush(TEXT("Level.NotVisibleIcon16x"))
```

<a id="sym-121476"></a>

## SChaosVDSceneQueryTreeRow::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTreeRow.h, строка 19 · function

```
SChaosVDSceneQueryTreeRow::SLATE_BEGIN_ARGS(SChaosVDSceneQueryTreeRow)
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-121477"></a>

## SChaosVDSceneQueryTreeRow::SLATE_ARGUMENT

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTreeRow.h, строка 22 · prototype

```
SChaosVDSceneQueryTreeRow::SLATE_ARGUMENT(TSharedPtr<FChaosVDSceneQueryTreeItem>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-121478"></a>

## SChaosVDSceneQueryTreeRow::GenerateWidgetForColumn

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTreeRow.h, строка 28 · prototype

```
TSharedRef<SWidget> SChaosVDSceneQueryTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0122.md#sym-121471)

<a id="sym-121479"></a>

## SChaosVDSceneQueryTreeRow::GetVisibilityIconVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTreeRow.h, строка 32 · prototype

```
EVisibility SChaosVDSceneQueryTreeRow::GetVisibilityIconVisibility() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121472)

<a id="sym-121480"></a>

## SChaosVDSceneQueryTreeRow::GenerateTextWidgetFromName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTreeRow.h, строка 34 · prototype

```
TSharedRef<SWidget> SChaosVDSceneQueryTreeRow::GenerateTextWidgetFromName(FName Name)
```

[Разбор связанной реализации](symbols-0122.md#sym-121473)

<a id="sym-121481"></a>

## SChaosVDSceneQueryTreeRow::GenerateTextWidgetFromText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTreeRow.h, строка 35 · prototype

```
TSharedRef<SWidget> SChaosVDSceneQueryTreeRow::GenerateTextWidgetFromText(const FText & Text)
```

[Разбор связанной реализации](symbols-0122.md#sym-121474)

<a id="sym-121482"></a>

## SChaosVDSceneQueryTreeRow::GetVisibilityIconForCurrentItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSceneQueryTreeRow.h, строка 37 · prototype

```
const FSlateBrush * SChaosVDSceneQueryTreeRow::GetVisibilityIconForCurrentItem() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121475)

<a id="sym-121483"></a>

## SChaosVDSolverPlaybackControls::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 16 · function

```
void SChaosVDSolverPlaybackControls::Construct(const FArguments & InArgs,const TSharedRef<const FChaosVDTrackInfo> & InSolverTrackInfo,const TWeakPtr<FChaosVDPlaybackController> & InPlaybackController)
```

AST · строки 16–132

```
18 Записывает в SolverTrackInfoRef значение InSolverTrackInfo
20 Объявляет — static const FName NAME_VisibleNotHoveredBrush = TEXT("Level.VisibleIcon16x");
21 Объявляет — static const FName NAME_NotVisibleNotHoveredBrush = TEXT("Level.NotVisibleIcon16x");
22 Объявляет — static const FName NAME_TrackSyncEnabledBrush = TEXT("LinkedIcon");
23 Объявляет — static const FName NAME_TrackSyncDisabledBrush = TEXT("UnLinkedIcon");
25 Записывает в SolverVisibleIconBrush значение FAppStyle::Get().GetBrush(NAME_VisibleNotHoveredBrush)
26 Записывает в SolverHiddenIconBrush значение FAppStyle::Get().GetBrush(NAME_NotVisibleNotHoveredBrush)
28 Записывает в SolverTrackSyncEnabledBrush значение FChaosVDStyle::Get().GetBrush(NAME_TrackSyncEnabledBrush)
29 Записывает в SolverTrackSyncDisabledBrush значение FChaosVDStyle::Get().GetBrush(NAME_TrackSyncDisabledBrush)
31 Записывает в ResimBadgeButtonStyle значение FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Menu.Button")
33 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .FillWidth(0.8f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(LOCTEXT("PlaybackViewportWidgetPhysicsFramesLabel", "Solver Frames" )) ] +SVerticalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.9f) [ SAssignNew(FramesTimelineWidget, SChaosVDTimelineWidget) .IsEnabled_Raw(this, &SChaosVDSolverPlaybackControls::CanPlayback) .ButtonVisibilityFlags(EChaosVDTimelineElementIDFlags::AllPlayback) .IsPlaying_Raw(this, &SChaosVDSolverPlaybackControls::IsPlaying) .MinFrames_Raw(this, &SChaosVDSolverPlaybackControls::GetMinFrames) .MaxFrames_Raw(this, &SChaosVDSolverPlaybackControls::GetMaxFrames) .CurrentFrame_Raw(this, &SChaosVDSolverPlaybackControls::GetCurrentFrame) .OnFrameChanged_Raw(this, &SChaosVDSolverPlaybackControls::OnFrameSelectionUpdated) .OnButtonClicked_Raw(this, &SChaosVDSolverPlaybackControls::HandleFramePlaybackButtonClicked) .OnTimelineScrubStart(this, &SChaosVDSolverPlaybackControls::HandleTimelineScrubStart) .OnTimelineScrubEnd(this, &SChaosVDSolverPlaybackControls::HandleTimelineScrubEnd) ] +SHorizontalBox::Slot() .Padding(6.0f,0.0f) .AutoWidth() [ SNew(SBorder) .BorderImage_Raw(this, &SChaosVDSolverPlaybackControls::GetFrameTypeBadgeBrush) .Padding(2.0f) .Content() [ SNew(SBox) .Padding(4.0f,0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text_Lambda([this]()->FText{ return SolverTrackInfoRef->bIsReSimulated ? LOCTEXT("PlaybackViewportWidgetPhysicsFramesResimLabel", "ReSim" ) : LOCTEXT("PlaybackViewportWidgetPhysicsFramesNormalLabel", "Normal" );}) ] ] ] ] ] +SHorizontalBox::Slot() .FillWidth(0.2f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text_Lambda([this]()->FText{ return FText::Format(LOCTEXT("PlaybackViewportWidgetStepsLabel","Solver Stage: {0}"), FText::FromStringView(GetCurrentSolverStageName()));}) ] +SVerticalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.9f) [ SAssignNew(StepsTimelineWidget, SChaosVDTimelineWidget) .IsEnabled_Raw(this, &SChaosVDSolverPlaybackControls::CanPlayback) .ButtonVisibilityFlags(EChaosVDTimelineElementIDFlags::AllManualStepping) .OnFrameChanged_Raw(this, &SChaosVDSolverPlaybackControls::OnSolverStageSelectionUpdated) .MaxFrames_Raw(this, &SChaosVDSolverPlaybackControls::GetMaxSolverStage) .MinFrames_Raw(this, &SChaosVDSolverPlaybackControls::GetMinSolverStage) .CurrentFrame_Raw(this, &SChaosVDSolverPlaybackControls::GetCurrentSolverStage) .OnButtonClicked_Raw(this, &SChaosVDSolverPlaybackControls::HandleSolverStagePlaybackButtonClicked) .OnTimelineScrubStart(this, &SChaosVDSolverPlaybackControls::HandleTimelineScrubStart) .OnTimelineScrubEnd(this, &SChaosVDSolverPlaybackControls::HandleTimelineScrubEnd) ] +SHorizontalBox::Slot() .AutoWidth() [ CreateVisibilityWidget().ToSharedRef() ] +SHorizontalBox::Slot() .AutoWidth() [ CreateSyncLinkWidget().ToSharedRef() ] ] ] ]
131 Вызывает RegisterNewController(InPlaybackController)
```

<a id="sym-121484"></a>

## SChaosVDSolverPlaybackControls::Construct::__anon7f12ae560102

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 82 · function

```
FText SChaosVDSolverPlaybackControls::Construct::__anon7f12ae560102()
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — [this]
82 Возвращает SolverTrackInfoRef->bIsReSimulated ? LOCTEXT("PlaybackViewportWidgetPhysicsFramesResimLabel", "ReSim" ) : LOCTEXT("PlaybackViewportWidgetPhysicsFramesNormalLabel", "Normal" )
```

<a id="sym-121485"></a>

## SChaosVDSolverPlaybackControls::Construct::__anon7f12ae560202

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 98 · function

```
FText SChaosVDSolverPlaybackControls::Construct::__anon7f12ae560202()
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [this]
98 Возвращает FText::Format(LOCTEXT("PlaybackViewportWidgetStepsLabel","Solver Stage: {0}"), FText::FromStringView(GetCurrentSolverStageName()))
```

<a id="sym-121486"></a>

## SChaosVDSolverPlaybackControls::~SChaosVDSolverPlaybackControls

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 134 · function

```
SChaosVDSolverPlaybackControls::~SChaosVDSolverPlaybackControls()
```

AST · строки 134–143

```
136 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
138   Если (TSharedPtr<FChaosVDScene> Scene = PlaybackControllerPtr->GetControllerScene().Pin())
140     Вызывает Scene->OnSolverVisibilityUpdated().RemoveAll(this)
```

<a id="sym-121487"></a>

## SChaosVDSolverPlaybackControls::HandleTimelineScrubStart

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 145 · function

```
void SChaosVDSolverPlaybackControls::HandleTimelineScrubStart()
```

AST · строки 145–151

```
147 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
149   Вызывает PlaybackControllerPtr->SetScrubbingTimeline(true)
```

<a id="sym-121488"></a>

## SChaosVDSolverPlaybackControls::HandleTimelineScrubEnd

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 153 · function

```
void SChaosVDSolverPlaybackControls::HandleTimelineScrubEnd()
```

AST · строки 153–159

```
155 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
157   Вызывает PlaybackControllerPtr->SetScrubbingTimeline(false)
```

<a id="sym-121489"></a>

## SChaosVDSolverPlaybackControls::CanPlayback

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 161 · function

```
bool SChaosVDSolverPlaybackControls::CanPlayback() const
```

AST · строки 161–186

```
163 Объявляет — bool bCanControlPlayback = false;
165 Если (const TSharedPtr<FChaosVDPlaybackController> CurrentPlaybackControllerPtr = PlaybackController.Pin())
167   Объявляет — TSharedRef<FChaosVDTrackInfo> ActivePlaybackTrack = CurrentPlaybackControllerPtr->GetActiveTrackInfo();
168   Записывает в bCanControlPlayback значение CurrentPlaybackControllerPtr->IsPlayingLiveSession() ? !ActivePlaybackTrack->bIsPlaying : true
171   Если (bCanControlPlayback)
173     Объявляет — const bool bIsCompatibleSyncMode = CurrentPlaybackControllerPtr->IsCompatibleWithSyncMode(SolverTrackInfoRef, CurrentPlaybackControllerPtr->GetTimelineSyncMode());
175     Если (!bIsCompatibleSyncMode)
177       Возвращает false
180     Объявляет — bool bActiveTrackIsThisTrack = FChaosVDTrackInfo::AreSameTrack(ActivePlaybackTrack, SolverTrackInfoRef);
181     Записывает в bCanControlPlayback значение bActiveTrackIsThisTrack || (!bActiveTrackIsThisTrack && !ActivePlaybackTrack->bIsPlaying)
185 Возвращает bCanControlPlayback
```

<a id="sym-121490"></a>

## SChaosVDSolverPlaybackControls::HandleSolverVisibilityChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 188 · function

```
void SChaosVDSolverPlaybackControls::HandleSolverVisibilityChanged(int32 InSolverID,bool bNewVisibility)
```

AST · строки 188–196

```
190 Если (SolverTrackInfoRef->TrackID != InSolverID)
192   Завершает вызов без значения
195 Записывает в bIsVisible значение bNewVisibility
```

<a id="sym-121491"></a>

## SChaosVDSolverPlaybackControls::ToggleSolverVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 198 · function

```
FReply SChaosVDSolverPlaybackControls::ToggleSolverVisibility() const
```

AST · строки 198–206

```
200 Если (const TSharedPtr<FChaosVDPlaybackController> CurrentPlaybackControllerPtr = PlaybackController.Pin())
202   Вызывает CurrentPlaybackControllerPtr->UpdateTrackVisibility(EChaosVDTrackType::Solver, SolverTrackInfoRef->TrackID, !bIsVisible)
205 Возвращает FReply::Handled()
```

<a id="sym-121492"></a>

## SChaosVDSolverPlaybackControls::ToggleSolverSyncLink

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 208 · function

```
FReply SChaosVDSolverPlaybackControls::ToggleSolverSyncLink() const
```

AST · строки 208–216

```
210 Если (const TSharedPtr<FChaosVDPlaybackController> CurrentPlaybackControllerPtr = PlaybackController.Pin())
212   Вызывает CurrentPlaybackControllerPtr->ToggleTrackSyncEnabled(SolverTrackInfoRef)
215 Возвращает FReply::Handled()
```

<a id="sym-121493"></a>

## SChaosVDSolverPlaybackControls::CanChangeVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 218 · function

```
bool SChaosVDSolverPlaybackControls::CanChangeVisibility() const
```

AST · строки 218–221

```
220 Возвращает SolverTrackInfoRef->bSupportsVisibilityChange
```

<a id="sym-121494"></a>

## SChaosVDSolverPlaybackControls::GetBrushForCurrentVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 223 · function

```
const FSlateBrush * SChaosVDSolverPlaybackControls::GetBrushForCurrentVisibility() const
```

Выбирает возвращаемое выражение по условию bIsVisible. При истинном условии вычисляется SolverVisibleIconBrush, при ложном — SolverHiddenIconBrush.

AST · строки 223–226

```
225 Возвращает bIsVisible ? SolverVisibleIconBrush : SolverHiddenIconBrush
```

<a id="sym-121495"></a>

## SChaosVDSolverPlaybackControls::GetBrushForCurrentLinkState

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 228 · function

```
const FSlateBrush * SChaosVDSolverPlaybackControls::GetBrushForCurrentLinkState() const
```

Выбирает возвращаемое выражение по условию SolverTrackInfoRef->bTrackSyncEnabled. При истинном условии вычисляется SolverTrackSyncEnabledBrush, при ложном — SolverTrackSyncDisabledBrush.

AST · строки 228–231

```
230 Возвращает SolverTrackInfoRef->bTrackSyncEnabled ? SolverTrackSyncEnabledBrush : SolverTrackSyncDisabledBrush
```

<a id="sym-121496"></a>

## SChaosVDSolverPlaybackControls::GetCurrentSolverStageName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 233 · function

```
FStringView SChaosVDSolverPlaybackControls::GetCurrentSolverStageName() const
```

AST · строки 233–243

```
235 Объявляет — static TCHAR const* UnknownStepName = TEXT("Unknown");
237 Если (SolverTrackInfoRef->CurrentStageNames.IsValidIndex(SolverTrackInfoRef->CurrentStage))
239   Возвращает SolverTrackInfoRef->CurrentStageNames[SolverTrackInfoRef->CurrentStage]
242 Возвращает UnknownStepName
```

<a id="sym-121497"></a>

## SChaosVDSolverPlaybackControls::HandleFramePlaybackButtonClicked

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 245 · function

```
void SChaosVDSolverPlaybackControls::HandleFramePlaybackButtonClicked(EChaosVDPlaybackButtonsID ButtonID)
```

AST · строки 245–251

```
247 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
249   Вызывает PlaybackControllerPtr->HandleFramePlaybackControlInput(ButtonID, SolverTrackInfoRef, GetInstigatorID())
```

<a id="sym-121498"></a>

## SChaosVDSolverPlaybackControls::HandleSolverStagePlaybackButtonClicked

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 253 · function

```
void SChaosVDSolverPlaybackControls::HandleSolverStagePlaybackButtonClicked(EChaosVDPlaybackButtonsID ButtonID)
```

AST · строки 253–259

```
255 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
257   Вызывает PlaybackControllerPtr->HandleFrameStagePlaybackControlInput(ButtonID, SolverTrackInfoRef, GetInstigatorID())
```

<a id="sym-121499"></a>

## SChaosVDSolverPlaybackControls::GetFrameTypeBadgeBrush

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 261 · function

```
const FSlateBrush * SChaosVDSolverPlaybackControls::GetFrameTypeBadgeBrush() const
```

AST · строки 261–264

```
263 Возвращает SolverTrackInfoRef->bIsReSimulated ? &ResimBadgeButtonStyle.Pressed : FCoreStyle::Get().GetBrush("Border")
```

<a id="sym-121500"></a>

## SChaosVDSolverPlaybackControls::CreateVisibilityWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 266 · function

```
TSharedPtr<SWidget> SChaosVDSolverPlaybackControls::CreateVisibilityWidget()
```

AST · строки 266–278

```
268 Возвращает SNew(SButton) .OnClicked_Raw(this, &SChaosVDSolverPlaybackControls::ToggleSolverVisibility) .ToolTipText_Raw(this, &SChaosVDSolverPlaybackControls::GetVisibilityButtonToolTipText) .IsEnabled_Raw(this,&SChaosVDSolverPlaybackControls::CanChangeVisibility) [ SNew(SImage) .Image_Raw(this,&SChaosVDSolverPlaybackControls::GetBrushForCurrentVisibility) .DesiredSizeOverride(FVector2D(16.0f,16.0f)) .ColorAndOpacity(FSlateColor::UseForeground()) ]
```

<a id="sym-121501"></a>

## SChaosVDSolverPlaybackControls::CreateSyncLinkWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 280 · function

```
TSharedPtr<SWidget> SChaosVDSolverPlaybackControls::CreateSyncLinkWidget()
```

AST · строки 280–291

```
282 Возвращает SNew(SButton) .OnClicked_Raw(this, &SChaosVDSolverPlaybackControls::ToggleSolverSyncLink) .ToolTipText_Raw(this, &SChaosVDSolverPlaybackControls::GetSyncLinkTipText) [ SNew(SImage) .Image_Raw(this,&SChaosVDSolverPlaybackControls::GetBrushForCurrentLinkState) .DesiredSizeOverride(FVector2D(16.0f,16.0f)) .ColorAndOpacity(FSlateColor::UseForeground()) ]
```

<a id="sym-121502"></a>

## SChaosVDSolverPlaybackControls::GetVisibilityButtonToolTipText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 293 · function

```
FText SChaosVDSolverPlaybackControls::GetVisibilityButtonToolTipText() const
```

AST · строки 293–301

```
295 Если (SolverTrackInfoRef->bSupportsVisibilityChange)
297   Возвращает LOCTEXT("VisibilityControlDisabledButtonToolTipText", "This track does not support visibility changes")
300 Возвращает bIsVisible ? LOCTEXT("HideVisibilityButtonToolTipText", "Click to hide all the visualization data corresponding to this solver track") : LOCTEXT("ShowVisibilityButtonToolTipText", "Click to show all the visualization data corresponding to this solver track")
```

<a id="sym-121503"></a>

## SChaosVDSolverPlaybackControls::GetSyncLinkTipText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 303 · function

```
FText SChaosVDSolverPlaybackControls::GetSyncLinkTipText() const
```

AST · строки 303–306

```
305 Возвращает SolverTrackInfoRef->bTrackSyncEnabled ? LOCTEXT("DisableSyncLinkToolTipText", "Click to disable track syncing so this timeline can be player independently") : LOCTEXT("EnableSyncLinkToolTipText", "Click to eanble track syncing so this will be played in sync with other tracks")
```

<a id="sym-121504"></a>

## SChaosVDSolverPlaybackControls::IsPlaying

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 308 · function

```
bool SChaosVDSolverPlaybackControls::IsPlaying() const
```

AST · строки 308–311

```
310 Возвращает SolverTrackInfoRef->bIsPlaying
```

<a id="sym-121505"></a>

## SChaosVDSolverPlaybackControls::GetCurrentFrame

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 313 · function

```
int32 SChaosVDSolverPlaybackControls::GetCurrentFrame() const
```

AST · строки 313–316

```
315 Возвращает SolverTrackInfoRef->CurrentFrame
```

<a id="sym-121506"></a>

## SChaosVDSolverPlaybackControls::GetMinFrames

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 318 · function

```
int32 SChaosVDSolverPlaybackControls::GetMinFrames() const
```

AST · строки 318–321

```
320 Возвращает 0
```

<a id="sym-121507"></a>

## SChaosVDSolverPlaybackControls::GetMaxFrames

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 323 · function

```
int32 SChaosVDSolverPlaybackControls::GetMaxFrames() const
```

AST · строки 323–326

```
325 Возвращает SolverTrackInfoRef->MaxFrames - 1
```

<a id="sym-121508"></a>

## SChaosVDSolverPlaybackControls::GetCurrentSolverStage

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 328 · function

```
int32 SChaosVDSolverPlaybackControls::GetCurrentSolverStage() const
```

AST · строки 328–331

```
330 Возвращает SolverTrackInfoRef->CurrentStage
```

<a id="sym-121509"></a>

## SChaosVDSolverPlaybackControls::GetMinSolverStage

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 333 · function

```
int32 SChaosVDSolverPlaybackControls::GetMinSolverStage() const
```

AST · строки 333–336

```
335 Возвращает 0
```

<a id="sym-121510"></a>

## SChaosVDSolverPlaybackControls::GetMaxSolverStage

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 338 · function

```
int32 SChaosVDSolverPlaybackControls::GetMaxSolverStage() const
```

AST · строки 338–341

```
340 Возвращает SolverTrackInfoRef->CurrentStageNames.Num() -1
```

<a id="sym-121511"></a>

## SChaosVDSolverPlaybackControls::OnFrameSelectionUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 343 · function

```
void SChaosVDSolverPlaybackControls::OnFrameSelectionUpdated(int32 NewFrameIndex)
```

AST · строки 343–352

```
345 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
348   Объявляет — constexpr int32 LastStepNumber = INDEX_NONE;
349   Вызывает PlaybackControllerPtr->TrySetActiveTrack(SolverTrackInfoRef)
350   Вызывает PlaybackControllerPtr->GoToTrackFrameAndSync(GetInstigatorID(), EChaosVDTrackType::Solver, SolverTrackInfoRef->TrackID, NewFrameIndex, LastStepNumber)
```

<a id="sym-121512"></a>

## SChaosVDSolverPlaybackControls::OnSolverStageSelectionUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 354 · function

```
void SChaosVDSolverPlaybackControls::OnSolverStageSelectionUpdated(int32 NewStepIndex)
```

AST · строки 354–361

```
356 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
359   Вызывает PlaybackControllerPtr->GoToTrackFrame(GetInstigatorID(), EChaosVDTrackType::Solver, SolverTrackInfoRef->TrackID, SolverTrackInfoRef->CurrentFrame, NewStepIndex)
```

<a id="sym-121513"></a>

## SChaosVDSolverPlaybackControls::RegisterNewController

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.cpp, строка 363 · function

```
void SChaosVDSolverPlaybackControls::RegisterNewController(TWeakPtr<FChaosVDPlaybackController> NewController)
```

AST · строки 363–383

```
365 Если (const TSharedPtr<FChaosVDPlaybackController> OldPlaybackControllerPtr = PlaybackController.Pin())
367   Если (TSharedPtr<FChaosVDScene> Scene = OldPlaybackControllerPtr->GetControllerScene().Pin())
369     Вызывает Scene->OnSolverVisibilityUpdated().RemoveAll(this)
373 Вызывает FChaosVDPlaybackControllerObserver::RegisterNewController(NewController)
375 Если (const TSharedPtr<FChaosVDPlaybackController> NewPlaybackControllerPtr = PlaybackController.Pin())
377   Если (TSharedPtr<FChaosVDScene> Scene = NewPlaybackControllerPtr->GetControllerScene().Pin())
379     Записывает в bIsVisible значение NewPlaybackControllerPtr->IsTrackVisible(SolverTrackInfoRef->TrackType, SolverTrackInfoRef->TrackID)
380     Вызывает Scene->OnSolverVisibilityUpdated().AddRaw(this, &SChaosVDSolverPlaybackControls::HandleSolverVisibilityChanged)
```

<a id="sym-121514"></a>

## SChaosVDSolverPlaybackControls::SChaosVDSolverPlaybackControls

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 38 · function

```
SChaosVDSolverPlaybackControls::SChaosVDSolverPlaybackControls()
```

AST · строки 38–41

```
39 Инициализирует — : SolverTrackInfoRef(MakeShared<const FChaosVDTrackInfo>())
40 Пустое тело функции.
```

<a id="sym-121515"></a>

## SChaosVDSolverPlaybackControls::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 44 · function

```
SChaosVDSolverPlaybackControls::SLATE_BEGIN_ARGS(SChaosVDSolverPlaybackControls)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-121516"></a>

## SChaosVDSolverPlaybackControls::SLATE_END_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 45 · prototype

```
SChaosVDSolverPlaybackControls::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-121517"></a>

## SChaosVDSolverPlaybackControls::HandleTimelineScrubStart

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 50 · prototype

```
void SChaosVDSolverPlaybackControls::HandleTimelineScrubStart()
```

[Разбор связанной реализации](symbols-0122.md#sym-121487)

<a id="sym-121518"></a>

## SChaosVDSolverPlaybackControls::HandleTimelineScrubEnd

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 51 · prototype

```
void SChaosVDSolverPlaybackControls::HandleTimelineScrubEnd()
```

[Разбор связанной реализации](symbols-0122.md#sym-121488)

<a id="sym-121519"></a>

## SChaosVDSolverPlaybackControls::OnFrameSelectionUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 55 · prototype

```
void SChaosVDSolverPlaybackControls::OnFrameSelectionUpdated(int32 NewFrameIndex)
```

[Разбор связанной реализации](symbols-0122.md#sym-121511)

<a id="sym-121520"></a>

## SChaosVDSolverPlaybackControls::OnSolverStageSelectionUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 56 · prototype

```
void SChaosVDSolverPlaybackControls::OnSolverStageSelectionUpdated(int32 NewStepIndex)
```

[Разбор связанной реализации](symbols-0122.md#sym-121512)

<a id="sym-121521"></a>

## SChaosVDSolverPlaybackControls::RegisterNewController

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 58 · prototype

```
void SChaosVDSolverPlaybackControls::RegisterNewController(TWeakPtr<FChaosVDPlaybackController> NewController)
```

[Разбор связанной реализации](symbols-0122.md#sym-121513)

<a id="sym-121522"></a>

## SChaosVDSolverPlaybackControls::GetCurrentSolverStageName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 60 · prototype

```
FStringView SChaosVDSolverPlaybackControls::GetCurrentSolverStageName() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121496)

<a id="sym-121523"></a>

## SChaosVDSolverPlaybackControls::HandleFramePlaybackButtonClicked

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 62 · prototype

```
void SChaosVDSolverPlaybackControls::HandleFramePlaybackButtonClicked(EChaosVDPlaybackButtonsID ButtonID)
```

[Разбор связанной реализации](symbols-0122.md#sym-121497)

<a id="sym-121524"></a>

## SChaosVDSolverPlaybackControls::HandleSolverStagePlaybackButtonClicked

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 63 · prototype

```
void SChaosVDSolverPlaybackControls::HandleSolverStagePlaybackButtonClicked(EChaosVDPlaybackButtonsID ButtonID)
```

[Разбор связанной реализации](symbols-0122.md#sym-121498)

<a id="sym-121525"></a>

## SChaosVDSolverPlaybackControls::HandleSolverVisibilityChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 65 · prototype

```
void SChaosVDSolverPlaybackControls::HandleSolverVisibilityChanged(int32 InSolverID,bool bNewVisibility)
```

[Разбор связанной реализации](symbols-0122.md#sym-121490)

<a id="sym-121526"></a>

## SChaosVDSolverPlaybackControls::ToggleSolverVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 67 · prototype

```
FReply SChaosVDSolverPlaybackControls::ToggleSolverVisibility() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121491)

<a id="sym-121527"></a>

## SChaosVDSolverPlaybackControls::ToggleSolverSyncLink

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 68 · prototype

```
FReply SChaosVDSolverPlaybackControls::ToggleSolverSyncLink() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121492)

<a id="sym-121528"></a>

## SChaosVDSolverPlaybackControls::CanChangeVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 70 · prototype

```
bool SChaosVDSolverPlaybackControls::CanChangeVisibility() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121493)

<a id="sym-121529"></a>

## SChaosVDSolverPlaybackControls::GetBrushForCurrentVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 71 · prototype

```
const FSlateBrush * SChaosVDSolverPlaybackControls::GetBrushForCurrentVisibility() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121494)

<a id="sym-121530"></a>

## SChaosVDSolverPlaybackControls::GetBrushForCurrentLinkState

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 72 · prototype

```
const FSlateBrush * SChaosVDSolverPlaybackControls::GetBrushForCurrentLinkState() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121495)

<a id="sym-121531"></a>

## SChaosVDSolverPlaybackControls::GetFrameTypeBadgeBrush

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 74 · prototype

```
const FSlateBrush * SChaosVDSolverPlaybackControls::GetFrameTypeBadgeBrush() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121499)

<a id="sym-121532"></a>

## SChaosVDSolverPlaybackControls::CreateVisibilityWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 76 · prototype

```
TSharedPtr<SWidget> SChaosVDSolverPlaybackControls::CreateVisibilityWidget()
```

[Разбор связанной реализации](symbols-0122.md#sym-121500)

<a id="sym-121533"></a>

## SChaosVDSolverPlaybackControls::CreateSyncLinkWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 77 · prototype

```
TSharedPtr<SWidget> SChaosVDSolverPlaybackControls::CreateSyncLinkWidget()
```

[Разбор связанной реализации](symbols-0122.md#sym-121501)

<a id="sym-121534"></a>

## SChaosVDSolverPlaybackControls::GetVisibilityButtonToolTipText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 79 · prototype

```
FText SChaosVDSolverPlaybackControls::GetVisibilityButtonToolTipText() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121502)

<a id="sym-121535"></a>

## SChaosVDSolverPlaybackControls::GetSyncLinkTipText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 80 · prototype

```
FText SChaosVDSolverPlaybackControls::GetSyncLinkTipText() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121503)

<a id="sym-121536"></a>

## SChaosVDSolverPlaybackControls::CanPlayback

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 82 · prototype

```
bool SChaosVDSolverPlaybackControls::CanPlayback() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121489)

<a id="sym-121537"></a>

## SChaosVDSolverPlaybackControls::IsPlaying

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 84 · prototype

```
bool SChaosVDSolverPlaybackControls::IsPlaying() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121504)

<a id="sym-121538"></a>

## SChaosVDSolverPlaybackControls::GetCurrentFrame

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 86 · prototype

```
int32 SChaosVDSolverPlaybackControls::GetCurrentFrame() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121505)

<a id="sym-121539"></a>

## SChaosVDSolverPlaybackControls::GetMinFrames

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 87 · prototype

```
int32 SChaosVDSolverPlaybackControls::GetMinFrames() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121506)

<a id="sym-121540"></a>

## SChaosVDSolverPlaybackControls::GetMaxFrames

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 88 · prototype

```
int32 SChaosVDSolverPlaybackControls::GetMaxFrames() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121507)

<a id="sym-121541"></a>

## SChaosVDSolverPlaybackControls::GetCurrentSolverStage

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 90 · prototype

```
int32 SChaosVDSolverPlaybackControls::GetCurrentSolverStage() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121508)

<a id="sym-121542"></a>

## SChaosVDSolverPlaybackControls::GetMinSolverStage

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 91 · prototype

```
int32 SChaosVDSolverPlaybackControls::GetMinSolverStage() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121509)

<a id="sym-121543"></a>

## SChaosVDSolverPlaybackControls::GetMaxSolverStage

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverPlaybackControls.h, строка 92 · prototype

```
int32 SChaosVDSolverPlaybackControls::GetMaxSolverStage() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121510)

<a id="sym-121544"></a>

## SChaosVDSolverTracks::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 26 · function

```
void SChaosVDSolverTracks::Construct(const FArguments & InArgs,TWeakPtr<FChaosVDPlaybackController> InPlaybackController,TWeakPtr<SChaosVDMainTab> MainTab)
```

AST с фрагментами · строки 26–80

```
28 Записывает в MenuName значение FName(TEXT("ChaosVD.SolverTracks.MenuToolbar"))
30 Записывает в MainTabWeakPtr значение MainTab
32 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0, 0.0f, 0, 0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) [ GenerateToolbarWidget() ] ] +SVerticalBox::Slot() .Padding(0, 0.0f, 0, 2.0f) [ SAssignNew(SolverTracksListWidget, SListView<TSharedPtr<const FChaosVDTrackInfo>>) .ListItemsSource(&CachedTrackInfoArray) .SelectionMode( ESelectionMode::None ) .ListViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("SimpleListView")) .OnGenerateRow(this, &SChaosVDSolverTracks::MakeSolverTrackControlsFromTrackInfo) ] ]
58 Вызывает ensure(InPlaybackController.IsValid())
60 Вызывает RegisterNewController(InPlaybackController)
62 Если (const TSharedPtr<FChaosVDPlaybackController> CurrentPlaybackControllerPtr = InPlaybackController.Pin())
64   Если (const TSharedPtr<const FChaosVDTrackInfo> GameTrackInfo = CurrentPlaybackControllerPtr->GetTrackInfo(EChaosVDTrackType::Game, FChaosVDPlaybackController::GameTrackID))
66     Вызывает HandleControllerTrackFrameUpdated(InPlaybackController, GameTrackInfo.ToSharedRef(), InvalidGuid)
69 Иначе
71   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Solver tracks constructed with an invalid player controller. The solver tracks widget will not be functional", ANSI_TO_TCHAR(__FUNCTION__))
74 Если (UChaosVDSolverTrackSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDSolverTrackSettings>())
76   Вызывает Settings->OnSettingsChanged().AddSP(this, &SChaosVDSolverTracks::HandleSettingsChanged)
78   Вызывает HandleSettingsChanged(Settings)
```

<a id="sym-121545"></a>

## SChaosVDSolverTracks::~SChaosVDSolverTracks

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 82 · function

```
SChaosVDSolverTracks::~SChaosVDSolverTracks()
```

AST · строки 82–88

```
84 Если (UChaosVDSolverTrackSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDSolverTrackSettings>())
86   Вызывает Settings->OnSettingsChanged().RemoveAll(this)
```

<a id="sym-121546"></a>

## SChaosVDSolverTracks::HandlePlaybackControllerDataUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 90 · function

```
void SChaosVDSolverTracks::HandlePlaybackControllerDataUpdated(TWeakPtr<FChaosVDPlaybackController> InPlaybackController)
```

AST · строки 90–106

```
92 Если (PlaybackController != InPlaybackController)
94   Вызывает RegisterNewController(InPlaybackController)
97 Если (const TSharedPtr<FChaosVDPlaybackController> CurrentPlaybackControllerPtr = InPlaybackController.Pin())
101   Если (const TSharedPtr<const FChaosVDTrackInfo> GameTrackInfo = CurrentPlaybackControllerPtr->GetTrackInfo(EChaosVDTrackType::Game, FChaosVDPlaybackController::GameTrackID))
103     Вызывает UpdatedCachedTrackInfoData(InPlaybackController, GameTrackInfo.ToSharedRef())
```

<a id="sym-121547"></a>

## SChaosVDSolverTracks::UpdatedCachedTrackInfoData

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 108 · function

```
void SChaosVDSolverTracks::UpdatedCachedTrackInfoData(TWeakPtr<FChaosVDPlaybackController> InPlaybackController,const TSharedRef<const FChaosVDTrackInfo> & UpdatedTrackInfo)
```

AST · строки 108–134

```
110 Если (const TSharedPtr<FChaosVDPlaybackController> CurrentPlaybackControllerPtr = InPlaybackController.Pin())
112   Объявляет — TArray<TSharedPtr<const FChaosVDTrackInfo>> TrackInfoArray;
114   Если (CurrentPlaybackControllerPtr->GetTimelineSyncMode() == EChaosVDSyncTimelinesMode::Manual)
116     Вызывает CurrentPlaybackControllerPtr->GetAvailableTracks(EChaosVDTrackType::Solver,TrackInfoArray)
118   Иначе
120     Вызывает CurrentPlaybackControllerPtr->GetAvailableTrackInfosAtTrackFrame(EChaosVDTrackType::Solver, UpdatedTrackInfo, TrackInfoArray)
123   Если (TrackInfoArray != CachedTrackInfoArray)
125     Записывает в CachedTrackInfoArray значение MoveTemp(TrackInfoArray)
126     Вызывает SolverTracksListWidget->RebuildList()
129 Иначе
131   Вызывает CachedTrackInfoArray.Empty()
132   Вызывает SolverTracksListWidget->RebuildList()
```

<a id="sym-121548"></a>

## SChaosVDSolverTracks::HandleControllerTrackFrameUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 136 · function

```
void SChaosVDSolverTracks::HandleControllerTrackFrameUpdated(TWeakPtr<FChaosVDPlaybackController> InPlaybackController,TWeakPtr<const FChaosVDTrackInfo> UpdatedTrackInfo,FGuid InstigatorGuid)
```

AST · строки 136–158

```
138 Если (InstigatorGuid == GetInstigatorID())
141   Завершает вызов без значения
144 Объявляет — TSharedPtr<const FChaosVDTrackInfo> UpdatedTrackInfoPtr = UpdatedTrackInfo.Pin();
146 Если (!UpdatedTrackInfoPtr)
148   Завершает вызов без значения
152 Если (UpdatedTrackInfoPtr->TrackType == EChaosVDTrackType::Solver)
154   Завершает вызов без значения
157 Вызывает UpdatedCachedTrackInfoData(InPlaybackController, UpdatedTrackInfoPtr.ToSharedRef())
```

<a id="sym-121549"></a>

## SChaosVDSolverTracks::MakeSolverTrackControlsFromTrackInfo

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 160 · function

```
TSharedRef<ITableRow> SChaosVDSolverTracks::MakeSolverTrackControlsFromTrackInfo(TSharedPtr<const FChaosVDTrackInfo> TrackInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 160–277

```
162 Объявляет — TSharedPtr<SWidget> RowWidget;
163 Если (TrackInfo)
165   Записывает в RowWidget значение SNew(SVerticalBox) .Visibility_Lambda([WeakTrackInfo = TrackInfo.ToWeakPtr()]() { TSharedPtr<const FChaosVDTrackInfo> TrackInfoPtr = StaticCastSharedPtr<const FChaosVDTrackInfo>(WeakTrackInfo.Pin()); return TrackInfoPtr && TrackInfoPtr->bCanShowTrackControls ? EVisibility::Visible : EVisibility::Collapsed; }) +SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 4.0f, 10.0f, 0.0f) [ SNew(SExpandableArea) .InitiallyCollapsed(false) .BorderBackgroundColor(FLinearColor::White) .Padding(FMargin(8.f)) .HeaderContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(2.0f, 0.0f, 8.0f, 0.0f) [ SNew(SCheckBox) .IsEnabled(false) .Style(FAppStyle::Get(), "Menu.RadioButton") .IsChecked_Lambda([WeakThis = AsWeak(), WeakTrackInfo = TrackInfo.ToWeakPtr()]() { if (TSharedPtr<SChaosVDSolverTracks> SolverTracksWidget = StaticCastSharedPtr<SChaosVDSolverTracks>(WeakThis.Pin())) { return SolverTracksWidget->IsActiveTrack(WeakTrackInfo) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Undetermined; }) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(FText::FromName(TrackInfo->TrackName)) .Font(FCoreStyle::Get().GetFontStyle("ExpandableArea.TitleFont")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 4.0f, 8.0f, 4.0f) [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(1.f) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.f, 0.f, 0.f, 0.f) [ SNew(SChaosVDWarningMessageBox) .Visibility_Lambda([TrackInfoAsWeak = TrackInfo.ToWeakPtr(), WeakPlaybackController = PlaybackController]() { TSharedPtr<const FChaosVDTrackInfo> TrackInfoPtr = TrackInfoAsWeak.Pin(); TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = WeakPlaybackController.Pin(); if (TrackInfoPtr && PlaybackControllerPtr) { bool bIsCompatibleMode = PlaybackControllerPtr->GetTimelineSyncMode() == EChaosVDSyncTimelinesMode::NetworkTick ? TrackInfoPtr->bHasNetworkSyncData : true; return bIsCompatibleMode ? EVisibility::Collapsed : EVisibility::Visible; } return EVisibility::Collapsed; }) .WarningText(LOCTEXT("IncomatibleSyncModeWarning", " Incompatible sync mode selected | Attempting to fallback to TimeStamp sync mode for this track | Controls disabled")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.f, 0.f, 2.f, 0.f) [ SNew(STextBlock) .Visibility(this, &SChaosVDSolverTracks::GetSelectorKeyVisibility, TrackInfo->TrackSlot) .Text(FText::FormatOrdered(LOCTEXT("TrackSelectorModifier", "CTRL + {0}"), TrackInfo->TrackSlot)) .Font(FCoreStyle::Get().GetFontStyle("ExpandableArea.TitleFont")) ] ] .BodyContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.f, 4.f, 2.f, 12.f) [ SNew(SChaosVDSolverPlaybackControls, TrackInfo.ToSharedRef(), PlaybackController) ] ] ]
262 Иначе
264   Записывает в RowWidget значение SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(STextBlock) .Text(NSLOCTEXT("ChaosVisualDebugger", "SolverPlaybackControlsErrorMessage", "Failed to read data for solver.")) ]
272 Возвращает SNew(STableRow< TSharedPtr<FString> >, OwnerTable) [ RowWidget.ToSharedRef() ]
```

<a id="sym-121550"></a>

## SChaosVDSolverTracks::MakeSolverTrackControlsFromTrackInfo::__anon122403230102

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 167 · function

```
SChaosVDSolverTracks::MakeSolverTrackControlsFromTrackInfo::__anon122403230102()
```

Лямбда AST · строки 167–170

```
166 Захват лямбды — [WeakTrackInfo = TrackInfo.ToWeakPtr()]
168 Объявляет — TSharedPtr<const FChaosVDTrackInfo> TrackInfoPtr = StaticCastSharedPtr<const FChaosVDTrackInfo>(WeakTrackInfo.Pin());
169 Возвращает TrackInfoPtr && TrackInfoPtr->bCanShowTrackControls ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-121551"></a>

## SChaosVDSolverTracks::MakeSolverTrackControlsFromTrackInfo::__anon122403230202

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 192 · function

```
SChaosVDSolverTracks::MakeSolverTrackControlsFromTrackInfo::__anon122403230202()
```

Лямбда AST · строки 192–199

```
191 Захват лямбды — [WeakThis = AsWeak(), WeakTrackInfo = TrackInfo.ToWeakPtr()]
193 Если (TSharedPtr<SChaosVDSolverTracks> SolverTracksWidget = StaticCastSharedPtr<SChaosVDSolverTracks>(WeakThis.Pin()))
195   Возвращает SolverTracksWidget->IsActiveTrack(WeakTrackInfo) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
198 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-121552"></a>

## SChaosVDSolverTracks::MakeSolverTrackControlsFromTrackInfo::__anon122403230302

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 227 · function

```
SChaosVDSolverTracks::MakeSolverTrackControlsFromTrackInfo::__anon122403230302()
```

Лямбда AST · строки 227–236

```
226 Захват лямбды — [TrackInfoAsWeak = TrackInfo.ToWeakPtr(), WeakPlaybackController = PlaybackController]
228 Объявляет — TSharedPtr<const FChaosVDTrackInfo> TrackInfoPtr = TrackInfoAsWeak.Pin();
229 Объявляет — TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = WeakPlaybackController.Pin();
230 Если (TrackInfoPtr && PlaybackControllerPtr)
232   Объявляет — bool bIsCompatibleMode = PlaybackControllerPtr->GetTimelineSyncMode() == EChaosVDSyncTimelinesMode::NetworkTick ? TrackInfoPtr->bHasNetworkSyncData : true;
233   Возвращает bIsCompatibleMode ? EVisibility::Collapsed : EVisibility::Visible
235 Возвращает EVisibility::Collapsed
```

<a id="sym-121553"></a>

## SChaosVDSolverTracks::GetSelectorKeyVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 279 · function

```
EVisibility SChaosVDSolverTracks::GetSelectorKeyVisibility(int32 TrackSlot) const
```

AST · строки 279–295

```
283 Объявляет — constexpr int32 MaxSlotAddressableByKeyboard = 9;
284 Если (TrackSlot > MaxSlotAddressableByKeyboard)
286   Возвращает EVisibility::Collapsed
289 Если (TSharedPtr<SChaosVDMainTab> MainTabPtr = MainTabWeakPtr.Pin())
291   Возвращает MainTabPtr->ShouldShowTracksKeyShortcuts() ? EVisibility::Visible : EVisibility::Collapsed
294 Возвращает EVisibility::Collapsed
```

<a id="sym-121554"></a>

## SChaosVDSolverTracks::IsActiveTrack

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 297 · function

```
bool SChaosVDSolverTracks::IsActiveTrack(const TWeakPtr<const FChaosVDTrackInfo> & TrackInfo) const
```

AST · строки 297–307

```
299 Объявляет — TSharedPtr<const FChaosVDTrackInfo> TrackInfoPtr = TrackInfo.Pin();
300 Объявляет — TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin();
301 Если (!TrackInfoPtr || !PlaybackControllerPtr)
303   Возвращает false
306 Возвращает FChaosVDTrackInfo::AreSameTrack(TrackInfoPtr.ToSharedRef(), PlaybackControllerPtr->GetActiveTrackInfo())
```

<a id="sym-121555"></a>

## SChaosVDSolverTracks::GenerateToolbarWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 309 · function

```
TSharedRef<SWidget> SChaosVDSolverTracks::GenerateToolbarWidget()
```

AST · строки 309–321

```
311 Вызывает RegisterMenus()
313 Объявляет — FToolMenuContext MenuContext;
315 Объявляет — UChaosVDSolverTracksToolbarMenuContext* CommonContextObject = NewObject<UChaosVDSolverTracksToolbarMenuContext>();
316 Записывает в CommonContextObject->SolverTracksWidget значение SharedThis(this)
318 Вызывает MenuContext.AddObject(CommonContextObject)
320 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, MenuContext)
```

<a id="sym-121556"></a>

## SChaosVDSolverTracks::GenerateSyncModeMenuWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 323 · function

```
TSharedRef<SWidget> SChaosVDSolverTracks::GenerateSyncModeMenuWidget()
```

AST · строки 323–347

```
325 Объявляет — TAttribute<int32> GetCurrentMode;
326 Вызывает GetCurrentMode.BindLambda([]() { if (UChaosVDSolverTrackSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDSolverTrackSettings>()) { return static_cast<int32>(Settings->SyncMode); } return 0; })
335 Объявляет — SEnumComboBox::FOnEnumSelectionChanged ValueChangedDelegate;
336 Вызывает ValueChangedDelegate.BindLambda([](int32 NewValue, ESelectInfo::Type) { if (UChaosVDSolverTrackSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDSolverTrackSettings>()) { Settings->SyncMode = static_cast<EChaosVDSyncTimelinesMode>(NewValue); Settings->OnSettingsChanged().Broadcast(Settings); Settings->SaveConfig(); } })
346 Возвращает Chaos::VisualDebugger::Utils::MakeEnumMenuEntryWidget<EChaosVDSyncTimelinesMode>(LOCTEXT("SyncTimelineModeMenuLabel", "Timeline Sync Mode"), MoveTemp(ValueChangedDelegate), MoveTemp(GetCurrentMode))
```

<a id="sym-121557"></a>

## SChaosVDSolverTracks::GenerateSyncModeMenuWidget::__anon122403230402

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 327 · function

```
SChaosVDSolverTracks::GenerateSyncModeMenuWidget::__anon122403230402()
```

Лямбда AST · строки 327–333

```
326 Захват лямбды — []
328 Если (UChaosVDSolverTrackSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDSolverTrackSettings>())
330   Возвращает static_cast<int32>(Settings->SyncMode)
332 Возвращает 0
```

<a id="sym-121558"></a>

## SChaosVDSolverTracks::GenerateSyncModeMenuWidget::__anon122403230502

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 337 · function

```
SChaosVDSolverTracks::GenerateSyncModeMenuWidget::__anon122403230502(int32 NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 337–344

```
336 Захват лямбды — []
338 Если (UChaosVDSolverTrackSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDSolverTrackSettings>())
340   Записывает в Settings->SyncMode значение static_cast<EChaosVDSyncTimelinesMode>(NewValue)
341   Вызывает Settings->OnSettingsChanged().Broadcast(Settings)
342   Вызывает Settings->SaveConfig()
```

<a id="sym-121559"></a>

## SChaosVDSolverTracks::HandleSettingsChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 349 · function

```
void SChaosVDSolverTracks::HandleSettingsChanged(UObject * SettingsObject)
```

AST · строки 349–358

```
351 Если (UChaosVDSolverTrackSettings* Settings = Cast<UChaosVDSolverTrackSettings>(SettingsObject))
353   Если (TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
355     Вызывает PlaybackControllerPtr->SetTimelineSyncMode(Settings->SyncMode)
```

<a id="sym-121560"></a>

## SChaosVDSolverTracks::RegisterMenus

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 360 · function

```
void SChaosVDSolverTracks::RegisterMenus()
```

AST · строки 360–386

```
362 Объявляет — const UToolMenus* ToolMenus = UToolMenus::Get();
363 Если (ToolMenus->IsMenuRegistered(MenuName))
365   Завершает вызов без значения
368 Объявляет — UToolMenu* ToolBar = UToolMenus::Get()->RegisterMenu(MenuName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
370 Объявляет — FToolMenuSection& Section = ToolBar->AddSection("MainToolbar");
371 Вызывает Section.AddDynamicEntry("MainToolbarEntry", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UChaosVDSolverTracksToolbarMenuContext* Context = InSection.FindContext<UChaosVDSolverTracksToolbarMenuContext>(); TSharedRef<SChaosVDSolverTracks> SolverTracksWidget = Context->SolverTracksWidget.Pin().ToSharedRef(); InSection.AddEntry( FToolMenuEntry::InitWidget( "SyncModeButton", SolverTracksWidget->GenerateSyncModeMenuWidget(), FText::GetEmpty(), false, false )); }))
```

<a id="sym-121561"></a>

## SChaosVDSolverTracks::RegisterMenus::__anon122403230602

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.cpp, строка 372 · function

```
SChaosVDSolverTracks::RegisterMenus::__anon122403230602(FToolMenuSection& InSection)
```

Лямбда AST · строки 372–385

```
371 Захват лямбды — []
373 Объявляет — const UChaosVDSolverTracksToolbarMenuContext* Context = InSection.FindContext<UChaosVDSolverTracksToolbarMenuContext>();
374 Объявляет — TSharedRef<SChaosVDSolverTracks> SolverTracksWidget = Context->SolverTracksWidget.Pin().ToSharedRef();
376 Вызывает InSection.AddEntry( FToolMenuEntry::InitWidget( "SyncModeButton", SolverTracksWidget->GenerateSyncModeMenuWidget(), FText::GetEmpty(), false, false ))
```

<a id="sym-121562"></a>

## SChaosVDSolverTracks::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.h, строка 35 · function

```
SChaosVDSolverTracks::SLATE_BEGIN_ARGS(SChaosVDSolverTracks)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-121563"></a>

## SChaosVDSolverTracks::SLATE_END_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.h, строка 36 · prototype

```
SChaosVDSolverTracks::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-121564"></a>

## SChaosVDSolverTracks::~SChaosVDSolverTracks

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.h, строка 40 · prototype

```
SChaosVDSolverTracks::~SChaosVDSolverTracks()
```

[Разбор связанной реализации](symbols-0122.md#sym-121545)

<a id="sym-121565"></a>

## SChaosVDSolverTracks::UpdatedCachedTrackInfoData

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.h, строка 44 · prototype

```
void SChaosVDSolverTracks::UpdatedCachedTrackInfoData(TWeakPtr<FChaosVDPlaybackController> InPlaybackController,const TSharedRef<const FChaosVDTrackInfo> & UpdatedTrackInfo)
```

[Разбор связанной реализации](symbols-0122.md#sym-121547)

<a id="sym-121566"></a>

## SChaosVDSolverTracks::HandlePlaybackControllerDataUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.h, строка 45 · prototype

```
void SChaosVDSolverTracks::HandlePlaybackControllerDataUpdated(TWeakPtr<FChaosVDPlaybackController> InPlaybackController)
```

[Разбор связанной реализации](symbols-0122.md#sym-121546)

<a id="sym-121567"></a>

## SChaosVDSolverTracks::HandleControllerTrackFrameUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.h, строка 46 · prototype

```
void SChaosVDSolverTracks::HandleControllerTrackFrameUpdated(TWeakPtr<FChaosVDPlaybackController> InPlaybackController,TWeakPtr<const FChaosVDTrackInfo> UpdatedTrackInfo,FGuid InstigatorGuid)
```

[Разбор связанной реализации](symbols-0122.md#sym-121548)

<a id="sym-121568"></a>

## SChaosVDSolverTracks::MakeSolverTrackControlsFromTrackInfo

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.h, строка 48 · prototype

```
TSharedRef<ITableRow> SChaosVDSolverTracks::MakeSolverTrackControlsFromTrackInfo(TSharedPtr<const FChaosVDTrackInfo> TrackInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0122.md#sym-121549)

<a id="sym-121569"></a>

## SChaosVDSolverTracks::GetSelectorKeyVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.h, строка 54 · prototype

```
EVisibility SChaosVDSolverTracks::GetSelectorKeyVisibility(int32 TrackSlot) const
```

[Разбор связанной реализации](symbols-0122.md#sym-121553)

<a id="sym-121570"></a>

## SChaosVDSolverTracks::IsActiveTrack

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.h, строка 56 · prototype

```
bool SChaosVDSolverTracks::IsActiveTrack(const TWeakPtr<const FChaosVDTrackInfo> & TrackInfo) const
```

[Разбор связанной реализации](symbols-0122.md#sym-121554)

<a id="sym-121571"></a>

## SChaosVDSolverTracks::GenerateToolbarWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.h, строка 58 · prototype

```
TSharedRef<SWidget> SChaosVDSolverTracks::GenerateToolbarWidget()
```

[Разбор связанной реализации](symbols-0122.md#sym-121555)

<a id="sym-121572"></a>

## SChaosVDSolverTracks::GenerateSyncModeMenuWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.h, строка 59 · prototype

```
TSharedRef<SWidget> SChaosVDSolverTracks::GenerateSyncModeMenuWidget()
```

[Разбор связанной реализации](symbols-0122.md#sym-121556)

<a id="sym-121573"></a>

## SChaosVDSolverTracks::HandleSettingsChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.h, строка 61 · prototype

```
void SChaosVDSolverTracks::HandleSettingsChanged(UObject * SettingsObject)
```

[Разбор связанной реализации](symbols-0122.md#sym-121559)

<a id="sym-121574"></a>

## SChaosVDSolverTracks::RegisterMenus

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDSolverTracks.h, строка 63 · prototype

```
void SChaosVDSolverTracks::RegisterMenus()
```

[Разбор связанной реализации](symbols-0122.md#sym-121560)

<a id="sym-121575"></a>

## SChaosVDTimelineWidget::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 17 · function

```
void SChaosVDTimelineWidget::Construct(const FArguments & InArgs)
```

AST · строки 17–150

```
19 Записывает в MaxFrames значение InArgs._MaxFrames
20 Записывает в MinFrames значение InArgs._MinFrames
21 Записывает в CurrentFrame значение InArgs._CurrentFrame
22 Записывает в FrameChangedDelegate значение InArgs._OnFrameChanged
23 Записывает в ButtonClickedDelegate значение InArgs._OnButtonClicked
24 Записывает в ElementVisibilityFlags значение InArgs._ButtonVisibilityFlags
25 Записывает в ElementEnabledFlags значение InArgs._ButtonEnabledFlags
26 Записывает в TimelineScrubStartDelegate значение InArgs._OnTimelineScrubStart
27 Записывает в TimelineScrubEndDelegate значение InArgs._OnTimelineScrubEnd
28 Записывает в bIsPlaying значение InArgs._IsPlaying
30 Если (!ElementVisibilityFlags.IsSet())
32   Записывает в ElementVisibilityFlags значение EChaosVDTimelineElementIDFlags::AllPlayback
35 Если (!ElementEnabledFlags.IsSet())
37   Записывает в ElementEnabledFlags значение EChaosVDTimelineElementIDFlags::AllPlayback
40 Вызывает SetCanTick(true)
42 Вызывает PendingValueChange.Reset()
44 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f,0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Visibility_Raw(this, &SChaosVDTimelineWidget::GetElementVisibility, EChaosVDTimelineElementIDFlags::Play) .IsEnabled_Raw(this, &SChaosVDTimelineWidget::GetElementEnabled, EChaosVDTimelineElementIDFlags::Play) .OnClicked( FOnClicked::CreateRaw(this, &SChaosVDTimelineWidget::TogglePlay)) .ContentPadding( 2.0f ) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable( false ) [ SNew( SImage ) .Image_Raw(this, &SChaosVDTimelineWidget::GetPlayOrPauseIcon) .DesiredSizeOverride(FVector2D(16.0f,16.0f)) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Visibility_Raw(this, &SChaosVDTimelineWidget::GetElementVisibility, EChaosVDTimelineElementIDFlags::Stop) .IsEnabled_Raw(this, &SChaosVDTimelineWidget::GetElementEnabled, EChaosVDTimelineElementIDFlags::Stop) .OnClicked( FOnClicked::CreateRaw(this, &SChaosVDTimelineWidget::Stop)) .ContentPadding( 2.0f ) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable( false ) [ SNew( SImage ) .Image(FChaosVDStyle::Get().GetBrush("StopIcon")) .DesiredSizeOverride(FVector2D(16.0f,16.0f)) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Visibility_Raw(this, &SChaosVDTimelineWidget::GetElementVisibility, EChaosVDTimelineElementIDFlags::Prev) .IsEnabled_Raw(this, &SChaosVDTimelineWidget::GetElementEnabled, EChaosVDTimelineElementIDFlags::Prev) .OnClicked( FOnClicked::CreateRaw(this, &SChaosVDTimelineWidget::Prev)) .ContentPadding( 2.0f ) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable( false ) [ SNew( SImage ) .DesiredSizeOverride(FVector2D(16.0f,16.0f)) .Image(FChaosVDStyle::Get().GetBrush("PrevIcon")) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Visibility_Raw(this, &SChaosVDTimelineWidget::GetElementVisibility, EChaosVDTimelineElementIDFlags::Next) .IsEnabled_Raw(this, &SChaosVDTimelineWidget::GetElementEnabled, EChaosVDTimelineElementIDFlags::Next) .OnClicked( FOnClicked::CreateRaw(this, &SChaosVDTimelineWidget::Next)) .ContentPadding( 2.0f ) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable( false ) [ SNew( SImage ) .DesiredSizeOverride(FVector2D(16.0f,16.0f)) .Image(FChaosVDStyle::Get().GetBrush("NextIcon")) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f,0.0f) .FillWidth(1.0f) [ SAssignNew(TimelineSlider, SSlider) .Visibility_Raw(this, &SChaosVDTimelineWidget::GetElementVisibility, EChaosVDTimelineElementIDFlags::Timeline) .ToolTipText_Lambda([this]()-> FText{ return FText::AsNumber(GetCurrentFrame()); }) .Value_Raw(this, &SChaosVDTimelineWidget::GetCurrentFrameAsFloat) .OnValueChanged_Raw(this, &SChaosVDTimelineWidget::SetCurrentTimelineFrame, EChaosVDSetTimelineFrameFlags::BroadcastChange) .StepSize(1) .MaxValue(0) .MinValue(0) .OnMouseCaptureBegin_Raw(this, &SChaosVDTimelineWidget::HandleTimelineScrubStart) .OnMouseCaptureEnd_Raw(this, &SChaosVDTimelineWidget::HandleTimelineScrubEnd) ] +SHorizontalBox::Slot() .Padding(4.0f,0.0f) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .Text_Lambda([this]()->FText{ return FText::Format(LOCTEXT("FramesCounter","{0} / {1}"), GetCurrentFrame(), GetCurrentMaxFrames());}) ] ]
```

<a id="sym-121576"></a>

## SChaosVDTimelineWidget::Construct::__anone663e0bb0102

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 130 · function

```
FText SChaosVDTimelineWidget::Construct::__anone663e0bb0102()
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — [this]
130 Возвращает FText::AsNumber(GetCurrentFrame())
```

<a id="sym-121577"></a>

## SChaosVDTimelineWidget::Construct::__anone663e0bb0202

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 147 · function

```
FText SChaosVDTimelineWidget::Construct::__anone663e0bb0202()
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — [this]
147 Возвращает FText::Format(LOCTEXT("FramesCounter","{0} / {1}"), GetCurrentFrame(), GetCurrentMaxFrames())
```

<a id="sym-121578"></a>

## SChaosVDTimelineWidget::TogglePlay

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 152 · function

```
FReply SChaosVDTimelineWidget::TogglePlay()
```

AST · строки 152–164

```
154 Если (IsPlaying())
156   Вызывает Pause()
158 Иначе
160   Вызывает Play()
163 Возвращает FReply::Handled()
```

<a id="sym-121579"></a>

## SChaosVDTimelineWidget::Play

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 166 · function

```
void SChaosVDTimelineWidget::Play()
```

Передаёт управление ButtonClickedDelegate.ExecuteIfBound с аргументами EChaosVDPlaybackButtonsID::Play. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает ButtonClickedDelegate.ExecuteIfBound(EChaosVDPlaybackButtonsID::Play)
```

<a id="sym-121580"></a>

## SChaosVDTimelineWidget::Stop

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 171 · function

```
FReply SChaosVDTimelineWidget::Stop()
```

AST · строки 171–176

```
173 Вызывает ButtonClickedDelegate.ExecuteIfBound(EChaosVDPlaybackButtonsID::Stop)
175 Возвращает FReply::Handled()
```

<a id="sym-121581"></a>

## SChaosVDTimelineWidget::SetCurrentTimelineFrame

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 178 · function

```
void SChaosVDTimelineWidget::SetCurrentTimelineFrame(float FrameNumber,EChaosVDSetTimelineFrameFlags Options)
```

AST · строки 178–187

```
180 Если (TimelineSlider.IsValid())
182   Если (EnumHasAnyFlags(Options, EChaosVDSetTimelineFrameFlags::BroadcastChange))
184     Записывает в PendingValueChange значение FrameNumber
```

<a id="sym-121582"></a>

## SChaosVDTimelineWidget::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 189 · function

```
void SChaosVDTimelineWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 189–208

```
191 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
193 Если (TimelineSlider)
195   Объявляет — const int32 CurrentMinFrames = GetCurrentMinFrames();
196   Объявляет — const int32 CurrentMaxFrames = GetCurrentMaxFrames();
197   Если (!FMath::IsNearlyEqual(TimelineSlider->GetMinValue(), CurrentMinFrames) || !FMath::IsNearlyEqual(TimelineSlider->GetMaxValue(), CurrentMaxFrames))
199     Вызывает TimelineSlider->SetMinAndMaxValues(static_cast<float>(CurrentMinFrames), static_cast<float>(CurrentMaxFrames))
202   Если (PendingValueChange.IsSet())
204     Вызывает FrameChangedDelegate.ExecuteIfBound(static_cast<int32>(PendingValueChange.GetValue()))
205     Вызывает PendingValueChange.Reset()
```

<a id="sym-121583"></a>

## SChaosVDTimelineWidget::Pause

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 210 · function

```
void SChaosVDTimelineWidget::Pause()
```

Передаёт управление ButtonClickedDelegate.ExecuteIfBound с аргументами EChaosVDPlaybackButtonsID::Pause. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает ButtonClickedDelegate.ExecuteIfBound(EChaosVDPlaybackButtonsID::Pause)
```

<a id="sym-121584"></a>

## SChaosVDTimelineWidget::Next

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 215 · function

```
FReply SChaosVDTimelineWidget::Next()
```

AST · строки 215–220

```
217 Вызывает ButtonClickedDelegate.ExecuteIfBound(EChaosVDPlaybackButtonsID::Next)
219 Возвращает FReply::Handled()
```

<a id="sym-121585"></a>

## SChaosVDTimelineWidget::Prev

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 222 · function

```
FReply SChaosVDTimelineWidget::Prev()
```

AST · строки 222–227

```
224 Вызывает ButtonClickedDelegate.ExecuteIfBound(EChaosVDPlaybackButtonsID::Prev)
226 Возвращает FReply::Handled()
```

<a id="sym-121586"></a>

## SChaosVDTimelineWidget::GetPlayOrPauseIcon

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 229 · function

```
const FSlateBrush * SChaosVDTimelineWidget::GetPlayOrPauseIcon() const
```

AST · строки 229–232

```
231 Возвращает IsPlaying() ? FChaosVDStyle::Get().GetBrush("PauseIcon") : FChaosVDStyle::Get().GetBrush("PlayIcon")
```

<a id="sym-121587"></a>

## SChaosVDTimelineWidget::GetElementVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 234 · function

```
EVisibility SChaosVDTimelineWidget::GetElementVisibility(EChaosVDTimelineElementIDFlags ElementID) const
```

AST · строки 234–238

```
236 Объявляет — const bool bIsVisible = ElementVisibilityFlags.IsSet() ? EnumHasAnyFlags(ElementVisibilityFlags.Get(), ElementID) : false;
237 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-121588"></a>

## SChaosVDTimelineWidget::GetElementEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 240 · function

```
bool SChaosVDTimelineWidget::GetElementEnabled(EChaosVDTimelineElementIDFlags ElementID) const
```

AST · строки 240–249

```
242 Если (!ElementEnabledFlags.IsSet())
244   Возвращает false
248 Возвращает EnumHasAnyFlags(ElementEnabledFlags.Get(), ElementID)
```

<a id="sym-121589"></a>

## SChaosVDTimelineWidget::IsPlaying

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 251 · function

```
bool SChaosVDTimelineWidget::IsPlaying() const
```

AST · строки 251–254

```
253 Возвращает bIsPlaying.IsSet() ? bIsPlaying.Get() : false
```

<a id="sym-121590"></a>

## SChaosVDTimelineWidget::GetCurrentFrame

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 256 · function

```
int32 SChaosVDTimelineWidget::GetCurrentFrame() const
```

AST · строки 256–259

```
258 Возвращает CurrentFrame.IsSet() ? CurrentFrame.Get() : INDEX_NONE
```

<a id="sym-121591"></a>

## SChaosVDTimelineWidget::GetCurrentFrameAsFloat

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 261 · function

```
float SChaosVDTimelineWidget::GetCurrentFrameAsFloat() const
```

AST · строки 261–264

```
263 Возвращает static_cast<float>(GetCurrentFrame())
```

<a id="sym-121592"></a>

## SChaosVDTimelineWidget::GetCurrentMinFrames

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 266 · function

```
int32 SChaosVDTimelineWidget::GetCurrentMinFrames() const
```

AST · строки 266–269

```
268 Возвращает MinFrames.IsSet() ? MinFrames.Get() : INDEX_NONE
```

<a id="sym-121593"></a>

## SChaosVDTimelineWidget::GetCurrentMaxFrames

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 271 · function

```
int32 SChaosVDTimelineWidget::GetCurrentMaxFrames() const
```

AST · строки 271–274

```
273 Возвращает MaxFrames.IsSet() ? MaxFrames.Get() : INDEX_NONE
```

<a id="sym-121594"></a>

## SChaosVDTimelineWidget::HandleTimelineScrubStart

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 276 · function

```
void SChaosVDTimelineWidget::HandleTimelineScrubStart()
```

Передаёт управление TimelineScrubStartDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает TimelineScrubStartDelegate.ExecuteIfBound()
```

<a id="sym-121595"></a>

## SChaosVDTimelineWidget::HandleTimelineScrubEnd

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.cpp, строка 281 · function

```
void SChaosVDTimelineWidget::HandleTimelineScrubEnd()
```

Передаёт управление TimelineScrubEndDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает TimelineScrubEndDelegate.ExecuteIfBound()
```

<a id="sym-121596"></a>

## SChaosVDTimelineWidget::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 60 · function

```
SChaosVDTimelineWidget::SLATE_BEGIN_ARGS(SChaosVDTimelineWidget)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-121597"></a>

## SChaosVDTimelineWidget::SLATE_ATTRIBUTE

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 61 · prototype

```
SChaosVDTimelineWidget::SLATE_ATTRIBUTE(int32,MaxFrames)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-121598"></a>

## SChaosVDTimelineWidget::Play

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 77 · prototype

```
void SChaosVDTimelineWidget::Play()
```

[Разбор связанной реализации](symbols-0122.md#sym-121579)

<a id="sym-121599"></a>

## SChaosVDTimelineWidget::Stop

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 78 · prototype

```
FReply SChaosVDTimelineWidget::Stop()
```

[Разбор связанной реализации](symbols-0122.md#sym-121580)

<a id="sym-121600"></a>

## SChaosVDTimelineWidget::SetCurrentTimelineFrame

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 80 · prototype

```
void SChaosVDTimelineWidget::SetCurrentTimelineFrame(float FrameNumber,EChaosVDSetTimelineFrameFlags Options)
```

[Разбор связанной реализации](symbols-0122.md#sym-121581)

<a id="sym-121601"></a>

## SChaosVDTimelineWidget::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 82 · prototype

```
void SChaosVDTimelineWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0122.md#sym-121582)

<a id="sym-121602"></a>

## SChaosVDTimelineWidget::Pause

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 84 · prototype

```
void SChaosVDTimelineWidget::Pause()
```

[Разбор связанной реализации](symbols-0122.md#sym-121583)

<a id="sym-121603"></a>

## SChaosVDTimelineWidget::TogglePlay

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 85 · prototype

```
FReply SChaosVDTimelineWidget::TogglePlay()
```

[Разбор связанной реализации](symbols-0122.md#sym-121578)

<a id="sym-121604"></a>

## SChaosVDTimelineWidget::Next

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 86 · prototype

```
FReply SChaosVDTimelineWidget::Next()
```

[Разбор связанной реализации](symbols-0122.md#sym-121584)

<a id="sym-121605"></a>

## SChaosVDTimelineWidget::Prev

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 87 · prototype

```
FReply SChaosVDTimelineWidget::Prev()
```

[Разбор связанной реализации](symbols-0122.md#sym-121585)

<a id="sym-121606"></a>

## SChaosVDTimelineWidget::GetPlayOrPauseIcon

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 89 · prototype

```
const FSlateBrush * SChaosVDTimelineWidget::GetPlayOrPauseIcon() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121586)

<a id="sym-121607"></a>

## SChaosVDTimelineWidget::GetElementVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 91 · prototype

```
EVisibility SChaosVDTimelineWidget::GetElementVisibility(EChaosVDTimelineElementIDFlags ElementID) const
```

[Разбор связанной реализации](symbols-0122.md#sym-121587)

<a id="sym-121608"></a>

## SChaosVDTimelineWidget::GetElementEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 92 · prototype

```
bool SChaosVDTimelineWidget::GetElementEnabled(EChaosVDTimelineElementIDFlags ElementID) const
```

[Разбор связанной реализации](symbols-0122.md#sym-121588)

<a id="sym-121609"></a>

## SChaosVDTimelineWidget::IsPlaying

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 94 · prototype

```
bool SChaosVDTimelineWidget::IsPlaying() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121589)

<a id="sym-121610"></a>

## SChaosVDTimelineWidget::GetCurrentFrame

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 96 · prototype

```
int32 SChaosVDTimelineWidget::GetCurrentFrame() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121590)

<a id="sym-121611"></a>

## SChaosVDTimelineWidget::GetCurrentFrameAsFloat

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 97 · prototype

```
float SChaosVDTimelineWidget::GetCurrentFrameAsFloat() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121591)

<a id="sym-121612"></a>

## SChaosVDTimelineWidget::GetCurrentMinFrames

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 98 · prototype

```
int32 SChaosVDTimelineWidget::GetCurrentMinFrames() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121592)

<a id="sym-121613"></a>

## SChaosVDTimelineWidget::GetCurrentMaxFrames

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 99 · prototype

```
int32 SChaosVDTimelineWidget::GetCurrentMaxFrames() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121593)

<a id="sym-121614"></a>

## SChaosVDTimelineWidget::HandleTimelineScrubStart

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 101 · prototype

```
void SChaosVDTimelineWidget::HandleTimelineScrubStart()
```

[Разбор связанной реализации](symbols-0122.md#sym-121594)

<a id="sym-121615"></a>

## SChaosVDTimelineWidget::HandleTimelineScrubEnd

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDTimelineWidget.h, строка 102 · prototype

```
void SChaosVDTimelineWidget::HandleTimelineScrubEnd()
```

[Разбор связанной реализации](symbols-0122.md#sym-121595)

<a id="sym-121616"></a>

## SChaosVDWarningMessageBox::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDWarningMessageBox.cpp, строка 12 · function

```
void SChaosVDWarningMessageBox::Construct(const FArguments & InArgs)
```

AST · строки 12–41

```
14 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Warning")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2) [ SNew(STextBlock) .Justification(ETextJustify::Center) .TextStyle(FAppStyle::Get(), "DetailsView.BPMessageTextStyle") .Text(InArgs._WarningText) .AutoWrapText(true) ] ] ]
```

<a id="sym-121617"></a>

## SChaosVDWarningMessageBox::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDWarningMessageBox.h, строка 11 · function

```
SChaosVDWarningMessageBox::SLATE_BEGIN_ARGS(SChaosVDWarningMessageBox)
```

AST · строки 11–13

```
12 Инициализирует — : _WarningText()
13 Пустое тело функции.
```

<a id="sym-121618"></a>

## SChaosVDWarningMessageBox::SLATE_ATTRIBUTE

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDWarningMessageBox.h, строка 15 · prototype

```
SChaosVDWarningMessageBox::SLATE_ATTRIBUTE(FText,WarningText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The  text to show in the warning
```

<a id="sym-121619"></a>

## Chaos::VD::SStreamingStatus::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SStreamingStatus.cpp, строка 19 · function

```
void Chaos::VD::SStreamingStatus::Construct(const FArguments & InArgs)
```

AST · строки 19–70

```
21 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .Padding(4.0f) [ SNew(SButton) .ButtonStyle(&FCoreStyle::Get().GetWidgetStyle<FButtonStyle>("HoverHintOnly")) .Cursor(EMouseCursor::Default) .OnClicked_Raw(this, &SStreamingStatus::OpenToggleStreamingStatePopup) .ContentPadding(0.f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("FloatingBorder")) .Padding(4.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(2, 1, 0, 1)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image_Raw(this,&SStreamingStatus::GetStreamingStatusImage) .DesiredSizeOverride(FVector2D(16, 16)) ] +SHorizontalBox::Slot() .Padding(FMargin(6, 1, 2, 1)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .FillWidth(1) [ SNew(STextBlock) .Text_Raw(this, &SStreamingStatus::GetStreamingStatusText) .ToolTipText_Raw(this, &SStreamingStatus::GetStreamingStatusTooltipText) .ColorAndOpacity_Raw(this,&SStreamingStatus::GetStreamingStatusColor) ] ] ] ] ]
65 Если (UChaosVDGeneralSettings* GeneralSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>())
67   Вызывает GeneralSettings->OnSettingsChanged().AddSP(this, &SStreamingStatus::HandleSettingsChanged)
68   Вызывает HandleSettingsChanged(GeneralSettings)
```

<a id="sym-121620"></a>

## Chaos::VD::SStreamingStatus::HandleSettingsChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SStreamingStatus.cpp, строка 72 · function

```
void Chaos::VD::SStreamingStatus::HandleSettingsChanged(UObject * SettingsObject)
```

AST · строки 72–78

```
74 Если (UChaosVDGeneralSettings* GeneralSettings = Cast<UChaosVDGeneralSettings>(SettingsObject))
76   Записывает в bCachedStreamingEnabledState значение GeneralSettings->bStreamingSystemEnabled
```

<a id="sym-121621"></a>

## Chaos::VD::SStreamingStatus::GetStreamingStatusText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SStreamingStatus.cpp, строка 80 · function

```
FText Chaos::VD::SStreamingStatus::GetStreamingStatusText() const
```

AST · строки 80–83

```
82 Возвращает bCachedStreamingEnabledState ? LOCTEXT("StreamingStatusEnabledLabel", "Streaming Enabled") : LOCTEXT("StreamingStatusDisabledLabel", "Streaming Disabled")
```

<a id="sym-121622"></a>

## Chaos::VD::SStreamingStatus::GetStreamingStatusColor

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SStreamingStatus.cpp, строка 85 · function

```
FSlateColor Chaos::VD::SStreamingStatus::GetStreamingStatusColor() const
```

AST · строки 85–88

```
87 Возвращает bCachedStreamingEnabledState ? FAppStyle::Get().GetSlateColor("Colors.AccentGreen") : FAppStyle::Get().GetSlateColor("Colors.Warning")
```

<a id="sym-121623"></a>

## Chaos::VD::SStreamingStatus::GetStreamingStatusImage

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SStreamingStatus.cpp, строка 90 · function

```
const FSlateBrush * Chaos::VD::SStreamingStatus::GetStreamingStatusImage() const
```

AST · строки 90–93

```
92 Возвращает bCachedStreamingEnabledState ? FAppStyle::Get().GetBrush("Icons.SuccessWithColor") : FAppStyle::Get().GetBrush("Icons.WarningWithColor")
```

<a id="sym-121624"></a>

## Chaos::VD::SStreamingStatus::GetStreamingStatusTooltipText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SStreamingStatus.cpp, строка 95 · function

```
FText Chaos::VD::SStreamingStatus::GetStreamingStatusTooltipText() const
```

AST · строки 95–99

```
97 Возвращает bCachedStreamingEnabledState ? LOCTEXT("StreamingStatusEnabledToolTip", "CVD's Streaming System is enabled. Only objects within the configured range are visible. This is the recommended config to get the best performance, but you might want disabled it if you are dbugging Level Streaming related issues") : LOCTEXT("StreamingStatusDisabledTooltip", "CVD's Streaming system is disabled. Performance will be degraded")
```

<a id="sym-121625"></a>

## Chaos::VD::SStreamingStatus::OpenToggleStreamingStatePopup

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SStreamingStatus.cpp, строка 101 · function

```
FReply Chaos::VD::SStreamingStatus::OpenToggleStreamingStatePopup()
```

AST · строки 101–140

```
103 Объявляет — UChaosVDGeneralSettings* GeneralSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>();
104 Если (!GeneralSettings)
106   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, LOCTEXT("DisableStreamingErrorMessageText", "Failled to obtain the settings object. The streaming state cannot be changed at this moment."))
107   Возвращает FReply::Handled()
110 Если (bCachedStreamingEnabledState)
112   Объявляет — EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgCategory::Warning, EAppMsgType::OkCancel, LOCTEXT("DisableStreamingMessageText", "Do you want to disable CVD's Streaming system? \n\nDisabling the streaming system will degrade performance in large recordings \nand is not advised unless you are trying to debug level streaming related issues \nto see an accurate representation of what was loaded at the time the recording was made."), LOCTEXT("DisableStreamingTitleText", "CVD Streaming System"));
116   Если (Response == EAppReturnType::Ok)
118     Объявляет — FProperty* SaveToDiskProperty = FindFieldChecked<FProperty>(UChaosVDGeneralSettings::StaticClass(), "bStreamingSystemEnabled");
119     Вызывает GeneralSettings->PreEditChange(SaveToDiskProperty)
120     Записывает в GeneralSettings->bStreamingSystemEnabled значение false
121     Вызывает GeneralSettings->PostEditChange()
124 Иначе
126   Объявляет — EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgCategory::Info, EAppMsgType::OkCancel, LOCTEXT("EnableStreamingMessageText", "Do you want to enable CVD's Streaming system? \n\nEnabling the streaming system is the recommended setting as it will improve performance significantly, \nbut if you are trying to debug level streaming related issues you might need to keep it disabled \nto see an accurate representation of what was loaded at the time the recording was made."), LOCTEXT("EnableStreamingTitleText", "CVD Streaming System"));
130   Если (Response == EAppReturnType::Ok)
132     Объявляет — FProperty* SaveToDiskProperty = FindFieldChecked<FProperty>(UChaosVDGeneralSettings::StaticClass(), "bStreamingSystemEnabled");
133     Вызывает GeneralSettings->PreEditChange(SaveToDiskProperty)
134     Записывает в GeneralSettings->bStreamingSystemEnabled значение true
135     Вызывает GeneralSettings->PostEditChange()
139 Возвращает FReply::Handled()
```

<a id="sym-121626"></a>

## Chaos::VD::SStreamingStatus::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SStreamingStatus.h, строка 15 · function

```
Chaos::VD::SStreamingStatus::SLATE_BEGIN_ARGS(SStreamingStatus)
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-121627"></a>

## Chaos::VD::SStreamingStatus::SLATE_END_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SStreamingStatus.h, строка 18 · prototype

```
Chaos::VD::SStreamingStatus::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-121628"></a>

## Chaos::VD::SStreamingStatus::HandleSettingsChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SStreamingStatus.h, строка 24 · prototype

```
void Chaos::VD::SStreamingStatus::HandleSettingsChanged(UObject * SettingsObject)
```

[Разбор связанной реализации](symbols-0122.md#sym-121620)

<a id="sym-121629"></a>

## Chaos::VD::SStreamingStatus::GetStreamingStatusText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SStreamingStatus.h, строка 25 · prototype

```
FText Chaos::VD::SStreamingStatus::GetStreamingStatusText() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121621)

<a id="sym-121630"></a>

## Chaos::VD::SStreamingStatus::GetStreamingStatusColor

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SStreamingStatus.h, строка 26 · prototype

```
FSlateColor Chaos::VD::SStreamingStatus::GetStreamingStatusColor() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121622)

<a id="sym-121631"></a>

## Chaos::VD::SStreamingStatus::GetStreamingStatusImage

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SStreamingStatus.h, строка 27 · prototype

```
const FSlateBrush * Chaos::VD::SStreamingStatus::GetStreamingStatusImage() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121623)

<a id="sym-121632"></a>

## Chaos::VD::SStreamingStatus::GetStreamingStatusTooltipText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SStreamingStatus.h, строка 28 · prototype

```
FText Chaos::VD::SStreamingStatus::GetStreamingStatusTooltipText() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121624)

<a id="sym-121633"></a>

## Chaos::VD::SStreamingStatus::OpenToggleStreamingStatePopup

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SStreamingStatus.h, строка 29 · prototype

```
FReply Chaos::VD::SStreamingStatus::OpenToggleStreamingStatePopup()
```

[Разбор связанной реализации](symbols-0122.md#sym-121625)

<a id="sym-121634"></a>

## AChaosVDDataContainerBaseActor::AChaosVDDataContainerBaseActor

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 28 · prototype

```
AChaosVDDataContainerBaseActor::AChaosVDDataContainerBaseActor()
```

[Разбор связанной реализации](symbols-0120.md#sym-119207)

<a id="sym-121635"></a>

## AChaosVDDataContainerBaseActor::UpdateFromNewGameFrameData

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 31 · prototype

```
void AChaosVDDataContainerBaseActor::UpdateFromNewGameFrameData(const FChaosVDGameFrameData & InGameFrameData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119209)

<a id="sym-121636"></a>

## AChaosVDDataContainerBaseActor::UpdateFromNewSolverFrameData

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 33 · prototype

```
void AChaosVDDataContainerBaseActor::UpdateFromNewSolverFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119210)

<a id="sym-121637"></a>

## AChaosVDDataContainerBaseActor::UpdateFromNewSolverStageData

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 35 · prototype

```
void AChaosVDDataContainerBaseActor::UpdateFromNewSolverStageData(const FChaosVDSolverFrameData & InSolverFrameData,const FChaosVDFrameStageData & InSolverFrameStageData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119211)

<a id="sym-121638"></a>

## AChaosVDDataContainerBaseActor::Destroyed

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 37 · prototype

```
void AChaosVDDataContainerBaseActor::Destroyed()
```

[Разбор связанной реализации](symbols-0120.md#sym-119212)

<a id="sym-121639"></a>

## AChaosVDDataContainerBaseActor::SetScene

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 39 · function

```
void AChaosVDDataContainerBaseActor::SetScene(TWeakPtr<FChaosVDScene> InScene)
```

Выполняет присваивание SceneWeakPtr из InScene. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в SceneWeakPtr значение InScene
```

<a id="sym-121640"></a>

## AChaosVDDataContainerBaseActor::HandleWorldStreamingLocationUpdated

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 44 · prototype

```
void AChaosVDDataContainerBaseActor::HandleWorldStreamingLocationUpdated(const FVector & InLocation)
```

[Разбор связанной реализации](symbols-0120.md#sym-119218)

<a id="sym-121641"></a>

## AChaosVDDataContainerBaseActor::SetSolverID

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 46 · prototype

```
void AChaosVDDataContainerBaseActor::SetSolverID(int32 InSolverID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119219)

<a id="sym-121642"></a>

## AChaosVDDataContainerBaseActor::GetSolverID

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 48 · function

```
int32 AChaosVDDataContainerBaseActor::GetSolverID() const
```

AST · строки 48–51

```
50 Возвращает SolverDataID
```

<a id="sym-121643"></a>

## AChaosVDDataContainerBaseActor::GetSimulationTransform

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 53 · function

```
const FTransform & AChaosVDDataContainerBaseActor::GetSimulationTransform() const
```

Границы Ctags · строки 53–56

```
55 Возвращает FTransform::Identity
```

<a id="sym-121644"></a>

## AChaosVDDataContainerBaseActor::UpdateVisibility

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 58 · prototype

```
void AChaosVDDataContainerBaseActor::UpdateVisibility(bool bIsVisible)
```

[Разбор связанной реализации](symbols-0120.md#sym-119220)

<a id="sym-121645"></a>

## AChaosVDDataContainerBaseActor::IsVisible

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 60 · function

```
bool AChaosVDDataContainerBaseActor::IsVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–63

```
62 Возвращает true
```

<a id="sym-121646"></a>

## AChaosVDDataContainerBaseActor::PostActorCreated

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 65 · prototype

```
void AChaosVDDataContainerBaseActor::PostActorCreated()
```

[Разбор связанной реализации](symbols-0120.md#sym-119213)

<a id="sym-121647"></a>

## AChaosVDDataContainerBaseActor::GetScene

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 67 · function

```
TWeakPtr<FChaosVDScene> AChaosVDDataContainerBaseActor::GetScene() const
```

AST · строки 67–70

```
69 Возвращает SceneWeakPtr
```

<a id="sym-121648"></a>

## AChaosVDDataContainerBaseActor::FScopedGameFrameDataReRouting::FScopedGameFrameDataReRouting

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 79 · function

```
AChaosVDDataContainerBaseActor::FScopedGameFrameDataReRouting::FScopedGameFrameDataReRouting(AChaosVDDataContainerBaseActor * InDataContainerBaseActor)
```

AST · строки 79–85

```
81 Вызывает check(InDataContainerBaseActor)
82 Записывает в DataContainerBaseActor значение InDataContainerBaseActor
84 Записывает в DataContainerBaseActor->bInternallyReRoutingGameFrameData значение true
```

<a id="sym-121649"></a>

## AChaosVDDataContainerBaseActor::FScopedGameFrameDataReRouting::~FScopedGameFrameDataReRouting

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 87 · function

```
AChaosVDDataContainerBaseActor::FScopedGameFrameDataReRouting::~FScopedGameFrameDataReRouting()
```

Выполняет присваивание DataContainerBaseActor->bInternallyReRoutingGameFrameData из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–90

```
89 Записывает в DataContainerBaseActor->bInternallyReRoutingGameFrameData значение false
```

<a id="sym-121650"></a>

## AChaosVDDataContainerBaseActor::SetIsTemporarilyHiddenInEditor

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 97 · prototype

```
void AChaosVDDataContainerBaseActor::SetIsTemporarilyHiddenInEditor(bool bIsHidden)
```

[Разбор связанной реализации](symbols-0120.md#sym-119215)

<a id="sym-121651"></a>

## AChaosVDDataContainerBaseActor::AppendSceneCompositionTestData

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 106 · prototype

```
void AChaosVDDataContainerBaseActor::AppendSceneCompositionTestData(FChaosVDSceneCompositionTestData & OutStateTestData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119216)

Комментарий исходника

```
Appends Scene Data relevant for functional tests
@param OutStateTestData Structure instance where to add the data
@note If you change the data being added here, you need to re-generate the snapshots used by the
scene integrity playback tests in the Simulation Tests Plugin
```

<a id="sym-121652"></a>

## AChaosVDDataContainerBaseActor::HandlePostInitializationExtensionRegistered

Plugins/ChaosVD/Source/ChaosVD/Public/Actors/ChaosVDDataContainerBaseActor.h, строка 110 · prototype

```
void AChaosVDDataContainerBaseActor::HandlePostInitializationExtensionRegistered(const TSharedRef<FChaosVDExtension> & NewExtension)
```

[Разбор связанной реализации](symbols-0120.md#sym-119217)

<a id="sym-121653"></a>

## FChaosVDBaseSceneObject::~FChaosVDBaseSceneObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDBaseSceneObject.h, строка 19 · prototype

```
FChaosVDBaseSceneObject::~FChaosVDBaseSceneObject()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-121654"></a>

## FChaosVDBaseSceneObject::SetDisplayName

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDBaseSceneObject.h, строка 25 · function

```
void FChaosVDBaseSceneObject::SetDisplayName(const FString & NewDisplayName)
```

Выполняет присваивание DisplayName из NewDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в DisplayName значение NewDisplayName
```

<a id="sym-121655"></a>

## FChaosVDBaseSceneObject::SetIconName

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDBaseSceneObject.h, строка 34 · function

```
void FChaosVDBaseSceneObject::SetIconName(FName NewIconName)
```

Выполняет присваивание IconName из NewIconName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в IconName значение NewIconName
```

<a id="sym-121656"></a>

## FChaosVDBaseSceneObject::SetParent

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDBaseSceneObject.h, строка 43 · function

```
void FChaosVDBaseSceneObject::SetParent(const TSharedPtr<FChaosVDBaseSceneObject> & NewParent)
```

Выполняет присваивание Parent из NewParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в Parent значение NewParent
```

<a id="sym-121657"></a>

## FChaosVDBaseSceneObject::SetParentParentActor

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDBaseSceneObject.h, строка 52 · prototype

```
void FChaosVDBaseSceneObject::SetParentParentActor(AActor * NewParent)
```

[Разбор связанной реализации](symbols-0120.md#sym-119258)

Комментарий исходника

```
Sets a weak reference to an actor that is the parent of this object.
@param NewParent Parent Actor
```

<a id="sym-121658"></a>

## FChaosVDBaseSceneObject::GetDisplayName

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDBaseSceneObject.h, строка 58 · function

```
FString FChaosVDBaseSceneObject::GetDisplayName() const
```

AST · строки 58–61

```
60 Возвращает DisplayName
```

<a id="sym-121659"></a>

## FChaosVDBaseSceneObject::GetDisplayNameRef

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDBaseSceneObject.h, строка 66 · function

```
const FString & FChaosVDBaseSceneObject::GetDisplayNameRef() const
```

Границы Ctags · строки 66–69

```
68 Возвращает DisplayName
```

<a id="sym-121660"></a>

## FChaosVDBaseSceneObject::GetIconName

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDBaseSceneObject.h, строка 74 · function

```
FName FChaosVDBaseSceneObject::GetIconName() const
```

AST · строки 74–77

```
76 Возвращает IconName
```

<a id="sym-121661"></a>

## FChaosVDBaseSceneObject::GetParent

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDBaseSceneObject.h, строка 82 · function

```
TWeakPtr<FChaosVDBaseSceneObject> FChaosVDBaseSceneObject::GetParent() const
```

AST · строки 82–85

```
84 Возвращает Parent
```

<a id="sym-121662"></a>

## FChaosVDBaseSceneObject::GetParentActor

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDBaseSceneObject.h, строка 90 · function

```
AActor * FChaosVDBaseSceneObject::GetParentActor() const
```

Возвращает результат ParentActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает ParentActor.Get()
```

<a id="sym-121663"></a>

## FChaosVDBaseSceneObject::GetTedsRowHandle

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDBaseSceneObject.h, строка 98 · function

```
UE::Editor::DataStorage::RowHandle FChaosVDBaseSceneObject::GetTedsRowHandle() const
```

AST · строки 98–101

```
100 Возвращает CachedRowHandle
```

<a id="sym-121664"></a>

## FChaosVDBaseSceneObject::SetTedsRowHandle

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDBaseSceneObject.h, строка 106 · function

```
void FChaosVDBaseSceneObject::SetTedsRowHandle(UE::Editor::DataStorage::RowHandle Handle)
```

Выполняет присваивание CachedRowHandle из Handle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–109

```
108 Записывает в CachedRowHandle значение Handle
```

<a id="sym-121665"></a>

## FChaosVDBaseSceneObject::SetStreamingState

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDBaseSceneObject.h, строка 117 · function

```
void FChaosVDBaseSceneObject::SetStreamingState(EStreamingState NewState)
```

Выполняет присваивание StreamingState из NewState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в StreamingState значение NewState
```

<a id="sym-121666"></a>

## FChaosVDBaseSceneObject::GetStreamingState

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDBaseSceneObject.h, строка 122 · function

```
EStreamingState FChaosVDBaseSceneObject::GetStreamingState() const
```

AST · строки 122–125

```
124 Возвращает StreamingState
```

<a id="sym-121667"></a>

## FChaosVDBaseSceneObject::SyncStreamingState

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDBaseSceneObject.h, строка 127 · function

```
void FChaosVDBaseSceneObject::SyncStreamingState()
```

AST · строки 127–129

```
128 Пустое тело функции.
```

<a id="sym-121668"></a>

## FChaosVDBaseSceneObject::GetStreamingBounds

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDBaseSceneObject.h, строка 131 · function

```
FBox FChaosVDBaseSceneObject::GetStreamingBounds() const
```

Возвращает результат FBox с аргументами EForceInit::ForceInitToZero. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает FBox(EForceInit::ForceInitToZero)
```

<a id="sym-121669"></a>

## FChaosVDBaseSceneObject::GetStreamingID

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDBaseSceneObject.h, строка 136 · function

```
int32 FChaosVDBaseSceneObject::GetStreamingID() const
```

AST · строки 136–139

```
138 Возвращает INDEX_NONE
```

<a id="sym-121670"></a>

## FChaosVDEngine::FChaosVDEngine

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 46 · prototype

```
FChaosVDEngine::FChaosVDEngine()
```

[Разбор связанной реализации](symbols-0120.md#sym-119317)

<a id="sym-121671"></a>

## FChaosVDEngine::~FChaosVDEngine

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 47 · prototype

```
FChaosVDEngine::~FChaosVDEngine()
```

[Разбор связанной реализации](symbols-0120.md#sym-119318)

<a id="sym-121672"></a>

## FChaosVDEngine::Initialize

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 49 · prototype

```
void FChaosVDEngine::Initialize()
```

[Разбор связанной реализации](symbols-0120.md#sym-119319)

<a id="sym-121673"></a>

## FChaosVDEngine::CloseActiveTraceSessions

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 50 · prototype

```
void FChaosVDEngine::CloseActiveTraceSessions()
```

[Разбор связанной реализации](symbols-0120.md#sym-119321)

<a id="sym-121674"></a>

## FChaosVDEngine::CloseSessionByRemoteSessionID

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 51 · prototype

```
void FChaosVDEngine::CloseSessionByRemoteSessionID(FGuid RemoteSessionID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119322)

<a id="sym-121675"></a>

## FChaosVDEngine::StopActiveTraceSessions

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 53 · prototype

```
void FChaosVDEngine::StopActiveTraceSessions()
```

[Разбор связанной реализации](symbols-0120.md#sym-119323)

<a id="sym-121676"></a>

## FChaosVDEngine::DeInitialize

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 55 · prototype

```
void FChaosVDEngine::DeInitialize()
```

[Разбор связанной реализации](symbols-0120.md#sym-119324)

<a id="sym-121677"></a>

## FChaosVDEngine::Tick

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 57 · prototype

```
bool FChaosVDEngine::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0120.md#sym-119351)

<a id="sym-121678"></a>

## FChaosVDEngine::GetInstanceGuid

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 59 · function

```
const FGuid & FChaosVDEngine::GetInstanceGuid() const
```

Границы Ctags · строки 59–62

```
61 Возвращает InstanceGUID
```

<a id="sym-121679"></a>

## FChaosVDEngine::GetCurrentScene

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 64 · function

```
TSharedPtr<FChaosVDScene> & FChaosVDEngine::GetCurrentScene()
```

Границы Ctags · строки 64–67

```
66 Возвращает CurrentScene
```

<a id="sym-121680"></a>

## FChaosVDEngine::GetPlaybackController

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 69 · function

```
TSharedPtr<FChaosVDPlaybackController> & FChaosVDEngine::GetPlaybackController()
```

Границы Ctags · строки 69–72

```
71 Возвращает PlaybackController
```

<a id="sym-121681"></a>

## FChaosVDEngine::HasAnyLiveSessionActive

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 74 · prototype

```
bool FChaosVDEngine::HasAnyLiveSessionActive() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119329)

<a id="sym-121682"></a>

## FChaosVDEngine::LoadRecording

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 76 · prototype

```
void FChaosVDEngine::LoadRecording(const FString & FilePath,EChaosVDLoadRecordedDataMode LoadingMode=EChaosVDLoadRecordedDataMode::MultiSource)
```

[Разбор связанной реализации](symbols-0120.md#sym-119335)

<a id="sym-121683"></a>

## FChaosVDEngine::LoadCombinedMultiRecording

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 77 · prototype

```
void FChaosVDEngine::LoadCombinedMultiRecording(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0120.md#sym-119338)

<a id="sym-121684"></a>

## FChaosVDEngine::ConnectToLiveSession

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 79 · prototype

```
bool FChaosVDEngine::ConnectToLiveSession(uint32 SessionID,const FString & InSessionAddress,EChaosVDLoadRecordedDataMode LoadingMode=EChaosVDLoadRecordedDataMode::MultiSource)
```

[Разбор связанной реализации](symbols-0120.md#sym-119341)

<a id="sym-121685"></a>

## FChaosVDEngine::ConnectToLiveSession_Direct

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 80 · prototype

```
bool FChaosVDEngine::ConnectToLiveSession_Direct(FGuid RemoteSessionID,EChaosVDLoadRecordedDataMode LoadingMode=EChaosVDLoadRecordedDataMode::MultiSource)
```

[Разбор связанной реализации](symbols-0120.md#sym-119344)

<a id="sym-121686"></a>

## FChaosVDEngine::ConnectToLiveSession_Relay

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 81 · prototype

```
bool FChaosVDEngine::ConnectToLiveSession_Relay(FGuid RemoteSessionID,EChaosVDLoadRecordedDataMode LoadingMode=EChaosVDLoadRecordedDataMode::MultiSource)
```

[Разбор связанной реализации](symbols-0120.md#sym-119346)

<a id="sym-121687"></a>

## FChaosVDEngine::OpenSession

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 83 · prototype

```
void FChaosVDEngine::OpenSession(const UE::TraceBasedDebuggers::FTraceSessionDescriptor & SessionDescriptor,EChaosVDLoadRecordedDataMode LoadingMode=EChaosVDLoadRecordedDataMode::MultiSource)
```

[Разбор связанной реализации](symbols-0120.md#sym-119348)

<a id="sym-121688"></a>

## FChaosVDEngine::SaveOpenSessionToCombinedFile

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 85 · prototype

```
bool FChaosVDEngine::SaveOpenSessionToCombinedFile(const FString & InTargetFilePath=FString ())
```

[Разбор связанной реализации](symbols-0120.md#sym-119349)

<a id="sym-121689"></a>

## FChaosVDEngine::CanCombineOpenSessions

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 87 · prototype

```
bool FChaosVDEngine::CanCombineOpenSessions() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119350)

<a id="sym-121690"></a>

## FChaosVDEngine::GetCurrentSessionDescriptors

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 92 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArrayView<FChaosVDTraceSessionDescriptor> FChaosVDEngine::GetCurrentSessionDescriptors()
```

AST · строки 92–95

```
94 Возвращает {}
```

<a id="sym-121691"></a>

## FChaosVDEngine::ConnectToLiveSession_Direct

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 98 · prototype

```
bool FChaosVDEngine::ConnectToLiveSession_Direct(EChaosVDLoadRecordedDataMode LoadingMode=EChaosVDLoadRecordedDataMode::MultiSource)
```

[Разбор связанной реализации](symbols-0120.md#sym-119343)

<a id="sym-121692"></a>

## FChaosVDEngine::OpenSession

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 101 · function

```
void FChaosVDEngine::OpenSession(const FChaosVDTraceSessionDescriptor & SessionDescriptor,EChaosVDLoadRecordedDataMode LoadingMode=EChaosVDLoadRecordedDataMode::MultiSource)
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-121693"></a>

## FChaosVDEngine::OnSessionOpened

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 106 · function

```
FSessionStateChangedDelegate & FChaosVDEngine::OnSessionOpened()
```

Границы Ctags · строки 106–110

```
108 Объявляет — static FSessionStateChangedDelegate SessionOpenedDelegate;
109 Возвращает SessionOpenedDelegate
```

<a id="sym-121694"></a>

## FChaosVDEngine::OnSessionClosed

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 113 · function

```
FSessionStateChangedDelegate & FChaosVDEngine::OnSessionClosed()
```

Границы Ctags · строки 113–117

```
115 Объявляет — static FSessionStateChangedDelegate SessionClosedDelegate;
116 Возвращает SessionClosedDelegate
```

<a id="sym-121695"></a>

## FChaosVDEngine::GetSessionDescriptor

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 120 · prototype

```
const FChaosVDTraceSessionDescriptor & FChaosVDEngine::GetSessionDescriptor(FGuid RemoteSessionID) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119330)

<a id="sym-121696"></a>

## FChaosVDEngine::OnTraceSessionOpened

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 124 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FTraceSessionStateChangedDelegate & FChaosVDEngine::OnTraceSessionOpened()
```

Границы Ctags · строки 124–127

```
126 Возвращает OnSessionOpenedDelegate
```

<a id="sym-121697"></a>

## FChaosVDEngine::OnTraceSessionClosed

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 129 · function

```
FTraceSessionStateChangedDelegate & FChaosVDEngine::OnTraceSessionClosed()
```

Границы Ctags · строки 129–132

```
131 Возвращает OnSessionClosedDelegate
```

<a id="sym-121698"></a>

## FChaosVDEngine::GetTraceSessionDescriptor

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 134 · prototype

```
const UE::TraceBasedDebuggers::FTraceSessionDescriptor & FChaosVDEngine::GetTraceSessionDescriptor(FGuid RemoteSessionID) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119331)

<a id="sym-121699"></a>

## FChaosVDEngine::GetTraceSessionDescriptors

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 136 · prototype

```
TArrayView<UE::TraceBasedDebuggers::FTraceSessionDescriptor> FChaosVDEngine::GetTraceSessionDescriptors()
```

[Разбор связанной реализации](symbols-0120.md#sym-119333)

<a id="sym-121700"></a>

## FChaosVDEngine::LoadRecording_Internal

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 140 · prototype

```
void FChaosVDEngine::LoadRecording_Internal(const TFunction<FString (const TSharedPtr<FChaosVDRecording> &)> &,EChaosVDLoadRecordedDataMode LoadingMode=EChaosVDLoadRecordedDataMode::MultiSource)
```

[Разбор связанной реализации](symbols-0120.md#sym-119334)

<a id="sym-121701"></a>

## FChaosVDEngine::RestoreDataChannelsEnabledStateFromSave

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 142 · prototype

```
void FChaosVDEngine::RestoreDataChannelsEnabledStateFromSave()
```

[Разбор связанной реализации](symbols-0120.md#sym-119325)

<a id="sym-121702"></a>

## FChaosVDEngine::UpdateSavedDataChannelsEnabledState

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 143 · prototype

```
void FChaosVDEngine::UpdateSavedDataChannelsEnabledState(TWeakPtr<Chaos::VisualDebugger::FChaosVDOptionalDataChannel> DataChannelChanged)
```

[Разбор связанной реализации](symbols-0120.md#sym-119327)

<a id="sym-121703"></a>

## FChaosVDEngine::UpdateRecentFilesList

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDEngine.h, строка 145 · prototype

```
void FChaosVDEngine::UpdateRecentFilesList(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0120.md#sym-119328)

<a id="sym-121704"></a>

## FChaosVDExtractedGeometryDataHandle::GetDataComponentKey

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDExtractedGeometryDataHandle.h, строка 23 · function

```
uint32 FChaosVDExtractedGeometryDataHandle::GetDataComponentKey() const
```

AST · строки 23–26

```
25 Возвращает DataComponentKey
```

<a id="sym-121705"></a>

## FChaosVDExtractedGeometryDataHandle::SetDataComponentKey

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDExtractedGeometryDataHandle.h, строка 27 · function

```
void FChaosVDExtractedGeometryDataHandle::SetDataComponentKey(const uint32 Key)
```

Выполняет присваивание DataComponentKey из Key. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–30

```
29 Записывает в DataComponentKey значение Key
```

<a id="sym-121706"></a>

## FChaosVDExtractedGeometryDataHandle::GetGeometryKey

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDExtractedGeometryDataHandle.h, строка 33 · function

```
uint32 FChaosVDExtractedGeometryDataHandle::GetGeometryKey() const
```

AST · строки 33–36

```
35 Возвращает GeometryKey
```

<a id="sym-121707"></a>

## FChaosVDExtractedGeometryDataHandle::SetGeometryKey

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDExtractedGeometryDataHandle.h, строка 37 · prototype

```
void FChaosVDExtractedGeometryDataHandle::SetGeometryKey(const uint32 Key)
```

[Разбор связанной реализации](symbols-0120.md#sym-119352)

<a id="sym-121708"></a>

## FChaosVDExtractedGeometryDataHandle::GetTypeName

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDExtractedGeometryDataHandle.h, строка 40 · prototype

```
FName FChaosVDExtractedGeometryDataHandle::GetTypeName() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119353)

Комментарий исходника

```
Name of the type this underlying implicit object this instance represents
```

<a id="sym-121709"></a>

## FChaosVDExtractedGeometryDataHandle::GetRelativeTransform

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDExtractedGeometryDataHandle.h, строка 43 · function

```
const FTransform & FChaosVDExtractedGeometryDataHandle::GetRelativeTransform() const
```

Границы Ctags · строки 43–46

```
45 Возвращает Transform
```

<a id="sym-121710"></a>

## FChaosVDExtractedGeometryDataHandle::SetTransform

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDExtractedGeometryDataHandle.h, строка 47 · function

```
void FChaosVDExtractedGeometryDataHandle::SetTransform(const FTransform & InTransform)
```

Выполняет присваивание Transform из InTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в Transform значение InTransform
```

<a id="sym-121711"></a>

## FChaosVDExtractedGeometryDataHandle::GetImplicitObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDExtractedGeometryDataHandle.h, строка 53 · function

```
const Chaos::FImplicitObject * FChaosVDExtractedGeometryDataHandle::GetImplicitObject() const
```

AST · строки 53–56

```
55 Возвращает ImplicitObject
```

<a id="sym-121712"></a>

## FChaosVDExtractedGeometryDataHandle::GetShapeInstanceIndex

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDExtractedGeometryDataHandle.h, строка 59 · function

```
int32 FChaosVDExtractedGeometryDataHandle::GetShapeInstanceIndex() const
```

AST · строки 59–62

```
61 Возвращает ShapeInstanceIndex
```

<a id="sym-121713"></a>

## FChaosVDExtractedGeometryDataHandle::GetRootImplicitObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDExtractedGeometryDataHandle.h, строка 65 · function

```
const Chaos::FImplicitObject * FChaosVDExtractedGeometryDataHandle::GetRootImplicitObject() const
```

AST · строки 65–68

```
67 Возвращает RootImplicitObject
```

<a id="sym-121714"></a>

## FChaosVDExtractedGeometryDataHandle::SetImplicitObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDExtractedGeometryDataHandle.h, строка 71 · function

```
void FChaosVDExtractedGeometryDataHandle::SetImplicitObject(const Chaos::FImplicitObject * InImplicitObject)
```

Выполняет присваивание ImplicitObject из InImplicitObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в ImplicitObject значение InImplicitObject
```

<a id="sym-121715"></a>

## FChaosVDExtractedGeometryDataHandle::SetShapeInstanceIndex

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDExtractedGeometryDataHandle.h, строка 77 · function

```
void FChaosVDExtractedGeometryDataHandle::SetShapeInstanceIndex(int32 InObjectIndex)
```

Выполняет присваивание ShapeInstanceIndex из InObjectIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в ShapeInstanceIndex значение InObjectIndex
```

<a id="sym-121716"></a>

## FChaosVDExtractedGeometryDataHandle::SetRootImplicitObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDExtractedGeometryDataHandle.h, строка 83 · function

```
void FChaosVDExtractedGeometryDataHandle::SetRootImplicitObject(const Chaos::FImplicitObject * InImplicitObject)
```

Выполняет присваивание RootImplicitObject из InImplicitObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в RootImplicitObject значение InImplicitObject
```

<a id="sym-121717"></a>

## FChaosVDExtractedGeometryDataHandle::operator ==

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDExtractedGeometryDataHandle.h, строка 88 · function

```
bool FChaosVDExtractedGeometryDataHandle::operator ==(const FChaosVDExtractedGeometryDataHandle & Other) const
```

AST · строки 88–91

```
90 Возвращает Other.GeometryKey == GeometryKey && Other.DataComponentKey == DataComponentKey && Other.Transform.Equals(Transform)
```

<a id="sym-121718"></a>

## GetTypeHash

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDExtractedGeometryDataHandle.h, строка 93 · function

```
uint32 GetTypeHash(const FChaosVDExtractedGeometryDataHandle & Handle)
```

AST · строки 93–96

```
95 Возвращает HashCombine(HashCombine(Handle.GeometryKey, Handle.DataComponentKey), GetTypeHash(Handle.Transform))
```

<a id="sym-121719"></a>

## FChaosVDGeometryBuilder::FChaosVDGeometryBuilder

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 61 · function

```
FChaosVDGeometryBuilder::FChaosVDGeometryBuilder()
```

Передаёт управление FInstancedStaticMeshDelegates::OnInstanceIndexUpdated.AddRaw с аргументами this, &FChaosVDGeometryBuilder::HandleStaticMeshComponentInstanceIndexUpdated. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает FInstancedStaticMeshDelegates::OnInstanceIndexUpdated.AddRaw(this, &FChaosVDGeometryBuilder::HandleStaticMeshComponentInstanceIndexUpdated)
```

<a id="sym-121720"></a>

## FChaosVDGeometryBuilder::Initialize

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 68 · prototype

```
void FChaosVDGeometryBuilder::Initialize(const TWeakPtr<FChaosVDScene> & ChaosVDScene)
```

[Разбор связанной реализации](symbols-0120.md#sym-119359)

<a id="sym-121721"></a>

## FChaosVDGeometryBuilder::DeInitialize

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 69 · prototype

```
void FChaosVDGeometryBuilder::DeInitialize()
```

[Разбор связанной реализации](symbols-0120.md#sym-119365)

<a id="sym-121722"></a>

## FChaosVDGeometryBuilder::CreateMeshesFromImplicitObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 79 · prototype

```
void FChaosVDGeometryBuilder::CreateMeshesFromImplicitObject(const Chaos::FImplicitObject * InImplicitObject,TArray<TPair<TSharedPtr<FChaosVDExtractedGeometryDataHandle>,TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView>>> & OutMeshDataHandles,Chaos::VD::FChaosVDImplicitObjectView * Root,int32 AvailableShapeDataNum=0,const int32 DesiredLODCount=0,const Chaos::FRigidTransform3 & InTransform=Chaos::FRigidTransform3 (),const int32 MeshIndex=0)
```

[Разбор связанной реализации](symbols-0120.md#sym-119366)

Комментарий исходника

```
Creates Dynamic Mesh components for each object within the provided Implicit object
@param InImplicitObject : Implicit object to process
@param OutMeshDataHandles Array containing all the generated components paired with their corresponding implicit objects
 @param Root ImplicitObjectView to attach children to
@param DesiredLODCount Number of LODs to generate for the mesh.
@param MeshIndex Index of the current component being processed. This is useful when this method is called recursively
@param InTransform to apply to the generated components/geometry
```

<a id="sym-121723"></a>

## FChaosVDGeometryBuilder::AddReferencedObjects

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 81 · prototype

```
void FChaosVDGeometryBuilder::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0120.md#sym-119367)

<a id="sym-121724"></a>

## FChaosVDGeometryBuilder::GetReferencerName

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 82 · function

```
FString FChaosVDGeometryBuilder::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FChaosVDGeometryBuilder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает TEXT("FChaosVDGeometryBuilder")
```

<a id="sym-121725"></a>

## FChaosVDGeometryBuilder::DoesImplicitContainType

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 93 · prototype

```
bool FChaosVDGeometryBuilder::DoesImplicitContainType(const Chaos::FImplicitObject * InImplicitObject,const Chaos::EImplicitObjectType ImplicitTypeToCheck)
```

[Разбор связанной реализации](symbols-0120.md#sym-119368)

Комментарий исходника

```
Evaluates an Implicit objects and returns true if it contains an object of the specified type 
@param InImplicitObject Object to evaluate
@param ImplicitTypeToCheck Object type to compare against
@return
```

<a id="sym-121726"></a>

## FChaosVDGeometryBuilder::HasNegativeScale

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 99 · prototype

```
bool FChaosVDGeometryBuilder::HasNegativeScale(const Chaos::FRigidTransform3 & InTransform)
```

[Разбор связанной реализации](symbols-0120.md#sym-119369)

Комментарий исходника

```
Evaluates the provided transform's scale, and returns true if the scale has a negative component
@param InTransform Transform to evaluate
```

<a id="sym-121727"></a>

## FChaosVDGeometryBuilder::CreateMeshesFromImplicit_Internal

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 103 · prototype

```
void FChaosVDGeometryBuilder::CreateMeshesFromImplicit_Internal(const Chaos::FImplicitObject * InRootImplicitObject,const Chaos::FImplicitObject * InLeafImplicitObject,TArray<TPair<TSharedPtr<FChaosVDExtractedGeometryDataHandle>,TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView>>> & OutMeshDataHandles,Chaos::VD::FChaosVDImplicitObjectView * Root,const int32 DesiredLODCount=0,const Chaos::FRigidTransform3 & InTransform=Chaos::FRigidTransform3 (),const int32 ParentShapeInstanceIndex=0,int32 AvailableShapeDataNum=0)
```

[Разбор связанной реализации](symbols-0120.md#sym-119370)

<a id="sym-121728"></a>

## FChaosVDGeometryBuilder::HasGeometryInCache

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 110 · prototype

```
bool FChaosVDGeometryBuilder::HasGeometryInCache(uint32 GeometryKey)
```

[Разбор связанной реализации](symbols-0120.md#sym-119371)

Комментарий исходника

```
Return true if we have cached geometry for the provided Geometry Key
@param GeometryKey Cache key for the geometry we are looking for
```

<a id="sym-121729"></a>

## FChaosVDGeometryBuilder::HasGeometryInCache_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 111 · prototype

```
bool FChaosVDGeometryBuilder::HasGeometryInCache_AssumesLocked(uint32 GeometryKey) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119372)

<a id="sym-121730"></a>

## FChaosVDGeometryBuilder::GetCachedMeshForImplicit

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 116 · prototype

```
UStaticMesh * FChaosVDGeometryBuilder::GetCachedMeshForImplicit(const uint32 GeometryCacheKey)
```

[Разбор связанной реализации](symbols-0120.md#sym-119373)

Комментарий исходника

```
Returns an already mesh for the provided implicit object if exists, otherwise returns null
@param GeometryCacheKey Key to be used to find this geometry in the cache
```

<a id="sym-121731"></a>

## FChaosVDGeometryBuilder::CreateAndCacheStaticMesh

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 125 · prototype

```
UStaticMesh * FChaosVDGeometryBuilder::CreateAndCacheStaticMesh(const uint32 GeometryCacheKey,UE::Geometry::FMeshShapeGenerator & MeshGenerator,const int32 LODsToGenerateNum=0)
```

[Разбор связанной реализации](symbols-0120.md#sym-119374)

Комментарий исходника

```
Creates a Dynamic Mesh for the provided Implicit object and generator, and then caches it to be reused later
@param GeometryCacheKey Key to be used to find this geometry in the cache
@param MeshGenerator Generator class with the data and rules to create the mesh
@param LODsToGenerateNum Number of LODs to generate for this static mesh
```

<a id="sym-121732"></a>

## FChaosVDGeometryBuilder::InitializeMeshComponent

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 132 · prototype

```
bool FChaosVDGeometryBuilder::InitializeMeshComponent(AActor * Owner,ComponentType * MeshComponent)
```

[Разбор связанной реализации](symbols-0122.md#sym-121769)

Комментарий исходника

```
Takes a Mesh component ptr and initializes it to be used with the provided owner
@param Owner Actor that will own the provided Mesh Component
@param MeshComponent Component to initialize
```

<a id="sym-121733"></a>

## FChaosVDGeometryBuilder::SetMeshComponentMaterial

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 137 · prototype

```
void FChaosVDGeometryBuilder::SetMeshComponentMaterial(IChaosVDGeometryComponent * GeometryComponent)
```

[Разбор связанной реализации](symbols-0120.md#sym-119375)

Комментарий исходника

```
Sets the correct material for the provided Geometry component based on its configuration
@param GeometryComponent Component that needs its materia updated
```

<a id="sym-121734"></a>

## FChaosVDGeometryBuilder::HandleNewGeometryData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 141 · prototype

```
void FChaosVDGeometryBuilder::HandleNewGeometryData(const Chaos::FConstImplicitObjectPtr & Geometry,const uint32 GeometryID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119376)

<a id="sym-121735"></a>

## FChaosVDGeometryBuilder::CreateMeshDataInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 149 · prototype

```
TSharedPtr<FChaosVDInstancedMeshData> FChaosVDGeometryBuilder::CreateMeshDataInstance(const FChaosVDParticleDataWrapper & InOwningParticleData,const TSharedRef<FChaosVDExtractedGeometryDataHandle> & InExtractedGeometryDataHandle)
```

[Разбор связанной реализации](symbols-0122.md#sym-121772)

Комментарий исходника

```
Finds or creates a Mesh component for the geometry data handle provided, and add a new instance of that geometry to it
@param InOwningParticleData Particle data from which the implicit object is from
@param InExtractedGeometryDataHandle Handle to the extracted geometry data the new component will use
```

<a id="sym-121736"></a>

## FChaosVDGeometryBuilder::UpdateMeshDataInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 158 · prototype

```
void FChaosVDGeometryBuilder::UpdateMeshDataInstance(const TSharedRef<FChaosVDInstancedMeshData> & InHandleToUpdate,EChaosVDMeshAttributesFlags MeshAttributes)
```

[Разбор связанной реализации](symbols-0122.md#sym-121773)

Комментарий исходника

```
Finds or creates a Mesh component compatible with the provided mesh data handle, and updates the handle to use that new component.
This is used when data in the handle changed and becomes no longer compatible with the mesh component in use.
@param HandleToUpdate Instance handle we need to update to a new component
@param MeshAttributes Attributes of the mesh that the new component needs to be compativle with
```

<a id="sym-121737"></a>

## FChaosVDGeometryBuilder::DestroyMeshComponent

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 165 · prototype

```
void FChaosVDGeometryBuilder::DestroyMeshComponent(UMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-0120.md#sym-119379)

Комментарий исходника

```
Destroys a Mesh component that will not longer be used.
If pooling is enabled, the component will be reset and added back to the pool
@param MeshComponent Component to Destroy
```

<a id="sym-121738"></a>

## FChaosVDGeometryBuilder::RequestMaterialUpdate

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 170 · prototype

```
void FChaosVDGeometryBuilder::RequestMaterialUpdate(UMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-0120.md#sym-119380)

Комментарий исходника

```
Enqueues a component to have its material updated based on its configuration
@param MeshComponent Component to Update
```

<a id="sym-121739"></a>

## FChaosVDGeometryBuilder::CachePreBuiltMeshes

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 174 · prototype

```
void FChaosVDGeometryBuilder::CachePreBuiltMeshes()
```

[Разбор связанной реализации](symbols-0120.md#sym-119358)

<a id="sym-121740"></a>

## FChaosVDGeometryBuilder::GetMeshComponentForNewInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 181 · prototype

```
ComponentType * FChaosVDGeometryBuilder::GetMeshComponentForNewInstance(const TSharedRef<FChaosVDExtractedGeometryDataHandle> & GeometryDataHandle,EChaosVDMeshAttributesFlags MeshAttributes)
```

[Разбор связанной реализации](symbols-0122.md#sym-121774)

Комментарий исходника

```
Gets a ptr to a fully initialized Mesh component compatible with the provided geometry handle and mesh attribute flags, ready to accept a new mesh instance
@param GeometryDataHandle Handle with the data of the geometry to be used for the new instance
@param MeshAttributes Set of flags that the mesh component needs to be compatible with
```

<a id="sym-121741"></a>

## FChaosVDGeometryBuilder::GetInstancedStaticMeshComponentCacheMap

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 186 · prototype

```
TMap<uint32,UChaosVDInstancedStaticMeshComponent * > & FChaosVDGeometryBuilder::GetInstancedStaticMeshComponentCacheMap(EChaosVDMeshAttributesFlags MeshAttributeFlags)
```

[Разбор связанной реализации](symbols-0120.md#sym-119381)

Комментарий исходника

```
Gets a reference to the correct instanced static mesh component cache that is compatible with the provided mesh attribute flags
@param MeshAttributeFlags GeometryHandle this component will render
```

<a id="sym-121742"></a>

## FChaosVDGeometryBuilder::GetAvailableInstancedStaticMeshComponent

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 195 · prototype

```
ComponentType * FChaosVDGeometryBuilder::GetAvailableInstancedStaticMeshComponent(const TSharedPtr<FChaosVDExtractedGeometryDataHandle> & InExtractedGeometryDataHandle,AActor * MeshComponentsContainerActor,EChaosVDMeshAttributesFlags MeshComponentAttributeFlags,bool & bOutIsNewComponent)
```

[Разбор связанной реализации](symbols-0122.md#sym-121770)

Комментарий исходника

```
Gets any available instanced static mesh component that is compatible with the provided mesh attributes and component type
@param InExtractedGeometryDataHandle GeometryHandle this component will render
@param MeshComponentsContainerActor Actor that will owns the mesh component
@param MeshComponentAttributeFlags Set of flags that the mesh component needs to be compatible with
@param bOutIsNewComponent True if the component we are returning is new. False if it is an existing one but that can take a new mesh instance
```

<a id="sym-121743"></a>

## FChaosVDGeometryBuilder::GetAvailableMeshComponent

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 204 · prototype

```
ComponentType * FChaosVDGeometryBuilder::GetAvailableMeshComponent(const TSharedPtr<FChaosVDExtractedGeometryDataHandle> & InExtractedGeometryDataHandle,AActor * MeshComponentsContainerActor,EChaosVDMeshAttributesFlags MeshComponentAttributeFlags,bool & bOutIsNewComponent)
```

[Разбор связанной реализации](symbols-0122.md#sym-121771)

Комментарий исходника

```
Gets any available mesh component that is compatible with the provided mesh attributes and component type
@param InExtractedGeometryDataHandle GeometryHandle this component will render
@param MeshComponentsContainerActor Actor that will owns the mesh component
@param MeshComponentAttributeFlags Set of flags that the mesh component needs to be compatible with
@param bOutIsNewComponent True if the component we are returning is new. False if it is an existing one but that can take a new mesh instance
```

<a id="sym-121744"></a>

## FChaosVDGeometryBuilder::ApplyMeshToComponentFromKey

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 211 · prototype

```
bool FChaosVDGeometryBuilder::ApplyMeshToComponentFromKey(TWeakObjectPtr<UMeshComponent> MeshComponent,const uint32 GeometryKey)
```

[Разбор связанной реализации](symbols-0120.md#sym-119382)

Комментарий исходника

```
Applies a mesh to a mesh component based on its type
@param MeshComponent Mesh component to apply the mesh to
@param GeometryKey Key to find the mesh to apply in the cache
```

<a id="sym-121745"></a>

## FChaosVDGeometryBuilder::CreateMeshGeneratorForImplicitObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 218 · prototype

```
TSharedPtr<UE::Geometry::FMeshShapeGenerator> FChaosVDGeometryBuilder::CreateMeshGeneratorForImplicitObject(const Chaos::FImplicitObject * InImplicit,float SimpleShapesComplexityFactor=1.0f)
```

[Разбор связанной реализации](symbols-0120.md#sym-119383)

Комментарий исходника

```
Creates a mesh generator for the provided Implicit object which will be used to create a Static Mesh
@param InImplicit ImplicitObject used a data source for the mesh generator
@param SimpleShapesComplexityFactor Factor used to reduce or increase the complexity (number of triangles generated) of simple shapes (Sphere/Capsule)
```

<a id="sym-121746"></a>

## FChaosVDGeometryBuilder::ImplicitObjectNeedsUnpacking

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 221 · prototype

```
bool FChaosVDGeometryBuilder::ImplicitObjectNeedsUnpacking(const Chaos::FImplicitObject * InImplicitObject) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119387)

Комментарий исходника

```
Returns true if the implicit object if of one of the types we need to unpack before generating a mesh for it
```

<a id="sym-121747"></a>

## FChaosVDGeometryBuilder::UnpackImplicitObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 227 · prototype

```
const Chaos::FImplicitObject * FChaosVDGeometryBuilder::UnpackImplicitObject(const Chaos::FImplicitObject * InImplicitObject,Chaos::FRigidTransform3 & InOutTransform) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119384)

Комментарий исходника

```
Unwraps the provided Implicit object into the object it self so a mesh can be generated from it
@param InImplicitObject Object to unwrap
@param InOutTransform Transform that was extracted from the implicit object. Might be unchanged if the implicit proved was not transformed or scaled
```

<a id="sym-121748"></a>

## FChaosVDGeometryBuilder::AdjustedTransformForImplicit

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 233 · prototype

```
void FChaosVDGeometryBuilder::AdjustedTransformForImplicit(const Chaos::FImplicitObject * InImplicit,FTransform & OutAdjustedTransform,EChaosVDGeometryTransformGeneratorFlags Options=EChaosVDGeometryTransformGeneratorFlags::None)
```

[Разбор связанной реализации](symbols-0120.md#sym-119385)

Комментарий исходника

```
Re-adjust the provided transform if needed, so it can be visualized properly with its generated mesh
@param InImplicit Source implicit object
@param OutAdjustedTransform Updated transform
```

<a id="sym-121749"></a>

## FChaosVDGeometryBuilder::ExtractGeometryDataForImplicit

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 240 · prototype

```
TSharedPtr<FChaosVDExtractedGeometryDataHandle> FChaosVDGeometryBuilder::ExtractGeometryDataForImplicit(const Chaos::FImplicitObject * InImplicitObject,const Chaos::FRigidTransform3 & InTransform)
```

[Разбор связанной реализации](symbols-0120.md#sym-119386)

Комментарий исходника

```
Extracts data from an implicit object in a format CVD can use, and starts the Mesh generation process if needed
@return Returns a handle to the generated data that can be used to access the generated mesh when ready
```

<a id="sym-121750"></a>

## FChaosVDGeometryBuilder::DispatchCreateAndCacheMeshForImplicitAsync

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 248 · prototype

```
void FChaosVDGeometryBuilder::DispatchCreateAndCacheMeshForImplicitAsync(const uint32 GeometryCacheKey,const Chaos::FImplicitObject * ImplicitObject,const int32 LODsToGenerateNum=0)
```

[Разбор связанной реализации](symbols-0120.md#sym-119394)

Комментарий исходника

```
Creates a Mesh from the provided Implicit object geometry data. This is a async operation, and the mesh will be assigned to the component once is ready
@param GeometryCacheKey Key to be used to find this geometry in the cache
@param ImplicitObject Implicit object to use a sdata source to create the static mesh
@param LODsToGenerateNum Num of LODs to Generate. Not all mesh types support this
```

<a id="sym-121751"></a>

## FChaosVDGeometryBuilder::GetGeometry

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 252 · prototype

```
const GeometryType * FChaosVDGeometryBuilder::GetGeometry(const Chaos::FImplicitObject * InImplicit,const bool bIsScaled,Chaos::FRigidTransform3 & OutTransform) const
```

[Разбор связанной реализации](symbols-0122.md#sym-121775)

Комментарий исходника

```
Process an FImplicitObject and returns de desired geometry type. Could be directly the shape or another version of the implicit
```

<a id="sym-121752"></a>

## FChaosVDGeometryBuilder::GetGeometryBasedOnPackedType

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 256 · prototype

```
const GeometryType * FChaosVDGeometryBuilder::GetGeometryBasedOnPackedType(const Chaos::FImplicitObject * InImplicitObject,Chaos::FRigidTransform3 & Transform,const Chaos::EImplicitObjectType PackedType) const
```

[Разбор связанной реализации](symbols-0122.md#sym-121776)

Комментарий исходника

```
Process an FImplicitObject and returns de desired geometry type based on the packed object flags. Could be directly the shape or another version of the implicit
```

<a id="sym-121753"></a>

## FChaosVDGeometryBuilder::GameThreadTick

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 259 · prototype

```
bool FChaosVDGeometryBuilder::GameThreadTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0120.md#sym-119388)

Комментарий исходника

```
Tick method of this Geometry builder. Used to do everything that needs to be performed in the GT, like applying the generated meshes to mesh component
```

<a id="sym-121754"></a>

## FChaosVDGeometryBuilder::AddMeshComponentWaitingForGeometry

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 266 · prototype

```
void FChaosVDGeometryBuilder::AddMeshComponentWaitingForGeometry(uint32 GeometryKey,TWeakObjectPtr<UMeshComponent> MeshComponent) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119389)

Комментарий исходника

```
Add a mesh component to the waiting list for Geometry. This needs to be called before dispatching a generation job for new Geometry
@param GeometryKey Key of the geometry that is being generated (or will be generated)
@param MeshComponent Component where the geometry needs to be applied
```

<a id="sym-121755"></a>

## FChaosVDGeometryBuilder::RemoveMeshComponentWaitingForGeometry

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 273 · prototype

```
void FChaosVDGeometryBuilder::RemoveMeshComponentWaitingForGeometry(uint32 GeometryKey,TWeakObjectPtr<UMeshComponent> MeshComponent) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119390)

Комментарий исходника

```
Add a mesh component to the waiting list for Geometry. This needs to be called before dispatching a generation job for new Geometry
@param GeometryKey Key of the geometry that is being generated (or will be generated)
@param MeshComponent Component where the geometry needs to be applied
```

<a id="sym-121756"></a>

## FChaosVDGeometryBuilder::RequestMeshForComponent

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 275 · prototype

```
void FChaosVDGeometryBuilder::RequestMeshForComponent(const TSharedRef<FChaosVDExtractedGeometryDataHandle> & SourceGeometry,UMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-0120.md#sym-119391)

<a id="sym-121757"></a>

## FChaosVDGeometryBuilder::GetMeshComponentDataPool

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 278 · function

```
FChaosVDMeshComponentPool & FChaosVDGeometryBuilder::GetMeshComponentDataPool()
```

Границы Ctags · строки 278–281

```
280 Возвращает ComponentMeshPool
```

<a id="sym-121758"></a>

## FChaosVDGeometryBuilder::UsesPreBuiltGeometry

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 286 · prototype

```
bool FChaosVDGeometryBuilder::UsesPreBuiltGeometry(Chaos::EImplicitObjectType ObjetType) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119392)

Комментарий исходника

```
Returns true if the provided Implicit object type can use a pre-built static mesh*
@param ObjetType Type to evaluate
```

<a id="sym-121759"></a>

## FChaosVDGeometryBuilder::HandleStaticMeshComponentInstanceIndexUpdated

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 289 · prototype

```
void FChaosVDGeometryBuilder::HandleStaticMeshComponentInstanceIndexUpdated(UInstancedStaticMeshComponent * InComponent,TArrayView<const FInstancedStaticMeshDelegates::FInstanceIndexUpdateData> InIndexUpdates)
```

[Разбор связанной реализации](symbols-0120.md#sym-119393)

Комментарий исходника

```
Handles any changes to the indexes of created instanced mesh components we are managing, making corrections/updates as needed
```

<a id="sym-121760"></a>

## FChaosVDGeometryBuilder::FSourceGeometryHashCache::GetAndCacheGeometryHash

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 340 · function

```
uint32 FChaosVDGeometryBuilder::FSourceGeometryHashCache::GetAndCacheGeometryHash(const Chaos::FImplicitObject * ImplicitObject)
```

AST · строки 340–359

```
342 Если (!ImplicitObject)
344   Возвращает 0
348 Объявляет — FReadScopeLock ReadLock(CacheLock);
349 Если (uint32* FoundHash = CachedGeometryHashes.Find(ImplicitObject))
351   Возвращает *FoundHash
355 Объявляет — const uint32 GeometryHash = ImplicitObject->GetTypeHash();
356 Вызывает CacheImplicitObjectHash(ImplicitObject, GeometryHash)
358 Возвращает GeometryHash
```

<a id="sym-121761"></a>

## FChaosVDGeometryBuilder::FSourceGeometryHashCache::HasGeometryInHashCache

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 364 · function

```
bool FChaosVDGeometryBuilder::FSourceGeometryHashCache::HasGeometryInHashCache(const Chaos::FImplicitObject * ImplicitObject)
```

AST · строки 364–368

```
366 Объявляет — FReadScopeLock ReadLock(CacheLock);
367 Возвращает CachedGeometryHashes.Contains(ImplicitObject)
```

<a id="sym-121762"></a>

## FChaosVDGeometryBuilder::FSourceGeometryHashCache::CacheImplicitObjectHash

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 374 · function

```
void FChaosVDGeometryBuilder::FSourceGeometryHashCache::CacheImplicitObjectHash(const Chaos::FImplicitObject * ImplicitObject,uint32 Hash)
```

AST · строки 374–383

```
376 Если (!ImplicitObject)
378   Завершает вызов без значения
381 Объявляет — FWriteScopeLock WriteLock(CacheLock);
382 Вызывает CachedGeometryHashes.Add(ImplicitObject, Hash)
```

<a id="sym-121763"></a>

## FChaosVDGeometryBuilder::FSourceGeometryHashCache::Reset

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 386 · function

```
void FChaosVDGeometryBuilder::FSourceGeometryHashCache::Reset()
```

AST · строки 386–390

```
388 Объявляет — FWriteScopeLock WriteLock(CacheLock);
389 Вызывает CachedGeometryHashes.Reset()
```

<a id="sym-121764"></a>

## FChaosVDGeometryGenerationTask::FChaosVDGeometryGenerationTask

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 407 · function

```
FChaosVDGeometryGenerationTask::FChaosVDGeometryGenerationTask(const TWeakPtr<FChaosVDGeometryBuilder> & InBuilder,const uint32 GeometryKey,const Chaos::FImplicitObject * ImplicitObject,const int32 LODsToGenerateNum)
```

AST · строки 407–415

```
409 Инициализирует — : Builder(InBuilder), ImplicitObject(ImplicitObject), GeometryKey(GeometryKey), LODsToGenerateNum(LODsToGenerateNum), bIsCanceled(false)
414 Пустое тело функции.
```

<a id="sym-121765"></a>

## FChaosVDGeometryGenerationTask::GenerateGeometry

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 417 · prototype

```
void FChaosVDGeometryGenerationTask::GenerateGeometry()
```

[Разбор связанной реализации](symbols-0120.md#sym-119395)

<a id="sym-121766"></a>

## FChaosVDGeometryGenerationTask::GetGeometryKey

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 419 · function

```
uint32 FChaosVDGeometryGenerationTask::GetGeometryKey() const
```

AST · строки 419–422

```
421 Возвращает GeometryKey
```

<a id="sym-121767"></a>

## FChaosVDGeometryGenerationTask::IsCanceled

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 424 · function

```
bool FChaosVDGeometryGenerationTask::IsCanceled()
```

AST · строки 424–424

```
424 Возвращает bIsCanceled
```

<a id="sym-121768"></a>

## FChaosVDGeometryGenerationTask::CancelTask

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 425 · function

```
void FChaosVDGeometryGenerationTask::CancelTask()
```

Выполняет присваивание bIsCanceled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 425–425

```
425 Записывает в bIsCanceled значение true
```

<a id="sym-121769"></a>

## FChaosVDGeometryBuilder::InitializeMeshComponent

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 438 · function

```
bool FChaosVDGeometryBuilder::InitializeMeshComponent(AActor * Owner,ComponentType * MeshComponent)
```

AST · строки 438–466

```
440 Если (!ensure(MeshComponent))
442   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Failed To Create mesh component | Component Is Null. ", ANSI_TO_TCHAR(__FUNCTION__))
443   Возвращает false
446 Если (Owner)
448   Вызывает Owner->AddOwnedComponent(MeshComponent)
450   Если (ensure(!MeshComponent->IsRegistered()))
452     Вызывает MeshComponent->RegisterComponent()
455   Вызывает MeshComponent->AttachToComponent(Owner->GetRootComponent(), FAttachmentTransformRules::SnapToTargetIncludingScale)
457   Записывает в MeshComponent->bSelectable значение true
459 Иначе
461   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Failed To Register Component | Owner Is Null. ", ANSI_TO_TCHAR(__FUNCTION__))
462   Возвращает false
465 Возвращает true
```

<a id="sym-121770"></a>

## FChaosVDGeometryBuilder::GetAvailableInstancedStaticMeshComponent

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 469 · function

```
ComponentType * FChaosVDGeometryBuilder::GetAvailableInstancedStaticMeshComponent(const TSharedPtr<FChaosVDExtractedGeometryDataHandle> & InExtractedGeometryDataHandle,AActor * MeshComponentsContainerActor,EChaosVDMeshAttributesFlags MeshComponentAttributeFlags,bool & bOutIsNewComponent)
```

AST · строки 469–490

```
472 Объявляет — TMap<uint32, UChaosVDInstancedStaticMeshComponent*>& InstancedMeshComponentMapToSearch = GetInstancedStaticMeshComponentCacheMap(MeshComponentAttributeFlags);
474 Если (UChaosVDInstancedStaticMeshComponent** FoundInstancedMeshComponent = InstancedMeshComponentMapToSearch.Find(InExtractedGeometryDataHandle->GetGeometryKey()))
476   Записывает в bOutIsNewComponent значение false
477   Возвращает Cast<ComponentType>(*FoundInstancedMeshComponent)
479 Иначе
482   Объявляет — ComponentType* Component = ComponentMeshPool.AcquireMeshComponent<ComponentType>(MeshComponentsContainerActor, InExtractedGeometryDataHandle->GetTypeName());
484   Записывает в bOutIsNewComponent значение true
486   Вызывает InstancedMeshComponentMapToSearch.Add(InExtractedGeometryDataHandle->GetGeometryKey(), Component)
488   Возвращает Component
```

<a id="sym-121771"></a>

## FChaosVDGeometryBuilder::GetAvailableMeshComponent

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 493 · function

```
ComponentType * FChaosVDGeometryBuilder::GetAvailableMeshComponent(const TSharedPtr<FChaosVDExtractedGeometryDataHandle> & InExtractedGeometryDataHandle,AActor * MeshComponentsContainerActor,EChaosVDMeshAttributesFlags MeshComponentAttributeFlags,bool & bOutIsNewComponent)
```

AST · строки 493–515

```
495 Объявляет — ComponentType* MeshComponent = nullptr;
496 Если (std::is_base_of_v<UInstancedStaticMeshComponent, ComponentType>)
498   Записывает в MeshComponent значение GetAvailableInstancedStaticMeshComponent<ComponentType>(InExtractedGeometryDataHandle, MeshComponentsContainerActor, MeshComponentAttributeFlags, bOutIsNewComponent)
500 Иначе
502   Записывает в MeshComponent значение ComponentMeshPool.AcquireMeshComponent<ComponentType>(MeshComponentsContainerActor, InExtractedGeometryDataHandle->GetTypeName())
503   Записывает в bOutIsNewComponent значение true
506 Если (bOutIsNewComponent)
508   Если (!InitializeMeshComponent<ComponentType>(MeshComponentsContainerActor, MeshComponent))
510     Возвращает nullptr
514 Возвращает MeshComponent
```

<a id="sym-121772"></a>

## FChaosVDGeometryBuilder::CreateMeshDataInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 518 · function

```
TSharedPtr<FChaosVDInstancedMeshData> FChaosVDGeometryBuilder::CreateMeshDataInstance(const FChaosVDParticleDataWrapper & InOwningParticleData,const TSharedRef<FChaosVDExtractedGeometryDataHandle> & InExtractedGeometryDataHandle)
```

AST · строки 518–543

```
520 Операция — static_assert(std::is_base_of_v<UChaosVDStaticMeshComponent, ComponentType> || std::is_base_of_v<UChaosVDInstancedStaticMeshComponent, ComponentType>, "CreateMeshComponentsFromImplicit Only supports CVD versions of Static MeshComponent and Instanced Static Mesh Component");
522 Объявляет — const FTransform ExtractedGeometryTransform = InExtractedGeometryDataHandle->GetRelativeTransform();
524 Объявляет — EChaosVDMeshAttributesFlags MeshComponentAttributeFlags = EChaosVDMeshAttributesFlags::None;
525 Если (HasNegativeScale(ExtractedGeometryTransform))
527   Вызывает EnumAddFlags(MeshComponentAttributeFlags, EChaosVDMeshAttributesFlags::MirroredGeometry)
530 Объявляет — TSharedPtr<FChaosVDInstancedMeshData> MeshComponentHandle;
531 Объявляет — ComponentType* Component = GetMeshComponentForNewInstance<ComponentType>(InExtractedGeometryDataHandle, MeshComponentAttributeFlags);
533 Если (IChaosVDGeometryComponent* CVDGeometryComponent = Cast<IChaosVDGeometryComponent>(Component))
535   Объявляет — constexpr bool bIsWorldSpace = true;
536   Объявляет — const FTransform OwningParticleTransform(InOwningParticleData.ParticlePositionRotation.MR, InOwningParticleData.ParticlePositionRotation.MX);
537   Записывает в MeshComponentHandle значение CVDGeometryComponent->AddMeshInstance(OwningParticleTransform, bIsWorldSpace, InExtractedGeometryDataHandle, InOwningParticleData.ParticleIndex, InOwningParticleData.SolverID)
539   Вызывает MeshComponentHandle->SetGeometryBuilder(AsWeak())
542 Возвращает MeshComponentHandle
```

<a id="sym-121773"></a>

## FChaosVDGeometryBuilder::UpdateMeshDataInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 546 · function

```
void FChaosVDGeometryBuilder::UpdateMeshDataInstance(const TSharedRef<FChaosVDInstancedMeshData> & InHandleToUpdate,EChaosVDMeshAttributesFlags MeshAttributes)
```

AST · строки 546–556

```
548 Операция — static_assert(std::is_base_of_v<UChaosVDStaticMeshComponent, ComponentType> || std::is_base_of_v<UChaosVDInstancedStaticMeshComponent, ComponentType>, "CreateMeshComponentsFromImplicit Only supports CVD versions of Static MeshComponent and Instanced Static Mesh Component");
550 Объявляет — ComponentType* Component = GetMeshComponentForNewInstance<ComponentType>(InHandleToUpdate->GetGeometryHandle(), MeshAttributes);
552 Если (IChaosVDGeometryComponent* CVDGeometryComponent = Cast<IChaosVDGeometryComponent>(Component))
554   Вызывает CVDGeometryComponent->AddExistingMeshInstance(InHandleToUpdate)
```

<a id="sym-121774"></a>

## FChaosVDGeometryBuilder::GetMeshComponentForNewInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 559 · function

```
ComponentType * FChaosVDGeometryBuilder::GetMeshComponentForNewInstance(const TSharedRef<FChaosVDExtractedGeometryDataHandle> & GeometryDataHandle,EChaosVDMeshAttributesFlags MeshAttributes)
```

AST · строки 559–593

```
561 Объявляет — AActor* MeshComponentsContainerActor = nullptr;
563 Если (const TSharedPtr<FChaosVDScene> CVDScene = SceneWeakPtr.Pin())
565   Записывает в MeshComponentsContainerActor значение CVDScene->GetMeshComponentsContainerActor()
568 Если (!MeshComponentsContainerActor)
570   Возвращает nullptr
573 Объявляет — bool bIsNew = false;
574 Объявляет — ComponentType* Component = GetAvailableMeshComponent<ComponentType>(GeometryDataHandle, MeshComponentsContainerActor, MeshAttributes, bIsNew);
576 Если (IChaosVDGeometryComponent* CVDGeometryComponent = Cast<IChaosVDGeometryComponent>(Component))
578   Если (!CVDGeometryComponent->IsMeshReady())
580     Вызывает RequestMeshForComponent(GeometryDataHandle, Component)
583   Если (bIsNew)
585     Вызывает CVDGeometryComponent->SetGeometryBuilder(AsWeak())
586     Вызывает CVDGeometryComponent->SetMeshComponentAttributeFlags(MeshAttributes)
587     Вызывает CVDGeometryComponent->Initialize()
588     Вызывает CVDGeometryComponent->OnComponentEmpty()->AddRaw(this, &FChaosVDGeometryBuilder::DestroyMeshComponent)
592 Возвращает Component
```

<a id="sym-121775"></a>

## FChaosVDGeometryBuilder::GetGeometry

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 596 · function

```
const GeometryType * FChaosVDGeometryBuilder::GetGeometry(const Chaos::FImplicitObject * InImplicitObject,const bool bIsScaled,Chaos::FRigidTransform3 & OutTransform) const
```

AST · строки 596–620

```
598 Если (bIsScaled)
600   Если (const Chaos::TImplicitObjectScaled<GeometryType, bIsInstanced>* ImplicitScaled = InImplicitObject->template GetObject<Chaos::TImplicitObjectScaled<GeometryType, bIsInstanced>>())
602     Вызывает OutTransform.SetScale3D(ImplicitScaled->GetScale())
603     Возвращает ImplicitScaled->GetUnscaledObject()->template GetObject<GeometryType>()
606 Иначе
608   Если (bIsInstanced)
610     Объявляет — const Chaos::TImplicitObjectInstanced<GeometryType>* ImplicitInstanced = InImplicitObject->template GetObject<Chaos::TImplicitObjectInstanced<GeometryType>>();
611     Возвращает ImplicitInstanced->GetInnerObject()->template GetObject<GeometryType>()
613   Иначе
615     Возвращает InImplicitObject->template GetObject<GeometryType>()
619 Возвращает nullptr
```

<a id="sym-121776"></a>

## FChaosVDGeometryBuilder::GetGeometryBasedOnPackedType

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryBuilder.h, строка 623 · function

```
const GeometryType * FChaosVDGeometryBuilder::GetGeometryBasedOnPackedType(const Chaos::FImplicitObject * InImplicitObject,Chaos::FRigidTransform3 & Transform,const Chaos::EImplicitObjectType PackedType) const
```

AST · строки 623–638

```
625 Объявляет — using namespace Chaos;
627 Объявляет — const bool bIsInstanced = IsInstanced(PackedType);
628 Объявляет — const bool bIsScaled = IsScaled(PackedType);
630 Если (bIsInstanced)
632   Возвращает GetGeometry<true,GeometryType>(InImplicitObject, bIsScaled, Transform)
634 Иначе
636   Возвращает GetGeometry<false, GeometryType>(InImplicitObject, bIsScaled, Transform)
```

<a id="sym-121777"></a>

## FChaosVDInstancedMeshData::FChaosVDInstancedMeshData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 136 · prototype

```
FChaosVDInstancedMeshData::FChaosVDInstancedMeshData(int32 InInstanceIndex,UMeshComponent * InMeshComponent,int32 InParticleID,int32 InSolverID,const TSharedRef<FChaosVDExtractedGeometryDataHandle> & InSourceGeometryHandle)
```

[Разбор связанной реализации](symbols-0120.md#sym-119396)

<a id="sym-121778"></a>

## FChaosVDInstancedMeshData::GetOwningParticleID

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 139 · function

```
int32 FChaosVDInstancedMeshData::GetOwningParticleID() const
```

AST · строки 139–142

```
141 Возвращает InstanceState.OwningParticleID
```

<a id="sym-121779"></a>

## FChaosVDInstancedMeshData::GetOwningSolverID

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 145 · function

```
int32 FChaosVDInstancedMeshData::GetOwningSolverID() const
```

AST · строки 145–148

```
147 Возвращает InstanceState.OwningSolverID
```

<a id="sym-121780"></a>

## FChaosVDInstancedMeshData::SetWorldTransform

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 153 · prototype

```
void FChaosVDInstancedMeshData::SetWorldTransform(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0120.md#sym-119397)

Комментарий исходника

```
Applies the provided world transform to the mesh instance this handle represents
@param InTransform Transform to apply
```

<a id="sym-121781"></a>

## FChaosVDInstancedMeshData::GetWorldTransform

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 156 · function

```
const FTransform & FChaosVDInstancedMeshData::GetWorldTransform() const
```

Границы Ctags · строки 156–159

```
158 Возвращает InstanceState.CurrentWorldTransform
```

<a id="sym-121782"></a>

## FChaosVDInstancedMeshData::GetGeometryHandle

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 162 · function

```
const TSharedRef<FChaosVDExtractedGeometryDataHandle> & FChaosVDInstancedMeshData::GetGeometryHandle() const
```

Границы Ctags · строки 162–165

```
164 Возвращает ExtractedGeometryHandle
```

<a id="sym-121783"></a>

## FChaosVDInstancedMeshData::SetInstanceColor

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 168 · prototype

```
void FChaosVDInstancedMeshData::SetInstanceColor(const FLinearColor & NewColor)
```

[Разбор связанной реализации](symbols-0120.md#sym-119398)

Комментарий исходника

```
Applies to the provided color to the mesh instance this handle represents
```

<a id="sym-121784"></a>

## FChaosVDInstancedMeshData::GetInstanceColor

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 171 · function

```
FLinearColor FChaosVDInstancedMeshData::GetInstanceColor() const
```

AST · строки 171–174

```
173 Возвращает InstanceState.CurrentGeometryColor
```

<a id="sym-121785"></a>

## FChaosVDInstancedMeshData::UpdateMeshComponentForCollisionData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 177 · prototype

```
void FChaosVDInstancedMeshData::UpdateMeshComponentForCollisionData(const FChaosVDShapeCollisionData & InCollisionData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119399)

Комментарий исходника

```
Applies to the provided shape collision data to the mesh instance this handle represents
```

<a id="sym-121786"></a>

## FChaosVDInstancedMeshData::GetMeshComponent

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 180 · function

```
UMeshComponent * FChaosVDInstancedMeshData::GetMeshComponent() const
```

AST · строки 180–183

```
182 Возвращает InstanceState.MeshComponent
```

<a id="sym-121787"></a>

## FChaosVDInstancedMeshData::GetMeshInstanceIndex

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 186 · function

```
int32 FChaosVDInstancedMeshData::GetMeshInstanceIndex() const
```

AST · строки 186–189

```
188 Возвращает InstanceState.MeshInstanceIndex
```

<a id="sym-121788"></a>

## FChaosVDInstancedMeshData::GetMeshComponentType

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 192 · function

```
EChaosVDMeshComponent FChaosVDInstancedMeshData::GetMeshComponentType() const
```

AST · строки 192–195

```
194 Возвращает InstanceState.MeshComponentType
```

<a id="sym-121789"></a>

## FChaosVDInstancedMeshData::SetGeometryBuilder

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 198 · function

```
void FChaosVDInstancedMeshData::SetGeometryBuilder(const TWeakPtr<FChaosVDGeometryBuilder> & InGeometryBuilder)
```

Выполняет присваивание GeometryBuilderInstance из InGeometryBuilder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в GeometryBuilderInstance значение InGeometryBuilder
```

<a id="sym-121790"></a>

## FChaosVDInstancedMeshData::GetGeometryBuilder

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 202 · function

```
TWeakPtr<FChaosVDGeometryBuilder> FChaosVDInstancedMeshData::GetGeometryBuilder()
```

AST · строки 202–205

```
204 Возвращает GeometryBuilderInstance
```

<a id="sym-121791"></a>

## FChaosVDInstancedMeshData::SetIsSelected

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 208 · prototype

```
void FChaosVDInstancedMeshData::SetIsSelected(bool bInIsSelected)
```

[Разбор связанной реализации](symbols-0120.md#sym-119401)

Комментарий исходника

```
Marks this mesh instance as selected. Used to handle Selection in Editor
```

<a id="sym-121792"></a>

## FChaosVDInstancedMeshData::SetVisibility

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 211 · prototype

```
void FChaosVDInstancedMeshData::SetVisibility(bool bInIsVisible)
```

[Разбор связанной реализации](symbols-0120.md#sym-119402)

Комментарий исходника

```
Sets the visibility of this mesh instance
```

<a id="sym-121793"></a>

## FChaosVDInstancedMeshData::GetVisibility

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 214 · function

```
bool FChaosVDInstancedMeshData::GetVisibility() const
```

AST · строки 214–217

```
216 Возвращает InstanceState.bIsVisible
```

<a id="sym-121794"></a>

## FChaosVDInstancedMeshData::SetGeometryCollisionData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 220 · prototype

```
void FChaosVDInstancedMeshData::SetGeometryCollisionData(const FChaosVDShapeCollisionData && InCollisionData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119400)

Комментарий исходника

```
Applies a new shape collision data to this mesh instance
```

<a id="sym-121795"></a>

## FChaosVDInstancedMeshData::GetGeometryCollisionData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 223 · function

```
FChaosVDShapeCollisionData & FChaosVDInstancedMeshData::GetGeometryCollisionData()
```

Границы Ctags · строки 223–226

```
225 Возвращает InstanceState.CollisionData
```

<a id="sym-121796"></a>

## FChaosVDInstancedMeshData::GetState

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 228 · function

```
FChaosVDMeshDataInstanceState & FChaosVDInstancedMeshData::GetState()
```

Границы Ctags · строки 228–231

```
230 Возвращает InstanceState
```

<a id="sym-121797"></a>

## FChaosVDInstancedMeshData::SetMeshInstanceIndex

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 237 · function

```
void FChaosVDInstancedMeshData::SetMeshInstanceIndex(int32 NewIndex)
```

Выполняет присваивание InstanceState.MeshInstanceIndex из NewIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 237–240

```
239 Записывает в InstanceState.MeshInstanceIndex значение NewIndex
```

<a id="sym-121798"></a>

## FChaosVDInstancedMeshData::IsPendingDestroy

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 243 · function

```
bool FChaosVDInstancedMeshData::IsPendingDestroy() const
```

AST · строки 243–246

```
245 Возвращает bIsPendingDestroy
```

<a id="sym-121799"></a>

## FChaosVDInstancedMeshData::MarkPendingDestroy

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 249 · function

```
void FChaosVDInstancedMeshData::MarkPendingDestroy()
```

Выполняет присваивание bIsPendingDestroy из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–252

```
251 Записывает в bIsPendingDestroy значение true
```

<a id="sym-121800"></a>

## FChaosVDInstancedMeshData::SetMeshComponent

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 257 · function

```
void FChaosVDInstancedMeshData::SetMeshComponent(UMeshComponent * NewComponent)
```

Выполняет присваивание InstanceState.MeshComponent из NewComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 257–260

```
259 Записывает в InstanceState.MeshComponent значение NewComponent
```

<a id="sym-121801"></a>

## Chaos::VD::FChaosVDImplicitObjectView::AddChild

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 284 · function

```
void Chaos::VD::FChaosVDImplicitObjectView::AddChild(TSharedPtr<FChaosVDImplicitObjectView> Child)
```

Передаёт управление Children->Add с аргументами Child. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает Children->Add(Child)
```

<a id="sym-121802"></a>

## Chaos::VD::FChaosVDImplicitObjectView::GetChildren

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 289 · function

```
TSharedPtr<TArray<TSharedPtr<FChaosVDImplicitObjectView>>> Chaos::VD::FChaosVDImplicitObjectView::GetChildren()
```

AST · строки 289–292

```
291 Возвращает Children
```

<a id="sym-121803"></a>

## Chaos::VD::FChaosVDImplicitObjectView::SetMeshData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 294 · function

```
void Chaos::VD::FChaosVDImplicitObjectView::SetMeshData(TSharedPtr<FChaosVDInstancedMeshData> InMeshData)
```

Выполняет присваивание MeshData из InMeshData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 294–297

```
296 Записывает в MeshData значение InMeshData
```

<a id="sym-121804"></a>

## Chaos::VD::FChaosVDImplicitObjectView::GetMeshData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 299 · function

```
TSharedPtr<FChaosVDInstancedMeshData> Chaos::VD::FChaosVDImplicitObjectView::GetMeshData()
```

AST · строки 299–302

```
301 Возвращает MeshData
```

<a id="sym-121805"></a>

## IChaosVDGeometryComponent::GetGeometryKey

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 336 · prototype

```
uint32 IChaosVDGeometryComponent::GetGeometryKey() const
```

Явное объявление · строки 336–336

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121806"></a>

## IChaosVDGeometryComponent::GetMeshDataInstanceHandle

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 339 · prototype

```
TSharedPtr<FChaosVDInstancedMeshData> IChaosVDGeometryComponent::GetMeshDataInstanceHandle(int32 InstanceIndex) const
```

Явное объявление · строки 339–339

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121807"></a>

## IChaosVDGeometryComponent::AddMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 350 · prototype

```
TSharedPtr<FChaosVDInstancedMeshData> IChaosVDGeometryComponent::AddMeshInstance(const FTransform InstanceTransform,bool bIsWorldSpace,const TSharedRef<FChaosVDExtractedGeometryDataHandle> & InGeometryHandle,int32 ParticleID,int32 SolverID)
```

Явное объявление · строки 350–350

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121808"></a>

## IChaosVDGeometryComponent::AddExistingMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 356 · prototype

```
void IChaosVDGeometryComponent::AddExistingMeshInstance(const TSharedRef<FChaosVDInstancedMeshData> & InMeshDataHandle)
```

Явное объявление · строки 356–356

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121809"></a>

## IChaosVDGeometryComponent::RemoveMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 368 · prototype

```
void IChaosVDGeometryComponent::RemoveMeshInstance(const TSharedRef<FChaosVDInstancedMeshData> & InHandleToRemove,ERemovalMode Mode=ERemovalMode::Deferred)
```

Явное объявление · строки 368–368

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121810"></a>

## IChaosVDGeometryComponent::IsMeshReady

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 371 · prototype

```
bool IChaosVDGeometryComponent::IsMeshReady() const
```

Явное объявление · строки 371–371

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121811"></a>

## IChaosVDGeometryComponent::SetIsMeshReady

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 374 · prototype

```
void IChaosVDGeometryComponent::SetIsMeshReady(bool bIsReady)
```

Явное объявление · строки 374–374

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121812"></a>

## IChaosVDGeometryComponent::OnMeshReady

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 377 · prototype

```
FChaosVDMeshReadyDelegate * IChaosVDGeometryComponent::OnMeshReady()
```

Явное объявление · строки 377–377

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121813"></a>

## IChaosVDGeometryComponent::OnComponentEmpty

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 380 · prototype

```
FChaosVDMeshComponentEmptyDelegate * IChaosVDGeometryComponent::OnComponentEmpty()
```

Явное объявление · строки 380–380

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121814"></a>

## IChaosVDGeometryComponent::UpdateVisibilityForInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 383 · prototype

```
void IChaosVDGeometryComponent::UpdateVisibilityForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

Явное объявление · строки 383–383

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121815"></a>

## IChaosVDGeometryComponent::UpdateSelectionStateForInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 386 · prototype

```
void IChaosVDGeometryComponent::UpdateSelectionStateForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

Явное объявление · строки 386–386

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121816"></a>

## IChaosVDGeometryComponent::UpdateColorForInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 389 · prototype

```
void IChaosVDGeometryComponent::UpdateColorForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

Явное объявление · строки 389–389

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121817"></a>

## IChaosVDGeometryComponent::UpdateWorldTransformForInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 392 · prototype

```
void IChaosVDGeometryComponent::UpdateWorldTransformForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

Явное объявление · строки 392–392

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121818"></a>

## IChaosVDGeometryComponent::SetMeshComponentAttributeFlags

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 395 · prototype

```
void IChaosVDGeometryComponent::SetMeshComponentAttributeFlags(EChaosVDMeshAttributesFlags Flags)
```

Явное объявление · строки 395–395

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121819"></a>

## IChaosVDGeometryComponent::GetMeshComponentAttributeFlags

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 398 · prototype

```
EChaosVDMeshAttributesFlags IChaosVDGeometryComponent::GetMeshComponentAttributeFlags() const
```

Явное объявление · строки 398–398

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121820"></a>

## IChaosVDGeometryComponent::Reset

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 401 · prototype

```
void IChaosVDGeometryComponent::Reset()
```

Явное объявление · строки 401–401

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121821"></a>

## IChaosVDGeometryComponent::Initialize

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 403 · prototype

```
void IChaosVDGeometryComponent::Initialize()
```

Явное объявление · строки 403–403

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121822"></a>

## IChaosVDGeometryComponent::SetGeometryBuilder

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 406 · prototype

```
void IChaosVDGeometryComponent::SetGeometryBuilder(TWeakPtr<FChaosVDGeometryBuilder> GeometryBuilder)
```

Явное объявление · строки 406–406

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121823"></a>

## IChaosVDGeometryComponent::GetMaterialType

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 408 · prototype

```
EChaosVDMaterialType IChaosVDGeometryComponent::GetMaterialType() const
```

Явное объявление · строки 408–408

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121824"></a>

## IChaosVDGeometryComponent::GetIsDestroyed

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 410 · prototype

```
bool IChaosVDGeometryComponent::GetIsDestroyed() const
```

Явное объявление · строки 410–410

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121825"></a>

## IChaosVDGeometryComponent::SetIsDestroyed

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 412 · prototype

```
void IChaosVDGeometryComponent::SetIsDestroyed(bool bNewIsDestroyed)
```

Явное объявление · строки 412–412

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-121826"></a>

## FChaosVDGeometryComponentUtils::UpdateCollisionDataFromShapeArray

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 419 · prototype

```
void FChaosVDGeometryComponentUtils::UpdateCollisionDataFromShapeArray(TArrayView<FChaosVDShapeCollisionData> InShapeArray,const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

[Разбор связанной реализации](symbols-0120.md#sym-119403)

Комментарий исходника

```
Finds and updates the Shape data using the provided array as source
```

<a id="sym-121827"></a>

## FChaosVDGeometryComponentUtils::UpdateMeshColor

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 422 · prototype

```
void FChaosVDGeometryComponentUtils::UpdateMeshColor(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle,const FChaosVDParticleDataWrapper & InParticleData,bool bIsServer)
```

[Разбор связанной реализации](symbols-0120.md#sym-119404)

Комментарий исходника

```
Calculates and updates the color used to render the mesh represented by the provided handle, based on the particle state
```

<a id="sym-121828"></a>

## FChaosVDGeometryComponentUtils::UpdateMeshVisibility

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 425 · prototype

```
void FChaosVDGeometryComponentUtils::UpdateMeshVisibility(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle,const FChaosVDParticleDataWrapper & InParticleData,bool bIsActive)
```

[Разбор связанной реализации](symbols-0120.md#sym-119405)

Комментарий исходника

```
Calculates the correct visibility state based on the particle state, and applies it to the mesh instance the provided handle represents
```

<a id="sym-121829"></a>

## FChaosVDGeometryComponentUtils::GetBaseMaterialForType

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 428 · prototype

```
UMaterialInterface * FChaosVDGeometryComponentUtils::GetBaseMaterialForType(EChaosVDMaterialType Type)
```

[Разбор связанной реализации](symbols-0120.md#sym-119409)

Комментарий исходника

```
Returns the material to use as a base to create material instances for the provided type
```

<a id="sym-121830"></a>

## FChaosVDGeometryComponentUtils::GetMaterialTypeForComponent

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 432 · prototype

```
EChaosVDMaterialType FChaosVDGeometryComponentUtils::GetMaterialTypeForComponent(EChaosVDMeshAttributesFlags MeshAttributes)
```

[Разбор связанной реализации](symbols-0122.md#sym-121834)

Комментарий исходника

```
Returns the correct material type to use based on the provided Component type and Mesh Attributes
```

<a id="sym-121831"></a>

## FChaosVDGeometryComponentUtils::GetGeometryParticleColor

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 436 · prototype

```
FLinearColor FChaosVDGeometryComponentUtils::GetGeometryParticleColor(const TSharedRef<FChaosVDExtractedGeometryDataHandle> & InGeometryHandle,const FChaosVDParticleDataWrapper & InParticleData,bool bIsServer)
```

[Разбор связанной реализации](symbols-0120.md#sym-119406)

Комментарий исходника

```
Returns the color that needs to be used to present the provided particle data based on its state and current selected options
```

<a id="sym-121832"></a>

## FChaosVDGeometryComponentUtils::GetParticleColorSettings

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 438 · prototype

```
const UChaosVDParticleVisualizationColorSettings * FChaosVDGeometryComponentUtils::GetParticleColorSettings()
```

[Разбор связанной реализации](symbols-0120.md#sym-119407)

<a id="sym-121833"></a>

## FChaosVDGeometryComponentUtils::GetParticleVisualizationSettings

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 439 · prototype

```
const UChaosVDParticleVisualizationSettings * FChaosVDGeometryComponentUtils::GetParticleVisualizationSettings()
```

[Разбор связанной реализации](symbols-0120.md#sym-119408)

<a id="sym-121834"></a>

## FChaosVDGeometryComponentUtils::GetMaterialTypeForComponent

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 446 · function

```
EChaosVDMaterialType FChaosVDGeometryComponentUtils::GetMaterialTypeForComponent(EChaosVDMeshAttributesFlags MeshAttributes)
```

AST · строки 446–457

```
448 Объявляет — constexpr bool bIsInstancedMeshComponent = std::is_base_of_v<UInstancedStaticMeshComponent, TComponent>;
449 Если (EnumHasAnyFlags(MeshAttributes, EChaosVDMeshAttributesFlags::TranslucentGeometry))
451   Возвращает bIsInstancedMeshComponent ? EChaosVDMaterialType::ISMCTranslucent : EChaosVDMaterialType::SMTranslucent
453 Иначе
455   Возвращает bIsInstancedMeshComponent ? EChaosVDMaterialType::ISMCOpaque : EChaosVDMaterialType::SMOpaque
```

<a id="sym-121835"></a>

## Chaos::VisualDebugger::SelectParticleWithGeometryInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDGeometryDataComponent.h, строка 461 · prototype

```
void Chaos::VisualDebugger::SelectParticleWithGeometryInstance(const TSharedRef<FChaosVDScene> & InScene,FChaosVDSceneParticle * Particle,const TSharedPtr<FChaosVDInstancedMeshData> & InMeshDataHandle)
```

[Разбор связанной реализации](symbols-0120.md#sym-119410)

<a id="sym-121836"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDModule.h, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosVDEditor,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Main module class for the Chaos Visual Debugger editor
```

<a id="sym-121837"></a>

## FChaosVDModule::Get

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDModule.h, строка 31 · prototype

```
FChaosVDModule & FChaosVDModule::Get()
```

[Разбор связанной реализации](symbols-0120.md#sym-119438)

<a id="sym-121838"></a>

## FChaosVDModule::StartupModule

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDModule.h, строка 34 · prototype

```
void FChaosVDModule::StartupModule()
```

[Разбор связанной реализации](symbols-0120.md#sym-119439)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-121839"></a>

## FChaosVDModule::ShutdownModule

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDModule.h, строка 35 · prototype

```
void FChaosVDModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0120.md#sym-119442)

<a id="sym-121840"></a>

## FChaosVDModule::GetTraceSessionsManager

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDModule.h, строка 38 · function

```
TSharedPtr<UE::TraceBasedDebuggers::FTraceSessionsManager> & FChaosVDModule::GetTraceSessionsManager()
```

Границы Ctags · строки 38–41

```
40 Возвращает ChaosVDTraceManager
```

<a id="sym-121841"></a>

## FChaosVDModule::GetTraceManager

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDModule.h, строка 44 · function

```
TSharedPtr<class FChaosVDTraceManager> FChaosVDModule::GetTraceManager()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 44–47

```
46 Возвращает nullptr
```

<a id="sym-121842"></a>

## FChaosVDModule::SpawnCVDTab

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDModule.h, строка 50 · prototype

```
void FChaosVDModule::SpawnCVDTab()
```

[Разбор связанной реализации](symbols-0120.md#sym-119443)

Комментарий исходника

```
Spawns a new instance of CVD
```

<a id="sym-121843"></a>

## FChaosVDModule::IsStandaloneChaosVisualDebugger

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDModule.h, строка 52 · prototype

```
bool FChaosVDModule::IsStandaloneChaosVisualDebugger()
```

[Разбор связанной реализации](symbols-0120.md#sym-119452)

<a id="sym-121844"></a>

## FChaosVDModule::ReloadInstanceUI

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDModule.h, строка 55 · prototype

```
void FChaosVDModule::ReloadInstanceUI(FGuid InstanceGUID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119453)

Комментарий исходника

```
Re-instantiates CVD's widgets without restarting the underlying CVD engine instance
```

<a id="sym-121845"></a>

## FChaosVDModule::TakePlaybackEngineStateSnapshot

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDModule.h, строка 57 · prototype

```
void FChaosVDModule::TakePlaybackEngineStateSnapshot()
```

[Разбор связанной реализации](symbols-0120.md#sym-119454)

<a id="sym-121846"></a>

## FChaosVDModule::SpawnMainTab

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDModule.h, строка 61 · prototype

```
TSharedRef<SDockTab> FChaosVDModule::SpawnMainTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0120.md#sym-119444)

<a id="sym-121847"></a>

## FChaosVDModule::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDModule.h, строка 63 · prototype

```
void FChaosVDModule::HandleTabClosed(TSharedRef<SDockTab> ClosedTab,FGuid InstanceGUID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119445)

<a id="sym-121848"></a>

## FChaosVDModule::RegisterChaosVDEngineInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDModule.h, строка 65 · prototype

```
void FChaosVDModule::RegisterChaosVDEngineInstance(const FGuid & InstanceGuid,TSharedPtr<FChaosVDEngine> Instance)
```

[Разбор связанной реализации](symbols-0120.md#sym-119447)

<a id="sym-121849"></a>

## FChaosVDModule::DeregisterChaosVDEngineInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDModule.h, строка 66 · prototype

```
void FChaosVDModule::DeregisterChaosVDEngineInstance(const FGuid & InstanceGuid)
```

[Разбор связанной реализации](symbols-0120.md#sym-119448)

<a id="sym-121850"></a>

## FChaosVDModule::RegisterChaosVDTabInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDModule.h, строка 68 · prototype

```
void FChaosVDModule::RegisterChaosVDTabInstance(const FGuid & InstanceGuid,TSharedPtr<SDockTab> Instance)
```

[Разбор связанной реализации](symbols-0120.md#sym-119449)

<a id="sym-121851"></a>

## FChaosVDModule::DeregisterChaosVDTabInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDModule.h, строка 69 · prototype

```
void FChaosVDModule::DeregisterChaosVDTabInstance(const FGuid & InstanceGuid)
```

[Разбор связанной реализации](symbols-0120.md#sym-119450)

<a id="sym-121852"></a>

## FChaosVDModule::CloseActiveInstances

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDModule.h, строка 71 · prototype

```
void FChaosVDModule::CloseActiveInstances()
```

[Разбор связанной реализации](symbols-0120.md#sym-119451)

<a id="sym-121853"></a>

## FChaosVDStandAloneObjectDetailsTab::FChaosVDStandAloneObjectDetailsTab

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDObjectDetailsTab.h, строка 27 · function

```
FChaosVDStandAloneObjectDetailsTab::FChaosVDStandAloneObjectDetailsTab(const FName & InTabID,TSharedPtr<FTabManager> InTabManager,TWeakPtr<SChaosVDMainTab> InOwningTabWidget)
```

AST · строки 27–29

```
27 Инициализирует — : FChaosVDTabSpawnerBase(InTabID, InTabManager, InOwningTabWidget)
28 Пустое тело функции.
```

<a id="sym-121854"></a>

## FChaosVDStandAloneObjectDetailsTab::GetDetailsPanel

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDObjectDetailsTab.h, строка 31 · function

```
TSharedPtr<SChaosVDDetailsView> FChaosVDStandAloneObjectDetailsTab::GetDetailsPanel()
```

AST · строки 31–34

```
33 Возвращает DetailsPanelView
```

<a id="sym-121855"></a>

## FChaosVDStandAloneObjectDetailsTab::AddUnsupportedStruct

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDObjectDetailsTab.h, строка 36 · prototype

```
void FChaosVDStandAloneObjectDetailsTab::AddUnsupportedStruct(const UStruct * Struct)
```

[Разбор связанной реализации](symbols-0120.md#sym-119455)

<a id="sym-121856"></a>

## FChaosVDStandAloneObjectDetailsTab::SetStructToInspect

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDObjectDetailsTab.h, строка 40 · prototype

```
void FChaosVDStandAloneObjectDetailsTab::SetStructToInspect(TStruct * NewStruct)
```

[Разбор связанной реализации](symbols-0122.md#sym-121862)

Комментарий исходника

```
Updates the current object this view details is viewing
```

<a id="sym-121857"></a>

## FChaosVDStandAloneObjectDetailsTab::UpdateTabLabel

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDObjectDetailsTab.h, строка 43 · prototype

```
void FChaosVDStandAloneObjectDetailsTab::UpdateTabLabel(const FText & NewLabel)
```

[Разбор связанной реализации](symbols-0120.md#sym-119458)

Комментарий исходника

```
Updates the label shown on the docked tab header
```

<a id="sym-121858"></a>

## FChaosVDStandAloneObjectDetailsTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDObjectDetailsTab.h, строка 47 · prototype

```
TSharedRef<SDockTab> FChaosVDStandAloneObjectDetailsTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0120.md#sym-119457)

<a id="sym-121859"></a>

## FChaosVDStandAloneObjectDetailsTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDObjectDetailsTab.h, строка 48 · prototype

```
void FChaosVDStandAloneObjectDetailsTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

[Разбор связанной реализации](symbols-0120.md#sym-119459)

<a id="sym-121860"></a>

## FChaosVDStandAloneObjectDetailsTab::IsSupportedStruct

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDObjectDetailsTab.h, строка 50 · prototype

```
bool FChaosVDStandAloneObjectDetailsTab::IsSupportedStruct(const TWeakObjectPtr<const UStruct> & InWeakStructPtr)
```

[Разбор связанной реализации](symbols-0120.md#sym-119456)

<a id="sym-121861"></a>

## FChaosVDStandAloneObjectDetailsTab::UpdateTreeDetailsSplit

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDObjectDetailsTab.h, строка 52 · prototype

```
void FChaosVDStandAloneObjectDetailsTab::UpdateTreeDetailsSplit(const FChaosVDSceneParticle * Particle)
```

[Разбор связанной реализации](symbols-0120.md#sym-119460)

<a id="sym-121862"></a>

## FChaosVDStandAloneObjectDetailsTab::SetStructToInspect

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDObjectDetailsTab.h, строка 65 · function

```
void FChaosVDStandAloneObjectDetailsTab::SetStructToInspect(TStruct * NewStruct)
```

Передаёт управление DetailsPanelView->SetSelectedStruct с аргументами NewStruct. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает DetailsPanelView->SetSelectedStruct(NewStruct)
```

<a id="sym-121863"></a>

## FChaosVDObjectDetailsTab::FChaosVDObjectDetailsTab

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDObjectDetailsTab.h, строка 75 · function

```
FChaosVDObjectDetailsTab::FChaosVDObjectDetailsTab(const FName & InTabID,TSharedPtr<FTabManager> InTabManager,TWeakPtr<SChaosVDMainTab> InOwningTabWidget)
```

AST · строки 75–77

```
75 Инициализирует — : FChaosVDStandAloneObjectDetailsTab(InTabID, InTabManager, InOwningTabWidget)
76 Пустое тело функции.
```

<a id="sym-121864"></a>

## FChaosVDObjectDetailsTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDObjectDetailsTab.h, строка 81 · prototype

```
TSharedRef<SDockTab> FChaosVDObjectDetailsTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0120.md#sym-119462)

<a id="sym-121865"></a>

## FChaosVDObjectDetailsTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDObjectDetailsTab.h, строка 82 · prototype

```
void FChaosVDObjectDetailsTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

[Разбор связанной реализации](symbols-0120.md#sym-119463)

<a id="sym-121866"></a>

## FChaosVDObjectDetailsTab::HandlePostSelectionChange

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDObjectDetailsTab.h, строка 84 · prototype

```
void FChaosVDObjectDetailsTab::HandlePostSelectionChange(const UTypedElementSelectionSet * ChangedSelectionSet)
```

[Разбор связанной реализации](symbols-0120.md#sym-119464)

<a id="sym-121867"></a>

## FChaosVDObjectDetailsTab::HandleActorsSelection

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDObjectDetailsTab.h, строка 86 · prototype

```
void FChaosVDObjectDetailsTab::HandleActorsSelection(TArrayView<AActor * > SelectedActors)
```

[Разбор связанной реализации](symbols-0120.md#sym-119461)

<a id="sym-121868"></a>

## FChaosVDObjectDetailsTab::HandleSolverDataSelectionChange

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDObjectDetailsTab.h, строка 88 · prototype

```
void FChaosVDObjectDetailsTab::HandleSolverDataSelectionChange(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & SelectionHandle)
```

[Разбор связанной реализации](symbols-0120.md#sym-119465)

<a id="sym-121869"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 29 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FChaosVDInitialFirstFramePlayed,TWeakPtr<FChaosVDPlaybackController>)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FChaosVDInitialFirstFramePlayed,TWeakPtr<FChaosVDPlaybackController>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-121870"></a>

## FChaosVDTrackInfo::operator ==

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 63 · prototype

```
bool FChaosVDTrackInfo::operator ==(const FChaosVDTrackInfo & Other) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119486)

<a id="sym-121871"></a>

## FChaosVDTrackInfo::AreSameTrack

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 65 · prototype

```
bool FChaosVDTrackInfo::AreSameTrack(const TSharedRef<const FChaosVDTrackInfo> & TrackA,const TSharedRef<const FChaosVDTrackInfo> & TrackB)
```

[Разбор связанной реализации](symbols-0120.md#sym-119487)

<a id="sym-121872"></a>

## FChaosVDTrackInfo::IsValidTrack

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 67 · function

```
bool FChaosVDTrackInfo::IsValidTrack() const
```

Результат определяет оператор != для левого операнда TrackID и правого операнда INDEX_NONE.

AST · строки 67–70

```
69 Возвращает TrackID != INDEX_NONE
```

<a id="sym-121873"></a>

## FChaosVDPlaybackController::FChaosVDPlaybackController

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 124 · prototype

```
FChaosVDPlaybackController::FChaosVDPlaybackController(const TWeakPtr<FChaosVDScene> & InSceneToControl)
```

[Разбор связанной реализации](symbols-0120.md#sym-119488)

<a id="sym-121874"></a>

## FChaosVDPlaybackController::Initialize

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 127 · prototype

```
void FChaosVDPlaybackController::Initialize()
```

[Разбор связанной реализации](symbols-0120.md#sym-119490)

<a id="sym-121875"></a>

## FChaosVDPlaybackController::DeInitialize

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 128 · prototype

```
void FChaosVDPlaybackController::DeInitialize()
```

[Разбор связанной реализации](symbols-0120.md#sym-119491)

<a id="sym-121876"></a>

## FChaosVDPlaybackController::LoadChaosVDRecordingFromTraceSession

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 131 · prototype

```
bool FChaosVDPlaybackController::LoadChaosVDRecordingFromTraceSession(const UE::TraceBasedDebuggers::FTraceSessionDescriptor & InSessionDescriptor)
```

[Разбор связанной реализации](symbols-0120.md#sym-119492)

Комментарий исходника

```
Loads a recording using a CVD Trace Session Descriptor
```

<a id="sym-121877"></a>

## FChaosVDPlaybackController::LoadChaosVDRecordingFromTraceSession

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 135 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FChaosVDPlaybackController::LoadChaosVDRecordingFromTraceSession(const struct FChaosVDTraceSessionDescriptor & InSessionDescriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-121878"></a>

## FChaosVDPlaybackController::UnloadCurrentRecording

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 141 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FChaosVDPlaybackController::UnloadCurrentRecording(EChaosVDUnloadRecordingFlags UnloadOptions=EChaosVDUnloadRecordingFlags::BroadcastChanges)
```

[Разбор связанной реализации](symbols-0120.md#sym-119493)

Комментарий исходника

```
Unloads the currently loaded recording
@param UnloadOptions Options flags to change the steps performed during the unload
```

<a id="sym-121879"></a>

## FChaosVDPlaybackController::IsRecordingLoaded

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 144 · function

```
bool FChaosVDPlaybackController::IsRecordingLoaded() const
```

Возвращает результат LoadedRecording.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает LoadedRecording.IsValid()
```

<a id="sym-121880"></a>

## FChaosVDPlaybackController::GetControllerScene

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 150 · function

```
TWeakPtr<FChaosVDScene> FChaosVDPlaybackController::GetControllerScene()
```

AST · строки 150–153

```
152 Возвращает SceneToControl
```

<a id="sym-121881"></a>

## FChaosVDPlaybackController::GoToTrackFrame

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 163 · prototype

```
void FChaosVDPlaybackController::GoToTrackFrame(FGuid InstigatorID,EChaosVDTrackType TrackType,int32 InTrackID,int32 FrameNumber,int32 StageNumber)
```

[Разбор связанной реализации](symbols-0120.md#sym-119501)

Комментарий исходника

```
Moves a track of the recording to the specified stage and frame numbers
@param InstigatorID ID of the system that requested the move
@param TrackType Type of the track to move
@param InTrackID ID of the track to move
@param FrameNumber Frame number to go to
@param StageNumber Stage number to go to
```

<a id="sym-121882"></a>

## FChaosVDPlaybackController::GoToTrackFrame_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 164 · prototype

```
void FChaosVDPlaybackController::GoToTrackFrame_AssumesLocked(FGuid InstigatorID,EChaosVDTrackType TrackType,int32 InTrackID,int32 FrameNumber,int32 StageNumber)
```

[Разбор связанной реализации](symbols-0120.md#sym-119502)

<a id="sym-121883"></a>

## FChaosVDPlaybackController::GoToTrackFrameAndSync

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 174 · prototype

```
void FChaosVDPlaybackController::GoToTrackFrameAndSync(FGuid InstigatorID,EChaosVDTrackType TrackType,int32 InTrackID,int32 FrameNumber,int32 StageNumber)
```

[Разбор связанной реализации](symbols-0120.md#sym-119503)

Комментарий исходника

```
Moves a track of the recording to the specified stage and frame numbers. And then syncs every other track to it
@param InstigatorID ID of the system that requested the move
@param TrackType Type of the track to move
@param InTrackID ID of the track to move
@param FrameNumber Frame number to go to
@param StageNumber Stage number to go to
```

<a id="sym-121884"></a>

## FChaosVDPlaybackController::GoToTrackFrame_AssumesLockedAndSync

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 175 · prototype

```
void FChaosVDPlaybackController::GoToTrackFrame_AssumesLockedAndSync(FGuid InstigatorID,EChaosVDTrackType TrackType,int32 InTrackID,int32 FrameNumber,int32 StageNumber)
```

[Разбор связанной реализации](symbols-0120.md#sym-119504)

<a id="sym-121885"></a>

## FChaosVDPlaybackController::GetTrackStagesNumberAtFrame_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 184 · prototype

```
int32 FChaosVDPlaybackController::GetTrackStagesNumberAtFrame_AssumesLocked(EChaosVDTrackType TrackType,int32 InTrackID,int32 FrameNumber) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119505)

Комментарий исходника

```
Gets the number of available stages in a track at the specified frame
@param TrackType Type of the track to evaluate
@param InTrackID ID of the track to evaluate
@param FrameNumber Frame number to evaluate
@return Number of available Stages
```

<a id="sym-121886"></a>

## FChaosVDPlaybackController::GetTrackStagesDataAtFrame_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 193 · prototype

```
const FChaosVDFrameStagesContainer * FChaosVDPlaybackController::GetTrackStagesDataAtFrame_AssumesLocked(EChaosVDTrackType TrackType,int32 InTrackID,int32 FrameNumber) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119506)

Комментарий исходника

```
Gets the available stages container in a track at the specified frame
@param TrackType Type of the track to evaluate
@param InTrackID ID of the track to evaluate
@param FrameNumber Frame number to evaluate
@return Ptr to the stages data container
```

<a id="sym-121887"></a>

## FChaosVDPlaybackController::GetTrackFramesNumber

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 201 · prototype

```
int32 FChaosVDPlaybackController::GetTrackFramesNumber(EChaosVDTrackType TrackType,int32 InTrackID) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119508)

Комментарий исходника

```
Gets the number of available frames for the specified track
@param TrackType Type of the track to evaluate
@param InTrackID ID of the track to evaluate
@return Number of available frames
```

<a id="sym-121888"></a>

## FChaosVDPlaybackController::GetTrackFramesNumber_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 202 · prototype

```
int32 FChaosVDPlaybackController::GetTrackFramesNumber_AssumesLocked(EChaosVDTrackType TrackType,int32 InTrackID) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119507)

<a id="sym-121889"></a>

## FChaosVDPlaybackController::GetTrackCurrentFrame

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 210 · prototype

```
int32 FChaosVDPlaybackController::GetTrackCurrentFrame(EChaosVDTrackType TrackType,int32 InTrackID) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119510)

Комментарий исходника

```
Gets the current frame number at which the specified track is at
@param TrackType Type of the track to evaluate
@param InTrackID ID of the track to evaluate
@return Current frame number for the track
```

<a id="sym-121890"></a>

## FChaosVDPlaybackController::GetTrackCurrentStage

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 218 · prototype

```
int32 FChaosVDPlaybackController::GetTrackCurrentStage(EChaosVDTrackType TrackType,int32 InTrackID) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119511)

Комментарий исходника

```
Gets the number of available frames for the specified track
@param TrackType Type of the track to evaluate
@param InTrackID ID of the track to evaluate
@return Number of available frames
```

<a id="sym-121891"></a>

## FChaosVDPlaybackController::GetTrackLastStageAtFrame

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 226 · prototype

```
int32 FChaosVDPlaybackController::GetTrackLastStageAtFrame(EChaosVDTrackType TrackType,int32 InTrackID,int32 InFrameNumber) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119512)

Комментарий исходника

```
Gets the index number of the last stage available (available stages -1)
@param TrackType Type of the track to evaluate
@param InTrackID ID of the track to evaluate
@return Number of the last stages
```

<a id="sym-121892"></a>

## FChaosVDPlaybackController::GetTrackLastStageAtFrame_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 227 · prototype

```
int32 FChaosVDPlaybackController::GetTrackLastStageAtFrame_AssumesLocked(EChaosVDTrackType TrackType,int32 InTrackID,int32 InFrameNumber) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119513)

<a id="sym-121893"></a>

## FChaosVDPlaybackController::ConvertCurrentFrameToOtherTrackFrame_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 235 · prototype

```
int32 FChaosVDPlaybackController::ConvertCurrentFrameToOtherTrackFrame_AssumesLocked(const TSharedRef<const FChaosVDTrackInfo> & InFromTrack,const TSharedRef<const FChaosVDTrackInfo> & InToTrack,EChaosVDSyncTimelinesMode TrackSyncMode=EChaosVDSyncTimelinesMode::RecordedTimestamp)
```

[Разбор связанной реализации](symbols-0120.md#sym-119509)

Комментарий исходника

```
Converts the current frame number of a track, to a frame number in other tracks space time
@param InFromTrack Track info with the current frame number we want to convert
@param InToTrack Track info we want to use to convert the frame to
@param TrackSyncMode Criteria or "mode" that should be used to sync a track frame with another
@return Converted Frame Number
```

<a id="sym-121894"></a>

## FChaosVDPlaybackController::GetAvailableTracks

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 243 · prototype

```
void FChaosVDPlaybackController::GetAvailableTracks(EChaosVDTrackType TrackType,TArray<TSharedPtr<const FChaosVDTrackInfo>> & OutTrackInfo)
```

[Разбор связанной реализации](symbols-0120.md#sym-119518)

<a id="sym-121895"></a>

## FChaosVDPlaybackController::GetMutableAvailableTracks

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 244 · prototype

```
void FChaosVDPlaybackController::GetMutableAvailableTracks(EChaosVDTrackType TrackType,TArray<TSharedPtr<FChaosVDTrackInfo>> & OutTrackInfo)
```

[Разбор связанной реализации](symbols-0120.md#sym-119519)

<a id="sym-121896"></a>

## FChaosVDPlaybackController::GetAvailableTrackInfosAtTrackFrame

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 252 · prototype

```
void FChaosVDPlaybackController::GetAvailableTrackInfosAtTrackFrame(EChaosVDTrackType TrackTypeToFind,const TSharedRef<const FChaosVDTrackInfo> & InFromTrack,TArray<TSharedPtr<const FChaosVDTrackInfo>> & OutTrackInfo)
```

[Разбор связанной реализации](symbols-0120.md#sym-119520)

Комментарий исходника

```
Gets all the ids of the tracks, of the specified type, that are available available on the loaded recording, at a specified frame
@param TrackTypeToFind Type of the tracks we are interested in
@param OutTrackInfo Array where any found track info data will be added
@param InFromTrack Ptr to the track info with the current frame to evaluate
```

<a id="sym-121897"></a>

## FChaosVDPlaybackController::GetAvailableTrackInfosAtTrackFrame_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 253 · prototype

```
void FChaosVDPlaybackController::GetAvailableTrackInfosAtTrackFrame_AssumesLocked(EChaosVDTrackType TrackTypeToFind,const TSharedRef<const FChaosVDTrackInfo> & InFromTrack,TArray<TSharedPtr<const FChaosVDTrackInfo>> & OutTrackInfo)
```

[Разбор связанной реализации](symbols-0120.md#sym-119521)

<a id="sym-121898"></a>

## FChaosVDPlaybackController::GetTrackInfo

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 261 · prototype

```
TSharedPtr<const FChaosVDTrackInfo> FChaosVDPlaybackController::GetTrackInfo(EChaosVDTrackType TrackType,int32 TrackID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119514)

Комментарий исходника

```
Gets the track info of the specified type with the specified ID
@param TrackType Type of the track to find
@param TrackID ID of the track to find
@return Ptr to the found track info data - Null if nothing was found
```

<a id="sym-121899"></a>

## FChaosVDPlaybackController::GetMutableTrackInfo

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 269 · prototype

```
TSharedPtr<FChaosVDTrackInfo> FChaosVDPlaybackController::GetMutableTrackInfo(EChaosVDTrackType TrackType,int32 TrackID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119515)

Комментарий исходника

```
Gets the track info of the specified type with the specified ID
@param TrackType Type of the track to find
@param TrackID ID of the track to find
@return Ptr to the found track info data - Null if nothing was found.
```

<a id="sym-121900"></a>

## FChaosVDPlaybackController::LockTrackInCurrentStage

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 276 · prototype

```
void FChaosVDPlaybackController::LockTrackInCurrentStage(EChaosVDTrackType TrackType,int32 TrackID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119516)

Комментарий исходника

```
Locks the stages timeline of a given track so each time you move between frames, it will automatically scrub to the locked in stage
@param TrackType Type of the track to find
@param TrackID ID of the track to find
```

<a id="sym-121901"></a>

## FChaosVDPlaybackController::UnlockTrackStage

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 283 · prototype

```
void FChaosVDPlaybackController::UnlockTrackStage(EChaosVDTrackType TrackType,int32 TrackID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119517)

Комментарий исходника

```
UnLocks the stages timeline of a given track so each time you move between frames, it will automatically scrub to the default stage
@param TrackType Type of the track to find
@param TrackID ID of the track to find
```

<a id="sym-121902"></a>

## FChaosVDPlaybackController::GetCurrentRecording

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 286 · function

```
TWeakPtr<FChaosVDRecording> FChaosVDPlaybackController::GetCurrentRecording()
```

AST · строки 286–289

```
288 Возвращает LoadedRecording
```

<a id="sym-121903"></a>

## FChaosVDPlaybackController::OnDataUpdated

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 292 · function

```
FChaosVDPlaybackControllerUpdated & FChaosVDPlaybackController::OnDataUpdated()
```

Границы Ctags · строки 292–295

```
294 Возвращает ControllerUpdatedDelegate
```

<a id="sym-121904"></a>

## FChaosVDPlaybackController::OnTrackFrameUpdated

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 298 · function

```
FChaosVDPlaybackControllerFrameUpdated & FChaosVDPlaybackController::OnTrackFrameUpdated()
```

Границы Ctags · строки 298–301

```
300 Возвращает ControllerFrameUpdatedDelegate
```

<a id="sym-121905"></a>

## FChaosVDPlaybackController::OnFirstFramePlayed

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 303 · function

```
FChaosVDInitialFirstFramePlayed & FChaosVDPlaybackController::OnFirstFramePlayed()
```

Границы Ctags · строки 303–306

```
305 Возвращает ControllerFirstFramePlayedDelegate
```

<a id="sym-121906"></a>

## FChaosVDPlaybackController::Tick

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 308 · prototype

```
bool FChaosVDPlaybackController::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0120.md#sym-119526)

<a id="sym-121907"></a>

## FChaosVDPlaybackController::IsPlayingLiveSession

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 311 · prototype

```
bool FChaosVDPlaybackController::IsPlayingLiveSession() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119528)

Комментарий исходника

```
Returns true if we are playing a live debugging session
```

<a id="sym-121908"></a>

## FChaosVDPlaybackController::HandleDisconnectedFromSession

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 314 · prototype

```
void FChaosVDPlaybackController::HandleDisconnectedFromSession()
```

[Разбор связанной реализации](symbols-0120.md#sym-119529)

Комментарий исходника

```
Updates the loaded recording state to indicate is not longer receiving live updates
```

<a id="sym-121909"></a>

## FChaosVDPlaybackController::StopPlayback

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 320 · prototype

```
void FChaosVDPlaybackController::StopPlayback(const FGuid & InstigatorGUID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119530)

Комментарий исходника

```
Stops the playback (if active)
@param InstigatorGUID ID of the system that is making the stop attempt
```

<a id="sym-121910"></a>

## FChaosVDPlaybackController::IsUsingFrameRateOverride

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 323 · function

```
bool FChaosVDPlaybackController::IsUsingFrameRateOverride() const
```

AST · строки 323–326

```
325 Возвращает bUseFrameRateOverride
```

<a id="sym-121911"></a>

## FChaosVDPlaybackController::ToggleUseFrameRateOverride

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 329 · function

```
bool FChaosVDPlaybackController::ToggleUseFrameRateOverride()
```

AST · строки 329–332

```
331 Возвращает bUseFrameRateOverride = !bUseFrameRateOverride
```

<a id="sym-121912"></a>

## FChaosVDPlaybackController::GetFrameTimeOverride

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 335 · prototype

```
float FChaosVDPlaybackController::GetFrameTimeOverride() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119532)

Комментарий исходника

```
Returns the frame rate override value, as frame time
```

<a id="sym-121913"></a>

## FChaosVDPlaybackController::GetFrameRateOverride

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 337 · prototype

```
int32 FChaosVDPlaybackController::GetFrameRateOverride() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119533)

Комментарий исходника

```
Returns the frame rate override value
```

<a id="sym-121914"></a>

## FChaosVDPlaybackController::SetFrameRateOverride

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 340 · prototype

```
void FChaosVDPlaybackController::SetFrameRateOverride(float NewFrameRateOverride)
```

[Разбор связанной реализации](symbols-0120.md#sym-119534)

Комментарий исходника

```
Sets the desired framerate override value
```

<a id="sym-121915"></a>

## FChaosVDPlaybackController::GetFrameTimeForTrack

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 349 · prototype

```
float FChaosVDPlaybackController::GetFrameTimeForTrack(EChaosVDTrackType TrackType,int32 TrackID,const TSharedRef<const FChaosVDTrackInfo> & InTrackInfo) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119536)

Комментарий исходника

```
Returns the the recorded frame time for the provided track info
@param TrackType Type of the track (Game or Solver)
@param TrackID ID of the track
@param InTrackInfo Track info structure used to identify data as what frame we are currently in
@return
```

<a id="sym-121916"></a>

## FChaosVDPlaybackController::GetFrameTimeForTrack_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 350 · prototype

```
float FChaosVDPlaybackController::GetFrameTimeForTrack_AssumesLocked(EChaosVDTrackType TrackType,int32 TrackID,const TSharedRef<const FChaosVDTrackInfo> & InTrackInfo) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119535)

<a id="sym-121917"></a>

## FChaosVDPlaybackController::UpdateTrackVisibility

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 358 · prototype

```
void FChaosVDPlaybackController::UpdateTrackVisibility(EChaosVDTrackType Type,int32 TrackID,bool bNewVisibility)
```

[Разбор связанной реализации](symbols-0120.md#sym-119537)

Комментарий исходника

```
Changes the visibility of a specific track
@param Type Type of the track (Game or Solver)
@param TrackID ID of the track
@param bNewVisibility New visibility value
```

<a id="sym-121918"></a>

## FChaosVDPlaybackController::IsTrackVisible

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 366 · prototype

```
bool FChaosVDPlaybackController::IsTrackVisible(EChaosVDTrackType Type,int32 TrackID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119538)

Комментарий исходника

```
Return the current visibility state of the specified track
@param Type Type of the track (Game or Solver)
@param TrackID ID of the track
@return true if the track is visible
```

<a id="sym-121919"></a>

## FChaosVDPlaybackController::HandleFramePlaybackControlInput

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 374 · prototype

```
void FChaosVDPlaybackController::HandleFramePlaybackControlInput(EChaosVDPlaybackButtonsID ButtonID,const TSharedRef<const FChaosVDTrackInfo> & InTrackInfoRef,FGuid Instigator)
```

[Разбор связанной реализации](symbols-0120.md#sym-119539)

Комментарий исходника

```
Handles an external playback control input (usually from the UI) for a frame
@param ButtonID ID determinig the playback action
@param InTrackInfoRef RefPtr to the track the actions should be applied to
@param Instigator ID of the system that is making the input attempt
```

<a id="sym-121920"></a>

## FChaosVDPlaybackController::HandleFrameStagePlaybackControlInput

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 382 · prototype

```
void FChaosVDPlaybackController::HandleFrameStagePlaybackControlInput(EChaosVDPlaybackButtonsID ButtonID,const TSharedRef<const FChaosVDTrackInfo> & InTrackInfoRef,FGuid Instigator)
```

[Разбор связанной реализации](symbols-0120.md#sym-119540)

Комментарий исходника

```
Handles an external playback control input (usually from the UI) for a solver stage
@param ButtonID ID determinig the playback action
@param InTrackInfoRef RefPtr to the track the actions should be applied to
@param Instigator ID of the system that is making the input attempt
```

<a id="sym-121921"></a>

## FChaosVDPlaybackController::TickPlayback

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 387 · prototype

```
void FChaosVDPlaybackController::TickPlayback(float DeltaTime)
```

[Разбор связанной реализации](symbols-0120.md#sym-119541)

Комментарий исходника

```
Advances the playback
@param DeltaTime Current Delta Time
```

<a id="sym-121922"></a>

## FChaosVDPlaybackController::GetActiveTrackInfo

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 390 · function

```
TSharedRef<FChaosVDTrackInfo> FChaosVDPlaybackController::GetActiveTrackInfo() const
```

AST · строки 390–393

```
392 Возвращает ActiveTrack
```

<a id="sym-121923"></a>

## FChaosVDPlaybackController::GetTracksByType

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 400 · prototype

```
void FChaosVDPlaybackController::GetTracksByType(EChaosVDTrackType Type,TArray<TSharedPtr<FChaosVDTrackInfo>> & OutTracks)
```

[Разбор связанной реализации](symbols-0120.md#sym-119542)

Комментарий исходника

```
Gathers all track states of the specified type
@param Type Track type (Gamne or Solver)
@param OutTracks Outs a list of matching track states
```

<a id="sym-121924"></a>

## FChaosVDPlaybackController::SyncTracks

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 408 · prototype

```
void FChaosVDPlaybackController::SyncTracks(const TSharedRef<const FChaosVDTrackInfo> & FromTrack,FGuid InstigatorID,EChaosVDSyncTimelinesMode TrackSyncMode=EChaosVDSyncTimelinesMode::RecordedTimestamp)
```

[Разбор связанной реализации](symbols-0120.md#sym-119543)

Комментарий исходника

```
Scrubs all tracks to the correct frame to be in sync with the provided track
@param FromTrack Track that every other track needs to sync to
@param InstigatorID ID of the system that is instigating the playback action
@param TrackSyncMode Sync mode determining how the sync is calculated (Timestamp, Network tick, etc)
```

<a id="sym-121925"></a>

## FChaosVDPlaybackController::SyncTracks_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 409 · prototype

```
void FChaosVDPlaybackController::SyncTracks_AssumesLocked(const TSharedRef<const FChaosVDTrackInfo> & FromTrack,FGuid InstigatorID,EChaosVDSyncTimelinesMode TrackSyncMode=EChaosVDSyncTimelinesMode::RecordedTimestamp)
```

[Разбор связанной реализации](symbols-0120.md#sym-119544)

<a id="sym-121926"></a>

## FChaosVDPlaybackController::ToggleTrackSyncEnabled

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 415 · prototype

```
void FChaosVDPlaybackController::ToggleTrackSyncEnabled(const TSharedRef<const FChaosVDTrackInfo> & InTrackInfoRef)
```

[Разбор связанной реализации](symbols-0120.md#sym-119545)

Комментарий исходника

```
Toggles the sync functionality on the provided track
@param InTrackInfoRef RefPtr to the track we want to change
```

<a id="sym-121927"></a>

## FChaosVDPlaybackController::IsPlaying

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 418 · prototype

```
bool FChaosVDPlaybackController::IsPlaying() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119546)

Комментарий исходника

```
Returns true if we are in continuous playback mode
```

<a id="sym-121928"></a>

## FChaosVDPlaybackController::IsScrubbingTimeline

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 420 · function

```
bool FChaosVDPlaybackController::IsScrubbingTimeline() const
```

AST · строки 420–423

```
422 Возвращает bIsScrubbingTimeline
```

<a id="sym-121929"></a>

## FChaosVDPlaybackController::SetScrubbingTimeline

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 425 · prototype

```
void FChaosVDPlaybackController::SetScrubbingTimeline(bool bNewIsScrubbingTimeline)
```

[Разбор связанной реализации](symbols-0120.md#sym-119547)

<a id="sym-121930"></a>

## FChaosVDPlaybackController::GetTimelineSyncMode

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 428 · function

```
EChaosVDSyncTimelinesMode FChaosVDPlaybackController::GetTimelineSyncMode() const
```

AST · строки 428–431

```
430 Возвращает CurrentSyncMode
```

<a id="sym-121931"></a>

## FChaosVDPlaybackController::GetTrackToReSyncFromOnModeChange

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 437 · prototype

```
TSharedPtr<const FChaosVDTrackInfo> FChaosVDPlaybackController::GetTrackToReSyncFromOnModeChange(EChaosVDSyncTimelinesMode SyncMode)
```

[Разбор связанной реализации](symbols-0120.md#sym-119548)

Комментарий исходника

```
Finds and returns a track instance that can be used as sync point for the new timeline mode change
@param SyncMode New timeline Sync Mode
```

<a id="sym-121932"></a>

## FChaosVDPlaybackController::GetTrackToReSyncFromOnModeChange_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 438 · prototype

```
TSharedPtr<const FChaosVDTrackInfo> FChaosVDPlaybackController::GetTrackToReSyncFromOnModeChange_AssumesLocked(EChaosVDSyncTimelinesMode SyncMode)
```

[Разбор связанной реализации](symbols-0120.md#sym-119549)

<a id="sym-121933"></a>

## FChaosVDPlaybackController::IsCompatibleWithSyncMode

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 446 · prototype

```
bool FChaosVDPlaybackController::IsCompatibleWithSyncMode(const TSharedRef<const FChaosVDTrackInfo> & InTrackRef,EChaosVDSyncTimelinesMode SyncMode)
```

[Разбор связанной реализации](symbols-0120.md#sym-119550)

Комментарий исходника

```
Checks if the provided track is compatible with a specific sync mode
@param InTrackRef Track to check against
@param SyncMode Timeline sync mode to verify if the provided track is compatible with
@return true if the provided track is compatible with the provided sync mode
```

<a id="sym-121934"></a>

## FChaosVDPlaybackController::SetTimelineSyncMode

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 449 · prototype

```
void FChaosVDPlaybackController::SetTimelineSyncMode(EChaosVDSyncTimelinesMode SyncMode)
```

[Разбор связанной реализации](symbols-0120.md#sym-119551)

Комментарий исходника

```
Sets a new sync mode to be used between tracks
```

<a id="sym-121935"></a>

## FChaosVDPlaybackController::TrySetActiveTrack

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 455 · prototype

```
void FChaosVDPlaybackController::TrySetActiveTrack(int32 SlotIndex)
```

[Разбор связанной реализации](symbols-0120.md#sym-119552)

Комментарий исходника

```
Attempts to set the track on the specified slot as active.
An active track is the track to all key shortcuts will be applied
@param SlotIndex Slot of the track we want to make active
```

<a id="sym-121936"></a>

## FChaosVDPlaybackController::TrySetActiveTrack

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 461 · prototype

```
void FChaosVDPlaybackController::TrySetActiveTrack(const TSharedRef<const FChaosVDTrackInfo> & NewActiveTrack)
```

[Разбор связанной реализации](symbols-0120.md#sym-119554)

Комментарий исходника

```
Attempts to set the provided track as active.
An active track is the track to all key shortcuts will be applied
@param NewActiveTrack Slot of the track we want to make active
```

<a id="sym-121937"></a>

## FChaosVDPlaybackController::GeneratePlaybackEngineSnapshot

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 470 · prototype

```
FChaosVDPlaybackEngineSnapshot FChaosVDPlaybackController::GeneratePlaybackEngineSnapshot()
```

[Разбор связанной реализации](symbols-0120.md#sym-119556)

Комментарий исходника

```
Creates and populates an object containing information about the state of the playback engine and scene.
This is used by functional tests to compare a known good state agains ones generated in future versions
@return Playback engine state data
@note If you change the data being added here, you need to re-generate the snapshots used by the
scene integrity playback tests in the Simulation Tests Plugin
```

<a id="sym-121938"></a>

## FChaosVDPlaybackController::BroadcastGTDataUpdate

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 477 · prototype

```
void FChaosVDPlaybackController::BroadcastGTDataUpdate(const TWeakPtr<FChaosVDPlaybackController> & InControllerWeakPtr)
```

[Разбор связанной реализации](symbols-0120.md#sym-119522)

Комментарий исходника

```
Broadcast from the game thread data in this controller was updated
@param InControllerWeakPtr A pre created weak ptr instance to this controller
```

<a id="sym-121939"></a>

## FChaosVDPlaybackController::ProcessQueuedTrackInfoUpdates

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 483 · prototype

```
void FChaosVDPlaybackController::ProcessQueuedTrackInfoUpdates(const TWeakPtr<FChaosVDPlaybackController> & InControllerWeakPtr)
```

[Разбор связанной реализации](symbols-0120.md#sym-119524)

Комментарий исходника

```
Process and broadcast from the game thread track info updates
@param InControllerWeakPtr A pre created weak ptr instance to this controller
```

<a id="sym-121940"></a>

## FChaosVDPlaybackController::UpdateSolverTracksData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 486 · prototype

```
void FChaosVDPlaybackController::UpdateSolverTracksData()
```

[Разбор связанной реализации](symbols-0120.md#sym-119558)

Комментарий исходника

```
Updates (or adds) solvers data from the loaded recording to the solver tracks
```

<a id="sym-121941"></a>

## FChaosVDPlaybackController::GoToRecordedGameFrame_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 489 · prototype

```
void FChaosVDPlaybackController::GoToRecordedGameFrame_AssumesLocked(int32 FrameNumber,FGuid InstigatorID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119500)

Комментарий исходника

```
Updates the controlled scene with the loaded data at specified game frame
```

<a id="sym-121942"></a>

## FChaosVDPlaybackController::GoToRecordedSolverStage_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 492 · prototype

```
void FChaosVDPlaybackController::GoToRecordedSolverStage_AssumesLocked(int32 InTrackID,int32 FrameNumber,int32 StageNumber,FGuid InstigatorID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119499)

Комментарий исходника

```
Updates the controlled scene with the loaded data at specified solver frame and solver Stage
```

<a id="sym-121943"></a>

## FChaosVDPlaybackController::HandleCurrentRecordingUpdated

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 495 · prototype

```
void FChaosVDPlaybackController::HandleCurrentRecordingUpdated()
```

[Разбор связанной реализации](symbols-0120.md#sym-119559)

Комментарий исходника

```
Handles any data changes on the loaded recording - Usually called during Trace analysis
```

<a id="sym-121944"></a>

## FChaosVDPlaybackController::PlayFromClosestKeyFrame_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 498 · prototype

```
void FChaosVDPlaybackController::PlayFromClosestKeyFrame_AssumesLocked(int32 InTrackID,int32 FrameNumber,FChaosVDScene & InSceneToControl)
```

[Разбор связанной реализации](symbols-0120.md#sym-119494)

Комментарий исходника

```
Finds the closest Key frame to the provided frame number, and plays all the following frames until the specified frame number (no inclusive)
```

<a id="sym-121945"></a>

## FChaosVDPlaybackController::EnqueueTrackInfoUpdate

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 501 · prototype

```
void FChaosVDPlaybackController::EnqueueTrackInfoUpdate(const TSharedRef<const FChaosVDTrackInfo> & InTrackInfo,FGuid InstigatorID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119495)

Комментарий исходника

```
Add the provided track info update to the queue. The update will be broadcast in the game thread
```

<a id="sym-121946"></a>

## FChaosVDPlaybackController::PlaySolverStageData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 503 · prototype

```
void FChaosVDPlaybackController::PlaySolverStageData(int32 TrackID,const TSharedRef<FChaosVDScene> & InSceneToControlSharedPtr,const FChaosVDSolverFrameData & InSolverFrameData,int32 StageIndex)
```

[Разбор связанной реализации](symbols-0120.md#sym-119496)

<a id="sym-121947"></a>

## FChaosVDPlaybackController::VisitAvailableTracks

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 506 · prototype

```
void FChaosVDPlaybackController::VisitAvailableTracks(const TVisitorCallback & VisitorCallback)
```

[Разбор связанной реализации](symbols-0122.md#sym-121950)

<a id="sym-121948"></a>

## FChaosVDPlaybackController::CreateTrackInfo

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 508 · prototype

```
TSharedRef<FChaosVDTrackInfo> FChaosVDPlaybackController::CreateTrackInfo(int32 SlotIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0120.md#sym-119497)

<a id="sym-121949"></a>

## FChaosVDPlaybackController::HandleGeneralSettingsUpdated

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 510 · prototype

```
void FChaosVDPlaybackController::HandleGeneralSettingsUpdated(UObject * SettingsObject)
```

[Разбор связанной реализации](symbols-0120.md#sym-119498)

<a id="sym-121950"></a>

## FChaosVDPlaybackController::VisitAvailableTracks

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackController.h, строка 569 · function

```
void FChaosVDPlaybackController::VisitAvailableTracks(const TVisitorCallback & VisitorCallback)
```

AST · строки 569–581

```
571 Перебор — for (const TPair<EChaosVDTrackType, TrackInfoByIDMap>& TracksByType : TrackInfoPerType)
573   Перебор — for (const TPair<int32, TSharedPtr<FChaosVDTrackInfo>>& TracksById : TracksByType.Value )
575     Если (!VisitorCallback(TracksById.Value))
577       Завершает вызов без значения
```

<a id="sym-121951"></a>

## FChaosVDPlaybackViewportClient::FChaosVDPlaybackViewportClient

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 20 · prototype

```
FChaosVDPlaybackViewportClient::FChaosVDPlaybackViewportClient(const TSharedPtr<FEditorModeTools> & InModeTools,const TSharedPtr<SEditorViewport> & InEditorViewportWidget)
```

[Разбор связанной реализации](symbols-0120.md#sym-119570)

<a id="sym-121952"></a>

## FChaosVDPlaybackViewportClient::ProcessClick

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 23 · prototype

```
void FChaosVDPlaybackViewportClient::ProcessClick(FSceneView & View,HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

[Разбор связанной реализации](symbols-0120.md#sym-119572)

<a id="sym-121953"></a>

## FChaosVDPlaybackViewportClient::SetScene

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 25 · prototype

```
void FChaosVDPlaybackViewportClient::SetScene(TWeakPtr<FChaosVDScene> InScene)
```

[Разбор связанной реализации](symbols-0120.md#sym-119573)

<a id="sym-121954"></a>

## FChaosVDPlaybackViewportClient::GetWorld

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 27 · function

```
UWorld * FChaosVDPlaybackViewportClient::GetWorld() const
```

AST · строки 27–30

```
29 Возвращает CVDWorld
```

<a id="sym-121955"></a>

## FChaosVDPlaybackViewportClient::Draw

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 32 · prototype

```
void FChaosVDPlaybackViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0120.md#sym-119589)

<a id="sym-121956"></a>

## FChaosVDPlaybackViewportClient::DrawCanvas

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 33 · prototype

```
void FChaosVDPlaybackViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0120.md#sym-119591)

<a id="sym-121957"></a>

## FChaosVDPlaybackViewportClient::ToggleObjectTrackingIfSelected

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 35 · prototype

```
void FChaosVDPlaybackViewportClient::ToggleObjectTrackingIfSelected()
```

[Разбор связанной реализации](symbols-0120.md#sym-119586)

<a id="sym-121958"></a>

## FChaosVDPlaybackViewportClient::IsAutoTrackingSelectedObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 37 · function

```
bool FChaosVDPlaybackViewportClient::IsAutoTrackingSelectedObject() const
```

AST · строки 37–40

```
39 Возвращает bAutoTrackSelectedObject
```

<a id="sym-121959"></a>

## FChaosVDPlaybackViewportClient::SetAutoTrackingViewDistance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 42 · prototype

```
void FChaosVDPlaybackViewportClient::SetAutoTrackingViewDistance(float NewDistance)
```

[Разбор связанной реализации](symbols-0120.md#sym-119587)

<a id="sym-121960"></a>

## FChaosVDPlaybackViewportClient::GetAutoTrackingViewDistance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 44 · function

```
float FChaosVDPlaybackViewportClient::GetAutoTrackingViewDistance() const
```

AST · строки 44–47

```
46 Возвращает TrackingViewDistance
```

<a id="sym-121961"></a>

## FChaosVDPlaybackViewportClient::GoToLocation

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 49 · prototype

```
void FChaosVDPlaybackViewportClient::GoToLocation(const FVector & InLocation)
```

[Разбор связанной реализации](symbols-0120.md#sym-119588)

<a id="sym-121962"></a>

## FChaosVDPlaybackViewportClient::UpdateObjectTracking

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 51 · prototype

```
void FChaosVDPlaybackViewportClient::UpdateObjectTracking()
```

[Разбор связанной реализации](symbols-0120.md#sym-119581)

<a id="sym-121963"></a>

## FChaosVDPlaybackViewportClient::FocusOnSelectedObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 53 · prototype

```
void FChaosVDPlaybackViewportClient::FocusOnSelectedObject()
```

[Разбор связанной реализации](symbols-0120.md#sym-119582)

<a id="sym-121964"></a>

## FChaosVDPlaybackViewportClient::GetSelectionBounds

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 55 · prototype

```
FBox FChaosVDPlaybackViewportClient::GetSelectionBounds() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119583)

<a id="sym-121965"></a>

## FChaosVDPlaybackViewportClient::UpdateMouseDelta

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 57 · prototype

```
void FChaosVDPlaybackViewportClient::UpdateMouseDelta()
```

[Разбор связанной реализации](symbols-0120.md#sym-119584)

<a id="sym-121966"></a>

## FChaosVDPlaybackViewportClient::HandleCVDSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 59 · prototype

```
void FChaosVDPlaybackViewportClient::HandleCVDSceneUpdated()
```

[Разбор связанной реализации](symbols-0120.md#sym-119585)

<a id="sym-121967"></a>

## FChaosVDPlaybackViewportClient::GetCanSelectTranslucentGeometry

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 61 · function

```
bool FChaosVDPlaybackViewportClient::GetCanSelectTranslucentGeometry() const
```

AST · строки 61–64

```
63 Возвращает bAllowTranslucentHitProxies
```

<a id="sym-121968"></a>

## FChaosVDPlaybackViewportClient::SetCanSelectTranslucentGeometry

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 66 · prototype

```
void FChaosVDPlaybackViewportClient::SetCanSelectTranslucentGeometry(bool bCanSelect)
```

[Разбор связанной реализации](symbols-0120.md#sym-119574)

<a id="sym-121969"></a>

## FChaosVDPlaybackViewportClient::ToggleCanSelectTranslucentGeometry

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 67 · prototype

```
void FChaosVDPlaybackViewportClient::ToggleCanSelectTranslucentGeometry()
```

[Разбор связанной реализации](symbols-0120.md#sym-119575)

<a id="sym-121970"></a>

## FChaosVDPlaybackViewportClient::Internal_InputKey

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 71 · prototype

```
bool FChaosVDPlaybackViewportClient::Internal_InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0120.md#sym-119576)

<a id="sym-121971"></a>

## FChaosVDPlaybackViewportClient::ExecuteVisualizationCallback

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 75 · prototype

```
void FChaosVDPlaybackViewportClient::ExecuteVisualizationCallback(const TSharedRef<SChaosVDMainTab> & InMainTabToolkitHostRef,const TSharedRef<FChaosVDScene> & SceneRef,const TFunction<void (const UActorComponent *,const TSharedRef<FComponentVisualizer> &)> & VisitorCallback)
```

[Разбор связанной реализации](symbols-0120.md#sym-119577)

<a id="sym-121972"></a>

## FChaosVDPlaybackViewportClient::HandleFocusRequest

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 78 · prototype

```
void FChaosVDPlaybackViewportClient::HandleFocusRequest(FBox BoxToFocusOn)
```

[Разбор связанной реализации](symbols-0120.md#sym-119579)

<a id="sym-121973"></a>

## FChaosVDPlaybackViewportClient::HandleActorMoving

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDPlaybackViewportClient.h, строка 79 · prototype

```
void FChaosVDPlaybackViewportClient::HandleActorMoving(AActor * MovedActor) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119580)

<a id="sym-121974"></a>

## FChaosVDScene::FChaosVDScene

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 79 · prototype

```
FChaosVDScene::FChaosVDScene()
```

[Разбор связанной реализации](symbols-0120.md#sym-119602)

<a id="sym-121975"></a>

## FChaosVDScene::Initialize

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 82 · prototype

```
void FChaosVDScene::Initialize()
```

[Разбор связанной реализации](symbols-0120.md#sym-119604)

<a id="sym-121976"></a>

## FChaosVDScene::DeInitialize

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 83 · prototype

```
void FChaosVDScene::DeInitialize()
```

[Разбор связанной реализации](symbols-0120.md#sym-119606)

<a id="sym-121977"></a>

## FChaosVDScene::AddReferencedObjects

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 85 · prototype

```
void FChaosVDScene::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0120.md#sym-119607)

<a id="sym-121978"></a>

## FChaosVDScene::GetReferencerName

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 86 · function

```
FString FChaosVDScene::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FChaosVDScene". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает TEXT("FChaosVDScene")
```

<a id="sym-121979"></a>

## FChaosVDScene::OnSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 92 · function

```
FChaosVDSceneUpdatedDelegate & FChaosVDScene::OnSceneUpdated()
```

Границы Ctags · строки 92–95

```
94 Возвращает SceneUpdatedDelegate
```

<a id="sym-121980"></a>

## FChaosVDScene::OnParticleDetailsExtraDataRequested

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 99 · function

```
FChaosVDParticleDetailsExtraDataDelegate & FChaosVDScene::OnParticleDetailsExtraDataRequested()
```

Границы Ctags · строки 99–102

```
101 Возвращает ParticleDetailsExtraDataDelegate
```

<a id="sym-121981"></a>

## FChaosVDScene::OnParticleDetailsExtraDataRefreshRequested

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 106 · function

```
FChaosVDParticleDetailsExtraDataRefreshDelegate & FChaosVDScene::OnParticleDetailsExtraDataRefreshRequested()
```

Границы Ctags · строки 106–109

```
108 Возвращает ParticleDetailsExtraDataRefreshDelegate
```

<a id="sym-121982"></a>

## FChaosVDScene::UpdateFromRecordedSolverStageData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 112 · prototype

```
void FChaosVDScene::UpdateFromRecordedSolverStageData(const int32 SolverID,const FChaosVDFrameStageData & InRecordedStepData,const FChaosVDSolverFrameData & InFrameData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119608)

Комментарий исходника

```
Updates, Adds and Remove actors to match the provided Solver Stage Data
```

<a id="sym-121983"></a>

## FChaosVDScene::HandleEnterNewGameFrame

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 121 · prototype

```
void FChaosVDScene::HandleEnterNewGameFrame(int32 FrameNumber,const TArray<int32,TInlineAllocator<16>> & AvailableSolversIds,const FChaosVDGameFrameData & InNewGameFrameData,TArray<int32,TInlineAllocator<16>> & OutRemovedSolversIds)
```

[Разбор связанной реализации](symbols-0120.md#sym-119614)

Комментарий исходника

```
Handles the Playback switching to a new Game Thread Frame
@param FrameNumber Number of the GT Frame
@param AvailableSolversIds List of Solver IDs available for this GT Frame data
@param InNewGameFrameData New Frame Data
@param OutRemovedSolversIds Out List of Solver IDs that are no longer available in this GT frame
```

<a id="sym-121984"></a>

## FChaosVDScene::HandleEnterNewSolverFrame

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 128 · prototype

```
void FChaosVDScene::HandleEnterNewSolverFrame(int32 FrameNumber,const FChaosVDSolverFrameData & InFrameData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119615)

Комментарий исходника

```
Handles the playback switching to a new solver frame
@param FrameNumber Number of the solver frame
@param InFrameData New Solver frame data
```

<a id="sym-121985"></a>

## FChaosVDScene::CleanUpScene

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 135 · prototype

```
void FChaosVDScene::CleanUpScene(EChaosVDSceneCleanUpOptions Options=EChaosVDSceneCleanUpOptions::None)
```

[Разбор связанной реализации](symbols-0120.md#sym-119616)

Комментарий исходника

```
Deletes all actors of the Scene and underlying UWorld 
@param Options Flags controlling how the cleanup is performed
```

<a id="sym-121986"></a>

## FChaosVDScene::GetUnderlyingWorld

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 138 · function

```
UWorld * FChaosVDScene::GetUnderlyingWorld() const
```

AST · строки 138–141

```
140 Возвращает PhysicsVDWorld
```

<a id="sym-121987"></a>

## FChaosVDScene::IsInitialized

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 144 · function

```
bool FChaosVDScene::IsInitialized() const
```

AST · строки 144–147

```
146 Возвращает bIsInitialized
```

<a id="sym-121988"></a>

## FChaosVDScene::GetGeometryGenerator

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 150 · function

```
TWeakPtr<FChaosVDGeometryBuilder> FChaosVDScene::GetGeometryGenerator()
```

AST · строки 150–153

```
152 Возвращает GeometryGenerator
```

<a id="sym-121989"></a>

## FChaosVDScene::GetUpdatedGeometry

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 158 · prototype

```
Chaos::FConstImplicitObjectPtr FChaosVDScene::GetUpdatedGeometry(int32 GeometryID) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119617)

Комментарий исходника

```
Returns an instance to the loaded implicit object for the provided id
@param GeometryID ID of the geometry
```

<a id="sym-121990"></a>

## FChaosVDScene::UnpackGeometry

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 160 · prototype

```
const Chaos::FImplicitObject * FChaosVDScene::UnpackGeometry(const Chaos::FImplicitObject * InImplicitObject,Chaos::FRigidTransform3 & InOutTransform) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119618)

<a id="sym-121991"></a>

## FChaosVDScene::DoesGeometryNeedUnpacking

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 161 · prototype

```
bool FChaosVDScene::DoesGeometryNeedUnpacking(const Chaos::FImplicitObject * InImplicitObject) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119619)

<a id="sym-121992"></a>

## FChaosVDScene::SetSelectedObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 164 · prototype

```
void FChaosVDScene::SetSelectedObject(UObject * SelectedObject)
```

[Разбор связанной реализации](symbols-0120.md#sym-119640)

Комментарий исходника

```
Adds an object to the selection set if it was not selected already, making it selected in practice
```

<a id="sym-121993"></a>

## FChaosVDScene::SetSelected

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 165 · prototype

```
void FChaosVDScene::SetSelected(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-0120.md#sym-119641)

<a id="sym-121994"></a>

## FChaosVDScene::IsObjectSelected

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 168 · prototype

```
bool FChaosVDScene::IsObjectSelected(const UObject * Object)
```

[Разбор связанной реализации](symbols-0120.md#sym-119642)

Комментарий исходника

```
Evaluates an object and returns true if it is selected
```

<a id="sym-121995"></a>

## FChaosVDScene::IsSelected

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 171 · prototype

```
bool FChaosVDScene::IsSelected(const FTypedElementHandle & InElementHandle) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119643)

Комментарий исходника

```
Evaluates an object and returns true if it is selected
```

<a id="sym-121996"></a>

## FChaosVDScene::GetElementSelectionSet

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 174 · function

```
UTypedElementSelectionSet * FChaosVDScene::GetElementSelectionSet() const
```

AST · строки 174–177

```
176 Возвращает SelectionSet
```

<a id="sym-121997"></a>

## FChaosVDScene::GetActorSelectionObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 179 · function

```
USelection * FChaosVDScene::GetActorSelectionObject() const
```

AST · строки 179–182

```
181 Возвращает ActorSelection
```

<a id="sym-121998"></a>

## FChaosVDScene::GetComponentsSelectionObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 184 · function

```
USelection * FChaosVDScene::GetComponentsSelectionObject() const
```

AST · строки 184–187

```
186 Возвращает ComponentSelection
```

<a id="sym-121999"></a>

## FChaosVDScene::GetObjectsSelectionObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 189 · function

```
USelection * FChaosVDScene::GetObjectsSelectionObject() const
```

AST · строки 189–192

```
191 Возвращает ObjectSelection
```

<a id="sym-122000"></a>

## FChaosVDScene::OnFocusRequest

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 195 · function

```
FChaosVDFocusRequestDelegate & FChaosVDScene::OnFocusRequest()
```

Границы Ctags · строки 195–198

```
197 Возвращает FocusRequestDelegate
```


# Записи 340001–341000

[По модулям](README.md) · [Предыдущий том](symbols-0340.md) · [Следующий том](symbols-0342.md)

<a id="sym-340001"></a>

## UE::UAF::Editor::SUAFBrowser::OnAssetSelected

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 616 · function

```
void UE::UAF::Editor::SUAFBrowser::OnAssetSelected(const FAssetData & InAssetData)
```

AST · строки 616–655

```
618 Если (UClass* AssetClass = InAssetData.GetClass())
621   Если (TSharedPtr<IUAFAssetPreview> AssetPreviewWidget = AssetPreviewWidgetWeak.Pin())
623     Если (AssetClass == AssetPreviewWidget->GetAssetPreviewType())
625       Вызывает AssetPreviewWidget->OnSameTypeAssetSelectedAsync(InAssetData)
626       Завершает вызов без значения
631   Если (TSharedPtr<FUAFAssetPreviewFactory> AssetPreviewFactory = GEditor->GetEditorSubsystem<UUAFAssetPreviewFactorySubsystem>()->GetAssetPreviewFactory(AssetClass))
633     Объявляет — TSharedPtr<IUAFAssetPreview> AssetPreview = AssetPreviewFactory->CreateAssetPreviewWidget(WeakHostingApp.Pin(), InAssetData);
634     Вызывает AssetPreviewSlot->AttachWidget( AssetPreview.ToSharedRef() )
637     Вызывает AssetPreviewSlot->SetHorizontalAlignment(HAlign_Fill)
638     Вызывает AssetPreviewSlot->SetVerticalAlignment(VAlign_Fill)
642     Записывает в AssetPreviewWidgetWeak значение AssetPreview
644   Иначе
646     Вызывает AssetPreviewSlot->AttachWidget( Construct_GetAssetPreviewNotSupportedWidget() )
649     Вызывает AssetPreviewSlot->SetHorizontalAlignment(HAlign_Center)
650     Вызывает AssetPreviewSlot->SetVerticalAlignment(VAlign_Center)
652     Записывает в AssetPreviewWidgetWeak значение nullptr
```

<a id="sym-340002"></a>

## UE::UAF::Editor::SUAFBrowser::OnAssetsDragged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 657 · function

```
void UE::UAF::Editor::SUAFBrowser::OnAssetsDragged(const TArray<FAssetData> & InAssetData)
```

AST · строки 657–665

```
660 Если (TSharedPtr<UE::Workspace::IWorkspaceEditor> HostingApp = WeakHostingApp.Pin())
662   Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->ForceDismissDrawer()
663   Вызывает HostingApp->GetTabManager()->TryDismissSidebarTab(FUAFBrowserTabSummoner::SidebarTabID)
```

<a id="sym-340003"></a>

## UE::UAF::Editor::SUAFBrowser::OnBrowserColumnVisibilityChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 667 · function

```
void UE::UAF::Editor::SUAFBrowser::OnBrowserColumnVisibilityChanged(const TArray<FString> & HiddenColumnIds)
```

AST · строки 667–682

```
669 Если (UUAFEditorUserSettings* UAFSettings = GetMutableDefault<UUAFEditorUserSettings>())
671   Если (UAFSettings->UAFBrowserHiddenColumns != HiddenColumnIds)
673     Записывает в UAFSettings->UAFBrowserHiddenColumns значение HiddenColumnIds
674     Вызывает UAFSettings->SaveConfig()
677     Вызывает SaveAssetViewSettingsDelegate.ExecuteIfBound()
679     Вызывает UAFSettings->OnBrowserHiddenColumnsChanged.Broadcast(HiddenColumnIds)
```

<a id="sym-340004"></a>

## UE::UAF::Editor::SUAFBrowser::OnExternalColumnVisibilityChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 684 · function

```
void UE::UAF::Editor::SUAFBrowser::OnExternalColumnVisibilityChanged(const TArray<FString> & HiddenColumnIds)
```

Передаёт управление LoadAssetViewSettingsDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 684–688

```
687 Вызывает LoadAssetViewSettingsDelegate.ExecuteIfBound()
```

<a id="sym-340005"></a>

## UE::UAF::Editor::SUAFBrowser::OnActiveSectionChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 690 · function

```
void UE::UAF::Editor::SUAFBrowser::OnActiveSectionChanged(const UTaggedAssetBrowserSection * NewSection)
```

AST · строки 690–703

```
692 Записывает в CurrentActiveSection значение NewSection
694 Если (AddImportButtonContainer.IsValid())
696   Вызывает AddImportButtonContainer->ClearChildren()
697   Операция — AddImportButtonContainer->AddSlot() .AutoWidth() [ BuildAddImportButtons() ]
```

<a id="sym-340006"></a>

## UE::UAF::Editor::SUAFBrowser::OnPrimaryFilterSelectionChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 705 · function

```
void UE::UAF::Editor::SUAFBrowser::OnPrimaryFilterSelectionChanged()
```

AST · строки 705–716

```
707 Если (AddImportButtonContainer.IsValid())
709   Вызывает AddImportButtonContainer->ClearChildren()
710   Операция — AddImportButtonContainer->AddSlot() .AutoWidth() [ BuildAddImportButtons() ]
```

<a id="sym-340007"></a>

## UE::UAF::Editor::SUAFBrowser::BuildAddImportButtons

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 718 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SUAFBrowser::BuildAddImportButtons()
```

AST · строки 718–751

```
720 Объявляет — TArray<UClass*> SectionClasses = GetCurrentSectionFilterClasses();
721 Объявляет — const EUAFAddButtonMode Mode = GetAddButtonMode(SectionClasses);
723 Объявляет — TSharedRef<SHorizontalBox> Box = SNew(SHorizontalBox);
725 Если (Mode != EUAFAddButtonMode::ImportOnly)
727   Операция — Box->AddSlot() .Padding(FMargin(2, 0, 6, 0)) .AutoWidth() [ SNew(SPositiveActionButton) .Text(LOCTEXT("Add", "Add")) .OnGetMenuContent(this, &SUAFBrowser::BuildAddMenu) ]
737 Если (Mode == EUAFAddButtonMode::ImportOnly || Mode == EUAFAddButtonMode::Both)
739   Операция — Box->AddSlot() .Padding(FMargin(2, 0, 6, 0)) .AutoWidth() [ SNew(SActionButton) .Text(LOCTEXT("Import", "Import")) .Icon(FAppStyle::Get().GetBrush("LevelEditor.ImportContent")) .OnClicked(this, &SUAFBrowser::OnImportButtonClicked) ]
750 Возвращает Box
```

<a id="sym-340008"></a>

## UE::UAF::Editor::SUAFBrowser::BuildAddMenu

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 753 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SUAFBrowser::BuildAddMenu()
```

AST · строки 753–762

```
756 Объявляет — UUAFBrowserMenuContext* Ctx = NewObject<UUAFBrowserMenuContext>();
757 Записывает в Ctx->WeakOwningBrowser значение SharedThis(this).ToWeakPtr()
759 Объявляет — FToolMenuContext ToolMenuContext;
760 Вызывает ToolMenuContext.AddObject(Ctx)
761 Возвращает UToolMenus::Get()->GenerateWidget(AddNewMenuName, ToolMenuContext)
```

<a id="sym-340009"></a>

## UE::UAF::Editor::SUAFBrowser::OnImportButtonClicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 764 · function

```
FReply UE::UAF::Editor::SUAFBrowser::OnImportButtonClicked()
```

AST · строки 764–770

```
766 Объявляет — const FString NewAssetPath = GetNewAssetPath();
767 Вызывает FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools") .Get().ImportAssetsWithDialog(NewAssetPath)
769 Возвращает FReply::Handled()
```

<a id="sym-340010"></a>

## UE::UAF::Editor::SUAFBrowser::GetNewAssetPath

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 772 · function

```
FString UE::UAF::Editor::SUAFBrowser::GetNewAssetPath() const
```

AST · строки 772–787

```
774 Если (TSharedPtr<UE::Workspace::IWorkspaceEditor> Editor = WeakHostingApp.Pin())
776   Если (UObject* FocusedAsset = Editor->GetFocusedAsset())
778     Возвращает FPackageName::GetLongPackagePath(FocusedAsset->GetOutermost()->GetName())
781   Если (UObject* WorkspaceAsset = Editor->GetWorkspaceAsset())
783     Возвращает FPackageName::GetLongPackagePath(WorkspaceAsset->GetOutermost()->GetName())
786 Возвращает TEXT("/Game")
```

<a id="sym-340011"></a>

## UE::UAF::Editor::SUAFBrowser::GetCurrentSectionFilterClasses

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 789 · function

```
TArray<UClass * > UE::UAF::Editor::SUAFBrowser::GetCurrentSectionFilterClasses() const
```

AST · строки 789–820

```
791 Объявляет — TArray<UClass*> Result;
793 Если (!TaggedAssetBrowser)
795   Возвращает Result
800 Объявляет — TArray<const UTaggedAssetBrowserFilterBase*> Filters = TaggedAssetBrowser->GetSelectedPrimaryFilters();
801 Если (Filters.IsEmpty())
803   Записывает в Filters значение TaggedAssetBrowser->GetAllPrimaryFilters()
806 Перебор — for (const UTaggedAssetBrowserFilterBase* Filter : Filters)
808   Если (const UTaggedAssetBrowserFilter_Class* ClassFilter = Cast<UTaggedAssetBrowserFilter_Class>(Filter))
810     Перебор — for (const TObjectPtr<UClass>& Class : ClassFilter->Classes)
812       Если (Class)
814         Вызывает Result.AddUnique(Class)
819 Возвращает Result
```

<a id="sym-340012"></a>

## UE::UAF::Editor::SUAFBrowser::GetAddButtonMode

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 822 · function

```
SUAFBrowser::EUAFAddButtonMode UE::UAF::Editor::SUAFBrowser::GetAddButtonMode(const TArray<UClass * > & SectionClasses) const
```

AST · строки 822–866

```
824 Если (SectionClasses.IsEmpty())
826   Возвращает EUAFAddButtonMode::Default
829 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
830 Объявляет — TArray<UFactory*> AllFactories = AssetTools.GetNewAssetFactories();
832 Объявляет — bool bAnyCreatable = false;
833 Объявляет — bool bAnyImportOnly = false;
835 Перебор — for (UClass* Class : SectionClasses)
838   Объявляет — const bool bHasFactory = AllFactories.ContainsByPredicate([Class](UFactory* Factory) { UClass* Supported = Factory->GetSupportedClass(); return Supported && (Supported == Class || Supported->IsChildOf(Class)); });
845   Объявляет — const bool bIsBlueprintable = !bHasFactory && FKismetEditorUtilities::CanCreateBlueprintOfClass(Class);
847   Если (bHasFactory || bIsBlueprintable)
849     Записывает в bAnyCreatable значение true
851   Иначе
853     Записывает в bAnyImportOnly значение true
857 Если (bAnyCreatable && bAnyImportOnly)
859   Возвращает EUAFAddButtonMode::Both
861 Если (bAnyCreatable)
863   Возвращает EUAFAddButtonMode::AddOnly
865 Возвращает EUAFAddButtonMode::ImportOnly
```

<a id="sym-340013"></a>

## UE::UAF::Editor::SUAFBrowser::GetAddButtonMode::__anon0cde9ec10b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 839 · function

```
UE::UAF::Editor::SUAFBrowser::GetAddButtonMode::__anon0cde9ec10b02(UFactory* Factory)
```

Лямбда AST · строки 839–842

```
838 Захват лямбды — [Class]
840 Объявляет — UClass* Supported = Factory->GetSupportedClass();
841 Возвращает Supported && (Supported == Class || Supported->IsChildOf(Class))
```

<a id="sym-340014"></a>

## UE::UAF::Editor::SUAFBrowser::CreateAssetWithNameDialog

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 868 · function

```
void UE::UAF::Editor::SUAFBrowser::CreateAssetWithNameDialog(UClass * InFactoryClass,const FText & AssetTypeName)
```

AST · строки 868–873

```
871 Объявляет — UFactory* Factory = NewObject<UFactory>(GetTransientPackage(), InFactoryClass);
872 Вызывает CreateAssetWithNameDialog(Factory, AssetTypeName)
```

<a id="sym-340015"></a>

## UE::UAF::Editor::SUAFBrowser::CreateAssetWithNameDialog

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 875 · function

```
void UE::UAF::Editor::SUAFBrowser::CreateAssetWithNameDialog(UFactory * InFactory,const FText & AssetTypeName)
```

AST · строки 875–979

```
877 Объявляет — UFactory* Factory = InFactory;
878 Объявляет — const FString NewAssetPath = GetNewAssetPath();
882 Вызывает FEditorDelegates::OnConfigureNewAssetProperties.Broadcast(Factory)
883 Если (!Factory->ConfigureProperties())
885   Завершает вызов без значения
888 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
889 Объявляет — FString DefaultName;
890 Объявляет — FString PackageName;
891 Вызывает AssetTools.CreateUniqueAssetName(NewAssetPath / Factory->GetDefaultNewAssetName(), TEXT(""), PackageName, DefaultName)
894 Объявляет — FString ChosenName = DefaultName;
895 Объявляет — bool bConfirmed = false;
898 Объявляет — TSharedRef<SWindow> DialogWindow = SNew(SWindow) .Title(LOCTEXT("EnterNewAssetNameTitle", "Enter New Asset Name")) .ClientSize(FVector2D(400.f, 110.f)) .SizingRule(ESizingRule::FixedSize) .SupportsMaximize(false) .SupportsMinimize(false);
905 Объявляет — TSharedPtr<SEditableTextBox> TextBox;
909 Объявляет — auto DoConfirm = [&]() { ChosenName = TextBox->GetText().ToString(); bConfirmed = true; DialogWindow->RequestDestroyWindow(); };
916 Вызывает DialogWindow->SetContent( SNew(SBox) .Padding(16.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 8.f) [ SAssignNew(TextBox, SEditableTextBox) .Text(FText::FromString(DefaultName)) .SelectAllTextWhenFocused(true) .OnTextCommitted(FOnTextCommitted::CreateLambda([&DoConfirm](const FText&, ETextCommit::Type CommitType) { if (CommitType == ETextCommit::OnEnter) { DoConfirm(); } })) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("CreateButton", "Create")) .OnClicked(FOnClicked::CreateLambda([&DoConfirm]() { DoConfirm(); return FReply::Handled(); })) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("CancelButton", "Cancel")) .OnClicked(FOnClicked::CreateLambda([DialogWindow]() { DialogWindow->RequestDestroyWindow(); return FReply::Handled(); })) ] ] ] )
969 Объявляет — TStrongObjectPtr<UFactory> FactoryPinned = TStrongObjectPtr<UFactory>(Factory);
970 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().GetActiveTopLevelWindow();
973 Вызывает FSlateApplication::Get().AddModalWindow(DialogWindow, ParentWindow)
975 Если (bConfirmed && !ChosenName.IsEmpty())
977   Вызывает AssetTools.CreateAsset(ChosenName, NewAssetPath, Factory->GetSupportedClass(), Factory)
```

<a id="sym-340016"></a>

## UE::UAF::Editor::SUAFBrowser::CreateAssetWithNameDialog::__anon0cde9ec10c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 910 · function

```
UE::UAF::Editor::SUAFBrowser::CreateAssetWithNameDialog::__anon0cde9ec10c02()
```

Лямбда AST · строки 910–914

```
909 Захват лямбды — [&]
911 Записывает в ChosenName значение TextBox->GetText().ToString()
912 Записывает в bConfirmed значение true
913 Вызывает DialogWindow->RequestDestroyWindow()
```

<a id="sym-340017"></a>

## UE::UAF::Editor::SUAFBrowser::CreateAssetWithNameDialog::__anon0cde9ec10d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 929 · function

```
UE::UAF::Editor::SUAFBrowser::CreateAssetWithNameDialog::__anon0cde9ec10d02(const FText&, ETextCommit::Type CommitType)
```

Лямбда AST · строки 929–934

```
928 Захват лямбды — [&DoConfirm]
930 Если (CommitType == ETextCommit::OnEnter)
932   Вызывает DoConfirm()
```

<a id="sym-340018"></a>

## UE::UAF::Editor::SUAFBrowser::CreateAssetWithNameDialog::__anon0cde9ec10e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 948 · function

```
UE::UAF::Editor::SUAFBrowser::CreateAssetWithNameDialog::__anon0cde9ec10e02()
```

Лямбда AST · строки 948–951

```
947 Захват лямбды — [&DoConfirm]
949 Вызывает DoConfirm()
950 Возвращает FReply::Handled()
```

<a id="sym-340019"></a>

## UE::UAF::Editor::SUAFBrowser::CreateAssetWithNameDialog::__anon0cde9ec10f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 959 · function

```
UE::UAF::Editor::SUAFBrowser::CreateAssetWithNameDialog::__anon0cde9ec10f02()
```

Лямбда AST · строки 959–962

```
958 Захват лямбды — [DialogWindow]
960 Вызывает DialogWindow->RequestDestroyWindow()
961 Возвращает FReply::Handled()
```

<a id="sym-340020"></a>

## UE::UAF::Editor::SUAFBrowser::PopulatePluginFilters

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 981 · function

```
void UE::UAF::Editor::SUAFBrowser::PopulatePluginFilters(FAssetPickerConfig & Config)
```

AST · строки 981–1047

```
983 Объявляет — const UUAFEditorProjectSettings* Settings = GetDefault<UUAFEditorProjectSettings>();
985 Объявляет — TSharedRef<FFrontendFilterCategory> PluginsCategory = MakeShared<FFrontendFilterCategory>( LOCTEXT("PluginsFilterCategory", "Plugins"), LOCTEXT("PluginsFilterCategoryTooltip", "Filter assets by plugin") );
990 Вызывает PluginFilters.Reset()
992 Объявляет — TSet<FName> ExcludedPlugins(Settings->ExcludedBrowserPluginFilters);
993 Объявляет — TSet<FName> AddedPluginNames;
996 Перебор — for (const TSharedRef<IPlugin>& Plugin : IPluginManager::Get().GetEnabledPluginsWithContent())
998   Если (Plugin->GetType() != EPluginType::Project)
1000     Переходит к следующей итерации — continue;
1003   Объявляет — const FName PluginFName(*Plugin->GetName());
1004   Если (ExcludedPlugins.Contains(PluginFName))
1006     Переходит к следующей итерации — continue;
1009   Объявляет — FString ContentPath = Plugin->GetMountedAssetPath();
1010   Объявляет — TSharedRef<FFrontendFilter_UAFPlugin> Filter = MakeShared<FFrontendFilter_UAFPlugin>( PluginsCategory, Plugin->GetName(), Plugin->GetFriendlyName(), MoveTemp(ContentPath) );
1017   Вызывает Config.ExtraFrontendFilters.Add(Filter)
1018   Вызывает PluginFilters.Add(Filter)
1019   Вызывает AddedPluginNames.Add(PluginFName)
1023 Перебор — for (const FName& PluginName : Settings->AdditionalBrowserPluginFilters)
1025   Если (AddedPluginNames.Contains(PluginName))
1027     Переходит к следующей итерации — continue;
1030   Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName.ToString());
1031   Если (!Plugin.IsValid() || !Plugin->CanContainContent())
1033     Переходит к следующей итерации — continue;
1036   Объявляет — FString ContentPath = FString::Printf(TEXT("/%s/"), *Plugin->GetName());
1037   Объявляет — TSharedRef<FFrontendFilter_UAFPlugin> Filter = MakeShared<FFrontendFilter_UAFPlugin>( PluginsCategory, Plugin->GetName(), Plugin->GetFriendlyName(), MoveTemp(ContentPath) );
1044   Вызывает Config.ExtraFrontendFilters.Add(Filter)
1045   Вызывает PluginFilters.Add(Filter)
```

<a id="sym-340021"></a>

## UE::UAF::Editor::SUAFBrowser::OnContentSearchTextChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 1049 · function

```
void UE::UAF::Editor::SUAFBrowser::OnContentSearchTextChanged(const FText & SearchText)
```

AST · строки 1049–1158

```
1052 Если (TSharedPtr<SWidget> FocusedWidget = FSlateApplication::Get().GetUserFocusedWidget(0))
1054   Если (FocusedWidget->GetType() != FName(TEXT("SUAFBrowserChipButton")))
1056     Записывает в WeakSearchBox значение FocusedWidget
1060 Если (!SuggestionStrip.IsValid())
1062   Завершает вызов без значения
1065 Объявляет — const FString Query = SearchText.ToString();
1066 Объявляет — TArray<TSharedRef<FFilterSuggestion>> Matches;
1068 Если (!Query.IsEmpty())
1071   Перебор — for (const TSharedRef<FFrontendFilter_UAFPlugin>& Filter : PluginFilters)
1073     Если (Filter->GetPluginName().Contains(Query, ESearchCase::IgnoreCase) || Filter->GetDisplayName().ToString().Contains(Query, ESearchCase::IgnoreCase))
1076       Объявляет — TSharedRef<FFilterSuggestion> Suggestion = MakeShared<FFilterSuggestion>();
1077       Записывает в Suggestion->DisplayName значение Filter->GetDisplayName()
1078       Записывает в Suggestion->IconName значение Filter->GetIconName()
1079       Записывает в Suggestion->Color значение Filter->GetColor()
1080       Записывает в Suggestion->Category значение SUAFBrowserFilterSuggestionStrip::CategoryPlugins
1081       Вызывает Suggestion->OnActivate.BindLambda([Filter]() { Filter->SetActive(true); })
1082       Вызывает Matches.Add(Suggestion)
1087   Объявляет — TSharedPtr<SFilterList> FilterList;
1088   Если (TaggedAssetBrowser.IsValid())
1090     Если (TSharedPtr<SAssetPicker> AssetPicker = TaggedAssetBrowser->GetAssetPicker())
1092       Записывает в FilterList значение AssetPicker->GetFilterList()
1097   Если (FilterList.IsValid())
1099     Перебор — for (const TSharedRef<FFrontendFilter>& Filter : FilterList->GetAllFrontendFilters())
1101       Объявляет — const bool bIsPluginFilter = PluginFilters.ContainsByPredicate([&Filter](const TSharedRef<FFrontendFilter_UAFPlugin>& PluginFilter) { return PluginFilter == Filter; });
1106       Если (bIsPluginFilter)
1108         Переходит к следующей итерации — continue;
1111       Если (Filter->GetName().Contains(Query, ESearchCase::IgnoreCase) || Filter->GetDisplayName().ToString().Contains(Query, ESearchCase::IgnoreCase))
1114         Объявляет — TSharedRef<FFilterSuggestion> Suggestion = MakeShared<FFilterSuggestion>();
1115         Записывает в Suggestion->DisplayName значение Filter->GetDisplayName()
1116         Записывает в Suggestion->IconName значение Filter->GetIconName()
1117         Записывает в Suggestion->Color значение Filter->GetColor()
1118         Записывает в Suggestion->Category значение SUAFBrowserFilterSuggestionStrip::CategoryMisc
1119         Объявляет — TWeakPtr<FFrontendFilter> WeakFilter = Filter;
1120         Вызывает Suggestion->OnActivate.BindLambda([WeakFilter]() { if (TSharedPtr<FFrontendFilter> PinnedFilter = WeakFilter.Pin()) { PinnedFilter->SetActive(true); } })
1127         Вызывает Matches.Add(Suggestion)
1132     Объявляет — TWeakPtr<SFilterList> WeakFilterList = FilterList;
1133     Перебор — for (const TSharedRef<FCustomClassFilterData>& ClassFilter : FilterList->GetCustomClassFilters())
1135       Если (ClassFilter->GetName().ToString().Contains(Query, ESearchCase::IgnoreCase) || ClassFilter->GetFilterName().Contains(Query, ESearchCase::IgnoreCase))
1138         Объявляет — TSharedRef<FFilterSuggestion> Suggestion = MakeShared<FFilterSuggestion>();
1139         Записывает в Suggestion->DisplayName значение ClassFilter->GetName()
1140         Записывает в Suggestion->IconName значение FName("ClassIcon.Object")
1141         Записывает в Suggestion->Color значение ClassFilter->GetColor()
1142         Записывает в Suggestion->Category значение SUAFBrowserFilterSuggestionStrip::CategoryTypes
1143         Объявляет — FTopLevelAssetPath ClassPath = ClassFilter->GetClassPathName();
1144         Вызывает Suggestion->OnActivate.BindLambda([WeakFilterList, ClassPath]() { if (TSharedPtr<SFilterList> PinnedFilterList = WeakFilterList.Pin()) { PinnedFilterList->ActivateClassFilterByPath(ClassPath); } })
1151         Вызывает Matches.Add(Suggestion)
1157 Вызывает SuggestionStrip->SetSuggestions(Matches)
```

<a id="sym-340022"></a>

## UE::UAF::Editor::SUAFBrowser::OnContentSearchTextChanged::__anon0cde9ec11002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 1081 · function

```
UE::UAF::Editor::SUAFBrowser::OnContentSearchTextChanged::__anon0cde9ec11002()
```

Лямбда AST · строки 1081–1081

```
1081 Захват лямбды — [Filter]
1081 Вызывает Filter->SetActive(true)
```

<a id="sym-340023"></a>

## UE::UAF::Editor::SUAFBrowser::OnContentSearchTextChanged::__anon0cde9ec11102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 1102 · function

```
UE::UAF::Editor::SUAFBrowser::OnContentSearchTextChanged::__anon0cde9ec11102(const TSharedRef<FFrontendFilter_UAFPlugin>& PluginFilter)
```

Лямбда AST · строки 1102–1104

```
1101 Захват лямбды — [&Filter]
1103 Возвращает PluginFilter == Filter
```

<a id="sym-340024"></a>

## UE::UAF::Editor::SUAFBrowser::OnContentSearchTextChanged::__anon0cde9ec11202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 1121 · function

```
UE::UAF::Editor::SUAFBrowser::OnContentSearchTextChanged::__anon0cde9ec11202()
```

Лямбда AST · строки 1121–1126

```
1120 Захват лямбды — [WeakFilter]
1122 Если (TSharedPtr<FFrontendFilter> PinnedFilter = WeakFilter.Pin())
1124   Вызывает PinnedFilter->SetActive(true)
```

<a id="sym-340025"></a>

## UE::UAF::Editor::SUAFBrowser::OnContentSearchTextChanged::__anon0cde9ec11302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 1145 · function

```
UE::UAF::Editor::SUAFBrowser::OnContentSearchTextChanged::__anon0cde9ec11302()
```

Лямбда AST · строки 1145–1150

```
1144 Захват лямбды — [WeakFilterList, ClassPath]
1146 Если (TSharedPtr<SFilterList> PinnedFilterList = WeakFilterList.Pin())
1148   Вызывает PinnedFilterList->ActivateClassFilterByPath(ClassPath)
```

<a id="sym-340026"></a>

## UE::UAF::Editor::SUAFBrowser::OnFilterSuggestionSelected

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 1160 · function

```
void UE::UAF::Editor::SUAFBrowser::OnFilterSuggestionSelected()
```

AST · строки 1160–1176

```
1163 Если (TaggedAssetBrowser.IsValid())
1165   Если (TSharedPtr<SAssetPicker> AssetPicker = TaggedAssetBrowser->GetAssetPicker())
1167     Вызывает AssetPicker->ClearSearchText()
1172 Если (TSharedPtr<SWidget> SearchBox = WeakSearchBox.Pin())
1174   Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox, EFocusCause::SetDirectly)
```

<a id="sym-340027"></a>

## UE::UAF::Editor::SUAFBrowser::OnPreviewKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 1178 · function

```
FReply UE::UAF::Editor::SUAFBrowser::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1178–1193

```
1182 Если (InKeyEvent.GetKey() == EKeys::Tab && !InKeyEvent.IsShiftDown())
1184   Объявляет — TSharedPtr<SWidget> FocusedWidget = FSlateApplication::Get().GetUserFocusedWidget(0);
1185   Если (SuggestionStrip.IsValid() && SuggestionStrip->HasAnySuggestions() && FocusedWidget.IsValid() && FocusedWidget == WeakSearchBox.Pin())
1188     Вызывает SuggestionStrip->FocusFirstChip()
1189     Возвращает FReply::Handled()
1192 Возвращает FReply::Unhandled()
```

<a id="sym-340028"></a>

## UE::UAF::Editor::SUAFBrowser::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 45 · function

```
UE::UAF::Editor::SUAFBrowser::SLATE_BEGIN_ARGS(SUAFBrowser)
```

AST · строки 45–46

```
46 Пустое тело функции.
```

<a id="sym-340029"></a>

## UE::UAF::Editor::SUAFBrowser::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 54 · prototype

```
void UE::UAF::Editor::SUAFBrowser::Construct(const FArguments & InArgs,const TSharedPtr<UE::Workspace::IWorkspaceEditor> & InHostingApp,ETabState::Type InTabState)
```

[Разбор связанной реализации](symbols-0340.md#sym-339980)

<a id="sym-340030"></a>

## UE::UAF::Editor::SUAFBrowser::Construct_GetMainBrowserContents

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 59 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::SUAFBrowser::Construct_GetMainBrowserContents()
```

[Разбор связанной реализации](symbols-0340.md#sym-339989)

Комментарий исходника

```
Builds the top level of the UAF Browser, including preview splitter. Contents need to be ordered dynamically based on orientation.
```

<a id="sym-340031"></a>

## UE::UAF::Editor::SUAFBrowser::Construct_GetTaggedAssetBrowser

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 62 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::SUAFBrowser::Construct_GetTaggedAssetBrowser()
```

[Разбор связанной реализации](symbols-0340.md#sym-339990)

Комментарий исходника

```
Builds the tagged asset browser part of the UAF browser. IE: Asset picker
```

<a id="sym-340032"></a>

## UE::UAF::Editor::SUAFBrowser::Construct_GetAssetPreviewWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 65 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::SUAFBrowser::Construct_GetAssetPreviewWidget()
```

[Разбор связанной реализации](symbols-0340.md#sym-339991)

Комментарий исходника

```
Builds the tagged asset preview part of the UAF browser. Ex: Viewport. In the future this may get replaced by a native content browser API.
```

<a id="sym-340033"></a>

## UE::UAF::Editor::SUAFBrowser::Construct_GetAssetPreviewNotSupportedWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 68 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::SUAFBrowser::Construct_GetAssetPreviewNotSupportedWidget()
```

[Разбор связанной реализации](symbols-0340.md#sym-339992)

Комментарий исходника

```
Builds fallack when preview not supported by type in UAF browser Preview.
```

<a id="sym-340034"></a>

## UE::UAF::Editor::SUAFBrowser::OnOverrideAssetPickerConfig

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 87 · prototype

```
void UE::UAF::Editor::SUAFBrowser::OnOverrideAssetPickerConfig(FAssetPickerConfig & Config)
```

[Разбор связанной реализации](symbols-0340.md#sym-339993)

Комментарий исходника

```
Callback to override asset picker configs for our tagged asset browser
```

<a id="sym-340035"></a>

## UE::UAF::Editor::SUAFBrowser::PopulatePluginFilters

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 90 · prototype

```
void UE::UAF::Editor::SUAFBrowser::PopulatePluginFilters(FAssetPickerConfig & Config)
```

[Разбор связанной реализации](symbols-0341.md#sym-340020)

Комментарий исходника

```
Populates Config.ExtraFrontendFilters with plugin-based filters discovered from project settings and IPluginManager.
```

<a id="sym-340036"></a>

## UE::UAF::Editor::SUAFBrowser::OnContentSearchTextChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 93 · prototype

```
void UE::UAF::Editor::SUAFBrowser::OnContentSearchTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0341.md#sym-340021)

Комментарий исходника

```
Called when the content area search box text changes; updates the suggestion strip.
```

<a id="sym-340037"></a>

## UE::UAF::Editor::SUAFBrowser::OnFilterSuggestionSelected

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 96 · prototype

```
void UE::UAF::Editor::SUAFBrowser::OnFilterSuggestionSelected()
```

[Разбор связанной реализации](symbols-0341.md#sym-340026)

Комментарий исходника

```
Called when any suggestion chip is clicked; returns keyboard focus to the search box.
```

<a id="sym-340038"></a>

## UE::UAF::Editor::SUAFBrowser::OnExtendAssetPickerTopBar

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 99 · prototype

```
void UE::UAF::Editor::SUAFBrowser::OnExtendAssetPickerTopBar(TSharedRef<SHorizontalBox> InAssetPickerTopBar)
```

[Разбор связанной реализации](symbols-0340.md#sym-339995)

Комментарий исходника

```
Callback to customize top bar of our asset browser. To add layout control buttons.
```

<a id="sym-340039"></a>

## UE::UAF::Editor::SUAFBrowser::OnExtendAssetPickerTopBar_GetDrawerDockButton

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 102 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::SUAFBrowser::OnExtendAssetPickerTopBar_GetDrawerDockButton()
```

[Разбор связанной реализации](symbols-0340.md#sym-339996)

Комментарий исходника

```
Builds button for docking the UAF Browser. This just unhides the in-layout browser tab.
```

<a id="sym-340040"></a>

## UE::UAF::Editor::SUAFBrowser::OnExtendAssetPickerTopBar_GetToggleSwapHotkeyButton

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 105 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::SUAFBrowser::OnExtendAssetPickerTopBar_GetToggleSwapHotkeyButton()
```

[Разбор связанной реализации](symbols-0340.md#sym-339997)

Комментарий исходника

```
Builds button for swapping hotkey behavior (sidebar to statusbar).
```

<a id="sym-340041"></a>

## UE::UAF::Editor::SUAFBrowser::OnSwapHotkeyButtonClicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 108 · prototype

```
FReply UE::UAF::Editor::SUAFBrowser::OnSwapHotkeyButtonClicked()
```

[Разбор связанной реализации](symbols-0340.md#sym-339999)

Комментарий исходника

```
Callback for when swap hotkey is pressed. Changes hotkey behavior in project settings & hides all drawers.
```

<a id="sym-340042"></a>

## UE::UAF::Editor::SUAFBrowser::OnDockDrawerButtonClicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 111 · prototype

```
FReply UE::UAF::Editor::SUAFBrowser::OnDockDrawerButtonClicked()
```

[Разбор связанной реализации](symbols-0340.md#sym-340000)

Комментарий исходника

```
Callback for when dock to drawer button is pressed. Hides all drawers and invokes docked browser tab.
```

<a id="sym-340043"></a>

## UE::UAF::Editor::SUAFBrowser::OnActiveSectionChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 114 · prototype

```
void UE::UAF::Editor::SUAFBrowser::OnActiveSectionChanged(const UTaggedAssetBrowserSection * NewSection)
```

[Разбор связанной реализации](symbols-0341.md#sym-340005)

Комментарий исходника

```
Callback for when the active tagged asset browser section changes. Rebuilds add/import buttons.
```

<a id="sym-340044"></a>

## UE::UAF::Editor::SUAFBrowser::OnPrimaryFilterSelectionChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 117 · prototype

```
void UE::UAF::Editor::SUAFBrowser::OnPrimaryFilterSelectionChanged()
```

[Разбор связанной реализации](symbols-0341.md#sym-340006)

Комментарий исходника

```
Callback for when the primary filter tree selection changes. Rebuilds add/import buttons.
```

<a id="sym-340045"></a>

## UE::UAF::Editor::SUAFBrowser::BuildAddImportButtons

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 120 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::SUAFBrowser::BuildAddImportButtons()
```

[Разбор связанной реализации](symbols-0341.md#sym-340007)

Комментарий исходника

```
Builds the add/import button(s) appropriate for the current active section.
```

<a id="sym-340046"></a>

## UE::UAF::Editor::SUAFBrowser::BuildAddMenu

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 123 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::SUAFBrowser::BuildAddMenu()
```

[Разбор связанной реализации](symbols-0341.md#sym-340008)

Комментарий исходника

```
Generates the add menu widget for the per-instance ToolMenu.
```

<a id="sym-340047"></a>

## UE::UAF::Editor::SUAFBrowser::CreateAssetWithNameDialog

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 126 · prototype

```
void UE::UAF::Editor::SUAFBrowser::CreateAssetWithNameDialog(UClass * InFactoryClass,const FText & AssetTypeName)
```

[Разбор связанной реализации](symbols-0341.md#sym-340014)

Комментарий исходника

```
Shows a modal dialog to name the new asset, then creates it if confirmed.
```

<a id="sym-340048"></a>

## UE::UAF::Editor::SUAFBrowser::CreateAssetWithNameDialog

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 129 · prototype

```
void UE::UAF::Editor::SUAFBrowser::CreateAssetWithNameDialog(UFactory * InFactory,const FText & AssetTypeName)
```

[Разбор связанной реализации](symbols-0341.md#sym-340015)

Комментарий исходника

```
Overload that accepts a pre-configured factory (e.g. UBlueprintFactory with ParentClass already set).
```

<a id="sym-340049"></a>

## UE::UAF::Editor::SUAFBrowser::OnImportButtonClicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 132 · prototype

```
FReply UE::UAF::Editor::SUAFBrowser::OnImportButtonClicked()
```

[Разбор связанной реализации](symbols-0341.md#sym-340009)

Комментарий исходника

```
Opens the OS import dialog targeting the current asset folder.
```

<a id="sym-340050"></a>

## UE::UAF::Editor::SUAFBrowser::GetNewAssetPath

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 135 · prototype

```
FString UE::UAF::Editor::SUAFBrowser::GetNewAssetPath() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340010)

Комментарий исходника

```
Returns the package folder path to use for asset creation/import.
```

<a id="sym-340051"></a>

## UE::UAF::Editor::SUAFBrowser::GetCurrentSectionFilterClasses

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 138 · prototype

```
TArray<UClass * > UE::UAF::Editor::SUAFBrowser::GetCurrentSectionFilterClasses() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340011)

Комментарий исходника

```
Collects UClass pointers from the currently selected primary filter items in the tagged asset browser.
```

<a id="sym-340052"></a>

## UE::UAF::Editor::SUAFBrowser::GetAddButtonMode

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 141 · prototype

```
EUAFAddButtonMode UE::UAF::Editor::SUAFBrowser::GetAddButtonMode(const TArray<UClass * > & SectionClasses) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340012)

Комментарий исходника

```
Determines which button(s) to show based on which section classes have creatable factories.
```

<a id="sym-340053"></a>

## UE::UAF::Editor::SUAFBrowser::OnPreviewKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 146 · prototype

```
FReply UE::UAF::Editor::SUAFBrowser::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0341.md#sym-340027)

Комментарий исходника

```
Intercepts Tab from the search box to redirect focus to the first suggestion chip.
```

<a id="sym-340054"></a>

## UE::UAF::Editor::SUAFBrowser::OnAssetSelected

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 149 · prototype

```
void UE::UAF::Editor::SUAFBrowser::OnAssetSelected(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0341.md#sym-340001)

Комментарий исходника

```
Callback for when an asset is selected.
```

<a id="sym-340055"></a>

## UE::UAF::Editor::SUAFBrowser::OnAssetsDragged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 152 · prototype

```
void UE::UAF::Editor::SUAFBrowser::OnAssetsDragged(const TArray<FAssetData> & InAssetData)
```

[Разбор связанной реализации](symbols-0341.md#sym-340002)

Комментарий исходника

```
Callback for when assets are dragged
```

<a id="sym-340056"></a>

## UE::UAF::Editor::SUAFBrowser::OnExternalColumnVisibilityChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 155 · prototype

```
void UE::UAF::Editor::SUAFBrowser::OnExternalColumnVisibilityChanged(const TArray<FString> & HiddenColumnIds)
```

[Разбор связанной реализации](symbols-0341.md#sym-340004)

Комментарий исходника

```
Callback to sync settings changes across UAF Browser instances
```

<a id="sym-340057"></a>

## UE::UAF::Editor::SUAFBrowser::OnBrowserColumnVisibilityChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.h, строка 158 · prototype

```
void UE::UAF::Editor::SUAFBrowser::OnBrowserColumnVisibilityChanged(const TArray<FString> & HiddenColumnIds)
```

[Разбор связанной реализации](symbols-0341.md#sym-340003)

Комментарий исходника

```
Callback to write column visibility changes to .ini & UAF settings
```

<a id="sym-340058"></a>

## SUAFBrowserChipButton::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.cpp, строка 28 · function

```
SUAFBrowserChipButton::SLATE_BEGIN_ARGS(SUAFBrowserChipButton)
```

AST · строки 28–31

```
29 Инициализирует — : _ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) , _ContentPadding(FMargin(6.f, 2.f))
31 Пустое тело функции.
```

<a id="sym-340059"></a>

## SUAFBrowserChipButton::SLATE_STYLE_ARGUMENT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.cpp, строка 32 · function

```
SUAFBrowserChipButton::SLATE_STYLE_ARGUMENT(FButtonStyle,ButtonStyle)
```

Границы Ctags · строки 32–43

```
41 Записывает в bHovered значение true
42 Вызывает SButton::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-340060"></a>

## SUAFBrowserChipButton::OnMouseLeave

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.cpp, строка 45 · function

```
void SUAFBrowserChipButton::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 45–49

```
47 Записывает в bHovered значение false
48 Вызывает SButton::OnMouseLeave(MouseEvent)
```

<a id="sym-340061"></a>

## SUAFBrowserChipButton::ShouldAppearHovered

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.cpp, строка 52 · function

```
bool SUAFBrowserChipButton::ShouldAppearHovered() const
```

AST · строки 52–55

```
54 Возвращает bHovered || HasKeyboardFocus()
```

<a id="sym-340062"></a>

## SUAFBrowserChipButton::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.cpp, строка 57 · function

```
void SUAFBrowserChipButton::Construct(const FArguments & InArgs)
```

AST · строки 57–73

```
59 Вызывает SButton::Construct( SButton::FArguments() .ButtonStyle(InArgs._ButtonStyle) .ContentPadding(InArgs._ContentPadding) .ToolTipText(InArgs._ToolTipText) .OnClicked(InArgs._OnClicked) [ InArgs._Content.Widget ] )
70 Записывает в bHovered значение false
72 Вызывает SetHover(TAttribute<bool>::CreateSP(this, &SUAFBrowserChipButton::ShouldAppearHovered))
```

<a id="sym-340063"></a>

## SUAFBrowserFilterSuggestionStrip::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.cpp, строка 98 · function

```
void SUAFBrowserFilterSuggestionStrip::Construct(const FArguments & InArgs)
```

AST · строки 98–132

```
100 Записывает в OnFilterSuggestionSelectedDelegate значение InArgs._OnFilterSuggestionSelected
102 Операция — ChildSlot [ SNew(SVerticalBox) // Hint text shown above the rows whenever the strip is visible + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(4.f, 2.f, 4.f, 0.f)) [ SAssignNew(HintTextWidget, STextBlock) .Text(LOCTEXT("KeyboardHint", "Tab to select filter")) .TextStyle(FAppStyle::Get(), "SmallText") .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] // Row container — rows are added/removed dynamically in SetSuggestions() + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .Padding(FMargin(4.f, 2.f)) [ SAssignNew(RowsContainer, SVerticalBox) ] ] ]
131 Вызывает SetVisibility(EVisibility::Collapsed)
```

<a id="sym-340064"></a>

## SUAFBrowserFilterSuggestionStrip::SetSuggestions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.cpp, строка 138 · function

```
void SUAFBrowserFilterSuggestionStrip::SetSuggestions(const TArray<TSharedRef<FFilterSuggestion>> & Suggestions)
```

AST · строки 138–234

```
140 Вызывает RowsContainer->ClearChildren()
141 Вызывает ActiveRows.Reset()
143 Если (HintTextWidget.IsValid())
145   Вызывает HintTextWidget->SetText(LOCTEXT("KeyboardHint", "Tab to select filter"))
148 Если (Suggestions.IsEmpty())
150   Вызывает SetVisibility(EVisibility::Collapsed)
151   Завершает вызов без значения
156 Объявляет — TArray<FName> OrderedKeys = DefaultCategoryOrder;
157 Перебор — for (const TSharedRef<FFilterSuggestion>& Suggestion : Suggestions)
159   Вызывает OrderedKeys.AddUnique(Suggestion->Category)
162 Перебор — for (const FName& CategoryKey : OrderedKeys)
165   Объявляет — TArray<TSharedRef<FFilterSuggestion>> CategorySuggestions;
166   Перебор — for (const TSharedRef<FFilterSuggestion>& Suggestion : Suggestions)
168     Если (Suggestion->Category == CategoryKey)
170       Вызывает CategorySuggestions.Add(Suggestion)
173   Если (CategorySuggestions.IsEmpty())
175     Переходит к следующей итерации — continue;
179   Объявляет — FFilterSuggestionRow& NewRow = ActiveRows.AddDefaulted_GetRef();
180   Записывает в NewRow.CategoryKey значение CategoryKey
181   Перебор — for (const TSharedRef<FFilterSuggestion>& Suggestion : CategorySuggestions)
183     Вызывает NewRow.ChipWidgets.Add(BuildChipWidget(Suggestion))
187   Объявляет — TSharedPtr<SHorizontalBox> ChipsBox = SNew(SHorizontalBox);
189   Операция — RowsContainer->AddSlot() .AutoHeight() .Padding(FMargin(0.f, 1.f)) [ SNew(SHorizontalBox) // Row label (FName string doubles as display text) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 6.f, 0.f)) [ SNew(STextBlock) .Text(FText::FromName(CategoryKey)) .TextStyle(FAppStyle::Get(), "SmallText") .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] // Horizontally-scrolling chip area + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SScrollBox) .Orientation(Orient_Horizontal) .ScrollBarVisibility(EVisibility::Collapsed) + SScrollBox::Slot() [ SAssignNew(ChipsBox, SHorizontalBox) ] ] ]
222   Перебор — for (const TSharedRef<SWidget>& ChipWidget : NewRow.ChipWidgets)
224     Операция — ChipsBox->AddSlot() .AutoWidth() .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) [ ChipWidget ]
233 Вызывает SetVisibility(EVisibility::Visible)
```

<a id="sym-340065"></a>

## SUAFBrowserFilterSuggestionStrip::HasAnySuggestions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.cpp, строка 236 · function

```
bool SUAFBrowserFilterSuggestionStrip::HasAnySuggestions() const
```

AST · строки 236–239

```
238 Возвращает !ActiveRows.IsEmpty()
```

<a id="sym-340066"></a>

## SUAFBrowserFilterSuggestionStrip::FocusFirstChip

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.cpp, строка 241 · function

```
void SUAFBrowserFilterSuggestionStrip::FocusFirstChip()
```

AST · строки 241–251

```
243 Если (!ActiveRows.IsEmpty() && !ActiveRows[0].ChipWidgets.IsEmpty())
245   Если (HintTextWidget.IsValid())
247     Вызывает HintTextWidget->SetText(LOCTEXT("KeyboardNavHint", "[ Enter ] Apply  \u00b7  [\u2190][\u2192] Navigate  \u00b7  [ \u2191 ][ \u2193 ] Row"))
249   Вызывает FSlateApplication::Get().SetKeyboardFocus(ActiveRows[0].ChipWidgets[0])
```

<a id="sym-340067"></a>

## SUAFBrowserFilterSuggestionStrip::OnPreviewKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.cpp, строка 257 · function

```
FReply SUAFBrowserFilterSuggestionStrip::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 257–318

```
259 Объявляет — TSharedPtr<SWidget> FocusedWidget = FSlateApplication::Get().GetUserFocusedWidget(0);
262 Объявляет — int32 FocusedRowIndex = INDEX_NONE;
263 Объявляет — int32 FocusedChipIndex = INDEX_NONE;
265 Цикл — for (int32 RowIndex = 0; RowIndex < ActiveRows.Num() && FocusedRowIndex == INDEX_NONE; ++RowIndex)
267   Цикл — for (int32 ChipIndex = 0; ChipIndex < ActiveRows[RowIndex].ChipWidgets.Num(); ++ChipIndex)
269     Если (ActiveRows[RowIndex].ChipWidgets[ChipIndex] == FocusedWidget)
271       Записывает в FocusedRowIndex значение RowIndex
272       Записывает в FocusedChipIndex значение ChipIndex
273       Выходит из ближайшего цикла или switch — break;
278 Если (FocusedRowIndex == INDEX_NONE)
280   Возвращает FReply::Unhandled()
283 Объявляет — const FKey PressedKey = InKeyEvent.GetKey();
284 Объявляет — const TArray<TSharedRef<SWidget>>& CurrentRowChips = ActiveRows[FocusedRowIndex].ChipWidgets;
286 Если (PressedKey == EKeys::Left)
288   Если (FocusedChipIndex > 0)
290     Вызывает FSlateApplication::Get().SetKeyboardFocus(CurrentRowChips[FocusedChipIndex - 1])
292   Возвращает FReply::Handled()
294 Иначе
294   Если (PressedKey == EKeys::Right)
296     Если (FocusedChipIndex + 1 < CurrentRowChips.Num())
298       Вызывает FSlateApplication::Get().SetKeyboardFocus(CurrentRowChips[FocusedChipIndex + 1])
300     Возвращает FReply::Handled()
302   Иначе
302     Если (PressedKey == EKeys::Up || PressedKey == EKeys::Down)
304       Если (ActiveRows.Num() <= 1)
307         Возвращает FReply::Handled()
310       Объявляет — const int32 DirectionOffset = (PressedKey == EKeys::Down) ? 1 : -1;
311       Объявляет — const int32 TargetRowIndex = (FocusedRowIndex + DirectionOffset + ActiveRows.Num()) % ActiveRows.Num();
312       Объявляет — const int32 TargetChipIndex = FMath::Min(FocusedChipIndex, ActiveRows[TargetRowIndex].ChipWidgets.Num() - 1);
313       Вызывает FSlateApplication::Get().SetKeyboardFocus(ActiveRows[TargetRowIndex].ChipWidgets[TargetChipIndex])
314       Возвращает FReply::Handled()
317 Возвращает FReply::Unhandled()
```

<a id="sym-340068"></a>

## SUAFBrowserFilterSuggestionStrip::BuildChipWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.cpp, строка 324 · function

```
TSharedRef<SWidget> SUAFBrowserFilterSuggestionStrip::BuildChipWidget(TSharedRef<FFilterSuggestion> Suggestion)
```

AST · строки 324–356

```
326 Объявляет — const FName IconName = Suggestion->IconName.IsNone() ? FName("Icons.Help") : Suggestion->IconName;
328 Возвращает SNew(SUAFBrowserChipButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ContentPadding(FMargin(6.f, 2.f)) .ToolTipText(Suggestion->DisplayName) .OnClicked(this, &SUAFBrowserFilterSuggestionStrip::OnChipClicked, Suggestion) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) [ SNew(SImage) .Image(FAppStyle::GetBrush(IconName)) .DesiredSizeOverride(FVector2D(12.f, 12.f)) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Suggestion->DisplayName) .TextStyle(FAppStyle::Get(), "SmallText") ] ]
```

<a id="sym-340069"></a>

## SUAFBrowserFilterSuggestionStrip::OnChipClicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.cpp, строка 358 · function

```
FReply SUAFBrowserFilterSuggestionStrip::OnChipClicked(TSharedRef<FFilterSuggestion> Suggestion)
```

AST · строки 358–363

```
360 Вызывает Suggestion->OnActivate.ExecuteIfBound()
361 Вызывает OnFilterSuggestionSelectedDelegate.ExecuteIfBound()
362 Возвращает FReply::Handled()
```

<a id="sym-340070"></a>

## SUAFBrowserFilterSuggestionStrip::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.h, строка 55 · function

```
SUAFBrowserFilterSuggestionStrip::SLATE_BEGIN_ARGS(SUAFBrowserFilterSuggestionStrip)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-340071"></a>

## SUAFBrowserFilterSuggestionStrip::SLATE_EVENT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.h, строка 57 · prototype

```
SUAFBrowserFilterSuggestionStrip::SLATE_EVENT(TDelegate<void ()>,OnFilterSuggestionSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called after any chip's OnActivate fires. Use to restore search box focus and clear search text.
```

<a id="sym-340072"></a>

## SUAFBrowserFilterSuggestionStrip::SetSuggestions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.h, строка 63 · prototype

```
void SUAFBrowserFilterSuggestionStrip::SetSuggestions(const TArray<TSharedRef<FFilterSuggestion>> & Suggestions)
```

[Разбор связанной реализации](symbols-0341.md#sym-340064)

Комментарий исходника

```
Updates the displayed suggestion chips, grouped into rows by Category FName. Collapses the strip when Suggestions is empty.
```

<a id="sym-340073"></a>

## SUAFBrowserFilterSuggestionStrip::HasAnySuggestions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.h, строка 66 · prototype

```
bool SUAFBrowserFilterSuggestionStrip::HasAnySuggestions() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340065)

Комментарий исходника

```
Returns true if any category row has at least one chip.
```

<a id="sym-340074"></a>

## SUAFBrowserFilterSuggestionStrip::FocusFirstChip

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.h, строка 69 · prototype

```
void SUAFBrowserFilterSuggestionStrip::FocusFirstChip()
```

[Разбор связанной реализации](symbols-0341.md#sym-340066)

Комментарий исходника

```
Moves keyboard focus to the first chip in the first non-empty row.
```

<a id="sym-340075"></a>

## SUAFBrowserFilterSuggestionStrip::OnPreviewKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.h, строка 71 · prototype

```
FReply SUAFBrowserFilterSuggestionStrip::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0341.md#sym-340067)

<a id="sym-340076"></a>

## SUAFBrowserFilterSuggestionStrip::BuildChipWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.h, строка 81 · prototype

```
TSharedRef<SWidget> SUAFBrowserFilterSuggestionStrip::BuildChipWidget(TSharedRef<FFilterSuggestion> Suggestion)
```

[Разбор связанной реализации](symbols-0341.md#sym-340068)

<a id="sym-340077"></a>

## SUAFBrowserFilterSuggestionStrip::OnChipClicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowserFilterSuggestionStrip.h, строка 82 · prototype

```
FReply SUAFBrowserFilterSuggestionStrip::OnChipClicked(TSharedRef<FFilterSuggestion> Suggestion)
```

[Разбор связанной реализации](symbols-0341.md#sym-340069)

<a id="sym-340078"></a>

## UTaggedAssetBrowserFilter_NativeClass::ModifyARFilterInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/TaggedAssetBrowser_UAFBrowserFilters.cpp, строка 21 · function

```
void UTaggedAssetBrowserFilter_NativeClass::ModifyARFilterInternal(FARFilter & Filter) const
```

AST · строки 21–38

```
23 Перебор — for(UClass* Class : Classes)
25   Если (Class)
27     Если (bSearchNativeParentClasses)
29       Вызывает Filter.TagsAndValues.Add(FBlueprintTags::NativeParentClassPath, FObjectPropertyBase::GetExportPath(Class))
31     Иначе
33       Вызывает Filter.ClassPaths.Add(Class->GetClassPathName())
37 Записывает в Filter.bRecursiveClasses значение bAllowChildClasses
```

<a id="sym-340079"></a>

## UTaggedAssetBrowserFilter_Skeleton::ToString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/TaggedAssetBrowser_UAFBrowserFilters.cpp, строка 44 · function

```
FString UTaggedAssetBrowserFilter_Skeleton::ToString() const
```

AST · строки 44–57

```
46 Если (!FilterName.IsNone())
48   Возвращает FilterName.ToString()
51 Если (Skeleton)
53   Возвращает Skeleton->GetFName().ToString()
56 Возвращает UTaggedAssetBrowserFilterBase::ToString()
```

<a id="sym-340080"></a>

## UTaggedAssetBrowserFilter_Skeleton::GetTooltip

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/TaggedAssetBrowser_UAFBrowserFilters.cpp, строка 59 · function

```
FText UTaggedAssetBrowserFilter_Skeleton::GetTooltip() const
```

AST · строки 59–68

```
61 Если (Skeleton)
63   Объявляет — FText BaseTooltip = LOCTEXT("UTaggedAssetBrowserFilter_SkeletonTooltip", "Skeleton Filter: {0}.");
64   Возвращает FText::FormatOrdered(BaseTooltip, FText::FromString(Skeleton->GetFName().ToString()))
67 Возвращает UTaggedAssetBrowserFilterBase::GetTooltip()
```

<a id="sym-340081"></a>

## UTaggedAssetBrowserFilter_Skeleton::GetIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/TaggedAssetBrowser_UAFBrowserFilters.cpp, строка 70 · function

```
FSlateIcon UTaggedAssetBrowserFilter_Skeleton::GetIcon() const
```

AST · строки 70–73

```
72 Возвращает FSlateIconFinder::FindIconForClass(USkeleton::StaticClass())
```

<a id="sym-340082"></a>

## UTaggedAssetBrowserFilter_Skeleton::ModifyARFilterInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/TaggedAssetBrowser_UAFBrowserFilters.cpp, строка 75 · function

```
void UTaggedAssetBrowserFilter_Skeleton::ModifyARFilterInternal(FARFilter & Filter) const
```

AST · строки 75–82

```
77 Объявляет — static const FName SkeletonTagName("Skeleton");
78 Если (Skeleton)
80   Вызывает Filter.TagsAndValues.Add(SkeletonTagName, FAssetData(Skeleton).GetExportTextName())
```

<a id="sym-340083"></a>

## UTaggedAssetBrowserFilter_NativeClass::ModifyARFilterInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/TaggedAssetBrowser_UAFBrowserFilters.h, строка 24 · prototype

```
void UTaggedAssetBrowserFilter_NativeClass::ModifyARFilterInternal(FARFilter & Filter) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340078)

<a id="sym-340084"></a>

## UTaggedAssetBrowserFilter_Skeleton::ToString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/TaggedAssetBrowser_UAFBrowserFilters.h, строка 40 · prototype

```
FString UTaggedAssetBrowserFilter_Skeleton::ToString() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340079)

<a id="sym-340085"></a>

## UTaggedAssetBrowserFilter_Skeleton::GetInstanceIdentifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/TaggedAssetBrowser_UAFBrowserFilters.h, строка 41 · function

```
TOptional<FString> UTaggedAssetBrowserFilter_Skeleton::GetInstanceIdentifier() const
```

Возвращает результат ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает ToString()
```

<a id="sym-340086"></a>

## UTaggedAssetBrowserFilter_Skeleton::GetTooltip

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/TaggedAssetBrowser_UAFBrowserFilters.h, строка 42 · prototype

```
FText UTaggedAssetBrowserFilter_Skeleton::GetTooltip() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340080)

<a id="sym-340087"></a>

## UTaggedAssetBrowserFilter_Skeleton::GetIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/TaggedAssetBrowser_UAFBrowserFilters.h, строка 43 · prototype

```
FSlateIcon UTaggedAssetBrowserFilter_Skeleton::GetIcon() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340081)

<a id="sym-340088"></a>

## UTaggedAssetBrowserFilter_Skeleton::ModifyARFilterInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/TaggedAssetBrowser_UAFBrowserFilters.h, строка 45 · prototype

```
void UTaggedAssetBrowserFilter_Skeleton::ModifyARFilterInternal(FARFilter & Filter) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340082)

<a id="sym-340089"></a>

## FFrontendFilter_UAFPlugin::FFrontendFilter_UAFPlugin

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/UAFBrowserFrontendFilters.h, строка 14 · function

```
FFrontendFilter_UAFPlugin::FFrontendFilter_UAFPlugin(TSharedPtr<FFrontendFilterCategory> InCategory,const FString & InPluginName,const FString & InFriendlyName,const FString & InPluginContentPath)
```

AST · строки 14–22

```
18 Инициализирует — : FFrontendFilter(MoveTemp(InCategory)) , PluginName(InPluginName) , FriendlyName(InFriendlyName) , PluginContentPath(InPluginContentPath)
22 Пустое тело функции.
```

<a id="sym-340090"></a>

## FFrontendFilter_UAFPlugin::GetName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/UAFBrowserFrontendFilters.h, строка 25 · function

```
FString FFrontendFilter_UAFPlugin::GetName() const
```

AST · строки 25–25

```
25 Возвращает PluginName
```

<a id="sym-340091"></a>

## FFrontendFilter_UAFPlugin::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/UAFBrowserFrontendFilters.h, строка 26 · function

```
FText FFrontendFilter_UAFPlugin::GetDisplayName() const
```

Возвращает результат FText::FromString с аргументами FriendlyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает FText::FromString(FriendlyName)
```

<a id="sym-340092"></a>

## FFrontendFilter_UAFPlugin::GetToolTipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/UAFBrowserFrontendFilters.h, строка 27 · function

```
FText FFrontendFilter_UAFPlugin::GetToolTipText() const
```

AST · строки 27–33

```
29 Возвращает FText::Format( NSLOCTEXT("UAFBrowser", "PluginFilterTooltip", "Show only assets from the '{0}' plugin (path: {1})"), FText::FromString(FriendlyName), FText::FromString(PluginContentPath))
```

<a id="sym-340093"></a>

## FFrontendFilter_UAFPlugin::GetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/UAFBrowserFrontendFilters.h, строка 34 · function

```
FLinearColor FFrontendFilter_UAFPlugin::GetColor() const
```

Возвращает результат FLinearColor с аргументами 0.4f, 0.7f, 1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает FLinearColor(0.4f, 0.7f, 1.0f, 1.0f)
```

<a id="sym-340094"></a>

## FFrontendFilter_UAFPlugin::GetIconName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/UAFBrowserFrontendFilters.h, строка 35 · function

```
FName FFrontendFilter_UAFPlugin::GetIconName() const
```

Возвращает результат FName с аргументами "Icons.Package". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FName("Icons.Package")
```

<a id="sym-340095"></a>

## FFrontendFilter_UAFPlugin::PassesFilter

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/UAFBrowserFrontendFilters.h, строка 38 · function

```
bool FFrontendFilter_UAFPlugin::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 38–41

```
40 Возвращает InItem.GetInternalPath().ToString().StartsWith(PluginContentPath)
```

<a id="sym-340096"></a>

## FFrontendFilter_UAFPlugin::GetPluginName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/UAFBrowserFrontendFilters.h, строка 44 · function

```
const FString & FFrontendFilter_UAFPlugin::GetPluginName() const
```

Границы Ctags · строки 44–44

```
44 Возвращает PluginName
```

<a id="sym-340097"></a>

## UE::UAF::Editor::FUAFBrowserTabSummoner::ToggleDrawer

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/UAFBrowserTabSummoner.cpp, строка 23 · function

```
void UE::UAF::Editor::FUAFBrowserTabSummoner::ToggleDrawer()
```

AST · строки 23–26

```
25 Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->TryToggleDrawer(FUAFBrowserTabSummoner::StatusBarSystemDrawerID)
```

<a id="sym-340098"></a>

## UE::UAF::Editor::FUAFBrowserTabSummoner::FUAFBrowserTabSummoner

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/UAFBrowserTabSummoner.cpp, строка 28 · function

```
UE::UAF::Editor::FUAFBrowserTabSummoner::FUAFBrowserTabSummoner(TSharedPtr<UE::Workspace::IWorkspaceEditor> InHostingApp,ETabState::Type InTabState,FName InTabName,FText InTabLabel)
```

AST · строки 28–41

```
29 Инициализирует — : FWorkflowTabFactory(InTabName, StaticCastSharedPtr<FAssetEditorToolkit>(InHostingApp)) , TabState(InTabState)
32 Записывает в TabLabel значение InTabLabel
33 Записывает в ViewMenuDescription значение InTabLabel
36 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Palette")
37 Записывает в ViewMenuTooltip значение LOCTEXT("UAFBrowserTabToolTip", "Browse / Create Animation related assets.")
38 Записывает в bIsSingleton значение true
40 Записывает в UAFBrowserWidget значение SNew(SUAFBrowser, InHostingApp, TabState)
```

<a id="sym-340099"></a>

## UE::UAF::Editor::FUAFBrowserTabSummoner::CreateTabBody

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/UAFBrowserTabSummoner.cpp, строка 43 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FUAFBrowserTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат UAFBrowserWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает UAFBrowserWidget.ToSharedRef()
```

<a id="sym-340100"></a>

## UE::UAF::Editor::FUAFBrowserTabSummoner::GetTabToolTipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/UAFBrowserTabSummoner.cpp, строка 48 · function

```
FText UE::UAF::Editor::FUAFBrowserTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 48–51

```
50 Возвращает ViewMenuTooltip
```

<a id="sym-340101"></a>

## UE::UAF::Editor::FUAFBrowserTabSummoner::ToggleDrawer

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/UAFBrowserTabSummoner.h, строка 39 · prototype

```
void UE::UAF::Editor::FUAFBrowserTabSummoner::ToggleDrawer()
```

[Разбор связанной реализации](symbols-0341.md#sym-340097)

<a id="sym-340102"></a>

## UE::UAF::Editor::FUAFBrowserTabSummoner::FUAFBrowserTabSummoner

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/UAFBrowserTabSummoner.h, строка 43 · prototype

```
UE::UAF::Editor::FUAFBrowserTabSummoner::FUAFBrowserTabSummoner(TSharedPtr<UE::Workspace::IWorkspaceEditor> InHostingApp,ETabState::Type InTabState,FName InTabName,FText InTabLabel)
```

[Разбор связанной реализации](symbols-0341.md#sym-340098)

<a id="sym-340103"></a>

## UE::UAF::Editor::FUAFBrowserTabSummoner::CreateTabBody

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/UAFBrowserTabSummoner.h, строка 46 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FUAFBrowserTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340099)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-340104"></a>

## UE::UAF::Editor::FUAFBrowserTabSummoner::GetTabToolTipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/UAFBrowserTabSummoner.h, строка 47 · prototype

```
FText UE::UAF::Editor::FUAFBrowserTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340100)

<a id="sym-340105"></a>

## UE::UAF::Editor::FUtils::GetAllEntryNames

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/EditorUtils.cpp, строка 25 · function

```
void UE::UAF::Editor::FUtils::GetAllEntryNames(const UUAFRigVMAssetEditorData * InEditorData,TSet<FName> & OutNames)
```

AST · строки 25–31

```
27 Перебор — for(const UUAFRigVMAssetEntry* Entry : InEditorData->GetAllEntries())
29   Вызывает OutNames.Add(Entry->GetEntryName())
```

<a id="sym-340106"></a>

## UE::UAF::Editor::FUtils::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/EditorUtils.cpp, строка 35 · function

```
FName UE::UAF::Editor::FUtils::ValidateName(const UObject * InObject,const FString & InName)
```

AST · строки 35–137

```
37 Операция — struct FNameValidator : public INameValidatorInterface { explicit FNameValidator(const UObject* InObject) : Object(InObject) { } virtual EValidatorResult IsValid (const FName& Name, bool bOriginal = false) override { EValidatorResult ValidatorResult = EValidatorResult::AlreadyInUse; if(Name == NAME_None) { ValidatorResult = EValidatorResult::EmptyName; } else if(Name.ToString().Len() > MaxNameLength) { ValidatorResult = EValidatorResult::TooLong; } else { // If it is in the names list then it is already in use. if(!Names.Contains(Name)) { ValidatorResult = EValidatorResult::Ok; // Check for collision with an existing object. if (UObject* ExistingObject = StaticFindObject(/*Class=*/ nullptr, const_cast<UObject*>(Object), *Name.ToString(), EFindObjectFlags::ExactClass)) { ValidatorResult = EValidatorResult::AlreadyInUse; } } } return ValidatorResult; } virtual EValidatorResult IsValid (const FString& Name, bool bOriginal = false) override { // Converting a string that is too large for an FName will cause an assert, so verify the length if(Name.Len() >= NAME_SIZE) { return EValidatorResult::TooLong; } else if (!FName::IsValidXName(Name, UE_BLUEPRINT_INVALID_NAME_CHARACTERS)) { return EValidatorResult::ContainsInvalidCharacters; } // If not defined in name table, not current graph name return IsValid( FName(*Name) ); } /** Name set to validate */ TSet<FName> Names; /** The editor data to check for validity within */ const UObject* Object; }
96 Объявляет — FString Name = InName;
97 Если (Name.StartsWith(TEXT("RigUnit_")))
99   Вызывает Name.RightChopInline(8, EAllowShrinking::No)
102 Объявляет — FNameValidator NameValidator(InObject);
105 Если (NameValidator.IsValid(Name) == EValidatorResult::ContainsInvalidCharacters)
107   Перебор — for (TCHAR& TestChar : Name)
109     Перебор — for (TCHAR BadChar : UE_BLUEPRINT_INVALID_NAME_CHARACTERS)
111       Если (TestChar == BadChar)
113         Записывает в TestChar значение TEXT('_')
114         Выходит из ближайшего цикла или switch — break;
120 Объявляет — int32 Count = 0;
121 Объявляет — FString BaseName = Name;
122 Цикл с условием — while (NameValidator.IsValid(Name) != EValidatorResult::Ok)
125   Объявляет — int32 CountLength = Count > 0 ? (int32)log((double)Count) + 2 : 2;
128   Если (CountLength + BaseName.Len() > MaxNameLength)
130     Вызывает BaseName.LeftInline(MaxNameLength - CountLength)
132   Записывает в Name значение FString::Printf(TEXT("%s_%d"), *BaseName, Count)
133   Операция — Count++
136 Возвращает *Name
```

<a id="sym-340107"></a>

## UE::UAF::Editor::FUtils::ValidateName::FNameValidator::FNameValidator

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/EditorUtils.cpp, строка 39 · function

```
UE::UAF::Editor::FUtils::ValidateName::FNameValidator::FNameValidator(const UObject * InObject)
```

AST · строки 39–42

```
40 Инициализирует — : Object(InObject)
41 Пустое тело функции.
```

<a id="sym-340108"></a>

## UE::UAF::Editor::FUtils::ValidateName::FNameValidator::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/EditorUtils.cpp, строка 44 · function

```
EValidatorResult UE::UAF::Editor::FUtils::ValidateName::FNameValidator::IsValid(const FName & Name,bool bOriginal=false)
```

AST · строки 44–72

```
46 Объявляет — EValidatorResult ValidatorResult = EValidatorResult::AlreadyInUse;
48 Если (Name == NAME_None)
50   Записывает в ValidatorResult значение EValidatorResult::EmptyName
52 Иначе
52   Если (Name.ToString().Len() > MaxNameLength)
54     Записывает в ValidatorResult значение EValidatorResult::TooLong
56   Иначе
59     Если (!Names.Contains(Name))
61       Записывает в ValidatorResult значение EValidatorResult::Ok
64       Если (UObject* ExistingObject = StaticFindObject(/*Class=*/ nullptr, const_cast<UObject*>(Object), *Name.ToString(), EFindObjectFlags::ExactClass))
66         Записывает в ValidatorResult значение EValidatorResult::AlreadyInUse
71 Возвращает ValidatorResult
```

<a id="sym-340109"></a>

## UE::UAF::Editor::FUtils::ValidateName::FNameValidator::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/EditorUtils.cpp, строка 74 · function

```
EValidatorResult UE::UAF::Editor::FUtils::ValidateName::FNameValidator::IsValid(const FString & Name,bool bOriginal=false)
```

AST · строки 74–88

```
77 Если (Name.Len() >= NAME_SIZE)
79   Возвращает EValidatorResult::TooLong
81 Иначе
81   Если (!FName::IsValidXName(Name, UE_BLUEPRINT_INVALID_NAME_CHARACTERS))
83     Возвращает EValidatorResult::ContainsInvalidCharacters
87 Возвращает IsValid( FName(*Name) )
```

<a id="sym-340110"></a>

## UE::UAF::Editor::FUtils::GetParameterTypeFromMetaData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/EditorUtils.cpp, строка 139 · function

```
FAnimNextParamType UE::UAF::Editor::FUtils::GetParameterTypeFromMetaData(const FStringView & InStringView)
```

AST · строки 139–241

```
141 Если (InStringView.Equals(TEXT("bool")))
143   Возвращает FAnimNextParamType(FAnimNextParamType::EValueType::Bool)
145 Иначе
145   Если (InStringView.Equals(TEXT("uint8")) || InStringView.Equals(TEXT("byte")))
147     Возвращает FAnimNextParamType(FAnimNextParamType::EValueType::Byte)
149   Иначе
149     Если (InStringView.Equals(TEXT("int32")))
151       Возвращает FAnimNextParamType(FAnimNextParamType::EValueType::Int32)
153     Иначе
153       Если (InStringView.Equals(TEXT("int64")))
155         Возвращает FAnimNextParamType(FAnimNextParamType::EValueType::Int64)
157       Иначе
157         Если (InStringView.Equals(TEXT("float")))
159           Возвращает FAnimNextParamType(FAnimNextParamType::EValueType::Float)
161         Иначе
161           Если (InStringView.Equals(TEXT("double")))
163             Возвращает FAnimNextParamType(FAnimNextParamType::EValueType::Double)
165           Иначе
165             Если (InStringView.Equals(TEXT("Name")))
167               Возвращает FAnimNextParamType(FAnimNextParamType::EValueType::Name)
169             Иначе
169               Если (InStringView.Equals(TEXT("String")))
171                 Возвращает FAnimNextParamType(FAnimNextParamType::EValueType::String)
173               Иначе
173                 Если (InStringView.Equals(TEXT("Text")))
175                   Возвращает FAnimNextParamType(FAnimNextParamType::EValueType::Text)
177                 Иначе
179                   Объявляет — int32 SplitIndex = INDEX_NONE;
180                   Если (InStringView.FindChar(TEXT('\''), SplitIndex))
183                     Объявляет — const FStringView ClassStringView = InStringView.Left(SplitIndex - 1);
184                     Объявляет — const FStringView ObjectStringView = InStringView.RightChop(SplitIndex + 1);
186                     Объявляет — const FTopLevelAssetPath ClassPath(ClassStringView);
187                     Объявляет — const FTopLevelAssetPath ObjectPath(ObjectStringView);
189                     Если (ClassPath.IsValid() && ObjectPath.IsValid())
191                       Объявляет — const FSoftObjectPath SoftClassPath(ClassPath);
192                       Объявляет — const FSoftObjectPath SoftObjectPath(ObjectPath);
193                       Если (UClass* ResolvedClass = Cast<UClass>(SoftClassPath.ResolveObject()))
195                         Если (ResolvedClass == UScriptStruct::StaticClass())
197                           Возвращает FAnimNextParamType(FAnimNextParamType::EValueType::Struct, FAnimNextParamType::EContainerType::None, ResolvedClass)
199                         Иначе
199                           Если (ResolvedClass == UEnum::StaticClass())
201                             Возвращает FAnimNextParamType(FAnimNextParamType::EValueType::Enum, FAnimNextParamType::EContainerType::None, ResolvedClass)
203                           Иначе
203                             Если (ResolvedClass == UClass::StaticClass())
205                               Возвращает FAnimNextParamType(FAnimNextParamType::EValueType::Class, FAnimNextParamType::EContainerType::None, ResolvedClass)
207                             Иначе
209                               Возвращает FAnimNextParamType(FAnimNextParamType::EValueType::Object, FAnimNextParamType::EContainerType::None, ResolvedClass)
214                   Иначе
217                     Объявляет — const FTopLevelAssetPath ObjectPath(InStringView);
218                     Если (ObjectPath.IsValid())
220                       Объявляет — const FSoftObjectPath SoftObjectPath(ObjectPath);
221                       Если (UObject* ResolvedObject = Cast<UObject>(SoftObjectPath.ResolveObject()))
223                         Если (UScriptStruct* ResolvedStruct = Cast<UScriptStruct>(ResolvedObject))
225                           Возвращает FAnimNextParamType(FAnimNextParamType::EValueType::Struct, FAnimNextParamType::EContainerType::None, ResolvedStruct)
227                         Иначе
227                           Если (UEnum* ResolvedEnum = Cast<UEnum>(ResolvedObject))
229                             Возвращает FAnimNextParamType(FAnimNextParamType::EValueType::Enum, FAnimNextParamType::EContainerType::None, ResolvedEnum)
231                           Иначе
231                             Если (UClass* ResolvedClass = Cast<UClass>(ResolvedObject))
233                               Возвращает FAnimNextParamType(FAnimNextParamType::EValueType::Object, FAnimNextParamType::EContainerType::None, ResolvedClass)
240 Возвращает FAnimNextParamType()
```

<a id="sym-340111"></a>

## UE::UAF::Editor::Private::IsPinTypeAllowed

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/EditorUtils.cpp, строка 246 · function

```
bool UE::UAF::Editor::Private::IsPinTypeAllowed(const FEdGraphPinType & PinType)
```

AST · строки 246–276

```
248 Если ((PinType.PinCategory == UEdGraphSchema_K2::PC_Struct))
250   Если (const UObject* TypeObject = PinType.PinSubCategoryObject.Get())
252     Если (TypeObject->IsA<UUserDefinedStruct>())
254       Возвращает false
258 Иначе
258   Если ( (PinType.PinCategory == UEdGraphSchema_K2::PC_Exec) || (PinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard) || (PinType.PinCategory == UEdGraphSchema_K2::PC_MCDelegate) || (PinType.PinCategory == UEdGraphSchema_K2::PC_Delegate) || (PinType.PinCategory == UEdGraphSchema_K2::PC_Interface) || // RigVM does not support these types, so we disallow them (PinType.PinCategory == UEdGraphSchema_K2::PC_Int64) || (PinType.PinCategory == UEdGraphSchema_K2::PC_Text) || (PinType.PinCategory == UEdGraphSchema_K2::PC_SoftClass) || (PinType.PinCategory == UEdGraphSchema_K2::PC_SoftObject) )
272     Возвращает false
275 Возвращает true
```

<a id="sym-340112"></a>

## UE::UAF::Editor::FUtils::GetFilteredVariableTypeTree

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/EditorUtils.cpp, строка 280 · function

```
void UE::UAF::Editor::FUtils::GetFilteredVariableTypeTree(TArray<TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>> & TypeTree,ETypeTreeFilter TypeTreeFilter)
```

AST · строки 280–316

```
282 Вызывает check(GetDefault<UEdGraphSchema_K2>())
283 Вызывает GetDefault<UPropertyBagSchema>()->GetVariableTypeTree(TypeTree, TypeTreeFilter)
286 Цикл — for (int32 Index = 0; Index < TypeTree.Num(); )
288   Объявляет — TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>& PinType = TypeTree[Index];
289   Если (!PinType.IsValid())
291     Завершает вызов без значения
294   Если (!Private::IsPinTypeAllowed(PinType->GetPinType(/*bForceLoadSubCategoryObject*/false)))
296     Вызывает TypeTree.RemoveAt(Index)
297     Переходит к следующей итерации — continue;
300   Цикл — for (int32 ChildIndex = 0; ChildIndex < PinType->Children.Num(); )
302     Объявляет — TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo> Child = PinType->Children[ChildIndex];
303     Если (Child.IsValid())
305       Если (!Private::IsPinTypeAllowed(Child->GetPinType(/*bForceLoadSubCategoryObject*/false)))
307         Вызывает PinType->Children.RemoveAt(ChildIndex)
308         Переходит к следующей итерации — continue;
311     Операция — ++ChildIndex
314   Операция — ++Index
```

<a id="sym-340113"></a>

## UE::UAF::Editor::FUtils::IsValidParameterNameString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/EditorUtils.cpp, строка 318 · function

```
bool UE::UAF::Editor::FUtils::IsValidParameterNameString(FStringView InStringView,FText & OutErrorText)
```

AST · строки 318–327

```
321 Если (!FName::IsValidXName(InStringView, INVALID_NAME_CHARACTERS, &OutErrorText))
323   Возвращает false
326 Возвращает IsValidParameterName(FName(InStringView), OutErrorText)
```

<a id="sym-340114"></a>

## UE::UAF::Editor::FUtils::IsValidParameterName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/EditorUtils.cpp, строка 329 · function

```
bool UE::UAF::Editor::FUtils::IsValidParameterName(const FName InName,FText & OutErrorText)
```

AST · строки 329–361

```
331 Объявляет — const FString NewString = InName.ToString();
333 Если (NewString.Len() == 0)
335   Записывает в OutErrorText значение LOCTEXT("Error_EmptyName", "Empty names are not allowed")
336   Возвращает false
340 Если (FChar::IsDigit(NewString[0]))
342   Записывает в OutErrorText значение LOCTEXT("Error_Start", "Name cannot start with a digit")
343   Возвращает false
346 Объявляет — bool bAllowed = true;
347 Цикл — for (int32 CharIndex = 0; bAllowed && CharIndex < NewString.Len(); ++CharIndex)
349   Обновляет bAllowed операцией &= с FChar::IsAlnum(NewString[CharIndex]) || FChar::IsUnderscore(NewString[CharIndex])
354 Если (!bAllowed)
356   Записывает в OutErrorText значение LOCTEXT("Error_CharacterNotAllowed", "Only alpha-numerical or underscore characters are allowed")
357   Возвращает false
360 Возвращает true
```

<a id="sym-340115"></a>

## UE::UAF::Editor::FUtils::IsValidParameterNameForEntry

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/EditorUtils.cpp, строка 363 · function

```
bool UE::UAF::Editor::FUtils::IsValidParameterNameForEntry(const UAnimNextVariableEntry * Entry,const FText & InNewName,FText & OutErrorText)
```

AST · строки 363–395

```
365 Если (Entry == nullptr)
367   Записывает в OutErrorText значение LOCTEXT("InvalidVariableError", "Variable is invalid")
368   Возвращает false
371 Объявляет — const UUAFRigVMAssetEditorData* EditorData = Entry->GetTypedOuter<UUAFRigVMAssetEditorData>();
372 Если (EditorData == nullptr)
374   Записывает в OutErrorText значение LOCTEXT("InvalidEditorDataError", "Variable has invalid editor data")
375   Возвращает false
378 Объявляет — const FString NewString = InNewName.ToString();
379 Если (!IsValidParameterNameString(NewString, OutErrorText))
381   Возвращает false
384 Объявляет — const FName Name(*NewString);
387 Объявляет — UUAFRigVMAssetEntry* ExistingEntry = EditorData->FindEntry(Name);
388 Если (ExistingEntry && ExistingEntry != Entry)
390   Записывает в OutErrorText значение LOCTEXT("NameExistsError", "Variable name already exists in this asset")
391   Возвращает false
394 Возвращает true
```

<a id="sym-340116"></a>

## UE::UAF::Editor::FUtils::AddSchemaRigUnitAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/EditorUtils.cpp, строка 397 · function

```
bool UE::UAF::Editor::FUtils::AddSchemaRigUnitAction(const TSubclassOf<URigVMUnitNode> & UnitNodeClass,UScriptStruct * Struct,const FRigVMFunction & Function,FGraphContextMenuBuilder & InContexMenuBuilder)
```

AST · строки 397–420

```
399 Объявляет — FString CategoryMetadata, DisplayNameMetadata, MenuDescSuffixMetadata;
400 Вызывает UE::UAF::Editor::FUtils::GetRigUnitStructMetadata(Struct, CategoryMetadata, DisplayNameMetadata, MenuDescSuffixMetadata)
401 Если (DisplayNameMetadata.IsEmpty())
403   Записывает в DisplayNameMetadata значение Function.GetMethodName().ToString()
405 Если (!MenuDescSuffixMetadata.IsEmpty())
407   Записывает в MenuDescSuffixMetadata значение TEXT(" ") + MenuDescSuffixMetadata
409 Объявляет — const FText NodeCategory = FText::FromString(CategoryMetadata);
410 Объявляет — const FText MenuDesc = FText::FromString(DisplayNameMetadata + MenuDescSuffixMetadata);
411 Объявляет — const FText ToolTip = Struct->GetToolTipText();
413 Если (MenuDesc.IsEmpty())
415   Возвращает false
418 Вызывает InContexMenuBuilder.AddAction(MakeShared<FAnimNextSchemaAction_RigUnit>(UnitNodeClass, Struct, NodeCategory, MenuDesc, ToolTip))
419 Возвращает true
```

<a id="sym-340117"></a>

## UE::UAF::Editor::FUtils::GetRigUnitStructMetadata

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/EditorUtils.cpp, строка 422 · function

```
void UE::UAF::Editor::FUtils::GetRigUnitStructMetadata(const UScriptStruct * Struct,FString & OutCategoryMetadata,FString & OutDisplayNameMetadata,FString & OutMenuDescSuffixMetadata)
```

AST · строки 422–428

```
424 Вызывает check(Struct)
425 Вызывает Struct->GetStringMetaDataHierarchical(FRigVMStruct::CategoryMetaName, &OutCategoryMetadata)
426 Вызывает Struct->GetStringMetaDataHierarchical(FRigVMStruct::DisplayNameMetaName, &OutDisplayNameMetadata)
427 Вызывает Struct->GetStringMetaDataHierarchical(FRigVMStruct::MenuDescSuffixMetaName, &OutMenuDescSuffixMetadata)
```

<a id="sym-340118"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::FFunctionsOutlinerEntryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.cpp, строка 23 · function

```
UE::UAF::Editor::FFunctionsOutlinerEntryItem::FFunctionsOutlinerEntryItem(const FItemData & ItemData)
```

AST · строки 23–28

```
24 Инициализирует — : FOutlinerEntryItem(FFunctionsOutlinerEntryItem::Type, {ItemData.Asset, ItemData.SortValue}), WeakLibraryNode(ItemData.LibraryNode)
27 Записывает в Flags.bIsExpanded значение false
```

<a id="sym-340119"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.cpp, строка 30 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerEntryItem::IsValid() const
```

Возвращает результат WeakLibraryNode.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает WeakLibraryNode.IsValid()
```

<a id="sym-340120"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.cpp, строка 35 · function

```
FSceneOutlinerTreeItemID UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetID() const
```

AST · строки 35–43

```
37 Если (URigVMLibraryNode* Node = WeakLibraryNode.Get())
39   Возвращает GetTypeHash(Node)
42 Возвращает GetTypeHash(WeakLibraryNode)
```

<a id="sym-340121"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetDisplayString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.cpp, строка 45 · function

```
FString UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetDisplayString() const
```

AST · строки 45–53

```
47 Если (URigVMLibraryNode* Node = WeakLibraryNode.Get())
49   Возвращает Node->GetName()
52 Возвращает FString()
```

<a id="sym-340122"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetPackageName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.cpp, строка 55 · function

```
FString UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetPackageName() const
```

AST · строки 55–63

```
57 Если (URigVMLibraryNode* Node = WeakLibraryNode.Get())
59   Возвращает Node->GetOutermost()->GetName()
62 Возвращает ISceneOutlinerTreeItem::GetPackageName()
```

<a id="sym-340123"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.cpp, строка 65 · function

```
void UE::UAF::Editor::FFunctionsOutlinerEntryItem::Rename(const FText & InNewName) const
```

AST · строки 65–94

```
67 Если (URigVMLibraryNode* FunctionNode = WeakLibraryNode.Get())
69   Если (const URigVMGraph* ContainedGraph = FunctionNode->GetContainedGraph())
71     Если (IRigVMClientHost* RigVMHost = FunctionNode->GetImplementingOuter<IRigVMClientHost>())
73       Если (URigVMEdGraph* ContainedEdGraph = Cast<URigVMEdGraph>(RigVMHost->GetEditorObjectForRigVMGraph(ContainedGraph)))
75         Если (const UEdGraphSchema* GraphSchema = ContainedEdGraph->GetSchema())
77           Объявляет — FGraphDisplayInfo DisplayInfo;
78           Вызывает GraphSchema->GetGraphDisplayInformation(*ContainedEdGraph, DisplayInfo)
81           Если (InNewName.EqualTo(DisplayInfo.PlainName))
83             Завершает вызов без значения
86           Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameFunctionInOutliner", "Rename Function"));
87           Объявляет — FRigVMControllerCompileBracketScope CompileScope(ContainedEdGraph->GetController());
88           Вызывает GraphSchema->TryRenameGraph(ContainedEdGraph, *InNewName.ToString())
```

<a id="sym-340124"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.cpp, строка 96 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerEntryItem::ValidateName(const FText & InNewName,FText & OutErrorMessage) const
```

AST · строки 96–121

```
98 Если (InNewName.IsEmpty())
100   Записывает в OutErrorMessage значение LOCTEXT("NameEmpty", "Function name cannot be empty")
101   Возвращает false
104 Если (URigVMLibraryNode* FunctionNode = WeakLibraryNode.Get())
106   Если (const URigVMGraph* ContainedGraph = FunctionNode->GetContainedGraph())
108     Если (IRigVMClientHost* RigVMHost = FunctionNode->GetImplementingOuter<IRigVMClientHost>())
110       Объявляет — const URigVMLibraryNode* ExistingFunction = RigVMHost->GetLocalFunctionLibrary()->FindFunction(*InNewName.ToString());
111       Если (ExistingFunction && ExistingFunction != FunctionNode)
113         Записывает в OutErrorMessage значение LOCTEXT("NameExistsError", "Function name already exists in this asset")
114         Возвращает false
120 Возвращает true
```

<a id="sym-340125"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetCategoryPath

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.cpp, строка 123 · function

```
FStringView UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetCategoryPath() const
```

Возвращает результат FStringView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает FStringView()
```

<a id="sym-340126"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::SetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.cpp, строка 128 · function

```
void UE::UAF::Editor::FFunctionsOutlinerEntryItem::SetAccessSpecifier(const EAnimNextExportAccessSpecifier & InSpecifier) const
```

AST · строки 128–137

```
130 Если (URigVMLibraryNode* Node = WeakLibraryNode.Get())
132   Если (UUAFRigVMAssetEditorData* EditorData = Node->GetTypedOuter<UUAFRigVMAssetEditorData>())
134     Вызывает EditorData->MarkFunctionPublic(Node->GetFName(), InSpecifier == EAnimNextExportAccessSpecifier::Public)
```

<a id="sym-340127"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.cpp, строка 139 · function

```
EAnimNextExportAccessSpecifier UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetAccessSpecifier() const
```

AST · строки 139–155

```
141 Если (URigVMLibraryNode* Node = WeakLibraryNode.Get())
143   Если (UUAFRigVMAssetEditorData* EditorData = Node->GetTypedOuter<UUAFRigVMAssetEditorData>())
145     Если (EditorData->GetLocalFunctionLibrary()->IsFunctionPublic(Node->GetFName()))
147       Возвращает EAnimNextExportAccessSpecifier::Public
150     Возвращает EAnimNextExportAccessSpecifier::Private
154 Возвращает EAnimNextExportAccessSpecifier::Private
```

<a id="sym-340128"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::CanSetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.cpp, строка 157 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerEntryItem::CanSetAccessSpecifier() const
```

AST · строки 157–168

```
159 Если (URigVMLibraryNode* Node = WeakLibraryNode.Get())
161   Если (Node->GetTypedOuter<UUAFRigVMAssetEditorData>())
163     Возвращает true
167 Возвращает false
```

<a id="sym-340129"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::IsReadOnly

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.cpp, строка 170 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerEntryItem::IsReadOnly() const
```

AST · строки 170–173

```
172 Возвращает !WeakLibraryNode.IsValid()
```

<a id="sym-340130"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetItemIconAndColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.cpp, строка 175 · function

```
void UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetItemIconAndColor(const FSlateBrush * & OutBrush,FSlateColor & OutColor) const
```

AST · строки 175–193

```
177 Если (const UGraphEditorSettings* Settings = GetDefault<UGraphEditorSettings>())
179   Если (URigVMLibraryNode* Node = WeakLibraryNode.Get())
181     Если (Node->IsPure())
183       Записывает в OutColor значение Settings->PureFunctionCallNodeTitleColor
184       Записывает в OutBrush значение FAppStyle::GetBrush(TEXT("GraphEditor.PureFunction_16x"))
186       Завершает вызов без значения
190   Записывает в OutColor значение Settings->FunctionCallNodeTitleColor
191   Записывает в OutBrush значение FAppStyle::GetBrush(TEXT("GraphEditor.Function_16x"))
```

<a id="sym-340131"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::FFunctionsOutlinerEntryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.h, строка 25 · prototype

```
UE::UAF::Editor::FFunctionsOutlinerEntryItem::FFunctionsOutlinerEntryItem()
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-340132"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::FFunctionsOutlinerEntryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.h, строка 26 · prototype

```
UE::UAF::Editor::FFunctionsOutlinerEntryItem::FFunctionsOutlinerEntryItem(const FItemData & ItemData)
```

[Разбор связанной реализации](symbols-0341.md#sym-340118)

<a id="sym-340133"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.h, строка 29 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerEntryItem::IsValid() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340119)

Комментарий исходника

```
Begin ISceneOutlinerTreeItem overrides
```

<a id="sym-340134"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.h, строка 30 · prototype

```
FSceneOutlinerTreeItemID UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetID() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340120)

<a id="sym-340135"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetDisplayString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.h, строка 31 · prototype

```
FString UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340121)

<a id="sym-340136"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::CanInteract

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.h, строка 32 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerEntryItem::CanInteract() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-340137"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetPackageName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.h, строка 33 · prototype

```
FString UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetPackageName() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340122)

<a id="sym-340138"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.h, строка 37 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerEntryItem::Rename(const FText & InNewName) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340123)

Комментарий исходника

```
Renames the item to the specified name
```

<a id="sym-340139"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.h, строка 40 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerEntryItem::ValidateName(const FText & InNewName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340124)

Комментарий исходника

```
Validates the new item name
```

<a id="sym-340140"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetCategoryPath

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.h, строка 42 · prototype

```
FStringView UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetCategoryPath() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340125)

<a id="sym-340141"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::SetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.h, строка 44 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerEntryItem::SetAccessSpecifier(const EAnimNextExportAccessSpecifier & InSpecifier) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340126)

<a id="sym-340142"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.h, строка 45 · prototype

```
EAnimNextExportAccessSpecifier UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetAccessSpecifier() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340127)

<a id="sym-340143"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::CanSetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.h, строка 46 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerEntryItem::CanSetAccessSpecifier() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340128)

<a id="sym-340144"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::IsReadOnly

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.h, строка 47 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerEntryItem::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340129)

<a id="sym-340145"></a>

## UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetItemIconAndColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionOutlinerEntry.h, строка 48 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerEntryItem::GetItemIconAndColor(const FSlateBrush * & OutBrush,FSlateColor & OutColor) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340130)

<a id="sym-340146"></a>

## UE::UAF::Editor::FFunctionsOutlinerCategoryItem::FFunctionsOutlinerCategoryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCategoryItem.cpp, строка 16 · function

```
UE::UAF::Editor::FFunctionsOutlinerCategoryItem::FFunctionsOutlinerCategoryItem(const FOutlinerCategoryItem::FItemData & InItemData)
```

AST · строки 16–18

```
16 Инициализирует — : FOutlinerCategoryItem(FFunctionsOutlinerCategoryItem::Type, InItemData)
17 Пустое тело функции.
```

<a id="sym-340147"></a>

## UE::UAF::Editor::FFunctionsOutlinerCategoryItem::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCategoryItem.cpp, строка 20 · function

```
void UE::UAF::Editor::FFunctionsOutlinerCategoryItem::Rename(const FText & InNewName) const
```

AST · строки 20–54

```
22 Если (UUAFRigVMAsset* Owner = WeakOwner.Get())
24   Если (UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData(Owner))
26     Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameCategory", "Rename category"));
27     Объявляет — const TArray<URigVMLibraryNode*> LibraryNodes = EditorData->GetRigVMClient()->GetFunctionLibrary()->GetFunctions();
29     Объявляет — FString NewCategoryPath = ParentCategoryName;
30     Если (!NewCategoryPath.IsEmpty())
32       Вызывает NewCategoryPath.Append(TEXT("|"))
34     Вызывает NewCategoryPath.Append(InNewName.ToString())
36     Перебор — for (URigVMLibraryNode* LibraryNode : LibraryNodes)
38       Если (LibraryNode->GetNodeCategory() == CategoryPath)
40         Если (URigVMGraph* Model = LibraryNode->GetContainedGraph())
42           Если (URigVMCollapseNode* OuterNode = Cast<URigVMCollapseNode>(Model->GetOuter()))
44             Если (URigVMController* Controller = EditorData->GetOrCreateController(OuterNode->GetGraph()))
46               Вызывает Controller->SetNodeCategory(OuterNode, NewCategoryPath, true, false, true)
```

<a id="sym-340148"></a>

## UE::UAF::Editor::FFunctionsOutlinerCategoryItem::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCategoryItem.cpp, строка 56 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerCategoryItem::ValidateName(const FText & InNewName,FText & OutErrorMessage) const
```

AST · строки 56–93

```
58 Если (InNewName.IsEmpty())
60   Записывает в OutErrorMessage значение LOCTEXT("NameEmpty", "Category name cannot be empty")
61   Возвращает false
64 Если (UUAFRigVMAsset* Owner = WeakOwner.Get())
66   Если (UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData(Owner))
68     Объявляет — const TArray<URigVMLibraryNode*> LibraryNodes = EditorData->GetRigVMClient()->GetFunctionLibrary()->GetFunctions();
70     Объявляет — FString NewCategoryPath = ParentCategoryName;
71     Если (!NewCategoryPath.IsEmpty())
73       Вызывает NewCategoryPath.Append(TEXT("|"))
75     Вызывает NewCategoryPath.Append(InNewName.ToString())
77     Объявляет — URigVMLibraryNode* const* ExistingNodeWithCategoryName = LibraryNodes.FindByPredicate([NewCategoryPath, CurrentCategoryPath = CategoryPath](const URigVMLibraryNode* Node) { return Node->GetNodeCategory().Equals(NewCategoryPath) && !Node->GetNodeCategory().Equals(CurrentCategoryPath); });
82     Если (ExistingNodeWithCategoryName)
84       Записывает в OutErrorMessage значение LOCTEXT("NameExistsError", "Category name already exists in this asset")
85       Возвращает false
88     Возвращает true
92 Возвращает false
```

<a id="sym-340149"></a>

## UE::UAF::Editor::FFunctionsOutlinerCategoryItem::ValidateName::__anon07fe1c370102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCategoryItem.cpp, строка 78 · function

```
UE::UAF::Editor::FFunctionsOutlinerCategoryItem::ValidateName::__anon07fe1c370102(const URigVMLibraryNode* Node)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [NewCategoryPath, CurrentCategoryPath = CategoryPath]
79 Возвращает Node->GetNodeCategory().Equals(NewCategoryPath) && !Node->GetNodeCategory().Equals(CurrentCategoryPath)
```

<a id="sym-340150"></a>

## UE::UAF::Editor::FFunctionsOutlinerCategoryItem::FFunctionsOutlinerCategoryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCategoryItem.h, строка 17 · prototype

```
UE::UAF::Editor::FFunctionsOutlinerCategoryItem::FFunctionsOutlinerCategoryItem(const FOutlinerCategoryItem::FItemData & InItemData)
```

[Разбор связанной реализации](symbols-0341.md#sym-340146)

<a id="sym-340151"></a>

## UE::UAF::Editor::FFunctionsOutlinerCategoryItem::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCategoryItem.h, строка 19 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerCategoryItem::Rename(const FText & InNewName) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340147)

<a id="sym-340152"></a>

## UE::UAF::Editor::FFunctionsOutlinerCategoryItem::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCategoryItem.h, строка 20 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerCategoryItem::ValidateName(const FText & InNewName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340148)

<a id="sym-340153"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::FFunctionsOutlinerCollapsedGraphItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.cpp, строка 17 · function

```
UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::FFunctionsOutlinerCollapsedGraphItem(const FItemData & ItemData)
```

AST · строки 17–21

```
18 Инициализирует — : FOutlinerEntryItem(FFunctionsOutlinerCollapsedGraphItem::Type, {ItemData.Asset, ItemData.SortValue}), WeakCollapseNode(ItemData.CollapseNode), WeakOwningNode(ItemData.OwningNode)
20 Пустое тело функции.
```

<a id="sym-340154"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.cpp, строка 23 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::IsValid() const
```

Возвращает результат WeakCollapseNode.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает WeakCollapseNode.IsValid()
```

<a id="sym-340155"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.cpp, строка 28 · function

```
FSceneOutlinerTreeItemID UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetID() const
```

AST · строки 28–36

```
30 Если (URigVMCollapseNode* Node = WeakCollapseNode.Get())
32   Возвращает GetTypeHash(Node)
35 Возвращает GetTypeHash(WeakCollapseNode)
```

<a id="sym-340156"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetDisplayString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.cpp, строка 38 · function

```
FString UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetDisplayString() const
```

AST · строки 38–46

```
40 Если (URigVMCollapseNode* Node = WeakCollapseNode.Get())
42   Возвращает Node->GetName()
45 Возвращает FString()
```

<a id="sym-340157"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetPackageName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.cpp, строка 48 · function

```
FString UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetPackageName() const
```

AST · строки 48–56

```
50 Если (URigVMCollapseNode* Node = WeakCollapseNode.Get())
52   Возвращает Node->GetOutermost()->GetName()
55 Возвращает ISceneOutlinerTreeItem::GetPackageName()
```

<a id="sym-340158"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::IsReadOnly

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.cpp, строка 58 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–61

```
60 Возвращает false
```

<a id="sym-340159"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.cpp, строка 62 · function

```
EAnimNextExportAccessSpecifier UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetAccessSpecifier() const
```

AST · строки 62–78

```
64 Если (URigVMLibraryNode* OwningNode = WeakOwningNode.Get())
66   Если (UUAFRigVMAssetEditorData* EditorData = OwningNode->GetTypedOuter<UUAFRigVMAssetEditorData>())
68     Если (EditorData->GetLocalFunctionLibrary()->IsFunctionPublic(OwningNode->GetFName()))
70       Возвращает EAnimNextExportAccessSpecifier::Public
73     Возвращает EAnimNextExportAccessSpecifier::Private
77 Возвращает EAnimNextExportAccessSpecifier::Private
```

<a id="sym-340160"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::CanSetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.cpp, строка 80 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::CanSetAccessSpecifier() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–83

```
82 Возвращает false
```

<a id="sym-340161"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetCategoryPath

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.cpp, строка 85 · function

```
FStringView UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetCategoryPath() const
```

Возвращает результат FStringView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает FStringView()
```

<a id="sym-340162"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetItemIconAndColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.cpp, строка 90 · function

```
void UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetItemIconAndColor(const FSlateBrush * & OutBrush,FSlateColor & OutColor) const
```

AST · строки 90–93

```
92 Записывает в OutBrush значение FAppStyle::GetBrush(TEXT("GraphEditor.SubGraph_16x"))
```

<a id="sym-340163"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.cpp, строка 95 · function

```
void UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::Rename(const FText & InNewName) const
```

AST · строки 95–124

```
97 Если (URigVMCollapseNode* CollapseNode = WeakCollapseNode.Get())
99   Если (const URigVMGraph* ContainedGraph = CollapseNode->GetContainedGraph())
101     Если (IRigVMClientHost* RigVMHost = CollapseNode->GetImplementingOuter<IRigVMClientHost>())
103       Если (URigVMEdGraph* ContainedEdGraph = Cast<URigVMEdGraph>(RigVMHost->GetEditorObjectForRigVMGraph(ContainedGraph)))
105         Если (const UEdGraphSchema* GraphSchema = ContainedEdGraph->GetSchema())
107           Объявляет — FGraphDisplayInfo DisplayInfo;
108           Вызывает GraphSchema->GetGraphDisplayInformation(*ContainedEdGraph, DisplayInfo)
111           Если (InNewName.EqualTo(DisplayInfo.PlainName))
113             Завершает вызов без значения
116           Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameCollapsedGraphInOutliner", "Rename Collapsed Graph"));
117           Объявляет — FRigVMControllerCompileBracketScope CompileScope(ContainedEdGraph->GetController());
118           Вызывает GraphSchema->TryRenameGraph(ContainedEdGraph, *InNewName.ToString())
```

<a id="sym-340164"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.cpp, строка 126 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::ValidateName(const FText & InNewName,FText & OutErrorMessage) const
```

AST · строки 126–135

```
128 Если (InNewName.IsEmpty())
130   Записывает в OutErrorMessage значение LOCTEXT("NameEmpty", "Collapsed Graph name cannot be empty")
131   Возвращает false
134 Возвращает true
```

<a id="sym-340165"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::FFunctionsOutlinerCollapsedGraphItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.h, строка 24 · prototype

```
UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::FFunctionsOutlinerCollapsedGraphItem()
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-340166"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::FFunctionsOutlinerCollapsedGraphItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.h, строка 25 · prototype

```
UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::FFunctionsOutlinerCollapsedGraphItem(const FItemData & ItemData)
```

[Разбор связанной реализации](symbols-0341.md#sym-340153)

<a id="sym-340167"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.h, строка 28 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::IsValid() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340154)

Комментарий исходника

```
Begin ISceneOutlinerTreeItem overrides
```

<a id="sym-340168"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.h, строка 29 · prototype

```
FSceneOutlinerTreeItemID UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetID() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340155)

<a id="sym-340169"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetDisplayString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.h, строка 30 · prototype

```
FString UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340156)

<a id="sym-340170"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::CanInteract

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.h, строка 31 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::CanInteract() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-340171"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetPackageName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.h, строка 32 · prototype

```
FString UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetPackageName() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340157)

<a id="sym-340172"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::IsReadOnly

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.h, строка 35 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340158)

<a id="sym-340173"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::SetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.h, строка 36 · function

```
void UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::SetAccessSpecifier(const EAnimNextExportAccessSpecifier & InSpecifier) const
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-340174"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.h, строка 37 · prototype

```
EAnimNextExportAccessSpecifier UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetAccessSpecifier() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340159)

<a id="sym-340175"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::CanSetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.h, строка 38 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::CanSetAccessSpecifier() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340160)

<a id="sym-340176"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetCategoryPath

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.h, строка 39 · prototype

```
FStringView UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetCategoryPath() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340161)

<a id="sym-340177"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetItemIconAndColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.h, строка 40 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::GetItemIconAndColor(const FSlateBrush * & OutBrush,FSlateColor & OutColor) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340162)

<a id="sym-340178"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.h, строка 41 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::Rename(const FText & InNewName) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340163)

<a id="sym-340179"></a>

## UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerCollapsedGraphItem.h, строка 42 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerCollapsedGraphItem::ValidateName(const FText & InNewName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340164)

<a id="sym-340180"></a>

## UE::UAF::Editor::FFunctionsOutlinerOutputColumn::FFunctionsOutlinerOutputColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.cpp, строка 21 · function

```
UE::UAF::Editor::FFunctionsOutlinerOutputColumn::FFunctionsOutlinerOutputColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 21–21

```
21 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
21 Пустое тело функции.
```

<a id="sym-340181"></a>

## UE::UAF::Editor::FFunctionsOutlinerOutputColumn::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.cpp, строка 24 · function

```
FName UE::UAF::Editor::FFunctionsOutlinerOutputColumn::GetID()
```

AST · строки 24–27

```
26 Возвращает FunctionsOutlinerType
```

<a id="sym-340182"></a>

## UE::UAF::Editor::FFunctionsOutlinerOutputColumn::ConstructHeaderRowColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.cpp, строка 29 · function

```
SHeaderRow::FColumn::FArguments UE::UAF::Editor::FFunctionsOutlinerOutputColumn::ConstructHeaderRowColumn()
```

AST · строки 29–49

```
31 Возвращает SHeaderRow::Column(GetColumnID()) .FillWidth(1.0f) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) .ShouldGenerateEmptyWidgetForSpacing(false) [ SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Text(LOCTEXT("OutputLabel", "Output")) .ToolTipText(LOCTEXT("OutputTooltip", "Output type(s) of the function")) ] ]
```

<a id="sym-340183"></a>

## UE::UAF::Editor::SFunctionsOutlinerFunctionOutput::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.cpp, строка 54 · function

```
UE::UAF::Editor::SFunctionsOutlinerFunctionOutput::SLATE_BEGIN_ARGS(SFunctionsOutlinerFunctionOutput)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-340184"></a>

## UE::UAF::Editor::SFunctionsOutlinerFunctionOutput::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.cpp, строка 55 · function

```
UE::UAF::Editor::SFunctionsOutlinerFunctionOutput::SLATE_END_ARGS()
```

Границы Ctags · строки 55–183

```
59 Записывает в WeakTreeItem значение StaticCastSharedRef<FFunctionsOutlinerEntryItem>(InTreeItem.AsShared())
61 Если (URigVMLibraryNode* LibraryNode = InTreeItem.WeakLibraryNode.Get())
63   Записывает в FunctionHeader значение LibraryNode->GetFunctionHeader()
64   Перебор — for (FRigVMGraphFunctionArgument& Argument : FunctionHeader.Arguments)
66     Если (Argument.Direction == ERigVMPinDirection::Output)
68       Вызывает FunctionOutputs.Add(&Argument)
73 Операция — ChildSlot [ SAssignNew(HBox, SHorizontalBox) .ToolTipText_Lambda([this]()-> FText { const FText TooltipFormat(LOCTEXT("SFunctionsOutlinerFunctionOutput_Format", "{0}\n\nOutputs:{1}")); const FString OutputString = [this]() -> FString { if (FunctionOutputs.Num() == 0) { return TEXT("none"); } else { FString TempString; for (const FRigVMGraphFunctionArgument* Output : FunctionOutputs) { if (TempString.Len() > 0) { TempString.Append(TEXT(", ")); } TempString.Appendf(TEXT("%s(%s)"), *Output->DisplayName.ToString(), *Output->CPPType.ToString()); } return TempString; } }(); return FText::Format(TooltipFormat, FText::FromName(FunctionHeader.Name), FText::FromString(OutputString)); }) ]
107 Если (FunctionOutputs.Num() == 0)
109   Операция — HBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(2.0f, 3.0f, 2.0f, 3.0f)) [ SNew(STextBlock) .Text_Lambda([]() -> FText { return LOCTEXT("NoneLabel", "none"); }) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
123 Иначе
123   Если (FunctionOutputs.Num() == 1)
125     Операция — HBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateStatic(&Editor::FUtils::GetFilteredVariableTypeTree)) .TargetPinType_Lambda([Argument = *FunctionOutputs[0]]() -> FEdGraphPinType { FRigVMTemplateArgumentType RigVMArgumentType(Argument.CPPType, Argument.CPPTypeObject.Get()); return UncookedOnly::FUtils::GetPinTypeFromParamType(FAnimNextParamType::FromRigVMTemplateArgument(RigVMArgumentType)); }) .ReadOnly(true) .Schema(GetDefault<UPropertyBagSchema>()) .bAllowArrays(true) .TypeTreeFilter(ETypeTreeFilter::None) .SelectorType(SPinTypeSelector::ESelectorType::None) ]
143     Операция — HBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(4.f, 0.f)) [ SNew(STextBlock) .Text_Lambda([Argument = *FunctionOutputs[0]]() -> FText { return FText::FromName(Argument.DisplayName); }) ]
156   Иначе
156     Если (FunctionOutputs.Num() >= 2)
158       Операция — HBox->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(2.0f, 3.0f, 2.0f, 3.0f)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush(TEXT("Kismet.VariableList.TypeIcon"))) .ColorAndOpacity(GetForegroundColor()) ]
169       Операция — HBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(4.f, 0.f)) [ SNew(STextBlock) .Text_Lambda([]() -> FText { return LOCTEXT("MultipleValuesLabel", "multiple"); }) .ColorAndOpacity(FSlateColor::UseForeground()) ]
```

<a id="sym-340185"></a>

## UE::UAF::Editor::SFunctionsOutlinerFunctionOutput::SLATE_END_ARGS::__anon1837942b0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.cpp, строка 77 · function

```
FText UE::UAF::Editor::SFunctionsOutlinerFunctionOutput::SLATE_END_ARGS::__anon1837942b0102()
```

Лямбда AST · строки 77–104

```
76 Захват лямбды — [this]
78 Объявляет — const FText TooltipFormat(LOCTEXT("SFunctionsOutlinerFunctionOutput_Format", "{0}\n\nOutputs:{1}"));
80 Объявляет — const FString OutputString = [this]() -> FString { if (FunctionOutputs.Num() == 0) { return TEXT("none"); } else { FString TempString; for (const FRigVMGraphFunctionArgument* Output : FunctionOutputs) { if (TempString.Len() > 0) { TempString.Append(TEXT(", ")); } TempString.Appendf(TEXT("%s(%s)"), *Output->DisplayName.ToString(), *Output->CPPType.ToString()); } return TempString; } }();
103 Возвращает FText::Format(TooltipFormat, FText::FromName(FunctionHeader.Name), FText::FromString(OutputString))
```

<a id="sym-340186"></a>

## UE::UAF::Editor::SFunctionsOutlinerFunctionOutput::SLATE_END_ARGS::__anon1837942b0102::__anon1837942b0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.cpp, строка 81 · function

```
FString UE::UAF::Editor::SFunctionsOutlinerFunctionOutput::SLATE_END_ARGS::__anon1837942b0102::__anon1837942b0202()
```

Лямбда AST · строки 81–101

```
80 Захват лямбды — [this]
82 Если (FunctionOutputs.Num() == 0)
84   Возвращает TEXT("none")
86 Иначе
88   Объявляет — FString TempString;
89   Перебор — for (const FRigVMGraphFunctionArgument* Output : FunctionOutputs)
91     Если (TempString.Len() > 0)
93       Вызывает TempString.Append(TEXT(", "))
96     Вызывает TempString.Appendf(TEXT("%s(%s)"), *Output->DisplayName.ToString(), *Output->CPPType.ToString())
99   Возвращает TempString
```

<a id="sym-340187"></a>

## UE::UAF::Editor::SFunctionsOutlinerFunctionOutput::SLATE_END_ARGS::__anon1837942b0302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.cpp, строка 117 · function

```
FText UE::UAF::Editor::SFunctionsOutlinerFunctionOutput::SLATE_END_ARGS::__anon1837942b0302()
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — []
118 Возвращает LOCTEXT("NoneLabel", "none")
```

<a id="sym-340188"></a>

## UE::UAF::Editor::SFunctionsOutlinerFunctionOutput::SLATE_END_ARGS::__anon1837942b0402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.cpp, строка 132 · function

```
FEdGraphPinType UE::UAF::Editor::SFunctionsOutlinerFunctionOutput::SLATE_END_ARGS::__anon1837942b0402()
```

Лямбда AST · строки 132–135

```
131 Захват лямбды — [Argument = *FunctionOutputs[0]]
133 Объявляет — FRigVMTemplateArgumentType RigVMArgumentType(Argument.CPPType, Argument.CPPTypeObject.Get());
134 Возвращает UncookedOnly::FUtils::GetPinTypeFromParamType(FAnimNextParamType::FromRigVMTemplateArgument(RigVMArgumentType))
```

<a id="sym-340189"></a>

## UE::UAF::Editor::SFunctionsOutlinerFunctionOutput::SLATE_END_ARGS::__anon1837942b0502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.cpp, строка 151 · function

```
FText UE::UAF::Editor::SFunctionsOutlinerFunctionOutput::SLATE_END_ARGS::__anon1837942b0502()
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — [Argument = *FunctionOutputs[0]]
152 Возвращает FText::FromName(Argument.DisplayName)
```

<a id="sym-340190"></a>

## UE::UAF::Editor::SFunctionsOutlinerFunctionOutput::SLATE_END_ARGS::__anon1837942b0602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.cpp, строка 177 · function

```
FText UE::UAF::Editor::SFunctionsOutlinerFunctionOutput::SLATE_END_ARGS::__anon1837942b0602()
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — []
178 Возвращает LOCTEXT("MultipleValuesLabel", "multiple")
```

<a id="sym-340191"></a>

## UE::UAF::Editor::FFunctionsOutlinerOutputColumn::ConstructRowWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.cpp, строка 191 · function

```
const TSharedRef<SWidget> UE::UAF::Editor::FFunctionsOutlinerOutputColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef Item,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 191–207

```
193 Объявляет — FOutlinerAssetItem* AssetItem = Item->CastTo<FOutlinerAssetItem>();
194 Если (AssetItem)
196   Возвращает SNullWidget::NullWidget
200 Объявляет — FFunctionsOutlinerEntryItem* TreeItem = Item->CastTo<FFunctionsOutlinerEntryItem>();
201 Если (TreeItem == nullptr)
203   Возвращает SNew(SBox)
206 Возвращает SNew(SFunctionsOutlinerFunctionOutput, *TreeItem, WeakSceneOutliner.Pin().ToSharedRef().Get(), Row)
```

<a id="sym-340192"></a>

## UE::UAF::Editor::FFunctionsOutlinerOutputColumn::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.h, строка 13 · prototype

```
FName UE::UAF::Editor::FFunctionsOutlinerOutputColumn::GetID()
```

[Разбор связанной реализации](symbols-0341.md#sym-340181)

<a id="sym-340193"></a>

## UE::UAF::Editor::FFunctionsOutlinerOutputColumn::FFunctionsOutlinerOutputColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.h, строка 15 · prototype

```
UE::UAF::Editor::FFunctionsOutlinerOutputColumn::FFunctionsOutlinerOutputColumn(ISceneOutliner & SceneOutliner)
```

[Разбор связанной реализации](symbols-0341.md#sym-340180)

<a id="sym-340194"></a>

## UE::UAF::Editor::FFunctionsOutlinerOutputColumn::GetColumnID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.h, строка 18 · function

```
FName UE::UAF::Editor::FFunctionsOutlinerOutputColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает GetID()
```

<a id="sym-340195"></a>

## UE::UAF::Editor::FFunctionsOutlinerOutputColumn::ConstructHeaderRowColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.h, строка 19 · prototype

```
SHeaderRow::FColumn::FArguments UE::UAF::Editor::FFunctionsOutlinerOutputColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0341.md#sym-340182)

<a id="sym-340196"></a>

## UE::UAF::Editor::FFunctionsOutlinerOutputColumn::ConstructRowWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.h, строка 20 · prototype

```
const TSharedRef<SWidget> UE::UAF::Editor::FFunctionsOutlinerOutputColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-0341.md#sym-340191)

<a id="sym-340197"></a>

## UE::UAF::Editor::FFunctionsOutlinerOutputColumn::SupportsSorting

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerColumns.h, строка 21 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerOutputColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-340198"></a>

## UE::UAF::Editor::FFunctionsOutlinerHierarchy::FindOrCreateParentItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerHierarchy.cpp, строка 15 · function

```
FSceneOutlinerTreeItemPtr UE::UAF::Editor::FFunctionsOutlinerHierarchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate)
```

AST · строки 15–113

```
17 Объявляет — FSceneOutlinerTreeItemPtr ParentItem;
19 Объявляет — uint32 ParentHash = INDEX_NONE;
20 Объявляет — FSoftObjectPath OwnerPath;
21 Объявляет — FString CategoryPath;
23 Если (const FFunctionsOutlinerEntryItem* EntryItem = Item.CastTo<FFunctionsOutlinerEntryItem>())
25   Если (URigVMLibraryNode* LibraryNode = EntryItem->WeakLibraryNode.Get())
27     Если (UUAFRigVMAsset* Asset = LibraryNode->GetTypedOuter<UUAFRigVMAsset>())
29       Записывает в OwnerPath значение Asset
32     Объявляет — uint32 CategoryHash = INDEX_NONE;
33     Если (!LibraryNode->GetNodeCategory().IsEmpty())
35       Записывает в CategoryPath значение LibraryNode->GetNodeCategory()
36       Записывает в CategoryHash значение GetTypeHash(LibraryNode->GetNodeCategory())
39     Вызывает check(OwnerPath.IsValid())
40     Записывает в ParentHash значение CategoryHash != INDEX_NONE ? HashCombine(GetTypeHash(OwnerPath), CategoryHash) : GetTypeHash(OwnerPath)
44 Если (const FFunctionsOutlinerCollapsedGraphItem* CollapsedGraphItem = Item.CastTo<FFunctionsOutlinerCollapsedGraphItem>())
46   Если (URigVMLibraryNode* LibraryNode = CollapsedGraphItem->WeakOwningNode.Get())
48     Записывает в ParentHash значение GetTypeHash(LibraryNode)
52 Если (const FFunctionsOutlinerCategoryItem* CategoryItem = Item.CastTo<FFunctionsOutlinerCategoryItem>())
54   Если (UUAFRigVMAsset* Asset = CategoryItem->WeakOwner.Get())
56     Записывает в OwnerPath значение Asset
57     Объявляет — const uint32 AssetHash = GetTypeHash(OwnerPath);
58     Объявляет — const FStringView ParentCategory = CategoryItem->ParentCategoryName;
59     Записывает в CategoryPath значение CategoryItem->ParentCategoryName
60     Записывает в ParentHash значение ParentCategory.Len() ? HashCombine(AssetHash, GetTypeHash(ParentCategory)) : AssetHash
64 Если (const FSceneOutlinerTreeItemPtr* ParentItemPtr = Items.Find(ParentHash))
66   Возвращает *ParentItemPtr
69 Объявляет — TSoftObjectPtr<UUAFRigVMAsset> SoftAsset = Cast<UUAFRigVMAsset>(OwnerPath.ResolveObject());
71 Если (!CategoryPath.IsEmpty())
73   Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData(SoftAsset.Get());
74   Объявляет — const int32 CategoryIndex = 0;
75   Вызывает ensure(CategoryIndex != INDEX_NONE)
77   Объявляет — FStringView ParentCategoryName;
78   Объявляет — FStringView SubCategoryName;
80   Объявляет — int32 Index = INDEX_NONE;
81   Если (CategoryPath.FindLastChar('|', Index))
83     Записывает в ParentCategoryName значение MakeStringView(CategoryPath).Left(Index)
84     Записывает в SubCategoryName значение MakeStringView(CategoryPath).RightChop(Index+1)
86   Иначе
88     Записывает в SubCategoryName значение CategoryPath
91   Если (FSceneOutlinerTreeItemPtr CategoryItem = Mode->CreateItemFor<FFunctionsOutlinerCategoryItem>(FOutlinerCategoryItem::FItemData{UncookedOnly::FUtils::GetAsset<UUAFRigVMAsset>(EditorData), CategoryIndex, SubCategoryName, ParentCategoryName, CategoryPath}, bCreate))
93     Вызывает UE_CLOGF(GOutputHierarchyDebugInformationCvar.GetValueOnAnyThread(),LogAnimation, Warning, "+ FFunctionsOutlinerCategoryItem: %ls  %i", *CategoryPath, 0)
95     Возвращает CategoryItem
98 Иначе
98   Если (OwnerPath.IsValid())
100     Объявляет — TArray<const FSoftObjectPath> SharedVariableSourcePaths;
101     Если (SoftAsset.IsValid())
103       Вызывает RetrieveSharedAssetPaths(SoftAsset, SharedVariableSourcePaths)
104       Если (FSceneOutlinerTreeItemPtr AssetItem = Mode->CreateItemFor<FOutlinerAssetItem>(FOutlinerAssetItem::FItemData{SoftAsset, 0, SharedVariableSourcePaths}, bCreate))
106         Вызывает UE_CLOGF(GOutputHierarchyDebugInformationCvar.GetValueOnAnyThread(),LogAnimation, Warning, "+ FOutlinerAssetItem: %ls  %i", *SoftAsset.GetAssetName(), 0)
107         Возвращает AssetItem
112 Возвращает ParentItem
```

<a id="sym-340199"></a>

## UE::UAF::Editor::FFunctionsOutlinerHierarchy::FFunctionsOutlinerHierarchy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerHierarchy.cpp, строка 115 · function

```
UE::UAF::Editor::FFunctionsOutlinerHierarchy::FFunctionsOutlinerHierarchy(ISceneOutlinerMode * Mode)
```

AST · строки 115–118

```
116 Инициализирует — : FOutlinerHierarchy(Mode)
117 Пустое тело функции.
```

<a id="sym-340200"></a>

## UE::UAF::Editor::FFunctionsOutlinerHierarchy::RecurseCollapseNodeGraphs

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerHierarchy.cpp, строка 120 · function

```
void UE::UAF::Editor::FFunctionsOutlinerHierarchy::RecurseCollapseNodeGraphs(const UUAFRigVMAssetEditorData * EditorData,TArray<FSceneOutlinerTreeItemPtr> & OutItems,URigVMLibraryNode * LibraryNode) const
```

AST · строки 120–135

```
122 Объявляет — int32 SubIndex = 0;
123 Перебор — for (URigVMNode* Node : LibraryNode->GetContainedGraph()->GetNodes())
125   Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(Node))
127     Если (FSceneOutlinerTreeItemPtr CollapsedItem = Mode->CreateItemFor<FFunctionsOutlinerCollapsedGraphItem>(FFunctionsOutlinerCollapsedGraphItem::FItemData{UncookedOnly::FUtils::GetAsset<UUAFRigVMAsset>(EditorData), ++SubIndex, CollapseNode, LibraryNode}))
129       Вызывает OutItems.Add(CollapsedItem)
131       Вызывает RecurseCollapseNodeGraphs(EditorData, OutItems, CollapseNode)
```

<a id="sym-340201"></a>

## UE::UAF::Editor::FFunctionsOutlinerHierarchy::CreateItemsForAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerHierarchy.cpp, строка 137 · function

```
void UE::UAF::Editor::FFunctionsOutlinerHierarchy::CreateItemsForAsset(const UUAFRigVMAssetEditorData * EditorData,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 137–197

```
139 Объявляет — TSet<FString> ParsedCategories;
140 Объявляет — auto RecursivelyAddCategories = [this, &EditorData, &OutItems, &ParsedCategories](const FString InCategoryPath) { const int32 InsertionIndex = OutItems.Num(); FString CategoryPath = InCategoryPath; while (!CategoryPath.IsEmpty()) { FString CategoryParent; FString Category; if (!CategoryPath.Split(TEXT("|"), &CategoryParent, &Category, ESearchCase::IgnoreCase, ESearchDir::FromEnd)) { Category = CategoryPath; } if (!ParsedCategories.Contains(CategoryPath)) { if (auto Item = Mode->CreateItemFor<FFunctionsOutlinerCategoryItem>(FOutlinerCategoryItem::FItemData{UncookedOnly::FUtils::GetAsset<UUAFRigVMAsset>(EditorData), 0, Category, CategoryParent, CategoryPath})) { OutItems.Insert(Item, InsertionIndex); ParsedCategories.Add(CategoryPath); UE_CLOGF(GOutputHierarchyDebugInformationCvar.GetValueOnAnyThread(),LogAnimation, Warning, "+ FFunctionsOutlinerCategoryItem: %ls  %i", *CategoryPath, 0); } } CategoryPath = CategoryParent; } };
170 Если (URigVMFunctionLibrary* FunctionLibrary = EditorData->GetLocalFunctionLibrary())
172   Объявляет — TArray<URigVMLibraryNode*> LibraryNodes = FunctionLibrary->GetFunctions();
174   Объявляет — int32 Index = 0;
175   Перебор — for (URigVMLibraryNode* LibraryNode : LibraryNodes)
177     Если (FSceneOutlinerTreeItemPtr Item = Mode->CreateItemFor<FFunctionsOutlinerEntryItem>(FFunctionsOutlinerEntryItem::FItemData{UncookedOnly::FUtils::GetAsset<UUAFRigVMAsset>(EditorData), Index++, LibraryNode}))
179       Если (FFunctionsOutlinerEntryItem* EntryItem = Item->CastTo<FFunctionsOutlinerEntryItem>())
181         Записывает в EntryItem->SortValue значение Index++
183         Вызывает UE_CLOGF(GOutputHierarchyDebugInformationCvar.GetValueOnAnyThread(), LogAnimation, Warning, "\t- FFunctionsOutlinerEntryItem: %ls %i %ls", *EntryItem->WeakLibraryNode.Get()->GetName(), Index, *LibraryNode->GetNodeCategory())
186       Объявляет — const FString CategoryPath = LibraryNode->GetNodeCategory();
187       Вызывает RecursivelyAddCategories(CategoryPath)
188       Вызывает OutItems.Add(Item)
190       Если (LibraryNode->GetContainedGraph())
192         Вызывает RecurseCollapseNodeGraphs(EditorData, OutItems, LibraryNode)
```

<a id="sym-340202"></a>

## UE::UAF::Editor::FFunctionsOutlinerHierarchy::CreateItemsForAsset::__anonae2ed3890102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerHierarchy.cpp, строка 141 · function

```
UE::UAF::Editor::FFunctionsOutlinerHierarchy::CreateItemsForAsset::__anonae2ed3890102(const FString InCategoryPath)
```

Лямбда AST · строки 141–167

```
140 Захват лямбды — [this, &EditorData, &OutItems, &ParsedCategories]
142 Объявляет — const int32 InsertionIndex = OutItems.Num();
143 Объявляет — FString CategoryPath = InCategoryPath;
144 Цикл с условием — while (!CategoryPath.IsEmpty())
146   Объявляет — FString CategoryParent;
147   Объявляет — FString Category;
149   Если (!CategoryPath.Split(TEXT("|"), &CategoryParent, &Category, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
151     Записывает в Category значение CategoryPath
154   Если (!ParsedCategories.Contains(CategoryPath))
156     Если (auto Item = Mode->CreateItemFor<FFunctionsOutlinerCategoryItem>(FOutlinerCategoryItem::FItemData{UncookedOnly::FUtils::GetAsset<UUAFRigVMAsset>(EditorData), 0, Category, CategoryParent, CategoryPath}))
158       Вызывает OutItems.Insert(Item, InsertionIndex)
159       Вызывает ParsedCategories.Add(CategoryPath)
161       Вызывает UE_CLOGF(GOutputHierarchyDebugInformationCvar.GetValueOnAnyThread(),LogAnimation, Warning, "+ FFunctionsOutlinerCategoryItem: %ls  %i", *CategoryPath, 0)
165   Записывает в CategoryPath значение CategoryParent
```

<a id="sym-340203"></a>

## UE::UAF::Editor::FFunctionsOutlinerHierarchy::FindOrCreateParentItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerHierarchy.h, строка 14 · prototype

```
FSceneOutlinerTreeItemPtr UE::UAF::Editor::FFunctionsOutlinerHierarchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate=false)
```

[Разбор связанной реализации](symbols-0341.md#sym-340198)

<a id="sym-340204"></a>

## UE::UAF::Editor::FFunctionsOutlinerHierarchy::FFunctionsOutlinerHierarchy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerHierarchy.h, строка 16 · prototype

```
UE::UAF::Editor::FFunctionsOutlinerHierarchy::FFunctionsOutlinerHierarchy(ISceneOutlinerMode * Mode)
```

[Разбор связанной реализации](symbols-0341.md#sym-340199)

<a id="sym-340205"></a>

## UE::UAF::Editor::FFunctionsOutlinerHierarchy::CreateItemsForAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerHierarchy.h, строка 17 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerHierarchy::CreateItemsForAsset(const UUAFRigVMAssetEditorData * EditorData,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340201)

<a id="sym-340206"></a>

## UE::UAF::Editor::FFunctionsOutlinerHierarchy::RecurseCollapseNodeGraphs

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerHierarchy.h, строка 19 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerHierarchy::RecurseCollapseNodeGraphs(const UUAFRigVMAssetEditorData * EditorData,TArray<FSceneOutlinerTreeItemPtr> & OutItems,URigVMLibraryNode * LibraryNode) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340200)

<a id="sym-340207"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::FFunctionsOutlinerMode

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 32 · function

```
UE::UAF::Editor::FFunctionsOutlinerMode::FFunctionsOutlinerMode(SCommonOutliner * InFunctionsOutliner,const TSharedRef<UE::Workspace::IWorkspaceEditor> & InWorkspaceEditor)
```

AST · строки 32–192

```
33 Инициализирует — : FCommonOutlinerMode(InFunctionsOutliner, InWorkspaceEditor)
35 Вызывает RegisterDragDropOperationConstructor<FFunctionsOutlinerEntryItem>([](const FSceneOutlinerTreeItemPtr& InItem)-> TSharedPtr<FDragDropOperation> { FFunctionsOutlinerEntryItem* FunctionItem = InItem->CastTo<FFunctionsOutlinerEntryItem>(); check(FunctionItem); if(URigVMLibraryNode* Node = FunctionItem->WeakLibraryNode.Get()) { TSharedPtr<FAnimNextSchemaAction_Function> Action = MakeShared<FAnimNextSchemaAction_Function>(Node); return FFunctionDragDropOp::New(Action, StaticCastSharedRef<FFunctionsOutlinerEntryItem>(FunctionItem->AsShared())); } return nullptr; })
49 Вызывает RegisterDragDropOperationParser<FFunctionDragDropOp>([](FSceneOutlinerDragDropPayload& OutPayload, const FDragDropOperation& InDragDropOperation) { check(InDragDropOperation.IsOfType<FFunctionDragDropOp>()); const FFunctionDragDropOp& FunctionDragDrop = static_cast<const FFunctionDragDropOp&>(InDragDropOperation); OutPayload.DraggedItems.Add(FunctionDragDrop.WeakItem.Pin()); })
57 Вызывает RegisterDragDropOperator<FFunctionsOutlinerEntryItem, FOutlinerCategoryItem, FFunctionDragDropOp>([](const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo) -> FReply { TSharedRef<FFunctionDragDropOp> FuncDragDrop = StaticCastSharedRef<FFunctionDragDropOp>(DragDropOperation); const FOutlinerCategoryItem* DragOverItem = DragOverTreeItem.CastTo<FOutlinerCategoryItem>(); TSharedPtr<FFunctionsOutlinerEntryItem> DropFuncItem = FuncDragDrop->WeakItem.Pin(); if (URigVMLibraryNode* LibraryNode = DropFuncItem->WeakLibraryNode.Get()) { const FText OtherFuncName = FText::FromString(DropFuncItem->GetDisplayString()); const FText ThisFuncCategoryName = FText::FromString(DragOverItem->GetDisplayString()); const UUAFRigVMAssetEditorData* FuncEditorData = LibraryNode->GetTypedOuter<UUAFRigVMAssetEditorData>(); const UUAFRigVMAssetEditorData* CategoryEditorData = UncookedOnly::FUtils::GetEditorData(DragOverItem->WeakOwner.Get()); if (FuncEditorData == CategoryEditorData) { if (LibraryNode->GetNodeCategory() == DragOverItem->CategoryPath) { const FText FormattedMessage = FText::Format(LOCTEXT("FuncAlreadyPartOfCategoryFormat", "{0} is already part of Category {1}"), OtherFuncName, ThisFuncCategoryName); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Incompatible, FormattedMessage); } else if (!LibraryNode->GetNodeCategory().IsEmpty()) { const FText FormattedMessage = FText::Format(LOCTEXT("MoveFuncToCategoryFormat", "Moving {0} to Category {1}"), OtherFuncName, ThisFuncCategoryName); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); } else { const FText FormattedMessage = FText::Format(LOCTEXT("AddFuncToCategoryFormat", "Add {0} to Category {1}"), OtherFuncName, ThisFuncCategoryName); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); } return FReply::Handled(); } } return FReply::Unhandled(); }, [this](ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation) { TSharedRef<const FFunctionDragDropOp> FuncDragDrop = StaticCastSharedRef<const FFunctionDragDropOp>(DragDropOperation); const FOutlinerCategoryItem* DragOverItem = DroppedOnTreeItem.CastTo<FOutlinerCategoryItem>(); TSharedPtr<FFunctionsOutlinerEntryItem> DropFuncItem = FuncDragDrop->WeakItem.Pin(); if (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(DropFuncItem->WeakLibraryNode.Get())) { const FText OtherFuncName = FText::FromString(DropFuncItem->GetDisplayString()); const FText ThisFuncCategoryText = FText::FromString(DragOverItem->GetDisplayString()); const UUAFRigVMAssetEditorData* VariableEditorData = CollapseNode->GetTypedOuter<UUAFRigVMAssetEditorData>(); const UUAFRigVMAssetEditorData* CategoryEditorData = UncookedOnly::FUtils::GetEditorData(DragOverItem->WeakOwner.Get()); if (VariableEditorData && VariableEditorData == CategoryEditorData) { const FText FormattedMessage = FText::Format(LOCTEXT("MoveFuncToCategoryFormat", "Moving {0} to Category {1}"), OtherFuncName, ThisFuncCategoryText); FScopedTransaction Transaction(FormattedMessage); if (URigVMGraph* Model = CollapseNode->GetGraph()) { if (IRigVMClientHost* Host = CollapseNode->GetImplementingOuter<IRigVMClientHost>()) { if (URigVMController* Controller = Host->GetOrCreateController(CollapseNode->GetGraph())) { return Controller->SetNodeCategory(CollapseNode, DragOverItem->CategoryPath, true, false, true); } } } } } return false; })
131 Вызывает RegisterDragDropOperator<FFunctionsOutlinerEntryItem, FOutlinerAssetItem, FFunctionDragDropOp>([](const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo) -> FReply { TSharedRef<FFunctionDragDropOp> FuncDragDrop = StaticCastSharedRef<FFunctionDragDropOp>(DragDropOperation); const FOutlinerAssetItem* DragOverItem = DragOverTreeItem.CastTo<FOutlinerAssetItem>(); TSharedPtr<FFunctionsOutlinerEntryItem> DropFuncItem = FuncDragDrop->WeakItem.Pin(); if (URigVMLibraryNode* LibraryNode = DropFuncItem->WeakLibraryNode.Get()) { const FText OtherFuncName = FText::FromString(DropFuncItem->GetDisplayString()); const FText ThisFuncCategoryText = FText::FromString(DropFuncItem->WeakLibraryNode.Get()->GetNodeCategory()); const UUAFRigVMAssetEditorData* FuncEditorData = LibraryNode->GetTypedOuter<UUAFRigVMAssetEditorData>(); const UUAFRigVMAssetEditorData* AssetEditorData = UncookedOnly::FUtils::GetEditorData(DragOverItem->WeakOwner.Get()); if (FuncEditorData == AssetEditorData) { if (!LibraryNode->GetNodeCategory().IsEmpty()) { const FText FormattedMessage = FText::Format(LOCTEXT("RemoveFuncFromCategoryFormat", "Remove {0} from Category {1}"), OtherFuncName, ThisFuncCategoryText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); return FReply::Handled(); } } } return FReply::Unhandled(); }, [this](ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation) { TSharedRef<const FFunctionDragDropOp> FuncDragDrop = StaticCastSharedRef<const FFunctionDragDropOp>(DragDropOperation); const FOutlinerAssetItem* DragOverItem = DroppedOnTreeItem.CastTo<FOutlinerAssetItem>(); TSharedPtr<FFunctionsOutlinerEntryItem> DropFuncItem = FuncDragDrop->WeakItem.Pin(); if (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(DropFuncItem->WeakLibraryNode.Get())) { const FText OtherFuncName = FText::FromString(DropFuncItem->GetDisplayString()); const FText ThisFuncCategoryText = FText::FromString(CollapseNode->GetNodeCategory()); const UUAFRigVMAssetEditorData* FuncEditorData = CollapseNode->GetTypedOuter<UUAFRigVMAssetEditorData>(); const UUAFRigVMAssetEditorData* AssetEditorData = UncookedOnly::FUtils::GetEditorData(DragOverItem->WeakOwner.Get()); if (FuncEditorData == AssetEditorData) { const FText FormattedMessage = FText::Format(LOCTEXT("RemovingFuncFromCategoryFormat", "Removing {0} from Category {1}"), OtherFuncName, ThisFuncCategoryText); FScopedTransaction Transaction(FormattedMessage); if (URigVMGraph* Model = CollapseNode->GetGraph()) { if (IRigVMClientHost* Host = CollapseNode->GetImplementingOuter<IRigVMClientHost>()) { if (URigVMController* Controller = Host->GetOrCreateController(CollapseNode->GetGraph())) { return Controller->SetNodeCategory(CollapseNode, TEXT(""), true, false, true); } } } } } return false; })
```

<a id="sym-340208"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::FFunctionsOutlinerMode::__anon6c625a0f0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 36 · function

```
TSharedPtr<FDragDropOperation> UE::UAF::Editor::FFunctionsOutlinerMode::FFunctionsOutlinerMode::__anon6c625a0f0102(const FSceneOutlinerTreeItemPtr& InItem)
```

Лямбда AST · строки 36–47

```
35 Захват лямбды — []
37 Объявляет — FFunctionsOutlinerEntryItem* FunctionItem = InItem->CastTo<FFunctionsOutlinerEntryItem>();
38 Вызывает check(FunctionItem)
40 Если (URigVMLibraryNode* Node = FunctionItem->WeakLibraryNode.Get())
42   Объявляет — TSharedPtr<FAnimNextSchemaAction_Function> Action = MakeShared<FAnimNextSchemaAction_Function>(Node);
44   Возвращает FFunctionDragDropOp::New(Action, StaticCastSharedRef<FFunctionsOutlinerEntryItem>(FunctionItem->AsShared()))
46 Возвращает nullptr
```

<a id="sym-340209"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::FFunctionsOutlinerMode::__anon6c625a0f0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 50 · function

```
UE::UAF::Editor::FFunctionsOutlinerMode::FFunctionsOutlinerMode::__anon6c625a0f0202(FSceneOutlinerDragDropPayload& OutPayload, const FDragDropOperation& InDragDropOperation)
```

Лямбда AST · строки 50–55

```
49 Захват лямбды — []
51 Вызывает check(InDragDropOperation.IsOfType<FFunctionDragDropOp>())
52 Объявляет — const FFunctionDragDropOp& FunctionDragDrop = static_cast<const FFunctionDragDropOp&>(InDragDropOperation);
54 Вызывает OutPayload.DraggedItems.Add(FunctionDragDrop.WeakItem.Pin())
```

<a id="sym-340210"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::FFunctionsOutlinerMode::__anon6c625a0f0302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 58 · function

```
FReply UE::UAF::Editor::FFunctionsOutlinerMode::FFunctionsOutlinerMode::__anon6c625a0f0302(const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo)
```

Лямбда AST · строки 58–95

```
57 Захват лямбды — []
59 Объявляет — TSharedRef<FFunctionDragDropOp> FuncDragDrop = StaticCastSharedRef<FFunctionDragDropOp>(DragDropOperation);
60 Объявляет — const FOutlinerCategoryItem* DragOverItem = DragOverTreeItem.CastTo<FOutlinerCategoryItem>();
61 Объявляет — TSharedPtr<FFunctionsOutlinerEntryItem> DropFuncItem = FuncDragDrop->WeakItem.Pin();
63 Если (URigVMLibraryNode* LibraryNode = DropFuncItem->WeakLibraryNode.Get())
65   Объявляет — const FText OtherFuncName = FText::FromString(DropFuncItem->GetDisplayString());
66   Объявляет — const FText ThisFuncCategoryName = FText::FromString(DragOverItem->GetDisplayString());
68   Объявляет — const UUAFRigVMAssetEditorData* FuncEditorData = LibraryNode->GetTypedOuter<UUAFRigVMAssetEditorData>();
69   Объявляет — const UUAFRigVMAssetEditorData* CategoryEditorData = UncookedOnly::FUtils::GetEditorData(DragOverItem->WeakOwner.Get());
71   Если (FuncEditorData == CategoryEditorData)
73     Если (LibraryNode->GetNodeCategory() == DragOverItem->CategoryPath)
75       Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("FuncAlreadyPartOfCategoryFormat", "{0} is already part of Category {1}"), OtherFuncName, ThisFuncCategoryName);
77       Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::Incompatible, FormattedMessage)
79     Иначе
79       Если (!LibraryNode->GetNodeCategory().IsEmpty())
81         Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MoveFuncToCategoryFormat", "Moving {0} to Category {1}"), OtherFuncName, ThisFuncCategoryName);
82         Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
84       Иначе
86         Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("AddFuncToCategoryFormat", "Add {0} to Category {1}"), OtherFuncName, ThisFuncCategoryName);
87         Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
90     Возвращает FReply::Handled()
94 Возвращает FReply::Unhandled()
```

<a id="sym-340211"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::FFunctionsOutlinerMode::__anon6c625a0f0402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 97 · function

```
UE::UAF::Editor::FFunctionsOutlinerMode::FFunctionsOutlinerMode::__anon6c625a0f0402(ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation)
```

Лямбда AST · строки 97–129

```
96 Захват лямбды — [this]
98 Объявляет — TSharedRef<const FFunctionDragDropOp> FuncDragDrop = StaticCastSharedRef<const FFunctionDragDropOp>(DragDropOperation);
99 Объявляет — const FOutlinerCategoryItem* DragOverItem = DroppedOnTreeItem.CastTo<FOutlinerCategoryItem>();
100 Объявляет — TSharedPtr<FFunctionsOutlinerEntryItem> DropFuncItem = FuncDragDrop->WeakItem.Pin();
102 Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(DropFuncItem->WeakLibraryNode.Get()))
104   Объявляет — const FText OtherFuncName = FText::FromString(DropFuncItem->GetDisplayString());
105   Объявляет — const FText ThisFuncCategoryText = FText::FromString(DragOverItem->GetDisplayString());
107   Объявляет — const UUAFRigVMAssetEditorData* VariableEditorData = CollapseNode->GetTypedOuter<UUAFRigVMAssetEditorData>();
108   Объявляет — const UUAFRigVMAssetEditorData* CategoryEditorData = UncookedOnly::FUtils::GetEditorData(DragOverItem->WeakOwner.Get());
110   Если (VariableEditorData && VariableEditorData == CategoryEditorData)
112     Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MoveFuncToCategoryFormat", "Moving {0} to Category {1}"), OtherFuncName, ThisFuncCategoryText);
113     Объявляет — FScopedTransaction Transaction(FormattedMessage);
115     Если (URigVMGraph* Model = CollapseNode->GetGraph())
117       Если (IRigVMClientHost* Host = CollapseNode->GetImplementingOuter<IRigVMClientHost>())
119         Если (URigVMController* Controller = Host->GetOrCreateController(CollapseNode->GetGraph()))
121           Возвращает Controller->SetNodeCategory(CollapseNode, DragOverItem->CategoryPath, true, false, true)
128 Возвращает false
```

<a id="sym-340212"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::FFunctionsOutlinerMode::__anon6c625a0f0502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 132 · function

```
FReply UE::UAF::Editor::FFunctionsOutlinerMode::FFunctionsOutlinerMode::__anon6c625a0f0502(const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo)
```

Лямбда AST · строки 132–158

```
131 Захват лямбды — []
133 Объявляет — TSharedRef<FFunctionDragDropOp> FuncDragDrop = StaticCastSharedRef<FFunctionDragDropOp>(DragDropOperation);
134 Объявляет — const FOutlinerAssetItem* DragOverItem = DragOverTreeItem.CastTo<FOutlinerAssetItem>();
135 Объявляет — TSharedPtr<FFunctionsOutlinerEntryItem> DropFuncItem = FuncDragDrop->WeakItem.Pin();
137 Если (URigVMLibraryNode* LibraryNode = DropFuncItem->WeakLibraryNode.Get())
139   Объявляет — const FText OtherFuncName = FText::FromString(DropFuncItem->GetDisplayString());
140   Объявляет — const FText ThisFuncCategoryText = FText::FromString(DropFuncItem->WeakLibraryNode.Get()->GetNodeCategory());
142   Объявляет — const UUAFRigVMAssetEditorData* FuncEditorData = LibraryNode->GetTypedOuter<UUAFRigVMAssetEditorData>();
143   Объявляет — const UUAFRigVMAssetEditorData* AssetEditorData = UncookedOnly::FUtils::GetEditorData(DragOverItem->WeakOwner.Get());
145   Если (FuncEditorData == AssetEditorData)
147     Если (!LibraryNode->GetNodeCategory().IsEmpty())
149       Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("RemoveFuncFromCategoryFormat", "Remove {0} from Category {1}"), OtherFuncName, ThisFuncCategoryText);
150       Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
152       Возвращает FReply::Handled()
157 Возвращает FReply::Unhandled()
```

<a id="sym-340213"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::FFunctionsOutlinerMode::__anon6c625a0f0602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 160 · function

```
UE::UAF::Editor::FFunctionsOutlinerMode::FFunctionsOutlinerMode::__anon6c625a0f0602(ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation)
```

Лямбда AST · строки 160–191

```
159 Захват лямбды — [this]
161 Объявляет — TSharedRef<const FFunctionDragDropOp> FuncDragDrop = StaticCastSharedRef<const FFunctionDragDropOp>(DragDropOperation);
162 Объявляет — const FOutlinerAssetItem* DragOverItem = DroppedOnTreeItem.CastTo<FOutlinerAssetItem>();
163 Объявляет — TSharedPtr<FFunctionsOutlinerEntryItem> DropFuncItem = FuncDragDrop->WeakItem.Pin();
165 Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(DropFuncItem->WeakLibraryNode.Get()))
167   Объявляет — const FText OtherFuncName = FText::FromString(DropFuncItem->GetDisplayString());
168   Объявляет — const FText ThisFuncCategoryText = FText::FromString(CollapseNode->GetNodeCategory());
170   Объявляет — const UUAFRigVMAssetEditorData* FuncEditorData = CollapseNode->GetTypedOuter<UUAFRigVMAssetEditorData>();
171   Объявляет — const UUAFRigVMAssetEditorData* AssetEditorData = UncookedOnly::FUtils::GetEditorData(DragOverItem->WeakOwner.Get());
173   Если (FuncEditorData == AssetEditorData)
175     Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("RemovingFuncFromCategoryFormat", "Removing {0} from Category {1}"), OtherFuncName, ThisFuncCategoryText);
176     Объявляет — FScopedTransaction Transaction(FormattedMessage);
178     Если (URigVMGraph* Model = CollapseNode->GetGraph())
180       Если (IRigVMClientHost* Host = CollapseNode->GetImplementingOuter<IRigVMClientHost>())
182         Если (URigVMController* Controller = Host->GetOrCreateController(CollapseNode->GetGraph()))
184           Возвращает Controller->SetNodeCategory(CollapseNode, TEXT(""), true, false, true)
190 Возвращает false
```

<a id="sym-340214"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CanRename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 194 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::CanRename() const
```

AST · строки 194–204

```
196 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
197 Если (Selection.Num() == 1)
199   Объявляет — FSceneOutlinerTreeItemPtr ItemToRename = Selection.SelectedItems[0].Pin();
200   Возвращает ItemToRename.IsValid() && CanRenameItem(*ItemToRename) && ItemToRename->CanInteract()
203 Возвращает false
```

<a id="sym-340215"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 206 · function

```
void UE::UAF::Editor::FFunctionsOutlinerMode::Rename() const
```

AST · строки 206–219

```
208 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
209 Если (Selection.Num() == 1)
211   Объявляет — FSceneOutlinerTreeItemPtr ItemToRename = Selection.SelectedItems[0].Pin();
213   Если (ItemToRename.IsValid() && CanRenameItem(*ItemToRename) && ItemToRename->CanInteract())
215     Вызывает SceneOutliner->SetPendingRenameItem(ItemToRename)
216     Вызывает SceneOutliner->ScrollItemIntoView(ItemToRename)
```

<a id="sym-340216"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CanDelete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 221 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::CanDelete() const
```

AST · строки 221–237

```
223 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems = SceneOutliner->GetSelectedItems();
224 Перебор — for(const FSceneOutlinerTreeItemPtr& Item : SelectedItems)
226   Если (const FFunctionsOutlinerEntryItem* FunctionEntry = Item->CastTo<FFunctionsOutlinerEntryItem>())
228     Возвращает true
230   Иначе
230     Если (const FFunctionsOutlinerCategoryItem* CategoryItem = Item->CastTo<FFunctionsOutlinerCategoryItem>())
232       Возвращает true
236 Возвращает false
```

<a id="sym-340217"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::Delete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 239 · function

```
void UE::UAF::Editor::FFunctionsOutlinerMode::Delete() const
```

AST · строки 239–282

```
241 Объявляет — const FSceneOutlinerItemSelection Selection = SceneOutliner->GetSelection();
243 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteFunction", "Delete Function(s)"));
245 Вызывает Selection.ForEachItem<FFunctionsOutlinerEntryItem>([](FFunctionsOutlinerEntryItem& FunctionItem) { if (URigVMLibraryNode* LibraryNode = FunctionItem.WeakLibraryNode.Get()) { if (IRigVMClientHost* Host = LibraryNode->GetImplementingOuter<IRigVMClientHost>()) { URigVMController* Controller = Host->GetController(LibraryNode->GetGraph()); Controller->RemoveFunctionFromLibrary(LibraryNode->GetFName(), true, true); } } })
257 Если (Selection.Num<FFunctionsOutlinerCategoryItem>())
261 Вызывает Selection.ForEachItem<FFunctionsOutlinerCategoryItem>([](FFunctionsOutlinerCategoryItem& FunctionItem) { if (UUAFRigVMAsset* Asset = FunctionItem.WeakOwner.Get()) { UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData(Asset); if (URigVMFunctionLibrary* FunctionLibrary = EditorData->GetLocalFunctionLibrary()) { TArray<URigVMLibraryNode*> LibraryNodes = FunctionLibrary->GetFunctions(); for (URigVMLibraryNode* LibraryNode : LibraryNodes) { if (LibraryNode->GetNodeCategory().StartsWith(FunctionItem.CategoryPath)) { URigVMController* Controller = LibraryNode->GetImplementingOuter<IRigVMClientHost>()->GetController(LibraryNode->GetGraph()); Controller->OpenUndoBracket("Delete Function(s)"); Controller->RemoveFunctionFromLibrary(LibraryNode->GetFName(), true, true); Controller->CloseUndoBracket(); } } } } })
```

<a id="sym-340218"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::Delete::__anon6c625a0f0702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 246 · function

```
UE::UAF::Editor::FFunctionsOutlinerMode::Delete::__anon6c625a0f0702(FFunctionsOutlinerEntryItem& FunctionItem)
```

Лямбда AST · строки 246–255

```
245 Захват лямбды — []
247 Если (URigVMLibraryNode* LibraryNode = FunctionItem.WeakLibraryNode.Get())
249   Если (IRigVMClientHost* Host = LibraryNode->GetImplementingOuter<IRigVMClientHost>())
251     Объявляет — URigVMController* Controller = Host->GetController(LibraryNode->GetGraph());
252     Вызывает Controller->RemoveFunctionFromLibrary(LibraryNode->GetFName(), true, true)
```

<a id="sym-340219"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::Delete::__anon6c625a0f0802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 262 · function

```
UE::UAF::Editor::FFunctionsOutlinerMode::Delete::__anon6c625a0f0802(FFunctionsOutlinerCategoryItem& FunctionItem)
```

Лямбда AST · строки 262–281

```
261 Захват лямбды — []
263 Если (UUAFRigVMAsset* Asset = FunctionItem.WeakOwner.Get())
265   Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData(Asset);
266   Если (URigVMFunctionLibrary* FunctionLibrary = EditorData->GetLocalFunctionLibrary())
268     Объявляет — TArray<URigVMLibraryNode*> LibraryNodes = FunctionLibrary->GetFunctions();
269     Перебор — for (URigVMLibraryNode* LibraryNode : LibraryNodes)
271       Если (LibraryNode->GetNodeCategory().StartsWith(FunctionItem.CategoryPath))
273         Объявляет — URigVMController* Controller = LibraryNode->GetImplementingOuter<IRigVMClientHost>()->GetController(LibraryNode->GetGraph());
274         Вызывает Controller->OpenUndoBracket("Delete Function(s)")
275         Вызывает Controller->RemoveFunctionFromLibrary(LibraryNode->GetFName(), true, true)
276         Вызывает Controller->CloseUndoBracket()
```

<a id="sym-340220"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CanCopy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 284 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::CanCopy() const
```

Возвращает результат FCommonOutlinerMode::CanCopy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает FCommonOutlinerMode::CanCopy()
```

<a id="sym-340221"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CanCut

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 289 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::CanCut() const
```

Возвращает результат FCommonOutlinerMode::CanCut без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает FCommonOutlinerMode::CanCut()
```

<a id="sym-340222"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CanPaste

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 294 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::CanPaste() const
```

Возвращает результат FCommonOutlinerMode::CanPaste без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает FCommonOutlinerMode::CanPaste()
```

<a id="sym-340223"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CanDuplicate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 299 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::CanDuplicate() const
```

AST · строки 299–311

```
301 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems = SceneOutliner->GetSelectedItems();
302 Перебор — for(const FSceneOutlinerTreeItemPtr& Item : SelectedItems)
304   Если (const FFunctionsOutlinerEntryItem* FunctionEntry = Item->CastTo<FFunctionsOutlinerEntryItem>())
306     Возвращает true
310 Возвращает false
```

<a id="sym-340224"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::Duplicate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 313 · function

```
void UE::UAF::Editor::FFunctionsOutlinerMode::Duplicate() const
```

AST · строки 313–358

```
315 Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateFunction", "Duplicate Function(s)"));
317 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems = SceneOutliner->GetSelectedItems();
318 Перебор — for(const FSceneOutlinerTreeItemPtr& Item : SelectedItems)
320   Если (const FFunctionsOutlinerEntryItem* FunctionEntry = Item->CastTo<FFunctionsOutlinerEntryItem>())
322     Если (URigVMLibraryNode* Node = FunctionEntry->WeakLibraryNode.Get())
324       Если (IRigVMClientHost* Host = Node->GetImplementingOuter<IRigVMClientHost>())
326         Если (URigVMGraph* ContainedGraph = Node->GetContainedGraph())
328           Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(ContainedGraph->GetOuter()))
330             Если (URigVMController* Controller = Host->GetOrCreateController(CollapseNode->GetGraph()))
332               Объявляет — TArray<FName> NodeNamesToExport;
333               Вызывает NodeNamesToExport.Add(CollapseNode->GetFName())
334               Объявляет — const FString FunctionNodeText = Controller->ExportNodesToText(NodeNamesToExport);
336               Объявляет — URigVMController* LibraryController = Host->GetOrCreateController(Host->GetLocalFunctionLibrary());
337               Объявляет — TArray<FName> ImportedNodeNames = LibraryController->ImportNodesFromText(FunctionNodeText, true, true);
339               Если (ImportedNodeNames.Num() != 0)
341                 Если (URigVMCollapseNode* NewCollapseNode = Cast<URigVMCollapseNode>(Host->GetLocalFunctionLibrary()->FindFunction(ImportedNodeNames[0])))
344                 Иначе
346                   Вызывает LibraryController->Undo()
357 Вызывает FCommonOutlinerMode::Duplicate()
```

<a id="sym-340225"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::InitToolMenuContext

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 360 · function

```
void UE::UAF::Editor::FFunctionsOutlinerMode::InitToolMenuContext(FToolMenuContext & InOutContext) const
```

AST · строки 360–366

```
362 Вызывает FCommonOutlinerMode::InitToolMenuContext(InOutContext)
364 Объявляет — UFunctionsOutlinerItemMenuContext* FunctionsContext = NewObject<UFunctionsOutlinerItemMenuContext>();
365 Вызывает InOutContext.AddObject(FunctionsContext)
```

<a id="sym-340226"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::Copy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 368 · function

```
void UE::UAF::Editor::FFunctionsOutlinerMode::Copy() const
```

Передаёт управление FCommonOutlinerMode::Copy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает FCommonOutlinerMode::Copy()
```

<a id="sym-340227"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::Cut

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 373 · function

```
void UE::UAF::Editor::FFunctionsOutlinerMode::Cut() const
```

Передаёт управление FCommonOutlinerMode::Cut без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 373–376

```
375 Вызывает FCommonOutlinerMode::Cut()
```

<a id="sym-340228"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::Paste

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 378 · function

```
void UE::UAF::Editor::FFunctionsOutlinerMode::Paste() const
```

Передаёт управление FCommonOutlinerMode::Paste без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 378–381

```
380 Вызывает FCommonOutlinerMode::Paste()
```

<a id="sym-340229"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::HandleItemSelection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 383 · function

```
void UE::UAF::Editor::FFunctionsOutlinerMode::HandleItemSelection(const FSceneOutlinerItemSelection & Selection) const
```

AST · строки 383–414

```
385 Если (TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin())
387   Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems;
388   Вызывает Selection.Get(SelectedItems)
389   Объявляет — TArray<UObject*> EntriesToShow;
390   Вызывает EntriesToShow.Reserve(SelectedItems.Num())
391   Перебор — for(const FSceneOutlinerTreeItemPtr& Item : SelectedItems)
393     Если (FFunctionsOutlinerEntryItem* FunctionItem = Item->CastTo<FFunctionsOutlinerEntryItem>())
395       Если (FunctionItem->WeakLibraryNode.IsValid())
397         Объявляет — const URigVMLibraryNode* FunctionNode = FunctionItem->WeakLibraryNode.Get();
398         Если (URigVMGraph* ContainedGraph = FunctionNode->GetContainedGraph())
400           Если (IRigVMClientHost* Host = FunctionNode->GetImplementingOuter<IRigVMClientHost>())
402             Если (URigVMEdGraph* ContainedEdGraph = Cast<URigVMEdGraph>(Host->GetEditorObjectForRigVMGraph(ContainedGraph)))
404               Вызывает EntriesToShow.Add(ContainedEdGraph)
412   Вызывает WorkspaceEditor->SetDetailsObjects(EntriesToShow)
```

<a id="sym-340230"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::RegisterToolMenus

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 416 · function

```
void UE::UAF::Editor::FFunctionsOutlinerMode::RegisterToolMenus()
```

AST · строки 416–447

```
418 Вызывает FCommonOutlinerMode::RegisterToolMenus()
420 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
422 Если (UToolMenu* Menu = ToolMenus->ExtendMenu(ContextToolMenuName))
424   Объявляет — FToolMenuSection& FunctionsSection = Menu->AddDynamicSection("Functions", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { PopulateNewFunctionToolMenuEntries(InMenu, false); if (const UFunctionsOutlinerItemMenuContext* FunctionOutlinerContext = InMenu->FindContext<UFunctionsOutlinerItemMenuContext>()) { if (const UCommonOutlinerItemMenuContext* OutlinerContext = InMenu->FindContext<UCommonOutlinerItemMenuContext>()) { FToolMenuSection& Section = InMenu->AddSection("Navigation", LOCTEXT("FunctionNavigationLabel", "Navigation"), FToolMenuInsert(FCommonOutlinerMode::ContextToolEntrySectionName, EToolMenuInsertType::Before)); Section.AddMenuEntryWithCommandList(FOutlinerCommands::Get().OpenInNewTab, OutlinerContext->WeakCommandList.Pin()); } } }));
439 Если (UToolMenu* Menu = ToolMenus->ExtendMenu(AddEntryContextMenuName))
442   Вызывает Menu->AddDynamicSection("FunctionsDynamic", FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InMenu) { PopulateNewFunctionToolMenuEntries(InMenu, false); }))
```

<a id="sym-340231"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::RegisterToolMenus::__anon6c625a0f0902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 425 · function

```
UE::UAF::Editor::FFunctionsOutlinerMode::RegisterToolMenus::__anon6c625a0f0902(UToolMenu* InMenu)
```

Лямбда AST · строки 425–436

```
424 Захват лямбды — []
426 Вызывает PopulateNewFunctionToolMenuEntries(InMenu, false)
428 Если (const UFunctionsOutlinerItemMenuContext* FunctionOutlinerContext = InMenu->FindContext<UFunctionsOutlinerItemMenuContext>())
430   Если (const UCommonOutlinerItemMenuContext* OutlinerContext = InMenu->FindContext<UCommonOutlinerItemMenuContext>())
432     Объявляет — FToolMenuSection& Section = InMenu->AddSection("Navigation", LOCTEXT("FunctionNavigationLabel", "Navigation"), FToolMenuInsert(FCommonOutlinerMode::ContextToolEntrySectionName, EToolMenuInsertType::Before));
433     Вызывает Section.AddMenuEntryWithCommandList(FOutlinerCommands::Get().OpenInNewTab, OutlinerContext->WeakCommandList.Pin())
```

<a id="sym-340232"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::RegisterToolMenus::__anon6c625a0f0a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 443 · function

```
UE::UAF::Editor::FFunctionsOutlinerMode::RegisterToolMenus::__anon6c625a0f0a02(UToolMenu* InMenu)
```

Лямбда AST · строки 443–445

```
442 Захват лямбды — [this]
444 Вызывает PopulateNewFunctionToolMenuEntries(InMenu, false)
```

<a id="sym-340233"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::Rebuild

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 449 · function

```
void UE::UAF::Editor::FFunctionsOutlinerMode::Rebuild()
```

AST · строки 449–452

```
451 Записывает в Hierarchy значение CreateHierarchy()
```

<a id="sym-340234"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CreateHierarchy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 454 · function

```
TUniquePtr<ISceneOutlinerHierarchy> UE::UAF::Editor::FFunctionsOutlinerMode::CreateHierarchy()
```

AST · строки 454–457

```
456 Возвращает MakeUnique<FFunctionsOutlinerHierarchy>(this)
```

<a id="sym-340235"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::PopulateNewFunctionToolMenuEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 459 · function

```
void UE::UAF::Editor::FFunctionsOutlinerMode::PopulateNewFunctionToolMenuEntries(UToolMenu * InMenu,bool bAddSeparator)
```

AST · строки 459–496

```
461 Объявляет — const UCommonOutlinerItemMenuContext* OutlinerContext = InMenu->FindContext<UCommonOutlinerItemMenuContext>();
462 Объявляет — const UFunctionsOutlinerItemMenuContext* FunctionsOutliner = InMenu->FindContext<UFunctionsOutlinerItemMenuContext>();
463 Если (OutlinerContext == nullptr || FunctionsOutliner == nullptr)
465   Завершает вызов без значения
468 Если (OutlinerContext->WeakEditorDatas.Num() == 1)
470   Объявляет — FToolMenuSection& Section = InMenu->AddSection("Functions", LOCTEXT("FunctionsSectionLabel", "Functions"), FToolMenuInsert("Assets", EToolMenuInsertType::First));
471   Вызывает Section.AddMenuEntry("AddNewFunction", LOCTEXT("AddFunctionLabel", "Add Function"), LOCTEXT("AddFunctionTooltip", "Adds a new Function"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Function_16x"), FUIAction(FExecuteAction::CreateLambda([WeakOutliner = OutlinerContext->WeakOutliner, WeakEditorDatas=OutlinerContext->WeakEditorDatas]() { if (WeakEditorDatas.Num() == 1) { if (UUAFRigVMAssetEditorData* EditorData = WeakEditorDatas[0].Get()) { FScopedTransaction Transaction(LOCTEXT("AddFunctionTransaction", "Adding new Function")); if (URigVMLibraryNode* NewFunction = EditorData->AddFunction(TEXT("NewFunction"), true)) { // Prompt user to rename added variable in outliner TSharedPtr<SCommonOutliner> SharedOutliner = StaticCastSharedPtr<SCommonOutliner>(WeakOutliner.Pin()); if (SharedOutliner.IsValid()) { // FVariablesOutlinerEntryItem::SharedVariablesEntry is only populated for Struct based SharedVariables const UUAFSharedVariablesEntry* SharedVariablesEntry = nullptr; FSceneOutlinerTreeItemID EntryID = HashCombine(GetTypeHash(NewFunction)); SharedOutliner->OnItemAdded(EntryID, SceneOutliner::ENewItemAction::Select | SceneOutliner::ENewItemAction::Rename); } } } } })) )
```

<a id="sym-340236"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::PopulateNewFunctionToolMenuEntries::__anon6c625a0f0b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 473 · function

```
UE::UAF::Editor::FFunctionsOutlinerMode::PopulateNewFunctionToolMenuEntries::__anon6c625a0f0b02()
```

Лямбда AST · строки 473–493

```
472 Захват лямбды — [WeakOutliner = OutlinerContext->WeakOutliner, WeakEditorDatas=OutlinerContext->WeakEditorDatas]
474 Если (WeakEditorDatas.Num() == 1)
476   Если (UUAFRigVMAssetEditorData* EditorData = WeakEditorDatas[0].Get())
478     Объявляет — FScopedTransaction Transaction(LOCTEXT("AddFunctionTransaction", "Adding new Function"));
479     Если (URigVMLibraryNode* NewFunction = EditorData->AddFunction(TEXT("NewFunction"), true))
482       Объявляет — TSharedPtr<SCommonOutliner> SharedOutliner = StaticCastSharedPtr<SCommonOutliner>(WeakOutliner.Pin());
483       Если (SharedOutliner.IsValid())
486         Объявляет — const UUAFSharedVariablesEntry* SharedVariablesEntry = nullptr;
487         Объявляет — FSceneOutlinerTreeItemID EntryID = HashCombine(GetTypeHash(NewFunction));
488         Вызывает SharedOutliner->OnItemAdded(EntryID, SceneOutliner::ENewItemAction::Select | SceneOutliner::ENewItemAction::Rename)
```

<a id="sym-340237"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 498 · function

```
void UE::UAF::Editor::FFunctionsOutlinerMode::BindCommands(const TSharedRef<FUICommandList> & OutCommandList)
```

AST · строки 498–508

```
500 Вызывает CommandList->MapAction( FOutlinerCommands::Get().OpenInNewTab, FExecuteAction::CreateRaw(this, &FFunctionsOutlinerMode::OpenSelectedFunctionsInNewTab), FCanExecuteAction::CreateRaw(this, &FFunctionsOutlinerMode::CanOpenSelectedFunctionsInNewTab), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &FFunctionsOutlinerMode::CanOpenSelectedFunctionsInNewTab))
507 Вызывает FCommonOutlinerMode::BindCommands(OutCommandList)
```

<a id="sym-340238"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::OnItemDoubleClick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 510 · function

```
void UE::UAF::Editor::FFunctionsOutlinerMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 510–527

```
512 Объявляет — FDocumentTracker::EOpenDocumentCause OpenCause = FDocumentTracker::NavigatingCurrentDocument;
513 Если (const UUAFEditorUserSettings* UAFEditorUserSettings = GetMutableDefault<UUAFEditorUserSettings>())
515   Если (UAFEditorUserSettings->bAutoOpenFunctionsInSeparateTabs)
517     Записывает в OpenCause значение FDocumentTracker::OpenNewDocument
521 Если (OpenFunctionItem(Item, OpenCause))
523   Завершает вызов без значения
526 Вызывает FCommonOutlinerMode::OnItemDoubleClick(Item)
```

<a id="sym-340239"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CanRenameItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 529 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::CanRenameItem(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 529–532

```
531 Возвращает Item.IsA<FFunctionsOutlinerEntryItem>() || Item.IsA<FFunctionsOutlinerCategoryItem>() || Item.IsA<FFunctionsOutlinerCollapsedGraphItem>()
```

<a id="sym-340240"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::UpdateOperationDecorator

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 534 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::UpdateOperationDecorator(const FDragDropEvent & Event,const FSceneOutlinerDragValidationInfo * ValidationInfo) const
```

AST · строки 534–554

```
536 Объявляет — TSharedPtr<FFunctionDragDropOp> GraphDropOp = Event.GetOperationAs<FFunctionDragDropOp>();
537 Если (GraphDropOp.IsValid())
539   Если (ValidationInfo)
541     Объявляет — const FSlateBrush* ValidHoverIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
542     Объявляет — const FSlateBrush* InvalidSymbol = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
543     Вызывает GraphDropOp->SetSimpleFeedbackMessage(ValidationInfo->IsValid() ? ValidHoverIcon : InvalidSymbol, FLinearColor::White, ValidationInfo->ValidationText)
545   Иначе
547     Вызывает GraphDropOp->HoverTargetChanged()
550   Возвращает true
553 Возвращает false
```

<a id="sym-340241"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::OpenFunctionItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 556 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::OpenFunctionItem(const FSceneOutlinerTreeItemPtr Item,FDocumentTracker::EOpenDocumentCause OpenDocumentCause) const
```

AST · строки 556–624

```
558 Если (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin())
560   Объявляет — const Workspace::FWorkspaceDocument& Document = WorkspaceEditor->GetFocusedWorkspaceDocument();
561   Объявляет — FWorkspaceOutlinerItemExport DocumentExport = Document.Export;
562   Если (FFunctionsOutlinerEntryItem* FunctionItem = Item->CastTo<FFunctionsOutlinerEntryItem>())
564     Если (FunctionItem->WeakLibraryNode.IsValid())
566       Объявляет — const URigVMLibraryNode* FunctionNode = FunctionItem->WeakLibraryNode.Get();
567       Объявляет — UUAFRigVMAsset* Asset = FunctionNode->GetTypedOuter<UUAFRigVMAsset>();
568       Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData(Asset);
570       Объявляет — const FWorkspaceOutlinerItemExport RelativeAssetExport = DocumentExport.GetRelativeAssetExport(Asset);
571       Объявляет — const FWorkspaceOutlinerItemExport AssetExport = UncookedOnly::FUtils::MakeAssetReferenceExport(Asset, RelativeAssetExport);
572       Если (AssetExport.GetFirstAssetPath().IsValid() && RelativeAssetExport != AssetExport)
574         Вызывает WorkspaceEditor->OpenExports({UncookedOnly::FUtils::MakeFunctionExport(FunctionNode, AssetExport)}, OpenDocumentCause)
575         Возвращает true
578       Если (URigVMGraph* ContainedGraph = FunctionNode->GetContainedGraph())
580         Если (IRigVMClientHost* Host = FunctionNode->GetImplementingOuter<IRigVMClientHost>())
582           Если (URigVMEdGraph* ContainedEdGraph = Cast<URigVMEdGraph>(Host->GetEditorObjectForRigVMGraph(ContainedGraph)))
584             Вызывает WorkspaceEditor->OpenObjects({ContainedEdGraph}, OpenDocumentCause)
585             Возвращает true
591   Иначе
591     Если (FFunctionsOutlinerCollapsedGraphItem* CollapsedGraphItem = Item->CastTo<FFunctionsOutlinerCollapsedGraphItem>())
593       Если (CollapsedGraphItem->WeakOwningNode.IsValid() && CollapsedGraphItem->WeakCollapseNode.IsValid())
595         Объявляет — const URigVMLibraryNode* FunctionNode = CollapsedGraphItem->WeakOwningNode.Get();
596         Объявляет — UUAFRigVMAsset* Asset = FunctionNode->GetTypedOuter<UUAFRigVMAsset>();
598         Объявляет — const FWorkspaceOutlinerItemExport RelativeAssetExport = DocumentExport.GetRelativeAssetExport(Asset);
599         Объявляет — const FWorkspaceOutlinerItemExport AssetExport = UncookedOnly::FUtils::MakeAssetReferenceExport(Asset, RelativeAssetExport);
600         Если (AssetExport.GetFirstAssetPath().IsValid() && RelativeAssetExport != AssetExport)
602           Объявляет — const FWorkspaceOutlinerItemExport FunctionsExport = UncookedOnly::FUtils::MakeFunctionExport(FunctionNode, AssetExport);
603           Объявляет — const FWorkspaceOutlinerItemExport CollapsedGraphExport = UncookedOnly::FUtils::MakeCollapsedGraphExport(CollapsedGraphItem->WeakCollapseNode.Get(), FunctionsExport);
604           Вызывает WorkspaceEditor->OpenExports({CollapsedGraphExport}, OpenDocumentCause)
605           Возвращает true
608         Если (URigVMGraph* ContainedGraph = CollapsedGraphItem->WeakCollapseNode->GetContainedGraph())
610           Если (IRigVMClientHost* Host = FunctionNode->GetImplementingOuter<IRigVMClientHost>())
612             Если (URigVMEdGraph* ContainedEdGraph = Cast<URigVMEdGraph>(Host->GetEditorObjectForRigVMGraph(ContainedGraph)))
614               Вызывает WorkspaceEditor->OpenObjects({ContainedEdGraph}, OpenDocumentCause)
615               Возвращает true
623 Возвращает false
```

<a id="sym-340242"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::OpenSelectedFunctionsInNewTab

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 626 · function

```
void UE::UAF::Editor::FFunctionsOutlinerMode::OpenSelectedFunctionsInNewTab() const
```

AST · строки 626–633

```
628 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems = SceneOutliner->GetSelectedItems();
629 Перебор — for (const FSceneOutlinerTreeItemPtr& Item : SelectedItems)
631   Вызывает OpenFunctionItem(Item, FDocumentTracker::ForceOpenNewDocument)
```

<a id="sym-340243"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CanOpenSelectedFunctionsInNewTab

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.cpp, строка 635 · function

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::CanOpenSelectedFunctionsInNewTab() const
```

AST · строки 635–651

```
637 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems = SceneOutliner->GetSelectedItems();
638 Перебор — for (const FSceneOutlinerTreeItemPtr& Item : SelectedItems)
640   Если (const FFunctionsOutlinerEntryItem* FunctionEntry = Item->CastTo<FFunctionsOutlinerEntryItem>())
642     Возвращает true
644   Иначе
644     Если (const FFunctionsOutlinerCollapsedGraphItem* CategoryItem = Item->CastTo<FFunctionsOutlinerCollapsedGraphItem>())
646       Возвращает true
650 Возвращает false
```

<a id="sym-340244"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::FFunctionsOutlinerMode

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 15 · prototype

```
UE::UAF::Editor::FFunctionsOutlinerMode::FFunctionsOutlinerMode(SCommonOutliner * InFunctionsOutliner,const TSharedRef<UE::Workspace::IWorkspaceEditor> & InWorkspaceEditor)
```

[Разбор связанной реализации](symbols-0341.md#sym-340207)

<a id="sym-340245"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CanRename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 18 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::CanRename() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340214)

Комментарий исходника

```
Begin FCommonOutlinerMode overrides
```

<a id="sym-340246"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CanDelete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 19 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::CanDelete() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340216)

<a id="sym-340247"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CanCopy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 20 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::CanCopy() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340220)

<a id="sym-340248"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CanCut

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 21 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::CanCut() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340221)

<a id="sym-340249"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CanPaste

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 22 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::CanPaste() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340222)

<a id="sym-340250"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CanDuplicate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 23 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::CanDuplicate() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340223)

<a id="sym-340251"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 24 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerMode::Rename() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340215)

<a id="sym-340252"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::Delete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 25 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerMode::Delete() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340217)

<a id="sym-340253"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::Copy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 26 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerMode::Copy() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340226)

<a id="sym-340254"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::Cut

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 27 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerMode::Cut() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340227)

<a id="sym-340255"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::Paste

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 28 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerMode::Paste() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340228)

<a id="sym-340256"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::Duplicate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 29 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerMode::Duplicate() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340224)

<a id="sym-340257"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::InitToolMenuContext

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 30 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerMode::InitToolMenuContext(FToolMenuContext & InOutContext) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340225)

<a id="sym-340258"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::HandleItemSelection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 31 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerMode::HandleItemSelection(const FSceneOutlinerItemSelection & Selection) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340229)

<a id="sym-340259"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::RegisterToolMenus

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 32 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerMode::RegisterToolMenus()
```

[Разбор связанной реализации](symbols-0341.md#sym-340230)

<a id="sym-340260"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::Rebuild

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 36 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerMode::Rebuild()
```

[Разбор связанной реализации](symbols-0341.md#sym-340233)

Комментарий исходника

```
Begin ISceneOutlinerMode overrides
```

<a id="sym-340261"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::OnItemDoubleClick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 37 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-0341.md#sym-340238)

<a id="sym-340262"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CanRenameItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 38 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::CanRenameItem(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340239)

<a id="sym-340263"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::UpdateOperationDecorator

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 39 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::UpdateOperationDecorator(const FDragDropEvent & Event,const FSceneOutlinerDragValidationInfo * ValidationInfo) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340240)

<a id="sym-340264"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 40 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerMode::BindCommands(const TSharedRef<FUICommandList> & OutCommandList)
```

[Разбор связанной реализации](symbols-0341.md#sym-340237)

<a id="sym-340265"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CreateHierarchy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 42 · prototype

```
TUniquePtr<ISceneOutlinerHierarchy> UE::UAF::Editor::FFunctionsOutlinerMode::CreateHierarchy()
```

[Разбор связанной реализации](symbols-0341.md#sym-340234)

<a id="sym-340266"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::PopulateNewFunctionToolMenuEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 45 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerMode::PopulateNewFunctionToolMenuEntries(UToolMenu * InMenu,bool bAddSeparator)
```

[Разбор связанной реализации](symbols-0341.md#sym-340235)

<a id="sym-340267"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::OpenFunctionItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 48 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::OpenFunctionItem(const FSceneOutlinerTreeItemPtr Item,FDocumentTracker::EOpenDocumentCause OpenDocumentCause=FDocumentTracker::NavigatingCurrentDocument) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340241)

<a id="sym-340268"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::OpenSelectedFunctionsInNewTab

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 49 · prototype

```
void UE::UAF::Editor::FFunctionsOutlinerMode::OpenSelectedFunctionsInNewTab() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340242)

<a id="sym-340269"></a>

## UE::UAF::Editor::FFunctionsOutlinerMode::CanOpenSelectedFunctionsInNewTab

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerMode.h, строка 50 · prototype

```
bool UE::UAF::Editor::FFunctionsOutlinerMode::CanOpenSelectedFunctionsInNewTab() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340243)

<a id="sym-340270"></a>

## UE::UAF::Editor::SFunctionsView::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.cpp, строка 22 · function

```
void UE::UAF::Editor::SFunctionsView::Construct(const FArguments & InArgs,TSharedRef<UE::Workspace::IWorkspaceEditor> InWorkspaceEditor)
```

AST · строки 22–66

```
24 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
25 Записывает в InitOptions.OutlinerIdentifier значение TEXT("AnimNextFunctionsOutliner")
26 Записывает в InitOptions.bShowHeaderRow значение true
27 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0, FCreateSceneOutlinerColumn(), false, 0.5f))
28 Вызывает InitOptions.ColumnMap.Add(FFunctionsOutlinerOutputColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 20, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShared<FFunctionsOutlinerOutputColumn>(InSceneOutliner); }), false, 0.5f))
29 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerSourceControlColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 30, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShared<FSceneOutlinerSourceControlColumn>(InSceneOutliner); }), true))
30 Вызывает InitOptions.ColumnMap.Add(FOutlinerAccessSpecifierColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 40, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShared<FOutlinerAccessSpecifierColumn>(InSceneOutliner); }), false))
32 Записывает в InitOptions.ModeFactory значение FCreateSceneOutlinerMode::CreateLambda([this, WeakWorkspaceEditor=InWorkspaceEditor.ToWeakPtr()](SSceneOutliner* InOutliner) { check(WeakWorkspaceEditor.IsValid()); return new FFunctionsOutlinerMode(static_cast<SCommonOutliner*>(InOutliner), WeakWorkspaceEditor.Pin().ToSharedRef()); })
34 Записывает в FunctionsOutliner значение SNew(UE::UAF::Editor::SCommonOutliner, InitOptions) .BindAssetDelegate_Lambda([WeakThis=StaticCastWeakPtr<SFunctionsView>(AsWeak())](UUAFRigVMAssetEditorData* EditorData) { if (WeakThis.IsValid()) { TSharedPtr<SFunctionsView> SharedView = WeakThis.Pin(); EditorData->ModifiedDelegate.AddSP(SharedView.Get(), &SFunctionsView::OnEditorDataModified); EditorData->RigVMGraphModifiedEvent.AddSP(SharedView.Get(), &SFunctionsView::OnRigVMModified); } }) .UnbindAssetDelegate_Lambda([WeakThis=StaticCastWeakPtr<SFunctionsView>(AsWeak())](UUAFRigVMAssetEditorData* EditorData) { if (WeakThis.IsValid()) { TSharedPtr<SFunctionsView> SharedView = WeakThis.Pin(); EditorData->ModifiedDelegate.RemoveAll(SharedView.Get()); EditorData->RigVMGraphModifiedEvent.RemoveAll(SharedView.Get()); } })
53 Вызывает FunctionsOutliner->SetEnabled(MakeAttributeSP(FunctionsOutliner.Get(), &SCommonOutliner::HasAssets))
55 Вызывает InWorkspaceEditor->OnFocusedDocumentChanged().AddSP(this, &SFunctionsView::HandleFocusedDocumentChanged)
56 Объявляет — const Workspace::FWorkspaceDocument& Document = InWorkspaceEditor->GetFocusedWorkspaceDocument();
57 Вызывает HandleFocusedDocumentChanged(Document)
59 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
60 Вызывает AssetTools.OnAssetPostRename().AddSPLambda(this, [this](const TArray<FAssetRenameData>&){ FunctionsOutliner->UpdateAssets(); })
62 Операция — ChildSlot [ FunctionsOutliner.ToSharedRef() ]
```

<a id="sym-340271"></a>

## UE::UAF::Editor::SFunctionsView::Construct::__anonf0704b250102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.cpp, строка 28 · function

```
UE::UAF::Editor::SFunctionsView::Construct::__anonf0704b250102(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — []
28 Возвращает MakeShared<FFunctionsOutlinerOutputColumn>(InSceneOutliner)
```

<a id="sym-340272"></a>

## UE::UAF::Editor::SFunctionsView::Construct::__anonf0704b250202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.cpp, строка 29 · function

```
UE::UAF::Editor::SFunctionsView::Construct::__anonf0704b250202(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — []
29 Возвращает MakeShared<FSceneOutlinerSourceControlColumn>(InSceneOutliner)
```

<a id="sym-340273"></a>

## UE::UAF::Editor::SFunctionsView::Construct::__anonf0704b250302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.cpp, строка 30 · function

```
UE::UAF::Editor::SFunctionsView::Construct::__anonf0704b250302(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — []
30 Возвращает MakeShared<FOutlinerAccessSpecifierColumn>(InSceneOutliner)
```

<a id="sym-340274"></a>

## UE::UAF::Editor::SFunctionsView::Construct::__anonf0704b250402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.cpp, строка 32 · function

```
UE::UAF::Editor::SFunctionsView::Construct::__anonf0704b250402(SSceneOutliner* InOutliner)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — [this, WeakWorkspaceEditor=InWorkspaceEditor.ToWeakPtr()]
32 Вызывает check(WeakWorkspaceEditor.IsValid())
32 Возвращает new FFunctionsOutlinerMode(static_cast<SCommonOutliner*>(InOutliner), WeakWorkspaceEditor.Pin().ToSharedRef())
```

<a id="sym-340275"></a>

## UE::UAF::Editor::SFunctionsView::Construct::__anonf0704b250502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.cpp, строка 36 · function

```
UE::UAF::Editor::SFunctionsView::Construct::__anonf0704b250502(UUAFRigVMAssetEditorData* EditorData)
```

Лямбда AST · строки 36–43

```
35 Захват лямбды — [WeakThis=StaticCastWeakPtr<SFunctionsView>(AsWeak())]
37 Если (WeakThis.IsValid())
39   Объявляет — TSharedPtr<SFunctionsView> SharedView = WeakThis.Pin();
40   Вызывает EditorData->ModifiedDelegate.AddSP(SharedView.Get(), &SFunctionsView::OnEditorDataModified)
41   Вызывает EditorData->RigVMGraphModifiedEvent.AddSP(SharedView.Get(), &SFunctionsView::OnRigVMModified)
```

<a id="sym-340276"></a>

## UE::UAF::Editor::SFunctionsView::Construct::__anonf0704b250602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.cpp, строка 45 · function

```
UE::UAF::Editor::SFunctionsView::Construct::__anonf0704b250602(UUAFRigVMAssetEditorData* EditorData)
```

Лямбда AST · строки 45–52

```
44 Захват лямбды — [WeakThis=StaticCastWeakPtr<SFunctionsView>(AsWeak())]
46 Если (WeakThis.IsValid())
48   Объявляет — TSharedPtr<SFunctionsView> SharedView = WeakThis.Pin();
49   Вызывает EditorData->ModifiedDelegate.RemoveAll(SharedView.Get())
50   Вызывает EditorData->RigVMGraphModifiedEvent.RemoveAll(SharedView.Get())
```

<a id="sym-340277"></a>

## UE::UAF::Editor::SFunctionsView::Construct::__anonf0704b250702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.cpp, строка 60 · function

```
UE::UAF::Editor::SFunctionsView::Construct::__anonf0704b250702(const TArray<FAssetRenameData>&)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this]
60 Вызывает FunctionsOutliner->UpdateAssets()
```

<a id="sym-340278"></a>

## UE::UAF::Editor::SFunctionsView::OnEditorDataModified

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.cpp, строка 69 · function

```
void UE::UAF::Editor::SFunctionsView::OnEditorDataModified(UUAFRigVMAssetEditorData * InEditorData,EAnimNextEditorDataNotifType InType,UObject * InSubject) const
```

AST · строки 69–87

```
71 Выбор ветви — switch(InType)
73   Ветка EAnimNextEditorDataNotifType::UndoRedo
74   Ветка EAnimNextEditorDataNotifType::VariableCategoryChanged
75   Ветка EAnimNextEditorDataNotifType::CategoryAdded
76   Ветка EAnimNextEditorDataNotifType::CategoryChanged
77   Ветка EAnimNextEditorDataNotifType::CategoryRemoved
78     Вызывает FunctionsOutliner->FullRefresh()
79     Выходит из ближайшего цикла или switch — break;
80   Ветка EAnimNextEditorDataNotifType::EntryAdded
81   Ветка EAnimNextEditorDataNotifType::EntryRemoved
82     Вызывает FunctionsOutliner->UpdateAssets()
83     Выходит из ближайшего цикла или switch — break;
84   Ветка default
85     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-340279"></a>

## UE::UAF::Editor::SFunctionsView::OnRigVMModified

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.cpp, строка 89 · function

```
void UE::UAF::Editor::SFunctionsView::OnRigVMModified(ERigVMGraphNotifType NotifType,URigVMGraph * Graph,UObject * Subject) const
```

AST · строки 89–111

```
91 Выбор ветви — switch(NotifType)
93   Ветка ERigVMGraphNotifType::FunctionRenamed
94   Ветка ERigVMGraphNotifType::LibraryTemplateChanged
95   Ветка ERigVMGraphNotifType::FunctionVariantGuidChanged
96     Вызывает FunctionsOutliner->FullRefresh()
97     Выходит из ближайшего цикла или switch — break;
98   Ветка ERigVMGraphNotifType::NodeAdded
99   Ветка ERigVMGraphNotifType::NodeRemoved
100   Ветка ERigVMGraphNotifType::NodeCategoryChanged
102     Если (Cast<URigVMFunctionLibrary>(Graph) || Cast<URigVMFunctionInterfaceNode>(Subject))
104       Вызывает FunctionsOutliner->FullRefresh()
106     Выходит из ближайшего цикла или switch — break;
108   Ветка default
109     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-340280"></a>

## UE::UAF::Editor::SFunctionsView::SetExportDirectly

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.cpp, строка 113 · function

```
void UE::UAF::Editor::SFunctionsView::SetExportDirectly(const FWorkspaceOutlinerItemExport & InExport) const
```

AST · строки 113–119

```
115 Если (FunctionsOutliner.IsValid())
117   Вызывает FunctionsOutliner->SetExport(InExport)
```

<a id="sym-340281"></a>

## UE::UAF::Editor::SFunctionsView::HandleFocusedDocumentChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.cpp, строка 121 · function

```
void UE::UAF::Editor::SFunctionsView::HandleFocusedDocumentChanged(const UE::Workspace::FWorkspaceDocument & InDocument) const
```

AST · строки 121–125

```
123 Объявляет — const FWorkspaceOutlinerItemExport& Export = InDocument.Export;
124 Вызывает FunctionsOutliner->SetExport(Export)
```

<a id="sym-340282"></a>

## UE::UAF::Editor::FAnimNextFunctionsTabSummoner::FAnimNextFunctionsTabSummoner

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.cpp, строка 128 · function

```
UE::UAF::Editor::FAnimNextFunctionsTabSummoner::FAnimNextFunctionsTabSummoner(TSharedPtr<UE::Workspace::IWorkspaceEditor> InHostingApp)
```

AST · строки 128–142

```
129 Инициализирует — : FWorkflowTabFactory(FunctionsTabName, StaticCastSharedPtr<FAssetEditorToolkit>(InHostingApp))
131 Записывает в TabLabel значение LOCTEXT("AnimNextFunctionsTabLabel", "Functions")
132 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Function_16x")
134 Записывает в ViewMenuDescription значение LOCTEXT("AnimNextFunctionsTabMenuDescription", "Functions")
135 Записывает в ViewMenuTooltip значение LOCTEXT("AnimNextFunctionsTabToolTip", "Shows the Functions tab.")
136 Записывает в bIsSingleton значение true
138 Записывает в FunctionsView значение SNew(SFunctionsView, InHostingApp.ToSharedRef())
140 Объявляет — const Workspace::FWorkspaceDocument& Document = InHostingApp->GetFocusedWorkspaceDocument();
141 Вызывает FunctionsView->FunctionsOutliner->SetExport(Document.Export)
```

<a id="sym-340283"></a>

## UE::UAF::Editor::FAnimNextFunctionsTabSummoner::CreateTabBody

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.cpp, строка 144 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FAnimNextFunctionsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат FunctionsView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает FunctionsView.ToSharedRef()
```

<a id="sym-340284"></a>

## UE::UAF::Editor::FAnimNextFunctionsTabSummoner::GetTabToolTipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.cpp, строка 149 · function

```
FText UE::UAF::Editor::FAnimNextFunctionsTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 149–152

```
151 Возвращает ViewMenuTooltip
```

<a id="sym-340285"></a>

## UE::UAF::Editor::SFunctionsView::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.h, строка 31 · function

```
UE::UAF::Editor::SFunctionsView::SLATE_BEGIN_ARGS(SFunctionsView)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-340286"></a>

## UE::UAF::Editor::SFunctionsView::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.h, строка 32 · prototype

```
UE::UAF::Editor::SFunctionsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-340287"></a>

## UE::UAF::Editor::SFunctionsView::SetExportDirectly

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.h, строка 35 · prototype

```
void UE::UAF::Editor::SFunctionsView::SetExportDirectly(const FWorkspaceOutlinerItemExport & InExport) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340280)

<a id="sym-340288"></a>

## UE::UAF::Editor::SFunctionsView::HandleFocusedDocumentChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.h, строка 37 · prototype

```
void UE::UAF::Editor::SFunctionsView::HandleFocusedDocumentChanged(const UE::Workspace::FWorkspaceDocument & InDocument) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340281)

<a id="sym-340289"></a>

## UE::UAF::Editor::SFunctionsView::OnEditorDataModified

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.h, строка 39 · prototype

```
void UE::UAF::Editor::SFunctionsView::OnEditorDataModified(UUAFRigVMAssetEditorData * InEditorData,EAnimNextEditorDataNotifType InType,UObject * InSubject) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340278)

<a id="sym-340290"></a>

## UE::UAF::Editor::SFunctionsView::OnRigVMModified

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.h, строка 40 · prototype

```
void UE::UAF::Editor::SFunctionsView::OnRigVMModified(ERigVMGraphNotifType NotifType,URigVMGraph * Graph,UObject * Subject) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340279)

<a id="sym-340291"></a>

## UE::UAF::Editor::FAnimNextFunctionsTabSummoner::FAnimNextFunctionsTabSummoner

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.h, строка 49 · prototype

```
UE::UAF::Editor::FAnimNextFunctionsTabSummoner::FAnimNextFunctionsTabSummoner(TSharedPtr<UE::Workspace::IWorkspaceEditor> InHostingApp)
```

[Разбор связанной реализации](symbols-0341.md#sym-340282)

<a id="sym-340292"></a>

## UE::UAF::Editor::FAnimNextFunctionsTabSummoner::CreateTabBody

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.h, строка 53 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FAnimNextFunctionsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340283)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-340293"></a>

## UE::UAF::Editor::FAnimNextFunctionsTabSummoner::GetTabToolTipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Functions/Outliner/FunctionsOutlinerView.h, строка 54 · prototype

```
FText UE::UAF::Editor::FAnimNextFunctionsTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340284)

<a id="sym-340294"></a>

## UE::UAF::Editor::FAnimNextEdGraphCustomization::CustomizeDetails

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/AnimNextEdGraphCustomization.cpp, строка 16 · function

```
void UE::UAF::Editor::FAnimNextEdGraphCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 16–44

```
18 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
19 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
21 Вызывает RigVMGraphDetailCustomizationImpl.Reset()
23 Если (Objects.Num() != 1)
25   Завершает вызов без значения
28 Если (UAnimNextEdGraph* EdGraph = Cast<UAnimNextEdGraph>(Objects[0].Get()))
30   Если (URigVMGraph* Model = EdGraph->GetModel())
32     Объявляет — TWeakPtr<FRigVMEditorBase> WeakEditor;
33     Объявляет — IRigVMClientHost* RigVMClientHost = EdGraph->GetController()->GetClientHost();
34     Вызывает check(RigVMClientHost)
36     Записывает в RigVMGraphDetailCustomizationImpl значение MakeShared<FRigVMGraphDetailCustomizationImpl>()
37     Вызывает RigVMGraphDetailCustomizationImpl->CustomizeDetails(DetailBuilder , Model , RigVMClientHost->GetController(Model) , RigVMClientHost , WeakEditor)
```

<a id="sym-340295"></a>

## UE::UAF::Editor::FAnimNextEdGraphCustomization::FAnimNextEdGraphCustomization

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/AnimNextEdGraphCustomization.h, строка 28 · prototype

```
UE::UAF::Editor::FAnimNextEdGraphCustomization::FAnimNextEdGraphCustomization()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-340296"></a>

## UE::UAF::Editor::FAnimNextEdGraphCustomization::CustomizeDetails

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/AnimNextEdGraphCustomization.h, строка 31 · prototype

```
void UE::UAF::Editor::FAnimNextEdGraphCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0341.md#sym-340294)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-340297"></a>

## FAnimNextGraphPanelPinFactoryEditor::CreatePin

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/AnimNextGraphPanelPinFactory.cpp, строка 13 · function

```
TSharedPtr<SGraphPin> FAnimNextGraphPanelPinFactoryEditor::CreatePin(UEdGraphPin * InPin) const
```

AST · строки 13–39

```
15 Если (URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(InPin->GetOwningNode()))
17   Объявляет — URigVMPin* ModelPin = RigNode->GetModelPinFromPinPath(InPin->GetName());
18   Если (ModelPin)
20     Объявляет — static const FString META_AnimNextModuleEvent("AnimNextModuleEvent");
21     Объявляет — static const FName META_CustomWidget("CustomWidget");
22     Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Name && ModelPin->GetMetaData(META_CustomWidget) == META_AnimNextModuleEvent)
24       Возвращает SNew(UE::UAF::Editor::SGraphPinModuleEvent, InPin)
29 Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
31   Объявляет — const UScriptStruct* Struct = Cast<UScriptStruct>(InPin->PinType.PinSubCategoryObject.Get());
32   Если (Struct && (Struct->IsChildOf<FAnimNextVariableReference>()))
34     Возвращает SNew(UE::UAF::Editor::SGraphPinVariableReference, InPin)
38 Возвращает nullptr
```

<a id="sym-340298"></a>

## FAnimNextGraphPanelPinFactoryEditor::CreatePin

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/AnimNextGraphPanelPinFactory.h, строка 14 · prototype

```
UE_API TSharedPtr<SGraphPin> FAnimNextGraphPanelPinFactoryEditor::CreatePin(UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340297)

Комментарий исходника

```
FGraphPanelPinFactory interface
```

<a id="sym-340299"></a>

## UE::UAF::Editor::SGraphPinModuleEvent::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/SGraphPinModuleEvent.cpp, строка 9 · function

```
void UE::UAF::Editor::SGraphPinModuleEvent::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 9–12

```
11 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-340300"></a>

## UE::UAF::Editor::SGraphPinModuleEvent::GetDefaultValueWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/SGraphPinModuleEvent.cpp, строка 14 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SGraphPinModuleEvent::GetDefaultValueWidget()
```

AST · строки 14–29

```
16 Объявляет — TArray<UObject*> ContextObjects;
17 Вызывает ContextObjects.Add(GraphPinObj->GetOwningNode())
18 Возвращает SNew(SModuleEventPicker) .ContextObjects(ContextObjects) .InitiallySelectedEvent(FName(GraphPinObj->GetDefaultAsString())) .OnEventPicked_Lambda([this](FName InEventName) { GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, InEventName.ToString()); }) .OnGetSelectedEvent_Lambda([this]() { return FName(GraphPinObj->GetDefaultAsString()); })
```

<a id="sym-340301"></a>

## UE::UAF::Editor::SGraphPinModuleEvent::GetDefaultValueWidget::__anonb1c9b92b0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/SGraphPinModuleEvent.cpp, строка 22 · function

```
UE::UAF::Editor::SGraphPinModuleEvent::GetDefaultValueWidget::__anonb1c9b92b0102(FName InEventName)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — [this]
23 Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, InEventName.ToString())
```

<a id="sym-340302"></a>

## UE::UAF::Editor::SGraphPinModuleEvent::GetDefaultValueWidget::__anonb1c9b92b0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/SGraphPinModuleEvent.cpp, строка 26 · function

```
UE::UAF::Editor::SGraphPinModuleEvent::GetDefaultValueWidget::__anonb1c9b92b0202()
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — [this]
27 Возвращает FName(GraphPinObj->GetDefaultAsString())
```

<a id="sym-340303"></a>

## UE::UAF::Editor::SGraphPinModuleEvent::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/SGraphPinModuleEvent.h, строка 13 · function

```
UE::UAF::Editor::SGraphPinModuleEvent::SLATE_BEGIN_ARGS(SGraphPinModuleEvent)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-340304"></a>

## UE::UAF::Editor::SGraphPinModuleEvent::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/SGraphPinModuleEvent.h, строка 14 · prototype

```
UE::UAF::Editor::SGraphPinModuleEvent::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-340305"></a>

## UE::UAF::Editor::SGraphPinModuleEvent::GetDefaultValueWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/SGraphPinModuleEvent.h, строка 19 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::SGraphPinModuleEvent::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0341.md#sym-340300)

<a id="sym-340306"></a>

## UE::UAF::Editor::SModuleEventPicker::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/SModuleEventPicker.cpp, строка 14 · function

```
void UE::UAF::Editor::SModuleEventPicker::Construct(const FArguments & InArgs)
```

AST · строки 14–67

```
16 Вызывает Algo::Transform(InArgs._ContextObjects, ContextObjects, [](UObject* ContextObject){ return TWeakObjectPtr<UObject>(ContextObject); })
18 Вызывает RefreshEntries()
20 Объявляет — TSharedPtr<FName> InitialItem;
21 Перебор — for (const TSharedPtr<FName>& Item : EventNamesSource)
23   Если (InArgs._InitiallySelectedEvent == *Item)
25     Записывает в InitialItem значение Item
26     Выходит из ближайшего цикла или switch — break;
30 Операция — ChildSlot [ SNew(SComboBox<TSharedPtr<FName>>) .ContentPadding(0.0f) .OptionsSource(&EventNamesSource) .InitiallySelectedItem(InitialItem) .OnComboBoxOpening_Lambda([this]() { RefreshEntries(); }) .OnSelectionChanged_Lambda([OnEventPicked = InArgs._OnEventPicked](TSharedPtr<FName> InItem, ESelectInfo::Type InSelectInfo) { if(InItem.IsValid()) { OnEventPicked.ExecuteIfBound(*InItem); } }) .OnGenerateWidget_Lambda([](TSharedPtr<FName> InItem) { return SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromName(InItem.IsValid() ? *InItem : NAME_None)); }) .Content() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([OnGetSelectedEvent = InArgs._OnGetSelectedEvent]() { if (OnGetSelectedEvent.IsBound()) { return FText::FromName(OnGetSelectedEvent.Execute()); } return FText::GetEmpty(); }) ] ]
```

<a id="sym-340307"></a>

## UE::UAF::Editor::SModuleEventPicker::Construct::__anoncd4aeaf00102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/SModuleEventPicker.cpp, строка 16 · function

```
UE::UAF::Editor::SModuleEventPicker::Construct::__anoncd4aeaf00102(UObject* ContextObject)
```

Лямбда AST · строки 16–16

```
16 Захват лямбды — []
16 Возвращает TWeakObjectPtr<UObject>(ContextObject)
```

<a id="sym-340308"></a>

## UE::UAF::Editor::SModuleEventPicker::Construct::__anoncd4aeaf00202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/SModuleEventPicker.cpp, строка 37 · function

```
UE::UAF::Editor::SModuleEventPicker::Construct::__anoncd4aeaf00202()
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [this]
38 Вызывает RefreshEntries()
```

<a id="sym-340309"></a>

## UE::UAF::Editor::SModuleEventPicker::Construct::__anoncd4aeaf00302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/SModuleEventPicker.cpp, строка 41 · function

```
UE::UAF::Editor::SModuleEventPicker::Construct::__anoncd4aeaf00302(TSharedPtr<FName> InItem, ESelectInfo::Type InSelectInfo)
```

Лямбда AST · строки 41–46

```
40 Захват лямбды — [OnEventPicked = InArgs._OnEventPicked]
42 Если (InItem.IsValid())
44   Вызывает OnEventPicked.ExecuteIfBound(*InItem)
```

<a id="sym-340310"></a>

## UE::UAF::Editor::SModuleEventPicker::Construct::__anoncd4aeaf00402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/SModuleEventPicker.cpp, строка 48 · function

```
UE::UAF::Editor::SModuleEventPicker::Construct::__anoncd4aeaf00402(TSharedPtr<FName> InItem)
```

Лямбда AST · строки 48–52

```
47 Захват лямбды — []
49 Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromName(InItem.IsValid() ? *InItem : NAME_None))
```

<a id="sym-340311"></a>

## UE::UAF::Editor::SModuleEventPicker::Construct::__anoncd4aeaf00502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/SModuleEventPicker.cpp, строка 58 · function

```
UE::UAF::Editor::SModuleEventPicker::Construct::__anoncd4aeaf00502()
```

Лямбда AST · строки 58–64

```
57 Захват лямбды — [OnGetSelectedEvent = InArgs._OnGetSelectedEvent]
59 Если (OnGetSelectedEvent.IsBound())
61   Возвращает FText::FromName(OnGetSelectedEvent.Execute())
63 Возвращает FText::GetEmpty()
```

<a id="sym-340312"></a>

## UE::UAF::Editor::SModuleEventPicker::RefreshEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/SModuleEventPicker.cpp, строка 69 · function

```
void UE::UAF::Editor::SModuleEventPicker::RefreshEntries()
```

AST · строки 69–151

```
71 Объявляет — static const FName META_Hidden("Hidden");
73 Объявляет — TArray<FName> EventNames;
74 Вызывает EventNamesSource.Empty()
77 Цикл — for (TObjectIterator<UScriptStruct> It; It; ++It)
79   Объявляет — const UScriptStruct* Struct = *It;
80   Если (Struct->IsChildOf(FRigUnit_AnimNextModuleEventBase::StaticStruct()) && Struct != FRigUnit_AnimNextModuleEventBase::StaticStruct() && !Struct->HasMetaData(META_Hidden))
84     Объявляет — TInstancedStruct<FRigUnit_AnimNextModuleEventBase> StructInstance;
85     Вызывает StructInstance.InitializeAsScriptStruct(Struct)
86     Объявляет — const FRigUnit_AnimNextModuleEventBase& Event = StructInstance.Get();
87     Если (Event.IsTask() && Event.IsUserEvent() && !Event.GetEventName().IsNone())
89       Вызывает EventNames.AddUnique(Event.GetEventName())
95 Перебор — for (TWeakObjectPtr<UObject> WeakObject : ContextObjects)
97   Объявляет — UObject* Object = WeakObject.Get();
98   Если (Object == nullptr)
100     Переходит к следующей итерации — continue;
103   Объявляет — UUAFSystem* Module = Cast<UUAFSystem>(Object);
104   Если (Module == nullptr)
106     Записывает в Module значение Object->GetTypedOuter<UUAFSystem>()
109   Если (Module == nullptr)
111     Переходит к следующей итерации — continue;
114   Объявляет — const URigVM* VM = Module->GetRigVM();
115   Объявляет — const FRigVMByteCode& ByteCode = VM->GetByteCode();
116   Объявляет — const TArray<const FRigVMFunction*>& Functions = VM->GetFunctions();
117   Объявляет — FRigVMInstructionArray Instructions = ByteCode.GetInstructions();
118   Цикл — for (int32 EntryIndex = 0; EntryIndex < ByteCode.NumEntries(); EntryIndex++)
120     Объявляет — const FRigVMByteCodeEntry& Entry = ByteCode.GetEntry(EntryIndex);
121     Объявляет — const FRigVMInstruction& Instruction = Instructions[Entry.InstructionIndex];
122     Объявляет — const FRigVMExecuteOp& Op = ByteCode.GetOpAt<FRigVMExecuteOp>(Instruction);
123     Объявляет — const FRigVMFunction* Function = Functions[Op.CallableIndex];
124     Вызывает check(Function != nullptr)
126     Если (Function->Struct->IsChildOf(FRigUnit_AnimNextModuleEventBase::StaticStruct()) && Function->Struct != FRigUnit_AnimNextModuleEventBase::StaticStruct() && !Function->Struct->HasMetaData(META_Hidden))
130       Объявляет — TInstancedStruct<FRigUnit_AnimNextModuleEventBase> StructInstance;
131       Вызывает StructInstance.InitializeAsScriptStruct(Function->Struct)
132       Объявляет — const FRigUnit_AnimNextModuleEventBase& Event = StructInstance.Get();
133       Если (Event.IsTask() && Event.IsUserEvent() && !Event.GetEventName().IsNone())
135         Вызывает EventNames.AddUnique(Entry.Name)
141 Если (EventNames.Num() == 0)
143   Завершает вызов без значения
146 Вызывает EventNamesSource.Reserve(EventNames.Num())
147 Перебор — for (FName EventName : EventNames)
149   Вызывает EventNamesSource.Add(MakeShared<FName>(EventName))
```

<a id="sym-340313"></a>

## UE::UAF::Editor::SModuleEventPicker::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/SModuleEventPicker.h, строка 16 · function

```
UE::UAF::Editor::SModuleEventPicker::SLATE_BEGIN_ARGS(SModuleEventPicker)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-340314"></a>

## UE::UAF::Editor::SModuleEventPicker::SLATE_ARGUMENT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/SModuleEventPicker.h, строка 18 · prototype

```
UE::UAF::Editor::SModuleEventPicker::SLATE_ARGUMENT(TArray<UObject * >,ContextObjects)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-340315"></a>

## UE::UAF::Editor::SModuleEventPicker::RefreshEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Graph/SModuleEventPicker.h, строка 31 · prototype

```
void UE::UAF::Editor::SModuleEventPicker::RefreshEntries()
```

[Разбор связанной реализации](symbols-0341.md#sym-340312)

<a id="sym-340316"></a>

## UAssetDefinition_AnimNextModule::OpenAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/AnimNextModuleAssetDefinition.cpp, строка 18 · function

```
EAssetCommandResult UAssetDefinition_AnimNextModule::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 18–30

```
20 Объявляет — using namespace UE::UAF::Editor;
21 Объявляет — using namespace UE::Workspace;
23 Перебор — for (UUAFSystem* Asset : OpenArgs.LoadObjects<UUAFSystem>())
25   Объявляет — IWorkspaceEditorModule& WorkspaceEditorModule = FModuleManager::Get().LoadModuleChecked<IWorkspaceEditorModule>("WorkspaceEditor");
26   Вызывает WorkspaceEditorModule.OpenWorkspaceForObject(Asset, EOpenWorkspaceMethod::Default, UAnimNextWorkspaceFactory::StaticClass())
29 Возвращает EAssetCommandResult::Handled
```

<a id="sym-340317"></a>

## UAssetDefinition_AnimNextModule::GetAssetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/AnimNextModuleAssetDefinition.h, строка 18 · function

```
FText UAssetDefinition_AnimNextModule::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "UAFSystem", "UAF System". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает LOCTEXT("UAFSystem", "UAF System")
```

<a id="sym-340318"></a>

## UAssetDefinition_AnimNextModule::GetAssetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/AnimNextModuleAssetDefinition.h, строка 19 · function

```
FLinearColor UAssetDefinition_AnimNextModule::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(128,96,48))
```

<a id="sym-340319"></a>

## UAssetDefinition_AnimNextModule::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/AnimNextModuleAssetDefinition.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimNextModule::GetAssetClass() const
```

Возвращает результат UUAFSystem::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UUAFSystem::StaticClass()
```

<a id="sym-340320"></a>

## UAssetDefinition_AnimNextModule::OpenAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/AnimNextModuleAssetDefinition.h, строка 21 · prototype

```
EAssetCommandResult UAssetDefinition_AnimNextModule::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340316)

<a id="sym-340321"></a>

## UAssetDefinition_AnimNextModule::GetAssetCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/AnimNextModuleAssetDefinition.h, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AnimNextModule::GetAssetCategories() const
```

AST · строки 22–26

```
24 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation, LOCTEXT("UAFSubMenu", "Animation Framework")) };
25 Возвращает Categories
```

<a id="sym-340322"></a>

## UAssetDefinition_AnimNextModule::ShouldSaveExternalPackages

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/AnimNextModuleAssetDefinition.h, строка 27 · function

```
bool UAssetDefinition_AnimNextModule::ShouldSaveExternalPackages() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-340323"></a>

## UUAFSystemFactory::UUAFSystemFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/AnimNextModuleFactory.cpp, строка 14 · function

```
UUAFSystemFactory::UUAFSystemFactory()
```

AST · строки 14–19

```
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение true
18 Записывает в SupportedClass значение UUAFSystem::StaticClass()
```

<a id="sym-340324"></a>

## UUAFSystemFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/AnimNextModuleFactory.cpp, строка 21 · function

```
bool UUAFSystemFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–24

```
23 Возвращает true
```

<a id="sym-340325"></a>

## UUAFSystemFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/AnimNextModuleFactory.cpp, строка 26 · function

```
UObject * UUAFSystemFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 26–52

```
28 Объявляет — EObjectFlags FlagsToUse = Flags | RF_Public | RF_Standalone | RF_Transactional | RF_LoadCompleted;
29 Если (InParent == GetTransientPackage())
31   Обновляет FlagsToUse операцией &= с ~RF_Standalone
34 Объявляет — UUAFSystem* NewModule = NewObject<UUAFSystem>(InParent, Class, Name, FlagsToUse);
37 Объявляет — UUAFSystem_EditorData* EditorData = NewObject<UUAFSystem_EditorData>(NewModule, TEXT("EditorData"), RF_Transactional);
38 Записывает в NewModule->EditorData значение EditorData
39 Вызывает EditorData->Initialize(/*bRecompileVM*/false)
41 Объявляет — UAnimNextEventGraphEntry* GraphEntry = EditorData->AddEventGraph(UUAFSystem_EditorData::DefaultEventGraphName, FRigUnit_AnimNextInitializeEvent::StaticStruct());
43 Объявляет — URigVMController* Controller = EditorData->GetController(GraphEntry->Graph);
44 Вызывает Controller->AddUnitNode(FRigUnit_AnimNextPrePhysicsEvent::StaticStruct(), FRigVMStruct::ExecuteName, FVector2D(0.0f, 200.0f), FString(), false)
47 Вызывает UE::UAF::UncookedOnly::Compilation::RequestAssetCompilation(NewModule)
49 Вызывает check(!EditorData->bErrorsDuringCompilation)
51 Возвращает NewModule
```

<a id="sym-340326"></a>

## UE::UAF::Editor::FModuleEventPropertyTypeIdentifier::IsPropertyTypeCustomized

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/ModuleEventPropertyCustomization.cpp, строка 22 · function

```
bool UE::UAF::Editor::FModuleEventPropertyTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InPropertyHandle) const
```

AST · строки 22–27

```
24 Объявляет — static const FString META_AnimNextModuleEvent("AnimNextModuleEvent");
25 Объявляет — static const FName META_CustomWidget("CustomWidget");
26 Возвращает InPropertyHandle.GetMetaData(META_CustomWidget) == META_AnimNextModuleEvent
```

<a id="sym-340327"></a>

## UE::UAF::Editor::FModuleEventPropertyCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/ModuleEventPropertyCustomization.cpp, строка 29 · function

```
void UE::UAF::Editor::FModuleEventPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 29–74

```
31 Объявляет — TArray<UObject*> Objects;
32 Вызывает InPropertyHandle->GetOuterObjects(Objects)
34 Объявляет — FName SelectedValue;
35 Вызывает InPropertyHandle->GetValue(SelectedValue)
36 Объявляет — TWeakPtr<IPropertyHandle> WeakPropertyHandle = InPropertyHandle;
38 Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SModuleEventPicker) .ContextObjects(Objects) .InitiallySelectedEvent(SelectedValue) .OnEventPicked_Lambda([WeakPropertyHandle](FName InEventName) { if (TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin()) { PropertyHandle->SetValue(InEventName); } }) .OnGetSelectedEvent_Lambda([WeakPropertyHandle]() { if (TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin()) { FName Value; if (PropertyHandle->GetValue(Value) == FPropertyAccess::MultipleValues) { return FName(*LOCTEXT("MultipleValues", "Multiple Values").ToString()); } else { return Value; } } return FName(); }) ]
```

<a id="sym-340328"></a>

## UE::UAF::Editor::FModuleEventPropertyCustomization::CustomizeHeader::__anond79799b10102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/ModuleEventPropertyCustomization.cpp, строка 50 · function

```
UE::UAF::Editor::FModuleEventPropertyCustomization::CustomizeHeader::__anond79799b10102(FName InEventName)
```

Лямбда AST · строки 50–55

```
49 Захват лямбды — [WeakPropertyHandle]
51 Если (TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin())
53   Вызывает PropertyHandle->SetValue(InEventName)
```

<a id="sym-340329"></a>

## UE::UAF::Editor::FModuleEventPropertyCustomization::CustomizeHeader::__anond79799b10202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/ModuleEventPropertyCustomization.cpp, строка 57 · function

```
UE::UAF::Editor::FModuleEventPropertyCustomization::CustomizeHeader::__anond79799b10202()
```

Лямбда AST · строки 57–72

```
56 Захват лямбды — [WeakPropertyHandle]
58 Если (TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin())
60   Объявляет — FName Value;
61   Если (PropertyHandle->GetValue(Value) == FPropertyAccess::MultipleValues)
63     Возвращает FName(*LOCTEXT("MultipleValues", "Multiple Values").ToString())
65   Иначе
67     Возвращает Value
71 Возвращает FName()
```

<a id="sym-340330"></a>

## UE::UAF::Editor::FModuleEventPropertyCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/ModuleEventPropertyCustomization.cpp, строка 76 · function

```
void UE::UAF::Editor::FModuleEventPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 76–79

```
77 Пустое тело функции.
```

<a id="sym-340331"></a>

## UE::UAF::Editor::FModuleEventPropertyTypeIdentifier::IsPropertyTypeCustomized

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/ModuleEventPropertyCustomization.h, строка 13 · prototype

```
bool UE::UAF::Editor::FModuleEventPropertyTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340326)

<a id="sym-340332"></a>

## UE::UAF::Editor::FModuleEventPropertyCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/ModuleEventPropertyCustomization.h, строка 20 · prototype

```
void UE::UAF::Editor::FModuleEventPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0341.md#sym-340327)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-340333"></a>

## UE::UAF::Editor::FModuleEventPropertyCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Module/ModuleEventPropertyCustomization.h, строка 21 · prototype

```
void UE::UAF::Editor::FModuleEventPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0341.md#sym-340330)

<a id="sym-340334"></a>

## UE::UAF::Editor::FOutOfDateAssetCompilation::HandleOutOfDateAssets_Internal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/PIEAssetCompilationHandler.h, строка 13 · prototype

```
bool UE::UAF::Editor::FOutOfDateAssetCompilation::HandleOutOfDateAssets_Internal(const FRequestPlaySessionParams & InPlaySessionParams,TArray<UObject * > & OutAssetsWithErrors) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339344)

<a id="sym-340335"></a>

## UE::UAF::Editor::FActorLocatorEditor::GetLocatorFragmentEditorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.cpp, строка 17 · function

```
UE::UniversalObjectLocator::ELocatorFragmentEditorType UE::UAF::Editor::FActorLocatorEditor::GetLocatorFragmentEditorType() const
```

AST · строки 17–20

```
19 Возвращает UE::UniversalObjectLocator::ELocatorFragmentEditorType::Absolute
```

<a id="sym-340336"></a>

## UE::UAF::Editor::FActorLocatorEditor::IsAllowedInContext

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.cpp, строка 22 · function

```
bool UE::UAF::Editor::FActorLocatorEditor::IsAllowedInContext(FName InContextName) const
```

AST · строки 22–25

```
24 Возвращает InContextName == "UAFContext"
```

<a id="sym-340337"></a>

## UE::UAF::Editor::FActorLocatorEditor::IsDragSupported

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.cpp, строка 27 · function

```
bool UE::UAF::Editor::FActorLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–30

```
29 Возвращает false
```

<a id="sym-340338"></a>

## UE::UAF::Editor::FActorLocatorEditor::ResolveDragOperation

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.cpp, строка 32 · function

```
UObject * UE::UAF::Editor::FActorLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 32–35

```
34 Возвращает nullptr
```

<a id="sym-340339"></a>

## UE::UAF::Editor::FActorLocatorEditor::MakeEditUI

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.cpp, строка 37 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FActorLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–40

```
39 Возвращает nullptr
```

<a id="sym-340340"></a>

## UE::UAF::Editor::FActorLocatorEditor::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.cpp, строка 42 · function

```
FText UE::UAF::Editor::FActorLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment) const
```

Возвращает результат LOCTEXT с аргументами "AnimNextActorLocatorName", "Current Actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает LOCTEXT("AnimNextActorLocatorName", "Current Actor")
```

<a id="sym-340341"></a>

## UE::UAF::Editor::FActorLocatorEditor::GetDisplayTooltip

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.cpp, строка 47 · function

```
FText UE::UAF::Editor::FActorLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment) const
```

Возвращает результат LOCTEXT с аргументами "AnimNextActorLocatorTooltip", "The current actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает LOCTEXT("AnimNextActorLocatorTooltip", "The current actor")
```

<a id="sym-340342"></a>

## UE::UAF::Editor::FActorLocatorEditor::GetDisplayIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.cpp, строка 52 · function

```
FSlateIcon UE::UAF::Editor::FActorLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 52–55

```
54 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Actor")
```

<a id="sym-340343"></a>

## UE::UAF::Editor::FActorLocatorEditor::ResolveClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.cpp, строка 57 · function

```
UClass * UE::UAF::Editor::FActorLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

Возвращает результат AActor::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает AActor::StaticClass()
```

<a id="sym-340344"></a>

## UE::UAF::Editor::FActorLocatorEditor::MakeDefaultLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.cpp, строка 62 · function

```
FUniversalObjectLocatorFragment UE::UAF::Editor::FActorLocatorEditor::MakeDefaultLocatorFragment() const
```

AST · строки 62–66

```
64 Объявляет — FUniversalObjectLocatorFragment NewFragment(FAnimNextActorLocatorFragment::FragmentType);
65 Возвращает NewFragment
```

<a id="sym-340345"></a>

## UE::UAF::Editor::FActorLocatorEditor::GetLocatorFragmentEditorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.h, строка 14 · prototype

```
UE::UniversalObjectLocator::ELocatorFragmentEditorType UE::UAF::Editor::FActorLocatorEditor::GetLocatorFragmentEditorType() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340335)

Комментарий исходника

```
ILocatorFragmentEditor interface
```

<a id="sym-340346"></a>

## UE::UAF::Editor::FActorLocatorEditor::IsAllowedInContext

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.h, строка 15 · prototype

```
bool UE::UAF::Editor::FActorLocatorEditor::IsAllowedInContext(FName InContextName) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340336)

<a id="sym-340347"></a>

## UE::UAF::Editor::FActorLocatorEditor::IsDragSupported

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.h, строка 16 · prototype

```
bool UE::UAF::Editor::FActorLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340337)

<a id="sym-340348"></a>

## UE::UAF::Editor::FActorLocatorEditor::ResolveDragOperation

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.h, строка 17 · prototype

```
UObject * UE::UAF::Editor::FActorLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340338)

<a id="sym-340349"></a>

## UE::UAF::Editor::FActorLocatorEditor::MakeEditUI

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.h, строка 18 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::FActorLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

[Разбор связанной реализации](symbols-0341.md#sym-340339)

<a id="sym-340350"></a>

## UE::UAF::Editor::FActorLocatorEditor::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.h, строка 19 · prototype

```
FText UE::UAF::Editor::FActorLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340340)

<a id="sym-340351"></a>

## UE::UAF::Editor::FActorLocatorEditor::GetDisplayTooltip

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.h, строка 20 · prototype

```
FText UE::UAF::Editor::FActorLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340341)

<a id="sym-340352"></a>

## UE::UAF::Editor::FActorLocatorEditor::GetDisplayIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.h, строка 21 · prototype

```
FSlateIcon UE::UAF::Editor::FActorLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340342)

<a id="sym-340353"></a>

## UE::UAF::Editor::FActorLocatorEditor::ResolveClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.h, строка 22 · prototype

```
UClass * UE::UAF::Editor::FActorLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340343)

<a id="sym-340354"></a>

## UE::UAF::Editor::FActorLocatorEditor::MakeDefaultLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextActorLocatorEditor.h, строка 23 · prototype

```
FUniversalObjectLocatorFragment UE::UAF::Editor::FActorLocatorEditor::MakeDefaultLocatorFragment() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340344)

<a id="sym-340355"></a>

## UE::UAF::Editor::SComponentLocatorEditor::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.cpp, строка 25 · function

```
UE::UAF::Editor::SComponentLocatorEditor::SLATE_BEGIN_ARGS(SComponentLocatorEditor)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-340356"></a>

## UE::UAF::Editor::SComponentLocatorEditor::FComponentFilter::IsClassAllowed

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.cpp, строка 31 · function

```
bool UE::UAF::Editor::SComponentLocatorEditor::FComponentFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 31–34

```
33 Возвращает InClass->IsChildOf(UActorComponent::StaticClass())
```

<a id="sym-340357"></a>

## UE::UAF::Editor::SComponentLocatorEditor::FComponentFilter::IsUnloadedClassAllowed

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.cpp, строка 36 · function

```
bool UE::UAF::Editor::SComponentLocatorEditor::FComponentFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-340358"></a>

## UE::UAF::Editor::SComponentLocatorEditor::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.cpp, строка 42 · function

```
void UE::UAF::Editor::SComponentLocatorEditor::Construct(const FArguments & InArgs,TSharedPtr<UE::UniversalObjectLocator::IFragmentEditorHandle> InHandle)
```

AST · строки 42–61

```
44 Записывает в WeakHandle значение InHandle
45 Записывает в CurrentClass значение InHandle->GetResolvedClass() ? InHandle->GetResolvedClass() : InHandle->GetContextClass()
47 Объявляет — FClassViewerInitializationOptions Options;
48 Вызывает Options.ClassFilters.Add(MakeShared<FComponentFilter>())
49 Записывает в Options.InitiallySelectedClass значение const_cast<UClass*>(CurrentClass)
50 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
52 Операция — ChildSlot [ SNew(SBox) .WidthOverride(400.0f) .HeightOverride(400.0f) [ ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateRaw(this, &SComponentLocatorEditor::HandleClassPicked)) ] ]
```

<a id="sym-340359"></a>

## UE::UAF::Editor::SComponentLocatorEditor::HandleClassPicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.cpp, строка 63 · function

```
void UE::UAF::Editor::SComponentLocatorEditor::HandleClassPicked(UClass * InClass)
```

AST · строки 63–77

```
65 Если (InClass != CurrentClass)
67   Если (TSharedPtr<UE::UniversalObjectLocator::IFragmentEditorHandle> Handle = WeakHandle.Pin())
69     Объявляет — FUniversalObjectLocatorFragment NewFragment(FAnimNextComponentLocatorFragment::FragmentType);
70     Объявляет — FAnimNextComponentLocatorFragment* Payload = NewFragment.GetPayloadAs(FAnimNextComponentLocatorFragment::FragmentType);
71     Записывает в Payload->Path значение InClass
72     Вызывает Handle->SetValue(NewFragment)
75   Записывает в CurrentClass значение InClass
```

<a id="sym-340360"></a>

## UE::UAF::Editor::FComponentLocatorEditor::GetLocatorFragmentEditorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.cpp, строка 85 · function

```
UE::UniversalObjectLocator::ELocatorFragmentEditorType UE::UAF::Editor::FComponentLocatorEditor::GetLocatorFragmentEditorType() const
```

AST · строки 85–88

```
87 Возвращает UE::UniversalObjectLocator::ELocatorFragmentEditorType::Relative
```

<a id="sym-340361"></a>

## UE::UAF::Editor::FComponentLocatorEditor::IsAllowedInContext

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.cpp, строка 90 · function

```
bool UE::UAF::Editor::FComponentLocatorEditor::IsAllowedInContext(FName InContextName) const
```

AST · строки 90–93

```
92 Возвращает InContextName == "UAFContext"
```

<a id="sym-340362"></a>

## UE::UAF::Editor::FComponentLocatorEditor::IsDragSupported

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.cpp, строка 95 · function

```
bool UE::UAF::Editor::FComponentLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–98

```
97 Возвращает false
```

<a id="sym-340363"></a>

## UE::UAF::Editor::FComponentLocatorEditor::ResolveDragOperation

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.cpp, строка 100 · function

```
UObject * UE::UAF::Editor::FComponentLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 100–103

```
102 Возвращает nullptr
```

<a id="sym-340364"></a>

## UE::UAF::Editor::FComponentLocatorEditor::MakeEditUI

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.cpp, строка 105 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FComponentLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

Возвращает результат SNew с аргументами SComponentLocatorEditor, InParameters.Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает SNew(SComponentLocatorEditor, InParameters.Handle)
```

<a id="sym-340365"></a>

## UE::UAF::Editor::FComponentLocatorEditor::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.cpp, строка 110 · function

```
FText UE::UAF::Editor::FComponentLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 110–124

```
112 Если (InFragment != nullptr)
114   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FAnimNextComponentLocatorFragment::FragmentType)
115   Объявляет — const FAnimNextComponentLocatorFragment* Payload = InFragment->GetPayloadAs(FAnimNextComponentLocatorFragment::FragmentType);
116   Если (Payload && Payload->Path.IsValid())
118     Объявляет — static const FTextFormat Format(LOCTEXT("ComponentLabelFormat", "Get {0}"));
119     Возвращает FText::Format(Format, FText::FromString(Payload->Path.GetAssetName()))
123 Возвращает LOCTEXT("AnimationEntityComponentLocatorName", "Component")
```

<a id="sym-340366"></a>

## UE::UAF::Editor::FComponentLocatorEditor::GetDisplayTooltip

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.cpp, строка 126 · function

```
FText UE::UAF::Editor::FComponentLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 126–140

```
128 Если (InFragment != nullptr)
130   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FAnimNextComponentLocatorFragment::FragmentType)
131   Объявляет — const FAnimNextComponentLocatorFragment* Payload = InFragment->GetPayloadAs(FAnimNextComponentLocatorFragment::FragmentType);
132   Если (Payload && Payload->Path.IsValid())
134     Объявляет — static const FTextFormat Format(LOCTEXT("ComponentTooltipFormat", "Get the first component of type '{0}'"));
135     Возвращает FText::Format(Format, FText::FromString(Payload->Path.GetAssetName()))
139 Возвращает LOCTEXT("AnimationEntityComponentLocatorTooltip", "An actor component of a selected class")
```

<a id="sym-340367"></a>

## UE::UAF::Editor::FComponentLocatorEditor::GetDisplayIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.cpp, строка 142 · function

```
FSlateIcon UE::UAF::Editor::FComponentLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 142–160

```
144 Объявляет — static const FName ActorComponentClassIconName("ClassIcon." + UActorComponent::StaticClass()->GetName());
145 Если (InFragment != nullptr)
147   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FAnimNextComponentLocatorFragment::FragmentType)
148   Объявляет — const FAnimNextComponentLocatorFragment* Payload = InFragment->GetPayloadAs(FAnimNextComponentLocatorFragment::FragmentType);
149   Если (Payload && Payload->Path.IsValid())
151     Если (UClass* Class = Cast<UClass>(Payload->Path.ResolveObject()))
153       Объявляет — const FName ComponentClassIconName("ClassIcon." + Class->GetName());
154       Вызывает FSlateIcon(FAppStyle::GetAppStyleSetName(), ComponentClassIconName)
159 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), ActorComponentClassIconName)
```

<a id="sym-340368"></a>

## UE::UAF::Editor::FComponentLocatorEditor::ResolveClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.cpp, строка 162 · function

```
UClass * UE::UAF::Editor::FComponentLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

AST · строки 162–172

```
164 Вызывает ensure(InFragment.GetFragmentTypeHandle() == FAnimNextComponentLocatorFragment::FragmentType)
165 Объявляет — const FAnimNextComponentLocatorFragment* Payload = InFragment.GetPayloadAs(FAnimNextComponentLocatorFragment::FragmentType);
166 Если (Payload && Payload->Path.IsValid())
168   Возвращает Cast<UClass>(Payload->Path.ResolveObject())
171 Возвращает UActorComponent::StaticClass()
```

<a id="sym-340369"></a>

## UE::UAF::Editor::FComponentLocatorEditor::MakeDefaultLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.cpp, строка 174 · function

```
FUniversalObjectLocatorFragment UE::UAF::Editor::FComponentLocatorEditor::MakeDefaultLocatorFragment() const
```

AST · строки 174–178

```
176 Объявляет — FUniversalObjectLocatorFragment NewFragment(FAnimNextComponentLocatorFragment::FragmentType);
177 Возвращает NewFragment
```

<a id="sym-340370"></a>

## UE::UAF::Editor::FComponentLocatorEditor::GetLocatorFragmentEditorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.h, строка 14 · prototype

```
UE::UniversalObjectLocator::ELocatorFragmentEditorType UE::UAF::Editor::FComponentLocatorEditor::GetLocatorFragmentEditorType() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340360)

Комментарий исходника

```
ILocatorFragmentEditor interface
```

<a id="sym-340371"></a>

## UE::UAF::Editor::FComponentLocatorEditor::IsAllowedInContext

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.h, строка 15 · prototype

```
bool UE::UAF::Editor::FComponentLocatorEditor::IsAllowedInContext(FName InContextName) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340361)

<a id="sym-340372"></a>

## UE::UAF::Editor::FComponentLocatorEditor::IsDragSupported

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.h, строка 16 · prototype

```
bool UE::UAF::Editor::FComponentLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340362)

<a id="sym-340373"></a>

## UE::UAF::Editor::FComponentLocatorEditor::ResolveDragOperation

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.h, строка 17 · prototype

```
UObject * UE::UAF::Editor::FComponentLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340363)

<a id="sym-340374"></a>

## UE::UAF::Editor::FComponentLocatorEditor::MakeEditUI

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.h, строка 18 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::FComponentLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

[Разбор связанной реализации](symbols-0341.md#sym-340364)

<a id="sym-340375"></a>

## UE::UAF::Editor::FComponentLocatorEditor::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.h, строка 19 · prototype

```
FText UE::UAF::Editor::FComponentLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340365)

<a id="sym-340376"></a>

## UE::UAF::Editor::FComponentLocatorEditor::GetDisplayTooltip

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.h, строка 20 · prototype

```
FText UE::UAF::Editor::FComponentLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340366)

<a id="sym-340377"></a>

## UE::UAF::Editor::FComponentLocatorEditor::GetDisplayIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.h, строка 21 · prototype

```
FSlateIcon UE::UAF::Editor::FComponentLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340367)

<a id="sym-340378"></a>

## UE::UAF::Editor::FComponentLocatorEditor::ResolveClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.h, строка 22 · prototype

```
UClass * UE::UAF::Editor::FComponentLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340368)

<a id="sym-340379"></a>

## UE::UAF::Editor::FComponentLocatorEditor::MakeDefaultLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextComponentLocatorEditor.h, строка 23 · prototype

```
FUniversalObjectLocatorFragment UE::UAF::Editor::FComponentLocatorEditor::MakeDefaultLocatorFragment() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340369)

<a id="sym-340380"></a>

## UE::UAF::Editor::FLocatorContext::GetContext

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextLocatorContext.h, строка 16 · function

```
UObject * UE::UAF::Editor::FLocatorContext::GetContext(const IPropertyHandle & InPropertyHandle) const
```

AST · строки 16–20

```
19 Возвращает UUAFComponent::StaticClass()->GetDefaultObject()
```

<a id="sym-340381"></a>

## UE::UAF::Editor::FLocatorContext::IsFragmentAllowed

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/AnimNextLocatorContext.h, строка 22 · function

```
bool UE::UAF::Editor::FLocatorContext::IsFragmentAllowed(FName InFragmentName) const
```

AST · строки 22–26

```
24 Объявляет — FAnimNextEditorModule& EditorModule = FModuleManager::GetModuleChecked<FAnimNextEditorModule>("UAFEditor");
25 Возвращает EditorModule.LocatorFragmentEditorNames.Contains(InFragmentName)
```

<a id="sym-340382"></a>

## UE::UAF::Editor::SObjectCastLocatorEditor::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.cpp, строка 25 · function

```
UE::UAF::Editor::SObjectCastLocatorEditor::SLATE_BEGIN_ARGS(SObjectCastLocatorEditor)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-340383"></a>

## UE::UAF::Editor::SObjectCastLocatorEditor::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.cpp, строка 26 · function

```
UE::UAF::Editor::SObjectCastLocatorEditor::SLATE_END_ARGS()
```

Границы Ctags · строки 26–46

```
30 Записывает в WeakHandle значение InHandle
31 Записывает в CurrentClass значение InHandle->GetResolvedClass() ? InHandle->GetResolvedClass() : InHandle->GetContextClass()
33 Объявляет — FClassViewerInitializationOptions Options;
34 Записывает в Options.InitiallySelectedClass значение const_cast<UClass*>(CurrentClass)
35 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
37 Операция — ChildSlot [ SNew(SBox) .WidthOverride(400.0f) .HeightOverride(400.0f) [ ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateRaw(this, &SObjectCastLocatorEditor::HandleClassPicked)) ] ]
```

<a id="sym-340384"></a>

## UE::UAF::Editor::SObjectCastLocatorEditor::HandleClassPicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.cpp, строка 48 · function

```
void UE::UAF::Editor::SObjectCastLocatorEditor::HandleClassPicked(UClass * InClass)
```

AST · строки 48–62

```
50 Если (InClass != CurrentClass)
52   Если (TSharedPtr<UE::UniversalObjectLocator::IFragmentEditorHandle> Handle = WeakHandle.Pin())
54     Объявляет — FUniversalObjectLocatorFragment NewFragment(FAnimNextObjectCastLocatorFragment::FragmentType);
55     Объявляет — FAnimNextObjectCastLocatorFragment* Payload = NewFragment.GetPayloadAs(FAnimNextObjectCastLocatorFragment::FragmentType);
56     Записывает в Payload->Path значение InClass
57     Вызывает Handle->SetValue(NewFragment)
60   Записывает в CurrentClass значение InClass
```

<a id="sym-340385"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::GetLocatorFragmentEditorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.cpp, строка 69 · function

```
UE::UniversalObjectLocator::ELocatorFragmentEditorType UE::UAF::Editor::FObjectCastLocatorEditor::GetLocatorFragmentEditorType() const
```

AST · строки 69–72

```
71 Возвращает UE::UniversalObjectLocator::ELocatorFragmentEditorType::Relative
```

<a id="sym-340386"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::IsAllowedInContext

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.cpp, строка 74 · function

```
bool UE::UAF::Editor::FObjectCastLocatorEditor::IsAllowedInContext(FName InContextName) const
```

AST · строки 74–77

```
76 Возвращает InContextName == "UAFContext"
```

<a id="sym-340387"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::IsDragSupported

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.cpp, строка 79 · function

```
bool UE::UAF::Editor::FObjectCastLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–82

```
81 Возвращает false
```

<a id="sym-340388"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::ResolveDragOperation

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.cpp, строка 84 · function

```
UObject * UE::UAF::Editor::FObjectCastLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 84–87

```
86 Возвращает nullptr
```

<a id="sym-340389"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::MakeEditUI

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.cpp, строка 89 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FObjectCastLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

Возвращает результат SNew с аргументами SObjectCastLocatorEditor, InParameters.Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает SNew(SObjectCastLocatorEditor, InParameters.Handle)
```

<a id="sym-340390"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.cpp, строка 94 · function

```
FText UE::UAF::Editor::FObjectCastLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 94–108

```
96 Если (InFragment != nullptr)
98   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FAnimNextObjectCastLocatorFragment::FragmentType)
99   Объявляет — const FAnimNextObjectCastLocatorFragment* Payload = InFragment->GetPayloadAs(FAnimNextObjectCastLocatorFragment::FragmentType);
100   Если (Payload && Payload->Path.IsValid())
102     Объявляет — static const FTextFormat Format(LOCTEXT("CastLabelFormat", "As {0}"));
103     Возвращает FText::Format(Format, FText::FromString(Payload->Path.GetAssetName()))
107 Возвращает LOCTEXT("ObjectCastLocatorName", "Cast")
```

<a id="sym-340391"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::GetDisplayTooltip

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.cpp, строка 110 · function

```
FText UE::UAF::Editor::FObjectCastLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 110–124

```
112 Если (InFragment != nullptr)
114   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FAnimNextObjectCastLocatorFragment::FragmentType)
115   Объявляет — const FAnimNextObjectCastLocatorFragment* Payload = InFragment->GetPayloadAs(FAnimNextObjectCastLocatorFragment::FragmentType);
116   Если (Payload && Payload->Path.IsValid())
118     Объявляет — static const FTextFormat Format(LOCTEXT("CastTooltipFormat", "Reinterprets an object as a {0}"));
119     Возвращает FText::Format(Format, FText::FromString(Payload->Path.ToString()))
123 Возвращает LOCTEXT("ObjectCastLocatorTooltip", "A reinterprets an object as a different type")
```

<a id="sym-340392"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::GetDisplayIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.cpp, строка 126 · function

```
FSlateIcon UE::UAF::Editor::FObjectCastLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 126–129

```
128 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.K2Node_DynamicCast")
```

<a id="sym-340393"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::ResolveClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.cpp, строка 131 · function

```
UClass * UE::UAF::Editor::FObjectCastLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

AST · строки 131–141

```
133 Вызывает ensure(InFragment.GetFragmentTypeHandle() == FAnimNextObjectCastLocatorFragment::FragmentType)
134 Объявляет — const FAnimNextObjectCastLocatorFragment* Payload = InFragment.GetPayloadAs(FAnimNextObjectCastLocatorFragment::FragmentType);
135 Если (Payload && Payload->Path.IsValid())
137   Возвращает Cast<UClass>(Payload->Path.ResolveObject())
140 Возвращает nullptr
```

<a id="sym-340394"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::MakeDefaultLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.cpp, строка 143 · function

```
FUniversalObjectLocatorFragment UE::UAF::Editor::FObjectCastLocatorEditor::MakeDefaultLocatorFragment() const
```

AST · строки 143–147

```
145 Объявляет — FUniversalObjectLocatorFragment NewFragment(FAnimNextObjectCastLocatorFragment::FragmentType);
146 Возвращает NewFragment
```

<a id="sym-340395"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::GetLocatorFragmentEditorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.h, строка 14 · prototype

```
UE::UniversalObjectLocator::ELocatorFragmentEditorType UE::UAF::Editor::FObjectCastLocatorEditor::GetLocatorFragmentEditorType() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340385)

Комментарий исходника

```
ILocatorFragmentEditor interface
```

<a id="sym-340396"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::IsAllowedInContext

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.h, строка 15 · prototype

```
bool UE::UAF::Editor::FObjectCastLocatorEditor::IsAllowedInContext(FName InContextName) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340386)

<a id="sym-340397"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::IsDragSupported

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.h, строка 16 · prototype

```
bool UE::UAF::Editor::FObjectCastLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340387)

<a id="sym-340398"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::ResolveDragOperation

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.h, строка 17 · prototype

```
UObject * UE::UAF::Editor::FObjectCastLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340388)

<a id="sym-340399"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::MakeEditUI

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.h, строка 18 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::FObjectCastLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

[Разбор связанной реализации](symbols-0341.md#sym-340389)

<a id="sym-340400"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.h, строка 19 · prototype

```
FText UE::UAF::Editor::FObjectCastLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340390)

<a id="sym-340401"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::GetDisplayTooltip

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.h, строка 20 · prototype

```
FText UE::UAF::Editor::FObjectCastLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340391)

<a id="sym-340402"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::GetDisplayIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.h, строка 21 · prototype

```
FSlateIcon UE::UAF::Editor::FObjectCastLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340392)

<a id="sym-340403"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::ResolveClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.h, строка 22 · prototype

```
UClass * UE::UAF::Editor::FObjectCastLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340393)

<a id="sym-340404"></a>

## UE::UAF::Editor::FObjectCastLocatorEditor::MakeDefaultLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectCastLocatorEditor.h, строка 23 · prototype

```
FUniversalObjectLocatorFragment UE::UAF::Editor::FObjectCastLocatorEditor::MakeDefaultLocatorFragment() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340394)

<a id="sym-340405"></a>

## UE::UAF::Editor::SObjectFunctionLocatorEditor::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.cpp, строка 28 · function

```
UE::UAF::Editor::SObjectFunctionLocatorEditor::SLATE_BEGIN_ARGS(SObjectFunctionLocatorEditor)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-340406"></a>

## UE::UAF::Editor::SObjectFunctionLocatorEditor::FFieldIterator::GetFields

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.cpp, строка 33 · function

```
TArray<FFieldVariant> UE::UAF::Editor::SObjectFunctionLocatorEditor::FFieldIterator::GetFields(const UStruct * InStruct,const FName InFieldName,const UStruct * InContainerStruct) const
```

AST · строки 33–48

```
35 Объявляет — TArray<FFieldVariant> Result;
36 Цикл — for (TFieldIterator<UFunction> FunctionIt(InStruct, EFieldIteratorFlags::IncludeSuper); FunctionIt; ++FunctionIt)
38   Объявляет — UFunction* Function = *FunctionIt;
39   Если (Function->HasAllFunctionFlags(FUNC_BlueprintCallable | FUNC_BlueprintPure) && Function->NumParms == 1 && Function->GetReturnProperty() != nullptr && Function->GetReturnProperty()->IsA<FObjectProperty>())
44     Вызывает Result.Add(FFieldVariant(Function))
47 Возвращает Result
```

<a id="sym-340407"></a>

## UE::UAF::Editor::SObjectFunctionLocatorEditor::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.cpp, строка 51 · function

```
void UE::UAF::Editor::SObjectFunctionLocatorEditor::Construct(const FArguments & InArgs,TSharedPtr<UE::UniversalObjectLocator::IFragmentEditorHandle> InHandle)
```

AST · строки 51–114

```
53 Записывает в WeakHandle значение InHandle
54 Записывает в CurrentClass значение InHandle->GetContextClass()
56 Операция — ChildSlot [ SNew(SBox) .WidthOverride(400.0f) .HeightOverride(400.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ClassComboButton, SComboButton) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this]() { return CurrentClass != nullptr ? FText::Format(LOCTEXT("CurrentClassNameFormat", "Class: {0}"), CurrentClass->GetDisplayNameText()) : LOCTEXT("ChooseClass", "Choose Class"); }) ] .OnGetMenuContent_Lambda([this]() { FClassViewerInitializationOptions Options; FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer"); return SNew(SBox) .WidthOverride(400.0f) .HeightOverride(400.0f) [ ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateRaw(this, &SObjectFunctionLocatorEditor::HandleClassPicked)) ]; }) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(PropertyViewer, UE::PropertyViewer::SPropertyViewer) .FieldIterator(&FieldIterator) .OnSelectionChanged(this, &SObjectFunctionLocatorEditor::HandleFunctionPicked) ] ] ]
97 Вызывает PropertyViewer->AddContainer(CurrentClass)
100 Объявляет — TArray<UClass*> Classes;
101 Вызывает GetDerivedClasses(UBlueprintFunctionLibrary::StaticClass(), Classes, true)
102 Перебор — for (const UClass* Class : Classes)
104   Цикл — for (TFieldIterator<UFunction> FieldIt(Class, EFieldIteratorFlags::IncludeSuper); FieldIt; ++FieldIt)
106     Объявляет — UFunction* Function = *FieldIt;
107     Если (FParamUtils::CanUseFunction(Function, CurrentClass))
109       Вызывает PropertyViewer->AddContainer(Class)
110       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-340408"></a>

## UE::UAF::Editor::SObjectFunctionLocatorEditor::Construct::__anon1fed94ee0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.cpp, строка 71 · function

```
UE::UAF::Editor::SObjectFunctionLocatorEditor::Construct::__anon1fed94ee0102()
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [this]
72 Возвращает CurrentClass != nullptr ? FText::Format(LOCTEXT("CurrentClassNameFormat", "Class: {0}"), CurrentClass->GetDisplayNameText()) : LOCTEXT("ChooseClass", "Choose Class")
```

<a id="sym-340409"></a>

## UE::UAF::Editor::SObjectFunctionLocatorEditor::Construct::__anon1fed94ee0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.cpp, строка 76 · function

```
UE::UAF::Editor::SObjectFunctionLocatorEditor::Construct::__anon1fed94ee0202()
```

Лямбда AST · строки 76–85

```
75 Захват лямбды — [this]
77 Объявляет — FClassViewerInitializationOptions Options;
78 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
79 Возвращает SNew(SBox) .WidthOverride(400.0f) .HeightOverride(400.0f) [ ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateRaw(this, &SObjectFunctionLocatorEditor::HandleClassPicked)) ]
```

<a id="sym-340410"></a>

## UE::UAF::Editor::SObjectFunctionLocatorEditor::HandleClassPicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.cpp, строка 116 · function

```
void UE::UAF::Editor::SObjectFunctionLocatorEditor::HandleClassPicked(UClass * InClass)
```

AST · строки 116–124

```
118 Вызывает ClassComboButton->SetIsOpen(false)
120 Записывает в CurrentClass значение InClass
122 Вызывает PropertyViewer->RemoveAll()
123 Вызывает PropertyViewer->AddContainer(InClass)
```

<a id="sym-340411"></a>

## UE::UAF::Editor::SObjectFunctionLocatorEditor::HandleFunctionPicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.cpp, строка 126 · function

```
void UE::UAF::Editor::SObjectFunctionLocatorEditor::HandleFunctionPicked(UE::PropertyViewer::SPropertyViewer::FHandle InHandle,TArrayView<const FFieldVariant> InFields,ESelectInfo::Type InSelectionType)
```

AST · строки 126–141

```
128 Если (InFields.Num() > 0)
130   Если (const UFunction* Function = InFields[0].Get<UFunction>())
132     Если (TSharedPtr<UE::UniversalObjectLocator::IFragmentEditorHandle> Handle = WeakHandle.Pin())
134       Объявляет — FUniversalObjectLocatorFragment NewFragment(FAnimNextObjectFunctionLocatorFragment::FragmentType);
135       Объявляет — FAnimNextObjectFunctionLocatorFragment* Payload = NewFragment.GetPayloadAs(FAnimNextObjectFunctionLocatorFragment::FragmentType);
136       Записывает в Payload->Path значение Function
137       Вызывает Handle->SetValue(NewFragment)
```

<a id="sym-340412"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::GetLocatorFragmentEditorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.cpp, строка 150 · function

```
UE::UniversalObjectLocator::ELocatorFragmentEditorType UE::UAF::Editor::FObjectFunctionLocatorEditor::GetLocatorFragmentEditorType() const
```

AST · строки 150–153

```
152 Возвращает UE::UniversalObjectLocator::ELocatorFragmentEditorType::Relative
```

<a id="sym-340413"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::IsAllowedInContext

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.cpp, строка 155 · function

```
bool UE::UAF::Editor::FObjectFunctionLocatorEditor::IsAllowedInContext(FName InContextName) const
```

AST · строки 155–158

```
157 Возвращает InContextName == "UAFContext"
```

<a id="sym-340414"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::IsDragSupported

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.cpp, строка 160 · function

```
bool UE::UAF::Editor::FObjectFunctionLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 160–163

```
162 Возвращает false
```

<a id="sym-340415"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::ResolveDragOperation

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.cpp, строка 165 · function

```
UObject * UE::UAF::Editor::FObjectFunctionLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 165–168

```
167 Возвращает nullptr
```

<a id="sym-340416"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::MakeEditUI

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.cpp, строка 170 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FObjectFunctionLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

Возвращает результат SNew с аргументами SObjectFunctionLocatorEditor, InParameters.Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает SNew(SObjectFunctionLocatorEditor, InParameters.Handle)
```

<a id="sym-340417"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.cpp, строка 175 · function

```
FText UE::UAF::Editor::FObjectFunctionLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 175–188

```
177 Если (InFragment != nullptr)
179   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FAnimNextObjectFunctionLocatorFragment::FragmentType)
180   Объявляет — const FAnimNextObjectFunctionLocatorFragment* Payload = InFragment->GetPayloadAs(FAnimNextObjectFunctionLocatorFragment::FragmentType);
181   Если (Payload && Payload->Path.IsValid())
183     Возвращает FText::FromString(Payload->Path.GetSubPathString())
187 Возвращает LOCTEXT("ObjectFunctionLocatorName", "Function")
```

<a id="sym-340418"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::GetDisplayTooltip

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.cpp, строка 190 · function

```
FText UE::UAF::Editor::FObjectFunctionLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 190–204

```
192 Если (InFragment != nullptr)
194   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FAnimNextObjectFunctionLocatorFragment::FragmentType)
195   Объявляет — const FAnimNextObjectFunctionLocatorFragment* Payload = InFragment->GetPayloadAs(FAnimNextObjectFunctionLocatorFragment::FragmentType);
196   Если (Payload && Payload->Path.IsValid())
198     Объявляет — static const FTextFormat TextFormat(LOCTEXT("ObjectFunctionLocatorTooltipFormat", "Call the function {0}"));
199     Возвращает FText::Format(TextFormat, FText::FromString(Payload->Path.ToString()))
203 Возвращает LOCTEXT("ObjectFunctionLocatorTooltip", "A function to call to get an object")
```

<a id="sym-340419"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::GetDisplayIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.cpp, строка 206 · function

```
FSlateIcon UE::UAF::Editor::FObjectFunctionLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 206–209

```
208 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.FunctionIcon")
```

<a id="sym-340420"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::ResolveClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.cpp, строка 211 · function

```
UClass * UE::UAF::Editor::FObjectFunctionLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

AST · строки 211–227

```
213 Вызывает ensure(InFragment.GetFragmentTypeHandle() == FAnimNextObjectFunctionLocatorFragment::FragmentType)
214 Объявляет — const FAnimNextObjectFunctionLocatorFragment* Payload = InFragment.GetPayloadAs(FAnimNextObjectFunctionLocatorFragment::FragmentType);
215 Если (Payload && Payload->Path.IsValid())
217   Если (UFunction* Function = Cast<UFunction>(Payload->Path.ResolveObject()))
219     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Function->GetReturnProperty()))
221       Возвращает ObjectProperty->PropertyClass
226 Возвращает nullptr
```

<a id="sym-340421"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::MakeDefaultLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.cpp, строка 229 · function

```
FUniversalObjectLocatorFragment UE::UAF::Editor::FObjectFunctionLocatorEditor::MakeDefaultLocatorFragment() const
```

AST · строки 229–233

```
231 Объявляет — FUniversalObjectLocatorFragment NewFragment(FAnimNextObjectFunctionLocatorFragment::FragmentType);
232 Возвращает NewFragment
```

<a id="sym-340422"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::GetLocatorFragmentEditorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.h, строка 14 · prototype

```
UE::UniversalObjectLocator::ELocatorFragmentEditorType UE::UAF::Editor::FObjectFunctionLocatorEditor::GetLocatorFragmentEditorType() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340412)

Комментарий исходника

```
ILocatorFragmentEditor interface
```

<a id="sym-340423"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::IsAllowedInContext

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.h, строка 15 · prototype

```
bool UE::UAF::Editor::FObjectFunctionLocatorEditor::IsAllowedInContext(FName InContextName) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340413)

<a id="sym-340424"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::IsDragSupported

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.h, строка 16 · prototype

```
bool UE::UAF::Editor::FObjectFunctionLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340414)

<a id="sym-340425"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::ResolveDragOperation

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.h, строка 17 · prototype

```
UObject * UE::UAF::Editor::FObjectFunctionLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340415)

<a id="sym-340426"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::MakeEditUI

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.h, строка 18 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::FObjectFunctionLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

[Разбор связанной реализации](symbols-0341.md#sym-340416)

<a id="sym-340427"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.h, строка 19 · prototype

```
FText UE::UAF::Editor::FObjectFunctionLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340417)

<a id="sym-340428"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::GetDisplayTooltip

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.h, строка 20 · prototype

```
FText UE::UAF::Editor::FObjectFunctionLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340418)

<a id="sym-340429"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::GetDisplayIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.h, строка 21 · prototype

```
FSlateIcon UE::UAF::Editor::FObjectFunctionLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340419)

<a id="sym-340430"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::ResolveClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.h, строка 22 · prototype

```
UClass * UE::UAF::Editor::FObjectFunctionLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340420)

<a id="sym-340431"></a>

## UE::UAF::Editor::FObjectFunctionLocatorEditor::MakeDefaultLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectFunctionLocatorEditor.h, строка 23 · prototype

```
FUniversalObjectLocatorFragment UE::UAF::Editor::FObjectFunctionLocatorEditor::MakeDefaultLocatorFragment() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340421)

<a id="sym-340432"></a>

## UE::UAF::Editor::SObjectPropertyLocatorEditor::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 28 · function

```
UE::UAF::Editor::SObjectPropertyLocatorEditor::SLATE_BEGIN_ARGS(SObjectPropertyLocatorEditor)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-340433"></a>

## UE::UAF::Editor::SObjectPropertyLocatorEditor::FFieldIterator::GetFields

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 33 · function

```
TArray<FFieldVariant> UE::UAF::Editor::SObjectPropertyLocatorEditor::FFieldIterator::GetFields(const UStruct * InStruct,const FName InFieldName,const UStruct * InContainerStruct) const
```

AST · строки 33–76

```
35 Объявляет — auto HasNestedObjectProperties = [](const UStruct* InPropertyStruct, auto& InHasNestedObjectProperties) { for (TFieldIterator<FProperty> PropertyIt(InPropertyStruct, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt) { FProperty* Property = *PropertyIt; if (Property && Property->HasAnyPropertyFlags(CPF_BlueprintVisible | CPF_Edit | CPF_EditConst)) { if(FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property)) { return true; } else if(FStructProperty* StructProperty = CastField<FStructProperty>(Property)) { return InHasNestedObjectProperties(StructProperty->Struct, InHasNestedObjectProperties); } } } return false; };
56 Объявляет — TArray<FFieldVariant> Result;
57 Цикл — for (TFieldIterator<FProperty> PropertyIt(InStruct, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
59   Объявляет — FProperty* Property = *PropertyIt;
60   Если (Property && Property->HasAnyPropertyFlags(CPF_BlueprintVisible | CPF_Edit | CPF_EditConst))
62     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
64       Вызывает Result.Add(FFieldVariant(ObjectProperty))
66     Иначе
66       Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
68         Если (HasNestedObjectProperties(StructProperty->Struct, HasNestedObjectProperties))
70           Вызывает Result.Add(FFieldVariant(StructProperty))
75 Возвращает Result
```

<a id="sym-340434"></a>

## UE::UAF::Editor::SObjectPropertyLocatorEditor::FFieldIterator::GetFields::__anon23ef41cd0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 36 · function

```
UE::UAF::Editor::SObjectPropertyLocatorEditor::FFieldIterator::GetFields::__anon23ef41cd0102(const UStruct* InPropertyStruct, auto& InHasNestedObjectProperties)
```

Лямбда AST · строки 36–54

```
35 Захват лямбды — []
37 Цикл — for (TFieldIterator<FProperty> PropertyIt(InPropertyStruct, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
39   Объявляет — FProperty* Property = *PropertyIt;
40   Если (Property && Property->HasAnyPropertyFlags(CPF_BlueprintVisible | CPF_Edit | CPF_EditConst))
42     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
44       Возвращает true
46     Иначе
46       Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
48         Возвращает InHasNestedObjectProperties(StructProperty->Struct, InHasNestedObjectProperties)
53 Возвращает false
```

<a id="sym-340435"></a>

## UE::UAF::Editor::SObjectPropertyLocatorEditor::FFieldExpander::CanExpandObject

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 81 · function

```
TOptional<const UClass * > UE::UAF::Editor::SObjectPropertyLocatorEditor::FFieldExpander::CanExpandObject(const FObjectPropertyBase * Property,const UObject * Instance) const
```

AST · строки 81–84

```
83 Возвращает TOptional<const UClass*>()
```

<a id="sym-340436"></a>

## UE::UAF::Editor::SObjectPropertyLocatorEditor::FFieldExpander::CanExpandScriptStruct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 86 · function

```
bool UE::UAF::Editor::SObjectPropertyLocatorEditor::FFieldExpander::CanExpandScriptStruct(const FStructProperty * StructProperty) const
```

AST · строки 86–94

```
89 Если (TFieldIterator<FObjectProperty> PropertyIt(StructProperty->Struct, EFieldIteratorFlags::IncludeSuper); PropertyIt)
91   Возвращает true
93 Возвращает false
```

<a id="sym-340437"></a>

## UE::UAF::Editor::SObjectPropertyLocatorEditor::FFieldExpander::GetExpandedFunction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 96 · function

```
TOptional<const UStruct * > UE::UAF::Editor::SObjectPropertyLocatorEditor::FFieldExpander::GetExpandedFunction(const UFunction * Function) const
```

AST · строки 96–99

```
98 Возвращает TOptional<const UStruct*>()
```

<a id="sym-340438"></a>

## UE::UAF::Editor::SObjectPropertyLocatorEditor::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 102 · function

```
void UE::UAF::Editor::SObjectPropertyLocatorEditor::Construct(const FArguments & InArgs,TSharedPtr<UE::UniversalObjectLocator::IFragmentEditorHandle> InHandle)
```

AST · строки 102–150

```
104 Записывает в WeakHandle значение InHandle
105 Записывает в CurrentClass значение InHandle->GetContextClass()
107 Операция — ChildSlot [ SNew(SBox) .WidthOverride(400.0f) .HeightOverride(400.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ClassComboButton, SComboButton) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this]() { return CurrentClass != nullptr ? FText::Format(LOCTEXT("CurrentClassNameFormat", "Class: {0}"), CurrentClass->GetDisplayNameText()) : LOCTEXT("ChooseClass", "Choose Class"); }) ] .OnGetMenuContent_Lambda([this]() { FClassViewerInitializationOptions Options; FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer"); return SNew(SBox) .WidthOverride(400.0f) .HeightOverride(400.0f) [ ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateRaw(this, &SObjectPropertyLocatorEditor::HandleClassPicked)) ]; }) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(PropertyViewer, UE::PropertyViewer::SPropertyViewer) .FieldIterator(&FieldIterator) .FieldExpander(&FieldExpander) .OnSelectionChanged(this, &SObjectPropertyLocatorEditor::HandlePropertyPicked) ] ] ]
149 Вызывает PropertyViewer->AddContainer(CurrentClass)
```

<a id="sym-340439"></a>

## UE::UAF::Editor::SObjectPropertyLocatorEditor::Construct::__anon23ef41cd0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 122 · function

```
UE::UAF::Editor::SObjectPropertyLocatorEditor::Construct::__anon23ef41cd0202()
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [this]
123 Возвращает CurrentClass != nullptr ? FText::Format(LOCTEXT("CurrentClassNameFormat", "Class: {0}"), CurrentClass->GetDisplayNameText()) : LOCTEXT("ChooseClass", "Choose Class")
```

<a id="sym-340440"></a>

## UE::UAF::Editor::SObjectPropertyLocatorEditor::Construct::__anon23ef41cd0302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 127 · function

```
UE::UAF::Editor::SObjectPropertyLocatorEditor::Construct::__anon23ef41cd0302()
```

Лямбда AST · строки 127–136

```
126 Захват лямбды — [this]
128 Объявляет — FClassViewerInitializationOptions Options;
129 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
130 Возвращает SNew(SBox) .WidthOverride(400.0f) .HeightOverride(400.0f) [ ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateRaw(this, &SObjectPropertyLocatorEditor::HandleClassPicked)) ]
```

<a id="sym-340441"></a>

## UE::UAF::Editor::SObjectPropertyLocatorEditor::HandleClassPicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 152 · function

```
void UE::UAF::Editor::SObjectPropertyLocatorEditor::HandleClassPicked(UClass * InClass)
```

AST · строки 152–160

```
154 Вызывает ClassComboButton->SetIsOpen(false)
156 Записывает в CurrentClass значение InClass
158 Вызывает PropertyViewer->RemoveAll()
159 Вызывает PropertyViewer->AddContainer(InClass)
```

<a id="sym-340442"></a>

## UE::UAF::Editor::SObjectPropertyLocatorEditor::HandlePropertyPicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 162 · function

```
void UE::UAF::Editor::SObjectPropertyLocatorEditor::HandlePropertyPicked(UE::PropertyViewer::SPropertyViewer::FHandle InHandle,TArrayView<const FFieldVariant> InFields,ESelectInfo::Type InSelectionType)
```

AST · строки 162–181

```
164 Если (InFields.Num() > 0)
166   Если (FObjectProperty* Property = InFields.Last().Get<FObjectProperty>())
168     Если (TSharedPtr<UE::UniversalObjectLocator::IFragmentEditorHandle> Handle = WeakHandle.Pin())
170       Объявляет — TArray<FProperty*> Properties;
171       Вызывает Properties.Reserve(InFields.Num())
172       Вызывает Algo::Transform(InFields, Properties, [](const FFieldVariant& InField){ return InField.Get<FProperty>(); })
174       Объявляет — FUniversalObjectLocatorFragment NewFragment(FAnimNextObjectPropertyLocatorFragment::FragmentType);
175       Объявляет — FAnimNextObjectPropertyLocatorFragment* Payload = NewFragment.GetPayloadAs(FAnimNextObjectPropertyLocatorFragment::FragmentType);
176       Записывает в *Payload значение FAnimNextObjectPropertyLocatorFragment( Properties )
177       Вызывает Handle->SetValue(NewFragment)
```

<a id="sym-340443"></a>

## UE::UAF::Editor::SObjectPropertyLocatorEditor::HandlePropertyPicked::__anon23ef41cd0402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 172 · function

```
UE::UAF::Editor::SObjectPropertyLocatorEditor::HandlePropertyPicked::__anon23ef41cd0402(const FFieldVariant& InField)
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — []
172 Возвращает InField.Get<FProperty>()
```

<a id="sym-340444"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::GetLocatorFragmentEditorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 190 · function

```
UE::UniversalObjectLocator::ELocatorFragmentEditorType UE::UAF::Editor::FObjectPropertyLocatorEditor::GetLocatorFragmentEditorType() const
```

AST · строки 190–193

```
192 Возвращает UE::UniversalObjectLocator::ELocatorFragmentEditorType::Relative
```

<a id="sym-340445"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::IsAllowedInContext

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 195 · function

```
bool UE::UAF::Editor::FObjectPropertyLocatorEditor::IsAllowedInContext(FName InContextName) const
```

AST · строки 195–198

```
197 Возвращает InContextName == "UAFContext"
```

<a id="sym-340446"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::IsDragSupported

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 200 · function

```
bool UE::UAF::Editor::FObjectPropertyLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 200–203

```
202 Возвращает false
```

<a id="sym-340447"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::ResolveDragOperation

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 205 · function

```
UObject * UE::UAF::Editor::FObjectPropertyLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 205–208

```
207 Возвращает nullptr
```

<a id="sym-340448"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::MakeEditUI

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 210 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FObjectPropertyLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

Возвращает результат SNew с аргументами SObjectPropertyLocatorEditor, InParameters.Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает SNew(SObjectPropertyLocatorEditor, InParameters.Handle)
```

<a id="sym-340449"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 215 · function

```
FText UE::UAF::Editor::FObjectPropertyLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 215–255

```
217 Если (InFragment != nullptr)
219   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FAnimNextObjectPropertyLocatorFragment::FragmentType)
220   Объявляет — const FAnimNextObjectPropertyLocatorFragment* Payload = InFragment->GetPayloadAs(FAnimNextObjectPropertyLocatorFragment::FragmentType);
221   Если (Payload && !Payload->Path.IsEmpty() && !Payload->Path[0].IsPathToFieldEmpty())
224     Объявляет — TStringBuilder<256> StringBuilder;
225     Если (FProperty* RootProperty = Payload->Path[0].Get())
227       Вызывает RootProperty->GetFName().AppendString(StringBuilder)
229       Цикл — for(int32 SegmentIndex = 1; SegmentIndex < Payload->Path.Num(); ++SegmentIndex)
231         Вызывает StringBuilder.Append(TEXT("."))
232         Если (FProperty* SegmentProperty = Payload->Path[SegmentIndex].Get())
234           Если (UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(SegmentProperty->GetOwnerUObject()))
236             Вызывает StringBuilder.Append(SegmentProperty->GetDisplayNameText().ToString())
238           Иначе
240             Вызывает SegmentProperty->GetFName().AppendString(StringBuilder)
243         Иначе
245           Вызывает StringBuilder.Append(TEXT("Unknown"))
250     Возвращает FText::FromStringView(StringBuilder)
254 Возвращает LOCTEXT("ObjectPropertyLocatorName", "Property")
```

<a id="sym-340450"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::GetDisplayTooltip

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 257 · function

```
FText UE::UAF::Editor::FObjectPropertyLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 257–279

```
259 Если (InFragment != nullptr)
261   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FAnimNextObjectPropertyLocatorFragment::FragmentType)
262   Объявляет — const FAnimNextObjectPropertyLocatorFragment* Payload = InFragment->GetPayloadAs(FAnimNextObjectPropertyLocatorFragment::FragmentType);
263   Если (Payload && !Payload->Path.IsEmpty() && !Payload->Path[0].IsPathToFieldEmpty())
265     Объявляет — static const FTextFormat TextFormat(LOCTEXT("ObjectPFopertyLocatorTooltipFormat", "Dereference the property {0}"));
266     Объявляет — TStringBuilder<256> StringBuilder;
267     Вызывает StringBuilder.Append(Payload->Path[0].ToString())
268     Цикл — for(int32 SegmentIndex = 1; SegmentIndex < Payload->Path.Num(); ++SegmentIndex)
270       Вызывает StringBuilder.Append(TEXT("."))
271       Вызывает Payload->Path[SegmentIndex].Get()->GetFName().AppendString(StringBuilder)
274     Возвращает FText::Format(TextFormat, FText::FromStringView(StringBuilder))
278 Возвращает LOCTEXT("ObjectPropertyLocatorTooltip", "Dereference a property to get an object")
```

<a id="sym-340451"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::GetDisplayIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 281 · function

```
FSlateIcon UE::UAF::Editor::FObjectPropertyLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 281–284

```
283 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.VariableIcon")
```

<a id="sym-340452"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::ResolveClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 286 · function

```
UClass * UE::UAF::Editor::FObjectPropertyLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

AST · строки 286–299

```
288 Вызывает ensure(InFragment.GetFragmentTypeHandle() == FAnimNextObjectPropertyLocatorFragment::FragmentType)
289 Объявляет — const FAnimNextObjectPropertyLocatorFragment* Payload = InFragment.GetPayloadAs(FAnimNextObjectPropertyLocatorFragment::FragmentType);
290 Если (Payload && !Payload->Path.IsEmpty() && !Payload->Path[0].IsPathToFieldEmpty())
292   Если (FObjectProperty* Property = CastField<FObjectProperty>(Payload->Path.Last().Get()))
294     Возвращает Property->PropertyClass
298 Возвращает nullptr
```

<a id="sym-340453"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::MakeDefaultLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.cpp, строка 301 · function

```
FUniversalObjectLocatorFragment UE::UAF::Editor::FObjectPropertyLocatorEditor::MakeDefaultLocatorFragment() const
```

AST · строки 301–305

```
303 Объявляет — FUniversalObjectLocatorFragment NewFragment(FAnimNextObjectPropertyLocatorFragment::FragmentType);
304 Возвращает NewFragment
```

<a id="sym-340454"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::GetLocatorFragmentEditorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.h, строка 14 · prototype

```
UE::UniversalObjectLocator::ELocatorFragmentEditorType UE::UAF::Editor::FObjectPropertyLocatorEditor::GetLocatorFragmentEditorType() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340444)

Комментарий исходника

```
ILocatorFragmentEditor interface
```

<a id="sym-340455"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::IsAllowedInContext

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.h, строка 15 · prototype

```
bool UE::UAF::Editor::FObjectPropertyLocatorEditor::IsAllowedInContext(FName InContextName) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340445)

<a id="sym-340456"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::IsDragSupported

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.h, строка 16 · prototype

```
bool UE::UAF::Editor::FObjectPropertyLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340446)

<a id="sym-340457"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::ResolveDragOperation

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.h, строка 17 · prototype

```
UObject * UE::UAF::Editor::FObjectPropertyLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340447)

<a id="sym-340458"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::MakeEditUI

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.h, строка 18 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::FObjectPropertyLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

[Разбор связанной реализации](symbols-0341.md#sym-340448)

<a id="sym-340459"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.h, строка 19 · prototype

```
FText UE::UAF::Editor::FObjectPropertyLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340449)

<a id="sym-340460"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::GetDisplayTooltip

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.h, строка 20 · prototype

```
FText UE::UAF::Editor::FObjectPropertyLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340450)

<a id="sym-340461"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::GetDisplayIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.h, строка 21 · prototype

```
FSlateIcon UE::UAF::Editor::FObjectPropertyLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment=nullptr) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340451)

<a id="sym-340462"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::ResolveClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.h, строка 22 · prototype

```
UClass * UE::UAF::Editor::FObjectPropertyLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340452)

<a id="sym-340463"></a>

## UE::UAF::Editor::FObjectPropertyLocatorEditor::MakeDefaultLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ObjectPropertyLocatorEditor.h, строка 23 · prototype

```
FUniversalObjectLocatorFragment UE::UAF::Editor::FObjectPropertyLocatorEditor::MakeDefaultLocatorFragment() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340453)

<a id="sym-340464"></a>

## UE::UAF::Editor::FParamTypePropertyTypeCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ParamTypePropertyCustomization.cpp, строка 20 · function

```
void UE::UAF::Editor::FParamTypePropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 20–100

```
22 Объявляет — auto GetPinInfo = [WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)]() { if(TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin()) { TArray<const void*> RawData; PropertyHandle->AccessRawData(RawData); if(RawData.Num() > 0 && RawData[0] != nullptr) { const FAnimNextParamType& FirstType = *static_cast<const FAnimNextParamType*>(RawData[0]); bool bMultipleValues = false; for(int32 ValueIndex = 1; ValueIndex < RawData.Num(); ++ValueIndex) { const FAnimNextParamType& OtherType = *static_cast<const FAnimNextParamType*>(RawData[ValueIndex]); if(OtherType != FirstType) { bMultipleValues = true; break; } } if(!bMultipleValues) { return UncookedOnly::FUtils::GetPinTypeFromParamType(FirstType); } } } return FEdGraphPinType(); };
54 Объявляет — auto PinInfoChanged = [WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)](const FEdGraphPinType& PinType) { if(TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin()) { FAnimNextParamType ParamType = UncookedOnly::FUtils::GetParamTypeFromPinType(PinType); if(ParamType.IsValid()) { TArray<void*> RawData; PropertyHandle->AccessRawData(RawData); if(RawData.Num() > 0) { PropertyHandle->NotifyPreChange(); for(void* ValuePtr : RawData) { FAnimNextParamType& Type = *static_cast<FAnimNextParamType*>(ValuePtr); Type = ParamType; } PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); } } } };
80 Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateStatic(&Editor::FUtils::GetFilteredVariableTypeTree)) .TargetPinType_Lambda(GetPinInfo) .OnPinTypeChanged_Lambda(PinInfoChanged) .Schema(GetDefault<UPropertyBagSchema>()) .bAllowArrays(true) .TypeTreeFilter(ETypeTreeFilter::None) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-340465"></a>

## UE::UAF::Editor::FParamTypePropertyTypeCustomization::CustomizeHeader::__anon7fee10c70102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ParamTypePropertyCustomization.cpp, строка 23 · function

```
UE::UAF::Editor::FParamTypePropertyTypeCustomization::CustomizeHeader::__anon7fee10c70102()
```

Лямбда AST · строки 23–52

```
22 Захват лямбды — [WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)]
24 Если (TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin())
26   Объявляет — TArray<const void*> RawData;
27   Вызывает PropertyHandle->AccessRawData(RawData)
29   Если (RawData.Num() > 0 && RawData[0] != nullptr)
31     Объявляет — const FAnimNextParamType& FirstType = *static_cast<const FAnimNextParamType*>(RawData[0]);
32     Объявляет — bool bMultipleValues = false;
34     Цикл — for(int32 ValueIndex = 1; ValueIndex < RawData.Num(); ++ValueIndex)
36       Объявляет — const FAnimNextParamType& OtherType = *static_cast<const FAnimNextParamType*>(RawData[ValueIndex]);
37       Если (OtherType != FirstType)
39         Записывает в bMultipleValues значение true
40         Выходит из ближайшего цикла или switch — break;
44     Если (!bMultipleValues)
46       Возвращает UncookedOnly::FUtils::GetPinTypeFromParamType(FirstType)
51 Возвращает FEdGraphPinType()
```

<a id="sym-340466"></a>

## UE::UAF::Editor::FParamTypePropertyTypeCustomization::CustomizeHeader::__anon7fee10c70202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ParamTypePropertyCustomization.cpp, строка 55 · function

```
UE::UAF::Editor::FParamTypePropertyTypeCustomization::CustomizeHeader::__anon7fee10c70202(const FEdGraphPinType& PinType)
```

Лямбда AST · строки 55–78

```
54 Захват лямбды — [WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)]
56 Если (TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin())
58   Объявляет — FAnimNextParamType ParamType = UncookedOnly::FUtils::GetParamTypeFromPinType(PinType);
59   Если (ParamType.IsValid())
61     Объявляет — TArray<void*> RawData;
62     Вызывает PropertyHandle->AccessRawData(RawData)
64     Если (RawData.Num() > 0)
66       Вызывает PropertyHandle->NotifyPreChange()
68       Перебор — for(void* ValuePtr : RawData)
70         Объявляет — FAnimNextParamType& Type = *static_cast<FAnimNextParamType*>(ValuePtr);
71         Записывает в Type значение ParamType
74       Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-340467"></a>

## UE::UAF::Editor::FParamTypePropertyTypeCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ParamTypePropertyCustomization.cpp, строка 102 · function

```
void UE::UAF::Editor::FParamTypePropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 102–104

```
103 Пустое тело функции.
```

<a id="sym-340468"></a>

## UE::UAF::Editor::FParamTypePropertyTypeCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ParamTypePropertyCustomization.h, строка 15 · prototype

```
void UE::UAF::Editor::FParamTypePropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0341.md#sym-340464)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-340469"></a>

## UE::UAF::Editor::FParamTypePropertyTypeCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Param/ParamTypePropertyCustomization.h, строка 16 · prototype

```
void UE::UAF::Editor::FParamTypePropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0341.md#sym-340467)

<a id="sym-340470"></a>

## FUAFAnalyzer::FUAFAnalyzer

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextAnalyzer.cpp, строка 16 · function

```
FUAFAnalyzer::FUAFAnalyzer(TraceServices::IAnalysisSession & InSession,FUAFProvider & InProvider)
```

AST · строки 16–20

```
17 Инициализирует — : Session(InSession) , Provider(InProvider)
19 Пустое тело функции.
```

<a id="sym-340471"></a>

## FUAFAnalyzer::OnAnalysisBegin

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextAnalyzer.cpp, строка 22 · function

```
void FUAFAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 22–30

```
24 Объявляет — auto& Builder = Context.InterfaceBuilder;
26 Вызывает Builder.RouteEvent(RouteId_Module, "UAF", "Instance")
27 Вызывает Builder.RouteEvent(RouteId_InstanceVariables, "UAF", "InstanceVariables")
28 Вызывает Builder.RouteEvent(RouteId_InstanceVariablesStruct, "UAF", "InstanceVariablesStruct")
29 Вызывает Builder.RouteEvent(RouteId_InstanceVariableDescriptions, "UAF", "InstanceVariableDescriptions")
```

<a id="sym-340472"></a>

## FUAFAnalyzer::OnEvent

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextAnalyzer.cpp, строка 32 · function

```
bool FUAFAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 32–87

```
34 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FUAFAnalyzer"))
36 Объявляет — TraceServices::FProviderEditScopeLock ProviderEditScope(Provider);
38 Объявляет — const auto& EventData = Context.EventData;
39 Выбор ветви — switch (RouteId)
41   Ветка RouteId_Module
43     Объявляет — uint64 InstanceId = EventData.GetValue<uint64>("InstanceId");
44     Объявляет — uint64 HostInstanceId = EventData.GetValue<uint64>("HostInstanceId");
45     Объявляет — uint64 AssetId = EventData.GetValue<uint64>("AssetId");
46     Объявляет — uint64 OuterObjectId = EventData.GetValue<uint64>("OuterObjectId");
47     Вызывает Provider.AppendInstance(InstanceId, HostInstanceId, AssetId, OuterObjectId)
48     Выходит из ближайшего цикла или switch — break;
50   Ветка RouteId_InstanceVariables
52     Объявляет — uint64 ModuleInstanceId = EventData.GetValue<uint64>("InstanceId");
53     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
54     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
55     Объявляет — uint32 VariableDescHash = EventData.GetValue<uint32>("VariableDescriptionHash");
56     Объявляет — TArrayView<const uint8> VariableData = EventData.GetArrayView<uint8>("VariableData");
58     Вызывает Provider.AppendVariables(Context.EventTime.AsSeconds(Cycle), RecordingTime, ModuleInstanceId, EPropertyVariableDataType::PropertyBag, VariableDescHash, VariableData)
59     Выходит из ближайшего цикла или switch — break;
61   Ветка RouteId_InstanceVariablesStruct
63     Объявляет — uint64 ModuleInstanceId = EventData.GetValue<uint64>("InstanceId");
64     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
65     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
66     Объявляет — TArrayView<const uint8> VariableData = EventData.GetArrayView<uint8>("VariableData");
68     Вызывает Provider.AppendVariables(Context.EventTime.AsSeconds(Cycle), RecordingTime, ModuleInstanceId, EPropertyVariableDataType::InstancedStruct, 0, VariableData)
69     Выходит из ближайшего цикла или switch — break;
71   Ветка RouteId_InstanceVariableDescriptions
73     Объявляет — uint32 VariableDescHash = EventData.GetValue<uint32>("VariableDescriptionHash");
74     Объявляет — TArrayView<const uint8> VariableDescData = EventData.GetArrayView<uint8>("VariableDescriptionData");
75     Объявляет — FString Name;
76     Если (EventData.GetString("Name", Name) == false)
78       Записывает в Name значение TEXT("Unknown Name")
81     Вызывает Provider.AppendVariableDescriptions(VariableDescHash, VariableDescData, Name)
82     Выходит из ближайшего цикла или switch — break;
86 Возвращает true
```

<a id="sym-340473"></a>

## FUAFAnalyzer::FUAFAnalyzer

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextAnalyzer.h, строка 16 · prototype

```
FUAFAnalyzer::FUAFAnalyzer(TraceServices::IAnalysisSession & InSession,FUAFProvider & InProvider)
```

[Разбор связанной реализации](symbols-0341.md#sym-340470)

<a id="sym-340474"></a>

## FUAFAnalyzer::OnAnalysisBegin

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextAnalyzer.h, строка 18 · prototype

```
void FUAFAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0341.md#sym-340471)

<a id="sym-340475"></a>

## FUAFAnalyzer::OnAnalysisEnd

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextAnalyzer.h, строка 19 · function

```
void FUAFAnalyzer::OnAnalysisEnd()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-340476"></a>

## FUAFAnalyzer::OnEvent

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextAnalyzer.h, строка 20 · prototype

```
bool FUAFAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0341.md#sym-340472)

<a id="sym-340477"></a>

## UE::UAF::Editor::FAnimNextModuleTrackCreator::GetTargetTypeNameInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.cpp, строка 31 · function

```
FName UE::UAF::Editor::FAnimNextModuleTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 31–34

```
33 Возвращает FUAFAssetInstance::StaticStruct()->GetFName()
```

<a id="sym-340478"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::GetDisplayNameInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.cpp, строка 36 · function

```
FText UE::UAF::Editor::FAnimNextModuleTrack::GetDisplayNameInternal() const
```

AST · строки 36–55

```
38 Если (DisplayNameCache.IsEmpty())
40   Объявляет — const IGameplayProvider* GameplayProvider = IRewindDebugger::Instance()->GetAnalysisSession()->ReadProvider<IGameplayProvider>("GameplayProvider");
42   Если (InstanceId != 0 && GameplayProvider)
44     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
45     Объявляет — const FObjectInfo& ModuleInfo = GameplayProvider->GetObjectInfo(InstanceId);
46     Записывает в DisplayNameCache значение FText::FromString(ModuleInfo.Name)
47     Возвращает DisplayNameCache
51   Возвращает NSLOCTEXT("RewindDebugger", "AnimNextSystemTrackName", "System")
54 Возвращает DisplayNameCache
```

<a id="sym-340479"></a>

## UE::UAF::Editor::FAnimNextModuleTrackCreator::GetTrackTypesInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.cpp, строка 57 · function

```
void UE::UAF::Editor::FAnimNextModuleTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

AST · строки 57–60

```
59 Вызывает Types.Add({AnimNextModulesName, LOCTEXT("UAFSystems", "UAF Systems")})
```

<a id="sym-340480"></a>

## UE::UAF::Editor::FAnimNextModuleTrackCreator::CreateTrackInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.cpp, строка 62 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::UAF::Editor::FAnimNextModuleTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & ObjectId) const
```

AST · строки 62–65

```
64 Возвращает MakeShared<FAnimNextModuleTrack>(ObjectId.GetMainId())
```

<a id="sym-340481"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::FAnimNextModuleTrack

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.cpp, строка 67 · function

```
UE::UAF::Editor::FAnimNextModuleTrack::FAnimNextModuleTrack(uint64 InInstanceId)
```

AST · строки 67–71

```
67 Инициализирует — : InstanceId(InInstanceId)
70 Вызывает Initialize()
```

<a id="sym-340482"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::~FAnimNextModuleTrack

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.cpp, строка 74 · function

```
UE::UAF::Editor::FAnimNextModuleTrack::~FAnimNextModuleTrack()
```

AST · строки 74–80

```
76 Если (UPropertyBagDetailsObject* DetailsObject = DetailsObjectWeakPtr.Get())
78   Вызывает DetailsObject->ClearFlags(RF_Standalone)
```

<a id="sym-340483"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::Initialize

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.cpp, строка 82 · function

```
void UE::UAF::Editor::FAnimNextModuleTrack::Initialize()
```

AST · строки 82–93

```
84 Записывает в ExistenceRange значение MakeShared<SEventTimelineView::FTimelineEventData>()
85 Вызывает ExistenceRange->EventWindows.Add({0,0, GetDisplayNameInternal(), GetDisplayNameInternal(), FLinearColor(0.1f,0.15f,0.11f)})
87 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
88 Объявляет — FDetailsViewArgs DetailsViewArgs;
89 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
90 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
92 Вызывает InitializeDetailsObject()
```

<a id="sym-340484"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::InitializeDetailsObject

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.cpp, строка 95 · function

```
UPropertyBagDetailsObject * UE::UAF::Editor::FAnimNextModuleTrack::InitializeDetailsObject()
```

AST · строки 95–102

```
97 Объявляет — UPropertyBagDetailsObject* DetailsObject = NewObject<UPropertyBagDetailsObject>();
98 Вызывает DetailsObject->SetFlags(RF_Standalone)
99 Записывает в DetailsObjectWeakPtr значение MakeWeakObjectPtr(DetailsObject)
100 Вызывает DetailsView->SetObject(DetailsObject)
101 Возвращает DetailsObject
```

<a id="sym-340485"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::GetTimelineViewInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.cpp, строка 105 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FAnimNextModuleTrack::GetTimelineViewInternal()
```

AST · строки 105–110

```
107 Возвращает SNew(SEventTimelineView) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .EventData_Raw(this, &FAnimNextModuleTrack::GetExistenceRange)
```

<a id="sym-340486"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::GetTimelineViewInternal::__anon7e658bf20102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.cpp, строка 108 · function

```
UE::UAF::Editor::FAnimNextModuleTrack::GetTimelineViewInternal::__anon7e658bf20102()
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — []
108 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-340487"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::UpdateInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.cpp, строка 112 · function

```
bool UE::UAF::Editor::FAnimNextModuleTrack::UpdateInternal()
```

AST · строки 112–216

```
114 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimNextModuleTrack::UpdateInternal)
116 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
117 Объявляет — const TRange<double> ViewRange = RewindDebugger->GetCurrentViewRange();
119 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
121 Объявляет — bool bChanged = false;
123 Если (const FUAFProvider* UAFProvider = AnalysisSession->ReadProvider<FUAFProvider>("UAFProvider"))
125   Объявляет — double CurrentScrubTime = IRewindDebugger::Instance()->CurrentTraceTime();
127   Объявляет — UPropertyBagDetailsObject* DetailsObject = DetailsObjectWeakPtr.Get();
128   Если (DetailsObject == nullptr)
131     Вызывает Initialize()
133     Записывает в DetailsObject значение DetailsObjectWeakPtr.Get()
134     Вызывает check(DetailsObject)
137   Если (InstanceId != 0)
139     Объявляет — TraceServices::FProviderReadScopeLock UAFProviderReadScope(*UAFProvider);
140     Если (const FDataInterfaceData* Data = UAFProvider->GetDataInterfaceData(InstanceId))
142       Если (PreviousScrubTime != CurrentScrubTime)
144         Записывает в PreviousScrubTime значение CurrentScrubTime
146         Вызывает DetailsObject->Properties.SetNum(0, EAllowShrinking::No)
147         Вызывает DetailsObject->NativeProperties.SetNum(0, EAllowShrinking::No)
149         Объявляет — bool bFrameFound;
150         Объявляет — TraceServices::FFrame MarkerFrame;
152         Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
153         Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*AnalysisSession);
154         Записывает в bFrameFound значение FrameProvider.GetFrameFromTime(TraceFrameType_Game, CurrentScrubTime, MarkerFrame)
157         Если (bFrameFound)
159           Вызывает Data->VariablesTimeline.EnumerateEvents(MarkerFrame.StartTime, MarkerFrame.EndTime, [UAFProvider, DetailsObject, AnalysisSession, this](double InStartTime, double InEndTime, uint32 InDepth, const FPropertyVariableData& VariableListData) { const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider"); if (VariableListData.ValueType == EPropertyVariableDataType::PropertyBag) { // First look up property description const FPropertyDescriptionData* DescriptionData = UAFProvider->GetPropertyDescriptionData(VariableListData.DescriptionHash); if (DescriptionData == nullptr) { // Can't do anything without a description return TraceServices::EEventEnumerate::Continue; } // Load the property descriptions FMemoryReader DescriptionReader(DescriptionData->PropertyBagData); FObjectAsTraceIdProxyArchiveReader DescriptionReaderProxy(DescriptionReader, GameplayProvider); DescriptionReaderProxy.UsingCustomVersion(UE::UAF::FUAFTrace::CustomVersionGUID); DescriptionReaderProxy << PropertyDescriptions; DetailsObject->Properties.SetNum(DetailsObject->Properties.Num() + 1); DetailsObject->Properties.Last().Name = DescriptionData->Name; FInstancedPropertyBag& PropertyBag = DetailsObject->Properties.Last().PropertyBag; PropertyBag.AddProperties(PropertyDescriptions); // Load the property values FMemoryReader Reader(VariableListData.ValueData); FObjectAsTraceIdProxyArchiveReader ReaderProxy(Reader, GameplayProvider); UPropertyBag* PropertyBagStruct = const_cast<UPropertyBag*>(DetailsObject->Properties.Last().PropertyBag.GetPropertyBagStruct()); if (PropertyBagStruct != nullptr) { PropertyBagStruct->SerializeItem(ReaderProxy, PropertyBag.GetMutableValue().GetMemory(), nullptr); } } else //(VariableListData.ValueType == EPropertyVariableDataType::InstancedStruct) { FMemoryReader Reader(VariableListData.ValueData); FObjectAsTraceIdProxyArchiveReader ReaderProxy(Reader, GameplayProvider); DetailsObject->NativeProperties.SetNum(DetailsObject->NativeProperties.Num() + 1); FInstancedStruct& InstancedStruct = DetailsObject->NativeProperties.Last(); FInstancedStruct::StaticStruct()->SerializeItem(ReaderProxy, &InstancedStruct, nullptr); } return TraceServices::EEventEnumerate::Continue; })
208       Вызывает ExistenceRange->EventWindows.SetNum(1, EAllowShrinking::No)
209       Записывает в ExistenceRange->EventWindows[0].TimeStart значение Data->StartTime
210       Записывает в ExistenceRange->EventWindows[0].TimeEnd значение Data->EndTime
215 Возвращает bChanged
```

<a id="sym-340488"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::UpdateInternal::__anon7e658bf20202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.cpp, строка 160 · function

```
UE::UAF::Editor::FAnimNextModuleTrack::UpdateInternal::__anon7e658bf20202(double InStartTime, double InEndTime, uint32 InDepth, const FPropertyVariableData& VariableListData)
```

Лямбда AST · строки 160–204

```
159 Захват лямбды — [UAFProvider, DetailsObject, AnalysisSession, this]
161 Объявляет — const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider");
162 Если (VariableListData.ValueType == EPropertyVariableDataType::PropertyBag)
165   Объявляет — const FPropertyDescriptionData* DescriptionData = UAFProvider->GetPropertyDescriptionData(VariableListData.DescriptionHash);
166   Если (DescriptionData == nullptr)
169     Возвращает TraceServices::EEventEnumerate::Continue
173   Объявляет — FMemoryReader DescriptionReader(DescriptionData->PropertyBagData);
174   Объявляет — FObjectAsTraceIdProxyArchiveReader DescriptionReaderProxy(DescriptionReader, GameplayProvider);
175   Вызывает DescriptionReaderProxy.UsingCustomVersion(UE::UAF::FUAFTrace::CustomVersionGUID)
176   Операция — DescriptionReaderProxy << PropertyDescriptions
177   Вызывает DetailsObject->Properties.SetNum(DetailsObject->Properties.Num() + 1)
178   Записывает в DetailsObject->Properties.Last().Name значение DescriptionData->Name
179   Объявляет — FInstancedPropertyBag& PropertyBag = DetailsObject->Properties.Last().PropertyBag;
180   Вызывает PropertyBag.AddProperties(PropertyDescriptions)
183   Объявляет — FMemoryReader Reader(VariableListData.ValueData);
184   Объявляет — FObjectAsTraceIdProxyArchiveReader ReaderProxy(Reader, GameplayProvider);
186   Объявляет — UPropertyBag* PropertyBagStruct = const_cast<UPropertyBag*>(DetailsObject->Properties.Last().PropertyBag.GetPropertyBagStruct());
187   Если (PropertyBagStruct != nullptr)
189     Вызывает PropertyBagStruct->SerializeItem(ReaderProxy, PropertyBag.GetMutableValue().GetMemory(), nullptr)
192 Иначе
194   Объявляет — FMemoryReader Reader(VariableListData.ValueData);
195   Объявляет — FObjectAsTraceIdProxyArchiveReader ReaderProxy(Reader, GameplayProvider);
197   Вызывает DetailsObject->NativeProperties.SetNum(DetailsObject->NativeProperties.Num() + 1)
198   Объявляет — FInstancedStruct& InstancedStruct = DetailsObject->NativeProperties.Last();
200   Вызывает FInstancedStruct::StaticStruct()->SerializeItem(ReaderProxy, &InstancedStruct, nullptr)
203 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-340489"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::HandleDoubleClickInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.cpp, строка 218 · function

```
bool UE::UAF::Editor::FAnimNextModuleTrack::HandleDoubleClickInternal()
```

AST · строки 218–252

```
220 Если (InstanceId == RewindDebugger::FObjectId::InvalidId)
222   Возвращает false
225 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
226 Если (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
228   Объявляет — FString AssetPath;
230   Объявляет — const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider");
231   Объявляет — const FUAFProvider* AnimNextProvider = IRewindDebugger::Instance()->GetAnalysisSession()->ReadProvider<FUAFProvider>("UAFProvider");
233   Объявляет — TraceServices::FProviderReadScopeLock AnimNextProviderReadScope(*AnimNextProvider);
234   Если (const FDataInterfaceData* ModuleData = AnimNextProvider->GetDataInterfaceData(InstanceId))
236     Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
237     Объявляет — const FObjectInfo& AssetInfo = GameplayProvider->GetObjectInfo(ModuleData->AssetId);
238     Если (!EnumHasAnyFlags(AssetInfo.Flags, EObjectInfoFlags::TransientObject))
240       Записывает в AssetPath значение AssetInfo.PathName
245   Если (!AssetPath.IsEmpty())
247     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AssetPath)
248     Возвращает true
251 Возвращает false
```

<a id="sym-340490"></a>

## UE::UAF::Editor::FAnimNextModuleTrackCreator::HasDebugInfoInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.cpp, строка 254 · function

```
bool UE::UAF::Editor::FAnimNextModuleTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & ObjectId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 254–257

```
256 Возвращает true
```

<a id="sym-340491"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::FAnimNextModuleTrack

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 49 · prototype

```
UE::UAF::Editor::FAnimNextModuleTrack::FAnimNextModuleTrack(uint64 InstanceId)
```

[Разбор связанной реализации](symbols-0341.md#sym-340481)

<a id="sym-340492"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::~FAnimNextModuleTrack

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 50 · prototype

```
UE::UAF::Editor::FAnimNextModuleTrack::~FAnimNextModuleTrack()
```

[Разбор связанной реализации](symbols-0341.md#sym-340482)

<a id="sym-340493"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::GetExistenceRange

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 52 · function

```
TSharedPtr<SEventTimelineView::FTimelineEventData> UE::UAF::Editor::FAnimNextModuleTrack::GetExistenceRange() const
```

AST · строки 52–52

```
52 Возвращает ExistenceRange
```

<a id="sym-340494"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::GetTimelineViewInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 54 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::FAnimNextModuleTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0341.md#sym-340485)

<a id="sym-340495"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::UpdateInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 55 · prototype

```
bool UE::UAF::Editor::FAnimNextModuleTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0341.md#sym-340487)

<a id="sym-340496"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::GetDetailsViewInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 57 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FAnimNextModuleTrack::GetDetailsViewInternal()
```

AST · строки 57–60

```
59 Возвращает DetailsView
```

<a id="sym-340497"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::GetIconInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 62 · function

```
FSlateIcon UE::UAF::Editor::FAnimNextModuleTrack::GetIconInternal()
```

AST · строки 62–65

```
64 Возвращает Icon
```

<a id="sym-340498"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::GetNameInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 67 · function

```
FName UE::UAF::Editor::FAnimNextModuleTrack::GetNameInternal() const
```

AST · строки 67–70

```
69 Возвращает "AnimNextModule"
```

<a id="sym-340499"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::GetObjectIdInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 72 · function

```
uint64 UE::UAF::Editor::FAnimNextModuleTrack::GetObjectIdInternal() const
```

AST · строки 72–75

```
74 Возвращает InstanceId
```

<a id="sym-340500"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::GetDisplayNameInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 77 · prototype

```
FText UE::UAF::Editor::FAnimNextModuleTrack::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340478)

<a id="sym-340501"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::HandleDoubleClickInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 78 · prototype

```
bool UE::UAF::Editor::FAnimNextModuleTrack::HandleDoubleClickInternal()
```

[Разбор связанной реализации](symbols-0341.md#sym-340489)

<a id="sym-340502"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::Initialize

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 80 · prototype

```
void UE::UAF::Editor::FAnimNextModuleTrack::Initialize()
```

[Разбор связанной реализации](symbols-0341.md#sym-340483)

<a id="sym-340503"></a>

## UE::UAF::Editor::FAnimNextModuleTrack::InitializeDetailsObject

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 81 · prototype

```
UPropertyBagDetailsObject * UE::UAF::Editor::FAnimNextModuleTrack::InitializeDetailsObject()
```

[Разбор связанной реализации](symbols-0341.md#sym-340484)

<a id="sym-340504"></a>

## UE::UAF::Editor::FAnimNextModuleTrackCreator::GetTargetTypeNameInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 98 · prototype

```
FName UE::UAF::Editor::FAnimNextModuleTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340477)

<a id="sym-340505"></a>

## UE::UAF::Editor::FAnimNextModuleTrackCreator::GetTrackTypesInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 99 · prototype

```
void UE::UAF::Editor::FAnimNextModuleTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340479)

<a id="sym-340506"></a>

## UE::UAF::Editor::FAnimNextModuleTrackCreator::CreateTrackInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 100 · prototype

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::UAF::Editor::FAnimNextModuleTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340480)

<a id="sym-340507"></a>

## UE::UAF::Editor::FAnimNextModuleTrackCreator::HasDebugInfoInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 101 · prototype

```
bool UE::UAF::Editor::FAnimNextModuleTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340490)

<a id="sym-340508"></a>

## UE::UAF::Editor::FAnimNextModuleTrackCreator::GetNameInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 104 · function

```
FName UE::UAF::Editor::FAnimNextModuleTrackCreator::GetNameInternal() const
```

AST · строки 104–107

```
106 Возвращает "AnimNextModule"
```

<a id="sym-340509"></a>

## UE::UAF::Editor::FAnimNextModuleTrackCreator::IsCreatingPrimaryChildTrackInternal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextModuleTrack.h, строка 109 · function

```
bool UE::UAF::Editor::FAnimNextModuleTrackCreator::IsCreatingPrimaryChildTrackInternal() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–112

```
111 Возвращает true
```

<a id="sym-340510"></a>

## FUAFProvider::FUAFProvider

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.cpp, строка 16 · function

```
FUAFProvider::FUAFProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 16–19

```
17 Инициализирует — : Session(InSession)
18 Пустое тело функции.
```

<a id="sym-340511"></a>

## FUAFProvider::AppendInstance

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.cpp, строка 21 · function

```
void FUAFProvider::AppendInstance(uint64 InstanceId,uint64 HostInstanceId,uint64 AssetId,uint64 OuterObjectId)
```

AST · строки 21–40

```
23 Вызывает EditAccessCheck()
25 Если (HostInstanceId == OuterObjectId)
27   Вызывает ComponentIdToSystemId.Add(OuterObjectId, InstanceId)
30 Объявляет — TSharedRef<FDataInterfaceData> Data = MakeShared<FDataInterfaceData>(Session);
31 Записывает в Data->InstanceId значение InstanceId
32 Записывает в Data->HostInstanceId значение HostInstanceId
33 Записывает в Data->OuterObjectId значение OuterObjectId
34 Записывает в Data->AssetId значение AssetId
36 Вызывает DataInterfaceData.Add(InstanceId, Data)
38 Объявляет — TArray<TSharedRef<FDataInterfaceData>>& ChildList = HostToChildDataMap.FindOrAdd(HostInstanceId);
39 Вызывает ChildList.AddUnique(Data)
```

<a id="sym-340512"></a>

## FUAFProvider::AppendVariables

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.cpp, строка 42 · function

```
void FUAFProvider::AppendVariables(double ProfileTime,double RecordingTime,uint64 DataInterfaceId,EPropertyVariableDataType PropertyVariableDataType,uint32 PropertyDescriptionHash,const TArrayView<const uint8> & VariableData)
```

AST · строки 42–58

```
44 Вызывает EditAccessCheck()
46 Если (const TSharedRef<FDataInterfaceData>* Data = DataInterfaceData.Find(DataInterfaceId))
48   Если (!VariableData.IsEmpty())
50     Вызывает (*Data)->VariablesTimeline.AppendEvent(ProfileTime, FPropertyVariableData(PropertyVariableDataType, PropertyDescriptionHash, VariableData))
52   Записывает в (*Data)->EndTime значение RecordingTime
53   Если ((*Data)->StartTime < 0)
55     Записывает в (*Data)->StartTime значение RecordingTime
```

<a id="sym-340513"></a>

## FUAFProvider::AppendVariableDescriptions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.cpp, строка 60 · function

```
void FUAFProvider::AppendVariableDescriptions(uint32 PropertyDescriptionHash,const TArrayView<const uint8> & VariableDescriptionData,const FString & Name)
```

AST · строки 60–71

```
62 Вызывает EditAccessCheck()
64 Если (HashToPropertyDescriptionDataMap.Contains(PropertyDescriptionHash) == false)
66   Если (!VariableDescriptionData.IsEmpty())
68     Вызывает HashToPropertyDescriptionDataMap.Add(PropertyDescriptionHash, FPropertyDescriptionData(VariableDescriptionData, Name))
```

<a id="sym-340514"></a>

## FUAFProvider::GetModuleId

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.cpp, строка 74 · function

```
bool FUAFProvider::GetModuleId(uint64 ComponentId,uint64 & OutModuleId) const
```

AST · строки 74–84

```
76 Вызывает ReadAccessCheck()
78 Если (const uint64* Id = ComponentIdToSystemId.Find(ComponentId))
80   Записывает в OutModuleId значение *Id
81   Возвращает true
83 Возвращает false
```

<a id="sym-340515"></a>

## FUAFProvider::GetDataInterfaceData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.cpp, строка 86 · function

```
const FDataInterfaceData * FUAFProvider::GetDataInterfaceData(uint64 DataInterfaceId) const
```

AST · строки 86–96

```
88 Вызывает ReadAccessCheck()
90 Объявляет — const TSharedRef<FDataInterfaceData>* Data = DataInterfaceData.Find(DataInterfaceId);
91 Если (Data)
93   Возвращает &**Data
95 Возвращает nullptr
```

<a id="sym-340516"></a>

## FUAFProvider::EnumerateChildInstances

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.cpp, строка 98 · function

```
void FUAFProvider::EnumerateChildInstances(uint64 InstanceId,TFunctionRef<void (const FDataInterfaceData &)> Callback) const
```

AST · строки 98–111

```
100 Вызывает ReadAccessCheck()
102 Если (const TArray<TSharedRef<FDataInterfaceData>>* Children = HostToChildDataMap.Find(InstanceId))
104   Перебор — for (auto Data : *Children)
106     Вызывает check (Data->HostInstanceId == InstanceId)
107     Вызывает Callback(*Data)
```

<a id="sym-340517"></a>

## FUAFProvider::EnumerateDataInterfaces

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.cpp, строка 113 · function

```
void FUAFProvider::EnumerateDataInterfaces(const double InStartTime,TFunctionRef<void (const TSharedRef<const FDataInterfaceData>)> Callback) const
```

AST · строки 113–124

```
115 Вызывает ReadAccessCheck()
117 Перебор — for (const auto& [InstanceId, InterfaceData] : DataInterfaceData)
119   Если (InterfaceData->StartTime <= InStartTime && InterfaceData->EndTime >= InStartTime)
121     Вызывает Callback(InterfaceData)
```

<a id="sym-340518"></a>

## FPropertyDescriptionData::FPropertyDescriptionData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 24 · function

```
FPropertyDescriptionData::FPropertyDescriptionData(TConstArrayView<uint8> DataView,const FString & InName)
```

AST · строки 24–24

```
24 Инициализирует — : PropertyBagData(DataView), Name(InName)
24 Пустое тело функции.
```

<a id="sym-340519"></a>

## FPropertyVariableData::FPropertyVariableData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 38 · function

```
FPropertyVariableData::FPropertyVariableData(EPropertyVariableDataType VariableDataType,uint32 DescriptionHash,TConstArrayView<uint8> Data)
```

AST · строки 38–39

```
39 Инициализирует — : ValueType (VariableDataType), DescriptionHash(DescriptionHash) , ValueData(Data)
39 Пустое тело функции.
```

<a id="sym-340520"></a>

## FDataInterfaceData::FDataInterfaceData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 48 · function

```
FDataInterfaceData::FDataInterfaceData(TraceServices::IAnalysisSession & Session)
```

AST · строки 48–57

```
49 Инициализирует — : VariablesTimeline(Session.GetLinearAllocator( )), InstanceId (0), HostInstanceId (0), OuterObjectId (0), AssetId (0), StartTime (-1), EndTime (-1)
56 Пустое тело функции.
```

<a id="sym-340521"></a>

## FUAFProvider::FUAFProvider

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 73 · prototype

```
FUAFProvider::FUAFProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0341.md#sym-340510)

<a id="sym-340522"></a>

## FUAFProvider::BeginRead

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 76 · function

```
void FUAFProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами TraceServices::GUAFProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает Lock.BeginRead(TraceServices::GUAFProviderLockState)
```

<a id="sym-340523"></a>

## FUAFProvider::EndRead

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 81 · function

```
void FUAFProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами TraceServices::GUAFProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает Lock.EndRead(TraceServices::GUAFProviderLockState)
```

<a id="sym-340524"></a>

## FUAFProvider::ReadAccessCheck

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 86 · function

```
void FUAFProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами TraceServices::GUAFProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает Lock.ReadAccessCheck(TraceServices::GUAFProviderLockState)
```

<a id="sym-340525"></a>

## FUAFProvider::BeginEdit

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 92 · function

```
void FUAFProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами TraceServices::GUAFProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает Lock.BeginWrite(TraceServices::GUAFProviderLockState)
```

<a id="sym-340526"></a>

## FUAFProvider::EndEdit

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 97 · function

```
void FUAFProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами TraceServices::GUAFProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает Lock.EndWrite(TraceServices::GUAFProviderLockState)
```

<a id="sym-340527"></a>

## FUAFProvider::EditAccessCheck

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 102 · function

```
void FUAFProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами TraceServices::GUAFProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает Lock.WriteAccessCheck(TraceServices::GUAFProviderLockState)
```

<a id="sym-340528"></a>

## FUAFProvider::AppendInstance

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 107 · prototype

```
void FUAFProvider::AppendInstance(uint64 InstanceId,uint64 HostInstanceId,uint64 AssetId,uint64 OuterObjectId)
```

[Разбор связанной реализации](symbols-0341.md#sym-340511)

<a id="sym-340529"></a>

## FUAFProvider::AppendVariables

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 108 · prototype

```
void FUAFProvider::AppendVariables(double ProfileTime,double RecordingTime,uint64 InModuleInstanceId,EPropertyVariableDataType PropertyVariableDataType,uint32 PropertyDescriptionHash,const TArrayView<const uint8> & VariableData)
```

[Разбор связанной реализации](symbols-0341.md#sym-340512)

<a id="sym-340530"></a>

## FUAFProvider::AppendVariableDescriptions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 109 · prototype

```
void FUAFProvider::AppendVariableDescriptions(uint32 PropertyDescriptionHash,const TArrayView<const uint8> & VariableDescriptionData,const FString & Name)
```

[Разбор связанной реализации](symbols-0341.md#sym-340513)

<a id="sym-340531"></a>

## FUAFProvider::GetModuleId

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 111 · prototype

```
bool FUAFProvider::GetModuleId(uint64 ComponentId,uint64 & OutModuleId) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340514)

<a id="sym-340532"></a>

## FUAFProvider::GetDataInterfaceData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 112 · prototype

```
const FDataInterfaceData * FUAFProvider::GetDataInterfaceData(uint64 DataInterfaceId) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340515)

<a id="sym-340533"></a>

## FUAFProvider::GetPropertyDescriptionData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 113 · function

```
const FPropertyDescriptionData * FUAFProvider::GetPropertyDescriptionData(uint32 PropertyDescriptionHash) const
```

AST · строки 113–113

```
113 Вызывает ReadAccessCheck()
113 Возвращает HashToPropertyDescriptionDataMap.Find(PropertyDescriptionHash)
```

<a id="sym-340534"></a>

## FUAFProvider::EnumerateChildInstances

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 115 · prototype

```
void FUAFProvider::EnumerateChildInstances(uint64 InstanceId,TFunctionRef<void (const FDataInterfaceData &)> Callback) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340516)

<a id="sym-340535"></a>

## FUAFProvider::EnumerateDataInterfaces

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextProvider.h, строка 116 · prototype

```
void FUAFProvider::EnumerateDataInterfaces(const double StartTime,TFunctionRef<void (const TSharedRef<const FDataInterfaceData>)> Callback) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340517)

<a id="sym-340536"></a>

## FUAFTraceModule::GetModuleInfo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextTraceModule.cpp, строка 11 · function

```
void FUAFTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 11–15

```
13 Записывает в OutModuleInfo.Name значение ModuleName
14 Записывает в OutModuleInfo.DisplayName значение TEXT("UAF")
```

<a id="sym-340537"></a>

## FUAFTraceModule::OnAnalysisBegin

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextTraceModule.cpp, строка 17 · function

```
void FUAFTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 17–23

```
19 Объявляет — TSharedPtr<FUAFProvider> UAFProvider = MakeShared<FUAFProvider>(InSession);
20 Вызывает InSession.AddProvider(FUAFProvider::ProviderName, UAFProvider)
22 Вызывает InSession.AddAnalyzer(new FUAFAnalyzer(InSession, *UAFProvider))
```

<a id="sym-340538"></a>

## FUAFTraceModule::GetLoggers

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextTraceModule.cpp, строка 25 · function

```
void FUAFTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 25–28

```
27 Вызывает OutLoggers.Add(TEXT("UAF"))
```

<a id="sym-340539"></a>

## FUAFTraceModule::GenerateReports

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextTraceModule.cpp, строка 30 · function

```
void FUAFTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 30–33

```
31 Пустое тело функции.
```

<a id="sym-340540"></a>

## FUAFTraceModule::GetModuleInfo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextTraceModule.h, строка 17 · prototype

```
void FUAFTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0341.md#sym-340536)

Комментарий исходника

```
TraceServices::IModule interface
```

<a id="sym-340541"></a>

## FUAFTraceModule::OnAnalysisBegin

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextTraceModule.h, строка 18 · prototype

```
void FUAFTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0341.md#sym-340537)

<a id="sym-340542"></a>

## FUAFTraceModule::GetLoggers

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextTraceModule.h, строка 19 · prototype

```
void FUAFTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0341.md#sym-340538)

<a id="sym-340543"></a>

## FUAFTraceModule::GenerateReports

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextTraceModule.h, строка 20 · prototype

```
void FUAFTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0341.md#sym-340539)

<a id="sym-340544"></a>

## FUAFTraceModule::GetCommandLineArgument

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/AnimNextTraceModule.h, строка 21 · function

```
const TCHAR * FUAFTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "chooser". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает TEXT("chooser")
```

<a id="sym-340545"></a>

## FRewindDebuggerUAF::FRewindDebuggerUAF

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/RewindDebuggerAnimNext.cpp, строка 8 · function

```
FRewindDebuggerUAF::FRewindDebuggerUAF()
```

AST · строки 8–11

```
9 Пустое тело функции.
```

<a id="sym-340546"></a>

## FRewindDebuggerUAF::Update

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/RewindDebuggerAnimNext.cpp, строка 13 · function

```
void FRewindDebuggerUAF::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-340547"></a>

## FRewindDebuggerUAF::FRewindDebuggerUAF

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/RewindDebuggerAnimNext.h, строка 16 · prototype

```
FRewindDebuggerUAF::FRewindDebuggerUAF()
```

[Разбор связанной реализации](symbols-0341.md#sym-340545)

<a id="sym-340548"></a>

## FRewindDebuggerUAF::~FRewindDebuggerUAF

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/RewindDebuggerAnimNext.h, строка 17 · function

```
FRewindDebuggerUAF::~FRewindDebuggerUAF()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-340549"></a>

## FRewindDebuggerUAF::Update

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RewindDebugger/RewindDebuggerAnimNext.h, строка 19 · prototype

```
void FRewindDebuggerUAF::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0341.md#sym-340546)

<a id="sym-340550"></a>

## UE::UAF::FRigVMCommands::FRigVMCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RigVMCommands.cpp, строка 10 · function

```
UE::UAF::FRigVMCommands::FRigVMCommands()
```

AST · строки 10–13

```
11 Инициализирует — : TCommands<FRigVMCommands>("AnimNextRigVM", LOCTEXT("AnimNextRigVMCommands", "RigVM"), NAME_None, "AnimNextStyle")
12 Пустое тело функции.
```

<a id="sym-340551"></a>

## UE::UAF::FRigVMCommands::RegisterCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RigVMCommands.cpp, строка 15 · function

```
void UE::UAF::FRigVMCommands::RegisterCommands()
```

AST · строки 15–19

```
17 Вызывает UI_COMMAND(Compile, "Compile", "Compile all relevant assets", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(AutoCompile, "Auto Compile", "Automatically compile on every edit", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-340552"></a>

## UE::UAF::FRigVMCommands::FRigVMCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RigVMCommands.h, строка 14 · prototype

```
UE::UAF::FRigVMCommands::FRigVMCommands()
```

[Разбор связанной реализации](symbols-0341.md#sym-340550)

<a id="sym-340553"></a>

## UE::UAF::FRigVMCommands::RegisterCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/RigVMCommands.h, строка 16 · prototype

```
void UE::UAF::FRigVMCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0341.md#sym-340551)

<a id="sym-340554"></a>

## UUAFEditorProjectSettings::UUAFEditorProjectSettings

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Settings/UAFEditorProjectSettings.cpp, строка 7 · function

```
UUAFEditorProjectSettings::UUAFEditorProjectSettings()
```

AST · строки 7–10

```
9 Записывает в UAFBrowserCategoryConfiguration значение "/UAFAnimGraph/Internal/TABC_UAFBrowserDefaultConfig.TABC_UAFBrowserDefaultConfig"
```

<a id="sym-340555"></a>

## UUAFEditorProjectSettings::UUAFEditorProjectSettings

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Settings/UAFEditorProjectSettings.h, строка 16 · prototype

```
UUAFEditorProjectSettings::UUAFEditorProjectSettings()
```

[Разбор связанной реализации](symbols-0341.md#sym-340554)

<a id="sym-340556"></a>

## UUAFEditorUserSettings::UUAFEditorUserSettings

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Settings/UAFEditorUserSettings.cpp, строка 7 · function

```
UUAFEditorUserSettings::UUAFEditorUserSettings()
```

AST · строки 7–30

```
11 Записывает в UAFBrowserHiddenColumns значение { "ItemDiskSize", "bUseNormalizedRootMotionScale", "Compressed Size (KB)", "ImportFileFramerate", "ImportResampleFramerate", "Interpolation", "Number of Frames", "Number of Keys", "NumberOfSampledKeys", "ParentAsset", "PreviewSkeletalMesh", "RetargetSource", "RetargetSourceAsset", "Skeleton", "Target Frame Rate", "Class" }
```

<a id="sym-340557"></a>

## UUAFEditorUserSettings::UUAFEditorUserSettings

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Settings/UAFEditorUserSettings.h, строка 16 · prototype

```
UUAFEditorUserSettings::UUAFEditorUserSettings()
```

[Разбор связанной реализации](symbols-0341.md#sym-340556)

<a id="sym-340558"></a>

## UUAFEditorUserSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Settings/UAFEditorUserSettings.h, строка 37 · prototype

```
UUAFEditorUserSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBrowserHiddenColumnsChanged,const TArray<FString> &)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBrowserHiddenColumnsChanged,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-340559"></a>

## UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonAnimationEditorsExtender.cpp, строка 16 · function

```
TObjectPtr<UClass> UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::GetAssetClass() const
```

Возвращает результат UAbstractSkeletonSetBinding::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает UAbstractSkeletonSetBinding::StaticClass()
```

<a id="sym-340560"></a>

## UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::GetAssetTypeDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonAnimationEditorsExtender.cpp, строка 21 · function

```
FText UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::GetAssetTypeDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Abstract Skeleton". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("DisplayName", "Abstract Skeleton")
```

<a id="sym-340561"></a>

## UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::GetAssetTypeDisplayIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonAnimationEditorsExtender.cpp, строка 26 · function

```
const FSlateBrush * UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::GetAssetTypeDisplayIcon() const
```

AST · строки 26–29

```
28 Возвращает FAppStyle::Get().GetBrush("Persona.AssetClass.SkeletalMesh")
```

<a id="sym-340562"></a>

## UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::FindAssetsOfType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonAnimationEditorsExtender.cpp, строка 31 · function

```
void UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::FindAssetsOfType(TArray<FAssetData> & OutAssets,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

AST · строки 31–51

```
33 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
34 Объявляет — FARFilter Filter;
35 Записывает в Filter.bRecursiveClasses значение true
36 Вызывает Filter.ClassPaths.Add(UAbstractSkeletonSetBinding::StaticClass()->GetClassPathName())
37 Вызывает Filter.ClassPaths.Add(UAbstractSkeletonLabelBinding::StaticClass()->GetClassPathName())
39 Если (TObjectPtr<const USkeleton> SkeletonAsset = AssetFamilyInterface.GetAssetOfType<USkeleton>())
41   Объявляет — const FAssetData SkeletonAssetData = FAssetData(SkeletonAsset.Get(), true);
42   Если (SkeletonAssetData.IsValid())
44     Вызывает Filter.TagsAndValues.Add( TEXT("Skeleton"), SkeletonAssetData.GetExportTextName())
50 Вызывает AssetRegistryModule.Get().GetAssets(Filter, OutAssets)
```

<a id="sym-340563"></a>

## UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::IsAssetCompatible

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonAnimationEditorsExtender.cpp, строка 53 · function

```
bool UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::IsAssetCompatible(const FAssetData & InAssetData,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

AST · строки 53–65

```
55 Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = InAssetData.TagsAndValues.FindTag(TEXT("Skeleton"));
56 Если (Result.IsSet())
58   Если (TObjectPtr<const USkeleton> SkeletonAsset = AssetFamilyInterface.GetAssetOfType<USkeleton>())
60     Возвращает Result.GetValue() == FSoftObjectPath(SkeletonAsset).ToString()
64 Возвращает false
```

<a id="sym-340564"></a>

## UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::FindCounterpartAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonAnimationEditorsExtender.cpp, строка 67 · function

```
void UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::FindCounterpartAssets(const UObject * InAsset,IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface)
```

AST · строки 67–89

```
69 Объявляет — TObjectPtr<USkeleton> Skeleton;
71 Если (const UAbstractSkeletonSetBinding* SetBinding = Cast<const UAbstractSkeletonSetBinding>(InAsset))
73   Записывает в Skeleton значение SetBinding->GetSkeleton()
75 Иначе
75   Если (const UAbstractSkeletonLabelBinding* LabelBinding = Cast<const UAbstractSkeletonLabelBinding>(InAsset))
77     Записывает в Skeleton значение LabelBinding->GetSkeleton()
80 Если (AssetFamilyInterface.IsAssetTypeInFamily<USkeleton>())
82   Вызывает AssetFamilyInterface.SetAssetOfType<USkeleton>(Skeleton)
85 Если (AssetFamilyInterface.IsAssetTypeInFamilyAndUnassigned<USkeletalMesh>() && Skeleton)
87   Вызывает AssetFamilyInterface.SetAssetOfType<USkeletalMesh>(Skeleton->GetPreviewMesh())
```

<a id="sym-340565"></a>

## UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::GetPosition

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonAnimationEditorsExtender.cpp, строка 91 · function

```
void UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::GetPosition(FName & OutBeforeClass,FName & OutAfterClass) const
```

AST · строки 91–95

```
93 Записывает в OutAfterClass значение USkeleton::StaticClass()->GetFName()
94 Записывает в OutBeforeClass значение USkeletalMesh::StaticClass()->GetFName()
```

<a id="sym-340566"></a>

## UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonAnimationEditorsExtender.h, строка 16 · prototype

```
TObjectPtr<UClass> UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340559)

Комментарий исходника

```
UAnimationEditorsAssetFamilyExtension
```

<a id="sym-340567"></a>

## UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::GetAssetTypeDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonAnimationEditorsExtender.h, строка 17 · prototype

```
FText UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::GetAssetTypeDisplayName() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340560)

<a id="sym-340568"></a>

## UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::GetAssetTypeDisplayIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonAnimationEditorsExtender.h, строка 18 · prototype

```
const FSlateBrush * UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::GetAssetTypeDisplayIcon() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340561)

<a id="sym-340569"></a>

## UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::FindAssetsOfType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonAnimationEditorsExtender.h, строка 19 · prototype

```
void UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::FindAssetsOfType(TArray<FAssetData> & OutAssets,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340562)

<a id="sym-340570"></a>

## UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::IsAssetCompatible

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonAnimationEditorsExtender.h, строка 20 · prototype

```
bool UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::IsAssetCompatible(const FAssetData & InAssetData,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340563)

<a id="sym-340571"></a>

## UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::FindCounterpartAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonAnimationEditorsExtender.h, строка 21 · prototype

```
void UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::FindCounterpartAssets(const UObject * InAsset,IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface)
```

[Разбор связанной реализации](symbols-0341.md#sym-340564)

<a id="sym-340572"></a>

## UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::GetPosition

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonAnimationEditorsExtender.h, строка 22 · prototype

```
void UAnimationEditorsAssetFamilyExtension_AbstractSkeleton::GetPosition(FName & OutBeforeClass,FName & OutAfterClass) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340565)

<a id="sym-340573"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::InitEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.cpp, строка 35 · function

```
void UE::UAF::Editor::FAbstractSkeletonEditor::InitEditor(const TArray<UObject * > & InObjects,const TSharedPtr<IToolkitHost> InToolkitHost)
```

AST · строки 35–155

```
37 Объявляет — TObjectPtr<UObject> InObject = InObjects[0];
39 Объявляет — bool bDefaultShowSetsTab = true;
40 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
42 Если (InObject->IsA<UAbstractSkeletonSetBinding>())
44   Записывает в SetBinding значение CastChecked<UAbstractSkeletonSetBinding>(InObject)
46   Записывает в PersonaToolkit значение PersonaModule.CreatePersonaToolkit( SetBinding.Get(), FPersonaToolkitArgs(), SetBinding->GetSkeleton())
52   Если (SetBinding->GetSkeleton())
54     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
55     Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
57     Объявляет — FARFilter Filter;
58     Вызывает Filter.ClassPaths.Add(UAbstractSkeletonLabelBinding::StaticClass()->GetClassPathName())
59     Вызывает Filter.TagsAndValues.Add(TEXT("Skeleton"), FAssetData(SetBinding->GetSkeleton()).GetExportTextName())
61     Объявляет — TArray<FAssetData> AssetList;
62     Вызывает AssetRegistry.GetAssets(Filter, AssetList)
64     Если (!AssetList.IsEmpty())
66       Записывает в LabelBinding значение CastChecked<UAbstractSkeletonLabelBinding>(AssetList[0].GetAsset())
70 Иначе
70   Если (InObject->IsA<UAbstractSkeletonLabelBinding>())
72     Записывает в LabelBinding значение CastChecked<UAbstractSkeletonLabelBinding>(InObject)
73     Записывает в bDefaultShowSetsTab значение false
75     Записывает в PersonaToolkit значение PersonaModule.CreatePersonaToolkit( LabelBinding.Get(), FPersonaToolkitArgs(), LabelBinding->GetSkeleton().Get())
81     Если (LabelBinding->GetSkeleton())
83       Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
84       Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
86       Объявляет — FARFilter Filter;
87       Вызывает Filter.ClassPaths.Add(UAbstractSkeletonSetBinding::StaticClass()->GetClassPathName())
88       Вызывает Filter.TagsAndValues.Add(TEXT("Skeleton"), FAssetData(LabelBinding->GetSkeleton()).GetExportTextName())
90       Объявляет — TArray<FAssetData> AssetList;
91       Вызывает AssetRegistry.GetAssets(Filter, AssetList)
93       Если (!AssetList.IsEmpty())
95         Записывает в SetBinding значение CastChecked<UAbstractSkeletonSetBinding>(AssetList[0].GetAsset())
100 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("AbstractSkeletonBindingEditorToolkit") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->SetHideTabWell(true) ->AddTab(Tabs::ViewportId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(Tabs::SetsId, ETabState::OpenedTab) ->AddTab(Tabs::LabelsId, ETabState::OpenedTab) ->SetForegroundTab(bDefaultShowSetsTab ? Tabs::SetsId : Tabs::LabelsId) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(Tabs::DetailsId, ETabState::OpenedTab) ) );
128 Вызывает FAssetEditorToolkit::InitAssetEditor(EToolkitMode::Standalone, InToolkitHost, "AbstractSkeletonEditor", Layout, true, true, InObjects)
130 Вызывает ExtendToolbar()
131 Вызывает RegenerateMenusAndToolbars()
133 Если (InObject->IsA<UAbstractSkeletonSetBinding>())
135   Если (SetsTab.IsValid())
137     Вызывает SetsTab->ActivateInParent(ETabActivationCause::SetDirectly)
139   Иначе
141     Вызывает GetAssociatedTabManager()->TryInvokeTab(Tabs::SetsId)
144 Иначе
146   Если (LabelsTab.IsValid())
148     Вызывает LabelsTab->ActivateInParent(ETabActivationCause::SetDirectly)
150   Иначе
152     Вызывает GetAssociatedTabManager()->TryInvokeTab(Tabs::LabelsId)
```

<a id="sym-340574"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::RegisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.cpp, строка 157 · function

```
void UE::UAF::Editor::FAbstractSkeletonEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 157–220

```
159 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
161 Вызывает CreateEditorModeManager()
163 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("AbstractSkeletonEditorToolkit", "Abstract Skeleton Editor"))
166 Вызывает InTabManager->RegisterTabSpawner(Tabs::SetsId, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { TSharedRef<SDockTab> Tab = SNew(SDockTab); SetsTab = Tab; TSharedRef<SWidget> TabWidget = SNew(SSetsTab) .ParentTab(Tab) .SetBinding(SetBinding); Tab->SetContent(TabWidget); return Tab; })) .SetDisplayName(LOCTEXT("SetsTab_DisplayName", "Sets")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), ("ClassIcon.GroupActor")))
184 Вызывает InTabManager->RegisterTabSpawner(Tabs::LabelsId, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { TSharedRef<SDockTab> Tab = SNew(SDockTab); LabelsTab = Tab; TSharedRef<SWidget> TabWidget = SNew(SLabelsTab) .ParentTab(Tab) .LabelBinding(LabelBinding) .AbstractSkeletonEditor(SharedThis(this)); Tab->SetContent(TabWidget); return Tab; })) .SetDisplayName(LOCTEXT("LabelsTab_DisplayName", "Labels")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), ("Icons.Tag")))
203 Вызывает InTabManager->RegisterTabSpawner(Tabs::ViewportId, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); FPersonaViewportArgs PersonaViewportArgs(PersonaToolkit->GetPreviewScene()); TSharedRef<FWorkflowTabFactory> ViewportTabFactory = PersonaModule.CreatePersonaViewportTabFactory(SharedThis(this), PersonaViewportArgs); FWorkflowTabSpawnInfo SpawnInfo; return SNew(SDockTab) [ ViewportTabFactory->CreateTabBody(SpawnInfo) ]; })) .SetDisplayName(LOCTEXT("ViewportTab_DisplayName", "Viewport")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-340575"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::RegisterTabSpawners::__anond26535690102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.cpp, строка 167 · function

```
UE::UAF::Editor::FAbstractSkeletonEditor::RegisterTabSpawners::__anond26535690102(const FSpawnTabArgs&)
```

Лямбда AST · строки 167–178

```
166 Захват лямбды — [this]
168 Объявляет — TSharedRef<SDockTab> Tab = SNew(SDockTab);
169 Записывает в SetsTab значение Tab
171 Объявляет — TSharedRef<SWidget> TabWidget = SNew(SSetsTab) .ParentTab(Tab) .SetBinding(SetBinding);
175 Вызывает Tab->SetContent(TabWidget)
177 Возвращает Tab
```

<a id="sym-340576"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::RegisterTabSpawners::__anond26535690202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.cpp, строка 185 · function

```
UE::UAF::Editor::FAbstractSkeletonEditor::RegisterTabSpawners::__anond26535690202(const FSpawnTabArgs&)
```

Лямбда AST · строки 185–197

```
184 Захват лямбды — [this]
186 Объявляет — TSharedRef<SDockTab> Tab = SNew(SDockTab);
187 Записывает в LabelsTab значение Tab
189 Объявляет — TSharedRef<SWidget> TabWidget = SNew(SLabelsTab) .ParentTab(Tab) .LabelBinding(LabelBinding) .AbstractSkeletonEditor(SharedThis(this));
194 Вызывает Tab->SetContent(TabWidget)
196 Возвращает Tab
```

<a id="sym-340577"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::RegisterTabSpawners::__anond26535690302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.cpp, строка 204 · function

```
UE::UAF::Editor::FAbstractSkeletonEditor::RegisterTabSpawners::__anond26535690302(const FSpawnTabArgs&)
```

Лямбда AST · строки 204–217

```
203 Захват лямбды — [this]
205 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
207 Объявляет — FPersonaViewportArgs PersonaViewportArgs(PersonaToolkit->GetPreviewScene());
209 Объявляет — TSharedRef<FWorkflowTabFactory> ViewportTabFactory = PersonaModule.CreatePersonaViewportTabFactory(SharedThis(this), PersonaViewportArgs);
211 Объявляет — FWorkflowTabSpawnInfo SpawnInfo;
213 Возвращает SNew(SDockTab) [ ViewportTabFactory->CreateTabBody(SpawnInfo) ]
```

<a id="sym-340578"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::UnregisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.cpp, строка 222 · function

```
void UE::UAF::Editor::FAbstractSkeletonEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 222–229

```
224 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
225 Вызывает InTabManager->UnregisterTabSpawner(Tabs::SetsId)
226 Вызывает InTabManager->UnregisterTabSpawner(Tabs::LabelsId)
227 Вызывает InTabManager->UnregisterTabSpawner(Tabs::ViewportId)
228 Вызывает InTabManager->UnregisterTabSpawner(Tabs::DetailsId)
```

<a id="sym-340579"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::ExtendToolbar

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.cpp, строка 231 · function

```
void UE::UAF::Editor::FAbstractSkeletonEditor::ExtendToolbar()
```

AST · строки 231–258

```
233 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
234 Вызывает AddToolbarExtender(ToolbarExtender)
236 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([this](FToolBarBuilder& ToolbarBuilder) { FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); if (SetBinding.IsValid()) { TSharedRef<class IAssetFamily> AssetFamily = PersonaModule.CreatePersonaAssetFamily(SetBinding->GetSkeleton().Get()); TSharedRef<SWidget> Widget = PersonaModule.CreateAssetFamilyShortcutWidget(SharedThis(this), AssetFamily); AddToolbarWidget(Widget); } else if (LabelBinding.IsValid()) { TSharedRef<class IAssetFamily> AssetFamily = PersonaModule.CreatePersonaAssetFamily(LabelBinding->GetSkeleton().Get()); TSharedRef<SWidget> Widget = PersonaModule.CreateAssetFamilyShortcutWidget(SharedThis(this), AssetFamily); AddToolbarWidget(Widget); } } ))
```

<a id="sym-340580"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::ExtendToolbar::__anond26535690402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.cpp, строка 241 · function

```
UE::UAF::Editor::FAbstractSkeletonEditor::ExtendToolbar::__anond26535690402(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 241–256

```
240 Захват лямбды — [this]
242 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
244 Если (SetBinding.IsValid())
246   Объявляет — TSharedRef<class IAssetFamily> AssetFamily = PersonaModule.CreatePersonaAssetFamily(SetBinding->GetSkeleton().Get());
247   Объявляет — TSharedRef<SWidget> Widget = PersonaModule.CreateAssetFamilyShortcutWidget(SharedThis(this), AssetFamily);
248   Вызывает AddToolbarWidget(Widget)
250 Иначе
250   Если (LabelBinding.IsValid())
252     Объявляет — TSharedRef<class IAssetFamily> AssetFamily = PersonaModule.CreatePersonaAssetFamily(LabelBinding->GetSkeleton().Get());
253     Объявляет — TSharedRef<SWidget> Widget = PersonaModule.CreateAssetFamilyShortcutWidget(SharedThis(this), AssetFamily);
254     Вызывает AddToolbarWidget(Widget)
```

<a id="sym-340581"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::CreateEditorModeManager

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.cpp, строка 260 · function

```
void UE::UAF::Editor::FAbstractSkeletonEditor::CreateEditorModeManager()
```

AST · строки 260–266

```
262 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
263 Объявляет — TSharedPtr<IPersonaEditorModeManager> PersonaModeManager = MakeShareable(PersonaModule.CreatePersonaEditorModeManager());
265 Записывает в EditorModeManager значение PersonaModeManager
```

<a id="sym-340582"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::GetToolkitName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.cpp, строка 268 · function

```
FText UE::UAF::Editor::FAbstractSkeletonEditor::GetToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "ToolkitName", "Abstract Skeleton Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает LOCTEXT("ToolkitName", "Abstract Skeleton Editor")
```

<a id="sym-340583"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::GetDefaultTabIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.cpp, строка 273 · function

```
const FSlateBrush * UE::UAF::Editor::FAbstractSkeletonEditor::GetDefaultTabIcon() const
```

AST · строки 273–276

```
275 Возвращает FAppStyle::Get().GetBrush("SkeletonTree.Bone")
```

<a id="sym-340584"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::GetDefaultTabColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.cpp, строка 278 · function

```
FLinearColor UE::UAF::Editor::FAbstractSkeletonEditor::GetDefaultTabColor() const
```

AST · строки 278–281

```
280 Возвращает FLinearColor::White
```

<a id="sym-340585"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::GetToolkitToolTipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.cpp, строка 283 · function

```
FText UE::UAF::Editor::FAbstractSkeletonEditor::GetToolkitToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "ToolkitTooltip", "Editor for manipulating a Skeleton's Set Bindings and Label Bindings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает LOCTEXT("ToolkitTooltip", "Editor for manipulating a Skeleton's Set Bindings and Label Bindings")
```

<a id="sym-340586"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::GetPersonaToolkit

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.cpp, строка 288 · function

```
TSharedPtr<IPersonaToolkit> UE::UAF::Editor::FAbstractSkeletonEditor::GetPersonaToolkit() const
```

AST · строки 288–291

```
290 Возвращает PersonaToolkit
```

<a id="sym-340587"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::InitEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.h, строка 18 · prototype

```
void UE::UAF::Editor::FAbstractSkeletonEditor::InitEditor(const TArray<UObject * > & InObjects,const TSharedPtr<IToolkitHost> InToolkitHost)
```

[Разбор связанной реализации](symbols-0341.md#sym-340573)

<a id="sym-340588"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::RegisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.h, строка 21 · prototype

```
void UE::UAF::Editor::FAbstractSkeletonEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0341.md#sym-340574)

Комментарий исходника

```
Begin FWorkflowCentricApplication
```

<a id="sym-340589"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::UnregisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.h, строка 22 · prototype

```
void UE::UAF::Editor::FAbstractSkeletonEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0341.md#sym-340578)

<a id="sym-340590"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::CreateEditorModeManager

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.h, строка 23 · prototype

```
void UE::UAF::Editor::FAbstractSkeletonEditor::CreateEditorModeManager()
```

[Разбор связанной реализации](symbols-0341.md#sym-340581)

<a id="sym-340591"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::GetToolkitName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.h, строка 25 · prototype

```
FText UE::UAF::Editor::FAbstractSkeletonEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340582)

<a id="sym-340592"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::GetDefaultTabIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.h, строка 26 · prototype

```
const FSlateBrush * UE::UAF::Editor::FAbstractSkeletonEditor::GetDefaultTabIcon() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340583)

<a id="sym-340593"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::GetDefaultTabColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.h, строка 27 · prototype

```
FLinearColor UE::UAF::Editor::FAbstractSkeletonEditor::GetDefaultTabColor() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340584)

<a id="sym-340594"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::GetToolkitToolTipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.h, строка 28 · prototype

```
FText UE::UAF::Editor::FAbstractSkeletonEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340585)

<a id="sym-340595"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::GetToolkitFName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.h, строка 29 · function

```
FName UE::UAF::Editor::FAbstractSkeletonEditor::GetToolkitFName() const
```

AST · строки 29–29

```
29 Возвращает "AbstractSkeletonEditor"
```

<a id="sym-340596"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::GetBaseToolkitName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.h, строка 30 · function

```
FText UE::UAF::Editor::FAbstractSkeletonEditor::GetBaseToolkitName() const
```

Возвращает результат INVTEXT с аргументами "Abstract Skeleton Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает INVTEXT("Abstract Skeleton Editor")
```

<a id="sym-340597"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::GetWorldCentricTabPrefix

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.h, строка 31 · function

```
FString UE::UAF::Editor::FAbstractSkeletonEditor::GetWorldCentricTabPrefix() const
```

AST · строки 31–31

```
31 Возвращает "Abstract Skeleton Editor "
```

<a id="sym-340598"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::GetWorldCentricTabColorScale

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.h, строка 32 · function

```
FLinearColor UE::UAF::Editor::FAbstractSkeletonEditor::GetWorldCentricTabColorScale() const
```

AST · строки 32–32

```
32 Возвращает {}
```

<a id="sym-340599"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::GetPersonaToolkit

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.h, строка 36 · prototype

```
TSharedPtr<IPersonaToolkit> UE::UAF::Editor::FAbstractSkeletonEditor::GetPersonaToolkit() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340586)

Комментарий исходника

```
Begin IAbstractSkeletonEditor
```

<a id="sym-340600"></a>

## UE::UAF::Editor::FAbstractSkeletonEditor::ExtendToolbar

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/AbstractSkeletonEditor.h, строка 40 · prototype

```
void UE::UAF::Editor::FAbstractSkeletonEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0341.md#sym-340579)

<a id="sym-340601"></a>

## UE::UAF::Editor::IAbstractSkeletonEditor::~IAbstractSkeletonEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/IAbstractSkeletonEditor.h, строка 15 · prototype

```
UE::UAF::Editor::IAbstractSkeletonEditor::~IAbstractSkeletonEditor()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-340602"></a>

## UE::UAF::Editor::IAbstractSkeletonEditor::GetPersonaToolkit

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/IAbstractSkeletonEditor.h, строка 16 · prototype

```
TSharedPtr<IPersonaToolkit> UE::UAF::Editor::IAbstractSkeletonEditor::GetPersonaToolkit() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340603"></a>

## UE::UAF::Editor::FBoneDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/BoneDragDrop.h, строка 18 · function

```
UE::UAF::Editor::FBoneDragDropOp::DRAG_DROP_OPERATOR_TYPE(FBoneDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 18–29

```
22 Объявляет — TSharedRef<FBoneDragDropOp> Operation = MakeShared<FBoneDragDropOp>();
23 Записывает в Operation->LabelBinding значение InLabelBinding
24 Записывает в Operation->BoneName значение InBoneName
26 Вызывает Operation->Construct()
28 Возвращает Operation
```

<a id="sym-340604"></a>

## UE::UAF::Editor::FBoneDragDropOp::GetDefaultDecorator

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/BoneDragDrop.h, строка 31 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FBoneDragDropOp::GetDefaultDecorator() const
```

AST · строки 31–90

```
33 Возвращает SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(FMargin(8.0f, 4.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f)) [ SNew(SImage) .Visibility_Lambda([this]() { return HoveredLabel != NAME_None ? EVisibility::Collapsed : EVisibility::Visible; }) .Image(FAppStyle::Get().GetBrush("SkeletonTree.Bone")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f)) [ SNew(STextBlock) .Visibility_Lambda([this]() { return HoveredLabel != NAME_None ? EVisibility::Collapsed : EVisibility::Visible; }) .Text(FText::FromName(BoneName)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f)) [ SNew(SImage) .Visibility_Lambda([this]() { return HoveredLabel == NAME_None ? EVisibility::Collapsed : EVisibility::Visible; }) .Image(FAppStyle::Get().GetBrush("Icons.Link")) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.AccentBlue")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f)) [ SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .Visibility_Lambda([this]() { return HoveredLabel == NAME_None ? EVisibility::Collapsed : EVisibility::Visible; }) .Text_Lambda([this]() { return FText::Format(LOCTEXT("BindBoneToLabelTooltip", "Bind <RichTextBlock.Bold>{0}</> to <RichTextBlock.Bold>{1}</>"), FText::FromName(BoneName), FText::FromName(HoveredLabel)); }) ] ]
```

<a id="sym-340605"></a>

## UE::UAF::Editor::FBoneDragDropOp::GetDefaultDecorator::__anone0fe8f670102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/BoneDragDrop.h, строка 45 · function

```
UE::UAF::Editor::FBoneDragDropOp::GetDefaultDecorator::__anone0fe8f670102()
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [this]
46 Возвращает HoveredLabel != NAME_None ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-340606"></a>

## UE::UAF::Editor::FBoneDragDropOp::GetDefaultDecorator::__anone0fe8f670202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/BoneDragDrop.h, строка 56 · function

```
UE::UAF::Editor::FBoneDragDropOp::GetDefaultDecorator::__anone0fe8f670202()
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — [this]
57 Возвращает HoveredLabel != NAME_None ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-340607"></a>

## UE::UAF::Editor::FBoneDragDropOp::GetDefaultDecorator::__anone0fe8f670302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/BoneDragDrop.h, строка 67 · function

```
UE::UAF::Editor::FBoneDragDropOp::GetDefaultDecorator::__anone0fe8f670302()
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [this]
68 Возвращает HoveredLabel == NAME_None ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-340608"></a>

## UE::UAF::Editor::FBoneDragDropOp::GetDefaultDecorator::__anone0fe8f670402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/BoneDragDrop.h, строка 80 · function

```
UE::UAF::Editor::FBoneDragDropOp::GetDefaultDecorator::__anone0fe8f670402()
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [this]
81 Возвращает HoveredLabel == NAME_None ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-340609"></a>

## UE::UAF::Editor::FBoneDragDropOp::GetDefaultDecorator::__anone0fe8f670502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/BoneDragDrop.h, строка 84 · function

```
UE::UAF::Editor::FBoneDragDropOp::GetDefaultDecorator::__anone0fe8f670502()
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [this]
85 Возвращает FText::Format(LOCTEXT("BindBoneToLabelTooltip", "Bind <RichTextBlock.Bold>{0}</> to <RichTextBlock.Bold>{1}</>"), FText::FromName(BoneName), FText::FromName(HoveredLabel))
```

<a id="sym-340610"></a>

## UE::UAF::Editor::FBoneDragDropOp::SetHoveredLabel

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/BoneDragDrop.h, строка 92 · function

```
void UE::UAF::Editor::FBoneDragDropOp::SetHoveredLabel(const FName InLabel)
```

Выполняет присваивание HoveredLabel из InLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в HoveredLabel значение InLabel
```

<a id="sym-340611"></a>

## UE::UAF::Editor::ILabelBindingWidget::~ILabelBindingWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/ILabelBinding.h, строка 16 · prototype

```
UE::UAF::Editor::ILabelBindingWidget::~ILabelBindingWidget()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-340612"></a>

## UE::UAF::Editor::ILabelBindingWidget::ScrollToLabel

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/ILabelBinding.h, строка 18 · prototype

```
void UE::UAF::Editor::ILabelBindingWidget::ScrollToLabel(const TObjectPtr<const UAbstractSkeletonLabelCollection> InLabelCollection,const FName InLabel)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340613"></a>

## UE::UAF::Editor::ILabelBindingWidget::RepopulateTreeData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/ILabelBinding.h, строка 20 · prototype

```
void UE::UAF::Editor::ILabelBindingWidget::RepopulateTreeData()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340614"></a>

## UE::UAF::Editor::ILabelBindingWidget::GetLabelBinding

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/ILabelBinding.h, строка 22 · prototype

```
TWeakObjectPtr<UAbstractSkeletonLabelBinding> UE::UAF::Editor::ILabelBindingWidget::GetLabelBinding() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340615"></a>

## UE::UAF::Editor::ILabelSkeletonTreeWidget::~ILabelSkeletonTreeWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/ILabelSkeletonTree.h, строка 13 · prototype

```
UE::UAF::Editor::ILabelSkeletonTreeWidget::~ILabelSkeletonTreeWidget()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-340616"></a>

## UE::UAF::Editor::ILabelSkeletonTreeWidget::ScrollToBone

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/ILabelSkeletonTree.h, строка 15 · prototype

```
void UE::UAF::Editor::ILabelSkeletonTreeWidget::ScrollToBone(const FName InBoneName)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340617"></a>

## UE::UAF::Editor::ILabelSkeletonTreeWidget::RepopulateTreeData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/ILabelSkeletonTree.h, строка 17 · prototype

```
void UE::UAF::Editor::ILabelSkeletonTreeWidget::RepopulateTreeData()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340618"></a>

## UE::UAF::Editor::ILabelsTab::~ILabelsTab

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/ILabelsTab.h, строка 16 · prototype

```
UE::UAF::Editor::ILabelsTab::~ILabelsTab()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-340619"></a>

## UE::UAF::Editor::ILabelsTab::GetLabelBindingWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/ILabelsTab.h, строка 18 · prototype

```
TSharedPtr<ILabelBindingWidget> UE::UAF::Editor::ILabelsTab::GetLabelBindingWidget() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340620"></a>

## UE::UAF::Editor::ILabelsTab::GetLabelSkeletonTreeWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/ILabelsTab.h, строка 20 · prototype

```
TSharedPtr<ILabelSkeletonTreeWidget> UE::UAF::Editor::ILabelsTab::GetLabelSkeletonTreeWidget() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340621"></a>

## UE::UAF::Editor::ILabelsTab::RepopulateLabelData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/ILabelsTab.h, строка 22 · prototype

```
void UE::UAF::Editor::ILabelsTab::RepopulateLabelData()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340622"></a>

## UE::UAF::Editor::ILabelsTab::GetAbstractSkeletonEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/ILabelsTab.h, строка 24 · prototype

```
TWeakPtr<IAbstractSkeletonEditor> UE::UAF::Editor::ILabelsTab::GetAbstractSkeletonEditor() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340623"></a>

## UAssetDefinition_AbstractSkeletonLabelBinding::GetAssetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelBindingAssetDefinition.cpp, строка 10 · function

```
FText UAssetDefinition_AbstractSkeletonLabelBinding::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LabelBinding", "UAF Label Binding". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("LabelBinding", "UAF Label Binding")
```

<a id="sym-340624"></a>

## UAssetDefinition_AbstractSkeletonLabelBinding::GetAssetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelBindingAssetDefinition.cpp, строка 15 · function

```
FLinearColor UAssetDefinition_AbstractSkeletonLabelBinding::GetAssetColor() const
```

AST · строки 15–18

```
17 Возвращает FLinearColor(FColor(21, 119, 53))
```

<a id="sym-340625"></a>

## UAssetDefinition_AbstractSkeletonLabelBinding::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelBindingAssetDefinition.cpp, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AbstractSkeletonLabelBinding::GetAssetClass() const
```

Возвращает результат UAbstractSkeletonLabelBinding::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает UAbstractSkeletonLabelBinding::StaticClass()
```

<a id="sym-340626"></a>

## UAssetDefinition_AbstractSkeletonLabelBinding::OpenAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelBindingAssetDefinition.cpp, строка 25 · function

```
EAssetCommandResult UAssetDefinition_AbstractSkeletonLabelBinding::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 25–35

```
27 Если (OpenArgs.OpenMethod == EAssetOpenMethod::Edit)
29   Объявляет — TArray<UObject*> Assets = OpenArgs.LoadObjects<UObject>();
31   Вызывает MakeShared<UE::UAF::Editor::FAbstractSkeletonEditor>()->InitEditor(Assets, OpenArgs.ToolkitHost)
34 Возвращает EAssetCommandResult::Handled
```

<a id="sym-340627"></a>

## UAssetDefinition_AbstractSkeletonLabelBinding::GetAssetCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelBindingAssetDefinition.cpp, строка 37 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AbstractSkeletonLabelBinding::GetAssetCategories() const
```

AST · строки 37–41

```
39 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation, LOCTEXT("UAFSubMenu", "Animation Framework")) };
40 Возвращает Categories
```

<a id="sym-340628"></a>

## UAssetDefinition_AbstractSkeletonLabelBinding::GetAssetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelBindingAssetDefinition.h, строка 16 · prototype

```
FText UAssetDefinition_AbstractSkeletonLabelBinding::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340623)

Комментарий исходника

```
Begin UAssetDefinition
```

<a id="sym-340629"></a>

## UAssetDefinition_AbstractSkeletonLabelBinding::GetAssetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelBindingAssetDefinition.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_AbstractSkeletonLabelBinding::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340624)

<a id="sym-340630"></a>

## UAssetDefinition_AbstractSkeletonLabelBinding::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelBindingAssetDefinition.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_AbstractSkeletonLabelBinding::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340625)

<a id="sym-340631"></a>

## UAssetDefinition_AbstractSkeletonLabelBinding::OpenAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelBindingAssetDefinition.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_AbstractSkeletonLabelBinding::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340626)

<a id="sym-340632"></a>

## UAssetDefinition_AbstractSkeletonLabelBinding::GetAssetCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelBindingAssetDefinition.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AbstractSkeletonLabelBinding::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340627)

<a id="sym-340633"></a>

## UAbstractSkeletonLabelBindingFactory::UAbstractSkeletonLabelBindingFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelBindingFactory.cpp, строка 8 · function

```
UAbstractSkeletonLabelBindingFactory::UAbstractSkeletonLabelBindingFactory()
```

AST · строки 8–13

```
10 Записывает в bCreateNew значение true
11 Записывает в bEditAfterNew значение true
12 Записывает в SupportedClass значение UAbstractSkeletonLabelBinding::StaticClass()
```

<a id="sym-340634"></a>

## UAbstractSkeletonLabelBindingFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelBindingFactory.cpp, строка 15 · function

```
bool UAbstractSkeletonLabelBindingFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–18

```
17 Возвращает true
```

<a id="sym-340635"></a>

## UAbstractSkeletonLabelBindingFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelBindingFactory.cpp, строка 20 · function

```
UObject * UAbstractSkeletonLabelBindingFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 20–31

```
22 Объявляет — EObjectFlags FlagsToUse = Flags | RF_Public | RF_Standalone | RF_Transactional | RF_LoadCompleted;
23 Если (InParent == GetTransientPackage())
25   Обновляет FlagsToUse операцией &= с ~RF_Standalone
28 Объявляет — TObjectPtr<UAbstractSkeletonLabelBinding> NewLabelBinding = NewObject<UAbstractSkeletonLabelBinding>(InParent, Class, Name, FlagsToUse);
30 Возвращает NewLabelBinding
```

<a id="sym-340636"></a>

## UAbstractSkeletonLabelBindingFactory::UAbstractSkeletonLabelBindingFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelBindingFactory.h, строка 15 · prototype

```
UAbstractSkeletonLabelBindingFactory::UAbstractSkeletonLabelBindingFactory()
```

[Разбор связанной реализации](symbols-0341.md#sym-340633)

<a id="sym-340637"></a>

## UAbstractSkeletonLabelBindingFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelBindingFactory.h, строка 17 · prototype

```
bool UAbstractSkeletonLabelBindingFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0341.md#sym-340634)

<a id="sym-340638"></a>

## UAbstractSkeletonLabelBindingFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelBindingFactory.h, строка 18 · prototype

```
UObject * UAbstractSkeletonLabelBindingFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0341.md#sym-340635)

<a id="sym-340639"></a>

## UAbstractSkeletonLabelBindingFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelBindingFactory.h, строка 19 · function

```
UObject * UAbstractSkeletonLabelBindingFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-340640"></a>

## UAssetDefinition_AbstractSkeletonLabelCollection::GetAssetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionAssetDefinition.cpp, строка 10 · function

```
FText UAssetDefinition_AbstractSkeletonLabelCollection::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LabelCollection", "UAF Label Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("LabelCollection", "UAF Label Collection")
```

<a id="sym-340641"></a>

## UAssetDefinition_AbstractSkeletonLabelCollection::GetAssetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionAssetDefinition.cpp, строка 15 · function

```
FLinearColor UAssetDefinition_AbstractSkeletonLabelCollection::GetAssetColor() const
```

AST · строки 15–18

```
17 Возвращает FLinearColor(FColor(73, 148, 98))
```

<a id="sym-340642"></a>

## UAssetDefinition_AbstractSkeletonLabelCollection::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionAssetDefinition.cpp, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AbstractSkeletonLabelCollection::GetAssetClass() const
```

Возвращает результат UAbstractSkeletonLabelCollection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает UAbstractSkeletonLabelCollection::StaticClass()
```

<a id="sym-340643"></a>

## UAssetDefinition_AbstractSkeletonLabelCollection::OpenAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionAssetDefinition.cpp, строка 25 · function

```
EAssetCommandResult UAssetDefinition_AbstractSkeletonLabelCollection::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 25–35

```
27 Если (OpenArgs.OpenMethod == EAssetOpenMethod::Edit)
29   Объявляет — TArray<UObject*> Assets = OpenArgs.LoadObjects<UObject>();
31   Вызывает MakeShared<UE::UAF::Editor::FLabelCollectionEditorToolkit>()->InitEditor(Assets)
34 Возвращает EAssetCommandResult::Handled
```

<a id="sym-340644"></a>

## UAssetDefinition_AbstractSkeletonLabelCollection::GetAssetCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionAssetDefinition.cpp, строка 37 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AbstractSkeletonLabelCollection::GetAssetCategories() const
```

AST · строки 37–41

```
39 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation, LOCTEXT("UAFSubMenu", "Animation Framework")) };
40 Возвращает Categories
```

<a id="sym-340645"></a>

## UAssetDefinition_AbstractSkeletonLabelCollection::GetAssetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionAssetDefinition.h, строка 16 · prototype

```
FText UAssetDefinition_AbstractSkeletonLabelCollection::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340640)

Комментарий исходника

```
Begin UAssetDefinition
```

<a id="sym-340646"></a>

## UAssetDefinition_AbstractSkeletonLabelCollection::GetAssetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionAssetDefinition.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_AbstractSkeletonLabelCollection::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340641)

<a id="sym-340647"></a>

## UAssetDefinition_AbstractSkeletonLabelCollection::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionAssetDefinition.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_AbstractSkeletonLabelCollection::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340642)

<a id="sym-340648"></a>

## UAssetDefinition_AbstractSkeletonLabelCollection::OpenAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionAssetDefinition.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_AbstractSkeletonLabelCollection::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340643)

<a id="sym-340649"></a>

## UAssetDefinition_AbstractSkeletonLabelCollection::GetAssetCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionAssetDefinition.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AbstractSkeletonLabelCollection::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340644)

<a id="sym-340650"></a>

## UE::UAF::Editor::FLabelCollectionEditorToolkit::InitEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionEditor.cpp, строка 15 · function

```
void UE::UAF::Editor::FLabelCollectionEditorToolkit::InitEditor(const TArray<UObject * > & InObjects)
```

AST · строки 15–33

```
17 Записывает в LabelCollection значение CastChecked<UAbstractSkeletonLabelCollection>(InObjects[0])
19 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("AbstractSkeletonLabelCollectionEditorToolkit") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->AddTab(LabelsTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) );
32 Вызывает FAssetEditorToolkit::InitAssetEditor(EToolkitMode::Standalone, {}, "AbstractSkeletonLabelCollectionEditorToolkit", Layout, true, true, InObjects)
```

<a id="sym-340651"></a>

## UE::UAF::Editor::FLabelCollectionEditorToolkit::RegisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionEditor.cpp, строка 35 · function

```
void UE::UAF::Editor::FLabelCollectionEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 35–51

```
37 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
39 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("AbstractSkeletonLabelsCollectionEditor", "Abstract Skeleton Labels Editor"))
41 Вызывает InTabManager->RegisterTabSpawner(LabelsTabId, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab) [ SNew(SLabelCollection, LabelCollection) ]; })) .SetDisplayName(LOCTEXT("LabelsTab_DisplayName", "Labels")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Tag")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-340652"></a>

## UE::UAF::Editor::FLabelCollectionEditorToolkit::RegisterTabSpawners::__anona387447e0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionEditor.cpp, строка 42 · function

```
UE::UAF::Editor::FLabelCollectionEditorToolkit::RegisterTabSpawners::__anona387447e0102(const FSpawnTabArgs&)
```

Лямбда AST · строки 42–47

```
41 Захват лямбды — [this]
43 Возвращает SNew(SDockTab) [ SNew(SLabelCollection, LabelCollection) ]
```

<a id="sym-340653"></a>

## UE::UAF::Editor::FLabelCollectionEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionEditor.cpp, строка 53 · function

```
void UE::UAF::Editor::FLabelCollectionEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 53–57

```
55 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
56 Вызывает InTabManager->UnregisterTabSpawner(LabelsTabId)
```

<a id="sym-340654"></a>

## UE::UAF::Editor::FLabelCollectionEditorToolkit::InitEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionEditor.h, строка 15 · prototype

```
void UE::UAF::Editor::FLabelCollectionEditorToolkit::InitEditor(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0341.md#sym-340650)

<a id="sym-340655"></a>

## UE::UAF::Editor::FLabelCollectionEditorToolkit::RegisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionEditor.h, строка 18 · prototype

```
void UE::UAF::Editor::FLabelCollectionEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0341.md#sym-340651)

Комментарий исходника

```
Begin FAssetEditorToolkit
```

<a id="sym-340656"></a>

## UE::UAF::Editor::FLabelCollectionEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionEditor.h, строка 19 · prototype

```
void UE::UAF::Editor::FLabelCollectionEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0341.md#sym-340653)

<a id="sym-340657"></a>

## UE::UAF::Editor::FLabelCollectionEditorToolkit::GetToolkitFName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionEditor.h, строка 21 · function

```
FName UE::UAF::Editor::FLabelCollectionEditorToolkit::GetToolkitFName() const
```

AST · строки 21–21

```
21 Возвращает "AbstractSkeletonLabelCollectionEditor"
```

<a id="sym-340658"></a>

## UE::UAF::Editor::FLabelCollectionEditorToolkit::GetBaseToolkitName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionEditor.h, строка 22 · function

```
FText UE::UAF::Editor::FLabelCollectionEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат INVTEXT с аргументами "Abstract Skeleton Label Collection Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает INVTEXT("Abstract Skeleton Label Collection Editor")
```

<a id="sym-340659"></a>

## UE::UAF::Editor::FLabelCollectionEditorToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionEditor.h, строка 23 · function

```
FString UE::UAF::Editor::FLabelCollectionEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 23–23

```
23 Возвращает "Abstract Skeleton Label Collection Editor "
```

<a id="sym-340660"></a>

## UE::UAF::Editor::FLabelCollectionEditorToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionEditor.h, строка 24 · function

```
FLinearColor UE::UAF::Editor::FLabelCollectionEditorToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 24–24

```
24 Возвращает {}
```

<a id="sym-340661"></a>

## UE::UAF::Editor::FLabelCollectionEditorToolkit::SpawnPropertiesTab

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionEditor.h, строка 28 · prototype

```
TSharedRef<SDockTab> UE::UAF::Editor::FLabelCollectionEditorToolkit::SpawnPropertiesTab(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-340662"></a>

## UAbstractSkeletonLabelCollectionFactory::UAbstractSkeletonLabelCollectionFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionFactory.cpp, строка 8 · function

```
UAbstractSkeletonLabelCollectionFactory::UAbstractSkeletonLabelCollectionFactory()
```

AST · строки 8–13

```
10 Записывает в bCreateNew значение true
11 Записывает в bEditAfterNew значение true
12 Записывает в SupportedClass значение UAbstractSkeletonLabelCollection::StaticClass()
```

<a id="sym-340663"></a>

## UAbstractSkeletonLabelCollectionFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionFactory.cpp, строка 15 · function

```
bool UAbstractSkeletonLabelCollectionFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–18

```
17 Возвращает true
```

<a id="sym-340664"></a>

## UAbstractSkeletonLabelCollectionFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionFactory.cpp, строка 20 · function

```
UObject * UAbstractSkeletonLabelCollectionFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 20–31

```
22 Объявляет — EObjectFlags FlagsToUse = Flags | RF_Public | RF_Standalone | RF_Transactional | RF_LoadCompleted;
23 Если (InParent == GetTransientPackage())
25   Обновляет FlagsToUse операцией &= с ~RF_Standalone
28 Объявляет — TObjectPtr<UAbstractSkeletonLabelCollection> NewLabelCollection = NewObject<UAbstractSkeletonLabelCollection>(InParent, Class, Name, FlagsToUse);
30 Возвращает NewLabelCollection
```

<a id="sym-340665"></a>

## UAbstractSkeletonLabelCollectionFactory::UAbstractSkeletonLabelCollectionFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionFactory.h, строка 15 · prototype

```
UAbstractSkeletonLabelCollectionFactory::UAbstractSkeletonLabelCollectionFactory()
```

[Разбор связанной реализации](symbols-0341.md#sym-340662)

<a id="sym-340666"></a>

## UAbstractSkeletonLabelCollectionFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionFactory.h, строка 17 · prototype

```
bool UAbstractSkeletonLabelCollectionFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0341.md#sym-340663)

<a id="sym-340667"></a>

## UAbstractSkeletonLabelCollectionFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionFactory.h, строка 18 · prototype

```
UObject * UAbstractSkeletonLabelCollectionFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0341.md#sym-340664)

<a id="sym-340668"></a>

## UAbstractSkeletonLabelCollectionFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelCollectionFactory.h, строка 19 · function

```
UObject * UAbstractSkeletonLabelCollectionFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-340669"></a>

## UE::UAF::Editor::FLabelDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelDragDrop.h, строка 15 · function

```
UE::UAF::Editor::FLabelDragDropOp::DRAG_DROP_OPERATOR_TYPE(FLabelDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 15–26

```
19 Объявляет — TSharedRef<FLabelDragDropOp> Operation = MakeShared<FLabelDragDropOp>();
20 Записывает в Operation->LabelCollection значение InLabelCollection
21 Записывает в Operation->Label значение InLabel
23 Вызывает Operation->Construct()
25 Возвращает Operation
```

<a id="sym-340670"></a>

## UE::UAF::Editor::FLabelDragDropOp::GetDefaultDecorator

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/LabelDragDrop.h, строка 28 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FLabelDragDropOp::GetDefaultDecorator() const
```

AST · строки 28–37

```
30 Возвращает SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(STextBlock) .Text(FText::FromName(Label)) ]
```

<a id="sym-340671"></a>

## UE::UAF::Editor::SLabelBinding::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 29 · function

```
void UE::UAF::Editor::SLabelBinding::Construct(const FArguments & InArgs,TWeakObjectPtr<UAbstractSkeletonLabelBinding> InLabelBinding,TSharedPtr<ILabelsTab> InLabelsTabInterface)
```

AST · строки 29–79

```
31 Записывает в LabelBinding значение InLabelBinding
32 Записывает в OnTreeRefreshed значение InArgs._OnTreeRefreshed
33 Записывает в LabelsTabInterface значение InLabelsTabInterface
35 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(1.0f, 1.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(1.0f, 1.0f)) [ SNew(SPositiveActionButton) .OnGetMenuContent(this, &SLabelBinding::CreateImportCollectionWidget) .Icon(FAppStyle::Get().GetBrush("Icons.Import")) .Text(LOCTEXT("AddButton_Text", "Import Collection")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(1.0f, 1.0f)) [ SAssignNew(SearchBox, SSearchBox) .SelectAllTextWhenFocused(true) .OnTextChanged_Lambda([](const FText& InText) { /* TODO: Implement */ }) .HintText(LOCTEXT("SearchBox_Hint", "Search Labels...")) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(FMargin(1.0f, 1.0f)) [ SAssignNew(TreeView, STreeView<FTreeItemPtr>) .SelectionMode(ESelectionMode::Single) .HighlightParentNodesForSelection(true) .TreeItemsSource(&RootItems) .OnGenerateRow(this, &SLabelBinding::TreeView_OnGenerateRow) .OnGetChildren(this, &SLabelBinding::TreeView_OnGetChildren) .OnContextMenuOpening(this, &SLabelBinding::TreeView_OnContextMenuOpening) ] ]
76 Вызывает RepopulateTreeData()
77 Вызывает ExpandAllTreeItems()
78 Вызывает BindCommands()
```

<a id="sym-340672"></a>

## UE::UAF::Editor::SLabelBinding::Construct::__anone94cfa390102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 58 · function

```
UE::UAF::Editor::SLabelBinding::Construct::__anone94cfa390102(const FText& InText)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — []
58 Пустое тело функции.
```

<a id="sym-340673"></a>

## UE::UAF::Editor::SLabelBinding::OnKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 81 · function

```
FReply UE::UAF::Editor::SLabelBinding::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 81–89

```
83 Если (CommandList->ProcessCommandBindings(InKeyEvent))
85   Возвращает FReply::Handled()
88 Возвращает FReply::Unhandled()
```

<a id="sym-340674"></a>

## UE::UAF::Editor::SLabelBinding::TreeView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 91 · function

```
TSharedRef<ITableRow> UE::UAF::Editor::SLabelBinding::TreeView_OnGenerateRow(FTreeItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат InItem->GenerateRow с аргументами OwnerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает InItem->GenerateRow(OwnerTable)
```

<a id="sym-340675"></a>

## UE::UAF::Editor::SLabelBinding::TreeView_OnGetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 96 · function

```
void UE::UAF::Editor::SLabelBinding::TreeView_OnGetChildren(FTreeItemPtr InItem,TArray<FTreeItemPtr> & OutChildren)
```

Передаёт управление InItem->GetChildren с аргументами OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает InItem->GetChildren(OutChildren)
```

<a id="sym-340676"></a>

## UE::UAF::Editor::SLabelBinding::TreeView_OnContextMenuOpening

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 101 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::SLabelBinding::TreeView_OnContextMenuOpening()
```

AST · строки 101–119

```
103 Объявляет — FMenuBuilder MenuBuilder(true, CommandList.ToSharedRef());
105 Объявляет — TArray<FTreeItemPtr> Selection = TreeView->GetSelectedItems();
106 Если (Selection.Num() > 0)
108   Объявляет — FTreeItemPtr Selected = Selection[0];
110   Объявляет — const bool bShowMenu = Selected->GenerateContextMenu(*this, MenuBuilder);
112   Если (bShowMenu)
114     Возвращает MenuBuilder.MakeWidget()
118 Возвращает SNullWidget::NullWidget
```

<a id="sym-340677"></a>

## UE::UAF::Editor::SLabelBinding::PostUndo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 121 · function

```
void UE::UAF::Editor::SLabelBinding::PostUndo(bool bSuccess)
```

Передаёт управление RepopulateTreeData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает RepopulateTreeData()
```

<a id="sym-340678"></a>

## UE::UAF::Editor::SLabelBinding::PostRedo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 126 · function

```
void UE::UAF::Editor::SLabelBinding::PostRedo(bool bSuccess)
```

Передаёт управление RepopulateTreeData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает RepopulateTreeData()
```

<a id="sym-340679"></a>

## UE::UAF::Editor::SLabelBinding::ScrollToLabel

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 131 · function

```
void UE::UAF::Editor::SLabelBinding::ScrollToLabel(const TObjectPtr<const UAbstractSkeletonLabelCollection> InLabelCollection,const FName InLabel)
```

AST · строки 131–152

```
133 Перебор — for (const FTreeItemPtr& RootItem : RootItems)
135   Объявляет — const TSharedPtr<FTreeItem_LabelCollection> LabelItem = StaticCastSharedPtr<FTreeItem_LabelCollection>(RootItem);
138   Если (LabelItem->LabelCollection == InLabelCollection)
140     Перебор — for (const TSharedPtr<FTreeItem_LabelBinding>& BindingItem : LabelItem->LabelBindings)
142       Если (BindingItem->Label == InLabel)
144         Вызывает TreeView->RequestScrollIntoView(BindingItem)
145         Вызывает TreeView->SetSelection(BindingItem)
146         Завершает вызов без значения
```

<a id="sym-340680"></a>

## UE::UAF::Editor::SLabelBinding::RepopulateTreeData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 154 · function

```
void UE::UAF::Editor::SLabelBinding::RepopulateTreeData()
```

AST · строки 154–195

```
156 Если (!bRepopulating)
158   Объявляет — TGuardValue<bool> RecursionGuard(bRepopulating, true);
161   Вызывает RootItems.Reset()
163   Если (LabelBinding.IsValid())
165     Перебор — for (const TObjectPtr<const UAbstractSkeletonLabelCollection>& LabelCollection : LabelBinding->GetLabelCollections())
167       Объявляет — TSharedPtr<FTreeItem_LabelCollection> LabelCollectionItem = MakeShared<FTreeItem_LabelCollection>();
168       Записывает в LabelCollectionItem->LabelCollection значение LabelCollection
169       Записывает в LabelCollectionItem->LabelsTabInterface значение LabelsTabInterface
171       Перебор — for (const FName Label : LabelCollection->GetLabels())
173         Объявляет — TSharedPtr<FTreeItem_LabelBinding> LabelBindingItem = MakeShared<FTreeItem_LabelBinding>();
174         Записывает в LabelBindingItem->Label значение Label
175         Записывает в LabelBindingItem->BoneName значение LabelBinding->GetLabelBinding(LabelCollection, Label)
176         Записывает в LabelBindingItem->LabelCollection значение LabelCollection
177         Записывает в LabelBindingItem->LabelsTabInterface значение LabelsTabInterface
179         Вызывает LabelCollectionItem->LabelBindings.Add(LabelBindingItem)
182       Вызывает RootItems.Add(LabelCollectionItem)
186   Вызывает TreeView->RequestTreeRefresh()
188   Перебор — for (FTreeItemPtr TreeItem : GetAllTreeItems())
190     Вызывает TreeView->SetItemExpansion(TreeItem, true)
193   Вызывает OnTreeRefreshed.ExecuteIfBound()
```

<a id="sym-340681"></a>

## UE::UAF::Editor::SLabelBinding::GetLabelBinding

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 197 · function

```
TWeakObjectPtr<UAbstractSkeletonLabelBinding> UE::UAF::Editor::SLabelBinding::GetLabelBinding() const
```

AST · строки 197–200

```
199 Возвращает LabelBinding
```

<a id="sym-340682"></a>

## UE::UAF::Editor::SLabelBinding::ExpandAllTreeItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 202 · function

```
void UE::UAF::Editor::SLabelBinding::ExpandAllTreeItems()
```

AST · строки 202–208

```
204 Перебор — for (FTreeItemPtr TreeItem : GetAllTreeItems())
206   Вызывает TreeView->SetItemExpansion(TreeItem, true)
```

<a id="sym-340683"></a>

## UE::UAF::Editor::SLabelBinding::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 210 · function

```
void UE::UAF::Editor::SLabelBinding::BindCommands()
```

AST · строки 210–218

```
212 Записывает в CommandList значение MakeShareable(new FUICommandList)
214 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SLabelBinding::OnRemoveSelected) )
```

<a id="sym-340684"></a>

## UE::UAF::Editor::SLabelBinding::GetAllTreeItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 220 · function

```
TArray<TSharedPtr<SLabelBinding::ITreeItem>> UE::UAF::Editor::SLabelBinding::GetAllTreeItems()
```

AST · строки 220–231

```
222 Объявляет — TArray<FTreeItemPtr> AllItems;
223 Вызывает AllItems.Append(RootItems)
225 Цикл — for (int32 Index = 0; Index < AllItems.Num(); ++Index)
227   Вызывает AllItems[Index]->GetChildren(AllItems)
230 Возвращает AllItems
```

<a id="sym-340685"></a>

## UE::UAF::Editor::SLabelBinding::OnImportLabelCollection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 233 · function

```
void UE::UAF::Editor::SLabelBinding::OnImportLabelCollection()
```

AST · строки 233–236

```
234 Пустое тело функции.
```

<a id="sym-340686"></a>

## UE::UAF::Editor::SLabelBinding::CreateImportCollectionWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 238 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SLabelBinding::CreateImportCollectionWidget()
```

AST · строки 238–289

```
240 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
242 Объявляет — const bool bAllowClear = false;
243 Объявляет — const bool bAllowCopyPaste = false;
245 Объявляет — TArray<const UClass*> AllowedClasses;
246 Вызывает AllowedClasses.Add(UAbstractSkeletonLabelCollection::StaticClass())
248 Объявляет — TSharedRef<SWidget> AssetPickerWidget = PropertyCustomizationHelpers::MakeAssetPickerWithMenu( FAssetData(), bAllowClear, bAllowCopyPaste, AllowedClasses, PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(AllowedClasses), FOnShouldFilterAsset::CreateLambda([this](const FAssetData& InAssetData) { for (FTreeItemPtr TreeItem : RootItems) { const TSharedPtr<FTreeItem_LabelCollection> LabelCollectionItem = StaticCastSharedPtr<FTreeItem_LabelCollection>(TreeItem); // All root items are label collection items if (FAssetData(LabelCollectionItem->LabelCollection.Get()) == InAssetData) { return true; } } return false; }), FOnAssetSelected::CreateLambda([this](const FAssetData& InAssetData) { const FScopedTransaction Transaction(LOCTEXT("AddLabelCollection", "Add Label Collection")); LabelBinding->Modify(); TObjectPtr<UAbstractSkeletonLabelCollection> SetCollection = CastChecked<UAbstractSkeletonLabelCollection>(InAssetData.GetAsset()); const bool bSuccess = LabelBinding->AddLabelCollection(SetCollection); check(bSuccess); LabelsTabInterface->RepopulateLabelData(); }), FSimpleDelegate::CreateLambda([]() { FSlateApplication::Get().DismissAllMenus(); }));
286 Вызывает MenuBuilder.AddWidget(AssetPickerWidget, FText::GetEmpty(), /*bNoIndent=*/ true)
288 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-340687"></a>

## UE::UAF::Editor::SLabelBinding::CreateImportCollectionWidget::__anone94cfa390202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 255 · function

```
UE::UAF::Editor::SLabelBinding::CreateImportCollectionWidget::__anone94cfa390202(const FAssetData& InAssetData)
```

Лямбда AST · строки 255–268

```
254 Захват лямбды — [this]
256 Перебор — for (FTreeItemPtr TreeItem : RootItems)
258   Объявляет — const TSharedPtr<FTreeItem_LabelCollection> LabelCollectionItem = StaticCastSharedPtr<FTreeItem_LabelCollection>(TreeItem);
261   Если (FAssetData(LabelCollectionItem->LabelCollection.Get()) == InAssetData)
263     Возвращает true
267 Возвращает false
```

<a id="sym-340688"></a>

## UE::UAF::Editor::SLabelBinding::CreateImportCollectionWidget::__anone94cfa390302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 270 · function

```
UE::UAF::Editor::SLabelBinding::CreateImportCollectionWidget::__anone94cfa390302(const FAssetData& InAssetData)
```

Лямбда AST · строки 270–280

```
269 Захват лямбды — [this]
271 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddLabelCollection", "Add Label Collection"));
272 Вызывает LabelBinding->Modify()
274 Объявляет — TObjectPtr<UAbstractSkeletonLabelCollection> SetCollection = CastChecked<UAbstractSkeletonLabelCollection>(InAssetData.GetAsset());
276 Объявляет — const bool bSuccess = LabelBinding->AddLabelCollection(SetCollection);
277 Вызывает check(bSuccess)
279 Вызывает LabelsTabInterface->RepopulateLabelData()
```

<a id="sym-340689"></a>

## UE::UAF::Editor::SLabelBinding::CreateImportCollectionWidget::__anone94cfa390402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 282 · function

```
UE::UAF::Editor::SLabelBinding::CreateImportCollectionWidget::__anone94cfa390402()
```

Лямбда AST · строки 282–284

```
281 Захват лямбды — []
283 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-340690"></a>

## UE::UAF::Editor::SLabelBinding::OnRemoveSelected

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 291 · function

```
void UE::UAF::Editor::SLabelBinding::OnRemoveSelected()
```

AST · строки 291–300

```
293 Объявляет — TArray<FTreeItemPtr> Selection = TreeView->GetSelectedItems();
295 Если (ensure(Selection.Num() == 1))
297   Объявляет — FTreeItemPtr Selected = Selection[0];
298   Вызывает Selected->OnRemove()
```

<a id="sym-340691"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 304 · function

```
void UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GetChildren(TArray<FTreeItemPtr> & OutChildren)
```

Передаёт управление OutChildren.Append с аргументами LabelBindings. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 304–307

```
306 Вызывает OutChildren.Append(LabelBindings)
```

<a id="sym-340692"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 309 · function

```
TSharedRef<ITableRow> UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable)
```

Границы Ctags · строки 309–355

```
311 Объявляет — const int32 NumBound = Algo::CountIf(LabelBindings, [](const TSharedPtr<FTreeItem_LabelBinding> InBinding) -> bool { return InBinding->BoneName != NAME_None; });
315 Объявляет — const int32 NumUnbound = LabelBindings.Num() - NumBound;
317 Возвращает SNew(STableRow<FTreeItemPtr>, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.5) .VAlign(VAlign_Center) .Padding(FMargin(4.0f)) [ SNew(SBox) .HeightOverride(8.0f) [ SNew(SProgressBar) .FillColorAndOpacity(NumUnbound == 0 ? FAppStyle::Get().GetSlateColor("Colors.AccentGreen") : FAppStyle::Get().GetSlateColor("Colors.AccentBlue")) .FillImage(FAppStyle::Get().GetBrush("WhiteBrush")) .Percent(static_cast<float>(NumBound) / LabelBindings.Num()) ] ] + SHorizontalBox::Slot() .FillWidth(0.5) .Padding(FMargin(4.0f)) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UAbstractSkeletonLabelCollection::StaticClass()) .ObjectPath_Lambda([&]() { return LabelCollection->GetPathName(); }) .OnObjectChanged_Lambda([](const FAssetData& AssetData) { // TODO: Implement }) .AllowClear(true) .DisplayUseSelected(true) .DisplayBrowse(true) .DisplayThumbnail(true) .ThumbnailPool(MakeShared<FAssetThumbnailPool>(1)) ] ]
```

<a id="sym-340693"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateRow::__anone94cfa390502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 312 · function

```
bool UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateRow::__anone94cfa390502(const TSharedPtr<FTreeItem_LabelBinding> InBinding)
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — []
313 Возвращает InBinding->BoneName != NAME_None
```

<a id="sym-340694"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateRow::__anone94cfa390602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 341 · function

```
UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateRow::__anone94cfa390602()
```

Лямбда AST · строки 341–343

```
340 Захват лямбды — [&]
342 Возвращает LabelCollection->GetPathName()
```

<a id="sym-340695"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateRow::__anone94cfa390702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 345 · function

```
UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateRow::__anone94cfa390702(const FAssetData& AssetData)
```

Лямбда AST · строки 345–347

```
344 Захват лямбды — []
345 Пустое тело функции.
```

<a id="sym-340696"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateContextMenu

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 357 · function

```
bool UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateContextMenu(SLabelBinding & LabelBindingWidget,FMenuBuilder & MenuBuilder)
```

Границы Ctags · строки 357–397

```
359 Объявляет — const bool bHasBoundChildren = LabelBindings.ContainsByPredicate([](const TSharedPtr<FTreeItem_LabelBinding> InBinding) { return InBinding->BoneName != NAME_None; });
364 Если (bHasBoundChildren)
366   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UnbindAll_Label", "Unbind All"), LOCTEXT("UnbindAll_Tooltip", "Unbind all bones and labels"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Unlink"), FUIAction( FExecuteAction::CreateLambda([this]() { const FScopedTransaction Transaction(LOCTEXT("UnbindAll", "Unbind All")); LabelsTabInterface->GetLabelBindingWidget()->GetLabelBinding()->Modify(); for (const TSharedPtr<FTreeItem_LabelBinding>& Binding : LabelBindings) { if (Binding->BoneName != NAME_None) { const bool bSuccess = LabelsTabInterface->GetLabelBindingWidget()->GetLabelBinding()->UnbindBoneFromLabel(Binding->LabelCollection.Get(), Binding->BoneName, Binding->Label); check(bSuccess); } } LabelsTabInterface->GetLabelBindingWidget()->RepopulateTreeData(); LabelsTabInterface->GetLabelSkeletonTreeWidget()->RepopulateTreeData(); } ) ))
392 Вызывает MenuBuilder.AddSeparator()
394 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete, NAME_None, LOCTEXT("Remove", "Remove"))
396 Возвращает true
```

<a id="sym-340697"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateContextMenu::__anone94cfa390802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 360 · function

```
UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateContextMenu::__anone94cfa390802(const TSharedPtr<FTreeItem_LabelBinding> InBinding)
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — []
361 Возвращает InBinding->BoneName != NAME_None
```

<a id="sym-340698"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateContextMenu::__anone94cfa390902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 372 · function

```
UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateContextMenu::__anone94cfa390902()
```

Лямбда AST · строки 372–387

```
371 Захват лямбды — [this]
373 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UnbindAll", "Unbind All"));
374 Вызывает LabelsTabInterface->GetLabelBindingWidget()->GetLabelBinding()->Modify()
376 Перебор — for (const TSharedPtr<FTreeItem_LabelBinding>& Binding : LabelBindings)
378   Если (Binding->BoneName != NAME_None)
380     Объявляет — const bool bSuccess = LabelsTabInterface->GetLabelBindingWidget()->GetLabelBinding()->UnbindBoneFromLabel(Binding->LabelCollection.Get(), Binding->BoneName, Binding->Label);
381     Вызывает check(bSuccess)
385 Вызывает LabelsTabInterface->GetLabelBindingWidget()->RepopulateTreeData()
386 Вызывает LabelsTabInterface->GetLabelSkeletonTreeWidget()->RepopulateTreeData()
```

<a id="sym-340699"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::OnRemove

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 399 · function

```
void UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::OnRemove()
```

Границы Ctags · строки 399–411

```
401 Объявляет — TSharedPtr<ILabelBindingWidget> LabelBindingInterface = LabelsTabInterface->GetLabelBindingWidget();
403 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveLabelCollection", "Remove Label Collection"));
404 Вызывает LabelBindingInterface->GetLabelBinding()->Modify()
406 Объявляет — const bool bSuccess = LabelBindingInterface->GetLabelBinding()->RemoveLabelCollection(LabelCollection.Get());
407 Вызывает check(bSuccess)
409 Вызывает LabelBindingInterface->RepopulateTreeData()
410 Вызывает LabelsTabInterface->GetLabelSkeletonTreeWidget()->RepopulateTreeData()
```

<a id="sym-340700"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 415 · function

```
void UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GetChildren(TArray<FTreeItemPtr> & OutChildren)
```

Границы Ctags · строки 415–418

```
416 Пустое тело функции.
```

<a id="sym-340701"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 420 · function

```
TSharedRef<ITableRow> UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable)
```

Границы Ctags · строки 420–544

```
422 Объявляет — TSharedPtr<SWidget> BoneWidget;
424 Если (BoneName == NAME_None)
426   Записывает в BoneWidget значение SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(FText::FromName(NAME_None))
430 Иначе
432   Записывает в BoneWidget значение SNew(SHyperlink) .Text(FText::FromName(BoneName)) .OnNavigate_Lambda([this]() { TSharedPtr<ILabelSkeletonTreeWidget> LabelSkeletonTreeWidget = LabelsTabInterface->GetLabelSkeletonTreeWidget(); LabelSkeletonTreeWidget->ScrollToBone(BoneName); })
441 Возвращает SNew(STableRow<FTreeItemPtr>, OwnerTable) .OnDragDetected_Lambda([this](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { if (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton)) { const TSharedRef<FLabelDragDropOp> DragDropOp = FLabelDragDropOp::New(LabelCollection, Label); return FReply::Handled().BeginDragDrop(DragDropOp); } return FReply::Unhandled(); }) .OnDragEnter_Lambda([this](const FDragDropEvent& DragDropEvent) { const TSharedPtr<FBoneDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FBoneDragDropOp>(); if (DragDropOp.IsValid()) { DragDropOp->SetHoveredLabel(Label); } }) .OnDragLeave_Lambda([this](const FDragDropEvent& DragDropEvent) { const TSharedPtr<FBoneDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FBoneDragDropOp>(); if (DragDropOp.IsValid()) { DragDropOp->SetHoveredLabel(NAME_None); } }) .OnCanAcceptDrop_Lambda([](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, FTreeItemPtr TargetTreeItem) -> TOptional<EItemDropZone> { TOptional<EItemDropZone> ReturnedDropZone; const TSharedPtr<FBoneDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FBoneDragDropOp>(); if (DragDropOp.IsValid()) { ReturnedDropZone = EItemDropZone::OntoItem; } return ReturnedDropZone; }) .OnAcceptDrop_Lambda([this](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, FTreeItemPtr TargetTreeItem) -> FReply { const TSharedPtr<FBoneDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FBoneDragDropOp>(); if (DragDropOp.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("BindBoneToLabel", "Bind Bone to Label")); DragDropOp->LabelBinding->Modify(); const bool bSuccess = DragDropOp->LabelBinding->BindBoneToLabel(LabelCollection.Get(), DragDropOp->BoneName, Label); check(bSuccess); LabelsTabInterface->GetLabelSkeletonTreeWidget()->RepopulateTreeData(); LabelsTabInterface->GetLabelBindingWidget()->RepopulateTreeData(); return FReply::Handled(); } return FReply::Unhandled(); }) .ShowWires(true) .Style(FAppStyle::Get(), "TableView.AlternatingRow") [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.5) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f)) [ SNew(SImage) .ColorAndOpacity(BoneName == NAME_None ? FSlateColor::UseForeground() : FAppStyle::Get().GetSlateColor("Colors.AccentBlue")) .Image(FAppStyle::Get().GetBrush("Icons.Tag")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f)) [ SNew(STextBlock) .Text(FText::FromName(Label)) ] ] + SHorizontalBox::Slot() .FillWidth(0.5) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f)) [ SNew(SImage) .ColorAndOpacity(BoneName == NAME_None ? FSlateColor::UseSubduedForeground() : FAppStyle::Get().GetSlateColor("Colors.AccentBlue")) .Image(FAppStyle::Get().GetBrush("SkeletonTree.Bone")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f)) [ BoneWidget.ToSharedRef() ] ] ]
```

<a id="sym-340702"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateRow::__anone94cfa390a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 435 · function

```
UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateRow::__anone94cfa390a02()
```

Лямбда AST · строки 435–438

```
434 Захват лямбды — [this]
436 Объявляет — TSharedPtr<ILabelSkeletonTreeWidget> LabelSkeletonTreeWidget = LabelsTabInterface->GetLabelSkeletonTreeWidget();
437 Вызывает LabelSkeletonTreeWidget->ScrollToBone(BoneName)
```

<a id="sym-340703"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateRow::__anone94cfa390b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 443 · function

```
UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateRow::__anone94cfa390b02(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 443–451

```
442 Захват лямбды — [this]
444 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
446   Объявляет — const TSharedRef<FLabelDragDropOp> DragDropOp = FLabelDragDropOp::New(LabelCollection, Label);
447   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
450 Возвращает FReply::Unhandled()
```

<a id="sym-340704"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateRow::__anone94cfa390c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 453 · function

```
UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateRow::__anone94cfa390c02(const FDragDropEvent& DragDropEvent)
```

Лямбда AST · строки 453–459

```
452 Захват лямбды — [this]
454 Объявляет — const TSharedPtr<FBoneDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FBoneDragDropOp>();
455 Если (DragDropOp.IsValid())
457   Вызывает DragDropOp->SetHoveredLabel(Label)
```

<a id="sym-340705"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateRow::__anone94cfa390d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 461 · function

```
UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateRow::__anone94cfa390d02(const FDragDropEvent& DragDropEvent)
```

Лямбда AST · строки 461–467

```
460 Захват лямбды — [this]
462 Объявляет — const TSharedPtr<FBoneDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FBoneDragDropOp>();
463 Если (DragDropOp.IsValid())
465   Вызывает DragDropOp->SetHoveredLabel(NAME_None)
```

<a id="sym-340706"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateRow::__anone94cfa390e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 469 · function

```
TOptional<EItemDropZone> UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateRow::__anone94cfa390e02(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, FTreeItemPtr TargetTreeItem)
```

Лямбда AST · строки 469–479

```
468 Захват лямбды — []
470 Объявляет — TOptional<EItemDropZone> ReturnedDropZone;
472 Объявляет — const TSharedPtr<FBoneDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FBoneDragDropOp>();
473 Если (DragDropOp.IsValid())
475   Записывает в ReturnedDropZone значение EItemDropZone::OntoItem
478 Возвращает ReturnedDropZone
```

<a id="sym-340707"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateRow::__anone94cfa390f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 481 · function

```
FReply UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateRow::__anone94cfa390f02(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, FTreeItemPtr TargetTreeItem)
```

Лямбда AST · строки 481–499

```
480 Захват лямбды — [this]
482 Объявляет — const TSharedPtr<FBoneDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FBoneDragDropOp>();
484 Если (DragDropOp.IsValid())
486   Объявляет — const FScopedTransaction Transaction(LOCTEXT("BindBoneToLabel", "Bind Bone to Label"));
487   Вызывает DragDropOp->LabelBinding->Modify()
489   Объявляет — const bool bSuccess = DragDropOp->LabelBinding->BindBoneToLabel(LabelCollection.Get(), DragDropOp->BoneName, Label);
490   Вызывает check(bSuccess)
492   Вызывает LabelsTabInterface->GetLabelSkeletonTreeWidget()->RepopulateTreeData()
493   Вызывает LabelsTabInterface->GetLabelBindingWidget()->RepopulateTreeData()
495   Возвращает FReply::Handled()
498 Возвращает FReply::Unhandled()
```

<a id="sym-340708"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateContextMenu

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 546 · function

```
bool UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateContextMenu(SLabelBinding & InLabelBindingWidget,FMenuBuilder & MenuBuilder)
```

Границы Ctags · строки 546–570

```
548 Если (BoneName != NAME_None)
550   Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("UnbindBone_Label", "Unbind {0}"), FText::FromName(BoneName)), LOCTEXT("UnbindBone_Tooltip", "Unbind the selected bone and label"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Unlink"), FUIAction( FExecuteAction::CreateLambda([this]() { const bool bSuccess = LabelsTabInterface->GetLabelBindingWidget()->GetLabelBinding()->UnbindBoneFromLabel(LabelCollection.Get(), BoneName, Label); check(bSuccess); LabelsTabInterface->GetLabelBindingWidget()->RepopulateTreeData(); LabelsTabInterface->GetLabelSkeletonTreeWidget()->RepopulateTreeData(); } ) ))
566   Возвращает true
569 Возвращает false
```

<a id="sym-340709"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateContextMenu::__anone94cfa391002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 556 · function

```
UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateContextMenu::__anone94cfa391002()
```

Лямбда AST · строки 556–562

```
555 Захват лямбды — [this]
557 Объявляет — const bool bSuccess = LabelsTabInterface->GetLabelBindingWidget()->GetLabelBinding()->UnbindBoneFromLabel(LabelCollection.Get(), BoneName, Label);
558 Вызывает check(bSuccess)
560 Вызывает LabelsTabInterface->GetLabelBindingWidget()->RepopulateTreeData()
561 Вызывает LabelsTabInterface->GetLabelSkeletonTreeWidget()->RepopulateTreeData()
```

<a id="sym-340710"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::OnRemove

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.cpp, строка 572 · function

```
void UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::OnRemove()
```

Границы Ctags · строки 572–587

```
574 Если (Label != NAME_None)
576   Объявляет — TSharedPtr<ILabelBindingWidget> LabelBindingInterface = LabelsTabInterface->GetLabelBindingWidget();
578   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UnbindLabel", "Unbind Label"));
579   Вызывает LabelBindingInterface->GetLabelBinding()->Modify()
581   Объявляет — const bool bSuccess = LabelBindingInterface->GetLabelBinding()->UnbindBoneFromLabel(LabelCollection.Get(), BoneName, Label);
582   Вызывает check(bSuccess)
584   Вызывает LabelBindingInterface->RepopulateTreeData()
585   Вызывает LabelsTabInterface->GetLabelSkeletonTreeWidget()->RepopulateTreeData()
```

<a id="sym-340711"></a>

## UE::UAF::Editor::SLabelBinding::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 25 · function

```
UE::UAF::Editor::SLabelBinding::SLATE_BEGIN_ARGS(SLabelBinding)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-340712"></a>

## UE::UAF::Editor::SLabelBinding::ITreeItem::~ITreeItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 32 · prototype

```
UE::UAF::Editor::SLabelBinding::ITreeItem::~ITreeItem()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-340713"></a>

## UE::UAF::Editor::SLabelBinding::ITreeItem::GetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 33 · prototype

```
void UE::UAF::Editor::SLabelBinding::ITreeItem::GetChildren(TArray<TSharedPtr<ITreeItem>> & OutChildren)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340714"></a>

## UE::UAF::Editor::SLabelBinding::ITreeItem::GenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 34 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::SLabelBinding::ITreeItem::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340715"></a>

## UE::UAF::Editor::SLabelBinding::ITreeItem::GenerateContextMenu

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 35 · prototype

```
bool UE::UAF::Editor::SLabelBinding::ITreeItem::GenerateContextMenu(SLabelBinding & SetBindingWidget,FMenuBuilder & Menu)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340716"></a>

## UE::UAF::Editor::SLabelBinding::ITreeItem::OnRemove

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 36 · prototype

```
void UE::UAF::Editor::SLabelBinding::ITreeItem::OnRemove()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340717"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::~FTreeItem_LabelBinding

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 43 · prototype

```
UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::~FTreeItem_LabelBinding()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-340718"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 44 · prototype

```
void UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GetChildren(TArray<FTreeItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0341.md#sym-340700)

<a id="sym-340719"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 45 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0341.md#sym-340701)

<a id="sym-340720"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateContextMenu

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 46 · prototype

```
bool UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::GenerateContextMenu(SLabelBinding & SetBindingWidget,FMenuBuilder & Menu)
```

[Разбор связанной реализации](symbols-0341.md#sym-340708)

<a id="sym-340721"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::OnRemove

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 47 · prototype

```
void UE::UAF::Editor::SLabelBinding::FTreeItem_LabelBinding::OnRemove()
```

[Разбор связанной реализации](symbols-0341.md#sym-340710)

<a id="sym-340722"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::~FTreeItem_LabelCollection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 57 · prototype

```
UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::~FTreeItem_LabelCollection()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-340723"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 58 · prototype

```
void UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GetChildren(TArray<FTreeItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0341.md#sym-340691)

<a id="sym-340724"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 59 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0341.md#sym-340692)

<a id="sym-340725"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateContextMenu

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 60 · prototype

```
bool UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::GenerateContextMenu(SLabelBinding & SetBindingWidget,FMenuBuilder & Menu)
```

[Разбор связанной реализации](symbols-0341.md#sym-340696)

<a id="sym-340726"></a>

## UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::OnRemove

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 61 · prototype

```
void UE::UAF::Editor::SLabelBinding::FTreeItem_LabelCollection::OnRemove()
```

[Разбор связанной реализации](symbols-0341.md#sym-340699)

<a id="sym-340727"></a>

## UE::UAF::Editor::SLabelBinding::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 68 · prototype

```
void UE::UAF::Editor::SLabelBinding::Construct(const FArguments & InArgs,TWeakObjectPtr<UAbstractSkeletonLabelBinding> InSetBinding,TSharedPtr<ILabelsTab> InLabelsTabInterface)
```

[Разбор связанной реализации](symbols-0341.md#sym-340671)

<a id="sym-340728"></a>

## UE::UAF::Editor::SLabelBinding::PostUndo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 71 · prototype

```
void UE::UAF::Editor::SLabelBinding::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0341.md#sym-340677)

Комментарий исходника

```
FSelfRegisteringEditorUndoClient interface
```

<a id="sym-340729"></a>

## UE::UAF::Editor::SLabelBinding::PostRedo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 72 · prototype

```
void UE::UAF::Editor::SLabelBinding::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0341.md#sym-340678)

<a id="sym-340730"></a>

## UE::UAF::Editor::SLabelBinding::ScrollToLabel

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 75 · prototype

```
void UE::UAF::Editor::SLabelBinding::ScrollToLabel(const TObjectPtr<const UAbstractSkeletonLabelCollection> InLabelCollection,const FName InLabel)
```

[Разбор связанной реализации](symbols-0341.md#sym-340679)

Комментарий исходника

```
ILabelBindingWidget
```

<a id="sym-340731"></a>

## UE::UAF::Editor::SLabelBinding::RepopulateTreeData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 76 · prototype

```
void UE::UAF::Editor::SLabelBinding::RepopulateTreeData()
```

[Разбор связанной реализации](symbols-0341.md#sym-340680)

<a id="sym-340732"></a>

## UE::UAF::Editor::SLabelBinding::GetLabelBinding

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 77 · prototype

```
TWeakObjectPtr<UAbstractSkeletonLabelBinding> UE::UAF::Editor::SLabelBinding::GetLabelBinding() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340681)

<a id="sym-340733"></a>

## UE::UAF::Editor::SLabelBinding::OnKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 80 · prototype

```
FReply UE::UAF::Editor::SLabelBinding::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0341.md#sym-340673)

<a id="sym-340734"></a>

## UE::UAF::Editor::SLabelBinding::TreeView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 82 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::SLabelBinding::TreeView_OnGenerateRow(FTreeItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0341.md#sym-340674)

<a id="sym-340735"></a>

## UE::UAF::Editor::SLabelBinding::TreeView_OnGetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 84 · prototype

```
void UE::UAF::Editor::SLabelBinding::TreeView_OnGetChildren(FTreeItemPtr InItem,TArray<FTreeItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0341.md#sym-340675)

<a id="sym-340736"></a>

## UE::UAF::Editor::SLabelBinding::TreeView_OnContextMenuOpening

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 86 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::SLabelBinding::TreeView_OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0341.md#sym-340676)

<a id="sym-340737"></a>

## UE::UAF::Editor::SLabelBinding::ExpandAllTreeItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 88 · prototype

```
void UE::UAF::Editor::SLabelBinding::ExpandAllTreeItems()
```

[Разбор связанной реализации](symbols-0341.md#sym-340682)

<a id="sym-340738"></a>

## UE::UAF::Editor::SLabelBinding::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 90 · prototype

```
void UE::UAF::Editor::SLabelBinding::BindCommands()
```

[Разбор связанной реализации](symbols-0341.md#sym-340683)

<a id="sym-340739"></a>

## UE::UAF::Editor::SLabelBinding::GetAllTreeItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 92 · prototype

```
TArray<FTreeItemPtr> UE::UAF::Editor::SLabelBinding::GetAllTreeItems()
```

Реализация для этой записи пока не установлена.

<a id="sym-340740"></a>

## UE::UAF::Editor::SLabelBinding::OnImportLabelCollection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 94 · prototype

```
void UE::UAF::Editor::SLabelBinding::OnImportLabelCollection()
```

[Разбор связанной реализации](symbols-0341.md#sym-340685)

<a id="sym-340741"></a>

## UE::UAF::Editor::SLabelBinding::CreateImportCollectionWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 96 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::SLabelBinding::CreateImportCollectionWidget()
```

[Разбор связанной реализации](symbols-0341.md#sym-340686)

<a id="sym-340742"></a>

## UE::UAF::Editor::SLabelBinding::OnRemoveSelected

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelBinding.h, строка 98 · prototype

```
void UE::UAF::Editor::SLabelBinding::OnRemoveSelected()
```

[Разбор связанной реализации](symbols-0341.md#sym-340690)

<a id="sym-340743"></a>

## UE::UAF::Editor::FLabelCollectionDragDropOp::New

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 33 · function

```
TSharedRef<FLabelCollectionDragDropOp> UE::UAF::Editor::FLabelCollectionDragDropOp::New(const FName InLabel)
```

AST · строки 33–40

```
35 Объявляет — TSharedRef<FLabelCollectionDragDropOp> Operation = MakeShared<FLabelCollectionDragDropOp>();
36 Записывает в Operation->Label значение InLabel
37 Вызывает Operation->Construct()
39 Возвращает Operation
```

<a id="sym-340744"></a>

## UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 42 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator() const
```

AST · строки 42–133

```
44 Объявляет — TSharedRef<SHorizontalBox> VBox = SNew(SHorizontalBox);
47 Операция — VBox->AddSlot() [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { return Action == EAction::None ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this]() { return FText::FromName(Label); }) ] ]
66 Операция — VBox->AddSlot() [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { return Action == EAction::SwapLabels ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .Text_Lambda([this]() { return FText::Format(LOCTEXT("SwapLabels", "Swap <RichTextBlock.Bold>{0}</> with <RichTextBlock.Bold>{1}</>"), FText::FromName(Label), ActionLabel); }) ] ]
86 Операция — VBox->AddSlot() [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { return Action == EAction::MoveLabelAbove ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .Text_Lambda([this]() { return FText::Format(LOCTEXT("MoveAbove", "Move <RichTextBlock.Bold>{0}</> above <RichTextBlock.Bold>{1}</>"), FText::FromName(Label), ActionLabel); }) ] ]
106 Операция — VBox->AddSlot() [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { return Action == EAction::MoveLabelBelow ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .Padding(3.0f) .AutoWidth() [ SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .Text_Lambda([this]() { return FText::Format(LOCTEXT("MoveBelow", "Move <RichTextBlock.Bold>{0}</> below <RichTextBlock.Bold>{1}</>"), FText::FromName(Label), ActionLabel); }) ] ]
126 Возвращает SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(FMargin(8.0f, 4.0f)) [ VBox ]
```

<a id="sym-340745"></a>

## UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator::__anon26b3476a0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 51 · function

```
UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator::__anon26b3476a0102()
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [this]
52 Возвращает Action == EAction::None ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-340746"></a>

## UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator::__anon26b3476a0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 59 · function

```
UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator::__anon26b3476a0202()
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [this]
60 Возвращает FText::FromName(Label)
```

<a id="sym-340747"></a>

## UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator::__anon26b3476a0302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 70 · function

```
UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator::__anon26b3476a0302()
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [this]
71 Возвращает Action == EAction::SwapLabels ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-340748"></a>

## UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator::__anon26b3476a0402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 79 · function

```
UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator::__anon26b3476a0402()
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [this]
80 Возвращает FText::Format(LOCTEXT("SwapLabels", "Swap <RichTextBlock.Bold>{0}</> with <RichTextBlock.Bold>{1}</>"), FText::FromName(Label), ActionLabel)
```

<a id="sym-340749"></a>

## UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator::__anon26b3476a0502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 90 · function

```
UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator::__anon26b3476a0502()
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [this]
91 Возвращает Action == EAction::MoveLabelAbove ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-340750"></a>

## UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator::__anon26b3476a0602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 99 · function

```
UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator::__anon26b3476a0602()
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [this]
100 Возвращает FText::Format(LOCTEXT("MoveAbove", "Move <RichTextBlock.Bold>{0}</> above <RichTextBlock.Bold>{1}</>"), FText::FromName(Label), ActionLabel)
```

<a id="sym-340751"></a>

## UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator::__anon26b3476a0702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 110 · function

```
UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator::__anon26b3476a0702()
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [this]
111 Возвращает Action == EAction::MoveLabelBelow ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-340752"></a>

## UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator::__anon26b3476a0802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 120 · function

```
UE::UAF::Editor::FLabelCollectionDragDropOp::GetDefaultDecorator::__anon26b3476a0802()
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [this]
121 Возвращает FText::Format(LOCTEXT("MoveBelow", "Move <RichTextBlock.Bold>{0}</> below <RichTextBlock.Bold>{1}</>"), FText::FromName(Label), ActionLabel)
```

<a id="sym-340753"></a>

## UE::UAF::Editor::FLabelCollectionDragDropOp::SetAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 135 · function

```
void UE::UAF::Editor::FLabelCollectionDragDropOp::SetAction(const EAction InAction,const FText InLabel)
```

AST · строки 135–139

```
137 Записывает в ActionLabel значение InLabel
138 Записывает в Action значение InAction
```

<a id="sym-340754"></a>

## UE::UAF::Editor::FLabelCollectionDragDropOp::ClearAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 141 · function

```
void UE::UAF::Editor::FLabelCollectionDragDropOp::ClearAction()
```

AST · строки 141–145

```
143 Записывает в ActionLabel значение FText()
144 Записывает в Action значение EAction::None
```

<a id="sym-340755"></a>

## UE::UAF::Editor::SLabelCollection::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 154 · function

```
void UE::UAF::Editor::SLabelCollection::Construct(const FArguments & InArgs,TWeakObjectPtr<UAbstractSkeletonLabelCollection> InLabelCollection)
```

AST · строки 154–216

```
156 Записывает в LabelCollection значение InLabelCollection
158 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(1.0f, 1.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(1.0f, 1.0f)) [ SNew(SPositiveActionButton) .OnClicked_Lambda([this]() { OnAddLabel(); return FReply::Handled(); }) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddButton_Text", "Add Label")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(1.0f, 1.0f)) [ SAssignNew(SearchBox, SSearchBox) .SelectAllTextWhenFocused(true) .OnTextChanged_Lambda([this](const FText& InText) { SearchText = InText; ApplySearchFilter(); }) .HintText(LOCTEXT("SearchBox_Hint", "Search Labels...")) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(FMargin(1.0f, 1.0f)) [ SAssignNew(ListView, SListView<FListItemPtr>) .SelectionMode(ESelectionMode::Single) .ListItemsSource(&FilteredItems) .OnGenerateRow(this, &SLabelCollection::ListView_OnGenerateRow) .OnContextMenuOpening(this, &SLabelCollection::ListView_OnContextMenuOpening) .OnItemScrolledIntoView(this, &SLabelCollection::ListView_OnItemScrolledIntoView) .OnMouseButtonDoubleClick(this, &SLabelCollection::ListView_OnMouseButtonDoubleClick) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(FName("Labels")) .FillWidth(0.5f) .DefaultLabel(LOCTEXT("ListView_Header", "Labels")) ) ] ]
214 Вызывает RepopulateListData()
215 Вызывает BindCommands()
```

<a id="sym-340756"></a>

## UE::UAF::Editor::SLabelCollection::Construct::__anon26b3476a0902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 172 · function

```
UE::UAF::Editor::SLabelCollection::Construct::__anon26b3476a0902()
```

Лямбда AST · строки 172–175

```
171 Захват лямбды — [this]
173 Вызывает OnAddLabel()
174 Возвращает FReply::Handled()
```

<a id="sym-340757"></a>

## UE::UAF::Editor::SLabelCollection::Construct::__anon26b3476a0a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 186 · function

```
UE::UAF::Editor::SLabelCollection::Construct::__anon26b3476a0a02(const FText& InText)
```

Лямбда AST · строки 186–189

```
185 Захват лямбды — [this]
187 Записывает в SearchText значение InText
188 Вызывает ApplySearchFilter()
```

<a id="sym-340758"></a>

## UE::UAF::Editor::SLabelCollection::PostUndo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 218 · function

```
void UE::UAF::Editor::SLabelCollection::PostUndo(bool bSuccess)
```

Передаёт управление RepopulateListData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает RepopulateListData()
```

<a id="sym-340759"></a>

## UE::UAF::Editor::SLabelCollection::PostRedo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 223 · function

```
void UE::UAF::Editor::SLabelCollection::PostRedo(bool bSuccess)
```

Передаёт управление RepopulateListData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает RepopulateListData()
```

<a id="sym-340760"></a>

## UE::UAF::Editor::SLabelCollection::OnKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 228 · function

```
FReply UE::UAF::Editor::SLabelCollection::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 228–236

```
230 Если (CommandList->ProcessCommandBindings(InKeyEvent))
232   Возвращает FReply::Handled()
235 Возвращает FReply::Unhandled()
```

<a id="sym-340761"></a>

## UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 238 · function

```
TSharedRef<ITableRow> UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow(FListItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 238–393

```
240 Объявляет — TSharedPtr<SInlineEditableTextBlock> InlineWidget;
242 Объявляет — TSharedRef<STableRow<FListItemPtr>> RowWidget = SNew(STableRow<FListItemPtr>, OwnerTable) .Style(&FAppStyle().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow")) .OnDragLeave_Lambda([this](const FDragDropEvent& DragDropEvent) { const TSharedPtr<FLabelCollectionDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FLabelCollectionDragDropOp>(); if (DragDropOp.IsValid()) { DragDropOp->ClearAction(); } }) .OnDragDetected_Lambda([InItem](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { if (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton)) { const TSharedRef<FLabelCollectionDragDropOp> DragDropOp = FLabelCollectionDragDropOp::New(InItem->Label); return FReply::Handled().BeginDragDrop(DragDropOp); } return FReply::Unhandled(); }) .OnCanAcceptDrop_Lambda([](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, FListItemPtr TargetTreeItem) -> TOptional<EItemDropZone> { using namespace UE::UAF; TOptional<EItemDropZone> ReturnedDropZone; const TSharedPtr<FLabelCollectionDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FLabelCollectionDragDropOp>(); if (DragDropOp.IsValid() && DragDropOp->Label != TargetTreeItem->Label) { if (DropZone == EItemDropZone::OntoItem) { DragDropOp->SetAction(FLabelCollectionDragDropOp::EAction::SwapLabels, FText::FromName(TargetTreeItem->Label)); } else if (DropZone == EItemDropZone::AboveItem) { DragDropOp->SetAction(FLabelCollectionDragDropOp::EAction::MoveLabelAbove, FText::FromName(TargetTreeItem->Label)); } else if (DropZone == EItemDropZone::BelowItem) { DragDropOp->SetAction(FLabelCollectionDragDropOp::EAction::MoveLabelBelow, FText::FromName(TargetTreeItem->Label)); } ReturnedDropZone = DropZone; } return ReturnedDropZone; }) .OnAcceptDrop_Lambda([this](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, FListItemPtr TargetTreeItem) -> FReply { const TSharedPtr<FLabelCollectionDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FLabelCollectionDragDropOp>(); if (DragDropOp.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("MoveLabel", "Move Label")); LabelCollection->Modify(); if (DropZone == EItemDropZone::OntoItem) { TArray<FName>& Labels = LabelCollection->GetMutableLabels(); const int32 A = Labels.Find(TargetTreeItem->Label); const int32 B = Labels.Find(DragDropOp->Label); // Swap labels if (ensure(A != INDEX_NONE && B != INDEX_NONE)) { Labels[A] = DragDropOp->Label; Labels[B] = TargetTreeItem->Label; } } else if (DropZone == EItemDropZone::BelowItem) { LabelCollection->RemoveLabel(DragDropOp->Label); TArray<FName>& Labels = LabelCollection->GetMutableLabels(); const int32 A = Labels.Find(TargetTreeItem->Label); Labels.Insert(DragDropOp->Label, A + 1); } else { LabelCollection->RemoveLabel(DragDropOp->Label); TArray<FName>& Labels = LabelCollection->GetMutableLabels(); const int32 A = Labels.Find(TargetTreeItem->Label); Labels.Insert(DragDropOp->Label, A); } RepopulateListData(); return FReply::Handled(); } return FReply::Unhandled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Tag")) ] + SHorizontalBox::Slot() .FillWidth(1.0) .AutoWidth() .Padding(3.0f) [ SAssignNew(InlineWidget, SInlineEditableTextBlock) .HighlightText_Lambda([this]() { return SearchText; }) .Text(FText::FromName(InItem->Label)) .OnVerifyTextChanged_Lambda([InItem](const FText& InText, FText& OutErrorMessage) { const FName OldName = InItem->Label; const FName NewName = FName(InText.ToString()); if (InItem->Label == NewName) { return true; } check(InItem->CanRenameTo.IsBound()); if (InItem->CanRenameTo.Execute(OldName, NewName)) { return true; } else { OutErrorMessage = LOCTEXT("SetNameTaken", "Name already taken"); return false; } }) .OnTextCommitted_Lambda([InItem](const FText& InText, ETextCommit::Type CommitInfo) { const FName OldName = InItem->Label; const FName NewName = FName(InText.ToString()); InItem->OnRenamed.ExecuteIfBound(OldName, NewName); }) ] ];
390 Вызывает InItem->OnRequestRename.BindSP(InlineWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode)
392 Возвращает RowWidget
```

<a id="sym-340762"></a>

## UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow::__anon26b3476a0b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 245 · function

```
UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow::__anon26b3476a0b02(const FDragDropEvent& DragDropEvent)
```

Лямбда AST · строки 245–251

```
244 Захват лямбды — [this]
246 Объявляет — const TSharedPtr<FLabelCollectionDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FLabelCollectionDragDropOp>();
247 Если (DragDropOp.IsValid())
249   Вызывает DragDropOp->ClearAction()
```

<a id="sym-340763"></a>

## UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow::__anon26b3476a0c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 253 · function

```
UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow::__anon26b3476a0c02(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 253–261

```
252 Захват лямбды — [InItem]
254 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
256   Объявляет — const TSharedRef<FLabelCollectionDragDropOp> DragDropOp = FLabelCollectionDragDropOp::New(InItem->Label);
257   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
260 Возвращает FReply::Unhandled()
```

<a id="sym-340764"></a>

## UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow::__anon26b3476a0d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 263 · function

```
TOptional<EItemDropZone> UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow::__anon26b3476a0d02(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, FListItemPtr TargetTreeItem)
```

Лямбда AST · строки 263–288

```
262 Захват лямбды — []
264 Объявляет — using namespace UE::UAF;
266 Объявляет — TOptional<EItemDropZone> ReturnedDropZone;
268 Объявляет — const TSharedPtr<FLabelCollectionDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FLabelCollectionDragDropOp>();
269 Если (DragDropOp.IsValid() && DragDropOp->Label != TargetTreeItem->Label)
271   Если (DropZone == EItemDropZone::OntoItem)
273     Вызывает DragDropOp->SetAction(FLabelCollectionDragDropOp::EAction::SwapLabels, FText::FromName(TargetTreeItem->Label))
275   Иначе
275     Если (DropZone == EItemDropZone::AboveItem)
277       Вызывает DragDropOp->SetAction(FLabelCollectionDragDropOp::EAction::MoveLabelAbove, FText::FromName(TargetTreeItem->Label))
279     Иначе
279       Если (DropZone == EItemDropZone::BelowItem)
281         Вызывает DragDropOp->SetAction(FLabelCollectionDragDropOp::EAction::MoveLabelBelow, FText::FromName(TargetTreeItem->Label))
284   Записывает в ReturnedDropZone значение DropZone
287 Возвращает ReturnedDropZone
```

<a id="sym-340765"></a>

## UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow::__anon26b3476a0e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 290 · function

```
FReply UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow::__anon26b3476a0e02(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, FListItemPtr TargetTreeItem)
```

Лямбда AST · строки 290–339

```
289 Захват лямбды — [this]
291 Объявляет — const TSharedPtr<FLabelCollectionDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FLabelCollectionDragDropOp>();
292 Если (DragDropOp.IsValid())
294   Объявляет — const FScopedTransaction Transaction(LOCTEXT("MoveLabel", "Move Label"));
295   Вызывает LabelCollection->Modify()
298   Если (DropZone == EItemDropZone::OntoItem)
300     Объявляет — TArray<FName>& Labels = LabelCollection->GetMutableLabels();
302     Объявляет — const int32 A = Labels.Find(TargetTreeItem->Label);
303     Объявляет — const int32 B = Labels.Find(DragDropOp->Label);
306     Если (ensure(A != INDEX_NONE && B != INDEX_NONE))
308       Записывает в Labels[A] значение DragDropOp->Label
309       Записывает в Labels[B] значение TargetTreeItem->Label
312   Иначе
312     Если (DropZone == EItemDropZone::BelowItem)
314       Вызывает LabelCollection->RemoveLabel(DragDropOp->Label)
316       Объявляет — TArray<FName>& Labels = LabelCollection->GetMutableLabels();
318       Объявляет — const int32 A = Labels.Find(TargetTreeItem->Label);
320       Вызывает Labels.Insert(DragDropOp->Label, A + 1)
322     Иначе
324       Вызывает LabelCollection->RemoveLabel(DragDropOp->Label)
326       Объявляет — TArray<FName>& Labels = LabelCollection->GetMutableLabels();
328       Объявляет — const int32 A = Labels.Find(TargetTreeItem->Label);
330       Вызывает Labels.Insert(DragDropOp->Label, A)
333   Вызывает RepopulateListData()
335   Возвращает FReply::Handled()
338 Возвращает FReply::Unhandled()
```

<a id="sym-340766"></a>

## UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow::__anon26b3476a0f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 356 · function

```
UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow::__anon26b3476a0f02()
```

Лямбда AST · строки 356–356

```
356 Захват лямбды — [this]
356 Возвращает SearchText
```

<a id="sym-340767"></a>

## UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow::__anon26b3476a1002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 359 · function

```
UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow::__anon26b3476a1002(const FText& InText, FText& OutErrorMessage)
```

Лямбда AST · строки 359–378

```
358 Захват лямбды — [InItem]
360 Объявляет — const FName OldName = InItem->Label;
361 Объявляет — const FName NewName = FName(InText.ToString());
363 Если (InItem->Label == NewName)
365   Возвращает true
368 Вызывает check(InItem->CanRenameTo.IsBound())
369 Если (InItem->CanRenameTo.Execute(OldName, NewName))
371   Возвращает true
373 Иначе
375   Записывает в OutErrorMessage значение LOCTEXT("SetNameTaken", "Name already taken")
376   Возвращает false
```

<a id="sym-340768"></a>

## UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow::__anon26b3476a1102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 380 · function

```
UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow::__anon26b3476a1102(const FText& InText, ETextCommit::Type CommitInfo)
```

Лямбда AST · строки 380–385

```
379 Захват лямбды — [InItem]
381 Объявляет — const FName OldName = InItem->Label;
382 Объявляет — const FName NewName = FName(InText.ToString());
384 Вызывает InItem->OnRenamed.ExecuteIfBound(OldName, NewName)
```

<a id="sym-340769"></a>

## UE::UAF::Editor::SLabelCollection::ListView_OnContextMenuOpening

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 395 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::SLabelCollection::ListView_OnContextMenuOpening()
```

AST · строки 395–416

```
397 Объявляет — FMenuBuilder MenuBuilder(true, CommandList.ToSharedRef());
399 Объявляет — const bool bIsLabelSelected = !ListView->GetSelectedItems().IsEmpty();
401 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddLabel_Label", "Add Label"), LOCTEXT("AddLabel_Description", "Add a new label"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus"), FUIAction( FExecuteAction::CreateSP(this, &SLabelCollection::OnAddLabel) ))
409 Если (bIsLabelSelected)
411   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
412   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
415 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-340770"></a>

## UE::UAF::Editor::SLabelCollection::ListView_OnItemScrolledIntoView

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 418 · function

```
void UE::UAF::Editor::SLabelCollection::ListView_OnItemScrolledIntoView(FListItemPtr InItem,const TSharedPtr<ITableRow> & InWidget)
```

AST · строки 418–425

```
420 Если (ItemToRename)
422   Вызывает ItemToRename->OnRequestRename.ExecuteIfBound()
423   Записывает в ItemToRename значение nullptr
```

<a id="sym-340771"></a>

## UE::UAF::Editor::SLabelCollection::ListView_OnMouseButtonDoubleClick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 427 · function

```
void UE::UAF::Editor::SLabelCollection::ListView_OnMouseButtonDoubleClick(FListItemPtr InItem)
```

Передаёт управление InItem->OnRequestRename.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает InItem->OnRequestRename.ExecuteIfBound()
```

<a id="sym-340772"></a>

## UE::UAF::Editor::SLabelCollection::OnAddLabel

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 432 · function

```
void UE::UAF::Editor::SLabelCollection::OnAddLabel()
```

AST · строки 432–462

```
434 Записывает в SearchText значение FText()
436 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddLabel", "Set Label"));
437 Вызывает LabelCollection->Modify()
439 Объявляет — const FText DefaultLabelFormat = LOCTEXT("DefaultLabel", "NewLabel_{0}");
441 Объявляет — int32 Suffix = 0;
442 Объявляет — FName LabelName = FName(FText::Format(DefaultLabelFormat, Suffix).ToString());
443 Цикл с условием — while (LabelCollection->HasLabel(LabelName))
445   Операция — ++Suffix
446   Записывает в LabelName значение FName(FText::Format(DefaultLabelFormat, Suffix).ToString())
449 Объявляет — const bool bSuccess = LabelCollection->AddLabel(LabelName);
450 Вызывает check(bSuccess)
452 Вызывает RepopulateListData()
454 Объявляет — const FListItemPtr* const LabelItem = ListItems.FindByPredicate([LabelName](const FListItemPtr& InItem) { return InItem->Label == LabelName; });
458 Вызывает check(LabelItem)
460 Записывает в ItemToRename значение *LabelItem
461 Вызывает ListView->RequestScrollIntoView(*LabelItem)
```

<a id="sym-340773"></a>

## UE::UAF::Editor::SLabelCollection::OnAddLabel::__anon26b3476a1202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 455 · function

```
UE::UAF::Editor::SLabelCollection::OnAddLabel::__anon26b3476a1202(const FListItemPtr& InItem)
```

Лямбда AST · строки 455–457

```
454 Захват лямбды — [LabelName]
456 Возвращает InItem->Label == LabelName
```

<a id="sym-340774"></a>

## UE::UAF::Editor::SLabelCollection::OnRenameLabel

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 464 · function

```
void UE::UAF::Editor::SLabelCollection::OnRenameLabel()
```

AST · строки 464–474

```
466 Объявляет — const TArray<FListItemPtr> SelectedItems = ListView->GetSelectedItems();
467 Если (!SelectedItems.IsEmpty())
469   Объявляет — FListItemPtr LabelItem = SelectedItems[0];
471   Записывает в ItemToRename значение LabelItem
472   Вызывает ListView->RequestScrollIntoView(LabelItem)
```

<a id="sym-340775"></a>

## UE::UAF::Editor::SLabelCollection::OnRemoveLabel

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 476 · function

```
void UE::UAF::Editor::SLabelCollection::OnRemoveLabel()
```

AST · строки 476–491

```
478 Объявляет — const TArray<FListItemPtr> SelectedItems = ListView->GetSelectedItems();
479 Если (!SelectedItems.IsEmpty())
481   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveLabel", "Remove Label"));
482   Вызывает LabelCollection->Modify()
484   Объявляет — const FName LabelToRemove = SelectedItems[0]->Label;
486   Объявляет — const bool bSuccess = LabelCollection->RemoveLabel(LabelToRemove);
487   Вызывает check(bSuccess)
489   Вызывает RepopulateListData()
```

<a id="sym-340776"></a>

## UE::UAF::Editor::SLabelCollection::RepopulateListData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 493 · function

```
void UE::UAF::Editor::SLabelCollection::RepopulateListData()
```

AST · строки 493–510

```
495 Вызывает ListItems.Reset()
497 Перебор — for (const FName& Label : LabelCollection->GetLabels())
499   Объявляет — FListItemPtr LabelItem = MakeShared<FListItem>();
500   Записывает в LabelItem->Label значение Label
501   Записывает в LabelItem->OnRenamed значение FListItem::FOnRenamed::CreateSP(this, &SLabelCollection::OnItemRenamed)
502   Записывает в LabelItem->CanRenameTo значение FListItem::FCanRenameTo::CreateSP(this, &SLabelCollection::CanRenameItem)
504   Вызывает ListItems.Add(MoveTemp(LabelItem))
507 Вызывает ApplySearchFilter()
509 Вызывает ListView->RebuildList()
```

<a id="sym-340777"></a>

## UE::UAF::Editor::SLabelCollection::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 512 · function

```
void UE::UAF::Editor::SLabelCollection::BindCommands()
```

AST · строки 512–524

```
514 Записывает в CommandList значение MakeShareable(new FUICommandList)
516 Вызывает CommandList->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SLabelCollection::OnRenameLabel) )
520 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SLabelCollection::OnRemoveLabel) )
```

<a id="sym-340778"></a>

## UE::UAF::Editor::SLabelCollection::OnItemRenamed

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 526 · function

```
void UE::UAF::Editor::SLabelCollection::OnItemRenamed(const FName OldLabel,const FName NewLabel)
```

AST · строки 526–535

```
528 Если (NewLabel != OldLabel)
530   Объявляет — const bool bSuccess = LabelCollection->RenameLabel(OldLabel, NewLabel);
531   Вызывает check(bSuccess)
533   Вызывает RepopulateListData()
```

<a id="sym-340779"></a>

## UE::UAF::Editor::SLabelCollection::CanRenameItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 537 · function

```
bool UE::UAF::Editor::SLabelCollection::CanRenameItem(const FName OldLabel,const FName NewLabel) const
```

AST · строки 537–540

```
539 Возвращает !LabelCollection->HasLabel(NewLabel)
```

<a id="sym-340780"></a>

## UE::UAF::Editor::SLabelCollection::ApplySearchFilter

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 542 · function

```
void UE::UAF::Editor::SLabelCollection::ApplySearchFilter()
```

AST · строки 542–552

```
544 Объявляет — const FString SearchString = SearchText.ToString();
546 Записывает в FilteredItems значение ListItems.FilterByPredicate([&](const FListItemPtr ListItem) { return ListItem->Label.ToString().Contains(SearchString, ESearchCase::Type::IgnoreCase); })
551 Вызывает ListView->RequestListRefresh()
```

<a id="sym-340781"></a>

## UE::UAF::Editor::SLabelCollection::ApplySearchFilter::__anon26b3476a1302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.cpp, строка 547 · function

```
UE::UAF::Editor::SLabelCollection::ApplySearchFilter::__anon26b3476a1302(const FListItemPtr ListItem)
```

Лямбда AST · строки 547–549

```
546 Захват лямбды — [&]
548 Возвращает ListItem->Label.ToString().Contains(SearchString, ESearchCase::Type::IgnoreCase)
```

<a id="sym-340782"></a>

## UE::UAF::Editor::SLabelCollection::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 20 · function

```
UE::UAF::Editor::SLabelCollection::SLATE_BEGIN_ARGS(SLabelCollection)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-340783"></a>

## UE::UAF::Editor::SLabelCollection::FListItem::DECLARE_DELEGATE

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 28 · prototype

```
UE::UAF::Editor::SLabelCollection::FListItem::DECLARE_DELEGATE(FOnRequestRename)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestRename). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-340784"></a>

## UE::UAF::Editor::SLabelCollection::FListItem::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 31 · prototype

```
UE::UAF::Editor::SLabelCollection::FListItem::DECLARE_DELEGATE_RetVal_TwoParams(bool,FCanRenameTo,const FName,const FName)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanRenameTo,const FName,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-340785"></a>

## UE::UAF::Editor::SLabelCollection::FListItem::DECLARE_DELEGATE_TwoParams

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 34 · prototype

```
UE::UAF::Editor::SLabelCollection::FListItem::DECLARE_DELEGATE_TwoParams(FOnRenamed,const FName,const FName)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenamed,const FName,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-340786"></a>

## UE::UAF::Editor::SLabelCollection::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 40 · prototype

```
void UE::UAF::Editor::SLabelCollection::Construct(const FArguments & InArgs,TWeakObjectPtr<UAbstractSkeletonLabelCollection> InLabelCollection)
```

[Разбор связанной реализации](symbols-0341.md#sym-340755)

<a id="sym-340787"></a>

## UE::UAF::Editor::SLabelCollection::PostUndo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 43 · prototype

```
void UE::UAF::Editor::SLabelCollection::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0341.md#sym-340758)

Комментарий исходника

```
FSelfRegisteringEditorUndoClient interface
```

<a id="sym-340788"></a>

## UE::UAF::Editor::SLabelCollection::PostRedo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 44 · prototype

```
void UE::UAF::Editor::SLabelCollection::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0341.md#sym-340759)

<a id="sym-340789"></a>

## UE::UAF::Editor::SLabelCollection::OnKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 47 · prototype

```
FReply UE::UAF::Editor::SLabelCollection::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0341.md#sym-340760)

<a id="sym-340790"></a>

## UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 49 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::SLabelCollection::ListView_OnGenerateRow(FListItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0341.md#sym-340761)

<a id="sym-340791"></a>

## UE::UAF::Editor::SLabelCollection::ListView_OnContextMenuOpening

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 51 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::SLabelCollection::ListView_OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0341.md#sym-340769)

<a id="sym-340792"></a>

## UE::UAF::Editor::SLabelCollection::ListView_OnItemScrolledIntoView

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 53 · prototype

```
void UE::UAF::Editor::SLabelCollection::ListView_OnItemScrolledIntoView(FListItemPtr InItem,const TSharedPtr<ITableRow> & InWidget)
```

[Разбор связанной реализации](symbols-0341.md#sym-340770)

<a id="sym-340793"></a>

## UE::UAF::Editor::SLabelCollection::ListView_OnMouseButtonDoubleClick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 55 · prototype

```
void UE::UAF::Editor::SLabelCollection::ListView_OnMouseButtonDoubleClick(FListItemPtr InItem)
```

[Разбор связанной реализации](symbols-0341.md#sym-340771)

<a id="sym-340794"></a>

## UE::UAF::Editor::SLabelCollection::OnAddLabel

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 57 · prototype

```
void UE::UAF::Editor::SLabelCollection::OnAddLabel()
```

[Разбор связанной реализации](symbols-0341.md#sym-340772)

<a id="sym-340795"></a>

## UE::UAF::Editor::SLabelCollection::OnRenameLabel

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 59 · prototype

```
void UE::UAF::Editor::SLabelCollection::OnRenameLabel()
```

[Разбор связанной реализации](symbols-0341.md#sym-340774)

<a id="sym-340796"></a>

## UE::UAF::Editor::SLabelCollection::OnRemoveLabel

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 61 · prototype

```
void UE::UAF::Editor::SLabelCollection::OnRemoveLabel()
```

[Разбор связанной реализации](symbols-0341.md#sym-340775)

<a id="sym-340797"></a>

## UE::UAF::Editor::SLabelCollection::RepopulateListData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 63 · prototype

```
void UE::UAF::Editor::SLabelCollection::RepopulateListData()
```

[Разбор связанной реализации](symbols-0341.md#sym-340776)

<a id="sym-340798"></a>

## UE::UAF::Editor::SLabelCollection::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 65 · prototype

```
void UE::UAF::Editor::SLabelCollection::BindCommands()
```

[Разбор связанной реализации](symbols-0341.md#sym-340777)

<a id="sym-340799"></a>

## UE::UAF::Editor::SLabelCollection::OnItemRenamed

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 67 · prototype

```
void UE::UAF::Editor::SLabelCollection::OnItemRenamed(const FName OldLabel,const FName NewLabel)
```

[Разбор связанной реализации](symbols-0341.md#sym-340778)

<a id="sym-340800"></a>

## UE::UAF::Editor::SLabelCollection::CanRenameItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 69 · prototype

```
bool UE::UAF::Editor::SLabelCollection::CanRenameItem(const FName OldLabel,const FName NewLabel) const
```

[Разбор связанной реализации](symbols-0341.md#sym-340779)

<a id="sym-340801"></a>

## UE::UAF::Editor::SLabelCollection::ApplySearchFilter

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelCollection.h, строка 71 · prototype

```
void UE::UAF::Editor::SLabelCollection::ApplySearchFilter()
```

[Разбор связанной реализации](symbols-0341.md#sym-340780)

<a id="sym-340802"></a>

## UE::UAF::Editor::SLabelSkeletonTree::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 29 · function

```
void UE::UAF::Editor::SLabelSkeletonTree::Construct(const FArguments & InArgs,TWeakObjectPtr<UAbstractSkeletonLabelBinding> InLabelBinding,TSharedPtr<ILabelsTab> InLabelsTabInterface)
```

AST · строки 29–89

```
31 Записывает в LabelBinding значение InLabelBinding
32 Записывает в OnTreeRefreshed значение InArgs._OnTreeRefreshed
33 Записывает в LabelsTabInterface значение InLabelsTabInterface
35 Объявляет — TWeakPtr<IAbstractSkeletonEditor> AbstractSkeletonEditor = LabelsTabInterface->GetAbstractSkeletonEditor();
36 Объявляет — TSharedPtr<IPersonaToolkit> PersonaToolkit = AbstractSkeletonEditor.Pin()->GetPersonaToolkit();
37 Объявляет — TSharedPtr<IPersonaPreviewScene> PreviewScene = PersonaToolkit->GetPreviewScene();
38 Вызывает PreviewScene->RegisterOnSelectedBonesChanged(FOnSelectedBonesChanged::CreateSP(this, &SLabelSkeletonTree::HandleBoneSelectionChanged))
40 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(1.0f, 1.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(1.0f, 1.0f)) [ SAssignNew(SearchBox, SSearchBox) .SelectAllTextWhenFocused(true) .OnTextChanged_Lambda([](const FText& InText) { /* TODO: Implement */ }) .HintText(LOCTEXT("SearchBox_Hint", "Search Labels...")) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(FMargin(1.0f, 1.0f)) [ SAssignNew(TreeView, STreeView<FTreeItemPtr>) .SelectionMode(ESelectionMode::Single) .HighlightParentNodesForSelection(true) .TreeItemsSource(&RootItems) .OnGenerateRow(this, &SLabelSkeletonTree::TreeView_OnGenerateRow) .OnGetChildren(this, &SLabelSkeletonTree::TreeView_OnGetChildren) .OnContextMenuOpening(this, &SLabelSkeletonTree::TreeView_OnContextMenuOpening) .OnSelectionChanged_Lambda([this](FTreeItemPtr InItem, ESelectInfo::Type InSelectType) { TWeakPtr<IAbstractSkeletonEditor> AbstractSkeletonEditor = LabelsTabInterface->GetAbstractSkeletonEditor(); TSharedPtr<IPersonaToolkit> PersonaToolkit = AbstractSkeletonEditor.Pin()->GetPersonaToolkit(); if (InItem.IsValid()) { PersonaToolkit->GetPreviewScene()->SetSelectedBone(InItem->BoneName, InSelectType); } else { PersonaToolkit->GetPreviewScene()->SetSelectedBone(NAME_None, InSelectType); } }) ] ]
86 Вызывает RepopulateTreeData()
87 Вызывает ExpandAllTreeItems()
88 Вызывает BindCommands()
```

<a id="sym-340803"></a>

## UE::UAF::Editor::SLabelSkeletonTree::Construct::__anon0eba57b30102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 54 · function

```
UE::UAF::Editor::SLabelSkeletonTree::Construct::__anon0eba57b30102(const FText& InText)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — []
54 Пустое тело функции.
```

<a id="sym-340804"></a>

## UE::UAF::Editor::SLabelSkeletonTree::Construct::__anon0eba57b30202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 70 · function

```
UE::UAF::Editor::SLabelSkeletonTree::Construct::__anon0eba57b30202(FTreeItemPtr InItem, ESelectInfo::Type InSelectType)
```

Лямбда AST · строки 70–82

```
69 Захват лямбды — [this]
71 Объявляет — TWeakPtr<IAbstractSkeletonEditor> AbstractSkeletonEditor = LabelsTabInterface->GetAbstractSkeletonEditor();
72 Объявляет — TSharedPtr<IPersonaToolkit> PersonaToolkit = AbstractSkeletonEditor.Pin()->GetPersonaToolkit();
74 Если (InItem.IsValid())
76   Вызывает PersonaToolkit->GetPreviewScene()->SetSelectedBone(InItem->BoneName, InSelectType)
78 Иначе
80   Вызывает PersonaToolkit->GetPreviewScene()->SetSelectedBone(NAME_None, InSelectType)
```

<a id="sym-340805"></a>

## UE::UAF::Editor::SLabelSkeletonTree::OnKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 91 · function

```
FReply UE::UAF::Editor::SLabelSkeletonTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 91–99

```
93 Если (CommandList->ProcessCommandBindings(InKeyEvent))
95   Возвращает FReply::Handled()
98 Возвращает FReply::Unhandled()
```

<a id="sym-340806"></a>

## UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 101 · function

```
TSharedRef<ITableRow> UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnGenerateRow(FTreeItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 101–204

```
103 Объявляет — TSharedPtr<SHorizontalBox> HBox;
105 Объявляет — TSharedRef<ITableRow> RowWidget = SNew(STableRow<FTreeItemPtr>, OwnerTable) .ShowWires(true) .Style(FAppStyle::Get(), "TableView.AlternatingRow") .OnDragDetected_Lambda([this, InItem](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { if (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton)) { const TSharedRef<FBoneDragDropOp> DragDropOp = FBoneDragDropOp::New(LabelBinding, InItem->BoneName); return FReply::Handled().BeginDragDrop(DragDropOp); } return FReply::Unhandled(); }) .OnCanAcceptDrop_Lambda([](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<FTreeItem> TargetTreeItem) -> TOptional<EItemDropZone> { TOptional<EItemDropZone> ReturnedDropZone; const TSharedPtr<FLabelDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FLabelDragDropOp>(); if (DragDropOp.IsValid()) { ReturnedDropZone = EItemDropZone::OntoItem; } return ReturnedDropZone; }) .OnAcceptDrop_Lambda([this](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<FTreeItem> TargetTreeItem) -> FReply { const TSharedPtr<FLabelDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FLabelDragDropOp>(); if (DragDropOp.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("BindBoneToLabel", "Bind Bone to Label")); LabelBinding->Modify(); const bool bSuccess = LabelBinding->BindBoneToLabel(DragDropOp->LabelCollection.Get(), TargetTreeItem->BoneName, DragDropOp->Label); check(bSuccess); RepopulateTreeData(); LabelsTabInterface->GetLabelBindingWidget()->RepopulateTreeData(); return FReply::Handled(); } return FReply::Unhandled(); }) [ SAssignNew(HBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(3.0f)) [ SNew(SImage) .ColorAndOpacity(InItem->AssignedLabels.IsEmpty() ? FSlateColor::UseForeground() : FAppStyle::Get().GetSlateColor("Colors.AccentBlue")) .Image(FAppStyle::Get().GetBrush("SkeletonTree.Bone")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(3.0f)) [ SNew(STextBlock) .Text(FText::FromName(InItem->BoneName)) ] ];
169 Перебор — for (const FTreeItem::FBindings Binding : InItem->AssignedLabels)
171   Операция — HBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2.0f, 0.0f)) [ SNew(SImage) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.AccentBlue")) .DesiredSizeOverride(FVector2D(16, 16)) .Image(FAppStyle::Get().GetBrush("Icons.Tag")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2.0f, 0.0f)) [ SNew(SHyperlink) .Text(FText::FromName(Binding.Label)) .OnNavigate_Lambda([this, Binding]() { TSharedPtr<ILabelBindingWidget> LabelBindingWidget = LabelsTabInterface->GetLabelBindingWidget(); LabelBindingWidget->ScrollToLabel(Binding.LabelCollection.Get(), Binding.Label); }) ] ]
203 Возвращает RowWidget
```

<a id="sym-340807"></a>

## UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnGenerateRow::__anon0eba57b30302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 109 · function

```
UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnGenerateRow::__anon0eba57b30302(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 109–117

```
108 Захват лямбды — [this, InItem]
110 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
112   Объявляет — const TSharedRef<FBoneDragDropOp> DragDropOp = FBoneDragDropOp::New(LabelBinding, InItem->BoneName);
113   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
116 Возвращает FReply::Unhandled()
```

<a id="sym-340808"></a>

## UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnGenerateRow::__anon0eba57b30402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 119 · function

```
TOptional<EItemDropZone> UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnGenerateRow::__anon0eba57b30402(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<FTreeItem> TargetTreeItem)
```

Лямбда AST · строки 119–129

```
118 Захват лямбды — []
120 Объявляет — TOptional<EItemDropZone> ReturnedDropZone;
122 Объявляет — const TSharedPtr<FLabelDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FLabelDragDropOp>();
123 Если (DragDropOp.IsValid())
125   Записывает в ReturnedDropZone значение EItemDropZone::OntoItem
128 Возвращает ReturnedDropZone
```

<a id="sym-340809"></a>

## UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnGenerateRow::__anon0eba57b30502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 131 · function

```
FReply UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnGenerateRow::__anon0eba57b30502(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<FTreeItem> TargetTreeItem)
```

Лямбда AST · строки 131–149

```
130 Захват лямбды — [this]
132 Объявляет — const TSharedPtr<FLabelDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FLabelDragDropOp>();
134 Если (DragDropOp.IsValid())
136   Объявляет — const FScopedTransaction Transaction(LOCTEXT("BindBoneToLabel", "Bind Bone to Label"));
137   Вызывает LabelBinding->Modify()
139   Объявляет — const bool bSuccess = LabelBinding->BindBoneToLabel(DragDropOp->LabelCollection.Get(), TargetTreeItem->BoneName, DragDropOp->Label);
140   Вызывает check(bSuccess)
142   Вызывает RepopulateTreeData()
143   Вызывает LabelsTabInterface->GetLabelBindingWidget()->RepopulateTreeData()
145   Возвращает FReply::Handled()
148 Возвращает FReply::Unhandled()
```

<a id="sym-340810"></a>

## UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnGenerateRow::__anon0eba57b30602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 195 · function

```
UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnGenerateRow::__anon0eba57b30602()
```

Лямбда AST · строки 195–198

```
194 Захват лямбды — [this, Binding]
196 Объявляет — TSharedPtr<ILabelBindingWidget> LabelBindingWidget = LabelsTabInterface->GetLabelBindingWidget();
197 Вызывает LabelBindingWidget->ScrollToLabel(Binding.LabelCollection.Get(), Binding.Label)
```

<a id="sym-340811"></a>

## UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnGetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 206 · function

```
void UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnGetChildren(FTreeItemPtr InItem,TArray<FTreeItemPtr> & OutChildren)
```

Передаёт управление OutChildren.Append с аргументами InItem->Children. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает OutChildren.Append(InItem->Children)
```

<a id="sym-340812"></a>

## UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnContextMenuOpening

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 211 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnContextMenuOpening()
```

AST · строки 211–273

```
213 Объявляет — FMenuBuilder MenuBuilder(true, CommandList.ToSharedRef());
215 Объявляет — TArray<FTreeItemPtr> Selection = TreeView->GetSelectedItems();
216 Если (Selection.Num() > 0)
218   Объявляет — FTreeItemPtr Selected = Selection[0];
220   Если (Selected->AssignedLabels.Num() >= 2)
222     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UnbindAll_Label", "Unbind All"), LOCTEXT("UnbindAll_Tooltip", "Unbind all labels"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Unlink"), FUIAction( FExecuteAction::CreateLambda([this, Selected]() { const FScopedTransaction Transaction(LOCTEXT("UnbindAll", "Unbind All")); LabelBinding->Modify(); for (const FTreeItem::FBindings Binding : Selected->AssignedLabels) { const bool bSuccess = LabelBinding->UnbindBoneFromLabel(Binding.LabelCollection.Get(), Selected->BoneName, Binding.Label); check(bSuccess); } RepopulateTreeData(); LabelsTabInterface->GetLabelBindingWidget()->RepopulateTreeData(); } ) ))
244     Вызывает MenuBuilder.AddSeparator()
247   Перебор — for (const FTreeItem::FBindings Binding : Selected->AssignedLabels)
249     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("UnbindBone_Label", "Unbind {0}"), FText::FromName(Binding.Label)), LOCTEXT("UnbindBone_Tooltip", "Unbind the selected bone and label"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Unlink"), FUIAction( FExecuteAction::CreateLambda([this, Binding, Selected]() { const FScopedTransaction Transaction(FText::Format(LOCTEXT("UnbindBone_Label", "Unbind {0}"), FText::FromName(Binding.Label))); LabelBinding->Modify(); const bool bSuccess = LabelBinding->UnbindBoneFromLabel(Binding.LabelCollection.Get(), Selected->BoneName, Binding.Label); check(bSuccess); RepopulateTreeData(); LabelsTabInterface->GetLabelBindingWidget()->RepopulateTreeData(); } ) ))
269   Возвращает MenuBuilder.MakeWidget()
272 Возвращает SNullWidget::NullWidget
```

<a id="sym-340813"></a>

## UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnContextMenuOpening::__anon0eba57b30702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 228 · function

```
UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnContextMenuOpening::__anon0eba57b30702()
```

Лямбда AST · строки 228–240

```
227 Захват лямбды — [this, Selected]
229 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UnbindAll", "Unbind All"));
230 Вызывает LabelBinding->Modify()
232 Перебор — for (const FTreeItem::FBindings Binding : Selected->AssignedLabels)
234   Объявляет — const bool bSuccess = LabelBinding->UnbindBoneFromLabel(Binding.LabelCollection.Get(), Selected->BoneName, Binding.Label);
235   Вызывает check(bSuccess)
238 Вызывает RepopulateTreeData()
239 Вызывает LabelsTabInterface->GetLabelBindingWidget()->RepopulateTreeData()
```

<a id="sym-340814"></a>

## UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnContextMenuOpening::__anon0eba57b30802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 255 · function

```
UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnContextMenuOpening::__anon0eba57b30802()
```

Лямбда AST · строки 255–264

```
254 Захват лямбды — [this, Binding, Selected]
256 Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("UnbindBone_Label", "Unbind {0}"), FText::FromName(Binding.Label)));
257 Вызывает LabelBinding->Modify()
259 Объявляет — const bool bSuccess = LabelBinding->UnbindBoneFromLabel(Binding.LabelCollection.Get(), Selected->BoneName, Binding.Label);
260 Вызывает check(bSuccess)
262 Вызывает RepopulateTreeData()
263 Вызывает LabelsTabInterface->GetLabelBindingWidget()->RepopulateTreeData()
```

<a id="sym-340815"></a>

## UE::UAF::Editor::SLabelSkeletonTree::PostUndo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 275 · function

```
void UE::UAF::Editor::SLabelSkeletonTree::PostUndo(bool bSuccess)
```

Передаёт управление RepopulateTreeData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает RepopulateTreeData()
```

<a id="sym-340816"></a>

## UE::UAF::Editor::SLabelSkeletonTree::PostRedo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 280 · function

```
void UE::UAF::Editor::SLabelSkeletonTree::PostRedo(bool bSuccess)
```

Передаёт управление RepopulateTreeData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает RepopulateTreeData()
```

<a id="sym-340817"></a>

## UE::UAF::Editor::SLabelSkeletonTree::ScrollToBone

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 285 · function

```
void UE::UAF::Editor::SLabelSkeletonTree::ScrollToBone(const FName InBoneName)
```

AST · строки 285–296

```
287 Перебор — for (FTreeItemPtr TreeItem : GetAllTreeItems())
289   Если (TreeItem->BoneName == InBoneName)
291     Вызывает TreeView->RequestScrollIntoView(TreeItem)
292     Вызывает TreeView->SetSelection(TreeItem)
293     Завершает вызов без значения
```

<a id="sym-340818"></a>

## UE::UAF::Editor::SLabelSkeletonTree::RepopulateTreeData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 298 · function

```
void UE::UAF::Editor::SLabelSkeletonTree::RepopulateTreeData()
```

AST · строки 298–360

```
300 Если (!bRepopulating)
302   Объявляет — TGuardValue<bool> RecursionGuard(bRepopulating, true);
305   Вызывает RootItems.Reset()
307   Если (LabelBinding.IsValid())
309     Объявляет — TMap<int32, FTreeItemPtr> TreeItemsMap;
311     Если (const TObjectPtr<const USkeleton> Skeleton = LabelBinding->GetSkeleton())
313       Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
314       Объявляет — const int32 BoneCount = RefSkeleton.GetNum();
316       Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneCount; ++BoneIndex)
318         Объявляет — TSharedPtr<FTreeItem> TreeItem = MakeShared<FTreeItem>();
319         Записывает в TreeItem->BoneName значение RefSkeleton.GetBoneName(BoneIndex)
321         Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
323         Если (ParentIndex == INDEX_NONE)
325           Вызывает RootItems.Add(TreeItem)
327         Иначе
329           Если (ensure(TreeItemsMap.Contains(ParentIndex)))
331             Вызывает TreeItemsMap[ParentIndex]->Children.Add(TreeItem)
335         Вызывает TreeItemsMap.Add(BoneIndex, TreeItem)
338       Перебор — for (const FAbstractSkeleton_LabelBinding& Binding : LabelBinding->GetLabelBindings())
340         Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(Binding.BoneName);
341         Если (ensure(BoneIndex != INDEX_NONE && TreeItemsMap.Contains(BoneIndex)))
343           Объявляет — FTreeItem::FBindings& Bindings = TreeItemsMap[BoneIndex]->AssignedLabels.AddDefaulted_GetRef();
344           Записывает в Bindings.Label значение Binding.Label
345           Записывает в Bindings.LabelCollection значение Binding.SourceCollection
351   Вызывает TreeView->RequestTreeRefresh()
353   Перебор — for (FTreeItemPtr TreeItem : GetAllTreeItems())
355     Вызывает TreeView->SetItemExpansion(TreeItem, true)
358   Вызывает OnTreeRefreshed.ExecuteIfBound()
```

<a id="sym-340819"></a>

## UE::UAF::Editor::SLabelSkeletonTree::ExpandAllTreeItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 362 · function

```
void UE::UAF::Editor::SLabelSkeletonTree::ExpandAllTreeItems()
```

AST · строки 362–368

```
364 Перебор — for (FTreeItemPtr TreeItem : GetAllTreeItems())
366   Вызывает TreeView->SetItemExpansion(TreeItem, true)
```

<a id="sym-340820"></a>

## UE::UAF::Editor::SLabelSkeletonTree::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 370 · function

```
void UE::UAF::Editor::SLabelSkeletonTree::BindCommands()
```

AST · строки 370–373

```
372 Записывает в CommandList значение MakeShareable(new FUICommandList)
```

<a id="sym-340821"></a>

## UE::UAF::Editor::SLabelSkeletonTree::GetAllTreeItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 375 · function

```
TArray<TSharedPtr<SLabelSkeletonTree::FTreeItem>> UE::UAF::Editor::SLabelSkeletonTree::GetAllTreeItems()
```

AST · строки 375–386

```
377 Объявляет — TArray<FTreeItemPtr> AllItems;
378 Вызывает AllItems.Append(RootItems)
380 Цикл — for (int32 Index = 0; Index < AllItems.Num(); ++Index)
382   Вызывает AllItems.Append(AllItems[Index]->Children)
385 Возвращает AllItems
```

<a id="sym-340822"></a>

## UE::UAF::Editor::SLabelSkeletonTree::HandleBoneSelectionChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.cpp, строка 388 · function

```
void UE::UAF::Editor::SLabelSkeletonTree::HandleBoneSelectionChanged(const TArray<FName> & InBoneNames,ESelectInfo::Type InSelectInfo)
```

AST · строки 388–405

```
390 Объявляет — const FName SelectedBoneName = InBoneNames.IsEmpty() ? NAME_None : InBoneNames[0];
392 Перебор — for (const FTreeItemPtr& TreeItem : GetAllTreeItems())
394   Если (TreeItem->BoneName == SelectedBoneName)
396     Если (!TreeView->IsItemSelected(TreeItem))
398       Вызывает TreeView->RequestScrollIntoView(TreeItem)
399       Вызывает TreeView->SetSelection(TreeItem)
400       Завершает вызов без значения
```

<a id="sym-340823"></a>

## UE::UAF::Editor::SLabelSkeletonTree::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.h, строка 24 · function

```
UE::UAF::Editor::SLabelSkeletonTree::SLATE_BEGIN_ARGS(SLabelSkeletonTree)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-340824"></a>

## UE::UAF::Editor::SLabelSkeletonTree::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.h, строка 44 · prototype

```
void UE::UAF::Editor::SLabelSkeletonTree::Construct(const FArguments & InArgs,TWeakObjectPtr<UAbstractSkeletonLabelBinding> InSetBinding,TSharedPtr<ILabelsTab> InLabelsTabInterface)
```

[Разбор связанной реализации](symbols-0341.md#sym-340802)

<a id="sym-340825"></a>

## UE::UAF::Editor::SLabelSkeletonTree::PostUndo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.h, строка 47 · prototype

```
void UE::UAF::Editor::SLabelSkeletonTree::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0341.md#sym-340815)

Комментарий исходника

```
FSelfRegisteringEditorUndoClient interface
```

<a id="sym-340826"></a>

## UE::UAF::Editor::SLabelSkeletonTree::PostRedo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.h, строка 48 · prototype

```
void UE::UAF::Editor::SLabelSkeletonTree::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0341.md#sym-340816)

<a id="sym-340827"></a>

## UE::UAF::Editor::SLabelSkeletonTree::ScrollToBone

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.h, строка 51 · prototype

```
void UE::UAF::Editor::SLabelSkeletonTree::ScrollToBone(const FName InBoneName)
```

[Разбор связанной реализации](symbols-0341.md#sym-340817)

Комментарий исходника

```
ILabelSkeletonTreeWidget
```

<a id="sym-340828"></a>

## UE::UAF::Editor::SLabelSkeletonTree::RepopulateTreeData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.h, строка 52 · prototype

```
void UE::UAF::Editor::SLabelSkeletonTree::RepopulateTreeData()
```

[Разбор связанной реализации](symbols-0341.md#sym-340818)

<a id="sym-340829"></a>

## UE::UAF::Editor::SLabelSkeletonTree::OnKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.h, строка 55 · prototype

```
FReply UE::UAF::Editor::SLabelSkeletonTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0341.md#sym-340805)

<a id="sym-340830"></a>

## UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.h, строка 57 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnGenerateRow(FTreeItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0341.md#sym-340806)

<a id="sym-340831"></a>

## UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnGetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.h, строка 59 · prototype

```
void UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnGetChildren(FTreeItemPtr InItem,TArray<FTreeItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0341.md#sym-340811)

<a id="sym-340832"></a>

## UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnContextMenuOpening

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.h, строка 61 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::SLabelSkeletonTree::TreeView_OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0341.md#sym-340812)

<a id="sym-340833"></a>

## UE::UAF::Editor::SLabelSkeletonTree::ExpandAllTreeItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.h, строка 63 · prototype

```
void UE::UAF::Editor::SLabelSkeletonTree::ExpandAllTreeItems()
```

[Разбор связанной реализации](symbols-0341.md#sym-340819)

<a id="sym-340834"></a>

## UE::UAF::Editor::SLabelSkeletonTree::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.h, строка 65 · prototype

```
void UE::UAF::Editor::SLabelSkeletonTree::BindCommands()
```

[Разбор связанной реализации](symbols-0341.md#sym-340820)

<a id="sym-340835"></a>

## UE::UAF::Editor::SLabelSkeletonTree::GetAllTreeItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.h, строка 67 · prototype

```
TArray<FTreeItemPtr> UE::UAF::Editor::SLabelSkeletonTree::GetAllTreeItems()
```

Реализация для этой записи пока не установлена.

<a id="sym-340836"></a>

## UE::UAF::Editor::SLabelSkeletonTree::HandleBoneSelectionChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelSkeletonTree.h, строка 70 · prototype

```
void UE::UAF::Editor::SLabelSkeletonTree::HandleBoneSelectionChanged(const TArray<FName> & InBoneNames,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0341.md#sym-340822)

Комментарий исходника

```
Triggered when a bone is selected in the viewport
```

<a id="sym-340837"></a>

## UE::UAF::Editor::SLabelsTab::GetLabelBindingWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.cpp, строка 22 · function

```
TSharedPtr<ILabelBindingWidget> UE::UAF::Editor::SLabelsTab::GetLabelBindingWidget() const
```

AST · строки 22–25

```
24 Возвращает LabelBindingWidget
```

<a id="sym-340838"></a>

## UE::UAF::Editor::SLabelsTab::GetLabelSkeletonTreeWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.cpp, строка 27 · function

```
TSharedPtr<ILabelSkeletonTreeWidget> UE::UAF::Editor::SLabelsTab::GetLabelSkeletonTreeWidget() const
```

AST · строки 27–30

```
29 Возвращает LabelSkeletonTreeWidget
```

<a id="sym-340839"></a>

## UE::UAF::Editor::SLabelsTab::RepopulateLabelData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.cpp, строка 32 · function

```
void UE::UAF::Editor::SLabelsTab::RepopulateLabelData()
```

AST · строки 32–36

```
34 Вызывает GetLabelBindingWidget()->RepopulateTreeData()
35 Вызывает GetLabelSkeletonTreeWidget()->RepopulateTreeData()
```

<a id="sym-340840"></a>

## UE::UAF::Editor::SLabelsTab::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.cpp, строка 38 · function

```
void UE::UAF::Editor::SLabelsTab::Construct(const FArguments & InArgs)
```

AST · строки 38–207

```
40 Записывает в LabelBinding значение InArgs._LabelBinding
41 Записывает в AbstractSkeletonEditor значение InArgs._AbstractSkeletonEditor
43 Объявляет — static const FName LayoutName = "UE::Anim::STF::LabelsTab::SLabelsTab_Layout";
45 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout(LayoutName) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->AddTab(FTabs::SkeletonTreeId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->AddTab(FTabs::LabelBindingsId, ETabState::OpenedTab) ) );
62 Вызывает check(InArgs._ParentTab.IsValid())
63 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(InArgs._ParentTab.ToSharedRef())
64 Вызывает TabManager->SetOnPersistLayout(FTabManager::FOnPersistLayout::CreateSP(this, &SLabelsTab::HandleTabManagerPersistLayout))
66 Вызывает TabManager->RegisterTabSpawner(FTabs::SkeletonTreeId, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs& Args) { return SAssignNew(LabelSkeletonTreeTab, SDockTab) [ SAssignNew(LabelSkeletonTreeWidget, SLabelSkeletonTree, LabelBinding, SharedThis(this)) ]; })) .SetDisplayName(LOCTEXT("SkeletonTree_TabDisplayName", "Skeleton Tree")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.Tabs.SkeletonTree"))
76 Вызывает TabManager->RegisterTabSpawner(FTabs::LabelBindingsId, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs& Args) { return SAssignNew(LabelBindingTab, SDockTab) [ SAssignNew(LabelBindingWidget, SLabelBinding, LabelBinding, SharedThis(this)) ]; })) .SetDisplayName(LOCTEXT("LabelBindings_TabDisplayName", "Label Bindings")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
86 Записывает в Layout значение FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, Layout)
88 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None);
90 Вызывает ToolbarBuilder.BeginSection("Common")
92 Вызывает ToolbarBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f, 0.0f, 24.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("LabelBinding", "Label Binding")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SObjectPropertyEntryBox) .AllowedClass(UAbstractSkeletonLabelBinding::StaticClass()) .ObjectPath_Lambda([&]() { return LabelBinding->GetPathName(); }) .OnObjectChanged_Lambda([this](const FAssetData& AssetData) { LabelBinding = CastChecked<UAbstractSkeletonLabelBinding>(AssetData.GetAsset()); LabelSkeletonTreeTab->SetContent( SAssignNew(LabelSkeletonTreeWidget, SLabelSkeletonTree, LabelBinding, SharedThis(this))); LabelBindingTab->SetContent( SAssignNew(LabelBindingWidget, SLabelBinding, LabelBinding, SharedThis(this))); }) .AllowClear(false) .DisplayUseSelected(true) .DisplayBrowse(true) .DisplayThumbnail(true) .ThumbnailPool(MakeShared<FAssetThumbnailPool>(1)) ], NAME_None, true, HAlign_Left )
132 Вызывает ToolbarBuilder.AddSeparator()
134 Вызывает ToolbarBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(16.0f, 0.0f, 24.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Skeleton", "Skeleton")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SObjectPropertyEntryBox) .AllowedClass(USkeleton::StaticClass()) .OnIsEnabled_Lambda([&]() { return LabelBinding.IsValid(); }) .ObjectPath_Lambda([&]() { if (LabelBinding.IsValid() && LabelBinding->GetSkeleton()) { return LabelBinding->GetSkeleton()->GetPathName(); } return FString(); }) .OnObjectChanged_Lambda([this](const FAssetData& AssetData) { if (LabelBinding.IsValid()) { if (TObjectPtr<USkeleton> NewSkeleton = Cast<USkeleton>(AssetData.GetAsset())) { LabelBinding->SetSkeleton(NewSkeleton); LabelSkeletonTreeWidget->RepopulateTreeData(); LabelBindingWidget->RepopulateTreeData(); } } }) .AllowClear(false) .DisplayUseSelected(true) .DisplayBrowse(true) .DisplayThumbnail(true) .ThumbnailPool(MakeShared<FAssetThumbnailPool>(1)) ], NAME_None, true, HAlign_Left )
185 Вызывает ToolbarBuilder.EndSection()
187 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), "SlimToolBar")
189 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ ToolbarBuilder.MakeWidget() ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ TabManager->RestoreFrom(Layout, nullptr).ToSharedRef() ] ]
```

<a id="sym-340841"></a>

## UE::UAF::Editor::SLabelsTab::Construct::__anondcb2fc480102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.cpp, строка 67 · function

```
UE::UAF::Editor::SLabelsTab::Construct::__anondcb2fc480102(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 67–72

```
66 Захват лямбды — [this]
68 Возвращает SAssignNew(LabelSkeletonTreeTab, SDockTab) [ SAssignNew(LabelSkeletonTreeWidget, SLabelSkeletonTree, LabelBinding, SharedThis(this)) ]
```

<a id="sym-340842"></a>

## UE::UAF::Editor::SLabelsTab::Construct::__anondcb2fc480202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.cpp, строка 77 · function

```
UE::UAF::Editor::SLabelsTab::Construct::__anondcb2fc480202(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 77–82

```
76 Захват лямбды — [this]
78 Возвращает SAssignNew(LabelBindingTab, SDockTab) [ SAssignNew(LabelBindingWidget, SLabelBinding, LabelBinding, SharedThis(this)) ]
```

<a id="sym-340843"></a>

## UE::UAF::Editor::SLabelsTab::Construct::__anondcb2fc480302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.cpp, строка 108 · function

```
UE::UAF::Editor::SLabelsTab::Construct::__anondcb2fc480302()
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [&]
109 Возвращает LabelBinding->GetPathName()
```

<a id="sym-340844"></a>

## UE::UAF::Editor::SLabelsTab::Construct::__anondcb2fc480402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.cpp, строка 112 · function

```
UE::UAF::Editor::SLabelsTab::Construct::__anondcb2fc480402(const FAssetData& AssetData)
```

Лямбда AST · строки 112–120

```
111 Захват лямбды — [this]
113 Записывает в LabelBinding значение CastChecked<UAbstractSkeletonLabelBinding>(AssetData.GetAsset())
115 Вызывает LabelSkeletonTreeTab->SetContent( SAssignNew(LabelSkeletonTreeWidget, SLabelSkeletonTree, LabelBinding, SharedThis(this)))
118 Вызывает LabelBindingTab->SetContent( SAssignNew(LabelBindingWidget, SLabelBinding, LabelBinding, SharedThis(this)))
```

<a id="sym-340845"></a>

## UE::UAF::Editor::SLabelsTab::Construct::__anondcb2fc480502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.cpp, строка 150 · function

```
UE::UAF::Editor::SLabelsTab::Construct::__anondcb2fc480502()
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [&]
151 Возвращает LabelBinding.IsValid()
```

<a id="sym-340846"></a>

## UE::UAF::Editor::SLabelsTab::Construct::__anondcb2fc480602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.cpp, строка 154 · function

```
UE::UAF::Editor::SLabelsTab::Construct::__anondcb2fc480602()
```

Лямбда AST · строки 154–160

```
153 Захват лямбды — [&]
155 Если (LabelBinding.IsValid() && LabelBinding->GetSkeleton())
157   Возвращает LabelBinding->GetSkeleton()->GetPathName()
159 Возвращает FString()
```

<a id="sym-340847"></a>

## UE::UAF::Editor::SLabelsTab::Construct::__anondcb2fc480702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.cpp, строка 162 · function

```
UE::UAF::Editor::SLabelsTab::Construct::__anondcb2fc480702(const FAssetData& AssetData)
```

Лямбда AST · строки 162–173

```
161 Захват лямбды — [this]
163 Если (LabelBinding.IsValid())
165   Если (TObjectPtr<USkeleton> NewSkeleton = Cast<USkeleton>(AssetData.GetAsset()))
167     Вызывает LabelBinding->SetSkeleton(NewSkeleton)
169     Вызывает LabelSkeletonTreeWidget->RepopulateTreeData()
170     Вызывает LabelBindingWidget->RepopulateTreeData()
```

<a id="sym-340848"></a>

## UE::UAF::Editor::SLabelsTab::HandleTabManagerPersistLayout

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.cpp, строка 209 · function

```
void UE::UAF::Editor::SLabelsTab::HandleTabManagerPersistLayout(const TSharedRef<FTabManager::FLayout> & LayoutToSave)
```

Передаёт управление FLayoutSaveRestore::SaveToConfig с аргументами GEditorLayoutIni, LayoutToSave. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, LayoutToSave)
```

<a id="sym-340849"></a>

## UE::UAF::Editor::SLabelsTab::GetAbstractSkeletonEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.cpp, строка 214 · function

```
TWeakPtr<IAbstractSkeletonEditor> UE::UAF::Editor::SLabelsTab::GetAbstractSkeletonEditor() const
```

AST · строки 214–217

```
216 Возвращает AbstractSkeletonEditor
```

<a id="sym-340850"></a>

## UE::UAF::Editor::SLabelsTab::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.h, строка 28 · function

```
UE::UAF::Editor::SLabelsTab::SLATE_BEGIN_ARGS(SLabelsTab)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-340851"></a>

## UE::UAF::Editor::SLabelsTab::SLATE_ARGUMENT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.h, строка 29 · prototype

```
UE::UAF::Editor::SLabelsTab::SLATE_ARGUMENT(TSharedPtr<SDockTab>,ParentTab)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-340852"></a>

## UE::UAF::Editor::SLabelsTab::GetLabelSkeletonTreeWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.h, строка 36 · prototype

```
TSharedPtr<ILabelSkeletonTreeWidget> UE::UAF::Editor::SLabelsTab::GetLabelSkeletonTreeWidget() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340838)

<a id="sym-340853"></a>

## UE::UAF::Editor::SLabelsTab::RepopulateLabelData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.h, строка 37 · prototype

```
void UE::UAF::Editor::SLabelsTab::RepopulateLabelData()
```

[Разбор связанной реализации](symbols-0341.md#sym-340839)

<a id="sym-340854"></a>

## UE::UAF::Editor::SLabelsTab::GetAbstractSkeletonEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.h, строка 38 · prototype

```
TWeakPtr<IAbstractSkeletonEditor> UE::UAF::Editor::SLabelsTab::GetAbstractSkeletonEditor() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340849)

<a id="sym-340855"></a>

## UE::UAF::Editor::SLabelsTab::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.h, строка 40 · prototype

```
void UE::UAF::Editor::SLabelsTab::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0341.md#sym-340840)

<a id="sym-340856"></a>

## UE::UAF::Editor::SLabelsTab::HandleTabManagerPersistLayout

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Labels/SLabelsTab.h, строка 43 · prototype

```
void UE::UAF::Editor::SLabelsTab::HandleTabManagerPersistLayout(const TSharedRef<FTabManager::FLayout> & LayoutToSave)
```

[Разбор связанной реализации](symbols-0341.md#sym-340848)

<a id="sym-340857"></a>

## UE::UAF::Editor::FAttributeDragDropOp::New

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/AttributeDragDrop.cpp, строка 7 · function

```
TSharedRef<FAttributeDragDropOp> UE::UAF::Editor::FAttributeDragDropOp::New(TArray<FAnimationAttributeIdentifier> && InAttributes)
```

AST · строки 7–15

```
9 Объявляет — TSharedRef<FAttributeDragDropOp> Operation = MakeShared<FAttributeDragDropOp>();
10 Записывает в Operation->Attributes значение InAttributes
12 Вызывает Operation->Construct()
14 Возвращает Operation
```

<a id="sym-340858"></a>

## UE::UAF::Editor::FAttributeDragDropOp::GetDefaultDecorator

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/AttributeDragDrop.cpp, строка 17 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FAttributeDragDropOp::GetDefaultDecorator() const
```

AST · строки 17–28

```
19 Возвращает SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(STextBlock) .Text(Attributes.Num() == 1 ? FText::FromName(Attributes[0].GetName()) : FText::Format(NSLOCTEXT("UE::UAF::Editor::FAttributeDragDropOp", "MultipleAttributesTooltip", "{0} attributes"), FText::AsNumber(Attributes.Num()))) ]
```

<a id="sym-340859"></a>

## UE::UAF::Editor::FAttributeDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/AttributeDragDrop.h, строка 14 · prototype

```
UE::UAF::Editor::FAttributeDragDropOp::DRAG_DROP_OPERATOR_TYPE(FAttributeDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-340860"></a>

## UE::UAF::Editor::FAttributeDragDropOp::GetDefaultDecorator

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/AttributeDragDrop.h, строка 18 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::FAttributeDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340858)

<a id="sym-340861"></a>

## UE::UAF::Editor::FSetBindingEditorCommands::RegisterCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/Commands.cpp, строка 11 · function

```
void UE::UAF::Editor::FSetBindingEditorCommands::RegisterCommands()
```

AST · строки 11–15

```
13 Вызывает UI_COMMAND(UnbindSelection, "Unbind Selection", "Unbinds the current selection", EUserInterfaceActionType::Button, FInputChord(EKeys::BackSpace))
14 Вызывает UI_COMMAND(SelectWithChildren, "Select With Children", "Sets the current selection to this item and its children", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::A))
```

<a id="sym-340862"></a>

## UE::UAF::Editor::FSetBindingEditorCommands::FSetBindingEditorCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/Commands.h, строка 16 · function

```
UE::UAF::Editor::FSetBindingEditorCommands::FSetBindingEditorCommands()
```

AST · строки 16–25

```
17 Инициализирует — : TCommands<FSetBindingEditorCommands> ( TEXT("SetBindingEditorCommands"), NSLOCTEXT("SetBindingEditorCommands", "SetBindingEditorCommands", "Set Binding Editor Commands"), NAME_None, FUAFStyle::Get().GetStyleSetName() )
24 Пустое тело функции.
```

<a id="sym-340863"></a>

## UE::UAF::Editor::FSetBindingEditorCommands::RegisterCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/Commands.h, строка 27 · prototype

```
void UE::UAF::Editor::FSetBindingEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0341.md#sym-340861)

<a id="sym-340864"></a>

## SAttributesList::SetSetBinding

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 29 · function

```
void SAttributesList::SetSetBinding(TWeakObjectPtr<UAbstractSkeletonSetBinding> InSetBinding)
```

AST · строки 29–44

```
31 Если (SetBinding.IsValid())
33   Вызывает SetBinding->UnregisterOnBindingsChanged(OnBindingsChangedHandle)
36 Записывает в SetBinding значение InSetBinding
38 Если (SetBinding.IsValid())
40   Записывает в OnBindingsChangedHandle значение SetBinding->RegisterOnBindingsChanged(FSimpleMulticastDelegate::FDelegate::CreateSP(this, &SAttributesList::HandleBindingsChanged))
43 Вызывает RepopulateListData()
```

<a id="sym-340865"></a>

## SAttributesList::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 46 · function

```
void SAttributesList::Construct(const FArguments & InArgs,TWeakObjectPtr<UAbstractSkeletonSetBinding> InSetBinding)
```

AST · строки 46–110

```
48 Записывает в SetBinding значение InSetBinding
50 Если (SetBinding.IsValid())
52   Записывает в OnBindingsChangedHandle значение SetBinding->RegisterOnBindingsChanged(FSimpleMulticastDelegate::FDelegate::CreateSP(this, &SAttributesList::HandleBindingsChanged))
55 Вызывает RegisterMenus()
57 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(1.0f, 1.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(1.0f, 1.0f)) [ SNew(SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddAttributeButton_Label", "Add")) .OnGetMenuContent( this, &SAttributesList::CreateAddAttributeWidget) .IsEnabled_Lambda([this]() { return SetBinding.IsValid() && SetBinding->GetSetCollection() && SetBinding->GetSkeleton(); }) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(1.0f, 1.0f)) [ SNew(SSearchBox) .SelectAllTextWhenFocused(true) .OnTextChanged_Lambda([](const FText& InText) { /* TODO: Implement */ }) .HintText(LOCTEXT("SearchBox_Hint", "Search Sets...")) ] ] + SVerticalBox::Slot() [ SAssignNew(ListView, SListView<FListItemPtr>) .ListItemsSource(&ListItems) .OnGenerateRow(this, &SAttributesList::ListView_OnGenerateRow) .OnContextMenuOpening(this, &SAttributesList::ListView_OnContextMenuOpening) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column(ColumnId_Set) .DefaultLabel(LOCTEXT("SetColumnLabel", "Set")) .FillWidth(0.3f) + SHeaderRow::Column(ColumnId_AttributeName) .DefaultLabel(LOCTEXT("AttributeNameColumnLabel", "Attribute Name")) .FillWidth(0.35f) + SHeaderRow::Column(ColumnId_AttributeType) .DefaultLabel(LOCTEXT("AttributeTypeColumnLabel", "Attribute Type")) .FillWidth(0.35f) ) ] ]
109 Вызывает RepopulateListData()
```

<a id="sym-340866"></a>

## SAttributesList::Construct::__anon6e61bb0d0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 74 · function

```
SAttributesList::Construct::__anon6e61bb0d0102()
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [this]
75 Возвращает SetBinding.IsValid() && SetBinding->GetSetCollection() && SetBinding->GetSkeleton()
```

<a id="sym-340867"></a>

## SAttributesList::Construct::__anon6e61bb0d0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 84 · function

```
SAttributesList::Construct::__anon6e61bb0d0202(const FText& InText)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — []
84 Пустое тело функции.
```

<a id="sym-340868"></a>

## SAttributesList::Tick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 112 · function

```
void SAttributesList::Tick(const FGeometry & AllocatedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 112–119

```
114 Если (bListDirty)
116   Вызывает RepopulateListData()
117   Записывает в bListDirty значение false
```

<a id="sym-340869"></a>

## SAttributesList::PostUndo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 121 · function

```
void SAttributesList::PostUndo(bool bSuccess)
```

Передаёт управление RepopulateListData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает RepopulateListData()
```

<a id="sym-340870"></a>

## SAttributesList::PostRedo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 126 · function

```
void SAttributesList::PostRedo(bool bSuccess)
```

Передаёт управление RepopulateListData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает RepopulateListData()
```

<a id="sym-340871"></a>

## SAttributesList::RepopulateListData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 131 · function

```
void SAttributesList::RepopulateListData()
```

AST · строки 131–145

```
133 Вызывает ListItems.Empty()
135 Если (SetBinding.IsValid())
137   Перебор — for (const FAbstractSkeleton_AttributeBinding& Binding : SetBinding->GetAttributeBindings())
139     Объявляет — FListItemPtr BindingItem = MakeShared<FListItem>(Binding.SetName, Binding.Attribute);
140     Вызывает ListItems.Add(BindingItem)
144 Вызывает ListView->RequestListRefresh()
```

<a id="sym-340872"></a>

## SAttributesListRow::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 152 · function

```
SAttributesListRow::SLATE_BEGIN_ARGS(SAttributesListRow)
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-340873"></a>

## SAttributesListRow::SLATE_ARGUMENT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 153 · function

```
SAttributesListRow::SLATE_ARGUMENT(SAttributesList::FListItemPtr,Item)
```

Границы Ctags · строки 153–173

```
162 Записывает в Item значение InArgs._Item
163 Записывает в OnAttributeTypeChanged значение InArgs._OnAttributeTypeChanged
164 Записывает в SetBinding значение InSetBinding
166 Объявляет — const FSuperRowType::FArguments Args = FSuperRowType::FArguments() .OnDragDetected(InArgs._OnDragDetected) .OnCanAcceptDrop(InArgs._OnCanAcceptDrop) .OnAcceptDrop(InArgs._OnAcceptDrop) .Style(FAppStyle::Get(), "TableView.AlternatingRow");
172 Вызывает SMultiColumnTableRow<SAttributesList::FListItemPtr>::Construct(Args, OwnerTableView)
```

<a id="sym-340874"></a>

## SAttributesListRow::GenerateWidgetForColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 175 · function

```
TSharedRef<SWidget> SAttributesListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 175–301

```
177 Если (ColumnName == ColumnId_Set)
179   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(6, 0) [ SNew(SBox) .WidthOverride(8.0f) .HeightOverride(8.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.FilledCircle")) .ColorAndOpacity((Item->SetName != NAME_None) ? FLinearColor(FColor(31, 228, 75)) : FLinearColor(FColor(239, 53, 53))) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 2) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("ClassIcon.GroupActor")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 2) [ SNew(STextBlock) .Text(FText::FromName(Item->SetName)) ]
211 Иначе
211   Если (ColumnName == ColumnId_AttributeName)
213     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 2) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("AnimGraph.Attribute.Attributes.Icon")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 2) [ SAssignNew(Item->EditableTextBlock, SInlineEditableTextBlock) .Text_Lambda([this]() { return FText::FromName(Item->Attribute.GetName()); }) .OnVerifyTextChanged_Lambda([this](const FText& Label, FText& ErrorMessage) { FName NewAttributeName = FName(Label.ToString()); if (NewAttributeName == Item->Attribute.GetName()) { return true; // Name unchanged } if (NewAttributeName.IsNone()) { ErrorMessage = LOCTEXT("EmptyAttributeNameErrorMessage", "An attribute name must be non-empty"); return false; } if (SetBinding->ContainsAttribute(NewAttributeName)) { ErrorMessage = LOCTEXT("RenameClashErrorMessage", "An attribute with that name already exists"); return false; } return true; }) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type CommitInfo) { FName NewAttributeName = FName(InText.ToString()); // The double call to RemoveAttributeFromSet here is intentional. // If the attribute is bound then the first removal unbinds it. // The second removal will remove the unbound attribute. // TODO: This API is poor and needs changing to be clearer. if (!Item->SetName.IsNone()) { SetBinding->RemoveAttributeFromSet(Item->Attribute); } SetBinding->RemoveAttributeFromSet(Item->Attribute); FAnimationAttributeIdentifier NewIdentifier(NewAttributeName, INDEX_NONE, NAME_None, Item->Attribute.GetType()); SetBinding->AddAttributeToSet(NewIdentifier, Item->SetName); }) ]
277   Иначе
277     Если (ColumnName == ColumnId_AttributeType)
279       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 2) [ SNew(SStructPropertyEntryBox) .AllowNone(false) .SelectedStruct_Lambda([this]() { return Item->Attribute.GetType(); }) .OnSetStruct_Lambda([this](const UScriptStruct* InNewAttributeType) { OnAttributeTypeChanged.ExecuteIfBound(InNewAttributeType); }) ]
297     Иначе
299       Возвращает SNullWidget::NullWidget
```

<a id="sym-340875"></a>

## SAttributesListRow::GenerateWidgetForColumn::__anon6e61bb0d0302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 229 · function

```
SAttributesListRow::GenerateWidgetForColumn::__anon6e61bb0d0302()
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — [this]
230 Возвращает FText::FromName(Item->Attribute.GetName())
```

<a id="sym-340876"></a>

## SAttributesListRow::GenerateWidgetForColumn::__anon6e61bb0d0402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 233 · function

```
SAttributesListRow::GenerateWidgetForColumn::__anon6e61bb0d0402(const FText& Label, FText& ErrorMessage)
```

Лямбда AST · строки 233–254

```
232 Захват лямбды — [this]
234 Объявляет — FName NewAttributeName = FName(Label.ToString());
236 Если (NewAttributeName == Item->Attribute.GetName())
238   Возвращает true
241 Если (NewAttributeName.IsNone())
243   Записывает в ErrorMessage значение LOCTEXT("EmptyAttributeNameErrorMessage", "An attribute name must be non-empty")
244   Возвращает false
247 Если (SetBinding->ContainsAttribute(NewAttributeName))
249   Записывает в ErrorMessage значение LOCTEXT("RenameClashErrorMessage", "An attribute with that name already exists")
250   Возвращает false
253 Возвращает true
```

<a id="sym-340877"></a>

## SAttributesListRow::GenerateWidgetForColumn::__anon6e61bb0d0502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 256 · function

```
SAttributesListRow::GenerateWidgetForColumn::__anon6e61bb0d0502(const FText& InText, ETextCommit::Type CommitInfo)
```

Лямбда AST · строки 256–274

```
255 Захват лямбды — [this]
257 Объявляет — FName NewAttributeName = FName(InText.ToString());
265 Если (!Item->SetName.IsNone())
267   Вызывает SetBinding->RemoveAttributeFromSet(Item->Attribute)
269 Вызывает SetBinding->RemoveAttributeFromSet(Item->Attribute)
271 Объявляет — FAnimationAttributeIdentifier NewIdentifier(NewAttributeName, INDEX_NONE, NAME_None, Item->Attribute.GetType());
273 Вызывает SetBinding->AddAttributeToSet(NewIdentifier, Item->SetName)
```

<a id="sym-340878"></a>

## SAttributesListRow::GenerateWidgetForColumn::__anon6e61bb0d0602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 288 · function

```
SAttributesListRow::GenerateWidgetForColumn::__anon6e61bb0d0602()
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [this]
289 Возвращает Item->Attribute.GetType()
```

<a id="sym-340879"></a>

## SAttributesListRow::GenerateWidgetForColumn::__anon6e61bb0d0702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 292 · function

```
SAttributesListRow::GenerateWidgetForColumn::__anon6e61bb0d0702(const UScriptStruct* InNewAttributeType)
```

Лямбда AST · строки 292–294

```
291 Захват лямбды — [this]
293 Вызывает OnAttributeTypeChanged.ExecuteIfBound(InNewAttributeType)
```

<a id="sym-340880"></a>

## SAttributesList::FListItem::FListItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 309 · function

```
SAttributesList::FListItem::FListItem(const FName InSetName,const FAnimationAttributeIdentifier & InAttribute)
```

Границы Ctags · строки 309–313

```
312 Пустое тело функции.
```

<a id="sym-340881"></a>

## SAttributesList::ListView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 315 · function

```
TSharedRef<ITableRow> SAttributesList::ListView_OnGenerateRow(FListItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 315–389

```
317 Возвращает SNew(SAttributesListRow, OwnerTable, SetBinding.Get()) .Item(Item) .OnCanAcceptDrop_Lambda([](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, FListItemPtr TargetTreeItem) -> TOptional<EItemDropZone> { TOptional<EItemDropZone> ReturnedDropZone; const TSharedPtr<Editor::FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<Editor::FSetDragDropOp>(); if (DragDropOp.IsValid()) { ReturnedDropZone = EItemDropZone::OntoItem; } return ReturnedDropZone; }) .OnAcceptDrop_Lambda([this](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, FListItemPtr TargetTreeItem) -> FReply { const TSharedPtr<Editor::FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<Editor::FSetDragDropOp>(); if (DragDropOp.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("AddAttributeToSet", "Add Attribute to Set")); SetBinding->Modify(); // TODO: Handle all dragged sets if (!DragDropOp->GetDraggedSets().IsEmpty()) { SetBinding->AddAttributeToSet(TargetTreeItem->Attribute, DragDropOp->GetDraggedSets()[0].SetName); } return FReply::Handled(); } return FReply::Unhandled(); }) .OnDragDetected_Lambda([this](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { if (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton)) { TArray<FAnimationAttributeIdentifier> SelectedAttributes; SelectedAttributes.Reserve(ListView->GetNumItemsSelected()); for (const FListItemPtr& Selected : ListView->GetSelectedItems()) { SelectedAttributes.Add(Selected->Attribute); } const TSharedRef<FAttributeDragDropOp> DragDropOp = FAttributeDragDropOp::New(MoveTemp(SelectedAttributes)); return FReply::Handled().BeginDragDrop(DragDropOp); } return FReply::Unhandled(); }) .OnAttributeTypeChanged_Lambda([this, Item](TNonNullPtr<const UScriptStruct> InNewAttributeType) { // The double call to RemoveAttributeFromSet here is intentional. // If the attribute is bound then the first removal unbinds it. // The second removal will remove the unbound attribute. // TODO: This API is poor and needs changing to be clearer. if (!Item->SetName.IsNone()) { SetBinding->RemoveAttributeFromSet(Item->Attribute); } SetBinding->RemoveAttributeFromSet(Item->Attribute); // TODO: Will be removing FAnimationAttributeIdentifier here in favour of just (AttributeName, AttributeType) // So this const cast will go away FAnimationAttributeIdentifier NewIdentifier(Item->Attribute.GetName(), INDEX_NONE, NAME_None, const_cast<UScriptStruct*>(InNewAttributeType.Get())); SetBinding->AddAttributeToSet(NewIdentifier, Item->SetName); })
```

<a id="sym-340882"></a>

## SAttributesList::ListView_OnGenerateRow::__anon6e61bb0d0802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 320 · function

```
TOptional<EItemDropZone> SAttributesList::ListView_OnGenerateRow::__anon6e61bb0d0802(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, FListItemPtr TargetTreeItem)
```

Лямбда AST · строки 320–330

```
319 Захват лямбды — []
321 Объявляет — TOptional<EItemDropZone> ReturnedDropZone;
323 Объявляет — const TSharedPtr<Editor::FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<Editor::FSetDragDropOp>();
324 Если (DragDropOp.IsValid())
326   Записывает в ReturnedDropZone значение EItemDropZone::OntoItem
329 Возвращает ReturnedDropZone
```

<a id="sym-340883"></a>

## SAttributesList::ListView_OnGenerateRow::__anon6e61bb0d0902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 332 · function

```
FReply SAttributesList::ListView_OnGenerateRow::__anon6e61bb0d0902(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, FListItemPtr TargetTreeItem)
```

Лямбда AST · строки 332–350

```
331 Захват лямбды — [this]
333 Объявляет — const TSharedPtr<Editor::FSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<Editor::FSetDragDropOp>();
335 Если (DragDropOp.IsValid())
337   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddAttributeToSet", "Add Attribute to Set"));
338   Вызывает SetBinding->Modify()
341   Если (!DragDropOp->GetDraggedSets().IsEmpty())
343     Вызывает SetBinding->AddAttributeToSet(TargetTreeItem->Attribute, DragDropOp->GetDraggedSets()[0].SetName)
346   Возвращает FReply::Handled()
349 Возвращает FReply::Unhandled()
```

<a id="sym-340884"></a>

## SAttributesList::ListView_OnGenerateRow::__anon6e61bb0d0a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 352 · function

```
SAttributesList::ListView_OnGenerateRow::__anon6e61bb0d0a02(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 352–368

```
351 Захват лямбды — [this]
353 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
355   Объявляет — TArray<FAnimationAttributeIdentifier> SelectedAttributes;
356   Вызывает SelectedAttributes.Reserve(ListView->GetNumItemsSelected())
358   Перебор — for (const FListItemPtr& Selected : ListView->GetSelectedItems())
360     Вызывает SelectedAttributes.Add(Selected->Attribute)
363   Объявляет — const TSharedRef<FAttributeDragDropOp> DragDropOp = FAttributeDragDropOp::New(MoveTemp(SelectedAttributes));
364   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
367 Возвращает FReply::Unhandled()
```

<a id="sym-340885"></a>

## SAttributesList::ListView_OnGenerateRow::__anon6e61bb0d0b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 370 · function

```
SAttributesList::ListView_OnGenerateRow::__anon6e61bb0d0b02(TNonNullPtr<const UScriptStruct> InNewAttributeType)
```

Лямбда AST · строки 370–388

```
369 Захват лямбды — [this, Item]
377 Если (!Item->SetName.IsNone())
379   Вызывает SetBinding->RemoveAttributeFromSet(Item->Attribute)
381 Вызывает SetBinding->RemoveAttributeFromSet(Item->Attribute)
385 Объявляет — FAnimationAttributeIdentifier NewIdentifier(Item->Attribute.GetName(), INDEX_NONE, NAME_None, const_cast<UScriptStruct*>(InNewAttributeType.Get()));
387 Вызывает SetBinding->AddAttributeToSet(NewIdentifier, Item->SetName)
```

<a id="sym-340886"></a>

## SAttributesList::ListView_OnContextMenuOpening

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 391 · function

```
TSharedPtr<SWidget> SAttributesList::ListView_OnContextMenuOpening()
```

AST · строки 391–470

```
393 Объявляет — TArray<FListItemPtr> Selection = ListView->GetSelectedItems();
394 Если (Selection.IsEmpty())
396   Возвращает SNullWidget::NullWidget
399 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
400 Объявляет — FListItemPtr Selected = Selection[0];
402 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RenameAttribute_Label", "Rename"), LOCTEXT("RenameAttribute_Tooltip", "Renames the selected attribute"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Rename"), FUIAction( FExecuteAction::CreateLambda([this, Selected]() { Selected->EditableTextBlock.Pin()->EnterEditingMode(); } ) ))
414 Если (Selected->SetName.IsNone())
416   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveUnboundAttribute_Label", "Remove Attribute"), LOCTEXT("RemoveUnboundAttribute_Tooltip", "Removes the selected attribute"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction( FExecuteAction::CreateLambda([this, Selected]() { const FScopedTransaction Transaction(LOCTEXT("RemoveUnboundAttribute_Label", "Remove Attribute")); SetBinding->Modify(); ensure(SetBinding->RemoveAttributeFromSet(Selected->Attribute)); } ) ))
431 Иначе
433   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UnbindBoundAttribute_Label", "Unbind Attribute"), LOCTEXT("UnbindBoundAttribute_Tooltip", "Unbinds the selected attribute"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Unlink"), FUIAction( FExecuteAction::CreateLambda([this, Selected]() { const FScopedTransaction Transaction(LOCTEXT("UnbindBoundAttribute_Label", "Unbind Attribute")); SetBinding->Modify(); ensure(SetBinding->RemoveAttributeFromSet(Selected->Attribute)); } ) ))
448   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UnbindAndRemoveBoundAttribute_Label", "Unbind and Remove Attribute"), LOCTEXT("UnbindAndRemoveBoundAttribute_Tooltip", "Unbinds and removes the selected attribute"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction( FExecuteAction::CreateLambda([this, Selected]() { const FScopedTransaction Transaction(LOCTEXT("UnbindAndRemoveBoundAttribute_Label", "Unbind and Remove Attribute")); SetBinding->Modify(); // First the attribute is removed from the set it is bound to and placed in the 'None' set. // Attributes in the 'None' set are all the unbound attributes that the user has added to the list of attributes. ensure(SetBinding->RemoveAttributeFromSet(Selected->Attribute)); // Then removing attributes from the 'None' set actually removes them. ensure(SetBinding->RemoveAttributeFromSet(Selected->Attribute)); } ) ))
469 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-340887"></a>

## SAttributesList::ListView_OnContextMenuOpening::__anon6e61bb0d0c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 408 · function

```
SAttributesList::ListView_OnContextMenuOpening::__anon6e61bb0d0c02()
```

Лямбда AST · строки 408–410

```
407 Захват лямбды — [this, Selected]
409 Вызывает Selected->EditableTextBlock.Pin()->EnterEditingMode()
```

<a id="sym-340888"></a>

## SAttributesList::ListView_OnContextMenuOpening::__anon6e61bb0d0d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 422 · function

```
SAttributesList::ListView_OnContextMenuOpening::__anon6e61bb0d0d02()
```

Лямбда AST · строки 422–427

```
421 Захват лямбды — [this, Selected]
423 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveUnboundAttribute_Label", "Remove Attribute"));
424 Вызывает SetBinding->Modify()
426 Вызывает ensure(SetBinding->RemoveAttributeFromSet(Selected->Attribute))
```

<a id="sym-340889"></a>

## SAttributesList::ListView_OnContextMenuOpening::__anon6e61bb0d0e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 439 · function

```
SAttributesList::ListView_OnContextMenuOpening::__anon6e61bb0d0e02()
```

Лямбда AST · строки 439–444

```
438 Захват лямбды — [this, Selected]
440 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UnbindBoundAttribute_Label", "Unbind Attribute"));
441 Вызывает SetBinding->Modify()
443 Вызывает ensure(SetBinding->RemoveAttributeFromSet(Selected->Attribute))
```

<a id="sym-340890"></a>

## SAttributesList::ListView_OnContextMenuOpening::__anon6e61bb0d0f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 454 · function

```
SAttributesList::ListView_OnContextMenuOpening::__anon6e61bb0d0f02()
```

Лямбда AST · строки 454–464

```
453 Захват лямбды — [this, Selected]
455 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UnbindAndRemoveBoundAttribute_Label", "Unbind and Remove Attribute"));
456 Вызывает SetBinding->Modify()
460 Вызывает ensure(SetBinding->RemoveAttributeFromSet(Selected->Attribute))
463 Вызывает ensure(SetBinding->RemoveAttributeFromSet(Selected->Attribute))
```

<a id="sym-340891"></a>

## SAttributesList::RegisterMenus

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 472 · function

```
void SAttributesList::RegisterMenus()
```

AST · строки 472–604

```
474 Если (UToolMenus::Get()->IsMenuRegistered(MenuId_AddAttribute))
476   Завершает вызов без значения
479 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
480 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuId_AddAttribute);
482 Объявляет — UToolMenu* AddCurveMenu = Menu->AddSubMenu(FToolMenuOwner(), "AddCurve", "AddCurve", LOCTEXT("AddCurve", "Add Curve"));
483 Объявляет — UToolMenu* AddAttributeMenu = Menu->AddSubMenu(FToolMenuOwner(), "AddAttribute", "AddAttribute", LOCTEXT("AddAttribute", "Add Attribute"));
486 Объявляет — FToolMenuSection& AttributeWidgetSection = AddAttributeMenu->AddSection("WidgetSection");
488 Вызывает AttributeWidgetSection.AddDynamicEntry( "NewAttribute", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { if (const UAttributesListMenuContext* Context = Section.FindContext<UAttributesListMenuContext>()) { TSharedPtr<SAttributesList> SetBindingWidget = Context->SetBindingWidget.Pin(); ensure(SetBindingWidget); const TWeakObjectPtr<UAbstractSkeletonSetBinding> SetBinding = SetBindingWidget->SetBinding; if (SetBinding.IsValid()) { FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "AddNewAttribute", LOCTEXT("AddNewAttribute_Label", "Add New Attribute"), LOCTEXT("AddNewAttribute_Tooltip", "Adds a new attribute"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(SetBindingWidget.Get(), &SAttributesList::HandleAddNewAttribute)), EUserInterfaceActionType::Button ); Section.AddEntry(Entry); } } }))
516 Вызывает AttributeWidgetSection.AddDynamicEntry( "AttributePicker", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { if (const UAttributesListMenuContext* Context = Section.FindContext<UAttributesListMenuContext>()) { FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); TSharedPtr<SAttributesList> SetBindingWidget = Context->SetBindingWidget.Pin(); ensure(SetBindingWidget); const TWeakObjectPtr<UAbstractSkeletonSetBinding> SetBinding = SetBindingWidget->SetBinding; if (SetBinding.IsValid()) { FToolMenuEntry WidgetEntry = FToolMenuEntry::InitWidget( "AttributePicker", PersonaModule.CreateAttributePicker( SetBinding->GetSkeleton(), FOnAttributesPicked::CreateLambda([SetBinding, WeakSetBindingWidget = Context->SetBindingWidget](const TConstArrayView<FAnimationAttributeIdentifier> InSelectedAttributes) { const FScopedTransaction Transaction(LOCTEXT("AddAttributeToSet", "Add Attribute to Set")); SetBinding->Modify(); for (const FAnimationAttributeIdentifier& Attribute : InSelectedAttributes) { SetBinding->AddAttributeToSet(Attribute, NAME_None); } FSlateApplication::Get().DismissAllMenus(); }), true, false), FText(), true, false, true ); Section.AddEntry(WidgetEntry); } } }))
562 Объявляет — FToolMenuSection& CurveWidgetSection = AddCurveMenu->AddSection("WidgetSection");
564 Вызывает CurveWidgetSection.AddDynamicEntry( "CurvePicker", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { if (const UAttributesListMenuContext* Context = Section.FindContext<UAttributesListMenuContext>()) { FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); TSharedPtr<SAttributesList> SetBindingWidget = Context->SetBindingWidget.Pin(); ensure(SetBindingWidget); const TWeakObjectPtr<UAbstractSkeletonSetBinding> SetBinding = SetBindingWidget->SetBinding; if (SetBinding.IsValid()) { FToolMenuEntry WidgetEntry = FToolMenuEntry::InitWidget( "CurvePicker", PersonaModule.CreateCurvePicker( SetBinding->GetSkeleton(), FOnCurvePicked::CreateLambda([SetBinding, SetBindingWidget = Context->SetBindingWidget](const FName& InCurve) { const FScopedTransaction Transaction(LOCTEXT("AddCurvesToSet", "Add Curve to Set")); SetBinding->Modify(); FAnimationAttributeIdentifier CurveAttrId(InCurve, INDEX_NONE, NAME_None, FFloatAnimationAttribute::StaticStruct()); SetBinding->AddAttributeToSet(CurveAttrId, NAME_None); FSlateApplication::Get().DismissAllMenus(); })), FText(), true, false, true ); Section.AddEntry(WidgetEntry); } } }))
```

<a id="sym-340892"></a>

## SAttributesList::RegisterMenus::__anon6e61bb0d1002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 491 · function

```
SAttributesList::RegisterMenus::__anon6e61bb0d1002(FToolMenuSection& Section)
```

Лямбда AST · строки 491–512

```
490 Захват лямбды — []
492 Если (const UAttributesListMenuContext* Context = Section.FindContext<UAttributesListMenuContext>())
494   Объявляет — TSharedPtr<SAttributesList> SetBindingWidget = Context->SetBindingWidget.Pin();
495   Вызывает ensure(SetBindingWidget)
497   Объявляет — const TWeakObjectPtr<UAbstractSkeletonSetBinding> SetBinding = SetBindingWidget->SetBinding;
499   Если (SetBinding.IsValid())
501     Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "AddNewAttribute", LOCTEXT("AddNewAttribute_Label", "Add New Attribute"), LOCTEXT("AddNewAttribute_Tooltip", "Adds a new attribute"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(SetBindingWidget.Get(), &SAttributesList::HandleAddNewAttribute)), EUserInterfaceActionType::Button );
509     Вызывает Section.AddEntry(Entry)
```

<a id="sym-340893"></a>

## SAttributesList::RegisterMenus::__anon6e61bb0d1102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 519 · function

```
SAttributesList::RegisterMenus::__anon6e61bb0d1102(FToolMenuSection& Section)
```

Лямбда AST · строки 519–558

```
518 Захват лямбды — []
520 Если (const UAttributesListMenuContext* Context = Section.FindContext<UAttributesListMenuContext>())
522   Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
524   Объявляет — TSharedPtr<SAttributesList> SetBindingWidget = Context->SetBindingWidget.Pin();
525   Вызывает ensure(SetBindingWidget)
527   Объявляет — const TWeakObjectPtr<UAbstractSkeletonSetBinding> SetBinding = SetBindingWidget->SetBinding;
529   Если (SetBinding.IsValid())
531     Объявляет — FToolMenuEntry WidgetEntry = FToolMenuEntry::InitWidget( "AttributePicker", PersonaModule.CreateAttributePicker( SetBinding->GetSkeleton(), FOnAttributesPicked::CreateLambda([SetBinding, WeakSetBindingWidget = Context->SetBindingWidget](const TConstArrayView<FAnimationAttributeIdentifier> InSelectedAttributes) { const FScopedTransaction Transaction(LOCTEXT("AddAttributeToSet", "Add Attribute to Set")); SetBinding->Modify(); for (const FAnimationAttributeIdentifier& Attribute : InSelectedAttributes) { SetBinding->AddAttributeToSet(Attribute, NAME_None); } FSlateApplication::Get().DismissAllMenus(); }), true, false), FText(), true, false, true );
555     Вызывает Section.AddEntry(WidgetEntry)
```

<a id="sym-340894"></a>

## SAttributesList::RegisterMenus::__anon6e61bb0d1102::__anon6e61bb0d1202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 536 · function

```
SAttributesList::RegisterMenus::__anon6e61bb0d1102::__anon6e61bb0d1202(const TConstArrayView<FAnimationAttributeIdentifier> InSelectedAttributes)
```

Лямбда AST · строки 536–546

```
535 Захват лямбды — [SetBinding, WeakSetBindingWidget = Context->SetBindingWidget]
537 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddAttributeToSet", "Add Attribute to Set"));
538 Вызывает SetBinding->Modify()
540 Перебор — for (const FAnimationAttributeIdentifier& Attribute : InSelectedAttributes)
542   Вызывает SetBinding->AddAttributeToSet(Attribute, NAME_None)
545 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-340895"></a>

## SAttributesList::RegisterMenus::__anon6e61bb0d1302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 567 · function

```
SAttributesList::RegisterMenus::__anon6e61bb0d1302(FToolMenuSection& Section)
```

Лямбда AST · строки 567–602

```
566 Захват лямбды — []
568 Если (const UAttributesListMenuContext* Context = Section.FindContext<UAttributesListMenuContext>())
570   Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
572   Объявляет — TSharedPtr<SAttributesList> SetBindingWidget = Context->SetBindingWidget.Pin();
573   Вызывает ensure(SetBindingWidget)
575   Объявляет — const TWeakObjectPtr<UAbstractSkeletonSetBinding> SetBinding = SetBindingWidget->SetBinding;
577   Если (SetBinding.IsValid())
579     Объявляет — FToolMenuEntry WidgetEntry = FToolMenuEntry::InitWidget( "CurvePicker", PersonaModule.CreateCurvePicker( SetBinding->GetSkeleton(), FOnCurvePicked::CreateLambda([SetBinding, SetBindingWidget = Context->SetBindingWidget](const FName& InCurve) { const FScopedTransaction Transaction(LOCTEXT("AddCurvesToSet", "Add Curve to Set")); SetBinding->Modify(); FAnimationAttributeIdentifier CurveAttrId(InCurve, INDEX_NONE, NAME_None, FFloatAnimationAttribute::StaticStruct()); SetBinding->AddAttributeToSet(CurveAttrId, NAME_None); FSlateApplication::Get().DismissAllMenus(); })), FText(), true, false, true );
599     Вызывает Section.AddEntry(WidgetEntry)
```

<a id="sym-340896"></a>

## SAttributesList::RegisterMenus::__anon6e61bb0d1302::__anon6e61bb0d1402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 584 · function

```
SAttributesList::RegisterMenus::__anon6e61bb0d1302::__anon6e61bb0d1402(const FName& InCurve)
```

Лямбда AST · строки 584–592

```
583 Захват лямбды — [SetBinding, SetBindingWidget = Context->SetBindingWidget]
585 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddCurvesToSet", "Add Curve to Set"));
586 Вызывает SetBinding->Modify()
588 Объявляет — FAnimationAttributeIdentifier CurveAttrId(InCurve, INDEX_NONE, NAME_None, FFloatAnimationAttribute::StaticStruct());
589 Вызывает SetBinding->AddAttributeToSet(CurveAttrId, NAME_None)
591 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-340897"></a>

## SAttributesList::HandleAddNewAttribute

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 606 · function

```
void SAttributesList::HandleAddNewAttribute()
```

AST · строки 606–621

```
608 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNewAttribute", "Add New Attribute"));
610 Объявляет — int32_t Suffix = 0;
611 Объявляет — FName NewAttributeName = "NewAttribute0";
612 Цикл с условием — while (SetBinding->ContainsAttribute(NewAttributeName))
614   Операция — ++Suffix
615   Записывает в NewAttributeName значение FName(FString::Format(TEXT("NewAttribute{0}"), { Suffix }))
618 Вызывает SetBinding->AddAttributeToSet(FAnimationAttributeIdentifier(NewAttributeName, INDEX_NONE, NAME_None, FFloatAnimationAttribute::StaticStruct()), NAME_None)
620 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-340898"></a>

## SAttributesList::HandleBindingsChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 623 · function

```
void SAttributesList::HandleBindingsChanged()
```

Выполняет присваивание bListDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 623–626

```
625 Записывает в bListDirty значение true
```

<a id="sym-340899"></a>

## SAttributesList::CreateAddAttributeWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.cpp, строка 628 · function

```
TSharedRef<SWidget> SAttributesList::CreateAddAttributeWidget()
```

AST · строки 628–637

```
630 Объявляет — UAttributesListMenuContext* ListContext = NewObject<UAttributesListMenuContext>();
631 Записывает в ListContext->SetBindingWidget значение SharedThis(this)
633 Объявляет — FToolMenuContext MenuContext;
634 Вызывает MenuContext.AddObject(ListContext)
636 Возвращает UToolMenus::Get()->GenerateWidget(MenuId_AddAttribute, MenuContext)
```

<a id="sym-340900"></a>

## UE::UAF::Editor::SAttributesList::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.h, строка 22 · function

```
UE::UAF::Editor::SAttributesList::SLATE_BEGIN_ARGS(SAttributesList)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-340901"></a>

## UE::UAF::Editor::SAttributesList::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.h, строка 23 · prototype

```
UE::UAF::Editor::SAttributesList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-340902"></a>

## UE::UAF::Editor::SAttributesList::SetSetBinding

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.h, строка 27 · prototype

```
void UE::UAF::Editor::SAttributesList::SetSetBinding(TWeakObjectPtr<UAbstractSkeletonSetBinding> InSetBinding)
```

[Разбор связанной реализации](symbols-0341.md#sym-340864)

<a id="sym-340903"></a>

## UE::UAF::Editor::SAttributesList::FListItem::FListItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.h, строка 32 · prototype

```
UE::UAF::Editor::SAttributesList::FListItem::FListItem(const FName InSetName,const FAnimationAttributeIdentifier & InAttribute)
```

[Разбор связанной реализации](symbols-0341.md#sym-340880)

<a id="sym-340904"></a>

## UE::UAF::Editor::SAttributesList::Tick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.h, строка 43 · prototype

```
void UE::UAF::Editor::SAttributesList::Tick(const FGeometry & AllocatedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0341.md#sym-340868)

Комментарий исходника

```
SCompoundWidget
```

<a id="sym-340905"></a>

## UE::UAF::Editor::SAttributesList::PostUndo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.h, строка 46 · prototype

```
void UE::UAF::Editor::SAttributesList::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0341.md#sym-340869)

Комментарий исходника

```
FSelfRegisteringEditorUndoClient interface
```

<a id="sym-340906"></a>

## UE::UAF::Editor::SAttributesList::PostRedo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.h, строка 47 · prototype

```
void UE::UAF::Editor::SAttributesList::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0341.md#sym-340870)

<a id="sym-340907"></a>

## UE::UAF::Editor::SAttributesList::RepopulateListData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.h, строка 49 · prototype

```
void UE::UAF::Editor::SAttributesList::RepopulateListData()
```

[Разбор связанной реализации](symbols-0341.md#sym-340871)

<a id="sym-340908"></a>

## UE::UAF::Editor::SAttributesList::RegisterMenus

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.h, строка 51 · prototype

```
void UE::UAF::Editor::SAttributesList::RegisterMenus()
```

[Разбор связанной реализации](symbols-0341.md#sym-340891)

<a id="sym-340909"></a>

## UE::UAF::Editor::SAttributesList::HandleAddNewAttribute

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.h, строка 53 · prototype

```
void UE::UAF::Editor::SAttributesList::HandleAddNewAttribute()
```

[Разбор связанной реализации](symbols-0341.md#sym-340897)

<a id="sym-340910"></a>

## UE::UAF::Editor::SAttributesList::HandleBindingsChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.h, строка 56 · prototype

```
void UE::UAF::Editor::SAttributesList::HandleBindingsChanged()
```

[Разбор связанной реализации](symbols-0341.md#sym-340898)

Комментарий исходника

```
Called when the bindings inside the set binding asset we're editing have been modified
```

<a id="sym-340911"></a>

## UE::UAF::Editor::SAttributesList::ListView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.h, строка 58 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::SAttributesList::ListView_OnGenerateRow(FListItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0341.md#sym-340881)

<a id="sym-340912"></a>

## UE::UAF::Editor::SAttributesList::ListView_OnContextMenuOpening

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.h, строка 60 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::SAttributesList::ListView_OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0341.md#sym-340886)

<a id="sym-340913"></a>

## UE::UAF::Editor::SAttributesList::CreateAddAttributeWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SAttributesList.h, строка 62 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::SAttributesList::CreateAddAttributeWidget()
```

[Разбор связанной реализации](symbols-0341.md#sym-340899)

<a id="sym-340914"></a>

## UE::UAF::Editor::SSetBinding::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 22 · function

```
void UE::UAF::Editor::SSetBinding::Construct(const FArguments & InArgs,TWeakObjectPtr<UAbstractSkeletonSetBinding> InSetBinding)
```

AST · строки 22–123

```
24 Записывает в SetBinding значение InSetBinding
26 Если (SetBinding.IsValid())
28   Записывает в OnBindingsChangedHandle значение SetBinding->RegisterOnBindingsChanged(FSimpleMulticastDelegate::FDelegate::CreateSP(this, &SSetBinding::HandleBindingsChanged))
31 Операция — ChildSlot [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { if (!SetBinding.IsValid()) { return 0; } if (!SetBinding->GetSetCollection()) { return 1; } return 2; }) + SWidgetSwitcher::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(LOCTEXT("NoSetBindingSelected", "No Set Binding Selected")) ] ] ] + SWidgetSwitcher::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(LOCTEXT("NoSetCollectionSelected", "No Set Collection Selected")) ] ] ] + SWidgetSwitcher::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(1.0f, 1.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(1.0f, 1.0f)) [ SAssignNew(SearchBox, SSearchBox) .SelectAllTextWhenFocused(true) .OnTextChanged_Lambda([](const FText& InText) { /* TODO: Implement */ }) .HintText(LOCTEXT("SearchBox_Hint", "Search Sets...")) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(FMargin(1.0f, 1.0f)) [ SAssignNew(TreeView, STreeView<TSharedPtr<ITreeItem>>) .SelectionMode(ESelectionMode::Multi) .HighlightParentNodesForSelection(true) .TreeItemsSource(&RootItems) .OnGenerateRow(this, &SSetBinding::TreeView_OnGenerateRow) .OnGetChildren(this, &SSetBinding::TreeView_OnGetChildren) .OnContextMenuOpening(this, &SSetBinding::TreeView_OnContextMenuOpening) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(FName("SetHierarchy")) .FillWidth(0.5f) .DefaultLabel(LOCTEXT("TreeView_Header", "Set Bindings")) ) ] ] ]
120 Вызывает RepopulateTreeData()
121 Вызывает ExpandAllTreeItems()
122 Вызывает BindCommands()
```

<a id="sym-340915"></a>

## UE::UAF::Editor::SSetBinding::Construct::__anone58329510102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 35 · function

```
UE::UAF::Editor::SSetBinding::Construct::__anone58329510102()
```

Лямбда AST · строки 35–47

```
34 Захват лямбды — [this]
36 Если (!SetBinding.IsValid())
38   Возвращает 0
41 Если (!SetBinding->GetSetCollection())
43   Возвращает 1
46 Возвращает 2
```

<a id="sym-340916"></a>

## UE::UAF::Editor::SSetBinding::Construct::__anone58329510202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 94 · function

```
UE::UAF::Editor::SSetBinding::Construct::__anone58329510202(const FText& InText)
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — []
94 Пустое тело функции.
```

<a id="sym-340917"></a>

## UE::UAF::Editor::SSetBinding::Tick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 125 · function

```
void UE::UAF::Editor::SSetBinding::Tick(const FGeometry & AllocatedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 125–132

```
127 Если (bTreeDirty)
129   Вызывает RepopulateTreeData()
130   Записывает в bTreeDirty значение false
```

<a id="sym-340918"></a>

## UE::UAF::Editor::SSetBinding::OnKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 134 · function

```
FReply UE::UAF::Editor::SSetBinding::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 134–142

```
136 Если (CommandList->ProcessCommandBindings(InKeyEvent))
138   Возвращает FReply::Handled()
141 Возвращает FReply::Unhandled()
```

<a id="sym-340919"></a>

## UE::UAF::Editor::SSetBinding::TreeView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 144 · function

```
TSharedRef<ITableRow> UE::UAF::Editor::SSetBinding::TreeView_OnGenerateRow(TSharedPtr<ITreeItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат InItem->GenerateRow с аргументами OwnerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает InItem->GenerateRow(OwnerTable)
```

<a id="sym-340920"></a>

## UE::UAF::Editor::SSetBinding::TreeView_OnGetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 149 · function

```
void UE::UAF::Editor::SSetBinding::TreeView_OnGetChildren(TSharedPtr<ITreeItem> InItem,TArray<TSharedPtr<ITreeItem>> & OutChildren)
```

Передаёт управление InItem->GetChildren с аргументами OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает InItem->GetChildren(OutChildren)
```

<a id="sym-340921"></a>

## UE::UAF::Editor::SSetBinding::TreeView_OnContextMenuOpening

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 154 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::SSetBinding::TreeView_OnContextMenuOpening()
```

AST · строки 154–163

```
156 Объявляет — const Editor::FSetBindingEditorCommands& Commands = Editor::FSetBindingEditorCommands::Get();
158 Объявляет — FMenuBuilder MenuBuilder(true, CommandList.ToSharedRef());
160 Вызывает MenuBuilder.AddMenuEntry(Commands.UnbindSelection)
162 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-340922"></a>

## UE::UAF::Editor::SSetBinding::CanUnbindSelection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 165 · function

```
bool UE::UAF::Editor::SSetBinding::CanUnbindSelection() const
```

AST · строки 165–186

```
167 Объявляет — TArray<TSharedPtr<ITreeItem>> Selection = TreeView->GetSelectedItems();
169 Перебор — for (const TSharedPtr<ITreeItem>& Selected : Selection)
171   Если (Selected->GetType() == FTreeItem_Bone::StaticGetType() || Selected->GetType() == FTreeItem_Attribute::StaticGetType())
173     Возвращает true
175   Иначе
177     Объявляет — TSharedPtr<FTreeItem_Set> SetItem = StaticCastSharedPtr<FTreeItem_Set>(Selected);
178     Если (!SetItem->Children.IsEmpty())
180       Возвращает true
185 Возвращает false
```

<a id="sym-340923"></a>

## UE::UAF::Editor::SSetBinding::HandleUnbindSelection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 188 · function

```
void UE::UAF::Editor::SSetBinding::HandleUnbindSelection()
```

AST · строки 188–221

```
190 Если (SetBinding.IsValid())
192   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UnbindSelection", "Unbind Selection"));
194   Объявляет — TArray<TSharedPtr<ITreeItem>> Selection = TreeView->GetSelectedItems();
197   Перебор — for (const TSharedPtr<ITreeItem>& Selected : Selection)
199     Если (Selected->GetType() == FTreeItem_Bone::StaticGetType())
201       Объявляет — TSharedPtr<FTreeItem_Bone> BoneItem = StaticCastSharedPtr<FTreeItem_Bone>(Selected);
202       Вызывает SetBinding->RemoveBoneFromSet(BoneItem->Binding.BoneName)
204     Иначе
204       Если (Selected->GetType() == FTreeItem_Attribute::StaticGetType())
206         Объявляет — TSharedPtr<FTreeItem_Attribute> AttributeItem = StaticCastSharedPtr<FTreeItem_Attribute>(Selected);
207         Вызывает SetBinding->RemoveAttributeFromSet(AttributeItem->Binding.Attribute)
212   Перебор — for (const TSharedPtr<ITreeItem>& Selected : Selection)
214     Если (Selected->GetType() == FTreeItem_Set::StaticGetType())
216       Объявляет — TSharedPtr<FTreeItem_Set> SetItem = StaticCastSharedPtr<FTreeItem_Set>(Selected);
217       Вызывает SetBinding->RemoveAllFromSet(SetItem->Set.SetName)
```

<a id="sym-340924"></a>

## UE::UAF::Editor::SSetBinding::PostUndo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 223 · function

```
void UE::UAF::Editor::SSetBinding::PostUndo(bool bSuccess)
```

Передаёт управление RepopulateTreeData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает RepopulateTreeData()
```

<a id="sym-340925"></a>

## UE::UAF::Editor::SSetBinding::PostRedo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 228 · function

```
void UE::UAF::Editor::SSetBinding::PostRedo(bool bSuccess)
```

Передаёт управление RepopulateTreeData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает RepopulateTreeData()
```

<a id="sym-340926"></a>

## UE::UAF::Editor::SSetBinding::SetSetBinding

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 233 · function

```
void UE::UAF::Editor::SSetBinding::SetSetBinding(TWeakObjectPtr<UAbstractSkeletonSetBinding> InSetBinding)
```

AST · строки 233–248

```
235 Если (SetBinding.IsValid())
237   Вызывает SetBinding->UnregisterOnBindingsChanged(OnBindingsChangedHandle)
240 Записывает в SetBinding значение InSetBinding
242 Если (SetBinding.IsValid())
244   Записывает в OnBindingsChangedHandle значение SetBinding->RegisterOnBindingsChanged(FSimpleMulticastDelegate::FDelegate::CreateSP(this, &SSetBinding::HandleBindingsChanged))
247 Вызывает RepopulateTreeData()
```

<a id="sym-340927"></a>

## UE::UAF::Editor::SSetBinding::RepopulateTreeData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 250 · function

```
void UE::UAF::Editor::SSetBinding::RepopulateTreeData()
```

AST · строки 250–358

```
254 Объявляет — TSet<FName> ClosedSetCollections;
256 Перебор — for (TSharedPtr<ITreeItem> TreeItem : GetAllTreeItems())
258   Если (TreeItem->GetType() == FTreeItem_Set::StaticGetType() && !TreeView->IsItemExpanded(TreeItem))
260     Объявляет — TSharedPtr<FTreeItem_Set> SetTreeItem = StaticCastSharedPtr<FTreeItem_Set>(TreeItem);
261     Вызывает ClosedSetCollections.Add(SetTreeItem->Set.SetName)
267 Вызывает RootItems.Reset()
269 Объявляет — int32 SetIndex = 0;
271 Если (SetBinding.IsValid())
273   Объявляет — TMap<FName, TSharedPtr<FTreeItem_Set>> TreeItemMap;
275   Если (SetBinding->GetSetCollection())
277     Перебор — for (const FAbstractSkeletonSet& Set : SetBinding->GetSetCollection()->GetSetHierarchy())
279       Объявляет — TSharedPtr<FTreeItem_Set> SetItem = MakeShared<FTreeItem_Set>(*this, Set, false, SetIndex++);
281       Если (Set.ParentSetName == NAME_None)
283         Вызывает RootItems.Add(SetItem)
285       Иначе
287         Вызывает ensure(TreeItemMap.Contains(Set.ParentSetName))
289         Объявляет — TSharedPtr<FTreeItem_Set> ParentItem = TreeItemMap[Set.ParentSetName];
290         Вызывает ParentItem->Children.Add(SetItem)
293       Вызывает TreeItemMap.Add(Set.SetName, SetItem)
297   Объявляет — const USkeleton* Skeleton = SetBinding->GetSkeleton();
298   Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
300   Перебор — for (const FAbstractSkeleton_BoneBinding& Binding : SetBinding->GetBoneBindings())
302     Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(Binding.BoneName);
303     Вызывает check(RefSkeleton.IsValidIndex(BoneIndex))
305     Объявляет — TSharedPtr<FTreeItem_Bone> BindingItem = MakeShared<FTreeItem_Bone>(*this, Binding, BoneIndex);
307     Если (TreeItemMap.Contains(Binding.SetName))
309       Объявляет — TSharedPtr<FTreeItem_Set> SetItem = TreeItemMap[Binding.SetName];
310       Вызывает SetItem->Children.Insert(BindingItem, 0)
312     Иначе
319       Объявляет — TSharedPtr<FTreeItem_Set> DeletedSet = MakeShared<FTreeItem_Set>(*this, FAbstractSkeletonSet(Binding.SetName, NAME_None), true, SetIndex++);
320       Вызывает DeletedSet->Children.Insert(BindingItem, 0)
322       Вызывает TreeItemMap.Add(Binding.SetName, DeletedSet)
323       Вызывает RootItems.Add(DeletedSet)
327   Перебор — for (const FAbstractSkeleton_AttributeBinding& Binding : SetBinding->GetAttributeBindings())
329     Объявляет — TSharedPtr<FTreeItem_Attribute> BindingItem = MakeShared<FTreeItem_Attribute>(*this, Binding);
331     Если (TreeItemMap.Contains(Binding.SetName))
333       Объявляет — TSharedPtr<FTreeItem_Set> SetItem = TreeItemMap[Binding.SetName];
334       Вызывает SetItem->Children.Insert(BindingItem, 0)
339 Перебор — for (TSharedPtr<ITreeItem> RootItem : RootItems)
341   Вызывает RootItem->SortChildren()
344 Вызывает TreeView->RebuildList()
348 Перебор — for (TSharedPtr<ITreeItem> TreeItem : GetAllTreeItems())
350   Если (TreeItem->GetType() == FTreeItem_Set::StaticGetType())
352     Объявляет — const TSharedPtr<FTreeItem_Set> SetTreeItem = StaticCastSharedPtr<FTreeItem_Set>(TreeItem);
353     Объявляет — const bool bShouldExpand = !ClosedSetCollections.Contains(SetTreeItem->Set.SetName);
354     Вызывает TreeView->SetItemExpansion(TreeItem, bShouldExpand)
```

<a id="sym-340928"></a>

## UE::UAF::Editor::SSetBinding::HandleBindingsChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 360 · function

```
void UE::UAF::Editor::SSetBinding::HandleBindingsChanged()
```

Выполняет присваивание bTreeDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 360–363

```
362 Записывает в bTreeDirty значение true
```

<a id="sym-340929"></a>

## UE::UAF::Editor::SSetBinding::ExpandAllTreeItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 365 · function

```
void UE::UAF::Editor::SSetBinding::ExpandAllTreeItems()
```

AST · строки 365–371

```
367 Перебор — for (TSharedPtr<ITreeItem> TreeItem : GetAllTreeItems())
369   Вызывает TreeView->SetItemExpansion(TreeItem, true)
```

<a id="sym-340930"></a>

## UE::UAF::Editor::SSetBinding::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 373 · function

```
void UE::UAF::Editor::SSetBinding::BindCommands()
```

AST · строки 373–382

```
375 Записывает в CommandList значение MakeShareable(new FUICommandList)
377 Объявляет — const Editor::FSetBindingEditorCommands& Commands = Editor::FSetBindingEditorCommands::Get();
379 Вызывает CommandList->MapAction(Commands.UnbindSelection, FExecuteAction::CreateSP(this, &SSetBinding::HandleUnbindSelection), FCanExecuteAction::CreateSP(this, &SSetBinding::CanUnbindSelection))
```

<a id="sym-340931"></a>

## UE::UAF::Editor::SSetBinding::GetAllTreeItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 384 · function

```
TArray<TSharedPtr<SSetBinding::ITreeItem>> UE::UAF::Editor::SSetBinding::GetAllTreeItems()
```

AST · строки 384–395

```
386 Объявляет — TArray<TSharedPtr<ITreeItem>> AllItems;
387 Вызывает AllItems.Append(RootItems)
389 Цикл — for (int32 Index = 0; Index < AllItems.Num(); ++Index)
391   Вызывает AllItems[Index]->GetChildren(AllItems)
394 Возвращает AllItems
```

<a id="sym-340932"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Set::GetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 397 · function

```
void UE::UAF::Editor::SSetBinding::FTreeItem_Set::GetChildren(TArray<TSharedPtr<ITreeItem>> & OutChildren)
```

Передаёт управление OutChildren.Append с аргументами Children. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 397–400

```
399 Вызывает OutChildren.Append(Children)
```

<a id="sym-340933"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Set::GenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 402 · function

```
TSharedRef<ITableRow> UE::UAF::Editor::SSetBinding::FTreeItem_Set::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable)
```

Границы Ctags · строки 402–521

```
404 Если (bIsDeletedSet)
406   Возвращает SNew(STableRow<TSharedPtr<ITreeItem>>, OwnerTable) .ToolTipText(LOCTEXT("OrphanSetLabel", "This set no longer exists in the Set Collection and will not be used. Attributes bound to this set should be removed or the set should be recreated.")) .Style(FAppStyle::Get(), "TableView.AlternatingRow") .ShowWires(true) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(3.0f)) [ SNew(SImage) .ColorAndOpacity(EStyleColor::Error) .Image(FAppStyle::Get().GetBrush("ClassIcon.GroupActor")) ] + SHorizontalBox::Slot() .FillWidth(1.0) .AutoWidth() .Padding(3.0f) [ SNew(STextBlock) .ColorAndOpacity(EStyleColor::Error) .Text(FText::FromName(Set.SetName)) ] ]
432 Возвращает SNew(STableRow<TSharedPtr<ITreeItem>>, OwnerTable) .Style(FAppStyle::Get(), "TableView.AlternatingRow") .OnDragDetected_Lambda([this](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { if (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton)) { const TSharedRef<Editor::FSetDragDropOp> DragDropOp = Editor::FSetDragDropOp::New({ Set }); return FReply::Handled().BeginDragDrop(DragDropOp); } return FReply::Unhandled(); }) .OnCanAcceptDrop_Lambda([](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<ITreeItem> TargetItem) -> TOptional<EItemDropZone> { using namespace UE::UAF; TOptional<EItemDropZone> ReturnedDropZone; if (const TSharedPtr<FSkeletonTreeDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSkeletonTreeDragDropOp>()) { ReturnedDropZone = EItemDropZone::OntoItem; } if (const TSharedPtr<FAttributeDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FAttributeDragDropOp>()) { ReturnedDropZone = EItemDropZone::OntoItem; } return ReturnedDropZone; }) .OnAcceptDrop_Lambda([this](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<ITreeItem> TargetTreeItem) -> FReply { if (const TSharedPtr<FSkeletonTreeDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSkeletonTreeDragDropOp>()) { TSharedPtr<FTreeItem_Set> TargetSetTreeItem = StaticCastSharedPtr<FTreeItem_Set>(TargetTreeItem); if (SetBindingWidget.SetBinding.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("BindAttributeToSet", "Bind Attribute to Set")); for (const TSharedPtr<SSetsSkeletonTree::FTreeItem>& Item : DragDropOp->Items) { SetBindingWidget.SetBinding->RemoveBoneFromSet(Item->BoneName); SetBindingWidget.SetBinding->AddBoneToSet(Item->BoneName, TargetSetTreeItem->Set.SetName); } } return FReply::Handled(); } if (const TSharedPtr<FAttributeDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FAttributeDragDropOp>()) { TSharedPtr<FTreeItem_Set> TargetSetTreeItem = StaticCastSharedPtr<FTreeItem_Set>(TargetTreeItem); if (SetBindingWidget.SetBinding.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("BindAttributeToSet", "Bind Attribute to Set")); for (const FAnimationAttributeIdentifier& Attribute : DragDropOp->Attributes) { SetBindingWidget.SetBinding->RemoveAttributeFromSet(Attribute); SetBindingWidget.SetBinding->AddAttributeToSet(Attribute, TargetSetTreeItem->Set.SetName); } } return FReply::Handled(); } return FReply::Unhandled(); }) .ShowWires(true) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(3.0f)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("ClassIcon.GroupActor")) ] + SHorizontalBox::Slot() .FillWidth(1.0) .AutoWidth() .Padding(3.0f) [ SNew(STextBlock) .Text(FText::FromName(Set.SetName)) ] ]
```

<a id="sym-340934"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Set::GenerateRow::__anone58329510302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 435 · function

```
UE::UAF::Editor::SSetBinding::FTreeItem_Set::GenerateRow::__anone58329510302(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 435–443

```
434 Захват лямбды — [this]
436 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
438   Объявляет — const TSharedRef<Editor::FSetDragDropOp> DragDropOp = Editor::FSetDragDropOp::New({ Set });
439   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
442 Возвращает FReply::Unhandled()
```

<a id="sym-340935"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Set::GenerateRow::__anone58329510402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 445 · function

```
TOptional<EItemDropZone> UE::UAF::Editor::SSetBinding::FTreeItem_Set::GenerateRow::__anone58329510402(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<ITreeItem> TargetItem)
```

Лямбда AST · строки 445–461

```
444 Захват лямбды — []
446 Объявляет — using namespace UE::UAF;
448 Объявляет — TOptional<EItemDropZone> ReturnedDropZone;
450 Если (const TSharedPtr<FSkeletonTreeDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSkeletonTreeDragDropOp>())
452   Записывает в ReturnedDropZone значение EItemDropZone::OntoItem
455 Если (const TSharedPtr<FAttributeDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FAttributeDragDropOp>())
457   Записывает в ReturnedDropZone значение EItemDropZone::OntoItem
460 Возвращает ReturnedDropZone
```

<a id="sym-340936"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Set::GenerateRow::__anone58329510502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 463 · function

```
FReply UE::UAF::Editor::SSetBinding::FTreeItem_Set::GenerateRow::__anone58329510502(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<ITreeItem> TargetTreeItem)
```

Лямбда AST · строки 463–501

```
462 Захват лямбды — [this]
464 Если (const TSharedPtr<FSkeletonTreeDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSkeletonTreeDragDropOp>())
466   Объявляет — TSharedPtr<FTreeItem_Set> TargetSetTreeItem = StaticCastSharedPtr<FTreeItem_Set>(TargetTreeItem);
468   Если (SetBindingWidget.SetBinding.IsValid())
470     Объявляет — const FScopedTransaction Transaction(LOCTEXT("BindAttributeToSet", "Bind Attribute to Set"));
472     Перебор — for (const TSharedPtr<SSetsSkeletonTree::FTreeItem>& Item : DragDropOp->Items)
474       Вызывает SetBindingWidget.SetBinding->RemoveBoneFromSet(Item->BoneName)
475       Вызывает SetBindingWidget.SetBinding->AddBoneToSet(Item->BoneName, TargetSetTreeItem->Set.SetName)
479   Возвращает FReply::Handled()
482 Если (const TSharedPtr<FAttributeDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FAttributeDragDropOp>())
484   Объявляет — TSharedPtr<FTreeItem_Set> TargetSetTreeItem = StaticCastSharedPtr<FTreeItem_Set>(TargetTreeItem);
486   Если (SetBindingWidget.SetBinding.IsValid())
488     Объявляет — const FScopedTransaction Transaction(LOCTEXT("BindAttributeToSet", "Bind Attribute to Set"));
490     Перебор — for (const FAnimationAttributeIdentifier& Attribute : DragDropOp->Attributes)
492       Вызывает SetBindingWidget.SetBinding->RemoveAttributeFromSet(Attribute)
493       Вызывает SetBindingWidget.SetBinding->AddAttributeToSet(Attribute, TargetSetTreeItem->Set.SetName)
497   Возвращает FReply::Handled()
500 Возвращает FReply::Unhandled()
```

<a id="sym-340937"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Bone::GetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 523 · function

```
void UE::UAF::Editor::SSetBinding::FTreeItem_Bone::GetChildren(TArray<TSharedPtr<ITreeItem>> & OutChildren)
```

Границы Ctags · строки 523–526

```
524 Пустое тело функции.
```

<a id="sym-340938"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::GetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 528 · function

```
void UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::GetChildren(TArray<TSharedPtr<ITreeItem>> & OutChildren)
```

Границы Ctags · строки 528–531

```
529 Пустое тело функции.
```

<a id="sym-340939"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Bone::GenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 533 · function

```
TSharedRef<ITableRow> UE::UAF::Editor::SSetBinding::FTreeItem_Bone::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable)
```

Границы Ctags · строки 533–591

```
535 Объявляет — const FSlateBrush* Icon = FAppStyle::Get().GetBrush("SkeletonTree.Bone");
537 Возвращает SNew(STableRow<TSharedPtr<ITreeItem>>, OwnerTable) .Style(FAppStyle::Get(), "TableView.AlternatingRow") .OnCanAcceptDrop_Lambda([](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<ITreeItem> TargetItem) -> TOptional<EItemDropZone> { using namespace UE::UAF; TOptional<EItemDropZone> ReturnedDropZone; const TSharedPtr<FSkeletonTreeDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSkeletonTreeDragDropOp>(); if (DragDropOp.IsValid()) { ReturnedDropZone = EItemDropZone::OntoItem; } return ReturnedDropZone; }) .OnAcceptDrop_Lambda([this](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<ITreeItem> TargetTreeItem) -> FReply { const TSharedPtr<FSkeletonTreeDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSkeletonTreeDragDropOp>(); if (DragDropOp.IsValid() && SetBindingWidget.SetBinding.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("AddAttributeToSet", "Add Attribute to Set")); for (const TSharedPtr<SSetsSkeletonTree::FTreeItem>& Item : DragDropOp->Items) { SetBindingWidget.SetBinding->RemoveBoneFromSet(Item->BoneName); SetBindingWidget.SetBinding->AddBoneToSet(Item->BoneName, Binding.SetName); } return FReply::Handled(); } return FReply::Unhandled(); }) .ShowWires(true) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(3.0f)) [ SNew(SImage) .Image(Icon) .ColorAndOpacity(FLinearColor(FColor(31, 228, 75))) ] + SHorizontalBox::Slot() .FillWidth(1.0) .AutoWidth() .Padding(3.0f) [ SNew(STextBlock) .Text(FText::FromName(Binding.BoneName)) ] ]
```

<a id="sym-340940"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Bone::GenerateRow::__anone58329510602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 540 · function

```
TOptional<EItemDropZone> UE::UAF::Editor::SSetBinding::FTreeItem_Bone::GenerateRow::__anone58329510602(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<ITreeItem> TargetItem)
```

Лямбда AST · строки 540–552

```
539 Захват лямбды — []
541 Объявляет — using namespace UE::UAF;
543 Объявляет — TOptional<EItemDropZone> ReturnedDropZone;
545 Объявляет — const TSharedPtr<FSkeletonTreeDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSkeletonTreeDragDropOp>();
546 Если (DragDropOp.IsValid())
548   Записывает в ReturnedDropZone значение EItemDropZone::OntoItem
551 Возвращает ReturnedDropZone
```

<a id="sym-340941"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Bone::GenerateRow::__anone58329510702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 554 · function

```
FReply UE::UAF::Editor::SSetBinding::FTreeItem_Bone::GenerateRow::__anone58329510702(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<ITreeItem> TargetTreeItem)
```

Лямбда AST · строки 554–569

```
553 Захват лямбды — [this]
555 Объявляет — const TSharedPtr<FSkeletonTreeDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSkeletonTreeDragDropOp>();
556 Если (DragDropOp.IsValid() && SetBindingWidget.SetBinding.IsValid())
558   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddAttributeToSet", "Add Attribute to Set"));
560   Перебор — for (const TSharedPtr<SSetsSkeletonTree::FTreeItem>& Item : DragDropOp->Items)
562     Вызывает SetBindingWidget.SetBinding->RemoveBoneFromSet(Item->BoneName)
563     Вызывает SetBindingWidget.SetBinding->AddBoneToSet(Item->BoneName, Binding.SetName)
566   Возвращает FReply::Handled()
568 Возвращает FReply::Unhandled()
```

<a id="sym-340942"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::GenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 593 · function

```
TSharedRef<ITableRow> UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable)
```

Границы Ctags · строки 593–651

```
595 Объявляет — const FSlateBrush* Icon = FAppStyle::Get().GetBrush("AnimGraph.Attribute.Attributes.Icon");
597 Возвращает SNew(STableRow<TSharedPtr<ITreeItem>>, OwnerTable) .Style(FAppStyle::Get(), "TableView.AlternatingRow") .OnCanAcceptDrop_Lambda([](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<ITreeItem> TargetItem) -> TOptional<EItemDropZone> { using namespace UE::UAF; TOptional<EItemDropZone> ReturnedDropZone; const TSharedPtr<FSkeletonTreeDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSkeletonTreeDragDropOp>(); if (DragDropOp.IsValid()) { ReturnedDropZone = EItemDropZone::OntoItem; } return ReturnedDropZone; }) .OnAcceptDrop_Lambda([this](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<ITreeItem> TargetTreeItem) -> FReply { const TSharedPtr<FSkeletonTreeDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSkeletonTreeDragDropOp>(); if (DragDropOp.IsValid() && SetBindingWidget.SetBinding.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("AddAttributeToSet", "Add Attribute to Set")); for (const TSharedPtr<SSetsSkeletonTree::FTreeItem>& Item : DragDropOp->Items) { SetBindingWidget.SetBinding->RemoveBoneFromSet(Item->BoneName); SetBindingWidget.SetBinding->AddBoneToSet(Item->BoneName, Binding.SetName); } return FReply::Handled(); } return FReply::Unhandled(); }) .ShowWires(true) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(1.0f, 1.0f)) [ SNew(SImage) .Image(Icon) .ColorAndOpacity(FLinearColor(FColor(31, 228, 75))) ] + SHorizontalBox::Slot() .FillWidth(1.0) .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromName(Binding.Attribute.GetName())) ] ]
```

<a id="sym-340943"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::GenerateRow::__anone58329510802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 600 · function

```
TOptional<EItemDropZone> UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::GenerateRow::__anone58329510802(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<ITreeItem> TargetItem)
```

Лямбда AST · строки 600–612

```
599 Захват лямбды — []
601 Объявляет — using namespace UE::UAF;
603 Объявляет — TOptional<EItemDropZone> ReturnedDropZone;
605 Объявляет — const TSharedPtr<FSkeletonTreeDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSkeletonTreeDragDropOp>();
606 Если (DragDropOp.IsValid())
608   Записывает в ReturnedDropZone значение EItemDropZone::OntoItem
611 Возвращает ReturnedDropZone
```

<a id="sym-340944"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::GenerateRow::__anone58329510902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 614 · function

```
FReply UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::GenerateRow::__anone58329510902(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<ITreeItem> TargetTreeItem)
```

Лямбда AST · строки 614–629

```
613 Захват лямбды — [this]
615 Объявляет — const TSharedPtr<FSkeletonTreeDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSkeletonTreeDragDropOp>();
616 Если (DragDropOp.IsValid() && SetBindingWidget.SetBinding.IsValid())
618   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddAttributeToSet", "Add Attribute to Set"));
620   Перебор — for (const TSharedPtr<SSetsSkeletonTree::FTreeItem>& Item : DragDropOp->Items)
622     Вызывает SetBindingWidget.SetBinding->RemoveBoneFromSet(Item->BoneName)
623     Вызывает SetBindingWidget.SetBinding->AddBoneToSet(Item->BoneName, Binding.SetName)
626   Возвращает FReply::Handled()
628 Возвращает FReply::Unhandled()
```

<a id="sym-340945"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Set::SortChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 653 · function

```
void UE::UAF::Editor::SSetBinding::FTreeItem_Set::SortChildren()
```

Границы Ctags · строки 653–694

```
655 Перебор — for (const auto& Child : Children)
657   Вызывает Child->SortChildren()
660 Вызывает Algo::StableSort(Children, [](const TSharedPtr<ITreeItem>& A, TSharedPtr<ITreeItem> B) -> bool { if (A->GetType() != B->GetType()) { return static_cast<uint8>(A->GetType()) < static_cast<uint8>(B->GetType()); } switch (A->GetType()) { case ETreeItem::Set: { TSharedPtr<FTreeItem_Set> SetA = StaticCastSharedPtr<FTreeItem_Set>(A); TSharedPtr<FTreeItem_Set> SetB = StaticCastSharedPtr<FTreeItem_Set>(B); return SetA->SetIndex < SetB->SetIndex; } case ETreeItem::Bone: { TSharedPtr<FTreeItem_Bone> BoneA = StaticCastSharedPtr<FTreeItem_Bone>(A); TSharedPtr<FTreeItem_Bone> BoneB = StaticCastSharedPtr<FTreeItem_Bone>(B); return BoneA->BoneIndex < BoneB->BoneIndex; } case ETreeItem::Attribute: { TSharedPtr<FTreeItem_Attribute> AttributeA = StaticCastSharedPtr<FTreeItem_Attribute>(A); TSharedPtr<FTreeItem_Attribute> AttributeB = StaticCastSharedPtr<FTreeItem_Attribute>(B); return AttributeA->Binding.Attribute.GetName().Compare(AttributeB->Binding.Attribute.GetName()) < 0; } } return false; })
```

<a id="sym-340946"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Set::SortChildren::__anone58329510a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.cpp, строка 661 · function

```
bool UE::UAF::Editor::SSetBinding::FTreeItem_Set::SortChildren::__anone58329510a02(const TSharedPtr<ITreeItem>& A, TSharedPtr<ITreeItem> B)
```

Лямбда AST · строки 661–693

```
660 Захват лямбды — []
662 Если (A->GetType() != B->GetType())
664   Возвращает static_cast<uint8>(A->GetType()) < static_cast<uint8>(B->GetType())
667 Выбор ветви — switch (A->GetType())
669   Ветка ETreeItem::Set
671     Объявляет — TSharedPtr<FTreeItem_Set> SetA = StaticCastSharedPtr<FTreeItem_Set>(A);
672     Объявляет — TSharedPtr<FTreeItem_Set> SetB = StaticCastSharedPtr<FTreeItem_Set>(B);
674     Возвращает SetA->SetIndex < SetB->SetIndex
676   Ветка ETreeItem::Bone
678     Объявляет — TSharedPtr<FTreeItem_Bone> BoneA = StaticCastSharedPtr<FTreeItem_Bone>(A);
679     Объявляет — TSharedPtr<FTreeItem_Bone> BoneB = StaticCastSharedPtr<FTreeItem_Bone>(B);
681     Возвращает BoneA->BoneIndex < BoneB->BoneIndex
683   Ветка ETreeItem::Attribute
685     Объявляет — TSharedPtr<FTreeItem_Attribute> AttributeA = StaticCastSharedPtr<FTreeItem_Attribute>(A);
686     Объявляет — TSharedPtr<FTreeItem_Attribute> AttributeB = StaticCastSharedPtr<FTreeItem_Attribute>(B);
688     Возвращает AttributeA->Binding.Attribute.GetName().Compare(AttributeB->Binding.Attribute.GetName()) < 0
692 Возвращает false
```

<a id="sym-340947"></a>

## UE::UAF::Editor::SSetBinding::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 22 · function

```
UE::UAF::Editor::SSetBinding::SLATE_BEGIN_ARGS(SSetBinding)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-340948"></a>

## UE::UAF::Editor::SSetBinding::ITreeItem::ITreeItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 37 · function

```
UE::UAF::Editor::SSetBinding::ITreeItem::ITreeItem(SSetBinding & InSetBindingWidget)
```

AST · строки 37–40

```
38 Инициализирует — : SetBindingWidget(InSetBindingWidget)
39 Пустое тело функции.
```

<a id="sym-340949"></a>

## UE::UAF::Editor::SSetBinding::ITreeItem::~ITreeItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 42 · prototype

```
UE::UAF::Editor::SSetBinding::ITreeItem::~ITreeItem()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-340950"></a>

## UE::UAF::Editor::SSetBinding::ITreeItem::GetType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 43 · prototype

```
ETreeItem UE::UAF::Editor::SSetBinding::ITreeItem::GetType() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340951"></a>

## UE::UAF::Editor::SSetBinding::ITreeItem::GetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 44 · prototype

```
void UE::UAF::Editor::SSetBinding::ITreeItem::GetChildren(TArray<TSharedPtr<ITreeItem>> & OutChildren)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340952"></a>

## UE::UAF::Editor::SSetBinding::ITreeItem::GenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 45 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::SSetBinding::ITreeItem::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340953"></a>

## UE::UAF::Editor::SSetBinding::ITreeItem::SortChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 46 · prototype

```
void UE::UAF::Editor::SSetBinding::ITreeItem::SortChildren()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-340954"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Set::FTreeItem_Set

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 53 · function

```
UE::UAF::Editor::SSetBinding::FTreeItem_Set::FTreeItem_Set(SSetBinding & InSetBindingWidget,FAbstractSkeletonSet InSet,bool bInIsDeletedSet,int32 InSetIndex)
```

AST · строки 53–59

```
54 Инициализирует — : ITreeItem(InSetBindingWidget) , Set(InSet) , bIsDeletedSet(bInIsDeletedSet) , SetIndex(InSetIndex)
58 Пустое тело функции.
```

<a id="sym-340955"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Set::~FTreeItem_Set

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 61 · prototype

```
UE::UAF::Editor::SSetBinding::FTreeItem_Set::~FTreeItem_Set()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-340956"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Set::StaticGetType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 63 · function

```
ETreeItem UE::UAF::Editor::SSetBinding::FTreeItem_Set::StaticGetType()
```

AST · строки 63–63

```
63 Возвращает ETreeItem::Set
```

<a id="sym-340957"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Set::GetType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 65 · function

```
ETreeItem UE::UAF::Editor::SSetBinding::FTreeItem_Set::GetType() const
```

Возвращает результат StaticGetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает StaticGetType()
```

<a id="sym-340958"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Set::GetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 66 · prototype

```
void UE::UAF::Editor::SSetBinding::FTreeItem_Set::GetChildren(TArray<TSharedPtr<ITreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0341.md#sym-340932)

<a id="sym-340959"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Set::GenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 67 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::SSetBinding::FTreeItem_Set::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0341.md#sym-340933)

<a id="sym-340960"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Set::SortChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 68 · prototype

```
void UE::UAF::Editor::SSetBinding::FTreeItem_Set::SortChildren()
```

[Разбор связанной реализации](symbols-0341.md#sym-340945)

<a id="sym-340961"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Bone::FTreeItem_Bone

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 78 · function

```
UE::UAF::Editor::SSetBinding::FTreeItem_Bone::FTreeItem_Bone(SSetBinding & InSetBindingWidget,FAbstractSkeleton_BoneBinding InBinding,int32 InBoneIndex)
```

AST · строки 78–83

```
79 Инициализирует — : ITreeItem(InSetBindingWidget) , Binding(InBinding) , BoneIndex(InBoneIndex)
82 Пустое тело функции.
```

<a id="sym-340962"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Bone::~FTreeItem_Bone

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 85 · prototype

```
UE::UAF::Editor::SSetBinding::FTreeItem_Bone::~FTreeItem_Bone()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-340963"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Bone::StaticGetType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 87 · function

```
ETreeItem UE::UAF::Editor::SSetBinding::FTreeItem_Bone::StaticGetType()
```

AST · строки 87–87

```
87 Возвращает ETreeItem::Bone
```

<a id="sym-340964"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Bone::GetType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 89 · function

```
ETreeItem UE::UAF::Editor::SSetBinding::FTreeItem_Bone::GetType() const
```

Возвращает результат StaticGetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает StaticGetType()
```

<a id="sym-340965"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Bone::GetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 90 · prototype

```
void UE::UAF::Editor::SSetBinding::FTreeItem_Bone::GetChildren(TArray<TSharedPtr<ITreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0341.md#sym-340937)

<a id="sym-340966"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Bone::GenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 91 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::SSetBinding::FTreeItem_Bone::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0341.md#sym-340939)

<a id="sym-340967"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Bone::SortChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 92 · function

```
void UE::UAF::Editor::SSetBinding::FTreeItem_Bone::SortChildren()
```

Границы Ctags · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-340968"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::FTreeItem_Attribute

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 100 · function

```
UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::FTreeItem_Attribute(SSetBinding & InSetBindingWidget,FAbstractSkeleton_AttributeBinding InBinding)
```

AST · строки 100–104

```
101 Инициализирует — : ITreeItem(InSetBindingWidget) , Binding(InBinding)
103 Пустое тело функции.
```

<a id="sym-340969"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::~FTreeItem_Attribute

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 106 · prototype

```
UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::~FTreeItem_Attribute()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-340970"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::StaticGetType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 108 · function

```
ETreeItem UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::StaticGetType()
```

AST · строки 108–108

```
108 Возвращает ETreeItem::Attribute
```

<a id="sym-340971"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::GetType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 110 · function

```
ETreeItem UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::GetType() const
```

Возвращает результат StaticGetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает StaticGetType()
```

<a id="sym-340972"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::GetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 111 · prototype

```
void UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::GetChildren(TArray<TSharedPtr<ITreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0341.md#sym-340938)

<a id="sym-340973"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::GenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 112 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0341.md#sym-340942)

<a id="sym-340974"></a>

## UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::SortChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 113 · function

```
void UE::UAF::Editor::SSetBinding::FTreeItem_Attribute::SortChildren()
```

Границы Ctags · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-340975"></a>

## UE::UAF::Editor::SSetBinding::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 118 · prototype

```
void UE::UAF::Editor::SSetBinding::Construct(const FArguments & InArgs,TWeakObjectPtr<UAbstractSkeletonSetBinding> InSetBinding)
```

[Разбор связанной реализации](symbols-0341.md#sym-340914)

<a id="sym-340976"></a>

## UE::UAF::Editor::SSetBinding::SetSetBinding

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 120 · prototype

```
void UE::UAF::Editor::SSetBinding::SetSetBinding(TWeakObjectPtr<UAbstractSkeletonSetBinding> InSetBinding)
```

[Разбор связанной реализации](symbols-0341.md#sym-340926)

<a id="sym-340977"></a>

## UE::UAF::Editor::SSetBinding::Tick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 124 · prototype

```
void UE::UAF::Editor::SSetBinding::Tick(const FGeometry & AllocatedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0341.md#sym-340917)

Комментарий исходника

```
SCompoundWidget
```

<a id="sym-340978"></a>

## UE::UAF::Editor::SSetBinding::OnKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 125 · prototype

```
FReply UE::UAF::Editor::SSetBinding::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0341.md#sym-340918)

<a id="sym-340979"></a>

## UE::UAF::Editor::SSetBinding::PostUndo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 128 · prototype

```
void UE::UAF::Editor::SSetBinding::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0341.md#sym-340924)

Комментарий исходника

```
FSelfRegisteringEditorUndoClient interface
```

<a id="sym-340980"></a>

## UE::UAF::Editor::SSetBinding::PostRedo

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 129 · prototype

```
void UE::UAF::Editor::SSetBinding::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0341.md#sym-340925)

<a id="sym-340981"></a>

## UE::UAF::Editor::SSetBinding::RepopulateTreeData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 131 · prototype

```
void UE::UAF::Editor::SSetBinding::RepopulateTreeData()
```

[Разбор связанной реализации](symbols-0341.md#sym-340927)

<a id="sym-340982"></a>

## UE::UAF::Editor::SSetBinding::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 133 · prototype

```
void UE::UAF::Editor::SSetBinding::BindCommands()
```

[Разбор связанной реализации](symbols-0341.md#sym-340930)

<a id="sym-340983"></a>

## UE::UAF::Editor::SSetBinding::ExpandAllTreeItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 135 · prototype

```
void UE::UAF::Editor::SSetBinding::ExpandAllTreeItems()
```

[Разбор связанной реализации](symbols-0341.md#sym-340929)

<a id="sym-340984"></a>

## UE::UAF::Editor::SSetBinding::GetAllTreeItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 137 · prototype

```
TArray<TSharedPtr<ITreeItem>> UE::UAF::Editor::SSetBinding::GetAllTreeItems()
```

Реализация для этой записи пока не установлена.

<a id="sym-340985"></a>

## UE::UAF::Editor::SSetBinding::HandleBindingsChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 140 · prototype

```
void UE::UAF::Editor::SSetBinding::HandleBindingsChanged()
```

[Разбор связанной реализации](symbols-0341.md#sym-340928)

Комментарий исходника

```
Called when the bindings inside the set binding asset we're editing have been modified
```

<a id="sym-340986"></a>

## UE::UAF::Editor::SSetBinding::TreeView_OnGenerateRow

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 142 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::SSetBinding::TreeView_OnGenerateRow(TSharedPtr<ITreeItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0341.md#sym-340919)

<a id="sym-340987"></a>

## UE::UAF::Editor::SSetBinding::TreeView_OnGetChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 144 · prototype

```
void UE::UAF::Editor::SSetBinding::TreeView_OnGetChildren(TSharedPtr<ITreeItem> InItem,TArray<TSharedPtr<ITreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0341.md#sym-340920)

<a id="sym-340988"></a>

## UE::UAF::Editor::SSetBinding::TreeView_OnContextMenuOpening

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 146 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::SSetBinding::TreeView_OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0341.md#sym-340921)

<a id="sym-340989"></a>

## UE::UAF::Editor::SSetBinding::CanUnbindSelection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 148 · prototype

```
bool UE::UAF::Editor::SSetBinding::CanUnbindSelection() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340922)

<a id="sym-340990"></a>

## UE::UAF::Editor::SSetBinding::HandleUnbindSelection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetBinding.h, строка 150 · prototype

```
void UE::UAF::Editor::SSetBinding::HandleUnbindSelection()
```

[Разбор связанной реализации](symbols-0341.md#sym-340923)

<a id="sym-340991"></a>

## UE::UAF::Editor::SSetCollection::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollection.cpp, строка 15 · function

```
void UE::UAF::Editor::SSetCollection::Construct(const FArguments & InArgs,TWeakObjectPtr<UAbstractSkeletonSetCollection> InSetCollection)
```

AST · строки 15–61

```
17 Записывает в SetCollection значение InSetCollection
18 Записывает в OnSetsChangedHandle значение SetCollection->RegisterOnSetsChanged(FSimpleMulticastDelegate::FDelegate::CreateSP(this, &SSetCollection::OnSetsChanged))
20 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(1.0f, 1.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(1.0f, 1.0f)) [ SNew(SPositiveActionButton) .OnClicked_Lambda([this]() { TreeView->HandleAddSet(); return FReply::Handled(); }) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddButton_Text", "Add Set")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(1.0f, 1.0f)) [ SAssignNew(SearchBox, SSearchBox) .SelectAllTextWhenFocused(true) .OnTextChanged_Lambda([this](const FText& InText) { TreeView->SetFilterText(InText); }) .HintText(LOCTEXT("SearchBox_Hint", "Search Sets...")) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(FMargin(1.0f, 1.0f)) [ SAssignNew(TreeView, SSetCollectionTreeView, SetCollection) ] ]
```

<a id="sym-340992"></a>

## UE::UAF::Editor::SSetCollection::Construct::__anon58fc3f820102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollection.cpp, строка 34 · function

```
UE::UAF::Editor::SSetCollection::Construct::__anon58fc3f820102()
```

Лямбда AST · строки 34–37

```
33 Захват лямбды — [this]
35 Вызывает TreeView->HandleAddSet()
36 Возвращает FReply::Handled()
```

<a id="sym-340993"></a>

## UE::UAF::Editor::SSetCollection::Construct::__anon58fc3f820202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollection.cpp, строка 48 · function

```
UE::UAF::Editor::SSetCollection::Construct::__anon58fc3f820202(const FText& InText)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [this]
49 Вызывает TreeView->SetFilterText(InText)
```

<a id="sym-340994"></a>

## UE::UAF::Editor::SSetCollection::~SSetCollection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollection.cpp, строка 63 · function

```
UE::UAF::Editor::SSetCollection::~SSetCollection()
```

Передаёт управление SetCollection->UnregisterOnSetsChanged с аргументами OnSetsChangedHandle. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает SetCollection->UnregisterOnSetsChanged(OnSetsChangedHandle)
```

<a id="sym-340995"></a>

## UE::UAF::Editor::SSetCollection::OnSetsChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollection.cpp, строка 68 · function

```
void UE::UAF::Editor::SSetCollection::OnSetsChanged() const
```

AST · строки 68–72

```
70 Вызывает SearchBox->SetSearchText(FText::GetEmpty())
71 Вызывает TreeView->SetFilterText(FText::GetEmpty())
```

<a id="sym-340996"></a>

## UE::UAF::Editor::SSetCollection::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollection.h, строка 17 · function

```
UE::UAF::Editor::SSetCollection::SLATE_BEGIN_ARGS(SSetCollection)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-340997"></a>

## UE::UAF::Editor::SSetCollection::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollection.h, строка 18 · prototype

```
UE::UAF::Editor::SSetCollection::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-340998"></a>

## UE::UAF::Editor::SSetCollection::OnSetsChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollection.h, строка 23 · prototype

```
void UE::UAF::Editor::SSetCollection::OnSetsChanged() const
```

[Разбор связанной реализации](symbols-0341.md#sym-340995)

<a id="sym-340999"></a>

## UE::UAF::Editor::SSetCollectionTreeView::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 16 · function

```
void UE::UAF::Editor::SSetCollectionTreeView::Construct(const FArguments & InArgs,TWeakObjectPtr<UAbstractSkeletonSetCollection> InSetCollection)
```

AST · строки 16–44

```
18 Записывает в SetCollection значение InSetCollection
19 Записывает в OnSetsChangedHandle значение SetCollection->RegisterOnSetsChanged(FSimpleMulticastDelegate::FDelegate::CreateSP(this, &SSetCollectionTreeView::OnSetsChanged))
21 Объявляет — STreeView<FSetCollectionTreeItemPtr>::FArguments SuperArgs;
22 Вызывает SuperArgs.SelectionMode(ESelectionMode::Multi)
23 Вызывает SuperArgs.HighlightParentNodesForSelection(true)
24 Вызывает SuperArgs.TreeItemsSource(&RootItems)
25 Вызывает SuperArgs.OnGenerateRow(this, &SSetCollectionTreeView::TreeView_OnGenerateRow)
26 Вызывает SuperArgs.OnGetChildren(this, &SSetCollectionTreeView::TreeView_OnGetChildren)
27 Вызывает SuperArgs.OnContextMenuOpening(this, &SSetCollectionTreeView::TreeView_OnContextMenuOpening)
28 Вызывает SuperArgs.OnItemScrolledIntoView(this, &SSetCollectionTreeView::TreeView_OnItemScrolledIntoView)
29 Вызывает SuperArgs.OnMouseButtonDoubleClick(this, &SSetCollectionTreeView::TreeView_OnMouseButtonDoubleClick)
30 Вызывает SuperArgs.HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(FName("SetHierarchy")) .FillWidth(1.0f) .DefaultLabel(LOCTEXT("TreeView_Header", "Set Hierarchy")) )
38 Вызывает STreeView<FSetCollectionTreeItemPtr>::Construct(SuperArgs)
40 Вызывает BindCommands()
43 Записывает в bNeedsRebuilding значение true
```

<a id="sym-341000"></a>

## UE::UAF::Editor::SSetCollectionTreeView::~SSetCollectionTreeView

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/UAF/AbstractSkeleton/Sets/SSetCollectionTreeView.cpp, строка 46 · function

```
UE::UAF::Editor::SSetCollectionTreeView::~SSetCollectionTreeView()
```

Передаёт управление SetCollection->UnregisterOnSetsChanged с аргументами OnSetsChangedHandle. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает SetCollection->UnregisterOnSetsChanged(OnSetsChangedHandle)
```


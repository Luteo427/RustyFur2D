# Записи 990001–991000

[По модулям](README.md) · [Предыдущий том](symbols-0990.md) · [Следующий том](symbols-0992.md)

<a id="sym-990001"></a>

## FTranslationEditor::ImportFromPoFile

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 211 · prototype

```
void FTranslationEditor::ImportFromPoFile(FString FileToImport)
```

[Разбор связанной реализации](symbols-0990.md#sym-989949)

Комментарий исходника

```
Import from the specified .po file into this localization target
```

<a id="sym-990002"></a>

## FTranslationEditor::OpenSearchTab_Execute

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 214 · prototype

```
void FTranslationEditor::OpenSearchTab_Execute()
```

[Разбор связанной реализации](symbols-0990.md#sym-989952)

Комментарий исходника

```
Open the search tab
```

<a id="sym-990003"></a>

## FTranslationEditor::OnFilterTextChanged

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 217 · prototype

```
void FTranslationEditor::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0990.md#sym-989950)

Комментарий исходника

```
Called when the filter text in the SearchBox is changed
```

<a id="sym-990004"></a>

## FTranslationEditor::OnFilterTextCommitted

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 220 · prototype

```
void FTranslationEditor::OnFilterTextCommitted(const FText & InFilterText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0990.md#sym-989951)

Комментарий исходника

```
Called when text is committed to the SearchBox
```

<a id="sym-990005"></a>

## FTranslationEditor::OnGetHistoryButtonClicked

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 223 · prototype

```
FReply FTranslationEditor::OnGetHistoryButtonClicked()
```

[Разбор связанной реализации](symbols-0990.md#sym-989953)

Комментарий исходника

```
Called when the get history button is clicked to retrieve history from source control
```

<a id="sym-990006"></a>

## FTranslationEditorMenu::FillTranslationMenu

Source/Developer/TranslationEditor/Private/TranslationEditorMenu.cpp, строка 13 · function

```
void FTranslationEditorMenu::FillTranslationMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 13–30

```
15 Вызывает MenuBuilder.BeginSection("Font", LOCTEXT("Translation_FontHeading", "Font"))
17 Вызывает MenuBuilder.AddMenuEntry( FTranslationEditorCommands::Get().ChangeSourceFont )
18 Вызывает MenuBuilder.AddMenuEntry( FTranslationEditorCommands::Get().ChangeTranslationTargetFont )
19 Вызывает MenuBuilder.AddMenuEntry( FTranslationEditorCommands::Get().PreviewAllTranslationsInEditor )
20 Вызывает MenuBuilder.AddMenuEntry( FTranslationEditorCommands::Get().ImportLatestFromLocalizationService )
21 Вызывает MenuBuilder.AddMenuEntry( FTranslationEditorCommands::Get().ExportToPortableObjectFormat )
22 Вызывает MenuBuilder.AddMenuEntry( FTranslationEditorCommands::Get().ImportFromPortableObjectFormat )
23 Вызывает MenuBuilder.AddMenuEntry( FTranslationEditorCommands::Get().OpenSearchTab )
24 Если (GetDefault<UEditorExperimentalSettings>()->bEnableTranslationPicker)
26   Вызывает MenuBuilder.AddMenuEntry(FTranslationEditorCommands::Get().OpenTranslationPicker)
29 Вызывает MenuBuilder.EndSection()
```

<a id="sym-990007"></a>

## FTranslationEditorMenu::SetupTranslationEditorMenu

Source/Developer/TranslationEditor/Private/TranslationEditorMenu.cpp, строка 32 · function

```
void FTranslationEditorMenu::SetupTranslationEditorMenu(TSharedPtr<FExtender> Extender,FTranslationEditor & TranslationEditor)
```

AST · строки 32–66

```
36 Операция — struct Local { static void AddSaveMenuOption( FMenuBuilder& MenuBuilder ) { MenuBuilder.AddMenuEntry( FTranslationEditorCommands::Get().SaveTranslations, "SaveTranslations", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.SaveAsset") ); } static void AddTranslationEditorMenu( FMenuBarBuilder& MenuBarBuilder ) { // View MenuBarBuilder.AddPullDownMenu( LOCTEXT("TranslationMenu", "Translation"), LOCTEXT("TranslationMenu_ToolTip", "Open the Translation menu"), FNewMenuDelegate::CreateStatic( &FTranslationEditorMenu::FillTranslationMenu ), "View"); } }
54 Вызывает Extender->AddMenuExtension( "FileLoadAndSave", EExtensionHook::First, TranslationEditor.GetToolkitCommands(), FMenuExtensionDelegate::CreateStatic( &Local::AddSaveMenuOption ) )
60 Вызывает Extender->AddMenuBarExtension( "Edit", EExtensionHook::After, TranslationEditor.GetToolkitCommands(), FMenuBarExtensionDelegate::CreateStatic( &Local::AddTranslationEditorMenu ) )
```

<a id="sym-990008"></a>

## FTranslationEditorMenu::SetupTranslationEditorMenu::Local::AddSaveMenuOption

Source/Developer/TranslationEditor/Private/TranslationEditorMenu.cpp, строка 38 · function

```
void FTranslationEditorMenu::SetupTranslationEditorMenu::Local::AddSaveMenuOption(FMenuBuilder & MenuBuilder)
```

AST · строки 38–41

```
40 Вызывает MenuBuilder.AddMenuEntry( FTranslationEditorCommands::Get().SaveTranslations, "SaveTranslations", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.SaveAsset") )
```

<a id="sym-990009"></a>

## FTranslationEditorMenu::SetupTranslationEditorMenu::Local::AddTranslationEditorMenu

Source/Developer/TranslationEditor/Private/TranslationEditorMenu.cpp, строка 43 · function

```
void FTranslationEditorMenu::SetupTranslationEditorMenu::Local::AddTranslationEditorMenu(FMenuBarBuilder & MenuBarBuilder)
```

AST · строки 43–51

```
46 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("TranslationMenu", "Translation"), LOCTEXT("TranslationMenu_ToolTip", "Open the Translation menu"), FNewMenuDelegate::CreateStatic( &FTranslationEditorMenu::FillTranslationMenu ), "View")
```

<a id="sym-990010"></a>

## FTranslationEditorMenu::SetupTranslationEditorToolbar

Source/Developer/TranslationEditor/Private/TranslationEditorMenu.cpp, строка 68 · function

```
void FTranslationEditorMenu::SetupTranslationEditorToolbar(TSharedPtr<FExtender> Extender,FTranslationEditor & TranslationEditor)
```

AST · строки 68–98

```
70 Операция — struct Local { static void AddToolbarButtons( FToolBarBuilder& ToolbarBuilder ) { ToolbarBuilder.AddToolBarButton( FTranslationEditorCommands::Get().SaveTranslations, "SaveTranslations", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.SaveAsset")); ToolbarBuilder.AddToolBarButton( FTranslationEditorCommands::Get().PreviewAllTranslationsInEditor, "PreviewTranslationsInEditor", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TranslationEditor.PreviewInEditor")); ToolbarBuilder.AddToolBarButton( FTranslationEditorCommands::Get().ImportLatestFromLocalizationService, "ImportLatestFromLocalizationService", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TranslationEditor.ImportLatestFromLocalizationService")); ToolbarBuilder.AddToolBarButton( FTranslationEditorCommands::Get().ExportToPortableObjectFormat, "ExportToPortableObjectFormat", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TranslationEditor.Export")); ToolbarBuilder.AddToolBarButton( FTranslationEditorCommands::Get().ImportFromPortableObjectFormat, "ImportFromPortableObjectFormat", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TranslationEditor.Import")); ToolbarBuilder.AddToolBarButton( FTranslationEditorCommands::Get().OpenSearchTab, "OpenSearchTab", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TranslationEditor.Search")); if (GetDefault<UEditorExperimentalSettings>()->bEnableTranslationPicker) { ToolbarBuilder.AddWidget(SNew(STranslationWidgetPicker)); } } }
93 Вызывает Extender->AddToolBarExtension( "Asset", EExtensionHook::First, TranslationEditor.GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic( &Local::AddToolbarButtons ) )
```

<a id="sym-990011"></a>

## FTranslationEditorMenu::SetupTranslationEditorToolbar::Local::AddToolbarButtons

Source/Developer/TranslationEditor/Private/TranslationEditorMenu.cpp, строка 72 · function

```
void FTranslationEditorMenu::SetupTranslationEditorToolbar::Local::AddToolbarButtons(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 72–90

```
74 Вызывает ToolbarBuilder.AddToolBarButton( FTranslationEditorCommands::Get().SaveTranslations, "SaveTranslations", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.SaveAsset"))
76 Вызывает ToolbarBuilder.AddToolBarButton( FTranslationEditorCommands::Get().PreviewAllTranslationsInEditor, "PreviewTranslationsInEditor", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TranslationEditor.PreviewInEditor"))
78 Вызывает ToolbarBuilder.AddToolBarButton( FTranslationEditorCommands::Get().ImportLatestFromLocalizationService, "ImportLatestFromLocalizationService", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TranslationEditor.ImportLatestFromLocalizationService"))
80 Вызывает ToolbarBuilder.AddToolBarButton( FTranslationEditorCommands::Get().ExportToPortableObjectFormat, "ExportToPortableObjectFormat", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TranslationEditor.Export"))
82 Вызывает ToolbarBuilder.AddToolBarButton( FTranslationEditorCommands::Get().ImportFromPortableObjectFormat, "ImportFromPortableObjectFormat", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TranslationEditor.Import"))
84 Вызывает ToolbarBuilder.AddToolBarButton( FTranslationEditorCommands::Get().OpenSearchTab, "OpenSearchTab", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TranslationEditor.Search"))
86 Если (GetDefault<UEditorExperimentalSettings>()->bEnableTranslationPicker)
88   Вызывает ToolbarBuilder.AddWidget(SNew(STranslationWidgetPicker))
```

<a id="sym-990012"></a>

## FTranslationEditorCommands::RegisterCommands

Source/Developer/TranslationEditor/Private/TranslationEditorMenu.cpp, строка 104 · function

```
void FTranslationEditorCommands::RegisterCommands()
```

AST с фрагментами · строки 104–115

```
106 Вызывает UI_COMMAND( ChangeSourceFont, "Change Source Font", "Change the Font for the Source Lanugage", EUserInterfaceActionType::Button, FInputChord() )
107 Вызывает UI_COMMAND( ChangeTranslationTargetFont, "Change Translation Font", "Change the Translation Target Language Font", EUserInterfaceActionType::Button, FInputChord() )
108 Вызывает UI_COMMAND( SaveTranslations, "Save", "Saves the translations to file", EUserInterfaceActionType::Button, FInputChord() )
109 Вызывает UI_COMMAND( PreviewAllTranslationsInEditor, "Preview in Editor", "Preview All Translations in the Editor UI", EUserInterfaceActionType::Button, FInputChord())
110 Вызывает UI_COMMAND( ImportLatestFromLocalizationService, "Import from Translation Service", "Download and Import Latest Translations From Localization Service. (Localization Service settings can be modified in the Localization Dashboard)", EUserInterfaceActionType::Button, FInputChord())
111 Вызывает UI_COMMAND( ExportToPortableObjectFormat, "Export to .PO", "Export to Portable Object Format", EUserInterfaceActionType::Button, FInputChord() )
112 Вызывает UI_COMMAND( ImportFromPortableObjectFormat, "Import from .PO", "Import from Portable Object Format", EUserInterfaceActionType::Button, FInputChord() )
113 Вызывает UI_COMMAND( OpenSearchTab, "Search", "Search Source and Translation Strings", EUserInterfaceActionType::Button, FInputChord() )
114 Вызывает UI_COMMAND( OpenTranslationPicker, "Translation Picker", "Open the Translation Picker to Modify Editor Translations", EUserInterfaceActionType::Button, FInputChord() )
```

<a id="sym-990013"></a>

## IMPLEMENT_MODULE

Source/Developer/TranslationEditor/Private/TranslationEditorModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FTranslationEditorModule,TranslationEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-990014"></a>

## FTranslationEditorModule::StartupModule

Source/Developer/TranslationEditor/Private/TranslationEditorModule.cpp, строка 22 · function

```
void FTranslationEditorModule::StartupModule()
```

AST · строки 22–34

```
24 Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS
26   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
27   Вызывает MessageLogModule.RegisterLogListing("TranslationEditor", LOCTEXT("TranslationEditorLogLabel", "Translation Editor"))
30 Ветка препроцессора — #if WITH_EDITOR
31   Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
32   Записывает в ToolbarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
```

<a id="sym-990015"></a>

## FTranslationEditorModule::ShutdownModule

Source/Developer/TranslationEditor/Private/TranslationEditorModule.cpp, строка 36 · function

```
void FTranslationEditorModule::ShutdownModule()
```

AST · строки 36–52

```
38 Ветка препроцессора — #if WITH_EDITOR
39   Вызывает MenuExtensibilityManager.Reset()
41 Вызывает TranslationPickerManager::RemoveOverlay()
42 Вызывает TranslationPickerManager::ClosePickerWindow()
44 Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS
46   Объявляет — FMessageLogModule* MessageLogModule = FModuleManager::LoadModulePtr<FMessageLogModule>("MessageLog");
47   Если (MessageLogModule)
49     Вызывает MessageLogModule->UnregisterLogListing("TranslationEditor")
```

<a id="sym-990016"></a>

## FTranslationEditorModule::CreateTranslationEditor

Source/Developer/TranslationEditor/Private/TranslationEditorModule.cpp, строка 55 · function

```
TSharedRef<FTranslationEditor> FTranslationEditorModule::CreateTranslationEditor(const FString & ManifestFile,const FString & NativeArchiveFile,const FString & ArchiveFileToEdit,bool & OutLoadedSuccessfully)
```

AST · строки 55–68

```
57 Объявляет — TSharedRef< FTranslationDataManager > DataManager = MakeShareable( new FTranslationDataManager(ManifestFile, NativeArchiveFile, ArchiveFileToEdit) );
58 Записывает в OutLoadedSuccessfully значение DataManager->GetLoadedSuccessfully()
60 Вызывает GWarn->BeginSlowTask(LOCTEXT("BuildingUserInterface", "Building Translation Editor UI..."), true)
62 Объявляет — TSharedRef< FTranslationEditor > NewTranslationEditor(FTranslationEditor::Create(DataManager, ManifestFile, ArchiveFileToEdit));
63 Вызывает NewTranslationEditor->InitTranslationEditor(EToolkitMode::Standalone, TSharedPtr<IToolkitHost>())
65 Вызывает GWarn->EndSlowTask()
67 Возвращает NewTranslationEditor
```

<a id="sym-990017"></a>

## FTranslationEditorModule::CreateTranslationEditor

Source/Developer/TranslationEditor/Private/TranslationEditorModule.cpp, строка 70 · function

```
TSharedRef<FTranslationEditor> FTranslationEditorModule::CreateTranslationEditor(ULocalizationTarget * const LocalizationTarget,const FString & CultureToEdit,bool & OutLoadedSuccessfully)
```

AST · строки 70–92

```
72 Объявляет — const FString ManifestFile = LocalizationConfigurationScript::GetManifestPath(LocalizationTarget);
73 Объявляет — FString NativeCultureName;
74 Если (LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex))
76   Записывает в NativeCultureName значение LocalizationTarget->Settings.SupportedCulturesStatistics[LocalizationTarget->Settings.NativeCultureIndex].CultureName
78 Объявляет — const FString NativeArchiveFile = NativeCultureName.IsEmpty() ? FString() : LocalizationConfigurationScript::GetArchivePath(LocalizationTarget, NativeCultureName);
79 Объявляет — const FString ArchiveFileToEdit = LocalizationConfigurationScript::GetArchivePath(LocalizationTarget, CultureToEdit);
81 Объявляет — TSharedRef< FTranslationDataManager > DataManager = MakeShareable( new FTranslationDataManager(LocalizationTarget, CultureToEdit) );
82 Записывает в OutLoadedSuccessfully значение DataManager->GetLoadedSuccessfully()
84 Вызывает GWarn->BeginSlowTask(LOCTEXT("BuildingUserInterface", "Building Translation Editor UI..."), true)
86 Объявляет — TSharedRef< FTranslationEditor > NewTranslationEditor(FTranslationEditor::Create(DataManager, LocalizationTarget, CultureToEdit));
87 Вызывает NewTranslationEditor->InitTranslationEditor(EToolkitMode::Standalone, TSharedPtr<IToolkitHost>())
89 Вызывает GWarn->EndSlowTask()
91 Возвращает NewTranslationEditor
```

<a id="sym-990018"></a>

## FTranslationEditorModule::OpenTranslationPicker

Source/Developer/TranslationEditor/Private/TranslationEditorModule.cpp, строка 95 · function

```
void FTranslationEditorModule::OpenTranslationPicker()
```

Передаёт управление ITranslationEditor::OpenTranslationPicker без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает ITranslationEditor::OpenTranslationPicker()
```

<a id="sym-990019"></a>

## FTranslationPickerEditInputProcessor::FTranslationPickerEditInputProcessor

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 59 · function

```
FTranslationPickerEditInputProcessor::FTranslationPickerEditInputProcessor(STranslationPickerEditWindow * InOwner)
```

AST · строки 59–62

```
60 Инициализирует — : Owner(InOwner)
61 Пустое тело функции.
```

<a id="sym-990020"></a>

## FTranslationPickerEditInputProcessor::SetOwner

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 64 · function

```
void FTranslationPickerEditInputProcessor::SetOwner(STranslationPickerEditWindow * InOwner)
```

Выполняет присваивание Owner из InOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в Owner значение InOwner
```

<a id="sym-990021"></a>

## FTranslationPickerEditInputProcessor::~FTranslationPickerEditInputProcessor

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 69 · prototype

```
FTranslationPickerEditInputProcessor::~FTranslationPickerEditInputProcessor()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-990022"></a>

## FTranslationPickerEditInputProcessor::Tick

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 71 · function

```
void FTranslationPickerEditInputProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-990023"></a>

## FTranslationPickerEditInputProcessor::HandleKeyDownEvent

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 75 · function

```
bool FTranslationPickerEditInputProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 75–101

```
77 Если (!Owner)
79   Возвращает false
82 Объявляет — FKey Key = InKeyEvent.GetKey();
84 Если (Key == EKeys::Escape)
86   Вызывает Owner->Exit()
87   Возвращает true
89 Иначе
89   Если (Key == EKeys::Enter)
91     Вызывает Owner->RestorePicker()
92     Возвращает true
94   Иначе
94     Если (Key == EKeys::BackSpace)
96       Записывает в TranslationPickerManager::bDrawBoxes значение !TranslationPickerManager::bDrawBoxes
97       Возвращает true
100 Возвращает false
```

<a id="sym-990024"></a>

## FTranslationPickerEditInputProcessor::GetDebugName

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 103 · function

```
const TCHAR * FTranslationPickerEditInputProcessor::GetDebugName() const
```

Возвращает результат TEXT с аргументами "TranslationPicker". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает TEXT("TranslationPicker")
```

<a id="sym-990025"></a>

## UTranslationPickerSettings::UTranslationPickerSettings

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 109 · function

```
UTranslationPickerSettings::UTranslationPickerSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 109–112

```
110 Инициализирует — : Super(ObjectInitializer)
111 Пустое тело функции.
```

<a id="sym-990026"></a>

## STranslationPickerEditWindow::Construct

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 114 · function

```
void STranslationPickerEditWindow::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 114–252

```
116 Записывает в ParentWindow значение InArgs._ParentWindow
117 Записывает в WindowContents значение SNew(SBox)
118 Объявляет — TSharedRef<SVerticalBox> TextsBox = SNew(SVerticalBox);
119 Объявляет — UTranslationPickerSettings* TranslationPickerSettings = FTranslationPickerSettingsManager::Get()->GetSettings();
121 Объявляет — bool bShowLocServiceCheckbox = ILocalizationServiceModule::Get().GetProvider().IsEnabled();
123 Если (!FParse::Param(FCommandLine::Get(), TEXT("AllowTranslationPickerSubmissionsToOneSky")))
125   Записывает в bShowLocServiceCheckbox значение false
126   Записывает в TranslationPickerSettings->bSubmitTranslationPickerChangesToLocalizationService значение false
129 Объявляет — TSharedPtr<SEditableTextBox> TextBox;
130 Объявляет — float DefaultPadding = 0.0f;
133 Вызывает WindowContents->SetContent( SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(FilterBox, SSearchBox) .HintText(LOCTEXT("FilterBox_Hint", "Filter text entries")) .ToolTipText(LOCTEXT("FilterBox_ToolTip", "Type here to filter the list of text entries.")) .SelectAllTextWhenFocused(false) .OnTextChanged(this, &STranslationPickerEditWindow::FilterBox_OnTextChanged) .OnTextCommitted(this, &STranslationPickerEditWindow::FilterBox_OnTextCommitted) ] +SVerticalBox::Slot() .FillHeight(1.0f) // Stretch the list vertically to fill up the user-resizable space [ SAssignNew(TextListView, STextListView) .ListItemsSource(&FilteredItems) .OnGenerateRow(this, &STranslationPickerEditWindow::TextListView_OnGenerateRow) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(DefaultPadding) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(DefaultPadding) [ SNew(SHorizontalBox) .Visibility(bShowLocServiceCheckbox ? EVisibility::Visible : EVisibility::Collapsed) +SHorizontalBox::Slot() .Padding(FMargin(3, 3, 3, 3)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .HAlign(HAlign_Center) .IsChecked(TranslationPickerSettings->bSubmitTranslationPickerChangesToLocalizationService ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .ToolTipText(LOCTEXT("SubmitTranslationPickerChangesToLocalizationServiceToolTip", "Submit changes to localization service")) .OnCheckStateChanged_Lambda([&](ECheckBoxState CheckedState) { UTranslationPickerSettings* TranslationPickerSettingsLocal = FTranslationPickerSettingsManager::Get()->GetSettings(); TranslationPickerSettingsLocal->bSubmitTranslationPickerChangesToLocalizationService = CheckedState == ECheckBoxState::Checked; TranslationPickerSettingsLocal->SaveConfig(); } ) ] +SHorizontalBox::Slot() .Padding(FMargin(0, 0, 3, 0)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("SubmitTranslationPickerChangesToLocalizationService", "Save to Localization Service")) .ToolTipText(LOCTEXT("SubmitTranslationPickerChangesToLocalizationServiceToolTip", "Submit changes to localization service")) ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(FMargin(0, 5)) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &STranslationPickerEditWindow::SaveAllAndExit) .Text(LOCTEXT("SaveAllAndClose", "Save All and Close")) #if WITH_EDITOR .Visibility(EVisibility::Visible) #else .Visibility(EVisibility::Hidden) #endif // WITH_EDITOR ] +SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &STranslationPickerEditWindow::Exit) .Text(LOCTEXT("CancelButton", "Cancel")) ] ] ] ] )
241 Операция — ChildSlot [ WindowContents.ToSharedRef() ]
246 Записывает в InputProcessor значение MakeShared<FTranslationPickerEditInputProcessor>(this)
247 Вызывает FSlateApplication::Get().RegisterInputPreProcessor(InputProcessor, 0)
249 Вызывает UpdateListItems()
251 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &STranslationPickerEditWindow::SetFocusPostConstruct))
```

<a id="sym-990027"></a>

## STranslationPickerEditWindow::Construct::__anon6bcfd0050102

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 183 · function

```
STranslationPickerEditWindow::Construct::__anon6bcfd0050102(ECheckBoxState CheckedState)
```

Лямбда AST · строки 183–187

```
182 Захват лямбды — [&]
184 Объявляет — UTranslationPickerSettings* TranslationPickerSettingsLocal = FTranslationPickerSettingsManager::Get()->GetSettings();
185 Записывает в TranslationPickerSettingsLocal->bSubmitTranslationPickerChangesToLocalizationService значение CheckedState == ECheckBoxState::Checked
186 Вызывает TranslationPickerSettingsLocal->SaveConfig()
```

<a id="sym-990028"></a>

## STranslationPickerEditWindow::~STranslationPickerEditWindow

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 254 · function

```
STranslationPickerEditWindow::~STranslationPickerEditWindow()
```

AST · строки 254–265

```
256 Если (InputProcessor.IsValid())
258   Вызывает InputProcessor->SetOwner(nullptr)
259   Если (FSlateApplication::IsInitialized())
261     Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(InputProcessor)
263   Вызывает InputProcessor.Reset()
```

<a id="sym-990029"></a>

## STranslationPickerEditWindow::Close

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 267 · function

```
FReply STranslationPickerEditWindow::Close()
```

AST · строки 267–276

```
269 Объявляет — const TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
270 Если (ContainingWindow.IsValid())
272   Вызывает ContainingWindow->RequestDestroyWindow()
275 Возвращает FReply::Handled()
```

<a id="sym-990030"></a>

## STranslationPickerEditWindow::Exit

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 278 · function

```
FReply STranslationPickerEditWindow::Exit()
```

AST · строки 278–284

```
280 Вызывает TranslationPickerManager::RemoveOverlay()
281 Вызывает Close()
283 Возвращает FReply::Handled()
```

<a id="sym-990031"></a>

## STranslationPickerEditWindow::RestorePicker

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 286 · function

```
FReply STranslationPickerEditWindow::RestorePicker()
```

AST · строки 286–292

```
288 Вызывает Close()
289 Вызывает TranslationPickerManager::OpenPickerWindow()
291 Возвращает FReply::Handled()
```

<a id="sym-990032"></a>

## STranslationPickerEditWindow::SaveAllAndExit

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 294 · function

```
FReply STranslationPickerEditWindow::SaveAllAndExit()
```

AST · строки 294–317

```
296 Объявляет — TArray<UTranslationUnit*> TempArray;
298 Перебор — for (TSharedPtr<FTranslationPickerTextItem> EditItem : AllItems)
300   Объявляет — UTranslationUnit* TranslationUnit = EditItem->GetTranslationUnitWithAnyChanges();
301   Если (TranslationUnit != nullptr && EditItem->CanSave())
303     Вызывает TempArray.Add(TranslationUnit)
307 Если (TempArray.Num() > 0)
309   Объявляет — UTranslationPickerSettings* TranslationPickerSettings = FTranslationPickerSettingsManager::Get()->GetSettings();
311   Вызывает FTranslationDataManager::SaveSelectedTranslations(TempArray, ILocalizationServiceModule::Get().GetProvider().IsEnabled() && TranslationPickerSettings->bSubmitTranslationPickerChangesToLocalizationService)
314 Вызывает Exit()
316 Возвращает FReply::Handled()
```

<a id="sym-990033"></a>

## STranslationPickerEditWindow::UpdateListItems

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 319 · function

```
void STranslationPickerEditWindow::UpdateListItems()
```

AST · строки 319–348

```
321 Вызывает AllItems.Reset()
322 Вызывает FilteredItems.Reset()
325 Перебор — for (const FTranslationPickerTextAndGeom& PickedText : TranslationPickerManager::PickedTexts)
327   Объявляет — TSharedPtr<FTranslationPickerTextItem> Item = FTranslationPickerTextItem::BuildTextItem(PickedText.Text, true);
329   Вызывает AllItems.Add(Item)
331   Объявляет — const FString& FilterBy = FilterText.ToString();
333   Если (!PickedText.Text.IsEmptyOrWhitespace() && !PickedText.Text.ToString().Contains(FilterBy) && !PickedText.Text.BuildSourceString().Contains(FilterBy))
337     Переходит к следующей итерации — continue;
340   Вызывает FilteredItems.Add(Item)
344 Если (TextListView.IsValid())
346   Вызывает TextListView->RequestListRefresh()
```

<a id="sym-990034"></a>

## FTranslationPickerTextItem::BuildTextItem

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 350 · function

```
TSharedPtr<FTranslationPickerTextItem> FTranslationPickerTextItem::BuildTextItem(const FText & InText,bool bAllowEditing)
```

AST · строки 350–394

```
352 Объявляет — TSharedPtr<FTranslationPickerTextItem> Item = MakeShared<FTranslationPickerTextItem>(InText, bAllowEditing);
356 Если (const FString* SourceStringPtr = FTextInspector::GetSourceString(InText))
358   Записывает в Item->SourceString значение *SourceStringPtr
360 Записывает в Item->TranslationString значение FTextInspector::GetDisplayString(InText)
361 Записывает в Item->TextId значение FTextInspector::GetTextId(InText)
366 Объявляет — FString LocResPath;
367 Ветка препроцессора — #if WITH_EDITORONLY_DATA
368   Если (!Item->TextId.IsEmpty() && FTextLocalizationManager::Get().GetLocResID(Item->TextId.GetNamespace(), Item->TextId.GetKey(), LocResPath))
370     Записывает в Item->LocTargetName значение FPaths::GetBaseFilename(LocResPath)
372     Объявляет — const FString CultureFilePath = FPaths::GetPath(LocResPath);
373     Записывает в Item->LocResCultureName значение FPaths::GetBaseFilename(CultureFilePath)
378 Записывает в Item->CleanNamespace значение TextNamespaceUtil::StripPackageNamespace(Item->TextId.GetNamespace().ToString())
381 Записывает в Item->TranslationUnit значение NewObject<UTranslationUnit>()
382 Записывает в Item->TranslationUnit->Namespace значение Item->CleanNamespace
383 Записывает в Item->TranslationUnit->Key значение Item->TextId.GetKey().ToString()
384 Записывает в Item->TranslationUnit->Source значение Item->SourceString
385 Записывает в Item->TranslationUnit->Translation значение Item->TranslationString
386 Записывает в Item->TranslationUnit->LocresPath значение LocResPath
388 Ветка препроцессора — #if WITH_EDITOR
390   Записывает в Item->bHasRequiredLocalizationInfoForSaving значение !Item->TextId.IsEmpty() && !Item->LocTargetName.IsEmpty()
393 Возвращает Item
```

<a id="sym-990035"></a>

## STranslationPickerEditWindow::SetFocusPostConstruct

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 396 · function

```
EActiveTimerReturnType STranslationPickerEditWindow::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

AST · строки 396–404

```
398 Если (FilterBox.IsValid())
400   Вызывает FSlateApplication::Get().SetKeyboardFocus(FilterBox, EFocusCause::SetDirectly)
403 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-990036"></a>

## STranslationPickerEditWindow::FilterBox_OnTextChanged

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 406 · function

```
void STranslationPickerEditWindow::FilterBox_OnTextChanged(const FText & InText)
```

AST · строки 406–411

```
408 Записывает в FilterText значение InText
410 Вызывает UpdateListItems()
```

<a id="sym-990037"></a>

## STranslationPickerEditWindow::FilterBox_OnTextCommitted

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 413 · function

```
void STranslationPickerEditWindow::FilterBox_OnTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

Передаёт управление FilterBox_OnTextChanged с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 413–416

```
415 Вызывает FilterBox_OnTextChanged(InText)
```

<a id="sym-990038"></a>

## STranslationPickerEditWidget::Construct

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 418 · function

```
void STranslationPickerEditWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,TSharedPtr<FTranslationPickerTextItem> InListItem)
```

AST с фрагментами · строки 418–639

```
420 Записывает в Item значение InListItem
422 Вызывает STableRow<TSharedPtr<FTranslationPickerTextItem>>::Construct(STableRow<TSharedPtr<FTranslationPickerTextItem>>::FArguments(), InOwnerTable)
424 Вызывает SetBorderImage(FAppStyle::GetBrush("WhiteBrush"))
425 Вызывает SetBorderBackgroundColor(FLinearColor(FColor(36, 36, 36, 255)))
427 Ветка препроцессора — #if WITH_EDITOR
428   Объявляет — const FTextBlockStyle& BoldText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("RichTextBlock.Bold");
429   Ветка препроцессора — #else
431     Объявляет — FTextBlockStyle BoldText = FTextBlockStyle::GetDefault();
432     Вызывает BoldText.SetColorAndOpacity(FLinearColor(FColorList::White))
433     Объявляет — FSlateColorBrush* BorderBrush = new FSlateColorBrush(FLinearColor::White);
436 Объявляет — TSharedPtr<SGridPanel> GridPanel;
439 Фрагмент с неоднозначным синтаксисом — ChildSlot .Padding(FMargin(5)) [
442 Ветка препроцессора — #if !WITH_EDITOR
444   Операция — SNew(SBorder) .BorderBackgroundColor(FLinearColor(1, 1, 1, 0.45f)) .BorderImage(BorderBrush) .Padding(FMargin(2.0f, 2.0f)) [ #endif // WITH_EDITOR SNew(SBorder) .Padding(FMargin(5)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) .Padding(FMargin(5)) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SAssignNew(GridPanel, SGridPanel) .FillColumn(1,1) +SGridPanel::Slot(0,0) .Padding(FMargin(2.5)) .HAlign(HAlign_Right) [ SNew(STextBlock) .TextStyle(&BoldText) .Text(LOCTEXT("SourceLabel", "Source:")) ] +SGridPanel::Slot(0, 1) .Padding(FMargin(2.5)) .HAlign(HAlign_Right) [ SNew(SBox) // Hide translation if we don't have necessary information to modify
							.Visibility(!Item->bHasRequiredLocalizationInfoForSaving ? EVisibility::Collapsed : EVisibility::Visible)
							[
								SNew(STextBlock)
								.TextStyle(&BoldText)
#if WITH_EDITORONLY_DATA
								.Text(FText::Format(LOCTEXT("TranslationLabelWithCulture", "Translation ({0}):"), FText::AsCultureInvariant(Item->LocResCultureName)))
#else
								.Text(LOCTEXT("TranslationLabel", "Translation:"))
#endif
							]
						]
				
						+SGridPanel::Slot(1, 0)
						.Padding(FMargin(2.5))
						[
							SNew(SMultiLineEditableTextBox)
							.IsReadOnly(true)
							.Text(FText::AsCultureInvariant(Item->SourceString))
						]

						+SGridPanel::Slot(1, 1)
						.Padding(FMargin(2.5))
						[
							SNew(SBox)
							// Hide translation if we don't have necessary information to modify .Visibility(!Item->bHasRequiredLocalizationInfoForSaving ? EVisibility::Collapsed : EVisibility::Visible) [ SAssignNew(Item->TextBox, SMultiLineEditableTextBox) .IsReadOnly(!Item->bAllowEditing || !Item->bHasRequiredLocalizationInfoForSaving) .Text(FText::AsCultureInvariant(Item->TranslationString)) .HintText(LOCTEXT("TranslationEditTextBox_HintText", "Enter/edit translation here.")) ] ] ] ] ] #if !WITH_EDITOR ]
522   Если (!Item->TextId.IsEmpty())
524     Операция — GridPanel->AddSlot(0, 2) .Padding(FMargin(2.5)) .HAlign(HAlign_Right) [ SNew(STextBlock) .TextStyle(&BoldText) .Text(LOCTEXT("NamespaceLabel", "Namespace:")) ]
532     Операция — GridPanel->AddSlot(1, 2) .Padding(FMargin(2.5)) [ SNew(SEditableTextBox) .IsReadOnly(true) .Text(FText::AsCultureInvariant(Item->CleanNamespace)) ]
539     Операция — GridPanel->AddSlot(0, 3) .Padding(FMargin(2.5)) .HAlign(HAlign_Right) [ SNew(STextBlock) .TextStyle(&BoldText) .Text(LOCTEXT("KeyLabel", "Key:")) ]
547     Операция — GridPanel->AddSlot(1, 3) .Padding(FMargin(2.5)) [ SNew(SEditableTextBox) .IsReadOnly(true) .Text(FText::AsCultureInvariant(Item->TextId.GetKey().ToString())) ]
555     Объявляет — int32 Row = 4;
556     Если (Item->bHasRequiredLocalizationInfoForSaving)
558       Ветка препроцессора — #if WITH_EDITOR
559         Операция — GridPanel->AddSlot(0, Row) .Padding(FMargin(2.5)) .HAlign(HAlign_Right) [ SNew(STextBlock) .TextStyle(&BoldText) .Text(LOCTEXT("LocresFileLabel", "Target:")) ]
567         Операция — GridPanel->AddSlot(1, Row) .Padding(FMargin(2.5)) [ SNew(SEditableTextBox) .IsReadOnly(true) .Text(FText::AsCultureInvariant(Item->LocTargetName)) ]
574         Операция — ++Row
577       Операция — GridPanel->AddSlot(0, Row) .Padding(FMargin(2.5)) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &STranslationPickerEditWidget::CopyNamespaceAndKey) .Visibility(Item->bAllowEditing ? EVisibility::Visible : EVisibility::Collapsed) .Text(LOCTEXT("CopyNamespaceAndKey", "Copy Namespace,Key")) ]
588       Операция — GridPanel->AddSlot(1, Row) .Padding(FMargin(2.5)) .HAlign(HAlign_Right) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &STranslationPickerEditWidget::SaveAndPreview) .IsEnabled(Item->bHasRequiredLocalizationInfoForSaving) .Visibility(Item->bAllowEditing ? EVisibility::Visible : EVisibility::Collapsed) .Text(Item->bHasRequiredLocalizationInfoForSaving ? LOCTEXT("SaveAndPreviewButtonText", "Save and Preview") : LOCTEXT("SaveAndPreviewButtonDisabledText", "Cannot Save")) ]
602     Иначе
604       Операция — GridPanel->AddSlot(0, Row) .Padding(FMargin(2.5)) .ColumnSpan(2) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TextLocalizable_RequiresGather", "This text is localizable (requires gather).")) ]
614   Иначе
616     Объявляет — FText TextNotLocalizableReason = LOCTEXT("TextNotLocalizable_Generic", "This text is not localizable.");
617     Если (Item->PickedText.IsCultureInvariant())
619       Записывает в TextNotLocalizableReason значение LOCTEXT("TextNotLocalizable_CultureInvariant", "This text is not localizable (culture-invariant).")
621     Иначе
621       Если (Item->PickedText.IsTransient())
623         Записывает в TextNotLocalizableReason значение LOCTEXT("TextNotLocalizable_Transient", "This text is not localizable (transient).")
625       Иначе
625         Если (!Item->PickedText.ShouldGatherForLocalization())
627           Записывает в TextNotLocalizableReason значение LOCTEXT("TextNotLocalizable_InvalidForGather", "This text is not localizable (invalid for gather).")
630     Операция — GridPanel->AddSlot(0, 2) .Padding(FMargin(2.5)) .ColumnSpan(2) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(TextNotLocalizableReason) ]
```

<a id="sym-990039"></a>

## FTranslationPickerTextItem::AddReferencedObjects

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 641 · function

```
void FTranslationPickerTextItem::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами TranslationUnit. Сам вызов записан как отдельная инструкция.

AST · строки 641–644

```
643 Вызывает Collector.AddReferencedObject(TranslationUnit)
```

<a id="sym-990040"></a>

## STranslationPickerEditWidget::SaveAndPreview

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 646 · function

```
FReply STranslationPickerEditWidget::SaveAndPreview()
```

AST · строки 646–670

```
649 Записывает в Item->TranslationUnit->Translation значение Item->TextBox->GetText().ToString()
651 Ветка препроцессора — #if WITH_EDITOR
652   Объявляет — UTranslationPickerSettings* TranslationPickerSettings = FTranslationPickerSettingsManager::Get()->GetSettings();
655   Объявляет — TArray<UTranslationUnit*> TempArray;
656   Вызывает TempArray.Add(Item->TranslationUnit)
657   Вызывает FTranslationDataManager::SaveSelectedTranslations(TempArray, ILocalizationServiceModule::Get().GetProvider().IsEnabled() && TranslationPickerSettings->bSubmitTranslationPickerChangesToLocalizationService)
660 Ветка препроцессора — #if ENABLE_LOC_TESTING
661   Вызывает FTextLocalizationManager::Get().AddOrUpdateDisplayStringInLiveTable(Item->TranslationUnit->Namespace, Item->TranslationUnit->Key, Item->TranslationUnit->Translation, &Item->TranslationUnit->Source)
663   Если (IConsoleObject* CObj = IConsoleManager::Get().FindConsoleObject(TEXT("Slate.TriggerInvalidate")))
665     Вызывает CObj->AsCommand()->Execute(/*Args=*/TArray<FString>(), /*InWorld=*/nullptr, *GLog)
669 Возвращает FReply::Handled()
```

<a id="sym-990041"></a>

## STranslationPickerEditWidget::CopyNamespaceAndKey

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 672 · function

```
FReply STranslationPickerEditWidget::CopyNamespaceAndKey()
```

AST · строки 672–681

```
674 Объявляет — const FString CopyString = FString::Printf(TEXT("%s,%s"), *Item->TranslationUnit->Namespace, *Item->TranslationUnit->Key);
676 Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyString)
678 Вызывает UE_LOGF(LogConsoleResponse, Display, "Copied Namespace,Key to clipboard: %ls", *CopyString)
680 Возвращает FReply::Handled()
```

<a id="sym-990042"></a>

## FTranslationPickerTextItem::GetTranslationUnitWithAnyChanges

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 683 · function

```
UTranslationUnit * FTranslationPickerTextItem::GetTranslationUnitWithAnyChanges()
```

AST · строки 683–694

```
685 Если (TranslationUnit)
688   Записывает в TranslationUnit->Translation значение TextBox->GetText().ToString()
690   Возвращает TranslationUnit
693 Возвращает nullptr
```

<a id="sym-990043"></a>

## STranslationPickerEditWindow::TextListView_OnGenerateRow

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.cpp, строка 696 · function

```
TSharedRef<ITableRow> STranslationPickerEditWindow::TextListView_OnGenerateRow(TSharedPtr<FTranslationPickerTextItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами STranslationPickerEditWidget, OwnerTable, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–699

```
698 Возвращает SNew(STranslationPickerEditWidget, OwnerTable, InItem)
```

<a id="sym-990044"></a>

## FTranslationPickerSettingsManager::FTranslationPickerSettingsManager

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 46 · function

```
FTranslationPickerSettingsManager::FTranslationPickerSettingsManager()
```

AST · строки 46–50

```
48 Записывает в TranslationPickerSettingsObject значение NewObject<UTranslationPickerSettings>()
49 Вызывает TranslationPickerSettingsObject->LoadConfig()
```

<a id="sym-990045"></a>

## FTranslationPickerSettingsManager::SaveSettings

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 53 · function

```
void FTranslationPickerSettingsManager::SaveSettings()
```

Передаёт управление TranslationPickerSettingsObject->SaveConfig без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает TranslationPickerSettingsObject->SaveConfig()
```

<a id="sym-990046"></a>

## FTranslationPickerSettingsManager::LoadSettings

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 58 · function

```
void FTranslationPickerSettingsManager::LoadSettings()
```

Передаёт управление TranslationPickerSettingsObject->LoadConfig без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает TranslationPickerSettingsObject->LoadConfig()
```

<a id="sym-990047"></a>

## FTranslationPickerSettingsManager::GetSettings

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 63 · function

```
UTranslationPickerSettings * FTranslationPickerSettingsManager::GetSettings()
```

AST · строки 63–66

```
65 Возвращает TranslationPickerSettingsObject
```

<a id="sym-990048"></a>

## FTranslationPickerSettingsManager::Get

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 73 · function

```
TSharedPtr<FTranslationPickerSettingsManager> & FTranslationPickerSettingsManager::Get()
```

Границы Ctags · строки 73–81

```
75 Если (!TranslationPickerSettingsManagerInstance.IsValid())
77   Записывает в TranslationPickerSettingsManagerInstance значение MakeShareable(new FTranslationPickerSettingsManager())
80 Возвращает TranslationPickerSettingsManagerInstance
```

<a id="sym-990049"></a>

## FTranslationPickerTextItem::FTranslationPickerTextItem

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 94 · function

```
FTranslationPickerTextItem::FTranslationPickerTextItem(const FText & InText,bool bAllowEditing)
```

AST · строки 94–94

```
94 Инициализирует — : PickedText(InText), bAllowEditing(bAllowEditing)
94 Пустое тело функции.
```

<a id="sym-990050"></a>

## FTranslationPickerTextItem::BuildTextItem

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 97 · prototype

```
TSharedPtr<FTranslationPickerTextItem> FTranslationPickerTextItem::BuildTextItem(const FText & InText,bool bAllowEditing)
```

[Разбор связанной реализации](symbols-0991.md#sym-990034)

Комментарий исходника

```
Create new text item
```

<a id="sym-990051"></a>

## FTranslationPickerTextItem::operator ==

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 99 · function

```
bool FTranslationPickerTextItem::operator ==(const FTranslationPickerTextItem & Other) const
```

AST · строки 99–105

```
102 Возвращает (CleanNamespace.Equals(Other.CleanNamespace) && TextId.GetKey() == Other.TextId.GetKey() && SourceString.Equals(Other.SourceString))
```

<a id="sym-990052"></a>

## FTranslationPickerTextItem::AddReferencedObjects

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 107 · prototype

```
void FTranslationPickerTextItem::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0991.md#sym-990039)

<a id="sym-990053"></a>

## FTranslationPickerTextItem::GetReferencerName

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 108 · function

```
FString FTranslationPickerTextItem::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FTranslationPickerTextItem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает TEXT("FTranslationPickerTextItem")
```

<a id="sym-990054"></a>

## FTranslationPickerTextItem::GetTranslationUnitWithAnyChanges

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 114 · prototype

```
UTranslationUnit * FTranslationPickerTextItem::GetTranslationUnitWithAnyChanges()
```

[Разбор связанной реализации](symbols-0991.md#sym-990042)

Комментарий исходника

```
Return the translation unit for this text, with any modifications
```

<a id="sym-990055"></a>

## FTranslationPickerTextItem::CanSave

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 117 · function

```
bool FTranslationPickerTextItem::CanSave()
```

AST · строки 117–120

```
119 Возвращает bAllowEditing && bHasRequiredLocalizationInfoForSaving
```

<a id="sym-990056"></a>

## STranslationPickerEditWidget::Construct

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 149 · prototype

```
void STranslationPickerEditWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,TSharedPtr<FTranslationPickerTextItem> InListItem)
```

[Разбор связанной реализации](symbols-0991.md#sym-990038)

<a id="sym-990057"></a>

## STranslationPickerEditWidget::SaveAndPreview

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 152 · prototype

```
FReply STranslationPickerEditWidget::SaveAndPreview()
```

[Разбор связанной реализации](symbols-0991.md#sym-990040)

<a id="sym-990058"></a>

## STranslationPickerEditWidget::CopyNamespaceAndKey

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 154 · prototype

```
FReply STranslationPickerEditWidget::CopyNamespaceAndKey()
```

[Разбор связанной реализации](symbols-0991.md#sym-990041)

<a id="sym-990059"></a>

## STranslationPickerEditWindow::SLATE_BEGIN_ARGS

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 162 · function

```
STranslationPickerEditWindow::SLATE_BEGIN_ARGS(STranslationPickerEditWindow)
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-990060"></a>

## STranslationPickerEditWindow::SLATE_ARGUMENT

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 164 · prototype

```
STranslationPickerEditWindow::SLATE_ARGUMENT(TWeakPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-990061"></a>

## STranslationPickerEditWindow::Construct

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 170 · prototype

```
void STranslationPickerEditWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0991.md#sym-990026)

<a id="sym-990062"></a>

## STranslationPickerEditWindow::Close

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 179 · prototype

```
FReply STranslationPickerEditWindow::Close()
```

[Разбор связанной реализации](symbols-0991.md#sym-990029)

<a id="sym-990063"></a>

## STranslationPickerEditWindow::Exit

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 181 · prototype

```
FReply STranslationPickerEditWindow::Exit()
```

[Разбор связанной реализации](symbols-0991.md#sym-990030)

<a id="sym-990064"></a>

## STranslationPickerEditWindow::SupportsKeyboardFocus

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 184 · function

```
bool STranslationPickerEditWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 184–187

```
186 Возвращает true
```

<a id="sym-990065"></a>

## STranslationPickerEditWindow::RestorePicker

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 190 · prototype

```
FReply STranslationPickerEditWindow::RestorePicker()
```

[Разбор связанной реализации](symbols-0991.md#sym-990031)

Комментарий исходника

```
Return to picker floating window
```

<a id="sym-990066"></a>

## STranslationPickerEditWindow::SaveAllAndExit

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 193 · prototype

```
FReply STranslationPickerEditWindow::SaveAllAndExit()
```

[Разбор связанной реализации](symbols-0991.md#sym-990032)

Комментарий исходника

```
Save all translations and exit
```

<a id="sym-990067"></a>

## STranslationPickerEditWindow::UpdateListItems

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 196 · prototype

```
void STranslationPickerEditWindow::UpdateListItems()
```

[Разбор связанной реализации](symbols-0991.md#sym-990033)

Комментарий исходника

```
Update text list items
```

<a id="sym-990068"></a>

## STranslationPickerEditWindow::SetFocusPostConstruct

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 199 · prototype

```
EActiveTimerReturnType STranslationPickerEditWindow::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0991.md#sym-990035)

Комментарий исходника

```
On open, set the keyboard focus to the filter box
```

<a id="sym-990069"></a>

## STranslationPickerEditWindow::FilterBox_OnTextChanged

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 202 · prototype

```
void STranslationPickerEditWindow::FilterBox_OnTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0991.md#sym-990036)

Комментарий исходника

```
Filters the widgets when the user changes the search text box
```

<a id="sym-990070"></a>

## STranslationPickerEditWindow::FilterBox_OnTextCommitted

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 205 · prototype

```
void STranslationPickerEditWindow::FilterBox_OnTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0991.md#sym-990037)

Комментарий исходника

```
Filters the widgets when the user hits enter or clears the search box
```

<a id="sym-990071"></a>

## STranslationPickerEditWindow::TextListView_OnGenerateRow

Source/Developer/TranslationEditor/Private/TranslationPickerEditWindow.h, строка 207 · prototype

```
TSharedRef<ITableRow> STranslationPickerEditWindow::TextListView_OnGenerateRow(TSharedPtr<FTranslationPickerTextItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0991.md#sym-990043)

<a id="sym-990072"></a>

## FTranslationPickerInputProcessor::FTranslationPickerInputProcessor

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 59 · function

```
FTranslationPickerInputProcessor::FTranslationPickerInputProcessor(STranslationPickerFloatingWindow * InOwner)
```

AST · строки 59–62

```
60 Инициализирует — : Owner(InOwner)
61 Пустое тело функции.
```

<a id="sym-990073"></a>

## FTranslationPickerInputProcessor::SetOwner

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 64 · function

```
void FTranslationPickerInputProcessor::SetOwner(STranslationPickerFloatingWindow * InOwner)
```

Выполняет присваивание Owner из InOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в Owner значение InOwner
```

<a id="sym-990074"></a>

## FTranslationPickerInputProcessor::~FTranslationPickerInputProcessor

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 69 · prototype

```
FTranslationPickerInputProcessor::~FTranslationPickerInputProcessor()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-990075"></a>

## FTranslationPickerInputProcessor::Tick

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 71 · function

```
void FTranslationPickerInputProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-990076"></a>

## FTranslationPickerInputProcessor::HandleKeyDownEvent

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 75 · function

```
bool FTranslationPickerInputProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 75–154

```
77 Если (!Owner)
79   Возвращает false
82 Объявляет — FKey Key = InKeyEvent.GetKey();
84 Если (Key == EKeys::Escape)
86   Вызывает Owner->SetViewportMouseIgnoreLook(false)
87   Вызывает Owner->Exit()
88   Возвращает true
90 Иначе
90   Если (Key == EKeys::Enter)
92     Если (Owner->SwitchToEditWindow())
94       Вызывает Owner->SetViewportMouseIgnoreLook(false)
95       Вызывает Owner->Close()
97     Возвращает true
99   Иначе
99     Если (Key == EKeys::BackSpace)
101       Записывает в TranslationPickerManager::bDrawBoxes значение !TranslationPickerManager::bDrawBoxes
102       Возвращает true
104     Иначе
104       Если (Key == EKeys::Backslash)
106         Если (Owner->bMouseLookInputIgnored)
108           Вызывает Owner->SetViewportMouseIgnoreLook(false)
110         Иначе
112           Вызывает Owner->SetViewportMouseIgnoreLook(true)
114         Возвращает true
116       Иначе
116         Если (InKeyEvent.IsControlDown())
118           Объявляет — const uint32* KeyCode = nullptr;
119           Объявляет — const uint32* CharCode = nullptr;
120           Вызывает FInputKeyManager::Get().GetCodesFromKey(Key, KeyCode, CharCode)
121           Если (CharCode == nullptr)
123             Возвращает false
126           Объявляет — const uint32* KeyCodeOne = nullptr;
127           Объявляет — const uint32* CharCodeOne = nullptr;
128           Вызывает FInputKeyManager::Get().GetCodesFromKey(EKeys::One, KeyCodeOne, CharCodeOne)
130           Объявляет — int32 EntryIndex = *CharCode - *CharCodeOne;
131           Если (EntryIndex < 0 || EntryIndex > 4 || EntryIndex >= TranslationPickerManager::PickedTexts.Num())
133             Возвращает false
136           Объявляет — const FText& PickedText = TranslationPickerManager::PickedTexts[EntryIndex].Text;
138           Объявляет — FTextId TextId = FTextInspector::GetTextId(PickedText);
141           Объявляет — FString EntryNamespace = TextNamespaceUtil::StripPackageNamespace(TextId.GetNamespace().ToString());
142           Объявляет — FString EntryKey = TextId.GetKey().ToString();
144           Объявляет — const FString CopyString = FString::Printf(TEXT("%s,%s"), *EntryNamespace, *EntryKey);
146           Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyString)
148           Вызывает UE_LOGF(LogConsoleResponse, Display, "Copied Namespace,Key to clipboard: %ls", *CopyString)
150           Возвращает true
153 Возвращает false
```

<a id="sym-990077"></a>

## FTranslationPickerInputProcessor::GetDebugName

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 156 · function

```
const TCHAR * FTranslationPickerInputProcessor::GetDebugName() const
```

Возвращает результат TEXT с аргументами "TranslationPicker". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает TEXT("TranslationPicker")
```

<a id="sym-990078"></a>

## STranslationPickerFloatingWindow::Construct

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 162 · function

```
void STranslationPickerFloatingWindow::Construct(const FArguments & InArgs)
```

AST · строки 162–199

```
164 Записывает в ParentWindow значение InArgs._ParentWindow
165 Записывает в WindowContents значение SNew(SToolTip)
167 Вызывает WindowContents->SetContentWidget( SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) // Stretch the list vertically to fill up the user-resizable space [ SAssignNew(TextListView, STextListView) .ListItemsSource(&TextListItems) .OnGenerateRow(this, &STranslationPickerFloatingWindow::TextListView_OnGenerateWidget) .ScrollbarVisibility(EVisibility::Collapsed) ] +SVerticalBox::Slot() .Padding(0) .AutoHeight() .Padding(FMargin(5)) [ SNew(STextBlock) .Text(TranslationPickerManager::PickedTexts.Num() > 0 ? LOCTEXT("TranslationPickerEnterToEdit", "Press Enter to edit translations") : LOCTEXT("TranslationPickerHoverToViewEditEscToQuit", "Hover over text to view/edit translations, or press Esc to quit")) .Justification(ETextJustify::Center) ] )
192 Операция — ChildSlot [ WindowContents.ToSharedRef() ]
197 Записывает в InputProcessor значение MakeShared<FTranslationPickerInputProcessor>(this)
198 Вызывает FSlateApplication::Get().RegisterInputPreProcessor(InputProcessor, 0)
```

<a id="sym-990079"></a>

## STranslationPickerFloatingWindow::~STranslationPickerFloatingWindow

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 201 · function

```
STranslationPickerFloatingWindow::~STranslationPickerFloatingWindow()
```

AST · строки 201–212

```
203 Если (InputProcessor.IsValid())
205   Вызывает InputProcessor->SetOwner(nullptr)
206   Если (FSlateApplication::IsInitialized())
208     Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(InputProcessor)
210   Вызывает InputProcessor.Reset()
```

<a id="sym-990080"></a>

## STranslationPickerFloatingWindow::Close

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 214 · function

```
FReply STranslationPickerFloatingWindow::Close()
```

AST · строки 214–224

```
216 Объявляет — const TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
217 Если (ContainingWindow.IsValid())
219   Вызывает ContainingWindow->RequestDestroyWindow()
221 Вызывает TranslationPickerManager::ResetPickerWindow()
223 Возвращает FReply::Handled()
```

<a id="sym-990081"></a>

## STranslationPickerFloatingWindow::Exit

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 226 · function

```
FReply STranslationPickerFloatingWindow::Exit()
```

AST · строки 226–232

```
228 Вызывает TranslationPickerManager::RemoveOverlay()
229 Вызывает Close()
231 Возвращает FReply::Handled()
```

<a id="sym-990082"></a>

## STranslationPickerFloatingWindow::Tick

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 234 · function

```
void STranslationPickerFloatingWindow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 234–344

```
236 Объявляет — const FVector2f MousePos = FSlateApplication::Get().GetCursorPos();
237 Объявляет — float MousePosDiffX = FMath::Abs(MousePos.X - MousePosPrev.X);
238 Объявляет — float MousePosDiffY = FMath::Abs(MousePos.Y - MousePosPrev.Y);
240 Если (MousePosDiffX >= 1.0f || MousePosDiffY >= 1.0f)
242   Записывает в MousePosPrev значение MousePos
244   Объявляет — FWidgetPath Path = FSlateApplication::Get().LocateWindowUnderMouse(MousePos, FSlateApplication::Get().GetInteractiveTopLevelWindows(), true);
246   Если (Path.IsValid())
249     Если (!LastTickHoveringWidgetPath.IsValid() || LastTickHoveringWidgetPath.ToWidgetPath().ToString() != Path.ToString())
252       Вызывает TranslationPickerManager::PickedTexts.Reset()
255       Объявляет — TSharedRef<SWidget> PathWidget = Path.Widgets.Last().Widget;
258       Вызывает PickTextFromWidget(PathWidget, Path, false)
261       Объявляет — TSharedPtr<IToolTip> Tooltip = PathWidget->GetToolTip();
262       Если (Tooltip.IsValid() && !Tooltip->IsEmpty())
264         Вызывает PickTextFromWidget(Tooltip->AsWidget(), Path, true)
268       Цикл — for (int32 ParentPathIndex = Path.Widgets.Num() - 2; ParentPathIndex >= 0; --ParentPathIndex)
270         Объявляет — TSharedRef<SWidget> ParentPathWidget = Path.Widgets[ParentPathIndex].Widget;
273         Объявляет — TSharedPtr<IToolTip> ParentTooltip = ParentPathWidget->GetToolTip();
274         Если (ParentTooltip.IsValid() && !ParentTooltip->IsEmpty())
276           Вызывает PickTextFromWidget(ParentTooltip->AsWidget(), Path, true)
281     Вызывает TranslationPickerManager::PickedTexts.Sort([this, MousePos](const FTranslationPickerTextAndGeom& LHS, const FTranslationPickerTextAndGeom& RHS) { FSlateRect RectLHS = GetRect(LHS.Geometry); FSlateRect RectRHS = GetRect(RHS.Geometry); if (IsNearlyEqual(RectLHS, RectRHS)) { FString SourceStringLHS; FString SourceStringRHS; if (const FString* SourceStringPtrLHS = FTextInspector::GetSourceString(LHS.Text)) { SourceStringLHS = *SourceStringPtrLHS; } if (const FString* SourceStringPtrRHS = FTextInspector::GetSourceString(RHS.Text)) { SourceStringRHS = *SourceStringPtrRHS; } return (SourceStringLHS < SourceStringRHS); } bool bContainsLHS = false; bool bContainsRHS = false; float DistLHS = DistSquaredToRect(RectLHS, MousePos, bContainsLHS); float DistRHS = DistSquaredToRect(RectRHS, MousePos, bContainsRHS); if ((bContainsLHS && bContainsRHS) || (!bContainsLHS && !bContainsRHS)) { return DistLHS < DistRHS; } else if (bContainsLHS && !bContainsRHS) { return true; } else if (!bContainsLHS && bContainsRHS) { return false; } ensure(false); // All cases handled above return true; })
322     Вызывает UpdateListItems()
325   Записывает в LastTickHoveringWidgetPath значение FWeakWidgetPath(Path)
328 Если (ParentWindow.IsValid())
330   Объявляет — FVector2D WindowSize = ParentWindow.Pin()->GetSizeInScreen();
331   Объявляет — FVector2D DesiredPosition = FSlateApplication::Get().GetCursorPos();
332   Обновляет DesiredPosition.X операцией -= с FSlateApplication::Get().GetCursorSize().X
333   Обновляет DesiredPosition.Y операцией += с FSlateApplication::Get().GetCursorSize().Y
336   Обновляет DesiredPosition.X операцией -= с WindowSize.X
339   Записывает в DesiredPosition значение FSlateApplication::Get().CalculateTooltipWindowPosition(FSlateRect(DesiredPosition, DesiredPosition), WindowSize, false)
342   Вызывает ParentWindow.Pin()->MoveWindowTo(DesiredPosition)
```

<a id="sym-990083"></a>

## STranslationPickerFloatingWindow::Tick::__anon01adfdd30102

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 282 · function

```
STranslationPickerFloatingWindow::Tick::__anon01adfdd30102(const FTranslationPickerTextAndGeom& LHS, const FTranslationPickerTextAndGeom& RHS)
```

Лямбда AST · строки 282–320

```
281 Захват лямбды — [this, MousePos]
283 Объявляет — FSlateRect RectLHS = GetRect(LHS.Geometry);
284 Объявляет — FSlateRect RectRHS = GetRect(RHS.Geometry);
285 Если (IsNearlyEqual(RectLHS, RectRHS))
287   Объявляет — FString SourceStringLHS;
288   Объявляет — FString SourceStringRHS;
289   Если (const FString* SourceStringPtrLHS = FTextInspector::GetSourceString(LHS.Text))
291     Записывает в SourceStringLHS значение *SourceStringPtrLHS
293   Если (const FString* SourceStringPtrRHS = FTextInspector::GetSourceString(RHS.Text))
295     Записывает в SourceStringRHS значение *SourceStringPtrRHS
297   Возвращает (SourceStringLHS < SourceStringRHS)
300 Объявляет — bool bContainsLHS = false;
301 Объявляет — bool bContainsRHS = false;
302 Объявляет — float DistLHS = DistSquaredToRect(RectLHS, MousePos, bContainsLHS);
303 Объявляет — float DistRHS = DistSquaredToRect(RectRHS, MousePos, bContainsRHS);
305 Если ((bContainsLHS && bContainsRHS) || (!bContainsLHS && !bContainsRHS))
308   Возвращает DistLHS < DistRHS
310 Иначе
310   Если (bContainsLHS && !bContainsRHS)
312     Возвращает true
314   Иначе
314     Если (!bContainsLHS && bContainsRHS)
316       Возвращает false
318 Вызывает ensure(false)
319 Возвращает true
```

<a id="sym-990084"></a>

## STranslationPickerFloatingWindow::GetNearestPoint

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 346 · function

```
FVector2f STranslationPickerFloatingWindow::GetNearestPoint(const FSlateRect & Rect,const FVector2f & Point,bool & Contains)
```

AST · строки 346–401

```
348 Объявляет — FVector2f Result = Point;
349 Записывает в Contains значение true
352 Если (Point.X < Rect.Left)
354   Записывает в Result.X значение Rect.Left
355   Записывает в Contains значение false
357 Если (Point.X > Rect.Right)
359   Записывает в Result.X значение Rect.Right
360   Записывает в Contains значение false
362 Если (Point.Y < Rect.Top)
364   Записывает в Result.Y значение Rect.Top
365   Записывает в Contains значение false
367 Если (Point.Y > Rect.Bottom)
369   Записывает в Result.Y значение Rect.Bottom
370   Записывает в Contains значение false
373 Если (!Contains)
375   Возвращает Result
379 Объявляет — float DistTop = FMath::Abs(Point.Y - Rect.Top);
380 Объявляет — float DistBottom = FMath::Abs(Point.Y - Rect.Bottom);
381 Объявляет — float DistLeft = FMath::Abs(Point.X - Rect.Left);
382 Объявляет — float DistRight = FMath::Abs(Point.X - Rect.Right);
383 Если (DistTop <= DistBottom && DistTop <= DistLeft && DistTop <= DistRight)
385   Записывает в Result.Y значение Rect.Top
387 Иначе
387   Если (DistBottom <= DistLeft && DistBottom <= DistRight)
389     Записывает в Result.Y значение Rect.Bottom
391   Иначе
391     Если (DistLeft <= DistRight)
393       Записывает в Result.X значение Rect.Left
395     Иначе
397       Записывает в Result.X значение Rect.Right
400 Возвращает Result
```

<a id="sym-990085"></a>

## STranslationPickerFloatingWindow::DistSquaredToRect

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 403 · function

```
float STranslationPickerFloatingWindow::DistSquaredToRect(const FSlateRect & Rect,const FVector2f & Point,bool & Contains)
```

AST · строки 403–415

```
405 Если ((Rect.GetSize().X < FMathf::ZeroTolerance) || (Rect.GetSize().Y < FMathf::ZeroTolerance))
408   Записывает в Contains значение false
409   Возвращает FLT_MAX
412 Объявляет — FVector2f NearestPointOnRect = GetNearestPoint(Rect, Point, Contains);
414 Возвращает FVector2f::DistSquared(NearestPointOnRect, Point)
```

<a id="sym-990086"></a>

## STranslationPickerFloatingWindow::IsNearlyEqual

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 417 · function

```
bool STranslationPickerFloatingWindow::IsNearlyEqual(const FSlateRect & RectLHS,const FSlateRect & RectRHS)
```

AST · строки 417–423

```
419 Возвращает FMath::IsNearlyEqual(RectLHS.Left, RectRHS.Left) && FMath::IsNearlyEqual(RectLHS.Top, RectRHS.Top) && FMath::IsNearlyEqual(RectLHS.Right, RectRHS.Right) && FMath::IsNearlyEqual(RectLHS.Bottom, RectRHS.Bottom)
```

<a id="sym-990087"></a>

## STranslationPickerFloatingWindow::GetRect

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 425 · function

```
FSlateRect STranslationPickerFloatingWindow::GetRect(const FPaintGeometry & Geometry)
```

AST · строки 425–432

```
427 Объявляет — FSlateRenderTransform TransformPaint = Geometry.GetAccumulatedRenderTransform();
428 Объявляет — FVector2f Pos = FVector2f(TransformPaint.GetTranslation());
429 Объявляет — FVector2f Size = FVector2f(Geometry.GetLocalSize()) * TransformPaint.GetMatrix().GetScale().GetVector();
431 Возвращает FSlateRect(Pos.X, Pos.Y, Pos.X + Size.X, Pos.Y + Size.Y)
```

<a id="sym-990088"></a>

## STranslationPickerFloatingWindow::PickTextFromWidget

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 434 · function

```
void STranslationPickerFloatingWindow::PickTextFromWidget(TSharedRef<SWidget> Widget,const FWidgetPath & Path,bool IsToolTip)
```

AST с фрагментами · строки 434–520

```
436 Объявляет — auto AppendPickedTextImpl = [this](const FText& InText, TSharedPtr<SWidget> InWidget, const FWidgetPath& InPath, bool IsToolTip) { const bool bAlreadyPicked = TranslationPickerManager::PickedTexts.ContainsByPredicate([&InText](const FTranslationPickerTextAndGeom& inOther) { return inOther.Text.IdenticalTo(InText); }); if (!bAlreadyPicked) { TranslationPickerManager::PickedTexts.Emplace(InText, GetPaintGeometry(InWidget, InPath, IsToolTip)); } };
449 Объявляет — auto AppendPickedText = [this, AppendPickedTextImpl](const FText& InText, TSharedPtr<SWidget> InWidget, const FWidgetPath& InPath, bool IsToolTip) { if (InText.IsEmpty()) { return; } // Search the text from this widget's FText::Format history to find any source text TArray<FHistoricTextFormatData> HistoricFormatData; FTextInspector::GetHistoricFormatData(InText, HistoricFormatData); if (HistoricFormatData.Num() > 0) { for (const FHistoricTextFormatData& HistoricFormatDataItem : HistoricFormatData) { AppendPickedTextImpl(HistoricFormatDataItem.SourceFmt.GetSourceText(), InWidget, InPath, IsToolTip); for (auto It = HistoricFormatDataItem.Arguments.CreateConstIterator(); It; ++It) { const FFormatArgumentValue& ArgumentValue = It.Value(); if (ArgumentValue.GetType() == EFormatArgumentType::Text) { AppendPickedTextImpl(ArgumentValue.GetTextValue(), InWidget, InPath, IsToolTip); } } } } else { AppendPickedTextImpl(InText, InWidget, InPath, IsToolTip); } };
483 Если (Widget->GetTypeAsString() == "STextBlock")
485   Объявляет — STextBlock& TextBlock = (STextBlock&)Widget.Get();
486   Вызывает AppendPickedText(TextBlock.GetText(), Widget.ToSharedPtr(), Path, IsToolTip)
488 Иначе
488   Если (Widget->GetTypeAsString() == "SRichTextBlock")
490     Объявляет — SRichTextBlock& RichTextBlock = (SRichTextBlock&)Widget.Get();
491     Вызывает AppendPickedText(RichTextBlock.GetText(), Widget.ToSharedPtr(), Path, IsToolTip)
493   Иначе
493     Если (Widget->GetTypeAsString() == "SToolTip")
495       Объявляет — SToolTip& ToolTipWidget = (SToolTip&)Widget.Get();
496       Вызывает AppendPickedText(ToolTipWidget.GetTextTooltip(), Widget.ToSharedPtr(), Path, IsToolTip)
498 Ветка препроцессора — #if WITH_EDITOR
499   Объявляет — else if (Widget->GetTypeAsString() == "SDocumentationToolTip")
501   Объявляет — SDocumentationToolTip& DocumentationToolTip = (SDocumentationToolTip&)Widget.Get();
502   Вызывает AppendPickedText(DocumentationToolTip.GetTextTooltip(), Widget.ToSharedPtr(), Path, IsToolTip)
505 Объявляет — else if (Widget->GetTypeAsString() == "SEditableText")
507 Объявляет — SEditableText& EditableText = (SEditableText&)Widget.Get();
508 Вызывает AppendPickedText(EditableText.GetText(), Widget.ToSharedPtr(), Path, IsToolTip)
509 Вызывает AppendPickedText(EditableText.GetHintText(), Widget.ToSharedPtr(), Path, IsToolTip)
511 Объявляет — else if (Widget->GetTypeAsString() == "SMultiLineEditableText")
513 Объявляет — SMultiLineEditableText& MultiLineEditableText = (SMultiLineEditableText&)Widget.Get();
514 Вызывает AppendPickedText(MultiLineEditableText.GetText(), Widget.ToSharedPtr(), Path, IsToolTip)
515 Вызывает AppendPickedText(MultiLineEditableText.GetHintText(), Widget.ToSharedPtr(), Path, IsToolTip)
519 Вызывает PickTextFromChildWidgets(Widget, Path, IsToolTip)
```

<a id="sym-990089"></a>

## STranslationPickerFloatingWindow::PickTextFromWidget::__anon01adfdd30202

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 437 · function

```
STranslationPickerFloatingWindow::PickTextFromWidget::__anon01adfdd30202(const FText& InText, TSharedPtr<SWidget> InWidget, const FWidgetPath& InPath, bool IsToolTip)
```

Лямбда AST · строки 437–447

```
436 Захват лямбды — [this]
438 Объявляет — const bool bAlreadyPicked = TranslationPickerManager::PickedTexts.ContainsByPredicate([&InText](const FTranslationPickerTextAndGeom& inOther) { return inOther.Text.IdenticalTo(InText); });
443 Если (!bAlreadyPicked)
445   Вызывает TranslationPickerManager::PickedTexts.Emplace(InText, GetPaintGeometry(InWidget, InPath, IsToolTip))
```

<a id="sym-990090"></a>

## STranslationPickerFloatingWindow::PickTextFromWidget::__anon01adfdd30202::__anon01adfdd30302

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 439 · function

```
STranslationPickerFloatingWindow::PickTextFromWidget::__anon01adfdd30202::__anon01adfdd30302(const FTranslationPickerTextAndGeom& inOther)
```

Лямбда AST · строки 439–441

```
438 Захват лямбды — [&InText]
440 Возвращает inOther.Text.IdenticalTo(InText)
```

<a id="sym-990091"></a>

## STranslationPickerFloatingWindow::PickTextFromWidget::__anon01adfdd30402

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 450 · function

```
STranslationPickerFloatingWindow::PickTextFromWidget::__anon01adfdd30402(const FText& InText, TSharedPtr<SWidget> InWidget, const FWidgetPath& InPath, bool IsToolTip)
```

Лямбда AST · строки 450–480

```
449 Захват лямбды — [this, AppendPickedTextImpl]
451 Если (InText.IsEmpty())
453   Завершает вызов без значения
457 Объявляет — TArray<FHistoricTextFormatData> HistoricFormatData;
458 Вызывает FTextInspector::GetHistoricFormatData(InText, HistoricFormatData)
460 Если (HistoricFormatData.Num() > 0)
462   Перебор — for (const FHistoricTextFormatData& HistoricFormatDataItem : HistoricFormatData)
464     Вызывает AppendPickedTextImpl(HistoricFormatDataItem.SourceFmt.GetSourceText(), InWidget, InPath, IsToolTip)
466     Цикл — for (auto It = HistoricFormatDataItem.Arguments.CreateConstIterator(); It; ++It)
468       Объявляет — const FFormatArgumentValue& ArgumentValue = It.Value();
469       Если (ArgumentValue.GetType() == EFormatArgumentType::Text)
471         Вызывает AppendPickedTextImpl(ArgumentValue.GetTextValue(), InWidget, InPath, IsToolTip)
476 Иначе
478   Вызывает AppendPickedTextImpl(InText, InWidget, InPath, IsToolTip)
```

<a id="sym-990092"></a>

## STranslationPickerFloatingWindow::PickTextFromChildWidgets

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 522 · function

```
void STranslationPickerFloatingWindow::PickTextFromChildWidgets(TSharedRef<SWidget> Widget,const FWidgetPath & Path,bool IsToolTip)
```

AST · строки 522–537

```
524 Объявляет — FChildren* Children = Widget->GetChildren();
526 Объявляет — FWidgetPath PathChild = Path;
528 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children->Num(); ++ChildIndex)
530   Объявляет — TSharedRef<SWidget> ChildWidget = Children->GetChildAt(ChildIndex);
532   Объявляет — bool bExtended = PathChild.ExtendPathTo(FWidgetMatcher(ChildWidget), EVisibility::Visible);
535   Вызывает PickTextFromWidget(ChildWidget, PathChild, IsToolTip)
```

<a id="sym-990093"></a>

## STranslationPickerFloatingWindow::SwitchToEditWindow

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 539 · function

```
bool STranslationPickerFloatingWindow::SwitchToEditWindow()
```

AST · строки 539–575

```
541 Если (TranslationPickerManager::PickedTexts.Num() == 0)
543   Возвращает false
546 Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
550 Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow) .Title(LOCTEXT("TranslationPickerEditWindowTitle", "Edit Translations")) .CreateTitleBar(true) .SizingRule(ESizingRule::UserSized);
555 Объявляет — TSharedRef<STranslationPickerEditWindow> EditWindow = SNew(STranslationPickerEditWindow) .ParentWindow(NewWindow);
558 Вызывает NewWindow->SetContent(EditWindow)
561 Вызывает NewWindow->Resize(FVector2f(STranslationPickerEditWindow::DefaultEditWindowWidth, STranslationPickerEditWindow::DefaultEditWindowHeight))
563 Если (RootWindow.IsValid())
565   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewWindow, RootWindow.ToSharedRef())
567 Иначе
569   Вызывает FSlateApplication::Get().AddWindow(NewWindow)
571 Вызывает NewWindow->MoveWindowTo(ParentWindow.Pin()->GetPositionInScreen())
574 Возвращает true
```

<a id="sym-990094"></a>

## STranslationPickerFloatingWindow::SetViewportMouseIgnoreLook

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 577 · function

```
void STranslationPickerFloatingWindow::SetViewportMouseIgnoreLook(bool bLookIgnore)
```

AST · строки 577–596

```
580 Если (bMouseLookInputIgnored == bLookIgnore)
582   Завершает вызов без значения
585 Если (UWorld* World = GetWorld())
587   Если (World->HasBegunPlay())
589     Если (APlayerController* PlayerController = UGameplayStatics::GetPlayerController(World, 0))
591       Вызывает PlayerController->SetIgnoreLookInput(bLookIgnore)
592       Записывает в bMouseLookInputIgnored значение bLookIgnore
```

<a id="sym-990095"></a>

## STranslationPickerFloatingWindow::GetWorld

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 598 · function

```
UWorld * STranslationPickerFloatingWindow::GetWorld() const
```

AST с фрагментами · строки 598–616

```
600 Ветка препроцессора — #if WITH_EDITOR
601   Если (GIsEditor && IsValid(GEditor))
603     Если (FWorldContext* PIEWorldContext = GEditor->GetPIEWorldContext())
605       Возвращает PIEWorldContext->World()
607     Возвращает GEditor->GetEditorWorldContext().World()
609   Фрагмент с неоднозначным синтаксисом — else
611 Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
613   Возвращает GameEngine->GetGameWorld()
615 Возвращает nullptr
```

<a id="sym-990096"></a>

## STranslationPickerFloatingWindow::UpdateListItems

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 618 · function

```
void STranslationPickerFloatingWindow::UpdateListItems()
```

AST · строки 618–634

```
620 Вызывает TextListItems.Reset()
622 Перебор — for (const FTranslationPickerTextAndGeom& PickedText : TranslationPickerManager::PickedTexts)
624   Объявляет — TSharedPtr<FTranslationPickerTextItem> Item = FTranslationPickerTextItem::BuildTextItem(PickedText.Text, false);
626   Вызывает TextListItems.Add(Item)
630 Если (TextListView.IsValid())
632   Вызывает TextListView->RequestListRefresh()
```

<a id="sym-990097"></a>

## STranslationPickerFloatingWindow::TextListView_OnGenerateWidget

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 636 · function

```
TSharedRef<ITableRow> STranslationPickerFloatingWindow::TextListView_OnGenerateWidget(TSharedPtr<FTranslationPickerTextItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами STranslationPickerEditWidget, OwnerTable, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 636–639

```
638 Возвращает SNew(STranslationPickerEditWidget, OwnerTable, InItem)
```

<a id="sym-990098"></a>

## STranslationPickerFloatingWindow::GetPaintGeometry

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 641 · function

```
FPaintGeometry STranslationPickerFloatingWindow::GetPaintGeometry(const TSharedPtr<SWidget> & PickedWidget,const FWidgetPath & PickedPath,bool IsToolTip) const
```

AST · строки 641–678

```
643 Объявляет — FVector2f OffsetTooltip(0.0f);
644 Объявляет — FVector2f OffsetMenu(0.0f);
646 Если (IsToolTip)
648   Объявляет — const TSharedPtr<FSlateUser> SlateUser = FSlateApplication::Get().GetUser(0);
649   Записывает в OffsetTooltip значение SlateUser->GetTooltipPosition()
651 Иначе
651   Если (PickedPath.GetDeepestWindow()->GetType() == EWindowType::Menu)
653     Объявляет — const FArrangedWidget& ArrangedWidget = PickedPath.Widgets[0];
654     Объявляет — FPaintGeometry GeomPaint = PickedPath.Widgets[0].Geometry.ToPaintGeometry();
655     Объявляет — const FSlateRenderTransform& TransformPaint = GeomPaint.GetAccumulatedRenderTransform();
656     Записывает в OffsetMenu значение FVector2f(TransformPaint.GetTranslation())
659 Объявляет — FPaintGeometry PaintGeometry;
660 Если (IsToolTip)
662   Объявляет — FSlateLayoutTransform TransformTooltip = FSlateLayoutTransform(OffsetTooltip);
663   Вызывает PaintGeometry.AppendTransform(TransformTooltip)
665 Иначе
667   Объявляет — FSlateLayoutTransform TransformMenu = FSlateLayoutTransform(OffsetMenu);
669   Объявляет — TSharedRef<SWidget> PickedWidgetRef = PickedWidget.ToSharedRef();
670   Объявляет — bool bFound = GetGeometry(PickedWidgetRef, PaintGeometry, TransformMenu);
671   Если (!bFound)
673     Записывает в PaintGeometry значение PickedWidget->GetPaintSpaceGeometry().ToPaintGeometry(TransformMenu)
677 Возвращает PaintGeometry
```

<a id="sym-990099"></a>

## STranslationPickerFloatingWindow::GetGeometry

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 680 · function

```
bool STranslationPickerFloatingWindow::GetGeometry(const TSharedRef<const SWidget> & Widget,FPaintGeometry & PaintGeometry,const FSlateLayoutTransform & TransformOffset) const
```

AST · строки 680–714

```
682 Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(Widget);
683 Если (!WidgetWindow.IsValid())
685   Возвращает false
688 Цикл с условием — while (WidgetWindow->GetParentWidget().IsValid())
690   Объявляет — TSharedRef<SWidget> CurrentWidget = WidgetWindow->GetParentWidget().ToSharedRef();
691   Объявляет — TSharedPtr<SWindow> ParentWidgetWindow = FSlateApplication::Get().FindWidgetWindow(CurrentWidget);
692   Если (!ParentWidgetWindow.IsValid())
694     Выходит из ближайшего цикла или switch — break;
696   Записывает в WidgetWindow значение ParentWidgetWindow
699 Объявляет — TSharedRef<SWindow> CurrentWindowRef = WidgetWindow.ToSharedRef();
701 Объявляет — FWidgetPath WidgetPath;
702 Если (FSlateApplication::Get().GeneratePathToWidgetUnchecked(Widget, WidgetPath))
704   Объявляет — FArrangedWidget ArrangedWidget = WidgetPath.FindArrangedWidget(Widget).Get(FArrangedWidget::GetNullWidget());
705   Вызывает ArrangedWidget.Geometry.AppendTransform(FSlateLayoutTransform(Inverse(CurrentWindowRef->GetPositionInScreen())))
706   Вызывает ArrangedWidget.Geometry.AppendTransform(TransformOffset)
708   Объявляет — const FVector2D InflateAmount = FVector2D(1, 1) / FVector2D(ArrangedWidget.Geometry.GetAccumulatedRenderTransform().GetMatrix().GetScale().GetVector());
709   Записывает в PaintGeometry значение ArrangedWidget.Geometry.ToInflatedPaintGeometry(InflateAmount)
710   Возвращает true
713 Возвращает false
```

<a id="sym-990100"></a>

## STranslationPickerOverlay::OnPaint

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.cpp, строка 716 · function

```
int32 STranslationPickerOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 716–743

```
718 Если (!TranslationPickerManager::bDrawBoxes)
720   Возвращает LayerId
723 Записывает в LayerId значение SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
725 Объявляет — static const FName DebugBorderBrush = TEXT("Debug.Border");
726 Объявляет — const FSlateBrush* Brush = FCoreStyle::Get().GetBrush(DebugBorderBrush);
727 Объявляет — const FLinearColor BoxColorYellow = FLinearColor::Yellow;
729 Объявляет — const TArray<FTranslationPickerTextAndGeom>& PickedTexts = TranslationPickerManager::PickedTexts;
731 Цикл — for (int32 i = 0; i < PickedTexts.Num(); ++i)
733   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, PickedTexts[i].Geometry, Brush, ESlateDrawEffect::None, BoxColorYellow)
742 Возвращает LayerId
```

<a id="sym-990101"></a>

## STranslationPickerFloatingWindow::SLATE_BEGIN_ARGS

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 32 · function

```
STranslationPickerFloatingWindow::SLATE_BEGIN_ARGS(STranslationPickerFloatingWindow)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-990102"></a>

## STranslationPickerFloatingWindow::SLATE_ARGUMENT

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 34 · prototype

```
STranslationPickerFloatingWindow::SLATE_ARGUMENT(TWeakPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-990103"></a>

## STranslationPickerFloatingWindow::Construct

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 40 · prototype

```
void STranslationPickerFloatingWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0991.md#sym-990078)

<a id="sym-990104"></a>

## STranslationPickerFloatingWindow::Close

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 45 · prototype

```
FReply STranslationPickerFloatingWindow::Close()
```

[Разбор связанной реализации](symbols-0991.md#sym-990080)

<a id="sym-990105"></a>

## STranslationPickerFloatingWindow::Exit

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 47 · prototype

```
FReply STranslationPickerFloatingWindow::Exit()
```

[Разбор связанной реализации](symbols-0991.md#sym-990081)

<a id="sym-990106"></a>

## STranslationPickerFloatingWindow::Tick

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 49 · prototype

```
void STranslationPickerFloatingWindow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0991.md#sym-990082)

<a id="sym-990107"></a>

## STranslationPickerFloatingWindow::PickTextFromWidget

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 52 · prototype

```
void STranslationPickerFloatingWindow::PickTextFromWidget(TSharedRef<SWidget> Widget,const FWidgetPath & Path,bool IsToolTip)
```

[Разбор связанной реализации](symbols-0991.md#sym-990088)

Комментарий исходника

```
Pull the FText reference out of an SWidget
```

<a id="sym-990108"></a>

## STranslationPickerFloatingWindow::PickTextFromChildWidgets

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 55 · prototype

```
void STranslationPickerFloatingWindow::PickTextFromChildWidgets(TSharedRef<SWidget> Widget,const FWidgetPath & Path,bool IsToolTip)
```

[Разбор связанной реализации](symbols-0991.md#sym-990092)

Комментарий исходника

```
Pull the FText reference out of the child widgets of an SWidget
```

<a id="sym-990109"></a>

## STranslationPickerFloatingWindow::SwitchToEditWindow

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 58 · prototype

```
bool STranslationPickerFloatingWindow::SwitchToEditWindow()
```

[Разбор связанной реализации](symbols-0991.md#sym-990093)

Комментарий исходника

```
Switch from floating window to edit window
```

<a id="sym-990110"></a>

## STranslationPickerFloatingWindow::GetNearestPoint

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 61 · prototype

```
FVector2f STranslationPickerFloatingWindow::GetNearestPoint(const FSlateRect & Rect,const FVector2f & Point,bool & Contains)
```

[Разбор связанной реализации](symbols-0991.md#sym-990084)

Комментарий исходника

```
Find the nearest point on the rectangle, and whether it is contained in the rect
```

<a id="sym-990111"></a>

## STranslationPickerFloatingWindow::DistSquaredToRect

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 63 · prototype

```
float STranslationPickerFloatingWindow::DistSquaredToRect(const FSlateRect & Rect,const FVector2f & Point,bool & Contains)
```

[Разбор связанной реализации](symbols-0991.md#sym-990085)

<a id="sym-990112"></a>

## STranslationPickerFloatingWindow::IsNearlyEqual

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 65 · prototype

```
bool STranslationPickerFloatingWindow::IsNearlyEqual(const FSlateRect & RectLHS,const FSlateRect & RectRHS)
```

[Разбор связанной реализации](symbols-0991.md#sym-990086)

<a id="sym-990113"></a>

## STranslationPickerFloatingWindow::GetRect

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 67 · prototype

```
FSlateRect STranslationPickerFloatingWindow::GetRect(const FPaintGeometry & Geometry)
```

[Разбор связанной реализации](symbols-0991.md#sym-990087)

<a id="sym-990114"></a>

## STranslationPickerFloatingWindow::UpdateListItems

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 70 · prototype

```
void STranslationPickerFloatingWindow::UpdateListItems()
```

[Разбор связанной реализации](symbols-0991.md#sym-990096)

Комментарий исходника

```
Update text list items
```

<a id="sym-990115"></a>

## STranslationPickerFloatingWindow::SetViewportMouseIgnoreLook

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 73 · prototype

```
void STranslationPickerFloatingWindow::SetViewportMouseIgnoreLook(bool bLookIgnore)
```

[Разбор связанной реализации](symbols-0991.md#sym-990094)

Комментарий исходника

```
Toggle 3D viewport mouse turning
```

<a id="sym-990116"></a>

## STranslationPickerFloatingWindow::GetWorld

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 76 · prototype

```
UWorld * STranslationPickerFloatingWindow::GetWorld() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990095)

Комментарий исходника

```
Get world from editor or engine
```

<a id="sym-990117"></a>

## STranslationPickerFloatingWindow::GetPaintGeometry

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 78 · prototype

```
FPaintGeometry STranslationPickerFloatingWindow::GetPaintGeometry(const TSharedPtr<SWidget> & PickedWidget,const FWidgetPath & PickedPath,bool IsToolTip) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990098)

<a id="sym-990118"></a>

## STranslationPickerFloatingWindow::GetGeometry

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 80 · prototype

```
bool STranslationPickerFloatingWindow::GetGeometry(const TSharedRef<const SWidget> & Widget,FPaintGeometry & PaintGeometry,const FSlateLayoutTransform & TransformOffset) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990099)

<a id="sym-990119"></a>

## STranslationPickerFloatingWindow::TextListView_OnGenerateWidget

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 82 · prototype

```
TSharedRef<ITableRow> STranslationPickerFloatingWindow::TextListView_OnGenerateWidget(TSharedPtr<FTranslationPickerTextItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0991.md#sym-990097)

<a id="sym-990120"></a>

## STranslationPickerOverlay::SLATE_BEGIN_ARGS

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 111 · function

```
STranslationPickerOverlay::SLATE_BEGIN_ARGS(STranslationPickerOverlay)
```

Выполняет присваивание _Visibility из EVisibility::HitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в _Visibility значение EVisibility::HitTestInvisible
```

<a id="sym-990121"></a>

## STranslationPickerOverlay::SLATE_END_ARGS

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 116 · function

```
STranslationPickerOverlay::SLATE_END_ARGS()
```

Границы Ctags · строки 116–118

```
118 Пустое тело функции.
```

<a id="sym-990122"></a>

## STranslationPickerOverlay::OnPaint

Source/Developer/TranslationEditor/Private/TranslationPickerFloatingWindow.h, строка 121 · prototype

```
int32 STranslationPickerOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990100)

<a id="sym-990123"></a>

## STranslationWidgetPicker::Construct

Source/Developer/TranslationEditor/Private/TranslationPickerWidget.cpp, строка 36 · function

```
void STranslationWidgetPicker::Construct(const FArguments & InArgs)
```

AST · строки 36–109

```
41 Объявляет — TSharedRef< SWidget > IconWidget = SNew(SImage) .Image(FAppStyle::GetBrush("TranslationEditor.TranslationPicker"));
46 Объявляет — FName StyleSet = FAppStyle::GetAppStyleSetName();
47 Объявляет — FName StyleName = "Toolbar";
49 Объявляет — FText ToolTipText = LOCTEXT("TranslationPickerTooltip", "Open the Translation Picker");
52 Объявляет — TSharedRef< SWidget > ButtonContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SVerticalBox) // Icon image + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) // Center the icon horizontally, so that large labels don't stretch out the artwork [ IconWidget ] // Label text + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Center) // Center the label text horizontally [ SNew(STextBlock) .Text(LOCTEXT("TranslationPicker", "Translation Picker")) .TextStyle(FAppStyle::Get(), FName("ToolBar.Label")) // Smaller font for tool tip labels .ShadowOffset(FVector2D::UnitVector) ] ];
81 Объявляет — FName CheckboxStyle = ISlateStyle::Join(StyleName, ".SToolBarButtonBlock.CheckBox.Padding");
83 Операция — ChildSlot [ // Create a check box SNew(SCheckBox) // Use the tool bar style for this check box .Style(FAppStyle::Get(), "ToolBar.ToggleButton") // User will have set the focusable attribute for the block, honor it .IsFocusable(false) // Pass along the block's tool-tip string
			.ToolTip(SNew(SToolTip).Text(ToolTipText))
			[
				ButtonContent
			]

			// Bind the button's "on checked" event to our object's method for this
			.OnCheckStateChanged(this, &STranslationWidgetPicker::OnCheckStateChanged)


				// Bind the check box's "checked" state to our user interface action .IsChecked(this, &STranslationWidgetPicker::IsChecked) .Padding(FAppStyle::Get().GetMargin(CheckboxStyle)) ]
```

<a id="sym-990124"></a>

## STranslationWidgetPicker::IsChecked

Source/Developer/TranslationEditor/Private/TranslationPickerWidget.cpp, строка 111 · function

```
ECheckBoxState STranslationWidgetPicker::IsChecked() const
```

AST · строки 111–114

```
113 Возвращает TranslationPickerManager::IsPickerWindowOpen() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-990125"></a>

## STranslationWidgetPicker::OnCheckStateChanged

Source/Developer/TranslationEditor/Private/TranslationPickerWidget.cpp, строка 116 · function

```
void STranslationWidgetPicker::OnCheckStateChanged(const ECheckBoxState NewCheckedState)
```

AST · строки 116–126

```
118 Если (TranslationPickerManager::IsPickerWindowOpen())
120   Вызывает TranslationPickerManager::ClosePickerWindow()
122 Иначе
124   Вызывает TranslationPickerManager::OpenPickerWindow()
```

<a id="sym-990126"></a>

## TranslationPickerManager::OpenPickerWindow

Source/Developer/TranslationEditor/Private/TranslationPickerWidget.cpp, строка 134 · function

```
bool TranslationPickerManager::OpenPickerWindow()
```

AST с фрагментами · строки 134–199

```
136 Если (!FSlateApplicationBase::IsInitialized())
138   Возвращает false
141 Если (PickerWindow.IsValid() || PickerWindowWidget.IsValid())
143   Возвращает false
146 Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
150 Объявляет — TSharedRef<SWindow> NewWindow = SWindow::MakeCursorDecorator();
151 Вызывает NewWindow->SetSizingRule(ESizingRule::FixedSize)
153 Вызывает NewWindow->Resize(FVector2f(STranslationPickerEditWindow::DefaultEditWindowWidth, STranslationPickerEditWindow::DefaultEditWindowHeight))
154 Вызывает NewWindow->MoveWindowTo(FSlateApplication::Get().GetCursorPos())
155 Записывает в PickerWindow значение NewWindow
157 Вызывает NewWindow->SetContent( SAssignNew(PickerWindowWidget, STranslationPickerFloatingWindow) .ParentWindow(NewWindow))
161 Если (RootWindow.IsValid())
163   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewWindow, RootWindow.ToSharedRef())
165 Иначе
167   Вызывает FSlateApplication::Get().AddWindow(NewWindow)
172 Если (!MainWindowOverlay.IsValid())
174   Записывает в MainWindowOverlay значение SNew(STranslationPickerOverlay)
176   Ветка препроцессора — #if WITH_EDITOR
177     Если (GIsEditor && IsValid(GEditor))
179       Операция — RootWindow->AddOverlaySlot() [ MainWindowOverlay.ToSharedRef() ]
184     Фрагмент с неоднозначным синтаксисом — else
186   Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
188     Если (TSharedPtr<SWindow> GameViewportWindow = GameEngine->GameViewportWindow.Pin())
190       Операция — GameViewportWindow->AddOverlaySlot() [ MainWindowOverlay.ToSharedRef() ]
198 Возвращает true
```

<a id="sym-990127"></a>

## TranslationPickerManager::ClosePickerWindow

Source/Developer/TranslationEditor/Private/TranslationPickerWidget.cpp, строка 201 · function

```
void TranslationPickerManager::ClosePickerWindow()
```

AST · строки 201–209

```
203 Если (FSlateApplication::IsInitialized())
205   Вызывает FSlateApplication::Get().RequestDestroyWindow(PickerWindow.ToSharedRef())
208 Вызывает ResetPickerWindow()
```

<a id="sym-990128"></a>

## TranslationPickerManager::ResetPickerWindow

Source/Developer/TranslationEditor/Private/TranslationPickerWidget.cpp, строка 211 · function

```
void TranslationPickerManager::ResetPickerWindow()
```

AST · строки 211–216

```
213 Вызывает PickerWindow.Reset()
215 Вызывает PickerWindowWidget.Reset()
```

<a id="sym-990129"></a>

## TranslationPickerManager::RemoveOverlay

Source/Developer/TranslationEditor/Private/TranslationPickerWidget.cpp, строка 218 · function

```
void TranslationPickerManager::RemoveOverlay()
```

AST · строки 218–239

```
220 Если (!MainWindowOverlay.IsValid())
222   Завершает вызов без значения
225 Ветка препроцессора — #if WITH_EDITOR
226   Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
227   Вызывает RootWindow->RemoveOverlaySlot(MainWindowOverlay.ToSharedRef())
228   Вызывает MainWindowOverlay.Reset()
229   Ветка препроцессора — #else
230     Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
232       Если (TSharedPtr<SWindow> GameViewportWindow = GameEngine->GameViewportWindow.Pin())
234         Вызывает GameViewportWindow->RemoveOverlaySlot(MainWindowOverlay.ToSharedRef())
235         Вызывает MainWindowOverlay.Reset()
```

<a id="sym-990130"></a>

## TranslationPickerManager::IsPickerWindowOpen

Source/Developer/TranslationEditor/Private/TranslationPickerWidget.h, строка 31 · function

```
bool TranslationPickerManager::IsPickerWindowOpen()
```

Возвращает результат PickerWindow.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает PickerWindow.IsValid()
```

<a id="sym-990131"></a>

## TranslationPickerManager::OpenPickerWindow

Source/Developer/TranslationEditor/Private/TranslationPickerWidget.h, строка 33 · prototype

```
bool TranslationPickerManager::OpenPickerWindow()
```

[Разбор связанной реализации](symbols-0991.md#sym-990126)

<a id="sym-990132"></a>

## TranslationPickerManager::ClosePickerWindow

Source/Developer/TranslationEditor/Private/TranslationPickerWidget.h, строка 35 · prototype

```
void TranslationPickerManager::ClosePickerWindow()
```

[Разбор связанной реализации](symbols-0991.md#sym-990127)

<a id="sym-990133"></a>

## TranslationPickerManager::ResetPickerWindow

Source/Developer/TranslationEditor/Private/TranslationPickerWidget.h, строка 37 · prototype

```
void TranslationPickerManager::ResetPickerWindow()
```

[Разбор связанной реализации](symbols-0991.md#sym-990128)

<a id="sym-990134"></a>

## TranslationPickerManager::RemoveOverlay

Source/Developer/TranslationEditor/Private/TranslationPickerWidget.h, строка 39 · prototype

```
void TranslationPickerManager::RemoveOverlay()
```

[Разбор связанной реализации](symbols-0991.md#sym-990129)

<a id="sym-990135"></a>

## STranslationWidgetPicker::SLATE_BEGIN_ARGS

Source/Developer/TranslationEditor/Private/TranslationPickerWidget.h, строка 46 · function

```
STranslationWidgetPicker::SLATE_BEGIN_ARGS(STranslationWidgetPicker)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-990136"></a>

## STranslationWidgetPicker::SLATE_END_ARGS

Source/Developer/TranslationEditor/Private/TranslationPickerWidget.h, строка 48 · prototype

```
STranslationWidgetPicker::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-990137"></a>

## STranslationWidgetPicker::IsChecked

Source/Developer/TranslationEditor/Private/TranslationPickerWidget.h, строка 59 · prototype

```
ECheckBoxState STranslationWidgetPicker::IsChecked() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990124)

Комментарий исходника

```
Called by slate to determine if this button should appear checked

@return ECheckBoxState::Checked if it should be checked, ECheckBoxState::Unchecked if not.
```

<a id="sym-990138"></a>

## STranslationWidgetPicker::OnCheckStateChanged

Source/Developer/TranslationEditor/Private/TranslationPickerWidget.h, строка 64 · prototype

```
void STranslationWidgetPicker::OnCheckStateChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0991.md#sym-990125)

Комментарий исходника

```
Called by Slate when this tool bar check box button is toggled
```

<a id="sym-990139"></a>

## FTranslationPickerTextAndGeom::FTranslationPickerTextAndGeom

Source/Developer/TranslationEditor/Private/TranslationPickerWidget.h, строка 72 · function

```
FTranslationPickerTextAndGeom::FTranslationPickerTextAndGeom(const FText & InText,const FPaintGeometry & InGeometry)
```

AST · строки 72–76

```
73 Инициализирует — : Text(InText) , Geometry(InGeometry)
75 Пустое тело функции.
```

<a id="sym-990140"></a>

## UTranslationUnit::UTranslationUnit

Source/Developer/TranslationEditor/Private/TranslationUnit.cpp, строка 11 · function

```
UTranslationUnit::UTranslationUnit(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-990141"></a>

## UTranslationUnit::PostEditChangeProperty

Source/Developer/TranslationEditor/Private/TranslationUnit.cpp, строка 18 · function

```
void UTranslationUnit::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 18–31

```
20 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
22 Объявляет — const FName Name = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
24 Если (Name == GET_MEMBER_NAME_CHECKED(UTranslationUnit, Translation))
27   Записывает в HasBeenReviewed значение true
30 Вызывает TranslationUnitPropertyChangedEvent.Broadcast(Name)
```

<a id="sym-990142"></a>

## FTranslationChange::GENERATED_USTRUCT_BODY

Source/Developer/TranslationEditor/Private/TranslationUnit.h, строка 20 · prototype

```
FTranslationChange::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-990143"></a>

## FTranslationContextInfo::GENERATED_USTRUCT_BODY

Source/Developer/TranslationEditor/Private/TranslationUnit.h, строка 44 · prototype

```
FTranslationContextInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-990144"></a>

## UTranslationUnit::DECLARE_EVENT_OneParam

Source/Developer/TranslationEditor/Private/TranslationUnit.h, строка 110 · prototype

```
UTranslationUnit::DECLARE_EVENT_OneParam(UTranslationUnit,FTranslationUnitPropertyChangedEvent,FName)
```

Явное объявление · строки 110–110

```
Объявляет событие. Аргументы объявления — (UTranslationUnit,FTranslationUnitPropertyChangedEvent,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-990145"></a>

## UTranslationUnit::OnPropertyChanged

Source/Developer/TranslationEditor/Private/TranslationUnit.h, строка 111 · function

```
FTranslationUnitPropertyChangedEvent & UTranslationUnit::OnPropertyChanged()
```

Границы Ctags · строки 111–111

```
111 Возвращает TranslationUnitPropertyChangedEvent
```

<a id="sym-990146"></a>

## UTranslationUnit::PostEditChangeProperty

Source/Developer/TranslationEditor/Private/TranslationUnit.h, строка 122 · prototype

```
void UTranslationUnit::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0991.md#sym-990141)

Комментарий исходника

```
Called when a property on this object has been modified externally

@param PropertyThatChanged the property that was modified
```

<a id="sym-990147"></a>

## ITranslationEditor::OpenTranslationPicker

Source/Developer/TranslationEditor/Public/ITranslationEditor.h, строка 18 · prototype

```
void ITranslationEditor::OpenTranslationPicker()
```

[Разбор связанной реализации](symbols-0990.md#sym-989858)

<a id="sym-990148"></a>

## ITranslationEditor::OpenTranslationEditor

Source/Developer/TranslationEditor/Public/ITranslationEditor.h, строка 21 · prototype

```
void ITranslationEditor::OpenTranslationEditor(const FString & InManifestFile,const FString & InNativeArchiveFile,const FString & InArchiveFileToEdit)
```

[Разбор связанной реализации](symbols-0990.md#sym-989853)

<a id="sym-990149"></a>

## ITranslationEditor::OpenTranslationEditor

Source/Developer/TranslationEditor/Public/ITranslationEditor.h, строка 22 · prototype

```
void ITranslationEditor::OpenTranslationEditor(ULocalizationTarget * const LocalizationTarget,const FString & CultureToEdit)
```

[Разбор связанной реализации](symbols-0990.md#sym-989854)

<a id="sym-990150"></a>

## ITranslationEditor::ITranslationEditor

Source/Developer/TranslationEditor/Public/ITranslationEditor.h, строка 24 · function

```
ITranslationEditor::ITranslationEditor(const FString & InManifestFile,const FString & InArchiveFile,ULocalizationTarget * const InAssociatedLocalizationTarget)
```

AST · строки 24–28

```
25 Инициализирует — : ManifestFilePath(InManifestFile) , ArchiveFilePath(InArchiveFile) , AssociatedLocalizationTarget(InAssociatedLocalizationTarget)
28 Пустое тело функции.
```

<a id="sym-990151"></a>

## ITranslationEditor::OnClose

Source/Developer/TranslationEditor/Public/ITranslationEditor.h, строка 30 · prototype

```
void ITranslationEditor::OnClose()
```

[Разбор связанной реализации](symbols-0990.md#sym-989857)

<a id="sym-990152"></a>

## ITranslationEditor::RegisterTranslationEditor

Source/Developer/TranslationEditor/Public/ITranslationEditor.h, строка 47 · prototype

```
void ITranslationEditor::RegisterTranslationEditor()
```

[Разбор связанной реализации](symbols-0990.md#sym-989855)

Комментарий исходника

```
Called on open to add this to our list of open translation editors
```

<a id="sym-990153"></a>

## ITranslationEditor::UnregisterTranslationEditor

Source/Developer/TranslationEditor/Public/ITranslationEditor.h, строка 50 · prototype

```
void ITranslationEditor::UnregisterTranslationEditor()
```

[Разбор связанной реализации](symbols-0990.md#sym-989856)

Комментарий исходника

```
Called on close to remove this from our list of open translation editors
```

<a id="sym-990154"></a>

## FTranslationEditorMenu::SetupTranslationEditorMenu

Source/Developer/TranslationEditor/Public/TranslationEditorMenu.h, строка 19 · prototype

```
void FTranslationEditorMenu::SetupTranslationEditorMenu(TSharedPtr<FExtender> Extender,FTranslationEditor & TranslationEditor)
```

[Разбор связанной реализации](symbols-0991.md#sym-990007)

<a id="sym-990155"></a>

## FTranslationEditorMenu::SetupTranslationEditorToolbar

Source/Developer/TranslationEditor/Public/TranslationEditorMenu.h, строка 20 · prototype

```
void FTranslationEditorMenu::SetupTranslationEditorToolbar(TSharedPtr<FExtender> Extender,FTranslationEditor & TranslationEditor)
```

[Разбор связанной реализации](symbols-0991.md#sym-990010)

<a id="sym-990156"></a>

## FTranslationEditorMenu::FillTranslationMenu

Source/Developer/TranslationEditor/Public/TranslationEditorMenu.h, строка 24 · prototype

```
void FTranslationEditorMenu::FillTranslationMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0991.md#sym-990006)

<a id="sym-990157"></a>

## FTranslationEditorCommands::FTranslationEditorCommands

Source/Developer/TranslationEditor/Public/TranslationEditorMenu.h, строка 32 · function

```
FTranslationEditorCommands::FTranslationEditorCommands()
```

AST · строки 32–35

```
33 Инициализирует — : TCommands<FTranslationEditorCommands>("TranslationEditor", NSLOCTEXT("Contexts", "TranslationEditor", "Translation Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
34 Пустое тело функции.
```

<a id="sym-990158"></a>

## FTranslationEditorCommands::RegisterCommands

Source/Developer/TranslationEditor/Public/TranslationEditorMenu.h, строка 63 · prototype

```
void FTranslationEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0991.md#sym-990012)

Комментарий исходника

```
Initialize commands
```

<a id="sym-990159"></a>

## FTranslationEditorModule::StartupModule

Source/Developer/TranslationEditor/Public/TranslationEditorModule.h, строка 23 · prototype

```
void FTranslationEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0991.md#sym-990014)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-990160"></a>

## FTranslationEditorModule::ShutdownModule

Source/Developer/TranslationEditor/Public/TranslationEditorModule.h, строка 24 · prototype

```
void FTranslationEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0991.md#sym-990015)

<a id="sym-990161"></a>

## FTranslationEditorModule::OpenTranslationPicker

Source/Developer/TranslationEditor/Public/TranslationEditorModule.h, строка 30 · prototype

```
void FTranslationEditorModule::OpenTranslationPicker()
```

[Разбор связанной реализации](symbols-0991.md#sym-990018)

Комментарий исходника

```
Open the translation picker.
@note Alias for ITranslationEditor::OpenTranslationPicker.
```

<a id="sym-990162"></a>

## FTranslationEditorModule::CreateTranslationEditor

Source/Developer/TranslationEditor/Public/TranslationEditorModule.h, строка 43 · prototype

```
TSharedRef<FTranslationEditor> FTranslationEditorModule::CreateTranslationEditor(const FString & ManifestFile,const FString & NativeArchiveFile,const FString & ArchiveFileToEdit,bool & OutLoadedSuccessfully)
```

[Разбор связанной реализации](symbols-0991.md#sym-990016)

Комментарий исходника

```
Creates an instance of translation editor object.  Only virtual so that it can be called across the DLL boundary.

@param ManifestFile			The path to the manifest file to be used for contexts.
@param NativeArchiveFile		The path to the archive file for the native language.
@param ArchiveFileToEdit		The path to the archive file to be viewed and edited.
@param OutLoadedSuccessfully	Whether or not the translation editor was able to load successfully from the .manifest and .archive files

@return	The new instance of the translation editor
```

<a id="sym-990163"></a>

## FTranslationEditorModule::CreateTranslationEditor

Source/Developer/TranslationEditor/Public/TranslationEditorModule.h, строка 54 · prototype

```
TSharedRef<FTranslationEditor> FTranslationEditorModule::CreateTranslationEditor(ULocalizationTarget * const LocalizationTarget,const FString & CultureToEdit,bool & OutLoadedSuccessfully)
```

[Разбор связанной реализации](symbols-0991.md#sym-990017)

Комментарий исходника

```
Creates an instance of translation editor object.  Only virtual so that it can be called across the DLL boundary.

@param LocalizationTarget	The localization target whose data is to be used and edited.
@param CultureToEdit			The name of a supported culture of the localization target, whose archives should be edited.
@param OutLoadedSuccessfully	Whether or not the translation editor was able to load successfully from the .manifest and .archive files

@return	The new instance of the translation editor
```

<a id="sym-990164"></a>

## FTranslationEditorModule::GetMenuExtensibilityManager

Source/Developer/TranslationEditor/Public/TranslationEditorModule.h, строка 58 · function

```
TSharedPtr<FExtensibilityManager> FTranslationEditorModule::GetMenuExtensibilityManager()
```

AST · строки 58–58

```
58 Возвращает MenuExtensibilityManager
```

<a id="sym-990165"></a>

## FTranslationEditorModule::GetToolbarExtensibilityManager

Source/Developer/TranslationEditor/Public/TranslationEditorModule.h, строка 59 · function

```
TSharedPtr<FExtensibilityManager> FTranslationEditorModule::GetToolbarExtensibilityManager()
```

AST · строки 59–59

```
59 Возвращает ToolbarExtensibilityManager
```

<a id="sym-990166"></a>

## FTreeMapAttributeData::FTreeMapAttributeData

Source/Developer/TreeMap/Public/ITreeMap.h, строка 31 · function

```
FTreeMapAttributeData::FTreeMapAttributeData()
```

AST · строки 31–34

```
32 Инициализирует — : Value( NAME_None )
33 Пустое тело функции.
```

<a id="sym-990167"></a>

## FTreeMapAttributeData::FTreeMapAttributeData

Source/Developer/TreeMap/Public/ITreeMap.h, строка 37 · function

```
FTreeMapAttributeData::FTreeMapAttributeData(const FName InitValue)
```

AST · строки 37–40

```
38 Инициализирует — : Value( InitValue )
39 Пустое тело функции.
```

<a id="sym-990168"></a>

## FTreeMapNodeData::FTreeMapNodeData

Source/Developer/TreeMap/Public/ITreeMap.h, строка 97 · function

```
FTreeMapNodeData::FTreeMapNodeData()
```

AST · строки 97–103

```
98 Инициализирует — : Size( 0.0 ), BackgroundBrush( nullptr ), Color( FLinearColor::White ), Parent( NULL )
102 Пустое тело функции.
```

<a id="sym-990169"></a>

## FTreeMapNodeData::operator ==

Source/Developer/TreeMap/Public/ITreeMap.h, строка 105 · function

```
bool FTreeMapNodeData::operator ==(const FTreeMapNodeData & Other) const
```

AST · строки 105–113

```
107 Если (!LogicalName.IsEmpty() || !Other.LogicalName.IsEmpty())
109   Возвращает LogicalName == Other.LogicalName
112 Возвращает Name == Other.Name && Name2 == Other.Name2 && CenterText == Other.CenterText
```

<a id="sym-990170"></a>

## FTreeMapNodeData::operator !=

Source/Developer/TreeMap/Public/ITreeMap.h, строка 115 · function

```
bool FTreeMapNodeData::operator !=(const FTreeMapNodeData & Other) const
```

AST · строки 115–118

```
117 Возвращает !(*this == Other)
```

<a id="sym-990171"></a>

## FTreeMapNodeData::IsLeafNode

Source/Developer/TreeMap/Public/ITreeMap.h, строка 121 · function

```
bool FTreeMapNodeData::IsLeafNode() const
```

AST · строки 121–124

```
123 Возвращает Children.Num() == 0
```

<a id="sym-990172"></a>

## FTreeMapNodeData::CopyNodeInto

Source/Developer/TreeMap/Public/ITreeMap.h, строка 127 · function

```
void FTreeMapNodeData::CopyNodeInto(FTreeMapNodeData & NodeCopy) const
```

AST · строки 127–147

```
129 Записывает в NodeCopy.LogicalName значение this->LogicalName
130 Записывает в NodeCopy.Name значение this->Name
131 Записывает в NodeCopy.Name2 значение this->Name2
132 Записывает в NodeCopy.CenterText значение this->CenterText
133 Записывает в NodeCopy.BackgroundBrush значение this->BackgroundBrush
134 Записывает в NodeCopy.Size значение this->Size
135 Записывает в NodeCopy.Color значение this->Color
136 Записывает в NodeCopy.HashTags значение this->HashTags
138 Цикл — for( auto HashIter( this->Attributes.CreateConstIterator() ); HashIter; ++HashIter )
140   Объявляет — FTreeMapAttributeDataRef AttributeDataCopy( new FTreeMapAttributeData() );
141   Записывает в AttributeDataCopy->Value значение HashIter.Value()->Value
142   Вызывает NodeCopy.Attributes.Add( HashIter.Key(), AttributeDataCopy )
145 Вызывает NodeCopy.Children.Empty()
146 Записывает в NodeCopy.Parent значение this->Parent
```

<a id="sym-990173"></a>

## FTreeMapNodeData::CopyNodeRecursively

Source/Developer/TreeMap/Public/ITreeMap.h, строка 150 · function

```
FTreeMapNodeDataRef FTreeMapNodeData::CopyNodeRecursively() const
```

AST · строки 150–164

```
152 Объявляет — FTreeMapNodeDataRef NodeCopy = MakeShareable( new FTreeMapNodeData() );
154 Вызывает this->CopyNodeInto( *NodeCopy )
156 Перебор — for( const auto& ChildNode : this->Children )
158   Объявляет — const auto& ChildCopy = ChildNode->CopyNodeRecursively();
159   Вызывает NodeCopy->Children.Add( ChildCopy )
160   Записывает в ChildCopy->Parent значение &NodeCopy.Get()
163 Возвращает NodeCopy
```

<a id="sym-990174"></a>

## FTreeMapOptions::FTreeMapOptions

Source/Developer/TreeMap/Public/ITreeMap.h, строка 223 · function

```
FTreeMapOptions::FTreeMapOptions()
```

AST · строки 223–240

```
224 Инициализирует — : DisplayWidth( 1.0f ), DisplayHeight( 1.0f ), TreeMapType( ETreeMapType::Standard ), NameFont( FCoreStyle::Get().GetFontStyle( TEXT( "NormalText" ) ) ), Name2Font( FCoreStyle::Get().GetFontStyle( TEXT( "NormalText" ) ) ), CenterTextFont( FCoreStyle::Get().GetFontStyle( TEXT( "NormalText" ) ) ), FontSizeChangeBasedOnDepth( 1 ), TopLevelContainerOuterPadding( 0.0f ), NestedContainerOuterPadding( 0.0f ), ContainerInnerPadding( 0.0f ), MinimumInteractiveNodeSize( 0.0f ), MinimumVisibleNodeSize( 0.0f )
237 Записывает в NameFont.Size значение 12
238 Записывает в Name2Font.Size значение 8
239 Записывает в CenterTextFont.Size значение 24
```

<a id="sym-990175"></a>

## ITreeMap::GetVisuals

Source/Developer/TreeMap/Public/ITreeMap.h, строка 287 · prototype

```
TArray<FTreeMapNodeVisualInfo> ITreeMap::GetVisuals()
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-990176"></a>

## ITreeMap::CreateTreeMap

Source/Developer/TreeMap/Public/ITreeMap.h, строка 297 · prototype

```
TSharedRef<ITreeMap> ITreeMap::CreateTreeMap(const FTreeMapOptions & Options,const FTreeMapNodeDataRef & RootNodeData)
```

[Разбор связанной реализации](symbols-0991.md#sym-990308)

Комментарий исходника

```
Static: Creates a tree map object, given tree node source data

@param	Options			Configuration options for this tree map
@param	RootNodeData	The source data for the root of the tree

@return	The newly-created ITreeMap instance
```

<a id="sym-990177"></a>

## ITreeMap::ParseOPMLToTreeMapData

Source/Developer/TreeMap/Public/ITreeMap.h, строка 307 · prototype

```
FTreeMapNodeDataPtr ITreeMap::ParseOPMLToTreeMapData(const FString & OPMLFilePath,FString & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0991.md#sym-990309)

Комментарий исходника

```
Parses an OPML XML document and converts the outliner content to tree map node data

@param	OPMLFilePath		Path to the OPML file on disk
@param	OutErrorMessage		Error message string in the case that something went wrong

@return	The root tree node for the parsed data, or an invalid pointer if something went wrong
```

<a id="sym-990178"></a>

## ITreeMap::~ITreeMap

Source/Developer/TreeMap/Public/ITreeMap.h, строка 310 · prototype

```
ITreeMap::~ITreeMap()
```

Явное объявление · строки 310–310

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-990179"></a>

## FTreeMapAttributeValue::FTreeMapAttributeValue

Source/Developer/TreeMap/Public/ITreeMapCustomization.h, строка 36 · function

```
FTreeMapAttributeValue::FTreeMapAttributeValue()
```

AST · строки 36–41

```
37 Инициализирует — : Name(), NodeSize( 1.0f ), NodeColor( FLinearColor::White )
40 Пустое тело функции.
```

<a id="sym-990180"></a>

## FTreeMapAttributeValue::~FTreeMapAttributeValue

Source/Developer/TreeMap/Public/ITreeMapCustomization.h, строка 45 · prototype

```
FTreeMapAttributeValue::~FTreeMapAttributeValue()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-990181"></a>

## FTreeMapAttribute::FTreeMapAttribute

Source/Developer/TreeMap/Public/ITreeMapCustomization.h, строка 74 · function

```
FTreeMapAttribute::FTreeMapAttribute()
```

AST · строки 74–79

```
75 Инициализирует — : Name(), Values(), DefaultValue()
78 Пустое тело функции.
```

<a id="sym-990182"></a>

## FTreeMapAttribute::~FTreeMapAttribute

Source/Developer/TreeMap/Public/ITreeMapCustomization.h, строка 82 · prototype

```
FTreeMapAttribute::~FTreeMapAttribute()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-990183"></a>

## ITreeMapCustomization::GetName

Source/Developer/TreeMap/Public/ITreeMapCustomization.h, строка 97 · prototype

```
FName ITreeMapCustomization::GetName() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-990184"></a>

## ITreeMapCustomization::GetAttributes

Source/Developer/TreeMap/Public/ITreeMapCustomization.h, строка 100 · prototype

```
const TMap<FName,FTreeMapAttributePtr> & ITreeMapCustomization::GetAttributes() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-990185"></a>

## ITreeMapCustomization::GetDefaultSizeByAttribute

Source/Developer/TreeMap/Public/ITreeMapCustomization.h, строка 103 · function

```
FTreeMapAttributePtr ITreeMapCustomization::GetDefaultSizeByAttribute() const
```

AST · строки 103–103

```
103 Возвращает NULL
```

<a id="sym-990186"></a>

## ITreeMapCustomization::GetDefaultColorByAttribute

Source/Developer/TreeMap/Public/ITreeMapCustomization.h, строка 106 · function

```
FTreeMapAttributePtr ITreeMapCustomization::GetDefaultColorByAttribute() const
```

AST · строки 106–106

```
106 Возвращает NULL
```

<a id="sym-990187"></a>

## ITreeMapCustomization::ProcessHashTagsRecursively

Source/Developer/TreeMap/Public/ITreeMapCustomization.h, строка 114 · function

```
void ITreeMapCustomization::ProcessHashTagsRecursively(const FTreeMapNodeDataRef & Node) const
```

Границы Ctags · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-990188"></a>

## ITreeMapCustomization::~ITreeMapCustomization

Source/Developer/TreeMap/Public/ITreeMapCustomization.h, строка 117 · prototype

```
ITreeMapCustomization::~ITreeMapCustomization()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-990189"></a>

## STreeMap::DECLARE_DELEGATE_TwoParams

Source/Developer/TreeMap/Public/STreeMap.h, строка 31 · prototype

```
STreeMap::DECLARE_DELEGATE_TwoParams(FOnTreeMapNodeInteracted,FTreeMapNodeData &,const FPointerEvent &)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTreeMapNodeInteracted,FTreeMapNodeData &,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-990190"></a>

## STreeMap::SLATE_BEGIN_ARGS

Source/Developer/TreeMap/Public/STreeMap.h, строка 33 · function

```
STreeMap::SLATE_BEGIN_ARGS(STreeMap)
```

AST · строки 33–51

```
34 Инициализирует — : _AllowEditing( false ) , _BackgroundImage( FTreeMapStyle::Get().GetBrush( "TreeMap.Background" ) ) , _NodeBackground( FTreeMapStyle::Get().GetBrush( "TreeMap.NodeBackground" ) ) , _HoveredNodeBackground( FTreeMapStyle::Get().GetBrush( "TreeMap.HoveredNodeBackground" ) ) , _NameFont() , _Name2Font() , _CenterTextFont() , _BorderPadding( FTreeMapStyle::Get().GetVector( "TreeMap.BorderPadding" ) ) , _MinimumInteractiveTreeNodeSize( 64 * 64 ) , _MinimumVisibleTreeNodeSize( 6 * 6 ) , _NavigationTransitionTime( 0.25f ) , _TopLevelContainerOuterPadding( 4.0f ) , _NestedContainerOuterPadding( 0.0f ) , _ContainerInnerPadding( 4.0f ) , _ChildContainerTextPadding( 2.0f )
50 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-990191"></a>

## STreeMap::SLATE_ATTRIBUTE

Source/Developer/TreeMap/Public/STreeMap.h, строка 54 · prototype

```
STreeMap::SLATE_ATTRIBUTE(bool,AllowEditing)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Sets whether the user can edit the tree map interactively by dragging nodes around and typing new node labels
```

<a id="sym-990192"></a>

## STreeMap::SLATE_ATTRIBUTE

Source/Developer/TreeMap/Public/STreeMap.h, строка 72 · prototype

```
STreeMap::SLATE_ATTRIBUTE(FSlateFontInfo,CenterTextFont)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Font for any text that's centered inside the middle of the node.  Leaf nodes only.  Usually a bit larger.  Works just like NameFont
```

<a id="sym-990193"></a>

## STreeMap::SLATE_ATTRIBUTE

Source/Developer/TreeMap/Public/STreeMap.h, строка 75 · prototype

```
STreeMap::SLATE_ATTRIBUTE(FVector2D,BorderPadding)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Border Padding around fill bar
```

<a id="sym-990194"></a>

## STreeMap::SLATE_ARGUMENT

Source/Developer/TreeMap/Public/STreeMap.h, строка 81 · prototype

```
STreeMap::SLATE_ARGUMENT(int32,MinimumVisibleTreeNodeSize)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Minimum size in pixels of a tree node that we should bother including in the UI.  Below this size, you'll need to drill down to see the node.
```

<a id="sym-990195"></a>

## STreeMap::SLATE_ARGUMENT

Source/Developer/TreeMap/Public/STreeMap.h, строка 84 · prototype

```
STreeMap::SLATE_ARGUMENT(float,NavigationTransitionTime)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
How many seconds to animate the visual transition when the user navigates to a new tree node, or after a modification of the tree takes place
```

<a id="sym-990196"></a>

## STreeMap::SLATE_ARGUMENT

Source/Developer/TreeMap/Public/STreeMap.h, строка 87 · prototype

```
STreeMap::SLATE_ARGUMENT(float,TopLevelContainerOuterPadding)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
How many pixels of padding around the outside of the root-level tree node box.  Adding padding makes the tree look better, but you lose some sizing accuracy
```

<a id="sym-990197"></a>

## STreeMap::SLATE_ARGUMENT

Source/Developer/TreeMap/Public/STreeMap.h, строка 90 · prototype

```
STreeMap::SLATE_ARGUMENT(float,NestedContainerOuterPadding)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
How many pixels of padding around the outside of a non-root tree node's box.  Adding padding makes the tree look better, but you lose some sizing accuracy
```

<a id="sym-990198"></a>

## STreeMap::SLATE_ARGUMENT

Source/Developer/TreeMap/Public/STreeMap.h, строка 93 · prototype

```
STreeMap::SLATE_ARGUMENT(float,ContainerInnerPadding)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
How many pixels of spacing between the container and its child containers.  Adding padding makes the tree look better, but you lose some sizing accuracy
```

<a id="sym-990199"></a>

## STreeMap::SLATE_ARGUMENT

Source/Developer/TreeMap/Public/STreeMap.h, строка 96 · prototype

```
STreeMap::SLATE_ARGUMENT(float,ChildContainerTextPadding)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
How many pixels to pad text that's drawn inside of a container (not the top-level container, though)
```

<a id="sym-990200"></a>

## STreeMap::SLATE_EVENT

Source/Developer/TreeMap/Public/STreeMap.h, строка 100 · prototype

```
STreeMap::SLATE_EVENT(FOnTreeMapNodeInteracted,OnTreeMapNodeDoubleClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Optional delegate that fires when the node is double-clicked in the tree.  If you don't override this, the tree will use its
default handling of double-click, which will re-root the tree on the node under the cursor
```

<a id="sym-990201"></a>

## STreeMap::OnPaint

Source/Developer/TreeMap/Public/STreeMap.h, строка 117 · prototype

```
UE_API int32 STreeMap::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990242)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-990202"></a>

## STreeMap::ComputeDesiredSize

Source/Developer/TreeMap/Public/STreeMap.h, строка 118 · prototype

```
UE_API FVector2D STreeMap::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990243)

<a id="sym-990203"></a>

## STreeMap::Tick

Source/Developer/TreeMap/Public/STreeMap.h, строка 119 · prototype

```
UE_API void STreeMap::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0991.md#sym-990240)

<a id="sym-990204"></a>

## STreeMap::OnMouseButtonDown

Source/Developer/TreeMap/Public/STreeMap.h, строка 120 · prototype

```
UE_API FReply STreeMap::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0991.md#sym-990246)

<a id="sym-990205"></a>

## STreeMap::OnMouseButtonUp

Source/Developer/TreeMap/Public/STreeMap.h, строка 121 · prototype

```
UE_API FReply STreeMap::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0991.md#sym-990247)

<a id="sym-990206"></a>

## STreeMap::OnMouseMove

Source/Developer/TreeMap/Public/STreeMap.h, строка 122 · prototype

```
UE_API FReply STreeMap::OnMouseMove(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0991.md#sym-990244)

<a id="sym-990207"></a>

## STreeMap::OnMouseLeave

Source/Developer/TreeMap/Public/STreeMap.h, строка 123 · prototype

```
UE_API void STreeMap::OnMouseLeave(const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0991.md#sym-990245)

<a id="sym-990208"></a>

## STreeMap::OnMouseButtonDoubleClick

Source/Developer/TreeMap/Public/STreeMap.h, строка 124 · prototype

```
UE_API FReply STreeMap::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0991.md#sym-990248)

<a id="sym-990209"></a>

## STreeMap::OnMouseWheel

Source/Developer/TreeMap/Public/STreeMap.h, строка 125 · prototype

```
UE_API FReply STreeMap::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0991.md#sym-990249)

<a id="sym-990210"></a>

## STreeMap::SupportsKeyboardFocus

Source/Developer/TreeMap/Public/STreeMap.h, строка 126 · prototype

```
UE_API bool STreeMap::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990265)

<a id="sym-990211"></a>

## STreeMap::OnKeyDown

Source/Developer/TreeMap/Public/STreeMap.h, строка 127 · prototype

```
UE_API FReply STreeMap::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyboardEvent)
```

[Разбор связанной реализации](symbols-0991.md#sym-990266)

<a id="sym-990212"></a>

## STreeMap::SetTreeRoot

Source/Developer/TreeMap/Public/STreeMap.h, строка 136 · prototype

```
UE_API void STreeMap::SetTreeRoot(const FTreeMapNodeDataRef & NewRoot,const bool bShouldPlayTransition)
```

[Разбор связанной реализации](symbols-0991.md#sym-990250)

Комментарий исходника

```
Sets a new "active root" for the tree.  This is used to "drill down" to child tree nodes or "climb up" back to the root.
This also happens automatically when the user presses the mouse wheel to zoom in and out over nodes.

@param	NewRoot						The tree's new root.  This can be any node within the tree
@param	bShouldPlayTransition		If enabled, an animation will play
```

<a id="sym-990213"></a>

## STreeMap::CanZoomOut

Source/Developer/TreeMap/Public/STreeMap.h, строка 139 · prototype

```
UE_API bool STreeMap::CanZoomOut() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990252)

Комментарий исходника

```
Returns true if it is possible to zoom out
```

<a id="sym-990214"></a>

## STreeMap::ZoomOut

Source/Developer/TreeMap/Public/STreeMap.h, строка 142 · prototype

```
UE_API bool STreeMap::ZoomOut()
```

[Разбор связанной реализации](symbols-0991.md#sym-990253)

Комментарий исходника

```
Zooms out, setting root to it's parent if possible, returns false if not
```

<a id="sym-990215"></a>

## STreeMap::GetTreeRoot

Source/Developer/TreeMap/Public/STreeMap.h, строка 145 · prototype

```
UE_API FTreeMapNodeDataPtr STreeMap::GetTreeRoot() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990251)

Комментарий исходника

```
Returns the current tree root, which is the largest node visible
```

<a id="sym-990216"></a>

## STreeMap::RebuildTreeMap

Source/Developer/TreeMap/Public/STreeMap.h, строка 153 · prototype

```
UE_API void STreeMap::RebuildTreeMap(const bool bShouldPlayTransition)
```

[Разбор связанной реализации](symbols-0991.md#sym-990254)

Комментарий исходника

```
Refreshes the tree map from its source data.  The current active root will remain as the base of the tree.  Call this
after you've changed data in the tree.

@param	bShouldPlayTransition		If enabled, an animation will play
```

<a id="sym-990217"></a>

## STreeMap::FindNodeVisualUnderCursor

Source/Developer/TreeMap/Public/STreeMap.h, строка 159 · prototype

```
UE_API struct FTreeMapNodeVisualInfo * STreeMap::FindNodeVisualUnderCursor(const FGeometry & MyGeometry,const FVector2D & ScreenSpaceCursorPosition)
```

[Разбор связанной реализации](symbols-0991.md#sym-990255)

Комментарий исходника

```
Finds the node visual that's under the cursor
```

<a id="sym-990218"></a>

## STreeMap::MakeBlendedNodeVisual

Source/Developer/TreeMap/Public/STreeMap.h, строка 162 · prototype

```
UE_API void STreeMap::MakeBlendedNodeVisual(const int32 VisualIndex,const float NavigationAlpha,FTreeMapNodeVisualInfo & OutVisual) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990241)

Комментарий исходника

```
Blends between the current visual state and the state before the last navigation transition, by the specified amount
```

<a id="sym-990219"></a>

## STreeMap::IsNavigationTransitionActive

Source/Developer/TreeMap/Public/STreeMap.h, строка 165 · prototype

```
UE_API bool STreeMap::IsNavigationTransitionActive() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990256)

Комментарий исходника

```
@return True if we're playing a transition after a navigation action (zoom!)
```

<a id="sym-990220"></a>

## STreeMap::TakeUndoSnapshot

Source/Developer/TreeMap/Public/STreeMap.h, строка 168 · prototype

```
UE_API void STreeMap::TakeUndoSnapshot()
```

[Разбор связанной реализации](symbols-0991.md#sym-990257)

Комментарий исходника

```
Grabs a snapshot of the current tree so we can restore it if the user performs an Undo action
```

<a id="sym-990221"></a>

## STreeMap::Undo

Source/Developer/TreeMap/Public/STreeMap.h, строка 171 · prototype

```
UE_API void STreeMap::Undo()
```

[Разбор связанной реализации](symbols-0991.md#sym-990259)

Комментарий исходника

```
Undoes the last action
```

<a id="sym-990222"></a>

## STreeMap::Redo

Source/Developer/TreeMap/Public/STreeMap.h, строка 174 · prototype

```
UE_API void STreeMap::Redo()
```

[Разбор связанной реализации](symbols-0991.md#sym-990260)

Комментарий исходника

```
Redoes the last action
```

<a id="sym-990223"></a>

## STreeMap::ReparentNode

Source/Developer/TreeMap/Public/STreeMap.h, строка 177 · prototype

```
UE_API void STreeMap::ReparentNode(const FTreeMapNodeDataRef DroppedNode,const FTreeMapNodeDataRef NewParentNode)
```

[Разбор связанной реализации](symbols-0991.md#sym-990261)

Комментарий исходника

```
Reparents DroppedNode to NewParentNode (undoable!)
```

<a id="sym-990224"></a>

## STreeMap::DeleteHoveredNode

Source/Developer/TreeMap/Public/STreeMap.h, строка 180 · prototype

```
UE_API FReply STreeMap::DeleteHoveredNode()
```

[Разбор связанной реализации](symbols-0991.md#sym-990263)

Комментарий исходника

```
Deletes the node under the mouse cursor, if any (undoable!)
```

<a id="sym-990225"></a>

## STreeMap::InsertNewNodeAsChildOfHoveredNode

Source/Developer/TreeMap/Public/STreeMap.h, строка 183 · prototype

```
UE_API FReply STreeMap::InsertNewNodeAsChildOfHoveredNode(const FGeometry & MyGeometry)
```

[Разбор связанной реализации](symbols-0991.md#sym-990264)

Комментарий исходника

```
Insert a new node as a child of the node under the cursor
```

<a id="sym-990226"></a>

## STreeMap::FindNodeInCopiedTree

Source/Developer/TreeMap/Public/STreeMap.h, строка 186 · prototype

```
UE_API FTreeMapNodeDataPtr STreeMap::FindNodeInCopiedTree(const FTreeMapNodeDataRef & NodeToFind,const FTreeMapNodeDataRef & OriginalNode,const FTreeMapNodeDataRef & CopiedRootNode) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990258)

Комментарий исходника

```
Searches for the specified node in an identical copy of the node tree.
```

<a id="sym-990227"></a>

## STreeMap::StartRenamingNode

Source/Developer/TreeMap/Public/STreeMap.h, строка 189 · prototype

```
UE_API void STreeMap::StartRenamingNode(const FGeometry & MyGeometry,const FTreeMapNodeDataRef & NodeData,const FVector2D & RelativePosition,const bool bIsNewNode)
```

[Разбор связанной реализации](symbols-0991.md#sym-990268)

Комментарий исходника

```
Pops up a box to allow the user to start renaming a node's title (undoable!)
```

<a id="sym-990228"></a>

## STreeMap::RenamingNode_OnTextCommitted

Source/Developer/TreeMap/Public/STreeMap.h, строка 192 · prototype

```
UE_API void STreeMap::RenamingNode_OnTextCommitted(const FText & NewText,ETextCommit::Type,TSharedRef<FTreeMapNodeData> NodeToRename)
```

[Разбор связанной реализации](symbols-0991.md#sym-990267)

Комментарий исходника

```
Called when the user commits a rename change
```

<a id="sym-990229"></a>

## STreeMap::StopRenamingNode

Source/Developer/TreeMap/Public/STreeMap.h, строка 195 · prototype

```
UE_API void STreeMap::StopRenamingNode()
```

[Разбор связанной реализации](symbols-0991.md#sym-990269)

Комментарий исходника

```
Stops renaming a node, committing whatever text was entered
```

<a id="sym-990230"></a>

## STreeMap::ApplyVisualizationToNodes

Source/Developer/TreeMap/Public/STreeMap.h, строка 198 · prototype

```
UE_API void STreeMap::ApplyVisualizationToNodes(const FTreeMapNodeDataRef & Node)
```

[Разбор связанной реализации](symbols-0991.md#sym-990270)

Комментарий исходника

```
Called to apply the current 'size based on' and 'color based on' settings to the tree
```

<a id="sym-990231"></a>

## STreeMap::ApplyVisualizationToNodesRecursively

Source/Developer/TreeMap/Public/STreeMap.h, строка 201 · prototype

```
UE_API void STreeMap::ApplyVisualizationToNodesRecursively(const FTreeMapNodeDataRef & Node,const FLinearColor & DefaultColor,const int32 TreeDepth)
```

[Разбор связанной реализации](symbols-0991.md#sym-990271)

Комментарий исходника

```
Recursively applies the active visualization to all nodes, such as size by attribute, or color by attribute
```

<a id="sym-990232"></a>

## STreeMap::ShowOptionsMenuAt

Source/Developer/TreeMap/Public/STreeMap.h, строка 204 · prototype

```
UE_API void STreeMap::ShowOptionsMenuAt(const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0991.md#sym-990272)

Комментарий исходника

```
Displays a context menu at the specified location with options for configuring the tree display
```

<a id="sym-990233"></a>

## STreeMap::ShowOptionsMenuAtInternal

Source/Developer/TreeMap/Public/STreeMap.h, строка 207 · prototype

```
UE_API void STreeMap::ShowOptionsMenuAtInternal(const FVector2D & ScreenSpacePosition,const FWidgetPath & WidgetPath)
```

[Разбор связанной реализации](symbols-0991.md#sym-990273)

<a id="sym-990234"></a>

## FTreeMapStyle::Initialize

Source/Developer/TreeMap/Public/TreeMapStyle.h, строка 16 · prototype

```
UE_API void FTreeMapStyle::Initialize()
```

[Разбор связанной реализации](symbols-0991.md#sym-990316)

<a id="sym-990235"></a>

## FTreeMapStyle::Shutdown

Source/Developer/TreeMap/Public/TreeMapStyle.h, строка 17 · prototype

```
UE_API void FTreeMapStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0991.md#sym-990317)

<a id="sym-990236"></a>

## FTreeMapStyle::Get

Source/Developer/TreeMap/Public/TreeMapStyle.h, строка 18 · prototype

```
UE_API const ISlateStyle & FTreeMapStyle::Get()
```

[Разбор связанной реализации](symbols-0991.md#sym-990320)

<a id="sym-990237"></a>

## FTreeMapStyle::GetStyleSetName

Source/Developer/TreeMap/Public/TreeMapStyle.h, строка 19 · prototype

```
UE_API FName FTreeMapStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0991.md#sym-990318)

<a id="sym-990238"></a>

## FTreeMapStyle::Create

Source/Developer/TreeMap/Public/TreeMapStyle.h, строка 23 · prototype

```
UE_API TSharedRef<class FSlateStyleSet> FTreeMapStyle::Create()
```

[Разбор связанной реализации](symbols-0991.md#sym-990319)

<a id="sym-990239"></a>

## STreeMap::Construct

Source/Developer/TreeMap/STreeMap.cpp, строка 28 · function

```
void STreeMap::Construct(const FArguments & InArgs,const TSharedRef<FTreeMapNodeData> & InTreeMapNodeData,const TSharedPtr<ITreeMapCustomization> & InCustomization)
```

AST · строки 28–92

```
30 Записывает в CurrentUndoLevel значение INDEX_NONE
31 Записывает в Customization значение InCustomization
33 Записывает в TreeMapNodeData значение InTreeMapNodeData
35 Записывает в AllowEditing значение InArgs._AllowEditing
37 Записывает в BackgroundImage значение InArgs._BackgroundImage
38 Записывает в NodeBackground значение InArgs._NodeBackground
39 Записывает в HoveredNodeBackground значение InArgs._HoveredNodeBackground
40 Записывает в BorderPadding значение InArgs._BorderPadding
41 Записывает в RelativeDragStartMouseCursorPos значение FVector2D::ZeroVector
42 Записывает в RelativeMouseCursorPos значение FVector2D::ZeroVector
45 Объявляет — FTreeMapOptions TreeMapOptions;
46 Записывает в NameFont значение TreeMapOptions.NameFont
47 Записывает в Name2Font значение TreeMapOptions.Name2Font
48 Записывает в CenterTextFont значение TreeMapOptions.CenterTextFont
50 Если ( InArgs._NameFont.IsSet() )
52   Записывает в NameFont значение InArgs._NameFont
54 Если ( InArgs._Name2Font.IsSet() )
56   Записывает в Name2Font значение InArgs._Name2Font
58 Если ( InArgs._CenterTextFont.IsSet() )
60   Записывает в CenterTextFont значение InArgs._CenterTextFont
64 Записывает в MinimumInteractiveTreeNodeSize значение InArgs._MinimumInteractiveTreeNodeSize
65 Записывает в MinimumVisibleTreeNodeSize значение InArgs._MinimumVisibleTreeNodeSize
66 Записывает в TopLevelContainerOuterPadding значение InArgs._TopLevelContainerOuterPadding
67 Записывает в NestedContainerOuterPadding значение InArgs._NestedContainerOuterPadding
68 Записывает в ContainerInnerPadding значение InArgs._ContainerInnerPadding
69 Записывает в ChildContainerTextPadding значение InArgs._ChildContainerTextPadding
71 Записывает в TreeMapSize значение FVector2D( 0, 0 )
72 Вызывает NavigateAnimationCurve.AddCurve( 0.0f, InArgs._NavigationTransitionTime, ECurveEaseFunction::CubicOut )
73 Записывает в MouseOverVisual значение nullptr
74 Записывает в DraggingVisual значение nullptr
75 Записывает в DragVisualDistance значение 0.0f
77 Записывает в bIsNamingNewNode значение false
79 Записывает в HighlightPulseStartTime значение -99999.0
81 Записывает в OnTreeMapNodeDoubleClicked значение InArgs._OnTreeMapNodeDoubleClicked
82 Записывает в OnTreeMapNodeRightClicked значение InArgs._OnTreeMapNodeRightClicked
84 Если ( Customization.IsValid() )
86   Записывает в SizeNodesByAttribute значение Customization->GetDefaultSizeByAttribute()
87   Записывает в ColorNodesByAttribute значение Customization->GetDefaultColorByAttribute()
90 Объявляет — const bool bShouldPlayTransition = false;
91 Вызывает SetTreeRoot( TreeMapNodeData.ToSharedRef(), bShouldPlayTransition )
```

<a id="sym-990240"></a>

## STreeMap::Tick

Source/Developer/TreeMap/STreeMap.cpp, строка 95 · function

```
void STreeMap::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 95–154

```
97 Вызывает SLeafWidget::Tick( AllottedGeometry, InCurrentTime, InDeltaTime )
99 Если ( AllottedGeometry.Size != TreeMapSize || !TreeMap.IsValid() )
102   Вызывает StopRenamingNode()
105   Объявляет — FTreeMapOptions TreeMapOptions;
106   Записывает в TreeMapOptions.TreeMapType значение ETreeMapType::Squarified
107   Записывает в TreeMapOptions.DisplayWidth значение AllottedGeometry.GetLocalSize().X
108   Записывает в TreeMapOptions.DisplayHeight значение AllottedGeometry.GetLocalSize().Y
109   Записывает в TreeMapOptions.TopLevelContainerOuterPadding значение TopLevelContainerOuterPadding
110   Записывает в TreeMapOptions.NestedContainerOuterPadding значение NestedContainerOuterPadding
111   Записывает в TreeMapOptions.ContainerInnerPadding значение ContainerInnerPadding
112   Записывает в TreeMapOptions.NameFont значение NameFont.Get()
113   Записывает в TreeMapOptions.Name2Font значение Name2Font.Get()
114   Записывает в TreeMapOptions.CenterTextFont значение CenterTextFont.Get()
115   Записывает в TreeMapOptions.FontSizeChangeBasedOnDepth значение 2
116   Записывает в TreeMapOptions.MinimumInteractiveNodeSize значение MinimumInteractiveTreeNodeSize
117   Записывает в TreeMapOptions.MinimumVisibleNodeSize значение MinimumVisibleTreeNodeSize
118   Записывает в TreeMap значение ITreeMap::CreateTreeMap( TreeMapOptions, ActiveRootTreeMapNode.ToSharedRef() )
120   Записывает в TreeMapSize значение AllottedGeometry.Size
122   Записывает в CachedNodeVisuals значение TreeMap->GetVisuals()
123   Записывает в MouseOverVisual значение nullptr
124   Записывает в DraggingVisual значение nullptr
127   Вызывает NodeVisualIndicesToLastIndices.Reset()
128   Объявляет — TSet<int32> ValidLastIndices;
129   Цикл — for( auto VisualIndex = 0; VisualIndex < CachedNodeVisuals.Num(); ++VisualIndex )
131     Объявляет — const auto& Visual = CachedNodeVisuals[ VisualIndex ];
132     Цикл — for( auto LastVisualIndex = 0; LastVisualIndex < LastCachedNodeVisuals.Num(); ++LastVisualIndex )
134       Объявляет — const auto& LastVisual = LastCachedNodeVisuals[ LastVisualIndex ];
135       Если ( LastVisual.NodeData == Visual.NodeData )
137         Вызывает NodeVisualIndicesToLastIndices.Add( VisualIndex, LastVisualIndex )
138         Вызывает ValidLastIndices.Add( LastVisualIndex )
139         Выходит из ближайшего цикла или switch — break;
145   Вызывает OrphanedLastIndices.Reset()
146   Цикл — for( auto LastVisualIndex = 0; LastVisualIndex < LastCachedNodeVisuals.Num(); ++LastVisualIndex )
148     Если ( !ValidLastIndices.Contains( LastVisualIndex ) )
150       Вызывает OrphanedLastIndices.Add( LastVisualIndex )
```

<a id="sym-990241"></a>

## STreeMap::MakeBlendedNodeVisual

Source/Developer/TreeMap/STreeMap.cpp, строка 157 · function

```
void STreeMap::MakeBlendedNodeVisual(const int32 VisualIndex,const float NavigationAlpha,FTreeMapNodeVisualInfo & OutVisual) const
```

AST · строки 157–188

```
159 Записывает в OutVisual значение CachedNodeVisuals[ VisualIndex ]
162 Если ( NavigationAlpha < 1.0f )
165   Объявляет — const int32* LastVisualIndexPtr = NodeVisualIndicesToLastIndices.Find( VisualIndex );
166   Если ( LastVisualIndexPtr != nullptr )
169     Объявляет — const auto LastVisualIndex = *LastVisualIndexPtr;
170     Объявляет — const auto& LastVisual = LastCachedNodeVisuals[ LastVisualIndex ];
173     Записывает в OutVisual.Position значение FMath::Lerp( LastVisual.Position, OutVisual.Position, NavigationAlpha )
174     Записывает в OutVisual.Size значение FMath::Lerp( LastVisual.Size, OutVisual.Size, NavigationAlpha )
177     Записывает в OutVisual.Color значение FLinearColor::LerpUsingHSV( LastVisual.Color, OutVisual.Color, NavigationAlpha )
180     Записывает в OutVisual.bIsInteractive значение LastVisual.bIsInteractive && OutVisual.bIsInteractive
182   Иначе
185     Обновляет OutVisual.Color.A операцией *= с NavigationAlpha
```

<a id="sym-990242"></a>

## STreeMap::OnPaint

Source/Developer/TreeMap/STreeMap.cpp, строка 192 · function

```
int32 STreeMap::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 192–507

```
194 Объявляет — const bool bEnabled = ShouldBeEnabled( bParentEnabled );
195 Объявляет — const auto DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
199 Объявляет — const FSlateBrush* ThisBackgroundImage = BackgroundImage.Get();
200 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), ThisBackgroundImage, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * ThisBackgroundImage->TintColor.GetColor( InWidgetStyle ) )
210 Объявляет — float NavigationAlpha = NavigateAnimationCurve.GetLerp();
214 Если ( TreeMap.IsValid() )
218   Объявляет — static TArray< const FTreeMapNodeVisualInfo* > NodeVisualsToDraw;
219   Вызывает NodeVisualsToDraw.Reset()
223   Перебор — for( auto OrphanedVisualIndex : OrphanedLastIndices )
225     Вызывает NodeVisualsToDraw.Add( &LastCachedNodeVisuals[ OrphanedVisualIndex ] )
227   Объявляет — const int32 FirstNewVisualIndex = NodeVisualsToDraw.Num();
228   Перебор — for( const auto& Visual : CachedNodeVisuals )
230     Вызывает NodeVisualsToDraw.Add( &Visual )
233   Объявляет — const FTreeMapNodeData* RenamingNodeDataPtr = RenamingNodeData.Pin().Get();
237   Операция — ++LayerId
239   Объявляет — const FSlateBrush* ThisHoveredNodeBackground = HoveredNodeBackground.Get();
240   Объявляет — const FSlateBrush* ThisNodeBackground = NodeBackground.Get();
242   Цикл — for( auto DrawVisualIndex = 0; DrawVisualIndex < NodeVisualsToDraw.Num(); ++DrawVisualIndex )
244     Объявляет — FTreeMapNodeVisualInfo BlendedVisual;
245     Если ( DrawVisualIndex >= FirstNewVisualIndex )
247       Вызывает MakeBlendedNodeVisual( DrawVisualIndex - FirstNewVisualIndex, NavigationAlpha, BlendedVisual )
249     Иначе
252       Записывает в BlendedVisual значение *NodeVisualsToDraw[ DrawVisualIndex ]
253       Обновляет BlendedVisual.Color.A операцией *= с 1.0f - NavigationAlpha
257     Если ( BlendedVisual.Color.A > KINDA_SMALL_NUMBER )
259       Объявляет — const bool bIsMouseOverNode = MouseOverVisual != nullptr && MouseOverVisual->NodeData == BlendedVisual.NodeData;
262       Объявляет — const FVector2D VisualPosition = BlendedVisual.Position;
263       Объявляет — const FSlateRect VisualClippingRect = TransformRect( AllottedGeometry.GetAccumulatedLayoutTransform(), FSlateRect( VisualPosition, VisualPosition + BlendedVisual.Size ) );
264       Объявляет — const auto VisualPaintGeometry = AllottedGeometry.ToPaintGeometry( BlendedVisual.Size, FSlateLayoutTransform(VisualPosition) );
265       Объявляет — auto DrawColor = InWidgetStyle.GetColorAndOpacityTint() * ThisNodeBackground->TintColor.GetColor( InWidgetStyle ) * BlendedVisual.Color;
267       Вызывает OutDrawElements.PushClip(FSlateClippingZone(VisualClippingRect))
269       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, VisualPaintGeometry, bIsMouseOverNode ? ThisHoveredNodeBackground : ThisNodeBackground, DrawEffects, DrawColor )
278       Если ( BlendedVisual.NodeData->BackgroundBrush != nullptr )
281         Объявляет — const float LargestSize = FMath::Max( BlendedVisual.Size.X, BlendedVisual.Size.Y );
282         Объявляет — const FVector2D BackgroundSize( LargestSize, LargestSize );
283         Объявляет — FVector2D BackgroundPosition = VisualPosition;
284         Если ( BlendedVisual.Size.X > BlendedVisual.Size.Y )
286           Объявляет — const float SizeDifference = LargestSize - BlendedVisual.Size.Y;
287           Обновляет BackgroundPosition.Y операцией -= с SizeDifference * 0.5f
289         Иначе
291           Объявляет — const float SizeDifference = LargestSize - BlendedVisual.Size.X;
292           Обновляет BackgroundPosition.X операцией -= с SizeDifference * 0.5f
294         Объявляет — const auto BackgroundPaintGeometry = AllottedGeometry.ToPaintGeometry( BackgroundSize, FSlateLayoutTransform(BackgroundPosition) );
296         Объявляет — const FSlateRect BackgroundClippingRect = VisualClippingRect.InsetBy( FMargin( 1 ) );
298         Вызывает OutDrawElements.PushClip(FSlateClippingZone(BackgroundClippingRect))
301         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, BackgroundPaintGeometry, BlendedVisual.NodeData->BackgroundBrush, DrawEffects, DrawColor )
309         Вызывает OutDrawElements.PopClip()
312       Объявляет — const bool bIsHighlightPulseNode = HighlightPulseNode.IsValid() && HighlightPulseNode.Pin().Get() == BlendedVisual.NodeData;
313       Если ( bIsHighlightPulseNode )
315         Объявляет — const float HighlightPulseAnimDuration = 1.5f;
316         Объявляет — const float HighlightPulseAnimProgress = ( FSlateApplication::Get().GetCurrentTime() - HighlightPulseStartTime ) / HighlightPulseAnimDuration;
317         Если ( HighlightPulseAnimProgress >= 0.0f && HighlightPulseAnimProgress <= 1.0f )
319           Записывает в DrawColor значение FLinearColor( 1.0f, 1.0f, 1.0f, FMath::MakePulsatingValue( HighlightPulseAnimProgress, 6.0f, 0.5f ) )
321           Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, VisualPaintGeometry, ThisHoveredNodeBackground, DrawEffects, DrawColor )
331       Вызывает OutDrawElements.PopClip()
338   Объявляет — const TSharedRef< FSlateFontMeasure >& FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
339   Цикл — for( auto TextLayerIndex = 0; TextLayerIndex < 2; ++TextLayerIndex )
341     Операция — ++LayerId
346     Объявляет — const float ShadowOpacity = 0.5f;
347     Объявляет — const auto ShadowOffset = ( TextLayerIndex == 0 ) ? FVector2D( -1.0f, 1.0f ) : FVector2D::ZeroVector;
348     Объявляет — const auto TextColorScale = ( TextLayerIndex == 0 ) ? FLinearColor( 0.0f, 0.0f, 0.0f, ShadowOpacity ) : FLinearColor::White;
350     Цикл — for( auto DrawVisualIndex = 0; DrawVisualIndex < NodeVisualsToDraw.Num(); ++DrawVisualIndex )
352       Объявляет — FTreeMapNodeVisualInfo BlendedVisual;
353       Если ( DrawVisualIndex >= FirstNewVisualIndex )
355         Вызывает MakeBlendedNodeVisual( DrawVisualIndex - FirstNewVisualIndex, NavigationAlpha, BlendedVisual )
357       Иначе
360         Записывает в BlendedVisual значение *NodeVisualsToDraw[ DrawVisualIndex ]
361         Обновляет BlendedVisual.Color.A операцией *= с 1.0f - NavigationAlpha
365       Если ( BlendedVisual.Color.A > KINDA_SMALL_NUMBER && BlendedVisual.bIsInteractive )
368         Если ( BlendedVisual.NodeData != RenamingNodeDataPtr )
370           Объявляет — const FVector2D VisualPosition = BlendedVisual.Position;
373           Объявляет — auto VisualTextColor = TextColorScale;
374           Обновляет VisualTextColor.A операцией *= с BlendedVisual.Color.A
376           Объявляет — const bool bIsMouseOverNode = MouseOverVisual != nullptr && MouseOverVisual->NodeData == BlendedVisual.NodeData;
379           Объявляет — const FVector2D ScreenSpaceVisualSize( AllottedGeometry.Scale * BlendedVisual.Size );
380           Если ( ScreenSpaceVisualSize.X > 20 )
382             Объявляет — FGeometry VisualGeometry = AllottedGeometry.MakeChild(BlendedVisual.Size, FSlateLayoutTransform(VisualPosition));
383             Объявляет — const FPaintGeometry VisualPaintGeometry = VisualGeometry.ToPaintGeometry();
387             Объявляет — FSlateRect TextClippingRect = VisualGeometry.GetLayoutBoundingRect();
388             Записывает в TextClippingRect значение TextClippingRect.InsetBy( FMargin( ChildContainerTextPadding, 0, ChildContainerTextPadding, 0 ) )
389             Если ( TextClippingRect.IsValid() )
391               Вызывает OutDrawElements.PushClip(FSlateClippingZone(TextClippingRect))
394               Объявляет — float NameTextHeight = 0.0f;
395               Если ( !BlendedVisual.NodeData->Name.IsEmpty() )
397                 Объявляет — const FVector2D TextSize = FontMeasureService->Measure( BlendedVisual.NodeData->Name, BlendedVisual.NameFont );
398                 Записывает в NameTextHeight значение TextSize.Y
399                 Объявляет — const auto TextX = VisualPosition.X + FMath::Max( ChildContainerTextPadding, (float)BlendedVisual.Size.X * 0.5f - TextSize.X * 0.5f );
400                 Объявляет — const auto TextY = VisualPosition.Y + ChildContainerTextPadding;
402                 Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, AllottedGeometry.ToOffsetPaintGeometry( ShadowOffset + FVector2D( TextX, TextY ) ), BlendedVisual.NodeData->Name, BlendedVisual.NameFont, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * VisualTextColor )
413               Объявляет — float Name2TextHeight = 0.0f;
414               Если ( !BlendedVisual.NodeData->Name2.IsEmpty() && BlendedVisual.NodeData->IsLeafNode() )
416                 Объявляет — const FVector2D TextSize = FontMeasureService->Measure( BlendedVisual.NodeData->Name2, BlendedVisual.Name2Font );
417                 Записывает в Name2TextHeight значение TextSize.Y
418                 Объявляет — const auto TextX = VisualPosition.X + FMath::Max( ChildContainerTextPadding, (float)BlendedVisual.Size.X * 0.5f - TextSize.X * 0.5f );
419                 Объявляет — const auto TextY = VisualPosition.Y + ChildContainerTextPadding + NameTextHeight;
422                 Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, AllottedGeometry.ToOffsetPaintGeometry( ShadowOffset + FVector2D( TextX, TextY ) ), BlendedVisual.NodeData->Name2, BlendedVisual.Name2Font, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * VisualTextColor )
433               Если ( !BlendedVisual.NodeData->CenterText.IsEmpty() && BlendedVisual.NodeData->IsLeafNode() )
436                 Объявляет — const FSlateFontInfo* BlendedVisualCenterTextFont = &BlendedVisual.CenterTextFont;
437                 Объявляет — const FVector2D FullTextSize = FontMeasureService->Measure( BlendedVisual.NodeData->CenterText, *BlendedVisualCenterTextFont );
438                 Если ( ScreenSpaceVisualSize.X < FullTextSize.X || ScreenSpaceVisualSize.Y < FullTextSize.Y )
440                   Записывает в BlendedVisualCenterTextFont значение &BlendedVisual.NameFont
443                 Объявляет — const FVector2D TextSize = FontMeasureService->Measure( BlendedVisual.NodeData->CenterText, *BlendedVisualCenterTextFont );
444                 Объявляет — const auto TextX = VisualPosition.X + FMath::Max( ChildContainerTextPadding, (float)BlendedVisual.Size.X * 0.5f - TextSize.X * 0.5f );
445                 Объявляет — const auto TextY = VisualPosition.Y + FMath::Max( ChildContainerTextPadding + NameTextHeight + Name2TextHeight, (float)BlendedVisual.Size.Y * 0.5f - TextSize.Y * 0.5f );
448                 Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, AllottedGeometry.ToOffsetPaintGeometry( ShadowOffset + FVector2D( TextX, TextY ) ), BlendedVisual.NodeData->CenterText, *BlendedVisualCenterTextFont, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * VisualTextColor )
458               Вызывает OutDrawElements.PopClip()
468 Если ( DraggingVisual != nullptr && DragVisualDistance >= STreeMapDefs::MinCursorDistanceForDraggingVisual )
470   Объявляет — const FVector2D DragStartCursorPos = RelativeDragStartMouseCursorPos;
471   Объявляет — const FVector2D NewCursorPos = RelativeMouseCursorPos;
473   Объявляет — const FVector2D SplineStart = DragStartCursorPos;
474   Объявляет — const FVector2D SplineEnd = NewCursorPos;
476   Объявляет — const FVector2D SplineStartDir = ( DragStartCursorPos - ( DraggingVisual->Position + DraggingVisual->Size * 0.5f ) );
477   Объявляет — const FVector2D SplineEndDir = FVector2D( 0.0f, 200.0f );
482   Цикл — for( auto SplineLayerIndex = 0; SplineLayerIndex < 2; ++SplineLayerIndex )
484     Операция — ++LayerId
486     Объявляет — const float ShadowOpacity = 0.5f;
487     Объявляет — const float SplineThickness = ( SplineLayerIndex == 0 ) ? 5.0f : 4.0f;
488     Объявляет — const auto ShadowOffset = ( SplineLayerIndex == 0 ) ? FVector2D( -1.0f, 1.0f ) : FVector2D::ZeroVector;
489     Объявляет — const auto SplineColorScale = ( SplineLayerIndex == 0 ) ? FLinearColor( 0.0f, 0.0f, 0.0f, ShadowOpacity ) : FLinearColor::White;
491     Вызывает FSlateDrawElement::MakeSpline( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry( FVector2f( 1.0, 1.0f ), FSlateLayoutTransform(ShadowOffset) ), SplineStart, SplineStartDir, SplineEnd, SplineEndDir, SplineThickness, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * DraggingVisual->Color * SplineColorScale )
506 Возвращает LayerId
```

<a id="sym-990243"></a>

## STreeMap::ComputeDesiredSize

Source/Developer/TreeMap/STreeMap.cpp, строка 509 · function

```
FVector2D STreeMap::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 509–513

```
512 Возвращает FVector2D::ZeroVector
```

<a id="sym-990244"></a>

## STreeMap::OnMouseMove

Source/Developer/TreeMap/STreeMap.cpp, строка 515 · function

```
FReply STreeMap::OnMouseMove(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 515–545

```
517 Объявляет — FReply Reply = FReply::Unhandled();
520 Записывает в RelativeMouseCursorPos значение InMyGeometry.AbsoluteToLocal( InMouseEvent.GetScreenSpacePosition() )
523 Записывает в MouseOverVisual значение nullptr
526 Если ( !IsNavigationTransitionActive() )
529   Объявляет — FTreeMapNodeVisualInfo* NodeVisualUnderCursor = FindNodeVisualUnderCursor( InMyGeometry, InMouseEvent.GetScreenSpacePosition() );
530   Если ( NodeVisualUnderCursor != nullptr )
533     Записывает в MouseOverVisual значение NodeVisualUnderCursor
536   Записывает в Reply значение FReply::Handled()
539 Если ( DraggingVisual != nullptr )
541   Обновляет DragVisualDistance операцией += с InMouseEvent.GetCursorDelta().Size()
544 Возвращает Reply
```

<a id="sym-990245"></a>

## STreeMap::OnMouseLeave

Source/Developer/TreeMap/STreeMap.cpp, строка 547 · function

```
void STreeMap::OnMouseLeave(const FPointerEvent & InMouseEvent)
```

Выполняет присваивание MouseOverVisual из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 547–550

```
549 Записывает в MouseOverVisual значение nullptr
```

<a id="sym-990246"></a>

## STreeMap::OnMouseButtonDown

Source/Developer/TreeMap/STreeMap.cpp, строка 552 · function

```
FReply STreeMap::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 552–578

```
554 Объявляет — FReply Reply = FReply::Unhandled();
555 Если ( InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
558   Если ( !IsNavigationTransitionActive() )
560     Если ( AllowEditing.Get() )
563       Объявляет — FTreeMapNodeVisualInfo* NodeVisualUnderCursor = FindNodeVisualUnderCursor( InMyGeometry, InMouseEvent.GetScreenSpacePosition() );
564       Если ( NodeVisualUnderCursor != nullptr )
567         Записывает в DraggingVisual значение NodeVisualUnderCursor
568         Записывает в DragVisualDistance значение 0.0f
569         Записывает в RelativeDragStartMouseCursorPos значение InMyGeometry.AbsoluteToLocal( InMouseEvent.GetScreenSpacePosition() )
571         Записывает в Reply значение FReply::Handled()
577 Возвращает Reply
```

<a id="sym-990247"></a>

## STreeMap::OnMouseButtonUp

Source/Developer/TreeMap/STreeMap.cpp, строка 580 · function

```
FReply STreeMap::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 580–652

```
582 Объявляет — FReply Reply = FReply::Unhandled();
583 Объявляет — FTreeMapNodeVisualInfo* NodeVisualUnderCursor = FindNodeVisualUnderCursor(InMyGeometry, InMouseEvent.GetScreenSpacePosition());
584 Если ( InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
586   Объявляет — auto* DroppedVisual = DraggingVisual;
587   Записывает в DraggingVisual значение nullptr
589   Если ( DroppedVisual != nullptr && DragVisualDistance >= STreeMapDefs::MinCursorDistanceForDraggingVisual )
592     Если ( !IsNavigationTransitionActive() && NodeVisualUnderCursor != nullptr )
595       Объявляет — auto NewParentNode = NodeVisualUnderCursor->NodeData->AsShared();
596       Объявляет — auto DroppedNode = DroppedVisual->NodeData->AsShared();
599       Вызывает ReparentNode( DroppedNode, NewParentNode )
601       Записывает в Reply значение FReply::Handled()
604   Иначе
604     Если ( NodeVisualUnderCursor != nullptr )
606       Если ( AllowEditing.Get() )
609         Объявляет — const bool bIsNewNode = false;
610         Вызывает StartRenamingNode( InMyGeometry, NodeVisualUnderCursor->NodeData->AsShared(), NodeVisualUnderCursor->Position, bIsNewNode )
612         Записывает в Reply значение FReply::Handled()
616   Записывает в DragVisualDistance значение 0.0f
618 Иначе
618   Если ( InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton )
620     Если (OnTreeMapNodeRightClicked.IsBound())
622       Если (NodeVisualUnderCursor != nullptr)
624         Вызывает OnTreeMapNodeRightClicked.Execute(*NodeVisualUnderCursor->NodeData, InMouseEvent)
627     Иначе
630       Вызывает ShowOptionsMenuAt(InMouseEvent)
633   Иначе
633     Если ( InMouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton )
636       Если (ZoomOut() && !Reply.IsEventHandled())
638         Записывает в Reply значение FReply::Handled()
641     Иначе
641       Если ( InMouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton2 )
643         Если (NodeVisualUnderCursor != nullptr)
646           Объявляет — const bool bShouldPlayTransition = true;
647           Вызывает SetTreeRoot(NodeVisualUnderCursor->NodeData->AsShared(), bShouldPlayTransition)
651 Возвращает Reply
```

<a id="sym-990248"></a>

## STreeMap::OnMouseButtonDoubleClick

Source/Developer/TreeMap/STreeMap.cpp, строка 654 · function

```
FReply STreeMap::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 654–687

```
656 Объявляет — FReply Reply = FReply::Unhandled();
658 Если ( InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
661   Если ( !IsNavigationTransitionActive() )
664     Объявляет — const FTreeMapNodeVisualInfo* NodeVisualUnderCursor = FindNodeVisualUnderCursor( InMyGeometry, InMouseEvent.GetScreenSpacePosition() );
665     Если ( NodeVisualUnderCursor != nullptr )
668       Если ( OnTreeMapNodeDoubleClicked.IsBound() )
670         Вызывает OnTreeMapNodeDoubleClicked.Execute( *NodeVisualUnderCursor->NodeData, InMouseEvent )
672       Иначе
677         Объявляет — const bool bShouldPlayTransition = true;
678         Вызывает SetTreeRoot( NodeVisualUnderCursor->NodeData->AsShared(), bShouldPlayTransition )
681       Записывает в Reply значение FReply::Handled()
686 Возвращает Reply
```

<a id="sym-990249"></a>

## STreeMap::OnMouseWheel

Source/Developer/TreeMap/STreeMap.cpp, строка 690 · function

```
FReply STreeMap::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 690–751

```
692 Объявляет — FReply Reply = FReply::Unhandled();
695 Если ( !IsNavigationTransitionActive() )
697   Если ( MouseEvent.GetWheelDelta() > 0 )
700     Объявляет — const FTreeMapNodeVisualInfo* NodeVisualUnderCursor = FindNodeVisualUnderCursor( MyGeometry, MouseEvent.GetScreenSpacePosition() );
701     Если ( NodeVisualUnderCursor != nullptr )
704       Объявляет — FTreeMapNodeDataPtr NextNode = NodeVisualUnderCursor->NodeData->AsShared();
705       Тело цикла — do
707         Объявляет — FTreeMapNodeDataPtr NodeParent;
708         Если ( NextNode->Parent != nullptr )
710           Записывает в NodeParent значение NextNode->Parent->AsShared()
713         Если ( NodeParent == ActiveRootTreeMapNode )
715           Выходит из ближайшего цикла или switch — break;
717         Записывает в NextNode значение NodeParent
705       Условие продолжения — ( NextNode.IsValid() )
722       Если ( NextNode.IsValid() )
724         Объявляет — const bool bShouldPlayTransition = true;
725         Вызывает SetTreeRoot( NextNode.ToSharedRef(), bShouldPlayTransition )
727         Если ( !Reply.IsEventHandled() )
729           Записывает в Reply значение FReply::Handled()
734   Иначе
734     Если ( MouseEvent.GetWheelDelta() < 0 )
737       Если ( ActiveRootTreeMapNode->Parent != nullptr )
739         Объявляет — const bool bShouldPlayTransition = true;
740         Вызывает SetTreeRoot( ActiveRootTreeMapNode->Parent->AsShared(), bShouldPlayTransition )
742         Если ( !Reply.IsEventHandled() )
744           Записывает в Reply значение FReply::Handled()
750 Возвращает Reply
```

<a id="sym-990250"></a>

## STreeMap::SetTreeRoot

Source/Developer/TreeMap/STreeMap.cpp, строка 754 · function

```
void STreeMap::SetTreeRoot(const FTreeMapNodeDataRef & NewRoot,const bool bShouldPlayTransition)
```

AST · строки 754–763

```
756 Если ( ActiveRootTreeMapNode != NewRoot )
758   Записывает в ActiveRootTreeMapNode значение NewRoot
761   Вызывает RebuildTreeMap( bShouldPlayTransition )
```

<a id="sym-990251"></a>

## STreeMap::GetTreeRoot

Source/Developer/TreeMap/STreeMap.cpp, строка 766 · function

```
FTreeMapNodeDataPtr STreeMap::GetTreeRoot() const
```

AST · строки 766–769

```
768 Возвращает ActiveRootTreeMapNode
```

<a id="sym-990252"></a>

## STreeMap::CanZoomOut

Source/Developer/TreeMap/STreeMap.cpp, строка 772 · function

```
bool STreeMap::CanZoomOut() const
```

AST · строки 772–779

```
774 Если (ActiveRootTreeMapNode.IsValid() && ActiveRootTreeMapNode->Parent != nullptr)
776   Возвращает true
778 Возвращает false
```

<a id="sym-990253"></a>

## STreeMap::ZoomOut

Source/Developer/TreeMap/STreeMap.cpp, строка 782 · function

```
bool STreeMap::ZoomOut()
```

AST · строки 782–793

```
784 Если (!CanZoomOut())
786   Возвращает false
789 Объявляет — const bool bShouldPlayTransition = true;
790 Вызывает SetTreeRoot(ActiveRootTreeMapNode->Parent->AsShared(), bShouldPlayTransition)
792 Возвращает true
```

<a id="sym-990254"></a>

## STreeMap::RebuildTreeMap

Source/Developer/TreeMap/STreeMap.cpp, строка 796 · function

```
void STreeMap::RebuildTreeMap(const bool bShouldPlayTransition)
```

AST · строки 796–833

```
799 Вызывает StopRenamingNode()
802 Записывает в LastTreeMap значение TreeMap
803 Записывает в LastCachedNodeVisuals значение CachedNodeVisuals
804 Если ( bShouldPlayTransition )
806   Вызывает NavigateAnimationCurve.Play( AsShared() )
808 Иначе
810   Вызывает NavigateAnimationCurve.JumpToEnd()
814 Вызывает TreeMap.Reset()
815 Вызывает CachedNodeVisuals.Reset()
816 Записывает в DraggingVisual значение nullptr
817 Записывает в MouseOverVisual значение nullptr
820 Объявляет — FTreeMapNodeDataPtr NewActiveRoot = FindNodeInCopiedTree(ActiveRootTreeMapNode.ToSharedRef(), TreeMapNodeData.ToSharedRef(), TreeMapNodeData.ToSharedRef());
822 Если (NewActiveRoot.IsValid())
824   Записывает в ActiveRootTreeMapNode значение NewActiveRoot
826 Иначе
828   Записывает в ActiveRootTreeMapNode значение TreeMapNodeData
832 Вызывает ApplyVisualizationToNodes( ActiveRootTreeMapNode.ToSharedRef() )
```

<a id="sym-990255"></a>

## STreeMap::FindNodeVisualUnderCursor

Source/Developer/TreeMap/STreeMap.cpp, строка 836 · function

```
FTreeMapNodeVisualInfo * STreeMap::FindNodeVisualUnderCursor(const FGeometry & MyGeometry,const FVector2D & ScreenSpaceCursorPosition)
```

AST · строки 836–860

```
838 Если ( TreeMap.IsValid() )
840   Объявляет — const FVector2D LocalCursorPosition = MyGeometry.AbsoluteToLocal( ScreenSpaceCursorPosition );
843   Цикл — for( auto VisualIndex = CachedNodeVisuals.Num() - 1; VisualIndex >= 0; --VisualIndex )
845     Объявляет — auto& Visual = CachedNodeVisuals[ VisualIndex ];
848     Если ( Visual.bIsInteractive )
850       Объявляет — const auto VisualRect = FSlateRect( Visual.Position, Visual.Position + Visual.Size );
851       Если ( VisualRect.ContainsPoint( LocalCursorPosition ) )
853         Возвращает &Visual
859 Возвращает nullptr
```

<a id="sym-990256"></a>

## STreeMap::IsNavigationTransitionActive

Source/Developer/TreeMap/STreeMap.cpp, строка 863 · function

```
bool STreeMap::IsNavigationTransitionActive() const
```

Возвращает результат NavigateAnimationCurve.IsPlaying без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–866

```
865 Возвращает NavigateAnimationCurve.IsPlaying()
```

<a id="sym-990257"></a>

## STreeMap::TakeUndoSnapshot

Source/Developer/TreeMap/STreeMap.cpp, строка 869 · function

```
void STreeMap::TakeUndoSnapshot()
```

AST · строки 869–890

```
873 Если ( CurrentUndoLevel != INDEX_NONE )
875   Вызывает UndoStates.RemoveAt( CurrentUndoLevel, UndoStates.Num() - CurrentUndoLevel )
878   Записывает в CurrentUndoLevel значение INDEX_NONE
882 Вызывает UndoStates.Add( this->TreeMapNodeData->CopyNodeRecursively() )
885 Объявляет — const int32 MaxUndoLevels = 200;
886 Если ( UndoStates.Num() > MaxUndoLevels )
888   Вызывает UndoStates.RemoveAt( 0 )
```

<a id="sym-990258"></a>

## STreeMap::FindNodeInCopiedTree

Source/Developer/TreeMap/STreeMap.cpp, строка 893 · function

```
FTreeMapNodeDataPtr STreeMap::FindNodeInCopiedTree(const FTreeMapNodeDataRef & NodeToFind,const FTreeMapNodeDataRef & OriginalNode,const FTreeMapNodeDataRef & CopiedNode) const
```

AST · строки 893–913

```
895 Если ( NodeToFind.Get() == OriginalNode.Get() )
897   Возвращает CopiedNode
900 Цикл — for( int32 ChildNodeIndex = 0; ChildNodeIndex < OriginalNode->Children.Num(); ++ChildNodeIndex )
902   Объявляет — const auto& OriginalChildNode = OriginalNode->Children[ ChildNodeIndex ];
903   Объявляет — const auto& CopiedChildNode = CopiedNode->Children[ ChildNodeIndex ];
905   Объявляет — const auto& FoundMatchingCopy = FindNodeInCopiedTree( NodeToFind, OriginalChildNode.ToSharedRef(), CopiedChildNode.ToSharedRef() );
906   Если ( FoundMatchingCopy.IsValid() )
908     Возвращает FoundMatchingCopy
912 Возвращает nullptr
```

<a id="sym-990259"></a>

## STreeMap::Undo

Source/Developer/TreeMap/STreeMap.cpp, строка 916 · function

```
void STreeMap::Undo()
```

AST · строки 916–952

```
918 Если ( UndoStates.Num() > 0 )
921   Объявляет — int32 UndoStateIndex;
922   Если ( CurrentUndoLevel == INDEX_NONE )
925     Записывает в UndoStateIndex значение UndoStates.Num() - 1
928     Вызывает TakeUndoSnapshot()
930   Иначе
933     Записывает в UndoStateIndex значение CurrentUndoLevel - 1
937   Если ( UndoStateIndex >= 0 )
941     Объявляет — const FTreeMapNodeDataRef NewTreeMapNodeData = UndoStates[ UndoStateIndex ]->CopyNodeRecursively();
942     Объявляет — const FTreeMapNodeDataRef NewActiveRoot = FindNodeInCopiedTree( ActiveRootTreeMapNode.ToSharedRef(), TreeMapNodeData.ToSharedRef(), NewTreeMapNodeData ).ToSharedRef();
943     Записывает в TreeMapNodeData значение NewTreeMapNodeData
945     Объявляет — const bool bShouldPlayTransition = true;
946     Вызывает SetTreeRoot( NewActiveRoot, bShouldPlayTransition )
949     Записывает в CurrentUndoLevel значение UndoStateIndex
```

<a id="sym-990260"></a>

## STreeMap::Redo

Source/Developer/TreeMap/STreeMap.cpp, строка 955 · function

```
void STreeMap::Redo()
```

AST · строки 955–986

```
959 Если ( CurrentUndoLevel != INDEX_NONE )
961   Объявляет — const int32 NextUndoLevel = CurrentUndoLevel + 1;
962   Если ( UndoStates.Num() > NextUndoLevel )
966     Объявляет — const FTreeMapNodeDataRef NewTreeMapNodeData = UndoStates[ NextUndoLevel ]->CopyNodeRecursively();
967     Объявляет — const FTreeMapNodeDataRef NewActiveRoot = FindNodeInCopiedTree( ActiveRootTreeMapNode.ToSharedRef(), TreeMapNodeData.ToSharedRef(), NewTreeMapNodeData ).ToSharedRef();
968     Записывает в TreeMapNodeData значение NewTreeMapNodeData
970     Объявляет — const bool bShouldPlayTransition = true;
971     Вызывает SetTreeRoot( NewActiveRoot, bShouldPlayTransition )
974     Записывает в CurrentUndoLevel значение NextUndoLevel
976     Если ( UndoStates.Num() <= CurrentUndoLevel + 1 )
979       Записывает в CurrentUndoLevel значение INDEX_NONE
982       Вызывает UndoStates.RemoveAt( UndoStates.Num() - 1 )
```

<a id="sym-990261"></a>

## STreeMap::ReparentNode

Source/Developer/TreeMap/STreeMap.cpp, строка 989 · function

```
void STreeMap::ReparentNode(const FTreeMapNodeDataRef DroppedNode,const FTreeMapNodeDataRef NewParentNode)
```

AST · строки 989–1051

```
992 Если ( DroppedNode != TreeMapNodeData )
994   Операция — struct Local { /** Checks to see if the specified Node is a child of 'PossibleParent' at any level */ static bool IsMyParent( const FTreeMapNodeDataRef& Node, const FTreeMapNodeDataRef& PossibleParent ) { if( Node == PossibleParent ) { return true; } if( PossibleParent->Parent != nullptr ) { return IsMyParent( Node, PossibleParent->Parent->AsShared() ); } return false; } }
1014   Если ( !Local::IsMyParent( DroppedNode, NewParentNode ) )
1017     Если ( NewParentNode != DroppedNode )
1020       Если ( &NewParentNode.Get() != DroppedNode->Parent )
1023         Вызывает TakeUndoSnapshot()
1025         Если ( DroppedNode->Parent != nullptr )
1027           Вызывает DroppedNode->Parent->Children.RemoveSingle( DroppedNode )
1029         Вызывает NewParentNode->Children.Add( DroppedNode )
1030         Записывает в DroppedNode->Parent значение &NewParentNode.Get()
1034         Если ( DroppedNode->Size == 0.0f && DroppedNode->IsLeafNode() )
1036           Записывает в DroppedNode->Size значение 1.0f
1040         Объявляет — const bool bShouldPlayTransition = true;
1041         Вызывает RebuildTreeMap( bShouldPlayTransition )
1045         Записывает в HighlightPulseNode значение DroppedNode
1046         Записывает в HighlightPulseStartTime значение FSlateApplication::Get().GetCurrentTime()
```

<a id="sym-990262"></a>

## STreeMap::ReparentNode::Local::IsMyParent

Source/Developer/TreeMap/STreeMap.cpp, строка 997 · function

```
bool STreeMap::ReparentNode::Local::IsMyParent(const FTreeMapNodeDataRef & Node,const FTreeMapNodeDataRef & PossibleParent)
```

AST · строки 997–1010

```
999 Если ( Node == PossibleParent )
1001   Возвращает true
1004 Если ( PossibleParent->Parent != nullptr )
1006   Возвращает IsMyParent( Node, PossibleParent->Parent->AsShared() )
1009 Возвращает false
```

<a id="sym-990263"></a>

## STreeMap::DeleteHoveredNode

Source/Developer/TreeMap/STreeMap.cpp, строка 1054 · function

```
FReply STreeMap::DeleteHoveredNode()
```

AST · строки 1054–1090

```
1056 Объявляет — FReply Reply = FReply::Unhandled();
1059 Если ( !IsNavigationTransitionActive() )
1061   Если ( MouseOverVisual != nullptr )
1064     Объявляет — auto NodeToDelete = MouseOverVisual->NodeData->AsShared();
1065     Если ( NodeToDelete->Parent != nullptr )
1068       Если ( NodeToDelete != ActiveRootTreeMapNode )
1070         Вызывает TakeUndoSnapshot()
1074         Вызывает NodeToDelete->Parent->Children.RemoveSingle( NodeToDelete )
1075         Записывает в NodeToDelete->Parent значение nullptr
1080         Объявляет — const bool bShouldPlayTransition = true;
1081         Вызывает RebuildTreeMap( bShouldPlayTransition )
1083         Записывает в Reply значение FReply::Handled()
1089 Возвращает Reply
```

<a id="sym-990264"></a>

## STreeMap::InsertNewNodeAsChildOfHoveredNode

Source/Developer/TreeMap/STreeMap.cpp, строка 1093 · function

```
FReply STreeMap::InsertNewNodeAsChildOfHoveredNode(const FGeometry & MyGeometry)
```

AST · строки 1093–1122

```
1095 Объявляет — FReply Reply = FReply::Unhandled();
1098 Если ( !IsNavigationTransitionActive() )
1100   Если ( MouseOverVisual != nullptr )
1102     Объявляет — auto ParentNode = MouseOverVisual->NodeData->AsShared();
1109     Объявляет — FTreeMapNodeDataRef NewNode( new FTreeMapNodeData() );
1110     Записывает в NewNode->Size значение 1.0f
1111     Записывает в NewNode->Parent значение MouseOverVisual->NodeData
1114     Объявляет — const bool bIsNewNode = true;
1115     Вызывает StartRenamingNode( MyGeometry, NewNode, MouseOverVisual->Position, bIsNewNode )
1117     Записывает в Reply значение FReply::Handled()
1121 Возвращает Reply
```

<a id="sym-990265"></a>

## STreeMap::SupportsKeyboardFocus

Source/Developer/TreeMap/STreeMap.cpp, строка 1125 · function

```
bool STreeMap::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1125–1128

```
1127 Возвращает true
```

<a id="sym-990266"></a>

## STreeMap::OnKeyDown

Source/Developer/TreeMap/STreeMap.cpp, строка 1131 · function

```
FReply STreeMap::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyboardEvent)
```

AST · строки 1131–1166

```
1133 Объявляет — FReply Reply = FReply::Unhandled();
1135 Объявляет — const FKey Key = InKeyboardEvent.GetKey();
1137 Если ( AllowEditing.Get() )
1139   Если ( Key == EKeys::Delete )
1142     Вызывает DeleteHoveredNode()
1143     Записывает в Reply значение FReply::Handled()
1145   Иначе
1145     Если ( Key == EKeys::Insert )
1148       Вызывает InsertNewNodeAsChildOfHoveredNode( MyGeometry )
1149       Записывает в Reply значение FReply::Handled()
1151     Иначе
1151       Если ( Key == EKeys::Z && InKeyboardEvent.IsControlDown() )
1154         Вызывает Undo()
1155         Записывает в Reply значение FReply::Handled()
1157       Иначе
1157         Если ( Key == EKeys::Y && InKeyboardEvent.IsControlDown() )
1160           Вызывает Redo()
1161           Записывает в Reply значение FReply::Handled()
1165 Возвращает Reply
```

<a id="sym-990267"></a>

## STreeMap::RenamingNode_OnTextCommitted

Source/Developer/TreeMap/STreeMap.cpp, строка 1169 · function

```
void STreeMap::RenamingNode_OnTextCommitted(const FText & NewText,ETextCommit::Type,TSharedRef<FTreeMapNodeData> NodeToRename)
```

AST · строки 1169–1212

```
1171 Объявляет — TSharedPtr<SWidget> RenamingNodeWidgetPinned( RenamingNodeWidget.Pin() );
1172 Если ( RenamingNodeWidgetPinned.IsValid() )
1175   Объявляет — TSharedRef<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow( RenamingNodeWidgetPinned.ToSharedRef() ).ToSharedRef();
1177   Вызывает RenamingNodeWidget.Reset()
1178   Вызывает RenamingNodeData.Reset()
1179   Вызывает FSlateApplication::Get().RequestDestroyWindow( ParentWindow )
1183   Если ( NewText.ToString() != NodeToRename->Name && !NewText.IsEmpty() )
1187     Вызывает TakeUndoSnapshot()
1190     Записывает в NodeToRename->Name значение NewText.ToString()
1192     Если ( bIsNamingNewNode )
1195       Вызывает TakeUndoSnapshot()
1199       Объявляет — auto ParentNode = NodeToRename->Parent->AsShared();
1200       Вызывает ParentNode->Children.Add( NodeToRename )
1203       Объявляет — const bool bShouldPlayTransition = true;
1204       Вызывает RebuildTreeMap( bShouldPlayTransition )
1206     Иначе
```

<a id="sym-990268"></a>

## STreeMap::StartRenamingNode

Source/Developer/TreeMap/STreeMap.cpp, строка 1216 · function

```
void STreeMap::StartRenamingNode(const FGeometry & MyGeometry,const FTreeMapNodeDataRef & NodeData,const FVector2D & RelativePosition,const bool bIsNewNode)
```

AST · строки 1216–1239

```
1218 Объявляет — TSharedRef<SBorder> RenamerWidget = SNew( SBorder );
1220 Объявляет — TSharedRef<SEditableTextBox> EditableText = SNew( SEditableTextBox ) .Text( FText::FromString( NodeData->Name) ) .SelectAllTextWhenFocused( true ) .RevertTextOnEscape( true ) .MinDesiredWidth( 100 ) .OnTextCommitted( this, &STreeMap::RenamingNode_OnTextCommitted, NodeData->AsShared() ) ;
1228 Вызывает RenamerWidget->SetContent( EditableText )
1230 Записывает в RenamingNodeWidget значение RenamerWidget
1231 Записывает в RenamingNodeData значение NodeData
1232 Записывает в bIsNamingNewNode значение bIsNewNode
1234 Объявляет — const bool bFocusImmediately = true;
1235 Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), RenamerWidget, MyGeometry.LocalToAbsolute( RelativePosition ), FPopupTransitionEffect::None, bFocusImmediately )
1238 Вызывает FSlateApplication::Get().SetKeyboardFocus( EditableText, EFocusCause::SetDirectly )
```

<a id="sym-990269"></a>

## STreeMap::StopRenamingNode

Source/Developer/TreeMap/STreeMap.cpp, строка 1243 · function

```
void STreeMap::StopRenamingNode()
```

AST · строки 1243–1252

```
1245 Объявляет — TSharedPtr<SWidget> RenamingNodeWidgetPinned( RenamingNodeWidget.Pin() );
1246 Если ( RenamingNodeWidgetPinned.IsValid() )
1249   Объявляет — TSharedRef<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow( RenamingNodeWidgetPinned.ToSharedRef() ).ToSharedRef();
1250   Вызывает FSlateApplication::Get().RequestDestroyWindow( ParentWindow )
```

<a id="sym-990270"></a>

## STreeMap::ApplyVisualizationToNodes

Source/Developer/TreeMap/STreeMap.cpp, строка 1255 · function

```
void STreeMap::ApplyVisualizationToNodes(const FTreeMapNodeDataRef & Node)
```

AST · строки 1255–1260

```
1257 Объявляет — const FLinearColor RootDefaultColor = FLinearColor( 0.125f, 0.125f, 0.125f );
1258 Объявляет — int32 TreeDepth = 0;
1259 Вызывает ApplyVisualizationToNodesRecursively( Node, RootDefaultColor, TreeDepth )
```

<a id="sym-990271"></a>

## STreeMap::ApplyVisualizationToNodesRecursively

Source/Developer/TreeMap/STreeMap.cpp, строка 1263 · function

```
void STreeMap::ApplyVisualizationToNodesRecursively(const FTreeMapNodeDataRef & Node,const FLinearColor & DefaultColor,const int32 TreeDepth)
```

AST · строки 1263–1365

```
1266 Объявляет — FLinearColor MyDefaultColor = DefaultColor;
1267 Объявляет — auto HSV = MyDefaultColor.LinearRGBToHSV();
1268 Объявляет — const float SaturationReductionPerDepthLevel = 0.05f;
1269 Объявляет — const float MinAllowedSaturation = 0.1f;
1270 Записывает в HSV.G значение FMath::Max( MinAllowedSaturation, HSV.G - TreeDepth * SaturationReductionPerDepthLevel )
1271 Записывает в MyDefaultColor значение HSV.HSVToLinearRGB()
1276 Если ( SizeNodesByAttribute.IsValid() )
1278   Объявляет — FTreeMapAttributeDataPtr* AttributeDataPtr = Node->Attributes.Find( SizeNodesByAttribute->Name );
1279   Если ( AttributeDataPtr != nullptr )
1281     Объявляет — const FTreeMapAttributeData& AttributeData = *AttributeDataPtr->Get();
1284     Если ( ensure( SizeNodesByAttribute->Values.Contains( AttributeData.Value ) ) )
1287       Записывает в Node->Size значение SizeNodesByAttribute->Values[ AttributeData.Value ]->NodeSize
1289     Иначе
1292       Записывает в Node->Size значение Node->IsLeafNode() ? SizeNodesByAttribute->DefaultValue->NodeSize : 0.0f
1295   Иначе
1298     Записывает в Node->Size значение Node->IsLeafNode() ? SizeNodesByAttribute->DefaultValue->NodeSize : 0.0f
1302 Иначе
1314 Если ( ColorNodesByAttribute.IsValid() )
1316   Объявляет — FTreeMapAttributeDataPtr* AttributeDataPtr = Node->Attributes.Find( ColorNodesByAttribute->Name );
1317   Если ( AttributeDataPtr != nullptr )
1319     Объявляет — const FTreeMapAttributeData& AttributeData = *AttributeDataPtr->Get();
1322     Если ( ensure( ColorNodesByAttribute->Values.Contains( AttributeData.Value ) ) )
1324       Записывает в Node->Color значение ColorNodesByAttribute->Values[ AttributeData.Value ]->NodeColor
1326     Иначе
1329       Записывает в Node->Color значение ColorNodesByAttribute->DefaultValue->NodeColor
1332   Иначе
1335     Записывает в Node->Color значение ColorNodesByAttribute->DefaultValue->NodeColor
1338 Иначе
1341   Записывает в Node->Color значение MyDefaultColor
1347 Цикл — for( int32 ChildIndex = 0; ChildIndex < Node->Children.Num(); ++ChildIndex )
1349   Объявляет — const auto& ChildNode = Node->Children[ ChildIndex ];
1352   Объявляет — FLinearColor ChildColor = MyDefaultColor;
1353   Если ( TreeDepth == 0 )
1356     Объявляет — float ColorHue = 360.0f * (float)( ChildIndex + 1 ) / (float)Node->Children.Num();
1357     Объявляет — auto ChildColorHSV = FLinearColor::White;
1358     Записывает в ChildColorHSV.R значение ColorHue
1359     Записывает в ChildColorHSV.G значение 1.0f
1360     Записывает в ChildColor значение ChildColorHSV.HSVToLinearRGB()
1363   Вызывает ApplyVisualizationToNodesRecursively( ChildNode.ToSharedRef(), ChildColor, TreeDepth + 1 )
```

<a id="sym-990272"></a>

## STreeMap::ShowOptionsMenuAt

Source/Developer/TreeMap/STreeMap.cpp, строка 1367 · function

```
void STreeMap::ShowOptionsMenuAt(const FPointerEvent & InMouseEvent)
```

AST · строки 1367–1373

```
1369 Объявляет — FWidgetPath WidgetPath = InMouseEvent.GetEventPath() != nullptr ? *InMouseEvent.GetEventPath() : FWidgetPath();
1370 Объявляет — const FVector2D& ScreenSpacePosition = InMouseEvent.GetScreenSpacePosition();
1372 Вызывает ShowOptionsMenuAtInternal(ScreenSpacePosition, WidgetPath)
```

<a id="sym-990273"></a>

## STreeMap::ShowOptionsMenuAtInternal

Source/Developer/TreeMap/STreeMap.cpp, строка 1375 · function

```
void STreeMap::ShowOptionsMenuAtInternal(const FVector2D & ScreenSpacePosition,const FWidgetPath & WidgetPath)
```

AST · строки 1375–1625

```
1377 Операция — struct Local { static void MakeEditNodeAttributeMenu( FMenuBuilder& MenuBuilder, FTreeMapNodeDataPtr EditingNode, TSharedPtr< FTreeMapAttribute > Attribute, STreeMap* Self ) { MenuBuilder.AddMenuEntry( LOCTEXT( "RemoveAttribute", "Not Set" ), FText(), // No tooltip (intentional) FSlateIcon(), // Icon FUIAction( FExecuteAction::CreateStatic( &Local::EditNodeAttribute_Execute, EditingNode, Attribute, TSharedPtr< FTreeMapAttributeValue >(), Self ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &Local::EditNodeAttribute_IsChecked, EditingNode, Attribute, TSharedPtr< FTreeMapAttributeValue >(), Self ) ), NAME_None, // Extension point EUserInterfaceActionType::ToggleButton ); MenuBuilder.AddMenuSeparator(); // @todo treemap: These probably should be sorted rather than hash order for( auto HashIter( Attribute->Values.CreateConstIterator() ); HashIter; ++HashIter ) { FTreeMapAttributeValuePtr Value = HashIter.Value(); MenuBuilder.AddMenuEntry( FText::FromName( Value->Name ), FText(), // No tooltip (intentional) FSlateIcon(), // Icon FUIAction( FExecuteAction::CreateStatic( &Local::EditNodeAttribute_Execute, EditingNode, Attribute, Value, Self ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &Local::EditNodeAttribute_IsChecked, EditingNode, Attribute, Value, Self ) ), NAME_None, // Extension point EUserInterfaceActionType::ToggleButton ); } } static void EditNodeAttribute_Execute( FTreeMapNodeDataPtr EditingNode, TSharedPtr< FTreeMapAttribute > Attribute, TSharedPtr< FTreeMapAttributeValue > Value, STreeMap* Self ) { bool bAnyChanges = false; if( Value.IsValid() ) { if( !EditingNode->Attributes.Contains( Attribute->Name ) ) { EditingNode->Attributes.Add( Attribute->Name, MakeShareable( new FTreeMapAttributeData( Value->Name ) ) ); bAnyChanges = true; } else if( EditingNode->Attributes[ Attribute->Name ]->Value != Value->Name ) { EditingNode->Attributes[ Attribute->Name ]->Value = Value->Name; bAnyChanges = true; } else { // Nothing changed } } else { // Clearing attribute if( EditingNode->Attributes.Contains( Attribute->Name ) ) { EditingNode->Attributes.Remove( Attribute->Name ); bAnyChanges = true; } else { // Nothing changed } } // Has anything changed? if( bAnyChanges ) { const bool bShouldPlayTransition = true; Self->RebuildTreeMap( bShouldPlayTransition ); } } static bool EditNodeAttribute_IsChecked( FTreeMapNodeDataPtr EditingNode, TSharedPtr< FTreeMapAttribute > Attribute, TSharedPtr< FTreeMapAttributeValue > Value, STreeMap* Self ) { if( Value.IsValid() ) { return EditingNode->Attributes.Contains( Attribute->Name ) && EditingNode->Attributes[ Attribute->Name ]->Value == Value->Name; } else { return !EditingNode->Attributes.Contains( Attribute->Name ); } } static void SizeByAttribute_Execute( TSharedPtr< FTreeMapAttribute > Attribute, STreeMap* Self ) { // Has anything changed? if( Self->SizeNodesByAttribute != Attribute ) { // Apply the new visualization! Self->SizeNodesByAttribute = Attribute; const bool bShouldPlayTransition = true; Self->RebuildTreeMap( bShouldPlayTransition ); } } static bool SizeByAttribute_IsChecked( TSharedPtr< FTreeMapAttribute > Attribute, STreeMap* Self ) { return Self->SizeNodesByAttribute == Attribute; } static void MakeSizeByAttributeMenu( FMenuBuilder& MenuBuilder, STreeMap* Self ) { MenuBuilder.AddMenuEntry( LOCTEXT( "NoSizeByAttribute", "Off" ), FText(), // No tooltip (intentional) FSlateIcon(), // Icon FUIAction( FExecuteAction::CreateStatic( &Local::SizeByAttribute_Execute, TSharedPtr< FTreeMapAttribute >(), Self ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &Local::SizeByAttribute_IsChecked, TSharedPtr< FTreeMapAttribute >(), Self ) ), NAME_None, // Extension point EUserInterfaceActionType::ToggleButton ); if( Self->Customization.IsValid() ) { MenuBuilder.AddMenuSeparator(); // @todo treemap: These probably should be sorted rather than hash order for( auto HashIter( Self->Customization->GetAttributes().CreateConstIterator() ); HashIter; ++HashIter ) { FTreeMapAttributePtr Attribute = HashIter.Value(); MenuBuilder.AddMenuEntry( FText::FromName( Attribute->Name ), FText(), // No tooltip (intentional) FSlateIcon(), // Icon FUIAction( FExecuteAction::CreateStatic( &Local::SizeByAttribute_Execute, Attribute, Self ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &Local::SizeByAttribute_IsChecked, Attribute, Self ) ), NAME_None, // Extension point EUserInterfaceActionType::ToggleButton ); } } } static void ColorByAttribute_Execute( TSharedPtr< FTreeMapAttribute > Attribute, STreeMap* Self ) { // Has anything changed? if( Self->ColorNodesByAttribute != Attribute ) { // Apply the new visualization! Self->ColorNodesByAttribute = Attribute; const bool bShouldPlayTransition = true; Self->RebuildTreeMap( bShouldPlayTransition ); } } static bool ColorByAttribute_IsChecked( TSharedPtr< FTreeMapAttribute > Attribute, STreeMap* Self ) { return Self->ColorNodesByAttribute == Attribute; } static void MakeColorByAttributeMenu( FMenuBuilder& MenuBuilder, STreeMap* Self ) { MenuBuilder.AddMenuEntry( LOCTEXT( "NoColorByAttribute", "Off" ), FText(), // No tooltip (intentional) FSlateIcon(), // Icon FUIAction( FExecuteAction::CreateStatic( &Local::ColorByAttribute_Execute, TSharedPtr< FTreeMapAttribute >(), Self ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &Local::ColorByAttribute_IsChecked, TSharedPtr< FTreeMapAttribute >(), Self ) ), NAME_None, // Extension point EUserInterfaceActionType::ToggleButton ); if( Self->Customization.IsValid() ) { MenuBuilder.AddMenuSeparator(); // @todo treemap: These probably should be sorted rather than hash order for( auto HashIter( Self->Customization->GetAttributes().CreateConstIterator() ); HashIter; ++HashIter ) { FTreeMapAttributePtr Attribute = HashIter.Value(); MenuBuilder.AddMenuEntry( FText::FromName( Attribute->Name ), FText(), // No tooltip (intentional) FSlateIcon(), // Icon FUIAction( FExecuteAction::CreateStatic( &Local::ColorByAttribute_Execute, Attribute, Self ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &Local::ColorByAttribute_IsChecked, Attribute, Self ) ), NAME_None, // Extension point EUserInterfaceActionType::ToggleButton ); } } } }
1584 Если ( Customization.IsValid() )
1586   Объявляет — const bool bShouldCloseMenuAfterSelection = true;
1587   Объявляет — FMenuBuilder OptionsMenuBuilder( bShouldCloseMenuAfterSelection, nullptr );
1589   Если ( AllowEditing.Get() && Customization.IsValid() && MouseOverVisual != nullptr )
1592     Вызывает OptionsMenuBuilder.BeginSection( NAME_None, LOCTEXT( "EditNodeAttributesSection", "Edit Node" ) )
1594     Объявляет — const auto& EditingNode = MouseOverVisual->NodeData->AsShared();
1596     Цикл — for( auto HashIter( Customization->GetAttributes().CreateConstIterator() ); HashIter; ++HashIter )
1598       Объявляет — FTreeMapAttributePtr Attribute = HashIter.Value();
1600       Вызывает OptionsMenuBuilder.AddSubMenu( FText::FromName( Attribute->Name ), LOCTEXT( "EditAttribute_ToolTip", "Edits this attribute on the node under the curosr." ), FNewMenuDelegate::CreateStatic( &Local::MakeEditNodeAttributeMenu, FTreeMapNodeDataPtr( EditingNode ), Attribute, this ) )
1606     Вызывает OptionsMenuBuilder.EndSection()
1609   Вызывает OptionsMenuBuilder.BeginSection( NAME_None, LOCTEXT( "ChangeLayoutSection", "Layout" ) )
1611   Вызывает OptionsMenuBuilder.AddSubMenu( LOCTEXT( "SizeBy", "Size by" ), LOCTEXT( "SizeBy_ToolTip", "Sets which criteria to base the size of the nodes in the tree map on." ), FNewMenuDelegate::CreateStatic( &Local::MakeSizeByAttributeMenu, this ) )
1612   Вызывает OptionsMenuBuilder.AddSubMenu( LOCTEXT( "ColorBy", "Color by" ), LOCTEXT( "ColorBy_ToolTip", "Sets which criteria to base the color of the nodes in the tree map on." ), FNewMenuDelegate::CreateStatic( &Local::MakeColorByAttributeMenu, this ) )
1614   Вызывает OptionsMenuBuilder.EndSection()
1616   Объявляет — TSharedRef< SWidget > WindowContent = SNew( SBorder ) [ OptionsMenuBuilder.MakeWidget() ];
1622   Объявляет — const bool bFocusImmediately = false;
1623   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, WindowContent, ScreenSpacePosition, FPopupTransitionEffect::ContextMenu, bFocusImmediately)
```

<a id="sym-990274"></a>

## STreeMap::ShowOptionsMenuAtInternal::Local::MakeEditNodeAttributeMenu

Source/Developer/TreeMap/STreeMap.cpp, строка 1379 · function

```
void STreeMap::ShowOptionsMenuAtInternal::Local::MakeEditNodeAttributeMenu(FMenuBuilder & MenuBuilder,FTreeMapNodeDataPtr EditingNode,TSharedPtr<FTreeMapAttribute> Attribute,STreeMap * Self)
```

AST · строки 1379–1410

```
1381 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT( "RemoveAttribute", "Not Set" ), FText(), // No tooltip (intentional) FSlateIcon(), // Icon FUIAction( FExecuteAction::CreateStatic( &Local::EditNodeAttribute_Execute, EditingNode, Attribute, TSharedPtr< FTreeMapAttributeValue >(), Self ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &Local::EditNodeAttribute_IsChecked, EditingNode, Attribute, TSharedPtr< FTreeMapAttributeValue >(), Self ) ), NAME_None, // Extension point EUserInterfaceActionType::ToggleButton )
1392 Вызывает MenuBuilder.AddMenuSeparator()
1395 Цикл — for( auto HashIter( Attribute->Values.CreateConstIterator() ); HashIter; ++HashIter )
1397   Объявляет — FTreeMapAttributeValuePtr Value = HashIter.Value();
1399   Вызывает MenuBuilder.AddMenuEntry( FText::FromName( Value->Name ), FText(), // No tooltip (intentional) FSlateIcon(), // Icon FUIAction( FExecuteAction::CreateStatic( &Local::EditNodeAttribute_Execute, EditingNode, Attribute, Value, Self ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &Local::EditNodeAttribute_IsChecked, EditingNode, Attribute, Value, Self ) ), NAME_None, // Extension point EUserInterfaceActionType::ToggleButton )
```

<a id="sym-990275"></a>

## STreeMap::ShowOptionsMenuAtInternal::Local::EditNodeAttribute_Execute

Source/Developer/TreeMap/STreeMap.cpp, строка 1413 · function

```
void STreeMap::ShowOptionsMenuAtInternal::Local::EditNodeAttribute_Execute(FTreeMapNodeDataPtr EditingNode,TSharedPtr<FTreeMapAttribute> Attribute,TSharedPtr<FTreeMapAttributeValue> Value,STreeMap * Self)
```

AST · строки 1413–1453

```
1415 Объявляет — bool bAnyChanges = false;
1416 Если ( Value.IsValid() )
1418   Если ( !EditingNode->Attributes.Contains( Attribute->Name ) )
1420     Вызывает EditingNode->Attributes.Add( Attribute->Name, MakeShareable( new FTreeMapAttributeData( Value->Name ) ) )
1421     Записывает в bAnyChanges значение true
1423   Иначе
1423     Если ( EditingNode->Attributes[ Attribute->Name ]->Value != Value->Name )
1425       Записывает в EditingNode->Attributes[ Attribute->Name ]->Value значение Value->Name
1426       Записывает в bAnyChanges значение true
1428     Иначе
1433 Иначе
1436   Если ( EditingNode->Attributes.Contains( Attribute->Name ) )
1438     Вызывает EditingNode->Attributes.Remove( Attribute->Name )
1439     Записывает в bAnyChanges значение true
1441   Иначе
1448 Если ( bAnyChanges )
1450   Объявляет — const bool bShouldPlayTransition = true;
1451   Вызывает Self->RebuildTreeMap( bShouldPlayTransition )
```

<a id="sym-990276"></a>

## STreeMap::ShowOptionsMenuAtInternal::Local::EditNodeAttribute_IsChecked

Source/Developer/TreeMap/STreeMap.cpp, строка 1456 · function

```
bool STreeMap::ShowOptionsMenuAtInternal::Local::EditNodeAttribute_IsChecked(FTreeMapNodeDataPtr EditingNode,TSharedPtr<FTreeMapAttribute> Attribute,TSharedPtr<FTreeMapAttributeValue> Value,STreeMap * Self)
```

AST · строки 1456–1466

```
1458 Если ( Value.IsValid() )
1460   Возвращает EditingNode->Attributes.Contains( Attribute->Name ) && EditingNode->Attributes[ Attribute->Name ]->Value == Value->Name
1462 Иначе
1464   Возвращает !EditingNode->Attributes.Contains( Attribute->Name )
```

<a id="sym-990277"></a>

## STreeMap::ShowOptionsMenuAtInternal::Local::SizeByAttribute_Execute

Source/Developer/TreeMap/STreeMap.cpp, строка 1469 · function

```
void STreeMap::ShowOptionsMenuAtInternal::Local::SizeByAttribute_Execute(TSharedPtr<FTreeMapAttribute> Attribute,STreeMap * Self)
```

AST · строки 1469–1480

```
1472 Если ( Self->SizeNodesByAttribute != Attribute )
1475   Записывает в Self->SizeNodesByAttribute значение Attribute
1477   Объявляет — const bool bShouldPlayTransition = true;
1478   Вызывает Self->RebuildTreeMap( bShouldPlayTransition )
```

<a id="sym-990278"></a>

## STreeMap::ShowOptionsMenuAtInternal::Local::SizeByAttribute_IsChecked

Source/Developer/TreeMap/STreeMap.cpp, строка 1483 · function

```
bool STreeMap::ShowOptionsMenuAtInternal::Local::SizeByAttribute_IsChecked(TSharedPtr<FTreeMapAttribute> Attribute,STreeMap * Self)
```

Результат определяет оператор == для левого операнда Self->SizeNodesByAttribute и правого операнда Attribute.

AST · строки 1483–1486

```
1485 Возвращает Self->SizeNodesByAttribute == Attribute
```

<a id="sym-990279"></a>

## STreeMap::ShowOptionsMenuAtInternal::Local::MakeSizeByAttributeMenu

Source/Developer/TreeMap/STreeMap.cpp, строка 1489 · function

```
void STreeMap::ShowOptionsMenuAtInternal::Local::MakeSizeByAttributeMenu(FMenuBuilder & MenuBuilder,STreeMap * Self)
```

AST · строки 1489–1523

```
1491 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT( "NoSizeByAttribute", "Off" ), FText(), // No tooltip (intentional) FSlateIcon(), // Icon FUIAction( FExecuteAction::CreateStatic( &Local::SizeByAttribute_Execute, TSharedPtr< FTreeMapAttribute >(), Self ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &Local::SizeByAttribute_IsChecked, TSharedPtr< FTreeMapAttribute >(), Self ) ), NAME_None, // Extension point EUserInterfaceActionType::ToggleButton )
1502 Если ( Self->Customization.IsValid() )
1504   Вызывает MenuBuilder.AddMenuSeparator()
1507   Цикл — for( auto HashIter( Self->Customization->GetAttributes().CreateConstIterator() ); HashIter; ++HashIter )
1509     Объявляет — FTreeMapAttributePtr Attribute = HashIter.Value();
1511     Вызывает MenuBuilder.AddMenuEntry( FText::FromName( Attribute->Name ), FText(), // No tooltip (intentional) FSlateIcon(), // Icon FUIAction( FExecuteAction::CreateStatic( &Local::SizeByAttribute_Execute, Attribute, Self ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &Local::SizeByAttribute_IsChecked, Attribute, Self ) ), NAME_None, // Extension point EUserInterfaceActionType::ToggleButton )
```

<a id="sym-990280"></a>

## STreeMap::ShowOptionsMenuAtInternal::Local::ColorByAttribute_Execute

Source/Developer/TreeMap/STreeMap.cpp, строка 1526 · function

```
void STreeMap::ShowOptionsMenuAtInternal::Local::ColorByAttribute_Execute(TSharedPtr<FTreeMapAttribute> Attribute,STreeMap * Self)
```

AST · строки 1526–1537

```
1529 Если ( Self->ColorNodesByAttribute != Attribute )
1532   Записывает в Self->ColorNodesByAttribute значение Attribute
1534   Объявляет — const bool bShouldPlayTransition = true;
1535   Вызывает Self->RebuildTreeMap( bShouldPlayTransition )
```

<a id="sym-990281"></a>

## STreeMap::ShowOptionsMenuAtInternal::Local::ColorByAttribute_IsChecked

Source/Developer/TreeMap/STreeMap.cpp, строка 1540 · function

```
bool STreeMap::ShowOptionsMenuAtInternal::Local::ColorByAttribute_IsChecked(TSharedPtr<FTreeMapAttribute> Attribute,STreeMap * Self)
```

Результат определяет оператор == для левого операнда Self->ColorNodesByAttribute и правого операнда Attribute.

AST · строки 1540–1543

```
1542 Возвращает Self->ColorNodesByAttribute == Attribute
```

<a id="sym-990282"></a>

## STreeMap::ShowOptionsMenuAtInternal::Local::MakeColorByAttributeMenu

Source/Developer/TreeMap/STreeMap.cpp, строка 1546 · function

```
void STreeMap::ShowOptionsMenuAtInternal::Local::MakeColorByAttributeMenu(FMenuBuilder & MenuBuilder,STreeMap * Self)
```

AST · строки 1546–1580

```
1548 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT( "NoColorByAttribute", "Off" ), FText(), // No tooltip (intentional) FSlateIcon(), // Icon FUIAction( FExecuteAction::CreateStatic( &Local::ColorByAttribute_Execute, TSharedPtr< FTreeMapAttribute >(), Self ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &Local::ColorByAttribute_IsChecked, TSharedPtr< FTreeMapAttribute >(), Self ) ), NAME_None, // Extension point EUserInterfaceActionType::ToggleButton )
1559 Если ( Self->Customization.IsValid() )
1561   Вызывает MenuBuilder.AddMenuSeparator()
1564   Цикл — for( auto HashIter( Self->Customization->GetAttributes().CreateConstIterator() ); HashIter; ++HashIter )
1566     Объявляет — FTreeMapAttributePtr Attribute = HashIter.Value();
1568     Вызывает MenuBuilder.AddMenuEntry( FText::FromName( Attribute->Name ), FText(), // No tooltip (intentional) FSlateIcon(), // Icon FUIAction( FExecuteAction::CreateStatic( &Local::ColorByAttribute_Execute, Attribute, Self ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &Local::ColorByAttribute_IsChecked, Attribute, Self ) ), NAME_None, // Extension point EUserInterfaceActionType::ToggleButton )
```

<a id="sym-990283"></a>

## FTreeMapRect::FTreeMapRect

Source/Developer/TreeMap/TreeMap.cpp, строка 29 · function

```
FTreeMapRect::FTreeMapRect()
```

AST · строки 29–33

```
30 Инициализирует — : Position( FVector2D::ZeroVector ), Size( FVector2D::ZeroVector )
32 Пустое тело функции.
```

<a id="sym-990284"></a>

## FTreeMapNode::FTreeMapNode

Source/Developer/TreeMap/TreeMap.cpp, строка 79 · prototype

```
FTreeMapNode::FTreeMapNode(const FTreeMapNodeDataRef & InitNodeData)
```

[Разбор связанной реализации](symbols-0991.md#sym-990295)

Комментарий исходника

```
Default constructor for FTreeMapNode
```

<a id="sym-990285"></a>

## FTreeMapNode::IsLeafNode

Source/Developer/TreeMap/TreeMap.cpp, строка 82 · function

```
bool FTreeMapNode::IsLeafNode() const
```

AST · строки 82–85

```
84 Возвращает Children.Num() == 0
```

<a id="sym-990286"></a>

## FTreeMap::FTreeMap

Source/Developer/TreeMap/TreeMap.cpp, строка 100 · prototype

```
FTreeMap::FTreeMap(const FTreeMapOptions & Options,const FTreeMapNodeDataRef & RootNodeData)
```

[Разбор связанной реализации](symbols-0991.md#sym-990296)

Комментарий исходника

```
Default constructor for FTreeMap
```

<a id="sym-990287"></a>

## FTreeMap::GetVisuals

Source/Developer/TreeMap/TreeMap.cpp, строка 103 · prototype

```
TArray<FTreeMapNodeVisualInfo> FTreeMap::GetVisuals()
```

[Разбор связанной реализации](symbols-0991.md#sym-990311)

Комментарий исходника

```
ITreeMap interface
```

<a id="sym-990288"></a>

## FTreeMap::AddNodesRecursively

Source/Developer/TreeMap/TreeMap.cpp, строка 115 · prototype

```
void FTreeMap::AddNodesRecursively(FTreeMapNodePtr & Node,const FTreeMapNodeDataRef & NodeData)
```

[Разбор связанной реализации](symbols-0991.md#sym-990297)

Комментарий исходника

```
Recursively sets up nodes in the tree
```

<a id="sym-990289"></a>

## FTreeMap::CalculateNodeSizesRecursively

Source/Developer/TreeMap/TreeMap.cpp, строка 118 · prototype

```
void FTreeMap::CalculateNodeSizesRecursively(const FTreeMapNodeRef & Node,float & MaxNodeSize)
```

[Разбор связанной реализации](symbols-0991.md#sym-990298)

Комментарий исходника

```
Recursively caches the size of each node.  Leaf nodes get the size of their source node, while non-leaf nodes are set to the total size of all of their children
```

<a id="sym-990290"></a>

## FTreeMap::ScaleNodesRecursively

Source/Developer/TreeMap/TreeMap.cpp, строка 121 · prototype

```
void FTreeMap::ScaleNodesRecursively(const FTreeMapNodeRef & NodeToScale,const float ScaleFactor)
```

[Разбор связанной реализации](symbols-0991.md#sym-990300)

Комментарий исходника

```
Scales the specified node and all sub-nodes by the specified amount
```

<a id="sym-990291"></a>

## FTreeMap::MakeStandardTreeNode

Source/Developer/TreeMap/TreeMap.cpp, строка 124 · prototype

```
void FTreeMap::MakeStandardTreeNode(const FTreeMapOptions & Options,FTreeMap::ESplitDirection SplitDirection,const FTreeMapNodeRef & Node)
```

[Разбор связанной реализации](symbols-0991.md#sym-990301)

Комментарий исходника

```
Sets up a node using the standard tree mapping algorithm
```

<a id="sym-990292"></a>

## FTreeMap::MakeSquarifiedTreeNode

Source/Developer/TreeMap/TreeMap.cpp, строка 127 · prototype

```
void FTreeMap::MakeSquarifiedTreeNode(const FTreeMapOptions & Options,const FTreeMapNodeRef & Node)
```

[Разбор связанной реализации](symbols-0991.md#sym-990302)

Комментарий исходника

```
Sets up a node using a squarification method
```

<a id="sym-990293"></a>

## FTreeMap::PartitionNodesRecursively

Source/Developer/TreeMap/TreeMap.cpp, строка 130 · prototype

```
void FTreeMap::PartitionNodesRecursively(const FTreeMapOptions & Options,FTreeMap::ESplitDirection SplitDirection,const FTreeMapNodeRef & Node)
```

[Разбор связанной реализации](symbols-0991.md#sym-990306)

Комментарий исходника

```
Partitions nodes recursively
```

<a id="sym-990294"></a>

## FTreeMap::PadNodesRecursively

Source/Developer/TreeMap/TreeMap.cpp, строка 133 · prototype

```
void FTreeMap::PadNodesRecursively(const FTreeMapOptions & Options,const FTreeMapNodeRef & Node,const int32 TreeDepth)
```

[Разбор связанной реализации](symbols-0991.md#sym-990307)

Комментарий исходника

```
Pad all of the nodes in to make room for titles and border
```

<a id="sym-990295"></a>

## FTreeMapNode::FTreeMapNode

Source/Developer/TreeMap/TreeMap.cpp, строка 145 · function

```
FTreeMapNode::FTreeMapNode(const FTreeMapNodeDataRef & InitNodeData)
```

AST · строки 145–156

```
146 Инициализирует — : Data( InitNodeData ), Children(), Size( 0.0f ), Rect(), PaddedRect(), NameFont(), Name2Font(), CenterTextFont(), bIsInteractive( true )
155 Пустое тело функции.
```

<a id="sym-990296"></a>

## FTreeMap::FTreeMap

Source/Developer/TreeMap/TreeMap.cpp, строка 160 · function

```
FTreeMap::FTreeMap(const FTreeMapOptions & Options,const FTreeMapNodeDataRef & RootNodeData)
```

AST · строки 160–185

```
162 Вызывает AddNodesRecursively( RootNode, RootNodeData )
165 Объявляет — float MaxNodeSize = 0.0f;
166 Вызывает CalculateNodeSizesRecursively( RootNode.ToSharedRef(), MaxNodeSize )
169 Объявляет — const float DisplaySize = Options.DisplayWidth * Options.DisplayHeight;
170 Вызывает ScaleNodesRecursively( RootNode.ToSharedRef(), DisplaySize / MaxNodeSize )
173 Записывает в RootNode->Rect.Position значение FVector2D::ZeroVector
174 Записывает в RootNode->Rect.Size значение FVector2D( Options.DisplayWidth, Options.DisplayHeight )
177 Объявляет — const float DisplayAspect = Options.DisplayWidth / Options.DisplayHeight;
178 Объявляет — const bool bIsWiderThanTall = DisplayAspect >= 1.0f;
179 Объявляет — const auto SplitDirection = bIsWiderThanTall ? ESplitDirection::Horizontal : ESplitDirection::Vertical;
180 Вызывает PartitionNodesRecursively( Options, SplitDirection, RootNode.ToSharedRef() )
183 Объявляет — const int32 TreeDepth = 0;
184 Вызывает PadNodesRecursively( Options, RootNode.ToSharedRef(), TreeDepth )
```

<a id="sym-990297"></a>

## FTreeMap::AddNodesRecursively

Source/Developer/TreeMap/TreeMap.cpp, строка 188 · function

```
void FTreeMap::AddNodesRecursively(FTreeMapNodePtr & OutNode,const FTreeMapNodeDataRef & NodeData)
```

AST · строки 188–201

```
191 Записывает в OutNode значение MakeShareable( new FTreeMapNode( NodeData ) )
194 Перебор — for( const auto& ChildNodeData : NodeData->Children )
196   Объявляет — FTreeMapNodePtr ChildNode;
197   Вызывает AddNodesRecursively( ChildNode, ChildNodeData.ToSharedRef() )
199   Вызывает OutNode->Children.Add( ChildNode )
```

<a id="sym-990298"></a>

## FTreeMap::CalculateNodeSizesRecursively

Source/Developer/TreeMap/TreeMap.cpp, строка 204 · function

```
void FTreeMap::CalculateNodeSizesRecursively(const FTreeMapNodeRef & Node,float & MaxNodeSize)
```

AST · строки 204–248

```
207 Если ( Node->IsLeafNode() )
210   Записывает в Node->Size значение Node->Data->Size
212 Иначе
215   Объявляет — float TotalSizeOfChildren = 0.0f;
216   Объявляет — float MaxSizeOfChildren = 0.0f;
217   Перебор — for( const auto& ChildNode : Node->Children )
219     Вызывает CalculateNodeSizesRecursively( ChildNode.ToSharedRef(), MaxSizeOfChildren )
220     Обновляет TotalSizeOfChildren операцией += с ChildNode->Size
224   Если ( Node->Data->Size > 0.0f )
226     Записывает в Node->Size значение Node->Data->Size
229     Объявляет — const float ScaleFactor = Node->Size / TotalSizeOfChildren;
231     Перебор — for( const auto& ChildNode : Node->Children )
233       Вызывает ScaleNodesRecursively( ChildNode.ToSharedRef(), ScaleFactor )
237   Иначе
240     Записывает в Node->Size значение TotalSizeOfChildren
244   Вызывает Node->Children.Sort( []( const FTreeMapNodePtr& A, const FTreeMapNodePtr& B ) { return A->Size > B->Size; } )
247 Записывает в MaxNodeSize значение FMath::Max( MaxNodeSize, Node->Size )
```

<a id="sym-990299"></a>

## FTreeMap::CalculateNodeSizesRecursively::__anonb7f502b60102

Source/Developer/TreeMap/TreeMap.cpp, строка 244 · function

```
FTreeMap::CalculateNodeSizesRecursively::__anonb7f502b60102( const FTreeMapNodePtr& A, const FTreeMapNodePtr& B )
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — []
244 Возвращает A->Size > B->Size
```

<a id="sym-990300"></a>

## FTreeMap::ScaleNodesRecursively

Source/Developer/TreeMap/TreeMap.cpp, строка 251 · function

```
void FTreeMap::ScaleNodesRecursively(const FTreeMapNodeRef & NodeToScale,const float ScaleFactor)
```

AST · строки 251–259

```
253 Обновляет NodeToScale->Size операцией *= с ScaleFactor
255 Перебор — for( const auto& ChildNode : NodeToScale->Children )
257   Вызывает ScaleNodesRecursively( ChildNode.ToSharedRef(), ScaleFactor )
```

<a id="sym-990301"></a>

## FTreeMap::MakeStandardTreeNode

Source/Developer/TreeMap/TreeMap.cpp, строка 262 · function

```
void FTreeMap::MakeStandardTreeNode(const FTreeMapOptions & Options,FTreeMap::ESplitDirection SplitDirection,const FTreeMapNodeRef & Node)
```

AST · строки 262–285

```
266 Объявляет — FVector2D Offset( FVector2D::ZeroVector );
267 Перебор — for( const auto& ChildNode : Node->Children )
269   Записывает в ChildNode->Rect.Position значение Node->Rect.Position + Offset
271   Объявляет — const float ChildFractionOfParent = ChildNode->Size / Node->Size;
272   Если ( SplitDirection == ESplitDirection::Horizontal )
274     Записывает в ChildNode->Rect.Size.X значение Node->Rect.Size.X * ChildFractionOfParent
275     Записывает в ChildNode->Rect.Size.Y значение Node->Rect.Size.Y
276     Обновляет Offset.X операцией += с ChildNode->Rect.Size.X
278   Иначе
280     Записывает в ChildNode->Rect.Size.X значение Node->Rect.Size.X
281     Записывает в ChildNode->Rect.Size.Y значение Node->Rect.Size.Y * ChildFractionOfParent
282     Обновляет Offset.Y операцией += с ChildNode->Rect.Size.Y
```

<a id="sym-990302"></a>

## FTreeMap::MakeSquarifiedTreeNode

Source/Developer/TreeMap/TreeMap.cpp, строка 288 · function

```
void FTreeMap::MakeSquarifiedTreeNode(const FTreeMapOptions & Options,const FTreeMapNodeRef & InNode)
```

AST · строки 288–435

```
294 Операция — struct Local { /** Figure out the highest aspect ratio of all of the blocks, given the length of the rectangle that we want to place these blocks into */ static float GetWorstAspectInRow( const TArray< FTreeMapNodePtr >& Nodes, const float SubRectShortestSide ) { float MinSize = MAX_FLT; float MaxSize = 0.0f; float TotalSize = 0.0f; for( const auto& Node : Nodes ) { MinSize = FMath::Min( MinSize, Node->Size ); MaxSize = FMath::Max( MaxSize, Node->Size ); TotalSize += Node->Size; } float TotalSizeSquared = TotalSize * TotalSize; float SubRectShortestSideSquared = SubRectShortestSide * SubRectShortestSide; float WorstAspect = FMath::Max( ( SubRectShortestSideSquared * MaxSize ) / TotalSizeSquared, TotalSizeSquared / ( SubRectShortestSideSquared * MinSize ) ); return WorstAspect; } /** Incoming nodes should be sorted, largest to smallest */ static TArray<FTreeMapNodePtr> BuildRowFromNodes( TArray<FTreeMapNodePtr>& Nodes, const float SubRectShortestSide ) { TArray<FTreeMapNodePtr> Row; // Add the first child node to our row Row.Add( Nodes[ 0 ] ); Nodes.RemoveAt( 0 ); // If there are no more nodes to sort, then we're finished for now if( Nodes.Num() > 0 ) { auto NewRow = Row; do { NewRow.Add( Nodes[ 0 ] ); if( GetWorstAspectInRow( Row, SubRectShortestSide ) > GetWorstAspectInRow( NewRow, SubRectShortestSide ) ) { Row = NewRow; // Claim the node from the original list Nodes.RemoveAt( 0 ); } else { break; } } while( Nodes.Num() > 0 ); } return Row; } /** Figures out which nodes will fit */ static void PlaceNodes( TArray<FTreeMapNodePtr>& Row, FTreeMapRect& SubRect ) { float TotalRowSize = 0.0f; for( const auto& Node : Row ) { TotalRowSize += Node->Size; } const FVector2D SubRectMax = SubRect.Position + SubRect.Size; FTreeMapRect PlacementRect = SubRect; if( SubRect.Size.X < SubRect.Size.Y ) { // Taller than wide float RowHeight = TotalRowSize / SubRect.Size.X; if( PlacementRect.Position.Y + RowHeight >= SubRectMax.Y ) { RowHeight = SubRectMax.Y - PlacementRect.Position.Y; } for( int32 ColumnIndex = 0; ColumnIndex < Row.Num(); ++ColumnIndex ) { auto& Node = Row[ ColumnIndex ]; float Width = Node->Size / RowHeight; if( PlacementRect.Position.X + Width > SubRectMax.X || ( ColumnIndex + 1 ) == Row.Num() ) { Width = SubRectMax.X - PlacementRect.Position.X; } Node->Rect.Position = PlacementRect.Position; Node->Rect.Size.X = Width; Node->Rect.Size.Y = RowHeight; PlacementRect.Position.X += Width; } const float NewY = SubRect.Position.Y + RowHeight; SubRect.Size.Y -= NewY - SubRect.Position.Y; SubRect.Position.Y = NewY; } else { // Wider than tall float RowWidth = TotalRowSize / SubRect.Size.Y; if( PlacementRect.Position.X + RowWidth >= SubRectMax.X ) { RowWidth = SubRectMax.X - PlacementRect.Position.X; } for( int32 ColumnIndex = 0; ColumnIndex < Row.Num(); ++ColumnIndex ) { auto& Node = Row[ ColumnIndex ]; float Height = Node->Size / RowWidth; if( PlacementRect.Position.Y + Height > SubRectMax.Y || ( ColumnIndex + 1 ) == Row.Num() ) { Height = SubRectMax.Y - PlacementRect.Position.Y; } Node->Rect.Position = PlacementRect.Position; Node->Rect.Size.X = RowWidth; Node->Rect.Size.Y = Height; PlacementRect.Position.Y += Height; } const float NewX = SubRect.Position.X + RowWidth; SubRect.Size.X -= NewX - SubRect.Position.X; SubRect.Position.X = NewX; } } }
426 Объявляет — auto ChildrenCopy = InNode->Children;
427 Объявляет — FTreeMapRect SubRect = InNode->Rect;
428 Тело цикла — do
430   Объявляет — const auto SubRectShortestSide = FMath::Min( SubRect.Size.X, SubRect.Size.Y );
431   Объявляет — auto Row = Local::BuildRowFromNodes( ChildrenCopy, SubRectShortestSide );
432   Вызывает Local::PlaceNodes( Row, SubRect )
428 Условие продолжения — ( ChildrenCopy.Num() > 0 )
```

<a id="sym-990303"></a>

## FTreeMap::MakeSquarifiedTreeNode::Local::GetWorstAspectInRow

Source/Developer/TreeMap/TreeMap.cpp, строка 297 · function

```
float FTreeMap::MakeSquarifiedTreeNode::Local::GetWorstAspectInRow(const TArray<FTreeMapNodePtr> & Nodes,const float SubRectShortestSide)
```

AST · строки 297–314

```
299 Объявляет — float MinSize = MAX_FLT;
300 Объявляет — float MaxSize = 0.0f;
301 Объявляет — float TotalSize = 0.0f;
302 Перебор — for( const auto& Node : Nodes )
304   Записывает в MinSize значение FMath::Min( MinSize, Node->Size )
305   Записывает в MaxSize значение FMath::Max( MaxSize, Node->Size )
306   Обновляет TotalSize операцией += с Node->Size
309 Объявляет — float TotalSizeSquared = TotalSize * TotalSize;
310 Объявляет — float SubRectShortestSideSquared = SubRectShortestSide * SubRectShortestSide;
312 Объявляет — float WorstAspect = FMath::Max( ( SubRectShortestSideSquared * MaxSize ) / TotalSizeSquared, TotalSizeSquared / ( SubRectShortestSideSquared * MinSize ) );
313 Возвращает WorstAspect
```

<a id="sym-990304"></a>

## FTreeMap::MakeSquarifiedTreeNode::Local::BuildRowFromNodes

Source/Developer/TreeMap/TreeMap.cpp, строка 318 · function

```
TArray<FTreeMapNodePtr> FTreeMap::MakeSquarifiedTreeNode::Local::BuildRowFromNodes(TArray<FTreeMapNodePtr> & Nodes,const float SubRectShortestSide)
```

AST · строки 318–349

```
320 Объявляет — TArray<FTreeMapNodePtr> Row;
323 Вызывает Row.Add( Nodes[ 0 ] )
324 Вызывает Nodes.RemoveAt( 0 )
327 Если ( Nodes.Num() > 0 )
329   Объявляет — auto NewRow = Row;
330   Тело цикла — do
332     Вызывает NewRow.Add( Nodes[ 0 ] )
333     Если ( GetWorstAspectInRow( Row, SubRectShortestSide ) > GetWorstAspectInRow( NewRow, SubRectShortestSide ) )
335       Записывает в Row значение NewRow
338       Вызывает Nodes.RemoveAt( 0 )
340     Иначе
342       Выходит из ближайшего цикла или switch — break;
330   Условие продолжения — ( Nodes.Num() > 0 )
348 Возвращает Row
```

<a id="sym-990305"></a>

## FTreeMap::MakeSquarifiedTreeNode::Local::PlaceNodes

Source/Developer/TreeMap/TreeMap.cpp, строка 353 · function

```
void FTreeMap::MakeSquarifiedTreeNode::Local::PlaceNodes(TArray<FTreeMapNodePtr> & Row,FTreeMapRect & SubRect)
```

AST · строки 353–422

```
355 Объявляет — float TotalRowSize = 0.0f;
356 Перебор — for( const auto& Node : Row )
358   Обновляет TotalRowSize операцией += с Node->Size
361 Объявляет — const FVector2D SubRectMax = SubRect.Position + SubRect.Size;
363 Объявляет — FTreeMapRect PlacementRect = SubRect;
364 Если ( SubRect.Size.X < SubRect.Size.Y )
367   Объявляет — float RowHeight = TotalRowSize / SubRect.Size.X;
368   Если ( PlacementRect.Position.Y + RowHeight >= SubRectMax.Y )
370     Записывает в RowHeight значение SubRectMax.Y - PlacementRect.Position.Y
373   Цикл — for( int32 ColumnIndex = 0; ColumnIndex < Row.Num(); ++ColumnIndex )
375     Объявляет — auto& Node = Row[ ColumnIndex ];
377     Объявляет — float Width = Node->Size / RowHeight;
378     Если ( PlacementRect.Position.X + Width > SubRectMax.X || ( ColumnIndex + 1 ) == Row.Num() )
380       Записывает в Width значение SubRectMax.X - PlacementRect.Position.X
382     Записывает в Node->Rect.Position значение PlacementRect.Position
383     Записывает в Node->Rect.Size.X значение Width
384     Записывает в Node->Rect.Size.Y значение RowHeight
386     Обновляет PlacementRect.Position.X операцией += с Width
389   Объявляет — const float NewY = SubRect.Position.Y + RowHeight;
390   Обновляет SubRect.Size.Y операцией -= с NewY - SubRect.Position.Y
391   Записывает в SubRect.Position.Y значение NewY
393 Иначе
396   Объявляет — float RowWidth = TotalRowSize / SubRect.Size.Y;
397   Если ( PlacementRect.Position.X + RowWidth >= SubRectMax.X )
399     Записывает в RowWidth значение SubRectMax.X - PlacementRect.Position.X
402   Цикл — for( int32 ColumnIndex = 0; ColumnIndex < Row.Num(); ++ColumnIndex )
404     Объявляет — auto& Node = Row[ ColumnIndex ];
406     Объявляет — float Height = Node->Size / RowWidth;
407     Если ( PlacementRect.Position.Y + Height > SubRectMax.Y || ( ColumnIndex + 1 ) == Row.Num() )
409       Записывает в Height значение SubRectMax.Y - PlacementRect.Position.Y
411     Записывает в Node->Rect.Position значение PlacementRect.Position
412     Записывает в Node->Rect.Size.X значение RowWidth
413     Записывает в Node->Rect.Size.Y значение Height
415     Обновляет PlacementRect.Position.Y операцией += с Height
418   Объявляет — const float NewX = SubRect.Position.X + RowWidth;
419   Обновляет SubRect.Size.X операцией -= с NewX - SubRect.Position.X
420   Записывает в SubRect.Position.X значение NewX
```

<a id="sym-990306"></a>

## FTreeMap::PartitionNodesRecursively

Source/Developer/TreeMap/TreeMap.cpp, строка 438 · function

```
void FTreeMap::PartitionNodesRecursively(const FTreeMapOptions & Options,FTreeMap::ESplitDirection SplitDirection,const FTreeMapNodeRef & Node)
```

AST · строки 438–463

```
441 Записывает в Node->PaddedRect значение Node->Rect
443 Если ( !Node->IsLeafNode() )
445   Если ( Options.TreeMapType == ETreeMapType::Standard )
447     Вызывает MakeStandardTreeNode( Options, SplitDirection, Node )
449   Иначе
449     Если ( Options.TreeMapType == ETreeMapType::Squarified )
451       Вызывает MakeSquarifiedTreeNode( Options, Node )
455   Объявляет — auto NextSplitDirection = ( SplitDirection == ESplitDirection::Horizontal ) ? ESplitDirection::Vertical : ESplitDirection::Horizontal;
458   Перебор — for( const auto& ChildNode : Node->Children )
460     Вызывает PartitionNodesRecursively( Options, NextSplitDirection, ChildNode.ToSharedRef() )
```

<a id="sym-990307"></a>

## FTreeMap::PadNodesRecursively

Source/Developer/TreeMap/TreeMap.cpp, строка 466 · function

```
void FTreeMap::PadNodesRecursively(const FTreeMapOptions & Options,const FTreeMapNodeRef & Node,const int32 TreeDepth)
```

AST · строки 466–540

```
470 Объявляет — const auto OriginalNodeRect = Node->Rect;
473 Объявляет — const uint16 MinAllowedFontSize = 8;
474 Записывает в Node->NameFont значение Options.NameFont
475 Записывает в Node->NameFont.Size значение FMath::Max< int32 >( MinAllowedFontSize, Options.NameFont.Size - ( TreeDepth * Options.FontSizeChangeBasedOnDepth ) )
476 Записывает в Node->Name2Font значение Options.Name2Font
477 Записывает в Node->Name2Font.Size значение FMath::Max< int32 >( MinAllowedFontSize, Options.Name2Font.Size - ( TreeDepth * Options.FontSizeChangeBasedOnDepth ) )
478 Записывает в Node->CenterTextFont значение Options.CenterTextFont
479 Записывает в Node->CenterTextFont.Size значение FMath::Max< int32 >( MinAllowedFontSize, Options.CenterTextFont.Size - ( TreeDepth * Options.FontSizeChangeBasedOnDepth ) )
481 Если ( Node != RootNode )
484   Объявляет — const float ContainerOuterPadding = TreeDepth == 1 ? Options.TopLevelContainerOuterPadding : Options.NestedContainerOuterPadding;
485   Объявляет — const FVector2D MaxPadding( Node->PaddedRect.Size * 0.5f );
486   Объявляет — const FVector2D Padding( FMath::Min( ContainerOuterPadding, MaxPadding.X ), FMath::Min( ContainerOuterPadding, MaxPadding.Y ) );
488   Обновляет Node->PaddedRect.Position операцией += с Padding
489   Обновляет Node->PaddedRect.Size операцией -= с Padding * 2.0f
494 Объявляет — auto ChildAreaRect = Node->PaddedRect;
497 Записывает в Node->bIsVisible значение ( ChildAreaRect.Size.X * ChildAreaRect.Size.Y >= Options.MinimumVisibleNodeSize )
498 Записывает в Node->bIsInteractive значение ( TreeDepth <= 1 || ChildAreaRect.Size.X * ChildAreaRect.Size.Y >= Options.MinimumInteractiveNodeSize )
500 Если ( Node->bIsInteractive && Node->bIsVisible )
503   Объявляет — const TSharedRef< FSlateFontMeasure >& FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
504   Объявляет — const float MaxCharacterHeight = FontMeasureService->GetMaxCharacterHeight( Node->NameFont );
505   Объявляет — const float ContainerTitleAreaHeight = MaxCharacterHeight;
509   Объявляет — const float Padding = FMath::Min( ChildAreaRect.Size.Y, ContainerTitleAreaHeight );
510   Обновляет ChildAreaRect.Position.Y операцией += с Padding
511   Обновляет ChildAreaRect.Size.Y операцией -= с Padding
517   Объявляет — const FVector2D MaxPadding( ChildAreaRect.Size * 0.5f );
518   Объявляет — const FVector2D Padding( FMath::Min( Options.ContainerInnerPadding, MaxPadding.X ), FMath::Min( Options.ContainerInnerPadding, MaxPadding.Y ) );
520   Обновляет ChildAreaRect.Position операцией += с Padding
521   Обновляет ChildAreaRect.Size операцией -= с Padding * 2.0f
528 Перебор — for( const auto& ChildNode : Node->Children )
530   Записывает в ChildNode->PaddedRect.Position значение ChildAreaRect.Position + ( ChildNode->PaddedRect.Position - OriginalNodeRect.Position ) / OriginalNodeRect.Size * ChildAreaRect.Size
531   Записывает в ChildNode->PaddedRect.Size значение ChildNode->PaddedRect.Size / OriginalNodeRect.Size * ChildAreaRect.Size
536 Перебор — for( const auto& ChildNode : Node->Children )
538   Вызывает PadNodesRecursively( Options, ChildNode.ToSharedRef(), TreeDepth + 1 )
```

<a id="sym-990308"></a>

## ITreeMap::CreateTreeMap

Source/Developer/TreeMap/TreeMap.cpp, строка 543 · function

```
TSharedRef<ITreeMap> ITreeMap::CreateTreeMap(const FTreeMapOptions & Options,const FTreeMapNodeDataRef & RootNodeData)
```

AST · строки 543–546

```
545 Возвращает MakeShareable( new FTreeMap( Options, RootNodeData ) )
```

<a id="sym-990309"></a>

## ITreeMap::ParseOPMLToTreeMapData

Source/Developer/TreeMap/TreeMap.cpp, строка 550 · function

```
FTreeMapNodeDataPtr ITreeMap::ParseOPMLToTreeMapData(const FString & OPMLFilePath,FString & OutErrorMessage)
```

AST · строки 550–675

```
553 Объявляет — const FString RootNodeName = FPaths::GetBaseFilename( OPMLFilePath );
555 Объявляет — FXmlFile OPML;
556 Объявляет — bool bLoadResult = OPML.LoadFile( OPMLFilePath );
558 Объявляет — FTreeMapNodeDataPtr RootNodeData;
559 Если ( bLoadResult && OPML.IsValid() )
562   Объявляет — const FXmlNode* XmlRoot = OPML.GetRootNode();
563   Если ( XmlRoot != nullptr )
565     Объявляет — const auto& RootName = XmlRoot->GetTag();
566     Если ( RootName.Equals( TEXT( "opml" ), ESearchCase::IgnoreCase ) )
568       Перебор — for( const auto& OuterXmlNode : XmlRoot->GetChildrenNodes() )
570         Объявляет — const auto& OuterNodeName = OuterXmlNode->GetTag();
571         Если ( OuterNodeName.Equals( TEXT( "body" ), ESearchCase::IgnoreCase ) )
573           Операция — struct Local { static void RecursivelyCreateNodes( const FTreeMapNodeDataRef& NodeData, const FXmlNode& XmlNode ) { for( const auto& ChildXmlNode : XmlNode.GetChildrenNodes() ) { const auto& NodeName = ChildXmlNode->GetTag(); if( NodeName.Equals( TEXT( "outline" ), ESearchCase::IgnoreCase ) ) { FTreeMapNodeDataRef ChildNodeData = MakeShareable( new FTreeMapNodeData() ); ChildNodeData->Parent = &NodeData.Get(); // All outline nodes MUST have a text attribute (required as part of OPML spec) const auto& OutlineText = ChildXmlNode->GetAttribute( TEXT( "text" ) ); ChildNodeData->Name = OutlineText; NodeData->Children.Add( ChildNodeData ); // Recurse into children RecursivelyCreateNodes( ChildNodeData, *ChildXmlNode ); // Setup attributes of this node { const float DefaultLeafNodeSize = 1.0f; // Leaf nodes must always have a non-zero size! const float DefaultContainerNodeSize = 0.0f; // 0.0 for container nodes, means "compute my size using my children" ChildNodeData->Size = ChildNodeData->IsLeafNode() ? DefaultLeafNodeSize : DefaultContainerNodeSize; // Parse out any hash tags int32 HashTagCharIndex; while( ChildNodeData->Name.FindChar( '#', HashTagCharIndex ) ) { // Parse hash tag string int32 HashTagLength = 1; while( ( ChildNodeData->Name.Len() > HashTagCharIndex + HashTagLength ) && !FChar::IsWhitespace( ChildNodeData->Name[ HashTagCharIndex + HashTagLength ] ) && ChildNodeData->Name[ HashTagCharIndex + HashTagLength ] != '#' ) { ++HashTagLength; } if( HashTagLength > 1 ) { const FString HashTag = ChildNodeData->Name.Mid( HashTagCharIndex + 1, HashTagLength - 1 ); ChildNodeData->HashTags.Add( HashTag ); // Strip the hash tag ofg of the original string ChildNodeData->Name.MidInline( 0, HashTagCharIndex, EAllowShrinking::No ); if( HashTagCharIndex + HashTagLength < ChildNodeData->Name.Len() ) { ChildNodeData->Name += ChildNodeData->Name.Mid( HashTagCharIndex + HashTagLength ); } } } // Clean up any leftover whitespace in the node name, after stripping out hash tags ChildNodeData->Name.TrimStartAndEndInline(); } } else { // Node that we're not interested in } } } }
641           Записывает в RootNodeData значение MakeShareable( new FTreeMapNodeData() )
642           Записывает в RootNodeData->Parent значение NULL
643           Записывает в RootNodeData->Name значение RootNodeName
644           Вызывает Local::RecursivelyCreateNodes( RootNodeData.ToSharedRef(), *OuterXmlNode )
646         Иначе
652       Если ( !RootNodeData.IsValid() )
654         Записывает в OutErrorMessage значение TEXT( "Couldn't find a 'body' node in the XML document" )
658     Иначе
660       Записывает в OutErrorMessage значение TEXT( "File does not appear to be an OPML-formatted XML document" )
663   Иначе
665     Записывает в OutErrorMessage значение TEXT( "No root node found in XML document" )
668 Иначе
671   Записывает в OutErrorMessage значение OPML.GetLastError()
674 Возвращает RootNodeData
```

<a id="sym-990310"></a>

## ITreeMap::ParseOPMLToTreeMapData::Local::RecursivelyCreateNodes

Source/Developer/TreeMap/TreeMap.cpp, строка 575 · function

```
void ITreeMap::ParseOPMLToTreeMapData::Local::RecursivelyCreateNodes(const FTreeMapNodeDataRef & NodeData,const FXmlNode & XmlNode)
```

AST · строки 575–638

```
577 Перебор — for( const auto& ChildXmlNode : XmlNode.GetChildrenNodes() )
579   Объявляет — const auto& NodeName = ChildXmlNode->GetTag();
580   Если ( NodeName.Equals( TEXT( "outline" ), ESearchCase::IgnoreCase ) )
582     Объявляет — FTreeMapNodeDataRef ChildNodeData = MakeShareable( new FTreeMapNodeData() );
583     Записывает в ChildNodeData->Parent значение &NodeData.Get()
586     Объявляет — const auto& OutlineText = ChildXmlNode->GetAttribute( TEXT( "text" ) );
587     Записывает в ChildNodeData->Name значение OutlineText
588     Вызывает NodeData->Children.Add( ChildNodeData )
591     Вызывает RecursivelyCreateNodes( ChildNodeData, *ChildXmlNode )
596     Объявляет — const float DefaultLeafNodeSize = 1.0f;
597     Объявляет — const float DefaultContainerNodeSize = 0.0f;
598     Записывает в ChildNodeData->Size значение ChildNodeData->IsLeafNode() ? DefaultLeafNodeSize : DefaultContainerNodeSize
601     Объявляет — int32 HashTagCharIndex;
602     Цикл с условием — while( ChildNodeData->Name.FindChar( '#', HashTagCharIndex ) )
605       Объявляет — int32 HashTagLength = 1;
606       Цикл с условием — while( ( ChildNodeData->Name.Len() > HashTagCharIndex + HashTagLength ) && !FChar::IsWhitespace( ChildNodeData->Name[ HashTagCharIndex + HashTagLength ] ) && ChildNodeData->Name[ HashTagCharIndex + HashTagLength ] != '#' )
610         Операция — ++HashTagLength
614       Если ( HashTagLength > 1 )
616         Объявляет — const FString HashTag = ChildNodeData->Name.Mid( HashTagCharIndex + 1, HashTagLength - 1 );
618         Вызывает ChildNodeData->HashTags.Add( HashTag )
621         Вызывает ChildNodeData->Name.MidInline( 0, HashTagCharIndex, EAllowShrinking::No )
622         Если ( HashTagCharIndex + HashTagLength < ChildNodeData->Name.Len() )
624           Обновляет ChildNodeData->Name операцией += с ChildNodeData->Name.Mid( HashTagCharIndex + HashTagLength )
630     Вызывает ChildNodeData->Name.TrimStartAndEndInline()
633   Иначе
```

<a id="sym-990311"></a>

## FTreeMap::GetVisuals

Source/Developer/TreeMap/TreeMap.cpp, строка 678 · function

```
TArray<FTreeMapNodeVisualInfo> FTreeMap::GetVisuals()
```

AST · строки 678–725

```
680 Объявляет — TArray<FTreeMapNodeVisualInfo> Visuals;
682 Операция — struct Local { static void RecursivelyGatherVisuals( TArray<FTreeMapNodeVisualInfo>& VisualsList, const FTreeMapNodeRef& Node ) { if (!Node->bIsVisible) { return; } // Add a visual for the node that was passed in. We'll recurse down into children afterwards.
			FTreeMapNodeVisualInfo Visual;
			Visual.NodeData = Node->Data.Get();
			Visual.Position = Node->PaddedRect.Position;
			Visual.Size = Node->PaddedRect.Size;
			Visual.Color = Node->Data->Color;
			Visual.NameFont = Node->NameFont;
			Visual.Name2Font = Node->Name2Font;
			Visual.CenterTextFont = Node->CenterTextFont;
			Visual.bIsInteractive = Node->bIsInteractive;

			// If the node is non-interactive, then ghost it
			if( !Visual.bIsInteractive )
			{
				Visual.Color.A *= 0.25f;
			}

			VisualsList.Add( Visual );


			// Process children
			for( auto ChildNodeIndex = 0; ChildNodeIndex < Node->Children.Num(); ++ChildNodeIndex )
			{
				const auto& ChildNode = Node->Children[ ChildNodeIndex ];

				// Make up a distinct color for all of the root's top level nodes RecursivelyGatherVisuals( VisualsList, ChildNode.ToSharedRef() ); } } }
722 Вызывает Local::RecursivelyGatherVisuals( Visuals, RootNode.ToSharedRef() )
724 Возвращает Visuals
```

<a id="sym-990312"></a>

## FTreeMap::GetVisuals::Local::RecursivelyGatherVisuals

Source/Developer/TreeMap/TreeMap.cpp, строка 684 · function

```
void FTreeMap::GetVisuals::Local::RecursivelyGatherVisuals(TArray<FTreeMapNodeVisualInfo> & VisualsList,const FTreeMapNodeRef & Node)
```

AST · строки 684–719

```
686 Если (!Node->bIsVisible)
688   Завершает вызов без значения
692 Объявляет — FTreeMapNodeVisualInfo Visual;
693 Записывает в Visual.NodeData значение Node->Data.Get()
694 Записывает в Visual.Position значение Node->PaddedRect.Position
695 Записывает в Visual.Size значение Node->PaddedRect.Size
696 Записывает в Visual.Color значение Node->Data->Color
697 Записывает в Visual.NameFont значение Node->NameFont
698 Записывает в Visual.Name2Font значение Node->Name2Font
699 Записывает в Visual.CenterTextFont значение Node->CenterTextFont
700 Записывает в Visual.bIsInteractive значение Node->bIsInteractive
703 Если ( !Visual.bIsInteractive )
705   Обновляет Visual.Color.A операцией *= с 0.25f
708 Вызывает VisualsList.Add( Visual )
712 Цикл — for( auto ChildNodeIndex = 0; ChildNodeIndex < Node->Children.Num(); ++ChildNodeIndex )
714   Объявляет — const auto& ChildNode = Node->Children[ ChildNodeIndex ];
717   Вызывает RecursivelyGatherVisuals( VisualsList, ChildNode.ToSharedRef() )
```

<a id="sym-990313"></a>

## FTreeMapModule::StartupModule

Source/Developer/TreeMap/TreeMapModule.cpp, строка 17 · function

```
void FTreeMapModule::StartupModule()
```

Передаёт управление FTreeMapStyle::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает FTreeMapStyle::Initialize()
```

<a id="sym-990314"></a>

## FTreeMapModule::ShutdownModule

Source/Developer/TreeMap/TreeMapModule.cpp, строка 22 · function

```
void FTreeMapModule::ShutdownModule()
```

Передаёт управление FTreeMapStyle::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает FTreeMapStyle::Shutdown()
```

<a id="sym-990315"></a>

## IMPLEMENT_MODULE

Source/Developer/TreeMap/TreeMapModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FTreeMapModule,TreeMap)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-990316"></a>

## FTreeMapStyle::Initialize

Source/Developer/TreeMap/TreeMapStyle.cpp, строка 12 · function

```
void FTreeMapStyle::Initialize()
```

AST · строки 12–19

```
14 Если (!StyleInstance.IsValid())
16   Записывает в StyleInstance значение Create()
17   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-990317"></a>

## FTreeMapStyle::Shutdown

Source/Developer/TreeMap/TreeMapStyle.cpp, строка 21 · function

```
void FTreeMapStyle::Shutdown()
```

AST · строки 21–26

```
23 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
24 Вызывает ensure(StyleInstance.IsUnique())
25 Вызывает StyleInstance.Reset()
```

<a id="sym-990318"></a>

## FTreeMapStyle::GetStyleSetName

Source/Developer/TreeMap/TreeMapStyle.cpp, строка 28 · function

```
FName FTreeMapStyle::GetStyleSetName()
```

AST · строки 28–32

```
30 Объявляет — static FName StyleSetName(TEXT("TreeMapStyle"));
31 Возвращает StyleSetName
```

<a id="sym-990319"></a>

## FTreeMapStyle::Create

Source/Developer/TreeMap/TreeMapStyle.cpp, строка 34 · function

```
TSharedRef<FSlateStyleSet> FTreeMapStyle::Create()
```

AST · строки 34–49

```
36 Объявляет — TSharedRef<FSlateStyleSet> StyleRef = MakeShareable(new FSlateStyleSet(FTreeMapStyle::GetStyleSetName()));
37 Вызывает StyleRef->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
38 Вызывает StyleRef->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
40 Объявляет — FSlateStyleSet& Style = StyleRef.Get();
43 Вызывает Style.Set( "TreeMap.Background", new BOX_BRUSH( "TreeMap/TreeMap_Background", FMargin( 5.f / 12.f ) ) )
44 Вызывает Style.Set( "TreeMap.NodeBackground", new BOX_BRUSH( "TreeMap/TreeMap_NodeBackground", FMargin( 5.f / 12.f ) ) )
45 Вызывает Style.Set( "TreeMap.HoveredNodeBackground", new BOX_BRUSH( "TreeMap/TreeMap_NodeHoveredBackground", FMargin(5.f/12.f) ) )
46 Вызывает Style.Set( "TreeMap.BorderPadding", FVector2D(1,0) )
48 Возвращает StyleRef
```

<a id="sym-990320"></a>

## FTreeMapStyle::Get

Source/Developer/TreeMap/TreeMapStyle.cpp, строка 55 · function

```
const ISlateStyle & FTreeMapStyle::Get()
```

Границы Ctags · строки 55–58

```
57 Возвращает *StyleInstance
```

<a id="sym-990321"></a>

## STurnkeyReadInputModal::Construct

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.cpp, строка 19 · function

```
void STurnkeyReadInputModal::Construct(const FArguments & InArgs)
```

AST · строки 19–86

```
22 Записывает в Prompt значение InArgs._Prompt
23 Записывает в Default значение InArgs._Default
24 Записывает в OnFinished значение InArgs._OnFinished
25 Записывает в Value значение Default
28 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(8) [ SNew(SVerticalBox) // prompt +SVerticalBox::Slot() .AutoHeight() .Padding(4,4) [ SNew(STextBlock) .Text( FText::FromString(Prompt) ) ] // text input +SVerticalBox::Slot() .FillHeight(1) .Padding(4,4) .VAlign(VAlign_Top) [ SNew(SEditableTextBox) .Text_Lambda( [this]() { return FText::FromString(Value); } ) .OnTextChanged_Lambda( [this]( const FText& NewText ) { Value = NewText.ToString(); } ) .OnTextCommitted_Lambda( [this]( const FText& NewText, ETextCommit::Type CommitType ) { if (CommitType == ETextCommit::OnEnter) { FinishAction(); } }) ] // button area +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ // ok button SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(5,5) .AutoWidth() [ SNew(SPrimaryButton) .Text(LOCTEXT("OK", "OK")) .OnClicked_Lambda( [this]() { FinishAction(); return FReply::Handled(); }) ] ] ] ]
```

<a id="sym-990322"></a>

## STurnkeyReadInputModal::Construct::__anon90a56a020102

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.cpp, строка 52 · function

```
STurnkeyReadInputModal::Construct::__anon90a56a020102()
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — [this]
52 Возвращает FText::FromString(Value)
```

<a id="sym-990323"></a>

## STurnkeyReadInputModal::Construct::__anon90a56a020202

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.cpp, строка 53 · function

```
STurnkeyReadInputModal::Construct::__anon90a56a020202( const FText& NewText )
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — [this]
53 Записывает в Value значение NewText.ToString()
```

<a id="sym-990324"></a>

## STurnkeyReadInputModal::Construct::__anon90a56a020302

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.cpp, строка 55 · function

```
STurnkeyReadInputModal::Construct::__anon90a56a020302( const FText& NewText, ETextCommit::Type CommitType )
```

Лямбда AST · строки 55–60

```
54 Захват лямбды — [this]
56 Если (CommitType == ETextCommit::OnEnter)
58   Вызывает FinishAction()
```

<a id="sym-990325"></a>

## STurnkeyReadInputModal::Construct::__anon90a56a020402

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.cpp, строка 78 · function

```
STurnkeyReadInputModal::Construct::__anon90a56a020402()
```

Лямбда AST · строки 78–81

```
77 Захват лямбды — [this]
79 Вызывает FinishAction()
80 Возвращает FReply::Handled()
```

<a id="sym-990326"></a>

## STurnkeyReadInputModal::FinishAction

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.cpp, строка 89 · function

```
void STurnkeyReadInputModal::FinishAction()
```

AST · строки 89–95

```
91 Объявляет — TSharedPtr<FJsonObject> Result = MakeShared<FJsonObject>();
92 Вызывает Result->SetStringField( TEXT("Result"), Value )
94 Вызывает OnFinished.ExecuteIfBound(Result)
```

<a id="sym-990327"></a>

## STurnkeyReadInputIntModal::Construct

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.cpp, строка 102 · function

```
void STurnkeyReadInputIntModal::Construct(const FArguments & InArgs)
```

AST · строки 102–260

```
105 Записывает в Prompt значение InArgs._Prompt
106 Записывает в Options значение InArgs._Options
107 Записывает в bIsCancellable значение InArgs._IsCancellable
108 Записывает в DefaultValue значение InArgs._DefaultValue
109 Записывает в OnFinished значение InArgs._OnFinished
110 Записывает в Value значение DefaultValue
113 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
114 Объявляет — TSharedPtr<SHorizontalBox> ButtonBox;
115 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(8) [ SNew(SVerticalBox) // prompt +SVerticalBox::Slot() .AutoHeight() .Padding(4,4) [ SNew(STextBlock) .Text( FText::FromString(Prompt) ) ] // container widget +SVerticalBox::Slot() .FillHeight(1) .Padding(16,16) [ SAssignNew(VerticalBox, SVerticalBox) ] // button area +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SAssignNew(ButtonBox, SHorizontalBox) // ok button +SHorizontalBox::Slot() .AutoWidth() .Padding(5,5) [ SNew(SPrimaryButton) .Text(LOCTEXT("OK", "OK")) .IsEnabled_Lambda( [this]() { return Value > 0; } ) .OnClicked_Lambda( [this]() { FinishAction(); return FReply::Handled(); }) ] ] ] ]
167 Если ( bIsCancellable )
169   Операция — ButtonBox->AddSlot() .AutoWidth() .Padding(5,5) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked_Lambda( [this]() { Value = 0; FinishAction(); return FReply::Handled(); }) ]
189 Объявляет — int ResultValue = 1;
190 Цикл — for( int OptionIndex = 0; OptionIndex < Options.Num(); OptionIndex++ )
192   Объявляет — FString OptionValue = Options[OptionIndex];
193   Если ( OptionValue.RemoveFromStart(TEXT(";")) )
196     Операция — VerticalBox->AddSlot() .Padding(4,4) [ SNew(STextBlock) .Text( FText::FromString(OptionValue) ) ]
203   Иначе
205     Объявляет — TSharedPtr<STextBlock> TextBlock;
208     Операция — VerticalBox->AddSlot() .Padding(4,4) [ // radio button SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .IsChecked_Lambda( [this, ResultValue]() { return (Value == ResultValue) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ) .OnCheckStateChanged_Lambda([this, ResultValue](const ECheckBoxState NewState) { if (NewState == ECheckBoxState::Checked) { Value = ResultValue; } }) ] // label +SHorizontalBox::Slot() .FillWidth(1.0) .VAlign(VAlign_Top) [ SAssignNew(TextBlock, STextBlock) .Text( FText::FromString(OptionValue) ) .OnDoubleClicked_Lambda([this, ResultValue](const FGeometry& MyGeometry, const FPointerEvent& PointerEvent) { // double click the label to select the option immediately Value = ResultValue; FinishAction(); return FReply::Handled(); }) ] ]
249     Вызывает TextBlock->SetOnMouseButtonUp( FPointerEventHandler::CreateLambda( [this, ResultValue](const FGeometry& MyGeometry, const FPointerEvent& PointerEvent) { Value = ResultValue; return FReply::Handled(); }))
257     Операция — ResultValue++
259 Операция — ;
```

<a id="sym-990328"></a>

## STurnkeyReadInputIntModal::Construct::__anon90a56a020502

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.cpp, строка 155 · function

```
STurnkeyReadInputIntModal::Construct::__anon90a56a020502()
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [this]
155 Возвращает Value > 0
```

<a id="sym-990329"></a>

## STurnkeyReadInputIntModal::Construct::__anon90a56a020602

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.cpp, строка 157 · function

```
STurnkeyReadInputIntModal::Construct::__anon90a56a020602()
```

Лямбда AST · строки 157–160

```
156 Захват лямбды — [this]
158 Вызывает FinishAction()
159 Возвращает FReply::Handled()
```

<a id="sym-990330"></a>

## STurnkeyReadInputIntModal::Construct::__anon90a56a020702

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.cpp, строка 180 · function

```
STurnkeyReadInputIntModal::Construct::__anon90a56a020702()
```

Лямбда AST · строки 180–184

```
179 Захват лямбды — [this]
181 Записывает в Value значение 0
182 Вызывает FinishAction()
183 Возвращает FReply::Handled()
```

<a id="sym-990331"></a>

## STurnkeyReadInputIntModal::Construct::__anon90a56a020802

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.cpp, строка 219 · function

```
STurnkeyReadInputIntModal::Construct::__anon90a56a020802()
```

Лямбда AST · строки 219–219

```
219 Захват лямбды — [this, ResultValue]
219 Возвращает (Value == ResultValue) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-990332"></a>

## STurnkeyReadInputIntModal::Construct::__anon90a56a020902

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.cpp, строка 221 · function

```
STurnkeyReadInputIntModal::Construct::__anon90a56a020902(const ECheckBoxState NewState)
```

Лямбда AST · строки 221–226

```
220 Захват лямбды — [this, ResultValue]
222 Если (NewState == ECheckBoxState::Checked)
224   Записывает в Value значение ResultValue
```

<a id="sym-990333"></a>

## STurnkeyReadInputIntModal::Construct::__anon90a56a020a02

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.cpp, строка 238 · function

```
STurnkeyReadInputIntModal::Construct::__anon90a56a020a02(const FGeometry& MyGeometry, const FPointerEvent& PointerEvent)
```

Лямбда AST · строки 238–243

```
237 Захват лямбды — [this, ResultValue]
240 Записывает в Value значение ResultValue
241 Вызывает FinishAction()
242 Возвращает FReply::Handled()
```

<a id="sym-990334"></a>

## STurnkeyReadInputIntModal::Construct::__anon90a56a020b02

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.cpp, строка 250 · function

```
STurnkeyReadInputIntModal::Construct::__anon90a56a020b02(const FGeometry& MyGeometry, const FPointerEvent& PointerEvent)
```

Лямбда AST · строки 250–253

```
249 Захват лямбды — [this, ResultValue]
251 Записывает в Value значение ResultValue
252 Возвращает FReply::Handled()
```

<a id="sym-990335"></a>

## STurnkeyReadInputIntModal::FinishAction

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.cpp, строка 263 · function

```
void STurnkeyReadInputIntModal::FinishAction()
```

AST · строки 263–269

```
265 Объявляет — TSharedPtr<FJsonObject> Result = MakeShared<FJsonObject>();
266 Вызывает Result->SetNumberField( TEXT("Result"), static_cast<double>(Value) )
268 Вызывает OnFinished.ExecuteIfBound(Result)
```

<a id="sym-990336"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.h, строка 11 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTurnkeyActionComplete,TSharedPtr<class FJsonObject>)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTurnkeyActionComplete,TSharedPtr<class FJsonObject>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-990337"></a>

## STurnkeyReadInputModal::SLATE_BEGIN_ARGS

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.h, строка 16 · function

```
STurnkeyReadInputModal::SLATE_BEGIN_ARGS(STurnkeyReadInputModal)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-990338"></a>

## STurnkeyReadInputModal::SLATE_ARGUMENT

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.h, строка 17 · prototype

```
STurnkeyReadInputModal::SLATE_ARGUMENT(FString,Prompt)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-990339"></a>

## STurnkeyReadInputModal::SLATE_ARGUMENT

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.h, строка 18 · prototype

```
STurnkeyReadInputModal::SLATE_ARGUMENT(FString,Default)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-990340"></a>

## STurnkeyReadInputModal::SLATE_EVENT

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.h, строка 19 · prototype

```
STurnkeyReadInputModal::SLATE_EVENT(FOnTurnkeyActionComplete,OnFinished)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-990341"></a>

## STurnkeyReadInputModal::SLATE_END_ARGS

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.h, строка 20 · prototype

```
STurnkeyReadInputModal::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-990342"></a>

## STurnkeyReadInputModal::Construct

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.h, строка 23 · prototype

```
void STurnkeyReadInputModal::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0991.md#sym-990321)

<a id="sym-990343"></a>

## STurnkeyReadInputModal::FinishAction

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.h, строка 26 · prototype

```
void STurnkeyReadInputModal::FinishAction()
```

[Разбор связанной реализации](symbols-0991.md#sym-990326)

<a id="sym-990344"></a>

## STurnkeyReadInputIntModal::SLATE_BEGIN_ARGS

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.h, строка 38 · function

```
STurnkeyReadInputIntModal::SLATE_BEGIN_ARGS(STurnkeyReadInputIntModal)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-990345"></a>

## STurnkeyReadInputIntModal::SLATE_ARGUMENT

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.h, строка 39 · prototype

```
STurnkeyReadInputIntModal::SLATE_ARGUMENT(FString,Prompt)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-990346"></a>

## STurnkeyReadInputIntModal::SLATE_ARGUMENT

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.h, строка 40 · prototype

```
STurnkeyReadInputIntModal::SLATE_ARGUMENT(TArray<FString>,Options)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-990347"></a>

## STurnkeyReadInputIntModal::SLATE_ARGUMENT

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.h, строка 41 · prototype

```
STurnkeyReadInputIntModal::SLATE_ARGUMENT(bool,IsCancellable)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-990348"></a>

## STurnkeyReadInputIntModal::SLATE_ARGUMENT

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.h, строка 42 · prototype

```
STurnkeyReadInputIntModal::SLATE_ARGUMENT(int,DefaultValue)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-990349"></a>

## STurnkeyReadInputIntModal::SLATE_EVENT

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.h, строка 43 · prototype

```
STurnkeyReadInputIntModal::SLATE_EVENT(FOnTurnkeyActionComplete,OnFinished)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-990350"></a>

## STurnkeyReadInputIntModal::SLATE_END_ARGS

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.h, строка 44 · prototype

```
STurnkeyReadInputIntModal::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-990351"></a>

## STurnkeyReadInputIntModal::Construct

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.h, строка 47 · prototype

```
void STurnkeyReadInputIntModal::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0991.md#sym-990327)

<a id="sym-990352"></a>

## STurnkeyReadInputIntModal::FinishAction

Source/Developer/TurnkeyIO/Private/STurnkeyIOWidgets.h, строка 50 · prototype

```
void STurnkeyReadInputIntModal::FinishAction()
```

[Разбор связанной реализации](symbols-0991.md#sym-990335)

<a id="sym-990353"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTurnkeyIO,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-990354"></a>

## FTurnkeyEditorIOServerRunnable::FTurnkeyEditorIOServerRunnable

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 30 · function

```
FTurnkeyEditorIOServerRunnable::FTurnkeyEditorIOServerRunnable(TSharedPtr<FSocket> InServerSocket)
```

AST · строки 30–35

```
31 Инициализирует — : ServerSocket(InServerSocket)
33 Вызывает ReceiveBuffer.AddZeroed(10240)
34 Записывает в ActionCompleteEvent значение FPlatformProcess::GetSynchEventFromPool(true)
```

<a id="sym-990355"></a>

## FTurnkeyEditorIOServerRunnable::~FTurnkeyEditorIOServerRunnable

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 38 · function

```
FTurnkeyEditorIOServerRunnable::~FTurnkeyEditorIOServerRunnable()
```

AST · строки 38–42

```
40 Вызывает FPlatformProcess::ReturnSynchEventToPool(ActionCompleteEvent)
41 Записывает в ActionCompleteEvent значение nullptr
```

<a id="sym-990356"></a>

## FTurnkeyEditorIOServerRunnable::Run

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 45 · function

```
uint32 FTurnkeyEditorIOServerRunnable::Run()
```

AST · строки 45–86

```
47 Цикл с условием — while(!IsEngineExitRequested() && ServerSocket.IsValid())
50   Вызывает UE_LOGF( LogTurnkeyIO, Verbose, "Turnkey IO waiting for connection...")
51   Записывает в ClientSocket значение TSharedPtr<FSocket>( ServerSocket->Accept(TEXT("TurnkeyIOClient")) )
52   Если (!IsClientConnected())
54     Вызывает UE_LOGF( LogTurnkeyIO, Verbose, "Client not connected")
55     Переходит к следующей итерации — continue;
57   Вызывает UE_LOGF( LogTurnkeyIO, Verbose, "Client connected")
60   Объявляет — TSharedPtr<FJsonObject> Message = ReceiveMessage();
61   Если (Message.IsValid())
63     Объявляет — TSharedPtr<FJsonObject> Action = Message->GetObjectField(TEXT("Action"));
64     Если (Action.IsValid())
66       Вызывает HandleActionMessage(Action)
71   Вызывает UE_LOGF( LogTurnkeyIO, Verbose, "Transaction complete. Disconnecting" )
72   Если (ClientSocket)
74     Вызывает ClientSocket->Close()
75     Вызывает ClientSocket.Reset()
79   Если (ServerSocket.IsValid())
81     Вызывает FPlatformProcess::Sleep(0.1f)
85 Возвращает 0
```

<a id="sym-990357"></a>

## FTurnkeyEditorIOServerRunnable::Stop

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 89 · function

```
void FTurnkeyEditorIOServerRunnable::Stop()
```

AST · строки 89–105

```
91 Если (ServerSocket.IsValid())
93   Вызывает ServerSocket->Close()
94   Вызывает ServerSocket.Reset()
96 Если (ClientSocket.IsValid())
98   Вызывает ClientSocket->Close()
99   Вызывает ClientSocket.Reset()
101 Если (ActionCompleteEvent)
103   Вызывает ActionCompleteEvent->Trigger()
```

<a id="sym-990358"></a>

## FTurnkeyEditorIOServerRunnable::OnActionFinish

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 109 · function

```
void FTurnkeyEditorIOServerRunnable::OnActionFinish(TSharedPtr<FJsonObject> Result)
```

AST · строки 109–125

```
111 Если (Window.IsValid())
113   Объявляет — TSharedPtr<SWindow> OldWindow = Window;
114   Вызывает Window.Reset()
115   Вызывает OldWindow->RequestDestroyWindow()
118 Вызывает UE_LOGF( LogTurnkeyIO, Verbose, "Turnkey action completed. Sending reply.")
119 Вызывает SendMessage(Result)
121 Вызывает UE_LOGF( LogTurnkeyIO, Verbose, "Turnkey awaiting ack")
122 Объявляет — TSharedPtr<FJsonObject> Ack = ReceiveMessage();
124 Вызывает ActionCompleteEvent->Trigger()
```

<a id="sym-990359"></a>

## FTurnkeyEditorIOServerRunnable::HandleActionMessage

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 128 · function

```
void FTurnkeyEditorIOServerRunnable::HandleActionMessage(TSharedPtr<FJsonObject> Action)
```

AST · строки 128–165

```
131 Объявляет — FString Type;
132 Если (!Action->TryGetStringField(TEXT("Type"), Type ))
134   Вызывает UE_LOGF( LogTurnkeyIO, Error, "Invalid action message" )
135   Завершает вызов без значения
139 Вызывает ActionCompleteEvent->Reset()
140 Если (Type.Equals(TEXT("PauseForUser"), ESearchCase::IgnoreCase ) )
142   Вызывает DoPauseForUser(Action)
144 Иначе
144   Если (Type.Equals(TEXT("ReadInput"), ESearchCase::IgnoreCase ) )
146     Вызывает DoReadInput(Action)
148   Иначе
148     Если (Type.Equals(TEXT("ReadInputInt"), ESearchCase::IgnoreCase ) )
150       Вызывает DoReadInputInt(Action)
152     Иначе
152       Если (Type.Equals(TEXT("GetConfirmation"), ESearchCase::IgnoreCase ) )
154         Вызывает DoGetUserConfirmation(Action)
156       Иначе
158         Вызывает UE_LOGF(LogTurnkeyIO, Error, "Unknown action type %ls", *Type )
159         Завершает вызов без значения
163 Вызывает UE_LOGF( LogTurnkeyIO, Verbose, "Turnkey action in progress. Waiting for completion" )
164 Вызывает ActionCompleteEvent->Wait()
```

<a id="sym-990360"></a>

## FTurnkeyEditorIOServerRunnable::DoPauseForUser

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 168 · function

```
void FTurnkeyEditorIOServerRunnable::DoPauseForUser(TSharedPtr<FJsonObject> JsonObject)
```

AST · строки 168–184

```
170 Вызывает AsyncTask( ENamedThreads::GameThread, [this, JsonObject]() { // read parameters FString Message; JsonObject->TryGetStringField(TEXT("Message"), Message ); // display the message box FString Prompt = Message.IsEmpty() ? *LOCTEXT("ReadyToContinue", "Click OK To Continue").ToString() : Message; FMessageDialog::Open(EAppMsgType::Ok, FText::FromString(Prompt), LOCTEXT("Turnkey", "Turnkey") ); // send empty response TSharedPtr<FJsonObject> Result = MakeShared<FJsonObject>(); OnActionFinish( Result ); })
```

<a id="sym-990361"></a>

## FTurnkeyEditorIOServerRunnable::DoPauseForUser::__anon02f644d60102

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 171 · function

```
FTurnkeyEditorIOServerRunnable::DoPauseForUser::__anon02f644d60102()
```

Лямбда AST · строки 171–183

```
170 Захват лямбды — [this, JsonObject]
173 Объявляет — FString Message;
174 Вызывает JsonObject->TryGetStringField(TEXT("Message"), Message )
177 Объявляет — FString Prompt = Message.IsEmpty() ? *LOCTEXT("ReadyToContinue", "Click OK To Continue").ToString() : Message;
178 Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::FromString(Prompt), LOCTEXT("Turnkey", "Turnkey") )
181 Объявляет — TSharedPtr<FJsonObject> Result = MakeShared<FJsonObject>();
182 Вызывает OnActionFinish( Result )
```

<a id="sym-990362"></a>

## FTurnkeyEditorIOServerRunnable::DoReadInput

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 187 · function

```
void FTurnkeyEditorIOServerRunnable::DoReadInput(TSharedPtr<FJsonObject> JsonObject)
```

AST · строки 187–206

```
189 Вызывает AsyncTask( ENamedThreads::GameThread, [this, JsonObject]() { // read parameters FString Prompt; JsonObject->TryGetStringField(TEXT("Prompt"), Prompt); FString Default; JsonObject->TryGetStringField(TEXT("Default"), Default ); // show the dialog ShowModal( SNew(STurnkeyReadInputModal) .Prompt(Prompt) .Default(Default) .OnFinished( FOnTurnkeyActionComplete::CreateRaw( this, &FTurnkeyEditorIOServerRunnable::OnActionFinish) ) ); })
```

<a id="sym-990363"></a>

## FTurnkeyEditorIOServerRunnable::DoReadInput::__anon02f644d60202

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 190 · function

```
FTurnkeyEditorIOServerRunnable::DoReadInput::__anon02f644d60202()
```

Лямбда AST · строки 190–204

```
189 Захват лямбды — [this, JsonObject]
192 Объявляет — FString Prompt;
193 Вызывает JsonObject->TryGetStringField(TEXT("Prompt"), Prompt)
195 Объявляет — FString Default;
196 Вызывает JsonObject->TryGetStringField(TEXT("Default"), Default )
199 Вызывает ShowModal( SNew(STurnkeyReadInputModal) .Prompt(Prompt) .Default(Default) .OnFinished( FOnTurnkeyActionComplete::CreateRaw( this, &FTurnkeyEditorIOServerRunnable::OnActionFinish) ) )
```

<a id="sym-990364"></a>

## FTurnkeyEditorIOServerRunnable::DoReadInputInt

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 209 · function

```
void FTurnkeyEditorIOServerRunnable::DoReadInputInt(TSharedPtr<FJsonObject> JsonObject)
```

AST · строки 209–235

```
211 Вызывает AsyncTask( ENamedThreads::GameThread, [this, JsonObject]() { // read parameters FString Prompt; JsonObject->TryGetStringField(TEXT("Prompt"), Prompt); TArray<FString> Options; JsonObject->TryGetStringArrayField(TEXT("Options"), Options); bool bIsCancellable = true; JsonObject->TryGetBoolField(TEXT("IsCancellable"), bIsCancellable); int32 DefaultValue = 0; JsonObject->TryGetNumberField(TEXT("DefaultValue"), DefaultValue); // show the dialog ShowModal( SNew(STurnkeyReadInputIntModal) .Prompt(Prompt) .Options(Options) .IsCancellable(bIsCancellable) .DefaultValue(DefaultValue) .OnFinished( FOnTurnkeyActionComplete::CreateRaw( this, &FTurnkeyEditorIOServerRunnable::OnActionFinish) ) ); })
```

<a id="sym-990365"></a>

## FTurnkeyEditorIOServerRunnable::DoReadInputInt::__anon02f644d60302

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 212 · function

```
FTurnkeyEditorIOServerRunnable::DoReadInputInt::__anon02f644d60302()
```

Лямбда AST · строки 212–234

```
211 Захват лямбды — [this, JsonObject]
214 Объявляет — FString Prompt;
215 Вызывает JsonObject->TryGetStringField(TEXT("Prompt"), Prompt)
217 Объявляет — TArray<FString> Options;
218 Вызывает JsonObject->TryGetStringArrayField(TEXT("Options"), Options)
220 Объявляет — bool bIsCancellable = true;
221 Вызывает JsonObject->TryGetBoolField(TEXT("IsCancellable"), bIsCancellable)
223 Объявляет — int32 DefaultValue = 0;
224 Вызывает JsonObject->TryGetNumberField(TEXT("DefaultValue"), DefaultValue)
227 Вызывает ShowModal( SNew(STurnkeyReadInputIntModal) .Prompt(Prompt) .Options(Options) .IsCancellable(bIsCancellable) .DefaultValue(DefaultValue) .OnFinished( FOnTurnkeyActionComplete::CreateRaw( this, &FTurnkeyEditorIOServerRunnable::OnActionFinish) ) )
```

<a id="sym-990366"></a>

## FTurnkeyEditorIOServerRunnable::DoGetUserConfirmation

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 238 · function

```
void FTurnkeyEditorIOServerRunnable::DoGetUserConfirmation(TSharedPtr<FJsonObject> JsonObject)
```

AST · строки 238–258

```
240 Вызывает AsyncTask( ENamedThreads::GameThread, [this, JsonObject]() { // read parameters FString Message; JsonObject->TryGetStringField(TEXT("Message"), Message ); bool bDefaultValue = true; JsonObject->TryGetBoolField(TEXT("DefaultValue"), bDefaultValue ); // display the message box EAppReturnType::Type Result = (bDefaultValue ? EAppReturnType::Yes : EAppReturnType::No ); Result = FMessageDialog::Open(EAppMsgType::YesNo, Result, FText::FromString(Message), LOCTEXT("Turnkey", "Turnkey") ); // send empty response TSharedPtr<FJsonObject> JsonResult = MakeShared<FJsonObject>(); JsonResult->SetBoolField(TEXT("Result"), (Result == EAppReturnType::Yes) ); OnActionFinish( JsonResult ); })
```

<a id="sym-990367"></a>

## FTurnkeyEditorIOServerRunnable::DoGetUserConfirmation::__anon02f644d60402

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 241 · function

```
FTurnkeyEditorIOServerRunnable::DoGetUserConfirmation::__anon02f644d60402()
```

Лямбда AST · строки 241–257

```
240 Захват лямбды — [this, JsonObject]
243 Объявляет — FString Message;
244 Вызывает JsonObject->TryGetStringField(TEXT("Message"), Message )
246 Объявляет — bool bDefaultValue = true;
247 Вызывает JsonObject->TryGetBoolField(TEXT("DefaultValue"), bDefaultValue )
250 Объявляет — EAppReturnType::Type Result = (bDefaultValue ? EAppReturnType::Yes : EAppReturnType::No );
251 Записывает в Result значение FMessageDialog::Open(EAppMsgType::YesNo, Result, FText::FromString(Message), LOCTEXT("Turnkey", "Turnkey") )
254 Объявляет — TSharedPtr<FJsonObject> JsonResult = MakeShared<FJsonObject>();
255 Вызывает JsonResult->SetBoolField(TEXT("Result"), (Result == EAppReturnType::Yes) )
256 Вызывает OnActionFinish( JsonResult )
```

<a id="sym-990368"></a>

## FTurnkeyEditorIOServerRunnable::ShowModal

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 261 · function

```
void FTurnkeyEditorIOServerRunnable::ShowModal(TSharedRef<SWidget> Modal)
```

AST · строки 261–290

```
264 Записывает в Window значение SNew(SWindow) .Title( LOCTEXT("Turnkey","Turnkey") ) .SupportsMaximize(false) .SupportsMinimize(false) .HasCloseButton(false) .AutoCenter(EAutoCenter::PreferredWorkArea) .SizingRule(ESizingRule::Autosized) [ Modal ]
276 Вызывает Window->GetOnWindowClosedEvent().AddLambda( [this]( const TSharedRef<SWindow>& InWindow ) { if (Window.IsValid()) { Window.Reset(); TSharedPtr<FJsonObject> Result = MakeShared<FJsonObject>(); Result->SetStringField(TEXT("Error"), TEXT("Turnkey window was closed")); OnActionFinish(Result); } })
288 Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
289 Вызывает FSlateApplication::Get().AddModalWindow(Window.ToSharedRef(), RootWindow)
```

<a id="sym-990369"></a>

## FTurnkeyEditorIOServerRunnable::ShowModal::__anon02f644d60502

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 277 · function

```
FTurnkeyEditorIOServerRunnable::ShowModal::__anon02f644d60502( const TSharedRef<SWindow>& InWindow )
```

Лямбда AST · строки 277–286

```
276 Захват лямбды — [this]
278 Если (Window.IsValid())
280   Вызывает Window.Reset()
282   Объявляет — TSharedPtr<FJsonObject> Result = MakeShared<FJsonObject>();
283   Вызывает Result->SetStringField(TEXT("Error"), TEXT("Turnkey window was closed"))
284   Вызывает OnActionFinish(Result)
```

<a id="sym-990370"></a>

## FTurnkeyEditorIOServerRunnable::ReceiveMessage

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 293 · function

```
TSharedPtr<FJsonObject> FTurnkeyEditorIOServerRunnable::ReceiveMessage()
```

AST · строки 293–339

```
295 Вызывает UE_LOGF(LogTurnkeyIO, Verbose, "Waiting for message from Turnkey client" )
298 Объявляет — bool bFinished = false;
299 Объявляет — TArray<uint8> Msg;
300 Объявляет — int RecvFails = 0;
301 Тело цикла — do
303   Если (!IsClientConnected())
305     Возвращает nullptr
308   Если (ClientSocket->Wait(ESocketWaitConditions::WaitForRead, FTimespan::FromMilliseconds(100)))
310     Объявляет — int32 BytesRead = 0;
311     Если (ClientSocket->Recv(ReceiveBuffer.GetData(), ReceiveBuffer.Num()-1, BytesRead))
313       Вызывает Msg.Append( ReceiveBuffer.GetData(), BytesRead )
315     Иначе
317       Операция — RecvFails++
319       Объявляет — static const int MaxFails = 100;
320       Если (RecvFails > MaxFails)
322         Вызывает UE_LOGF(LogTurnkeyIO, Error, "Client not responding")
323         Возвращает TSharedPtr<FJsonObject>()
301 Условие продолжения — ( !Msg.Contains('\0') )
331 Объявляет — TSharedPtr<FJsonObject> JsonObject;
332 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(ANSI_TO_TCHAR((const ANSICHAR*)Msg.GetData()));
333 Если (!FJsonSerializer::Deserialize(Reader, JsonObject) || !JsonObject.IsValid())
335   Вызывает UE_LOGF(LogTurnkeyIO, Error, "Failed to parse message from Turnkey client %ls", *Reader->GetErrorMessage())
336   Возвращает TSharedPtr<FJsonObject>()
338 Возвращает JsonObject
```

<a id="sym-990371"></a>

## FTurnkeyEditorIOServerRunnable::SendMessage

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 342 · function

```
bool FTurnkeyEditorIOServerRunnable::SendMessage(TSharedPtr<FJsonObject> JsonObject)
```

AST · строки 342–384

```
344 Если (!IsClientConnected())
346   Возвращает false
350 Вызывает JsonObject->SetNumberField( TEXT("version"), static_cast<double>(Version) )
353 Объявляет — FString JsonString;
354 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&JsonString);
355 Если (!FJsonSerializer::Serialize( JsonObject.ToSharedRef(), Writer ))
357   Возвращает false
361 Объявляет — auto Msg = StringCast<ANSICHAR>(*JsonString);
362 Объявляет — int32 BytesToSend = Msg.Length()+1;
363 Объявляет — const ANSICHAR* Data = Msg.Get();
364 Цикл с условием — while (BytesToSend > 0)
366   Цикл с условием — while (!ClientSocket->Wait(ESocketWaitConditions::WaitForWrite, FTimespan::FromSeconds(1.0)))
368     Если (ClientSocket->GetConnectionState() == SCS_ConnectionError)
370       Возвращает false
374   Объявляет — int32 BytesSent;
375   Если (!ClientSocket->Send( (const uint8*)Data, BytesToSend, BytesSent ))
377     Возвращает false
380   Обновляет BytesToSend операцией -= с BytesSent
381   Обновляет Data операцией += с BytesSent
383 Возвращает true
```

<a id="sym-990372"></a>

## FTurnkeyEditorIOServerRunnable::IsClientConnected

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 387 · function

```
bool FTurnkeyEditorIOServerRunnable::IsClientConnected() const
```

AST · строки 387–390

```
389 Возвращает ClientSocket.IsValid() && ClientSocket->GetConnectionState() == SCS_Connected
```

<a id="sym-990373"></a>

## FTurnkeyEditorIOServer::FTurnkeyEditorIOServer

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 408 · function

```
FTurnkeyEditorIOServer::FTurnkeyEditorIOServer()
```

AST · строки 408–414

```
409 Инициализирует — : Port(0) , Runnable(nullptr) , Thread(nullptr)
413 Вызывает Start()
```

<a id="sym-990374"></a>

## FTurnkeyEditorIOServer::~FTurnkeyEditorIOServer

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 417 · function

```
FTurnkeyEditorIOServer::~FTurnkeyEditorIOServer()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает Stop()
```

<a id="sym-990375"></a>

## FTurnkeyEditorIOServer::GetUATParams

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 423 · function

```
FString FTurnkeyEditorIOServer::GetUATParams() const
```

AST · строки 423–432

```
425 Объявляет — FString Result;
426 Если (Thread != nullptr)
428   Обновляет Result операцией += с FString::Printf(TEXT("-EditorIOPort=%d "), Port)
431 Возвращает Result
```

<a id="sym-990376"></a>

## FTurnkeyEditorIOServer::Start

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 435 · function

```
bool FTurnkeyEditorIOServer::Start()
```

AST · строки 435–469

```
437 Если (Thread == nullptr)
439   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
440   Если (SocketSubsystem)
443     Объявляет — FName ProtocolType = FNetworkProtocolTypes::IPv4;
444     Объявляет — TSharedPtr<FSocket> NewSocket( SocketSubsystem->CreateSocket(NAME_Stream, TEXT("TurnkeyIOServer"), ProtocolType ) );
445     Если (NewSocket.IsValid())
447       Объявляет — TSharedRef<FInternetAddr> LocalHostAddr = SocketSubsystem->CreateInternetAddr(ProtocolType);
448       Вызывает LocalHostAddr->SetLoopbackAddress()
449       Вызывает LocalHostAddr->SetPort(0)
450       Если (NewSocket->Bind( *LocalHostAddr ))
452         Если (NewSocket->Listen(1))
454           Записывает в Port значение NewSocket->GetPortNo()
455           Записывает в Socket значение NewSocket
457           Записывает в Runnable значение new FTurnkeyEditorIOServerRunnable(Socket)
458           Записывает в Thread значение FRunnableThread::Create( Runnable, TEXT("TurnkeyEditorIOServer"), 0, EThreadPriority::TPri_BelowNormal )
459           Вызывает check( Thread )
461           Вызывает UE_LOGF(LogTurnkeyIO, Verbose, "using port %d", Port )
468 Возвращает (Thread != nullptr)
```

<a id="sym-990377"></a>

## FTurnkeyEditorIOServer::Stop

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.cpp, строка 472 · function

```
void FTurnkeyEditorIOServer::Stop()
```

AST · строки 472–489

```
474 Если (Socket.IsValid())
476   Вызывает Socket->Close()
477   Вызывает Socket.Reset()
480 Если (Thread)
482   Вызывает Thread->Kill()
483   Операция — delete Thread
484   Операция — delete Runnable
486   Записывает в Thread значение nullptr
487   Записывает в Runnable значение nullptr
```

<a id="sym-990378"></a>

## FTurnkeyEditorIOServer::FTurnkeyEditorIOServer

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.h, строка 18 · prototype

```
FTurnkeyEditorIOServer::FTurnkeyEditorIOServer()
```

[Разбор связанной реализации](symbols-0991.md#sym-990373)

<a id="sym-990379"></a>

## FTurnkeyEditorIOServer::~FTurnkeyEditorIOServer

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.h, строка 19 · prototype

```
FTurnkeyEditorIOServer::~FTurnkeyEditorIOServer()
```

[Разбор связанной реализации](symbols-0991.md#sym-990374)

<a id="sym-990380"></a>

## FTurnkeyEditorIOServer::GetUATParams

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.h, строка 21 · prototype

```
FString FTurnkeyEditorIOServer::GetUATParams() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990375)

<a id="sym-990381"></a>

## FTurnkeyEditorIOServer::Start

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.h, строка 24 · prototype

```
bool FTurnkeyEditorIOServer::Start()
```

[Разбор связанной реализации](symbols-0991.md#sym-990376)

<a id="sym-990382"></a>

## FTurnkeyEditorIOServer::Stop

Source/Developer/TurnkeyIO/Private/TurnkeyEditorIOServer.h, строка 25 · prototype

```
void FTurnkeyEditorIOServer::Stop()
```

[Разбор связанной реализации](symbols-0991.md#sym-990377)

<a id="sym-990383"></a>

## FTurnkeyIOModule::StartupModule

Source/Developer/TurnkeyIO/Private/TurnkeyIOModule.cpp, строка 9 · function

```
void FTurnkeyIOModule::StartupModule()
```

AST · строки 9–14

```
11 Ветка препроцессора — #if WITH_TURNKEY_EDITOR_IO_SERVER
12   Записывает в TurnkeyEditorIOServer значение MakeShared<FTurnkeyEditorIOServer>()
```

<a id="sym-990384"></a>

## FTurnkeyIOModule::ShutdownModule

Source/Developer/TurnkeyIO/Private/TurnkeyIOModule.cpp, строка 16 · function

```
void FTurnkeyIOModule::ShutdownModule()
```

AST · строки 16–21

```
18 Ветка препроцессора — #if WITH_TURNKEY_EDITOR_IO_SERVER
19   Вызывает TurnkeyEditorIOServer.Reset()
```

<a id="sym-990385"></a>

## FTurnkeyIOModule::GetUATParams

Source/Developer/TurnkeyIO/Private/TurnkeyIOModule.cpp, строка 24 · function

```
FString FTurnkeyIOModule::GetUATParams() const
```

AST · строки 24–36

```
26 Объявляет — FString Result = TEXT("-EditorIO ");
28 Ветка препроцессора — #if WITH_TURNKEY_EDITOR_IO_SERVER
29   Если (TurnkeyEditorIOServer.IsValid())
31     Обновляет Result операцией += с TurnkeyEditorIOServer->GetUATParams()
35 Возвращает Result
```

<a id="sym-990386"></a>

## IMPLEMENT_MODULE

Source/Developer/TurnkeyIO/Private/TurnkeyIOModule.cpp, строка 47 · prototype

```
IMPLEMENT_MODULE(FTurnkeyIOModule,TurnkeyIO)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-990387"></a>

## ITurnkeyIOModule::GetUATParams

Source/Developer/TurnkeyIO/Public/ITurnkeyIOModule.h, строка 17 · prototype

```
FString ITurnkeyIOModule::GetUATParams() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-990388"></a>

## ITurnkeyIOModule::Get

Source/Developer/TurnkeyIO/Public/ITurnkeyIOModule.h, строка 22 · function

```
ITurnkeyIOModule & ITurnkeyIOModule::Get()
```

Границы Ctags · строки 22–26

```
24 Объявляет — static const FName TurnkeyIOModuleName = "TurnkeyIO";
25 Возвращает FModuleManager::LoadModuleChecked<ITurnkeyIOModule>(TurnkeyIOModuleName)
```

<a id="sym-990389"></a>

## CoordinatorHorde::CoordinatorHorde

Source/Developer/UbaCoordinatorHorde/Private/UbaCoordinatorHorde.cpp, строка 32 · function

```
CoordinatorHorde::CoordinatorHorde(const FString & workDir,const FString & binariesDir)
```

AST · строки 32–34

```
32 Инициализирует — : m_manager(workDir, binariesDir)
33 Пустое тело функции.
```

<a id="sym-990390"></a>

## CoordinatorHorde::~CoordinatorHorde

Source/Developer/UbaCoordinatorHorde/Private/UbaCoordinatorHorde.cpp, строка 36 · function

```
CoordinatorHorde::~CoordinatorHorde()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-990391"></a>

## CoordinatorHorde::SetAddClientCallback

Source/Developer/UbaCoordinatorHorde/Private/UbaCoordinatorHorde.cpp, строка 40 · function

```
void CoordinatorHorde::SetAddClientCallback(AddClientCallback callback,void * userData)
```

Передаёт управление m_manager.SetAddClientCallback с аргументами callback, userData. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает m_manager.SetAddClientCallback(callback, userData)
```

<a id="sym-990392"></a>

## CoordinatorHorde::SetTargetCoreCount

Source/Developer/UbaCoordinatorHorde/Private/UbaCoordinatorHorde.cpp, строка 45 · function

```
void CoordinatorHorde::SetTargetCoreCount(uba::u32 count)
```

Передаёт управление m_manager.SetTargetCoreCount с аргументами count. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает m_manager.SetTargetCoreCount(count)
```

<a id="sym-990393"></a>

## CoordinatorHorde::StatusCallback

Source/Developer/UbaCoordinatorHorde/Private/UbaCoordinatorHorde.cpp, строка 51 · function

```
void CoordinatorHorde::StatusCallback(void * UserData,const TCHAR * Status)
```

AST · строки 51–56

```
53 Объявляет — CoordinatorHorde* CH = (CoordinatorHorde*)UserData;
54 Объявляет — FTCHARToUTF8 Converter(Status);
55 Вызывает CH->StatusCallbackFunc(CH->StatusUserData, Converter.Get())
```

<a id="sym-990394"></a>

## CoordinatorHorde::SetUpdateStatusCallback

Source/Developer/UbaCoordinatorHorde/Private/UbaCoordinatorHorde.cpp, строка 59 · function

```
void CoordinatorHorde::SetUpdateStatusCallback(UpdateStatusCallback * callback,void * userData)
```

AST · строки 59–68

```
61 Ветка препроцессора — #if PLATFORM_WINDOWS
62   Вызывает m_manager.SetUpdateStatusCallback(callback, userData)
63   Ветка препроцессора — #else
64     Вызывает m_manager.SetUpdateStatusCallback(StatusCallback, this)
65     Записывает в StatusUserData значение userData
66     Записывает в StatusCallbackFunc значение callback
```

<a id="sym-990395"></a>

## CoordinatorHorde::RequestCacheServer

Source/Developer/UbaCoordinatorHorde/Private/UbaCoordinatorHorde.cpp, строка 70 · function

```
bool CoordinatorHorde::RequestCacheServer(uba::tchar * outEndpoint,uba::u32 outEndpointCapacity,uba::Guid & outSessionKey,bool & outWriteAccess)
```

AST · строки 70–91

```
72 Объявляет — FString Endpoint;
73 Объявляет — FString SessionKey;
74 Объявляет — bool bWriteAccess;
75 Если (!m_manager.RequestCacheServer(Endpoint, SessionKey, bWriteAccess))
76   Возвращает false
77 Вызывает FString::ToHexBlob(SessionKey, (uint8*)&outSessionKey, sizeof(uba::Guid))
78 Записывает в outWriteAccess значение bWriteAccess
79 Ветка препроцессора — #if PLATFORM_WINDOWS
80   Объявляет — const uba::tchar* Mem = *Endpoint;
81   Объявляет — uint64 ToCopy = Endpoint.Len() + 1;
82   Ветка препроцессора — #else
83     Объявляет — FTCHARToUTF8 Converter(Endpoint);
84     Объявляет — const uba::tchar* Mem = Converter.Get();
85     Объявляет — uint64 ToCopy = Converter.Length() + 1;
87 Если (ToCopy > outEndpointCapacity)
88   Возвращает false
89 Вызывает memcpy(outEndpoint, Mem, ToCopy * sizeof(uba::tchar))
90 Возвращает true
```

<a id="sym-990396"></a>

## UbaCreateCoordinator

Source/Developer/UbaCoordinatorHorde/Private/UbaCoordinatorHorde.cpp, строка 104 · function

```
UBA_EXPORT uba::Coordinator * UbaCreateCoordinator(const uba::CoordinatorCreateInfo & info)
```

Границы Ctags · строки 104–130

```
106 Вызывает FCommandLine::Set(TEXT(""))
107 Записывает в GWarn значение FPlatformApplicationMisc::GetFeedbackContext()
109 Вызывает FConfigCacheIni::InitializeConfigSystem()
111 Если (info.logging)
113   Объявляет — static auto c = TUniquePtr<FOutputDeviceConsole>(FPlatformApplicationMisc::CreateConsoleOutputDevice());
114   Записывает в GLogConsole значение c.Get()
115   Вызывает GLogConsole->Show(true)
116   Вызывает GLog->SetCurrentThreadAsPrimaryThread()
117   Вызывает GLog->TryStartDedicatedPrimaryThread()
118   Вызывает GLog->AddOutputDevice(GLogConsole)
121 Записывает в GGameThreadId значение FPlatformTLS::GetCurrentThreadId()
122 Записывает в GIsGameThreadIdInitialized значение true
125 Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)
126 Вызывает FHttpModule::Get()
127 Вызывает FDesktopPlatformModule::TryGet()
129 Возвращает new CoordinatorHorde(info.workDir, info.binariesDir)
```

<a id="sym-990397"></a>

## UbaDestroyCoordinator

Source/Developer/UbaCoordinatorHorde/Private/UbaCoordinatorHorde.cpp, строка 132 · function

```
UBA_EXPORT void UbaDestroyCoordinator(uba::Coordinator * coordinator)
```

AST · строки 132–139

```
134 Операция — delete (CoordinatorHorde*)coordinator
135 Если (GLog)
136   Вызывает GLog->SetCurrentThreadAsPrimaryThread()
137 Вызывает FTextKey::TearDown()
138 Вызывает FHttpModule::Get().GetHttpManager().Shutdown()
```

<a id="sym-990398"></a>

## FUbaCoordinatorHordeModule::Get

Source/Developer/UbaCoordinatorHorde/Private/UbaCoordinatorHorde.cpp, строка 146 · function

```
FUbaCoordinatorHordeModule & FUbaCoordinatorHordeModule::Get()
```

Границы Ctags · строки 146–149

```
148 Возвращает FModuleManager::LoadModuleChecked<FUbaCoordinatorHordeModule>(TEXT("UbaCoordinatorHorde"))
```

<a id="sym-990399"></a>

## IMPLEMENT_MODULE

Source/Developer/UbaCoordinatorHorde/Private/UbaCoordinatorHorde.cpp, строка 152 · prototype

```
IMPLEMENT_MODULE(FUbaCoordinatorHordeModule,UbaCoordinatorHorde)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-990400"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogUbaHordeAgent)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-990401"></a>

## FUbaHordeAgent::FUbaHordeAgent

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.cpp, строка 16 · function

```
FUbaHordeAgent::FUbaHordeAgent(const FHordeRemoteMachineInfo & InMachineInfo)
```

AST · строки 16–59

```
17 Инициализирует — : bIsValid(false) , bHasErrors(false) , MachineInfo(InMachineInfo)
22 Объявляет — TUniquePtr<FComputeTransport> ComputeTransport = MakeUnique<FUbaHordeComputeTransport>(MachineInfo, bHasErrors);
23 Если (!ComputeTransport->IsValid())
25   Завершает вызов без значения
29 Вызывает ComputeTransport->Send(MachineInfo.Nonce, sizeof(MachineInfo.Nonce))
32 Если (InMachineInfo.Encryption == EUbaHordeEncryption::AES)
34   Записывает в ComputeTransport значение MakeUnique<FUbaHordeComputeTransportAES>(MachineInfo, MoveTemp(ComputeTransport))
35   Если (!ComputeTransport->IsValid())
37     Завершает вызов без значения
44 Объявляет — bool Anonymous = true;
45 Записывает в HordeComputeSocket значение CreateComputeSocket(MoveTemp(ComputeTransport), EComputeSocketEndpoint::Remote)
46 Объявляет — TSharedPtr<FComputeChannel> ComputeChannel = HordeComputeSocket->CreateChannel(0, Anonymous);
47 Объявляет — TSharedPtr<FComputeChannel> SecondComputeChannel = HordeComputeSocket->CreateChannel(100, Anonymous);
49 Если (!ComputeChannel.IsValid() || !SecondComputeChannel.IsValid())
51   Завершает вызов без значения
55 Записывает в AgentChannel значение MakeUnique<FAgentMessageChannel>(MoveTemp(ComputeChannel))
56 Записывает в ChildChannel значение MakeUnique<FAgentMessageChannel>(MoveTemp(SecondComputeChannel))
58 Записывает в bIsValid значение true
```

<a id="sym-990402"></a>

## FUbaHordeAgent::~FUbaHordeAgent

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.cpp, строка 61 · function

```
FUbaHordeAgent::~FUbaHordeAgent()
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-990403"></a>

## FUbaHordeAgent::BeginCommunication

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.cpp, строка 65 · function

```
bool FUbaHordeAgent::BeginCommunication()
```

AST · строки 65–102

```
67 Вызывает ensure(bIsValid)
70 Вызывает HordeComputeSocket->StartCommunication()
73 Объявляет — EAgentMessageType Type = AgentChannel->ReadResponse(5000);
74 Вызывает UE_LOGF(LogUbaHordeAgent, Verbose, "Got a response from the server: Type=0x%08X", (int)Type)
76 Если (Type == EAgentMessageType::None)
78   Возвращает false
81 Если (!ensure(Type == EAgentMessageType::Attach))
83   Возвращает false
87 Вызывает AgentChannel->Fork(100, 4*1024*1024)
89 Записывает в Type значение ChildChannel->ReadResponse(5000)
91 Если (Type == EAgentMessageType::None)
93   Возвращает false
96 Если (!ensure(Type == EAgentMessageType::Attach))
98   Возвращает false
101 Возвращает true
```

<a id="sym-990404"></a>

## FUbaHordeAgent::UploadBinaries

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.cpp, строка 104 · function

```
bool FUbaHordeAgent::UploadBinaries(const FString & BundleDirectory,const char * BundleLocator,FEvent * CancelEvent)
```

AST · строки 104–202

```
110 Вызывает ChildChannel->UploadFiles("", BundleLocator)
112 Объявляет — TMap<FString, FArchive*> BlobFiles;
114 Объявляет — auto FindOrAddBlobFile = [&BlobFiles, &BundleDirectory](const AgentMessage::FBlobRequest& BlobRequest) -> FArchive* { const FString Locator = FString::ConstructFromPtrSize(BlobRequest.Locator.GetData(), BlobRequest.Locator.Len()); if (Locator.IsEmpty()) { UE_LOGF(LogUbaHordeAgent, Error, "Cannot upload binaries to Horde agent with empty locator"); return nullptr; } if (FArchive** ArchiveElem = BlobFiles.Find(Locator)) { return *ArchiveElem; } else { FString Path = FPaths::Combine(BundleDirectory, Locator); Path.Append(TEXT(".blob")); if (FArchive* Archive = IFileManager::Get().CreateFileReader(*Path)) { BlobFiles.Add({ Locator, Archive }); return Archive; } else { UE_LOGF(LogUbaHordeAgent, Error, "Cannot read blob file for Horde agent upload: %ls", *Path); return nullptr; } } };
146 Объявляет — EAgentMessageType Type = EAgentMessageType::None;
148 Объявляет — constexpr int kReadResponseTimeoutMS = 1000;
150 Цикл — for (;;)
153   Объявляет — bool bTimedOut = false;
154   Записывает в Type значение ChildChannel->ReadResponse(kReadResponseTimeoutMS, &bTimedOut)
155   Если (Type != EAgentMessageType::ReadBlob)
157     Если (bTimedOut)
160       Если (CancelEvent != nullptr && CancelEvent->Wait(0))
162         Вызывает UE_LOGF(LogUbaHordeAgent, Log, "Uploading UBA agent binaries has been canceled")
163         Возвращает false
165       Переходит к следующей итерации — continue;
167     Иначе
170       Выходит из ближайшего цикла или switch — break;
174   Объявляет — AgentMessage::FBlobRequest BlobRequest;
175   Вызывает ChildChannel->ReadBlobRequest(BlobRequest)
177   Объявляет — TArray<UTF8CHAR> LocatorData(BlobRequest.Locator.GetData(), BlobRequest.Locator.Len());
178   Вызывает LocatorData.Add(UTF8CHAR('\0'))
179   Вызывает UE_LOGF(LogUbaHordeAgent, Verbose, "Response [ReadBlob]: Locator=%ls, Offset=%d, Length=%d", UTF8_TO_TCHAR(LocatorData.GetData()), BlobRequest.Offset, BlobRequest.Length)
181   Объявляет — FArchive* Archive = FindOrAddBlobFile(BlobRequest);
182   Если (Archive == nullptr)
184     Возвращает false
187   Вызывает Archive->Seek(BlobRequest.Offset)
189   Объявляет — TArray<uint8> SerializedBytes;
190   Вызывает SerializedBytes.SetNum(int(Archive->TotalSize() - BlobRequest.Offset))
191   Вызывает Archive->Serialize(SerializedBytes.GetData(), SerializedBytes.Num())
194   Вызывает ChildChannel->Blob((unsigned char*)SerializedBytes.GetData(), SerializedBytes.Num())
199 Объявляет — const bool bSuccess = (Type == EAgentMessageType::WriteFilesResponse);
201 Возвращает bSuccess
```

<a id="sym-990405"></a>

## FUbaHordeAgent::UploadBinaries::__anon6e80cd6b0102

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.cpp, строка 115 · function

```
FArchive * FUbaHordeAgent::UploadBinaries::__anon6e80cd6b0102(const AgentMessage::FBlobRequest& BlobRequest)
```

Лямбда AST · строки 115–144

```
114 Захват лямбды — [&BlobFiles, &BundleDirectory]
116 Объявляет — const FString Locator = FString::ConstructFromPtrSize(BlobRequest.Locator.GetData(), BlobRequest.Locator.Len());
118 Если (Locator.IsEmpty())
120   Вызывает UE_LOGF(LogUbaHordeAgent, Error, "Cannot upload binaries to Horde agent with empty locator")
121   Возвращает nullptr
124 Если (FArchive** ArchiveElem = BlobFiles.Find(Locator))
126   Возвращает *ArchiveElem
128 Иначе
130   Объявляет — FString Path = FPaths::Combine(BundleDirectory, Locator);
131   Вызывает Path.Append(TEXT(".blob"))
133   Если (FArchive* Archive = IFileManager::Get().CreateFileReader(*Path))
135     Вызывает BlobFiles.Add({ Locator, Archive })
136     Возвращает Archive
138   Иначе
140     Вызывает UE_LOGF(LogUbaHordeAgent, Error, "Cannot read blob file for Horde agent upload: %ls", *Path)
141     Возвращает nullptr
```

<a id="sym-990406"></a>

## FUbaHordeAgent::Execute

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.cpp, строка 204 · function

```
void FUbaHordeAgent::Execute(const char * Exe,const char * const * Args,size_t NumArgs,const char * WorkingDir,const char * const * EnvVars,size_t NumEnvVars,bool bUseWine)
```

Передаёт управление ChildChannel->Execute с аргументами Exe, Args, NumArgs, WorkingDir, EnvVars, NumEnvVars, bUseWine ? EExecuteProcessFlags::UseWine : EExecuteProcessFlags::None. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает ChildChannel->Execute(Exe, Args, NumArgs, WorkingDir, EnvVars, NumEnvVars, bUseWine ? EExecuteProcessFlags::UseWine : EExecuteProcessFlags::None)
```

<a id="sym-990407"></a>

## FUbaHordeAgent::CloseConnection

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.cpp, строка 209 · function

```
void FUbaHordeAgent::CloseConnection()
```

AST · строки 209–220

```
212 Если (ChildChannel)
214   Вызывает ChildChannel->Close()
216 Если (AgentChannel)
218   Вызывает AgentChannel->Close()
```

<a id="sym-990408"></a>

## FUbaHordeAgent::IsValid

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.cpp, строка 222 · function

```
bool FUbaHordeAgent::IsValid()
```

AST · строки 222–225

```
224 Возвращает bIsValid && !bHasErrors
```

<a id="sym-990409"></a>

## FUbaHordeAgent::Poll

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.cpp, строка 227 · function

```
void FUbaHordeAgent::Poll(bool LogReports,FString * OutResponseText)
```

AST · строки 227–297

```
229 Объявляет — EAgentMessageType Type = EAgentMessageType::None;
230 Объявляет — constexpr int32 ReadresponseTimeoutMS = 100;
231 Цикл с условием — while ((Type = ChildChannel->ReadResponse(ReadresponseTimeoutMS)) != EAgentMessageType::None)
233   Выбор ветви — switch (Type)
235     Ветка EAgentMessageType::ExecuteOutput
237       Если (LogReports && ChildChannel->GetResponseSize() > 0)
240         Объявляет — const ANSICHAR* ResponseDataRaw = reinterpret_cast<const ANSICHAR*>(ChildChannel->GetResponseData());
241         Объявляет — TArray<ANSICHAR> ResponseData(ResponseDataRaw, ChildChannel->GetResponseSize());
244         Цикл с условием — while (ResponseData.Num() > 0 && (ResponseData.Last() == '\n' || ResponseData.Last() == '\r'))
246           Вызывает ResponseData.Pop(EAllowShrinking::No)
248         Вызывает ResponseData.Add('\0')
251         Объявляет — auto ResponseString = StringCast<TCHAR>(ResponseData.GetData());
252         Если (ResponseString.Length() > 0)
254           Вызывает UE_LOGF(LogUbaHordeAgent, Log, "Response [ExecuteOutput]: %ls", ResponseString.Get())
257         Если (OutResponseText)
259           Записывает в *OutResponseText значение MoveTemp(ResponseString)
260           Завершает вызов без значения
264       Выходит из ближайшего цикла или switch — break;
266     Ветка EAgentMessageType::ExecuteResult
268       Если (ChildChannel->GetResponseSize() == sizeof(int32))
270         Если (LogReports)
272           Объявляет — const int32* ResponseData = reinterpret_cast<const int32*>(ChildChannel->GetResponseData());
273           Объявляет — const int32 ExecuteExitCode = ResponseData[0];
274           Вызывает UE_LOGF(LogUbaHorde, Log, "Response [ExecuteResult]: ExitCode=%d", ExecuteExitCode)
276         Записывает в bIsValid значение false
279       Выходит из ближайшего цикла или switch — break;
281     Ветка EAgentMessageType::Exception
283       Объявляет — AgentMessage::FException Ex;
284       Вызывает ChildChannel->ReadException(Ex)
285       Вызывает UE_LOGF(LogUbaHorde, Log, "EXCEPTION Message: %ls", *FString(Ex.Message))
286       Вызывает UE_LOGF(LogUbaHorde, Log, "EXCEPTION Description: %ls", *FString(Ex.Description))
288       Выходит из ближайшего цикла или switch — break;
290     Ветка default
294       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-990410"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUbaHordeAgent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-990411"></a>

## FUbaHordeAgent::FUbaHordeAgent

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.h, строка 16 · prototype

```
FUbaHordeAgent::FUbaHordeAgent(const FHordeRemoteMachineInfo & MachineInfo)
```

[Разбор связанной реализации](symbols-0991.md#sym-990401)

<a id="sym-990412"></a>

## FUbaHordeAgent::~FUbaHordeAgent

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.h, строка 18 · prototype

```
FUbaHordeAgent::~FUbaHordeAgent()
```

[Разбор связанной реализации](symbols-0991.md#sym-990402)

<a id="sym-990413"></a>

## FUbaHordeAgent::BeginCommunication

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.h, строка 21 · prototype

```
bool FUbaHordeAgent::BeginCommunication()
```

[Разбор связанной реализации](symbols-0991.md#sym-990403)

Комментарий исходника

```
Start spinning the ping thread, and receive/send threads.
```

<a id="sym-990414"></a>

## FUbaHordeAgent::UploadBinaries

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.h, строка 25 · prototype

```
bool FUbaHordeAgent::UploadBinaries(const FString & BundleDirectory,const char * BundleLocator,FEvent * CancelEvent=nullptr)
```

[Разбор связанной реализации](symbols-0991.md#sym-990404)

Комментарий исходника

```
Upload the proper executables/binaries. The Locator is just the contents of the bundle ref file.
e.g. Locator = abcdef1234567890abcdef1234567890abcdef12@34567890abcdef1234567890#123
```

<a id="sym-990415"></a>

## FUbaHordeAgent::Execute

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.h, строка 27 · prototype

```
void FUbaHordeAgent::Execute(const char * Exe,const char * const * Args,size_t NumArgs,const char * WorkingDir,const char * const * EnvVars,size_t NumEnvVars,bool bUseWine=false)
```

[Разбор связанной реализации](symbols-0991.md#sym-990406)

<a id="sym-990416"></a>

## FUbaHordeAgent::CloseConnection

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.h, строка 29 · prototype

```
void FUbaHordeAgent::CloseConnection()
```

[Разбор связанной реализации](symbols-0991.md#sym-990407)

<a id="sym-990417"></a>

## FUbaHordeAgent::IsValid

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.h, строка 31 · prototype

```
bool FUbaHordeAgent::IsValid()
```

[Разбор связанной реализации](symbols-0991.md#sym-990408)

<a id="sym-990418"></a>

## FUbaHordeAgent::Poll

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.h, строка 34 · prototype

```
void FUbaHordeAgent::Poll(bool LogReports,FString * OutResponseText=nullptr)
```

[Разбор связанной реализации](symbols-0991.md#sym-990409)

Комментарий исходника

```
Reads output from the child channel and reports them to the log of the calling process.
```

<a id="sym-990419"></a>

## FUbaHordeAgent::GetMachineInfo

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgent.h, строка 36 · function

```
const FHordeRemoteMachineInfo & FUbaHordeAgent::GetMachineInfo() const
```

Границы Ctags · строки 36–39

```
38 Возвращает MachineInfo
```

<a id="sym-990420"></a>

## FUbaHordeAgentManager::FUbaHordeAgentManager

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 39 · function

```
FUbaHordeAgentManager::FUbaHordeAgentManager(const FString & InWorkingDir,const FString & InBinariesPath)
```

AST · строки 39–51

```
40 Инициализирует — : WorkingDir(InWorkingDir) , BinariesPath(InBinariesPath) , LastRequestFailTime(0) , TargetCoreCount(0) , EstimatedCoreCount(0) , ActiveCoreCount(0) , AgentsActive(0) , AgentsRequesting(0) , AgentsInProgress(0) , bAskForAgents(true)
50 Пустое тело функции.
```

<a id="sym-990421"></a>

## FUbaHordeAgentManager::~FUbaHordeAgentManager

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 53 · function

```
FUbaHordeAgentManager::~FUbaHordeAgentManager()
```

AST · строки 53–66

```
55 Объявляет — FScopeLock AgentsScopeLock(&AgentsLock);
56 Перебор — for (TUniquePtr<FHordeAgentWrapper>& Agent : Agents)
58   Вызывает Agent->ShouldExit->Trigger()
61 Перебор — for (TUniquePtr<FHordeAgentWrapper>& Agent : Agents)
63   Вызывает Agent->Thread.Join()
64   Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(Agent->ShouldExit)
```

<a id="sym-990422"></a>

## FUbaHordeAgentManager::SetTargetCoreCount

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 68 · function

```
void FUbaHordeAgentManager::SetTargetCoreCount(uint32 Count)
```

AST · строки 68–94

```
70 Записывает в TargetCoreCount значение FMath::Min((uint32)FUbaHordeConfig::Get().HordeMaxCores, Count)
72 Цикл с условием — while (EstimatedCoreCount < TargetCoreCount)
74   Если (!bAskForAgents)
76     Завершает вызов без значения
80   Вызывает RequestAgent()
83 Объявляет — FScopeLock AgentsScopeLock(&AgentsLock);
84 Цикл — for (auto Iterator = Agents.CreateIterator(); Iterator; ++Iterator)
86   Объявляет — TUniquePtr<FHordeAgentWrapper>& Agent = *Iterator;
87   Если (Agent->ShouldExit->Wait(0))
89     Вызывает Agent->Thread.Join()
90     Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(Agent->ShouldExit)
91     Вызывает Iterator.RemoveCurrentSwap()
```

<a id="sym-990423"></a>

## FUbaHordeAgentManager::SetAddClientCallback

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 96 · function

```
void FUbaHordeAgentManager::SetAddClientCallback(FAddClientCallback * Callback,void * UserData)
```

AST · строки 96–100

```
98 Записывает в AddClientCallback значение Callback
99 Записывает в AddClientUserData значение UserData
```

<a id="sym-990424"></a>

## FUbaHordeAgentManager::SetUpdateStatusCallback

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 102 · function

```
void FUbaHordeAgentManager::SetUpdateStatusCallback(FUpdateStatusCallback * Callback,void * UserData)
```

AST · строки 102–106

```
104 Записывает в UpdateStatusCallback значение Callback
105 Записывает в UpdateStatusUserData значение UserData
```

<a id="sym-990425"></a>

## FUbaHordeAgentManager::GetAgentCount

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 108 · function

```
int32 FUbaHordeAgentManager::GetAgentCount() const
```

AST · строки 108–112

```
110 Объявляет — FScopeLock AgentsScopeLock(&AgentsLock);
111 Возвращает Agents.Num()
```

<a id="sym-990426"></a>

## FUbaHordeAgentManager::GetActiveCoreCount

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 114 · function

```
uint32 FUbaHordeAgentManager::GetActiveCoreCount() const
```

AST · строки 114–117

```
116 Возвращает ActiveCoreCount
```

<a id="sym-990427"></a>

## FUbaHordeAgentManager::RequestCacheServer

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 119 · function

```
bool FUbaHordeAgentManager::RequestCacheServer(FString & OutCacheEndpoint,FString & OutCacheSessionKey,bool & bOutWriteAccess)
```

AST · строки 119–184

```
121 Объявляет — FScopeLock ScopeLock(&BundleRefPathsLock);
122 Если (!HordeMetaClient)
124   Записывает в HordeMetaClient значение MakeUnique<FUbaHordeMetaClient>()
125   Если (!HordeMetaClient->RefreshHttpClient())
127     Вызывает UE_LOGF(LogUbaHorde, Warning, "Failed to create HttpClient for cache server request")
128     Вызывает HordeMetaClient.Reset()
129     Возвращает false
132 Вызывает ScopeLock.Unlock()
134 Объявляет — const FUbaHordeConfig& Config = FUbaHordeConfig::Get();
137 Объявляет — FHordeClusterInfo ClusterInfo;
138 Если (Config.HordeCluster == FUbaHordeConfig::ClusterAuto)
140   Объявляет — const FString HordeRequestJsonBody = FUbaHordeMetaClient::BuildHordeRequestJsonBody( Config.HordeConnectionMode == EUbaHordeConnectionMode::Direct ? Config.GetHordePool() : TEXT(""), Config.HordeConnectionMode, Config.HordeEncryption, *Config.HordeCondition, false, // not exclusive for cache lookup Config.bHordeAllowWine );
148   Объявляет — TSharedPtr<FUbaHordeMetaClient::HordeClusterPromise, ESPMode::ThreadSafe> ClusterPromise = HordeMetaClient->RequestClusterId(HordeRequestJsonBody);
149   Если (!ClusterPromise)
151     Вызывает UE_LOGF(LogUbaHorde, Warning, "Failed to resolve Horde cluster ID for cache server request")
152     Возвращает false
154   Объявляет — TFuture<TTuple<FHttpResponsePtr, FHordeClusterInfo>> ClusterFuture = ClusterPromise->GetFuture();
155   Вызывает ClusterFuture.Wait()
156   Записывает в ClusterInfo значение ClusterFuture.Get().Value
158 Иначе
160   Записывает в ClusterInfo.ClusterId значение Config.HordeCluster
163 Объявляет — TSharedPtr<FUbaHordeMetaClient::HordeCacheServerPromise, ESPMode::ThreadSafe> Promise = HordeMetaClient->RequestCacheServer(*ClusterInfo.ClusterId);
164 Если (!Promise)
166   Вызывает UE_LOGF(LogUbaHorde, Warning, "Failed to request Horde cache server from cluster: %ls", *ClusterInfo.ClusterId)
167   Возвращает false
170 Объявляет — TFuture<TTuple<FHttpResponsePtr, FHordeCacheServerInfo>> Future = Promise->GetFuture();
171 Вызывает Future.Wait()
172 Объявляет — FHordeCacheServerInfo CacheInfo = Future.Get().Value;
174 Если (CacheInfo.CacheEndpoint.IsEmpty())
176   Вызывает UE_LOGF(LogUbaHorde, Display, "No cache server available from Horde cluster: %ls", *ClusterInfo.ClusterId)
177   Возвращает false
180 Записывает в OutCacheEndpoint значение CacheInfo.CacheEndpoint
181 Записывает в OutCacheSessionKey значение CacheInfo.CacheSessionKey
182 Записывает в bOutWriteAccess значение CacheInfo.bWriteAccess
183 Возвращает true
```

<a id="sym-990428"></a>

## CreateHordeBundleBlob

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 189 · function

```
FBlobHandleWithHash CreateHordeBundleBlob(const std::filesystem::path & Path,FBlobWriter & Writer,int64 & OutLength,FIoHash & OutStreamHash)
```

AST · строки 189–213

```
191 Записывает в OutLength значение 0
193 Объявляет — FChunkNodeWriter ChunkWriter(Writer);
195 Объявляет — std::ifstream Stream(Path, std::ios::binary);
197 Объявляет — char ReadBuffer[4096];
198 Цикл с условием — while (!Stream.eof())
200   Вызывает Stream.read(ReadBuffer, sizeof(ReadBuffer))
202   Объявляет — const int64 ReadSize = static_cast<int64>(Stream.gcount());
203   Если (ReadSize == 0)
205     Выходит из ближайшего цикла или switch — break;
207   Обновляет OutLength операцией += с ReadSize
209   Вызывает ChunkWriter.Write(FMemoryView(ReadBuffer, ReadSize))
212 Возвращает ChunkWriter.Flush(OutStreamHash)
```

<a id="sym-990429"></a>

## CreateHordeBundleDirectoryEntry

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 215 · function

```
FDirectoryEntry CreateHordeBundleDirectoryEntry(const std::filesystem::path & Path,FBlobWriter & Writer)
```

AST · строки 215–233

```
217 Объявляет — FDirectoryNode DirectoryNode;
219 Объявляет — int64 BlobLength = 0;
220 Объявляет — FIoHash StreamHash;
221 Объявляет — FBlobHandleWithHash Target = CreateHordeBundleBlob(Path, Writer, BlobLength, StreamHash);
223 Объявляет — EFileEntryFlags Flags = EFileEntryFlags::Executable;
224 Объявляет — FFileEntry NewEntry(Target, FUtf8String(Path.filename().string().c_str()), Flags, BlobLength, StreamHash, FSharedBufferView());
226 Объявляет — const FUtf8String Name = NewEntry.Name;
227 Объявляет — const int64 Length = NewEntry.Length;
228 Вызывает DirectoryNode.NameToFile.Add(Name, MoveTemp(NewEntry))
230 Объявляет — FBlobHandle DirectoryHandle = DirectoryNode.Write(Writer);
232 Возвращает FDirectoryEntry(DirectoryHandle, FIoHash(), FUtf8String(Path.filename().string().c_str()), Length)
```

<a id="sym-990430"></a>

## CreateHordeBundleFromFile

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 235 · function

```
bool CreateHordeBundleFromFile(const std::filesystem::path & InputFilename,const std::filesystem::path & OutputFilename)
```

AST · строки 235–248

```
237 Вызывает check(!InputFilename.empty())
239 Объявляет — TSharedRef<FFileStorageClient> FileStorage = MakeShared<FFileStorageClient>(OutputFilename.parent_path());
240 Объявляет — TSharedRef<FBundleStorageClient> Storage = MakeShared<FBundleStorageClient>(FileStorage);
242 Объявляет — TUniquePtr<FBlobWriter> Writer = Storage->CreateWriter("");
243 Объявляет — FDirectoryEntry RootEntry = CreateHordeBundleDirectoryEntry(InputFilename, *Writer.Get());
244 Вызывает Writer->Flush()
246 Вызывает FFileStorageClient::WriteRefToFile(OutputFilename, RootEntry.Target->GetLocator())
247 Возвращает true
```

<a id="sym-990431"></a>

## FUbaHordeAgentManager::RequestAgent

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 250 · function

```
void FUbaHordeAgentManager::RequestAgent()
```

AST · строки 250–262

```
252 Обновляет EstimatedCoreCount операцией += с UbaCoordinatorHordeModule::EstimatedCoreCountPerInstance
254 Объявляет — const int32 NextAgentIndex = Agents.Num();
256 Объявляет — FScopeLock AgentsScopeLock(&AgentsLock);
257 Объявляет — FHordeAgentWrapper& Wrapper = *Agents.Emplace_GetRef(MakeUnique<FHordeAgentWrapper>());
259 Записывает в Wrapper.ShouldExit значение FGenericPlatformProcess::GetSynchEventFromPool(true)
261 Записывает в Wrapper.Thread значение FThread(*FString::Printf(TEXT("HordeAgent %d"), NextAgentIndex), [this, &Wrapper]() { ThreadAgent(Wrapper); })
```

<a id="sym-990432"></a>

## FUbaHordeAgentManager::RequestAgent::__anondf3dec860102

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 261 · function

```
FUbaHordeAgentManager::RequestAgent::__anondf3dec860102()
```

Лямбда AST · строки 261–261

```
261 Захват лямбды — [this, &Wrapper]
261 Вызывает ThreadAgent(Wrapper)
```

<a id="sym-990433"></a>

## FUbaAgentArguments::FUbaAgentArguments

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 270 · function

```
FUbaAgentArguments::FUbaAgentArguments(int32 InitialArgumentCapapcity=16)
```

Передаёт управление RawArguments.Reserve с аргументами InitialArgumentCapapcity. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает RawArguments.Reserve(InitialArgumentCapapcity)
```

<a id="sym-990434"></a>

## FUbaAgentArguments::AddRaw

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 274 · function

```
void FUbaAgentArguments::AddRaw(const char * InArgument)
```

Передаёт управление RawArguments.Add с аргументами InArgument. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает RawArguments.Add(InArgument)
```

<a id="sym-990435"></a>

## FUbaAgentArguments::Add

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 278 · function

```
void FUbaAgentArguments::Add(const FAnsiString & InArgument)
```

Передаёт управление ArgumentStrings.Add с аргументами InArgument. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает ArgumentStrings.Add(InArgument)
```

<a id="sym-990436"></a>

## FUbaAgentArguments::Finalize

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 282 · function

```
void FUbaAgentArguments::Finalize()
```

AST · строки 282–289

```
284 Вызывает RawArguments.Reserve(RawArguments.Num() + ArgumentStrings.Num())
285 Перебор — for (const FAnsiString& Argument : ArgumentStrings)
287   Вызывает RawArguments.Add(Argument.GetCharArray().GetData())
```

<a id="sym-990437"></a>

## FUbaAgentArguments::Get

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 290 · function

```
const TArray<const char * > & FUbaAgentArguments::Get() const
```

Границы Ctags · строки 290–293

```
292 Возвращает RawArguments
```

<a id="sym-990438"></a>

## FUbaHordeAgentManager::ThreadAgent

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 296 · function

```
void FUbaHordeAgentManager::ThreadAgent(FHordeAgentWrapper & Wrapper)
```

AST с фрагментами · строки 296–670

```
298 Объявляет — const FUbaHordeConfig& Config = FUbaHordeConfig::Get();
300 Объявляет — FEvent& ShouldExit = *Wrapper.ShouldExit;
301 Объявляет — TUniquePtr<FUbaHordeAgent> Agent;
302 Объявляет — bool bSuccess = false;
304 Операция — ON_SCOPE_EXIT { if (Agent) { Agent->CloseConnection(); } ShouldExit.Trigger(); }
313 Объявляет — int MachineCoreCount = 0;
316 Объявляет — const bool bUseListen = Config.HordeHost.IsEmpty();
318 Объявляет — FString UbaAgentIp;
319 Объявляет — FHordeRemoteMachineInfo::FPortInfo UbaPort, UbaProxyPort;
322 Операция — ON_SCOPE_EXIT{ EstimatedCoreCount -= UbaCoordinatorHordeModule::EstimatedCoreCountPerInstance; }
324 Ветка препроцессора — #if PLATFORM_WINDOWS
325   Объявляет — const char* AppName = "UbaAgent.exe";
326   Ветка препроцессора — #else
327     Объявляет — const char* AppName = "UbaAgent";
330 Объявляет — FScopeLock ScopeLock(&BundleRefPathsLock);
331 Если (BundleRefPaths.IsEmpty())
333   Операция — struct FBundleRec { const TCHAR* Filename; const TCHAR* BundleRef; bool Optional; }
339   Объявляет — const FBundleRec BundleRecs[] = { #if PLATFORM_WINDOWS { TEXT("UbaAgent.exe"), TEXT("UbaAgent.Bundle.ref"), false }, { TEXT("UbaWine.dll.so"), TEXT("UbaWine.Bundle.ref"), true }, #elif PLATFORM_LINUX { TEXT("UbaAgent"), TEXT("UbaAgent.Bundle.ref"), false }, { TEXT("UbaAgent.debug"), TEXT("UbaAgent.debug.Bundle.ref"), true }, // { TEXT("libclang_rt.tsan.so"), TEXT("Tsan.Bundle.ref") }, // for debugging #elif PLATFORM_MAC { TEXT("UbaAgent"), TEXT("UbaAgent.Bundle.ref"), false }, #endif };
353   Перебор — for (const FBundleRec& Rec : BundleRecs)
355     Объявляет — const FString FilePath = FPaths::Combine(BinariesPath, Rec.Filename);
356     Объявляет — FString BundlePath = FPaths::Combine(WorkingDir, Rec.BundleRef);
358     Если (!FPaths::FileExists(*FilePath))
360       Если (Rec.Optional)
362         Вызывает UE_LOGF(LogUbaHorde, Warning, "Failed to find optional %ls for Horde bundle", *FilePath)
363         Переходит к следующей итерации — continue;
365       Иначе
367         Вызывает UE_LOGF(LogUbaHorde, Error, "Failed to create Horde bundle for: %ls", *FilePath)
368         Записывает в bAskForAgents значение false
369         Вызывает UpdateStatus(TEXT("Failed to create bundle"))
370         Завершает вызов без значения
374     Если (!CreateHordeBundleFromFile(*FilePath, *BundlePath))
376       Вызывает UE_LOGF(LogUbaHorde, Error, "Failed to create Horde bundle for: %ls", *FilePath)
377       Записывает в bAskForAgents значение false
378       Вызывает UpdateStatus(TEXT("Failed to create bundle"))
379       Завершает вызов без значения
381     Вызывает UE_LOGF(LogUbaHorde, Display, "Created Horde bundle for: %ls", *FilePath)
382     Вызывает BundleRefPaths.Add(BundlePath)
386 Если (!HordeMetaClient)
388   Вызывает UpdateStatus(TEXT("Connecting..."))
390   Записывает в HordeMetaClient значение MakeUnique<FUbaHordeMetaClient>()
391   Если (!HordeMetaClient->RefreshHttpClient())
393     Вызывает UE_LOGF(LogUbaHorde, Error, "Failed to create HttpClient for UbaAgent")
394     Записывает в bAskForAgents значение false
395     Вызывает UpdateStatus(TEXT("Failed to connect"))
396     Завершает вызов без значения
398   Вызывает UpdateStatus(TEXT("Running"))
401 Если (!bAskForAgents)
403   Завершает вызов без значения
406 Операция — ++AgentsRequesting
407 Операция — ON_SCOPE_EXIT{ --AgentsRequesting
407 Вызывает UpdateStatus(nullptr)
407 Операция — ;
408 Вызывает UpdateStatus(nullptr)
410 Если (LastRequestFailTime == 0)
412   Вызывает ScopeLock.Unlock()
414 Иначе
417   Объявляет — uint64 CurrentTime = FPlatformTime::Cycles64();
418   Объявляет — uint32 MsSinceLastFail = uint32(double(CurrentTime - LastRequestFailTime) * FPlatformTime::GetSecondsPerCycle() * 1000);
419   Если (MsSinceLastFail < 5000)
421     Если (ShouldExit.Wait(5000 - MsSinceLastFail))
423       Завершает вызов без значения
428 Если (ActiveCoreCount >= TargetCoreCount)
430   Вызывает UpdateStatus(nullptr)
431   Завершает вызов без значения
436 Объявляет — constexpr bool bExclusiveAccess = true;
437 Объявляет — const FString HordeRequestJsonBody = HordeMetaClient->BuildHordeRequestJsonBody( Config.HordeConnectionMode == EUbaHordeConnectionMode::Direct ? Config.GetHordePool() : TEXT(""), Config.HordeConnectionMode, Config.HordeEncryption, *Config.HordeCondition, bExclusiveAccess, Config.bHordeAllowWine );
447 Объявляет — FHordeClusterInfo ClusterInfo;
448 Если (Config.HordeCluster == FUbaHordeConfig::ClusterAuto)
450   Объявляет — TSharedPtr<FUbaHordeMetaClient::HordeClusterPromise, ESPMode::ThreadSafe> Promise = HordeMetaClient->RequestClusterId(HordeRequestJsonBody);
451   Если (!Promise)
453     Вызывает UE_LOGF(LogUbaHorde, Log, "Failed to resolve Horde cluster ID with HTTP/Json request: %ls", *HordeRequestJsonBody)
454     Завершает вызов без значения
456   Объявляет — TFuture<TTuple<FHttpResponsePtr, FHordeClusterInfo>> Future = Promise->GetFuture();
457   Вызывает Future.Wait()
458   Записывает в ClusterInfo значение Future.Get().Value
459   Вызывает UE_CLOGF(!ClusterInfo.ClusterId.IsEmpty(), LogUbaHorde, Verbose, "Received resolved cluster ID from Horde: %ls", *ClusterInfo.ClusterId)
461 Иначе
464   Записывает в ClusterInfo.ClusterId значение Config.HordeCluster
468 Объявляет — TSharedPtr<FUbaHordeMetaClient::HordeMachinePromise, ESPMode::ThreadSafe> Promise = HordeMetaClient->RequestMachine(HordeRequestJsonBody, *ClusterInfo.ClusterId);
469 Если (!Promise)
471   Вызывает UE_LOGF(LogUbaHorde, Log, "Failed to request Horde machine from cluster: %ls", *ClusterInfo.ClusterId)
472   Завершает вызов без значения
474 Объявляет — TFuture<TTuple<FHttpResponsePtr, FHordeRemoteMachineInfo>> Future = Promise->GetFuture();
475 Вызывает Future.Wait()
476 Объявляет — FHordeRemoteMachineInfo MachineInfo = Future.Get().Value;
479 Если (MachineInfo.GetConnectionAddress().IsEmpty())
481   Вызывает UE_CLOGF(!LastRequestFailTime, LogUbaHorde, Verbose, "No resources available in Horde. Will keep retrying until %u cores are used (Currently have %u)", TargetCoreCount.Load(), ActiveCoreCount.Load())
482   Записывает в LastRequestFailTime значение FPlatformTime::Cycles64()
483   Вызывает UpdateStatus(nullptr)
484   Завершает вызов без значения
487 Записывает в LastRequestFailTime значение 0
489 Операция — ++AgentsInProgress
490 Вызывает UpdateStatus(nullptr)
492 Операция — ON_SCOPE_EXIT{ --AgentsInProgress
492 Вызывает UpdateStatus(nullptr)
```

<a id="sym-990439"></a>

## FUbaHordeAgentManager::UpdateStatus

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeAgentManager.cpp, строка 672 · function

```
void FUbaHordeAgentManager::UpdateStatus(const TCHAR * Status)
```

AST · строки 672–725

```
674 Если (!UpdateStatusCallback)
676   Завершает вызов без значения
679 Объявляет — FScopeLock Lock(&UpdateStatusLock);
680 Объявляет — bool HasFailTime = LastRequestFailTime != 0;
682 Если (HasFailTime == UpdateHadFailTime && AgentsRequesting == UpdateStatusAgentsRequesting && AgentsInProgress == UpdateStatusAgentsInProgress && AgentsActive == UpdateStatusAgentsActive && (!Status || UpdateStatusText == Status))
685   Завершает вызов без значения
688 Записывает в UpdateHadFailTime значение HasFailTime
689 Записывает в UpdateStatusAgentsRequesting значение AgentsRequesting
690 Записывает в UpdateStatusAgentsInProgress значение AgentsInProgress
691 Записывает в UpdateStatusAgentsActive значение AgentsActive
693 Объявляет — TStringBuilder<256> Temp;
695 Если (Status)
697   Записывает в UpdateStatusText значение Status
699 Иначе
701   Вызывает Temp.Appendf(TEXT("%s"), *UpdateStatusText)
702   Если (UpdateStatusAgentsActive)
704     Объявляет — uint32 Acc = ActiveCoreCount;
705     Вызывает Temp.Appendf(TEXT(". %u agents (%u cores)"), UpdateStatusAgentsActive, Acc)
708   Если (UpdateHadFailTime)
710     Вызывает Temp.Appendf(TEXT(" - No agents available."))
712   Иначе
712     Если (UpdateStatusAgentsRequesting)
714       Вызывает Temp.Appendf(TEXT(" - Requesting %u agents..."), UpdateStatusAgentsRequesting)
717   Если (AgentsInProgress)
719     Вызывает Temp.Appendf(TEXT(" (Preparing %u agents)"), (uint32)AgentsInProgress)
721   Записывает в Status значение *Temp
724 Вызывает UpdateStatusCallback(UpdateStatusUserData, Status)
```

<a id="sym-990440"></a>

## FUbaHordeComputeTransport::FUbaHordeComputeTransport

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransport.cpp, строка 7 · function

```
FUbaHordeComputeTransport::FUbaHordeComputeTransport(const FHordeRemoteMachineInfo & MachineInfo,bool & InHasErrors)
```

AST · строки 7–28

```
8 Инициализирует — : Socket(nullptr) , bIsClosed(false) , bHasErrors(InHasErrors)
12 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
14 Записывает в Socket значение SocketSubsystem->CreateSocket(TEXT("Stream"), TEXT(""))
15 Объявляет — TSharedPtr<FInternetAddr> InternetAddr;
17 Объявляет — TSharedPtr<FInternetAddr> Address = SocketSubsystem->GetAddressFromString(MachineInfo.GetConnectionAddress());
18 Вызывает Address->SetPort(MachineInfo.GetConnectionPort().Port)
20 Если (!Socket->Connect(*Address))
22   Вызывает UE_LOGF(LogUbaHorde, Display, "Failed to connect to Horde compute service [%ls]", *Address->ToString(true))
24   Вызывает SocketSubsystem->DestroySocket(Socket)
26   Записывает в Socket значение nullptr
```

<a id="sym-990441"></a>

## FUbaHordeComputeTransport::~FUbaHordeComputeTransport

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransport.cpp, строка 30 · function

```
FUbaHordeComputeTransport::~FUbaHordeComputeTransport()
```

AST · строки 30–37

```
32 Если (Socket)
34   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
35   Вызывает SocketSubsystem->DestroySocket(Socket)
```

<a id="sym-990442"></a>

## FUbaHordeComputeTransport::Send

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransport.cpp, строка 40 · function

```
size_t FUbaHordeComputeTransport::Send(const void * Data,size_t Size)
```

AST · строки 40–54

```
42 Объявляет — int32 NumBytesSent = 0;
43 Если (!Socket->Send((const uint8*)Data, Size, NumBytesSent))
47   Записывает в bHasErrors значение true
48   Возвращает 0
51 Вызывает UE_LOGF(LogUbaHorde, Verbose, "Sent message to Horde compute service: %d %ls", NumBytesSent, NumBytesSent == 1 ? TEXT("byte") : TEXT("bytes"))
53 Возвращает NumBytesSent
```

<a id="sym-990443"></a>

## FUbaHordeComputeTransport::Recv

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransport.cpp, строка 57 · function

```
size_t FUbaHordeComputeTransport::Recv(void * Data,size_t Size)
```

AST · строки 57–71

```
59 Объявляет — int32 NumBytesRead = 0;
60 Если (!Socket->Recv((uint8*)Data, Size, NumBytesRead))
65   Возвращает 0
68 Вызывает UE_LOGF(LogUbaHorde, Verbose, "Received message from Horde compute service: %d %ls", NumBytesRead, NumBytesRead == 1 ? TEXT("byte") : TEXT("bytes"))
70 Возвращает NumBytesRead
```

<a id="sym-990444"></a>

## FUbaHordeComputeTransport::MarkComplete

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransport.cpp, строка 74 · function

```
void FUbaHordeComputeTransport::MarkComplete()
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-990445"></a>

## FUbaHordeComputeTransport::Close

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransport.cpp, строка 79 · function

```
void FUbaHordeComputeTransport::Close()
```

AST · строки 79–84

```
81 Записывает в bIsClosed значение true
83 Вызывает Socket->Shutdown(ESocketShutdownMode::ReadWrite)
```

<a id="sym-990446"></a>

## FUbaHordeComputeTransport::IsValid

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransport.cpp, строка 86 · function

```
bool FUbaHordeComputeTransport::IsValid() const
```

AST · строки 86–89

```
88 Возвращает Socket != nullptr && !bHasErrors && !bIsClosed
```

<a id="sym-990447"></a>

## FUbaHordeComputeTransport::FUbaHordeComputeTransport

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransport.h, строка 13 · prototype

```
FUbaHordeComputeTransport::FUbaHordeComputeTransport(const FHordeRemoteMachineInfo & Info,bool & InHasErrors)
```

[Разбор связанной реализации](symbols-0991.md#sym-990440)

Комментарий исходника

```
The constructor just performs a connect.
```

<a id="sym-990448"></a>

## FUbaHordeComputeTransport::~FUbaHordeComputeTransport

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransport.h, строка 14 · prototype

```
FUbaHordeComputeTransport::~FUbaHordeComputeTransport()
```

[Разбор связанной реализации](symbols-0991.md#sym-990441)

<a id="sym-990449"></a>

## FUbaHordeComputeTransport::Send

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransport.h, строка 17 · prototype

```
size_t FUbaHordeComputeTransport::Send(const void * Data,size_t Size)
```

[Разбор связанной реализации](symbols-0991.md#sym-990442)

Комментарий исходника

```
Sends data to the remote
```

<a id="sym-990450"></a>

## FUbaHordeComputeTransport::Recv

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransport.h, строка 20 · prototype

```
size_t FUbaHordeComputeTransport::Recv(void * Data,size_t Size)
```

[Разбор связанной реализации](symbols-0991.md#sym-990443)

Комментарий исходника

```
Receives data from the remote
```

<a id="sym-990451"></a>

## FUbaHordeComputeTransport::MarkComplete

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransport.h, строка 23 · prototype

```
void FUbaHordeComputeTransport::MarkComplete()
```

[Разбор связанной реализации](symbols-0991.md#sym-990444)

Комментарий исходника

```
Indicates to the remote that no more data will be sent.
```

<a id="sym-990452"></a>

## FUbaHordeComputeTransport::Close

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransport.h, строка 26 · prototype

```
void FUbaHordeComputeTransport::Close()
```

[Разбор связанной реализации](symbols-0991.md#sym-990445)

Комментарий исходника

```
Indicates that no more data will be sent or received, and that any blocking reads/writes should stop.
```

<a id="sym-990453"></a>

## FUbaHordeComputeTransport::IsValid

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransport.h, строка 28 · prototype

```
bool FUbaHordeComputeTransport::IsValid() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990446)

<a id="sym-990454"></a>

## FUbaHordeComputeTransportAES::FOpenSSLContext::FOpenSSLContext

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 47 · function

```
FUbaHordeComputeTransportAES::FOpenSSLContext::FOpenSSLContext(const uint8 (& InKey)[HORDE_KEY_SIZE])
```

AST · строки 47–62

```
49 Вызывает FMemory::Memcpy(Key, InKey, sizeof(InKey))
52 Перебор — for (uint8& NonceWord : EncryptNonce)
54   Записывает в NonceWord значение (uint8)(FMath::Rand() % 256)
58 Цикл с условием — while (unsigned long ErrorCode = ERR_get_error())
60   Вызывает UE_LOGF(LogUbaHorde, Warning, "Unhandled OpenSSL error (%lu) left in queue: %ls", ErrorCode, ANSI_TO_TCHAR(ERR_error_string(ErrorCode, nullptr)))
```

<a id="sym-990455"></a>

## FUbaHordeComputeTransportAES::FOpenSSLContext::UpdateNonce

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 64 · function

```
void FUbaHordeComputeTransportAES::FOpenSSLContext::UpdateNonce()
```

AST · строки 64–71

```
67 Объявляет — uint32* Nonce32Bits = reinterpret_cast<uint32*>(EncryptNonce);
68 Операция — Nonce32Bits[0]++
69 Операция — Nonce32Bits[1]--
70 Записывает в Nonce32Bits[2] значение Nonce32Bits[0] ^ Nonce32Bits[1]
```

<a id="sym-990456"></a>

## FUbaHordeComputeTransportAES::FOpenSSLContext::VerifyOpenSSLStatus

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 73 · function

```
bool FUbaHordeComputeTransportAES::FOpenSSLContext::VerifyOpenSSLStatus(int ReturnCode,const TCHAR * CommandName)
```

AST · строки 73–83

```
75 Если (ReturnCode != 1)
77   Объявляет — const unsigned long ErrorCode = ERR_get_error();
78   Вызывает UE_LOGF(LogUbaHorde, Warning, "%ls() failed with return code (%d) and error code (%lu): %ls", CommandName, ReturnCode, ErrorCode, ANSI_TO_TCHAR(ERR_error_string(ErrorCode, nullptr)))
79   Записывает в bHasErrors значение true
80   Возвращает false
82 Возвращает true
```

<a id="sym-990457"></a>

## FUbaHordeComputeTransportAES::FOpenSSLContext::EncryptBegin

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 85 · function

```
bool FUbaHordeComputeTransportAES::FOpenSSLContext::EncryptBegin()
```

AST · строки 85–92

```
88 Вызывает UpdateNonce()
91 Возвращает VERIFY_OPENSSL_CALL(EVP_EncryptInit_ex, EncryptionContext, nullptr, nullptr, Key, EncryptNonce)
```

<a id="sym-990458"></a>

## FUbaHordeComputeTransportAES::FOpenSSLContext::Copy

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 94 · function

```
int32 FUbaHordeComputeTransportAES::FOpenSSLContext::Copy(void * OutData,const void * InData,int32 InDataLength)
```

AST · строки 94–98

```
96 Вызывает FMemory::Memcpy(OutData, InData, (SIZE_T)InDataLength)
97 Возвращает InDataLength
```

<a id="sym-990459"></a>

## FUbaHordeComputeTransportAES::FOpenSSLContext::Encrypt

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 100 · function

```
int32 FUbaHordeComputeTransportAES::FOpenSSLContext::Encrypt(void * OutDataCipher,const void * InData,int32 InDataLength)
```

AST · строки 100–108

```
102 Объявляет — int OutDataLength = 0;
103 Если (!VERIFY_OPENSSL_CALL(EVP_EncryptUpdate, EncryptionContext, (unsigned char*)OutDataCipher, &OutDataLength, (const unsigned char*)InData, InDataLength))
105   Возвращает 0
107 Возвращает (int32)OutDataLength
```

<a id="sym-990460"></a>

## FUbaHordeComputeTransportAES::FOpenSSLContext::EncryptEnd

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 110 · function

```
int32 FUbaHordeComputeTransportAES::FOpenSSLContext::EncryptEnd(void * OutData)
```

AST · строки 110–128

```
112 Объявляет — int OutDataLength = 0;
114 Объявляет — int FooterLength = 0;
115 Если (!VERIFY_OPENSSL_CALL(EVP_EncryptFinal_ex, EncryptionContext, (unsigned char*)OutData, &FooterLength))
117   Возвращает 0
119 Обновляет OutDataLength операцией += с FooterLength
121 Если (!VERIFY_OPENSSL_CALL(EVP_CIPHER_CTX_ctrl, EncryptionContext, EVP_CTRL_GCM_GET_TAG, CryptoFormatAES::TagSize, ((char*)OutData) + OutDataLength))
123   Возвращает 0
125 Обновляет OutDataLength операцией += с CryptoFormatAES::TagSize
127 Возвращает (int32)OutDataLength
```

<a id="sym-990461"></a>

## FUbaHordeComputeTransportAES::FOpenSSLContext::EncryptMessage

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 130 · function

```
int32 FUbaHordeComputeTransportAES::FOpenSSLContext::EncryptMessage(void * OutEncryptedData,const void * InData,int32 InDataLength)
```

AST · строки 130–144

```
132 Объявляет — int32 EncryptedDataLength = 0;
134 Если (EncryptBegin())
136   Объявляет — uint8* EncryptedBytes = (uint8*)OutEncryptedData;
137   Обновляет EncryptedDataLength операцией += с Copy(EncryptedBytes, &InDataLength, sizeof(InDataLength))
138   Обновляет EncryptedDataLength операцией += с Copy(EncryptedBytes + EncryptedDataLength, EncryptNonce, sizeof(EncryptNonce))
139   Обновляет EncryptedDataLength операцией += с Encrypt(EncryptedBytes + EncryptedDataLength, InData, InDataLength)
140   Обновляет EncryptedDataLength операцией += с EncryptEnd(EncryptedBytes + EncryptedDataLength)
143 Возвращает EncryptedDataLength
```

<a id="sym-990462"></a>

## FUbaHordeComputeTransportAES::FOpenSSLContext::DecryptBegin

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 146 · function

```
bool FUbaHordeComputeTransportAES::FOpenSSLContext::DecryptBegin(const void * InNonce,int32 InNonceSize)
```

AST · строки 146–155

```
149 Вызывает check(InNonce != nullptr)
150 Вызывает check(InNonceSize == CryptoFormatAES::NonceSize)
151 Вызывает FMemory::Memcpy(DecryptNonce, InNonce, (SIZE_T)InNonceSize)
154 Возвращает VERIFY_OPENSSL_CALL(EVP_DecryptInit_ex, DecryptionContext, nullptr, nullptr, Key, DecryptNonce)
```

<a id="sym-990463"></a>

## FUbaHordeComputeTransportAES::FOpenSSLContext::Decrypt

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 157 · function

```
int32 FUbaHordeComputeTransportAES::FOpenSSLContext::Decrypt(void * OutDataPlaintext,const void * InData,int32 InDataLength)
```

AST · строки 157–165

```
159 Объявляет — int OutDataLength = 0;
160 Если (!VERIFY_OPENSSL_CALL(EVP_DecryptUpdate, DecryptionContext, (unsigned char*)OutDataPlaintext, &OutDataLength, (const unsigned char*)InData, InDataLength))
162   Возвращает 0
164 Возвращает (int32)OutDataLength
```

<a id="sym-990464"></a>

## FUbaHordeComputeTransportAES::FOpenSSLContext::DecryptEnd

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 167 · function

```
int32 FUbaHordeComputeTransportAES::FOpenSSLContext::DecryptEnd(void * OutDataPlaintext)
```

AST · строки 167–188

```
169 Объявляет — int OutDataLength = 0;
170 Объявляет — unsigned char* OutBytes = (unsigned char*)OutDataPlaintext;
172 Объявляет — unsigned char Tag[CryptoFormatAES::TagSize];
173 Вызывает FMemory::Memcpy(Tag, OutBytes, sizeof(Tag))
174 Если (!VERIFY_OPENSSL_CALL(EVP_CIPHER_CTX_ctrl, DecryptionContext, EVP_CTRL_GCM_SET_TAG, CryptoFormatAES::TagSize, Tag))
176   Возвращает 0
178 Обновляет OutDataLength операцией += с CryptoFormatAES::TagSize
180 Объявляет — int FooterLength = 0;
181 Если (!VERIFY_OPENSSL_CALL(EVP_DecryptFinal_ex, DecryptionContext, OutBytes + OutDataLength, &FooterLength))
183   Возвращает 0
185 Обновляет OutDataLength операцией += с FooterLength
187 Возвращает (int32)OutDataLength
```

<a id="sym-990465"></a>

## NewAESCryptoContext

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 191 · function

```
EVP_CIPHER_CTX * NewAESCryptoContext()
```

AST · строки 191–196

```
193 Объявляет — EVP_CIPHER_CTX* CryptoContext = EVP_CIPHER_CTX_new();
194 Вызывает EVP_CIPHER_CTX_init(CryptoContext)
195 Возвращает CryptoContext
```

<a id="sym-990466"></a>

## FUbaHordeComputeTransportAES::FUbaHordeComputeTransportAES

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 198 · function

```
FUbaHordeComputeTransportAES::FUbaHordeComputeTransportAES(const FHordeRemoteMachineInfo & MachineInfo,TUniquePtr<FComputeTransport> && InInnerTransport)
```

AST · строки 198–211

```
199 Инициализирует — : OpenSSLContext(new FOpenSSLContext(MachineInfo.Key)) , InnerTransport(MoveTemp(InInnerTransport)) , RemainingDataOffset(0) , bIsClosed(false)
205 Объявляет — int Result = 0;
206 Записывает в OpenSSLContext->EncryptionContext значение NewAESCryptoContext()
207 Вызывает VERIFY_OPENSSL_CONTEXT_CALL(OpenSSLContext, EVP_EncryptInit_ex, OpenSSLContext->EncryptionContext, EVP_aes_256_gcm(), nullptr, nullptr, nullptr)
209 Записывает в OpenSSLContext->DecryptionContext значение NewAESCryptoContext()
210 Вызывает VERIFY_OPENSSL_CONTEXT_CALL(OpenSSLContext, EVP_DecryptInit_ex, OpenSSLContext->DecryptionContext, EVP_aes_256_gcm(), nullptr, nullptr, nullptr)
```

<a id="sym-990467"></a>

## FUbaHordeComputeTransportAES::~FUbaHordeComputeTransportAES

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 213 · function

```
FUbaHordeComputeTransportAES::~FUbaHordeComputeTransportAES()
```

AST · строки 213–227

```
215 Если (OpenSSLContext)
217   Если (OpenSSLContext->EncryptionContext)
219     Вызывает EVP_CIPHER_CTX_free(OpenSSLContext->EncryptionContext)
221   Если (OpenSSLContext->DecryptionContext)
223     Вызывает EVP_CIPHER_CTX_free(OpenSSLContext->DecryptionContext)
225   Операция — delete OpenSSLContext
```

<a id="sym-990468"></a>

## FUbaHordeComputeTransportAES::Send

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 230 · function

```
size_t FUbaHordeComputeTransportAES::Send(const void * Data,size_t Size)
```

AST · строки 230–257

```
232 Если (!IsValid())
234   Возвращает 0
237 Объявляет — FScopeLock LockGuard(&IntermediateBuffersLock);
240 Объявляет — int32 DataLength = (int32)Size;
241 Объявляет — int32 MessageLength = CryptoFormatAES::HeaderAndTagSize + DataLength;
242 Объявляет — uint8* EncryptedData = GetAndResizeEncryptedBuffer(MessageLength);
244 Объявляет — int32 EncryptedDataLength = OpenSSLContext->EncryptMessage(EncryptedData, Data, DataLength);
245 Если (EncryptedDataLength == 0)
247   Возвращает 0
251 Если (!InnerTransport->SendMessage(EncryptedData, (size_t)EncryptedDataLength))
253   Возвращает 0
256 Возвращает DataLength
```

<a id="sym-990469"></a>

## FUbaHordeComputeTransportAES::Recv

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 260 · function

```
size_t FUbaHordeComputeTransportAES::Recv(void * Data,size_t Size)
```

AST · строки 260–329

```
262 Если (!IsValid())
264   Возвращает 0
268 Если (!RemainingData.IsEmpty())
270   Объявляет — FScopeLock LockGuard(&IntermediateBuffersLock);
272   Объявляет — const int32 NumBytesFromRemainingData = FMath::Min(RemainingData.Num() - RemainingDataOffset, (int32)Size);
275   Вызывает FMemory::Memcpy(Data, &RemainingData[RemainingDataOffset], (size_t)NumBytesFromRemainingData)
278   Обновляет RemainingDataOffset операцией += с NumBytesFromRemainingData
280   Если (RemainingDataOffset >= RemainingData.Num())
282     Вызывает RemainingData.Empty()
285   Возвращает (size_t)NumBytesFromRemainingData
289 Объявляет — CryptoFormatAES::FPacketHeader Header;
291 Если (!InnerTransport->RecvMessage(&Header, sizeof(Header)))
293   Вызывает UE_LOGF(LogUbaHorde, VeryVerbose, "Failed to receive AES packet (Expected size = %d)", (int32)Size)
294   Возвращает 0
297 Объявляет — FScopeLock LockGuard(&IntermediateBuffersLock);
300 Объявляет — int32 MessageLength = CryptoFormatAES::TagSize + Header.DataLength;
301 Объявляет — uint8* EncryptedData = GetAndResizeEncryptedBuffer(MessageLength);
303 Если (!InnerTransport->RecvMessage(EncryptedData, (size_t)MessageLength))
305   Вызывает UE_LOGF(LogUbaHorde, VeryVerbose, "Failed to receive AES packet (Expected size = %d, Size specified in header = %d)", (int32)Size, Header.DataLength)
306   Возвращает 0
309 Если (!OpenSSLContext->DecryptBegin(Header.Nonce, sizeof(Header.Nonce)))
311   Возвращает 0
315 Объявляет — const int32 NumBytesProcessed = FMath::Min(Header.DataLength, (int32)Size);
317 Вызывает OpenSSLContext->Decrypt(Data, EncryptedData, NumBytesProcessed)
319 Если (Header.DataLength > NumBytesProcessed)
321   Записывает в RemainingDataOffset значение 0
322   Вызывает RemainingData.SetNumUninitialized(Header.DataLength - NumBytesProcessed)
323   Вызывает OpenSSLContext->Decrypt(RemainingData.GetData(), EncryptedData + NumBytesProcessed, RemainingData.Num())
326 Вызывает OpenSSLContext->DecryptEnd(EncryptedData + Header.DataLength)
328 Возвращает NumBytesProcessed
```

<a id="sym-990470"></a>

## FUbaHordeComputeTransportAES::MarkComplete

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 332 · function

```
void FUbaHordeComputeTransportAES::MarkComplete()
```

AST · строки 332–338

```
334 Если (IsValid())
336   Вызывает InnerTransport->MarkComplete()
```

<a id="sym-990471"></a>

## FUbaHordeComputeTransportAES::Close

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 341 · function

```
void FUbaHordeComputeTransportAES::Close()
```

AST · строки 341–351

```
343 Если (!bIsClosed)
345   Если (IsValid())
347     Вызывает InnerTransport->Close()
349   Записывает в bIsClosed значение true
```

<a id="sym-990472"></a>

## FUbaHordeComputeTransportAES::IsValid

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 353 · function

```
bool FUbaHordeComputeTransportAES::IsValid() const
```

AST · строки 353–356

```
355 Возвращает InnerTransport.IsValid() && InnerTransport->IsValid() && OpenSSLContext != nullptr && !OpenSSLContext->bHasErrors
```

<a id="sym-990473"></a>

## FUbaHordeComputeTransportAES::GetAndResizeEncryptedBuffer

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.cpp, строка 358 · function

```
uint8 * FUbaHordeComputeTransportAES::GetAndResizeEncryptedBuffer(int32 Size)
```

AST · строки 358–365

```
360 Если (Size > EncryptedBuffer.Num())
362   Вызывает EncryptedBuffer.SetNumUninitialized(Size)
364 Возвращает EncryptedBuffer.GetData()
```

<a id="sym-990474"></a>

## FUbaHordeComputeTransportAES::FUbaHordeComputeTransportAES

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.h, строка 14 · prototype

```
FUbaHordeComputeTransportAES::FUbaHordeComputeTransportAES(const FHordeRemoteMachineInfo & Info,TUniquePtr<FComputeTransport> && InInnerTransport)
```

[Разбор связанной реализации](symbols-0991.md#sym-990466)

Комментарий исходника

```
The constructor just performs a connect.
```

<a id="sym-990475"></a>

## FUbaHordeComputeTransportAES::~FUbaHordeComputeTransportAES

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.h, строка 15 · prototype

```
FUbaHordeComputeTransportAES::~FUbaHordeComputeTransportAES()
```

[Разбор связанной реализации](symbols-0991.md#sym-990467)

<a id="sym-990476"></a>

## FUbaHordeComputeTransportAES::Send

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.h, строка 18 · prototype

```
size_t FUbaHordeComputeTransportAES::Send(const void * Data,size_t Size)
```

[Разбор связанной реализации](symbols-0991.md#sym-990468)

Комментарий исходника

```
Sends data to the remote
```

<a id="sym-990477"></a>

## FUbaHordeComputeTransportAES::Recv

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.h, строка 21 · prototype

```
size_t FUbaHordeComputeTransportAES::Recv(void * Data,size_t Size)
```

[Разбор связанной реализации](symbols-0991.md#sym-990469)

Комментарий исходника

```
Receives data from the remote
```

<a id="sym-990478"></a>

## FUbaHordeComputeTransportAES::MarkComplete

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.h, строка 24 · prototype

```
void FUbaHordeComputeTransportAES::MarkComplete()
```

[Разбор связанной реализации](symbols-0991.md#sym-990470)

Комментарий исходника

```
Indicates to the remote that no more data will be sent.
```

<a id="sym-990479"></a>

## FUbaHordeComputeTransportAES::Close

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.h, строка 27 · prototype

```
void FUbaHordeComputeTransportAES::Close()
```

[Разбор связанной реализации](symbols-0991.md#sym-990471)

Комментарий исходника

```
Indicates that no more data will be sent or received, and that any blocking reads/writes should stop.
```

<a id="sym-990480"></a>

## FUbaHordeComputeTransportAES::IsValid

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.h, строка 29 · prototype

```
bool FUbaHordeComputeTransportAES::IsValid() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990472)

<a id="sym-990481"></a>

## FUbaHordeComputeTransportAES::GetAndResizeEncryptedBuffer

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeComputeTransportAES.h, строка 34 · prototype

```
uint8 * FUbaHordeComputeTransportAES::GetAndResizeEncryptedBuffer(int32 Size)
```

[Разбор связанной реализации](symbols-0991.md#sym-990473)

<a id="sym-990482"></a>

## FUbaHordeConfig::GetHordePool

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 16 · function

```
const FString & FUbaHordeConfig::GetHordePool() const
```

Границы Ctags · строки 16–19

```
18 Возвращает HordePool
```

<a id="sym-990483"></a>

## FUbaHordeConfigParser::SetConfig

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 49 · function

```
void FUbaHordeConfigParser::SetConfig(TParameter<T> & OutParameter,T InValue,const TCHAR * InSource=nullptr)
```

AST · строки 49–53

```
51 Записывает в OutParameter.Value значение MoveTemp(InValue)
52 Записывает в OutParameter.Source значение InSource != nullptr ? InSource : CurrentSource
```

<a id="sym-990484"></a>

## FUbaHordeConfigParser::GetConfig

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 56 · function

```
void FUbaHordeConfigParser::GetConfig(TParameter<T> & Parameter,T & OutValue)
```

AST · строки 56–62

```
58 Если (Parameter.Source)
60   Записывает в OutValue значение MoveTemp(Parameter.Value)
```

<a id="sym-990485"></a>

## FUbaHordeConfigParser::GetUbaConfigString

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 64 · function

```
bool FUbaHordeConfigParser::GetUbaConfigString(const TCHAR * Section,const TCHAR * Key,TParameter<FString> & OutParameter)
```

AST · строки 64–72

```
66 Если (GConfig->GetString(Section, Key, OutParameter.Value, GEngineIni) || GConfig->GetString(Section, *FString::Printf(TEXT("Uba%s"), Key), OutParameter.Value, GEngineIni))
68   Записывает в OutParameter.Source значение CurrentSource
69   Возвращает true
71 Возвращает false
```

<a id="sym-990486"></a>

## FUbaHordeConfigParser::GetUbaConfigInt

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 74 · function

```
bool FUbaHordeConfigParser::GetUbaConfigInt(const TCHAR * Section,const TCHAR * Key,TParameter<int32> & OutParameter)
```

AST · строки 74–82

```
76 Если (GConfig->GetInt(Section, Key, OutParameter.Value, GEngineIni) || GConfig->GetInt(Section, *FString::Printf(TEXT("Uba%s"), Key), OutParameter.Value, GEngineIni))
78   Записывает в OutParameter.Source значение CurrentSource
79   Возвращает true
81 Возвращает false
```

<a id="sym-990487"></a>

## FUbaHordeConfigParser::GetUbaConfigBool

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 84 · function

```
bool FUbaHordeConfigParser::GetUbaConfigBool(const TCHAR * Section,const TCHAR * Key,TParameter<bool> & OutParameter)
```

AST · строки 84–92

```
86 Если (GConfig->GetBool(Section, Key, OutParameter.Value, GEngineIni) || GConfig->GetBool(Section, *FString::Printf(TEXT("Uba%s"), Key), OutParameter.Value, GEngineIni))
88   Записывает в OutParameter.Source значение CurrentSource
89   Возвращает true
91 Возвращает false
```

<a id="sym-990488"></a>

## FUbaHordeConfigParser::ParseCmdLineString

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 94 · function

```
bool FUbaHordeConfigParser::ParseCmdLineString(const TCHAR * CmdLine,const TCHAR * Parameter,TParameter<FString> & OutParameter)
```

AST · строки 94–102

```
96 Если (FParse::Value(CmdLine, Parameter, OutParameter.Value))
98   Записывает в OutParameter.Source значение CurrentSource
99   Возвращает true
101 Возвращает false
```

<a id="sym-990489"></a>

## FUbaHordeConfigParser::ParseCmdLineInt

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 104 · function

```
bool FUbaHordeConfigParser::ParseCmdLineInt(const TCHAR * CmdLine,const TCHAR * Parameter,TParameter<int32> & OutParameter)
```

AST · строки 104–112

```
106 Если (FParse::Value(CmdLine, Parameter, OutParameter.Value))
108   Записывает в OutParameter.Source значение CurrentSource
109   Возвращает true
111 Возвращает false
```

<a id="sym-990490"></a>

## FUbaHordeConfigParser::ParseCmdLineBoolean

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 114 · function

```
bool FUbaHordeConfigParser::ParseCmdLineBoolean(const TCHAR * CmdLine,const TCHAR * Parameter,TParameter<bool> & OutParameter)
```

AST · строки 114–131

```
116 Если (FParse::Param(CmdLine, Parameter))
118   Объявляет — FString ArgumentValue;
119   Если (FParse::Value(CmdLine, *FString::Printf(TEXT("%s="), Parameter), ArgumentValue))
121     Записывает в OutParameter.Value значение ArgumentValue != TEXT("false") && ArgumentValue != TEXT("0")
123   Иначе
125     Записывает в OutParameter.Value значение true
127   Записывает в OutParameter.Source значение CurrentSource
128   Возвращает true
130 Возвращает false
```

<a id="sym-990491"></a>

## FUbaHordeConfigParser::ParseConfigFromXmlFile

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 133 · prototype

```
bool FUbaHordeConfigParser::ParseConfigFromXmlFile(const TCHAR * InBuildConfigFilename)
```

[Разбор связанной реализации](symbols-0991.md#sym-990494)

<a id="sym-990492"></a>

## FUbaHordeConfigParser::ParseConfigFromIniFile

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 134 · prototype

```
void FUbaHordeConfigParser::ParseConfigFromIniFile()
```

[Разбор связанной реализации](symbols-0991.md#sym-990495)

<a id="sym-990493"></a>

## FUbaHordeConfigParser::ParseConfigFromCommandline

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 135 · prototype

```
void FUbaHordeConfigParser::ParseConfigFromCommandline(const TCHAR * CmdLine)
```

[Разбор связанной реализации](symbols-0991.md#sym-990496)

<a id="sym-990494"></a>

## FUbaHordeConfigParser::ParseConfigFromXmlFile

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 138 · function

```
bool FUbaHordeConfigParser::ParseConfigFromXmlFile(const TCHAR * InBuildConfigFilename)
```

AST · строки 138–210

```
140 Записывает в CurrentSource значение TEXT("XML")
142 Объявляет — FXmlFile XmlFile;
143 Если (!XmlFile.LoadFile(InBuildConfigFilename))
145   Возвращает false
148 Объявляет — static const FString ConfigurationTag(TEXT("Configuration"));
149 Объявляет — static const FString BuildConfigurationTag(TEXT("BuildConfiguration"));
150 Объявляет — static const FString MaxParallelActionsTag(TEXT("MaxParallelActions"));
151 Объявляет — static const FString HordeTag(TEXT("Horde"));
152 Объявляет — static const FString UbaDisabledTag(TEXT("bDisableHorde"));
153 Объявляет — static const FString ServerTag(TEXT("Server"));
154 Объявляет — static const FString ConnectionModeTag(TEXT("ConnectionMode"));
155 Объявляет — static const FString EncryptionTag(TEXT("Encryption"));
156 Объявляет — static const FString ClusterTag(TEXT("Cluster"));
157 Объявляет — static const FString PoolTag(TEXT("Pool"));
158 Объявляет — static const FString UBASentryUrlTag(TEXT("UBASentryUrl"));
160 Объявляет — const FXmlNode* ConfigurationNode = XmlFile.GetRootNode();
161 Если (ConfigurationNode == nullptr || ConfigurationNode->GetTag() != ConfigurationTag)
163   Возвращает false
166 Если (const FXmlNode* BuildConfigurationNode = ConfigurationNode->FindChildNode(BuildConfigurationTag))
168   Если (const FXmlNode* MaxParallelActionsNode = BuildConfigurationNode->FindChildNode(MaxParallelActionsTag))
170     Вызывает SetConfig(MaxParallelActions, FCString::Atoi(*MaxParallelActionsNode->GetContent()))
174 Если (const FXmlNode* HordeNode = ConfigurationNode->FindChildNode(HordeTag))
176   Если (const FXmlNode* UbaDisabledNode = HordeNode->FindChildNode(UbaDisabledTag))
178     Если (UbaDisabledNode->GetContent() == TEXT("true"))
180       Вызывает SetConfig(ProviderEnabled, FString(TEXT("Disabled")))
183   Если (const FXmlNode* PoolNode = HordeNode->FindChildNode(PoolTag))
185     Вызывает SetConfig(Pool, PoolNode->GetContent())
187   Если (const FXmlNode* ServerNode = HordeNode->FindChildNode(ServerTag))
189     Вызывает SetConfig(Server, ServerNode->GetContent())
191   Если (const FXmlNode* ConnectionModeNode = HordeNode->FindChildNode(ConnectionModeTag))
193     Вызывает SetConfig(ConnectionMode, ConnectionModeNode->GetContent())
195   Если (const FXmlNode* EncryptionNode = HordeNode->FindChildNode(EncryptionTag))
197     Вызывает SetConfig(Encryption, EncryptionNode->GetContent())
199   Если (const FXmlNode* ClusterNode = HordeNode->FindChildNode(ClusterTag))
201     Вызывает SetConfig(Cluster, ClusterNode->GetContent())
203   Если (const FXmlNode* UBASentryUrlNode = HordeNode->FindChildNode(UBASentryUrlTag))
205     Вызывает SetConfig(SentryUrl, UBASentryUrlNode->GetContent())
209 Возвращает true
```

<a id="sym-990495"></a>

## FUbaHordeConfigParser::ParseConfigFromIniFile

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 212 · function

```
void FUbaHordeConfigParser::ParseConfigFromIniFile()
```

AST · строки 212–261

```
214 Записывает в CurrentSource значение TEXT("INI")
217 Объявляет — TArray<FString> ProviderList;
218 Вызывает GConfig->GetArray(TEXT("UbaController"), GIsBuildMachine ? TEXT("BuildMachineProviders") : TEXT("Providers"), ProviderList, GEngineIni)
221 Объявляет — FString OverrideProviders;
222 Если (FParse::Value(FCommandLine::Get(), TEXT("UBAProviders="), OverrideProviders) && OverrideProviders.ParseIntoArray(ProviderList, TEXT("+")) > 0)
224   Вызывает SetConfig(Provider, ProviderList[0], TEXT("CMD"))
226 Иначе
226   Если (FParse::Param(FCommandLine::Get(), TEXT("UBARelay")))
229     Вызывает SetConfig(Provider, FString(TEXT("Uba.Provider.Horde.Relay")), TEXT("CMD"))
231   Иначе
231     Если (!ProviderList.IsEmpty())
233       Вызывает SetConfig(Provider, ProviderList[0])
235     Иначе
238       Вызывает SetConfig(Provider, FString(TEXT("Uba.Provider.Horde")))
241 Вызывает GetUbaConfigString(*Provider.Value, TEXT("Enabled"), ProviderEnabled)
244 Если (GetUbaConfigString(TEXT("UbaController"), TEXT("Enabled"), ProviderEnabled))
246   Вызывает UE_LOGF(LogUbaHorde, Warning, "Configuration '[UbaController]:Enabled' is deprecated since UE 5.6; Add an enabled Horde provider to '[UbaController]:+Providers' instead")
250 Вызывает GetUbaConfigString(*Provider.Value, TEXT("ServerUrl"), Server)
251 Вызывает GetUbaConfigString(*Provider.Value, TEXT("Token"), Token)
252 Вызывает GetUbaConfigString(*Provider.Value, TEXT("Pool"), Pool)
253 Вызывает GetUbaConfigString(*Provider.Value, TEXT("Cluster"), Cluster)
254 Вызывает GetUbaConfigString(*Provider.Value, TEXT("LocalHost"), Host)
255 Вызывает GetUbaConfigInt(*Provider.Value, TEXT("MaxCores"), MaxCores)
256 Вызывает GetUbaConfigInt(*Provider.Value, TEXT("MaxWorkers"), MaxWorkers)
257 Вызывает GetUbaConfigBool(*Provider.Value, TEXT("AllowWine"), bAllowWine)
258 Вызывает GetUbaConfigString(*Provider.Value, TEXT("ConnectionMode"), ConnectionMode)
259 Вызывает GetUbaConfigString(*Provider.Value, TEXT("Encryption"), Encryption)
260 Вызывает GetUbaConfigString(*Provider.Value, TEXT("SentryUrl"), SentryUrl)
```

<a id="sym-990496"></a>

## FUbaHordeConfigParser::ParseConfigFromCommandline

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 263 · function

```
void FUbaHordeConfigParser::ParseConfigFromCommandline(const TCHAR * CmdLine)
```

AST · строки 263–296

```
265 Записывает в CurrentSource значение TEXT("CMD")
267 Вызывает ParseCmdLineString(CmdLine, TEXT("UBAHorde="), Server)
268 Вызывает ParseCmdLineString(CmdLine, TEXT("UBAHordeToken="), Token)
269 Вызывает ParseCmdLineString(CmdLine, TEXT("UBAHordePool="), Pool)
270 Вызывает ParseCmdLineBoolean(CmdLine, TEXT("UBAHordeAllowWine"), bAllowWine)
271 Вызывает ParseCmdLineInt(CmdLine, TEXT("UBAHordeMaxCores="), MaxCores)
272 Вызывает ParseCmdLineInt(CmdLine, TEXT("UBAHordeMaxWorkers="), MaxWorkers)
273 Вызывает ParseCmdLineString(CmdLine, TEXT("UBAHordeHost="), Host)
274 Вызывает ParseCmdLineString(CmdLine, TEXT("UBAHordeCluster="), Cluster)
275 Вызывает ParseCmdLineString(CmdLine, TEXT("UBAHordeRequirements="), Condition)
276 Вызывает ParseCmdLineString(CmdLine, TEXT("UBAHordeConnectionMode="), ConnectionMode)
277 Вызывает ParseCmdLineString(CmdLine, TEXT("UBAHordeEncryption="), Encryption)
278 Вызывает ParseCmdLineString(CmdLine, TEXT("UBASentryUrl="), SentryUrl)
279 Если (FParse::Param(CmdLine, TEXT("UBADisableHorde")))
281   Записывает в ProviderEnabled.Value значение TEXT("False")
282   Записывает в ProviderEnabled.Source значение CurrentSource
284 Иначе
284   Если (FParse::Param(CmdLine, TEXT("UBAEnableHorde")))
286     Записывает в ProviderEnabled.Value значение TEXT("True")
287     Записывает в ProviderEnabled.Source значение CurrentSource
290 Вызывает ParseCmdLineInt(CmdLine, TEXT("MaxParallelActions="), MaxParallelActions)
291 Если (FParse::Param(CmdLine, TEXT("ExclusiveRemoteShaderCompiling")))
293   Записывает в MaxParallelActions.Value значение 0
294   Записывает в MaxParallelActions.Source значение CurrentSource
```

<a id="sym-990497"></a>

## GetBuildConfigFilePaths

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 299 · function

```
TArray<FString> GetBuildConfigFilePaths()
```

AST · строки 299–345

```
302 Объявляет — const TCHAR* UEFolderName = TEXT("Unreal Engine");
303 Объявляет — const TCHAR* UBTFolderName = TEXT("UnrealBuildTool");
304 Объявляет — const TCHAR* BuildConfigFilename = TEXT("BuildConfiguration.xml");
306 Объявляет — TArray<FString> OutPaths;
309 Если (!FApp::IsEngineInstalled())
312   Вызывает OutPaths.Add(FPaths::Combine(FPaths::EngineDir(), TEXT("Restricted"), TEXT("NotForLicensees"), TEXT("Programs"), UBTFolderName, BuildConfigFilename))
315   Вызывает OutPaths.Add(FPaths::Combine(FPaths::EngineDir(), TEXT("Saved"), UBTFolderName, BuildConfigFilename))
319 Объявляет — const FString ProgramDataFolder = FPlatformProcess::GetApplicationSettingsDir(FPlatformProcess::ApplicationSettingsContext{ FPlatformProcess::ApplicationSettingsContext::Context::ApplicationSpecific, /*bIsEpic:*/ false });
320 Если (!ProgramDataFolder.IsEmpty())
322   Вызывает OutPaths.Add(FPaths::Combine(ProgramDataFolder, UEFolderName, UBTFolderName, BuildConfigFilename))
326 Объявляет — const FString AppDataFolder = FPlatformProcess::GetApplicationSettingsDir(FPlatformProcess::ApplicationSettingsContext{ FPlatformProcess::ApplicationSettingsContext::Context::RoamingUser, /*bIsEpic:*/ false });
327 Если (!AppDataFolder.IsEmpty())
329   Вызывает OutPaths.Add(FPaths::Combine(AppDataFolder, UEFolderName, UBTFolderName, BuildConfigFilename))
333 Если (const TCHAR* LocalAppDataFolder = FPlatformProcess::UserSettingsDir())
335   Вызывает OutPaths.Add(FPaths::Combine(LocalAppDataFolder, UEFolderName, UBTFolderName, BuildConfigFilename))
339 Если (const TCHAR* PersonalFolder = FPlatformProcess::UserDir())
341   Вызывает OutPaths.Add(FPaths::Combine(PersonalFolder, UEFolderName, UBTFolderName, BuildConfigFilename))
344 Возвращает OutPaths
```

<a id="sym-990498"></a>

## IsUbaProviderEnabled

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 347 · function

```
bool IsUbaProviderEnabled(const TCHAR * InEnabledState)
```

AST · строки 347–352

```
349 Объявляет — EUbaHordeEnabledMode HordeEnabledMode = EUbaHordeEnabledMode::Disabled;
350 Вызывает LexFromString(HordeEnabledMode, InEnabledState)
351 Возвращает HordeEnabledMode == EUbaHordeEnabledMode::Enabled || (HordeEnabledMode == EUbaHordeEnabledMode::EnabledForBuildMachineOnly && GIsBuildMachine)
```

<a id="sym-990499"></a>

## FUbaHordeConfig::Initialize

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 360 · function

```
void FUbaHordeConfig::Initialize()
```

AST · строки 360–444

```
362 Объявляет — FUbaHordeConfigParser ConfigParser;
365 Перебор — for (const FString& ConfigFilePath : GetBuildConfigFilePaths())
367   Если (ConfigParser.ParseConfigFromXmlFile(*ConfigFilePath))
369     Вызывает UE_LOGF(LogUbaHorde, Verbose, "Read UBA/Horde settings from %ls", *ConfigFilePath)
374 Вызывает ConfigParser.ParseConfigFromIniFile()
377 Вызывает ConfigParser.ParseConfigFromCommandline(FCommandLine::Get())
380 Вызывает ConfigParser.GetConfig(ConfigParser.Provider, Provider)
381 Записывает в bIsProviderEnabled значение IsUbaProviderEnabled(*ConfigParser.ProviderEnabled.Value)
382 Вызывает ConfigParser.GetConfig(ConfigParser.Pool, HordePool)
383 Вызывает ConfigParser.GetConfig(ConfigParser.Server, HordeServer)
384 Вызывает ConfigParser.GetConfig(ConfigParser.Token, HordeToken)
385 Вызывает ConfigParser.GetConfig(ConfigParser.Condition, HordeCondition)
386 Вызывает ConfigParser.GetConfig(ConfigParser.Cluster, HordeCluster)
387 Вызывает ConfigParser.GetConfig(ConfigParser.Host, HordeHost)
388 Вызывает ConfigParser.GetConfig(ConfigParser.SentryUrl, UbaSentryUrl)
389 Вызывает ConfigParser.GetConfig(ConfigParser.MaxCores, HordeMaxCores)
390 Вызывает ConfigParser.GetConfig(ConfigParser.MaxWorkers, HordeMaxWorkers)
391 Вызывает ConfigParser.GetConfig(ConfigParser.MaxParallelActions, MaxParallelActions)
392 Вызывает ConfigParser.GetConfig(ConfigParser.bAllowWine, bHordeAllowWine)
394 Если (ConfigParser.ConnectionMode.Source)
396   Вызывает LexFromString(HordeConnectionMode, *ConfigParser.ConnectionMode.Value)
398 Если (ConfigParser.Encryption.Source)
400   Вызывает LexFromString(HordeEncryption, *ConfigParser.Encryption.Value)
403 Объявляет — constexpr const TCHAR* kConfigSourceImplied = TEXT("Implied");
406 Если (HordeConnectionMode == EUbaHordeConnectionMode::Relay && HordeEncryption == EUbaHordeEncryption::None)
408   Записывает в HordeEncryption значение EUbaHordeEncryption::AES
409   Записывает в ConfigParser.Encryption.Source значение kConfigSourceImplied
412 Если (bIsProviderEnabled)
414   Объявляет — auto GetConfigValue = [](const TCHAR* InValue) -> const TCHAR* { return InValue && *InValue != TEXT('\0') ? InValue : TEXT("<None>"); };
419   Объявляет — auto GetConfigSource = [](const TCHAR* InSource) -> const TCHAR* { return InSource && *InSource != TEXT('\0') ? InSource : TEXT("Default"); };
424   Вызывает UE_LOGF( LogUbaHorde, Display, "UBA/Horde Configuration [%ls]:" "\n  Server:            %ls (%ls)" "\n  Pool:              %ls (%ls)" "\n  Condition:         %ls (%ls)" "\n  Cluster:           %ls (%ls)" "\n  Host:              %ls (%ls)" "\n  MaxCores:          %d (%ls)" "\n  MaxWorkers:        %d (%ls)" "\n  Allow Wine:        %ls (%ls)" "\n  Mode:              %ls (%ls)" "\n  Encryption:        %ls (%ls)" , *Provider , GetConfigValue(*HordeServer), GetConfigSource(ConfigParser.Server.Source) , GetConfigValue(*GetHordePool()), GetConfigSource(ConfigParser.Pool.Source) , GetConfigValue(*HordeCondition), GetConfigSource(ConfigParser.Condition.Source) , GetConfigValue(*HordeCluster), GetConfigSource(ConfigParser.Cluster.Source) , GetConfigValue(*HordeHost), GetConfigSource(ConfigParser.Host.Source) , HordeMaxCores, GetConfigSource(ConfigParser.MaxCores.Source) , HordeMaxWorkers, GetConfigSource(ConfigParser.MaxWorkers.Source) , bHordeAllowWine ? TEXT("Yes") : TEXT("No"), GetConfigSource(ConfigParser.bAllowWine.Source) , GetConfigValue(LexToString(HordeConnectionMode)), GetConfigSource(ConfigParser.ConnectionMode.Source) , GetConfigValue(LexToString(HordeEncryption)), GetConfigSource(ConfigParser.Encryption.Source) )
440 Иначе
442   Вызывает UE_LOGF(LogUbaHorde, Display, "UBA/Horde Configuration [%ls]: Not Enabled", *Provider)
```

<a id="sym-990500"></a>

## FUbaHordeConfig::Initialize::__anonbb5329d20102

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 415 · function

```
const TCHAR * FUbaHordeConfig::Initialize::__anonbb5329d20102(const TCHAR* InValue)
```

Лямбда AST · строки 415–417

```
414 Захват лямбды — []
416 Возвращает InValue && *InValue != TEXT('\0') ? InValue : TEXT("<None>")
```

<a id="sym-990501"></a>

## FUbaHordeConfig::Initialize::__anonbb5329d20202

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 420 · function

```
const TCHAR * FUbaHordeConfig::Initialize::__anonbb5329d20202(const TCHAR* InSource)
```

Лямбда AST · строки 420–422

```
419 Захват лямбды — []
421 Возвращает InSource && *InSource != TEXT('\0') ? InSource : TEXT("Default")
```

<a id="sym-990502"></a>

## FUbaHordeConfig::IsHordeEnabled

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 446 · function

```
bool FUbaHordeConfig::IsHordeEnabled() const
```

AST · строки 446–449

```
448 Возвращает bIsProviderEnabled
```

<a id="sym-990503"></a>

## FUbaHordeConfig::Get

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 451 · function

```
const FUbaHordeConfig & FUbaHordeConfig::Get()
```

Границы Ctags · строки 451–475

```
453 Объявляет — static FUbaHordeConfig Config;
454 Объявляет — static FRWLock InitializedLock;
455 Объявляет — static bool bInitialized = false;
458 Объявляет — FRWScopeLock LockGuard(InitializedLock, FRWScopeLockType::SLT_ReadOnly);
459 Если (bInitialized)
461   Возвращает Config
466 Объявляет — FRWScopeLock LockGuard(InitializedLock, FRWScopeLockType::SLT_Write);
467 Если (!bInitialized)
469   Вызывает Config.Initialize()
470   Записывает в bInitialized значение true
474 Возвращает Config
```

<a id="sym-990504"></a>

## LexToString

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 477 · function

```
const TCHAR * LexToString(EUbaHordeConnectionMode InConnectionMode)
```

AST · строки 477–486

```
479 Выбор ветви — switch (InConnectionMode)
481   Ветка EUbaHordeConnectionMode::Direct
481     Возвращает TEXT("direct")
482   Ветка EUbaHordeConnectionMode::Tunnel
482     Возвращает TEXT("tunnel")
483   Ветка EUbaHordeConnectionMode::Relay
483     Возвращает TEXT("relay")
485 Возвращает TEXT("")
```

<a id="sym-990505"></a>

## LexFromString

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 488 · function

```
bool LexFromString(EUbaHordeConnectionMode & OutConnectionMode,const TCHAR * InString)
```

AST · строки 488–507

```
490 Если (FCString::Stricmp(InString, TEXT("direct")) == 0)
492   Записывает в OutConnectionMode значение EUbaHordeConnectionMode::Direct
494 Иначе
494   Если (FCString::Stricmp(InString, TEXT("tunnel")) == 0)
496     Записывает в OutConnectionMode значение EUbaHordeConnectionMode::Tunnel
498   Иначе
498     Если (FCString::Stricmp(InString, TEXT("relay")) == 0)
500       Записывает в OutConnectionMode значение EUbaHordeConnectionMode::Relay
502     Иначе
504       Возвращает false
506 Возвращает true
```

<a id="sym-990506"></a>

## LexToString

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 509 · function

```
const TCHAR * LexToString(EUbaHordeEncryption InTransportEncrypted)
```

AST · строки 509–517

```
511 Выбор ветви — switch (InTransportEncrypted)
513   Ветка EUbaHordeEncryption::None
513     Выходит из ближайшего цикла или switch — break;
514   Ветка EUbaHordeEncryption::AES
514     Возвращает TEXT("aes")
516 Возвращает TEXT("")
```

<a id="sym-990507"></a>

## LexFromString

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 519 · function

```
bool LexFromString(EUbaHordeEncryption & OutEncryption,const TCHAR * InString)
```

AST · строки 519–534

```
521 Если (FCString::Stricmp(InString, TEXT("NONE")) == 0)
523   Записывает в OutEncryption значение EUbaHordeEncryption::None
525 Иначе
525   Если (FCString::Stricmp(InString, TEXT("AES")) == 0)
527     Записывает в OutEncryption значение EUbaHordeEncryption::AES
529   Иначе
531     Возвращает false
533 Возвращает true
```

<a id="sym-990508"></a>

## LexToString

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 536 · function

```
const TCHAR * LexToString(EUbaHordeEnabledMode InEnabledMode)
```

AST · строки 536–545

```
538 Выбор ветви — switch (InEnabledMode)
540   Ветка EUbaHordeEnabledMode::Enabled
540     Возвращает TEXT("True")
541   Ветка EUbaHordeEnabledMode::Disabled
541     Возвращает TEXT("False")
542   Ветка EUbaHordeEnabledMode::EnabledForBuildMachineOnly
542     Возвращает TEXT("BuildMachineOnly")
544 Возвращает TEXT("")
```

<a id="sym-990509"></a>

## LexFromString

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeConfig.cpp, строка 547 · function

```
bool LexFromString(EUbaHordeEnabledMode & OutEnabledMode,const TCHAR * InString)
```

AST · строки 547–566

```
549 Если (FCString::Stricmp(InString, TEXT("True")) == 0)
551   Записывает в OutEnabledMode значение EUbaHordeEnabledMode::Enabled
553 Иначе
553   Если (FCString::Stricmp(InString, TEXT("False")) == 0)
555     Записывает в OutEnabledMode значение EUbaHordeEnabledMode::Disabled
557   Иначе
557     Если (FCString::Stricmp(InString, TEXT("BuildMachineOnly")) == 0)
559       Записывает в OutEnabledMode значение EUbaHordeEnabledMode::EnabledForBuildMachineOnly
561     Иначе
563       Возвращает false
565 Возвращает true
```

<a id="sym-990510"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogUbaHorde)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-990511"></a>

## FUbaHordeMetaClient::RefreshHttpClient

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.cpp, строка 15 · function

```
bool FUbaHordeMetaClient::RefreshHttpClient()
```

AST · строки 15–40

```
17 Объявляет — FString ServerUrlConfigSource;
18 Если (FHorde::GetServerUrl(ServerUrl, &ServerUrlConfigSource))
20   Вызывает UE_LOGF(LogUbaHorde, Display, "Getting Horde server URL succeeded [URL: %ls, Source: %ls]", *ServerUrl, *ServerUrlConfigSource)
22 Иначе
24   Вызывает UE_LOGF(LogUbaHorde, Warning, "Getting Horde server URL failed [Source: %ls]", *ServerUrlConfigSource)
25   Возвращает false
29 Записывает в HttpClient значение MakeUnique<FHordeHttpClient>(ServerUrl)
31 Если (!HttpClient->Login(FApp::IsUnattended()))
33   Вызывает UE_LOGF(LogUbaHorde, Warning, "Login to Horde server [URL: %ls, Source: %ls] failed", *ServerUrl, *ServerUrlConfigSource)
34   Возвращает false
37 Вызывает bClientNeedsRefresh.store(false)
39 Возвращает true
```

<a id="sym-990512"></a>

## FUbaHordeMetaClient::BuildHordeRequestJsonBody

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.cpp, строка 42 · function

```
FString FUbaHordeMetaClient::BuildHordeRequestJsonBody(const FString & PoolId,EUbaHordeConnectionMode ConnectionMode,EUbaHordeEncryption Encryption,const TCHAR * ConditionSuffix,bool bExclusiveAccess,bool bAllowWine)
```

AST · строки 42–97

```
45 Объявляет — const TSharedPtr<FJsonObject> RequestJNode = MakeShared<FJsonObject>();
47 Если (!PoolId.IsEmpty() || bExclusiveAccess)
49   Объявляет — const TSharedPtr<FJsonObject> RequirementsJNode = MakeShared<FJsonObject>();
51   Если (!PoolId.IsEmpty())
53     Вызывает RequirementsJNode->SetStringField(TEXT("pool"), PoolId)
56   Объявляет — FString Condition;
57   Ветка препроцессора — #if PLATFORM_WINDOWS
58     Вызывает Condition.Appendf(TEXT("(OSFamily == 'Windows' || WineEnabled == '%s')"), bAllowWine ? TEXT("true") : TEXT("false"))
59     Ветка препроцессора — #elif PLATFORM_MAC
60       Вызывает Condition.Append(TEXT("OSFamily == 'MacOS'"))
61       Ветка препроцессора — #elif PLATFORM_LINUX
62         Вызывает Condition.Append(TEXT("OSFamily == 'Linux'"))
64   Если (ConditionSuffix && *ConditionSuffix != TEXT('\0'))
66     Вызывает Condition.Appendf(TEXT(" %s"), ConditionSuffix)
68   Вызывает RequirementsJNode->SetStringField(TEXT("condition"), Condition)
70   Вызывает RequirementsJNode->SetBoolField(TEXT("exclusive"), bExclusiveAccess)
72   Вызывает RequestJNode->SetObjectField(TEXT("requirements"), RequirementsJNode)
75 Объявляет — const TSharedPtr<FJsonObject> ConnectionJNode = MakeShared<FJsonObject>();
77 Вызывает ConnectionJNode->SetStringField(TEXT("modePreference"), LexToString(ConnectionMode))
78 Если (Encryption != EUbaHordeEncryption::None)
80   Вызывает ConnectionJNode->SetStringField(TEXT("encryption"), LexToString(Encryption))
83 Объявляет — const TSharedPtr<FJsonObject> PortsJNode = MakeShared<FJsonObject>();
85 Вызывает PortsJNode->SetNumberField(TEXT("UbaPort"), (double)FHordeRemoteMachineInfo::UbaPort)
86 Вызывает PortsJNode->SetNumberField(TEXT("UbaProxyPort"), (double)FHordeRemoteMachineInfo::UbaProxyPort)
88 Вызывает ConnectionJNode->SetObjectField(TEXT("ports"), PortsJNode)
90 Вызывает RequestJNode->SetObjectField(TEXT("connection"), ConnectionJNode)
93 Объявляет — FString JsonContent;
94 Объявляет — const TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&JsonContent);
95 Вызывает FJsonSerializer::Serialize(RequestJNode.ToSharedRef(), JsonWriter)
96 Возвращает JsonContent
```

<a id="sym-990513"></a>

## FUbaHordeMetaClient::RequestClusterId

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.cpp, строка 99 · function

```
TSharedPtr<FUbaHordeMetaClient::HordeClusterPromise,ESPMode::ThreadSafe> FUbaHordeMetaClient::RequestClusterId(const FString & HordeRequestJsonBody)
```

AST с фрагментами · строки 99–172

```
101 Объявляет — TSharedPtr<HordeClusterPromise> Promise = MakeShared<HordeClusterPromise, ESPMode::ThreadSafe>();
103 Если (bClientNeedsRefresh)
105   Вызывает RefreshHttpClient()
108 Объявляет — FHttpRequestRef Request = HttpClient->CreateRequest(TEXT("POST"), TEXT("api/v2/compute/_cluster"));
110 Вызывает Request->SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
111 Вызывает Request->SetContentAsString(HordeRequestJsonBody)
112 Вызывает Request->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
114 Вызывает Request->OnProcessRequestComplete().BindLambda( [this, Promise](FHttpRequestPtr /*Request*/, FHttpResponsePtr HttpResponse, bool bConnectedSuccessfully) { FHordeClusterInfo Info; ON_SCOPE_EXIT { Promise->SetValue(MakeTuple(HttpResponse, Info)); }; if (!bConnectedSuccessfully || !HttpResponse.IsValid()) { UE_LOGF(LogUbaHorde, Display, "No response from Horde"); return; } const EHttpServerResponseCodes ResponseCode = (EHttpServerResponseCodes)HttpResponse->GetResponseCode(); const FString ResponseStr = HttpResponse->GetContentAsString(); if (ResponseCode == EHttpServerResponseCodes::ServiceUnavail || ResponseCode == EHttpServerResponseCodes::TooManyRequests) { UE_LOGF(LogUbaHorde, Verbose, "Horde agent request returned with HTTP/%d: %ls", (int32)ResponseCode, *ResponseStr); return; } if (ResponseCode == EHttpServerResponseCodes::Denied) { UE_LOGF(LogUbaHorde, Display, "Token expired, refreshing"); bClientNeedsRefresh.store(true); return; } TSharedPtr<FJsonValue> OutJson; TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(ResponseStr); if (!FJsonSerializer::Deserialize(Reader, OutJson, FJsonSerializer::EFlags::None)) { // Report invalid response body with Display verbosity only, since this should not fail a CIS job UE_LOGF(LogUbaHorde, Display, "Invalid response body for cluster Id resolution (HTTP/%d): %ls", (int32)ResponseCode, *ResponseStr); return; } TSharedPtr<FJsonValue> ClusterIdValue = OutJson->AsObject()->TryGetField(TEXT("clusterId")); if (!ClusterIdValue.Get()) { // Report invalid response body with Display verbosity only, since this should not fail a CIS job UE_LOGF(LogUbaHorde, Display, "Missing \"clusterId\" entry in response body (HTTP/%d): %ls", (int32)ResponseCode, *ResponseStr); return; } // Successfully return resolved cluster ID Info.ClusterId = ClusterIdValue->AsString(); })
169 Вызывает Request->ProcessRequest()
171 Возвращает Promise
```

<a id="sym-990514"></a>

## FUbaHordeMetaClient::RequestClusterId::__anon98fe7bc20102

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.cpp, строка 116 · function

```
FUbaHordeMetaClient::RequestClusterId::__anon98fe7bc20102(FHttpRequestPtr , FHttpResponsePtr HttpResponse, bool bConnectedSuccessfully)
```

Лямбда AST с фрагментами · строки 116–167

```
115 Захват лямбды — [this, Promise]
117 Объявляет — FHordeClusterInfo Info;
119 Операция — ON_SCOPE_EXIT { Promise->SetValue(MakeTuple(HttpResponse, Info)); }
124 Если (!bConnectedSuccessfully || !HttpResponse.IsValid())
126   Вызывает UE_LOGF(LogUbaHorde, Display, "No response from Horde")
127   Завершает вызов без значения
130 Объявляет — const EHttpServerResponseCodes ResponseCode = (EHttpServerResponseCodes)HttpResponse->GetResponseCode();
131 Объявляет — const FString ResponseStr = HttpResponse->GetContentAsString();
133 Если (ResponseCode == EHttpServerResponseCodes::ServiceUnavail || ResponseCode == EHttpServerResponseCodes::TooManyRequests)
136   Вызывает UE_LOGF(LogUbaHorde, Verbose, "Horde agent request returned with HTTP/%d: %ls", (int32)ResponseCode, *ResponseStr)
137   Завершает вызов без значения
140 Если (ResponseCode == EHttpServerResponseCodes::Denied)
142   Вызывает UE_LOGF(LogUbaHorde, Display, "Token expired, refreshing")
143   Вызывает bClientNeedsRefresh.store(true)
144   Завершает вызов без значения
147 Объявляет — TSharedPtr<FJsonValue> OutJson;
148 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(ResponseStr);
150 Если (!FJsonSerializer::Deserialize(Reader, OutJson, FJsonSerializer::EFlags::None))
153   Вызывает UE_LOGF(LogUbaHorde, Display, "Invalid response body for cluster Id resolution (HTTP/%d): %ls", (int32)ResponseCode, *ResponseStr)
154   Завершает вызов без значения
157 Объявляет — TSharedPtr<FJsonValue> ClusterIdValue = OutJson->AsObject()->TryGetField(TEXT("clusterId"));
158 Если (!ClusterIdValue.Get())
161   Вызывает UE_LOGF(LogUbaHorde, Display, "Missing \"clusterId\" entry in response body (HTTP/%d): %ls", (int32)ResponseCode, *ResponseStr)
162   Завершает вызов без значения
166 Записывает в Info.ClusterId значение ClusterIdValue->AsString()
```

<a id="sym-990515"></a>

## FUbaHordeMetaClient::RequestMachine

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.cpp, строка 174 · function

```
TSharedPtr<FUbaHordeMetaClient::HordeMachinePromise,ESPMode::ThreadSafe> FUbaHordeMetaClient::RequestMachine(const FString & HordeRequestJsonBody,const TCHAR * ClusterId)
```

AST с фрагментами · строки 174–374

```
176 Объявляет — TSharedPtr<HordeMachinePromise> Promise = MakeShared<HordeMachinePromise, ESPMode::ThreadSafe>();
178 Если (bClientNeedsRefresh)
180   Вызывает RefreshHttpClient()
183 Объявляет — const FString ResourcePath = FString::Format(TEXT("api/v2/compute/{0}"), { ClusterId != nullptr && *ClusterId != TEXT('\0') ? ClusterId : TEXT("default")});
184 Объявляет — FHttpRequestRef Request = HttpClient->CreateRequest(TEXT("POST"), *ResourcePath);
186 Вызывает Request->SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
187 Вызывает Request->SetContentAsString(HordeRequestJsonBody)
188 Вызывает Request->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
190 Вызывает Request->OnProcessRequestComplete().BindLambda( [this, Promise, ClusterId = FString(ClusterId)](FHttpRequestPtr /*Request*/, FHttpResponsePtr HttpResponse, bool bConnectedSuccessfully) { FHordeRemoteMachineInfo Info; ON_SCOPE_EXIT { Promise->SetValue(MakeTuple(HttpResponse, Info)); }; Info.Ip = TEXT(""); Info.Port = 0xFFFF; Info.bRunsWindowOS = false; FMemory::Memset(Info.Nonce, 0, sizeof(Info.Nonce)); if (!bConnectedSuccessfully || !HttpResponse.IsValid()) { UE_LOGF(LogUbaHorde, Display, "No response from Horde"); return; } const EHttpServerResponseCodes ResponseCode = (EHttpServerResponseCodes)HttpResponse->GetResponseCode(); const FString ResponseStr = HttpResponse->GetContentAsString(); if (ResponseCode == EHttpServerResponseCodes::NotFound || ResponseCode == EHttpServerResponseCodes::ServiceUnavail || ResponseCode == EHttpServerResponseCodes::TooManyRequests) { UE_LOGF(LogUbaHorde, Verbose, "Horde agent request returned with HTTP/%d: %ls", EnumToUnderlyingType(ResponseCode), *ResponseStr); return; } if (ResponseCode == EHttpServerResponseCodes::Denied) { UE_LOGF(LogUbaHorde, Display, "Token expired, refreshing"); bClientNeedsRefresh.store(true); return; } TSharedPtr<FJsonValue> OutJson; TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(ResponseStr); if (!FJsonSerializer::Deserialize(Reader, OutJson, FJsonSerializer::EFlags::None)) { // Report invalid response body with Display verbosity only, since this should not fail a CIS job UE_LOGF(LogUbaHorde, Display, "Invalid response body for remote helper request (HTTP/%d): %ls", (int32)ResponseCode, *ResponseStr); return; } TSharedPtr<FJsonValue> NonceValue = OutJson->AsObject()->TryGetField(TEXT("nonce")); TSharedPtr<FJsonValue> IpValue = OutJson->AsObject()->TryGetField(TEXT("ip")); TSharedPtr<FJsonValue> PortValue = OutJson->AsObject()->TryGetField(TEXT("port")); if (!NonceValue.Get() || !IpValue.Get() || !PortValue.Get()) { // Report invalid response body with Display verbosity only, since this should not fail a CIS job UE_LOGF(LogUbaHorde, Display, "Missing \"nonce\", \"ip\", or \"port\" entry in response body (HTTP/%d): %ls", (int32)ResponseCode, *ResponseStr); return; } // Check for optional port mapping array if (TSharedPtr<FJsonValue> PortsValue = OutJson->AsObject()->TryGetField(TEXT("ports"))) { for (auto Iter = PortsValue->AsObject()->Values.CreateConstIterator(); Iter; ++Iter) { FHordeRemoteMachineInfo::FPortInfo& PortInfo = Info.Ports.Add(FString(Iter.Key())); if (TSharedPtr<FJsonValue> PortInfoPortValue = Iter.Value()->AsObject()->TryGetField(TEXT("port"))) { PortInfo.Port = (uint16)PortInfoPortValue->AsNumber(); } if (TSharedPtr<FJsonValue> PortInfoAgentPortValue = Iter.Value()->AsObject()->TryGetField(TEXT("agentPort"))) { PortInfo.AgentPort = (uint16)PortInfoAgentPortValue->AsNumber(); } } } // Check for connection mode and address - "connectionAddress" field is meaningless without a mode other than the default one if (TSharedPtr<FJsonValue> ConnectionModeValue = OutJson->AsObject()->TryGetField(TEXT("connectionMode"))) { if (LexFromString(Info.ConnectionMode, *ConnectionModeValue->AsString())) { if (TSharedPtr<FJsonValue> ConnectionAddressValue = OutJson->AsObject()->TryGetField(TEXT("connectionAddress"))) { Info.ConnectionAddress = ConnectionAddressValue->AsString(); } } } FString OsFamily(TEXT("UNKNOWN-OS")); uint16 LogicalCores = 0; uint16 PhysicalCores = 0; if (TSharedPtr<FJsonValue> PropertiesValue = OutJson->AsObject()->TryGetField(TEXT("properties"))) { for (const TSharedPtr<FJsonValue>& PropertyEntryValue : PropertiesValue->AsArray()) { checkf(PropertyEntryValue.Get(), TEXT("null pointer in JSON array object of node \"properties\"")); const FString PropertyElementString = PropertyEntryValue->AsString(); if (PropertyElementString.StartsWith(TEXT("OSFamily="))) { OsFamily = *PropertyElementString + 9; if (OsFamily == TEXT("Windows")) { Info.bRunsWindowOS = true; } } if (PropertyElementString.StartsWith(TEXT("LogicalCores="))) { LogicalCores = (uint16)FCString::Atoi(*PropertyElementString + 13); } if (PropertyElementString.StartsWith(TEXT("PhysicalCores="))) { PhysicalCores = (uint16)FCString::Atoi(*PropertyElementString + 14); } } } if (LogicalCores) { Info.LogicalCores = LogicalCores; } else if (PhysicalCores) { Info.LogicalCores = PhysicalCores * 2; } else { Info.LogicalCores = 16; // Wild guess } // Log summary of assigned Horde machine FString NonceString = NonceValue->AsString(); FString IpString = IpValue->AsString(); uint16 PortNumber = (uint16)PortValue->AsNumber(); // Return final response information Info.Ip = IpString; Info.Port = PortNumber; FString::ToHexBlob(NonceString, Info.Nonce, HORDE_NONCE_SIZE); TStringBuilder<512> HordeMachineSummary; HordeMachineSummary.Appendf(TEXT("UBA Horde machine assigned (%s) on '%s' [%s:%u]"), *OsFamily, *ClusterId, *Info.GetConnectionAddress(), (uint32)Info.GetConnectionPort().Port); #if WITH_SSL if (TSharedPtr<FJsonValue> EncryptionValue = OutJson->AsObject()->TryGetField(TEXT("encryption"))) { if (LexFromString(Info.Encryption, *EncryptionValue->AsString())) { if (Info.Encryption == EUbaHordeEncryption::AES) { TSharedPtr<FJsonValue> KeyValue = OutJson->AsObject()->TryGetField(TEXT("key")); FString KeyString = KeyValue ? KeyValue->AsString() : FString(); if (KeyString.IsEmpty()) { HordeMachineSummary << TEXT(" [AES key missing]"); } else if (KeyString.Len() != sizeof(Info.Key) * 2) { HordeMachineSummary << TEXT(" [AES key corrupted]"); } else { FString::ToHexBlob(KeyString, Info.Key, sizeof(Info.Key)); HordeMachineSummary << TEXT(" [AES key received]"); } } } } #endif if (TSharedPtr<FJsonValue> LeaseIdValue = OutJson->AsObject()->TryGetField(TEXT("leaseId"))) { Info.LeaseLink = FString::Format(TEXT("{0}lease/{1}"), { this->ServerUrl, LeaseIdValue->AsString() }); HordeMachineSummary << TEXT(": ") << Info.LeaseLink; } UE_LOGF(LogUbaHorde, Display, "%ls", HordeMachineSummary.ToString()); })
371 Вызывает Request->ProcessRequest()
373 Возвращает Promise
```

<a id="sym-990516"></a>

## FUbaHordeMetaClient::RequestMachine::__anon98fe7bc20202

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.cpp, строка 192 · function

```
FUbaHordeMetaClient::RequestMachine::__anon98fe7bc20202(FHttpRequestPtr , FHttpResponsePtr HttpResponse, bool bConnectedSuccessfully)
```

Лямбда AST с фрагментами · строки 192–369

```
191 Захват лямбды — [this, Promise, ClusterId = FString(ClusterId)]
193 Объявляет — FHordeRemoteMachineInfo Info;
195 Операция — ON_SCOPE_EXIT { Promise->SetValue(MakeTuple(HttpResponse, Info)); }
200 Записывает в Info.Ip значение TEXT("")
201 Записывает в Info.Port значение 0xFFFF
202 Записывает в Info.bRunsWindowOS значение false
203 Вызывает FMemory::Memset(Info.Nonce, 0, sizeof(Info.Nonce))
205 Если (!bConnectedSuccessfully || !HttpResponse.IsValid())
207   Вызывает UE_LOGF(LogUbaHorde, Display, "No response from Horde")
208   Завершает вызов без значения
211 Объявляет — const EHttpServerResponseCodes ResponseCode = (EHttpServerResponseCodes)HttpResponse->GetResponseCode();
212 Объявляет — const FString ResponseStr = HttpResponse->GetContentAsString();
214 Если (ResponseCode == EHttpServerResponseCodes::NotFound || ResponseCode == EHttpServerResponseCodes::ServiceUnavail || ResponseCode == EHttpServerResponseCodes::TooManyRequests)
218   Вызывает UE_LOGF(LogUbaHorde, Verbose, "Horde agent request returned with HTTP/%d: %ls", EnumToUnderlyingType(ResponseCode), *ResponseStr)
219   Завершает вызов без значения
222 Если (ResponseCode == EHttpServerResponseCodes::Denied)
224   Вызывает UE_LOGF(LogUbaHorde, Display, "Token expired, refreshing")
225   Вызывает bClientNeedsRefresh.store(true)
226   Завершает вызов без значения
229 Объявляет — TSharedPtr<FJsonValue> OutJson;
230 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(ResponseStr);
232 Если (!FJsonSerializer::Deserialize(Reader, OutJson, FJsonSerializer::EFlags::None))
235   Вызывает UE_LOGF(LogUbaHorde, Display, "Invalid response body for remote helper request (HTTP/%d): %ls", (int32)ResponseCode, *ResponseStr)
236   Завершает вызов без значения
239 Объявляет — TSharedPtr<FJsonValue> NonceValue = OutJson->AsObject()->TryGetField(TEXT("nonce"));
240 Объявляет — TSharedPtr<FJsonValue> IpValue = OutJson->AsObject()->TryGetField(TEXT("ip"));
241 Объявляет — TSharedPtr<FJsonValue> PortValue = OutJson->AsObject()->TryGetField(TEXT("port"));
243 Если (!NonceValue.Get() || !IpValue.Get() || !PortValue.Get())
246   Вызывает UE_LOGF(LogUbaHorde, Display, "Missing \"nonce\", \"ip\", or \"port\" entry in response body (HTTP/%d): %ls", (int32)ResponseCode, *ResponseStr)
247   Завершает вызов без значения
251 Если (TSharedPtr<FJsonValue> PortsValue = OutJson->AsObject()->TryGetField(TEXT("ports")))
253   Цикл — for (auto Iter = PortsValue->AsObject()->Values.CreateConstIterator(); Iter; ++Iter)
255     Объявляет — FHordeRemoteMachineInfo::FPortInfo& PortInfo = Info.Ports.Add(FString(Iter.Key()));
256     Если (TSharedPtr<FJsonValue> PortInfoPortValue = Iter.Value()->AsObject()->TryGetField(TEXT("port")))
258       Записывает в PortInfo.Port значение (uint16)PortInfoPortValue->AsNumber()
260     Если (TSharedPtr<FJsonValue> PortInfoAgentPortValue = Iter.Value()->AsObject()->TryGetField(TEXT("agentPort")))
262       Записывает в PortInfo.AgentPort значение (uint16)PortInfoAgentPortValue->AsNumber()
268 Если (TSharedPtr<FJsonValue> ConnectionModeValue = OutJson->AsObject()->TryGetField(TEXT("connectionMode")))
270   Если (LexFromString(Info.ConnectionMode, *ConnectionModeValue->AsString()))
272     Если (TSharedPtr<FJsonValue> ConnectionAddressValue = OutJson->AsObject()->TryGetField(TEXT("connectionAddress")))
274       Записывает в Info.ConnectionAddress значение ConnectionAddressValue->AsString()
279 Объявляет — FString OsFamily(TEXT("UNKNOWN-OS"));
281 Объявляет — uint16 LogicalCores = 0;
282 Объявляет — uint16 PhysicalCores = 0;
284 Если (TSharedPtr<FJsonValue> PropertiesValue = OutJson->AsObject()->TryGetField(TEXT("properties")))
286   Перебор — for (const TSharedPtr<FJsonValue>& PropertyEntryValue : PropertiesValue->AsArray())
288     Вызывает checkf(PropertyEntryValue.Get(), TEXT("null pointer in JSON array object of node \"properties\""))
289     Объявляет — const FString PropertyElementString = PropertyEntryValue->AsString();
290     Если (PropertyElementString.StartsWith(TEXT("OSFamily=")))
292       Записывает в OsFamily значение *PropertyElementString + 9
293       Если (OsFamily == TEXT("Windows"))
295         Записывает в Info.bRunsWindowOS значение true
298     Если (PropertyElementString.StartsWith(TEXT("LogicalCores=")))
300       Записывает в LogicalCores значение (uint16)FCString::Atoi(*PropertyElementString + 13)
302     Если (PropertyElementString.StartsWith(TEXT("PhysicalCores=")))
304       Записывает в PhysicalCores значение (uint16)FCString::Atoi(*PropertyElementString + 14)
309 Если (LogicalCores)
311   Записывает в Info.LogicalCores значение LogicalCores
313 Иначе
313   Если (PhysicalCores)
315     Записывает в Info.LogicalCores значение PhysicalCores * 2
317   Иначе
319     Записывает в Info.LogicalCores значение 16
323 Объявляет — FString NonceString = NonceValue->AsString();
324 Объявляет — FString IpString = IpValue->AsString();
325 Объявляет — uint16 PortNumber = (uint16)PortValue->AsNumber();
328 Записывает в Info.Ip значение IpString
329 Записывает в Info.Port значение PortNumber
330 Вызывает FString::ToHexBlob(NonceString, Info.Nonce, HORDE_NONCE_SIZE)
332 Объявляет — TStringBuilder<512> HordeMachineSummary;
333 Вызывает HordeMachineSummary.Appendf(TEXT("UBA Horde machine assigned (%s) on '%s' [%s:%u]"), *OsFamily, *ClusterId, *Info.GetConnectionAddress(), (uint32)Info.GetConnectionPort().Port)
335 Ветка препроцессора — #if WITH_SSL
336   Если (TSharedPtr<FJsonValue> EncryptionValue = OutJson->AsObject()->TryGetField(TEXT("encryption")))
338     Если (LexFromString(Info.Encryption, *EncryptionValue->AsString()))
340       Если (Info.Encryption == EUbaHordeEncryption::AES)
342         Объявляет — TSharedPtr<FJsonValue> KeyValue = OutJson->AsObject()->TryGetField(TEXT("key"));
343         Объявляет — FString KeyString = KeyValue ? KeyValue->AsString() : FString();
344         Если (KeyString.IsEmpty())
346           Операция — HordeMachineSummary << TEXT(" [AES key missing]")
348         Иначе
348           Если (KeyString.Len() != sizeof(Info.Key) * 2)
350             Операция — HordeMachineSummary << TEXT(" [AES key corrupted]")
352           Иначе
354             Вызывает FString::ToHexBlob(KeyString, Info.Key, sizeof(Info.Key))
355             Операция — HordeMachineSummary << TEXT(" [AES key received]")
362 Если (TSharedPtr<FJsonValue> LeaseIdValue = OutJson->AsObject()->TryGetField(TEXT("leaseId")))
364   Записывает в Info.LeaseLink значение FString::Format(TEXT("{0}lease/{1}"), { this->ServerUrl, LeaseIdValue->AsString() })
365   Операция — HordeMachineSummary << TEXT(": ") << Info.LeaseLink
368 Вызывает UE_LOGF(LogUbaHorde, Display, "%ls", HordeMachineSummary.ToString())
```

<a id="sym-990517"></a>

## FUbaHordeMetaClient::RequestCacheServer

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.cpp, строка 376 · function

```
TSharedPtr<FUbaHordeMetaClient::HordeCacheServerPromise,ESPMode::ThreadSafe> FUbaHordeMetaClient::RequestCacheServer(const TCHAR * ClusterId)
```

AST с фрагментами · строки 376–457

```
378 Объявляет — TSharedPtr<HordeCacheServerPromise> Promise = MakeShared<HordeCacheServerPromise, ESPMode::ThreadSafe>();
380 Если (bClientNeedsRefresh)
382   Вызывает RefreshHttpClient()
385 Объявляет — const FString ResourcePath = FString::Format(TEXT("api/v2/compute/{0}/uba-cache"), { ClusterId != nullptr && *ClusterId != TEXT('\0') ? ClusterId : TEXT("default") });
386 Объявляет — FHttpRequestRef Request = HttpClient->CreateRequest(TEXT("POST"), *ResourcePath);
388 Вызывает Request->SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
389 Вызывает Request->SetContentAsString(TEXT("{}"))
390 Вызывает Request->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
392 Вызывает Request->OnProcessRequestComplete().BindLambda( [Promise](FHttpRequestPtr /*Request*/, FHttpResponsePtr HttpResponse, bool bConnectedSuccessfully) { FHordeCacheServerInfo Info; ON_SCOPE_EXIT { Promise->SetValue(MakeTuple(HttpResponse, Info)); }; if (!bConnectedSuccessfully || !HttpResponse.IsValid()) { UE_LOGF(LogUbaHorde, Display, "No response from Horde for cache server request"); return; } const EHttpServerResponseCodes ResponseCode = (EHttpServerResponseCodes)HttpResponse->GetResponseCode(); const FString ResponseStr = HttpResponse->GetContentAsString(); if (ResponseCode == EHttpServerResponseCodes::ServiceUnavail || ResponseCode == EHttpServerResponseCodes::TooManyRequests) { UE_LOGF(LogUbaHorde, Verbose, "Horde cache server request returned with HTTP/%d: %ls", (int32)ResponseCode, *ResponseStr); return; } if (ResponseCode == EHttpServerResponseCodes::Denied) { UE_LOGF(LogUbaHorde, Display, "Token expired during cache server request"); return; } TSharedPtr<FJsonValue> OutJson; TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(ResponseStr); if (!FJsonSerializer::Deserialize(Reader, OutJson, FJsonSerializer::EFlags::None)) { UE_LOGF(LogUbaHorde, Display, "Invalid response body for cache server request (HTTP/%d): %ls", (int32)ResponseCode, *ResponseStr); return; } TSharedPtr<FJsonValue> CacheEndpointValue = OutJson->AsObject()->TryGetField(TEXT("cacheEndpoint")); if (!CacheEndpointValue.Get()) { UE_LOGF(LogUbaHorde, Display, "Missing \"cacheEndpoint\" in cache server response (HTTP/%d): %ls", (int32)ResponseCode, *ResponseStr); return; } Info.CacheEndpoint = CacheEndpointValue->AsString(); if (TSharedPtr<FJsonValue> KeyValue = OutJson->AsObject()->TryGetField(TEXT("cacheSessionKey"))) { Info.CacheSessionKey = KeyValue->AsString(); } if (TSharedPtr<FJsonValue> WriteAccessValue = OutJson->AsObject()->TryGetField(TEXT("writeAccess"))) { Info.bWriteAccess = WriteAccessValue->AsBool(); } UE_LOGF(LogUbaHorde, Display, "Horde cache server assigned: %ls (WriteAccess: %ls)", *Info.CacheEndpoint, Info.bWriteAccess ? TEXT("true") : TEXT("false")); })
454 Вызывает Request->ProcessRequest()
456 Возвращает Promise
```

<a id="sym-990518"></a>

## FUbaHordeMetaClient::RequestCacheServer::__anon98fe7bc20302

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.cpp, строка 394 · function

```
FUbaHordeMetaClient::RequestCacheServer::__anon98fe7bc20302(FHttpRequestPtr , FHttpResponsePtr HttpResponse, bool bConnectedSuccessfully)
```

Лямбда AST с фрагментами · строки 394–452

```
393 Захват лямбды — [Promise]
395 Объявляет — FHordeCacheServerInfo Info;
397 Операция — ON_SCOPE_EXIT { Promise->SetValue(MakeTuple(HttpResponse, Info)); }
402 Если (!bConnectedSuccessfully || !HttpResponse.IsValid())
404   Вызывает UE_LOGF(LogUbaHorde, Display, "No response from Horde for cache server request")
405   Завершает вызов без значения
408 Объявляет — const EHttpServerResponseCodes ResponseCode = (EHttpServerResponseCodes)HttpResponse->GetResponseCode();
409 Объявляет — const FString ResponseStr = HttpResponse->GetContentAsString();
411 Если (ResponseCode == EHttpServerResponseCodes::ServiceUnavail || ResponseCode == EHttpServerResponseCodes::TooManyRequests)
413   Вызывает UE_LOGF(LogUbaHorde, Verbose, "Horde cache server request returned with HTTP/%d: %ls", (int32)ResponseCode, *ResponseStr)
414   Завершает вызов без значения
417 Если (ResponseCode == EHttpServerResponseCodes::Denied)
419   Вызывает UE_LOGF(LogUbaHorde, Display, "Token expired during cache server request")
420   Завершает вызов без значения
423 Объявляет — TSharedPtr<FJsonValue> OutJson;
424 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(ResponseStr);
426 Если (!FJsonSerializer::Deserialize(Reader, OutJson, FJsonSerializer::EFlags::None))
428   Вызывает UE_LOGF(LogUbaHorde, Display, "Invalid response body for cache server request (HTTP/%d): %ls", (int32)ResponseCode, *ResponseStr)
429   Завершает вызов без значения
432 Объявляет — TSharedPtr<FJsonValue> CacheEndpointValue = OutJson->AsObject()->TryGetField(TEXT("cacheEndpoint"));
433 Если (!CacheEndpointValue.Get())
435   Вызывает UE_LOGF(LogUbaHorde, Display, "Missing \"cacheEndpoint\" in cache server response (HTTP/%d): %ls", (int32)ResponseCode, *ResponseStr)
436   Завершает вызов без значения
439 Записывает в Info.CacheEndpoint значение CacheEndpointValue->AsString()
441 Если (TSharedPtr<FJsonValue> KeyValue = OutJson->AsObject()->TryGetField(TEXT("cacheSessionKey")))
443   Записывает в Info.CacheSessionKey значение KeyValue->AsString()
446 Если (TSharedPtr<FJsonValue> WriteAccessValue = OutJson->AsObject()->TryGetField(TEXT("writeAccess")))
448   Записывает в Info.bWriteAccess значение WriteAccessValue->AsBool()
451 Вызывает UE_LOGF(LogUbaHorde, Display, "Horde cache server assigned: %ls (WriteAccess: %ls)", *Info.CacheEndpoint, Info.bWriteAccess ? TEXT("true") : TEXT("false"))
```

<a id="sym-990519"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUbaHorde,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-990520"></a>

## FHordeRemoteMachineInfo::FPortInfo::FPortInfo

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.h, строка 28 · prototype

```
FHordeRemoteMachineInfo::FPortInfo::FPortInfo()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-990521"></a>

## FHordeRemoteMachineInfo::FPortInfo::FPortInfo

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.h, строка 29 · function

```
FHordeRemoteMachineInfo::FPortInfo::FPortInfo(uint16 InPort,uint16 InAgentPort)
```

AST · строки 29–33

```
30 Инициализирует — : Port(InPort) , AgentPort(InAgentPort)
32 Пустое тело функции.
```

<a id="sym-990522"></a>

## FHordeRemoteMachineInfo::GetConnectionAddress

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.h, строка 55 · function

```
const FString & FHordeRemoteMachineInfo::GetConnectionAddress() const
```

Границы Ctags · строки 55–58

```
57 Возвращает ConnectionMode == EUbaHordeConnectionMode::Relay ? ConnectionAddress : Ip
```

<a id="sym-990523"></a>

## FHordeRemoteMachineInfo::GetConnectionPort

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.h, строка 60 · function

```
FPortInfo FHordeRemoteMachineInfo::GetConnectionPort() const
```

AST · строки 60–64

```
62 Объявляет — static const FString HordeComputeIdentifier = TEXT("_horde_compute");
63 Возвращает ConnectionMode == EUbaHordeConnectionMode::Relay ? Ports[HordeComputeIdentifier] : FPortInfo(Port, Port)
```

<a id="sym-990524"></a>

## FUbaHordeMetaClient::FUbaHordeMetaClient

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.h, строка 89 · prototype

```
FUbaHordeMetaClient::FUbaHordeMetaClient()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-990525"></a>

## FUbaHordeMetaClient::RefreshHttpClient

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.h, строка 91 · prototype

```
bool FUbaHordeMetaClient::RefreshHttpClient()
```

[Разбор связанной реализации](symbols-0991.md#sym-990511)

<a id="sym-990526"></a>

## FUbaHordeMetaClient::BuildHordeRequestJsonBody

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.h, строка 93 · prototype

```
FString FUbaHordeMetaClient::BuildHordeRequestJsonBody(const FString & PoolId,EUbaHordeConnectionMode ConnectionMode,EUbaHordeEncryption Encryption,const TCHAR * ConditionSuffix=nullptr,bool bExclusiveAccess=true,bool bAllowWine=true)
```

[Разбор связанной реализации](symbols-0991.md#sym-990512)

<a id="sym-990527"></a>

## FUbaHordeMetaClient::RequestClusterId

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.h, строка 95 · prototype

```
TSharedPtr<HordeClusterPromise,ESPMode::ThreadSafe> FUbaHordeMetaClient::RequestClusterId(const FString & HordeRequestJsonBody)
```

Реализация для этой записи пока не установлена.

<a id="sym-990528"></a>

## FUbaHordeMetaClient::RequestMachine

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.h, строка 105 · prototype

```
TSharedPtr<HordeMachinePromise,ESPMode::ThreadSafe> FUbaHordeMetaClient::RequestMachine(const FString & HordeRequestJsonBody,const TCHAR * ClusterId=nullptr)
```

Комментарий исходника

````
This will make a request to Horde for a remote machine to do work on.
Example of actually getting the FHordeRemoteMachineInfo struct:
```
auto Promise = HordeServer.RequestMachine();
auto Future = Promise->GetFuture();
... // Can to asynchronous work
auto Future.Wait(); // Wait for the response to arrive
FHordeRemoteMachineInfo MachineInfo = Future.Get().Value;
````

<a id="sym-990529"></a>

## FUbaHordeMetaClient::RequestCacheServer

Source/Developer/UbaCoordinatorHorde/Private/UbaHordeMetaClient.h, строка 107 · prototype

```
TSharedPtr<HordeCacheServerPromise,ESPMode::ThreadSafe> FUbaHordeMetaClient::RequestCacheServer(const TCHAR * ClusterId=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-990530"></a>

## FUbaHordeAgentManager::FUbaHordeAgentManager

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeAgentManager.h, строка 17 · prototype

```
FUbaHordeAgentManager::FUbaHordeAgentManager(const FString & InWorkingDir,const FString & BinariesPath)
```

[Разбор связанной реализации](symbols-0991.md#sym-990420)

<a id="sym-990531"></a>

## FUbaHordeAgentManager::~FUbaHordeAgentManager

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeAgentManager.h, строка 18 · prototype

```
FUbaHordeAgentManager::~FUbaHordeAgentManager()
```

[Разбор связанной реализации](symbols-0991.md#sym-990421)

<a id="sym-990532"></a>

## FUbaHordeAgentManager::SetTargetCoreCount

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeAgentManager.h, строка 20 · prototype

```
void FUbaHordeAgentManager::SetTargetCoreCount(uint32 Count)
```

[Разбор связанной реализации](symbols-0991.md#sym-990422)

<a id="sym-990533"></a>

## FUbaHordeAgentManager::SetAddClientCallback

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeAgentManager.h, строка 23 · prototype

```
void FUbaHordeAgentManager::SetAddClientCallback(FAddClientCallback * Callback,void * UserData)
```

[Разбор связанной реализации](symbols-0991.md#sym-990423)

<a id="sym-990534"></a>

## FUbaHordeAgentManager::SetUpdateStatusCallback

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeAgentManager.h, строка 26 · prototype

```
void FUbaHordeAgentManager::SetUpdateStatusCallback(FUpdateStatusCallback * Callback,void * UserData)
```

[Разбор связанной реализации](symbols-0991.md#sym-990424)

<a id="sym-990535"></a>

## FUbaHordeAgentManager::GetAgentCount

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeAgentManager.h, строка 29 · prototype

```
int32 FUbaHordeAgentManager::GetAgentCount() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990425)

Комментарий исходника

```
Returns the number of agents currently handled by this agent manager.
```

<a id="sym-990536"></a>

## FUbaHordeAgentManager::GetActiveCoreCount

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeAgentManager.h, строка 32 · prototype

```
uint32 FUbaHordeAgentManager::GetActiveCoreCount() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990426)

Комментарий исходника

```
Returns the active number of cores allocated across all agents.
```

<a id="sym-990537"></a>

## FUbaHordeAgentManager::RequestCacheServer

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeAgentManager.h, строка 36 · prototype

```
bool FUbaHordeAgentManager::RequestCacheServer(FString & OutCacheEndpoint,FString & OutCacheSessionKey,bool & bOutWriteAccess)
```

[Разбор связанной реализации](symbols-0991.md#sym-990427)

Комментарий исходника

```
Requests a UBA cache server from Horde. Returns true if a cache server was assigned.
OutCacheEndpoint will be in "ip:port" format. OutCacheSessionKey is the AES encryption key.
```

<a id="sym-990538"></a>

## FUbaHordeAgentManager::RequestAgent

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeAgentManager.h, строка 45 · prototype

```
void FUbaHordeAgentManager::RequestAgent()
```

[Разбор связанной реализации](symbols-0991.md#sym-990431)

<a id="sym-990539"></a>

## FUbaHordeAgentManager::ThreadAgent

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeAgentManager.h, строка 46 · prototype

```
void FUbaHordeAgentManager::ThreadAgent(FHordeAgentWrapper & Wrapper)
```

[Разбор связанной реализации](symbols-0991.md#sym-990438)

<a id="sym-990540"></a>

## FUbaHordeAgentManager::UpdateStatus

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeAgentManager.h, строка 47 · prototype

```
void FUbaHordeAgentManager::UpdateStatus(const TCHAR * Status)
```

[Разбор связанной реализации](symbols-0991.md#sym-990439)

<a id="sym-990541"></a>

## FUbaHordeAgentManager::FUbaHordeAgentManager

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeAgentManager.h, строка 81 · prototype

```
FUbaHordeAgentManager::FUbaHordeAgentManager(const FUbaHordeAgentManager &)
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-990542"></a>

## FUbaHordeAgentManager::operator =

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeAgentManager.h, строка 82 · prototype

```
void FUbaHordeAgentManager::operator =(const FUbaHordeAgentManager &)
```

Явное объявление · строки 82–82

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-990543"></a>

## FUbaHordeConfig::GetHordePool

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeConfig.h, строка 84 · prototype

```
const FString & FUbaHordeConfig::GetHordePool() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990482)

Комментарий исходника

```
Returns the active Horde pool depending on override settings and current desktop platform.
```

<a id="sym-990544"></a>

## FUbaHordeConfig::Get

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeConfig.h, строка 87 · prototype

```
const FUbaHordeConfig & FUbaHordeConfig::Get()
```

[Разбор связанной реализации](symbols-0991.md#sym-990503)

Комментарий исходника

```
Returns the global UBA/Horde configuration and initializes it from a list of XML files on the first call.
```

<a id="sym-990545"></a>

## FUbaHordeConfig::IsHordeEnabled

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeConfig.h, строка 110 · prototype

```
bool FUbaHordeConfig::IsHordeEnabled() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990502)

<a id="sym-990546"></a>

## FUbaHordeConfig::Initialize

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeConfig.h, строка 113 · prototype

```
void FUbaHordeConfig::Initialize()
```

[Разбор связанной реализации](symbols-0991.md#sym-990499)

<a id="sym-990547"></a>

## LexToString

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeConfig.h, строка 117 · prototype

```
const TCHAR * LexToString(EUbaHordeConnectionMode InConnectionMode)
```

[Разбор связанной реализации](symbols-0991.md#sym-990504)

<a id="sym-990548"></a>

## LexFromString

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeConfig.h, строка 118 · prototype

```
bool LexFromString(EUbaHordeConnectionMode & OutConnectionMode,const TCHAR * InString)
```

[Разбор связанной реализации](symbols-0991.md#sym-990505)

<a id="sym-990549"></a>

## LexToString

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeConfig.h, строка 120 · prototype

```
const TCHAR * LexToString(EUbaHordeEncryption InEncryption)
```

[Разбор связанной реализации](symbols-0991.md#sym-990506)

<a id="sym-990550"></a>

## LexFromString

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeConfig.h, строка 121 · prototype

```
bool LexFromString(EUbaHordeEncryption & OutEncryption,const TCHAR * InString)
```

[Разбор связанной реализации](symbols-0991.md#sym-990507)

<a id="sym-990551"></a>

## LexToString

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeConfig.h, строка 123 · prototype

```
const TCHAR * LexToString(EUbaHordeEnabledMode InEnabledMode)
```

[Разбор связанной реализации](symbols-0991.md#sym-990508)

<a id="sym-990552"></a>

## LexFromString

Source/Developer/UbaCoordinatorHorde/Public/UbaHordeConfig.h, строка 124 · prototype

```
bool LexFromString(EUbaHordeEnabledMode & OutEnabledMode,const TCHAR * InString)
```

[Разбор связанной реализации](symbols-0991.md#sym-990509)

<a id="sym-990553"></a>

## FUncontrolledChangelist::FUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelist.cpp, строка 13 · function

```
FUncontrolledChangelist::FUncontrolledChangelist()
```

AST · строки 13–16

```
14 Инициализирует — : Guid(FGuid::NewGuid())
15 Пустое тело функции.
```

<a id="sym-990554"></a>

## FUncontrolledChangelist::FUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelist.cpp, строка 18 · function

```
FUncontrolledChangelist::FUncontrolledChangelist(const FGuid & InGuid)
```

AST · строки 18–21

```
19 Инициализирует — : Guid(InGuid)
20 Пустое тело функции.
```

<a id="sym-990555"></a>

## FUncontrolledChangelist::Serialize

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelist.cpp, строка 23 · function

```
void FUncontrolledChangelist::Serialize(TSharedRef<FJsonObject> OutJsonObject) const
```

AST · строки 23–26

```
25 Вызывает OutJsonObject->SetStringField(GUID_NAME, Guid.ToString())
```

<a id="sym-990556"></a>

## FUncontrolledChangelist::Deserialize

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelist.cpp, строка 28 · function

```
bool FUncontrolledChangelist::Deserialize(const TSharedRef<FJsonObject> InJsonValue)
```

AST · строки 28–45

```
30 Объявляет — FString TempStr;
32 Если (!InJsonValue->TryGetStringField(GUID_NAME, TempStr))
34   Вызывает UE_LOGF(LogSourceControl, Error, "Cannot get field %ls.", GUID_NAME)
35   Возвращает false
38 Если (!FGuid::Parse(TempStr, Guid))
40   Вызывает UE_LOGF(LogSourceControl, Error, "Cannot parse Guid %ls.", *TempStr)
41   Возвращает false
44 Возвращает true
```

<a id="sym-990557"></a>

## FUncontrolledChangelistState::FUncontrolledChangelistState

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 21 · function

```
FUncontrolledChangelistState::FUncontrolledChangelistState(const FUncontrolledChangelist & InUncontrolledChangelist)
```

AST · строки 21–24

```
22 Инициализирует — : Changelist(InUncontrolledChangelist)
23 Пустое тело функции.
```

<a id="sym-990558"></a>

## FUncontrolledChangelistState::FUncontrolledChangelistState

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 26 · function

```
FUncontrolledChangelistState::FUncontrolledChangelistState(const FUncontrolledChangelist & InUncontrolledChangelist,const FText & InDescription)
```

AST · строки 26–30

```
27 Инициализирует — : Changelist(InUncontrolledChangelist)
29 Вызывает SetDescription(InDescription)
```

<a id="sym-990559"></a>

## FUncontrolledChangelistState::GetIconName

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 32 · function

```
FName FUncontrolledChangelistState::GetIconName() const
```

Возвращает результат FName с аргументами "SourceControl.UncontrolledChangelist". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает FName("SourceControl.UncontrolledChangelist")
```

<a id="sym-990560"></a>

## FUncontrolledChangelistState::GetSmallIconName

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 37 · function

```
FName FUncontrolledChangelistState::GetSmallIconName() const
```

Возвращает результат FName с аргументами "SourceControl.UncontrolledChangelist_Small". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FName("SourceControl.UncontrolledChangelist_Small")
```

<a id="sym-990561"></a>

## FUncontrolledChangelistState::GetDisplayText

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 42 · function

```
const FText & FUncontrolledChangelistState::GetDisplayText() const
```

Границы Ctags · строки 42–45

```
44 Возвращает Description
```

<a id="sym-990562"></a>

## FUncontrolledChangelistState::GetDescriptionText

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 47 · function

```
const FText & FUncontrolledChangelistState::GetDescriptionText() const
```

Границы Ctags · строки 47–50

```
49 Возвращает Description
```

<a id="sym-990563"></a>

## FUncontrolledChangelistState::GetDisplayTooltip

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 52 · function

```
FText FUncontrolledChangelistState::GetDisplayTooltip() const
```

Возвращает результат LOCTEXT с аргументами "UncontrolledStateTooltip", "Uncontrolled: Locally modified outside of revision control". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает LOCTEXT("UncontrolledStateTooltip", "Uncontrolled: Locally modified outside of revision control")
```

<a id="sym-990564"></a>

## FUncontrolledChangelistState::GetTimeStamp

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 57 · function

```
const FDateTime & FUncontrolledChangelistState::GetTimeStamp() const
```

Границы Ctags · строки 57–60

```
59 Возвращает TimeStamp
```

<a id="sym-990565"></a>

## FUncontrolledChangelistState::GetFilesStates

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 62 · function

```
const TSet<FSourceControlStateRef> & FUncontrolledChangelistState::GetFilesStates() const
```

Границы Ctags · строки 62–65

```
64 Возвращает Files
```

<a id="sym-990566"></a>

## FUncontrolledChangelistState::GetOfflineFiles

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 67 · function

```
const TSet<FString> & FUncontrolledChangelistState::GetOfflineFiles() const
```

Границы Ctags · строки 67–70

```
69 Возвращает OfflineFiles
```

<a id="sym-990567"></a>

## FUncontrolledChangelistState::GetDeletedOfflineFiles

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 72 · function

```
const TSet<FString> & FUncontrolledChangelistState::GetDeletedOfflineFiles() const
```

Границы Ctags · строки 72–75

```
74 Возвращает DeletedOfflineFiles
```

<a id="sym-990568"></a>

## FUncontrolledChangelistState::GetFileCount

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 77 · function

```
int32 FUncontrolledChangelistState::GetFileCount() const
```

AST · строки 77–81

```
80 Возвращает Files.Num() + OfflineFiles.Num()
```

<a id="sym-990569"></a>

## FUncontrolledChangelistState::GetFilenames

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 83 · function

```
TArray<FString> FUncontrolledChangelistState::GetFilenames() const
```

AST · строки 83–92

```
85 Объявляет — TArray<FString> Filenames;
86 Вызывает Filenames.Reserve(GetFileCount())
88 Вызывает Algo::Transform(GetFilesStates(), Filenames, [](const TSharedRef<ISourceControlState>& FileState) { return FileState->GetFilename(); })
89 Вызывает Algo::Transform(GetOfflineFiles(), Filenames, [](const FString& Pathname) { return Pathname; })
91 Возвращает Filenames
```

<a id="sym-990570"></a>

## FUncontrolledChangelistState::GetFilenames::__anon78903eee0102

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 88 · function

```
FUncontrolledChangelistState::GetFilenames::__anon78903eee0102(const TSharedRef<ISourceControlState>& FileState)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — []
88 Возвращает FileState->GetFilename()
```

<a id="sym-990571"></a>

## FUncontrolledChangelistState::GetFilenames::__anon78903eee0202

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 89 · function

```
FUncontrolledChangelistState::GetFilenames::__anon78903eee0202(const FString& Pathname)
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — []
89 Возвращает Pathname
```

<a id="sym-990572"></a>

## FUncontrolledChangelistState::ContainsFilename

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 94 · function

```
bool FUncontrolledChangelistState::ContainsFilename(const FString & PackageFilename) const
```

AST · строки 94–109

```
96 Если (OfflineFiles.Contains(PackageFilename))
98   Возвращает true
101 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
103 Если (FSourceControlStatePtr FileState = SourceControlProvider.GetState(PackageFilename, EStateCacheUsage::Use))
105   Возвращает Files.Contains(FileState.ToSharedRef())
108 Возвращает false
```

<a id="sym-990573"></a>

## FUncontrolledChangelistState::Serialize

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 111 · function

```
void FUncontrolledChangelistState::Serialize(TSharedRef<FJsonObject> OutJsonObject,const TFunction<bool (const FString &)> & FilenameFilter) const
```

AST · строки 111–127

```
113 Объявляет — TArray<TSharedPtr<FJsonValue>> FileValues;
115 Вызывает OutJsonObject->SetStringField(DESCRIPTION_NAME, Description.ToString())
117 Объявляет — auto ApplyFilenameFilter = [&FilenameFilter](const FString& Filename) { return !FilenameFilter || FilenameFilter(Filename); };
122 Вызывает Algo::TransformIf(Files, FileValues, [&ApplyFilenameFilter](const FSourceControlStateRef& File) { return ApplyFilenameFilter(File->GetFilename()); }, [](const FSourceControlStateRef& File) { return MakeShareable(new FJsonValueString(File->GetFilename())); })
123 Вызывает Algo::TransformIf(OfflineFiles, FileValues, ApplyFilenameFilter, [](const FString& OfflineFile) { return MakeShareable(new FJsonValueString(OfflineFile)); })
124 Вызывает Algo::TransformIf(DeletedOfflineFiles, FileValues, ApplyFilenameFilter, [](const FString& DeletedOfflineFile) { return MakeShareable(new FJsonValueString(DeletedOfflineFile)); })
126 Вызывает OutJsonObject->SetArrayField(FILES_NAME, MoveTemp(FileValues))
```

<a id="sym-990574"></a>

## FUncontrolledChangelistState::Serialize::__anon78903eee0302

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 118 · function

```
FUncontrolledChangelistState::Serialize::__anon78903eee0302(const FString& Filename)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [&FilenameFilter]
119 Возвращает !FilenameFilter || FilenameFilter(Filename)
```

<a id="sym-990575"></a>

## FUncontrolledChangelistState::Serialize::__anon78903eee0402

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 122 · function

```
FUncontrolledChangelistState::Serialize::__anon78903eee0402(const FSourceControlStateRef& File)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-990575)

<a id="sym-990576"></a>

## FUncontrolledChangelistState::Serialize::__anon78903eee0502

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 122 · function

```
FUncontrolledChangelistState::Serialize::__anon78903eee0502(const FSourceControlStateRef& File)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-990576)

<a id="sym-990577"></a>

## FUncontrolledChangelistState::Serialize::__anon78903eee0602

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 123 · function

```
FUncontrolledChangelistState::Serialize::__anon78903eee0602(const FString& OfflineFile)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — []
123 Возвращает MakeShareable(new FJsonValueString(OfflineFile))
```

<a id="sym-990578"></a>

## FUncontrolledChangelistState::Serialize::__anon78903eee0702

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 124 · function

```
FUncontrolledChangelistState::Serialize::__anon78903eee0702(const FString& DeletedOfflineFile)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — []
124 Возвращает MakeShareable(new FJsonValueString(DeletedOfflineFile))
```

<a id="sym-990579"></a>

## FUncontrolledChangelistState::Deserialize

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 129 · function

```
bool FUncontrolledChangelistState::Deserialize(const TSharedRef<FJsonObject> InJsonValue)
```

AST · строки 129–158

```
131 Объявляет — const TArray<TSharedPtr<FJsonValue>>* FileValues = nullptr;
132 Объявляет — FString TempString;
134 Если (!InJsonValue->TryGetStringField(DESCRIPTION_NAME, TempString) && !InJsonValue->TryGetStringField(NAME_NAME, TempString))
136   Вызывает UE_LOGF(LogSourceControl, Error, "Cannot get field %ls or %ls.", DESCRIPTION_NAME, NAME_NAME)
137   Возвращает false
140 Вызывает SetDescription(FText::FromString(TempString))
142 Если ((!InJsonValue->TryGetArrayField(FILES_NAME, FileValues)) || (FileValues == nullptr))
144   Вызывает UE_LOGF(LogSourceControl, Error, "Cannot get field %ls.", FILES_NAME)
145   Возвращает false
148 Объявляет — TArray<FString> Filenames;
150 Вызывает Algo::Transform(*FileValues, Filenames, [](const TSharedPtr<FJsonValue>& File) { return File->AsString(); })
155 Вызывает AddFiles(Filenames, ECheckFlags::Modified | ECheckFlags::NotCheckedOut)
157 Возвращает true
```

<a id="sym-990580"></a>

## FUncontrolledChangelistState::Deserialize::__anon78903eee0802

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 151 · function

```
FUncontrolledChangelistState::Deserialize::__anon78903eee0802(const TSharedPtr<FJsonValue>& File)
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — []
152 Возвращает File->AsString()
```

<a id="sym-990581"></a>

## FUncontrolledChangelistState::AddFiles

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 160 · function

```
bool FUncontrolledChangelistState::AddFiles(const TArray<FString> & InFilenames,const ECheckFlags InCheckFlags)
```

AST · строки 160–232

```
162 Объявляет — TArray<FSourceControlStateRef> FileStates;
163 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
164 Объявляет — IFileManager& FileManager = IFileManager::Get();
165 Объявляет — bool bCheckStatus = (InCheckFlags & ECheckFlags::Modified) != ECheckFlags::None;
166 Объявляет — bool bCheckCheckout = (InCheckFlags & ECheckFlags::NotCheckedOut) != ECheckFlags::None;
167 Объявляет — bool bOutChanged = false;
169 Если (InFilenames.IsEmpty())
171   Возвращает bOutChanged
175 Если (!SourceControlProvider.IsAvailable())
177   Объявляет — int32 OldSize = OfflineFiles.Num();
178   Объявляет — int32 OldDeletedSize = DeletedOfflineFiles.Num();
180   Перебор — for (const FString& Filename : SourceControlHelpers::AbsoluteFilenames(InFilenames))
182     Если (FileManager.FileExists(*Filename))
184       Вызывает OfflineFiles.Add(Filename)
186     Иначе
189       Вызывает DeletedOfflineFiles.Add(Filename)
193   Возвращает (OldSize != OfflineFiles.Num()) || (OldDeletedSize != DeletedOfflineFiles.Num())
196 Если (bCheckStatus)
198   Объявляет — auto UpdateStatusOperation = ISourceControlOperation::Create<FUpdateStatus>();
199   Вызывает UpdateStatusOperation->SetUpdateModifiedState(true)
200   Вызывает UpdateStatusOperation->SetUpdateModifiedStateToLocalRevision(true)
201   Вызывает UpdateStatusOperation->SetQuiet(true)
202   Вызывает UpdateStatusOperation->SetForceUpdate(true)
203   Вызывает SourceControlProvider.Execute(UpdateStatusOperation, InFilenames)
206 Объявляет — const bool GetStateSucceeded = SourceControlProvider.GetState(InFilenames, FileStates, EStateCacheUsage::Use) == ECommandResult::Succeeded;
208 Если (GetStateSucceeded && (!FileStates.IsEmpty()))
210   Перебор — for (FSourceControlStateRef FileState : FileStates)
212     Объявляет — const bool bIsSourceControlled = (!FileState->IsUnknown()) && FileState->IsSourceControlled();
213     Объявляет — const bool bFileExists = FileManager.FileExists(*FileState->GetFilename());
215     Объявляет — const bool bIsUncontrolled = (!bIsSourceControlled) && bFileExists;
217     Объявляет — const bool bIsDeleted = bIsSourceControlled && (!bFileExists) && (!FileState->IsDeleted());
218     Объявляет — const bool bIsModified = FileState->IsModified() && (!FileState->IsDeleted());
220     Объявляет — const bool bIsCheckoutCompliant = (!bCheckCheckout) || (!FileState->IsCheckedOut());
221     Объявляет — const bool bIsStatusCompliant = (!bCheckStatus) || bIsModified || bIsUncontrolled || bIsDeleted;
223     Если (bIsCheckoutCompliant && bIsStatusCompliant)
225       Вызывает Files.Add(FileState)
226       Записывает в bOutChanged значение true
231 Возвращает bOutChanged
```

<a id="sym-990582"></a>

## FUncontrolledChangelistState::RemoveFiles

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 234 · function

```
bool FUncontrolledChangelistState::RemoveFiles(const TArray<FSourceControlStateRef> & InFileStates)
```

AST · строки 234–244

```
236 Объявляет — bool bOutChanged = false;
238 Перебор — for (const FSourceControlStateRef& FileState : InFileStates)
240   Обновляет bOutChanged операцией |= с (Files.Remove(FileState) > 0)
243 Возвращает bOutChanged
```

<a id="sym-990583"></a>

## FUncontrolledChangelistState::RemoveFiles

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 246 · function

```
bool FUncontrolledChangelistState::RemoveFiles(const TArray<FString> & InFilenames)
```

AST · строки 246–263

```
248 Объявляет — bool bOutChanged = false;
250 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
252 Перебор — for (const FString& Filename : SourceControlHelpers::AbsoluteFilenames(InFilenames))
254   Обновляет bOutChanged операцией |= с (OfflineFiles.Remove(Filename) > 0)
256   Если (FSourceControlStatePtr FileState = SourceControlProvider.GetState(Filename, EStateCacheUsage::Use))
258     Обновляет bOutChanged операцией |= с (Files.Remove(FileState.ToSharedRef()) > 0)
262 Возвращает bOutChanged
```

<a id="sym-990584"></a>

## FUncontrolledChangelistState::UpdateStatus

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 265 · function

```
bool FUncontrolledChangelistState::UpdateStatus()
```

AST · строки 265–295

```
267 Объявляет — TArray<FString> FilesToUpdate;
268 Объявляет — bool bOutChanged = false;
269 Объявляет — const int32 InitialFileNumber = Files.Num();
270 Объявляет — const int32 InitialOfflineFileNumber = OfflineFiles.Num();
271 Объявляет — const int32 InitialDeletedOfflineFiles = DeletedOfflineFiles.Num();
273 Вызывает Algo::Transform(Files, FilesToUpdate, [](const FSourceControlStateRef& State) { return State->GetFilename(); })
274 Вызывает Algo::Copy(OfflineFiles, FilesToUpdate)
275 Вызывает Algo::Copy(DeletedOfflineFiles, FilesToUpdate)
277 Вызывает Files.Empty()
278 Вызывает OfflineFiles.Empty()
279 Вызывает DeletedOfflineFiles.Empty()
281 Если (FilesToUpdate.Num() == 0)
283   Возвращает bOutChanged
286 Обновляет bOutChanged операцией |= с AddFiles(FilesToUpdate, ECheckFlags::All)
288 Объявляет — const bool bFileNumberChanged = InitialFileNumber == Files.Num();
289 Объявляет — const bool bOfflineFileNumberChanged = InitialOfflineFileNumber == OfflineFiles.Num();
290 Объявляет — const bool bDeletedOfflineFileNumberChanged = InitialDeletedOfflineFiles == DeletedOfflineFiles.Num();
292 Обновляет bOutChanged операцией |= с bFileNumberChanged || bOfflineFileNumberChanged || bDeletedOfflineFileNumberChanged
294 Возвращает bOutChanged
```

<a id="sym-990585"></a>

## FUncontrolledChangelistState::UpdateStatus::__anon78903eee0902

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 273 · function

```
FUncontrolledChangelistState::UpdateStatus::__anon78903eee0902(const FSourceControlStateRef& State)
```

Лямбда AST · строки 273–273

```
273 Захват лямбды — []
273 Возвращает State->GetFilename()
```

<a id="sym-990586"></a>

## FUncontrolledChangelistState::RemoveDuplicates

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 297 · function

```
void FUncontrolledChangelistState::RemoveDuplicates(TSet<FString> & InOutAddedAssets)
```

AST · строки 297–315

```
299 Перебор — for (const FSourceControlStateRef& FileState : Files)
301   Объявляет — const FString& Filename = FileState->GetFilename();
303   Вызывает InOutAddedAssets.Remove(Filename)
306 Перебор — for (const FString& OfflineFile : OfflineFiles)
308   Вызывает InOutAddedAssets.Remove(OfflineFile)
311 Перебор — for (const FString& DeletedOfflineFile : DeletedOfflineFiles)
313   Вызывает InOutAddedAssets.Remove(DeletedOfflineFile)
```

<a id="sym-990587"></a>

## FUncontrolledChangelistState::SetDescription

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 317 · function

```
void FUncontrolledChangelistState::SetDescription(const FText & InDescription)
```

AST · строки 317–325

```
319 Записывает в Description значение InDescription
321 Если (Description.EqualToCaseIgnored(FText::FromString(TEXT("default"))))
323   Записывает в Description значение FText::Format(LOCTEXT("Default_Override", "{0} (Uncontrolled Changelist)"), Description)
```

<a id="sym-990588"></a>

## FUncontrolledChangelistState::ContainsFiles

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistState.cpp, строка 328 · function

```
bool FUncontrolledChangelistState::ContainsFiles() const
```

AST · строки 328–332

```
331 Возвращает !Files.IsEmpty() || !OfflineFiles.IsEmpty()
```

<a id="sym-990589"></a>

## FUncontrolledChangelistsDiscoverAssetsTask::FUncontrolledChangelistsDiscoverAssetsTask

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 37 · function

```
FUncontrolledChangelistsDiscoverAssetsTask::FUncontrolledChangelistsDiscoverAssetsTask(FUncontrolledChangelistsModule * InOwner,FARFilter InAssetFilter)
```

AST · строки 37–40

```
38 Инициализирует — : Owner(InOwner) , AssetFilter(MoveTemp(InAssetFilter))
40 Пустое тело функции.
```

<a id="sym-990590"></a>

## FUncontrolledChangelistsDiscoverAssetsTask::~FUncontrolledChangelistsDiscoverAssetsTask

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 41 · function

```
FUncontrolledChangelistsDiscoverAssetsTask::~FUncontrolledChangelistsDiscoverAssetsTask()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-990591"></a>

## FUncontrolledChangelistsDiscoverAssetsTask::GetStatId

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 43 · function

```
TStatId FUncontrolledChangelistsDiscoverAssetsTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FUncontrolledChangelistsDiscoverAssetsTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FUncontrolledChangelistsDiscoverAssetsTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-990592"></a>

## FUncontrolledChangelistsDiscoverAssetsTask::DoWork

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 48 · prototype

```
void FUncontrolledChangelistsDiscoverAssetsTask::DoWork()
```

[Разбор связанной реализации](symbols-0991.md#sym-990594)

<a id="sym-990593"></a>

## FUncontrolledChangelistsDiscoverAssetsTask::GetAddedAssetsCache

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 49 · function

```
const TSet<FString> & FUncontrolledChangelistsDiscoverAssetsTask::GetAddedAssetsCache() const
```

Границы Ctags · строки 49–49

```
49 Возвращает AddedAssetsCache
```

<a id="sym-990594"></a>

## FUncontrolledChangelistsDiscoverAssetsTask::DoWork

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 57 · function

```
void FUncontrolledChangelistsDiscoverAssetsTask::DoWork()
```

AST · строки 57–86

```
59 Объявляет — double StartTime = FPlatformTime::Seconds();
60 Вызывает UE_LOGF(LogSourceControl, Log, "Uncontrolled asset discovery started...")
62 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
64 Объявляет — TArray<FAssetData> Assets;
65 Если (AssetFilter.IsEmpty())
67   Объявляет — const bool bIncludeOnlyOnDiskAssets = true;
68   Вызывает AssetRegistry.GetAllAssets(Assets, bIncludeOnlyOnDiskAssets)
70 Иначе
72   Записывает в AssetFilter.bIncludeOnlyOnDiskAssets значение true
73   Вызывает AssetRegistry.GetAssets(AssetFilter, Assets)
76 Перебор — for (const FAssetData& AssetData : Assets)
78   Если (Owner->IsStopAssetDiscoveryRequested())
80     Выходит из ближайшего цикла или switch — break;
82   Вызывает Owner->OnAssetAddedInternal(AssetData, AddedAssetsCache, true)
85 Вызывает UE_LOGF(LogSourceControl, Log, "Uncontrolled asset discovery finished in %ls seconds (Found %d uncontrolled assets)", *FString::SanitizeFloat(FPlatformTime::Seconds() - StartTime), AddedAssetsCache.Num())
85 Операция — ;
```

<a id="sym-990595"></a>

## FUncontrolledChangelistsModule::FUncontrolledChangelistsModule

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 88 · prototype

```
FUncontrolledChangelistsModule::FUncontrolledChangelistsModule()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-990596"></a>

## FUncontrolledChangelistsModule::~FUncontrolledChangelistsModule

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 89 · prototype

```
FUncontrolledChangelistsModule::~FUncontrolledChangelistsModule()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-990597"></a>

## FUncontrolledChangelistsModule::StartupModule

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 91 · function

```
void FUncontrolledChangelistsModule::StartupModule()
```

AST · строки 91–104

```
93 Записывает в bIsEnabled значение USourceControlPreferences::AreUncontrolledChangelistsEnabled()
95 Объявляет — const bool bIsEnabledThisFrame = IsEnabled();
96 Записывает в bWasEnabledLastFrame значение bIsEnabledThisFrame
98 Если (bIsEnabledThisFrame)
100   Вызывает OnEnabled()
103 Записывает в OnEndFrameDelegateHandle значение FCoreDelegates::OnEndFrame.AddRaw(this, &FUncontrolledChangelistsModule::OnEndFrame)
```

<a id="sym-990598"></a>

## FUncontrolledChangelistsModule::ShutdownModule

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 106 · function

```
void FUncontrolledChangelistsModule::ShutdownModule()
```

AST · строки 106–114

```
108 Вызывает checkf(!DiscoverAssetsTask, TEXT("The discover assets task should be cleaned up when OnEnginePreExit is called at the latest"))
110 Вызывает FCoreDelegates::OnEndFrame.Remove(OnEndFrameDelegateHandle)
111 Вызывает OnEndFrameDelegateHandle.Reset()
113 Вызывает OnDisabled()
```

<a id="sym-990599"></a>

## FUncontrolledChangelistsModule::OnEnabled

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 116 · function

```
void FUncontrolledChangelistsModule::OnEnabled()
```

AST · строки 116–144

```
119 Вызывает GetDefaultUncontrolledChangelistState()
121 Вызывает LoadState()
123 Записывает в OnObjectPreSavedDelegateHandle значение FCoreUObjectDelegates::OnObjectPreSave.AddRaw(this, &FUncontrolledChangelistsModule::OnObjectPreSaved)
124 Записывает в OnCustomProjectsChangedDelegateHandle значение ISourceControlModule::Get().OnCustomProjectsChanged().AddRaw(this, &FUncontrolledChangelistsModule::RequestReloadState)
127 Записывает в InitialScanEvent значение MakeShared<FInitialScanEvent>()
129 Вызывает UAssetManager::CallOrRegister_OnCompletedInitialScan(FSimpleMulticastDelegate::FDelegate::CreateLambda([this, WeakScanEvent = InitialScanEvent->AsWeak()]() { // Weak here allows us to check if module as been shutdown before using [this] if(!WeakScanEvent.IsValid()) { return; } InitialScanEvent.Reset(); StartAssetDiscovery(); OnEnginePreExitDelegateHandle = FCoreDelegates::OnEnginePreExit.AddRaw(this, &FUncontrolledChangelistsModule::StopAssetDiscovery); IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked(); OnAssetAddedDelegateHandle = AssetRegistry.OnAssetAdded().AddRaw(this, &FUncontrolledChangelistsModule::OnAssetAdded); }))
```

<a id="sym-990600"></a>

## FUncontrolledChangelistsModule::OnEnabled::__anone68a99260102

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 130 · function

```
FUncontrolledChangelistsModule::OnEnabled::__anone68a99260102()
```

Лямбда AST · строки 130–143

```
129 Захват лямбды — [this, WeakScanEvent = InitialScanEvent->AsWeak()]
132 Если (!WeakScanEvent.IsValid())
134   Завершает вызов без значения
136 Вызывает InitialScanEvent.Reset()
138 Вызывает StartAssetDiscovery()
139 Записывает в OnEnginePreExitDelegateHandle значение FCoreDelegates::OnEnginePreExit.AddRaw(this, &FUncontrolledChangelistsModule::StopAssetDiscovery)
141 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
142 Записывает в OnAssetAddedDelegateHandle значение AssetRegistry.OnAssetAdded().AddRaw(this, &FUncontrolledChangelistsModule::OnAssetAdded)
```

<a id="sym-990601"></a>

## FUncontrolledChangelistsModule::OnDisabled

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 146 · function

```
void FUncontrolledChangelistsModule::OnDisabled()
```

AST · строки 146–182

```
149 Вызывает InitialScanEvent.Reset()
151 Вызывает StopAssetDiscovery()
153 Если (bIsStateDirty)
155   Вызывает SaveState()
156   Вызывает check(!bIsStateDirty)
160 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
162   Вызывает AssetRegistry->OnAssetAdded().Remove(OnAssetAddedDelegateHandle)
164 Вызывает OnAssetAddedDelegateHandle.Reset()
166 Вызывает FCoreUObjectDelegates::OnObjectPreSave.Remove(OnObjectPreSavedDelegateHandle)
167 Вызывает OnObjectPreSavedDelegateHandle.Reset()
169 Если (ISourceControlModule* SourceControl = ISourceControlModule::GetPtr())
171   Вызывает SourceControl->OnCustomProjectsChanged().Remove(OnCustomProjectsChangedDelegateHandle)
173 Вызывает OnCustomProjectsChangedDelegateHandle.Reset()
175 Вызывает FCoreDelegates::OnEnginePreExit.Remove(OnEnginePreExitDelegateHandle)
176 Вызывает OnEnginePreExitDelegateHandle.Reset()
178 Записывает в bPendingReloadState значение false
179 Вызывает LoadedCustomProjects.Reset()
180 Вызывает AddedAssetsCache.Reset()
181 Вызывает UncontrolledChangelistsStateCache.Reset()
```

<a id="sym-990602"></a>

## FUncontrolledChangelistsModule::IsEnabled

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 184 · function

```
bool FUncontrolledChangelistsModule::IsEnabled() const
```

AST · строки 184–187

```
186 Возвращает bIsEnabled && ISourceControlModule::Get().GetProvider().UsesUncontrolledChangelists()
```

<a id="sym-990603"></a>

## FUncontrolledChangelistsModule::GetChangelistStates

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 189 · function

```
TArray<FUncontrolledChangelistStateRef> FUncontrolledChangelistsModule::GetChangelistStates() const
```

AST · строки 189–199

```
191 Объявляет — TArray<FUncontrolledChangelistStateRef> UncontrolledChangelistStates;
193 Если (IsEnabled())
195   Вызывает Algo::Transform(UncontrolledChangelistsStateCache, UncontrolledChangelistStates, [](const auto& Pair) { return Pair.Value; })
198 Возвращает UncontrolledChangelistStates
```

<a id="sym-990604"></a>

## FUncontrolledChangelistsModule::GetChangelistStates::__anone68a99260202

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 195 · function

```
FUncontrolledChangelistsModule::GetChangelistStates::__anone68a99260202(const auto& Pair)
```

Лямбда AST · строки 195–195

```
195 Захват лямбды — []
195 Возвращает Pair.Value
```

<a id="sym-990605"></a>

## FUncontrolledChangelistsModule::GetChangelistState

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 201 · function

```
FUncontrolledChangelistStatePtr FUncontrolledChangelistsModule::GetChangelistState(const FUncontrolledChangelist & InUncontrolledChangelist) const
```

AST · строки 201–214

```
203 Если (!IsEnabled())
205   Возвращает nullptr
208 Если (const FUncontrolledChangelistStateRef* UncontrolledChangelistState = UncontrolledChangelistsStateCache.Find(InUncontrolledChangelist))
210   Возвращает *UncontrolledChangelistState
213 Возвращает nullptr
```

<a id="sym-990606"></a>

## FUncontrolledChangelistsModule::GetDefaultChangelistState

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 216 · function

```
FUncontrolledChangelistStatePtr FUncontrolledChangelistsModule::GetDefaultChangelistState() const
```

AST · строки 216–219

```
218 Возвращает GetChangelistState(FUncontrolledChangelist(FUncontrolledChangelist::DEFAULT_UNCONTROLLED_CHANGELIST_GUID))
```

<a id="sym-990607"></a>

## FUncontrolledChangelistsModule::HandleChangelistStateModified

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 221 · function

```
void FUncontrolledChangelistsModule::HandleChangelistStateModified()
```

Передаёт управление OnStateChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 221–224

```
223 Вызывает OnStateChanged()
```

<a id="sym-990608"></a>

## FUncontrolledChangelistsModule::OnMakeWritable

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 226 · function

```
bool FUncontrolledChangelistsModule::OnMakeWritable(const FString & InFilename)
```

AST · строки 226–235

```
228 Если (!IsEnabled())
230   Возвращает false
233 Вызывает AddedAssetsCache.Add(FPaths::ConvertRelativePathToFull(InFilename))
234 Возвращает true
```

<a id="sym-990609"></a>

## FUncontrolledChangelistsModule::OnNewFilesAdded

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 237 · function

```
bool FUncontrolledChangelistsModule::OnNewFilesAdded(const TArray<FString> & InFilenames)
```

Возвращает результат AddToUncontrolledChangelist с аргументами InFilenames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает AddToUncontrolledChangelist(InFilenames)
```

<a id="sym-990610"></a>

## FUncontrolledChangelistsModule::OnSaveWritable

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 242 · function

```
bool FUncontrolledChangelistsModule::OnSaveWritable(const FString & InFilename)
```

Возвращает результат AddToUncontrolledChangelist с аргументами { InFilename }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает AddToUncontrolledChangelist({ InFilename })
```

<a id="sym-990611"></a>

## FUncontrolledChangelistsModule::OnDeleteWritable

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 247 · function

```
bool FUncontrolledChangelistsModule::OnDeleteWritable(const FString & InFilename)
```

Возвращает результат AddToUncontrolledChangelist с аргументами { InFilename }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает AddToUncontrolledChangelist({ InFilename })
```

<a id="sym-990612"></a>

## FUncontrolledChangelistsModule::AddToUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 252 · function

```
bool FUncontrolledChangelistsModule::AddToUncontrolledChangelist(const TArray<FString> & InFilenames)
```

AST · строки 252–294

```
254 Если (!IsEnabled())
256   Возвращает false
259 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUncontrolledChangelistsModule::AddToUncontrolledChangelist)
261 Объявляет — TArray<FString> FullPaths;
262 Вызывает FullPaths.Reserve(InFilenames.Num())
263 Вызывает Algo::Transform(InFilenames, FullPaths, [](const FString& Filename) { return FPaths::ConvertRelativePathToFull(Filename); })
265 Если (HasCustomProjectFilter())
267   Вызывает FullPaths.RemoveAll([this](const FString& Filename) { return !DoesFilePassCustomProjectFilter(Filename); })
274 Перебор — for (const FString& FullPath : FullPaths)
276   Вызывает AddedAssetsCache.Remove(FullPath)
280 Объявляет — TMap<FUncontrolledChangelist, TArray<FString>> UncontrolledChangelistToFullPaths;
281 Вызывает GroupFilesByUncontrolledChangelist(MoveTemp(FullPaths), UncontrolledChangelistToFullPaths)
283 Объявляет — bool bAreAllFilesAdded = true;
285 Перебор — for (const TTuple<FUncontrolledChangelist, TArray<FString>>& Pair : UncontrolledChangelistToFullPaths)
287   Объявляет — const FUncontrolledChangelist& UncontrolledChangelist = Pair.Key;
288   Объявляет — const TArray<FString>& UncontrolledChangelistFilenames = Pair.Value;
290   Обновляет bAreAllFilesAdded операцией &= с AddFilesToUncontrolledChangelist(UncontrolledChangelist, UncontrolledChangelistFilenames, FUncontrolledChangelistState::ECheckFlags::NotCheckedOut)
293 Возвращает bAreAllFilesAdded
```

<a id="sym-990613"></a>

## FUncontrolledChangelistsModule::AddToUncontrolledChangelist::__anone68a99260302

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 263 · function

```
FUncontrolledChangelistsModule::AddToUncontrolledChangelist::__anone68a99260302(const FString& Filename)
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — []
263 Возвращает FPaths::ConvertRelativePathToFull(Filename)
```

<a id="sym-990614"></a>

## FUncontrolledChangelistsModule::AddToUncontrolledChangelist::__anone68a99260402

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 268 · function

```
FUncontrolledChangelistsModule::AddToUncontrolledChangelist::__anone68a99260402(const FString& Filename)
```

Лямбда AST · строки 268–270

```
267 Захват лямбды — [this]
269 Возвращает !DoesFilePassCustomProjectFilter(Filename)
```

<a id="sym-990615"></a>

## FUncontrolledChangelistsModule::RemoveFromUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 296 · function

```
bool FUncontrolledChangelistsModule::RemoveFromUncontrolledChangelist(const TArray<FString> & InFilenames)
```

AST · строки 296–338

```
298 Если (!IsEnabled())
300   Возвращает false
303 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUncontrolledChangelistsModule::RemoveFromUncontrolledChangelist)
305 Объявляет — TArray<FString> FullPaths;
306 Вызывает FullPaths.Reserve(InFilenames.Num())
307 Вызывает Algo::Transform(InFilenames, FullPaths, [](const FString& Filename) { return FPaths::ConvertRelativePathToFull(Filename); })
309 Если (HasCustomProjectFilter())
311   Вызывает FullPaths.RemoveAll([this](const FString& Filename) { return !DoesFilePassCustomProjectFilter(Filename); })
318 Перебор — for (const FString& FullPath : FullPaths)
320   Вызывает AddedAssetsCache.Remove(FullPath)
324 Объявляет — TMap<FUncontrolledChangelist, TArray<FString>> UncontrolledChangelistToFullPaths;
325 Вызывает GroupFilesByUncontrolledChangelist(MoveTemp(FullPaths), UncontrolledChangelistToFullPaths)
327 Объявляет — bool bAreAnyFilesRemoved = false;
329 Перебор — for (const TTuple<FUncontrolledChangelist, TArray<FString>>& Pair : UncontrolledChangelistToFullPaths)
331   Объявляет — const FUncontrolledChangelist& UncontrolledChangelist = Pair.Key;
332   Объявляет — const TArray<FString>& UncontrolledChangelistFilenames = Pair.Value;
334   Обновляет bAreAnyFilesRemoved операцией |= с RemoveFilesFromUncontrolledChangelist(UncontrolledChangelist, UncontrolledChangelistFilenames)
337 Возвращает bAreAnyFilesRemoved
```

<a id="sym-990616"></a>

## FUncontrolledChangelistsModule::RemoveFromUncontrolledChangelist::__anone68a99260502

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 307 · function

```
FUncontrolledChangelistsModule::RemoveFromUncontrolledChangelist::__anone68a99260502(const FString& Filename)
```

Лямбда AST · строки 307–307

```
307 Захват лямбды — []
307 Возвращает FPaths::ConvertRelativePathToFull(Filename)
```

<a id="sym-990617"></a>

## FUncontrolledChangelistsModule::RemoveFromUncontrolledChangelist::__anone68a99260602

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 312 · function

```
FUncontrolledChangelistsModule::RemoveFromUncontrolledChangelist::__anone68a99260602(const FString& Filename)
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — [this]
313 Возвращает !DoesFilePassCustomProjectFilter(Filename)
```

<a id="sym-990618"></a>

## FUncontrolledChangelistsModule::GroupFilesByUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 340 · function

```
void FUncontrolledChangelistsModule::GroupFilesByUncontrolledChangelist(TArray<FString> && InFilenames,TMap<FUncontrolledChangelist,TArray<FString>> & OutUncontrolledChangelistToFilenames) const
```

AST · строки 340–368

```
342 Перебор — for (const TTuple<FUncontrolledChangelist, TSharedRef<FUncontrolledChangelistState>>& Pair : UncontrolledChangelistsStateCache)
344   Объявляет — const FUncontrolledChangelist& UncontrolledChangelist = Pair.Key;
345   Объявляет — const FUncontrolledChangelistStateRef& UncontrolledChangelistState = Pair.Value;
347   Объявляет — TArray<FString>& UncontrolledChangelistFilenames = OutUncontrolledChangelistToFilenames.FindOrAdd(UncontrolledChangelist);
349   Перебор — for (const FString& Filename : InFilenames)
351     Если (UncontrolledChangelistState->ContainsFilename(Filename))
353       Вызывает UncontrolledChangelistFilenames.Add(Filename)
357   Перебор — for (const FString& Filename : UncontrolledChangelistFilenames)
359     Вызывает InFilenames.Remove(Filename)
363 Объявляет — TArray<FString>& DefaultUncontrolledChangelistFilenames = OutUncontrolledChangelistToFilenames.FindOrAdd(FUncontrolledChangelist{ FUncontrolledChangelist::DEFAULT_UNCONTROLLED_CHANGELIST_GUID });
364 Перебор — for (const FString& Filename : InFilenames)
366   Вызывает DefaultUncontrolledChangelistFilenames.Add(Filename)
```

<a id="sym-990619"></a>

## FUncontrolledChangelistsModule::UpdateStatus

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 370 · function

```
void FUncontrolledChangelistsModule::UpdateStatus()
```

AST · строки 370–389

```
372 Объявляет — bool bHasStateChanged = false;
374 Если (!IsEnabled())
376   Завершает вызов без значения
379 Перебор — for (FUncontrolledChangelistsStateCache::ElementType& Pair : UncontrolledChangelistsStateCache)
381   Объявляет — FUncontrolledChangelistsStateCache::ValueType& UncontrolledChangelistState = Pair.Value;
382   Обновляет bHasStateChanged операцией |= с UncontrolledChangelistState->UpdateStatus()
385 Если (bHasStateChanged)
387   Вызывает OnStateChanged()
```

<a id="sym-990620"></a>

## FUncontrolledChangelistsModule::GetReconcileStatus

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 391 · function

```
FText FUncontrolledChangelistsModule::GetReconcileStatus() const
```

AST · строки 391–404

```
393 Если (InitialScanEvent.IsValid())
395   Возвращает LOCTEXT("WaitForAssetRegistryStatus", "Waiting for Asset Registry initial scan...")
398 Если (DiscoverAssetsTask && !DiscoverAssetsTask->IsDone())
400   Возвращает LOCTEXT("ProcessingAssetsStatus", "Processing assets...")
403 Возвращает FText::Format(LOCTEXT("ReconcileStatus", "Assets to check for reconcile: {0}"), FText::AsNumber(AddedAssetsCache.Num()))
```

<a id="sym-990621"></a>

## FUncontrolledChangelistsModule::OnReconcileAssets

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 406 · function

```
bool FUncontrolledChangelistsModule::OnReconcileAssets()
```

AST · строки 406–440

```
408 Объявляет — FScopedSlowTask Scope(0, LOCTEXT("ProcessingAssetsProgress", "Processing assets"));
409 Объявляет — const bool bShowCancelButton = false;
410 Объявляет — const bool bAllowInPIE = false;
411 Вызывает Scope.MakeDialogDelayed(1.0f, bShowCancelButton, bAllowInPIE)
413 Если (DiscoverAssetsTask)
415   Цикл с условием — while (!DiscoverAssetsTask->WaitCompletionWithTimeout(0.016f))
417     Вызывает Scope.EnterProgressFrame(0.f)
420   Вызывает AddedAssetsCache.Append(DiscoverAssetsTask->GetTask().GetAddedAssetsCache())
421   Вызывает DiscoverAssetsTask.Reset()
424 Если ((!IsEnabled()) || AddedAssetsCache.IsEmpty())
426   Возвращает false
429 Вызывает Scope.EnterProgressFrame(0.f, LOCTEXT("ReconcileAssetsProgress", "Reconciling assets"))
431 Вызывает CleanAssetsCaches()
433 Объявляет — bool bHasStateChanged = AddFilesToUncontrolledChangelist( FUncontrolledChangelist{ FUncontrolledChangelist::DEFAULT_UNCONTROLLED_CHANGELIST_GUID }, AddedAssetsCache.Array(), FUncontrolledChangelistState::ECheckFlags::All);
437 Вызывает AddedAssetsCache.Empty()
439 Возвращает bHasStateChanged
```

<a id="sym-990622"></a>

## FUncontrolledChangelistsModule::OnAssetAdded

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 442 · function

```
void FUncontrolledChangelistsModule::OnAssetAdded(const FAssetData & AssetData)
```

AST · строки 442–450

```
444 Если (!IsEnabled())
446   Завершает вызов без значения
449 Вызывает OnAssetAddedInternal(AssetData, AddedAssetsCache, false)
```

<a id="sym-990623"></a>

## FUncontrolledChangelistsModule::OnAssetAddedInternal

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 452 · function

```
void FUncontrolledChangelistsModule::OnAssetAddedInternal(const FAssetData & AssetData,TSet<FString> & InAddedAssetsCache,bool bInDiscoveryTask)
```

AST · строки 452–503

```
454 Если (AssetData.HasAnyPackageFlags(PKG_Cooked))
456   Завершает вызов без значения
459 Объявляет — FPackagePath PackagePath;
460 Если (!FPackagePath::TryFromPackageName(AssetData.PackageName, PackagePath))
462   Завершает вызов без значения
466 Если (!bInDiscoveryTask)
468   Если (FPackageName::IsTempPackage(PackagePath.GetPackageName()))
470     Завершает вызов без значения
473   Если (!FPackageName::DoesPackageExist(PackagePath, &PackagePath))
475     Завершает вызов без значения
479 Объявляет — const FString LocalFullPath(PackagePath.GetLocalFullPath());
481 Если (LocalFullPath.IsEmpty())
483   Завершает вызов без значения
486 Объявляет — FString Fullpath = FPaths::ConvertRelativePathToFull(LocalFullPath);
488 Если (Fullpath.IsEmpty())
490   Завершает вызов без значения
494 Если (!bInDiscoveryTask && !DoesFilePassCustomProjectFilter(Fullpath))
496   Завершает вызов без значения
499 Если (ISourceControlModule::Get().GetProvider().UsesLocalReadOnlyState() && !IFileManager::Get().IsReadOnly(*Fullpath))
501   Вызывает InAddedAssetsCache.Add(MoveTemp(Fullpath))
```

<a id="sym-990624"></a>

## ExecuteRevertOperation

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 505 · function

```
bool ExecuteRevertOperation(const TArray<FString> & InFilenames)
```

AST · строки 505–571

```
507 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
508 Объявляет — ISourceControlProvider& SourceControlProvider = SourceControlModule.GetProvider();
509 Объявляет — TArray<FSourceControlStateRef> UpdatedFilestates;
511 Объявляет — auto BuildFileString = [](const TArray<FString>& Files) -> FString { TStringBuilder<2048> Builder; Builder.Join(Files, TEXT(", ")); return Builder.ToString(); };
518 Если (SourceControlProvider.GetState(InFilenames, UpdatedFilestates, EStateCacheUsage::ForceUpdate) != ECommandResult::Succeeded)
520   Вызывает UE_LOGF(LogSourceControl, Error, "Failed to update the revision control files states for %ls.", *BuildFileString(InFilenames))
521   Возвращает false
524 Объявляет — TArray<FString> FilesToDelete;
525 Объявляет — TArray<FString> FilesToRevert;
527 Перебор — for (const FSourceControlStateRef& Filestate : UpdatedFilestates)
529   Если (Filestate->IsSourceControlled())
531     Вызывает FilesToRevert.Add(Filestate->GetFilename())
533   Иначе
535     Вызывает FilesToDelete.Add(Filestate->GetFilename())
539 Если (!FilesToRevert.IsEmpty())
541   Объявляет — TSharedRef<FSync> ForceSyncOperation = ISourceControlOperation::Create<FSync>();
542   Вызывает ForceSyncOperation->SetForce(true)
543   Вызывает ForceSyncOperation->SetLastSyncedFlag(true)
545   Если (SourceControlProvider.Execute(ForceSyncOperation, FilesToRevert) != ECommandResult::Succeeded)
547     Вызывает UE_LOGF(LogSourceControl, Error, "Failed to sync the following files to a previous version: %ls.", *BuildFileString(FilesToRevert))
548     Возвращает false
552 Объявляет — IFileManager& FileManager = IFileManager::Get();
553 Объявляет — bool bSuccess = true;
555 Перебор — for (const FString& FileToDelete : FilesToDelete)
557   Объявляет — const bool bRequireExists = true;
558   Объявляет — const bool bEvenReadOnly = false;
559   Объявляет — const bool bQuiet = false;
561   Если (!FileManager.Delete(*FileToDelete, bRequireExists, bEvenReadOnly, bQuiet))
563     Вызывает UE_LOGF(LogSourceControl, Error, "Failed to delete %ls.", *FileToDelete)
564     Записывает в bSuccess значение false
568 Вызывает SourceControlModule.GetOnFilesDeleted().Broadcast(FilesToDelete)
570 Возвращает bSuccess
```

<a id="sym-990625"></a>

## ExecuteRevertOperation::__anone68a99260702

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 512 · function

```
FString ExecuteRevertOperation::__anone68a99260702(const TArray<FString>& Files)
```

Лямбда AST · строки 512–516

```
511 Захват лямбды — []
513 Объявляет — TStringBuilder<2048> Builder;
514 Вызывает Builder.Join(Files, TEXT(", "))
515 Возвращает Builder.ToString()
```

<a id="sym-990626"></a>

## FUncontrolledChangelistsModule::OnRevert

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 573 · function

```
bool FUncontrolledChangelistsModule::OnRevert(const TArray<FString> & InFilenames)
```

AST · строки 573–587

```
575 Объявляет — bool bSuccess = false;
577 Если (!IsEnabled() || InFilenames.IsEmpty())
579   Возвращает true
582 Записывает в bSuccess значение SourceControlHelpers::ApplyOperationAndReloadPackages(InFilenames, ExecuteRevertOperation)
584 Вызывает UpdateStatus()
586 Возвращает bSuccess
```

<a id="sym-990627"></a>

## FUncontrolledChangelistsModule::OnObjectPreSaved

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 589 · function

```
void FUncontrolledChangelistsModule::OnObjectPreSaved(UObject * InObject,FObjectPreSaveContext InPreSaveContext)
```

AST · строки 589–616

```
591 Если (!IsEnabled())
593   Завершает вызов без значения
597 Если (!InObject || !InObject->IsAsset())
599   Завершает вызов без значения
603 Если (InPreSaveContext.IsProceduralSave() || InPreSaveContext.IsFromAutoSave())
605   Завершает вызов без значения
608 Объявляет — FString Fullpath = FPaths::ConvertRelativePathToFull(InPreSaveContext.GetTargetFilename());
610 Если (Fullpath.IsEmpty())
612   Завершает вызов без значения
615 Вызывает AddedAssetsCache.Add(MoveTemp(Fullpath))
```

<a id="sym-990628"></a>

## FUncontrolledChangelistsModule::MoveFilesToUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 618 · function

```
void FUncontrolledChangelistsModule::MoveFilesToUncontrolledChangelist(const TArray<FSourceControlStateRef> & InControlledFileStates,const TArray<FSourceControlStateRef> & InUncontrolledFileStates,const FUncontrolledChangelist & InUncontrolledChangelist)
```

AST · строки 618–663

```
620 Объявляет — bool bHasStateChanged = false;
622 Если (!IsEnabled())
624   Завершает вызов без значения
627 Объявляет — FUncontrolledChangelistsStateCache::ValueType* ChangelistState = UncontrolledChangelistsStateCache.Find(InUncontrolledChangelist);
629 Если (ChangelistState == nullptr)
631   Завершает вызов без значения
634 Объявляет — TArray<FString> Filenames;
635 Если (InControlledFileStates.Num() > 0)
637   Вызывает Algo::Transform(InControlledFileStates, Filenames, [](const FSourceControlStateRef& State) { return State->GetFilename(); })
639   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
640   Объявляет — TSharedRef<FRevert, ESPMode::ThreadSafe> RevertOperation = ISourceControlOperation::Create<FRevert>();
643   Вызывает RevertOperation->SetSoftRevert(true)
644   Вызывает SourceControlProvider.Execute(RevertOperation, Filenames)
648 Перебор — for (const auto& Pair : UncontrolledChangelistsStateCache)
650   Объявляет — const FUncontrolledChangelistStateRef& UncontrolledChangelistState = Pair.Value;
651   Вызывает UncontrolledChangelistState->RemoveFiles(InUncontrolledFileStates)
654 Вызывает Algo::Transform(InUncontrolledFileStates, Filenames, [](const FSourceControlStateRef& State) { return State->GetFilename(); })
657 Записывает в bHasStateChanged значение (*ChangelistState)->AddFiles(Filenames, FUncontrolledChangelistState::ECheckFlags::None)
659 Если (bHasStateChanged)
661   Вызывает OnStateChanged()
```

<a id="sym-990629"></a>

## FUncontrolledChangelistsModule::MoveFilesToUncontrolledChangelist::__anone68a99260802

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 637 · function

```
FUncontrolledChangelistsModule::MoveFilesToUncontrolledChangelist::__anone68a99260802(const FSourceControlStateRef& State)
```

Лямбда AST · строки 637–637

```
637 Захват лямбды — []
637 Возвращает State->GetFilename()
```

<a id="sym-990630"></a>

## FUncontrolledChangelistsModule::MoveFilesToUncontrolledChangelist::__anone68a99260902

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 654 · function

```
FUncontrolledChangelistsModule::MoveFilesToUncontrolledChangelist::__anone68a99260902(const FSourceControlStateRef& State)
```

Лямбда AST · строки 654–654

```
654 Захват лямбды — []
654 Возвращает State->GetFilename()
```

<a id="sym-990631"></a>

## FUncontrolledChangelistsModule::MoveFilesToUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 665 · function

```
void FUncontrolledChangelistsModule::MoveFilesToUncontrolledChangelist(const TArray<FString> & InControlledFiles,const FUncontrolledChangelist & InUncontrolledChangelist)
```

AST · строки 665–700

```
667 Объявляет — bool bHasStateChanged = false;
669 Если (!IsEnabled())
671   Завершает вызов без значения
674 Объявляет — FUncontrolledChangelistsStateCache::ValueType* ChangelistState = UncontrolledChangelistsStateCache.Find(InUncontrolledChangelist);
676 Если (ChangelistState == nullptr)
678   Завершает вызов без значения
681 Объявляет — const TArray<FString>& Filenames = InControlledFiles;
683 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
684 Объявляет — TSharedRef<FRevert, ESPMode::ThreadSafe> RevertOperation = ISourceControlOperation::Create<FRevert>();
687 Вызывает RevertOperation->SetSoftRevert(true)
688 Вызывает SourceControlProvider.Execute(RevertOperation, Filenames)
691 Записывает в bHasStateChanged значение RemoveFromUncontrolledChangelist(Filenames)
694 Обновляет bHasStateChanged операцией |= с (*ChangelistState)->AddFiles(Filenames, FUncontrolledChangelistState::ECheckFlags::None)
696 Если (bHasStateChanged)
698   Вызывает OnStateChanged()
```

<a id="sym-990632"></a>

## FUncontrolledChangelistsModule::MoveFilesToControlledChangelist

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 702 · function

```
void FUncontrolledChangelistsModule::MoveFilesToControlledChangelist(const TArray<FSourceControlStateRef> & InUncontrolledFileStates,const FSourceControlChangelistPtr & InChangelist,TFunctionRef<bool (const TArray<FSourceControlStateRef> &)> InOpenConflictDialog)
```

AST · строки 702–713

```
704 Если (!IsEnabled())
706   Завершает вызов без значения
709 Объявляет — TArray<FString> UncontrolledFilenames;
711 Вызывает Algo::Transform(InUncontrolledFileStates, UncontrolledFilenames, [](const FSourceControlStateRef& State) { return State->GetFilename(); })
712 Вызывает MoveFilesToControlledChangelist(UncontrolledFilenames, InChangelist, InOpenConflictDialog)
```

<a id="sym-990633"></a>

## FUncontrolledChangelistsModule::MoveFilesToControlledChangelist::__anone68a99260a02

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 711 · function

```
FUncontrolledChangelistsModule::MoveFilesToControlledChangelist::__anone68a99260a02(const FSourceControlStateRef& State)
```

Лямбда AST · строки 711–711

```
711 Захват лямбды — []
711 Возвращает State->GetFilename()
```

<a id="sym-990634"></a>

## FUncontrolledChangelistsModule::MoveFilesToControlledChangelist

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 715 · function

```
void FUncontrolledChangelistsModule::MoveFilesToControlledChangelist(const TArray<FString> & InUncontrolledFiles,const FSourceControlChangelistPtr & InChangelist,TFunctionRef<bool (const TArray<FSourceControlStateRef> &)> InOpenConflictDialog)
```

AST · строки 715–785

```
717 Если (!IsEnabled())
719   Завершает вызов без значения
722 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
723 Объявляет — TArray<FSourceControlStateRef> UpdatedFilestates;
726 Вызывает SourceControlProvider.GetState(InUncontrolledFiles, UpdatedFilestates, EStateCacheUsage::ForceUpdate)
728 Объявляет — TArray<FSourceControlStateRef> FilesConflicts;
729 Объявляет — TArray<FString> FilesToAdd;
730 Объявляет — TArray<FString> FilesToCheckout;
731 Объявляет — TArray<FString> FilesToDelete;
734 Перебор — for (const FSourceControlStateRef& Filestate : UpdatedFilestates)
736   Объявляет — const FString& Filename = Filestate->GetFilename();
738   Если (!Filestate->IsSourceControlled())
740     Вызывает FilesToAdd.Add(Filename)
742   Иначе
742     Если (!IFileManager::Get().FileExists(*Filename))
744       Вызывает FilesToDelete.Add(Filename)
746     Иначе
746       Если (Filestate->CanCheckout())
748         Вызывает FilesToCheckout.Add(Filename)
750       Иначе
752         Вызывает FilesConflicts.Add(Filestate)
753         Вызывает FilesToCheckout.Add(Filename)
757 Объявляет — bool bCanProceed = true;
760 Если (!FilesConflicts.IsEmpty())
762   Записывает в bCanProceed значение InOpenConflictDialog(FilesConflicts)
765 Если (bCanProceed)
767   Если (!FilesToCheckout.IsEmpty())
769     Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FCheckOut>(), InChangelist, FilesToCheckout)
772   Если (!FilesToAdd.IsEmpty())
774     Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), InChangelist, FilesToAdd)
777   Если (!FilesToDelete.IsEmpty())
779     Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FDelete>(), InChangelist, FilesToDelete)
783   Вызывает UpdateStatus()
```

<a id="sym-990635"></a>

## FUncontrolledChangelistsModule::CreateUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 787 · function

```
TOptional<FUncontrolledChangelist> FUncontrolledChangelistsModule::CreateUncontrolledChangelist(const FText & InDescription,const TOptional<FUncontrolledChangelist> & InUncontrolledChangelist)
```

AST · строки 787–816

```
789 Если (!IsEnabled())
791   Возвращает TOptional<FUncontrolledChangelist>()
794 Если (InUncontrolledChangelist)
796   Если (InUncontrolledChangelist->IsDefault())
798     Вызывает UE_LOGF(LogSourceControl, Error, "Cannot use CreateUncontrolledChangelist with the Default Uncontrolled Changelist.")
799     Возвращает TOptional<FUncontrolledChangelist>()
802   Если (FUncontrolledChangelistStateRef* UncontrolledChangelistState = UncontrolledChangelistsStateCache.Find(*InUncontrolledChangelist))
804     Вызывает (*UncontrolledChangelistState)->SetDescription(InDescription)
805     Возвращает *InUncontrolledChangelist
810 Объявляет — FUncontrolledChangelist NewUncontrolledChangelist = InUncontrolledChangelist ? *InUncontrolledChangelist : FUncontrolledChangelist();
811 Вызывает UncontrolledChangelistsStateCache.Emplace(NewUncontrolledChangelist, MakeShared<FUncontrolledChangelistState>(NewUncontrolledChangelist, InDescription))
813 Вызывает OnStateChanged()
815 Возвращает NewUncontrolledChangelist
```

<a id="sym-990636"></a>

## FUncontrolledChangelistsModule::EditUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 818 · function

```
void FUncontrolledChangelistsModule::EditUncontrolledChangelist(const FUncontrolledChangelist & InUncontrolledChangelist,const FText & InNewDescription)
```

AST · строки 818–842

```
820 Если (!IsEnabled())
822   Завершает вызов без значения
825 Если (InUncontrolledChangelist.IsDefault())
827   Вызывает UE_LOGF(LogSourceControl, Error, "Cannot edit Default Uncontrolled Changelist.")
828   Завершает вызов без значения
831 Объявляет — FUncontrolledChangelistStateRef* UncontrolledChangelistState = UncontrolledChangelistsStateCache.Find(InUncontrolledChangelist);
833 Если (UncontrolledChangelistState == nullptr)
835   Вызывает UE_LOGF(LogSourceControl, Error, "Cannot find Uncontrolled Changelist %ls in cache.", *InUncontrolledChangelist.ToString())
836   Завершает вызов без значения
839 Вызывает (*UncontrolledChangelistState)->SetDescription(InNewDescription)
841 Вызывает OnStateChanged()
```

<a id="sym-990637"></a>

## FUncontrolledChangelistsModule::DeleteUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 844 · function

```
void FUncontrolledChangelistsModule::DeleteUncontrolledChangelist(const FUncontrolledChangelist & InUncontrolledChangelist)
```

AST · строки 844–877

```
846 Если (!IsEnabled())
848   Завершает вызов без значения
851 Если (InUncontrolledChangelist.IsDefault())
853   Вызывает UE_LOGF(LogSourceControl, Error, "Cannot delete Default Uncontrolled Changelist.")
854   Завершает вызов без значения
857 Объявляет — FUncontrolledChangelistStateRef* UncontrolledChangelistState = UncontrolledChangelistsStateCache.Find(InUncontrolledChangelist);
859 Если (UncontrolledChangelistState == nullptr)
861   Вызывает UE_LOGF(LogSourceControl, Error, "Cannot find Uncontrolled Changelist %ls in cache.", *InUncontrolledChangelist.ToString())
862   Завершает вызов без значения
865 Если ((*UncontrolledChangelistState)->ContainsFiles())
867   Вызывает UE_LOGF(LogSourceControl, Error, "Cannot delete Uncontrolled Changelist %ls while it contains files.", *InUncontrolledChangelist.ToString())
868   Завершает вызов без значения
872 Вызывает GetDefaultUncontrolledChangelistState()->AddFiles((*UncontrolledChangelistState)->GetDeletedOfflineFiles().Array(), FUncontrolledChangelistState::ECheckFlags::None)
874 Вызывает UncontrolledChangelistsStateCache.Remove(InUncontrolledChangelist)
876 Вызывает OnStateChanged()
```

<a id="sym-990638"></a>

## FUncontrolledChangelistsModule::OnStateChanged

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 879 · function

```
void FUncontrolledChangelistsModule::OnStateChanged()
```

Выполняет присваивание bIsStateDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 879–882

```
881 Записывает в bIsStateDirty значение true
```

<a id="sym-990639"></a>

## FUncontrolledChangelistsModule::OnEndFrame

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 884 · function

```
void FUncontrolledChangelistsModule::OnEndFrame()
```

AST · строки 884–930

```
886 Объявляет — bool bStateChanged = false;
888 Если (!IsEngineExitRequested())
890   Если (const bool bIsEnabledThisFrame = IsEnabled(); bIsEnabledThisFrame != bWasEnabledLastFrame)
893     Если (bWasEnabledLastFrame)
895       Вызывает OnDisabled()
897     Иначе
899       Вызывает OnEnabled()
901     Записывает в bWasEnabledLastFrame значение bIsEnabledThisFrame
902     Записывает в bStateChanged значение true
905   Если (bPendingReloadState)
907     Вызывает ReloadState()
908     Вызывает check(!bPendingReloadState)
909     Записывает в bStateChanged значение true
913 Если (DiscoverAssetsTask && DiscoverAssetsTask->IsDone())
915   Вызывает AddedAssetsCache.Append(DiscoverAssetsTask->GetTask().GetAddedAssetsCache())
916   Вызывает DiscoverAssetsTask.Reset()
919 Если (bIsStateDirty)
921   Записывает в bStateChanged значение true
922   Вызывает SaveState()
923   Вызывает check(!bIsStateDirty)
926 Если (bStateChanged)
928   Вызывает OnUncontrolledChangelistModuleChanged.Broadcast()
```

<a id="sym-990640"></a>

## FUncontrolledChangelistsModule::StartAssetDiscovery

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 932 · function

```
void FUncontrolledChangelistsModule::StartAssetDiscovery()
```

AST · строки 932–966

```
934 Вызывает checkf(!DiscoverAssetsTask, TEXT("StartAssetDiscovery while another task was still running! Call StopAssetDiscovery first!"))
935 Вызывает checkf(!InitialScanEvent, TEXT("StartAssetDiscovery called while the asset registry scan was still happening!"))
937 Объявляет — FARFilter AssetFilter;
938 Если (HasCustomProjectFilter())
940   Вызывает checkf(LoadedCustomProjects.Num() > 0, TEXT("HasCustomProjectFilter logic is incompatible with StartAssetDiscovery!"))
942   Объявляет — FNameBuilder ProjectContentPackagePath;
943   Перебор — for (const FSourceControlProjectInfo& Project : LoadedCustomProjects)
945     Перебор — for (const FString& ProjectContentDirectory : Project.ContentDirectories)
947       Если (FPackageName::TryConvertFilenameToLongPackageName(ProjectContentDirectory, ProjectContentPackagePath))
949         Вызывает AssetFilter.PackagePaths.Add(FName(ProjectContentPackagePath))
953   Записывает в AssetFilter.bRecursivePaths значение true
957   Если (AssetFilter.PackagePaths.IsEmpty())
959     Вызывает UE_LOGF(LogSourceControl, Log, "Uncontrolled asset discovery was skipped due to having no custom project content paths")
960     Завершает вызов без значения
964 Записывает в DiscoverAssetsTask значение MakePimpl<FAsyncTask<FUncontrolledChangelistsDiscoverAssetsTask>>(this, MoveTemp(AssetFilter))
965 Вызывает DiscoverAssetsTask->StartBackgroundTask()
```

<a id="sym-990641"></a>

## FUncontrolledChangelistsModule::StopAssetDiscovery

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 968 · function

```
void FUncontrolledChangelistsModule::StopAssetDiscovery()
```

AST · строки 968–990

```
970 Если (DiscoverAssetsTask.IsValid())
972   Если (DiscoverAssetsTask->Cancel())
974     Вызывает UE_LOGF(LogSourceControl, Log, "Uncontrolled asset discovery was cancelled by request")
976   Иначе
976     Если (!DiscoverAssetsTask->IsDone())
978       Объявляет — const double StartTime = FPlatformTime::Seconds();
979       Записывает в bStopAssetDiscoveryRequested значение true
981       Вызывает UE_LOGF(LogSourceControl, Log, "Waiting on uncontrolled asset discovery to stop...")
982       Вызывает DiscoverAssetsTask->EnsureCompletion()
983       Вызывает UE_LOGF(LogSourceControl, Log, "Uncontrolled asset discovery stopped after stalling for %.1f(s)", FPlatformTime::Seconds() - StartTime)
985       Записывает в bStopAssetDiscoveryRequested значение false
988   Вызывает DiscoverAssetsTask.Reset()
```

<a id="sym-990642"></a>

## FUncontrolledChangelistsModule::IsStopAssetDiscoveryRequested

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 992 · function

```
bool FUncontrolledChangelistsModule::IsStopAssetDiscoveryRequested() const
```

AST · строки 992–995

```
994 Возвращает bStopAssetDiscoveryRequested
```

<a id="sym-990643"></a>

## FUncontrolledChangelistsModule::CleanAssetsCaches

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 997 · function

```
void FUncontrolledChangelistsModule::CleanAssetsCaches()
```

AST · строки 997–1005

```
1000 Перебор — for (FUncontrolledChangelistsStateCache::ElementType& Pair : UncontrolledChangelistsStateCache)
1002   Объявляет — FUncontrolledChangelistsStateCache::ValueType& UncontrolledChangelistState = Pair.Value;
1003   Вызывает UncontrolledChangelistState->RemoveDuplicates(AddedAssetsCache)
```

<a id="sym-990644"></a>

## FUncontrolledChangelistsModule::AddFilesToUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1007 · function

```
bool FUncontrolledChangelistsModule::AddFilesToUncontrolledChangelist(const FUncontrolledChangelist & InUncontrolledChangelist,const TArray<FString> & InFilenames,const FUncontrolledChangelistState::ECheckFlags InCheckFlags)
```

AST · строки 1007–1023

```
1009 Объявляет — bool bHasStateChanged = false;
1011 Если (FUncontrolledChangelistStatePtr UncontrolledChangelistState = GetUncontrolledChangelistState(InUncontrolledChangelist))
1014   Записывает в bHasStateChanged значение UncontrolledChangelistState->AddFiles(InFilenames, InCheckFlags)
1017 Если (bHasStateChanged)
1019   Вызывает OnStateChanged()
1022 Возвращает bHasStateChanged
```

<a id="sym-990645"></a>

## FUncontrolledChangelistsModule::RemoveFilesFromUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1025 · function

```
bool FUncontrolledChangelistsModule::RemoveFilesFromUncontrolledChangelist(const FUncontrolledChangelist & InUncontrolledChangelist,const TArray<FString> & InFilenames)
```

AST · строки 1025–1040

```
1027 Объявляет — bool bHasStateChanged = false;
1029 Если (FUncontrolledChangelistStatePtr UncontrolledChangelistState = GetUncontrolledChangelistState(InUncontrolledChangelist))
1031   Записывает в bHasStateChanged значение UncontrolledChangelistState->RemoveFiles(InFilenames)
1034 Если (bHasStateChanged)
1036   Вызывает OnStateChanged()
1039 Возвращает bHasStateChanged
```

<a id="sym-990646"></a>

## FUncontrolledChangelistsModule::GetDefaultUncontrolledChangelistState

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1042 · function

```
FUncontrolledChangelistStateRef FUncontrolledChangelistsModule::GetDefaultUncontrolledChangelistState()
```

AST · строки 1042–1045

```
1044 Возвращает GetUncontrolledChangelistState(FUncontrolledChangelist{ FUncontrolledChangelist::DEFAULT_UNCONTROLLED_CHANGELIST_GUID }).ToSharedRef()
```

<a id="sym-990647"></a>

## FUncontrolledChangelistsModule::GetUncontrolledChangelistState

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1047 · function

```
FUncontrolledChangelistStatePtr FUncontrolledChangelistsModule::GetUncontrolledChangelistState(const FUncontrolledChangelist & InUncontrolledChangelist)
```

AST · строки 1047–1062

```
1049 Объявляет — FUncontrolledChangelistStateRef* UncontrolledChangelistState = UncontrolledChangelistsStateCache.Find(InUncontrolledChangelist);
1051 Если (UncontrolledChangelistState != nullptr)
1053   Возвращает *UncontrolledChangelistState
1056 Если (InUncontrolledChangelist.IsDefault())
1058   Возвращает UncontrolledChangelistsStateCache.Emplace(InUncontrolledChangelist, MakeShared<FUncontrolledChangelistState>(InUncontrolledChangelist, FUncontrolledChangelistState::DEFAULT_UNCONTROLLED_CHANGELIST_DESCRIPTION))
1061 Возвращает nullptr
```

<a id="sym-990648"></a>

## FUncontrolledChangelistsModule::HasCustomProjectFilter

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1064 · function

```
bool FUncontrolledChangelistsModule::HasCustomProjectFilter() const
```

AST · строки 1064–1068

```
1067 Возвращает LoadedCustomProjects.Num() > 0
```

<a id="sym-990649"></a>

## FUncontrolledChangelistsModule::DoesFilePassCustomProjectFilter

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1070 · function

```
bool FUncontrolledChangelistsModule::DoesFilePassCustomProjectFilter(const FString & InFilename) const
```

AST · строки 1070–1085

```
1072 Если (HasCustomProjectFilter())
1074   Перебор — for (const FSourceControlProjectInfo& Project : LoadedCustomProjects)
1076     Если (DoesFilePassCustomProjectFilter(InFilename, Project))
1078       Возвращает true
1081   Возвращает false
1084 Возвращает true
```

<a id="sym-990650"></a>

## FUncontrolledChangelistsModule::DoesFilePassCustomProjectFilter

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1087 · function

```
bool FUncontrolledChangelistsModule::DoesFilePassCustomProjectFilter(const FString & InFilename,const FSourceControlProjectInfo & Project)
```

Возвращает результат FPaths::IsUnderDirectory с аргументами InFilename, Project.ProjectDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1087–1090

```
1089 Возвращает FPaths::IsUnderDirectory(InFilename, Project.ProjectDirectory)
```

<a id="sym-990651"></a>

## FUncontrolledChangelistsModule::SaveState

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1092 · function

```
void FUncontrolledChangelistsModule::SaveState()
```

AST · строки 1092–1147

```
1094 Вызывает SanitizeState()
1096 Объявляет — auto SaveStateImpl = [this](const FString& PersistentFilePath, const TFunction<bool(const FString&)>& FilenameFilter) { TSharedPtr<FJsonObject> RootObject = MakeShareable(new FJsonObject); RootObject->SetNumberField(VERSION_NAME, VERSION_NUMBER); TArray<TSharedPtr<FJsonValue>> UncontrolledChangelistsArray; for (const auto& Pair : UncontrolledChangelistsStateCache) { const FUncontrolledChangelist& UncontrolledChangelist = Pair.Key; FUncontrolledChangelistStateRef UncontrolledChangelistState = Pair.Value; TSharedPtr<FJsonObject> UncontrolledChangelistObject = MakeShareable(new FJsonObject); UncontrolledChangelist.Serialize(UncontrolledChangelistObject.ToSharedRef()); UncontrolledChangelistState->Serialize(UncontrolledChangelistObject.ToSharedRef(), FilenameFilter); UncontrolledChangelistsArray.Add(MakeShareable(new FJsonValueObject(UncontrolledChangelistObject))); } RootObject->SetArrayField(CHANGELISTS_NAME, UncontrolledChangelistsArray); using FStringWriter = TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>; using FStringWriterFactory = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>; FString RootObjectStr; TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(&RootObjectStr); FJsonSerializer::Serialize(RootObject.ToSharedRef(), Writer); if (FFileHelper::SaveStringToFile(RootObjectStr, *PersistentFilePath)) { UE_LOGF(LogSourceControl, Display, "Uncontrolled Changelist persistency file saved %ls", *PersistentFilePath); } };
1128 Если (LoadedCustomProjects.Num() > 0)
1131   Перебор — for (const FSourceControlProjectInfo& Project : LoadedCustomProjects)
1133     Объявляет — const FString ProjectName = FPaths::GetCleanFilename(Project.ProjectDirectory);
1134     Вызывает SaveStateImpl(GetPersistentFilePath(ProjectName), [&Project](const FString& Filename) { return DoesFilePassCustomProjectFilter(Filename, Project); })
1140 Иначе
1143   Вызывает SaveStateImpl(GetPersistentFilePath(FString()), nullptr)
1146 Записывает в bIsStateDirty значение false
```

<a id="sym-990652"></a>

## FUncontrolledChangelistsModule::SaveState::__anone68a99260b02

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1097 · function

```
FUncontrolledChangelistsModule::SaveState::__anone68a99260b02(const FString& PersistentFilePath, const TFunction<bool(const FString&)>& FilenameFilter)
```

Лямбда AST · строки 1097–1126

```
1096 Захват лямбды — [this]
1098 Объявляет — TSharedPtr<FJsonObject> RootObject = MakeShareable(new FJsonObject);
1099 Вызывает RootObject->SetNumberField(VERSION_NAME, VERSION_NUMBER)
1101 Объявляет — TArray<TSharedPtr<FJsonValue>> UncontrolledChangelistsArray;
1102 Перебор — for (const auto& Pair : UncontrolledChangelistsStateCache)
1104   Объявляет — const FUncontrolledChangelist& UncontrolledChangelist = Pair.Key;
1105   Объявляет — FUncontrolledChangelistStateRef UncontrolledChangelistState = Pair.Value;
1106   Объявляет — TSharedPtr<FJsonObject> UncontrolledChangelistObject = MakeShareable(new FJsonObject);
1108   Вызывает UncontrolledChangelist.Serialize(UncontrolledChangelistObject.ToSharedRef())
1109   Вызывает UncontrolledChangelistState->Serialize(UncontrolledChangelistObject.ToSharedRef(), FilenameFilter)
1111   Вызывает UncontrolledChangelistsArray.Add(MakeShareable(new FJsonValueObject(UncontrolledChangelistObject)))
1113 Вызывает RootObject->SetArrayField(CHANGELISTS_NAME, UncontrolledChangelistsArray)
1115 Операция — using FStringWriter = TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>;
1116 Операция — using FStringWriterFactory = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>;
1118 Объявляет — FString RootObjectStr;
1119 Объявляет — TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(&RootObjectStr);
1120 Вызывает FJsonSerializer::Serialize(RootObject.ToSharedRef(), Writer)
1122 Если (FFileHelper::SaveStringToFile(RootObjectStr, *PersistentFilePath))
1124   Вызывает UE_LOGF(LogSourceControl, Display, "Uncontrolled Changelist persistency file saved %ls", *PersistentFilePath)
```

<a id="sym-990653"></a>

## FUncontrolledChangelistsModule::SaveState::__anone68a99260c02

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1135 · function

```
FUncontrolledChangelistsModule::SaveState::__anone68a99260c02(const FString& Filename)
```

Лямбда AST · строки 1135–1137

```
1134 Захват лямбды — [&Project]
1136 Возвращает DoesFilePassCustomProjectFilter(Filename, Project)
```

<a id="sym-990654"></a>

## FUncontrolledChangelistsModule::LoadState

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1149 · function

```
void FUncontrolledChangelistsModule::LoadState()
```

AST · строки 1149–1224

```
1151 Объявляет — auto LoadStateImpl = [this](const FString& PersistentFilePath) { FString ImportJsonString; if (!FFileHelper::LoadFileToString(ImportJsonString, *PersistentFilePath)) { return; } TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(ImportJsonString); TSharedPtr<FJsonObject> RootObject; if (!FJsonSerializer::Deserialize(JsonReader, RootObject)) { UE_LOGF(LogSourceControl, Error, "Cannot deserialize RootObject."); return; } uint32 VersionNumber = 0; if (!RootObject->TryGetNumberField(VERSION_NAME, VersionNumber)) { UE_LOGF(LogSourceControl, Error, "Cannot get field %ls.", VERSION_NAME); return; } if (VersionNumber > VERSION_NUMBER) { UE_LOGF(LogSourceControl, Error, "Version number is invalid (file: %u, current: %u).", VersionNumber, VERSION_NUMBER); return; } const TArray<TSharedPtr<FJsonValue>>* UncontrolledChangelistsArray = nullptr; if (!RootObject->TryGetArrayField(CHANGELISTS_NAME, UncontrolledChangelistsArray)) { UE_LOGF(LogSourceControl, Error, "Cannot get field %ls.", CHANGELISTS_NAME); return; } for (const TSharedPtr<FJsonValue>& JsonValue : *UncontrolledChangelistsArray) { FUncontrolledChangelist TempKey; TSharedRef<FJsonObject> JsonObject = JsonValue->AsObject().ToSharedRef(); if (!TempKey.Deserialize(JsonObject)) { UE_LOGF(LogSourceControl, Error, "Cannot deserialize FUncontrolledChangelist."); continue; } FUncontrolledChangelistsStateCache::ValueType& UncontrolledChangelistState = UncontrolledChangelistsStateCache.FindOrAdd(MoveTemp(TempKey), MakeShared<FUncontrolledChangelistState>(TempKey)); UncontrolledChangelistState->Deserialize(JsonObject); } UE_LOGF(LogSourceControl, Display, "Uncontrolled Changelist persistency file loaded %ls", *PersistentFilePath); };
1207 Записывает в LoadedCustomProjects значение ISourceControlModule::Get().GetCustomProjects()
1208 Если (LoadedCustomProjects.Num() > 0)
1211   Перебор — for (const FSourceControlProjectInfo& Project : LoadedCustomProjects)
1213     Объявляет — const FString ProjectName = FPaths::GetCleanFilename(Project.ProjectDirectory);
1214     Вызывает LoadStateImpl(GetPersistentFilePath(ProjectName))
1217 Иначе
1220   Вызывает LoadStateImpl(GetPersistentFilePath(FString()))
1223 Вызывает SanitizeState()
```

<a id="sym-990655"></a>

## FUncontrolledChangelistsModule::LoadState::__anone68a99260d02

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1152 · function

```
FUncontrolledChangelistsModule::LoadState::__anone68a99260d02(const FString& PersistentFilePath)
```

Лямбда AST · строки 1152–1205

```
1151 Захват лямбды — [this]
1153 Объявляет — FString ImportJsonString;
1154 Если (!FFileHelper::LoadFileToString(ImportJsonString, *PersistentFilePath))
1156   Завершает вызов без значения
1159 Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(ImportJsonString);
1161 Объявляет — TSharedPtr<FJsonObject> RootObject;
1162 Если (!FJsonSerializer::Deserialize(JsonReader, RootObject))
1164   Вызывает UE_LOGF(LogSourceControl, Error, "Cannot deserialize RootObject.")
1165   Завершает вызов без значения
1168 Объявляет — uint32 VersionNumber = 0;
1169 Если (!RootObject->TryGetNumberField(VERSION_NAME, VersionNumber))
1171   Вызывает UE_LOGF(LogSourceControl, Error, "Cannot get field %ls.", VERSION_NAME)
1172   Завершает вызов без значения
1175 Если (VersionNumber > VERSION_NUMBER)
1177   Вызывает UE_LOGF(LogSourceControl, Error, "Version number is invalid (file: %u, current: %u).", VersionNumber, VERSION_NUMBER)
1178   Завершает вызов без значения
1181 Объявляет — const TArray<TSharedPtr<FJsonValue>>* UncontrolledChangelistsArray = nullptr;
1182 Если (!RootObject->TryGetArrayField(CHANGELISTS_NAME, UncontrolledChangelistsArray))
1184   Вызывает UE_LOGF(LogSourceControl, Error, "Cannot get field %ls.", CHANGELISTS_NAME)
1185   Завершает вызов без значения
1188 Перебор — for (const TSharedPtr<FJsonValue>& JsonValue : *UncontrolledChangelistsArray)
1190   Объявляет — FUncontrolledChangelist TempKey;
1191   Объявляет — TSharedRef<FJsonObject> JsonObject = JsonValue->AsObject().ToSharedRef();
1193   Если (!TempKey.Deserialize(JsonObject))
1195     Вызывает UE_LOGF(LogSourceControl, Error, "Cannot deserialize FUncontrolledChangelist.")
1196     Переходит к следующей итерации — continue;
1199   Объявляет — FUncontrolledChangelistsStateCache::ValueType& UncontrolledChangelistState = UncontrolledChangelistsStateCache.FindOrAdd(MoveTemp(TempKey), MakeShared<FUncontrolledChangelistState>(TempKey));
1201   Вызывает UncontrolledChangelistState->Deserialize(JsonObject)
1204 Вызывает UE_LOGF(LogSourceControl, Display, "Uncontrolled Changelist persistency file loaded %ls", *PersistentFilePath)
```

<a id="sym-990656"></a>

## FUncontrolledChangelistsModule::RequestReloadState

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1226 · function

```
void FUncontrolledChangelistsModule::RequestReloadState()
```

Выполняет присваивание bPendingReloadState из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1226–1229

```
1228 Записывает в bPendingReloadState значение true
```

<a id="sym-990657"></a>

## FUncontrolledChangelistsModule::ReloadState

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1231 · function

```
void FUncontrolledChangelistsModule::ReloadState()
```

AST · строки 1231–1263

```
1234 Если (TArray<FSourceControlProjectInfo> NewCustomProjects = ISourceControlModule::Get().GetCustomProjects(); NewCustomProjects == LoadedCustomProjects)
1237   Записывает в bPendingReloadState значение false
1238   Завершает вызов без значения
1241 Если (bIsStateDirty)
1243   Вызывает SaveState()
1244   Вызывает check(!bIsStateDirty)
1248 Вызывает StopAssetDiscovery()
1249 Вызывает AddedAssetsCache.Reset()
1252 Вызывает UncontrolledChangelistsStateCache.Reset()
1253 Вызывает GetDefaultUncontrolledChangelistState()
1255 Вызывает LoadState()
1257 Если (!InitialScanEvent)
1259   Вызывает StartAssetDiscovery()
1262 Записывает в bPendingReloadState значение false
```

<a id="sym-990658"></a>

## FUncontrolledChangelistsModule::SanitizeState

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1265 · function

```
void FUncontrolledChangelistsModule::SanitizeState()
```

AST · строки 1265–1307

```
1267 Объявляет — TSet<FString> AllFiles;
1269 Перебор — for (const TPair<FUncontrolledChangelist, FUncontrolledChangelistStateRef>& Pair : UncontrolledChangelistsStateCache)
1271   Объявляет — FUncontrolledChangelistStateRef UncontrolledChangelistState = Pair.Value;
1275   Цикл — for (TSet<FSourceControlStateRef>::TIterator FileStateIt = UncontrolledChangelistState->Files.CreateIterator(); FileStateIt; ++FileStateIt)
1277     Если (AllFiles.Contains((*FileStateIt)->GetFilename()))
1279       Вызывает FileStateIt.RemoveCurrent()
1281     Иначе
1283       Вызывает AllFiles.Add((*FileStateIt)->GetFilename())
1289   Объявляет — auto RemoveDuplicateFiles = [&AllFiles](TSet<FString>& Files) { for (TSet<FString>::TIterator FileIt = Files.CreateIterator(); FileIt; ++FileIt) { if (AllFiles.Contains(*FileIt)) { FileIt.RemoveCurrent(); } else { AllFiles.Add(*FileIt); } } };
1304   Вызывает RemoveDuplicateFiles(UncontrolledChangelistState->OfflineFiles)
1305   Вызывает RemoveDuplicateFiles(UncontrolledChangelistState->DeletedOfflineFiles)
```

<a id="sym-990659"></a>

## FUncontrolledChangelistsModule::SanitizeState::__anone68a99260e02

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1290 · function

```
FUncontrolledChangelistsModule::SanitizeState::__anone68a99260e02(TSet<FString>& Files)
```

Лямбда AST · строки 1290–1302

```
1289 Захват лямбды — [&AllFiles]
1291 Цикл — for (TSet<FString>::TIterator FileIt = Files.CreateIterator(); FileIt; ++FileIt)
1293   Если (AllFiles.Contains(*FileIt))
1295     Вызывает FileIt.RemoveCurrent()
1297   Иначе
1299     Вызывает AllFiles.Add(*FileIt)
```

<a id="sym-990660"></a>

## FUncontrolledChangelistsModule::GetPersistentFilePath

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1309 · function

```
FString FUncontrolledChangelistsModule::GetPersistentFilePath(const FString & SubProjectName) const
```

AST · строки 1309–1313

```
1311 Объявляет — const FString Filename = SubProjectName.IsEmpty() ? TEXT("UncontrolledChangelists.json") : FString::Printf(TEXT("UncontrolledChangelists_%s.json"), *SubProjectName);
1312 Возвращает FPaths::Combine(FPaths::ProjectSavedDir(), TEXT("SourceControl"), Filename)
```

<a id="sym-990661"></a>

## IMPLEMENT_MODULE

Source/Developer/UncontrolledChangelists/Private/UncontrolledChangelistsModule.cpp, строка 1315 · prototype

```
IMPLEMENT_MODULE(FUncontrolledChangelistsModule,UncontrolledChangelists)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-990662"></a>

## FUncontrolledChangelist::FUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelist.h, строка 23 · prototype

```
UE_API FUncontrolledChangelist::FUncontrolledChangelist()
```

[Разбор связанной реализации](symbols-0991.md#sym-990553)

<a id="sym-990663"></a>

## FUncontrolledChangelist::FUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelist.h, строка 25 · prototype

```
UE_API FUncontrolledChangelist::FUncontrolledChangelist(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0991.md#sym-990554)

<a id="sym-990664"></a>

## FUncontrolledChangelist::operator ==

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelist.h, строка 27 · function

```
bool FUncontrolledChangelist::operator ==(const FUncontrolledChangelist & InOther) const
```

Результат определяет оператор == для левого операнда Guid и правого операнда InOther.Guid.

AST · строки 27–30

```
29 Возвращает Guid == InOther.Guid
```

<a id="sym-990665"></a>

## FUncontrolledChangelist::operator !=

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelist.h, строка 32 · function

```
bool FUncontrolledChangelist::operator !=(const FUncontrolledChangelist & InOther) const
```

Результат определяет оператор != для левого операнда Guid и правого операнда InOther.Guid.

AST · строки 32–35

```
34 Возвращает Guid != InOther.Guid
```

<a id="sym-990666"></a>

## FUncontrolledChangelist::IsDefault

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelist.h, строка 37 · function

```
bool FUncontrolledChangelist::IsDefault() const
```

Результат определяет оператор == для левого операнда Guid и правого операнда DEFAULT_UNCONTROLLED_CHANGELIST_GUID.

AST · строки 37–40

```
39 Возвращает Guid == DEFAULT_UNCONTROLLED_CHANGELIST_GUID
```

<a id="sym-990667"></a>

## GetTypeHash

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelist.h, строка 42 · function

```
uint32 GetTypeHash(const FUncontrolledChangelist & PerforceUncontrolledChangelist)
```

Возвращает результат GetTypeHash с аргументами PerforceUncontrolledChangelist.Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает GetTypeHash(PerforceUncontrolledChangelist.Guid)
```

<a id="sym-990668"></a>

## FUncontrolledChangelist::ToString

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelist.h, строка 47 · function

```
FString FUncontrolledChangelist::ToString() const
```

Возвращает результат Guid.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает Guid.ToString()
```

<a id="sym-990669"></a>

## FUncontrolledChangelist::Serialize

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelist.h, строка 56 · prototype

```
UE_API void FUncontrolledChangelist::Serialize(TSharedRef<class FJsonObject> OutJsonObject) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990555)

Комментарий исходника

```
Serialize the Uncontrolled Changelist to a Json Object.
@param	OutJsonObject	The Json Object used to serialize.
```

<a id="sym-990670"></a>

## FUncontrolledChangelist::Deserialize

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelist.h, строка 63 · prototype

```
UE_API bool FUncontrolledChangelist::Deserialize(const TSharedRef<class FJsonObject> InJsonValue)
```

[Разбор связанной реализации](symbols-0991.md#sym-990556)

Комментарий исходника

```
Deserialize the Uncontrolled Changelist from a Json Object.
@param 	InJsonValue 	The Json Object to read from.
@return 	True if Deserialization succeeded.
```

<a id="sym-990671"></a>

## FUncontrolledChangelistState::FUncontrolledChangelistState

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 50 · prototype

```
FUncontrolledChangelistState::FUncontrolledChangelistState()
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-990672"></a>

## FUncontrolledChangelistState::FUncontrolledChangelistState

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 52 · prototype

```
UE_API FUncontrolledChangelistState::FUncontrolledChangelistState(const FUncontrolledChangelist & InUncontrolledChangelist)
```

[Разбор связанной реализации](symbols-0991.md#sym-990557)

<a id="sym-990673"></a>

## FUncontrolledChangelistState::FUncontrolledChangelistState

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 54 · prototype

```
UE_API FUncontrolledChangelistState::FUncontrolledChangelistState(const FUncontrolledChangelist & InUncontrolledChangelist,const FText & InDescription)
```

[Разбор связанной реализации](symbols-0991.md#sym-990558)

<a id="sym-990674"></a>

## FUncontrolledChangelistState::FUncontrolledChangelistState

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 57 · prototype

```
FUncontrolledChangelistState::FUncontrolledChangelistState(const FUncontrolledChangelistState & InUncontrolledChangelistState)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-990675"></a>

## FUncontrolledChangelistState::operator =

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 58 · prototype

```
FUncontrolledChangelistState & FUncontrolledChangelistState::operator =(const FUncontrolledChangelistState & InUncontrolledChangelistState)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-990676"></a>

## FUncontrolledChangelistState::GetIconName

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 64 · prototype

```
UE_API FName FUncontrolledChangelistState::GetIconName() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990559)

Комментарий исходника

```
Get the name of the icon graphic we should use to display the state in a UI.
@returns the name of the icon to display
```

<a id="sym-990677"></a>

## FUncontrolledChangelistState::GetSmallIconName

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 70 · prototype

```
UE_API FName FUncontrolledChangelistState::GetSmallIconName() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990560)

Комментарий исходника

```
Get the name of the small icon graphic we should use to display the state in a UI.
@returns the name of the icon to display
```

<a id="sym-990678"></a>

## FUncontrolledChangelistState::GetDisplayText

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 76 · prototype

```
UE_API const FText & FUncontrolledChangelistState::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990561)

Комментарий исходника

```
Get a text representation of the state
@returns	the text to display for this state
```

<a id="sym-990679"></a>

## FUncontrolledChangelistState::GetDescriptionText

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 82 · prototype

```
UE_API const FText & FUncontrolledChangelistState::GetDescriptionText() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990562)

Комментарий исходника

```
Get a text representation of the state
@returns	the text to display for this state
```

<a id="sym-990680"></a>

## FUncontrolledChangelistState::GetDisplayTooltip

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 88 · prototype

```
UE_API FText FUncontrolledChangelistState::GetDisplayTooltip() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990563)

Комментарий исходника

```
Get a tooltip to describe this state
@returns	the text to display for this states tooltip
```

<a id="sym-990681"></a>

## FUncontrolledChangelistState::GetTimeStamp

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 94 · prototype

```
UE_API const FDateTime & FUncontrolledChangelistState::GetTimeStamp() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990564)

Комментарий исходника

```
Get the timestamp of the last update that was made to this state.
@returns	the timestamp of the last update
```

<a id="sym-990682"></a>

## FUncontrolledChangelistState::GetFilesStates

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 96 · prototype

```
UE_API const TSet<FSourceControlStateRef> & FUncontrolledChangelistState::GetFilesStates() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990565)

<a id="sym-990683"></a>

## FUncontrolledChangelistState::GetOfflineFiles

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 98 · prototype

```
UE_API const TSet<FString> & FUncontrolledChangelistState::GetOfflineFiles() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990566)

<a id="sym-990684"></a>

## FUncontrolledChangelistState::GetDeletedOfflineFiles

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 100 · prototype

```
UE_API const TSet<FString> & FUncontrolledChangelistState::GetDeletedOfflineFiles() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990567)

<a id="sym-990685"></a>

## FUncontrolledChangelistState::GetFileCount

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 105 · prototype

```
UE_API int32 FUncontrolledChangelistState::GetFileCount() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990568)

Комментарий исходника

```
Get the number of files in the CL. (Includes file states and offline files)
```

<a id="sym-990686"></a>

## FUncontrolledChangelistState::GetFilenames

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 110 · prototype

```
UE_API TArray<FString> FUncontrolledChangelistState::GetFilenames() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990569)

Комментарий исходника

```
Get the filenames in the CL. (Includes file states and offline files)
```

<a id="sym-990687"></a>

## FUncontrolledChangelistState::ContainsFilename

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 115 · prototype

```
UE_API bool FUncontrolledChangelistState::ContainsFilename(const FString & PackageFilename) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990572)

Комментарий исходника

```
Check whether a file exists in the file states or offline files
```

<a id="sym-990688"></a>

## FUncontrolledChangelistState::Serialize

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 122 · prototype

```
UE_API void FUncontrolledChangelistState::Serialize(TSharedRef<class FJsonObject> OutJsonObject,const TFunction<bool (const FString &)> & FilenameFilter=nullptr) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990573)

Комментарий исходника

```
Serialize the state of the Uncontrolled Changelist to a Json Object, optionally filtering the files.
@param 	OutJsonObject 	The Json object used to serialize.
@param	FilenameFilter	An optional filter to control while filenames are included in the serialized JSON.
```

<a id="sym-990689"></a>

## FUncontrolledChangelistState::Deserialize

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 129 · prototype

```
UE_API bool FUncontrolledChangelistState::Deserialize(const TSharedRef<FJsonObject> InJsonValue)
```

[Разбор связанной реализации](symbols-0991.md#sym-990579)

Комментарий исходника

```
Deserialize the state of the Uncontrolled Changelist from a Json Object.
@param 	InJsonValue 	The Json Object to read from.
@return 	True if Deserialization succeeded.
```

<a id="sym-990690"></a>

## FUncontrolledChangelistState::AddFiles

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 137 · prototype

```
UE_API bool FUncontrolledChangelistState::AddFiles(const TArray<FString> & InFilenames,const ECheckFlags InCheckFlags)
```

[Разбор связанной реализации](symbols-0991.md#sym-990581)

Комментарий исходника

```
Adds files to this Uncontrolled Changelist State.
@param 	InFilenames		The files to be added.
@param 	InCheckFlags 	Tells which checks have to pass to add a file.
@return 	True if a change has been performed in the Uncontrolled Changelist State.
```

<a id="sym-990691"></a>

## FUncontrolledChangelistState::RemoveFiles

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 144 · prototype

```
UE_API bool FUncontrolledChangelistState::RemoveFiles(const TArray<FSourceControlStateRef> & InFileStates)
```

[Разбор связанной реализации](symbols-0991.md#sym-990582)

Комментарий исходника

```
Removes files from this Uncontrolled Changelist State if present.
@param 	InFileStates 	The files to be removed.
@return 	True if a change has been performed in the Uncontrolled Changelist State.
```

<a id="sym-990692"></a>

## FUncontrolledChangelistState::RemoveFiles

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 151 · prototype

```
UE_API bool FUncontrolledChangelistState::RemoveFiles(const TArray<FString> & InFilenames)
```

[Разбор связанной реализации](symbols-0991.md#sym-990583)

Комментарий исходника

```
Removes the given filenames from the file states or offline files.
@param 	InFilenames 	The filenames to be removed.
@return 	True if a change has been performed in the Uncontrolled Changelist State.
```

<a id="sym-990693"></a>

## FUncontrolledChangelistState::UpdateStatus

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 157 · prototype

```
UE_API bool FUncontrolledChangelistState::UpdateStatus()
```

[Разбор связанной реализации](symbols-0991.md#sym-990584)

Комментарий исходника

```
Updates the status of all files contained in this changelist.
@return 	True if the state has been modified.
```

<a id="sym-990694"></a>

## FUncontrolledChangelistState::RemoveDuplicates

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 163 · prototype

```
UE_API void FUncontrolledChangelistState::RemoveDuplicates(TSet<FString> & InOutAddedAssets)
```

[Разбор связанной реализации](symbols-0991.md#sym-990586)

Комментарий исходника

```
Removes files present both in the Uncontrolled Changelist and the provided set.
@param 	InOutAddedAssets 	A Set representing Added Assets to check against.
```

<a id="sym-990695"></a>

## FUncontrolledChangelistState::SetDescription

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 169 · prototype

```
UE_API void FUncontrolledChangelistState::SetDescription(const FText & InDescription)
```

[Разбор связанной реализации](symbols-0991.md#sym-990587)

Комментарий исходника

```
Sets a new description for this Uncontrolled Changelist
@param	InDescription	The new description to set.
```

<a id="sym-990696"></a>

## FUncontrolledChangelistState::ContainsFiles

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 172 · prototype

```
UE_API bool FUncontrolledChangelistState::ContainsFiles() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990588)

Комментарий исходника

```
Returns true if the Uncontrolled Changelists contains either Files or OfflineFiles.
```

<a id="sym-990697"></a>

## ENUM_CLASS_FLAGS

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistState.h, строка 185 · prototype

```
ENUM_CLASS_FLAGS(FUncontrolledChangelistState::ECheckFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-990698"></a>

## FUncontrolledChangelistsModule::DECLARE_MULTICAST_DELEGATE

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 34 · prototype

```
FUncontrolledChangelistsModule::DECLARE_MULTICAST_DELEGATE(FOnUncontrolledChangelistModuleChanged)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUncontrolledChangelistModuleChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-990699"></a>

## FUncontrolledChangelistsModule::FUncontrolledChangelistsModule

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 38 · prototype

```
UE_API FUncontrolledChangelistsModule::FUncontrolledChangelistsModule()
```

[Разбор связанной реализации](symbols-0991.md#sym-990595)

<a id="sym-990700"></a>

## FUncontrolledChangelistsModule::~FUncontrolledChangelistsModule

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 39 · prototype

```
UE_API FUncontrolledChangelistsModule::~FUncontrolledChangelistsModule()
```

[Разбор связанной реализации](symbols-0991.md#sym-990596)

<a id="sym-990701"></a>

## FUncontrolledChangelistsModule::StartupModule

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 42 · prototype

```
UE_API void FUncontrolledChangelistsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0991.md#sym-990597)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-990702"></a>

## FUncontrolledChangelistsModule::ShutdownModule

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 43 · prototype

```
UE_API void FUncontrolledChangelistsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0991.md#sym-990598)

<a id="sym-990703"></a>

## FUncontrolledChangelistsModule::IsEnabled

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 48 · prototype

```
UE_API bool FUncontrolledChangelistsModule::IsEnabled() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990602)

Комментарий исходника

```
Check whether uncontrolled changelist module is enabled.
```

<a id="sym-990704"></a>

## FUncontrolledChangelistsModule::GetChangelistStates

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 53 · prototype

```
UE_API TArray<FUncontrolledChangelistStateRef> FUncontrolledChangelistsModule::GetChangelistStates() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990603)

Комментарий исходника

```
Get the changelist state of each cached Uncontrolled Changelist.
```

<a id="sym-990705"></a>

## FUncontrolledChangelistsModule::GetChangelistState

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 58 · prototype

```
UE_API FUncontrolledChangelistStatePtr FUncontrolledChangelistsModule::GetChangelistState(const FUncontrolledChangelist & InUncontrolledChangelist) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990605)

Комментарий исходника

```
Get the changelist state of the given Uncontrolled Changelist.
```

<a id="sym-990706"></a>

## FUncontrolledChangelistsModule::GetDefaultChangelistState

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 63 · prototype

```
UE_API FUncontrolledChangelistStatePtr FUncontrolledChangelistsModule::GetDefaultChangelistState() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990606)

Комментарий исходника

```
Get the changelist state of the default Uncontrolled Changelist.
```

<a id="sym-990707"></a>

## FUncontrolledChangelistsModule::HandleChangelistStateModified

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 68 · prototype

```
UE_API void FUncontrolledChangelistsModule::HandleChangelistStateModified()
```

[Разбор связанной реализации](symbols-0991.md#sym-990607)

Комментарий исходника

```
Called if the state of any Uncontrolled Changelist is modified externally, eg, via the mutable accessors above.
```

<a id="sym-990708"></a>

## FUncontrolledChangelistsModule::OnMakeWritable

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 75 · prototype

```
UE_API bool FUncontrolledChangelistsModule::OnMakeWritable(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0991.md#sym-990608)

Комментарий исходника

```
Called when file has been made writable. Adds the file to the reconcile list because we don't know yet if it will change.
@param	InFilename		The file to be reconciled.
@return True if the file have been handled by the Uncontrolled module.
```

<a id="sym-990709"></a>

## FUncontrolledChangelistsModule::OnSaveWritable

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 82 · prototype

```
UE_API bool FUncontrolledChangelistsModule::OnSaveWritable(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0991.md#sym-990610)

Комментарий исходника

```
Called when file has been saved without an available Provider. Adds the file to the Default Uncontrolled Changelist
@param	InFilename		The file to be added.
@return	True if the file have been handled by the Uncontrolled module.
```

<a id="sym-990710"></a>

## FUncontrolledChangelistsModule::OnDeleteWritable

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 89 · prototype

```
UE_API bool FUncontrolledChangelistsModule::OnDeleteWritable(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0991.md#sym-990611)

Комментарий исходника

```
Called when file has been deleted without an available Provider. Adds the file to the Default Uncontrolled Changelist
@param	InFilename		The file to be added.
@return	True if the file have been handled by the Uncontrolled module.
```

<a id="sym-990711"></a>

## FUncontrolledChangelistsModule::OnNewFilesAdded

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 96 · prototype

```
UE_API bool FUncontrolledChangelistsModule::OnNewFilesAdded(const TArray<FString> & InFilenames)
```

[Разбор связанной реализации](symbols-0991.md#sym-990609)

Комментарий исходника

```
Called when files should have been marked for add without an available Provider. Adds the files to the Default Uncontrolled Changelist
@param	InFilenames		The files to be added.
@return	True if the files have been handled by the Uncontrolled module.
```

<a id="sym-990712"></a>

## FUncontrolledChangelistsModule::UpdateStatus

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 101 · prototype

```
UE_API void FUncontrolledChangelistsModule::UpdateStatus()
```

[Разбор связанной реализации](symbols-0991.md#sym-990619)

Комментарий исходника

```
Updates the status of Uncontrolled Changelists and files.
```

<a id="sym-990713"></a>

## FUncontrolledChangelistsModule::Get

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 107 · function

```
FUncontrolledChangelistsModule & FUncontrolledChangelistsModule::Get()
```

Границы Ctags · строки 107–110

```
109 Возвращает FModuleManager::LoadModuleChecked<FUncontrolledChangelistsModule>(GetModuleName())
```

<a id="sym-990714"></a>

## FUncontrolledChangelistsModule::GetPtr

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 116 · function

```
FUncontrolledChangelistsModule * FUncontrolledChangelistsModule::GetPtr()
```

AST · строки 116–119

```
118 Возвращает FModuleManager::GetModulePtr<FUncontrolledChangelistsModule>(GetModuleName())
```

<a id="sym-990715"></a>

## FUncontrolledChangelistsModule::IsAvailable

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 126 · function

```
bool FUncontrolledChangelistsModule::IsAvailable()
```

AST · строки 126–129

```
128 Возвращает FModuleManager::Get().IsModuleLoaded( GetModuleName() )
```

<a id="sym-990716"></a>

## FUncontrolledChangelistsModule::GetModuleName

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 131 · function

```
FName FUncontrolledChangelistsModule::GetModuleName()
```

AST · строки 131–135

```
133 Объявляет — static FName UncontrolledChangelistsModuleName("UncontrolledChangelists");
134 Возвращает UncontrolledChangelistsModuleName
```

<a id="sym-990717"></a>

## FUncontrolledChangelistsModule::GetReconcileStatus

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 141 · prototype

```
UE_API FText FUncontrolledChangelistsModule::GetReconcileStatus() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990620)

Комментарий исходника

```
Gets a message indicating the status of SCC coherence.
@return 	A text representing the status of SCC.
```

<a id="sym-990718"></a>

## FUncontrolledChangelistsModule::OnReconcileAssets

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 147 · prototype

```
UE_API bool FUncontrolledChangelistsModule::OnReconcileAssets()
```

[Разбор связанной реализации](symbols-0991.md#sym-990621)

Комментарий исходника

```
Called when "Reconcile assets" button is clicked. Checks for uncontrolled modifications in previously added assets.
Adds modified files to Uncontrolled Changelists
 @return True if new modifications found
```

<a id="sym-990719"></a>

## FUncontrolledChangelistsModule::OnAssetAdded

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 153 · prototype

```
UE_API void FUncontrolledChangelistsModule::OnAssetAdded(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0991.md#sym-990622)

Комментарий исходника

```
Delegate callback called when assets are added to AssetRegistry.
@param 	AssetData 	The asset just added.
```

<a id="sym-990720"></a>

## FUncontrolledChangelistsModule::OnRevert

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 159 · prototype

```
UE_API bool FUncontrolledChangelistsModule::OnRevert(const TArray<FString> & InFilenames)
```

[Разбор связанной реализации](symbols-0991.md#sym-990626)

Комментарий исходника

```
Called when "Revert files" button is clicked. Reverts modified files and deletes new ones.
 @param	InFilenames		The files to be reverted
@return true if the provided files were reverted.
```

<a id="sym-990721"></a>

## FUncontrolledChangelistsModule::OnObjectPreSaved

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 166 · prototype

```
UE_API void FUncontrolledChangelistsModule::OnObjectPreSaved(UObject * InObject,FObjectPreSaveContext InPreSaveContext)
```

[Разбор связанной реализации](symbols-0991.md#sym-990627)

Комментарий исходника

```
Delegate callback called before an asset has been written to disk.
@param 	InObject 			The saved object.
@param 	InPreSaveContext 	Interface used to access saved parameters.
```

<a id="sym-990722"></a>

## FUncontrolledChangelistsModule::MoveFilesToUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 174 · prototype

```
UE_API void FUncontrolledChangelistsModule::MoveFilesToUncontrolledChangelist(const TArray<FSourceControlStateRef> & InControlledFileStates,const TArray<FSourceControlStateRef> & InUncontrolledFileStates,const FUncontrolledChangelist & InUncontrolledChangelist)
```

[Разбор связанной реализации](symbols-0991.md#sym-990628)

Комментарий исходника

```
Moves files to an Uncontrolled Changelist.
@param 	InControlledFileStates 		The Controlled files to move.
@param 	InUncontrolledFileStates 	The Uncontrolled files to move.
@param 	InUncontrolledChangelist 	The Uncontrolled Changelist where to move the files.
```

<a id="sym-990723"></a>

## FUncontrolledChangelistsModule::MoveFilesToUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 181 · prototype

```
UE_API void FUncontrolledChangelistsModule::MoveFilesToUncontrolledChangelist(const TArray<FString> & InControlledFiles,const FUncontrolledChangelist & InUncontrolledChangelist)
```

[Разбор связанной реализации](symbols-0991.md#sym-990631)

Комментарий исходника

```
Moves files to an Uncontrolled Changelist.
@param 	InControlledFileStates 		The Controlled files to move.
@param 	InUncontrolledChangelist 	The Uncontrolled Changelist where to move the files.
```

<a id="sym-990724"></a>

## FUncontrolledChangelistsModule::MoveFilesToControlledChangelist

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 189 · prototype

```
UE_API void FUncontrolledChangelistsModule::MoveFilesToControlledChangelist(const TArray<FSourceControlStateRef> & InUncontrolledFileStates,const FSourceControlChangelistPtr & InChangelist,TFunctionRef<bool (const TArray<FSourceControlStateRef> &)> InOpenConflictDialog)
```

[Разбор связанной реализации](symbols-0991.md#sym-990632)

Комментарий исходника

```
Moves files to a Controlled Changelist.
@param 	InUncontrolledFileStates 	The files to move.
@param 	InChangelist 				The Controlled Changelist where to move the files.
@param 	InOpenConflictDialog 		A callback to be used by the method when file conflicts are detected. The callback should display the files and ask the user if they should proceed.
```

<a id="sym-990725"></a>

## FUncontrolledChangelistsModule::MoveFilesToControlledChangelist

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 197 · prototype

```
UE_API void FUncontrolledChangelistsModule::MoveFilesToControlledChangelist(const TArray<FString> & InUncontrolledFiles,const FSourceControlChangelistPtr & InChangelist,TFunctionRef<bool (const TArray<FSourceControlStateRef> &)> InOpenConflictDialog)
```

[Разбор связанной реализации](symbols-0991.md#sym-990634)

Комментарий исходника

```
Moves files to a Controlled Changelist.
@param 	InUncontrolledFiles 	The files to move.
@param 	InChangelist 			The Controlled Changelist where to move the files.
@param 	InOpenConflictDialog 	A callback to be used by the method when file conflicts are detected. The callback should display the files and ask the user if they should proceed.
```

<a id="sym-990726"></a>

## FUncontrolledChangelistsModule::CreateUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 205 · prototype

```
UE_API TOptional<FUncontrolledChangelist> FUncontrolledChangelistsModule::CreateUncontrolledChangelist(const FText & InDescription,const TOptional<FUncontrolledChangelist> & InUncontrolledChangelist=TOptional<FUncontrolledChangelist> ())
```

[Разбор связанной реализации](symbols-0991.md#sym-990635)

Комментарий исходника

```
Creates a new Uncontrolled Changelist.
@param	InDescription				The description of the newly created Uncontrolled Changelist.
@param	InUncontrolledChangelist	An optional Uncontrolled Changelist to create (or find) via its ID. Should not be the default Uncontrolled Changelist.
return	TOptional<FUncontrolledChangelist> set with the new Uncontrolled Changelist key if succeeded.
```

<a id="sym-990727"></a>

## FUncontrolledChangelistsModule::EditUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 212 · prototype

```
UE_API void FUncontrolledChangelistsModule::EditUncontrolledChangelist(const FUncontrolledChangelist & InUncontrolledChangelist,const FText & InNewDescription)
```

[Разбор связанной реализации](symbols-0991.md#sym-990636)

Комментарий исходника

```
Edits an Uncontrolled Changelist's description
@param	InUncontrolledChangelist	The Uncontrolled Changelist to modify. Should not be the default Uncontrolled Changelist.
@param	InNewDescription			The description to set.
```

<a id="sym-990728"></a>

## FUncontrolledChangelistsModule::DeleteUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 218 · prototype

```
UE_API void FUncontrolledChangelistsModule::DeleteUncontrolledChangelist(const FUncontrolledChangelist & InUncontrolledChangelist)
```

[Разбор связанной реализации](symbols-0991.md#sym-990637)

Комментарий исходника

```
Deletes an Uncontrolled Changelist.
@param	InUncontrolledChangelist	The Uncontrolled Changelist to delete. Should not be the default Uncontrolled Changelist and should not contain files.
```

<a id="sym-990729"></a>

## FUncontrolledChangelistsModule::OnAssetAddedInternal

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 228 · prototype

```
UE_API void FUncontrolledChangelistsModule::OnAssetAddedInternal(const FAssetData & InAssetData,TSet<FString> & InAddedAssetsCache,bool bInDiscoveryTask)
```

[Разбор связанной реализации](symbols-0991.md#sym-990623)

Комментарий исходника

```
Helper use by asset discovery task and OnAssetLoaded delegate.
@param 	InAssetData 		The asset just added.
@param  	InAddedAssetsCache 	The cache to add the asset to.
@param	bInDiscoveryTask	If true, this asset was added from the asset discovery task.
```

<a id="sym-990730"></a>

## FUncontrolledChangelistsModule::AddToUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 233 · prototype

```
UE_API bool FUncontrolledChangelistsModule::AddToUncontrolledChangelist(const TArray<FString> & InFilenames)
```

[Разбор связанной реализации](symbols-0991.md#sym-990612)

Комментарий исходника

```
Add files to Uncontrolled Changelist. Also adds them to files to reconcile.
```

<a id="sym-990731"></a>

## FUncontrolledChangelistsModule::RemoveFromUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 239 · prototype

```
UE_API bool FUncontrolledChangelistsModule::RemoveFromUncontrolledChangelist(const TArray<FString> & InFilenames)
```

[Разбор связанной реализации](symbols-0991.md#sym-990615)

Комментарий исходника

```
Removes the given files from their associated Uncontrolled Changelist, if any.  Also removes them from files to reconcile.
@return true if any of the given files are removed.
```

<a id="sym-990732"></a>

## FUncontrolledChangelistsModule::GroupFilesByUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 245 · prototype

```
UE_API void FUncontrolledChangelistsModule::GroupFilesByUncontrolledChangelist(TArray<FString> && InFilenames,TMap<FUncontrolledChangelist,TArray<FString>> & OutUncontrolledChangelistToFilenames) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990618)

Комментарий исходника

```
Groups the given files by their associated Uncontrolled Changelist and returns the groupings in the given map.
Any of the files that are not already associated with an Uncontrolled Changelist will be added to the default Uncontrolled Changelist's group.
```

<a id="sym-990733"></a>

## FUncontrolledChangelistsModule::HasCustomProjectFilter

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 250 · prototype

```
UE_API bool FUncontrolledChangelistsModule::HasCustomProjectFilter() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990648)

Комментарий исходника

```
True if we have custom projects and calling DoesFilePassCustomProjectFilter could ever return something aside from true.
```

<a id="sym-990734"></a>

## FUncontrolledChangelistsModule::DoesFilePassCustomProjectFilter

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 255 · prototype

```
UE_API bool FUncontrolledChangelistsModule::DoesFilePassCustomProjectFilter(const FString & InFilename) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990649)

Комментарий исходника

```
Run the given file through the filter for all known custom projects.
```

<a id="sym-990735"></a>

## FUncontrolledChangelistsModule::DoesFilePassCustomProjectFilter

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 260 · prototype

```
UE_API bool FUncontrolledChangelistsModule::DoesFilePassCustomProjectFilter(const FString & InFilename,const FSourceControlProjectInfo & Project)
```

[Разбор связанной реализации](symbols-0991.md#sym-990650)

Комментарий исходника

```
Run the given file through the filter for the given custom project.
```

<a id="sym-990736"></a>

## FUncontrolledChangelistsModule::SaveState

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 265 · prototype

```
UE_API void FUncontrolledChangelistsModule::SaveState()
```

[Разбор связанной реализации](symbols-0991.md#sym-990651)

Комментарий исходника

```
Saves the state of UncontrolledChangelists to Json for persistency.
```

<a id="sym-990737"></a>

## FUncontrolledChangelistsModule::LoadState

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 270 · prototype

```
UE_API void FUncontrolledChangelistsModule::LoadState()
```

[Разбор связанной реализации](symbols-0991.md#sym-990654)

Комментарий исходника

```
Restores the previously saved state from Json.
```

<a id="sym-990738"></a>

## FUncontrolledChangelistsModule::RequestReloadState

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 275 · prototype

```
UE_API void FUncontrolledChangelistsModule::RequestReloadState()
```

[Разбор связанной реализации](symbols-0991.md#sym-990656)

Комментарий исходника

```
Request that ReloadState be called at the end of the current frame.
```

<a id="sym-990739"></a>

## FUncontrolledChangelistsModule::ReloadState

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 280 · prototype

```
UE_API void FUncontrolledChangelistsModule::ReloadState()
```

[Разбор связанной реализации](symbols-0991.md#sym-990657)

Комментарий исходника

```
Reload the state of the UncontrolledChangelists when ISourceControlModule::GetCustomProjects changes.
```

<a id="sym-990740"></a>

## FUncontrolledChangelistsModule::SanitizeState

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 285 · prototype

```
UE_API void FUncontrolledChangelistsModule::SanitizeState()
```

[Разбор связанной реализации](symbols-0991.md#sym-990658)

Комментарий исходника

```
Removes any duplicated files across changelists
```

<a id="sym-990741"></a>

## FUncontrolledChangelistsModule::OnEndFrame

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 290 · prototype

```
UE_API void FUncontrolledChangelistsModule::OnEndFrame()
```

[Разбор связанной реализации](symbols-0991.md#sym-990639)

Комментарий исходника

```
Called on End of frame. Calls SaveState if needed.
```

<a id="sym-990742"></a>

## FUncontrolledChangelistsModule::OnEnabled

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 295 · prototype

```
UE_API void FUncontrolledChangelistsModule::OnEnabled()
```

[Разбор связанной реализации](symbols-0991.md#sym-990599)

Комментарий исходника

```
Called when the uncontrolled changelist feature switches to an enabled state.
```

<a id="sym-990743"></a>

## FUncontrolledChangelistsModule::OnDisabled

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 300 · prototype

```
UE_API void FUncontrolledChangelistsModule::OnDisabled()
```

[Разбор связанной реализации](symbols-0991.md#sym-990601)

Комментарий исходника

```
Called when the uncontrolled changelist feature switches to a disabled state.
```

<a id="sym-990744"></a>

## FUncontrolledChangelistsModule::StartAssetDiscovery

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 306 · prototype

```
UE_API void FUncontrolledChangelistsModule::StartAssetDiscovery()
```

[Разбор связанной реализации](symbols-0991.md#sym-990640)

Комментарий исходника

```
Start a new DiscoverAssetsTask for the current state.
@note InitialScanEvent must be null before calling this, and there shouldn't be any existing DiscoverAssetsTask running.
```

<a id="sym-990745"></a>

## FUncontrolledChangelistsModule::StopAssetDiscovery

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 311 · prototype

```
UE_API void FUncontrolledChangelistsModule::StopAssetDiscovery()
```

[Разбор связанной реализации](symbols-0991.md#sym-990641)

Комментарий исходника

```
Stop the current DiscoverAssetsTask, if any.
```

<a id="sym-990746"></a>

## FUncontrolledChangelistsModule::IsStopAssetDiscoveryRequested

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 316 · prototype

```
UE_API bool FUncontrolledChangelistsModule::IsStopAssetDiscoveryRequested() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990642)

Комментарий исходника

```
Used by the task to query whether we're waiting for it to finish in StopAssetDiscovery.
```

<a id="sym-990747"></a>

## FUncontrolledChangelistsModule::GetPersistentFilePath

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 322 · prototype

```
UE_API FString FUncontrolledChangelistsModule::GetPersistentFilePath(const FString & SubProjectName) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990660)

Комментарий исходника

```
Helper returning the location of the file used for persistency.
@return 	A string containing the filepath.
```

<a id="sym-990748"></a>

## FUncontrolledChangelistsModule::OnStateChanged

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 325 · prototype

```
UE_API void FUncontrolledChangelistsModule::OnStateChanged()
```

[Разбор связанной реализации](symbols-0991.md#sym-990638)

Комментарий исходника

```
Called when a state changed either in the module or an Uncontrolled Changelist.
```

<a id="sym-990749"></a>

## FUncontrolledChangelistsModule::CleanAssetsCaches

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 328 · prototype

```
UE_API void FUncontrolledChangelistsModule::CleanAssetsCaches()
```

[Разбор связанной реализации](symbols-0991.md#sym-990643)

Комментарий исходника

```
Removes from asset caches files already present in Uncontrolled Changelists
```

<a id="sym-990750"></a>

## FUncontrolledChangelistsModule::AddFilesToUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 337 · prototype

```
UE_API bool FUncontrolledChangelistsModule::AddFilesToUncontrolledChangelist(const FUncontrolledChangelist & InUncontrolledChangelist,const TArray<FString> & InFilenames,const FUncontrolledChangelistState::ECheckFlags InCheckFlags)
```

[Разбор связанной реализации](symbols-0991.md#sym-990644)

Комментарий исходника

```
Try to add the provided filenames to the given Uncontrolled Changelist.
@param	InUncontrolledChangelist	The Uncontrolled Changelist to add to.
@param	InFilenames 				The files to add.
@param	InCheckFlags 				The required checks to check the file against before adding.
@return	True files have been added.
```

<a id="sym-990751"></a>

## FUncontrolledChangelistsModule::RemoveFilesFromUncontrolledChangelist

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 345 · prototype

```
UE_API bool FUncontrolledChangelistsModule::RemoveFilesFromUncontrolledChangelist(const FUncontrolledChangelist & InUncontrolledChangelist,const TArray<FString> & InFilenames)
```

[Разбор связанной реализации](symbols-0991.md#sym-990645)

Комментарий исходника

```
Try to remove the provided filenames from the given Uncontrolled Changelist.
@param	InUncontrolledChangelist	The Uncontrolled Changelist to remove from.
@param	InFilenames 				The files to remove.
@return	True files have been removed.
```

<a id="sym-990752"></a>

## FUncontrolledChangelistsModule::GetDefaultUncontrolledChangelistState

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 348 · prototype

```
UE_API FUncontrolledChangelistStateRef FUncontrolledChangelistsModule::GetDefaultUncontrolledChangelistState()
```

[Разбор связанной реализации](symbols-0991.md#sym-990646)

Комментарий исходника

```
Returns the default Uncontrolled Changelist state, creates it if it does not exist.
```

<a id="sym-990753"></a>

## FUncontrolledChangelistsModule::GetUncontrolledChangelistState

Source/Developer/UncontrolledChangelists/Public/UncontrolledChangelistsModule.h, строка 355 · prototype

```
UE_API FUncontrolledChangelistStatePtr FUncontrolledChangelistsModule::GetUncontrolledChangelistState(const FUncontrolledChangelist & InUncontrolledChangelist)
```

[Разбор связанной реализации](symbols-0991.md#sym-990647)

Комментарий исходника

```
Returns the given Uncontrolled Changelist state if it exists.
If the given Uncontrolled Changelist is the default one and it does not exist, then it will be created and returned.
Otherwise, if not the default Uncontrolled Changelist, then nullptr will be returned if it does not exist.
```

<a id="sym-990754"></a>

## FUndoHistoryModule::StartupModule

Source/Developer/UndoHistory/Private/UndoHistoryModule.cpp, строка 7 · function

```
void FUndoHistoryModule::StartupModule()
```

AST · строки 7–8

```
8 Пустое тело функции.
```

<a id="sym-990755"></a>

## FUndoHistoryModule::ShutdownModule

Source/Developer/UndoHistory/Private/UndoHistoryModule.cpp, строка 10 · function

```
void FUndoHistoryModule::ShutdownModule()
```

AST · строки 10–11

```
11 Пустое тело функции.
```

<a id="sym-990756"></a>

## FUndoHistoryModule::SupportsDynamicReloading

Source/Developer/UndoHistory/Private/UndoHistoryModule.cpp, строка 13 · function

```
bool FUndoHistoryModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 13–16

```
15 Возвращает true
```

<a id="sym-990757"></a>

## IMPLEMENT_MODULE

Source/Developer/UndoHistory/Private/UndoHistoryModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FUndoHistoryModule,UndoHistory)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-990758"></a>

## FUndoHistoryModule::StartupModule

Source/Developer/UndoHistory/Private/UndoHistoryModule.h, строка 16 · prototype

```
void FUndoHistoryModule::StartupModule()
```

[Разбор связанной реализации](symbols-0991.md#sym-990754)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-990759"></a>

## FUndoHistoryModule::ShutdownModule

Source/Developer/UndoHistory/Private/UndoHistoryModule.h, строка 17 · prototype

```
void FUndoHistoryModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0991.md#sym-990755)

<a id="sym-990760"></a>

## FUndoHistoryModule::SupportsDynamicReloading

Source/Developer/UndoHistory/Private/UndoHistoryModule.h, строка 18 · prototype

```
bool FUndoHistoryModule::SupportsDynamicReloading()
```

[Разбор связанной реализации](symbols-0991.md#sym-990756)

<a id="sym-990761"></a>

## UE::UndoHistory::FClassLookupReflectionDataProvider::HasClassDisplayName

Source/Developer/UndoHistory/Private/Widgets/ClassLookupReflectionDataProvider.cpp, строка 11 · function

```
bool UE::UndoHistory::FClassLookupReflectionDataProvider::HasClassDisplayName(const FSoftClassPath & ClassPath) const
```

AST · строки 11–14

```
13 Возвращает LookUpClass(ClassPath).IsSet()
```

<a id="sym-990762"></a>

## UE::UndoHistory::FClassLookupReflectionDataProvider::GetClassDisplayName

Source/Developer/UndoHistory/Private/Widgets/ClassLookupReflectionDataProvider.cpp, строка 16 · function

```
TOptional<FString> UE::UndoHistory::FClassLookupReflectionDataProvider::GetClassDisplayName(const FSoftClassPath & ClassPath) const
```

AST · строки 16–20

```
18 Объявляет — const TOptional<TNonNullPtr<UClass>> Class = LookUpClass(ClassPath);
19 Возвращает Class ? (*Class)->GetName() : TOptional<FString>{}
```

<a id="sym-990763"></a>

## UE::UndoHistory::FClassLookupReflectionDataProvider::GetPropertyReflectionData

Source/Developer/UndoHistory/Private/Widgets/ClassLookupReflectionDataProvider.cpp, строка 22 · function

```
TOptional<FPropertyReflectionData> UE::UndoHistory::FClassLookupReflectionDataProvider::GetPropertyReflectionData(const FSoftClassPath & ClassPath,FName PropertyName) const
```

AST · строки 22–34

```
24 Если (const TOptional<TNonNullPtr<FProperty>> Property = LookUpProperty(ClassPath, PropertyName))
26   Объявляет — FPropertyReflectionData Result{};
27   Записывает в Result.PropertyType значение GetPropertyType(**Property)
28   Вызывает (*Property)->GetCPPMacroType(Result.CppMacroType)
29   Записывает в Result.TypeName значение (*Property)->GetClass()->GetName()
30   Записывает в Result.PropertyFlags значение (*Property)->PropertyFlags
31   Возвращает Result
33 Возвращает {}
```

<a id="sym-990764"></a>

## UE::UndoHistory::FClassLookupReflectionDataProvider::LookUpClass

Source/Developer/UndoHistory/Private/Widgets/ClassLookupReflectionDataProvider.cpp, строка 36 · function

```
TOptional<TNonNullPtr<UClass>> UE::UndoHistory::FClassLookupReflectionDataProvider::LookUpClass(const FSoftClassPath & ClassPath) const
```

AST · строки 36–40

```
38 Объявляет — UClass* Class = LoadObject<UClass>(nullptr, *ClassPath.ToString());
39 Возвращает LIKELY(Class) ? TOptional<TNonNullPtr<UClass>>{ Class } : TOptional<TNonNullPtr<UClass>>{}
```

<a id="sym-990765"></a>

## UE::UndoHistory::FClassLookupReflectionDataProvider::LookUpProperty

Source/Developer/UndoHistory/Private/Widgets/ClassLookupReflectionDataProvider.cpp, строка 42 · function

```
TOptional<TNonNullPtr<FProperty>> UE::UndoHistory::FClassLookupReflectionDataProvider::LookUpProperty(const FSoftClassPath & ClassPath,FName PropertyName) const
```

AST · строки 42–50

```
44 Если (const TOptional<TNonNullPtr<UClass>> Class = LookUpClass(ClassPath))
46   Объявляет — FProperty* Property = (*Class)->FindPropertyByName(PropertyName);
47   Возвращает LIKELY(Property) ? TOptional<TNonNullPtr<FProperty>>{ Property } : TOptional<TNonNullPtr<FProperty>>{}
49 Возвращает {}
```

<a id="sym-990766"></a>

## UE::UndoHistory::CreateDefaultReflectionProvider

Source/Developer/UndoHistory/Private/Widgets/ClassLookupReflectionDataProvider.cpp, строка 52 · function

```
TSharedRef<IReflectionDataProvider> UE::UndoHistory::CreateDefaultReflectionProvider()
```

AST · строки 52–55

```
54 Возвращает MakeShared<FClassLookupReflectionDataProvider>()
```

<a id="sym-990767"></a>

## UE::UndoHistory::FClassLookupReflectionDataProvider::GetPropertyType

Source/Developer/UndoHistory/Private/Widgets/ClassLookupReflectionDataProvider.cpp, строка 57 · function

```
EPropertyType UE::UndoHistory::FClassLookupReflectionDataProvider::GetPropertyType(const FProperty & Property) const
```

AST · строки 57–76

```
59 Если (CastField<FObjectPropertyBase>(&Property))
61   Возвращает EPropertyType::ObjectProperty
63 Если (CastField<FStructProperty>(&Property))
65   Возвращает EPropertyType::StructProperty
67 Если (CastField<FEnumProperty>(&Property))
69   Возвращает EPropertyType::EnumProperty
71 Если (CastField<FArrayProperty>(&Property))
73   Возвращает EPropertyType::StructProperty
75 Возвращает EPropertyType::Other
```

<a id="sym-990768"></a>

## UE::UndoHistory::FClassLookupReflectionDataProvider::HasClassDisplayName

Source/Developer/UndoHistory/Private/Widgets/ClassLookupReflectionDataProvider.h, строка 17 · prototype

```
bool UE::UndoHistory::FClassLookupReflectionDataProvider::HasClassDisplayName(const FSoftClassPath & ClassPath) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990761)

Комментарий исходника

```
~ Begin IReflectionDataProvider Interface
```

<a id="sym-990769"></a>

## UE::UndoHistory::FClassLookupReflectionDataProvider::GetClassDisplayName

Source/Developer/UndoHistory/Private/Widgets/ClassLookupReflectionDataProvider.h, строка 18 · prototype

```
TOptional<FString> UE::UndoHistory::FClassLookupReflectionDataProvider::GetClassDisplayName(const FSoftClassPath & ClassPath) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990762)

<a id="sym-990770"></a>

## UE::UndoHistory::FClassLookupReflectionDataProvider::SupportsGetPropertyReflectionData

Source/Developer/UndoHistory/Private/Widgets/ClassLookupReflectionDataProvider.h, строка 19 · function

```
bool UE::UndoHistory::FClassLookupReflectionDataProvider::SupportsGetPropertyReflectionData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-990771"></a>

## UE::UndoHistory::FClassLookupReflectionDataProvider::GetPropertyReflectionData

Source/Developer/UndoHistory/Private/Widgets/ClassLookupReflectionDataProvider.h, строка 20 · prototype

```
TOptional<FPropertyReflectionData> UE::UndoHistory::FClassLookupReflectionDataProvider::GetPropertyReflectionData(const FSoftClassPath & ClassPath,FName PropertyName) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990763)

<a id="sym-990772"></a>

## UE::UndoHistory::FClassLookupReflectionDataProvider::LookUpClass

Source/Developer/UndoHistory/Private/Widgets/ClassLookupReflectionDataProvider.h, строка 25 · prototype

```
TOptional<TNonNullPtr<UClass>> UE::UndoHistory::FClassLookupReflectionDataProvider::LookUpClass(const FSoftClassPath & ClassPath) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990764)

<a id="sym-990773"></a>

## UE::UndoHistory::FClassLookupReflectionDataProvider::LookUpProperty

Source/Developer/UndoHistory/Private/Widgets/ClassLookupReflectionDataProvider.h, строка 26 · prototype

```
TOptional<TNonNullPtr<FProperty>> UE::UndoHistory::FClassLookupReflectionDataProvider::LookUpProperty(const FSoftClassPath & ClassPath,FName PropertyName) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990765)

<a id="sym-990774"></a>

## UE::UndoHistory::FClassLookupReflectionDataProvider::GetPropertyType

Source/Developer/UndoHistory/Private/Widgets/ClassLookupReflectionDataProvider.h, строка 27 · prototype

```
EPropertyType UE::UndoHistory::FClassLookupReflectionDataProvider::GetPropertyType(const FProperty & Property) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990767)

<a id="sym-990775"></a>

## TransactionDetailsUI::CreateIconSpacer

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 34 · function

```
TSharedRef<SWidget> TransactionDetailsUI::CreateIconSpacer()
```

AST · строки 34–39

```
36 Возвращает SNew(SBox) .WidthOverride(16) .HeightOverride(16)
```

<a id="sym-990776"></a>

## TransactionDetailsUI::CreateRenameIcon

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 41 · function

```
TSharedRef<SWidget> TransactionDetailsUI::CreateRenameIcon(const FName OriginalName)
```

AST · строки 41–47

```
43 Возвращает SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Edit")) .ToolTipText(FText::Format(LOCTEXT("RenameChangeToolTip", "Renamed.\nOriginal Name: {0}"), FText::FromName(OriginalName))) .ColorAndOpacity(FSlateColor::UseForeground())
```

<a id="sym-990777"></a>

## TransactionDetailsUI::CreateOuterChangeIcon

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 49 · function

```
TSharedRef<SWidget> TransactionDetailsUI::CreateOuterChangeIcon(const FName OriginalOuter)
```

AST · строки 49–55

```
51 Возвращает SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.CircleArrowUp")) .ToolTipText(FText::Format(LOCTEXT("OuterChangeToolTip", "Has an outer change.\nOriginal Outer: {0}"), FText::FromName(OriginalOuter))) .ColorAndOpacity(FSlateColor::UseForeground())
```

<a id="sym-990778"></a>

## TransactionDetailsUI::CreatePendingKillIcon

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 57 · function

```
TSharedRef<SWidget> TransactionDetailsUI::CreatePendingKillIcon()
```

AST · строки 57–63

```
59 Возвращает SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.FilledCircle")) .ToolTipText(LOCTEXT("PendingKillToolTip", "Has a pending kill change.")) .ColorAndOpacity(FSlateColor::UseForeground())
```

<a id="sym-990779"></a>

## TransactionDetailsUI::CreateNonPropertyChangeIcon

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 65 · function

```
TSharedRef<SWidget> TransactionDetailsUI::CreateNonPropertyChangeIcon()
```

AST · строки 65–71

```
67 Возвращает SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) .ToolTipText(LOCTEXT("NonPropertyChangeToolTip", "Has a non-property change.")) .ColorAndOpacity(FSlateColor::UseForeground())
```

<a id="sym-990780"></a>

## TransactionDetailsUI::CreateAnnotationIcon

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 73 · function

```
TSharedRef<SWidget> TransactionDetailsUI::CreateAnnotationIcon()
```

AST · строки 73–79

```
75 Возвращает SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Info")) .ToolTipText(LOCTEXT("AnnotationToolTip", "Has an annotation.")) .ColorAndOpacity(FSlateColor::UseForeground())
```

<a id="sym-990781"></a>

## SUndoHistoryDetailsRow::SLATE_BEGIN_ARGS

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 91 · function

```
SUndoHistoryDetailsRow::SLATE_BEGIN_ARGS(SUndoHistoryDetailsRow)
```

AST · строки 91–93

```
92 Инициализирует — : _TransactionEvent(nullptr)
93 Пустое тело функции.
```

<a id="sym-990782"></a>

## SUndoHistoryDetailsRow::Construct

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 107 · function

```
void SUndoHistoryDetailsRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 107–115

```
109 Записывает в TransactionEvent значение InArgs._TransactionEvent
110 Записывает в Name значение InArgs._Name
111 Записывает в Type значение InArgs._Type
112 Записывает в FilterText значение InArgs._FilterText
114 Вызывает SMultiColumnTableRow<TSharedPtr<int32> >::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-990783"></a>

## SUndoHistoryDetailsRow::GenerateWidgetForColumn

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 120 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SUndoHistoryDetailsRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 120–164

```
122 Если (ColumnName == TransactionDetailsUI::NameLabel)
124   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(8) .ShouldDrawWires(true) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(FText::FromString(Name)) .HighlightText(FilterText) ]
142 Иначе
142   Если (ColumnName == TransactionDetailsUI::TypeLabel)
144     Возвращает SNew(STextBlock) .Text(FText::FromString(Type))
147   Иначе
147     Если (ColumnName == TransactionDetailsUI::ChangeFlagsLabel)
149       Если (!TransactionEvent.IsValid())
151         Возвращает SNullWidget::NullWidget
154       Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(2.0f, 0.0f)) [ CreateFlagBox() ]
163 Возвращает SNullWidget::NullWidget
```

<a id="sym-990784"></a>

## SUndoHistoryDetailsRow::CreateFlagBox

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 168 · function

```
TSharedRef<SHorizontalBox> SUndoHistoryDetailsRow::CreateFlagBox()
```

AST · строки 168–203

```
170 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
172 Операция — HorizontalBox->AddSlot() .Padding(FMargin(2.0f, 0.0f)) [ TransactionEvent->HasNameChange() ? TransactionDetailsUI::CreateRenameIcon(TransactionEvent->GetOriginalObjectName()) : TransactionDetailsUI::CreateIconSpacer() ]
178 Операция — HorizontalBox->AddSlot() .Padding(FMargin(2.0f, 0.0f)) [ TransactionEvent->HasOuterChange() ? TransactionDetailsUI::CreateOuterChangeIcon(TransactionEvent->GetOriginalObjectOuterPathName()) : TransactionDetailsUI::CreateIconSpacer() ]
184 Операция — HorizontalBox->AddSlot() .Padding(FMargin(2.0f, 0.0f)) [ TransactionEvent->HasPendingKillChange() ? TransactionDetailsUI::CreatePendingKillIcon() : TransactionDetailsUI::CreateIconSpacer() ]
190 Операция — HorizontalBox->AddSlot() .Padding(FMargin(2.0f, 0.0f)) [ TransactionEvent->HasNonPropertyChanges() ? TransactionDetailsUI::CreateNonPropertyChangeIcon() : TransactionDetailsUI::CreateIconSpacer() ]
196 Операция — HorizontalBox->AddSlot() .Padding(FMargin(2.0f, 0.0f)) [ TransactionEvent->GetAnnotation().IsValid() ? TransactionDetailsUI::CreateAnnotationIcon() : TransactionDetailsUI::CreateIconSpacer() ]
202 Возвращает HorizontalBox
```

<a id="sym-990785"></a>

## SUndoHistoryDetails::Construct

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 214 · function

```
void SUndoHistoryDetails::Construct(const FArguments & InArgs,TSharedRef<UE::UndoHistory::IReflectionDataProvider> InReflectionData)
```

AST · строки 214–326

```
216 Записывает в ReflectionData значение MoveTemp(InReflectionData)
218 Объявляет — auto FilterDelegate = FTreeItemTextFilter::FItemToStringArray::CreateSP(this, &SUndoHistoryDetails::PopulateSearchStrings);
219 Записывает в SearchBoxFilter значение MakeShared<FTreeItemTextFilter>(FilterDelegate)
220 Вызывает SearchBoxFilter->OnChanged().AddSP(this, &SUndoHistoryDetails::FullRefresh)
222 Записывает в bNeedsRefresh значение true
223 Записывает в bNeedsExpansion значение false
225 Объявляет — const auto OnGetChildren = [](FUndoDetailsTreeNodePtr InNode, TArray<FUndoDetailsTreeNodePtr> & OutChildren) { OutChildren = InNode->Children; };
229 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(4.0f, 1.0f)) [ SNew(SVerticalBox) .Clipping(EWidgetClipping::ClipToBounds) .Visibility(this, &SUndoHistoryDetails::HandleDetailsVisibility) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 4.0f)) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(0.0f, 1.0f)) [ SNew(SGridPanel) + SGridPanel::Slot(0, 0) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text(LOCTEXT("TransactionActionLabel", "Action:")) ] + SGridPanel::Slot(1, 0) .Padding(16.0f, 0.0f, 8.0f, 0.0f) [ SNew(STextBlock) .Text(this, &SUndoHistoryDetails::HandleTransactionName) ] + SGridPanel::Slot(0, 1) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text(LOCTEXT("TransactionIdLabel", "Transaction Id:")) ] + SGridPanel::Slot(1, 1) .Padding(16.0f, 4.0f, 8.0f, 0.0f) [ SNew(SHyperlink) .ToolTipText(NSLOCTEXT("SUndoHistoryDetails", "ClickToCopy", "Click to copy ID.")) .Text(this, &SUndoHistoryDetails::HandleTransactionId) .OnNavigate(this, &SUndoHistoryDetails::HandleTransactionIdNavigate) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 5.0f)) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Horizontal) ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 3.0f)) .AutoHeight() [ SAssignNew(FilterTextBoxWidget, SSearchBox) .HintText(LOCTEXT("FilterSearch", "Search...")) .ToolTipText(LOCTEXT("FilterSearchHint", "Type here to search for a modified object or property.")) .OnTextChanged(this, &SUndoHistoryDetails::OnFilterTextChanged) ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(FMargin(0.0f, 4.0f)) [ SAssignNew(ChangedObjectsTreeView, STreeView<FUndoDetailsTreeNodePtr>) .TreeItemsSource(&FilteredChangedObjects) .OnGenerateRow(this, &SUndoHistoryDetails::HandleGenerateRow) .OnGetChildren_Static(OnGetChildren) .SelectionMode(ESelectionMode::Single) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(TransactionDetailsUI::NameLabel) .FillWidth(40.0f) .DefaultLabel(LOCTEXT("NameColumnHeaderName", "Modified objects and properties")) + SHeaderRow::Column(TransactionDetailsUI::TypeLabel) .FillWidth(20.0f) .ShouldGenerateWidget(SupportsTypeRow()) .DefaultLabel(LOCTEXT("TypeColumnHeaderName", "Type")) + SHeaderRow::Column(TransactionDetailsUI::ChangeFlagsLabel) .FillWidth(15.0f) .DefaultLabel(LOCTEXT("ChangeFlagsHeaderName", "Change Flags")) ) ] ] ]
```

<a id="sym-990786"></a>

## SUndoHistoryDetails::Construct::__anon4840ea530102

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 226 · function

```
SUndoHistoryDetails::Construct::__anon4840ea530102(FUndoDetailsTreeNodePtr InNode, TArray<FUndoDetailsTreeNodePtr> & OutChildren)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — []
227 Записывает в OutChildren значение InNode->Children
```

<a id="sym-990787"></a>

## SUndoHistoryDetails::Tick

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 328 · function

```
void SUndoHistoryDetails::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 328–334

```
330 Если (bNeedsRefresh)
332   Вызывает Populate()
```

<a id="sym-990788"></a>

## SUndoHistoryDetails::SetSelectedTransaction

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 336 · function

```
void SUndoHistoryDetails::SetSelectedTransaction(const FTransactionDiff & InTransactionDiff)
```

AST · строки 336–359

```
338 Вызывает ChangedObjects.Reset()
340 Записывает в TransactionName значение FText::FromString(InTransactionDiff.TransactionTitle)
341 Записывает в TransactionId значение FText::FromString(InTransactionDiff.TransactionId.ToString())
343 Перебор — for (const auto& ObjectIt : InTransactionDiff.DiffMap)
345   Объявляет — const FSoftClassPath ClassPath = ObjectIt.Value->GetOriginalObjectClassPathName().ToString();
346   Если (ReflectionData->HasClassDisplayName(ClassPath))
348     Вызывает ChangedObjects.Emplace(CreateTreeNode(ObjectIt.Key.ToString(), ClassPath, ObjectIt.Value))
353 Вызывает ChangedObjects.StableSort([](const FUndoDetailsTreeNodePtr& A, const FUndoDetailsTreeNodePtr& B) { return A->PathDepth < B->PathDepth; })
358 Вызывает Populate()
```

<a id="sym-990789"></a>

## SUndoHistoryDetails::SetSelectedTransaction::__anon4840ea530202

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 354 · function

```
SUndoHistoryDetails::SetSelectedTransaction::__anon4840ea530202(const FUndoDetailsTreeNodePtr& A, const FUndoDetailsTreeNodePtr& B)
```

Лямбда AST · строки 354–356

```
353 Захват лямбды — []
355 Возвращает A->PathDepth < B->PathDepth
```

<a id="sym-990790"></a>

## SUndoHistoryDetails::Reset

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 361 · function

```
void SUndoHistoryDetails::Reset()
```

AST · строки 361–365

```
363 Вызывает ChangedObjects.Reset()
364 Вызывает ChangedObjectsTreeView->RequestTreeRefresh()
```

<a id="sym-990791"></a>

## SUndoHistoryDetails::CreateTreeNode

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 367 · function

```
SUndoHistoryDetails::FUndoDetailsTreeNodePtr SUndoHistoryDetails::CreateTreeNode(const FString & InObjectPathName,const FSoftClassPath & InObjectClass,const TSharedPtr<FTransactionObjectEvent> & InEvent) const
```

AST · строки 367–391

```
369 Объявляет — const TOptional<FString> ClassName = ReflectionData->GetClassDisplayName(InObjectClass);
370 Вызывает check(ClassName)
372 Объявляет — int32 ObjectPathDepth = 0;
374 Объявляет — constexpr FAsciiSet PathSepratorCharacters(".:");
375 Цикл — for (const TCHAR* It = *InObjectPathName; *It != 0; It = FAsciiSet::FindFirstOrEnd(It + 1, PathSepratorCharacters))
377   Операция — ++ObjectPathDepth
381 Объявляет — FUndoDetailsTreeNodePtr ObjectNode = MakeShared<FUndoDetailsTreeNode>(FPackageName::ObjectPathToObjectName(InObjectPathName), *ClassName, FText::AsCultureInvariant(InObjectPathName), InEvent, ObjectPathDepth);
383 Объявляет — TArray<FUndoHistoryUtils::FBasicPropertyInfo> BasicPropertyInfo = FUndoHistoryUtils::GetChangedPropertiesInfo(*ReflectionData, InObjectClass, InEvent->GetChangedProperties());
385 Перебор — for (const auto& It : BasicPropertyInfo)
387   Вызывает ObjectNode->Children.Emplace(MakeShared<FUndoDetailsTreeNode>(It.PropertyName, It.PropertyType, CreateToolTipText(It.PropertyFlags)))
390 Возвращает ObjectNode
```

<a id="sym-990792"></a>

## SUndoHistoryDetails::CreateToolTipText

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 393 · function

```
FText SUndoHistoryDetails::CreateToolTipText(EPropertyFlags InFlags) const
```

AST · строки 393–404

```
395 Если (InFlags == CPF_None)
397   Возвращает {}
400 Объявляет — FString ToolTipString = TEXT("Flags:\n");
401 Обновляет ToolTipString операцией += с FString::Join(ParsePropertyFlags(InFlags), TEXT("\n"))
403 Возвращает FText::FromString(MoveTemp(ToolTipString))
```

<a id="sym-990793"></a>

## SUndoHistoryDetails::SupportsTypeRow

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 406 · function

```
bool SUndoHistoryDetails::SupportsTypeRow() const
```

Возвращает результат ReflectionData->SupportsGetPropertyReflectionData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает ReflectionData->SupportsGetPropertyReflectionData()
```

<a id="sym-990794"></a>

## SUndoHistoryDetails::OnFilterTextChanged

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 411 · function

```
void SUndoHistoryDetails::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 411–415

```
413 Вызывает SearchBoxFilter->SetRawFilterText(InFilterText)
414 Вызывает FilterTextBoxWidget->SetError(SearchBoxFilter->GetFilterErrorText())
415 Операция — ;
```

<a id="sym-990795"></a>

## SUndoHistoryDetails::FullRefresh

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 417 · function

```
void SUndoHistoryDetails::FullRefresh()
```

AST · строки 417–421

```
419 Записывает в bNeedsExpansion значение !SearchBoxFilter->GetRawFilterText().IsEmpty()
420 Записывает в bNeedsRefresh значение true
```

<a id="sym-990796"></a>

## SUndoHistoryDetails::PopulateSearchStrings

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 423 · function

```
void SUndoHistoryDetails::PopulateSearchStrings(const FString & InItemName,TArray<FString> & OutSearchStrings) const
```

Передаёт управление OutSearchStrings.Add с аргументами InItemName. Сам вызов записан как отдельная инструкция.

AST · строки 423–426

```
425 Вызывает OutSearchStrings.Add(InItemName)
```

<a id="sym-990797"></a>

## SUndoHistoryDetails::Populate

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 428 · function

```
void SUndoHistoryDetails::Populate()
```

AST · строки 428–456

```
430 Вызывает FilteredChangedObjects.Reset()
432 Перебор — for (const auto& ChangedObject : ChangedObjects)
434   Объявляет — FUndoDetailsTreeNodePtr ObjectNode = MakeShared<FUndoDetailsTreeNode>(*ChangedObject);
436   Вызывает ObjectNode->Children.Reset()
438   Перебор — for (const auto& ChangedProperty : ChangedObject->Children)
440     Если (SearchBoxFilter->PassesFilter(ChangedProperty->Name))
442       Вызывает ObjectNode->Children.Add(ChangedProperty)
446   Если (ObjectNode->Children.Num() != 0 || SearchBoxFilter->PassesFilter(ObjectNode->Name))
448     Вызывает FilteredChangedObjects.Add(ObjectNode)
449     Вызывает ChangedObjectsTreeView->SetItemExpansion(ObjectNode, bNeedsExpansion)
453 Вызывает ChangedObjectsTreeView->RequestTreeRefresh()
455 Записывает в bNeedsRefresh значение false
```

<a id="sym-990798"></a>

## SUndoHistoryDetails::HandleGenerateRow

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 458 · function

```
TSharedRef<ITableRow> SUndoHistoryDetails::HandleGenerateRow(FUndoDetailsTreeNodePtr InNode,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 458–466

```
460 Возвращает SNew(SUndoHistoryDetailsRow, OwnerTable) .Name(InNode->Name) .Type(InNode->Type) .FilterText(this, &SUndoHistoryDetails::HandleGetFilterHighlightText) .ToolTipText(InNode->ToolTip) .TransactionEvent(InNode->TransactionEvent)
```

<a id="sym-990799"></a>

## SUndoHistoryDetails::HandleGetFilterHighlightText

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 468 · function

```
FText SUndoHistoryDetails::HandleGetFilterHighlightText() const
```

Возвращает результат SearchBoxFilter->GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–471

```
470 Возвращает SearchBoxFilter->GetRawFilterText()
```

<a id="sym-990800"></a>

## SUndoHistoryDetails::HandleDetailsVisibility

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 473 · function

```
EVisibility SUndoHistoryDetails::HandleDetailsVisibility() const
```

AST · строки 473–476

```
475 Возвращает ChangedObjects.Num() > 0 ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-990801"></a>

## SUndoHistoryDetails::HandleTransactionName

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 478 · function

```
FText SUndoHistoryDetails::HandleTransactionName() const
```

AST · строки 478–481

```
480 Возвращает TransactionName
```

<a id="sym-990802"></a>

## SUndoHistoryDetails::HandleTransactionId

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 483 · function

```
FText SUndoHistoryDetails::HandleTransactionId() const
```

AST · строки 483–486

```
485 Возвращает TransactionId
```

<a id="sym-990803"></a>

## SUndoHistoryDetails::HandleTransactionIdNavigate

Source/Developer/UndoHistory/Private/Widgets/SUndoHistoryDetails.cpp, строка 488 · function

```
void SUndoHistoryDetails::HandleTransactionIdNavigate()
```

AST · строки 488–491

```
490 Вызывает FPlatformApplicationMisc::ClipboardCopy(*TransactionId.ToString())
```

<a id="sym-990804"></a>

## FUndoHistoryUtils::FBasicPropertyInfo::FBasicPropertyInfo

Source/Developer/UndoHistory/Private/Widgets/UndoHistoryUtils.h, строка 20 · function

```
FUndoHistoryUtils::FBasicPropertyInfo::FBasicPropertyInfo(FString InPropertyName,FString InPropertyType=FString (),EPropertyFlags InPropertyFlags=CPF_None)
```

AST · строки 20–24

```
21 Инициализирует — : PropertyName(MoveTemp(InPropertyName)) , PropertyType(MoveTemp(InPropertyType)) , PropertyFlags(InPropertyFlags)
24 Пустое тело функции.
```

<a id="sym-990805"></a>

## FUndoHistoryUtils::GetChangedPropertiesInfo

Source/Developer/UndoHistory/Private/Widgets/UndoHistoryUtils.h, строка 27 · function

```
TArray<FBasicPropertyInfo> FUndoHistoryUtils::GetChangedPropertiesInfo(const UE::UndoHistory::IReflectionDataProvider & ReflectionData,const FSoftClassPath & InObjectClass,const TArray<FName> & InChangedProperties)
```

AST · строки 27–37

```
29 Если (ReflectionData.SupportsGetPropertyReflectionData())
31   Возвращает GetChangedPropertiesInfoUsingReflectionInterface(ReflectionData, InObjectClass, InChangedProperties)
33 Иначе
35   Возвращает GetChangedPropertiesWithoutReflectionInfo(InChangedProperties)
```

<a id="sym-990806"></a>

## FUndoHistoryUtils::GetChangedPropertiesInfoUsingReflectionInterface

Source/Developer/UndoHistory/Private/Widgets/UndoHistoryUtils.h, строка 41 · function

```
TArray<FBasicPropertyInfo> FUndoHistoryUtils::GetChangedPropertiesInfoUsingReflectionInterface(const UE::UndoHistory::IReflectionDataProvider & ReflectionData,const FSoftClassPath & InObjectClass,const TArray<FName> & InChangedProperties)
```

AST · строки 41–77

```
43 Объявляет — using namespace UE::UndoHistory;
44 Объявляет — TArray<FBasicPropertyInfo> Properties;
46 Перебор — for (const FName& PropertyName : InChangedProperties)
48   Если (TOptional<FPropertyReflectionData> PropertyData = ReflectionData.GetPropertyReflectionData(InObjectClass, PropertyName))
50     Объявляет — FString ClassName;
51     Если (PropertyData->PropertyType == UE::UndoHistory::EPropertyType::ObjectProperty || PropertyData->PropertyType == UE::UndoHistory::EPropertyType::StructProperty || PropertyData->PropertyType == UE::UndoHistory::EPropertyType::EnumProperty)
55       Записывает в ClassName значение PropertyData->CppMacroType
57     Иначе
57       Если (PropertyData->PropertyType == UE::UndoHistory::EPropertyType::ArrayProperty)
59         Записывает в ClassName значение PropertyData->CppMacroType
60         Записывает в ClassName значение FString::Printf(TEXT("TArray<%s>"), *ClassName)
62       Иначе
64         Записывает в ClassName значение PropertyData->TypeName
65         Вызывает ClassName.RemoveFromEnd("Property")
68     Вызывает Properties.Emplace(PropertyName.ToString(), MoveTemp(ClassName), PropertyData->PropertyFlags)
70   Иначе
72     Вызывает Properties.Emplace(PropertyName.ToString())
76 Возвращает Properties
```

<a id="sym-990807"></a>

## FUndoHistoryUtils::GetChangedPropertiesWithoutReflectionInfo

Source/Developer/UndoHistory/Private/Widgets/UndoHistoryUtils.h, строка 79 · function

```
TArray<FBasicPropertyInfo> FUndoHistoryUtils::GetChangedPropertiesWithoutReflectionInfo(const TArray<FName> & InChangedProperties)
```

AST · строки 79–87

```
81 Объявляет — TArray<FBasicPropertyInfo> Properties;
82 Перебор — for (const FName& PropertyName : InChangedProperties)
84   Вызывает Properties.Emplace(PropertyName.ToString())
86 Возвращает Properties
```

<a id="sym-990808"></a>

## IUndoHistoryModule::Get

Source/Developer/UndoHistory/Public/IUndoHistoryModule.h, строка 23 · function

```
IUndoHistoryModule & IUndoHistoryModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked<IUndoHistoryModule>("UndoHistory")
```

<a id="sym-990809"></a>

## IUndoHistoryModule::~IUndoHistoryModule

Source/Developer/UndoHistory/Public/IUndoHistoryModule.h, строка 33 · prototype

```
IUndoHistoryModule::~IUndoHistoryModule()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-990810"></a>

## UE::UndoHistory::IReflectionDataProvider::HasClassDisplayName

Source/Developer/UndoHistory/Public/Widgets/IReflectionDataProvider.h, строка 40 · prototype

```
bool UE::UndoHistory::IReflectionDataProvider::HasClassDisplayName(const FSoftClassPath & ClassPath) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-990811"></a>

## UE::UndoHistory::IReflectionDataProvider::GetClassDisplayName

Source/Developer/UndoHistory/Public/Widgets/IReflectionDataProvider.h, строка 42 · prototype

```
TOptional<FString> UE::UndoHistory::IReflectionDataProvider::GetClassDisplayName(const FSoftClassPath & ClassPath) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-990812"></a>

## UE::UndoHistory::IReflectionDataProvider::SupportsGetPropertyReflectionData

Source/Developer/UndoHistory/Public/Widgets/IReflectionDataProvider.h, строка 44 · prototype

```
bool UE::UndoHistory::IReflectionDataProvider::SupportsGetPropertyReflectionData() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-990813"></a>

## UE::UndoHistory::IReflectionDataProvider::GetPropertyReflectionData

Source/Developer/UndoHistory/Public/Widgets/IReflectionDataProvider.h, строка 46 · prototype

```
TOptional<FPropertyReflectionData> UE::UndoHistory::IReflectionDataProvider::GetPropertyReflectionData(const FSoftClassPath & ClassPath,FName PropertyName) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-990814"></a>

## UE::UndoHistory::IReflectionDataProvider::~IReflectionDataProvider

Source/Developer/UndoHistory/Public/Widgets/IReflectionDataProvider.h, строка 48 · prototype

```
UE::UndoHistory::IReflectionDataProvider::~IReflectionDataProvider()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-990815"></a>

## UE::UndoHistory::CreateDefaultReflectionProvider

Source/Developer/UndoHistory/Public/Widgets/IReflectionDataProvider.h, строка 52 · prototype

```
TSharedRef<IReflectionDataProvider> UE::UndoHistory::CreateDefaultReflectionProvider()
```

[Разбор связанной реализации](symbols-0991.md#sym-990766)

Комментарий исходника

```
Gets the default provider that just calls LoadObject. Works on editor builds. Will not work in most programs, like MultiUserServer.
```

<a id="sym-990816"></a>

## SUndoHistoryDetails::SLATE_BEGIN_ARGS

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 18 · function

```
SUndoHistoryDetails::SLATE_BEGIN_ARGS(SUndoHistoryDetails)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-990817"></a>

## SUndoHistoryDetails::Construct

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 28 · prototype

```
UE_API void SUndoHistoryDetails::Construct(const FArguments & InArgs,TSharedRef<UE::UndoHistory::IReflectionDataProvider> InReflectionData=UE::UndoHistory::CreateDefaultReflectionProvider ())
```

[Разбор связанной реализации](symbols-0991.md#sym-990785)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
```

<a id="sym-990818"></a>

## SUndoHistoryDetails::SetSelectedTransaction

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 33 · prototype

```
UE_API void SUndoHistoryDetails::SetSelectedTransaction(const struct FTransactionDiff & InTransactionDiff)
```

[Разбор связанной реализации](symbols-0991.md#sym-990788)

Комментарий исходника

```
Set the transaction to be displayed in the details panel.
```

<a id="sym-990819"></a>

## SUndoHistoryDetails::Reset

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 38 · prototype

```
UE_API void SUndoHistoryDetails::Reset()
```

[Разбор связанной реализации](symbols-0991.md#sym-990790)

Комментарий исходника

```
Clear the details panel.
```

<a id="sym-990820"></a>

## SUndoHistoryDetails::Tick

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 42 · prototype

```
UE_API void SUndoHistoryDetails::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0991.md#sym-990787)

Комментарий исходника

```
SWidget interface
```

<a id="sym-990821"></a>

## SUndoHistoryDetails::FUndoDetailsTreeNode::FUndoDetailsTreeNode

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 60 · function

```
SUndoHistoryDetails::FUndoDetailsTreeNode::FUndoDetailsTreeNode(FString InName,FString InType,FText InToolTip,TSharedPtr<FTransactionObjectEvent> InTransactionEvent=nullptr,int32 InPathDepth=0)
```

AST · строки 60–66

```
61 Инициализирует — : Name(MoveTemp(InName)) , Type(MoveTemp(InType)) , ToolTip(MoveTemp(InToolTip)) , TransactionEvent(MoveTemp(InTransactionEvent)) , PathDepth(InPathDepth)
66 Пустое тело функции.
```

<a id="sym-990822"></a>

## SUndoHistoryDetails::CreateTreeNode

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 72 · prototype

```
UE_API FUndoDetailsTreeNodePtr SUndoHistoryDetails::CreateTreeNode(const FString & InObjectPathName,const FSoftClassPath & InObjectClass,const TSharedPtr<FTransactionObjectEvent> & InEvent) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990791)

Комментарий исходника

```
Create a changed object node.
```

<a id="sym-990823"></a>

## SUndoHistoryDetails::CreateToolTipText

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 75 · prototype

```
UE_API FText SUndoHistoryDetails::CreateToolTipText(EPropertyFlags InFlags) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990792)

Комментарий исходника

```
Create a tooltip text for a property.
```

<a id="sym-990824"></a>

## SUndoHistoryDetails::SupportsTypeRow

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 78 · prototype

```
UE_API bool SUndoHistoryDetails::SupportsTypeRow() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990793)

Комментарий исходника

```
Whether the type row will be generated
```

<a id="sym-990825"></a>

## SUndoHistoryDetails::OnFilterTextChanged

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 81 · prototype

```
UE_API void SUndoHistoryDetails::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0991.md#sym-990794)

Комментарий исходника

```
Callback to handle a change in the filter box.
```

<a id="sym-990826"></a>

## SUndoHistoryDetails::FullRefresh

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 84 · prototype

```
UE_API void SUndoHistoryDetails::FullRefresh()
```

[Разбор связанной реализации](symbols-0991.md#sym-990795)

Комментарий исходника

```
Refresh the details tree view.
```

<a id="sym-990827"></a>

## SUndoHistoryDetails::PopulateSearchStrings

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 87 · prototype

```
UE_API void SUndoHistoryDetails::PopulateSearchStrings(const FString &,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990796)

Комментарий исходника

```
Populate the search strings for the filter.
```

<a id="sym-990828"></a>

## SUndoHistoryDetails::Populate

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 90 · prototype

```
UE_API void SUndoHistoryDetails::Populate()
```

[Разбор связанной реализации](symbols-0991.md#sym-990797)

Комментарий исходника

```
Populate the details tree.
```

<a id="sym-990829"></a>

## SUndoHistoryDetails::HandleGenerateRow

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 93 · prototype

```
UE_API TSharedRef<ITableRow> SUndoHistoryDetails::HandleGenerateRow(FUndoDetailsTreeNodePtr InNode,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990798)

Комментарий исходника

```
Callback for generating a UndoHistoryDetailsRow
```

<a id="sym-990830"></a>

## SUndoHistoryDetails::HandleGetFilterHighlightText

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 96 · prototype

```
UE_API FText SUndoHistoryDetails::HandleGetFilterHighlightText() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990799)

Комментарий исходника

```
Callback for getting the filter highlight text.
```

<a id="sym-990831"></a>

## SUndoHistoryDetails::HandleDetailsVisibility

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 99 · prototype

```
UE_API EVisibility SUndoHistoryDetails::HandleDetailsVisibility() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990800)

Комментарий исходника

```
Callback for getting the details visibility.
```

<a id="sym-990832"></a>

## SUndoHistoryDetails::HandleTransactionName

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 102 · prototype

```
UE_API FText SUndoHistoryDetails::HandleTransactionName() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990801)

Комментарий исходника

```
Callback for getting the transaction name.
```

<a id="sym-990833"></a>

## SUndoHistoryDetails::HandleTransactionId

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 105 · prototype

```
UE_API FText SUndoHistoryDetails::HandleTransactionId() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990802)

Комментарий исходника

```
Callback for getting the transaction id.
```

<a id="sym-990834"></a>

## SUndoHistoryDetails::HandleTransactionIdNavigate

Source/Developer/UndoHistory/Public/Widgets/SUndoHistoryDetails.h, строка 108 · prototype

```
UE_API void SUndoHistoryDetails::HandleTransactionIdNavigate()
```

[Разбор связанной реализации](symbols-0991.md#sym-990803)

Комментарий исходника

```
Callback for handling a click on the transaction id.
```

<a id="sym-990835"></a>

## SUnsavedAssetsStatusBarWidget::Construct

Source/Developer/UnsavedAssetsTracker/Source/Private/SUnsavedAssetsStatusBarWidget.cpp, строка 14 · function

```
void SUnsavedAssetsStatusBarWidget::Construct(const FArguments & InArgs,TSharedPtr<FUnsavedAssetsTracker> InUnsavedAssetTracker)
```

AST · строки 14–46

```
16 Записывает в UnsavedAssetTracker значение MoveTemp(InUnsavedAssetTracker)
18 Операция — ChildSlot [ SNew(SButton) .ContentPadding(FMargin(6.0f,0.0f)) .ToolTipText_Lambda([this]() { return GetStatusBarTooltip(); }) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(InArgs._OnClicked) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image_Lambda([this](){ return GetStatusBarIcon(); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(5, 0, 0, 0)) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .Text_Lambda([this]() { return GetStatusBarText(); }) ] ] ]
```

<a id="sym-990836"></a>

## SUnsavedAssetsStatusBarWidget::Construct::__anoncab9c1520102

Source/Developer/UnsavedAssetsTracker/Source/Private/SUnsavedAssetsStatusBarWidget.cpp, строка 22 · function

```
SUnsavedAssetsStatusBarWidget::Construct::__anoncab9c1520102()
```

Лямбда AST · строки 22–22

```
22 Захват лямбды — [this]
22 Возвращает GetStatusBarTooltip()
```

<a id="sym-990837"></a>

## SUnsavedAssetsStatusBarWidget::Construct::__anoncab9c1520202

Source/Developer/UnsavedAssetsTracker/Source/Private/SUnsavedAssetsStatusBarWidget.cpp, строка 33 · function

```
SUnsavedAssetsStatusBarWidget::Construct::__anoncab9c1520202()
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — [this]
33 Возвращает GetStatusBarIcon()
```

<a id="sym-990838"></a>

## SUnsavedAssetsStatusBarWidget::Construct::__anoncab9c1520302

Source/Developer/UnsavedAssetsTracker/Source/Private/SUnsavedAssetsStatusBarWidget.cpp, строка 42 · function

```
SUnsavedAssetsStatusBarWidget::Construct::__anoncab9c1520302()
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — [this]
42 Возвращает GetStatusBarText()
```

<a id="sym-990839"></a>

## SUnsavedAssetsStatusBarWidget::GetStatusBarIcon

Source/Developer/UnsavedAssetsTracker/Source/Private/SUnsavedAssetsStatusBarWidget.cpp, строка 48 · function

```
const FSlateBrush * SUnsavedAssetsStatusBarWidget::GetStatusBarIcon() const
```

AST · строки 48–62

```
50 Если (UnsavedAssetTracker->GetUnsavedAssetNum() == 0)
52   Возвращает FAppStyle::GetBrush("Assets.AllSaved")
54 Иначе
54   Если (UnsavedAssetTracker->GetWarningNum() > 0)
56     Возвращает FAppStyle::GetBrush("Assets.UnsavedWarning")
58   Иначе
60     Возвращает FAppStyle::GetBrush("Assets.Unsaved")
```

<a id="sym-990840"></a>

## SUnsavedAssetsStatusBarWidget::GetStatusBarText

Source/Developer/UnsavedAssetsTracker/Source/Private/SUnsavedAssetsStatusBarWidget.cpp, строка 64 · function

```
FText SUnsavedAssetsStatusBarWidget::GetStatusBarText() const
```

AST · строки 64–71

```
66 Если (UnsavedAssetTracker->GetUnsavedAssetNum() == 0)
68   Возвращает LOCTEXT("All_Saved", "All Saved")
70 Возвращает FText::Format(LOCTEXT("Unsaved Assets", "{0} Unsaved"), UnsavedAssetTracker->GetUnsavedAssetNum())
```

<a id="sym-990841"></a>

## SUnsavedAssetsStatusBarWidget::GetStatusBarTooltip

Source/Developer/UnsavedAssetsTracker/Source/Private/SUnsavedAssetsStatusBarWidget.cpp, строка 73 · function

```
FText SUnsavedAssetsStatusBarWidget::GetStatusBarTooltip() const
```

AST · строки 73–95

```
75 Если (UnsavedAssetTracker->GetUnsavedAssetNum() == 0)
77   Возвращает LOCTEXT("Assets_All_Saved_Tooltip", "All assets in the project have been saved.")
79 Иначе
79   Если (UnsavedAssetTracker->GetWarningNum() > 0)
81     Возвращает LOCTEXT("Asset_Unsaved_Warning_Tooltip", "Warning: There are currently unsaved assets that have a conflict in Revision Control")
83   Иначе
85     Объявляет — const int32 UnsavedAssetNum = UnsavedAssetTracker->GetUnsavedAssetNum();
86     Если (UnsavedAssetNum <= 1)
88       Возвращает FText::Format(LOCTEXT("Single_Asset_Unsaved_Tooltip", "There is currently {0} asset that is unsaved in this project. Press to initiate save."), UnsavedAssetNum)
90     Иначе
92       Возвращает FText::Format(LOCTEXT("Asset_Unsaved_Tooltip", "There are currently {0} assets that are unsaved in this project. Press to initiate save."), UnsavedAssetNum)
```

<a id="sym-990842"></a>

## SUnsavedAssetsStatusBarWidget::SLATE_BEGIN_ARGS

Source/Developer/UnsavedAssetsTracker/Source/Private/SUnsavedAssetsStatusBarWidget.h, строка 19 · function

```
SUnsavedAssetsStatusBarWidget::SLATE_BEGIN_ARGS(SUnsavedAssetsStatusBarWidget)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-990843"></a>

## SUnsavedAssetsStatusBarWidget::SLATE_EVENT

Source/Developer/UnsavedAssetsTracker/Source/Private/SUnsavedAssetsStatusBarWidget.h, строка 22 · prototype

```
SUnsavedAssetsStatusBarWidget::SLATE_EVENT(FOnClicked,OnClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Event fired when the status bar button is clicked
```

<a id="sym-990844"></a>

## SUnsavedAssetsStatusBarWidget::GetStatusBarIcon

Source/Developer/UnsavedAssetsTracker/Source/Private/SUnsavedAssetsStatusBarWidget.h, строка 29 · prototype

```
const FSlateBrush * SUnsavedAssetsStatusBarWidget::GetStatusBarIcon() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990839)

<a id="sym-990845"></a>

## SUnsavedAssetsStatusBarWidget::GetStatusBarText

Source/Developer/UnsavedAssetsTracker/Source/Private/SUnsavedAssetsStatusBarWidget.h, строка 30 · prototype

```
FText SUnsavedAssetsStatusBarWidget::GetStatusBarText() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990840)

<a id="sym-990846"></a>

## SUnsavedAssetsStatusBarWidget::GetStatusBarTooltip

Source/Developer/UnsavedAssetsTracker/Source/Private/SUnsavedAssetsStatusBarWidget.h, строка 31 · prototype

```
FText SUnsavedAssetsStatusBarWidget::GetStatusBarTooltip() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990841)

<a id="sym-990847"></a>

## FUnsavedAssetsAutoCheckout::FUnsavedAssetsAutoCheckout

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.cpp, строка 15 · function

```
FUnsavedAssetsAutoCheckout::FUnsavedAssetsAutoCheckout(FUnsavedAssetsTrackerModule * Module)
```

AST · строки 15–22

```
16 Инициализирует — : bProcessCheckoutBatchPending(false) , CheckOutBatch() , CheckOutOperation(ISourceControlOperation::Create<FCheckOut>())
20 Вызывает Module->OnUnsavedAssetAdded.AddRaw(this, &FUnsavedAssetsAutoCheckout::OnAsyncCheckout)
21 Вызывает AsyncCheckoutComplete.BindRaw(this, &FUnsavedAssetsAutoCheckout::OnAsyncCheckoutComplete)
```

<a id="sym-990848"></a>

## FUnsavedAssetsAutoCheckout::~FUnsavedAssetsAutoCheckout

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.cpp, строка 24 · function

```
FUnsavedAssetsAutoCheckout::~FUnsavedAssetsAutoCheckout()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-990849"></a>

## FUnsavedAssetsAutoCheckout::OnAsyncCheckout

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.cpp, строка 28 · function

```
void FUnsavedAssetsAutoCheckout::OnAsyncCheckout(const FString & AbsoluteAssetFilepath)
```

AST · строки 28–100

```
31 Объявляет — const UEditorLoadingSavingSettings* Settings = GetDefault<UEditorLoadingSavingSettings>();
32 Если (!Settings->GetAutomaticallyCheckoutOnAssetModification())
34   Завершает вызов без значения
38 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
39 Если (!SourceControlModule.IsEnabled())
41   Завершает вызов без значения
43 Иначе
45   Объявляет — bool bIsAvailable = SourceControlModule.GetProvider().IsAvailable();
46   Если (!bIsAvailable)
50     Объявляет — bool bUncontrolledChangelistsUsed = SourceControlModule.GetProvider().UsesUncontrolledChangelists();
51     Объявляет — bool bUncontrolledChangelistsEnabled = FUncontrolledChangelistsModule::Get().IsEnabled();
53     Объявляет — bool bUncontrolledChangelistsRequiresCheckout = bUncontrolledChangelistsUsed && bUncontrolledChangelistsEnabled;
54     Если (!bUncontrolledChangelistsRequiresCheckout)
56       Завершает вызов без значения
62 Объявляет — bool bUsesCheckout = SourceControlModule.GetProvider().UsesCheckout();
63 Если (!bUsesCheckout)
65   Завершает вызов без значения
70 Объявляет — FSourceControlStatePtr State = SourceControlModule.GetProvider().GetState(AbsoluteAssetFilepath, EStateCacheUsage::Use);
71 Если (State.IsValid() && State->IsCheckedOut())
73   Завершает вызов без значения
76 Если (State.IsValid() && State->IsAdded())
78   Завершает вызов без значения
85 Вызывает CheckOutBatch.Add(AbsoluteAssetFilepath)
89 Вызывает FUnsavedAssetsTrackerModule::Get().PreUnsavedAssetAutoCheckout.Broadcast(AbsoluteAssetFilepath, CheckOutOperation)
92 Если (!bProcessCheckoutBatchPending)
94   Записывает в bProcessCheckoutBatchPending значение true
96   Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateSP(this, &FUnsavedAssetsAutoCheckout::OnProcessCheckoutBatch) )
```

<a id="sym-990850"></a>

## FUnsavedAssetsAutoCheckout::OnAsyncCheckoutComplete

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.cpp, строка 102 · function

```
void FUnsavedAssetsAutoCheckout::OnAsyncCheckoutComplete(const FSourceControlOperationRef & InCheckOutOperation,ECommandResult::Type Result)
```

AST · строки 102–124

```
104 Если (TArray<FString>* Files = OperationToFiles.Find(InCheckOutOperation))
106   Выбор ветви — switch (Result)
108     Ветка ECommandResult::Succeeded
109       Вызывает NotifySuccess(MakeArrayView(*Files), InCheckOutOperation)
110       Выходит из ближайшего цикла или switch — break;
111     Ветка ECommandResult::Failed
112       Вызывает NotifyFailure(MakeArrayView(*Files), InCheckOutOperation)
113       Выходит из ближайшего цикла или switch — break;
114     Ветка ECommandResult::Cancelled
115       Вызывает NotifyCancel(MakeArrayView(*Files), InCheckOutOperation)
116       Выходит из ближайшего цикла или switch — break;
117     Ветка default
118       Вызывает checkNoEntry()
119       Выходит из ближайшего цикла или switch — break;
122   Вызывает OperationToFiles.Remove(InCheckOutOperation)
```

<a id="sym-990851"></a>

## FUnsavedAssetsAutoCheckout::OnProcessCheckoutBatch

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.cpp, строка 126 · function

```
bool FUnsavedAssetsAutoCheckout::OnProcessCheckoutBatch(float)
```

AST · строки 126–182

```
128 Объявляет — TArray<FString> FilesToCheckout;
129 Вызывает FilesToCheckout.Reserve(CheckOutBatch.Num())
131 Объявляет — TArray<FString> FilesToCancel;
132 Вызывает FilesToCancel.Reserve(CheckOutBatch.Num())
135 Перебор — for (const FString& File : CheckOutBatch)
141   Если (!FPaths::FileExists(File))
143     Вызывает FilesToCancel.Add(File)
144     Переходит к следующей итерации — continue;
150   Объявляет — FString PackageName;
151   Если (FPackageName::TryConvertFilenameToLongPackageName(File, PackageName))
153     Объявляет — UPackage* Package = FindPackage(nullptr, *PackageName);
154     Если (!Package || !Package->IsDirty())
156       Вызывает FilesToCancel.Add(File)
157       Переходит к следующей итерации — continue;
162   Вызывает FilesToCheckout.Add(File)
166 Если (FilesToCancel.Num() > 0)
168   Вызывает NotifyCancel(FilesToCancel, CheckOutOperation)
171 Если (FilesToCheckout.Num() > 0)
173   Вызывает TriggerAsyncCheckout(FilesToCheckout, CheckOutOperation)
177 Вызывает CheckOutBatch.Empty()
178 Записывает в CheckOutOperation значение ISourceControlOperation::Create<FCheckOut>()
179 Записывает в bProcessCheckoutBatchPending значение false
181 Возвращает false
```

<a id="sym-990852"></a>

## FUnsavedAssetsAutoCheckout::TriggerAsyncCheckout

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.cpp, строка 184 · function

```
void FUnsavedAssetsAutoCheckout::TriggerAsyncCheckout(const TArray<FString> & FilesToCheckout,const FSourceControlOperationRef & Operation)
```

AST · строки 184–192

```
186 Вызывает ensure(FilesToCheckout.Num() > 0)
188 Вызывает OperationToFiles.Add(Operation, FilesToCheckout)
190 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
191 Вызывает SourceControlProvider.Execute(Operation, FilesToCheckout, EConcurrency::Asynchronous, AsyncCheckoutComplete)
```

<a id="sym-990853"></a>

## FUnsavedAssetsAutoCheckout::NotifySuccess

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.cpp, строка 194 · function

```
void FUnsavedAssetsAutoCheckout::NotifySuccess(TConstArrayView<FString> Files,const FSourceControlOperationRef & Operation)
```

AST · строки 194–200

```
196 Перебор — for (const FString& File : Files)
198   Вызывает FUnsavedAssetsTrackerModule::Get().PostUnsavedAssetAutoCheckout.Broadcast(File, Operation)
```

<a id="sym-990854"></a>

## FUnsavedAssetsAutoCheckout::NotifyFailure

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.cpp, строка 202 · function

```
void FUnsavedAssetsAutoCheckout::NotifyFailure(TConstArrayView<FString> Files,const FSourceControlOperationRef & Operation)
```

AST · строки 202–208

```
204 Перебор — for (const FString& File : Files)
206   Вызывает FUnsavedAssetsTrackerModule::Get().PostUnsavedAssetAutoCheckoutFailure.Broadcast(File, Operation)
```

<a id="sym-990855"></a>

## FUnsavedAssetsAutoCheckout::NotifyCancel

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.cpp, строка 210 · function

```
void FUnsavedAssetsAutoCheckout::NotifyCancel(TConstArrayView<FString> Files,const FSourceControlOperationRef & Operation)
```

AST · строки 210–216

```
212 Перебор — for (const FString& File : Files)
214   Вызывает FUnsavedAssetsTrackerModule::Get().PostUnsavedAssetAutoCheckoutCancel.Broadcast(File, Operation)
```

<a id="sym-990856"></a>

## FUnsavedAssetsAutoCheckout::FUnsavedAssetsAutoCheckout

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.h, строка 19 · prototype

```
FUnsavedAssetsAutoCheckout::FUnsavedAssetsAutoCheckout(FUnsavedAssetsTrackerModule * Module)
```

[Разбор связанной реализации](symbols-0991.md#sym-990847)

<a id="sym-990857"></a>

## FUnsavedAssetsAutoCheckout::~FUnsavedAssetsAutoCheckout

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.h, строка 20 · prototype

```
FUnsavedAssetsAutoCheckout::~FUnsavedAssetsAutoCheckout()
```

[Разбор связанной реализации](symbols-0991.md#sym-990848)

<a id="sym-990858"></a>

## FUnsavedAssetsAutoCheckout::OnAsyncCheckout

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.h, строка 23 · prototype

```
void FUnsavedAssetsAutoCheckout::OnAsyncCheckout(const FString & AbsoluteAssetFilepath)
```

[Разбор связанной реализации](symbols-0991.md#sym-990849)

<a id="sym-990859"></a>

## FUnsavedAssetsAutoCheckout::OnAsyncCheckoutComplete

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.h, строка 26 · prototype

```
void FUnsavedAssetsAutoCheckout::OnAsyncCheckoutComplete(const FSourceControlOperationRef &,ECommandResult::Type)
```

[Разбор связанной реализации](symbols-0991.md#sym-990850)

<a id="sym-990860"></a>

## FUnsavedAssetsAutoCheckout::OnProcessCheckoutBatch

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.h, строка 29 · prototype

```
bool FUnsavedAssetsAutoCheckout::OnProcessCheckoutBatch(float)
```

[Разбор связанной реализации](symbols-0991.md#sym-990851)

Комментарий исходника

```
To process checkouts in a single batch once per tick
```

<a id="sym-990861"></a>

## FUnsavedAssetsAutoCheckout::TriggerAsyncCheckout

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.h, строка 32 · prototype

```
void FUnsavedAssetsAutoCheckout::TriggerAsyncCheckout(const TArray<FString> & FilesToCheckout,const FSourceControlOperationRef & Operation)
```

[Разбор связанной реализации](symbols-0991.md#sym-990852)

<a id="sym-990862"></a>

## FUnsavedAssetsAutoCheckout::NotifySuccess

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.h, строка 34 · prototype

```
void FUnsavedAssetsAutoCheckout::NotifySuccess(TConstArrayView<FString> Files,const FSourceControlOperationRef & Operation)
```

[Разбор связанной реализации](symbols-0991.md#sym-990853)

<a id="sym-990863"></a>

## FUnsavedAssetsAutoCheckout::NotifyFailure

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.h, строка 35 · prototype

```
void FUnsavedAssetsAutoCheckout::NotifyFailure(TConstArrayView<FString> Files,const FSourceControlOperationRef & Operation)
```

[Разбор связанной реализации](symbols-0991.md#sym-990854)

<a id="sym-990864"></a>

## FUnsavedAssetsAutoCheckout::NotifyCancel

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsAutoCheckout.h, строка 36 · prototype

```
void FUnsavedAssetsAutoCheckout::NotifyCancel(TConstArrayView<FString> Files,const FSourceControlOperationRef & Operation)
```

[Разбор связанной реализации](symbols-0991.md#sym-990855)

<a id="sym-990865"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUnsavedAssetsTracker,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-990866"></a>

## __anone69c610e0111::GetHumanFriendlyAssetName

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 47 · function

```
FString __anone69c610e0111::GetHumanFriendlyAssetName(const UPackage * Package)
```

AST · строки 47–97

```
49 Объявляет — FName AssetName;
50 Объявляет — FName OwnerName;
52 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
55 Объявляет — UObject* FoundAsset = nullptr;
56 Вызывает ForEachObjectWithPackage(Package, [&FoundAsset](UObject* InnerObject) { if (InnerObject->IsAsset()) { if (FAssetData::IsUAsset(InnerObject)) { // If we found the primary asset, use it FoundAsset = InnerObject; return false; } // Otherwise, keep the first found asset but keep looking for a primary asset if (!FoundAsset) { FoundAsset = InnerObject; } } return true; }, EGetObjectsFlags::None)
75 Если (FoundAsset)
77   Объявляет — TWeakPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(FoundAsset->GetClass());
78   Если (AssetTypeActions.IsValid())
80     Записывает в AssetName значение *AssetTypeActions.Pin()->GetObjectDisplayName(FoundAsset)
82   Иначе
84     Записывает в AssetName значение FoundAsset->GetFName()
87   Записывает в OwnerName значение FoundAsset->GetOutermostObject()->GetFName()
91 Если (AssetName == NAME_None)
93   Записывает в AssetName значение *FPackageName::GetShortName(Package->GetFName())
96 Возвращает AssetName.ToString()
```

<a id="sym-990867"></a>

## __anone69c610e0111::GetHumanFriendlyAssetName::__anone69c610e0202

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 57 · function

```
__anone69c610e0111::GetHumanFriendlyAssetName::__anone69c610e0202(UObject* InnerObject)
```

Лямбда AST · строки 57–73

```
56 Захват лямбды — [&FoundAsset]
58 Если (InnerObject->IsAsset())
60   Если (FAssetData::IsUAsset(InnerObject))
63     Записывает в FoundAsset значение InnerObject
64     Возвращает false
67   Если (!FoundAsset)
69     Записывает в FoundAsset значение InnerObject
72 Возвращает true
```

<a id="sym-990868"></a>

## __anone69c610e0111::IsPackageMeantToBeSaved

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 99 · function

```
bool __anone69c610e0111::IsPackageMeantToBeSaved(const UPackage * Package)
```

AST · строки 99–111

```
102 Если (Package->HasAnyFlags(RF_Transient) || Package->HasAnyPackageFlags(PKG_CompiledIn) || Package->HasAnyPackageFlags(PKG_PlayInEditor) || Package == GetTransientPackage() || FPackageName::IsMemoryPackage(Package->GetPathName()))
108   Возвращает false
110 Возвращает true
```

<a id="sym-990869"></a>

## __anone69c610e0111::HasPackageWritePermissions

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 113 · function

```
bool __anone69c610e0111::HasPackageWritePermissions(const UPackage * Package)
```

AST · строки 113–118

```
116 Объявляет — FString PackageName = Package->GetName();
117 Возвращает GUnrealEd->HasMountWritePermissionForPackage(PackageName)
```

<a id="sym-990870"></a>

## __anone69c610e0111::GetAbsolutePackageFilePathname

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 122 · function

```
FString __anone69c610e0111::GetAbsolutePackageFilePathname(const UPackage * InPackage)
```

AST · строки 122–147

```
124 Объявляет — auto GetPathnameInternal = [](const UPackage* Package) { FString PackageName = Package->GetName(); FString Filename = Package->GetName(); // Get the filename by finding it on disk first if (!FPackageName::DoesPackageExist(PackageName, &Filename)) { // The package does not exist on disk, see if we can find it in memory and predict the file extension // Only do this if the supplied package name is valid const bool bIncludeReadOnlyRoots = false; if (FPackageName::IsValidLongPackageName(PackageName, bIncludeReadOnlyRoots)) { // This is a package in memory that has not yet been saved. Determine the extension and convert to a filename, if we do have the package, just assume normal asset extension const FString PackageExtension = Package->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension(); Filename = FPackageName::LongPackageNameToFilename(PackageName, PackageExtension); } } return Filename; };
146 Возвращает FPaths::ConvertRelativePathToFull(GetPathnameInternal(InPackage))
```

<a id="sym-990871"></a>

## __anone69c610e0111::GetAbsolutePackageFilePathname::__anone69c610e0302

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 125 · function

```
__anone69c610e0111::GetAbsolutePackageFilePathname::__anone69c610e0302(const UPackage* Package)
```

Лямбда AST · строки 125–144

```
124 Захват лямбды — []
126 Объявляет — FString PackageName = Package->GetName();
127 Объявляет — FString Filename = Package->GetName();
130 Если (!FPackageName::DoesPackageExist(PackageName, &Filename))
134   Объявляет — const bool bIncludeReadOnlyRoots = false;
135   Если (FPackageName::IsValidLongPackageName(PackageName, bIncludeReadOnlyRoots))
138     Объявляет — const FString PackageExtension = Package->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension();
139     Записывает в Filename значение FPackageName::LongPackageNameToFilename(PackageName, PackageExtension)
143 Возвращает Filename
```

<a id="sym-990872"></a>

## FUnsavedAssetsTracker::FUnsavedAssetsTracker

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 153 · function

```
FUnsavedAssetsTracker::FUnsavedAssetsTracker()
```

AST · строки 153–191

```
156 Вызывает UPackage::PackageDirtyStateChangedEvent.AddRaw(this, &FUnsavedAssetsTracker::OnPackageDirtyStateUpdated)
159 Вызывает UPackage::PackageMarkedDirtyEvent.AddRaw(this, &FUnsavedAssetsTracker::OnPackageMarkedDirty)
162 Вызывает UPackage::PackageSavedWithContextEvent.AddRaw(this, &FUnsavedAssetsTracker::OnPackageSaved)
165 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().AddRaw(this, &FUnsavedAssetsTracker::OnPostGarbageCollect)
168 Вызывает FEditorDelegates::OnPackageDeleted.AddRaw(this, &FUnsavedAssetsTracker::OnPackageDeleted)
169 Если (GEngine)
171   Вызывает GEngine->OnLevelActorDeleted().AddRaw(this, &FUnsavedAssetsTracker::OnActorDeleted)
175 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
176 Вызывает LevelEditor.OnMapChanged().AddRaw(this, &FUnsavedAssetsTracker::OnMapChanged)
179 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FUnsavedAssetsTracker::Tick))
182 Вызывает FWorldDelegates::OnPostWorldRename.AddRaw(this, &FUnsavedAssetsTracker::OnWorldPostRename)
185 Если (GEditor != nullptr && GEditor->Trans != nullptr)
187   Объявляет — UTransBuffer* TransBuffer = CastChecked<UTransBuffer>(GEditor->Trans);
188   Вызывает TransBuffer->OnUndo().AddRaw(this, &FUnsavedAssetsTracker::OnUndo)
189   Вызывает TransBuffer->OnRedo().AddRaw(this, &FUnsavedAssetsTracker::OnRedo)
```

<a id="sym-990873"></a>

## FUnsavedAssetsTracker::~FUnsavedAssetsTracker

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 193 · function

```
FUnsavedAssetsTracker::~FUnsavedAssetsTracker()
```

AST · строки 193–221

```
195 Вызывает FTSTicker::RemoveTicker(TickerHandle)
197 Вызывает UPackage::PackageDirtyStateChangedEvent.RemoveAll(this)
198 Вызывает UPackage::PackageMarkedDirtyEvent.RemoveAll(this)
199 Вызывает UPackage::PackageSavedWithContextEvent.RemoveAll(this)
200 Вызывает FEditorDelegates::OnPackageDeleted.RemoveAll(this)
201 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().RemoveAll(this)
203 Если (GEngine)
205   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
208 Если (FLevelEditorModule* LevelEditor = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
210   Вызывает LevelEditor->OnMapChanged().RemoveAll(this)
213 Вызывает FWorldDelegates::OnPostWorldRename.RemoveAll(this)
215 Если (GEditor != nullptr && GEditor->Trans != nullptr)
217   Объявляет — UTransBuffer* TransBuffer = CastChecked<UTransBuffer>(GEditor->Trans);
218   Вызывает TransBuffer->OnUndo().RemoveAll(this)
219   Вызывает TransBuffer->OnRedo().RemoveAll(this)
```

<a id="sym-990874"></a>

## FUnsavedAssetsTracker::GetUnsavedAssetNum

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 223 · function

```
int32 FUnsavedAssetsTracker::GetUnsavedAssetNum() const
```

AST · строки 223–227

```
225 Вызывает check(UnsavedPackages.Num() == UnsavedAbsFilePathames.Num())
226 Возвращает UnsavedPackages.Num()
```

<a id="sym-990875"></a>

## FUnsavedAssetsTracker::GetUnsavedAssets

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 229 · function

```
TArray<FString> FUnsavedAssetsTracker::GetUnsavedAssets() const
```

AST · строки 229–234

```
231 Объявляет — TArray<FString> Pathnames;
232 Вызывает UnsavedAbsFilePathames.GetKeys(Pathnames)
233 Возвращает Pathnames
```

<a id="sym-990876"></a>

## FUnsavedAssetsTracker::GetWarningNum

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 236 · function

```
int32 FUnsavedAssetsTracker::GetWarningNum() const
```

Возвращает результат WarningPackagePathnames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает WarningPackagePathnames.Num()
```

<a id="sym-990877"></a>

## FUnsavedAssetsTracker::GetWarnings

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 241 · function

```
TMap<FString,FString> FUnsavedAssetsTracker::GetWarnings() const
```

AST · строки 241–257

```
243 Объявляет — TMap<FString, FString> Warnings;
244 Перебор — for (const FString& PackagePathname : WarningPackagePathnames)
246   Если (const FStatus* Status = UnsavedPackages.Find(PackagePathname))
248     Вызывает Warnings.Add(Status->AbsPackageFilePathname, Status->WarningText.ToString())
250   Иначе
252     Вызывает checkNoEntry()
256 Возвращает Warnings
```

<a id="sym-990878"></a>

## FUnsavedAssetsTracker::ShouldTrackDirtyPackage

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 259 · function

```
bool FUnsavedAssetsTracker::ShouldTrackDirtyPackage(const UPackage * Package)
```

AST · строки 259–277

```
262 Если (!IsPackageMeantToBeSaved(Package))
264   Возвращает false
266 Иначе
266   Если (FPackageName::IsTempPackage(Package->GetPathName()))
272     Записывает в bSyncWithDirtyPackageList значение true
273     Возвращает false
276 Возвращает true
```

<a id="sym-990879"></a>

## FUnsavedAssetsTracker::OnPackageMarkedDirty

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 279 · function

```
void FUnsavedAssetsTracker::OnPackageMarkedDirty(UPackage * Package,bool bWasDirty)
```

AST · строки 279–293

```
281 Если (ShouldTrackDirtyPackage(Package))
283   Если (IsInGameThread())
285     Вызывает StartTrackingDirtyPackage(Package)
287   Иначе
289     Объявляет — FScopeLock Lock(&DirtyNotificationLock);
290     Вызывает DirtyPackageEventsReportedOnBackgroundThread.Emplace(Package->GetPathName(), Package)
```

<a id="sym-990880"></a>

## FUnsavedAssetsTracker::OnPackageDirtyStateUpdated

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 295 · function

```
void FUnsavedAssetsTracker::OnPackageDirtyStateUpdated(UPackage * Package)
```

AST · строки 295–318

```
297 Если (!ShouldTrackDirtyPackage(Package))
299   Завершает вызов без значения
302 Если (IsInGameThread())
304   Если (Package->IsDirty())
306     Вызывает StartTrackingDirtyPackage(Package)
308   Иначе
310     Вызывает StopTrackingDirtyPackage(Package->GetPathName())
313 Иначе
315   Объявляет — FScopeLock Lock(&DirtyNotificationLock);
316   Вызывает DirtyPackageEventsReportedOnBackgroundThread.Emplace(Package->GetPathName(), Package)
```

<a id="sym-990881"></a>

## FUnsavedAssetsTracker::OnPackageSaved

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 320 · function

```
void FUnsavedAssetsTracker::OnPackageSaved(const FString & PackagePathname,UPackage * Package,FObjectPostSaveContext ObjectSaveContext)
```

AST · строки 320–331

```
322 Если (ObjectSaveContext.IsProceduralSave() || ObjectSaveContext.IsFromAutoSave())
324   Завершает вызов без значения
327 Если (ShouldTrackDirtyPackage(Package))
329   Вызывает StopTrackingDirtyPackage(Package->GetPathName())
```

<a id="sym-990882"></a>

## FUnsavedAssetsTracker::OnPackageDeleted

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 333 · function

```
void FUnsavedAssetsTracker::OnPackageDeleted(UPackage * Package)
```

AST · строки 333–340

```
335 Если (UnsavedPackages.Contains(Package->GetPathName()))
337   Записывает в bSyncWithDirtyPackageList значение true
339 Вызывает RemoveTedsPackage(Package->GetPathName())
```

<a id="sym-990883"></a>

## FUnsavedAssetsTracker::OnPostGarbageCollect

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 342 · function

```
void FUnsavedAssetsTracker::OnPostGarbageCollect()
```

Выполняет присваивание bSyncWithDirtyPackageList из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 342–345

```
344 Записывает в bSyncWithDirtyPackageList значение true
```

<a id="sym-990884"></a>

## FUnsavedAssetsTracker::OnActorDeleted

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 347 · function

```
void FUnsavedAssetsTracker::OnActorDeleted(AActor * Actor)
```

Выполняет присваивание bSyncWithDirtyPackageList из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 347–350

```
349 Записывает в bSyncWithDirtyPackageList значение true
```

<a id="sym-990885"></a>

## FUnsavedAssetsTracker::SyncWithDirtyPackageList

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 352 · function

```
void FUnsavedAssetsTracker::SyncWithDirtyPackageList()
```

AST · строки 352–391

```
354 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUnsavedAssetsTracker::SyncWithDirtyPackageList)
357 Объявляет — TArray<UPackage*> DirtyPackages;
358 Вызывает FEditorFileUtils::GetDirtyPackages(DirtyPackages)
361 Объявляет — TSet<FString> DirtyPackagePathnames;
362 Вызывает DirtyPackagePathnames.Reserve(DirtyPackages.Num())
363 Перебор — for (UPackage* DirtyPackage : DirtyPackages)
365   Вызывает DirtyPackagePathnames.Add(DirtyPackage->GetPathName())
368 Объявляет — TArray<FString> ToRemove;
371 Перебор — for (const TPair<FString, FStatus>& PackagePathnameStatusPair : UnsavedPackages)
373   Если (!DirtyPackagePathnames.Contains(PackagePathnameStatusPair.Key))
375     Вызывает ToRemove.Emplace(PackagePathnameStatusPair.Key)
378 Перебор — for (const FString& PackagePathnameToRemove : ToRemove)
380   Вызывает StopTrackingDirtyPackage(PackagePathnameToRemove)
384 Перебор — for (const UPackage* Package : DirtyPackages)
386   Если (IsPackageMeantToBeSaved(Package))
388     Вызывает StartTrackingDirtyPackage(Package)
```

<a id="sym-990886"></a>

## FUnsavedAssetsTracker::OnUndo

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 393 · function

```
void FUnsavedAssetsTracker::OnUndo(const FTransactionContext & TransactionContext,bool Succeeded)
```

Выполняет присваивание bSyncWithDirtyPackageList из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 393–396

```
395 Записывает в bSyncWithDirtyPackageList значение true
```

<a id="sym-990887"></a>

## FUnsavedAssetsTracker::OnRedo

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 398 · function

```
void FUnsavedAssetsTracker::OnRedo(const FTransactionContext & TransactionContext,bool Succeeded)
```

Выполняет присваивание bSyncWithDirtyPackageList из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 398–401

```
400 Записывает в bSyncWithDirtyPackageList значение true
```

<a id="sym-990888"></a>

## FUnsavedAssetsTracker::OnWorldPostRename

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 403 · function

```
void FUnsavedAssetsTracker::OnWorldPostRename(UWorld * InWorld)
```

Выполняет присваивание bSyncWithDirtyPackageList из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 403–408

```
407 Записывает в bSyncWithDirtyPackageList значение true
```

<a id="sym-990889"></a>

## FUnsavedAssetsTracker::OnMapChanged

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 410 · function

```
void FUnsavedAssetsTracker::OnMapChanged(UWorld * InWorld,EMapChangeType InMapChangeType)
```

Выполняет присваивание bSyncWithDirtyPackageList из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 410–415

```
414 Записывает в bSyncWithDirtyPackageList значение true
```

<a id="sym-990890"></a>

## FUnsavedAssetsTracker::StartTrackingDirtyPackage

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 417 · function

```
void FUnsavedAssetsTracker::StartTrackingDirtyPackage(const UPackage * Package)
```

AST · строки 417–455

```
419 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUnsavedAssetsTracker::StartTrackingDirtyPackage)
421 Объявляет — FString PackagePathname = Package->GetPathName();
422 Если (UnsavedPackages.Contains(PackagePathname))
424   Завершает вызов без значения
428 Объявляет — FString AbsPackageFilePathname = GetAbsolutePackageFilePathname(Package);
429 Если (AbsPackageFilePathname.IsEmpty())
431   Завершает вызов без значения
434 Объявляет — FStatus& Status = UnsavedPackages.Emplace(PackagePathname, FStatus(AbsPackageFilePathname));
435 Вызывает UnsavedAbsFilePathames.Emplace(AbsPackageFilePathname, PackagePathname)
437 Если (!HasPackageWritePermissions(Package))
439   Записывает в Status.WarningType значение EWarningTypes::PackageWritePermission
440   Записывает в Status.WarningText значение FText::Format(LOCTEXT("Write_Permission_Warning", "Insufficient writing permission to save {0}"), FText::FromString(Package->GetName()))
441   Вызывает WarningPackagePathnames.Add(PackagePathname)
442   Вызывает ShowWarningNotificationIfNotAlreadyShown(EWarningTypes::PackageWritePermission, Status.WarningText)
445 Вызывает ISourceControlModule::Get().GetSourceControlFileStatusMonitor().StartMonitoringFile( reinterpret_cast<uintptr_t>(this), AbsPackageFilePathname, FSourceControlFileStatusMonitor::FOnSourceControlFileStatus::CreateSP(this, &FUnsavedAssetsTracker::OnSourceControlFileStatusUpdate))
450 Вызывает UpdateTedsPackage(PackagePathname, true)
452 Вызывает FUnsavedAssetsTrackerModule::Get().OnUnsavedAssetAdded.Broadcast(AbsPackageFilePathname)
454 Вызывает UE_LOGF(LogUnsavedAssetsTracker, Verbose, "Added file to the unsaved asset list: %ls (%ls)", *GetHumanFriendlyAssetName(Package), *PackagePathname)
```

<a id="sym-990891"></a>

## FUnsavedAssetsTracker::StopTrackingDirtyPackage

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 457 · function

```
void FUnsavedAssetsTracker::StopTrackingDirtyPackage(const FString & PackagePathname)
```

AST · строки 457–481

```
459 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUnsavedAssetsTracker::StopTrackingDirtyPackage)
461 Если (FStatus* Status = UnsavedPackages.Find(PackagePathname))
463   Объявляет — FString AbsPackageFilePathname = MoveTemp(Status->AbsPackageFilePathname);
465   Вызывает UnsavedPackages.Remove(PackagePathname)
466   Вызывает WarningPackagePathnames.Remove(PackagePathname)
467   Вызывает UnsavedAbsFilePathames.Remove(AbsPackageFilePathname)
469   Вызывает UpdateTedsPackage(PackagePathname, false)
471   Вызывает ISourceControlModule::Get().GetSourceControlFileStatusMonitor().StopMonitoringFile(reinterpret_cast<uintptr_t>(this), AbsPackageFilePathname)
472   Вызывает FUnsavedAssetsTrackerModule::Get().OnUnsavedAssetRemoved.Broadcast(AbsPackageFilePathname)
474   Если (WarningPackagePathnames.IsEmpty())
476     Вызывает ShownWarnings.Reset()
479   Вызывает UE_LOGF(LogUnsavedAssetsTracker, Verbose, "Removed file from the unsaved asset list: %ls", *PackagePathname)
```

<a id="sym-990892"></a>

## FUnsavedAssetsTracker::UpdateTedsPackage

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 483 · function

```
void FUnsavedAssetsTracker::UpdateTedsPackage(const FString & PackagePathname,const bool bIsDirty)
```

AST · строки 483–550

```
485 Объявляет — using namespace UE::Editor::DataStorage;
487 Если (bSyncUnsavedAssetInfoToTEDS)
489   Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
491     Если (FString PackagePath; FPackageName::DoesPackageExist(PackagePathname, &PackagePath))
493       Вызывает FPaths::NormalizeFilename(PackagePath)
494       Объявляет — FString FullPackageFilename = FPaths::ConvertRelativePathToFull(PackagePath);
495       Если (const RowHandle PackageRow = Storage->LookupMappedRow(UE::Editor::RevisionControl::MappingDomain, FMapKey(FullPackageFilename)); Storage->IsRowAvailable(PackageRow))
497         Объявляет — TArray<RowHandle> ChildrenRowHandles;
498         Объявляет — TArray<RowHandle> RemapChildrenRowHandles;
499         Объявляет — auto GetChildRows = [&ChildrenRowHandles, &RemapChildrenRowHandles, PackagePathname](const ICoreProvider& Context, RowHandle, RowHandle TargetRow) { if (const FTypedElementUObjectColumn* ObjectColumn = Context.GetColumn<FTypedElementUObjectColumn>(TargetRow)) { if (const UObject* ObjectInstance = ObjectColumn->Object.Get(); ObjectInstance != nullptr) { // If the package of the object is null or isn't the same, we need to resync this object row to its current package if (const UPackage* Target = ObjectInstance->GetPackage()) { FString Path; Target->GetPathName(nullptr, Path); if (!Path.Equals(PackagePathname)) { RemapChildrenRowHandles.Add(TargetRow); return; } } else { RemapChildrenRowHandles.Add(TargetRow); return; } } } ChildrenRowHandles.Add(TargetRow); };
525         Вызывает Storage->WalkDepthFirst(Storage->FindHierarchyByName(PackageHierarchyName), PackageRow, GetChildRows)
528         Вызывает Storage->BatchAddRemoveColumns( TConstArrayView<RowHandle>(RemapChildrenRowHandles), {}, {FTypedElementPackageReference::StaticStruct(), FTedsPackageDirtyTag::StaticStruct(), FTedsPrimaryPackageObjectTag::StaticStruct()})
535         Перебор — for (const RowHandle ChildRow : ChildrenRowHandles)
537           Если (bIsDirty)
539             Вызывает Storage->AddColumns<FTedsPackageDirtyTag>(ChildRow)
541           Иначе
543             Вызывает Storage->RemoveColumn<FTedsPackageDirtyTag>(ChildRow)
```

<a id="sym-990893"></a>

## FUnsavedAssetsTracker::UpdateTedsPackage::__anone69c610e0402

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 500 · function

```
FUnsavedAssetsTracker::UpdateTedsPackage::__anone69c610e0402(const ICoreProvider& Context, RowHandle, RowHandle TargetRow)
```

Лямбда AST · строки 500–524

```
499 Захват лямбды — [&ChildrenRowHandles, &RemapChildrenRowHandles, PackagePathname]
501 Если (const FTypedElementUObjectColumn* ObjectColumn = Context.GetColumn<FTypedElementUObjectColumn>(TargetRow))
503   Если (const UObject* ObjectInstance = ObjectColumn->Object.Get(); ObjectInstance != nullptr)
506     Если (const UPackage* Target = ObjectInstance->GetPackage())
508       Объявляет — FString Path;
509       Вызывает Target->GetPathName(nullptr, Path)
510       Если (!Path.Equals(PackagePathname))
512         Вызывает RemapChildrenRowHandles.Add(TargetRow)
513         Завершает вызов без значения
516     Иначе
518       Вызывает RemapChildrenRowHandles.Add(TargetRow)
519       Завершает вызов без значения
523 Вызывает ChildrenRowHandles.Add(TargetRow)
```

<a id="sym-990894"></a>

## FUnsavedAssetsTracker::RemoveTedsPackage

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 552 · function

```
void FUnsavedAssetsTracker::RemoveTedsPackage(const FString & PackagePathname)
```

AST · строки 552–583

```
554 Объявляет — using namespace UE::Editor::DataStorage;
556 Если (bSyncUnsavedAssetInfoToTEDS)
558   Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
560     Если (FString PackagePath; FPackageName::DoesPackageExist(PackagePathname, &PackagePath))
562       Вызывает FPaths::NormalizeFilename(PackagePath)
563       Объявляет — FString FullPackageFilename = FPaths::ConvertRelativePathToFull(PackagePath);
564       Если (const RowHandle PackageRow = Storage->LookupMappedRow(UE::Editor::RevisionControl::MappingDomain, FMapKey(FullPackageFilename)); Storage->IsRowAvailable(PackageRow))
566         Объявляет — TArray<RowHandle> ChildRowHandles;
567         Объявляет — auto GetChildRows = [&ChildRowHandles](const ICoreProvider&, RowHandle, RowHandle TargetRow) { ChildRowHandles.Add(TargetRow); };
571         Вызывает Storage->WalkDepthFirst(Storage->FindHierarchyByName(PackageHierarchyName), PackageRow, GetChildRows)
573         Вызывает Storage->BatchAddRemoveColumns( TConstArrayView<RowHandle>(ChildRowHandles), {}, {FTypedElementPackageReference::StaticStruct(), FTedsPackageDirtyTag::StaticStruct(), FTedsPrimaryPackageObjectTag::StaticStruct()})
578         Вызывает Storage->RemoveRow(PackageRow)
```

<a id="sym-990895"></a>

## FUnsavedAssetsTracker::RemoveTedsPackage::__anone69c610e0502

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 568 · function

```
FUnsavedAssetsTracker::RemoveTedsPackage::__anone69c610e0502(const ICoreProvider&, RowHandle, RowHandle TargetRow)
```

Лямбда AST · строки 568–570

```
567 Захват лямбды — [&ChildRowHandles]
569 Вызывает ChildRowHandles.Add(TargetRow)
```

<a id="sym-990896"></a>

## FUnsavedAssetsTracker::OnSourceControlFileStatusUpdate

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 585 · function

```
void FUnsavedAssetsTracker::OnSourceControlFileStatusUpdate(const FString & AbsFilePathname,const ISourceControlState * State)
```

AST · строки 585–631

```
587 Объявляет — auto DiscardWarning = [this](const FString& InPackagePathname, FStatus& InStatus) { // Source control status update cannot clear the package write permission warning. if (InStatus.WarningType != EWarningTypes::PackageWritePermission) { WarningPackagePathnames.Remove(InPackagePathname); InStatus.WarningText = FText::GetEmpty(); InStatus.WarningType = EWarningTypes::None; } if (WarningPackagePathnames.IsEmpty()) // All warning were cleared. { ShownWarnings.Reset(); // Reeactivate the notification next time a warning happens. } };
603 Если (const FString* PackagePathname = UnsavedAbsFilePathames.Find(AbsFilePathname))
605   Если (FStatus* Status = UnsavedPackages.Find(*PackagePathname))
607     Если (Status->WarningType == EWarningTypes::PackageWritePermission)
609       Завершает вызов без значения
611     Иначе
611       Если (State == nullptr)
613         Вызывает DiscardWarning(*PackagePathname, *Status)
615       Иначе
615         Если (TOptional<FText> WarningText = State->GetWarningText())
617           Записывает в Status->WarningText значение *WarningText
618           Вызывает OnSourceControlWarningNotification(*State, *Status)
619           Вызывает WarningPackagePathnames.Emplace(*PackagePathname)
621         Иначе
623           Вызывает DiscardWarning(*PackagePathname, *Status)
626   Иначе
628     Вызывает checkNoEntry()
```

<a id="sym-990897"></a>

## FUnsavedAssetsTracker::OnSourceControlFileStatusUpdate::__anone69c610e0602

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 588 · function

```
FUnsavedAssetsTracker::OnSourceControlFileStatusUpdate::__anone69c610e0602(const FString& InPackagePathname, FStatus& InStatus)
```

Лямбда AST · строки 588–601

```
587 Захват лямбды — [this]
590 Если (InStatus.WarningType != EWarningTypes::PackageWritePermission)
592   Вызывает WarningPackagePathnames.Remove(InPackagePathname)
593   Записывает в InStatus.WarningText значение FText::GetEmpty()
594   Записывает в InStatus.WarningType значение EWarningTypes::None
597 Если (WarningPackagePathnames.IsEmpty())
599   Вызывает ShownWarnings.Reset()
```

<a id="sym-990898"></a>

## FUnsavedAssetsTracker::PromptToSavePackages

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 633 · function

```
bool FUnsavedAssetsTracker::PromptToSavePackages()
```

AST · строки 633–656

```
635 Если (GetUnsavedAssetNum() > 0)
637   Объявляет — const bool bPromptUserToSave = true;
638   Объявляет — const bool bSaveMapPackages = true;
639   Объявляет — const bool bSaveContentPackages = true;
640   Объявляет — const bool bFastSave = false;
641   Объявляет — const bool bClosingEditor = false;
642   Объявляет — const bool bNotifyNoPackagesSaved = true;
643   Объявляет — const bool bCanBeDeclined = false;
644   Если (FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined))
648     Вызывает ShownWarnings.Reset()
651     Вызывает SyncWithDirtyPackageList()
652     Возвращает true
655 Возвращает false
```

<a id="sym-990899"></a>

## FUnsavedAssetsTracker::IsAssetUnsaved

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 658 · function

```
bool FUnsavedAssetsTracker::IsAssetUnsaved(const FString & FileAbsPathname) const
```

Возвращает результат UnsavedAbsFilePathames.Contains с аргументами FileAbsPathname. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–661

```
660 Возвращает UnsavedAbsFilePathames.Contains(FileAbsPathname)
```

<a id="sym-990900"></a>

## FUnsavedAssetsTracker::OnSourceControlWarningNotification

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 663 · function

```
void FUnsavedAssetsTracker::OnSourceControlWarningNotification(const ISourceControlState & State,FStatus & InOutStatus)
```

AST · строки 663–699

```
665 Объявляет — auto UpdateAndShowWarningIfNotAlreadyShown = [this](EWarningTypes WarningType, const FText& Msg, FStatus& InOutStatus) { // Update the warning type. InOutStatus.WarningType = WarningType; ShowWarningNotificationIfNotAlreadyShown(WarningType, Msg); };
672 Если (State.IsConflicted())
674   Вызывает UpdateAndShowWarningIfNotAlreadyShown(EWarningTypes::Conflicted, LOCTEXT("Conflicted_Warning", "Warning: Assets you have edited have conflict(s)."), InOutStatus)
676 Иначе
676   Если (!State.IsCurrent())
678     Вызывает UpdateAndShowWarningIfNotAlreadyShown(EWarningTypes::OutOfDate, LOCTEXT("Out_of_Date_Warning", "Warning: Assets you have edited are out of date."), InOutStatus)
680   Иначе
680     Если (State.IsCheckedOutOther())
682       Вызывает UpdateAndShowWarningIfNotAlreadyShown(EWarningTypes::CheckedOutByOther, LOCTEXT("Locked_by_Other_Warning", "Warning: Assets you have edited are locked by another user."), InOutStatus)
684     Иначе
684       Если (!State.IsCheckedOut())
686         Если (State.IsCheckedOutInOtherBranch())
688           Вызывает UpdateAndShowWarningIfNotAlreadyShown(EWarningTypes::CheckedOutInOtherBranch, LOCTEXT("Checked_Out_In_Other_Branch_Warning", "Warning: Assets you have edited are checked out in another branch."), InOutStatus)
690         Иначе
690           Если (State.IsModifiedInOtherBranch())
692             Вызывает UpdateAndShowWarningIfNotAlreadyShown(EWarningTypes::ModifiedInOtherBranch, LOCTEXT("Modified_In_Other_Branch_Warning", "Warning: Assets you have edited are modified in another branch."), InOutStatus)
695       Иначе
695         Если (State.GetWarningText().IsSet())
697           Вызывает UpdateAndShowWarningIfNotAlreadyShown(EWarningTypes::Other, LOCTEXT("Generic_Warning", "Warning: Assets you have edited have warnings."), InOutStatus)
```

<a id="sym-990901"></a>

## FUnsavedAssetsTracker::OnSourceControlWarningNotification::__anone69c610e0702

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 666 · function

```
FUnsavedAssetsTracker::OnSourceControlWarningNotification::__anone69c610e0702(EWarningTypes WarningType, const FText& Msg, FStatus& InOutStatus)
```

Лямбда AST · строки 666–670

```
665 Захват лямбды — [this]
668 Записывает в InOutStatus.WarningType значение WarningType
669 Вызывает ShowWarningNotificationIfNotAlreadyShown(WarningType, Msg)
```

<a id="sym-990902"></a>

## FUnsavedAssetsTracker::ShowWarningNotificationIfNotAlreadyShown

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 701 · function

```
void FUnsavedAssetsTracker::ShowWarningNotificationIfNotAlreadyShown(EWarningTypes WarningType,const FText & Msg)
```

AST · строки 701–713

```
704 Если (bWarningNotificationEnabled && !ShownWarnings.Contains(WarningType))
707   Объявляет — FNotificationInfo Info(Msg);
708   Записывает в Info.Image значение FAppStyle::GetBrush("Icons.WarningWithColor")
709   Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
710   Вызывает Notification->SetCompletionState(SNotificationItem::CS_None)
711   Вызывает ShownWarnings.Add(WarningType)
```

<a id="sym-990903"></a>

## FUnsavedAssetsTracker::Tick

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.cpp, строка 715 · function

```
bool FUnsavedAssetsTracker::Tick(float DeltaTime)
```

AST · строки 715–751

```
717 Если (DirtyNotificationLock.TryLock())
719   Перебор — for (TPair<FString, TWeakObjectPtr<UPackage>>& PathNamePackagePair : DirtyPackageEventsReportedOnBackgroundThread)
721     Если (PathNamePackagePair.Value.IsValid())
723       Объявляет — UPackage* Package = PathNamePackagePair.Value.Get();
724       Если (Package->IsDirty())
726         Вызывает StartTrackingDirtyPackage(Package)
728       Иначе
730         Вызывает StopTrackingDirtyPackage(Package->GetPathName())
735   Вызывает DirtyPackageEventsReportedOnBackgroundThread.Reset()
736   Вызывает DirtyNotificationLock.Unlock()
739 Если (bSyncWithDirtyPackageList)
741   Если (GEditor && GEditor->GetPIEWorldContext() != nullptr)
743     Возвращает true
746   Вызывает SyncWithDirtyPackageList()
747   Записывает в bSyncWithDirtyPackageList значение false
750 Возвращает true
```

<a id="sym-990904"></a>

## FUnsavedAssetsTracker::FUnsavedAssetsTracker

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 26 · prototype

```
FUnsavedAssetsTracker::FUnsavedAssetsTracker()
```

[Разбор связанной реализации](symbols-0991.md#sym-990872)

<a id="sym-990905"></a>

## FUnsavedAssetsTracker::~FUnsavedAssetsTracker

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 27 · prototype

```
FUnsavedAssetsTracker::~FUnsavedAssetsTracker()
```

[Разбор связанной реализации](symbols-0991.md#sym-990873)

<a id="sym-990906"></a>

## FUnsavedAssetsTracker::GetUnsavedAssetNum

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 30 · prototype

```
int32 FUnsavedAssetsTracker::GetUnsavedAssetNum() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990874)

Комментарий исходника

```
Returns the number of unsaved assets currently tracked.
```

<a id="sym-990907"></a>

## FUnsavedAssetsTracker::GetUnsavedAssets

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 33 · prototype

```
TArray<FString> FUnsavedAssetsTracker::GetUnsavedAssets() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990875)

Комментарий исходника

```
Returns the list of unsaved assets.
```

<a id="sym-990908"></a>

## FUnsavedAssetsTracker::GetWarningNum

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 36 · prototype

```
int32 FUnsavedAssetsTracker::GetWarningNum() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990876)

Комментарий исходника

```
Returns the number of active warnings.
```

<a id="sym-990909"></a>

## FUnsavedAssetsTracker::GetWarnings

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 39 · prototype

```
TMap<FString,FString> FUnsavedAssetsTracker::GetWarnings() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990877)

Комментарий исходника

```
Returns a map of pathname/warnings.
```

<a id="sym-990910"></a>

## FUnsavedAssetsTracker::SetWarningNotificationEnabled

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 42 · function

```
void FUnsavedAssetsTracker::SetWarningNotificationEnabled(bool bEnabled)
```

Выполняет присваивание bWarningNotificationEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в bWarningNotificationEnabled значение bEnabled
```

<a id="sym-990911"></a>

## FUnsavedAssetsTracker::PromptToSavePackages

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 45 · prototype

```
bool FUnsavedAssetsTracker::PromptToSavePackages()
```

[Разбор связанной реализации](symbols-0991.md#sym-990898)

Комментарий исходника

```
Displays a dialog prompting the user to save the packages.
```

<a id="sym-990912"></a>

## FUnsavedAssetsTracker::IsAssetUnsaved

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 48 · prototype

```
bool FUnsavedAssetsTracker::IsAssetUnsaved(const FString & FileAbsPathname) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990899)

Комментарий исходника

```
Check if the input asset is unsaved.
```

<a id="sym-990913"></a>

## FUnsavedAssetsTracker::FStatus::FStatus

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 65 · function

```
FUnsavedAssetsTracker::FStatus::FStatus(const FString & InAbsFilePathname)
```

AST · строки 65–65

```
65 Инициализирует — : AbsPackageFilePathname(InAbsFilePathname)
65 Пустое тело функции.
```

<a id="sym-990914"></a>

## FUnsavedAssetsTracker::OnPackageMarkedDirty

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 77 · prototype

```
void FUnsavedAssetsTracker::OnPackageMarkedDirty(UPackage * Package,bool bWasDirty)
```

[Разбор связанной реализации](symbols-0991.md#sym-990879)

Комментарий исходника

```
Invoked when a package is marked dirty.

@param Pkg The package that was marked as dirty
@param bWasDirty Whether the package was previously dirty before the call to MarkPackageDirty
```

<a id="sym-990915"></a>

## FUnsavedAssetsTracker::OnPackageSaved

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 86 · prototype

```
void FUnsavedAssetsTracker::OnPackageSaved(const FString & PackagePathname,UPackage * Package,FObjectPostSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0991.md#sym-990881)

Комментарий исходника

```
Invoked when a package is saved.

@param Filename The filename the package was saved to
@param Package The package that was saved
@param ObjectSaveContext The package saving context.
```

<a id="sym-990916"></a>

## FUnsavedAssetsTracker::OnPackageDirtyStateUpdated

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 91 · prototype

```
void FUnsavedAssetsTracker::OnPackageDirtyStateUpdated(UPackage * Package)
```

[Разбор связанной реализации](symbols-0991.md#sym-990880)

Комментарий исходника

```
Invoked when the dirty state of a package changed. Used to track when a package was cleaned without being saved.
```

<a id="sym-990917"></a>

## FUnsavedAssetsTracker::OnMapChanged

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 96 · prototype

```
void FUnsavedAssetsTracker::OnMapChanged(UWorld * InWorld,EMapChangeType InMapChangeType)
```

[Разбор связанной реализации](symbols-0991.md#sym-990889)

Комментарий исходника

```
Invoked when the level editor changes map. Used to track when a temporary 'Untitled' unsaved map is closed without saving.
```

<a id="sym-990918"></a>

## FUnsavedAssetsTracker::OnUndo

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 101 · prototype

```
void FUnsavedAssetsTracker::OnUndo(const FTransactionContext & TransactionContext,bool Succeeded)
```

[Разбор связанной реализации](symbols-0991.md#sym-990886)

Комментарий исходника

```
Invoked when the undo stack changes. Used to track when the undo/redo affect the dirty state of a package.
```

<a id="sym-990919"></a>

## FUnsavedAssetsTracker::OnRedo

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 102 · prototype

```
void FUnsavedAssetsTracker::OnRedo(const FTransactionContext & TransactionContext,bool Succeeded)
```

[Разбор связанной реализации](symbols-0991.md#sym-990887)

<a id="sym-990920"></a>

## FUnsavedAssetsTracker::OnPostGarbageCollect

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 105 · prototype

```
void FUnsavedAssetsTracker::OnPostGarbageCollect()
```

[Разбор связанной реализации](symbols-0991.md#sym-990883)

Комментарий исходника

```
Invoked after garbage collection.
```

<a id="sym-990921"></a>

## FUnsavedAssetsTracker::OnPackageDeleted

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 108 · prototype

```
void FUnsavedAssetsTracker::OnPackageDeleted(UPackage * Package)
```

[Разбор связанной реализации](symbols-0991.md#sym-990882)

Комментарий исходника

```
Invoked when a package is deleted.
```

<a id="sym-990922"></a>

## FUnsavedAssetsTracker::OnActorDeleted

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 111 · prototype

```
void FUnsavedAssetsTracker::OnActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-0991.md#sym-990884)

Комментарий исходника

```
Invoked when an actor is deleted.
```

<a id="sym-990923"></a>

## FUnsavedAssetsTracker::OnWorldPostRename

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 114 · prototype

```
void FUnsavedAssetsTracker::OnWorldPostRename(UWorld * World)
```

[Разбор связанной реализации](symbols-0991.md#sym-990888)

Комментарий исходника

```
Invoked when a world is successfully renamed. Used to track when a temporary 'Untitled' unsaved map is saved with a new name.
```

<a id="sym-990924"></a>

## FUnsavedAssetsTracker::StartTrackingDirtyPackage

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 117 · prototype

```
void FUnsavedAssetsTracker::StartTrackingDirtyPackage(const UPackage * Package)
```

[Разбор связанной реализации](symbols-0991.md#sym-990890)

Комментарий исходника

```
Starts to track an unsaved package.
```

<a id="sym-990925"></a>

## FUnsavedAssetsTracker::StopTrackingDirtyPackage

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 120 · prototype

```
void FUnsavedAssetsTracker::StopTrackingDirtyPackage(const FString & PackagePathname)
```

[Разбор связанной реализации](symbols-0991.md#sym-990891)

Комментарий исходника

```
Stops tracking the specified unsaved package if the package was previously tracked.
```

<a id="sym-990926"></a>

## FUnsavedAssetsTracker::OnSourceControlFileStatusUpdate

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 123 · prototype

```
void FUnsavedAssetsTracker::OnSourceControlFileStatusUpdate(const FString & Pathname,const ISourceControlState * Status)
```

[Разбор связанной реализации](symbols-0991.md#sym-990896)

Комментарий исходника

```
Invoked when the status of a source controlled is updated, with the corresponding warning, if any.
```

<a id="sym-990927"></a>

## FUnsavedAssetsTracker::OnSourceControlWarningNotification

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 126 · prototype

```
void FUnsavedAssetsTracker::OnSourceControlWarningNotification(const ISourceControlState & State,FStatus & InOutStatus)
```

[Разбор связанной реализации](symbols-0991.md#sym-990900)

Комментарий исходника

```
Invoked when a new warning is discovered.
```

<a id="sym-990928"></a>

## FUnsavedAssetsTracker::ShowWarningNotificationIfNotAlreadyShown

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 129 · prototype

```
void FUnsavedAssetsTracker::ShowWarningNotificationIfNotAlreadyShown(EWarningTypes WarningType,const FText & Msg)
```

[Разбор связанной реализации](symbols-0991.md#sym-990902)

Комментарий исходника

```
Show a toast notifications if the warning types hasn't been shown yet.
```

<a id="sym-990929"></a>

## FUnsavedAssetsTracker::SyncWithDirtyPackageList

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 132 · prototype

```
void FUnsavedAssetsTracker::SyncWithDirtyPackageList()
```

[Разбор связанной реализации](symbols-0991.md#sym-990885)

Комментарий исходника

```
Refresh the list of unsaved files from the list returned by FEditorFileUtils::GetDirtyPackages().
```

<a id="sym-990930"></a>

## FUnsavedAssetsTracker::Tick

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 135 · prototype

```
bool FUnsavedAssetsTracker::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0991.md#sym-990903)

Комментарий исходника

```
Invoked by the engine on the game thread.
```

<a id="sym-990931"></a>

## FUnsavedAssetsTracker::ShouldTrackDirtyPackage

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 138 · prototype

```
bool FUnsavedAssetsTracker::ShouldTrackDirtyPackage(const UPackage * Package)
```

[Разбор связанной реализации](symbols-0991.md#sym-990878)

Комментарий исходника

```
Whether the specified package should be tracked.
```

<a id="sym-990932"></a>

## FUnsavedAssetsTracker::UpdateTedsPackage

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 141 · prototype

```
void FUnsavedAssetsTracker::UpdateTedsPackage(const FString & PackagePathname,const bool bIsDirty)
```

[Разбор связанной реализации](symbols-0991.md#sym-990892)

Комментарий исходника

```
Adds the Dirty tag to the Package and its contained object rows
```

<a id="sym-990933"></a>

## FUnsavedAssetsTracker::RemoveTedsPackage

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTracker.h, строка 144 · prototype

```
void FUnsavedAssetsTracker::RemoveTedsPackage(const FString & PackagePathname)
```

[Разбор связанной реализации](symbols-0991.md#sym-990894)

Комментарий исходника

```
Removes the Package row from TEDS
```

<a id="sym-990934"></a>

## FUnsavedAssetsTrackerModule::StartupModule

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTrackerModule.cpp, строка 16 · function

```
void FUnsavedAssetsTrackerModule::StartupModule()
```

AST · строки 16–20

```
18 Записывает в UnsavedAssetTracker значение MakeShared<FUnsavedAssetsTracker>()
19 Записывает в UnsavedAssetAutoCheckout значение MakeShared<FUnsavedAssetsAutoCheckout>(this)
```

<a id="sym-990935"></a>

## FUnsavedAssetsTrackerModule::ShutdownModule

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTrackerModule.cpp, строка 22 · function

```
void FUnsavedAssetsTrackerModule::ShutdownModule()
```

Передаёт управление UnsavedAssetTracker.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает UnsavedAssetTracker.Reset()
```

<a id="sym-990936"></a>

## FUnsavedAssetsTrackerModule::GetUnsavedAssetNum

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTrackerModule.cpp, строка 27 · function

```
int32 FUnsavedAssetsTrackerModule::GetUnsavedAssetNum() const
```

AST · строки 27–34

```
29 Если (UnsavedAssetTracker)
31   Возвращает UnsavedAssetTracker->GetUnsavedAssetNum()
33 Возвращает 0
```

<a id="sym-990937"></a>

## FUnsavedAssetsTrackerModule::GetUnsavedAssets

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTrackerModule.cpp, строка 36 · function

```
TArray<FString> FUnsavedAssetsTrackerModule::GetUnsavedAssets() const
```

AST · строки 36–43

```
38 Если (UnsavedAssetTracker)
40   Возвращает UnsavedAssetTracker->GetUnsavedAssets()
42 Возвращает TArray<FString>()
```

<a id="sym-990938"></a>

## FUnsavedAssetsTrackerModule::IsAssetUnsaved

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTrackerModule.cpp, строка 45 · function

```
bool FUnsavedAssetsTrackerModule::IsAssetUnsaved(const FString & FileAbsPathname) const
```

AST · строки 45–52

```
47 Если (UnsavedAssetTracker)
49   Возвращает UnsavedAssetTracker->IsAssetUnsaved(FileAbsPathname)
51 Возвращает false
```

<a id="sym-990939"></a>

## FUnsavedAssetsTrackerModule::MakeUnsavedAssetsStatusBarWidget

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTrackerModule.cpp, строка 54 · function

```
TSharedRef<SWidget> FUnsavedAssetsTrackerModule::MakeUnsavedAssetsStatusBarWidget()
```

AST · строки 54–71

```
56 Если (!UnsavedAssetTracker)
58   Возвращает SNullWidget::NullWidget
61 Объявляет — TWeakPtr<FUnsavedAssetsTracker> WeakUnsavedAssetTracker(UnsavedAssetTracker);
62 Возвращает SNew(SUnsavedAssetsStatusBarWidget, UnsavedAssetTracker) .OnClicked_Lambda([WeakUnsavedAssetTracker]() { if (TSharedPtr<FUnsavedAssetsTracker> Tracker = WeakUnsavedAssetTracker.Pin()) { Tracker->PromptToSavePackages(); } return FReply::Handled(); })
```

<a id="sym-990940"></a>

## FUnsavedAssetsTrackerModule::MakeUnsavedAssetsStatusBarWidget::__anond66644140102

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTrackerModule.cpp, строка 64 · function

```
FUnsavedAssetsTrackerModule::MakeUnsavedAssetsStatusBarWidget::__anond66644140102()
```

Лямбда AST · строки 64–70

```
63 Захват лямбды — [WeakUnsavedAssetTracker]
65 Если (TSharedPtr<FUnsavedAssetsTracker> Tracker = WeakUnsavedAssetTracker.Pin())
67   Вызывает Tracker->PromptToSavePackages()
69 Возвращает FReply::Handled()
```

<a id="sym-990941"></a>

## FUnsavedAssetsTrackerModule::PromptToSavePackages

Source/Developer/UnsavedAssetsTracker/Source/Private/UnsavedAssetsTrackerModule.cpp, строка 73 · function

```
bool FUnsavedAssetsTrackerModule::PromptToSavePackages()
```

AST · строки 73–81

```
75 Если (!UnsavedAssetTracker)
77   Возвращает false
80 Возвращает UnsavedAssetTracker->PromptToSavePackages()
```

<a id="sym-990942"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/UnsavedAssetsTracker/Source/Public/UnsavedAssetsTrackerModule.h, строка 21 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnUnsavedAssetAdded,const FString &)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUnsavedAssetAdded,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-990943"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/UnsavedAssetsTracker/Source/Public/UnsavedAssetsTrackerModule.h, строка 24 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnUnsavedAssetRemoved,const FString &)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUnsavedAssetRemoved,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-990944"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/UnsavedAssetsTracker/Source/Public/UnsavedAssetsTrackerModule.h, строка 27 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FPreUnsavedAssetAutoCheckout,const FString &,FSourceControlOperationRef &)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreUnsavedAssetAutoCheckout,const FString &,FSourceControlOperationRef &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-990945"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/UnsavedAssetsTracker/Source/Public/UnsavedAssetsTrackerModule.h, строка 30 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FPostUnsavedAssetAutoCheckout,const FString &,FSourceControlOperationRef const &)
```

Явное объявление · строки 30–30

```
Объявляет многоадресный делегат. Аргументы объявления — (FPostUnsavedAssetAutoCheckout,const FString &,FSourceControlOperationRef const &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-990946"></a>

## FUnsavedAssetsTrackerModule::StartupModule

Source/Developer/UnsavedAssetsTracker/Source/Public/UnsavedAssetsTrackerModule.h, строка 40 · prototype

```
UE_API void FUnsavedAssetsTrackerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0991.md#sym-990934)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-990947"></a>

## FUnsavedAssetsTrackerModule::ShutdownModule

Source/Developer/UnsavedAssetsTracker/Source/Public/UnsavedAssetsTrackerModule.h, строка 41 · prototype

```
UE_API void FUnsavedAssetsTrackerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0991.md#sym-990935)

<a id="sym-990948"></a>

## FUnsavedAssetsTrackerModule::Get

Source/Developer/UnsavedAssetsTracker/Source/Public/UnsavedAssetsTrackerModule.h, строка 46 · function

```
FUnsavedAssetsTrackerModule & FUnsavedAssetsTrackerModule::Get()
```

Границы Ctags · строки 46–49

```
48 Возвращает FModuleManager::LoadModuleChecked<FUnsavedAssetsTrackerModule>("UnsavedAssetsTracker")
```

<a id="sym-990949"></a>

## FUnsavedAssetsTrackerModule::GetUnsavedAssetNum

Source/Developer/UnsavedAssetsTracker/Source/Public/UnsavedAssetsTrackerModule.h, строка 52 · prototype

```
UE_API int32 FUnsavedAssetsTrackerModule::GetUnsavedAssetNum() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990936)

Комментарий исходника

```
Returns the number of unsaved assets currently tracked.
```

<a id="sym-990950"></a>

## FUnsavedAssetsTrackerModule::GetUnsavedAssets

Source/Developer/UnsavedAssetsTracker/Source/Public/UnsavedAssetsTrackerModule.h, строка 55 · prototype

```
UE_API TArray<FString> FUnsavedAssetsTrackerModule::GetUnsavedAssets() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990937)

Комментарий исходника

```
Returns the list of unsaved assets.
```

<a id="sym-990951"></a>

## FUnsavedAssetsTrackerModule::IsAssetUnsaved

Source/Developer/UnsavedAssetsTracker/Source/Public/UnsavedAssetsTrackerModule.h, строка 58 · prototype

```
UE_API bool FUnsavedAssetsTrackerModule::IsAssetUnsaved(const FString & FileAbsPathname) const
```

[Разбор связанной реализации](symbols-0991.md#sym-990938)

Комментарий исходника

```
Check if the input asset is unsaved.
```

<a id="sym-990952"></a>

## FUnsavedAssetsTrackerModule::MakeUnsavedAssetsStatusBarWidget

Source/Developer/UnsavedAssetsTracker/Source/Public/UnsavedAssetsTrackerModule.h, строка 61 · prototype

```
UE_API TSharedRef<SWidget> FUnsavedAssetsTrackerModule::MakeUnsavedAssetsStatusBarWidget()
```

[Разбор связанной реализации](symbols-0991.md#sym-990939)

Комментарий исходника

```
Construct the widget for the Editor status bar.
```

<a id="sym-990953"></a>

## FUnsavedAssetsTrackerModule::PromptToSavePackages

Source/Developer/UnsavedAssetsTracker/Source/Public/UnsavedAssetsTrackerModule.h, строка 64 · prototype

```
UE_API bool FUnsavedAssetsTrackerModule::PromptToSavePackages()
```

[Разбор связанной реализации](symbols-0991.md#sym-990941)

Комментарий исходника

```
Displays a dialog prompting the user to save unsaved packages.
```

<a id="sym-990954"></a>

## UE::Virtualization::Utils::FixFilterFlags

Source/Developer/Virtualization/Internal/VirtualizationExperimentalUtilities.h, строка 29 · prototype

```
EPayloadFilterReason UE::Virtualization::Utils::FixFilterFlags(FStringView PackagePath,uint64 SizeOnDisk,EPayloadFilterReason CurrentFilterFlags)
```

[Разбор связанной реализации](symbols-0992.md#sym-991237)

Комментарий исходника

```
Adds filter reasons for a package that would only be calculated during the virtualization process and not stored in the payload trailer
Currently this is used to fix up reporting in our commandlets and console commands so that it is easier for users to see why payloads
have not been virtualized. This is only required because some filters are applied at package save time (when we know the owning asset
type) and others at submit time.
The two stage filtering does need fixing properly but I am not sure which way we want to do it, this is why we have an experimental
utility to fix the reporting as I do not want to commit to an API change while still unsure on the direction we should take.

NOTE: Only works if the "Default" virtualization system is used.

@param PackagePath			Used to check for EPayloadFilterReason::Path
@param SizeOnDisk			Used to check for EPayloadFilterReason::MinSize
@param CurrentFilterFlags	The filters for the payload stored in the payload trailer.
@return						The final filter reason used by the payload during the virtualization process.
```

<a id="sym-990955"></a>

## UE::Virtualization::FFixedBufferWriterArchive::FFixedBufferWriterArchive

Source/Developer/Virtualization/Private/PackageRehydrationProcess.cpp, строка 33 · prototype

```
UE::Virtualization::FFixedBufferWriterArchive::FFixedBufferWriterArchive()
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-990956"></a>

## UE::Virtualization::FFixedBufferWriterArchive::FFixedBufferWriterArchive

Source/Developer/Virtualization/Private/PackageRehydrationProcess.cpp, строка 39 · function

```
UE::Virtualization::FFixedBufferWriterArchive::FFixedBufferWriterArchive(uint8 * InBuffer,int64 InLength)
```

AST · строки 39–44

```
40 Инициализирует — : Buffer(InBuffer) , Length(InLength)
43 Вызывает SetIsSaving(true)
```

<a id="sym-990957"></a>

## UE::Virtualization::FFixedBufferWriterArchive::~FFixedBufferWriterArchive

Source/Developer/Virtualization/Private/PackageRehydrationProcess.cpp, строка 46 · prototype

```
UE::Virtualization::FFixedBufferWriterArchive::~FFixedBufferWriterArchive()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-990958"></a>

## UE::Virtualization::FFixedBufferWriterArchive::GetRemainingSpace

Source/Developer/Virtualization/Private/PackageRehydrationProcess.cpp, строка 49 · function

```
int64 UE::Virtualization::FFixedBufferWriterArchive::GetRemainingSpace() const
```

AST · строки 49–52

```
51 Возвращает Length - Offset
```

<a id="sym-990959"></a>

## UE::Virtualization::FFixedBufferWriterArchive::Serialize

Source/Developer/Virtualization/Private/PackageRehydrationProcess.cpp, строка 56 · function

```
void UE::Virtualization::FFixedBufferWriterArchive::Serialize(void * Data,int64 Num)
```

AST · строки 56–68

```
58 Если (Offset + Num <= Length)
60   Вызывает FMemory::Memcpy(&Buffer[Offset], Data, Num)
61   Обновляет Offset операцией += с Num
63 Иначе
65   Вызывает UE_LOGF(LogSerialization, Error, "Attempting to write %lld bytes to a FFixedBufferWriterArchive with only %lld bytes of space remaining", Num, GetRemainingSpace())
66   Вызывает SetError()
```

<a id="sym-990960"></a>

## UE::Virtualization::OpenFileForReading

Source/Developer/Virtualization/Private/PackageRehydrationProcess.cpp, строка 75 · function

```
TUniquePtr<FArchive> UE::Virtualization::OpenFileForReading(const FString & FilePath,TArray<FText> & OutErrors)
```

AST · строки 75–87

```
77 Объявляет — TUniquePtr<FArchive> FileHandle(IFileManager::Get().CreateFileReader(*FilePath));
78 Если (!FileHandle)
80   Объявляет — FText Message = FText::Format(LOCTEXT("VAHydration_OpenFailed", "Unable to open the file '{0}' for reading"), FText::FromString(FilePath));
83   Вызывает OutErrors.Add(MoveTemp(Message))
86 Возвращает FileHandle
```

<a id="sym-990961"></a>

## UE::Virtualization::ReadData

Source/Developer/Virtualization/Private/PackageRehydrationProcess.cpp, строка 90 · function

```
bool UE::Virtualization::ReadData(TUniquePtr<FArchive> & Ar,void * DstBuffer,int64 BytesToRead,const FString & FilePath,TArray<FText> & OutErrors)
```

AST · строки 90–109

```
92 Вызывает check(Ar.IsValid())
94 Вызывает Ar->Serialize(DstBuffer, BytesToRead)
96 Если (!Ar->IsError())
98   Возвращает true
100 Иначе
102   Объявляет — FText Message = FText::Format(LOCTEXT("VAHydration_ReadFailed", "Failed to read {0} bytes from file {1}"), BytesToRead, FText::FromString(FilePath));
106   Вызывает OutErrors.Add(MoveTemp(Message))
107   Возвращает false
```

<a id="sym-990962"></a>

## UE::Virtualization::TryRehydrateBuilder

Source/Developer/Virtualization/Private/PackageRehydrationProcess.cpp, строка 112 · function

```
bool UE::Virtualization::TryRehydrateBuilder(const FString & FilePath,FPackageTrailer & OutTrailer,FPackageTrailerBuilder & OutBuilder,TArray<FText> & OutErrors)
```

AST · строки 112–181

```
114 Если (!FPackageName::IsPackageFilename(FilePath))
116   Возвращает false
119 Если (!FPackageTrailer::TryLoadFromFile(FilePath, OutTrailer))
121   Возвращает false
124 Объявляет — TArray<FIoHash> VirtualizedPayloads = OutTrailer.GetPayloads(EPayloadStorageType::Virtualized);
125 Если (VirtualizedPayloads.IsEmpty())
127   Возвращает false
131 Объявляет — TUniquePtr<FArchive> FileAr = OpenFileForReading(FilePath, OutErrors);
132 Если (!FileAr)
134   Возвращает false
137 Записывает в OutBuilder значение FPackageTrailerBuilder::CreateFromTrailer(OutTrailer, *FileAr, FilePath)
140 Объявляет — int32 PayloadsHydrated = 0;
142 Объявляет — IVirtualizationSystem& System = IVirtualizationSystem::Get();
144 Объявляет — TArray<FPullRequest> Requests;
145 Вызывает Requests.Reserve(VirtualizedPayloads.Num())
147 Перебор — for (const FIoHash& Id : VirtualizedPayloads)
149   Вызывает Requests.Emplace(FPullRequest(Id))
152 Если (!System.PullData(Requests))
154   Объявляет — FText Message = FText::Format(LOCTEXT("VAHydration_PullFailed", "Unable to pull the data for the package '{0}'"), FText::FromString(FilePath));
156   Вызывает OutErrors.Add(Message)
158   Возвращает false
161 Перебор — for (const FPullRequest& Request : Requests)
163   Если (OutBuilder.UpdatePayloadAsLocal(Request.GetIdentifier(), Request.GetPayload()))
165     Операция — PayloadsHydrated++
167   Иначе
169     Объявляет — FText Message = FText::Format(LOCTEXT("VAHydration_UpdateStatusFailed", "Unable to update the status for the payload '{0}' in the package '{1}'"), FText::FromString(LexToString(Request.GetIdentifier())), FText::FromString(FilePath));
172     Вызывает OutErrors.Add(Message)
174     Возвращает false
178 Вызывает check(OutBuilder.GetNumVirtualizedPayloads() == 0)
180 Возвращает PayloadsHydrated > 0
```

<a id="sym-990963"></a>

## UE::Virtualization::RehydratePackages

Source/Developer/Virtualization/Private/PackageRehydrationProcess.cpp, строка 183 · function

```
void UE::Virtualization::RehydratePackages(TConstArrayView<FString> PackagePaths,ERehydrationOptions Options,FRehydrationResult & OutResult)
```

AST с фрагментами · строки 183–348

```
185 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Virtualization::RehydratePackagesOnDisk)
187 Объявляет — IVirtualizationSystem& System = IVirtualizationSystem::Get();
189 Если (!System.IsEnabled())
191   Завершает вызов без значения
194 Объявляет — const double StartTime = FPlatformTime::Seconds();
196 Операция — ON_SCOPE_EXIT { OutResult.TimeTaken = FPlatformTime::Seconds() - StartTime
199 Вызывает UE_LOGF(LogVirtualization, Display, "Rehydration process complete")
200 Вызывает UE_LOGF(LogVirtualization, Verbose, "Rehydration process took %.3f(s)", OutResult.TimeTaken)
```

<a id="sym-990964"></a>

## UE::Virtualization::RehydratePackages

Source/Developer/Virtualization/Private/PackageRehydrationProcess.cpp, строка 350 · function

```
void UE::Virtualization::RehydratePackages(TConstArrayView<FString> PackagePaths,uint64 PaddingAlignment,TArray<FText> & OutErrors,TArray<FSharedBuffer> & OutPackages,TArray<FRehydrationInfo> * OutInfo)
```

AST · строки 350–447

```
352 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Virtualization::RehydratePackagesInMem)
354 Объявляет — IVirtualizationSystem& System = IVirtualizationSystem::Get();
356 Объявляет — FScopedSlowTask Progress(1.0f, LOCTEXT("VAHydration_TaskInMem", "Re-hydrating Assets In Memory..."));
357 Вызывает Progress.MakeDialog()
359 Вызывает OutPackages.Empty(PackagePaths.Num())
360 Если (OutInfo != nullptr)
362   Вызывает OutInfo->Empty(PackagePaths.Num())
365 Перебор — for (const FString& FilePath : PackagePaths)
367   Объявляет — FUniqueBuffer FileBuffer;
369   Объявляет — FPackageTrailer Trailer;
370   Объявляет — FPackageTrailerBuilder Builder;
372   Если (System.IsEnabled() && TryRehydrateBuilder(FilePath, Trailer, Builder, OutErrors))
374     Объявляет — TUniquePtr<FArchive> FileAr = OpenFileForReading(FilePath, OutErrors);
375     Если (!FileAr)
377       Завершает вызов без значения
380     Объявляет — const int64 OriginalFileLength = FileAr->TotalSize();
381     Объявляет — const int64 TruncatedFileLength = OriginalFileLength - Trailer.GetTrailerLength();
382     Объявляет — const int64 RehydratedTrailerLength = (int64)Builder.CalculateTrailerLength();
383     Объявляет — const int64 RehydratedFileLength = TruncatedFileLength + RehydratedTrailerLength;
384     Объявляет — const int64 BufferLength = Align(RehydratedFileLength, PaddingAlignment);
386     Записывает в FileBuffer значение FUniqueBuffer::Alloc((uint64)BufferLength)
388     Если (!ReadData(FileAr, FileBuffer.GetData(), TruncatedFileLength, FilePath, OutErrors))
390       Завершает вызов без значения
393     Объявляет — FFixedBufferWriterArchive Ar((uint8*)FileBuffer.GetData() + TruncatedFileLength, RehydratedTrailerLength);
394     Если (!Builder.BuildAndAppendTrailer(nullptr, Ar))
396       Объявляет — FText Message = FText::Format(LOCTEXT("VAHydration_TrailerFailed", "Failed to create a new trailer for file {0}"), FText::FromString(FilePath));
399       Вызывает OutErrors.Add(MoveTemp(Message))
401       Завершает вызов без значения
404     Вызывает check(Ar.GetRemainingSpace() == 0)
406     Если (OutInfo != nullptr)
408       Объявляет — FRehydrationInfo& Info = OutInfo->AddDefaulted_GetRef();
409       Записывает в Info.OriginalSize значение OriginalFileLength
410       Записывает в Info.RehydratedSize значение RehydratedFileLength
411       Записывает в Info.NumPayloadsRehydrated значение Builder.GetNumLocalPayloads() - Trailer.GetNumPayloads(EPayloadStorageType::Local)
414   Иначе
416     Объявляет — TUniquePtr<FArchive> FileAr = OpenFileForReading(FilePath, OutErrors);
417     Если (!FileAr)
419       Завершает вызов без значения
422     Объявляет — const int64 FileLength = FileAr->TotalSize();
423     Объявляет — const int64 BufferLength = Align(FileLength, PaddingAlignment);
425     Записывает в FileBuffer значение FUniqueBuffer::Alloc((uint64)BufferLength)
427     Если (!ReadData(FileAr, FileBuffer.GetData(), FileLength, FilePath, OutErrors))
429       Завершает вызов без значения
432     Если (OutInfo != nullptr)
434       Объявляет — FRehydrationInfo& Info = OutInfo->AddDefaulted_GetRef();
435       Записывает в Info.OriginalSize значение FileLength
436       Записывает в Info.RehydratedSize значение FileLength
437       Записывает в Info.NumPayloadsRehydrated значение 0
441   Вызывает OutPackages.Add(FileBuffer.MoveToShared())
445 Вызывает check(PackagePaths.Num() == OutPackages.Num())
446 Вызывает check(OutInfo == nullptr || PackagePaths.Num() == OutInfo->Num())
```

<a id="sym-990965"></a>

## UE::Virtualization::RehydratePackages

Source/Developer/Virtualization/Private/PackageRehydrationProcess.h, строка 19 · prototype

```
void UE::Virtualization::RehydratePackages(TConstArrayView<FString> PackagePaths,ERehydrationOptions Options,FRehydrationResult & OutResult)
```

[Разбор связанной реализации](symbols-0991.md#sym-990963)

Комментарий исходника

```
This version will rehydrate a package and replace it on disk
```

<a id="sym-990966"></a>

## UE::Virtualization::RehydratePackages

Source/Developer/Virtualization/Private/PackageRehydrationProcess.h, строка 22 · prototype

```
void UE::Virtualization::RehydratePackages(TConstArrayView<FString> PackagePaths,uint64 PaddingAlignment,TArray<FText> & OutErrors,TArray<FSharedBuffer> & OutPackages,TArray<FRehydrationInfo> * OutInfo)
```

[Разбор связанной реализации](symbols-0991.md#sym-990964)

Комментарий исходника

```
This version will rehydrate a package but to a memory buffer, the original package on disk will remain untouched
```

<a id="sym-990967"></a>

## UE::Virtualization::ValidatePackage

Source/Developer/Virtualization/Private/PackageUtils.cpp, строка 21 · function

```
bool UE::Virtualization::ValidatePackage(const FString & PackagePath,TArray<FText> & OutErrors)
```

AST · строки 21–47

```
23 Объявляет — TUniquePtr<IFileHandle> TempFileHandle(FPlatformFileManager::Get().GetPlatformFile().OpenRead(*PackagePath));
24 Если (!TempFileHandle.IsValid())
26   Объявляет — FText ErrorMsg = FText::Format(LOCTEXT("Virtualization_OpenValidationFailed", "Unable to open '{0}' so that it can be validated"), FText::FromString(PackagePath));
28   Вызывает OutErrors.Add(ErrorMsg)
30   Возвращает false
33 Вызывает TempFileHandle->SeekFromEnd(-4)
35 Объявляет — uint32 PackageTag = INDEX_NONE;
36 Если (!TempFileHandle->Read((uint8*)&PackageTag, 4) || PackageTag != PACKAGE_FILE_TAG)
38   Объявляет — FText ErrorMsg = FText::Format(LOCTEXT("Virtualization_ValidationFailed", "The package '{0}' does not end with a valid tag, the file is considered corrupt"), FText::FromString(PackagePath));
40   Вызывает OutErrors.Add(ErrorMsg)
42   Возвращает false
46 Возвращает true
```

<a id="sym-990968"></a>

## UE::Virtualization::CanWriteToFile

Source/Developer/Virtualization/Private/PackageUtils.cpp, строка 49 · function

```
bool UE::Virtualization::CanWriteToFile(const FString & FilePath)
```

AST · строки 49–54

```
51 Объявляет — TUniquePtr<FArchive> FileHandle(IFileManager::Get().CreateFileWriter(*FilePath, FILEWRITE_Append | FILEWRITE_Silent));
53 Возвращает FileHandle.IsValid()
```

<a id="sym-990969"></a>

## UE::Virtualization::TryCopyPackageWithoutTrailer

Source/Developer/Virtualization/Private/PackageUtils.cpp, строка 56 · function

```
bool UE::Virtualization::TryCopyPackageWithoutTrailer(const FString & SourcePath,const FString & DstPath,int64 TrailerLength,TArray<FText> & OutErrors)
```

AST · строки 56–101

```
60 Если (IFileManager::Get().Copy(*DstPath, *SourcePath) != ECopyResult::COPY_OK)
62   Объявляет — FText Message = FText::Format(LOCTEXT("Virtualization_CopyFailed", "Unable to copy package file '{0}' for virtualization"), FText::FromString(SourcePath));
64   Вызывает OutErrors.Add(Message)
66   Возвращает false
69 Объявляет — const int64 PackageSizeWithoutTrailer = IFileManager::Get().FileSize(*SourcePath) - TrailerLength;
72 Объявляет — TUniquePtr<IFileHandle> TempFileHandle(FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*DstPath, true));
73 Если (!TempFileHandle.IsValid())
75   Объявляет — FText Message = FText::Format(LOCTEXT("Virtualization_TruncOpenFailed", "Failed to open package file for truncation'{0}' when virtualizing"), FText::FromString(DstPath));
77   Вызывает OutErrors.Add(Message)
79   Возвращает false
82 Если (!TempFileHandle->Truncate(PackageSizeWithoutTrailer))
84   Объявляет — FText Message = FText::Format(LOCTEXT("Virtualization_TruncFailed", "Failed to truncate '{0}' when virtualizing"), FText::FromString(DstPath));
86   Вызывает OutErrors.Add(Message)
88   Возвращает false
92 Ветка препроцессора — #if UE_VALIDATE_TRUNCATED_PACKAGE
94   Если (!ValidatePackage(DstPath, OutErrors))
96     Возвращает false
100 Возвращает true
```

<a id="sym-990970"></a>

## UE::Virtualization::DuplicatePackageWithUpdatedTrailer

Source/Developer/Virtualization/Private/PackageUtils.cpp, строка 103 · function

```
FString UE::Virtualization::DuplicatePackageWithUpdatedTrailer(const FString & AbsolutePackagePath,const FPackageTrailer & Trailer,TArray<FText> & OutErrors)
```

AST · строки 103–149

```
105 Объявляет — const FString BaseDir = FPaths::ProjectSavedDir() / TEXT("VADuplication");
106 Объявляет — const FString BaseName = FPaths::GetBaseFilename(AbsolutePackagePath);
107 Объявляет — const FString TempFilePath = FPaths::CreateTempFilename(*BaseDir, *BaseName.Left(32));
112 Если (!TryCopyPackageWithoutTrailer(AbsolutePackagePath, TempFilePath, Trailer.GetTrailerLength(), OutErrors))
114   Возвращает FString()
117 Объявляет — TUniquePtr<FArchive> PackageAr(IFileManager::Get().CreateFileReader(*AbsolutePackagePath));
119 Если (!PackageAr.IsValid())
121   Объявляет — FText Message = FText::Format(LOCTEXT("Virtualization_PkgOpen", "Failed to open the package '{1}' for reading"), FText::FromString(AbsolutePackagePath));
123   Вызывает OutErrors.Add(Message)
125   Возвращает FString()
128 Объявляет — TUniquePtr<FArchive> CopyAr(IFileManager::Get().CreateFileWriter(*TempFilePath, EFileWrite::FILEWRITE_Append));
129 Если (!CopyAr.IsValid())
131   Объявляет — FText Message = FText::Format(LOCTEXT("Virtualization_TrailerAppendOpen", "Unable to open '{0}' to append the trailer'"), FText::FromString(TempFilePath));
133   Вызывает OutErrors.Add(Message)
135   Возвращает FString()
138 Объявляет — FPackageTrailerBuilder TrailerBuilder = FPackageTrailerBuilder::CreateFromTrailer(Trailer, *PackageAr, AbsolutePackagePath);
139 Если (!TrailerBuilder.BuildAndAppendTrailer(nullptr, *CopyAr))
141   Объявляет — FText Message = FText::Format(LOCTEXT("Virtualization_TrailerAppend", "Failed to append the trailer to '{0}'"), FText::FromString(TempFilePath));
143   Вызывает OutErrors.Add(Message)
145   Возвращает FString()
148 Возвращает TempFilePath
```

<a id="sym-990971"></a>

## UE::Virtualization::DuplicatePackageWithNewTrailer

Source/Developer/Virtualization/Private/PackageUtils.cpp, строка 151 · function

```
FString UE::Virtualization::DuplicatePackageWithNewTrailer(const FString & AbsolutePackagePath,const FPackageTrailer & OriginalTrailer,const FPackageTrailerBuilder & Builder,TArray<FText> & OutErrors)
```

AST · строки 151–186

```
153 Объявляет — const FString BaseDir = FPaths::ProjectSavedDir() / TEXT("VADuplication");
154 Объявляет — const FString BaseName = FPaths::GetBaseFilename(AbsolutePackagePath);
155 Объявляет — const FString TempFilePath = FPaths::CreateTempFilename(*BaseDir, *BaseName.Left(32));
160 Если (!TryCopyPackageWithoutTrailer(AbsolutePackagePath, TempFilePath, OriginalTrailer.GetTrailerLength(), OutErrors))
162   Возвращает FString()
165 Объявляет — TUniquePtr<FArchive> CopyAr(IFileManager::Get().CreateFileWriter(*TempFilePath, EFileWrite::FILEWRITE_Append));
166 Если (!CopyAr.IsValid())
168   Объявляет — FText Message = FText::Format(LOCTEXT("Virtualization_TrailerAppendOpen", "Unable to open '{0}' to append the trailer'"), FText::FromString(TempFilePath));
170   Вызывает OutErrors.Add(Message)
172   Возвращает FString()
175 Объявляет — FPackageTrailerBuilder CopyOfBuilder = Builder;
176 Если (!CopyOfBuilder.BuildAndAppendTrailer(nullptr, *CopyAr))
178   Объявляет — FText Message = FText::Format(LOCTEXT("Virtualization_TrailerAppend", "Failed to append the trailer to '{0}'"), FText::FromString(TempFilePath));
180   Вызывает OutErrors.Add(Message)
182   Возвращает FString()
185 Возвращает TempFilePath
```

<a id="sym-990972"></a>

## UE::Virtualization::ValidatePackage

Source/Developer/Virtualization/Private/PackageUtils.h, строка 28 · prototype

```
bool UE::Virtualization::ValidatePackage(const FString & PackagePath,TArray<FText> & OutErrors)
```

[Разбор связанной реализации](symbols-0991.md#sym-990967)

Комментарий исходника

```
Check that the given package ends with PACKAGE_FILE_TAG. Intended to be used to make sure that
we have truncated a package correctly when removing the trailers.

@param PackagePath	The path of the package that should be checked
@param Errors [out] 	Errors created by the function will be added here

@return	True if the package is correctly terminated with a PACKAGE_FILE_TAG, false if the tag
		was not found or if we were unable to read the file's contents.
```

<a id="sym-990973"></a>

## UE::Virtualization::CanWriteToFile

Source/Developer/Virtualization/Private/PackageUtils.h, строка 31 · prototype

```
bool UE::Virtualization::CanWriteToFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0991.md#sym-990968)

Комментарий исходника

```
Tests if we would be able to write to the given file if we wanted to
```

<a id="sym-990974"></a>

## UE::Virtualization::TryCopyPackageWithoutTrailer

Source/Developer/Virtualization/Private/PackageUtils.h, строка 47 · prototype

```
bool UE::Virtualization::TryCopyPackageWithoutTrailer(const FString & SourcePath,const FString & DstPath,int64 TrailerLength,TArray<FText> & OutErrors)
```

[Разбор связанной реализации](symbols-0991.md#sym-990969)

Комментарий исходника

```
Creates a copy of the given package but the copy will not include the FPackageTrailer.

@param SourcePath	The absolute path of the package to copy
@param DstPath		The path where the copy should be created
@param TrailerLength	The length of the trailer to be removed
@param Errors [out]	Errors created by the function will be added here

@return Returns true if the package was copied correctly, false otherwise. Note even when returning false a file might have been created at 'CopyPath'
```

<a id="sym-990975"></a>

## UE::Virtualization::DuplicatePackageWithUpdatedTrailer

Source/Developer/Virtualization/Private/PackageUtils.h, строка 59 · prototype

```
FString UE::Virtualization::DuplicatePackageWithUpdatedTrailer(const FString & AbsolutePackagePath,const FPackageTrailer & Trailer,TArray<FText> & OutErrors)
```

[Разбор связанной реализации](symbols-0991.md#sym-990970)

Комментарий исходника

```
Create a copy of an existing package but replace the trailer with an updated version of the original trailer. The copy will be to a tmp file
under the 'Saved' directory.

@param AbsolutePackagePath	The path of the package to duplicate
@param Tailer				The original trailer in the package, which has been updated with calls to UpdatePayloadAsVirtualized
@param OutErrors				An array that will contain any errors encountered

@return The path of the duplicated package file, if the duplicate was not created due to errors then the path returns will be empty
```

<a id="sym-990976"></a>

## UE::Virtualization::DuplicatePackageWithNewTrailer

Source/Developer/Virtualization/Private/PackageUtils.h, строка 72 · prototype

```
FString UE::Virtualization::DuplicatePackageWithNewTrailer(const FString & AbsolutePackagePath,const FPackageTrailer & Trailer,const FPackageTrailerBuilder & Builder,TArray<FText> & OutErrors)
```

[Разбор связанной реализации](symbols-0991.md#sym-990971)

Комментарий исходника

```
Create a copy of an existing package but replace the trailer with an updated version of the original trailer. The copy will be to a tmp file
under the 'Saved' directory.

@param AbsolutePackagePath	The path of the package to duplicate
@param Tailer				The original trailer in the package
@param Builder				A builder filled with the data required to make the new package trailer
@param OutErrors				An array that will contain any errors encountered

@return The path of the duplicated package file, if the duplicate was not created due to errors then the path returns will be empty
```

<a id="sym-990977"></a>

## UE::Virtualization::FWorkspaceDomainPayloadProvider::FWorkspaceDomainPayloadProvider

Source/Developer/Virtualization/Private/PackageVirtualizationProcess.cpp, строка 48 · prototype

```
UE::Virtualization::FWorkspaceDomainPayloadProvider::FWorkspaceDomainPayloadProvider()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-990978"></a>

## UE::Virtualization::FWorkspaceDomainPayloadProvider::~FWorkspaceDomainPayloadProvider

Source/Developer/Virtualization/Private/PackageVirtualizationProcess.cpp, строка 49 · prototype

```
UE::Virtualization::FWorkspaceDomainPayloadProvider::~FWorkspaceDomainPayloadProvider()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-990979"></a>

## UE::Virtualization::FWorkspaceDomainPayloadProvider::RegisterPayload

Source/Developer/Virtualization/Private/PackageVirtualizationProcess.cpp, строка 52 · function

```
void UE::Virtualization::FWorkspaceDomainPayloadProvider::RegisterPayload(const FIoHash & PayloadId,uint64 SizeOnDisk,const FString & PackageName)
```

AST · строки 52–58

```
54 Если (!PayloadId.IsZero())
56   Вызывает PayloadLookupTable.Emplace(PayloadId, FPayloadData(SizeOnDisk, PackageName))
```

<a id="sym-990980"></a>

## UE::Virtualization::FWorkspaceDomainPayloadProvider::RequestPayload

Source/Developer/Virtualization/Private/PackageVirtualizationProcess.cpp, строка 61 · function

```
FCompressedBuffer UE::Virtualization::FWorkspaceDomainPayloadProvider::RequestPayload(const FIoHash & Identifier)
```

AST · строки 61–120

```
63 Если (Identifier.IsZero())
65   Возвращает FCompressedBuffer()
68 Объявляет — const FPayloadData* Data = PayloadLookupTable.Find(Identifier);
69 Если (Data == nullptr)
71   Вызывает UE_LOGF(LogVirtualization, Error, "FWorkspaceDomainPayloadProvider was unable to find a payload with the identifier '%ls'", *LexToString(Identifier))
74   Возвращает FCompressedBuffer()
77 Объявляет — TUniquePtr<FArchive> PackageAr = IPackageResourceManager::Get().OpenReadExternalResource(EPackageExternalResource::WorkspaceDomainFile, *Data->PackageName);
79 Если (!PackageAr.IsValid())
81   Вызывает UE_LOGF(LogVirtualization, Error, "FWorkspaceDomainPayloadProvider was unable to open the package '%ls' for reading", *Data->PackageName)
84   Возвращает FCompressedBuffer()
87 Вызывает PackageAr->Seek(PackageAr->TotalSize())
89 Объявляет — FPackageTrailer Trailer;
90 Если (!Trailer.TryLoadBackwards(*PackageAr))
92   Вызывает UE_LOGF(LogVirtualization, Error, "FWorkspaceDomainPayloadProvider failed to load the package trailer from the package '%ls'", *Data->PackageName)
95   Возвращает FCompressedBuffer()
98 Объявляет — FCompressedBuffer Payload = Trailer.LoadLocalPayload(Identifier, *PackageAr);
100 Если (!Payload)
102   Вызывает UE_LOGF(LogVirtualization, Error, "FWorkspaceDomainPayloadProvider was uanble to load the payload '%ls' from the package '%ls'", *LexToString(Identifier), *Data->PackageName)
106   Возвращает FCompressedBuffer()
109 Если (Identifier != FIoHash(Payload.GetRawHash()))
111   Вызывает UE_LOGF(LogVirtualization, Error, "FWorkspaceDomainPayloadProvider loaded an incorrect payload from the package '%ls'. Expected '%ls' Loaded  '%ls'", *Data->PackageName, *LexToString(Identifier), *LexToString(Payload.GetRawHash()))
116   Возвращает FCompressedBuffer()
119 Возвращает Payload
```

<a id="sym-990981"></a>

## UE::Virtualization::FWorkspaceDomainPayloadProvider::GetPayloadSize

Source/Developer/Virtualization/Private/PackageVirtualizationProcess.cpp, строка 122 · function

```
uint64 UE::Virtualization::FWorkspaceDomainPayloadProvider::GetPayloadSize(const FIoHash & Identifier)
```

AST · строки 122–141

```
124 Если (Identifier.IsZero())
126   Возвращает 0
129 Объявляет — const FPayloadData* Data = PayloadLookupTable.Find(Identifier);
130 Если (Data != nullptr)
132   Возвращает Data->SizeOnDisk
134 Иначе
136   Вызывает UE_LOGF(LogVirtualization, Error, "FWorkspaceDomainPayloadProvider was unable to find a payload with the identifier '%ls'", *LexToString(Identifier))
139   Возвращает 0
```

<a id="sym-990982"></a>

## UE::Virtualization::FWorkspaceDomainPayloadProvider::FPayloadData::FPayloadData

Source/Developer/Virtualization/Private/PackageVirtualizationProcess.cpp, строка 146 · function

```
UE::Virtualization::FWorkspaceDomainPayloadProvider::FPayloadData::FPayloadData(uint64 InSizeOnDisk,const FString & InPackageName)
```

AST · строки 146–151

```
147 Инициализирует — : SizeOnDisk(InSizeOnDisk) , PackageName(InPackageName)
149 Пустое тело функции.
```

<a id="sym-990983"></a>

## UE::Virtualization::VirtualizePackages

Source/Developer/Virtualization/Private/PackageVirtualizationProcess.cpp, строка 160 · function

```
void UE::Virtualization::VirtualizePackages(TConstArrayView<FString> PackagePaths,EVirtualizationOptions Options,FVirtualizationResult & OutResultInfo)
```

AST с фрагментами · строки 160–546

```
162 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Virtualization::VirtualizePackages)
164 Объявляет — IVirtualizationSystem& System = IVirtualizationSystem::Get();
166 Объявляет — const double StartTime = FPlatformTime::Seconds();
168 Операция — ON_SCOPE_EXIT { OutResultInfo.TimeTaken = FPlatformTime::Seconds() - StartTime
171 Вызывает UE_LOGF(LogVirtualization, Display, "Virtualization process complete")
172 Вызывает UE_LOGF(LogVirtualization, Verbose, "Virtualization process took %.3f(s)", OutResultInfo.TimeTaken)
```

<a id="sym-990984"></a>

## UE::Virtualization::VirtualizePackages

Source/Developer/Virtualization/Private/PackageVirtualizationProcess.h, строка 15 · prototype

```
void UE::Virtualization::VirtualizePackages(TConstArrayView<FString> PackagePaths,EVirtualizationOptions Options,FVirtualizationResult & OutResultInfo)
```

[Разбор связанной реализации](symbols-0991.md#sym-990983)

<a id="sym-990985"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::RunDialog

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.cpp, строка 28 · function

```
SRevisionControlConnectionDialog::FResult UE::Virtualization::SRevisionControlConnectionDialog::RunDialog(FStringView RevisionControlName,FStringView ConfigSectionName,FStringView CurrentPort,FStringView CurrentUsername,const FText & ErrorMessage)
```

AST · строки 28–93

```
30 Если (FApp::IsUnattended())
32   Вызывает UE_LOGF(LogVirtualization, Warning, "Skipping attempt to show SRevisionControlConnectionDialog as the application is unattended")
33   Возвращает FResult()
36 Если (!IsInGameThread())
38   Вызывает UE_LOGF(LogVirtualization, Warning, "Attempting to show SRevisionControlConnectionDialog on a worker thread!")
39   Возвращает FResult()
42 Если (!FSlateApplication::IsInitialized() || FSlateApplication::Get().GetRenderer() == nullptr)
44   Вызывает UE_LOGF(LogVirtualization, Warning, "Attempting to show SRevisionControlConnectionDialog before slate is initialized")
45   Возвращает FResult()
48 Вызывает UE_LOGF(LogVirtualization, Display, "Creating dialog")
50 Объявляет — FText WindowTitle = FText::Format(LOCTEXT("VASCSettings", "Virtualized Assets - {0} Revision Control Settings"), FText::FromStringView(RevisionControlName));
52 Объявляет — TSharedPtr<SWindow> DialogWindow = SNew(SWindow) .Title(MoveTemp(WindowTitle)) .FocusWhenFirstShown(true) .SupportsMinimize(false) .SupportsMaximize(false) .SizingRule(ESizingRule::Autosized) .HasCloseButton(false);
60 Объявляет — TSharedPtr<SRevisionControlConnectionDialog> DialogWidget;
62 Объявляет — TSharedPtr<SBorder> DialogWrapper = SNew(SBorder) .Padding(4.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(16.0f, 16.0f, 16.0f, 0.0f) [ SAssignNew(DialogWidget, SRevisionControlConnectionDialog, RevisionControlName, ConfigSectionName, CurrentPort, CurrentUsername, ErrorMessage) .Window(DialogWindow) ] ];
76 Вызывает DialogWindow->SetContent(DialogWrapper.ToSharedRef())
78 Вызывает UE_LOGF(LogVirtualization, Display, "Connection to revision control for virtualized assets failed. Offering the user the choice to retry or continue anyway")
80 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().GetActiveTopLevelWindow();
81 Вызывает FSlateApplication::Get().AddModalWindow(DialogWindow.ToSharedRef(), ParentWindow)
83 Выбор ветви — switch (DialogWidget->GetResult())
85   Ветка EResult::Retry
86     Возвращает FResult(DialogWidget->GetPort(), DialogWidget->GetUserName())
87   Ветка EResult::Skip
88     Возвращает FResult()
89   Ветка default
90     Вызывает checkNoEntry()
91     Возвращает FResult()
```

<a id="sym-990986"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::Construct

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.cpp, строка 95 · function

```
void UE::Virtualization::SRevisionControlConnectionDialog::Construct(const FArguments & InArgs,FStringView RevisionControlName,FStringView InConfigSectionName,FStringView CurrentPort,FStringView CurrentUsername,const FText & ErrorMessage)
```

AST · строки 95–296

```
97 Записывает в WindowWidget значение InArgs._Window
99 Объявляет — const FString ConnectionHelpUrl = FVirtualizationManager::GetConnectionHelpUrl();
100 Записывает в ConfigSectionName значение InConfigSectionName
102 Объявляет — FText MessagePt1 = FText::Format(LOCTEXT("VASCMsgPt1", "Failed to connect to the {0} revision control server with the following errors:"), FText::FromStringView(RevisionControlName));
103 Объявляет — FText MessagePt2 = FText::Format(LOCTEXT("VASCMsgPt2", "This may prevent you from loading virtualized assets in the future!\nPlease enter the correct {0} revision control settings below:"), FText::FromStringView(RevisionControlName));
105 Объявляет — const FText PortToolTip = FText::Format(LOCTEXT("PortLabel_Tooltip", "The server and port for your {0} server. Usage ServerName:1234."), FText::FromStringView(RevisionControlName));
106 Объявляет — const FText UserToolTip = FText::Format(LOCTEXT("UserNameLabel_Tooltip", "{0} username."), FText::FromStringView(RevisionControlName));
108 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 16.0f, 16.0f)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 8.0f, 0.0f)) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .AutoHeight() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Error")) ] ] + SHorizontalBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .AutoHeight() [ SNew(STextBlock) .Text(MoveTemp(MessagePt1)) .AutoWrapText(true) ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 16.0f, 0.0f, 16.0f)) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("BlackBrush")) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::Error)) .Text(ErrorMessage) .AutoWrapText(true) ] ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .AutoHeight() [ SNew(STextBlock) .Text(MoveTemp(MessagePt2)) .AutoWrapText(true) ] ] ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 16.0f, 16.0f)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.2f) .Padding(FMargin(0.0f, 0.0f, 16.0f, 0.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("PortLabel", "Server")) .ToolTipText(PortToolTip) ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("UserNameLabel", "User Name")) .ToolTipText(UserToolTip) ] ] + SHorizontalBox::Slot() .FillWidth(0.8f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) [ SAssignNew(PortTextWidget, SEditableTextBox) .Text(FText::FromString(FString(CurrentPort))) .ToolTipText(PortToolTip) ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .VAlign(VAlign_Center) [ SAssignNew(UsernameTextWidget, SEditableTextBox) .Text(FText::FromString(FString(CurrentUsername))) .ToolTipText(UserToolTip) ] ] ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 16.0f, 16.0f)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 8.0f, 0.0f)) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .AutoHeight() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Warning")) ] ] + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("VASCSkipWarning", "Skipping may cause future editor instability if virtualized data is required!")) .AutoWrapText(true) ] ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() [ SNew(SHyperlink) .Text(LOCTEXT("VASCHelpUrl", "Click here for additional documentation")) .ToolTipText(FText::FromString(ConnectionHelpUrl)) .OnNavigate(this, &SRevisionControlConnectionDialog::OnUrlClicked) .Visibility_Lambda([ConnectionHelpUrl] { return !ConnectionHelpUrl.IsEmpty() ? EVisibility::Visible : EVisibility::Hidden; }) ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 16.0f, 16.0f, 16.0f)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(SButton) .VAlign(VAlign_Center) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("VASC_Reset", "Reset To Defaults")) .ToolTipText(LOCTEXT("VASC_ResetTip", "Removes connection settings that may be saved to your local ini files and attempts to connect using your environment defaults")) .OnClicked(this, &SRevisionControlConnectionDialog::OnResetToDefaults) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("VASC_Retry", "Retry Connection")) .ToolTipText(LOCTEXT("VASC_RetryTip", "Attempts to reconnect to the revision control server with the settings that you entered")) .OnClicked(this, &SRevisionControlConnectionDialog::OnRetryConnection) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(10.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SButton) .VAlign(VAlign_Center) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("VASC_Skip", "Skip")) .ToolTipText(LOCTEXT("VASC_SkipTip", "The editor will continue to load but will be unable to pull virtualized data from revision control if needed")) .OnClicked(this, &SRevisionControlConnectionDialog::OnSkip) ] ] ] ]
```

<a id="sym-990987"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::Construct::__anon897433310102

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.cpp, строка 250 · function

```
UE::Virtualization::SRevisionControlConnectionDialog::Construct::__anon897433310102
```

Лямбда AST · строки 250–250

```
250 Захват лямбды — [ConnectionHelpUrl]
250 Возвращает !ConnectionHelpUrl.IsEmpty() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-990988"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::CloseModalDialog

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.cpp, строка 298 · function

```
void UE::Virtualization::SRevisionControlConnectionDialog::CloseModalDialog()
```

AST · строки 298–304

```
300 Если (WindowWidget.IsValid())
302   Вызывает WindowWidget.Pin()->RequestDestroyWindow()
```

<a id="sym-990989"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::OnResetToDefaults

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.cpp, строка 306 · function

```
FReply UE::Virtualization::SRevisionControlConnectionDialog::OnResetToDefaults()
```

AST · строки 306–319

```
308 Вызывает UE_LOGF(LogVirtualization, Display, "User opted to clear the ini file settings and connect using the revision control defaults")
309 Вызывает GConfig->EmptySection(*ConfigSectionName, SourceControlHelpers::GetSettingsIni())
311 Записывает в Result значение EResult::Retry
313 Вызывает Port.Empty()
314 Вызывает UserName.Empty()
316 Вызывает CloseModalDialog()
318 Возвращает FReply::Handled()
```

<a id="sym-990990"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::OnRetryConnection

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.cpp, строка 321 · function

```
FReply UE::Virtualization::SRevisionControlConnectionDialog::OnRetryConnection()
```

AST · строки 321–333

```
323 Вызывает UE_LOGF(LogVirtualization, Display, "User opted to retry connecting to revision control")
325 Записывает в Result значение EResult::Retry
327 Записывает в Port значение PortTextWidget->GetText().ToString()
328 Записывает в UserName значение UsernameTextWidget->GetText().ToString()
330 Вызывает CloseModalDialog()
332 Возвращает FReply::Handled()
```

<a id="sym-990991"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::OnSkip

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.cpp, строка 335 · function

```
FReply UE::Virtualization::SRevisionControlConnectionDialog::OnSkip()
```

AST · строки 335–344

```
337 Вызывает UE_LOGF(LogVirtualization, Warning, "User opted not to connect to revision control. Virtualized data may not be accessible!")
339 Записывает в Result значение EResult::Skip
341 Вызывает CloseModalDialog()
343 Возвращает FReply::Handled()
```

<a id="sym-990992"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::OnUrlClicked

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.cpp, строка 346 · function

```
void UE::Virtualization::SRevisionControlConnectionDialog::OnUrlClicked() const
```

AST · строки 346–351

```
348 Объявляет — const FString ConnectionHelpUrl = FVirtualizationManager::GetConnectionHelpUrl();
350 Вызывает FPlatformProcess::LaunchURL(*ConnectionHelpUrl, nullptr, nullptr)
```

<a id="sym-990993"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::FResult::FResult

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.h, строка 22 · prototype

```
UE::Virtualization::SRevisionControlConnectionDialog::FResult::FResult()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-990994"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::FResult::FResult

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.h, строка 23 · function

```
UE::Virtualization::SRevisionControlConnectionDialog::FResult::FResult(const FString & InPort,const FString & InUserName)
```

AST · строки 23–29

```
24 Инициализирует — : bShouldRetry(true) , Port(InPort) , UserName(InUserName)
27 Пустое тело функции.
```

<a id="sym-990995"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::FResult::~FResult

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.h, строка 31 · prototype

```
UE::Virtualization::SRevisionControlConnectionDialog::FResult::~FResult()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-990996"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::RunDialog

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.h, строка 40 · prototype

```
FResult UE::Virtualization::SRevisionControlConnectionDialog::RunDialog(FStringView RevisionControlName,FStringView ConfigSectionName,FStringView CurrentPort,FStringView CurrentUsername,const FText & ErrorMessage)
```

[Разбор связанной реализации](symbols-0991.md#sym-990985)

<a id="sym-990997"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::SLATE_BEGIN_ARGS

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.h, строка 42 · function

```
UE::Virtualization::SRevisionControlConnectionDialog::SLATE_BEGIN_ARGS(SRevisionControlConnectionDialog)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-990998"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::SLATE_ARGUMENT

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.h, строка 43 · prototype

```
UE::Virtualization::SRevisionControlConnectionDialog::SLATE_ARGUMENT(TSharedPtr<SWindow>,Window)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-990999"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::GetResult

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.h, строка 54 · function

```
EResult UE::Virtualization::SRevisionControlConnectionDialog::GetResult() const
```

AST · строки 54–57

```
56 Возвращает Result
```

<a id="sym-991000"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::GetPort

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.h, строка 59 · function

```
const FString & UE::Virtualization::SRevisionControlConnectionDialog::GetPort() const
```

Границы Ctags · строки 59–62

```
61 Возвращает Port
```

